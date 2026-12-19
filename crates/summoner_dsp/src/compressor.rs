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

//! Dynamic Range Compressor processor node with sidechain support.

use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

/// Dynamic range compressor node.
#[derive(Debug)]
pub struct CompressorNode {
    pub threshold: f32,   // dB (-60.0 to 0.0)
    pub ratio: f32,       // Compression ratio (1.0 to 20.0)
    pub attack: f32,      // Attack time in seconds
    pub release: f32,     // Release time in seconds
    pub knee_db: f32,     // Knee width in dB
    pub makeup_gain: f32, // Makeup gain in dB
    env: f32,
}

impl CompressorNode {
    pub fn new() -> Self {
        Self {
            threshold: -20.0,
            ratio: 4.0,
            attack: 0.01,
            release: 0.1,
            knee_db: 5.0,
            makeup_gain: 0.0,
            env: 0.0,
        }
    }

    pub fn with_params(
        threshold_db: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup_gain_db: f32,
    ) -> Self {
        Self {
            threshold: threshold_db,
            ratio: ratio.max(1.0),
            attack: (attack_ms * 0.001).max(0.0001),
            release: (release_ms * 0.001).max(0.001),
            knee_db: 5.0,
            makeup_gain: makeup_gain_db,
            env: 0.0,
        }
    }

    /// Stereo-linked block compression preserving L/R imaging.
    pub fn process_stereo_linked_block(
        &mut self,
        in_l: &[f32],
        in_r: &[f32],
        out_l: &mut [f32],
        out_r: &mut [f32],
        ctx: &ProcessContext,
    ) {
        let len = in_l.len().min(out_l.len()).min(out_r.len());
        let sr = if ctx.sample_rate > 0 {
            ctx.sample_rate as f32
        } else {
            44100.0
        };
        let dt = 1.0 / sr;
        let attack_coeff = (-dt / self.attack.max(0.0001)).exp();
        let release_coeff = (-dt / self.release.max(0.001)).exp();
        for i in 0..len {
            let l = in_l[i];
            let r = in_r.get(i).copied().unwrap_or(l);
            let detect = l.abs().max(r.abs());
            let level_db = 20.0 * detect.max(1e-5).log10();
            let target_env = if level_db > self.threshold {
                level_db
            } else {
                -120.0
            };
            let coeff = if target_env > self.env {
                attack_coeff
            } else {
                release_coeff
            };
            self.env = self.env * coeff + target_env * (1.0 - coeff);
            let gain_db = if self.env > self.threshold {
                -(self.env - self.threshold) * (1.0 - 1.0 / self.ratio.max(1.0))
            } else {
                0.0
            };
            let gain = 10.0f32.powf((gain_db + self.makeup_gain) / 20.0);
            out_l[i] = l * gain;
            out_r[i] = r * gain;
        }
    }
}

impl Default for CompressorNode {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalProcessor for CompressorNode {
    fn name(&self) -> &str {
        "CompressorNode"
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
        let num_samples = input[0].len().min(output[0].len());
        let sr = if ctx.sample_rate > 0 {
            ctx.sample_rate as f32
        } else {
            44100.0
        };

        let dt = 1.0 / sr;
        let attack_coeff = (-dt / self.attack.max(0.0001)).exp();
        let release_coeff = (-dt / self.release.max(0.001)).exp();

        let has_sidechain = input.len() > 1;

        for i in 0..num_samples {
            let detect = if has_sidechain && !input[1].is_empty() && i < input[1].len() {
                input[1][i]
            } else {
                input[0][i]
            };
            let level_db = 20.0 * detect.abs().max(1e-5).log10();

            let target_env = if level_db > self.threshold {
                level_db
            } else {
                -120.0
            };

            let coeff = if target_env > self.env {
                attack_coeff
            } else {
                release_coeff
            };
            self.env = self.env * coeff + target_env * (1.0 - coeff);

            let mut gain_db = 0.0;
            if self.env > self.threshold {
                gain_db = -(self.env - self.threshold) * (1.0 - 1.0 / self.ratio);
            }

            let gain = 10.0f32.powf((gain_db + self.makeup_gain) / 20.0);

            let x = input[0][i];
            for out_ch in output.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = x * gain;
                }
            }
        }
    }
}

