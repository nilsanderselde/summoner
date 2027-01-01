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

//! SIMD synthesis primitives & DSP algorithms for Summoner DAW.

pub mod acid303;
pub mod ai_mix_assistant;
pub mod ai_mixing;
pub mod air_reed;
pub mod audio_to_midi;
pub mod audiounit_host;
pub mod auto_wah;
pub mod autotune;
pub mod biquad;
pub mod bitcrusher;
pub mod bowed_string;
pub mod cassotto_chamber;
pub mod clap_host;
pub mod clavinet;
pub mod code_node;
pub mod composites;
pub mod compressor;
pub mod console_emulation;
pub mod control_io;
pub mod crystal_resonator;
pub mod dc_coupled_cv;
pub mod delay;
pub mod distortion;
pub mod dither;
pub mod drum_kits;
pub mod drum_machine;
pub mod ecosystem_hardware;
pub mod effects;
pub mod electric_piano;
pub mod filters;
pub mod formant_morph;
pub mod free_reed;
pub mod friction_model;
pub mod glass_armonica;
pub mod glitch;
pub mod glottal_pulse;
pub mod grand_piano;
pub mod granular;
pub mod granular_cloud;
pub mod hammer_strike;
pub mod horn_reflection;
pub mod hurdy_gurdy;
pub mod idiophone_resonator;
pub mod immersive_downmix;
pub mod jawari_bridge;
pub mod ji_bridge;
pub mod koto;
pub mod limiter;
pub mod live_session_recorder;
pub mod lv2_host;
pub mod math;
pub mod meter;
pub mod midside;
pub mod mod_fx;
pub mod modal;
pub mod modal_synthesis;
pub mod modulators;
pub mod multiband_8band;
pub mod multiband_compressor;
pub mod multiband_dynamics;
pub mod neural_dsp;
pub mod neural_separator;
pub mod neural_timbre;
pub mod neuro_synthesis;
pub mod onnx_runtime;
pub mod oscillators;
pub mod oscillators_wavetable;
pub mod oversampling;
pub mod parametric_eq;
pub mod percussion_membrane;
pub mod pipe_organ;
pub mod pitch_shift;
pub mod pitch_shifter;
pub mod plate_tank;
pub mod plucked_string;
pub mod plugin_editor;
pub mod plugin_export;
pub mod plugin_host;
pub mod plugin_scanner;
pub mod quantum_audio;
pub mod reed_woodwind;
pub mod reverb;
pub mod ring_mod;
pub mod rotary_speaker;
pub mod sample_editor;
pub mod sampler;
pub mod sf2_parser;
pub mod shakuhachi;
pub mod sitar;
pub mod slicer;
pub mod soundboard_bridge;
pub mod spatial_audio;
pub mod spatial_multichannel;
pub mod spatial_room;
pub mod spectral_eq;
pub mod spectral_freeze;
pub mod spectral_resynthesis;
pub mod spectrogram_art;
pub mod spring_lattice;
pub mod stem_separator;
pub mod stereo_room;
pub mod stock_instruments;
pub mod streaming_sampler;
pub mod summoned_piano;
pub mod summoned_violin;
pub mod tape_saturation;
pub mod tine_resonator;
pub mod tonehole_grid;
pub mod tonewheel_organ;
pub mod track_dsp;
pub mod traits;
pub mod trompette_bridge;
pub mod true_peak_limiter;
pub mod tube_saturation;
pub mod tuner;
pub mod visualizer_engine;
pub mod vocal_tract;
pub mod vst3_host;
pub mod vst3_loader;
pub mod wavefolder;
pub mod waveguide;
pub mod waveguide_brass;
pub mod waveguide_mesh;
pub mod windchest;
pub mod woodwind_jet;
pub mod zero_gravity_fluid;
mod zero_gravity_fluid_ext;

