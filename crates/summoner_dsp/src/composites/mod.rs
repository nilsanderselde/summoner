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

//! Composite Sub-Graph Devices (Aether Synth, Pluck Physical Model, FM Operator Pair, GlitchAetherMachine, CyberpunkSubSynth, AtmosphericPadSynth, GlitchPercussionSynth).

use crate::distortion::{DistortionNode, DistortionType};
use crate::filters::{FilterComb, FilterLadder, FilterSVF};
use crate::glitch::{GlitchGate, TapeStop};
use crate::math::{MathAdd, MathMult, VCA};
use crate::modulators::{EnvADSR, LfoShape, MacroKnob, LFO};
use crate::oscillators::{NoiseGen, NoiseType, OscPulse, OscSaw, OscSine};
use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

/// Macro View parameters for Aether Synth.
#[derive(Debug)]
pub struct AetherMacroView {
    pub osc_mix: MacroKnob,       // 0.0 (Saw) to 1.0 (Pulse)
    pub filter_cutoff: MacroKnob, // 20.0 to 20000.0 Hz
    pub filter_res: MacroKnob,    // 0.0 to 4.0
    pub lfo_speed: MacroKnob,     // Hz
}

/// Composite device: Aether Synth (2-Osc Subtractive + Dual ADSR + LFO PWM).
#[derive(Debug)]
pub struct AetherSynth {
    pub osc_saw: OscSaw,
    pub osc_pulse: OscPulse,
    pub mixer: MathAdd,
    pub filter: FilterLadder,
    pub vca: VCA,
    pub amp_env: EnvADSR,
    pub filter_env: EnvADSR,
    pub lfo: LFO,
    pub macro_view: AetherMacroView,
    room: crate::stereo_room::StereoRoomDecorrelator,
}

impl AetherSynth {
    pub fn new(frequency: f32) -> Self {
        Self {
            osc_saw: OscSaw::new(frequency),
            osc_pulse: OscPulse::new(frequency, 0.5),
            mixer: MathAdd,
            filter: FilterLadder::new(1200.0, 1.0),
            vca: VCA::new(1.0),
            amp_env: EnvADSR::new(0.01, 0.2, 0.8, 0.3),
            filter_env: EnvADSR::new(0.05, 0.3, 0.4, 0.4),
            lfo: LFO::new(2.0, LfoShape::Sine),
            macro_view: AetherMacroView {
                osc_mix: MacroKnob::new(0.5),
                filter_cutoff: MacroKnob::new(0.6),
                filter_res: MacroKnob::new(0.25),
                lfo_speed: MacroKnob::new(0.2),
            },
            room: crate::stereo_room::StereoRoomDecorrelator::new(163, 271, 0.14, 0.06),
        }
    }

    pub fn trigger(&mut self, gate: bool) {
        self.amp_env.trigger(gate);
        self.filter_env.trigger(gate);
    }

    pub fn trigger_note(&mut self, note: u8, ctx: &ProcessContext) {
        self.osc_saw.trigger(note, ctx);
        self.osc_pulse.trigger(note, ctx);
        self.trigger(true);
    }
}

impl SignalProcessor for AetherSynth {
    fn name(&self) -> &str {
        "AetherSynth"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, velocity } => {
                self.vca.gain = velocity;
                self.trigger_note(note, ctx);
            }
            NodeEvent::NoteOff { .. } => {
                self.trigger(false);
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.macro_view.osc_mix.value = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.filter.cutoff = value.clamp(20.0, 20000.0);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.filter.resonance = value.clamp(0.0, 4.0);
            }
            NodeEvent::SetParam { id: 3, value } => {
                self.lfo.frequency = value.clamp(0.01, 50.0);
            }
            NodeEvent::SetParam { .. } => {}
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

