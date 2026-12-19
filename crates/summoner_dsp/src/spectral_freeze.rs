// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

//! Zero-allocation dual-head overlap-add spectral freeze & shimmer effect (`V9.2`).

use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, NodeEvent, ProcessContext};

/// Capture ring buffer length in frames (power-of-two friendly for clean OLA cycling).
const FREEZE_LEN: usize = 4096;

/// Dual-window overlap-add spectral freeze with pitch shimmer and spectral smear blur.
///
/// Param IDs:
/// - `0`: `freeze` (`0.0..=1.0`, `>= 0.5` locks capture buffer)
/// - `1`: `shimmer_semitones` (`-12.0..=12.0`)
/// - `2`: `blur` (`0.0..=1.0`)
/// - `3`: `mix` (`0.0..=1.0`)
#[derive(Debug)]
pub struct SpectralFreezeNode {
    pub freeze: f32,
    pub shimmer_semitones: f32,
    pub blur: f32,
    pub mix: f32,
    sample_rate: u32,
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    window: Vec<f32>,
    write_pos: usize,
    phase_a: f32,
    blur_state_l: f32,
    blur_state_r: f32,
}

impl SpectralFreezeNode {
    /// Pre-allocate stereo capture rings and complementary Hann-squared OLA window.
    pub fn new(sample_rate: u32) -> Self {
        let mut window = Vec::with_capacity(FREEZE_LEN);
        for i in 0..FREEZE_LEN {
            let w = (std::f32::consts::PI * (i as f32) / (FREEZE_LEN as f32))
                .sin()
                .powi(2);
            window.push(w);
        }

        Self {
            freeze: 0.0,
            shimmer_semitones: 0.0,
            blur: 0.2,
            mix: 0.5,
            sample_rate: sample_rate.max(8_000),
            buf_l: vec![0.0f32; FREEZE_LEN],
            buf_r: vec![0.0f32; FREEZE_LEN],
            window,
            write_pos: 0,
            phase_a: 0.0,
            blur_state_l: 0.0,
            blur_state_r: 0.0,
        }
    }

    #[inline]
    fn read_head(buf: &[f32], window: &[f32], phase: f32) -> f32 {
        let p = phase.rem_euclid(1.0);
        let f_idx = p * (FREEZE_LEN as f32);
        let idx0 = (f_idx as usize) % FREEZE_LEN;
        let idx1 = (idx0 + 1) % FREEZE_LEN;
        let frac = f_idx - f_idx.floor();
        let sample = buf[idx0] + frac * (buf[idx1] - buf[idx0]);
        sample * window[idx0]
    }
}