/// Stereo-linked dynamic range compressor that preserves true L/R imaging on tracks and buses.
/// Uses `max(|L|, |R|)` for detection when 2 inputs are supplied; an optional 3rd input (`input[2]`)
/// serves as an external sidechain detector.
#[derive(Debug)]
pub struct StereoCompressorNode {
    pub inner: CompressorNode,
}

impl StereoCompressorNode {
    pub fn new() -> Self {
        Self {
            inner: CompressorNode::new(),
        }
    }

    pub fn with_params(
        threshold_db: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup_gain_db: f32,
    ) -> Self {
        Self {
            inner: CompressorNode::with_params(
                threshold_db,
                ratio,
                attack_ms,
                release_ms,
                makeup_gain_db,
            ),
        }
    }
}

impl Default for StereoCompressorNode {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalProcessor for StereoCompressorNode {
    fn name(&self) -> &str {
        "CompressorNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.inner.threshold = value.clamp(-60.0, 0.0),
                1 => self.inner.ratio = value.clamp(1.0, 20.0),
                2 => self.inner.attack = (value * 0.001).max(0.0001),
                3 => self.inner.release = (value * 0.001).max(0.001),
                4 => self.inner.makeup_gain = value.clamp(-24.0, 24.0),
                _ => {}
            }
        }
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
        let num_samples = input[0].len().min(output[0].len());
        let sr = if ctx.sample_rate > 0 {
            ctx.sample_rate as f32
        } else {
            44100.0
        };
        let dt = 1.0 / sr;
        let attack_coeff = (-dt / self.inner.attack.max(0.0001)).exp();
        let release_coeff = (-dt / self.inner.release.max(0.001)).exp();
        let has_ext_sc = input.len() >= 3 && !input[2].is_empty();

        for i in 0..num_samples {
            let in_l = input[0][i];
            let in_r = if input.len() > 1 && i < input[1].len() {
                input[1][i]
            } else {
                in_l
            };
            let detect = if has_ext_sc && i < input[2].len() {
                input[2][i].abs()
            } else {
                in_l.abs().max(in_r.abs())
            };
            let level_db = 20.0 * detect.max(1e-5).log10();
            let target_env = if level_db > self.inner.threshold {
                level_db
            } else {
                -120.0
            };
            let coeff = if target_env > self.inner.env {
                attack_coeff
            } else {
                release_coeff
            };
            self.inner.env = self.inner.env * coeff + target_env * (1.0 - coeff);

            let mut gain_db = 0.0;
            if self.inner.env > self.inner.threshold {
                gain_db = -(self.inner.env - self.inner.threshold) * (1.0 - 1.0 / self.inner.ratio);
            }
            let gain = 10.0f32.powf((gain_db + self.inner.makeup_gain) / 20.0);

            output[0][i] = in_l * gain;
            if output.len() > 1 && i < output[1].len() {
                output[1][i] = in_r * gain;
            }
            for ch in output.iter_mut().skip(2) {
                if i < ch.len() {
                    ch[i] = in_l * gain;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stereo_compressor_preserves_stereo_width() {
        let mut comp = StereoCompressorNode::with_params(-18.0, 4.0, 2.0, 50.0, 0.0);
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let in_l: Vec<f32> = (0..512).map(|i| (i as f32 * 0.05).sin() * 0.8).collect();
        let in_r: Vec<f32> = (0..512).map(|i| -(i as f32 * 0.05).sin() * 0.8).collect();
        let mut out_l = vec![0.0f32; 512];
        let mut out_r = vec![0.0f32; 512];
        comp.process_block(
            &[&in_l[..], &in_r[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );
        let diff_energy: f32 = out_l
            .iter()
            .zip(out_r.iter())
            .map(|(l, r)| (l - r) * (l - r))
            .sum();
        assert!(
            diff_energy > 1.0,
            "StereoCompressorNode must preserve stereo image, diff_energy={diff_energy}"
        );
        assert!(out_l[500].abs() < in_l[500].abs() + 0.05);
    }

    #[test]
    fn test_compressor_reduces_gain() {
        let mut comp = CompressorNode::with_params(-10.0, 4.0, 10.0, 100.0, 0.0);
        let ctx = ProcessContext::new(44100, 120.0, 0);

        let loud_in = vec![0.9f32; 512];
        let mut out = vec![0.0f32; 512];

        comp.process_block(&[&loud_in[..]], &mut [&mut out[..]], &ctx);

        let final_sample = out[511];
        assert!(
            final_sample < 0.9,
            "Compressor should reduce gain on loud signals"
        );
    }
}
