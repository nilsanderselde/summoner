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

#![allow(clippy::all)]

use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RingModWaveform {
    Sine,
    Triangle,
    Saw,
    Square,
}

pub struct RingModulator {
    phase: f32,
    pub freq: f32,
    pub waveform: RingModWaveform,
}

impl RingModulator {
    pub fn new() -> Self {
        Self {
            phase: 0.0,
            freq: 100.0,
            waveform: RingModWaveform::Sine,
        }
    }

    pub fn carrier_sample(&self, phase: f32) -> f32 {
        use std::f32::consts::PI;
        match self.waveform {
            RingModWaveform::Sine => (2.0 * PI * phase).sin(),
            RingModWaveform::Triangle => (2.0 * (2.0 * phase - 1.0).abs()) - 1.0,
            RingModWaveform::Saw => 2.0 * phase - 1.0,
            RingModWaveform::Square => {
                if phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
        }
    }
}

impl SignalProcessor for RingModulator {
    fn name(&self) -> &str {
        "RingModulator"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.freq = value.clamp(0.1, 8000.0),
                1 => {
                    self.waveform = match value.round() as i32 {
                        1 => RingModWaveform::Triangle,
                        2 => RingModWaveform::Saw,
                        3 => RingModWaveform::Square,
                        _ => RingModWaveform::Sine,
                    };
                }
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
        let sr = (ctx.sample_rate as f32).max(1.0);
        let num_samples = input[0].len().min(output[0].len());
        let dt = 1.0 / sr;
        for i in 0..num_samples {
            let mod_sig = self.carrier_sample(self.phase);
            self.phase = (self.phase + self.freq * dt).fract();
            let in_l = input[0][i];
            let in_r = if input.len() > 1 && i < input[1].len() {
                input[1][i]
            } else {
                in_l
            };
            output[0][i] = in_l * mod_sig;
            if output.len() > 1 && i < output[1].len() {
                output[1][i] = in_r * mod_sig;
            }
            for ch in 2..output.len() {
                if i < output[ch].len() {
                    output[ch][i] = in_l * mod_sig;
                }
            }
        }
    }
}

pub struct FrequencyShifter {
    pub freq: f32,
    phase: f32,
    // 4-stage Niemitalo quadrature Hilbert allpass delay states (2nd-order: x1,x2,y1,y2) per branch, stereo
    ap_x1: [[f32; 8]; 2],
    ap_x2: [[f32; 8]; 2],
    ap_y1: [[f32; 8]; 2],
    ap_y2: [[f32; 8]; 2],
}
impl FrequencyShifter {
    pub fn new() -> Self {
        Self {
            freq: 24.0,
            phase: 0.0,
            ap_x1: [[0.0; 8]; 2],
            ap_x2: [[0.0; 8]; 2],
            ap_y1: [[0.0; 8]; 2],
            ap_y2: [[0.0; 8]; 2],
        }
    }

    #[inline]
    fn hilbert_quadrature(&mut self, ch: usize, x: f32) -> (f32, f32) {
        const COEFFS: [f32; 8] = [
            0.6923878, 0.93606543, 0.98822952, 0.99874884, // Branch I (0..4)
            0.40219211, 0.85617108, 0.97229095, 0.99528848, // Branch Q (4..8)
        ];
        let mut sig_i = x;
        for s in 0..4 {
            let a = COEFFS[s];
            let y = a * a * (sig_i - self.ap_y2[ch][s]) + self.ap_x2[ch][s];
            self.ap_x2[ch][s] = self.ap_x1[ch][s];
            self.ap_x1[ch][s] = sig_i;
            self.ap_y2[ch][s] = self.ap_y1[ch][s];
            self.ap_y1[ch][s] = y;
            sig_i = y;
        }
        let mut sig_q = x;
        for s in 4..8 {
            let a = COEFFS[s];
            let y = a * a * (sig_q - self.ap_y2[ch][s]) + self.ap_x2[ch][s];
            self.ap_x2[ch][s] = self.ap_x1[ch][s];
            self.ap_x1[ch][s] = sig_q;
            self.ap_y2[ch][s] = self.ap_y1[ch][s];
            self.ap_y1[ch][s] = y;
            sig_q = y;
        }
        (sig_i, sig_q)
    }
}
impl SignalProcessor for FrequencyShifter {
    fn name(&self) -> &str {
        "FrequencyShifter"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id: 0, value } = *event {
            if value.is_finite() {
                self.freq = value.clamp(-4000.0, 4000.0);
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
        let sr = (ctx.sample_rate as f32).max(8000.0);
        let num_samples = input[0].len().min(output[0].len());
        let phase_inc = (2.0 * std::f32::consts::PI * self.freq) / sr;
        let ch_count = output.len();

        for i in 0..num_samples {
            let c = self.phase.cos();
            let s = self.phase.sin();
            self.phase = (self.phase + phase_inc).rem_euclid(2.0 * std::f32::consts::PI);

            let in_l = input[0][i];
            let in_r = if input.len() > 1 && i < input[1].len() {
                input[1][i]
            } else {
                in_l
            };
            let (il, ql) = self.hilbert_quadrature(0, in_l);
            let shifted_l = (il * c - ql * s).clamp(-1.0, 1.0);
            output[0][i] = shifted_l;

            if ch_count > 1 && i < output[1].len() {
                let (ir, qr) = self.hilbert_quadrature(1, in_r);
                output[1][i] = (ir * c - qr * s).clamp(-1.0, 1.0);
            }
            for ch in 2..ch_count {
                if i < output[ch].len() {
                    output[ch][i] = shifted_l;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ring_mod_and_freq_shifter_stereo_and_set_param() {
        use summoner_core::node::NodeEvent;
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let in_l = [0.7f32; 64];
        let in_r = [0.0f32; 64];
        let mut out_l = [0.0f32; 64];
        let mut out_r = [0.0f32; 64];

        let mut rm = RingModulator::new();
        rm.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::NAN,
            },
            &ctx,
        );
        assert!((rm.freq - 100.0).abs() < 1e-6);
        rm.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: 440.0,
            },
            &ctx,
        );
        rm.handle_event(&NodeEvent::SetParam { id: 1, value: 3.0 }, &ctx);
        assert_eq!(rm.waveform, RingModWaveform::Square);
        rm.process_block(&[&in_l, &in_r], &mut [&mut out_l, &mut out_r], &ctx);
        assert!(out_l.iter().any(|v| v.abs() > 0.5));
        assert!(out_r.iter().all(|v| v.abs() < 1e-6));

        let mut fs = FrequencyShifter::new();
        fs.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::INFINITY,
            },
            &ctx,
        );
        assert!((fs.freq - 24.0).abs() < 1e-6);
        fs.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: -120.0,
            },
            &ctx,
        );
        assert!((fs.freq + 120.0).abs() < 1e-6);
    }
}
