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

//! Algorithmic Schroeder-Moorer Reverb processor with comb & all-pass filter network.

use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

const BASE_SAMPLE_RATE: f32 = 44100.0;
const MAX_SR_SCALE: usize = 4; // Supports up to ~176.4 kHz / 192 kHz cleanly without realloc
const COMB_TUNINGS: [usize; 4] = [1116, 1277, 1422, 1617];
const ALLPASS_TUNINGS: [usize; 2] = [556, 341];
const STEREO_SPREAD: usize = 23;
const COMB_TUNINGS_R: [usize; 4] = [
    COMB_TUNINGS[0] + STEREO_SPREAD,
    COMB_TUNINGS[1] + STEREO_SPREAD,
    COMB_TUNINGS[2] + STEREO_SPREAD,
    COMB_TUNINGS[3] + STEREO_SPREAD,
];
const ALLPASS_TUNINGS_R: [usize; 2] = [
    ALLPASS_TUNINGS[0] + STEREO_SPREAD,
    ALLPASS_TUNINGS[1] + STEREO_SPREAD,
];
const MAX_COMB_LEN: usize = 1618 * MAX_SR_SCALE;
const MAX_COMB_LEN_R: usize = 1641 * MAX_SR_SCALE;
const MAX_AP_LEN: usize = 557 * MAX_SR_SCALE;
const MAX_AP_LEN_R: usize = 580 * MAX_SR_SCALE;

fn scaled_len(base: usize, sr: u32, max_len: usize) -> usize {
    let ratio = (sr.max(8000) as f32) / BASE_SAMPLE_RATE;
    ((base as f32 * ratio).round() as usize).clamp(1, max_len)
}

/// True-stereo Schroeder-Moorer Reverb processor (4 parallel comb + 2 series all-pass per channel),
/// with sample-rate-scaled delay lines up to 192 kHz and zero-allocation `SetParam` automation.
#[derive(Debug)]
pub struct EffectReverb {
    pub room_size: f32,
    pub damping: f32,
    pub mix: f32,
    active_sr: u32,
    comb_lengths: [usize; 4],
    comb_lengths_r: [usize; 4],
    allpass_lengths: [usize; 2],
    allpass_lengths_r: [usize; 2],
    dc_coeff: f32,
    comb_buffers: Box<[f32]>,
    comb_pos: [usize; 4],
    comb_damp: [f32; 4],
    allpass_buffers: Box<[f32]>,
    allpass_pos: [usize; 2],
    comb_buffers_r: Box<[f32]>,
    comb_pos_r: [usize; 4],
    comb_damp_r: [f32; 4],
    allpass_buffers_r: Box<[f32]>,
    allpass_pos_r: [usize; 2],
    dc_x1_l: f32,
    dc_y1_l: f32,
    dc_x1_r: f32,
    dc_y1_r: f32,
}

impl EffectReverb {
    pub fn new(room_size: f32, mix: f32) -> Self {
        Self::new_with_rate(room_size, mix, 44100)
    }

    pub fn new_with_rate(room_size: f32, mix: f32, sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        let mut node = Self {
            room_size: room_size.clamp(0.0, 0.98),
            damping: 0.2,
            mix: mix.clamp(0.0, 1.0),
            active_sr: 0,
            comb_lengths: COMB_TUNINGS,
            comb_lengths_r: COMB_TUNINGS_R,
            allpass_lengths: ALLPASS_TUNINGS,
            allpass_lengths_r: ALLPASS_TUNINGS_R,
            dc_coeff: 0.997,
            comb_buffers: vec![0.0; MAX_COMB_LEN * 4].into_boxed_slice(),
            comb_pos: [0; 4],
            comb_damp: [0.0; 4],
            allpass_buffers: vec![0.0; MAX_AP_LEN * 2].into_boxed_slice(),
            allpass_pos: [0; 2],
            comb_buffers_r: vec![0.0; MAX_COMB_LEN_R * 4].into_boxed_slice(),
            comb_pos_r: [0; 4],
            comb_damp_r: [0.0; 4],
            allpass_buffers_r: vec![0.0; MAX_AP_LEN_R * 2].into_boxed_slice(),
            allpass_pos_r: [0; 2],
            dc_x1_l: 0.0,
            dc_y1_l: 0.0,
            dc_x1_r: 0.0,
            dc_y1_r: 0.0,
        };
        node.sync_sample_rate(sr);
        node
    }

