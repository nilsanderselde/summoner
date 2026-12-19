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

//! Real-time Pitch Shifter processor node using overlap-add delay modulation.

use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

const BUFFER_SIZE: usize = 8192;
const GRAIN_SIZE: f32 = 2048.0;

/// True-stereo pitch shifter DSP node operating in semitones (-24.0 to +24.0).
#[derive(Debug)]
pub struct PitchShifterNode {
    pub semitones: f32,
    pub mix: f32,
    buffer: Vec<f32>,
    buffer_r: Vec<f32>,
    write_pos: usize,
    read_pos_a: f32,
    read_pos_b: f32,
}

impl PitchShifterNode {
    pub fn new(semitones: f32) -> Self {
        Self {
            semitones: semitones.clamp(-24.0, 24.0),
            mix: 1.0,
            buffer: vec![0.0; BUFFER_SIZE],
            buffer_r: vec![0.0; BUFFER_SIZE],
            write_pos: 0,
            read_pos_a: 0.0,
            read_pos_b: GRAIN_SIZE * 0.5,
        }
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        self.process_stereo_sample(input, input).0
    }

    pub fn process_stereo_sample(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        if self.semitones == 0.0 {
            return (in_l, in_r);
        }

        self.buffer[self.write_pos] = in_l;
        self.buffer_r[self.write_pos] = in_r;
        let ratio = 2.0f32.powf(self.semitones / 12.0);
        let speed = 1.0 - ratio;

        // Wrap grain delay offsets within [0, GRAIN_SIZE) so reads never overtake write_pos
        // or read stale future buffer samples when shifting upward.
        self.read_pos_a = (self.read_pos_a + speed).rem_euclid(GRAIN_SIZE);
        self.read_pos_b = (self.read_pos_b + speed).rem_euclid(GRAIN_SIZE);

        let phase_a = self.read_pos_a / GRAIN_SIZE;
        let phase_b = self.read_pos_b / GRAIN_SIZE;

        let win_a = (phase_a * std::f32::consts::PI).sin();
        let win_b = (phase_b * std::f32::consts::PI).sin();

        let read_delay_a = 2.0 + self.read_pos_a;
        let read_delay_b = 2.0 + self.read_pos_b;
        let idx_a = (self.write_pos as f32 - read_delay_a).rem_euclid(BUFFER_SIZE as f32);
        let idx_b = (self.write_pos as f32 - read_delay_b).rem_euclid(BUFFER_SIZE as f32);

        let ia0 = idx_a.floor() as usize % BUFFER_SIZE;
        let ia1 = (ia0 + 1) % BUFFER_SIZE;
        let fa = idx_a - idx_a.floor();
        let ib0 = idx_b.floor() as usize % BUFFER_SIZE;
        let ib1 = (ib0 + 1) % BUFFER_SIZE;
        let fb = idx_b - idx_b.floor();
        let denom = win_a + win_b + 1e-6;

        let sample_al = self.buffer[ia0] * (1.0 - fa) + self.buffer[ia1] * fa;
        let sample_bl = self.buffer[ib0] * (1.0 - fb) + self.buffer[ib1] * fb;
        let shifted_l = (sample_al * win_a + sample_bl * win_b) / denom;

        let sample_ar = self.buffer_r[ia0] * (1.0 - fa) + self.buffer_r[ia1] * fa;
        let sample_br = self.buffer_r[ib0] * (1.0 - fb) + self.buffer_r[ib1] * fb;
        let shifted_r = (sample_ar * win_a + sample_br * win_b) / denom;

        self.write_pos = (self.write_pos + 1) % BUFFER_SIZE;

        (
            in_l * (1.0 - self.mix) + shifted_l * self.mix,
            in_r * (1.0 - self.mix) + shifted_r * self.mix,
        )
    }
}

impl Default for PitchShifterNode {
    fn default() -> Self {
        Self::new(0.0)
    }
}

impl SignalProcessor for PitchShifterNode {
    fn name(&self) -> &str {
        "PitchShifterNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.semitones = value.clamp(-24.0, 24.0),
                1 => self.mix = value.clamp(0.0, 1.0),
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
    fn test_pitch_shifter() {
        let mut shifter = PitchShifterNode::new(5.0);
        let out = shifter.process_sample(0.5);
        assert!(out.is_finite());
    }

    #[test]
    fn test_pitch_shifter_stereo_and_set_param() {
        use summoner_core::node::NodeEvent;
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let mut shifter = PitchShifterNode::new(7.0);
        shifter.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::NAN,
            },
            &ctx,
        );
        assert!((shifter.semitones - 7.0).abs() < 1e-6);
        shifter.handle_event(&NodeEvent::SetParam { id: 0, value: 12.0 }, &ctx);
        let in_l = [0.6f32; 2048];
        let in_r = [0.0f32; 2048];
        let mut out_l = [0.0f32; 2048];
        let mut out_r = [0.0f32; 2048];
        shifter.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().any(|v| v.abs() > 0.1));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));
    }
}
