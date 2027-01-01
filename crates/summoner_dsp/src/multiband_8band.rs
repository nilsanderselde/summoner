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

//! 8-band true-stereo Linkwitz-Riley (LR4) multiband compressor with integrated
//! Maximizer / True-Peak Limiter output stage. Zero heap allocation in the audio thread.

use crate::traits::SignalProcessor;
use crate::true_peak_limiter::TruePeakLimiter;
use std::f32::consts::PI;
use summoner_core::audio::Sample;
use summoner_core::node::{NodeEvent, ProcessContext};

/// Number of frequency bands in the multiband compressor.
pub const NUM_BANDS: usize = 8;

/// Number of crossover split points between adjacent bands.
pub const NUM_CROSSOVERS: usize = NUM_BANDS - 1;

/// Default Linkwitz-Riley 4th-order crossover frequencies (Hz).
pub const DEFAULT_CROSSOVERS_HZ: [f32; NUM_CROSSOVERS] =
    [65.0, 140.0, 320.0, 750.0, 1800.0, 4200.0, 9500.0];

/// Parameter IDs for global controls.
pub const PARAM_DRIVE_DB: u32 = 0;
pub const PARAM_CEILING_DB: u32 = 1;
pub const PARAM_LIMITER_RELEASE_MS: u32 = 2;
pub const PARAM_MAXIMIZER_ENABLED: u32 = 3;
pub const PARAM_MIX: u32 = 4;
pub const PARAM_OUTPUT_GAIN_DB: u32 = 5;

/// Base offset for per-band parameters: `PARAM_BAND_BASE + band * 6 + field`.
/// Fields: 0=threshold_db, 1=ratio, 2=attack_ms, 3=release_ms, 4=makeup_db, 5=bypass.
pub const PARAM_BAND_BASE: u32 = 10;

/// Base offset for crossover frequencies: `PARAM_CROSSOVER_BASE + idx` (idx in 0..7).
pub const PARAM_CROSSOVER_BASE: u32 = 100;

/// One 2nd-order Butterworth biquad section (Direct Form II Transposed, zero-alloc).
#[derive(Debug, Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn set_lowpass(&mut self, freq_hz: f32, sample_rate: f32) {
        let f = freq_hz.clamp(15.0, (sample_rate * 0.45).max(20.0));
        let omega = 2.0 * PI * f / sample_rate;
        let sin_w = omega.sin();
        let cos_w = omega.cos();
        let q = std::f32::consts::FRAC_1_SQRT_2; // Butterworth Q = 0.7071
        let alpha = sin_w / (2.0 * q);
        let a0_inv = 1.0 / (1.0 + alpha);
        self.b0 = ((1.0 - cos_w) * 0.5) * a0_inv;
        self.b1 = (1.0 - cos_w) * a0_inv;
        self.b2 = self.b0;
        self.a1 = (-2.0 * cos_w) * a0_inv;
        self.a2 = (1.0 - alpha) * a0_inv;
    }

    fn set_highpass(&mut self, freq_hz: f32, sample_rate: f32) {
        let f = freq_hz.clamp(15.0, (sample_rate * 0.45).max(20.0));
        let omega = 2.0 * PI * f / sample_rate;
        let sin_w = omega.sin();
        let cos_w = omega.cos();
        let q = std::f32::consts::FRAC_1_SQRT_2;
        let alpha = sin_w / (2.0 * q);
        let a0_inv = 1.0 / (1.0 + alpha);
        self.b0 = ((1.0 + cos_w) * 0.5) * a0_inv;
        self.b1 = -(1.0 + cos_w) * a0_inv;
        self.b2 = self.b0;
        self.a1 = (-2.0 * cos_w) * a0_inv;
        self.a2 = (1.0 - alpha) * a0_inv;
    }

    #[inline(always)]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }

    fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }
}

