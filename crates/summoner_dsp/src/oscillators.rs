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

//! Atomic oscillator DSP primitives with anti-aliasing and modulation.

use crate::traits::SignalProcessor;
use std::f32::consts::TAU;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

fn poly_blep(t: f32, dt: f32) -> f32 {
    if dt <= 0.0 {
        return 0.0;
    }
    if t < dt {
        let t_norm = t / dt;
        2.0 * t_norm - t_norm * t_norm - 1.0
    } else if t > 1.0 - dt {
        let t_norm = (t - 1.0) / dt;
        t_norm * t_norm + 2.0 * t_norm + 1.0
    } else {
        0.0
    }
}

/// Band-limited sawtooth generator using PolyBLEP.
#[derive(Debug)]
pub struct OscSaw {
    pub frequency: f32,
    pub phase: f32,
    pub amplitude: f32,
    smoothed_amp: f32,
    has_processed: bool,
}

impl OscSaw {
    pub fn new(frequency: f32) -> Self {
        Self {
            frequency,
            phase: 0.0,
            amplitude: 1.0,
            smoothed_amp: 1.0,
            has_processed: false,
        }
    }

    pub fn trigger(&mut self, note: u8, ctx: &ProcessContext) {
        self.frequency = ctx.note_to_hz(note as i32);
    }

    pub fn process_sample(&mut self, sample_rate: u32) -> f32 {
        if sample_rate == 0 {
            return 0.0;
        }
        let dt = self.frequency / sample_rate as f32;
        let naive = 2.0 * self.phase - 1.0;
        let val = naive - poly_blep(self.phase, dt);
        self.phase = (self.phase + dt) % 1.0;
        val
    }
}

