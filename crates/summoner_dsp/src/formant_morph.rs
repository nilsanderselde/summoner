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

//! Zero-allocation 3-band parallel vocal-tract vowel morphing filter (`V10.3`).

use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, NodeEvent, ProcessContext};

/// Vowel formant coordinates `(F1, F2, F3)` Hz and linear band gains `(g1, g2, g3)` for `A-E-I-O-U`.
const VOWEL_FORMANTS: [([f32; 3], [f32; 3]); 5] = [
    ([730.0, 1090.0, 2440.0], [1.0, 0.56, 0.25]), // 0.0: A ("ah")
    ([530.0, 1840.0, 2480.0], [1.0, 0.63, 0.32]), // 1.0: E ("eh")
    ([270.0, 2290.0, 3010.0], [1.0, 0.45, 0.28]), // 2.0: I ("ee")
    ([570.0, 840.0, 2410.0], [1.0, 0.50, 0.20]),  // 3.0: O ("oh")
    ([300.0, 870.0, 2240.0], [1.0, 0.40, 0.18]),  // 4.0: U ("oo")
];

/// Inline Direct-Form II Transposed biquad resonator band (zero heap allocations).
#[derive(Debug, Clone, Copy, Default)]
struct BiquadBand {
    b0: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    gain: f32,
    z1: f32,
    z2: f32,
}

impl BiquadBand {
    #[inline]
    fn configure_bandpass(&mut self, freq_hz: f32, q: f32, gain: f32, sample_rate: f32) {
        let nyquist = (sample_rate * 0.45).max(100.0);
        let fc = freq_hz.clamp(40.0, nyquist);
        let q_safe = q.clamp(0.5, 40.0);
        let omega = 2.0 * std::f32::consts::PI * fc / sample_rate;
        let alpha = omega.sin() / (2.0 * q_safe);
        let cos_w = omega.cos();
        let a0_inv = 1.0 / (1.0 + alpha);

        // Constant-0 dB peak bandpass normalized cleanly across Q values
        self.b0 = (q_safe * alpha) * a0_inv;
        self.b2 = -(q_safe * alpha) * a0_inv;
        self.a1 = (-2.0 * cos_w) * a0_inv;
        self.a2 = (1.0 - alpha) * a0_inv;
        self.gain = gain;
    }

    #[inline]
    fn process_sample(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = -self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        if !y.is_finite() {
            self.z1 = 0.0;
            self.z2 = 0.0;
            return 0.0;
        }
        y * self.gain
    }
}

/// Real-time zero-allocation 3-band parallel vocal-tract vowel morphing filter.
///
/// Param IDs:
/// - `0`: `vowel_morph` (`0.0..=4.0` across `A -> E -> I -> O -> U`)
/// - `1`: `formant_shift` (`-12.0..=12.0` semitones throat-length shift)
/// - `2`: `resonance` (`2.0..=20.0` Q factor)
/// - `3`: `mix` (`0.0..=1.0` dry/wet balance)
#[derive(Debug)]
pub struct FormantMorphFilterNode {
    pub vowel_morph: f32,
    pub formant_shift: f32,
    pub resonance: f32,
    pub mix: f32,
    sample_rate: u32,
    bands: [[BiquadBand; 3]; 2],
}

impl FormantMorphFilterNode {
    /// Pre-allocate fixed-size stereo filter state with zero heap allocations.
    pub fn new(sample_rate: u32) -> Self {
        let mut node = Self {
            vowel_morph: 0.0,
            formant_shift: 0.0,
            resonance: 8.0,
            mix: 0.85,
            sample_rate: sample_rate.max(8_000),
            bands: [[BiquadBand::default(); 3]; 2],
        };
        node.update_coefficients();
        node
    }

    /// Recompute parallel 3-band biquad coefficients for the active vowel & shift.
    pub fn update_coefficients(&mut self) {
        let pos = self.vowel_morph.clamp(0.0, 4.0);
        let idx0 = (pos.floor() as usize).min(4);
        let idx1 = (idx0 + 1).min(4);
        let frac = pos - (idx0 as f32);

        let shift_ratio = 2.0_f32.powf(self.formant_shift.clamp(-12.0, 12.0) / 12.0);
        let q_scale = (self.resonance.clamp(2.0, 20.0) / 8.0).clamp(0.4, 2.5);
        let sr = self.sample_rate as f32;
        // Realistic Klatt formant bandwidths (Hz): F1 ~60 Hz, F2 ~90 Hz, F3 ~120 Hz
        let bws = [60.0_f32, 90.0_f32, 120.0_f32];

        let (f_a, g_a) = VOWEL_FORMANTS[idx0];
        let (f_b, g_b) = VOWEL_FORMANTS[idx1];

        for band_idx in 0..3 {
            // Log-Hz (perceptual) vowel interpolation + constant-bandwidth Q = f / BW
            let freq =
                (f_a[band_idx] * (f_b[band_idx] / f_a[band_idx].max(1.0)).powf(frac)) * shift_ratio;
            let bw = (bws[band_idx] / q_scale).clamp(25.0, 450.0);
            let q = (freq / bw).clamp(2.0, 32.0);
            let gain = g_a[band_idx] + frac * (g_b[band_idx] - g_a[band_idx]);
            self.bands[0][band_idx].configure_bandpass(freq, q, gain, sr);
            self.bands[1][band_idx].configure_bandpass(freq, q, gain, sr);
        }
    }
}