impl AudioNode for SpectralFreezeNode {
    fn name(&self) -> &str {
        "SpectralFreezeNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
        if let NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.freeze = value.clamp(0.0, 1.0),
                1 => self.shimmer_semitones = value.clamp(-12.0, 12.0),
                2 => self.blur = value.clamp(0.0, 1.0),
                3 => self.mix = value.clamp(0.0, 1.0),
                _ => {}
            }
        }
    }

    fn process(
        &mut self,
        input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if output.is_empty() {
            return;
        }
        let in_l = input.first().copied().unwrap_or(&[]);
        let in_r = input.get(1).copied().unwrap_or(in_l);
        let (first, rest) = output.split_at_mut(1);
        let out_l = &mut first[0];
        let mut out_r = rest.first_mut();

        let shimmer_rate = 2.0_f32.powf(self.shimmer_semitones.clamp(-12.0, 12.0) / 12.0);
        let phase_inc = shimmer_rate / (FREEZE_LEN as f32);
        let blur_coeff = (1.0 - self.blur.clamp(0.0, 1.0) * 0.92).clamp(0.05, 1.0);
        let mix = self.mix.clamp(0.0, 1.0);
        let frozen = self.freeze >= 0.5;
        let _sr_guard = self.sample_rate;

        for (i, dst_l) in out_l.iter_mut().enumerate() {
            let dry_l = in_l.get(i).copied().unwrap_or(0.0);
            let dry_r = in_r.get(i).copied().unwrap_or(dry_l);

            if !frozen {
                self.buf_l[self.write_pos] = dry_l;
                self.buf_r[self.write_pos] = dry_r;
                self.write_pos = (self.write_pos + 1) % FREEZE_LEN;
            }

            let phase_b = (self.phase_a + 0.5).rem_euclid(1.0);
            let wet_raw_l = Self::read_head(&self.buf_l, &self.window, self.phase_a)
                + Self::read_head(&self.buf_l, &self.window, phase_b);
            let wet_raw_r = Self::read_head(&self.buf_r, &self.window, self.phase_a)
                + Self::read_head(&self.buf_r, &self.window, phase_b);

            self.blur_state_l += blur_coeff * (wet_raw_l - self.blur_state_l);
            self.blur_state_r += blur_coeff * (wet_raw_r - self.blur_state_r);

            self.phase_a = (self.phase_a + phase_inc).rem_euclid(1.0);

            *dst_l = dry_l * (1.0 - mix) + self.blur_state_l * mix;
            if let Some(ref mut right_buf) = out_r {
                if let Some(dst_r) = right_buf.get_mut(i) {
                    *dst_r = dry_r * (1.0 - mix) + self.blur_state_r * mix;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::allocator::AllocGuard;

    #[test]
    fn test_spectral_freeze_sustains_audible_tail_after_input_silence() {
        let mut node = SpectralFreezeNode::new(44_100);
        node.blur = 0.0;
        node.mix = 1.0;
        let ctx = ProcessContext::new(44_100, 120.0, 0);

        // Feed 4096 samples of 440 Hz sine while unfrozen.
        let sine_in: Vec<f32> = (0..FREEZE_LEN)
            .map(|i| (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 44_100.0).sin() * 0.8)
            .collect();
        let mut out_l = vec![0.0f32; FREEZE_LEN];
        let mut out_r = vec![0.0f32; FREEZE_LEN];
        node.process(&[&sine_in, &sine_in], &mut [&mut out_l, &mut out_r], &ctx);

        // Engage freeze and feed complete silence.
        node.handle_event(&NodeEvent::SetParam { id: 0, value: 1.0 }, &ctx);
        let silence = vec![0.0f32; FREEZE_LEN];
        out_l.fill(0.0);
        out_r.fill(0.0);
        node.process(&[&silence, &silence], &mut [&mut out_l, &mut out_r], &ctx);

        assert!(out_l.iter().all(|s| s.is_finite()));
        let peak = out_l.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
        assert!(
            peak > 0.2,
            "Frozen spectral buffer should sustain audible output over silence, peak={peak}"
        );
    }

    #[test]
    fn test_spectral_freeze_shimmer_and_zero_alloc() {
        let mut base_node = SpectralFreezeNode::new(44_100);
        base_node.blur = 0.0;
        base_node.mix = 1.0;
        let mut shimmer_node = SpectralFreezeNode::new(44_100);
        shimmer_node.blur = 0.0;
        shimmer_node.mix = 1.0;

        let ctx = ProcessContext::new(44_100, 120.0, 0);
        let sine_in: Vec<f32> = (0..FREEZE_LEN)
            .map(|i| (2.0 * std::f32::consts::PI * 220.0 * i as f32 / 44_100.0).sin() * 0.75)
            .collect();
        let silence = vec![0.0f32; 2048];
        let mut out_base_l = vec![0.0f32; 2048];
        let mut out_base_r = vec![0.0f32; 2048];
        let mut out_shim_l = vec![0.0f32; 2048];
        let mut out_shim_r = vec![0.0f32; 2048];
        let mut tmp_l = vec![0.0f32; FREEZE_LEN];
        let mut tmp_r = vec![0.0f32; FREEZE_LEN];

        base_node.process(&[&sine_in, &sine_in], &mut [&mut tmp_l, &mut tmp_r], &ctx);
        shimmer_node.process(&[&sine_in, &sine_in], &mut [&mut tmp_l, &mut tmp_r], &ctx);

        {
            let _guard = AllocGuard::new();
            base_node.handle_event(&NodeEvent::SetParam { id: 0, value: 1.0 }, &ctx);
            base_node.process(
                &[&silence, &silence],
                &mut [&mut out_base_l, &mut out_base_r],
                &ctx,
            );

            shimmer_node.handle_event(&NodeEvent::SetParam { id: 0, value: 1.0 }, &ctx);
            shimmer_node.handle_event(&NodeEvent::SetParam { id: 1, value: 12.0 }, &ctx);
            shimmer_node.process(
                &[&silence, &silence],
                &mut [&mut out_shim_l, &mut out_shim_r],
                &ctx,
            );
        }

        let zcr = |s: &[f32]| -> usize {
            s.windows(2)
                .filter(|w| (w[0] <= 0.0 && w[1] > 0.0) || (w[0] >= 0.0 && w[1] < 0.0))
                .count()
        };
        let z_base = zcr(&out_base_l);
        let z_shim = zcr(&out_shim_l);
        assert!(
            (z_shim as f32) >= (z_base as f32) * 1.6,
            "Octave shimmer should raise ZCR significantly: z_base={z_base}, z_shim={z_shim}"
        );
    }
}