impl SignalProcessor for OscSaw {
    fn name(&self) -> &str {
        "OscSaw"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, velocity } => {
                if !self.has_processed {
                    self.smoothed_amp = 0.0;
                }
                self.trigger(note, ctx);
                self.amplitude = velocity;
            }
            NodeEvent::NoteOff { .. } => {
                self.amplitude = 0.0;
                if !self.has_processed {
                    self.smoothed_amp = 0.0;
                }
            }
            NodeEvent::SetParam { id: 0, value } => self.frequency = value,
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process_block(
        &mut self,
        _inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if ctx.sample_rate == 0 || outputs.is_empty() {
            return;
        }

        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
        {
            self.process_block_simd(outputs, ctx);
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            let num_samples = outputs[0].len();
            for i in 0..num_samples {
                let val = self.process_sample(ctx.sample_rate);
                for out_ch in outputs.iter_mut() {
                    if i < out_ch.len() {
                        out_ch[i] = val;
                    }
                }
            }
        }
        if (self.smoothed_amp - self.amplitude).abs() > 1e-6 || self.amplitude != 1.0 {
            let num_samples = outputs[0].len();
            let slew = 1.0 / (0.0035 * ctx.sample_rate.max(8000) as f32);
            for i in 0..num_samples {
                let diff = self.amplitude - self.smoothed_amp;
                if diff.abs() <= slew {
                    self.smoothed_amp = self.amplitude;
                } else {
                    self.smoothed_amp += slew.copysign(diff);
                }
                for out_ch in outputs.iter_mut() {
                    if i < out_ch.len() {
                        out_ch[i] *= self.smoothed_amp;
                    }
                }
            }
        }
        self.has_processed = true;
    }
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn poly_blep_simd(t: wide::f32x4, dt: wide::f32x4) -> wide::f32x4 {
    use wide::CmpGt;
    use wide::CmpLt;
    let zero = wide::f32x4::splat(0.0);
    let one = wide::f32x4::splat(1.0);
    let two = wide::f32x4::splat(2.0);

    let mask1 = t.cmp_lt(dt);
    let t_norm1 = t / dt;
    let val1 = two * t_norm1 - (t_norm1 * t_norm1) - one;

    let mask2 = t.cmp_gt(one - dt);
    let t_norm2 = (t - one) / dt;
    let val2 = (t_norm2 * t_norm2) + (two * t_norm2) + one;

    let res1 = mask1.blend(val1, zero);
    let res2 = mask2.blend(val2, res1);

    let mask0 = dt.cmp_gt(zero);
    mask0.blend(res2, zero)
}

impl OscSaw {
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    pub fn process_block_simd(&mut self, outputs: &mut [&mut [Sample]], ctx: &ProcessContext) {
        use wide::f32x4;
        let num_samples = outputs[0].len();
        let dt = self.frequency / ctx.sample_rate as f32;

        let mut i = 0;
        let offsets = f32x4::new([0.0, 1.0, 2.0, 3.0]);
        let dt_vec = f32x4::splat(dt);
        let phase_inc = offsets * dt_vec;

        while i + 3 < num_samples {
            // Apply mod 1.0 manually to each element (fract equivalent for positive numbers)
            let phases_raw = f32x4::splat(self.phase) + phase_inc;
            let phases_arr = phases_raw.to_array();
            let phases = f32x4::new([
                phases_arr[0] - phases_arr[0].trunc(),
                phases_arr[1] - phases_arr[1].trunc(),
                phases_arr[2] - phases_arr[2].trunc(),
                phases_arr[3] - phases_arr[3].trunc(),
            ]);

            // naive = 2.0 * phases - 1.0;
            let naive = f32x4::splat(2.0) * phases - f32x4::splat(1.0);
            let pb = poly_blep_simd(phases, dt_vec);
            let val = naive - pb;

            let arr = val.to_array();
            for out_ch in outputs.iter_mut() {
                out_ch[i] = arr[0];
                out_ch[i + 1] = arr[1];
                out_ch[i + 2] = arr[2];
                out_ch[i + 3] = arr[3];
            }

            self.phase = (self.phase + dt * 4.0) % 1.0;
            i += 4;
        }

        // remainder
        while i < num_samples {
            let val = self.process_sample(ctx.sample_rate);
            for out_ch in outputs.iter_mut() {
                out_ch[i] = val;
            }
            i += 1;
        }
    }
}

/// Pulse/square wave generator with modulatable pulse width (PWM).
#[derive(Debug)]
pub struct OscPulse {
    pub frequency: f32,
    pub pulse_width: f32,
    pub phase: f32,
    pub amplitude: f32,
    smoothed_amp: f32,
    has_processed: bool,
}

impl OscPulse {
    pub fn new(frequency: f32, pulse_width: f32) -> Self {
        Self {
            frequency,
            pulse_width: pulse_width.clamp(0.01, 0.99),
            phase: 0.0,
            amplitude: 1.0,
            smoothed_amp: 1.0,
            has_processed: false,
        }
    }

    pub fn trigger(&mut self, note: u8, ctx: &ProcessContext) {
        self.frequency = ctx.note_to_hz(note as i32);
    }

    pub fn process_sample(&mut self, sample_rate: u32) -> f32 {
        if sample_rate == 0 {
            return 0.0;
        }
        let dt = self.frequency / sample_rate as f32;
        let naive = if self.phase < self.pulse_width {
            1.0
        } else {
            -1.0
        };
        let val = naive + poly_blep(self.phase, dt)
            - poly_blep((self.phase + 1.0 - self.pulse_width) % 1.0, dt);
        self.phase = (self.phase + dt) % 1.0;
        val
    }
}

impl SignalProcessor for OscPulse {
    fn name(&self) -> &str {
        "OscPulse"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, velocity } => {
                if !self.has_processed {
                    self.smoothed_amp = 0.0;
                }
                self.trigger(note, ctx);
                self.amplitude = velocity;
            }
            NodeEvent::NoteOff { .. } => {
                self.amplitude = 0.0;
                if !self.has_processed {
                    self.smoothed_amp = 0.0;
                }
            }
            NodeEvent::SetParam { id: 0, value } => self.frequency = value,
            NodeEvent::SetParam { id: 1, value } => self.pulse_width = value.clamp(0.01, 0.99),
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process_block(
        &mut self,
        _inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if ctx.sample_rate == 0 || outputs.is_empty() {
            return;
        }

        let num_samples = outputs[0].len();
        let slew = 1.0 / (0.0035 * ctx.sample_rate.max(8000) as f32);
        for i in 0..num_samples {
            let diff = self.amplitude - self.smoothed_amp;
            if diff.abs() <= slew {
                self.smoothed_amp = self.amplitude;
            } else {
                self.smoothed_amp += slew.copysign(diff);
            }
            let val = self.process_sample(ctx.sample_rate) * self.smoothed_amp;
            for out_ch in outputs.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = val;
                }
            }
        }
        self.has_processed = true;
    }
}

