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

//! Digital Waveguide physical modeling primitives (Karplus-Strong string synthesis).

use summoner_core::audio::Sample;

/// Maximum delay line length for waveguide (supports down to ~20 Hz at 192 kHz).
pub const MAX_DELAY_SAMPLES: usize = 9600;

/// Karplus-Strong plucked string digital waveguide model. Zero heap allocation in processing.
#[derive(Debug)]
pub struct KarplusStrongString {
    delay_line: [Sample; MAX_DELAY_SAMPLES],
    write_pos: usize,
    delay_length: usize,
    delay_samples_f: f32,
    sample_rate: u32,
    frequency_hz: f32,
    feedback_decay: Sample,
    prev_filter_sample: Sample,
    dc_x1: Sample,
    dc_y1: Sample,
    pluck_counter: u32,
    // Compact spruce/mahogany guitar body biquad pair (A0 air ~105 Hz, T1 top ~205 Hz)
    a0_x1: f32,
    a0_x2: f32,
    a0_y1: f32,
    a0_y2: f32,
    t1_x1: f32,
    t1_x2: f32,
    t1_y1: f32,
    t1_y2: f32,
}

impl KarplusStrongString {
    pub fn new(frequency: f32, sample_rate: u32, feedback_decay: Sample) -> Self {
        let sr = sample_rate.max(8000);
        let freq = frequency.max(20.0);
        let exact = ((sr as f32) / freq - 0.72).clamp(2.0, (MAX_DELAY_SAMPLES - 5) as f32);
        let delay_length = (exact.ceil() as usize).clamp(2, MAX_DELAY_SAMPLES - 2);
        Self {
            delay_line: [0.0; MAX_DELAY_SAMPLES],
            write_pos: 0,
            delay_length,
            delay_samples_f: exact,
            sample_rate: sr,
            frequency_hz: freq,
            feedback_decay: feedback_decay.clamp(0.0, 0.999),
            prev_filter_sample: 0.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
            pluck_counter: 0x9E37_79B9,
            a0_x1: 0.0,
            a0_x2: 0.0,
            a0_y1: 0.0,
            a0_y2: 0.0,
            t1_x1: 0.0,
            t1_x2: 0.0,
            t1_y1: 0.0,
            t1_y2: 0.0,
        }
    }

    /// Set frequency and recompute exact fractional delay length (eliminates tuning drift >400 Hz).
    pub fn set_decay(&mut self, decay: f32) {
        self.feedback_decay = decay.clamp(0.5, 0.999);
    }

    pub fn set_frequency(&mut self, frequency: f32, sample_rate: u32) {
        self.sample_rate = sample_rate.max(8000);
        self.frequency_hz = frequency.max(20.0);
        // Compensate 1-pole loop filter group delay (~0.72 samples)
        let exact = ((self.sample_rate as f32) / self.frequency_hz - 0.72)
            .clamp(2.0, (MAX_DELAY_SAMPLES - 5) as f32);
        self.delay_samples_f = exact;
        self.delay_length = (exact.ceil() as usize).clamp(2, MAX_DELAY_SAMPLES - 2);
    }

    /// Pluck string by filling delay buffer with varied zero-mean lowpass-shaped pick noise + comb.
    pub fn pluck(&mut self, amplitude: Sample) {
        let len = self.delay_length.max(2);
        self.pluck_counter = self
            .pluck_counter
            .wrapping_mul(1664525)
            .wrapping_add(1013904223);
        let mut seed: u32 = self.pluck_counter ^ 0x1234_5678;
        let mut lp = 0.0f32;
        let mut sum = 0.0f32;
        // Pick-position comb offset (~1/6 along string) for authentic guitar soundhole tone
        let beta_off = (len / 6).max(1);
        for (i, slot) in self.delay_line.iter_mut().take(len).enumerate() {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let raw_noise = (((seed >> 16) & 0x7FFF) as f32 / 32768.0) * 2.0 - 1.0;
            // Warm 1-pole lowpass models flesh/tortoiseshell pick width
            lp = 0.74 * lp + 0.26 * raw_noise;
            let phase = (i as f32 / len as f32) * std::f32::consts::TAU;
            let fund = (phase.sin()
                + 0.45 * (2.0 * phase).sin()
                + 0.20 * (3.0 * phase).sin()
                + 0.09 * (4.0 * phase).sin())
                * 0.58;
            let s = (0.58 * fund + 0.42 * lp) * amplitude;
            *slot = s;
            sum += s;
        }
        let mean = sum / len as f32;
        for s in &mut self.delay_line[..len] {
            *s -= mean;
        }
        let mut prev_tail = self.delay_line[len - beta_off];
        for i in 0..len {
            let cur = self.delay_line[i];
            if i < beta_off {
                self.delay_line[i] = 0.75 * cur + 0.25 * prev_tail;
            } else {
                prev_tail = self.delay_line[i - beta_off];
                self.delay_line[i] = 0.80 * cur - 0.20 * prev_tail;
            }
        }
        let mean2 = self.delay_line[..len].iter().sum::<f32>() / len as f32;
        for s in &mut self.delay_line[..len] {
            *s -= mean2;
        }
        // Place write pointer right after the pre-filled period so Hermite read_delay reads the pluck immediately!
        self.write_pos = len % MAX_DELAY_SAMPLES;
        self.prev_filter_sample = self.delay_line[len - 1];
        self.dc_x1 = 0.0;
        self.dc_y1 = 0.0;
    }

