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

//! Multi-mode distortion, overdrive, bitcrusher, and wavefolder processors with polyphase FIR oversampling support.

use crate::oversampling::Oversampler;
use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

/// Distortion algorithm types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistortionType {
    /// Smooth analog hyperbolic tangent saturation.
    SoftClipping,
    /// Brickwall hard threshold clipping.
    HardClipping,
    /// Asymmetrical 2nd/3rd order polynomial tube saturation.
    TubeOverdrive,
    /// Sample-rate reduction and bit-depth quantization.
    Bitcrusher,
    /// High-gain sine wavefolding fuzz.
    Fuzz,
    /// Dynamic multi-stage wavefolder.
    Wavefolder,
}

/// Multi-algorithm Distortion and Bitcrusher DSP node with anti-aliasing oversampler.
#[derive(Debug)]
pub struct DistortionNode {
    pub distortion_type: DistortionType,
    pub drive: f32,
    pub tone: f32,             // Lowpass cutoff multiplier 0.1 to 1.0
    pub mix: f32,              // Dry/Wet blend 0.0 to 1.0
    pub bit_depth: u8,         // Bitcrusher depth 1 to 16
    pub sample_reduction: u32, // Downsampling factor 1 to 32
    pub oversample_factor: u8, // 1 (off), 2, 4, or 8
    lp_state: f32,
    downsample_counter: u32,
    held_sample: f32,
    oversampler: Option<Oversampler>,
    lp_state_r: f32,
    downsample_counter_r: u32,
    held_sample_r: f32,
    oversampler_r: Option<Oversampler>,
}

impl DistortionNode {
    pub fn new(distortion_type: DistortionType, drive: f32) -> Self {
        Self {
            distortion_type,
            drive: drive.max(1.0),
            tone: 1.0,
            mix: 1.0,
            bit_depth: 8,
            sample_reduction: 1,
            oversample_factor: 1,
            lp_state: 0.0,
            downsample_counter: 0,
            held_sample: 0.0,
            oversampler: None,
            lp_state_r: 0.0,
            downsample_counter_r: 0,
            held_sample_r: 0.0,
            oversampler_r: None,
        }
    }

    pub fn set_oversample_factor(&mut self, factor: u8) {
        self.oversample_factor = factor;
        if factor > 1 {
            self.oversampler = Some(Oversampler::new(factor as usize));
            self.oversampler_r = Some(Oversampler::new(factor as usize));
        } else {
            self.oversampler = None;
            self.oversampler_r = None;
        }
    }

    fn apply_distortion(
        distortion_type: DistortionType,
        driven: f32,
        bit_depth: u8,
        sample_reduction: u32,
        downsample_counter: &mut u32,
        held_sample: &mut f32,
    ) -> f32 {
        match distortion_type {
            DistortionType::SoftClipping => (driven * 0.8).tanh(),
            DistortionType::HardClipping => driven.clamp(-1.0, 1.0),
            DistortionType::TubeOverdrive => {
                let x = driven.clamp(-3.0, 3.0);
                if x > 0.0 {
                    x - 0.15 * x * x
                } else {
                    x + 0.15 * x * x
                }
            }
            DistortionType::Bitcrusher => {
                *downsample_counter += 1;
                if *downsample_counter >= sample_reduction.max(1) {
                    *downsample_counter = 0;
                    let steps = (1 << bit_depth.clamp(1, 16)) as f32;
                    let quantized = (driven.clamp(-1.0, 1.0) * steps).round() / steps;
                    *held_sample = quantized;
                }
                *held_sample
            }
            DistortionType::Fuzz => (driven * std::f32::consts::PI).sin().clamp(-1.0, 1.0),
            DistortionType::Wavefolder => {
                let folded = (driven + 1.0).rem_euclid(4.0) - 2.0;
                (folded.abs() - 1.0).clamp(-1.0, 1.0)
            }
        }
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        let driven = input * self.drive;

        let processed = if self.oversample_factor > 1 {
            if self.oversampler.is_none() {
                self.oversampler = Some(Oversampler::new(self.oversample_factor as usize));
            }
            let factor = (self.oversample_factor as usize).clamp(2, 16);
            let mut up_buf = [0.0f32; 16];
            let mut sub_out = [0.0f32; 16];

            let dist_type = self.distortion_type;
            let b_depth = self.bit_depth;
            let s_red = self.sample_reduction;

            if let Some(ref mut os) = self.oversampler {
                os.process_up(driven, &mut up_buf[..factor]);
                for sub in 0..factor {
                    sub_out[sub] = Self::apply_distortion(
                        dist_type,
                        up_buf[sub],
                        b_depth,
                        s_red,
                        &mut self.downsample_counter,
                        &mut self.held_sample,
                    );
                }
                os.process_down(&sub_out[..factor])
            } else {
                Self::apply_distortion(
                    dist_type,
                    driven,
                    b_depth,
                    s_red,
                    &mut self.downsample_counter,
                    &mut self.held_sample,
                )
            }
        } else {
            Self::apply_distortion(
                self.distortion_type,
                driven,
                self.bit_depth,
                self.sample_reduction,
                &mut self.downsample_counter,
                &mut self.held_sample,
            )
        };

        // Simple 1-pole tone filter
        let alpha = self.tone.clamp(0.05, 1.0);
        self.lp_state += alpha * (processed - self.lp_state);
        let filtered = self.lp_state;

        // Dry/Wet mix
        input * (1.0 - self.mix) + filtered * self.mix
    }