/// Stereo Linkwitz-Riley 4th-order (24 dB/oct) LP/HP crossover splitter.
#[derive(Debug, Clone, Copy, Default)]
struct Lr4StereoSplit {
    lp1_l: Biquad,
    lp2_l: Biquad,
    hp1_l: Biquad,
    hp2_l: Biquad,
    lp1_r: Biquad,
    lp2_r: Biquad,
    hp1_r: Biquad,
    hp2_r: Biquad,
}

impl Lr4StereoSplit {
    fn update(&mut self, freq_hz: f32, sample_rate: f32) {
        self.lp1_l.set_lowpass(freq_hz, sample_rate);
        self.lp2_l.set_lowpass(freq_hz, sample_rate);
        self.hp1_l.set_highpass(freq_hz, sample_rate);
        self.hp2_l.set_highpass(freq_hz, sample_rate);
        self.lp1_r.set_lowpass(freq_hz, sample_rate);
        self.lp2_r.set_lowpass(freq_hz, sample_rate);
        self.hp1_r.set_highpass(freq_hz, sample_rate);
        self.hp2_r.set_highpass(freq_hz, sample_rate);
    }

    #[inline(always)]
    fn process(&mut self, in_l: f32, in_r: f32) -> ((f32, f32), (f32, f32)) {
        let lo_l = self.lp2_l.process(self.lp1_l.process(in_l));
        let hi_l = self.hp2_l.process(self.hp1_l.process(in_l));
        let lo_r = self.lp2_r.process(self.lp1_r.process(in_r));
        let hi_r = self.hp2_r.process(self.hp1_r.process(in_r));
        ((lo_l, lo_r), (hi_l, hi_r))
    }

    fn reset(&mut self) {
        self.lp1_l.reset();
        self.lp2_l.reset();
        self.hp1_l.reset();
        self.hp2_l.reset();
        self.lp1_r.reset();
        self.lp2_r.reset();
        self.hp1_r.reset();
        self.hp2_r.reset();
    }
}

/// Parameters and runtime envelope state for one compression band.
#[derive(Debug, Clone, Copy)]
pub struct BandCompressor {
    pub threshold_db: f32,
    pub ratio: f32,
    pub knee_db: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub makeup_db: f32,
    pub bypass: bool,
    env_sq: f32,
    gain_lin: f32,
    pub current_gr_db: f32,
    cached_coeff_key: (u32, u32, u32),
    cached_atk_c: f32,
    cached_rel_c: f32,
    cached_makeup_key: u32,
    cached_makeup_lin: f32,
}

impl BandCompressor {
    pub const fn new(
        threshold_db: f32,
        ratio: f32,
        knee_db: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup_db: f32,
    ) -> Self {
        Self {
            threshold_db,
            ratio,
            knee_db,
            attack_ms,
            release_ms,
            makeup_db,
            bypass: false,
            env_sq: 0.0,
            gain_lin: 1.0,
            current_gr_db: 0.0,
            cached_coeff_key: (u32::MAX, 0, 0),
            cached_atk_c: 0.0,
            cached_rel_c: 0.0,
            cached_makeup_key: u32::MAX,
            cached_makeup_lin: 1.0,
        }
    }

    fn reset(&mut self) {
        self.env_sq = 0.0;
        self.gain_lin = 1.0;
        self.current_gr_db = 0.0;
    }