        let num_samples = outputs[0].len();
        let base_cutoff = self.filter.cutoff;
        for i in 0..num_samples {
            let lfo_val = self.lfo.process_sample(ctx.sample_rate);
            self.osc_pulse.pulse_width = (0.5 + 0.4 * lfo_val).clamp(0.05, 0.95);

            let saw_val = self.osc_saw.process_sample(ctx.sample_rate);
            let pulse_val = self.osc_pulse.process_sample(ctx.sample_rate);

            let mixed = (1.0 - self.macro_view.osc_mix.value) * saw_val
                + self.macro_view.osc_mix.value * pulse_val;

            let f_env = self.filter_env.process_sample(ctx.sample_rate);
            self.filter.cutoff = (base_cutoff + f_env * 4000.0).clamp(20.0, 20000.0);

            let filtered = self.filter.process_sample(mixed, ctx.sample_rate);
            let a_env = self.amp_env.process_sample(ctx.sample_rate);
            let out_sample = filtered * a_env * self.vca.gain;

            if outputs.len() >= 2 && inputs.is_empty() {
                self.room.write_sample(outputs, i, out_sample);
            } else if outputs.len() >= 2 {
                let (ol, or) = self.room.process_pair(out_sample);
                let in_l = inputs
                    .first()
                    .and_then(|c| c.get(i).copied())
                    .unwrap_or(0.0);
                let in_r = inputs
                    .get(1)
                    .or_else(|| inputs.first())
                    .and_then(|c| c.get(i).copied())
                    .unwrap_or(0.0);
                if i < outputs[0].len() {
                    outputs[0][i] = (in_l + ol).clamp(-1.0, 1.0);
                }
                if i < outputs[1].len() {
                    outputs[1][i] = (in_r + or).clamp(-1.0, 1.0);
                }
                for (ch, out_ch) in outputs.iter_mut().enumerate().skip(2) {
                    if i < out_ch.len() {
                        let in_s = inputs
                            .get(ch)
                            .or_else(|| inputs.first())
                            .and_then(|c| c.get(i).copied())
                            .unwrap_or(0.0);
                        out_ch[i] = (in_s + out_sample).clamp(-1.0, 1.0);
                    }
                }
            } else {
                for (ch, out_ch) in outputs.iter_mut().enumerate() {
                    if i < out_ch.len() {
                        let in_s = inputs
                            .get(ch)
                            .or_else(|| inputs.first())
                            .and_then(|c| c.get(i).copied())
                            .unwrap_or(0.0);
                        out_ch[i] = (in_s + out_sample).clamp(-1.0, 1.0);
                    }
                }
            }
        }
        self.filter.cutoff = base_cutoff;
    }
}

/// Composite device: Pluck (Karplus-Strong physical modeling synth).
#[derive(Debug)]
pub struct PluckSynth {
    pub noise: NoiseGen,
    pub exciter_env: EnvADSR,
    pub comb_filter: FilterComb,
    pub damping_filter: FilterSVF,
    room: crate::stereo_room::StereoRoomDecorrelator,
}

impl PluckSynth {
    pub fn new(frequency: f32) -> Self {
        let mut exciter_env = EnvADSR::new(0.001, 0.015, 0.0, 0.001);
        exciter_env.trigger(true);

        Self {
            noise: NoiseGen::new(NoiseType::White),
            exciter_env,
            comb_filter: FilterComb::new(frequency, 0.98),
            damping_filter: FilterSVF::new(3500.0, 0.707),
            room: crate::stereo_room::StereoRoomDecorrelator::new(139, 241, 0.16, 0.07),
        }
    }

    pub fn pluck(&mut self) {
        self.exciter_env.retrigger();
    }
}