    #[inline]
    fn sync_sample_rate(&mut self, sr: u32) {
        let sr = sr.max(8000);
        if self.active_sr == sr {
            return;
        }
        self.active_sr = sr;
        for c in 0..4 {
            self.comb_lengths[c] = scaled_len(COMB_TUNINGS[c], sr, MAX_COMB_LEN);
            self.comb_lengths_r[c] = scaled_len(COMB_TUNINGS_R[c], sr, MAX_COMB_LEN_R);
            self.comb_pos[c] %= self.comb_lengths[c];
            self.comb_pos_r[c] %= self.comb_lengths_r[c];
        }
        for a in 0..2 {
            self.allpass_lengths[a] = scaled_len(ALLPASS_TUNINGS[a], sr, MAX_AP_LEN);
            self.allpass_lengths_r[a] = scaled_len(ALLPASS_TUNINGS_R[a], sr, MAX_AP_LEN_R);
            self.allpass_pos[a] %= self.allpass_lengths[a];
            self.allpass_pos_r[a] %= self.allpass_lengths_r[a];
        }
        // Matches 0.997 (~21 Hz DC blocker) at 44.1 kHz and preserves cutoff across rates
        self.dc_coeff = if sr == 44100 {
            0.997
        } else {
            (-std::f32::consts::TAU * 21.1 / sr as f32).exp()
        };
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        let mut comb_sum = 0.0f32;
        let feedback = 0.7 + 0.28 * self.room_size;

        for c in 0..4 {
            let buf_len = self.comb_lengths[c];
            let base = c * MAX_COMB_LEN;
            let pos = self.comb_pos[c];
            let delayed = self.comb_buffers[base + pos];

            self.comb_damp[c] += self.damping * (delayed - self.comb_damp[c]);
            self.comb_buffers[base + pos] = input + self.comb_damp[c] * feedback;

            self.comb_pos[c] = (pos + 1) % buf_len;
            comb_sum += delayed;
        }

        let mut ap_out = comb_sum * 0.25;
        for a in 0..2 {
            let buf_len = self.allpass_lengths[a];
            let base = a * MAX_AP_LEN;
            let pos = self.allpass_pos[a];
            let delayed = self.allpass_buffers[base + pos];

            let new_val = ap_out + delayed * 0.5;
            self.allpass_buffers[base + pos] = new_val;
            ap_out = delayed - new_val * 0.5;

            self.allpass_pos[a] = (pos + 1) % buf_len;
        }

        input * (1.0 - self.mix) + ap_out * self.mix
    }

