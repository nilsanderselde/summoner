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

//! Reverb and Stereo Ping-Pong Delay audio effect processors.

use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

const MAX_DELAY_SAMPLES: usize = 96000;

/// Stereo ping-pong delay with feedback damping (supports up to 1.0 s at 96 kHz).
#[derive(Debug)]
pub struct EffectDelay {
    pub delay_time_sec: f32,
    pub feedback: f32,
    pub damp: f32,
    pub mix: f32,
    buffer_l: Box<[f32]>,
    buffer_r: Box<[f32]>,
    write_pos: usize,
    damp_l: f32,
    damp_r: f32,
}

impl EffectDelay {
    pub fn new(delay_time_sec: f32, feedback: f32, mix: f32) -> Self {
        Self {
            delay_time_sec: delay_time_sec.clamp(0.01, 1.0),
            feedback: feedback.clamp(0.0, 0.95),
            damp: 0.2,
            mix: mix.clamp(0.0, 1.0),
            buffer_l: vec![0.0; MAX_DELAY_SAMPLES].into_boxed_slice(),
            buffer_r: vec![0.0; MAX_DELAY_SAMPLES].into_boxed_slice(),
            write_pos: 0,
            damp_l: 0.0,
            damp_r: 0.0,
        }
    }
}

impl SignalProcessor for EffectDelay {
    fn name(&self) -> &str {
        "EffectDelay"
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
                self.delay_time_sec = value.clamp(0.01, 1.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.feedback = value.clamp(0.0, 0.95);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.mix = value.clamp(0.0, 1.0);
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

        let buf_len = MAX_DELAY_SAMPLES as f32;
        let delay_samples =
            (self.delay_time_sec * ctx.sample_rate as f32).clamp(1.0, buf_len - 1.0);

        let num_samples = outputs[0].len();
        for i in 0..num_samples {
            let read_pos = (self.write_pos as f32 + buf_len - delay_samples) % buf_len;
            let read_idx = read_pos.floor() as usize;
            let frac = read_pos % 1.0;
            let next_idx = (read_idx + 1) % MAX_DELAY_SAMPLES;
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

            let delayed_l = self.buffer_l[read_idx] * (1.0 - frac) + self.buffer_l[next_idx] * frac;
            let delayed_r = self.buffer_r[read_idx] * (1.0 - frac) + self.buffer_r[next_idx] * frac;

            // Simple lowpass damping on feedback path
            self.damp_l += self.damp * (delayed_l - self.damp_l);
            self.damp_r += self.damp * (delayed_r - self.damp_r);

            // Cross feedback for ping-pong effect
            self.buffer_l[self.write_pos] = in_l + self.damp_r * self.feedback;
            self.buffer_r[self.write_pos] = in_r + self.damp_l * self.feedback;

            let out_l = in_l * (1.0 - self.mix) + delayed_l * self.mix;
            let out_r = in_r * (1.0 - self.mix) + delayed_r * self.mix;

            self.write_pos = (self.write_pos + 1) % MAX_DELAY_SAMPLES;

            if !outputs.is_empty() && i < outputs[0].len() {
                outputs[0][i] = out_l;
            }
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = out_r;
            }
        }
    }
}

/// Freeverb/Schroeder algorithmic reverb processor (sample-rate scaled up to 96 kHz).
const COMB_TUNINGS: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
const ALLPASS_TUNINGS: [usize; 4] = [556, 441, 341, 225];
const MAX_COMB_LEN: usize = 3600;
const MAX_ALLPASS_LEN: usize = 1280;

#[derive(Debug)]
pub struct EffectReverb {
    pub room_size: f32,
    pub damping: f32,
    pub mix: f32,
    comb_buffers: Box<[[f32; MAX_COMB_LEN]; 8]>,
    comb_pos: [usize; 8],
    comb_damp: [f32; 8],
    allpass_buffers: Box<[[f32; MAX_ALLPASS_LEN]; 4]>,
    allpass_pos: [usize; 4],
}

impl EffectReverb {
    pub fn new(room_size: f32, mix: f32) -> Self {
        Self {
            room_size: room_size.clamp(0.0, 0.98),
            damping: 0.2,
            mix: mix.clamp(0.0, 1.0),
            comb_buffers: vec![[0.0; MAX_COMB_LEN]; 8]
                .into_boxed_slice()
                .try_into()
                .unwrap_or_else(|_| unreachable!()),
            comb_pos: [0; 8],
            comb_damp: [0.0; 8],
            allpass_buffers: vec![[0.0; MAX_ALLPASS_LEN]; 4]
                .into_boxed_slice()
                .try_into()
                .unwrap_or_else(|_| unreachable!()),
            allpass_pos: [0; 4],
        }
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        self.process_sample_with_rate(input, 44100.0)
    }

