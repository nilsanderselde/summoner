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

//! Atomic filter DSP primitives (Moog Ladder, State Variable Filter, Comb Filter).

use crate::traits::SignalProcessor;
use std::f32::consts::PI;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

/// 4-pole (24dB/octave) true-stereo Moog-style nonlinear ladder filter.
#[derive(Debug, Clone)]
pub struct FilterLadder {
    pub cutoff: f32,
    pub resonance: f32,
    stage: [f32; 4],
    stage_tanh: [f32; 3],
    stage_r: [f32; 4],
    stage_tanh_r: [f32; 3],
}

impl FilterLadder {
    pub fn new(cutoff: f32, resonance: f32) -> Self {
        Self {
            cutoff,
            resonance: resonance.clamp(0.0, 4.0),
            stage: [0.0; 4],
            stage_tanh: [0.0; 3],
            stage_r: [0.0; 4],
            stage_tanh_r: [0.0; 3],
        }
    }

    #[inline]
    fn step_channel(
        input: f32,
        cutoff: f32,
        resonance: f32,
        sample_rate: u32,
        stage: &mut [f32; 4],
        stage_tanh: &mut [f32; 3],
    ) -> f32 {
        if sample_rate == 0 {
            return 0.0;
        }
        let input = if input.is_finite() {
            input.clamp(-100.0, 100.0)
        } else {
            0.0
        };
        if !stage[0].is_finite() {
            *stage = [0.0; 4];
            *stage_tanh = [0.0; 3];
        }
        let cutoff_norm = (cutoff / sample_rate as f32).clamp(0.0001, 0.49);
        let f = (PI * cutoff_norm).sin();
        let res_input = input - 4.0 * resonance * stage[3];
        let input_tanh = res_input.tanh();
        stage[0] += f * (input_tanh - stage_tanh[0]);
        stage_tanh[0] = stage[0].tanh();
        stage[1] += f * (stage_tanh[0] - stage_tanh[1]);
        stage_tanh[1] = stage[1].tanh();
        stage[2] += f * (stage_tanh[1] - stage_tanh[2]);
        stage_tanh[2] = stage[2].tanh();
        stage[3] += f * (stage_tanh[2] - stage[3].tanh());
        if !stage[3].is_finite() {
            *stage = [0.0; 4];
            *stage_tanh = [0.0; 3];
            0.0
        } else {
            stage[3]
        }
    }

    pub fn process_sample(&mut self, input: f32, sample_rate: u32) -> f32 {
        Self::step_channel(
            input,
            self.cutoff,
            self.resonance,
            sample_rate,
            &mut self.stage,
            &mut self.stage_tanh,
        )
    }

    /// Process right stereo channel with independent 4-pole ladder state.
    pub fn process_sample_r(&mut self, input: f32, sample_rate: u32) -> f32 {
        Self::step_channel(
            input,
            self.cutoff,
            self.resonance,
            sample_rate,
            &mut self.stage_r,
            &mut self.stage_tanh_r,
        )
    }

    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    pub fn process_block_simd(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if ctx.sample_rate == 0 || outputs.is_empty() {
            return;
        }
        let num_samples = outputs[0].len();
        let in_l = if !inputs.is_empty() && !inputs[0].is_empty() {
            inputs[0]
        } else {
            &[]
        };
        let in_r = if inputs.len() > 1 && !inputs[1].is_empty() {
            inputs[1]
        } else {
            in_l
        };

        for i in 0..num_samples {
            let l = if i < in_l.len() { in_l[i] } else { 0.0 };
            let r = if i < in_r.len() { in_r[i] } else { l };
            let out_l = self.process_sample(l, ctx.sample_rate);
            let out_r = self.process_sample_r(r, ctx.sample_rate);
            if i < outputs[0].len() {
                outputs[0][i] = out_l;
            }
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = out_r;
            }
            for out_ch in outputs.iter_mut().skip(2) {
                if i < out_ch.len() {
                    out_ch[i] = out_l;
                }
            }
        }
    }
}

