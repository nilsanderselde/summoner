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

//! Glitch & creative audio processors (Amplitude Gating, Stutter, Shuffle, Tape Stop/Start, Reverse).

use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

/// Square wave amplitude gating / chopper effect.
#[derive(Debug)]
pub struct GlitchGate {
    pub rate_hz: f32,
    pub pulse_width: f32, // 0.0 to 1.0
    pub phase: f32,
}

impl GlitchGate {
    pub fn new(rate_hz: f32, pulse_width: f32) -> Self {
        Self {
            rate_hz: rate_hz.max(0.1),
            pulse_width: pulse_width.clamp(0.01, 0.99),
            phase: 0.0,
        }
    }
}

impl SignalProcessor for GlitchGate {
    fn name(&self) -> &str {
        "GlitchGate"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.rate_hz = value.clamp(0.1, 2000.0),
                1 => self.pulse_width = value.clamp(0.01, 0.99),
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
        if ctx.sample_rate == 0 || outputs.is_empty() {
            return;
        }

        let dt = self.rate_hz / ctx.sample_rate as f32;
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

            let gate_mult = if self.phase < self.pulse_width {
                1.0
            } else {
                0.0
            };
            self.phase = (self.phase + dt) % 1.0;

            if i < outputs[0].len() {
                outputs[0][i] = in_l * gate_mult;
            }
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = in_r * gate_mult;
            }
        }
    }
}

/// True-stereo beat-repeat / stutter buffer effect.
#[derive(Debug)]
pub struct GlitchStutter {
    pub stutter_active: bool,
    pub stutter_len_frames: usize,
    buffer: [f32; 4096],
    buffer_r: [f32; 4096],
    write_pos: usize,
    stutter_pos: usize,
    start_idx: usize,
}

impl GlitchStutter {
    pub fn new(stutter_len_frames: usize) -> Self {
        Self {
            stutter_active: false,
            stutter_len_frames: stutter_len_frames.clamp(64, 4095),
            buffer: [0.0; 4096],
            buffer_r: [0.0; 4096],
            write_pos: 0,
            stutter_pos: 0,
            start_idx: 0,
        }
    }

    pub fn set_active(&mut self, active: bool) {
        if active && !self.stutter_active {
            self.stutter_pos = 0;
            self.start_idx = (self.write_pos + 4096 - self.stutter_len_frames) % 4096;
        }
        self.stutter_active = active;
    }
}

impl SignalProcessor for GlitchStutter {
    fn name(&self) -> &str {
        "GlitchStutter"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.set_active(value >= 0.5),
                1 => self.stutter_len_frames = value.round().clamp(64.0, 4095.0) as usize,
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

            self.buffer[self.write_pos] = in_l;
            self.buffer_r[self.write_pos] = in_r;
            let (out_l, out_r) = if self.stutter_active {
                let read_idx = (self.start_idx + self.stutter_pos) % 4096;
                self.stutter_pos = (self.stutter_pos + 1) % self.stutter_len_frames;
                (self.buffer[read_idx], self.buffer_r[read_idx])
            } else {
                (in_l, in_r)
            };

            self.write_pos = (self.write_pos + 1) % 4096;

            if i < outputs[0].len() {
                outputs[0][i] = out_l;
            }
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = out_r;
            }
        }
    }
}

/// True-stereo micro-timing swing and shuffle delay.
#[derive(Debug)]
pub struct GlitchShuffle {
    pub shuffle_amount: f32, // 0.0 to 1.0
    buffer: [f32; 1024],
    buffer_r: [f32; 1024],
    write_pos: usize,
}

impl GlitchShuffle {
    pub fn new(shuffle_amount: f32) -> Self {
        Self {
            shuffle_amount: shuffle_amount.clamp(0.0, 1.0),
            buffer: [0.0; 1024],
            buffer_r: [0.0; 1024],
            write_pos: 0,
        }
    }
}

impl SignalProcessor for GlitchShuffle {
    fn name(&self) -> &str {
        "GlitchShuffle"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id: 0, value } = *event {
            if value.is_finite() {
                self.shuffle_amount = value.clamp(0.0, 1.0);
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

        let delay_frames = (self.shuffle_amount * 200.0) as usize;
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

            self.buffer[self.write_pos] = in_l;
            self.buffer_r[self.write_pos] = in_r;
            let read_idx = (self.write_pos + 1024 - delay_frames) % 1024;
            let out_l = self.buffer[read_idx];
            let out_r = self.buffer_r[read_idx];
            self.write_pos = (self.write_pos + 1) % 1024;

            if i < outputs[0].len() {
                outputs[0][i] = out_l;
            }
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = out_r;
            }
        }
    }
}

/// True-stereo tape stop & tape start pitch deceleration/acceleration envelope processor.
#[derive(Debug)]
pub struct TapeStop {
    pub is_stopping: bool,
    pub speed: f32, // 0.0 to 1.0
    pub stop_time_sec: f32,
    pub start_time_sec: f32,
    buffer: [f32; 8192],
    buffer_r: [f32; 8192],
    write_pos: usize,
    read_pos: f32,
}

impl TapeStop {
    pub fn new(stop_time_sec: f32, start_time_sec: f32) -> Self {
        Self {
            is_stopping: false,
            speed: 1.0,
            stop_time_sec: stop_time_sec.max(0.05),
            start_time_sec: start_time_sec.max(0.05),
            buffer: [0.0; 8192],
            buffer_r: [0.0; 8192],
            write_pos: 0,
            read_pos: 0.0,
        }
    }

    pub fn trigger_stop(&mut self, stopping: bool) {
        self.is_stopping = stopping;
    }
}