    /// Process a stereo frame preserving dry L/R imaging with decorrelated stereo wet reflections.
    #[inline]
    pub fn process_stereo_sample(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        // Highpass wet input (~21 Hz) so high-room-size comb banks never amplify sub-10 Hz DC offsets.
        let dc_c = self.dc_coeff;
        let raw_w_l = in_l * 0.85 + in_r * 0.15;
        let raw_w_r = in_r * 0.85 + in_l * 0.15;
        let wet_in_l = raw_w_l - self.dc_x1_l + dc_c * self.dc_y1_l;
        self.dc_x1_l = raw_w_l;
        self.dc_y1_l = if wet_in_l.is_finite() { wet_in_l } else { 0.0 };
        let wet_in_r = raw_w_r - self.dc_x1_r + dc_c * self.dc_y1_r;
        self.dc_x1_r = raw_w_r;
        self.dc_y1_r = if wet_in_r.is_finite() { wet_in_r } else { 0.0 };
        let wet_in_l = self.dc_y1_l;
        let wet_in_r = self.dc_y1_r;
        let feedback = 0.7 + 0.28 * self.room_size;

        let mut comb_sum_l = 0.0f32;
        for c in 0..4 {
            let buf_len = self.comb_lengths[c];
            let base = c * MAX_COMB_LEN;
            let pos = self.comb_pos[c];
            let delayed = self.comb_buffers[base + pos];
            self.comb_damp[c] += self.damping * (delayed - self.comb_damp[c]);
            self.comb_buffers[base + pos] = wet_in_l + self.comb_damp[c] * feedback;
            self.comb_pos[c] = (pos + 1) % buf_len;
            comb_sum_l += delayed;
        }
        let mut ap_l = comb_sum_l * 0.25;
        for a in 0..2 {
            let buf_len = self.allpass_lengths[a];
            let base = a * MAX_AP_LEN;
            let pos = self.allpass_pos[a];
            let delayed = self.allpass_buffers[base + pos];
            let new_val = ap_l + delayed * 0.5;
            self.allpass_buffers[base + pos] = new_val;
            ap_l = delayed - new_val * 0.5;
            self.allpass_pos[a] = (pos + 1) % buf_len;
        }

        let mut comb_sum_r = 0.0f32;
        for c in 0..4 {
            let buf_len = self.comb_lengths_r[c];
            let base = c * MAX_COMB_LEN_R;
            let pos = self.comb_pos_r[c];
            let delayed = self.comb_buffers_r[base + pos];
            self.comb_damp_r[c] += self.damping * (delayed - self.comb_damp_r[c]);
            self.comb_buffers_r[base + pos] = wet_in_r + self.comb_damp_r[c] * feedback;
            self.comb_pos_r[c] = (pos + 1) % buf_len;
            comb_sum_r += delayed;
        }
        let mut ap_r = comb_sum_r * 0.25;
        for a in 0..2 {
            let buf_len = self.allpass_lengths_r[a];
            let base = a * MAX_AP_LEN_R;
            let pos = self.allpass_pos_r[a];
            let delayed = self.allpass_buffers_r[base + pos];
            let new_val = ap_r + delayed * 0.5;
            self.allpass_buffers_r[base + pos] = new_val;
            ap_r = delayed - new_val * 0.5;
            self.allpass_pos_r[a] = (pos + 1) % buf_len;
        }

        let dry = 1.0 - self.mix;
        (in_l * dry + ap_l * self.mix, in_r * dry + ap_r * self.mix)
    }
}

impl Default for EffectReverb {
    fn default() -> Self {
        Self::new(0.7, 0.3)
    }
}

impl SignalProcessor for EffectReverb {
    fn name(&self) -> &str {
        "EffectReverb"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.room_size = value.clamp(0.0, 0.98),
                1 => self.damping = value.clamp(0.0, 0.99),
                2 => self.mix = value.clamp(0.0, 1.0),
                _ => {}
            }
        }
    }

    fn process_block(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if outputs.is_empty() {
            return;
        }
        if ctx.sample_rate > 0 {
            self.sync_sample_rate(ctx.sample_rate);
        }

        let num_samples = outputs[0].len();
        if outputs.len() >= 2 {
            for i in 0..num_samples {
                let in_l = inputs
                    .first()
                    .and_then(|c| c.get(i).copied())
                    .unwrap_or(0.0);
                let in_r = inputs
                    .get(1)
                    .or_else(|| inputs.first())
                    .and_then(|c| c.get(i).copied())
                    .unwrap_or(0.0);
                let (out_l, out_r) = self.process_stereo_sample(in_l, in_r);
                if i < outputs[0].len() {
                    outputs[0][i] = out_l;
                }
                if i < outputs[1].len() {
                    outputs[1][i] = out_r;
                }
                for out_ch in outputs.iter_mut().skip(2) {
                    if i < out_ch.len() {
                        out_ch[i] = 0.5 * (out_l + out_r);
                    }
                }
            }
        } else {
            for i in 0..num_samples {
                let in_sample = inputs
                    .first()
                    .and_then(|c| c.get(i).copied())
                    .unwrap_or(0.0);
                let rev_out = self.process_sample(in_sample);
                if i < outputs[0].len() {
                    outputs[0][i] = rev_out;
                }
            }
        }
    }
}

/// True-stereo Convolution Reverb processor using custom impulse response samples.
#[derive(Debug)]
pub struct ConvolutionReverbNode {
    pub ir_samples: Vec<f32>,
    pub mix: f32,
    history: Vec<f32>,
    history_r: Vec<f32>,
    head: usize,
}

