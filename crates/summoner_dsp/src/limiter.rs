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

use crate::traits::SignalProcessor;
use std::collections::VecDeque;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

#[derive(Debug)]
pub struct LimiterNode {
    pub ceiling: f32,
    pub release_time: f32,
    lookahead_buffer: VecDeque<f32>,
    lookahead_buffer_r: VecDeque<f32>,
    env: f32,
}

impl LimiterNode {
    pub fn new(lookahead_samples: usize) -> Self {
        let mut buf = VecDeque::new();
        buf.resize(lookahead_samples, 0.0);
        let mut buf_r = VecDeque::new();
        buf_r.resize(lookahead_samples, 0.0);
        Self {
            ceiling: 0.99,
            release_time: 0.1,
            lookahead_buffer: buf,
            lookahead_buffer_r: buf_r,
            env: 0.0,
        }
    }
}

impl SignalProcessor for LimiterNode {
    fn name(&self) -> &str {
        "LimiterNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.ceiling = value.clamp(0.05, 2.0),
                1 => self.release_time = value.clamp(0.005, 2.0),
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
        if input.is_empty() || output.is_empty() || ctx.sample_rate == 0 {
            return;
        }
        let num_samples = input[0].len().min(output[0].len());

        let dt = 1.0 / ctx.sample_rate as f32;
        let release_coeff = (-dt / self.release_time.max(0.001)).exp();

        for i in 0..num_samples {
            let x_l = input[0][i];
            let x_r = if input.len() > 1 && i < input[1].len() {
                input[1][i]
            } else {
                x_l
            };

            let target_env = x_l.abs().max(x_r.abs());
            if target_env > self.env {
                self.env = target_env;
            } else {
                self.env *= release_coeff;
            }

            let delayed_l = self.lookahead_buffer.pop_front().unwrap_or(0.0);
            self.lookahead_buffer.push_back(x_l);
            let delayed_r = self.lookahead_buffer_r.pop_front().unwrap_or(0.0);
            self.lookahead_buffer_r.push_back(x_r);

            let gain = if self.env > self.ceiling {
                self.ceiling / self.env
            } else {
                1.0
            };

            output[0][i] = delayed_l * gain;
            if output.len() > 1 && i < output[1].len() {
                output[1][i] = delayed_r * gain;
            }
            for ch in output.iter_mut().skip(2) {
                if i < ch.len() {
                    ch[i] = delayed_l * gain;
                }
            }
        }
    }
}

/// Final Master Bus Limiter with LUFS target display support.
#[derive(Debug)]
pub struct MasterLimiter {
    pub threshold_db: f32,
    pub ceiling_db: f32,
    pub release_ms: f32,
    pub target_lufs: f32,
    limiter_l: LimiterNode,
    limiter_r: LimiterNode,
}

impl MasterLimiter {
    pub fn new(target_lufs: f32) -> Self {
        let ceiling = 10.0f32.powf(-0.1 / 20.0); // -0.1 dB ceiling
        let mut l_l = LimiterNode::new(64);
        let mut l_r = LimiterNode::new(64);
        l_l.ceiling = ceiling;
        l_r.ceiling = ceiling;
        Self {
            threshold_db: -0.1,
            ceiling_db: -0.1,
            release_ms: 100.0,
            target_lufs,
            limiter_l: l_l,
            limiter_r: l_r,
        }
    }

    pub fn process_stereo_block(&mut self, left: &mut [f32], right: &mut [f32], sample_rate: u32) {
        let ceiling_lin = 10.0f32.powf(self.ceiling_db / 20.0);
        self.limiter_l.ceiling = ceiling_lin;
        self.limiter_r.ceiling = ceiling_lin;
        self.limiter_l.release_time = (self.release_ms * 0.001).max(0.001);
        self.limiter_r.release_time = (self.release_ms * 0.001).max(0.001);

        let dt = 1.0 / sample_rate as f32;
        let rel_coeff = (-dt / self.limiter_l.release_time).exp();

        for i in 0..left.len().min(right.len()) {
            let xl = left[i];
            let xr = right[i];

            let peak = xl.abs().max(xr.abs());
            if peak > self.limiter_l.env {
                self.limiter_l.env = peak;
            } else {
                self.limiter_l.env *= rel_coeff;
            }

            let gain = if self.limiter_l.env > ceiling_lin {
                ceiling_lin / self.limiter_l.env
            } else {
                1.0
            };

            left[i] = xl * gain;
            right[i] = xr * gain;
        }
    }
}