    /// Process the right stereo channel with independent filter/bitcrusher/oversampler state.
    pub fn process_sample_r(&mut self, input: f32) -> f32 {
        let driven = input * self.drive;

        let processed = if self.oversample_factor > 1 {
            let factor = (self.oversample_factor as usize).clamp(2, 16);
            let mut up_buf = [0.0f32; 16];
            let mut sub_out = [0.0f32; 16];

            let dist_type = self.distortion_type;
            let b_depth = self.bit_depth;
            let s_red = self.sample_reduction;

            if let Some(ref mut os) = self.oversampler_r {
                os.process_up(driven, &mut up_buf[..factor]);
                for sub in 0..factor {
                    sub_out[sub] = Self::apply_distortion(
                        dist_type,
                        up_buf[sub],
                        b_depth,
                        s_red,
                        &mut self.downsample_counter_r,
                        &mut self.held_sample_r,
                    );
                }
                os.process_down(&sub_out[..factor])
            } else {
                Self::apply_distortion(
                    dist_type,
                    driven,
                    b_depth,
                    s_red,
                    &mut self.downsample_counter_r,
                    &mut self.held_sample_r,
                )
            }
        } else {
            Self::apply_distortion(
                self.distortion_type,
                driven,
                self.bit_depth,
                self.sample_reduction,
                &mut self.downsample_counter_r,
                &mut self.held_sample_r,
            )
        };

        let alpha = self.tone.clamp(0.05, 1.0);
        self.lp_state_r += alpha * (processed - self.lp_state_r);
        let filtered = self.lp_state_r;

        input * (1.0 - self.mix) + filtered * self.mix
    }
}

impl SignalProcessor for DistortionNode {
    fn name(&self) -> &str {
        "DistortionNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.drive = value.clamp(1.0, 32.0),
                1 => self.mix = value.clamp(0.0, 1.0),
                2 => self.tone = value.clamp(0.1, 1.0),
                3 => self.bit_depth = value.round().clamp(1.0, 16.0) as u8,
                4 => self.sample_reduction = value.round().clamp(1.0, 32.0) as u32,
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
            let out_r = self.process_sample_r(in_r);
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

    #[test]
    fn test_soft_and_hard_clipping() {
        let mut soft = DistortionNode::new(DistortionType::SoftClipping, 5.0);
        let mut hard = DistortionNode::new(DistortionType::HardClipping, 5.0);

        let out_soft = soft.process_sample(0.8);
        let out_hard = hard.process_sample(0.8);

        assert!(out_soft.abs() <= 1.0);
        assert_eq!(out_hard, 1.0);
    }

    #[test]
    fn test_bitcrusher() {
        let mut crusher = DistortionNode::new(DistortionType::Bitcrusher, 1.0);
        crusher.bit_depth = 4; // 16 steps
        let sample = crusher.process_sample(0.33);
        assert!((sample - 0.3125).abs() < 0.1);
    }

    #[test]
    fn test_distortion_oversampling() {
        let mut dist = DistortionNode::new(DistortionType::SoftClipping, 4.0);
        dist.set_oversample_factor(4);

        let _guard = summoner_core::allocator::AllocGuard::new();
        let out = dist.process_sample(0.5);
        drop(_guard);
        assert!(out.is_finite());
        assert!(out.abs() <= 1.0);
    }

    #[test]
    fn test_distortion_preserves_stereo_separation() {
        let mut dist = DistortionNode::new(DistortionType::SoftClipping, 4.0);
        dist.set_oversample_factor(4);
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let in_l: Vec<f32> = (0..256).map(|i| (i as f32 * 0.1).sin() * 0.7).collect();
        let in_r = vec![0.0f32; 256];
        let mut out_l = vec![0.0f32; 256];
        let mut out_r = vec![0.0f32; 256];
        dist.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().any(|v| v.abs() > 0.1));
        assert!(
            out_r.iter().all(|v| v.abs() < 1e-6),
            "Silent right channel must remain silent through stereo DistortionNode"
        );
    }
}