impl ConvolutionReverbNode {
    pub fn new(ir_samples: Vec<f32>, mix: f32) -> Self {
        let len = ir_samples.len().max(1);
        Self {
            ir_samples,
            mix: mix.clamp(0.0, 1.0),
            history: vec![0.0; len],
            history_r: vec![0.0; len],
            head: 0,
        }
    }

    /// Generate a deterministic, ear-safe ~42 ms early-reflection + hall tail impulse response.
    pub fn default_hall_ir(sample_rate: u32) -> Vec<f32> {
        let len = (sample_rate.max(8000) as usize / 24).clamp(256, 2048);
        let mut ir = vec![0.0f32; len];
        let mut state: u32 = 0x517C_C1B7;
        for (k, sample) in ir.iter_mut().enumerate() {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let white = ((state >> 9) as f32 / ((1u32 << 23) as f32)) * 2.0 - 1.0;
            let t = k as f32 / len as f32;
            let env = (-t * 5.2).exp();
            *sample = white * env * 0.25;
        }
        // Distinct early reflections for realistic chamber depth.
        for &(frac, gain) in &[(0.04, 0.34), (0.09, -0.26), (0.17, 0.21), (0.29, -0.15)] {
            let idx = ((len as f32 * frac) as usize).min(len - 1);
            ir[idx] += gain;
        }
        ir[0] = 0.55;
        // Energy-normalize tail (excluding direct tap) so RMS stays ear-safe.
        let energy: f32 = ir.iter().map(|s| s * s).sum();
        if energy > 1.0 {
            let scale = 1.0 / energy.sqrt();
            for s in &mut ir {
                *s *= scale;
            }
        }
        ir
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        self.process_stereo_sample(input, input).0
    }

    pub fn process_stereo_sample(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        if self.ir_samples.is_empty() {
            return (in_l, in_r);
        }
        let len = self.ir_samples.len();
        self.history[self.head] = in_l;
        self.history_r[self.head] = in_r;

        let mut acc_l = 0.0f32;
        let mut acc_r = 0.0f32;
        let mut idx = self.head;
        for &ir_val in &self.ir_samples {
            acc_l += self.history[idx] * ir_val;
            acc_r += self.history_r[idx] * ir_val;
            if idx == 0 {
                idx = len - 1;
            } else {
                idx -= 1;
            }
        }

        self.head = (self.head + 1) % len;
        (
            in_l * (1.0 - self.mix) + acc_l * self.mix,
            in_r * (1.0 - self.mix) + acc_r * self.mix,
        )
    }
}

