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

/// True-stereo Schroeder-Moorer Reverb processor (4 parallel comb + 2 series all-pass per channel).
#[derive(Debug)]
pub struct EffectReverb {
    pub room_size: f32,
    pub damping: f32,
    pub mix: f32,
    comb_buffers: Box<[[f32; 1618]; 4]>,
    comb_pos: [usize; 4],
    comb_damp: [f32; 4],
    allpass_buffers: Box<[[f32; 557]; 2]>,
    allpass_pos: [usize; 2],
    comb_buffers_r: Box<[[f32; 1641]; 4]>,
    comb_pos_r: [usize; 4],
    comb_damp_r: [f32; 4],
    allpass_buffers_r: Box<[[f32; 580]; 2]>,
    allpass_pos_r: [usize; 2],
    dc_x1_l: f32,
    dc_y1_l: f32,
    dc_x1_r: f32,
    dc_y1_r: f32,
}

impl EffectReverb {
    pub fn new(room_size: f32, mix: f32) -> Self {
        Self {
            room_size: room_size.clamp(0.0, 0.98),
            damping: 0.2,
            mix: mix.clamp(0.0, 1.0),
            comb_buffers: Box::new([[0.0; 1618]; 4]),
            comb_pos: [0; 4],
            comb_damp: [0.0; 4],
            allpass_buffers: Box::new([[0.0; 557]; 2]),
            allpass_pos: [0; 2],
            comb_buffers_r: Box::new([[0.0; 1641]; 4]),
            comb_pos_r: [0; 4],
            comb_damp_r: [0.0; 4],
            allpass_buffers_r: Box::new([[0.0; 580]; 2]),
            allpass_pos_r: [0; 2],
            dc_x1_l: 0.0,
            dc_y1_l: 0.0,
            dc_x1_r: 0.0,
            dc_y1_r: 0.0,
        }
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        let mut comb_sum = 0.0f32;

        for (c, &buf_len) in COMB_TUNINGS.iter().enumerate() {
            let pos = self.comb_pos[c];
            let delayed = self.comb_buffers[c][pos];

            self.comb_damp[c] += self.damping * (delayed - self.comb_damp[c]);
            self.comb_buffers[c][pos] = input + self.comb_damp[c] * (0.7 + 0.28 * self.room_size);

            self.comb_pos[c] = (pos + 1) % buf_len;
            comb_sum += delayed;
        }

        let mut ap_out = comb_sum * 0.25;
        for (a, &buf_len) in ALLPASS_TUNINGS.iter().enumerate() {
            let pos = self.allpass_pos[a];
            let delayed = self.allpass_buffers[a][pos];

            let new_val = ap_out + delayed * 0.5;
            self.allpass_buffers[a][pos] = new_val;
            ap_out = delayed - new_val * 0.5;

            self.allpass_pos[a] = (pos + 1) % buf_len;
        }

        input * (1.0 - self.mix) + ap_out * self.mix
    }

    /// Process a stereo frame preserving dry L/R imaging with decorrelated stereo wet reflections.
    #[inline]
    pub fn process_stereo_sample(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        // Highpass wet input (~20 Hz) so high-room-size comb banks never amplify sub-10 Hz DC offsets.
        let raw_w_l = in_l * 0.85 + in_r * 0.15;
        let raw_w_r = in_r * 0.85 + in_l * 0.15;
        let wet_in_l = raw_w_l - self.dc_x1_l + 0.997 * self.dc_y1_l;
        self.dc_x1_l = raw_w_l;
        self.dc_y1_l = if wet_in_l.is_finite() { wet_in_l } else { 0.0 };
        let wet_in_r = raw_w_r - self.dc_x1_r + 0.997 * self.dc_y1_r;
        self.dc_x1_r = raw_w_r;
        self.dc_y1_r = if wet_in_r.is_finite() { wet_in_r } else { 0.0 };
        let wet_in_l = self.dc_y1_l;
        let wet_in_r = self.dc_y1_r;
        let feedback = 0.7 + 0.28 * self.room_size;

        let mut comb_sum_l = 0.0f32;
        for (c, &buf_len) in COMB_TUNINGS.iter().enumerate() {
            let pos = self.comb_pos[c];
            let delayed = self.comb_buffers[c][pos];
            self.comb_damp[c] += self.damping * (delayed - self.comb_damp[c]);
            self.comb_buffers[c][pos] = wet_in_l + self.comb_damp[c] * feedback;
            self.comb_pos[c] = (pos + 1) % buf_len;
            comb_sum_l += delayed;
        }
        let mut ap_l = comb_sum_l * 0.25;
        for (a, &buf_len) in ALLPASS_TUNINGS.iter().enumerate() {
            let pos = self.allpass_pos[a];
            let delayed = self.allpass_buffers[a][pos];
            let new_val = ap_l + delayed * 0.5;
            self.allpass_buffers[a][pos] = new_val;
            ap_l = delayed - new_val * 0.5;
            self.allpass_pos[a] = (pos + 1) % buf_len;
        }

        let mut comb_sum_r = 0.0f32;
        for (c, &buf_len) in COMB_TUNINGS_R.iter().enumerate() {
            let pos = self.comb_pos_r[c];
            let delayed = self.comb_buffers_r[c][pos];
            self.comb_damp_r[c] += self.damping * (delayed - self.comb_damp_r[c]);
            self.comb_buffers_r[c][pos] = wet_in_r + self.comb_damp_r[c] * feedback;
            self.comb_pos_r[c] = (pos + 1) % buf_len;
            comb_sum_r += delayed;
        }
        let mut ap_r = comb_sum_r * 0.25;
        for (a, &buf_len) in ALLPASS_TUNINGS_R.iter().enumerate() {
            let pos = self.allpass_pos_r[a];
            let delayed = self.allpass_buffers_r[a][pos];
            let new_val = ap_r + delayed * 0.5;
            self.allpass_buffers_r[a][pos] = new_val;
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
}
