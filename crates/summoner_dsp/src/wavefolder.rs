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

//! Multi-stage wavefolder processor node.

use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

/// Wavefolder DSP node with customizable threshold, fold iteration count, drive, and mix.
#[derive(Debug)]
pub struct WavefolderNode {
    pub threshold: f32,
    pub folds: u8,
    pub drive: f32,
    pub mix: f32,
}

impl WavefolderNode {
    pub fn new(threshold: f32, folds: u8, drive: f32) -> Self {
        Self {
            threshold: threshold.clamp(0.05, 1.0),
            folds: folds.clamp(1, 16),
            drive: drive.max(1.0),
            mix: 1.0,
        }
    }

    pub fn process_sample(&self, input: f32) -> f32 {
        let mut sample = input * self.drive;
        let thresh = self.threshold;

        for _ in 0..self.folds {
            if sample > thresh {
                sample = 2.0 * thresh - sample;
            } else if sample < -thresh {
                sample = -2.0 * thresh - sample;
            }
        }

        let folded = sample.clamp(-1.0, 1.0);
        input * (1.0 - self.mix) + folded * self.mix
    }
}

impl Default for WavefolderNode {
    fn default() -> Self {
        Self::new(0.5, 4, 2.0)
    }
}

impl SignalProcessor for WavefolderNode {
    fn name(&self) -> &str {
        "WavefolderNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.drive = value.clamp(1.0, 16.0),
                1 => self.threshold = value.clamp(0.05, 1.0),
                2 => self.folds = value.round().clamp(1.0, 16.0) as u8,
                3 => self.mix = value.clamp(0.0, 1.0),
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

            let out_l = self.process_sample(in_l);
            let out_r = self.process_sample(in_r);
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
    fn test_wavefolder_folds() {
        let node = WavefolderNode::new(0.5, 2, 2.0);
        let out = node.process_sample(0.8);
        assert!(out.is_finite());
        assert!(out.abs() <= 1.0);
    }

    #[test]
    fn test_wavefolder_stereo_and_set_param() {
        use summoner_core::node::NodeEvent;
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let mut node = WavefolderNode::new(0.5, 4, 2.0);
        node.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::INFINITY,
            },
            &ctx,
        );
        assert!((node.drive - 2.0).abs() < 1e-6);
        node.handle_event(&NodeEvent::SetParam { id: 0, value: 4.0 }, &ctx);
        let in_l = [0.4f32; 8];
        let in_r = [0.0f32; 8];
        let mut out_l = [0.0f32; 8];
        let mut out_r = [0.0f32; 8];
        node.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().all(|v| v.abs() > 0.1));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));
    }
}
