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
    feedback_decay: Sample,
    prev_filter_sample: Sample,
    dc_x1: Sample,
    dc_y1: Sample,
}

impl KarplusStrongString {
    pub fn new(frequency: f32, sample_rate: u32, feedback_decay: Sample) -> Self {
        let delay_length = ((sample_rate as f32) / frequency.max(10.0)).round() as usize;
        let delay_length = delay_length.clamp(2, MAX_DELAY_SAMPLES - 1);
        Self {
            delay_line: [0.0; MAX_DELAY_SAMPLES],
            write_pos: 0,
            delay_length,
            feedback_decay: feedback_decay.clamp(0.0, 0.999),
            prev_filter_sample: 0.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
        }
    }

    /// Set frequency and recompute delay length.
    pub fn set_frequency(&mut self, frequency: f32, sample_rate: u32) {
        let length = ((sample_rate as f32) / frequency.max(10.0)).round() as usize;
        self.delay_length = length.clamp(2, MAX_DELAY_SAMPLES - 1);
    }

    /// Pluck string by filling delay buffer with zero-mean lowpass-shaped pick excitation + comb.
    pub fn pluck(&mut self, amplitude: Sample) {
        let len = self.delay_length.max(2);
        let mut seed: u32 = 0x12345678;
        let mut lp = 0.0f32;
        let mut sum = 0.0f32;
        // Pick-position comb offset (~1/6 along string) for realistic acoustic body
        let beta_off = (len / 6).max(1);
        for (i, slot) in self.delay_line.iter_mut().take(len).enumerate() {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let raw_noise = (((seed >> 16) & 0x7FFF) as f32 / 32768.0) * 2.0 - 1.0;
            // Warm 1-pole lowpass on pick noise kills >6 kHz aliasing fizz
            lp = 0.78 * lp + 0.22 * raw_noise;
            let phase = (i as f32 / len as f32) * std::f32::consts::TAU;
            let fund =
                (phase.sin() + 0.42 * (2.0 * phase).sin() + 0.18 * (3.0 * phase).sin()) * 0.65;
            let s = (0.72 * fund + 0.28 * lp) * amplitude;
            *slot = s;
            sum += s;
        }
        // Gentle pluck-position shaping and zero-mean normalization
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
        self.write_pos = 0;
        self.prev_filter_sample = self.delay_line[len - 1];
        self.dc_x1 = 0.0;
        self.dc_y1 = 0.0;
    }

    /// Compute next output sample from string waveguide model.
    #[inline]
    pub fn process_sample(&mut self) -> Sample {
        let delayed = self.delay_line[self.write_pos];

        // Tuned 1-pole IIR damping filter (~4 kHz cutoff) for natural warm decay
        let filtered = 0.58 * delayed + 0.42 * self.prev_filter_sample;
        self.prev_filter_sample = filtered;

        // DC blocker inside the feedback loop so positive offsets never accumulate
        let dc = filtered - self.dc_x1 + 0.995 * self.dc_y1;
        self.dc_x1 = filtered;
        self.dc_y1 = dc;

        let new_sample = dc * self.feedback_decay;
        self.delay_line[self.write_pos] = new_sample;
        self.write_pos = (self.write_pos + 1) % self.delay_length;

        // Return filtered/DC-blocked sample rather than raw unfiltered buffer fizz
        dc
    }
}