impl SignalProcessor for FilterLadder {
    fn name(&self) -> &str {
        "FilterLadder"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::SetParam { id: 0, value } => {
                self.cutoff = value.clamp(20.0, 20000.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.resonance = value.clamp(0.0, 4.0);
            }
            _ => {}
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

        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
        {
            self.process_block_simd(inputs, outputs, ctx);
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            let num_samples = outputs[0].len();
            for i in 0..num_samples {
                let in_l = if !inputs.is_empty() && !inputs[0].is_empty() && i < inputs[0].len() {
                    inputs[0][i]
                } else {
                    0.0
                };
                let in_r = if inputs.len() > 1 && !inputs[1].is_empty() && i < inputs[1].len() {
                    inputs[1][i]
                } else {
                    in_l
                };

                let out_l = self.process_sample(in_l, ctx.sample_rate);
                let out_r = self.process_sample_r(in_r, ctx.sample_rate);
                if i < outputs[0].len() {
                    outputs[0][i] = out_l;
                }
                if outputs.len() > 1 && i < outputs[1].len() {
                    outputs[1][i] = out_r;
                }
                for out_ch in outputs.iter_mut().skip(2) {
                    if i < out_ch.len() {
                        out_ch[i] = out_l;
                    }
                }
            }
        }
    }
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[inline(always)]
pub fn tanh_simd8(x: wide::f32x8) -> wide::f32x8 {
    use wide::{CmpGt, CmpLt};
    let x2 = x * x;
    let x4 = x2 * x2;
    let num = x * (wide::f32x8::splat(945.0) + wide::f32x8::splat(105.0) * x2 + x4);
    let den =
        wide::f32x8::splat(945.0) + wide::f32x8::splat(420.0) * x2 + wide::f32x8::splat(15.0) * x4;
    let approx = num / den;
    let one = wide::f32x8::splat(1.0);
    let neg_one = wide::f32x8::splat(-1.0);
    let clamped_pos = x.cmp_gt(wide::f32x8::splat(4.0)).blend(one, approx);
    x.cmp_lt(wide::f32x8::splat(-4.0))
        .blend(neg_one, clamped_pos)
}

/// 8-lane SIMD 4-pole Moog Ladder Filter for high-capacity polyphonic voice processing.
#[derive(Debug, Clone)]
pub struct FilterLadder8 {
    pub cutoff: wide::f32x8,
    pub resonance: wide::f32x8,
    pub stage: [wide::f32x8; 4],
    pub stage_tanh: [wide::f32x8; 3],
}

impl FilterLadder8 {
    pub fn new(cutoff: wide::f32x8, resonance: wide::f32x8) -> Self {
        Self {
            cutoff,
            resonance,
            stage: [wide::f32x8::splat(0.0); 4],
            stage_tanh: [wide::f32x8::splat(0.0); 3],
        }
    }

    pub fn from_scalars(cutoffs: [f32; 8], resonances: [f32; 8]) -> Self {
        Self::new(wide::f32x8::new(cutoffs), wide::f32x8::new(resonances))
    }

    pub fn reset(&mut self) {
        self.stage = [wide::f32x8::splat(0.0); 4];
        self.stage_tanh = [wide::f32x8::splat(0.0); 3];
    }

    #[inline(always)]
    pub fn process_sample(&mut self, input: wide::f32x8, sample_rate: u32) -> wide::f32x8 {
        if sample_rate == 0 {
            return wide::f32x8::splat(0.0);
        }

        let sr = sample_rate as f32;
        let cut_norm = (self.cutoff / wide::f32x8::splat(sr))
            .min(wide::f32x8::splat(0.49))
            .max(wide::f32x8::splat(0.0001));

        let cut_arr = cut_norm.to_array();
        let f_arr = [
            (PI * cut_arr[0]).sin(),
            (PI * cut_arr[1]).sin(),
            (PI * cut_arr[2]).sin(),
            (PI * cut_arr[3]).sin(),
            (PI * cut_arr[4]).sin(),
            (PI * cut_arr[5]).sin(),
            (PI * cut_arr[6]).sin(),
            (PI * cut_arr[7]).sin(),
        ];
        let f = wide::f32x8::new(f_arr);
        let k = self.resonance;

        let res_input = input - wide::f32x8::splat(4.0) * k * self.stage[3];
        let input_tanh = tanh_simd8(res_input);

        self.stage[0] += f * (input_tanh - self.stage_tanh[0]);
        self.stage_tanh[0] = tanh_simd8(self.stage[0]);

        self.stage[1] += f * (self.stage_tanh[0] - self.stage_tanh[1]);
        self.stage_tanh[1] = tanh_simd8(self.stage[1]);

        self.stage[2] += f * (self.stage_tanh[1] - self.stage_tanh[2]);
        self.stage_tanh[2] = tanh_simd8(self.stage[2]);

        self.stage[3] += f * (self.stage_tanh[2] - tanh_simd8(self.stage[3]));

        self.stage[3]
    }

    /// Process a block of 8-wide SIMD samples.
    pub fn process_block(
        &mut self,
        inputs: &[wide::f32x8],
        outputs: &mut [wide::f32x8],
        sample_rate: u32,
    ) {
        let len = inputs.len().min(outputs.len());
        for i in 0..len {
            outputs[i] = self.process_sample(inputs[i], sample_rate);
        }
    }
}

/// Helper function to process 128 polyphonic voice filters (16x 8-wide SIMD filter banks).
pub fn process_filter_ladder_poly_128(
    voices: &mut [FilterLadder8; 16],
    inputs: &[wide::f32x8; 16],
    sample_rate: u32,
    outputs: &mut [wide::f32x8; 16],
) {
    for v in 0..16 {
        outputs[v] = voices[v].process_sample(inputs[v], sample_rate);
    }
}

/// State Variable Filter (SVF) outputting Lowpass, Highpass, and Bandpass.
#[derive(Debug)]
pub struct FilterSVF {
    pub cutoff: f32,
    pub resonance: f32,
    ic1eq: f32,
    ic2eq: f32,
}

impl FilterSVF {
    pub fn new(cutoff: f32, resonance: f32) -> Self {
        Self {
            cutoff,
            resonance: resonance.max(0.1),
            ic1eq: 0.0,
            ic2eq: 0.0,
        }
    }

    pub fn process_sample(&mut self, input: f32, sample_rate: u32) -> (f32, f32, f32) {
        if sample_rate == 0 {
            return (0.0, 0.0, 0.0);
        }

        let input = if input.is_finite() {
            input.clamp(-100.0, 100.0)
        } else {
            0.0
        };
        if !self.ic1eq.is_finite() {
            self.ic1eq = 0.0;
        }
        if !self.ic2eq.is_finite() {
            self.ic2eq = 0.0;
        }

        let g = (PI * (self.cutoff / sample_rate as f32).clamp(0.0001, 0.49)).tan();
        let k = 1.0 / self.resonance;

        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;

        let v3 = input - self.ic2eq;
        let v1 = a1 * self.ic1eq + a2 * v3;
        let v2 = self.ic2eq + a2 * self.ic1eq + a3 * v3;

        self.ic1eq = 2.0 * v1 - self.ic1eq;
        self.ic2eq = 2.0 * v2 - self.ic2eq;

        let lowpass = if v2.is_finite() { v2 } else { 0.0 };
        let bandpass = if v1.is_finite() { v1 } else { 0.0 };
        let highpass = if (input - k * v1 - v2).is_finite() {
            input - k * v1 - v2
        } else {
            0.0
        };

        (lowpass, highpass, bandpass)
    }
}

impl SignalProcessor for FilterSVF {
    fn name(&self) -> &str {
        "FilterSVF"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::SetParam { id: 0, value } => {
                self.cutoff = value.clamp(20.0, 20000.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.resonance = value.max(0.1);
            }
            _ => {}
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

        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
        {
            self.process_block_simd(inputs, outputs, ctx);
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            let num_samples = outputs[0].len();
            for i in 0..num_samples {
                let in_sample =
                    if !inputs.is_empty() && !inputs[0].is_empty() && i < inputs[0].len() {
                        inputs[0][i]
                    } else {
                        0.0
                    };

                let (lp, hp, bp) = self.process_sample(in_sample, ctx.sample_rate);
                if !outputs.is_empty() && i < outputs[0].len() {
                    outputs[0][i] = lp;
                }
                if outputs.len() > 1 && i < outputs[1].len() {
                    outputs[1][i] = hp;
                }
                if outputs.len() > 2 && i < outputs[2].len() {
                    outputs[2][i] = bp;
                }
            }
        }
    }
}

impl FilterSVF {
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    pub fn process_block_simd(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        use wide::f32x4;
        let num_samples = outputs[0].len();
        let in_buf = if !inputs.is_empty() && !inputs[0].is_empty() {
            inputs[0]
        } else {
            &[]
        };

        let mut i = 0;

        while i + 3 < num_samples {
            let x0 = if i < in_buf.len() { in_buf[i] } else { 0.0 };
            let x1 = if i + 1 < in_buf.len() {
                in_buf[i + 1]
            } else {
                0.0
            };
            let x2 = if i + 2 < in_buf.len() {
                in_buf[i + 2]
            } else {
                0.0
            };
            let x3 = if i + 3 < in_buf.len() {
                in_buf[i + 3]
            } else {
                0.0
            };

            let (lp0, hp0, bp0) = self.process_sample(x0, ctx.sample_rate);
            let (lp1, hp1, bp1) = self.process_sample(x1, ctx.sample_rate);
            let (lp2, hp2, bp2) = self.process_sample(x2, ctx.sample_rate);
            let (lp3, hp3, bp3) = self.process_sample(x3, ctx.sample_rate);

            let lp = f32x4::new([lp0, lp1, lp2, lp3]);
            let hp = f32x4::new([hp0, hp1, hp2, hp3]);
            let bp = f32x4::new([bp0, bp1, bp2, bp3]);

            let lp_arr = lp.to_array();
            let hp_arr = hp.to_array();
            let bp_arr = bp.to_array();

            if !outputs.is_empty() && i + 3 < outputs[0].len() {
                outputs[0][i] = lp_arr[0];
                outputs[0][i + 1] = lp_arr[1];
                outputs[0][i + 2] = lp_arr[2];
                outputs[0][i + 3] = lp_arr[3];
            }
            if outputs.len() > 1 && i + 3 < outputs[1].len() {
                outputs[1][i] = hp_arr[0];
                outputs[1][i + 1] = hp_arr[1];
                outputs[1][i + 2] = hp_arr[2];
                outputs[1][i + 3] = hp_arr[3];
            }
            if outputs.len() > 2 && i + 3 < outputs[2].len() {
                outputs[2][i] = bp_arr[0];
                outputs[2][i + 1] = bp_arr[1];
                outputs[2][i + 2] = bp_arr[2];
                outputs[2][i + 3] = bp_arr[3];
            }

            i += 4;
        }

        while i < num_samples {
            let in_sample = if i < in_buf.len() { in_buf[i] } else { 0.0 };
            let (lp, hp, bp) = self.process_sample(in_sample, ctx.sample_rate);
            if !outputs.is_empty() && i < outputs[0].len() {
                outputs[0][i] = lp;
            }
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = hp;
            }
            if outputs.len() > 2 && i < outputs[2].len() {
                outputs[2][i] = bp;
            }
            i += 1;
        }
    }
}

const COMB_BUF_LEN: usize = 4800; // Down to 20 Hz at 96 kHz

/// True-stereo tuned delay line with feedback (Comb Filter) for physical modeling synthesis.
#[derive(Debug)]
pub struct FilterComb {
    pub frequency: f32,
    pub feedback: f32,
    buffer: Box<[f32]>,
    buffer_r: Box<[f32]>,
    write_pos: usize,
    write_pos_r: usize,
}

impl FilterComb {
    pub fn new(frequency: f32, feedback: f32) -> Self {
        Self {
            frequency: frequency.max(20.0),
            feedback: feedback.clamp(-0.999, 0.999),
            buffer: vec![0.0; COMB_BUF_LEN].into_boxed_slice(),
            buffer_r: vec![0.0; COMB_BUF_LEN].into_boxed_slice(),
            write_pos: 0,
            write_pos_r: 0,
        }
    }

    #[inline]
    fn step_comb(
        input: f32,
        frequency: f32,
        feedback: f32,
        sample_rate: u32,
        buffer: &mut [f32],
        write_pos: &mut usize,
    ) -> f32 {
        if sample_rate == 0 {
            return input;
        }
        let buf_f = COMB_BUF_LEN as f32;
        let delay_samples = (sample_rate as f32 / frequency).clamp(1.0, buf_f - 1.0);
        let read_pos = (*write_pos as f32 + buf_f - delay_samples) % buf_f;

        let read_idx = read_pos.floor() as usize;
        let frac = read_pos % 1.0;
        let next_idx = (read_idx + 1) % COMB_BUF_LEN;

        let delayed = buffer[read_idx] * (1.0 - frac) + buffer[next_idx] * frac;
        let output = (input + delayed * feedback).clamp(-4.0, 4.0);

        buffer[*write_pos] = output;
        *write_pos = (*write_pos + 1) % COMB_BUF_LEN;

        output
    }

    pub fn process_sample(&mut self, input: f32, sample_rate: u32) -> f32 {
        Self::step_comb(
            input,
            self.frequency,
            self.feedback,
            sample_rate,
            &mut self.buffer,
            &mut self.write_pos,
        )
    }

    /// Process right stereo channel with independent comb delay line.
    pub fn process_sample_r(&mut self, input: f32, sample_rate: u32) -> f32 {
        Self::step_comb(
            input,
            self.frequency,
            self.feedback,
            sample_rate,
            &mut self.buffer_r,
            &mut self.write_pos_r,
        )
    }
}

impl SignalProcessor for FilterComb {
    fn name(&self) -> &str {
        "FilterComb"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::SetParam { id: 0, value } => {
                self.frequency = value.max(20.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.feedback = value.clamp(-0.999, 0.999);
            }
            _ => {}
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
        for i in 0..num_samples {
            let in_l = if !inputs.is_empty() && !inputs[0].is_empty() && i < inputs[0].len() {
                inputs[0][i]
            } else {
                0.0
            };
            let in_r = if inputs.len() > 1 && !inputs[1].is_empty() && i < inputs[1].len() {
                inputs[1][i]
            } else {
                in_l
            };

            let out_l = self.process_sample(in_l, ctx.sample_rate);
            let out_r = self.process_sample_r(in_r, ctx.sample_rate);
            if i < outputs[0].len() {
                outputs[0][i] = out_l;
            }
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = out_r;
            }
            for out_ch in outputs.iter_mut().skip(2) {
                if i < out_ch.len() {
                    out_ch[i] = out_l;
                }
            }
        }
    }
}

/// DC Blocking filter (y[n] = x[n] - x[n-1] + R * y[n-1], with R = 0.995).
#[derive(Debug, Clone)]
pub struct DcBlockFilter {
    x1: f32,
    y1: f32,
    pub r: f32,
}

impl Default for DcBlockFilter {
    fn default() -> Self {
        Self {
            x1: 0.0,
            y1: 0.0,
            r: 0.995,
        }
    }
}

impl DcBlockFilter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        let y = input - self.x1 + self.r * self.y1;
        self.x1 = input;
        self.y1 = if y.is_finite() { y } else { 0.0 };
        self.y1
    }