impl SignalProcessor for ConvolutionReverbNode {
    fn name(&self) -> &str {
        "ConvolutionReverbNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id: 0, value } = *event {
            if value.is_finite() {
                self.mix = value.clamp(0.0, 1.0);
            }
        }
    }

    fn process_block(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if outputs.is_empty() {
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

            let (out_l, out_r) = self.process_stereo_sample(in_l, in_r);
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

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::transport::Transport;

    #[test]
    fn test_schroeder_reverb() {
        let transport = Transport::new(44100, 120.0);
        let ctx = ProcessContext::from_transport(&transport);

        let mut reverb = EffectReverb::new(0.8, 0.4);
        let in_buf = vec![1.0f32; 64];
        let mut out_rev = vec![0.0f32; 64];

        reverb.process_block(&[&in_buf[..]], &mut [&mut out_rev[..]], &ctx);
        assert!(out_rev.iter().any(|v| *v != 0.0));
    }

    #[test]
    fn test_schroeder_reverb_preserves_stereo() {
        let transport = Transport::new(48000, 120.0);
        let ctx = ProcessContext::from_transport(&transport);
        let mut reverb = EffectReverb::new(0.75, 0.35);
        let mut in_l = vec![0.0f32; 2048];
        let in_r = vec![0.0f32; 2048];
        in_l[0] = 1.0;
        let mut out_l = vec![0.0f32; 2048];
        let mut out_r = vec![0.0f32; 2048];
        reverb.process_block(
            &[&in_l[..], &in_r[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );
        // Dry impulse must stay strictly on left channel at frame 0.
        assert!((out_l[0] - 0.65).abs() < 1e-5);
        assert_eq!(out_r[0], 0.0);
        // Wet tail must diverge between L and R.
        let diff_energy: f32 = out_l
            .iter()
            .zip(out_r.iter())
            .map(|(l, r)| (l - r).abs())
            .sum();
        assert!(diff_energy > 0.1);
    }

    #[test]
    fn test_convolution_reverb() {
        let ir = vec![1.0, 0.5, 0.25];
        let mut conv = ConvolutionReverbNode::new(ir, 1.0);
        let out1 = conv.process_sample(1.0);
        assert_eq!(out1, 1.0);
        let out2 = conv.process_sample(0.0);
        assert_eq!(out2, 0.5);
        let out3 = conv.process_sample(0.0);
        assert_eq!(out3, 0.25);
    }

    #[test]
    fn test_convolution_reverb_default_hall_ir_and_zero_alloc() {
        use summoner_core::allocator::AllocGuard;

        let ir = ConvolutionReverbNode::default_hall_ir(48_000);
        assert!(ir.len() >= 256 && ir.len() <= 2048);
        let mut conv = ConvolutionReverbNode::new(ir, 0.35);
        let ctx = ProcessContext::new(48_000, 120.0, 0);
        let mut in_l = [0.0f32; 256];
        let mut in_r = [0.0f32; 256];
        in_l[0] = 1.0;
        in_r[0] = 0.8;
        let mut out_l = [0.0f32; 256];
        let mut out_r = [0.0f32; 256];
        {
            let _guard = AllocGuard::new();
            conv.process_block(
                &[&in_l[..], &in_r[..]],
                &mut [&mut out_l[..], &mut out_r[..]],
                &ctx,
            );
        }
        let tail_energy: f32 = out_l[10..].iter().map(|s| s.abs()).sum();
        assert!(
            tail_energy > 0.05,
            "expected rich IR tail, got {tail_energy}"
        );
        assert!(out_l.iter().all(|s| s.is_finite()));
        assert!(out_r.iter().all(|s| s.is_finite()));
    }

    #[test]
    fn test_effect_reverb_scales_with_sample_rate_and_set_param() {
        use summoner_core::node::NodeEvent;

        let ctx_44 = ProcessContext::new(44100, 120.0, 0);
        let ctx_96 = ProcessContext::new(96000, 120.0, 0);

        let mut rev_44 = EffectReverb::new_with_rate(0.75, 1.0, 44100);
        let mut rev_96 = EffectReverb::new_with_rate(0.75, 1.0, 96000);

        rev_44.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::NAN,
            },
            &ctx_44,
        );
        rev_44.handle_event(
            &NodeEvent::SetParam {
                id: 1,
                value: f32::INFINITY,
            },
            &ctx_44,
        );
        assert!((rev_44.room_size - 0.75).abs() < 1e-6);
        assert!((rev_44.damping - 0.2).abs() < 1e-6);
        rev_44.handle_event(&NodeEvent::SetParam { id: 1, value: 0.45 }, &ctx_44);
        assert!((rev_44.damping - 0.45).abs() < 1e-6);

        let n = 6000;
        let mut impulse = vec![0.0f32; n];
        impulse[0] = 1.0;
        let zeros = vec![0.0f32; n];
        let mut out_l_44 = vec![0.0f32; n];
        let mut out_r_44 = vec![0.0f32; n];
        let mut out_l_96 = vec![0.0f32; n];
        let mut out_r_96 = vec![0.0f32; n];

        rev_44.process_block(
            &[&impulse[..], &zeros[..]],
            &mut [&mut out_l_44[..], &mut out_r_44[..]],
            &ctx_44,
        );
        rev_96.process_block(
            &[&impulse[..], &zeros[..]],
            &mut [&mut out_l_96[..], &mut out_r_96[..]],
            &ctx_96,
        );

        let first_44 = out_l_44.iter().position(|v| v.abs() > 1e-4).unwrap();
        let first_96 = out_l_96.iter().position(|v| v.abs() > 1e-4).unwrap();
        let ratio = first_96 as f32 / first_44 as f32;
        assert!(
            ratio > 2.0 && ratio < 2.35,
            "Expected ~2.18x comb/allpass delay scaling (got first_44={first_44}, first_96={first_96}, ratio={ratio})"
        );
        assert!(out_l_96.iter().all(|v| v.is_finite()));
        assert!(out_r_96.iter().all(|v| v.is_finite()));
    }
}