    #[inline]
    fn body_biquad(
        x: f32,
        fc: f32,
        q: f32,
        sr: f32,
        state: (&mut f32, &mut f32, &mut f32, &mut f32),
    ) -> f32 {
        let (x1, x2, y1, y2) = state;
        let w0 = std::f32::consts::TAU * (fc / sr).clamp(0.0005, 0.42);
        let alpha = w0.sin() / (2.0 * q);
        let cs = w0.cos();
        let a0 = 1.0 + alpha;
        let b0 = alpha / a0;
        let b2 = -alpha / a0;
        let a1 = (-2.0 * cs) / a0;
        let a2 = (1.0 - alpha) / a0;
        let y = b0 * x + b2 * *x2 - a1 * *y1 - a2 * *y2;
        *x2 = *x1;
        *x1 = x;
        *y2 = *y1;
        *y1 = if y.is_finite() { y } else { 0.0 };
        *y1
    }

    /// Compute next output sample with 4-point Hermite fractional delay & guitar body modes.
    #[inline]
    pub fn process_sample(&mut self) -> Sample {
        let cap = MAX_DELAY_SAMPLES;
        let d = self.delay_samples_f.clamp(2.0, (cap - 5) as f32);
        let int_d = d.floor() as usize;
        let frac = d - d.floor();
        let idx1 = (self.write_pos + cap - int_d) % cap;
        let idx0 = (idx1 + 1) % cap;
        let idx2 = (idx1 + cap - 1) % cap;
        let idx3 = (idx2 + cap - 1) % cap;
        let y0 = self.delay_line[idx0];
        let y1 = self.delay_line[idx1];
        let y2 = self.delay_line[idx2];
        let y3 = self.delay_line[idx3];
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        let delayed = ((c3 * frac + c2) * frac + c1) * frac + y1;

        // Tuned 1-pole IIR damping filter (~4 kHz cutoff) for natural warm nylon/steel decay
        let filtered = 0.58 * delayed + 0.42 * self.prev_filter_sample;
        self.prev_filter_sample = filtered;

        // Pitch-normalized decay so treble strings sustain musically relative to bass
        let norm_decay = self
            .feedback_decay
            .powf((220.0 / self.frequency_hz.max(40.0)).clamp(0.25, 2.5))
            .clamp(0.92, 0.9992);
        // Write directly back without DC blocker in the loop (prevents phase-lead sharpening & >1 Nyquist gain).
        self.delay_line[self.write_pos] = (filtered * norm_decay).clamp(-2.0, 2.0);
        self.write_pos = (self.write_pos + 1) % cap;

        // Apply DC blocker strictly on output path before body modes.
        let dc = filtered - self.dc_x1 + 0.997 * self.dc_y1;
        self.dc_x1 = filtered;
        self.dc_y1 = if dc.is_finite() { dc } else { 0.0 };

        // Parallel A0 (105 Hz Helmholtz air) + T1 (205 Hz spruce top plate) body warmth
        let sr = self.sample_rate as f32;
        let a0 = Self::body_biquad(
            self.dc_y1,
            105.0,
            6.5,
            sr,
            (
                &mut self.a0_x1,
                &mut self.a0_x2,
                &mut self.a0_y1,
                &mut self.a0_y2,
            ),
        );
        let t1 = Self::body_biquad(
            self.dc_y1,
            205.0,
            8.0,
            sr,
            (
                &mut self.t1_x1,
                &mut self.t1_x2,
                &mut self.t1_y1,
                &mut self.t1_y2,
            ),
        );
        (self.dc_y1 * 0.72 + (a0 * 0.45 + t1 * 0.40)).clamp(-1.0, 1.0)
    }
}