/// Pure sine wave generator with Phase Modulation and Linear FM.
#[derive(Debug)]
pub struct OscSine {
    pub frequency: f32,
    pub phase: f32,
    /// Gate/level; open (1.0) by default so a bare oscillator still sounds.
    pub amplitude: f32,
    smoothed_amp: f32,
    has_processed: bool,
}

impl OscSine {
    pub fn new(frequency: f32) -> Self {
        Self {
            frequency,
            phase: 0.0,
            amplitude: 1.0,
            smoothed_amp: 1.0,
            has_processed: false,
        }
    }

    pub fn trigger(&mut self, note: u8, ctx: &ProcessContext) {
        self.frequency = ctx.note_to_hz(note as i32);
    }

    pub fn process_sample(&mut self, sample_rate: u32, pm_offset: f32) -> f32 {
        if sample_rate == 0 {
            return 0.0;
        }
        let dt = (TAU * self.frequency) / sample_rate as f32;
        let val = (self.phase + pm_offset).sin();
        self.phase = (self.phase + dt) % TAU;
        val
    }
}

impl SignalProcessor for OscSine {
    fn name(&self) -> &str {
        "OscSine"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, velocity } => {
                if !self.has_processed {
                    self.smoothed_amp = 0.0;
                }
                self.trigger(note, ctx);
                self.amplitude = velocity;
            }
            NodeEvent::NoteOff { .. } => {
                self.amplitude = 0.0;
                if !self.has_processed {
                    self.smoothed_amp = 0.0;
                }
            }
            NodeEvent::SetParam { id: 0, value } => self.frequency = value,
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process_block(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if ctx.sample_rate == 0 || outputs.is_empty() {
            return;
        }

        let num_samples = outputs[0].len();
        let slew = 1.0 / (0.0035 * ctx.sample_rate.max(8000) as f32);
        for i in 0..num_samples {
            let diff = self.amplitude - self.smoothed_amp;
            if diff.abs() <= slew {
                self.smoothed_amp = self.amplitude;
            } else {
                self.smoothed_amp += slew.copysign(diff);
            }
            let pm_offset = if !inputs.is_empty() && !inputs[0].is_empty() && i < inputs[0].len() {
                inputs[0][i] * TAU
            } else {
                0.0
            };

            let val = self.process_sample(ctx.sample_rate, pm_offset) * self.smoothed_amp;
            for out_ch in outputs.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = val;
                }
            }
        }
        self.has_processed = true;
    }
}

/// Band-limited triangle wave generator.
#[derive(Debug)]
pub struct OscTriangle {
    pub frequency: f32,
    pub phase: f32,
    pub state: f32,
    pub amplitude: f32,
    smoothed_amp: f32,
    has_processed: bool,
}

impl OscTriangle {
    pub fn new(frequency: f32) -> Self {
        Self {
            frequency,
            phase: 0.0,
            state: 0.0,
            amplitude: 1.0,
            smoothed_amp: 1.0,
            has_processed: false,
        }
    }

