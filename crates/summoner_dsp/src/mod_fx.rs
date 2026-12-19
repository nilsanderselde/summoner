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
use std::f32::consts::TAU;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

const CHORUS_BUF_SIZE: usize = 4800; // ~100ms at 48kHz
const FLANGER_BUF_SIZE: usize = 1024; // ~20ms at 48kHz
const MAX_PHASER_STAGES: usize = 6;

/// True-stereo Chorus effect using quadrature LFO-modulated delay lines.
#[derive(Debug)]
pub struct EffectChorus {
    pub depth: f32, // 0.0 to 1.0
    pub rate_hz: f32,
    pub mix: f32,
    buffer: [f32; CHORUS_BUF_SIZE],
    buffer_r: [f32; CHORUS_BUF_SIZE],
    write_pos: usize,
    lfo_phase: f32,
}

impl EffectChorus {
    pub fn new() -> Self {
        Self {
            depth: 0.5,
            rate_hz: 1.5,
            mix: 0.5,
            buffer: [0.0; CHORUS_BUF_SIZE],
            buffer_r: [0.0; CHORUS_BUF_SIZE],
            write_pos: 0,
            lfo_phase: 0.0,
        }
    }
}

impl Default for EffectChorus {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalProcessor for EffectChorus {
    fn name(&self) -> &str {
        "EffectChorus"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.rate_hz = value.clamp(0.05, 10.0),
                1 => self.depth = value.clamp(0.0, 1.0),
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
        let sample_rate = if ctx.sample_rate > 0 {
            ctx.sample_rate as f32
        } else {
            44100.0
        };
        let num_samples = outputs[0].len();
        let dt = self.rate_hz / sample_rate;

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

            let lfo_l = (self.lfo_phase * TAU).sin() * 0.5 + 0.5;
            let lfo_r = ((self.lfo_phase + 0.25) * TAU).sin() * 0.5 + 0.5;
            self.lfo_phase = (self.lfo_phase + dt) % 1.0;

            let delay_l = (0.010 + lfo_l * 0.015 * self.depth) * sample_rate; // 10ms..25ms delay
            let read_l =
                (self.write_pos as f32 + CHORUS_BUF_SIZE as f32 - delay_l) % CHORUS_BUF_SIZE as f32;
            let rl_floor = read_l.floor() as usize;
            let fl = read_l - rl_floor as f32;
            let wet_l = self.buffer[rl_floor % CHORUS_BUF_SIZE]
                + fl * (self.buffer[(rl_floor + 1) % CHORUS_BUF_SIZE]
                    - self.buffer[rl_floor % CHORUS_BUF_SIZE]);

            let delay_r = (0.010 + lfo_r * 0.015 * self.depth) * sample_rate;
            let read_r =
                (self.write_pos as f32 + CHORUS_BUF_SIZE as f32 - delay_r) % CHORUS_BUF_SIZE as f32;
            let rr_floor = read_r.floor() as usize;
            let fr = read_r - rr_floor as f32;
            let wet_r = self.buffer_r[rr_floor % CHORUS_BUF_SIZE]
                + fr * (self.buffer_r[(rr_floor + 1) % CHORUS_BUF_SIZE]
                    - self.buffer_r[rr_floor % CHORUS_BUF_SIZE]);

            let out_l = in_l * (1.0 - self.mix) + wet_l * self.mix;
            let out_r = in_r * (1.0 - self.mix) + wet_r * self.mix;

            self.write_pos = (self.write_pos + 1) % CHORUS_BUF_SIZE;

            if i < outputs[0].len() {
                outputs[0][i] = out_l;
            }
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = out_r;
            }
        }
    }
}

/// True-stereo Flanger effect with feedback loop and quadrature modulation delay.
#[derive(Debug)]
pub struct EffectFlanger {
    pub depth: f32,
    pub feedback: f32,
    pub rate_hz: f32,
    pub mix: f32,
    buffer: [f32; FLANGER_BUF_SIZE],
    buffer_r: [f32; FLANGER_BUF_SIZE],
    write_pos: usize,
    lfo_phase: f32,
}

impl EffectFlanger {
    pub fn new() -> Self {
        Self {
            depth: 0.7,
            feedback: 0.5,
            rate_hz: 0.5,
            mix: 0.5,
            buffer: [0.0; FLANGER_BUF_SIZE],
            buffer_r: [0.0; FLANGER_BUF_SIZE],
            write_pos: 0,
            lfo_phase: 0.0,
        }
    }
}

