// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Extended composite sub-graph synthesizers and `SamplerDevice`.

use crate::distortion::{DistortionNode, DistortionType};
use crate::effects::{EffectDelay, EffectReverb};
use crate::filters::{FilterComb, FilterLadder, FilterSVF};
use crate::glitch::GlitchStutter;
use crate::math::VCA;
use crate::modulators::{EnvADSR, LfoShape, MacroKnob, LFO};
use crate::oscillators::{NoiseGen, NoiseType, OscSaw, OscSine, OscTriangle};
use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

/// Composite Device: CyberpunkSubSynth (Sub-bass + Fuzz/Wavefolder + LFO Pitch Wobble)
#[derive(Debug)]
pub struct CyberpunkSubSynth {
    pub sub_sine: OscSine,
    pub drive_saw: OscSaw,
    pub filter_svf: FilterSVF,
    pub wavefolder: DistortionNode,
    pub pitch_lfo: LFO,
    pub amp_env: EnvADSR,
    sub_lp: f32,
    dc_x1: f32,
    dc_y1: f32,
    room: crate::stereo_room::StereoRoomDecorrelator,
}

impl CyberpunkSubSynth {
    pub fn new(sub_freq: f32) -> Self {
        Self {
            sub_sine: OscSine::new(sub_freq),
            drive_saw: OscSaw::new(sub_freq * 2.0),
            filter_svf: FilterSVF::new(600.0, 1.2),
            wavefolder: DistortionNode::new(DistortionType::Wavefolder, 4.0),
            pitch_lfo: LFO::new(4.0, LfoShape::Sine),
            amp_env: EnvADSR::new(0.01, 0.4, 0.9, 0.4),
            sub_lp: 0.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
            room: crate::stereo_room::StereoRoomDecorrelator::new(149, 257, 0.15, 0.07),
        }
    }

    pub fn trigger(&mut self, gate: bool) {
        self.amp_env.trigger(gate);
    }
}

impl SignalProcessor for CyberpunkSubSynth {
    fn name(&self) -> &str {
        "CyberpunkSubSynth"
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
                let freq = ctx.note_to_hz(note as i32);
                self.sub_sine.frequency = freq;
                self.drive_saw.frequency = freq * 2.0;
                self.trigger(true);
            }
            NodeEvent::NoteOff { .. } => {
                self.trigger(false);
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.filter_svf.cutoff = value.clamp(20.0, 20000.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.pitch_lfo.frequency = value.clamp(0.01, 50.0);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.filter_svf.resonance = value.clamp(0.1, 10.0);
            }
            NodeEvent::SetParam { id: 3, value } => {
                let hz = value.clamp(1.0, 20000.0);
                self.sub_sine.frequency = hz;
                self.drive_saw.frequency = hz * 2.0;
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

        let num_samples = outputs[0].len();
        for i in 0..num_samples {
            let lfo_val = self.pitch_lfo.process_sample(ctx.sample_rate);
            let sub_val = self.sub_sine.process_sample(ctx.sample_rate, lfo_val * 0.1);

            let saw_val = self.drive_saw.process_sample(ctx.sample_rate);

            let mixed = sub_val * 0.7 + saw_val * 0.3;
            let (lp, _, _) = self.filter_svf.process_sample(mixed, ctx.sample_rate);
            let folded = self.wavefolder.process_sample(lp);

            let a_env = self.amp_env.process_sample(ctx.sample_rate);
            let raw_out = folded * a_env;
            let sr = ctx.sample_rate.max(8000) as f32;
            let dc_r = (1.0 - std::f32::consts::TAU * 16.0 / sr).clamp(0.990, 0.9995);
            let dc_y = raw_out - self.dc_x1 + dc_r * self.dc_y1;
            self.dc_x1 = raw_out;
            self.dc_y1 = if dc_y.is_finite() { dc_y } else { 0.0 };
            let out_sample = self.dc_y1;

            // Keep sub-bass (<160 Hz) strictly mono while decorrelating upper drive harmonics
            if outputs.len() >= 2 {
                let lp_alpha = (std::f32::consts::TAU * 160.0 / (ctx.sample_rate.max(8000) as f32))
                    .clamp(0.005, 0.25);
                self.sub_lp += lp_alpha * (out_sample - self.sub_lp);
                let hi = out_sample - self.sub_lp;
                let (hl, hr) = self.room.process_pair(hi);
                if i < outputs[0].len() {
                    outputs[0][i] = (self.sub_lp + hl).clamp(-1.0, 1.0);
                }
                if i < outputs[1].len() {
                    outputs[1][i] = (self.sub_lp + hr).clamp(-1.0, 1.0);
                }
                for out_ch in outputs.iter_mut().skip(2) {
                    if i < out_ch.len() {
                        out_ch[i] = out_sample;
                    }
                }
            } else if i < outputs[0].len() {
                outputs[0][i] = out_sample;
            }
        }
    }
}

/// Composite Device: AtmosphericPadSynth (Detuned Saw/Tri + SVF Filter + Reverb + Delay Space)
#[derive(Debug)]
pub struct AtmosphericPadSynth {
    pub saw1: OscSaw,
    pub tri2: OscTriangle,
    pub svf: FilterSVF,
    pub base_cutoff: f32,
    pub lfo_filter: LFO,
    pub delay: EffectDelay,
    pub reverb: EffectReverb,
    pub amp_env: EnvADSR,
}

impl AtmosphericPadSynth {
    pub fn new(freq: f32) -> Self {
        Self {
            saw1: OscSaw::new(freq),
            tri2: OscTriangle::new(freq * 1.003), // Detuned by 3 cents
            svf: FilterSVF::new(800.0, 0.707),
            base_cutoff: 800.0,
            lfo_filter: LFO::new(0.5, LfoShape::Triangle),
            delay: EffectDelay::new(0.3, 0.4, 0.3),
            reverb: EffectReverb::new(0.85, 0.4),
            amp_env: EnvADSR::new(0.5, 0.8, 0.9, 1.2),
        }
    }