    pub fn process_sample_with_rate(&mut self, input: f32, sample_rate: f32) -> f32 {
        let sr_scale = if sample_rate.is_finite() && sample_rate > 0.0 {
            sample_rate / 44100.0
        } else {
            1.0
        };
        let mut comb_sum = 0.0f32;

        for (c, &base_len) in COMB_TUNINGS.iter().enumerate() {
            let buf_len = ((base_len as f32 * sr_scale).round() as usize).clamp(1, MAX_COMB_LEN);
            let mut pos = self.comb_pos[c];
            if pos >= buf_len {
                pos %= buf_len;
            }
            let delayed = self.comb_buffers[c][pos];

            self.comb_damp[c] += self.damping * (delayed - self.comb_damp[c]);
            self.comb_buffers[c][pos] = input + self.comb_damp[c] * (0.7 + 0.28 * self.room_size);

            pos += 1;
            self.comb_pos[c] = if pos >= buf_len { 0 } else { pos };
            comb_sum += delayed;
        }

        let mut ap_out = comb_sum * 0.125;
        for (a, &base_len) in ALLPASS_TUNINGS.iter().enumerate() {
            let buf_len = ((base_len as f32 * sr_scale).round() as usize).clamp(1, MAX_ALLPASS_LEN);
            let mut pos = self.allpass_pos[a];
            if pos >= buf_len {
                pos %= buf_len;
            }
            let delayed = self.allpass_buffers[a][pos];

            let new_val = ap_out + delayed * 0.5;
            self.allpass_buffers[a][pos] = new_val;
            ap_out = delayed - new_val * 0.5;

            pos += 1;
            self.allpass_pos[a] = if pos >= buf_len { 0 } else { pos };
        }

        input * (1.0 - self.mix) + ap_out * self.mix
    }
}

impl SignalProcessor for EffectReverb {
    fn name(&self) -> &str {
        "EffectReverb"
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
                self.room_size = value.clamp(0.0, 0.98);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.mix = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.damping = value.clamp(0.0, 1.0);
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
        if outputs.is_empty() {
            return;
        }

        let sr = ctx.sample_rate as f32;
        let num_samples = outputs[0].len();
        for i in 0..num_samples {
            let in_sample = if !inputs.is_empty() && !inputs[0].is_empty() && i < inputs[0].len() {
                inputs[0][i]
            } else {
                0.0
            };

            let rev_out = self.process_sample_with_rate(in_sample, sr);
            for out_ch in outputs.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = rev_out;
                }
            }
        }
    }
}

/// Noise Gate effect node for suppressing background noise below threshold.
#[derive(Debug)]
pub struct NoiseGateNode {
    pub threshold_db: f32,
    pub ratio: f32,
    pub attack: f32,
    pub release: f32,
    pub env_db: f32,
    env_lin: f32,
}

impl NoiseGateNode {
    pub fn new() -> Self {
        Self {
            threshold_db: -40.0,
            ratio: 4.0,
            attack: 0.005,
            release: 0.1,
            env_db: -120.0,
            env_lin: 0.0,
        }
    }

    pub fn with_params(threshold_db: f32, ratio: f32, attack_ms: f32, release_ms: f32) -> Self {
        Self {
            threshold_db,
            ratio: ratio.max(1.0),
            attack: (attack_ms * 0.001).max(0.0001),
            release: (release_ms * 0.001).max(0.001),
            env_db: -120.0,
            env_lin: 0.0,
        }
    }
}