impl Default for EffectFlanger {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalProcessor for EffectFlanger {
    fn name(&self) -> &str {
        "EffectFlanger"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.rate_hz = value.clamp(0.05, 10.0),
                1 => self.depth = value.clamp(0.0, 1.0),
                2 => self.feedback = value.clamp(-0.95, 0.95),
                3 => self.mix = value.clamp(0.0, 1.0),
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
        let sample_rate = if ctx.sample_rate > 0 {
            ctx.sample_rate as f32
        } else {
            44100.0
        };
        let num_samples = outputs[0].len();
        let dt = self.rate_hz / sample_rate;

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

            let lfo_l = (self.lfo_phase * TAU).sin() * 0.5 + 0.5;
            let lfo_r = ((self.lfo_phase + 0.25) * TAU).sin() * 0.5 + 0.5;
            self.lfo_phase = (self.lfo_phase + dt) % 1.0;

            let delay_l = (0.001 + lfo_l * 0.005 * self.depth) * sample_rate; // 1ms..6ms delay
            let read_l = (self.write_pos as f32 + FLANGER_BUF_SIZE as f32 - delay_l)
                % FLANGER_BUF_SIZE as f32;
            let rl_floor = read_l.floor() as usize;
            let fl = read_l - rl_floor as f32;
            let wet_l = self.buffer[rl_floor % FLANGER_BUF_SIZE]
                + fl * (self.buffer[(rl_floor + 1) % FLANGER_BUF_SIZE]
                    - self.buffer[rl_floor % FLANGER_BUF_SIZE]);

            let delay_r = (0.001 + lfo_r * 0.005 * self.depth) * sample_rate;
            let read_r = (self.write_pos as f32 + FLANGER_BUF_SIZE as f32 - delay_r)
                % FLANGER_BUF_SIZE as f32;
            let rr_floor = read_r.floor() as usize;
            let fr = read_r - rr_floor as f32;
            let wet_r = self.buffer_r[rr_floor % FLANGER_BUF_SIZE]
                + fr * (self.buffer_r[(rr_floor + 1) % FLANGER_BUF_SIZE]
                    - self.buffer_r[rr_floor % FLANGER_BUF_SIZE]);

            self.buffer[self.write_pos] = in_l + wet_l * self.feedback;
            self.buffer_r[self.write_pos] = in_r + wet_r * self.feedback;
            self.write_pos = (self.write_pos + 1) % FLANGER_BUF_SIZE;

            let out_l = in_l * (1.0 - self.mix) + wet_l * self.mix;
            let out_r = in_r * (1.0 - self.mix) + wet_r * self.mix;

            if i < outputs[0].len() {
                outputs[0][i] = out_l;
            }
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = out_r;
            }
        }
    }
}

/// All-pass stage for Phaser.
#[derive(Debug, Default, Clone, Copy)]
struct AllPassStage {
    x1: f32,
    y1: f32,
}

impl AllPassStage {
    fn process(&mut self, input: f32, a: f32) -> f32 {
        let output = -a * input + self.x1 + a * self.y1;
        self.x1 = input;
        self.y1 = output;
        output
    }
}

/// True-stereo multi-stage Phaser effect using cascading all-pass filters.
#[derive(Debug)]
pub struct EffectPhaser {
    pub depth: f32,
    pub feedback: f32,
    pub rate_hz: f32,
    pub stages: u8,
    pub mix: f32,
    stages_buf: [AllPassStage; MAX_PHASER_STAGES],
    stages_buf_r: [AllPassStage; MAX_PHASER_STAGES],
    lfo_phase: f32,
    last_feedback: f32,
    last_feedback_r: f32,
}

impl EffectPhaser {
    pub fn new() -> Self {
        Self {
            depth: 0.8,
            feedback: 0.4,
            rate_hz: 0.5,
            stages: 4,
            mix: 0.5,
            stages_buf: [AllPassStage::default(); MAX_PHASER_STAGES],
            stages_buf_r: [AllPassStage::default(); MAX_PHASER_STAGES],
            lfo_phase: 0.0,
            last_feedback: 0.0,
            last_feedback_r: 0.0,
        }
    }
}

