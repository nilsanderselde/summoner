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

//! Dedicated Bitcrusher processor node with bit quantization and downsampling.

use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

/// True-stereo Bitcrusher DSP node for sample-rate reduction and bit-depth quantization.
#[derive(Debug)]
pub struct BitcrusherNode {
    pub bit_depth: u8,              // Bit depth 1 to 16
    pub sample_rate_reduction: u32, // Downsampling factor 1 to 64
    pub mix: f32,                   // Dry/Wet mix 0.0 to 1.0
    counter: u32,
    held_sample: f32,
    held_sample_r: f32,
}

impl BitcrusherNode {
    pub fn new(bit_depth: u8, sample_rate_reduction: u32) -> Self {
        Self {
            bit_depth: bit_depth.clamp(1, 16),
            sample_rate_reduction: sample_rate_reduction.clamp(1, 64),
            mix: 1.0,
            counter: 0,
            held_sample: 0.0,
            held_sample_r: 0.0,
        }
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        self.process_stereo_sample(input, input).0
    }

    pub fn process_stereo_sample(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        self.counter += 1;
        if self.counter >= self.sample_rate_reduction.max(1) {
            self.counter = 0;
            let steps = (1 << self.bit_depth.clamp(1, 16)) as f32;
            self.held_sample = (in_l.clamp(-1.0, 1.0) * steps).round() / steps;
            self.held_sample_r = (in_r.clamp(-1.0, 1.0) * steps).round() / steps;
        }

        (
            in_l * (1.0 - self.mix) + self.held_sample * self.mix,
            in_r * (1.0 - self.mix) + self.held_sample_r * self.mix,
        )
    }
}

impl Default for BitcrusherNode {
    fn default() -> Self {
        Self::new(8, 4)
    }
}

impl SignalProcessor for BitcrusherNode {
    fn name(&self) -> &str {
        "BitcrusherNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.bit_depth = value.round().clamp(1.0, 16.0) as u8,
                1 => self.sample_rate_reduction = value.round().clamp(1.0, 64.0) as u32,
                2 => self.mix = value.clamp(0.0, 1.0),
                _ => {}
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bitcrusher_quantization() {
        let mut crusher = BitcrusherNode::new(4, 1);
        let out = crusher.process_sample(0.5);
        assert!((out - 0.5).abs() < 0.1);
    }

    #[test]
    fn test_bitcrusher_stereo_and_set_param() {
        use summoner_core::node::NodeEvent;
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let mut crusher = BitcrusherNode::new(8, 2);
        crusher.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::NAN,
            },
            &ctx,
        );
        assert_eq!(crusher.bit_depth, 8);
        crusher.handle_event(&NodeEvent::SetParam { id: 0, value: 4.0 }, &ctx);
        crusher.handle_event(&NodeEvent::SetParam { id: 1, value: 1.0 }, &ctx);
        let in_l = [0.6f32; 8];
        let in_r = [0.0f32; 8];
        let mut out_l = [0.0f32; 8];
        let mut out_r = [0.0f32; 8];
        crusher.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().all(|v| *v > 0.4));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));
    }
}