impl SignalProcessor for PluckSynth {
    fn name(&self) -> &str {
        "PluckSynth"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, .. } => {
                self.comb_filter.frequency = ctx.note_to_hz(note as i32);
                self.pluck();
            }
            NodeEvent::NoteOff { .. } => {
                self.exciter_env.trigger(false);
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.comb_filter.frequency = value.max(10.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.comb_filter.feedback = value.clamp(0.0, 0.999);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.damping_filter.cutoff = value.clamp(20.0, 20000.0);
            }
            NodeEvent::SetParam { id: 3, value } => {
                self.damping_filter.resonance = value.clamp(0.1, 10.0);
            }
            NodeEvent::SetParam { .. } => {}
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

        let num_samples = outputs[0].len();
        for i in 0..num_samples {
            let noise_sample = self.noise.next_sample();
            let env_val = self.exciter_env.process_sample(ctx.sample_rate);
            let exciter = noise_sample * env_val;

            let comb_out = self.comb_filter.process_sample(exciter, ctx.sample_rate);
            let (damped, _, _) = self
                .damping_filter
                .process_sample(comb_out, ctx.sample_rate);

            if outputs.len() >= 2 && inputs.is_empty() {
                self.room.write_sample(outputs, i, damped);
            } else if outputs.len() >= 2 {
                let (ol, or) = self.room.process_pair(damped);
                let in_l = inputs
                    .first()
                    .and_then(|c| c.get(i).copied())
                    .unwrap_or(0.0);
                let in_r = inputs
                    .get(1)
                    .or_else(|| inputs.first())
                    .and_then(|c| c.get(i).copied())
                    .unwrap_or(0.0);
                if i < outputs[0].len() {
                    outputs[0][i] = (in_l + ol).clamp(-1.0, 1.0);
                }
                if i < outputs[1].len() {
                    outputs[1][i] = (in_r + or).clamp(-1.0, 1.0);
                }
            } else {
                for (ch, out_ch) in outputs.iter_mut().enumerate() {
                    if i < out_ch.len() {
                        let in_s = inputs
                            .get(ch)
                            .or_else(|| inputs.first())
                            .and_then(|c| c.get(i).copied())
                            .unwrap_or(0.0);
                        out_ch[i] = (in_s + damped).clamp(-1.0, 1.0);
                    }
                }
            }
        }
    }
}

/// Composite device: Basic FM Operator Pair (2-Op Phase Modulation).
#[derive(Debug)]
pub struct FmOperatorPair {
    pub modulator: OscSine,
    pub mod_env: EnvADSR,
    pub mod_scale: MathMult,
    pub carrier: OscSine,
    pub amp_env: EnvADSR,
    pub vca: VCA,
    pub ratio: f32,
    room: crate::stereo_room::StereoRoomDecorrelator,
}

impl FmOperatorPair {
    pub fn new(carrier_freq: f32, ratio: f32) -> Self {
        Self {
            modulator: OscSine::new(carrier_freq * ratio),
            mod_env: EnvADSR::new(0.01, 0.3, 0.2, 0.3),
            mod_scale: MathMult,
            carrier: OscSine::new(carrier_freq),
            amp_env: EnvADSR::new(0.005, 0.4, 0.7, 0.4),
            vca: VCA::new(1.0),
            ratio,
            room: crate::stereo_room::StereoRoomDecorrelator::new(151, 263, 0.13, 0.05),
        }
    }

    pub fn trigger(&mut self, gate: bool) {
        self.mod_env.trigger(gate);
        self.amp_env.trigger(gate);
    }
}

impl SignalProcessor for FmOperatorPair {
    fn name(&self) -> &str {
        "FmOperatorPair"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, velocity } => {
                let freq = ctx.note_to_hz(note as i32);
                self.carrier.frequency = freq;
                self.modulator.frequency = freq * self.ratio;
                self.vca.gain = velocity;
                self.trigger(true);
            }
            NodeEvent::NoteOff { .. } => {
                self.trigger(false);
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.carrier.frequency = value.max(1.0);
                self.modulator.frequency = self.carrier.frequency * self.ratio;
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.ratio = value.max(0.01);
                self.modulator.frequency = self.carrier.frequency * self.ratio;
            }
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process_block(
        &mut self,
        _inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if ctx.sample_rate == 0 || outputs.is_empty() {
            return;
        }

        let dt_carrier = (std::f32::consts::TAU * self.carrier.frequency) / ctx.sample_rate as f32;
        let dt_mod = (std::f32::consts::TAU * (self.carrier.frequency * self.ratio))
            / ctx.sample_rate as f32;

        let num_samples = outputs[0].len();
        for i in 0..num_samples {
            let mod_raw = self.modulator.phase.sin();
            self.modulator.phase = (self.modulator.phase + dt_mod) % std::f32::consts::TAU;

            let m_env = self.mod_env.process_sample(ctx.sample_rate);
            let pm_offset = mod_raw * m_env * 2.0;

            let carrier_val = (self.carrier.phase + pm_offset).sin();
            self.carrier.phase = (self.carrier.phase + dt_carrier) % std::f32::consts::TAU;

            let a_env = self.amp_env.process_sample(ctx.sample_rate);
            let out_sample = carrier_val * a_env * self.vca.gain;

            self.room.write_sample(outputs, i, out_sample);
        }
    }
}