    #[inline(always)]
    fn process_stereo(&mut self, in_l: f32, in_r: f32, sample_rate: f32) -> (f32, f32) {
        if self.bypass {
            self.current_gr_db = 0.0;
            return (in_l, in_r);
        }

        // Stereo-linked RMS power envelope (attack/release exponentials cached per exact params)
        let inst_sq = 0.5 * (in_l * in_l + in_r * in_r);
        let coeff_key = (
            self.attack_ms.to_bits(),
            self.release_ms.to_bits(),
            sample_rate.to_bits(),
        );
        let (atk_c, rel_c) = if coeff_key == self.cached_coeff_key {
            (self.cached_atk_c, self.cached_rel_c)
        } else {
            let a = (-1.0 / (self.attack_ms.max(0.2) * 0.001 * sample_rate)).exp();
            let r = (-1.0 / (self.release_ms.max(2.0) * 0.001 * sample_rate)).exp();
            self.cached_coeff_key = coeff_key;
            self.cached_atk_c = a;
            self.cached_rel_c = r;
            (a, r)
        };
        let coeff = if inst_sq > self.env_sq { atk_c } else { rel_c };
        self.env_sq = coeff * self.env_sq + (1.0 - coeff) * inst_sq;

        let level_db = if self.env_sq > 1e-12 {
            10.0 * self.env_sq.log10()
        } else {
            -120.0
        };

        // Soft-knee gain computer
        let ratio = self.ratio.max(1.0);
        let slope = 1.0 - 1.0 / ratio;
        let half_k = self.knee_db.max(0.0) * 0.5;
        let over = level_db - self.threshold_db;

        let gr_db = if half_k > 0.0 && over > -half_k && over < half_k {
            let x = over + half_k;
            -(slope * x * x) / (2.0 * self.knee_db)
        } else if over >= half_k {
            -slope * over
        } else {
            0.0
        };

        let target_lin = if gr_db == 0.0 {
            let mk_key = self.makeup_db.to_bits();
            if mk_key == self.cached_makeup_key {
                self.cached_makeup_lin
            } else {
                let lin = 10.0f32.powf(self.makeup_db / 20.0);
                self.cached_makeup_key = mk_key;
                self.cached_makeup_lin = lin;
                lin
            }
        } else {
            10.0f32.powf((gr_db + self.makeup_db) / 20.0)
        };
        // Smooth linear gain step to prevent zipper noise
        let g_smooth = if target_lin < self.gain_lin {
            0.08
        } else {
            0.02
        };
        self.gain_lin += (target_lin - self.gain_lin) * g_smooth;
        self.current_gr_db = gr_db;

        (in_l * self.gain_lin, in_r * self.gain_lin)
    }
}

/// 8-band true-stereo LR4 multiband compressor with integrated Maximizer / True-Peak Limiter.
#[derive(Debug)]
pub struct MultibandCompressor8Node {
    pub crossovers_hz: [f32; NUM_CROSSOVERS],
    pub bands: [BandCompressor; NUM_BANDS],
    pub maximizer_enabled: bool,
    pub drive_db: f32,
    pub mix: f32,
    pub output_gain_db: f32,
    pub limiter: TruePeakLimiter,
    splits: [Lr4StereoSplit; NUM_CROSSOVERS],
    cached_sample_rate: u32,
}

impl MultibandCompressor8Node {
    /// Create a mastering-ready 8-band multiband compressor with integrated True-Peak Maximizer.
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        let bands = [
            BandCompressor::new(-24.0, 3.5, 4.0, 18.0, 140.0, 0.5), // Sub (<65 Hz)
            BandCompressor::new(-22.0, 3.2, 4.0, 12.0, 110.0, 0.8), // Low Bass (65-140 Hz)
            BandCompressor::new(-21.0, 2.8, 4.0, 10.0, 95.0, 0.5),  // Low-Mid (140-320 Hz)
            BandCompressor::new(-22.0, 2.6, 4.0, 8.0, 85.0, 0.4),   // Mid (320-750 Hz)
            BandCompressor::new(-21.0, 3.0, 4.0, 6.0, 75.0, 0.6),   // Upper-Mid (750-1.8 kHz)
            BandCompressor::new(-23.0, 3.2, 4.0, 4.0, 65.0, 0.4),   // Presence (1.8-4.2 kHz)
            BandCompressor::new(-24.0, 3.0, 4.0, 3.0, 55.0, 0.5),   // Brilliance (4.2-9.5 kHz)
            BandCompressor::new(-26.0, 2.5, 4.0, 2.0, 50.0, 0.6),   // Air (>9.5 kHz)
        ];