impl Default for NoiseGateNode {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalProcessor for NoiseGateNode {
    fn name(&self) -> &str {
        "NoiseGateNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.threshold_db = value.clamp(-90.0, 0.0),
                1 => self.ratio = value.clamp(1.0, 20.0),
                2 => self.attack = (value * 0.001).max(0.0001),
                3 => self.release = (value * 0.001).max(0.001),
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
        if inputs.is_empty() || outputs.is_empty() {
            return;
        }
        let num_samples = inputs[0].len().min(outputs[0].len());
        let sr = if ctx.sample_rate > 0 {
            ctx.sample_rate as f32
        } else {
            48000.0
        };
        let dt = 1.0 / sr;
        let attack_coeff = (-dt / self.attack.max(0.0001)).exp();
        let release_coeff = (-dt / self.release.max(0.001)).exp();

        for i in 0..num_samples {
            // Stereo-linked linear peak envelope follower so zero crossings never crush attacks.
            let mut peak = 0.0f32;
            for ch in inputs {
                if i < ch.len() {
                    peak = peak.max(ch[i].abs());
                }
            }

            let coeff = if peak > self.env_lin {
                attack_coeff
            } else {
                release_coeff
            };
            self.env_lin = self.env_lin * coeff + peak * (1.0 - coeff);
            self.env_db = 20.0 * self.env_lin.max(1e-6).log10();

            let gain = if self.env_db < self.threshold_db {
                let depth = ((self.threshold_db - self.env_db) * (self.ratio - 1.0)).min(80.0);
                10.0f32.powf(-depth / 20.0).clamp(0.0, 1.0)
            } else {
                1.0
            };

            let sample = inputs[0][i];
            for (ch_idx, out_ch) in outputs.iter_mut().enumerate() {
                if i < out_ch.len() {
                    let in_val = if ch_idx < inputs.len() && i < inputs[ch_idx].len() {
                        inputs[ch_idx][i]
                    } else {
                        sample
                    };
                    out_ch[i] = in_val * gain;
                }
            }
        }
    }
}

/// De-esser node for attenuating harsh sibilance frequencies.
#[derive(Debug)]
pub struct DeesserNode {
    pub frequency: f32,
    pub threshold_db: f32,
    pub ratio: f32,
    pub attack: f32,
    pub release: f32,
    pub env_db: f32,
    env_lin: f32,
    filter_state: f32,
}

impl DeesserNode {
    pub fn new() -> Self {
        Self {
            frequency: 6000.0,
            threshold_db: -20.0,
            ratio: 4.0,
            attack: 0.002,
            release: 0.05,
            env_db: -120.0,
            env_lin: 0.0,
            filter_state: 0.0,
        }
    }
}

impl Default for DeesserNode {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalProcessor for DeesserNode {
    fn name(&self) -> &str {
        "DeesserNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.frequency = value.clamp(1500.0, 16000.0),
                1 => self.threshold_db = value.clamp(-60.0, 0.0),
                2 => self.ratio = value.clamp(1.0, 20.0),
                3 => self.attack = (value * 0.001).max(0.0001),
                4 => self.release = (value * 0.001).max(0.001),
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
        if inputs.is_empty() || outputs.is_empty() {
            return;
        }
        let num_samples = inputs[0].len().min(outputs[0].len());
        let sr = if ctx.sample_rate > 0 {
            ctx.sample_rate as f32
        } else {
            48000.0
        };
        let dt = 1.0 / sr;
        let attack_coeff = (-dt / self.attack.max(0.0001)).exp();
        let release_coeff = (-dt / self.release.max(0.001)).exp();
        let hp_alpha =
            (-2.0 * std::f32::consts::PI * self.frequency.clamp(500.0, sr * 0.45) * dt).exp();

        for i in 0..num_samples {
            let in_sample = inputs[0][i];
            let in_r = inputs
                .get(1)
                .and_then(|c| c.get(i).copied())
                .unwrap_or(in_sample);
            let detect_mono = 0.5 * (in_sample + in_r);
            let high_freq = detect_mono - self.filter_state;
            self.filter_state = self.filter_state * hp_alpha + detect_mono * (1.0 - hp_alpha);

            let sib_peak = high_freq.abs();
            let coeff = if sib_peak > self.env_lin {
                attack_coeff
            } else {
                release_coeff
            };
            self.env_lin = self.env_lin * coeff + sib_peak * (1.0 - coeff);
            self.env_db = 20.0 * self.env_lin.max(1e-6).log10();

            let gain_reduction = if self.env_db > self.threshold_db {
                let over = self.env_db - self.threshold_db;
                let red_db = (over * (1.0 - 1.0 / self.ratio)).min(30.0);
                10.0f32.powf(-red_db / 20.0).clamp(0.0, 1.0)
            } else {
                1.0
            };

            for (ch_idx, out_ch) in outputs.iter_mut().enumerate() {
                if i < out_ch.len() {
                    let s = if ch_idx < inputs.len() && i < inputs[ch_idx].len() {
                        inputs[ch_idx][i]
                    } else {
                        in_sample
                    };
                    out_ch[i] = s * gain_reduction;
                }
            }
        }
    }
}

/// True-stereo Harmonic Exciter node for adding synthesized high-frequency harmonics.
#[derive(Debug)]
pub struct HarmonicExciterNode {
    pub frequency: f32,
    pub drive: f32,
    pub blend: f32,
    hp_state: f32,
    hp_state_r: f32,
}

impl HarmonicExciterNode {
    pub fn new() -> Self {
        Self {
            frequency: 3000.0,
            drive: 2.0,
            blend: 0.3,
            hp_state: 0.0,
            hp_state_r: 0.0,
        }
    }
}

impl Default for HarmonicExciterNode {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalProcessor for HarmonicExciterNode {
    fn name(&self) -> &str {
        "HarmonicExciterNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.frequency = value.clamp(500.0, 16000.0),
                1 => self.drive = value.clamp(0.1, 10.0),
                2 => self.blend = value.clamp(0.0, 1.0),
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
        if inputs.is_empty() || outputs.is_empty() {
            return;
        }
        let num_samples = inputs[0].len().min(outputs[0].len());
        let sr = if ctx.sample_rate > 0 {
            ctx.sample_rate as f32
        } else {
            44100.0
        };
        let dt = 1.0 / sr;
        let hp_alpha =
            (-2.0 * std::f32::consts::PI * self.frequency.clamp(500.0, sr * 0.45) * dt).exp();

        for i in 0..num_samples {
            let in_l = inputs[0][i];
            let in_r = if inputs.len() > 1 && i < inputs[1].len() {
                inputs[1][i]
            } else {
                in_l
            };

            let hp_l = in_l - self.hp_state;
            self.hp_state = self.hp_state * hp_alpha + in_l * (1.0 - hp_alpha);
            let dl = hp_l * self.drive;
            let harm_l = (dl.sin() + 0.5 * dl.powi(2)).clamp(-1.0, 1.0);

            let hp_r = in_r - self.hp_state_r;
            self.hp_state_r = self.hp_state_r * hp_alpha + in_r * (1.0 - hp_alpha);
            let dr = hp_r * self.drive;
            let harm_r = (dr.sin() + 0.5 * dr.powi(2)).clamp(-1.0, 1.0);

            outputs[0][i] = in_l + harm_l * self.blend;
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = in_r + harm_r * self.blend;
            }
            for out_ch in outputs.iter_mut().skip(2) {
                if i < out_ch.len() {
                    out_ch[i] = in_l + harm_l * self.blend;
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
    fn test_effect_delay_and_reverb() {
        let transport = Transport::new(44100, 120.0);
        let ctx = ProcessContext::from_transport(&transport);

        let mut delay = EffectDelay::new(0.1, 0.5, 0.5);
        let mut reverb = EffectReverb::new(0.8, 0.4);

        let in_buf = vec![1.0f32; 64];
        let mut out_delay = vec![0.0f32; 64];
        let mut out_rev = vec![0.0f32; 64];

        delay.process_block(&[&in_buf[..]], &mut [&mut out_delay[..]], &ctx);
        reverb.process_block(&[&in_buf[..]], &mut [&mut out_rev[..]], &ctx);

        assert!(out_delay.iter().any(|v| *v != 0.0));
        assert!(out_rev.iter().any(|v| *v != 0.0));
    }

    #[test]
    fn test_effect_delay_full_time_at_96khz() {
        let ctx = ProcessContext::new(96000, 120.0, 0);
        let mut delay = EffectDelay::new(0.8, 0.0, 1.0);
        let total = 80000;
        let mut in_buf = vec![0.0f32; total];
        in_buf[0] = 1.0;
        let mut out_l = vec![0.0f32; total];
        let mut out_r = vec![0.0f32; total];
        delay.process_block(
            &[&in_buf[..], &in_buf[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );
        // 0.8 s at 96 kHz = 76800 samples (previously truncated to 44099 samples)
        assert!(
            out_l[76800].abs() > 0.1,
            "expected echo at 76800, got {}",
            out_l[76800]
        );
        assert!(out_l[44099].abs() < 1e-5);
    }

    #[test]
    fn test_effect_reverb_scales_with_sample_rate() {
        let mut rev_44 = EffectReverb::new(0.7, 1.0);
        let mut rev_96 = EffectReverb::new(0.7, 1.0);
        let ctx_44 = ProcessContext::new(44100, 120.0, 0);
        let ctx_96 = ProcessContext::new(96000, 120.0, 0);
        let mut in_44 = vec![0.0f32; 4000];
        let mut in_96 = vec![0.0f32; 8000];
        in_44[0] = 1.0;
        in_96[0] = 1.0;
        let mut out_44 = vec![0.0f32; 4000];
        let mut out_96 = vec![0.0f32; 8000];
        rev_44.process_block(&[&in_44[..]], &mut [&mut out_44[..]], &ctx_44);
        rev_96.process_block(&[&in_96[..]], &mut [&mut out_96[..]], &ctx_96);
        let first_44 = out_44
            .iter()
            .position(|v| v.abs() > 1e-5)
            .expect("44.1k echo");
        let first_96 = out_96
            .iter()
            .position(|v| v.abs() > 1e-5)
            .expect("96k echo");
        assert!(first_96 > (first_44 as f32 * 1.9) as usize);
        assert!(out_96.iter().all(|v| v.is_finite()));
    }
}