    pub fn trigger(&mut self, note: u8, ctx: &ProcessContext) {
        self.frequency = ctx.note_to_hz(note as i32);
    }

    pub fn process_sample(&mut self, sample_rate: u32) -> f32 {
        if sample_rate == 0 {
            return 0.0;
        }
        let dt = self.frequency / sample_rate as f32;

        let naive_sq = if self.phase < 0.5 { 1.0 } else { -1.0 };
        let sq = naive_sq + poly_blep(self.phase, dt) - poly_blep((self.phase + 0.5) % 1.0, dt);

        self.state += 4.0 * dt * sq;
        self.state *= 0.999; // leaky integrator

        let val = self.state;
        self.phase = (self.phase + dt) % 1.0;
        val
    }
}

impl SignalProcessor for OscTriangle {
    fn name(&self) -> &str {
        "OscTriangle"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, velocity } => {
                if !self.has_processed {
                    self.smoothed_amp = 0.0;
                }
                self.trigger(note, ctx);
                self.amplitude = velocity;
            }
            NodeEvent::NoteOff { .. } => {
                self.amplitude = 0.0;
                if !self.has_processed {
                    self.smoothed_amp = 0.0;
                }
            }
            NodeEvent::SetParam { id: 0, value } => self.frequency = value,
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process_block(
        &mut self,
        _inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if ctx.sample_rate == 0 || outputs.is_empty() {
            return;
        }

        let num_samples = outputs[0].len();
        let slew = 1.0 / (0.0035 * ctx.sample_rate.max(8000) as f32);
        for i in 0..num_samples {
            let diff = self.amplitude - self.smoothed_amp;
            if diff.abs() <= slew {
                self.smoothed_amp = self.amplitude;
            } else {
                self.smoothed_amp += slew.copysign(diff);
            }
            let val = self.process_sample(ctx.sample_rate) * self.smoothed_amp;
            for out_ch in outputs.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = val;
                }
            }
        }
        self.has_processed = true;
    }
}

/// Noise generator (White, Pink, Brown) using a zero-allocation PRNG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoiseType {
    White,
    Pink,
    Brown,
}

#[derive(Debug)]
pub struct NoiseGen {
    pub noise_type: NoiseType,
    pub gain: f32,
    seed: u64,
    b0: f32,
    b1: f32,
    b2: f32,
    b3: f32,
    b4: f32,
    b5: f32,
    b6: f32,         // Pink noise state
    last_brown: f32, // Brown noise state
}

impl NoiseGen {
    pub fn new(noise_type: NoiseType) -> Self {
        Self {
            noise_type,
            gain: 1.0,
            seed: 0x123456789ABCDEF0,
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
            b3: 0.0,
            b4: 0.0,
            b5: 0.0,
            b6: 0.0,
            last_brown: 0.0,
        }
    }

    fn next_prng(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        // Right-shift 33 leaves 31 bits in [0, 1); map to true zero-mean bipolar [-1, 1).
        let val = (self.seed >> 33) as f32 / 2147483648.0;
        val * 2.0 - 1.0
    }

    pub fn next_sample(&mut self) -> f32 {
        let white = self.next_prng();
        match self.noise_type {
            NoiseType::White => white,
            NoiseType::Pink => {
                self.b0 = 0.99886 * self.b0 + white * 0.0555179;
                self.b1 = 0.99332 * self.b1 + white * 0.0750759;
                self.b2 = 0.96900 * self.b2 + white * 0.153852;
                self.b3 = 0.86650 * self.b3 + white * 0.3104856;
                self.b4 = 0.55000 * self.b4 + white * 0.5329522;
                self.b5 = -0.7616 * self.b5 - white * 0.0168980;
                let pink = self.b0
                    + self.b1
                    + self.b2
                    + self.b3
                    + self.b4
                    + self.b5
                    + self.b6
                    + white * 0.5362;
                self.b6 = white * 0.115926;
                pink * 0.11
            }
            NoiseType::Brown => {
                self.last_brown = (self.last_brown + 0.02 * white) / 1.02;
                self.last_brown * 3.5
            }
        }
    }
}