    pub fn trigger(&mut self, gate: bool) {
        self.amp_env.trigger(gate);
    }
}

impl SignalProcessor for AtmosphericPadSynth {
    fn name(&self) -> &str {
        "AtmosphericPadSynth"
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
                let freq = ctx.note_to_hz(note as i32);
                self.saw1.frequency = freq;
                self.tri2.frequency = freq * 1.003;
                self.trigger(true);
            }
            NodeEvent::NoteOff { .. } => {
                self.trigger(false);
            }
            NodeEvent::SetParam { id: 0, value } => {
                let cutoff = value.clamp(20.0, 20000.0);
                self.base_cutoff = cutoff;
                self.svf.cutoff = cutoff;
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.lfo_filter.frequency = value.clamp(0.01, 50.0);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.svf.resonance = value.clamp(0.1, 10.0);
            }
            NodeEvent::SetParam { id: 3, value } => {
                let hz = value.clamp(1.0, 20000.0);
                self.saw1.frequency = hz;
                self.tri2.frequency = hz * 1.003;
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

        let num_samples = outputs[0].len();
        for i in 0..num_samples {
            let lfo_val = self.lfo_filter.process_sample(ctx.sample_rate);
            self.svf.cutoff = (self.base_cutoff + lfo_val * 400.0).clamp(20.0, 20000.0);

            let saw_val = self.saw1.process_sample(ctx.sample_rate);
            let tri_val = self.tri2.process_sample(ctx.sample_rate);

            let (filtered, _, _) = self
                .svf
                .process_sample(0.5 * (saw_val + tri_val), ctx.sample_rate);
            let a_env = self.amp_env.process_sample(ctx.sample_rate);
            let synth_out = filtered * a_env;

            let rev_out = self.reverb.process_sample(synth_out);

            for out_ch in outputs.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = rev_out;
                }
            }
        }

        let num_samples = outputs[0].len();
        let mut temp_l = [0.0f32; 4096];
        let mut temp_r = [0.0f32; 4096];
        let mut offset = 0;
        while offset < num_samples {
            let chunk_len = (num_samples - offset).min(temp_l.len());
            temp_l[..chunk_len].copy_from_slice(&outputs[0][offset..offset + chunk_len]);
            if outputs.len() > 1 {
                temp_r[..chunk_len].copy_from_slice(&outputs[1][offset..offset + chunk_len]);
            } else {
                temp_r[..chunk_len].fill(0.0);
            }
            if outputs.len() > 1 {
                let (out0, rest) = outputs.split_at_mut(1);
                let mut out_slices = [
                    &mut out0[0][offset..offset + chunk_len],
                    &mut rest[0][offset..offset + chunk_len],
                ];
                self.delay.process_block(
                    &[&temp_l[..chunk_len], &temp_r[..chunk_len]],
                    &mut out_slices,
                    ctx,
                );
            } else {
                let mut out_slices = [&mut outputs[0][offset..offset + chunk_len]];
                self.delay
                    .process_block(&[&temp_l[..chunk_len]], &mut out_slices, ctx);
            }
            offset += chunk_len;
        }
    }
}