        let mut node = Self {
            crossovers_hz: DEFAULT_CROSSOVERS_HZ,
            bands,
            maximizer_enabled: true,
            drive_db: 0.0,
            mix: 1.0,
            output_gain_db: 0.0,
            limiter: TruePeakLimiter::new(-0.3, -0.3, 1.5, 50.0, 64),
            splits: [Lr4StereoSplit::default(); NUM_CROSSOVERS],
            cached_sample_rate: sr,
        };
        node.recalc_crossovers(sr);
        node
    }

    fn recalc_crossovers(&mut self, sample_rate: u32) {
        let sr_f = sample_rate.max(8000) as f32;
        for i in 0..NUM_CROSSOVERS {
            self.splits[i].update(self.crossovers_hz[i], sr_f);
        }
        self.cached_sample_rate = sample_rate.max(8000);
    }

    /// Update a crossover frequency (Hz), keeping monotonic ordering across split points.
    pub fn set_crossover(&mut self, idx: usize, hz: f32) {
        if idx >= NUM_CROSSOVERS {
            return;
        }
        let min_hz = if idx == 0 {
            20.0
        } else {
            self.crossovers_hz[idx - 1] + 5.0
        };
        let max_hz = if idx + 1 >= NUM_CROSSOVERS {
            (self.cached_sample_rate as f32 * 0.45).max(min_hz + 5.0)
        } else {
            (self.crossovers_hz[idx + 1] - 5.0).max(min_hz)
        };
        self.crossovers_hz[idx] = hz.clamp(min_hz, max_hz);
        self.splits[idx].update(self.crossovers_hz[idx], self.cached_sample_rate as f32);
    }

    /// Reset all filter states, compressor envelopes, and limiter buffers.
    pub fn reset(&mut self) {
        for s in &mut self.splits {
            s.reset();
        }
        for b in &mut self.bands {
            b.reset();
        }
        self.limiter.reset();
    }

    /// Set a parameter by ID (used by `NodeEvent::SetParam` and automation).
    pub fn set_param(&mut self, param_id: u32, value: f32) {
        if !value.is_finite() {
            return;
        }
        match param_id {
            PARAM_DRIVE_DB => self.drive_db = value.clamp(-12.0, 24.0),
            PARAM_CEILING_DB => {
                let c = value.clamp(-12.0, 0.0);
                self.limiter.ceiling_db = c;
                self.limiter.threshold_db = c;
            }
            PARAM_LIMITER_RELEASE_MS => self.limiter.release_ms = value.clamp(5.0, 500.0),
            PARAM_MAXIMIZER_ENABLED => self.maximizer_enabled = value >= 0.5,
            PARAM_MIX => self.mix = value.clamp(0.0, 1.0),
            PARAM_OUTPUT_GAIN_DB => self.output_gain_db = value.clamp(-24.0, 12.0),
            id if (PARAM_BAND_BASE..PARAM_BAND_BASE + (NUM_BANDS as u32) * 6).contains(&id) => {
                let rel = id - PARAM_BAND_BASE;
                let band_idx = (rel / 6) as usize;
                let field = rel % 6;
                let b = &mut self.bands[band_idx];
                match field {
                    0 => b.threshold_db = value.clamp(-60.0, 0.0),
                    1 => b.ratio = value.clamp(1.0, 20.0),
                    2 => b.attack_ms = value.clamp(0.5, 200.0),
                    3 => b.release_ms = value.clamp(5.0, 1000.0),
                    4 => b.makeup_db = value.clamp(-12.0, 24.0),
                    _ => b.bypass = value >= 0.5,
                }
            }
            id if (PARAM_CROSSOVER_BASE..PARAM_CROSSOVER_BASE + NUM_CROSSOVERS as u32)
                .contains(&id) =>
            {
                self.set_crossover((id - PARAM_CROSSOVER_BASE) as usize, value);
            }
            _ => {}
        }
    }

    /// Process a single stereo sample pair with zero heap allocations.
    #[inline]
    pub fn process_stereo_sample(&mut self, in_l: f32, in_r: f32, sample_rate: u32) -> (f32, f32) {
        let sr = sample_rate.max(8000);
        let sr_f = sr as f32;

        // Serial LR4 cascade splits input into 8 phase-coherent stereo bands
        let mut rem_l = in_l;
        let mut rem_r = in_r;
        let mut wet_l = 0.0f32;
        let mut wet_r = 0.0f32;

        for i in 0..NUM_CROSSOVERS {
            let ((lo_l, lo_r), (hi_l, hi_r)) = self.splits[i].process(rem_l, rem_r);
            let (c_l, c_r) = self.bands[i].process_stereo(lo_l, lo_r, sr_f);
            wet_l += c_l;
            wet_r += c_r;
            rem_l = hi_l;
            rem_r = hi_r;
        }
        // Top band (Air)
        let (c_l, c_r) = self.bands[NUM_CROSSOVERS].process_stereo(rem_l, rem_r, sr_f);
        wet_l += c_l;
        wet_r += c_r;

        // Parallel dry/wet mix
        let m = self.mix;
        let mut out_l = in_l * (1.0 - m) + wet_l * m;
        let mut out_r = in_r * (1.0 - m) + wet_r * m;

        // Optional output trim before maximizer
        if self.output_gain_db.abs() > 1e-4 {
            let g = 10.0f32.powf(self.output_gain_db / 20.0);
            out_l *= g;
            out_r *= g;
        }

        // Integrated Maximizer / True-Peak Lookahead Limiter
        if self.maximizer_enabled {
            let drive_lin = 10.0f32.powf(self.drive_db / 20.0);
            let (lim_l, lim_r) =
                self.limiter
                    .process_stereo_sample(out_l * drive_lin, out_r * drive_lin, sr);
            (lim_l, lim_r)
        } else {
            (out_l, out_r)
        }
    }
}