pub use ai_mix_assistant::*;
pub use ai_mixing::*;
pub use air_reed::{
    jet_velocity_from_pressure, meri_kari_to_pitch_multiplier, utaguchi_splitting_function,
    AirReed, AirReedConfig, DEFAULT_PRESSURE_PA, MAX_PRESSURE_PA, MIN_PRESSURE_PA,
};
pub use auto_wah::*;
pub use bowed_string::*;
pub use cassotto_chamber::*;
pub use clavinet::*;
pub use code_node::*;
pub use console_emulation::{ConsoleEmulationNode, ConsoleMode};
pub use control_io::*;
pub use crystal_resonator::*;
pub use dither::*;
pub use ecosystem_hardware::*;
pub use electric_piano::*;
pub use free_reed::*;
pub use friction_model::*;
pub use glass_armonica::*;
pub use glottal_pulse::*;
pub use grand_piano::*;
pub use granular_cloud::*;
pub use hammer_strike::*;
pub use horn_reflection::*;
pub use hurdy_gurdy::*;
pub use immersive_downmix::*;
pub use jawari_bridge::*;
pub use ji_bridge::*;
pub use koto::*;
pub use live_session_recorder::*;
pub use modal_synthesis::*;
pub use multiband_8band::MultibandCompressor8Node;
pub use multiband_compressor::MultibandCompressorNode;
pub use multiband_dynamics::*;
pub use neural_dsp::*;
pub use neuro_synthesis::*;
pub use pipe_organ::*;
pub use plate_tank::*;
pub use plucked_string::*;
pub use plugin_export::*;
pub use quantum_audio::*;
pub use reed_woodwind::*;
pub use rotary_speaker::*;
pub use sample_editor::*;
pub use shakuhachi::*;
pub use sitar::*;
pub use soundboard_bridge::*;
pub use spatial_audio::*;
pub use spatial_multichannel::*;
pub use spatial_room::*;
pub use stereo_room::{DcBlocker1Pole, StereoRoomDecorrelator, StudioStageNode};
pub use summoned_piano::SummonedPianoNode;
pub use summoned_violin::SummonedViolinNode;
pub mod spectral_eq_alias {
    pub use crate::spectral_eq::*;
}
pub use spectral_eq::MultiChannelSpectralEqualizerNode;
pub use spectral_resynthesis::*;
pub use spectrogram_art::*;
pub use spring_lattice::*;
pub use tape_saturation::*;
pub use tine_resonator::*;
pub use tonehole_grid::*;
pub use tonewheel_organ::*;
pub use track_dsp::*;
pub use trompette_bridge::*;
pub use true_peak_limiter::*;
pub use tube_saturation::{TubeChannelState, TubeSaturationNode, TubeTopology};
pub use visualizer_engine::*;
pub use vocal_tract::*;
pub use waveguide_brass::*;
pub use waveguide_mesh::*;
pub use windchest::*;
pub use woodwind_jet::*;
pub use zero_gravity_fluid::*;

pub use audio_to_midi::*;
pub use plugin_host::{
    scan_plugin_directory, PluginAudioNode, PluginDescriptor, PluginFormat, PluginParamInfo,
    PluginStateConfig,
};
pub use sf2_parser::*;
pub use stock_instruments::*;
pub use streaming_sampler::*;
pub use vst3_loader::{scan_vst3_bundle, DynamicVst3Module, Vst3DiscoveredClass};