    pub fn process_buffer(&mut self, buffer: &mut [f32]) {
        for sample in buffer.iter_mut() {
            *sample = self.process_sample(*sample);
        }
    }
}

/// 1st order High-Pass (Low-Cut) filter.
#[derive(Debug, Clone)]
pub struct LowCutFilter {
    pub cutoff_hz: f32,
    x1: f32,
    y1: f32,
}

impl LowCutFilter {
    pub fn new(cutoff_hz: f32) -> Self {
        Self {
            cutoff_hz,
            x1: 0.0,
            y1: 0.0,
        }
    }

    pub fn process_sample(&mut self, input: f32, sample_rate: u32) -> f32 {
        if sample_rate == 0 {
            return input;
        }
        let dt = 1.0 / sample_rate as f32;
        let rc = 1.0 / (2.0 * std::f32::consts::PI * self.cutoff_hz.max(1.0));
        let alpha = rc / (rc + dt);
        let y = alpha * (self.y1 + input - self.x1);
        self.x1 = input;
        self.y1 = if y.is_finite() { y } else { 0.0 };
        self.y1
    }
}

/// 1st order Low-Pass (High-Cut) filter.
#[derive(Debug, Clone)]
pub struct HighCutFilter {
    pub cutoff_hz: f32,
    y1: f32,
}