impl Default for EffectPhaser {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalProcessor for EffectPhaser {
    fn name(&self) -> &str {
        "EffectPhaser"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.rate_hz = value.clamp(0.05, 10.0),
                1 => self.depth = value.clamp(0.0, 1.0),
                2 => self.feedback = value.clamp(-0.95, 0.95),
                3 => self.stages = value.round().clamp(1.0, MAX_PHASER_STAGES as f32) as u8,
                4 => self.mix = value.clamp(0.0, 1.0),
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
        let sample_rate = if ctx.sample_rate > 0 {
            ctx.sample_rate as f32
        } else {
            44100.0
        };
        let num_samples = outputs[0].len();
        let dt = self.rate_hz / sample_rate;
        let num_stages = (self.stages as usize).clamp(1, MAX_PHASER_STAGES);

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

            let lfo_l = (self.lfo_phase * TAU).sin() * 0.5 + 0.5;
            let lfo_r = ((self.lfo_phase + 0.25) * TAU).sin() * 0.5 + 0.5;
            self.lfo_phase = (self.lfo_phase + dt) % 1.0;

            let min_freq = 200.0;
            let max_freq = 4000.0;
            let w0_l = TAU * (min_freq + lfo_l * (max_freq - min_freq) * self.depth) / sample_rate;
            let t_l = (w0_l * 0.5).clamp(1e-4, 1.4).tan();
            let a_l = (1.0 - t_l) / (1.0 + t_l);
            let w0_r = TAU * (min_freq + lfo_r * (max_freq - min_freq) * self.depth) / sample_rate;
            let t_r = (w0_r * 0.5).clamp(1e-4, 1.4).tan();
            let a_r = (1.0 - t_r) / (1.0 + t_r);

            let mut stage_l = in_l + self.last_feedback * self.feedback;
            for stage in self.stages_buf.iter_mut().take(num_stages) {
                stage_l = stage.process(stage_l, a_l);
            }
            self.last_feedback = stage_l;

            let mut stage_r = in_r + self.last_feedback_r * self.feedback;
            for stage in self.stages_buf_r.iter_mut().take(num_stages) {
                stage_r = stage.process(stage_r, a_r);
            }
            self.last_feedback_r = stage_r;

            let out_l = in_l * (1.0 - self.mix) + stage_l * self.mix;
            let out_r = in_r * (1.0 - self.mix) + stage_r * self.mix;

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
    fn test_mod_fx_processing() {
        let transport = Transport::new(44100, 120.0);
        let ctx = ProcessContext::from_transport(&transport);

        let mut chorus = EffectChorus::new();
        let mut flanger = EffectFlanger::new();
        let mut phaser = EffectPhaser::new();

        let input_buf: Vec<f32> = (0..512).map(|i| (i as f32 * 0.05).sin()).collect();
        let mut out_buf = vec![0.0f32; 512];

        chorus.process_block(&[&input_buf[..]], &mut [&mut out_buf[..]], &ctx);
        assert!(
            out_buf.iter().any(|&v| v != 0.0),
            "Chorus output should not be zero"
        );

        flanger.process_block(&[&input_buf[..]], &mut [&mut out_buf[..]], &ctx);
        assert!(
            out_buf.iter().any(|&v| v != 0.0),
            "Flanger output should not be zero"
        );

        phaser.process_block(&[&input_buf[..]], &mut [&mut out_buf[..]], &ctx);
        assert!(
            out_buf.iter().any(|&v| v != 0.0),
            "Phaser output should not be zero"
        );
    }

    #[test]
    fn test_mod_fx_stereo_and_set_param_guards() {
        use summoner_core::node::NodeEvent;
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let in_l: Vec<f32> = (0..1024).map(|i| (i as f32 * 0.07).sin() * 0.8).collect();
        let in_r = vec![0.0f32; 1024];
        let mut out_l = vec![0.0f32; 1024];
        let mut out_r = vec![0.0f32; 1024];

        let mut chorus = EffectChorus::new();
        chorus.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::NAN,
            },
            &ctx,
        );
        assert!((chorus.rate_hz - 1.5).abs() < 1e-6);
        chorus.handle_event(&NodeEvent::SetParam { id: 0, value: 3.0 }, &ctx);
        chorus.handle_event(&NodeEvent::SetParam { id: 1, value: 0.9 }, &ctx);
        chorus.handle_event(&NodeEvent::SetParam { id: 2, value: 0.8 }, &ctx);
        chorus.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().any(|v| v.abs() > 0.1));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));

        let mut flanger = EffectFlanger::new();
        flanger.handle_event(
            &NodeEvent::SetParam {
                id: 2,
                value: f32::INFINITY,
            },
            &ctx,
        );
        assert!((flanger.feedback - 0.5).abs() < 1e-6);
        flanger.handle_event(&NodeEvent::SetParam { id: 3, value: 0.7 }, &ctx);
        flanger.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().any(|v| v.abs() > 0.1));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));

        let mut phaser = EffectPhaser::new();
        phaser.handle_event(
            &NodeEvent::SetParam {
                id: 3,
                value: f32::NAN,
            },
            &ctx,
        );
        assert_eq!(phaser.stages, 4);
        phaser.handle_event(&NodeEvent::SetParam { id: 3, value: 6.0 }, &ctx);
        phaser.handle_event(&NodeEvent::SetParam { id: 4, value: 0.8 }, &ctx);
        phaser.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().any(|v| v.abs() > 0.1));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));

        // Verify phaser stays finite & active at both low (22.05 kHz) and hi-res (96 kHz) rates
        for sr in [22050u32, 96000u32] {
            let sr_ctx = ProcessContext::new(sr, 120.0, 0);
            let mut p = EffectPhaser::new();
            p.depth = 1.0;
            p.mix = 1.0;
            p.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &sr_ctx);
            assert!(out_l.iter().all(|v| v.is_finite()));
            assert!(out_l.iter().any(|v| v.abs() > 0.05));
        }
    }
}