pub use acid303::Acid303Synth;
pub use biquad::{FilterBiquad, FilterType};
pub use bitcrusher::BitcrusherNode;
pub use composites::{
    AetherSynth, AtmosphericPadSynth, CyberpunkSubSynth, FmOperatorPair, GlitchAetherMachine,
    GlitchPercussionSynth, PluckSynth, SamplerDevice,
};
pub use compressor::{CompressorNode, StereoCompressorNode};
pub use dc_coupled_cv::*;
pub use delay::EffectDelay;
pub use distortion::{DistortionNode, DistortionType};
pub use dither::{apply_dither, DitherType};
pub use drum_kits::DrumKitPreset;
pub use drum_machine::{DrumMachineDevice, DrumPad, MAX_PADS};
pub use effects::{
    DeesserNode, EffectDelay as LegacyEffectDelay, EffectReverb as LegacyEffectReverb,
    HarmonicExciterNode, NoiseGateNode,
};
pub use filters::{
    DcBlockFilter, FilterComb, FilterLadder, FilterSVF, HighCutFilter, LowCutFilter,
};
pub use formant_morph::FormantMorphFilterNode;
pub use glitch::{AudioReverse, GlitchGate, GlitchShuffle, GlitchStutter, TapeStop};
pub use granular::GranularSynthNode;
pub use limiter::{LimiterNode, MasterLimiter};
pub use math::{MathAdd, MathMult, VCA};
pub use meter::{
    k_system_headroom, EbuR128LoudnessMeter, KSystemScale, LufsMeterNode, PeakHeadroomAnalyzer,
    TruePeakMeter,
};
pub use midside::{MidSideNode, StereoImager};
pub use mod_fx::{EffectChorus, EffectFlanger, EffectPhaser};
pub use modal::ModalResonator;
pub use modulators::{
    EnvADSR, EnvState, LfoShape, MacroKnob, MacroModulationMatrix, ModulationAssignment,
    ModulationCurve, ModulationSourceId, ModulationTarget, ModulationTargetId, LFO,
};
pub use neural_separator::*;
pub use neural_timbre::*;
pub use onnx_runtime::{
    default_onnxruntime_library_paths, parse_onnx_model_header, OnnxInferenceSession,
    OnnxModelMetadata, OnnxRuntimeDynamicHost, OrtApiBase, OrtGetApiBaseFn, ORT_API_VERSION,
};
pub use oscillators::{
    render_buffer_to_wavetable, NoiseGen, NoiseType, OscPulse, OscSaw, OscSine, OscTriangle,
    OscWavetable, SimdPolyVoice, SimdPolyWavetableOscillator, DEFAULT_MAX_VOICES, WAVETABLE_SIZE,
};
pub use oversampling::Oversampler;
pub use parametric_eq::{EqBand, ParametricEqNode};
pub use pitch_shift::{
    detect_bpm_and_key, AudioAnalysisResult, ElasticWarpEngine, RealtimeWarpNode, WarpMarker,
    WarpMode, WsolaTimeStretcher,
};
pub use pitch_shifter::PitchShifterNode;
pub use reverb::{ConvolutionReverbNode, EffectReverb};
pub use ring_mod::{FrequencyShifter, RingModWaveform, RingModulator};
pub use sampler::{SampleBuffer, SamplerNode};
pub use slicer::{
    AutoSlicer, ChiptuneTrackerNode, ChiptuneWaveform, SliceMarker, SlicePlayMode,
    SliceSamplerNode, VocoderNode, ONNX_TRANSIENT_MODEL_BYTES,
};
pub use spectral_freeze::SpectralFreezeNode;
pub use stem_separator::{
    MultiTrackAudioRouter, StemMetadata, StemMetadataParser, StemSeparator,
    ONNX_STEM_SEPARATOR_MODEL_BYTES,
};
pub use traits::{ProcessorNodeAdapter, SignalProcessor};
pub use wavefolder::WavefolderNode;
pub use waveguide::KarplusStrongString;

use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, ProcessContext};

/// Waveguide Synth Node implementing `AudioNode` for signal graph routing.
#[derive(Debug)]
pub struct PluckedStringNode {
    pub string: KarplusStrongString,
    onset_env: f32,
    damp_env: f32,
    gate: bool,
    active_note: Option<u8>,
    room: StereoRoomDecorrelator,
}

impl PluckedStringNode {
    pub fn new(frequency: f32, sample_rate: u32) -> Self {
        let string = KarplusStrongString::new(frequency, sample_rate, 0.99);
        Self {
            string,
            onset_env: 0.0,
            damp_env: 0.0,
            gate: false,
            active_note: None,
            room: StereoRoomDecorrelator::new(149, 257, 0.14, 0.06),
        }
    }
}