/// Composite Device: GlitchPercussionSynth (Noise Burst + Sine Drop + Bitcrusher + Stutter)
#[derive(Debug)]
pub struct GlitchPercussionSynth {
    pub noise: NoiseGen,
    pub pitch_sine: OscSine,
    pub bitcrusher: DistortionNode,
    pub comb_filter: FilterComb,
    pub stutter: GlitchStutter,
    pub perc_env: EnvADSR,
    dc_x1: [f32; 2],
    dc_y1: [f32; 2],
}

impl GlitchPercussionSynth {
    pub fn new(pitch_freq: f32) -> Self {
        let perc_env = EnvADSR::new(0.001, 0.08, 0.0, 0.001);

        Self {
            noise: NoiseGen::new(NoiseType::White),
            pitch_sine: OscSine::new(pitch_freq),
            bitcrusher: DistortionNode::new(DistortionType::Bitcrusher, 1.0),
            comb_filter: FilterComb::new(pitch_freq * 2.0, 0.8),
            stutter: GlitchStutter::new(256),
            perc_env,
            dc_x1: [0.0; 2],
            dc_y1: [0.0; 2],
        }
    }

    pub fn trigger(&mut self) {
        self.perc_env.retrigger();
    }
}

impl SignalProcessor for GlitchPercussionSynth {
    fn name(&self) -> &str {
        "GlitchPercussionSynth"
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
                let freq = ctx.note_to_hz(note as i32);
                self.pitch_sine.frequency = freq;
                self.comb_filter.frequency = freq * 2.0;
                self.trigger();
            }
            NodeEvent::NoteOff { .. } => {
                self.perc_env.trigger(false);
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.pitch_sine.frequency = value.max(10.0);
                self.comb_filter.frequency = self.pitch_sine.frequency * 2.0;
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

        let num_samples = outputs[0].len();
        for i in 0..num_samples {
            let noise_val = self.noise.next_sample();
            let sine_val = self.pitch_sine.process_sample(ctx.sample_rate, 0.0);

            let mixed = noise_val * 0.4 + sine_val * 0.6;
            let crushed = self.bitcrusher.process_sample(mixed);
            let comb_out = self.comb_filter.process_sample(crushed, ctx.sample_rate);

            let env_val = self.perc_env.process_sample(ctx.sample_rate);
            let out_sample = comb_out * env_val;

            for out_ch in outputs.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = out_sample;
                }
            }
        }

        let num_samples = outputs[0].len();
        let mut temp_l = [0.0f32; 4096];
        let mut offset = 0;
        while offset < num_samples {
            let chunk_len = (num_samples - offset).min(temp_l.len());
            temp_l[..chunk_len].copy_from_slice(&outputs[0][offset..offset + chunk_len]);
            if outputs.len() > 1 {
                let (out0, rest) = outputs.split_at_mut(1);
                let mut out_slices = [
                    &mut out0[0][offset..offset + chunk_len],
                    &mut rest[0][offset..offset + chunk_len],
                ];
                self.stutter
                    .process_block(&[&temp_l[..chunk_len]], &mut out_slices, ctx);
            } else {
                let mut out_slices = [&mut outputs[0][offset..offset + chunk_len]];
                self.stutter
                    .process_block(&[&temp_l[..chunk_len]], &mut out_slices, ctx);
            }
            offset += chunk_len;
        }

        // Remove asymmetric bitcrusher/comb DC offset (~18 Hz highpass corner)
        let r_dc = (1.0 - std::f32::consts::TAU * 18.0 / (ctx.sample_rate.max(8000) as f32))
            .clamp(0.990, 0.9995);
        for (ch_idx, out_ch) in outputs.iter_mut().take(2).enumerate() {
            let mut x1 = self.dc_x1[ch_idx];
            let mut y1 = self.dc_y1[ch_idx];
            for s in out_ch.iter_mut().take(num_samples) {
                let x = *s;
                let y = x - x1 + r_dc * y1;
                x1 = x;
                y1 = if y.is_finite() { y } else { 0.0 };
                *s = y1.clamp(-1.0, 1.0);
            }
            self.dc_x1[ch_idx] = x1;
            self.dc_y1[ch_idx] = y1;
        }
    }
}