impl Default for MultibandCompressor8Node {
    fn default() -> Self {
        Self::new(48000)
    }
}

impl SignalProcessor for MultibandCompressor8Node {
    fn name(&self) -> &str {
        "MultibandCompressor8Node"
    }

    fn process_block(
        &mut self,
        input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if input.is_empty() || output.is_empty() {
            return;
        }
        let sr = ctx.sample_rate.max(8000);
        if sr != self.cached_sample_rate {
            self.recalc_crossovers(sr);
        }

        let num_samples = input[0].len().min(output[0].len());
        let has_stereo_in = input.len() >= 2;
        let has_stereo_out = output.len() >= 2;

        for i in 0..num_samples {
            let in_l = input[0][i];
            let in_r = if has_stereo_in { input[1][i] } else { in_l };
            let (out_l, out_r) = self.process_stereo_sample(in_l, in_r, sr);
            output[0][i] = out_l;
            if has_stereo_out {
                output[1][i] = out_r;
            }
        }
    }

    fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
        if let NodeEvent::SetParam { id, value, .. } = event {
            self.set_param(*id, *value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_ctx(sr: u32) -> ProcessContext {
        ProcessContext {
            sample_rate: sr,
            bpm: 120.0,
            frame_position: 0,
            is_playing: true,
            param_bus: None,
            tuning_root_hz: 440.0,
            tuning_edo_divisions: 12,
        }
    }

    #[test]
    fn test_8band_audible_output_and_no_nan() {
        let sr = 48000u32;
        let mut node = MultibandCompressor8Node::new(sr);
        let n = 4096usize;
        let mut in_l = vec![0.0f32; n];
        let mut in_r = vec![0.0f32; n];
        for i in 0..n {
            let t = i as f32 / sr as f32;
            // Multi-band test signal: sub + mid + air
            let s = 0.25 * (2.0 * PI * 45.0 * t).sin()
                + 0.25 * (2.0 * PI * 500.0 * t).sin()
                + 0.25 * (2.0 * PI * 12000.0 * t).sin();
            in_l[i] = s;
            in_r[i] = s * 0.9;
        }
        let mut out_l = vec![0.0f32; n];
        let mut out_r = vec![0.0f32; n];
        node.process_block(
            &[&in_l, &in_r],
            &mut [&mut out_l, &mut out_r],
            &test_ctx(sr),
        );

        let energy: f32 = out_l.iter().map(|s| s * s).sum();
        assert!(energy > 1.0, "expected audible output energy, got {energy}");
        assert!(out_l.iter().all(|s| s.is_finite()));
        assert!(out_r.iter().all(|s| s.is_finite()));
    }

    #[test]
    fn test_8band_independent_band_compression() {
        let sr = 48000u32;
        let mut node = MultibandCompressor8Node::new(sr);
        node.maximizer_enabled = false;
        // Squash only Band 0 (Sub <65 Hz) hard
        node.set_param(PARAM_BAND_BASE, -30.0); // threshold
        node.set_param(PARAM_BAND_BASE + 1, 10.0); // ratio
        node.set_param(PARAM_BAND_BASE + 4, 0.0); // makeup

        let n = 4096usize;
        let in_sub: Vec<f32> = (0..n)
            .map(|i| 0.5 * (2.0 * PI * 40.0 * i as f32 / sr as f32).sin())
            .collect();
        let mut out_l = vec![0.0f32; n];
        let mut out_r = vec![0.0f32; n];
        node.process_block(
            &[&in_sub, &in_sub],
            &mut [&mut out_l, &mut out_r],
            &test_ctx(sr),
        );
        assert!(
            node.bands[0].current_gr_db < -6.0,
            "expected heavy GR on Sub band, got {}",
            node.bands[0].current_gr_db
        );
        assert!(
            node.bands[7].current_gr_db.abs() < 0.5,
            "expected negligible GR on Air band, got {}",
            node.bands[7].current_gr_db
        );
    }

    #[test]
    fn test_8band_maximizer_boosts_loudness_and_respects_ceiling() {
        let sr = 48000u32;
        let mut node = MultibandCompressor8Node::new(sr);
        node.set_param(PARAM_DRIVE_DB, 9.0);
        node.set_param(PARAM_CEILING_DB, -0.5);
        node.set_param(PARAM_MAXIMIZER_ENABLED, 1.0);
        let ceiling_lin = 10.0f32.powf(-0.5 / 20.0);

        let n = 4096usize;
        let mut in_buf = vec![0.0f32; n];
        for (i, sample) in in_buf.iter_mut().enumerate().take(n) {
            let t = i as f32 / sr as f32;
            *sample = 0.6 * (2.0 * PI * 220.0 * t).sin();
            if i % 512 == 0 {
                *sample = 0.95; // sharp transient spike
            }
        }
        let mut out_l = vec![0.0f32; n];
        let mut out_r = vec![0.0f32; n];
        node.process_block(
            &[&in_buf, &in_buf],
            &mut [&mut out_l, &mut out_r],
            &test_ctx(sr),
        );

        let max_abs = out_l
            .iter()
            .chain(out_r.iter())
            .fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(
            max_abs <= ceiling_lin + 1e-3,
            "output peak {max_abs} exceeded ceiling {ceiling_lin}"
        );
        assert!(
            node.limiter.max_gr_db < -3.0,
            "expected limiter to engage on +9 dB drive, got max_gr_db={}",
            node.limiter.max_gr_db
        );
    }

    #[test]
    fn test_8band_crossover_monotonic_clamping() {
        let mut node = MultibandCompressor8Node::new(48000);
        node.set_crossover(2, 9999.0); // must clamp below crossover[3] (750 Hz)
        assert!(node.crossovers_hz[2] < node.crossovers_hz[3]);
    }
}