impl HighCutFilter {
    pub fn new(cutoff_hz: f32) -> Self {
        Self { cutoff_hz, y1: 0.0 }
    }

    pub fn process_sample(&mut self, input: f32, sample_rate: u32) -> f32 {
        if sample_rate == 0 {
            return input;
        }
        let dt = 1.0 / sample_rate as f32;
        let rc = 1.0 / (2.0 * std::f32::consts::PI * self.cutoff_hz.max(1.0));
        let alpha = dt / (rc + dt);
        let y = self.y1 + alpha * (input - self.y1);
        self.y1 = if y.is_finite() { y } else { 0.0 };
        self.y1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    fn test_simd_scalar_agreement_filter_svf() {
        let mut filter_simd = FilterSVF::new(1000.0, 0.707);
        let mut filter_scalar = FilterSVF::new(1000.0, 0.707);

        let ctx = ProcessContext {
            sample_rate: 44100,
            bpm: 120.0,
            frame_position: 0,
            is_playing: true,
            param_bus: None,
            tuning_root_hz: 440.0,
            tuning_edo_divisions: 12,
        };

        let input_signal: Vec<f32> = (0..256).map(|i| (i as f32 * 0.1).sin()).collect();
        let input_slice = input_signal.as_slice();

        let mut simd_out_lp = vec![0.0f32; 256];
        let mut simd_out_hp = vec![0.0f32; 256];
        let mut simd_out_bp = vec![0.0f32; 256];
        let mut simd_outputs: Vec<&mut [f32]> = vec![
            simd_out_lp.as_mut_slice(),
            simd_out_hp.as_mut_slice(),
            simd_out_bp.as_mut_slice(),
        ];

        filter_simd.process_block_simd(&[input_slice], &mut simd_outputs, &ctx);

        let mut scalar_out_lp = vec![0.0f32; 256];
        let mut scalar_out_hp = vec![0.0f32; 256];
        let mut scalar_out_bp = vec![0.0f32; 256];

        for i in 0..256 {
            let (lp, hp, bp) = filter_scalar.process_sample(input_signal[i], ctx.sample_rate);
            scalar_out_lp[i] = lp;
            scalar_out_hp[i] = hp;
            scalar_out_bp[i] = bp;
        }

        for i in 0..256 {
            let diff_lp = (simd_out_lp[i] - scalar_out_lp[i]).abs();
            assert!(
                diff_lp < 1e-4,
                "FilterSVF LP mismatch at {}: SIMD {} vs Scalar {}",
                i,
                simd_out_lp[i],
                scalar_out_lp[i]
            );
        }
    }

    #[test]
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    fn test_filter_ladder8_simd_agreement() {
        let cutoffs = [
            500.0, 1000.0, 1500.0, 2000.0, 2500.0, 3000.0, 4000.0, 8000.0,
        ];
        let resonances = [0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 3.8];

        let mut simd8 = FilterLadder8::from_scalars(cutoffs, resonances);
        let mut scalars: Vec<FilterLadder> = (0..8)
            .map(|i| FilterLadder::new(cutoffs[i], resonances[i]))
            .collect();

        let sample_rate = 44100;
        for n in 0..512 {
            let in_val = (n as f32 * 0.05).sin();
            let in_simd = wide::f32x8::splat(in_val);
            let out_simd = simd8.process_sample(in_simd, sample_rate).to_array();

            for ch in 0..8 {
                let out_scalar = scalars[ch].process_sample(in_val, sample_rate);
                let diff = (out_simd[ch] - out_scalar).abs();
                assert!(
                    diff < 0.015,
                    "FilterLadder8 mismatch at sample {} lane {}: SIMD {} vs Scalar {} (diff {})",
                    n,
                    ch,
                    out_simd[ch],
                    out_scalar,
                    diff
                );
            }
        }
    }

    #[test]
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    fn test_filter_ladder_poly_128_voices() {
        let mut voices: [FilterLadder8; 16] = std::array::from_fn(|i| {
            let base_cutoff = 200.0 + (i as f32 * 100.0);
            let cutoffs = std::array::from_fn(|lane| base_cutoff + (lane as f32 * 20.0));
            let resonances = std::array::from_fn(|lane| 0.5 + (lane as f32 * 0.3));
            FilterLadder8::from_scalars(cutoffs, resonances)
        });

        let mut inputs = [wide::f32x8::splat(0.0); 16];
        let mut outputs = [wide::f32x8::splat(0.0); 16];
        let sample_rate = 48000;

        for block in 0..128 {
            for (v, input) in inputs.iter_mut().enumerate() {
                let val = ((block * 16 + v) as f32 * 0.03).sin();
                *input = wide::f32x8::splat(val);
            }
            process_filter_ladder_poly_128(&mut voices, &inputs, sample_rate, &mut outputs);

            for out_vec in &outputs {
                let arr = out_vec.to_array();
                for &sample in &arr {
                    assert!(
                        sample.is_finite(),
                        "128-voice polyphonic output must be finite"
                    );
                    assert!(
                        (-5.0..=5.0).contains(&sample),
                        "128-voice polyphonic output bounded"
                    );
                }
            }
        }
    }

    #[test]
    fn test_ladder_and_comb_preserve_stereo_separation() {
        let ctx = ProcessContext::new(96000, 120.0, 0);
        let in_l: Vec<f32> = (0..512).map(|i| (i as f32 * 0.08).sin() * 0.6).collect();
        let in_r = vec![0.0f32; 512];
        let mut out_l = vec![0.0f32; 512];
        let mut out_r = vec![0.0f32; 512];

        let mut ladder = FilterLadder::new(1200.0, 1.5);
        ladder.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().any(|v| v.abs() > 0.05));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));

        let mut comb = FilterComb::new(25.0, 0.7);
        let mut imp_l = vec![0.0f32; 4200];
        let imp_r = vec![0.0f32; 4200];
        imp_l[0] = 1.0;
        let mut c_out_l = vec![0.0f32; 4200];
        let mut c_out_r = vec![0.0f32; 4200];
        comb.process_block(&[&imp_l, &imp_r], &mut [&mut c_out_l, &mut c_out_r], &ctx);
        // 25 Hz at 96 kHz = 3840 samples (> old 2048 cap!)
        assert!(c_out_l[3840].abs() > 0.5);
        assert!(c_out_r.iter().all(|v| v.abs() < 1e-6));
    }
}