/// Composite Flagship Device: GlitchAetherMachine
/// Integrates subtractive synth core, multi-mode distortion, Moog filter, GlitchGate chopper, and TapeStop.
#[derive(Debug)]
pub struct GlitchAetherMachine {
    pub osc_saw: OscSaw,
    pub osc_pulse: OscPulse,
    pub distortion: DistortionNode,
    pub filter: FilterLadder,
    pub chopper: GlitchGate,
    pub tape_stop: TapeStop,
    pub amp_env: EnvADSR,
    pub vca: VCA,
    room: crate::stereo_room::StereoRoomDecorrelator,
}

impl GlitchAetherMachine {
    pub fn new(frequency: f32) -> Self {
        Self {
            osc_saw: OscSaw::new(frequency),
            osc_pulse: OscPulse::new(frequency, 0.5),
            distortion: DistortionNode::new(DistortionType::TubeOverdrive, 3.0),
            filter: FilterLadder::new(2500.0, 1.5),
            chopper: GlitchGate::new(8.0, 0.6),
            tape_stop: TapeStop::new(0.3, 0.2),
            amp_env: EnvADSR::new(0.01, 0.2, 0.8, 0.3),
            vca: VCA::new(1.0),
            room: crate::stereo_room::StereoRoomDecorrelator::new(173, 283, 0.16, 0.07),
        }
    }

    pub fn trigger(&mut self, gate: bool) {
        self.amp_env.trigger(gate);
    }
}

impl SignalProcessor for GlitchAetherMachine {
    fn name(&self) -> &str {
        "GlitchAetherMachine"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, velocity } => {
                self.osc_saw.trigger(note, ctx);
                self.osc_pulse.trigger(note, ctx);
                self.vca.gain = velocity;
                self.trigger(true);
            }
            NodeEvent::NoteOff { .. } => {
                self.trigger(false);
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.filter.cutoff = value.clamp(20.0, 20000.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.filter.resonance = value.clamp(0.0, 4.0);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.chopper.rate_hz = value.clamp(0.1, 100.0);
            }
            NodeEvent::SetParam { .. } => {}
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

        let num_samples = outputs[0].len();
        for i in 0..num_samples {
            let saw_val = self.osc_saw.process_sample(ctx.sample_rate);
            let pulse_val = self.osc_pulse.process_sample(ctx.sample_rate);
            let raw_synth = 0.5 * saw_val + 0.5 * pulse_val;

            let distorted = self.distortion.process_sample(raw_synth);
            let filtered = self.filter.process_sample(distorted, ctx.sample_rate);
            let gate_val = if self.chopper.phase < self.chopper.pulse_width {
                1.0
            } else {
                0.0
            };
            self.chopper.phase =
                (self.chopper.phase + self.chopper.rate_hz / ctx.sample_rate as f32) % 1.0;

            let chopped = filtered * gate_val;
            let a_env = self.amp_env.process_sample(ctx.sample_rate);
            let out_sample = chopped * a_env * self.vca.gain;

            if outputs.len() >= 2 && inputs.is_empty() {
                self.room.write_sample(outputs, i, out_sample);
            } else if outputs.len() >= 2 {
                let (ol, or) = self.room.process_pair(out_sample);
                let in_l = inputs
                    .first()
                    .and_then(|c| c.get(i).copied())
                    .unwrap_or(0.0);
                let in_r = inputs
                    .get(1)
                    .or_else(|| inputs.first())
                    .and_then(|c| c.get(i).copied())
                    .unwrap_or(0.0);
                if i < outputs[0].len() {
                    outputs[0][i] = (in_l + ol).clamp(-1.0, 1.0);
                }
                if i < outputs[1].len() {
                    outputs[1][i] = (in_r + or).clamp(-1.0, 1.0);
                }
            } else {
                for (ch, out_ch) in outputs.iter_mut().enumerate() {
                    if i < out_ch.len() {
                        let in_s = inputs
                            .get(ch)
                            .or_else(|| inputs.first())
                            .and_then(|c| c.get(i).copied())
                            .unwrap_or(0.0);
                        out_ch[i] = (in_s + out_sample).clamp(-1.0, 1.0);
                    }
                }
            }
        }
    }
}

mod synths;
pub use synths::*;

#[cfg(test)]
mod tests;