impl SignalProcessor for NoiseGen {
    fn name(&self) -> &str {
        "NoiseGen"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => {
                    self.noise_type = match value.round() as i32 {
                        1 => NoiseType::Pink,
                        2 => NoiseType::Brown,
                        _ => NoiseType::White,
                    };
                }
                1 => self.gain = value.clamp(0.0, 2.0),
                _ => {}
            }
        }
    }

    fn process_block(
        &mut self,
        _inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if outputs.is_empty() {
            return;
        }
        let num_samples = outputs[0].len();
        let gain = self.gain;
        for i in 0..num_samples {
            let val = self.next_sample() * gain;
            for out_ch in outputs.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = val;
                }
            }
        }
    }
}

pub use crate::oscillators_wavetable::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    fn test_simd_scalar_agreement_osc_saw() {
        use summoner_core::node::ProcessContext;

        let mut osc_simd = OscSaw::new(440.0);
        let mut osc_scalar = OscSaw::new(440.0);

        let ctx = ProcessContext {
            sample_rate: 44100,
            bpm: 120.0,
            frame_position: 0,
            is_playing: true,
            param_bus: None,
            tuning_root_hz: 440.0,
            tuning_edo_divisions: 12,
        };

        let mut outputs_simd = [vec![0.0; 1024]];
        let mut slices_simd: Vec<&mut [f32]> =
            outputs_simd.iter_mut().map(|v| v.as_mut_slice()).collect();
        osc_simd.process_block_simd(&mut slices_simd, &ctx);

        let mut outputs_scalar = [vec![0.0; 1024]];
        let mut i = 0;
        while i < 1024 {
            let val = osc_scalar.process_sample(ctx.sample_rate);
            outputs_scalar[0][i] = val;
            i += 1;
        }

        for i in 0..1024 {
            let diff = (outputs_simd[0][i] - outputs_scalar[0][i]).abs();
            assert!(
                diff < 1e-3,
                "Mismatch at index {}: SIMD {} vs Scalar {} (diff {})",
                i,
                outputs_simd[0][i],
                outputs_scalar[0][i],
                diff
            );
        }
    }

    #[test]
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    fn test_osc_saw_simd_vs_scalar() {
        test_simd_scalar_agreement_osc_saw();
    }

    #[test]
    fn test_osc_wavetable_basic() {
        let sine_table = OscWavetable::default_sine();
        let mut osc = OscWavetable::new(440.0, sine_table);
        let sample = osc.process_sample(44100);
        assert!(sample.abs() <= 1.0);

        let mut output = [vec![0.0f32; 512]];
        let mut slices: Vec<&mut [f32]> = output.iter_mut().map(|v| v.as_mut_slice()).collect();
        let ctx = ProcessContext::new(44100, 120.0, 0);
        osc.process_block(&[], &mut slices, &ctx);
        let rms: f32 = (slices[0].iter().map(|s| s * s).sum::<f32>() / 512.0).sqrt();
        assert!(rms > 0.1, "Wavetable oscillator RMS should be > 0.1");
    }

    #[test]
    fn test_osc_wavetable_morph() {
        let saw_table = OscWavetable::default_saw();
        let square_table = OscWavetable::default_square();

        let mut osc0 =
            OscWavetable::new(440.0, saw_table.clone()).with_table2(square_table.clone(), 0.0);
        let mut osc1 =
            OscWavetable::new(440.0, saw_table.clone()).with_table2(square_table.clone(), 1.0);

        let sample0 = osc0.process_sample(44100);
        let sample1 = osc1.process_sample(44100);
        assert!(
            (sample0 - sample1).abs() > 0.5,
            "Morphing should produce different outputs"
        );
    }

    #[test]
    fn test_step_1261_simd_poly_wavetable_oscillator() {
        let mut synth = SimdPolyWavetableOscillator::new(44100);
        assert_eq!(synth.active_voice_count(), 0);

        // 1. Play 4-note chord (C4, E4, G4, B4) to test SIMD 4-wide batch processing
        synth.note_on(60, 0.8);
        synth.note_on(64, 0.8);
        synth.note_on(67, 0.8);
        synth.note_on(71, 0.8);
        assert_eq!(synth.active_voice_count(), 4);

        let mut block = [vec![0.0f32; 256]];
        let mut slices: Vec<&mut [f32]> = block.iter_mut().map(|v| v.as_mut_slice()).collect();
        let ctx = ProcessContext::new(44100, 120.0, 0);

        synth.process_block(&[], &mut slices, &ctx);

        let energy: f32 = slices[0].iter().map(|s| s * s).sum();
        assert!(
            energy > 1.0,
            "Polyphonic SIMD oscillator block output energy should be non-zero"
        );

        // 2. Test table morphing
        let saw_table = OscWavetable::default_saw();
        let square_table = OscWavetable::default_square();
        let mut morph_synth = SimdPolyWavetableOscillator::new(44100)
            .with_table(saw_table)
            .with_table2(square_table, 0.5);

        morph_synth.note_on(60, 1.0);
        let sample = morph_synth.process_sample();
        assert!(sample.is_finite());

        // 3. Test note_off and envelope release
        synth.note_off(60);
        synth.note_off(64);
        synth.note_off(67);
        synth.note_off(71);

        for _ in 0..10000 {
            synth.process_sample();
        }

        assert_eq!(
            synth.active_voice_count(),
            0,
            "All voices should decay and become inactive after release"
        );
    }

    #[test]
    fn test_osc_saw_pulse_triangle_handle_note_events() {
        use summoner_core::node::NodeEvent;
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let mut saw = OscSaw::new(100.0);
        let mut pulse = OscPulse::new(100.0, 0.5);
        let mut tri = OscTriangle::new(100.0);

        saw.handle_event(
            &NodeEvent::NoteOn {
                note: 69,
                velocity: 0.5,
            },
            &ctx,
        );
        pulse.handle_event(
            &NodeEvent::NoteOn {
                note: 69,
                velocity: 0.5,
            },
            &ctx,
        );
        tri.handle_event(
            &NodeEvent::NoteOn {
                note: 69,
                velocity: 0.5,
            },
            &ctx,
        );
        assert!((saw.frequency - 440.0).abs() < 1e-3);
        assert!((pulse.frequency - 440.0).abs() < 1e-3);
        assert!((tri.frequency - 440.0).abs() < 1e-3);

        saw.handle_event(&NodeEvent::NoteOff { note: 69 }, &ctx);
        pulse.handle_event(&NodeEvent::NoteOff { note: 69 }, &ctx);
        tri.handle_event(&NodeEvent::NoteOff { note: 69 }, &ctx);

        // Allow 3.5 ms (168 samples @ 48kHz) anti-click release slew to settle cleanly to 0.0
        let mut buf = [0.0f32; 512];
        saw.process_block(&[], &mut [&mut buf[..]], &ctx);
        assert!(buf[256..].iter().all(|&s| s == 0.0));
        pulse.process_block(&[], &mut [&mut buf[..]], &ctx);
        assert!(buf[256..].iter().all(|&s| s == 0.0));
        tri.process_block(&[], &mut [&mut buf[..]], &ctx);
        assert!(buf[256..].iter().all(|&s| s == 0.0));
    }

    #[test]
    fn test_set_param_ignores_nan_and_inf() {
        use summoner_core::node::NodeEvent;
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let mut saw = OscSaw::new(440.0);
        saw.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::NAN,
            },
            &ctx,
        );
        saw.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::INFINITY,
            },
            &ctx,
        );
        saw.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::NEG_INFINITY,
            },
            &ctx,
        );
        assert_eq!(saw.frequency, 440.0);
    }
}