use crate::sampler::{MultiSampleBank, MultiSamplerNode};

/// Macro View parameters for SamplerDevice.
#[derive(Debug)]
pub struct SamplerMacroView {
    pub filter_cutoff: MacroKnob, // 20.0 to 20000.0 Hz
    pub filter_res: MacroKnob,    // 0.0 to 4.0
    pub amp_attack: MacroKnob,    // Seconds
    pub amp_release: MacroKnob,   // Seconds
    pub gain: MacroKnob,          // Volume scaling
}

/// Composite sub-graph device: SamplerDevice (MultiSamplerNode + EnvADSR + FilterLadder + VCA).
#[derive(Debug)]
pub struct SamplerDevice {
    pub sampler: MultiSamplerNode,
    pub amp_env: EnvADSR,
    pub filter: FilterLadder,
    pub vca: VCA,
    pub macro_view: SamplerMacroView,
    room: crate::stereo_room::StereoRoomDecorrelator,
}

impl SamplerDevice {
    pub fn new(bank: MultiSampleBank) -> Self {
        Self {
            sampler: MultiSamplerNode::new(bank),
            amp_env: EnvADSR::new(0.005, 0.1, 1.0, 0.4),
            filter: FilterLadder::new(18000.0, 0.7),
            vca: VCA::new(1.0),
            macro_view: SamplerMacroView {
                filter_cutoff: MacroKnob::new(1.0),
                filter_res: MacroKnob::new(0.2),
                amp_attack: MacroKnob::new(0.005),
                amp_release: MacroKnob::new(0.4),
                gain: MacroKnob::new(0.8),
            },
            room: crate::stereo_room::StereoRoomDecorrelator::new(167, 277, 0.13, 0.05),
        }
    }

    /// Triggers a MIDI note on the internal sampler node and activates amplitude envelope.
    ///
    /// # Examples
    ///
    /// ```
    /// use summoner_dsp::composites::SamplerDevice;
    /// use summoner_dsp::sampler::MultiSampleBank;
    ///
    /// let bank = MultiSampleBank::new();
    /// let mut device = SamplerDevice::new(bank);
    /// device.trigger_note(60, 100);
    /// ```
    pub fn trigger_note(&mut self, note: u8, velocity: u8) {
        self.sampler.trigger_note(note, velocity);
        self.amp_env.trigger(true);
    }

    pub fn release_note(&mut self) {
        self.amp_env.trigger(false);
    }
}

impl SignalProcessor for SamplerDevice {
    fn name(&self) -> &str {
        "SamplerDevice"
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
                let vel_u8 = (velocity.clamp(0.0, 1.0) * 127.0).round() as u8;
                self.sampler.trigger_note_with_ctx(note, vel_u8.max(1), ctx);
                self.amp_env.trigger(true);
            }
            NodeEvent::NoteOff { .. } => {
                self.release_note();
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.macro_view.filter_cutoff.value = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.macro_view.filter_res.value = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.macro_view.gain.value = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { id: 3, value } => {
                let v = value.clamp(0.001, 3.0);
                self.macro_view.amp_attack.value = v;
                self.amp_env.attack = v;
            }
            NodeEvent::SetParam { id: 4, value } => {
                let v = value.clamp(0.01, 5.0);
                self.macro_view.amp_release.value = v;
                self.amp_env.release = v;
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
        let mut raw_buf = [0.0f32; 4096];
        let mut offset = 0;
        while offset < num_samples {
            let chunk_len = (num_samples - offset).min(raw_buf.len());
            raw_buf[..chunk_len].fill(0.0);
            {
                let mut sampler_out = [&mut raw_buf[..chunk_len]];
                self.sampler
                    .process_block(inputs, &mut sampler_out[..], ctx);
            }

            for (i, &sample_in) in raw_buf[..chunk_len].iter().enumerate() {
                self.filter.cutoff = self.macro_view.filter_cutoff.get_value() * 18000.0 + 20.0;
                self.filter.resonance = self.macro_view.filter_res.get_value() * 3.9;
                let filtered = self.filter.process_sample(sample_in, ctx.sample_rate);

                let env_level = self.amp_env.process_sample(ctx.sample_rate);
                let vca_out = filtered * env_level * self.macro_view.gain.get_value();

                let dst_idx = offset + i;
                self.room.write_sample(outputs, dst_idx, vca_out);
            }
            offset += chunk_len;
        }
    }
}