impl AudioNode for PluckedStringNode {
    fn name(&self) -> &str {
        "PluckedStringNode"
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
                let sr = if ctx.sample_rate > 0 {
                    ctx.sample_rate
                } else {
                    44100
                };
                self.string.set_frequency(ctx.note_to_hz(note as i32), sr);
                self.string.pluck(velocity.clamp(0.0, 1.0));
                self.onset_env = 0.0;
                self.damp_env = 1.0;
                self.gate = true;
                self.active_note = Some(note);
            }
            NodeEvent::NoteOff { note } => {
                if self.active_note.is_none() || self.active_note == Some(note) {
                    self.gate = false;
                }
            }
            NodeEvent::SetParam { id: 0, value } => {
                let sr = if ctx.sample_rate > 0 {
                    ctx.sample_rate
                } else {
                    44100
                };
                self.string.set_frequency(value.max(10.0), sr);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.string.set_decay(value);
            }
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process(
        &mut self,
        _input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if output.is_empty() {
            return;
        }

        let num_samples = output[0].len();
        let sr = _ctx.sample_rate.max(8000) as f32;
        let atk_inc = 1.0 / (0.0035 * sr);
        let damp_coeff = (-1.0 / (0.045 * sr)).exp();
        for i in 0..num_samples {
            if self.onset_env < 1.0 {
                self.onset_env = (self.onset_env + atk_inc).min(1.0);
            }
            if !self.gate {
                self.damp_env *= damp_coeff;
            }
            let sample = self.string.process_sample() * self.onset_env * self.damp_env;
            self.room.write_sample(output, i, sample);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::transport::Transport;

    #[test]
    fn test_tier13_dsp_nodes_integration() {
        let transport = Transport::new(44100, 120.0);
        let ctx = ProcessContext::from_transport(&transport);

        let mut wavefolder = WavefolderNode::new(0.5, 4, 2.0);
        let mut pitch_shifter = PitchShifterNode::new(3.0);
        let mut bitcrusher = BitcrusherNode::new(8, 2);
        let mut midside = MidSideNode::new(1.5);
        let mut eq = ParametricEqNode::new();

        let in_buf_l = vec![0.5f32; 64];
        let in_buf_r = vec![-0.5f32; 64];
        let mut out_l = vec![0.0f32; 64];
        let mut out_r = vec![0.0f32; 64];

        wavefolder.process_block(&[&in_buf_l[..]], &mut [&mut out_l[..]], &ctx);
        pitch_shifter.process_block(&[&in_buf_l[..]], &mut [&mut out_l[..]], &ctx);
        bitcrusher.process_block(&[&in_buf_l[..]], &mut [&mut out_l[..]], &ctx);
        midside.process_block(
            &[&in_buf_l[..], &in_buf_r[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );
        eq.process_block(&[&in_buf_l[..]], &mut [&mut out_l[..]], &ctx);

        assert!(out_l.iter().all(|s| s.is_finite()));
        assert!(out_r.iter().all(|s| s.is_finite()));
    }

    #[test]
    fn test_waveguide_pluck_decay() {
        let mut string = KarplusStrongString::new(440.0, 44100, 0.95);
        string.pluck(1.0);

        let initial_peak = (0..128)
            .map(|_| string.process_sample().abs())
            .fold(0.0f32, f32::max);
        assert!(initial_peak > 0.01);

        for _ in 0..10000 {
            string.process_sample();
        }

        let decayed_peak = (0..128)
            .map(|_| string.process_sample().abs())
            .fold(0.0f32, f32::max);
        assert!(
            decayed_peak < initial_peak * 0.25,
            "expected decay: initial_peak={initial_peak}, decayed_peak={decayed_peak}"
        );
    }

    #[test]
    fn test_modal_resonator() {
        let mut modal = ModalResonator::new(440.0, 10.0, 44100);
        let impulse_resp = modal.process_sample(1.0);
        assert!(impulse_resp != 0.0);
    }

    #[test]
    fn test_atomic_dsp_primitives() {
        let transport = Transport::new(44100, 120.0);
        let ctx = ProcessContext::from_transport(&transport);

        let mut saw = OscSaw::new(440.0);
        let mut pulse = OscPulse::new(440.0, 0.5);
        let mut sine = OscSine::new(440.0);
        let mut tri = OscTriangle::new(440.0);
        let mut noise = NoiseGen::new(NoiseType::White);

        let mut buf_out = vec![0.0f32; 64];
        let dummy_in: [&[Sample]; 0] = [];

        saw.process_block(&dummy_in, &mut [&mut buf_out[..]], &ctx);
        assert!(buf_out.iter().any(|v| *v != 0.0));

        pulse.process_block(&dummy_in, &mut [&mut buf_out[..]], &ctx);
        assert!(buf_out.iter().any(|v| *v != 0.0));

        sine.process_block(&dummy_in, &mut [&mut buf_out[..]], &ctx);
        assert!(buf_out.iter().any(|v| *v != 0.0));

        tri.process_block(&dummy_in, &mut [&mut buf_out[..]], &ctx);
        assert!(buf_out.iter().any(|v| *v != 0.0));

        noise.process_block(&dummy_in, &mut [&mut buf_out[..]], &ctx);
        assert!(buf_out.iter().any(|v| *v != 0.0));
    }

    #[test]
    fn test_composite_devices() {
        let transport = Transport::new(44100, 120.0);
        let ctx = ProcessContext::from_transport(&transport);

        let mut aether = AetherSynth::new(440.0);
        aether.trigger(true);

        let mut pluck = PluckSynth::new(440.0);
        pluck.pluck();

        let mut fm = FmOperatorPair::new(440.0, 2.0);
        fm.trigger(true);

        let mut glitch_aether = GlitchAetherMachine::new(440.0);
        glitch_aether.trigger(true);

        let mut cyberpunk = CyberpunkSubSynth::new(55.0);
        cyberpunk.trigger(true);

        let mut pad = AtmosphericPadSynth::new(220.0);
        pad.trigger(true);

        let mut glitch_perc = GlitchPercussionSynth::new(100.0);
        glitch_perc.trigger();

        let mut buf_aether = vec![0.0f32; 64];
        let mut buf_pluck = vec![0.0f32; 64];
        let mut buf_fm = vec![0.0f32; 64];
        let mut buf_glitch_aether = vec![0.0f32; 64];
        let mut buf_cyberpunk = vec![0.0f32; 64];
        let mut buf_pad = vec![0.0f32; 64];
        let mut buf_glitch_perc = vec![0.0f32; 64];

        let dummy_in: [&[Sample]; 0] = [];
        aether.process_block(&dummy_in, &mut [&mut buf_aether[..]], &ctx);
        pluck.process_block(&dummy_in, &mut [&mut buf_pluck[..]], &ctx);
        fm.process_block(&dummy_in, &mut [&mut buf_fm[..]], &ctx);
        glitch_aether.process_block(&dummy_in, &mut [&mut buf_glitch_aether[..]], &ctx);
        cyberpunk.process_block(&dummy_in, &mut [&mut buf_cyberpunk[..]], &ctx);
        pad.process_block(&dummy_in, &mut [&mut buf_pad[..]], &ctx);
        glitch_perc.process_block(&dummy_in, &mut [&mut buf_glitch_perc[..]], &ctx);

        assert!(buf_aether.iter().any(|v| *v != 0.0));
        assert!(buf_pluck.iter().any(|v| *v != 0.0));
        assert!(buf_fm.iter().any(|v| *v != 0.0));
        assert!(buf_glitch_aether.iter().any(|v| *v != 0.0));
        assert!(buf_cyberpunk.iter().any(|v| *v != 0.0));
        assert!(buf_pad.iter().any(|v| *v != 0.0));
        assert!(buf_glitch_perc.iter().any(|v| *v != 0.0));
    }
}