impl AudioNode for FormantMorphFilterNode {
    fn name(&self) -> &str {
        "FormantMorphFilterNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
        if let NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => {
                    self.vowel_morph = value.clamp(0.0, 4.0);
                    self.update_coefficients();
                }
                1 => {
                    self.formant_shift = value.clamp(-12.0, 12.0);
                    self.update_coefficients();
                }
                2 => {
                    self.resonance = value.clamp(2.0, 20.0);
                    self.update_coefficients();
                }
                3 => {
                    self.mix = value.clamp(0.0, 1.0);
                }
                _ => {}
            }
        }
    }

    fn process(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if outputs.is_empty() {
            return;
        }
        if inputs.is_empty() {
            for out_ch in outputs.iter_mut() {
                out_ch.fill(0.0);
            }
            return;
        }
        if ctx.sample_rate > 0 && ctx.sample_rate != self.sample_rate {
            self.sample_rate = ctx.sample_rate;
            self.update_coefficients();
        }

        let wet_mix = self.mix.clamp(0.0, 1.0);
        let dry_mix = 1.0 - wet_mix;

        for (ch_idx, out_ch) in outputs.iter_mut().enumerate() {
            let in_ch = inputs.get(ch_idx).copied().unwrap_or(inputs[0]);
            let bank = &mut self.bands[ch_idx.min(1)];
            for (i, dst) in out_ch.iter_mut().enumerate() {
                let dry = in_ch.get(i).copied().unwrap_or(0.0);
                let b0 = bank[0].process_sample(dry);
                let b1 = bank[1].process_sample(dry);
                let b2 = bank[2].process_sample(dry);
                // Klatt alternating-sign parallel sum eliminates deep inter-formant cancellation zeros
                let wet = (b0 - b1 + b2) * 0.58;
                *dst = (dry * dry_mix + wet * wet_mix).clamp(-1.0, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saw_block(len: usize, freq_hz: f32, sample_rate: f32) -> Vec<f32> {
        let mut out = Vec::with_capacity(len);
        let mut phase = 0.0f32;
        let inc = freq_hz / sample_rate;
        for _ in 0..len {
            out.push((phase * 2.0 - 1.0) * 0.5);
            phase = (phase + inc).fract();
        }
        out
    }

    #[test]
    fn test_formant_morph_shapes_spectrum_across_vowels() {
        let sr = 48_000;
        let saw = saw_block(512, 130.81, sr as f32);
        let ctx = ProcessContext::new(sr, 120.0, 0);

        let mut node_a = FormantMorphFilterNode::new(sr);
        node_a.mix = 1.0;
        node_a.handle_event(&NodeEvent::SetParam { id: 0, value: 0.0 }, &ctx);
        let mut out_a = vec![0.0f32; 512];
        node_a.process(&[&saw], &mut [&mut out_a], &ctx);

        let mut node_i = FormantMorphFilterNode::new(sr);
        node_i.mix = 1.0;
        node_i.handle_event(&NodeEvent::SetParam { id: 0, value: 2.0 }, &ctx);
        let mut out_i = vec![0.0f32; 512];
        node_i.process(&[&saw], &mut [&mut out_i], &ctx);

        let peak_a = out_a.iter().fold(0.0f32, |m, &v| m.max(v.abs()));
        let peak_i = out_i.iter().fold(0.0f32, |m, &v| m.max(v.abs()));
        assert!(out_a.iter().all(|v| v.is_finite()));
        assert!(out_i.iter().all(|v| v.is_finite()));
        assert!(
            peak_a > 0.05,
            "Expected audible formant A output, got {peak_a}"
        );
        assert!(
            peak_i > 0.05,
            "Expected audible formant I output, got {peak_i}"
        );

        let diff_rms = (out_a
            .iter()
            .zip(out_i.iter())
            .map(|(&a, &b)| (a - b) * (a - b))
            .sum::<f32>()
            / out_a.len() as f32)
            .sqrt();
        assert!(
            diff_rms > 0.02,
            "Expected measurable spectral morph difference between vowel A and I, got {diff_rms}"
        );
    }

    #[test]
    fn test_formant_morph_param_events_and_stereo() {
        let sr = 44_100;
        let saw_l = saw_block(256, 110.0, sr as f32);
        let saw_r = saw_block(256, 110.5, sr as f32);
        let ctx = ProcessContext::new(sr, 120.0, 0);

        let mut node = FormantMorphFilterNode::new(sr);
        node.handle_event(&NodeEvent::SetParam { id: 0, value: 3.5 }, &ctx);
        node.handle_event(&NodeEvent::SetParam { id: 1, value: 4.0 }, &ctx);
        node.handle_event(&NodeEvent::SetParam { id: 2, value: 14.0 }, &ctx);
        node.handle_event(&NodeEvent::SetParam { id: 3, value: 0.9 }, &ctx);

        let mut out_l = [0.0f32; 256];
        let mut out_r = [0.0f32; 256];
        node.process(&[&saw_l, &saw_r], &mut [&mut out_l, &mut out_r], &ctx);

        assert!(out_l.iter().all(|v| v.is_finite()));
        assert!(out_r.iter().all(|v| v.is_finite()));
        assert!(out_l.iter().any(|&v| v.abs() > 0.05));
        assert!(out_r.iter().any(|&v| v.abs() > 0.05));
    }
}