impl SignalProcessor for TapeStop {
    fn name(&self) -> &str {
        "TapeStop"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.trigger_stop(value >= 0.5),
                1 => self.stop_time_sec = value.clamp(0.05, 5.0),
                2 => self.start_time_sec = value.clamp(0.05, 5.0),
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
        if ctx.sample_rate == 0 || outputs.is_empty() {
            return;
        }

        let dt = 1.0 / ctx.sample_rate as f32;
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

            self.buffer[self.write_pos] = in_l;
            self.buffer_r[self.write_pos] = in_r;

            if self.is_stopping {
                self.speed = (self.speed - dt / self.stop_time_sec).max(0.0);
            } else {
                self.speed = (self.speed + dt / self.start_time_sec).min(1.0);
            }

            self.read_pos = (self.read_pos + self.speed) % 8192.0;
            let read_idx = self.read_pos.floor() as usize;
            let frac = self.read_pos % 1.0;
            let next_idx = (read_idx + 1) % 8192;

            let (out_l, out_r) = if self.speed <= 0.001 {
                (0.0, 0.0)
            } else {
                (
                    self.buffer[read_idx] * (1.0 - frac) + self.buffer[next_idx] * frac,
                    self.buffer_r[read_idx] * (1.0 - frac) + self.buffer_r[next_idx] * frac,
                )
            };

            self.write_pos = (self.write_pos + 1) % 8192;

            if i < outputs[0].len() {
                outputs[0][i] = out_l;
            }
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = out_r;
            }
        }
    }
}

/// True-stereo real-time audio reverser buffer playback effect.
#[derive(Debug)]
pub struct AudioReverse {
    pub block_size: usize,
    buffer_a: [f32; 2048],
    buffer_b: [f32; 2048],
    buffer_a_r: [f32; 2048],
    buffer_b_r: [f32; 2048],
    write_a: bool,
    pos: usize,
}

impl AudioReverse {
    pub fn new(block_size: usize) -> Self {
        Self {
            block_size: block_size.clamp(64, 2048),
            buffer_a: [0.0; 2048],
            buffer_b: [0.0; 2048],
            buffer_a_r: [0.0; 2048],
            buffer_b_r: [0.0; 2048],
            write_a: true,
            pos: 0,
        }
    }
}

impl SignalProcessor for AudioReverse {
    fn name(&self) -> &str {
        "AudioReverse"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id: 0, value } = *event {
            if value.is_finite() {
                self.block_size = value.round().clamp(64.0, 2048.0) as usize;
                self.pos = self.pos.min(self.block_size - 1);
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

            let (out_l, out_r) = if self.write_a {
                self.buffer_a[self.pos] = in_l;
                self.buffer_a_r[self.pos] = in_r;
                let rev_idx = self.block_size - 1 - self.pos;
                (self.buffer_b[rev_idx], self.buffer_b_r[rev_idx])
            } else {
                self.buffer_b[self.pos] = in_l;
                self.buffer_b_r[self.pos] = in_r;
                let rev_idx = self.block_size - 1 - self.pos;
                (self.buffer_a[rev_idx], self.buffer_a_r[rev_idx])
            };

            self.pos += 1;
            if self.pos >= self.block_size {
                self.pos = 0;
                self.write_a = !self.write_a;
            }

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
    use summoner_core::transport::Transport;

    #[test]
    fn test_glitch_gate() {
        let transport = Transport::new(44100, 120.0);
        let ctx = ProcessContext::from_transport(&transport);

        let mut gate = GlitchGate::new(1000.0, 0.5);
        let in_buf = vec![1.0f32; 64];
        let mut out_buf = vec![0.0f32; 64];

        gate.process_block(&[&in_buf[..]], &mut [&mut out_buf[..]], &ctx);
        assert!(out_buf.contains(&1.0));
        assert!(out_buf.contains(&0.0));
    }

    #[test]
    fn test_tape_stop_and_reverse() {
        let transport = Transport::new(44100, 120.0);
        let ctx = ProcessContext::from_transport(&transport);

        let mut tape = TapeStop::new(0.5, 0.5);
        tape.trigger_stop(true);

        let mut reverse = AudioReverse::new(64);

        let in_buf = vec![0.8f32; 64];
        let mut out_tape = vec![0.0f32; 64];
        let mut out_rev = vec![0.0f32; 64];

        tape.process_block(&[&in_buf[..]], &mut [&mut out_tape[..]], &ctx);
        reverse.process_block(&[&in_buf[..]], &mut [&mut out_rev[..]], &ctx);

        assert!(tape.speed < 1.0);
    }

    #[test]
    fn test_glitch_fx_stereo_and_set_param() {
        use summoner_core::node::NodeEvent;
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let in_l = [0.7f32; 128];
        let in_r = [0.0f32; 128];
        let mut out_l = [0.0f32; 128];
        let mut out_r = [0.0f32; 128];

        let mut gate = GlitchGate::new(100.0, 0.5);
        gate.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::NAN,
            },
            &ctx,
        );
        assert!((gate.rate_hz - 100.0).abs() < 1e-6);
        gate.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().any(|v| v.abs() > 0.5));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));

        let mut stutter = GlitchStutter::new(64);
        stutter.handle_event(&NodeEvent::SetParam { id: 0, value: 1.0 }, &ctx);
        stutter.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(stutter.stutter_active);
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));

        let mut shuffle = GlitchShuffle::new(0.2);
        shuffle.handle_event(&NodeEvent::SetParam { id: 0, value: 0.5 }, &ctx);
        assert!((shuffle.shuffle_amount - 0.5).abs() < 1e-6);
        shuffle.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().any(|v| v.abs() > 0.5));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));

        let mut rev = AudioReverse::new(64);
        rev.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::INFINITY,
            },
            &ctx,
        );
        assert_eq!(rev.block_size, 64);
        rev.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().any(|v| v.abs() > 0.5));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));
    }
}
