// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use summoner_core::graph::{Edge, NodeGraph};
use summoner_core::node::{AudioNode, GainNode};
use summoner_dsp::filters::{FilterComb, FilterLadder, FilterSVF};
use summoner_dsp::math::VCA;
use summoner_dsp::modulators::EnvADSR;
use summoner_dsp::oscillators::{NoiseGen, OscPulse, OscSaw, OscSine, OscTriangle, OscWavetable};
use summoner_dsp::traits::ProcessorNodeAdapter;
use summoner_dsp::SamplerNode;
use summoner_dsp::{
    BitcrusherNode, DistortionNode, DistortionType, EffectChorus, EffectDelay, EffectFlanger,
    EffectPhaser, EffectReverb, FilterBiquad, FrequencyShifter, GranularSynthNode, LimiterNode,
    LufsMeterNode, MidSideNode, ParametricEqNode, PitchShifterNode, RingModulator, WavefolderNode,
};
use summoner_project::schema::{NodeConfig, ProjectConfig};

pub type NodeConstructor = fn(&NodeConfig, u32) -> Box<dyn AudioNode>;

pub struct NodeRegistration {
    pub canonical: &'static str,
    pub aliases: &'static [&'static str],
    pub create: NodeConstructor,
}

pub static NODE_REGISTRY: &[NodeRegistration] = &[
    NodeRegistration {
        canonical: "OscSaw",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(OscSaw::new(
                *params.get("freq").unwrap_or(&440.0),
            )))
        },
    },
    NodeRegistration {
        canonical: "OscPulse",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(OscPulse::new(
                *params.get("freq").unwrap_or(&440.0),
                *params.get("pw").unwrap_or(&0.5),
            )))
        },
    },
    NodeRegistration {
        canonical: "OscSine",
        aliases: &["SineOscillatorNode"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .copied()
                .unwrap_or(440.0);
            Box::new(ProcessorNodeAdapter::new(OscSine::new(freq)))
        },
    },
    NodeRegistration {
        canonical: "OscTriangle",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(OscTriangle::new(
                *params.get("freq").unwrap_or(&440.0),
            )))
        },
    },
    NodeRegistration {
        canonical: "OscWavetable",
        aliases: &["WavetableOscillator"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .copied()
                .unwrap_or(440.0);
            let morph = *params.get("morph").unwrap_or(&0.0);
            let osc = OscWavetable::new(freq, OscWavetable::default_saw())
                .with_table2(OscWavetable::default_square(), morph);
            Box::new(ProcessorNodeAdapter::new(osc))
        },
    },
    NodeRegistration {
        canonical: "OscLFO",
        aliases: &["LFO"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .copied()
                .unwrap_or(2.0);
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::modulators::LFO::new(freq, summoner_dsp::modulators::LfoShape::Sine),
            ))
        },
    },
    NodeRegistration {
        canonical: "MathAdd",
        aliases: &[],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::math::MathAdd))
        },
    },
    NodeRegistration {
        canonical: "MathMult",
        aliases: &[],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::math::MathMult))
        },
    },
    NodeRegistration {
        canonical: "PassthroughNode",
        aliases: &["Oscilloscope"],
        create: |_config, _sample_rate| Box::new(summoner_core::node::PassthroughNode),
    },
    NodeRegistration {
        canonical: "AetherSynth",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .copied()
                .unwrap_or(440.0);
            let mut synth = summoner_dsp::AetherSynth::new(freq);
            if let Some(&cutoff) = params.get("cutoff") {
                if cutoff.is_finite() {
                    synth.filter.cutoff = cutoff.clamp(20.0, 20000.0);
                }
            }
            if let Some(&res) = params.get("resonance").or_else(|| params.get("res")) {
                if res.is_finite() {
                    synth.filter.resonance = res.clamp(0.0, 4.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(synth))
        },
    },
    NodeRegistration {
        canonical: "PluckSynth",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .copied()
                .unwrap_or(440.0);
            let mut synth = summoner_dsp::PluckSynth::new(freq);
            if let Some(&cutoff) = params.get("cutoff") {
                if cutoff.is_finite() {
                    synth.damping_filter.cutoff = cutoff.clamp(20.0, 20000.0);
                }
            }
            if let Some(&res) = params.get("resonance").or_else(|| params.get("res")) {
                if res.is_finite() {
                    synth.damping_filter.resonance = res.max(0.1);
                }
            }
            Box::new(ProcessorNodeAdapter::new(synth))
        },
    },
    NodeRegistration {
        canonical: "FmOperatorPair",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .copied()
                .unwrap_or(440.0);
            let ratio = *params.get("ratio").unwrap_or(&2.0);
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::FmOperatorPair::new(freq, ratio),
            ))
        },
    },
    NodeRegistration {
        canonical: "GlitchAetherMachine",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .copied()
                .unwrap_or(440.0);
            let mut machine = summoner_dsp::GlitchAetherMachine::new(freq);
            if let Some(&cutoff) = params.get("cutoff") {
                if cutoff.is_finite() {
                    machine.filter.cutoff = cutoff.clamp(20.0, 20000.0);
                }
            }
            if let Some(&res) = params.get("resonance").or_else(|| params.get("res")) {
                if res.is_finite() {
                    machine.filter.resonance = res.clamp(0.0, 4.0);
                }
            }
            if let Some(&rate) = params
                .get("chopper_rate")
                .or_else(|| params.get("rate"))
                .filter(|v| v.is_finite())
            {
                machine.chopper.rate_hz = rate.clamp(0.1, 100.0);
            }
            if let Some(&rate) = params.get("rate").or_else(|| params.get("chopper_rate")) {
                if rate.is_finite() {
                    machine.chopper.rate_hz = rate.clamp(0.1, 100.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(machine))
        },
    },
    NodeRegistration {
        canonical: "CyberpunkSubSynth",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .copied()
                .unwrap_or(110.0);
            let mut synth = summoner_dsp::CyberpunkSubSynth::new(freq);
            if let Some(&cutoff) = params.get("cutoff") {
                if cutoff.is_finite() {
                    synth.filter_svf.cutoff = cutoff.clamp(20.0, 20000.0);
                }
            }
            if let Some(&res) = params.get("resonance").or_else(|| params.get("res")) {
                if res.is_finite() {
                    synth.filter_svf.resonance = res.max(0.1);
                }
            }
            Box::new(ProcessorNodeAdapter::new(synth))
        },
    },
    NodeRegistration {
        canonical: "AtmosphericPadSynth",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .copied()
                .unwrap_or(220.0);
            let mut synth = summoner_dsp::AtmosphericPadSynth::new(freq);
            if let Some(&cutoff) = params.get("cutoff") {
                if cutoff.is_finite() {
                    let clamped = cutoff.clamp(20.0, 20000.0);
                    synth.base_cutoff = clamped;
                    synth.svf.cutoff = clamped;
                }
            }
            if let Some(&res) = params.get("resonance").or_else(|| params.get("res")) {
                if res.is_finite() {
                    synth.svf.resonance = res.max(0.1);
                }
            }
            Box::new(ProcessorNodeAdapter::new(synth))
        },
    },
    NodeRegistration {
        canonical: "GlitchPercussionSynth",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .copied()
                .unwrap_or(110.0);
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::GlitchPercussionSynth::new(freq),
            ))
        },
    },
    NodeRegistration {
        canonical: "DrumMachineDevice",
        aliases: &["DrumMachine", "DrumKit"],
        create: |config, sample_rate| {
            let kit = config
                .params
                .get("kit")
                .copied()
                .map(summoner_dsp::DrumKitPreset::from_f32)
                .unwrap_or(summoner_dsp::DrumKitPreset::Tr808);
            let mut dev = summoner_dsp::DrumMachineDevice::with_procedural_kit(sample_rate, kit);
            if let Some(&gain) = config
                .params
                .get("gain")
                .or_else(|| config.params.get("master_gain"))
            {
                dev.macro_view.master_gain = gain.clamp(0.0, 2.0);
            }
            Box::new(ProcessorNodeAdapter::new(dev))
        },
    },
    NodeRegistration {
        canonical: "PluckedStringNode",
        aliases: &[],
        create: |config, sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .copied()
                .unwrap_or(440.0);
            Box::new(summoner_dsp::PluckedStringNode::new(freq, sample_rate))
        },
    },
    NodeRegistration {
        canonical: "NoiseGen",
        aliases: &[],
        create: |config, _sample_rate| {
            let ntype = match config
                .params
                .get("noise_type")
                .or_else(|| config.params.get("type"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.0)
                .round() as i32
            {
                1 => summoner_dsp::oscillators::NoiseType::Pink,
                2 => summoner_dsp::oscillators::NoiseType::Brown,
                _ => summoner_dsp::oscillators::NoiseType::White,
            };
            let mut noise = NoiseGen::new(ntype);
            if let Some(&g) = config
                .params
                .get("gain")
                .or_else(|| config.params.get("level"))
                .filter(|v| v.is_finite())
            {
                noise.gain = g.clamp(0.0, 2.0);
            }
            Box::new(ProcessorNodeAdapter::new(noise))
        },
    },
    NodeRegistration {
        canonical: "FilterLadder",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let cutoff = params
                .get("cutoff")
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(1000.0);
            let res = params
                .get("res")
                .or_else(|| params.get("resonance"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.0);
            Box::new(ProcessorNodeAdapter::new(FilterLadder::new(cutoff, res)))
        },
    },
    NodeRegistration {
        canonical: "FilterSVF",
        aliases: &["StateVariableFilterNode"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let cutoff = params
                .get("cutoff")
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(1000.0);
            let res = params
                .get("res")
                .or_else(|| params.get("resonance"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.0);
            Box::new(ProcessorNodeAdapter::new(FilterSVF::new(cutoff, res)))
        },
    },
    NodeRegistration {
        canonical: "FilterComb",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let freq = params
                .get("freq")
                .or_else(|| params.get("frequency"))
                .or_else(|| params.get("cutoff"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(440.0);
            let feedback = params
                .get("feedback")
                .or_else(|| params.get("resonance"))
                .or_else(|| params.get("res"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.5);
            Box::new(ProcessorNodeAdapter::new(FilterComb::new(freq, feedback)))
        },
    },
    NodeRegistration {
        canonical: "SamplerNode",
        aliases: &[],
        create: |config, sample_rate| {
            let mut node = SamplerNode::new_with_fallback(sample_rate);
            if let Some(buf) = super::sampler_loader::load_single_sample_buffer(config) {
                node.set_buffer(buf);
            }
            if let Some(&v) = config
                .params
                .get("gain")
                .or_else(|| config.params.get("master_gain"))
                .filter(|v| v.is_finite())
            {
                node.master_gain = v.clamp(0.0, 2.0);
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "GainNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(GainNode::new(*params.get("gain").unwrap_or(&1.0)))
        },
    },
    NodeRegistration {
        canonical: "EnvADSR",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(EnvADSR::new(
                *params.get("a").unwrap_or(&0.01),
                *params.get("d").unwrap_or(&0.1),
                *params.get("s").unwrap_or(&0.5),
                *params.get("r").unwrap_or(&0.1),
            )))
        },
    },
    NodeRegistration {
        canonical: "VCA",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(VCA::new(
                *params.get("gain").unwrap_or(&1.0),
            )))
        },
    },
    NodeRegistration {
        canonical: "BiquadFilter",
        aliases: &["FilterBiquad"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut biquad = FilterBiquad::new(
                summoner_dsp::biquad::FilterType::Lowpass,
                sample_rate as f32,
            );
            if let Some(&v) = params
                .get("cutoff")
                .or_else(|| params.get("freq"))
                .or_else(|| params.get("frequency"))
            {
                if v.is_finite() {
                    biquad.freq = v.clamp(20.0, (biquad.sample_rate * 0.49).max(20.0));
                }
            }
            if let Some(&v) = params
                .get("resonance")
                .or_else(|| params.get("q"))
                .or_else(|| params.get("res"))
            {
                if v.is_finite() {
                    biquad.q = v.clamp(0.1, 20.0);
                }
            }
            if let Some(&v) = params.get("gain_db").or_else(|| params.get("gain")) {
                if v.is_finite() {
                    biquad.gain_db = v.clamp(-24.0, 24.0);
                }
            }
            if let Some(&v) = params.get("filter_type").or_else(|| params.get("type")) {
                if v.is_finite() {
                    biquad.filter_type = match v.round() as i32 {
                        1 => summoner_dsp::biquad::FilterType::Highpass,
                        2 => summoner_dsp::biquad::FilterType::Bandpass,
                        3 => summoner_dsp::biquad::FilterType::Notch,
                        4 => summoner_dsp::biquad::FilterType::Peaking,
                        5 => summoner_dsp::biquad::FilterType::LowShelf,
                        6 => summoner_dsp::biquad::FilterType::HighShelf,
                        _ => summoner_dsp::biquad::FilterType::Lowpass,
                    };
                }
            }
            biquad.calculate_coeffs();
            Box::new(ProcessorNodeAdapter::new(biquad))
        },
    },
    NodeRegistration {
        canonical: "CompressorNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let mut comp = summoner_dsp::StereoCompressorNode::new();
            if let Some(&v) = params
                .get("threshold")
                .or_else(|| params.get("threshold_db"))
            {
                if v.is_finite() {
                    comp.inner.threshold = v.clamp(-60.0, 0.0);
                }
            }
            if let Some(&v) = params.get("ratio") {
                if v.is_finite() {
                    comp.inner.ratio = v.clamp(1.0, 20.0);
                }
            }
            if let Some(&v) = params.get("attack").or_else(|| params.get("attack_ms")) {
                if v.is_finite() {
                    comp.inner.attack = (v * 0.001).max(0.0001);
                }
            }
            if let Some(&v) = params.get("release").or_else(|| params.get("release_ms")) {
                if v.is_finite() {
                    comp.inner.release = (v * 0.001).max(0.001);
                }
            }
            if let Some(&v) = params.get("makeup_gain").or_else(|| params.get("makeup")) {
                if v.is_finite() {
                    comp.inner.makeup_gain = v.clamp(-24.0, 24.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(comp))
        },
    },
    NodeRegistration {
        canonical: "LimiterNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let mut limiter = LimiterNode::new(64);
            if let Some(&v) = params
                .get("threshold")
                .or_else(|| params.get("threshold_db"))
            {
                if v.is_finite() {
                    limiter.ceiling = 10.0f32.powf(v.clamp(-60.0, 6.0) / 20.0).clamp(0.05, 2.0);
                }
            }
            if let Some(&v) = params.get("ceiling_db") {
                if v.is_finite() {
                    limiter.ceiling = 10.0f32.powf(v.clamp(-60.0, 6.0) / 20.0).clamp(0.05, 2.0);
                }
            } else if let Some(&v) = params.get("ceiling") {
                if v.is_finite() {
                    limiter.ceiling = if v <= 0.0 {
                        10.0f32.powf(v.clamp(-60.0, 6.0) / 20.0).clamp(0.05, 2.0)
                    } else {
                        v.clamp(0.05, 2.0)
                    };
                }
            }
            if let Some(&v) = params.get("release").or_else(|| params.get("release_ms")) {
                if v.is_finite() {
                    limiter.release_time = (v * 0.001).clamp(0.005, 2.0);
                }
            } else if let Some(&v) = params.get("release_time") {
                if v.is_finite() {
                    limiter.release_time = v.clamp(0.005, 2.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(limiter))
        },
    },
    NodeRegistration {
        canonical: "EffectChorus",
        aliases: &["BbdChorusNode"],
        create: |config, _sample_rate| {
            let mut fx = EffectChorus::new();
            if let Some(&v) = config.params.get("rate_hz").or(config.params.get("rate")) {
                fx.rate_hz = v.clamp(0.05, 10.0);
            }
            if let Some(&v) = config.params.get("depth") {
                fx.depth = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = config
                .params
                .get("mix")
                .or_else(|| config.params.get("dry_wet"))
            {
                fx.mix = v.clamp(0.0, 1.0);
            }
            Box::new(ProcessorNodeAdapter::new(fx))
        },
    },
    NodeRegistration {
        canonical: "EffectFlanger",
        aliases: &["ThroughZeroFlangerNode"],
        create: |config, _sample_rate| {
            let mut fx = EffectFlanger::new();
            if let Some(&v) = config.params.get("rate_hz").or(config.params.get("rate")) {
                fx.rate_hz = v.clamp(0.05, 10.0);
            }
            if let Some(&v) = config.params.get("depth") {
                fx.depth = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = config.params.get("feedback") {
                fx.feedback = v.clamp(-0.95, 0.95);
            }
            if let Some(&v) = config
                .params
                .get("mix")
                .or_else(|| config.params.get("dry_wet"))
            {
                fx.mix = v.clamp(0.0, 1.0);
            }
            Box::new(ProcessorNodeAdapter::new(fx))
        },
    },
    NodeRegistration {
        canonical: "EffectPhaser",
        aliases: &[],
        create: |config, _sample_rate| {
            let mut fx = EffectPhaser::new();
            if let Some(&v) = config.params.get("rate_hz").or(config.params.get("rate")) {
                fx.rate_hz = v.clamp(0.05, 10.0);
            }
            if let Some(&v) = config.params.get("depth") {
                fx.depth = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = config.params.get("feedback") {
                fx.feedback = v.clamp(-0.95, 0.95);
            }
            if let Some(&v) = config.params.get("stages") {
                fx.stages = v.round().clamp(1.0, 6.0) as u8;
            }
            if let Some(&v) = config
                .params
                .get("mix")
                .or_else(|| config.params.get("dry_wet"))
            {
                fx.mix = v.clamp(0.0, 1.0);
            }
            Box::new(ProcessorNodeAdapter::new(fx))
        },
    },
    NodeRegistration {
        canonical: "RingModulator",
        aliases: &[],
        create: |config, _sample_rate| {
            let mut rm = RingModulator::new();
            if let Some(&v) = config.params.get("freq").or(config.params.get("frequency")) {
                if v.is_finite() {
                    rm.freq = v.clamp(0.1, 8000.0);
                }
            }
            if let Some(&v) = config.params.get("waveform") {
                if v.is_finite() {
                    rm.waveform = match v.round() as i32 {
                        1 => summoner_dsp::ring_mod::RingModWaveform::Triangle,
                        2 => summoner_dsp::ring_mod::RingModWaveform::Saw,
                        3 => summoner_dsp::ring_mod::RingModWaveform::Square,
                        _ => summoner_dsp::ring_mod::RingModWaveform::Sine,
                    };
                }
            }
            Box::new(ProcessorNodeAdapter::new(rm))
        },
    },
    NodeRegistration {
        canonical: "FrequencyShifter",
        aliases: &[],
        create: |config, _sample_rate| {
            let mut fs = FrequencyShifter::new();
            if let Some(&v) = config.params.get("freq").or(config.params.get("frequency")) {
                if v.is_finite() {
                    fs.freq = v.clamp(-4000.0, 4000.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(fs))
        },
    },
    NodeRegistration {
        canonical: "LufsMeterNode",
        aliases: &[],
        create: |_config, _sample_rate| Box::new(ProcessorNodeAdapter::new(LufsMeterNode::new())),
    },
    NodeRegistration {
        canonical: "GranularSynthNode",
        aliases: &[],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut node = GranularSynthNode::new_with_fallback(sample_rate);
            if let Some(&v) = params.get("grain_size_ms") {
                if v.is_finite() {
                    node.grain_size_ms = v.clamp(5.0, 1000.0);
                }
            }
            if let Some(&v) = params.get("density") {
                if v.is_finite() {
                    node.density = v.clamp(0.0, 200.0);
                }
            }
            if let Some(&v) = params.get("spray") {
                if v.is_finite() {
                    node.spray = v.clamp(0.0, 1.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "EffectDelay",
        aliases: &["DelayNode"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let delay_time = *params
                .get("delay_time")
                .or_else(|| params.get("delay_time_sec"))
                .or_else(|| params.get("time"))
                .unwrap_or(&0.3);
            let mix = *params
                .get("mix")
                .or_else(|| params.get("dry_wet"))
                .unwrap_or(&0.3);
            let mut delay =
                EffectDelay::new(delay_time, *params.get("feedback").unwrap_or(&0.4), mix);
            if let Some(&d) = params.get("damp").or_else(|| params.get("damping")) {
                delay.damp = d.clamp(0.0, 0.99);
            }
            Box::new(ProcessorNodeAdapter::new(delay))
        },
    },
    NodeRegistration {
        canonical: "EffectReverb",
        aliases: &["ReverbNode"],
        create: |config, sample_rate| {
            let params = &config.params;
            let room_size = *params
                .get("room_size")
                .or_else(|| params.get("size"))
                .unwrap_or(&0.7);
            let mix = *params
                .get("mix")
                .or_else(|| params.get("dry_wet"))
                .unwrap_or(&0.3);
            let mut rev = EffectReverb::new_with_rate(room_size, mix, sample_rate);
            if let Some(&d) = params.get("damping").or_else(|| params.get("damp")) {
                rev.damping = d.clamp(0.0, 0.99);
            }
            Box::new(ProcessorNodeAdapter::new(rev))
        },
    },
    NodeRegistration {
        canonical: "WavefolderNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let mut node = WavefolderNode::new(
                *params.get("threshold").unwrap_or(&0.5),
                *params.get("folds").unwrap_or(&4.0) as u8,
                *params.get("drive").unwrap_or(&2.0),
            );
            if let Some(&mix) = params.get("mix").or_else(|| params.get("dry_wet")) {
                if mix.is_finite() {
                    node.mix = mix.clamp(0.0, 1.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "PitchShifterNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let mut node = PitchShifterNode::new(*params.get("semitones").unwrap_or(&0.0));
            if let Some(&mix) = params.get("mix") {
                if mix.is_finite() {
                    node.mix = mix.clamp(0.0, 1.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "BitcrusherNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let bit_depth = params
                .get("bit_depth")
                .or_else(|| params.get("bits"))
                .copied()
                .filter(|v| v.is_finite())
                .map(|v| v.round().clamp(1.0, 16.0) as u8)
                .unwrap_or(8);
            let sample_reduction = params
                .get("sample_reduction")
                .or_else(|| params.get("sample_rate_reduction"))
                .or_else(|| params.get("downsample"))
                .copied()
                .filter(|v| v.is_finite())
                .map(|v| v.round().clamp(1.0, 64.0) as u32)
                .unwrap_or(4);
            let mut node = BitcrusherNode::new(bit_depth, sample_reduction);
            if let Some(&mix) = params.get("mix") {
                if mix.is_finite() {
                    node.mix = mix.clamp(0.0, 1.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "MidSideNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(MidSideNode::new(
                *params.get("width").unwrap_or(&1.0),
            )))
        },
    },
    NodeRegistration {
        canonical: "ParametricEqNode",
        aliases: &[],
        create: |config, _sample_rate| {
            const BAND_FREQ_KEYS: [&str; 8] = [
                "band_0_freq",
                "band_1_freq",
                "band_2_freq",
                "band_3_freq",
                "band_4_freq",
                "band_5_freq",
                "band_6_freq",
                "band_7_freq",
            ];
            const BAND_GAIN_KEYS: [&str; 8] = [
                "band_0_gain",
                "band_1_gain",
                "band_2_gain",
                "band_3_gain",
                "band_4_gain",
                "band_5_gain",
                "band_6_gain",
                "band_7_gain",
            ];
            let mut eq = ParametricEqNode::new();
            for idx in 0..8 {
                let mut changed = false;
                let mut freq = eq.bands[idx].freq;
                let mut gain = eq.bands[idx].gain_db;
                if let Some(&f) = config.params.get(BAND_FREQ_KEYS[idx]) {
                    if f.is_finite() {
                        freq = f;
                        changed = true;
                    }
                }
                if let Some(&g) = config.params.get(BAND_GAIN_KEYS[idx]) {
                    if g.is_finite() {
                        gain = g;
                        changed = true;
                    }
                }
                if changed {
                    let band = eq.bands[idx];
                    eq.set_band(idx, band.filter_type, freq, gain, band.q, band.enabled);
                }
            }
            Box::new(ProcessorNodeAdapter::new(eq))
        },
    },
    NodeRegistration {
        canonical: "MultiChannelSpectralEqualizerNode",
        aliases: &["SpectralEqualizer"],
        create: |config, sample_rate| {
            let num_bands = config
                .params
                .get("num_bands")
                .copied()
                .filter(|v| v.is_finite())
                .map(|v| (v.round() as usize).clamp(4, 32))
                .unwrap_or(8);
            let mut eq =
                summoner_dsp::MultiChannelSpectralEqualizerNode::new(sample_rate, 2, num_bands);
            for (k, &v) in &config.params {
                if !v.is_finite() {
                    continue;
                }
                if let Some(idx) = k
                    .strip_prefix("band_")
                    .and_then(|r| r.strip_suffix("_gain"))
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    if idx < eq.num_bands {
                        eq.set_band_gain(idx, v);
                    }
                }
            }
            Box::new(ProcessorNodeAdapter::new(eq))
        },
    },
    NodeRegistration {
        canonical: "SimdPolyWavetableOscillator",
        aliases: &["SimdWavetableOscillator"],
        create: |config, sample_rate| {
            let mut osc = summoner_dsp::oscillators::SimdPolyWavetableOscillator::new(sample_rate);
            if let Some(&v) = config.params.get("morph").filter(|v| v.is_finite()) {
                osc.set_morph(v.clamp(0.0, 1.0));
            }
            Box::new(ProcessorNodeAdapter::new(osc))
        },
    },
    NodeRegistration {
        canonical: "MultibandCompressorNode",
        aliases: &["MultibandCompressor"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let mut mb = summoner_dsp::MultibandCompressorNode::new();
            if let Some(&v) = params.get("low_mid_freq") {
                if v.is_finite() {
                    mb.low_mid_freq = v.clamp(40.0, 1000.0);
                }
            }
            if let Some(&v) = params.get("mid_high_freq") {
                if v.is_finite() {
                    mb.mid_high_freq = v.clamp(500.0, 12000.0);
                }
            }
            mb.sync_crossovers();
            if let Some(&v) = params.get("low_threshold") {
                if v.is_finite() {
                    mb.low_comp.threshold = v.clamp(-60.0, 0.0);
                }
            }
            if let Some(&v) = params.get("mid_threshold") {
                if v.is_finite() {
                    mb.mid_comp.threshold = v.clamp(-60.0, 0.0);
                }
            }
            if let Some(&v) = params.get("high_threshold") {
                if v.is_finite() {
                    mb.high_comp.threshold = v.clamp(-60.0, 0.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(mb))
        },
    },
    NodeRegistration {
        canonical: "MultibandCompressor8Node",
        aliases: &["Multiband8", "MasteringMultiband8", "EightBandCompressor"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::MultibandCompressor8Node::new(sample_rate);
            if let Some(&v) = config.params.get("drive_db") {
                node.set_param(summoner_dsp::multiband_8band::PARAM_DRIVE_DB, v);
            }
            if let Some(&v) = config.params.get("ceiling_db") {
                node.set_param(summoner_dsp::multiband_8band::PARAM_CEILING_DB, v);
            }
            if let Some(&v) = config.params.get("limiter_release_ms") {
                node.set_param(summoner_dsp::multiband_8band::PARAM_LIMITER_RELEASE_MS, v);
            }
            if let Some(&v) = config.params.get("maximizer_enabled") {
                node.set_param(summoner_dsp::multiband_8band::PARAM_MAXIMIZER_ENABLED, v);
            }
            if let Some(&v) = config.params.get("mix") {
                node.set_param(summoner_dsp::multiband_8band::PARAM_MIX, v);
            }
            if let Some(&v) = config.params.get("output_gain_db") {
                node.set_param(summoner_dsp::multiband_8band::PARAM_OUTPUT_GAIN_DB, v);
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "TapeSaturationNode",
        aliases: &["TapeSaturation"],
        create: |config, sample_rate| {
            let params = &config.params;
            let drive = *params.get("drive").unwrap_or(&2.0);
            let saturation = *params
                .get("saturation")
                .or_else(|| params.get("warmth"))
                .unwrap_or(&0.5);
            let mut node = summoner_dsp::TapeSaturationNode::new(drive, saturation);
            if let Some(&wf) = params.get("wow_flutter").or_else(|| params.get("flutter")) {
                if wf.is_finite() {
                    node.wow_flutter = wf.clamp(0.0, 1.0);
                }
            }
            if let Some(&h) = params.get("hysteresis") {
                if h.is_finite() {
                    node.hysteresis = h.clamp(0.0, 1.0);
                }
            }
            if let Some(&spd) = params.get("speed") {
                if spd >= 25.0 {
                    node.set_speed(summoner_dsp::TapeSpeed::Ips30);
                } else if spd <= 10.0 {
                    node.set_speed(summoner_dsp::TapeSpeed::Ips7_5);
                } else {
                    node.set_speed(summoner_dsp::TapeSpeed::Ips15);
                }
            }
            if let Some(&bias) = params.get("bias") {
                if bias.is_finite() {
                    node.bias = bias.clamp(-1.0, 1.0);
                }
            }
            if let Some(&hb) = params.get("head_bump") {
                if hb.is_finite() {
                    node.head_bump = hb.clamp(0.0, 1.0);
                }
            }
            if let Some(&mix) = params.get("mix").or_else(|| params.get("dry_wet")) {
                if mix.is_finite() {
                    node.dry_wet = mix.clamp(0.0, 1.0);
                }
            }
            if let Some(&tone) = params.get("tone") {
                if tone.is_finite() {
                    node.tone = tone.clamp(0.0, 1.0);
                }
            }
            if let Some(&gain) = params.get("output_gain") {
                if gain.is_finite() {
                    node.output_gain = gain.clamp(0.0, 2.0);
                }
            }
            node.set_sample_rate(sample_rate as f32);
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "TubeSaturationNode",
        aliases: &["TubeSaturation"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let drive = *params.get("drive").unwrap_or(&2.5);
            let bias = *params
                .get("bias")
                .or_else(|| params.get("bias_voltage_v"))
                .unwrap_or(&-1.85);
            let mut node = summoner_dsp::TubeSaturationNode::new(drive, bias);
            if let Some(&topo) = params.get("topology") {
                match topo.round() as i32 {
                    0 => node.topology = summoner_dsp::TubeTopology::Triode12AX7,
                    1 => node.topology = summoner_dsp::TubeTopology::PentodeEL34,
                    2 => node.topology = summoner_dsp::TubeTopology::BeamTetrode6L6,
                    _ => node.topology = summoner_dsp::TubeTopology::CleanModern,
                }
            }
            if let Some(&plate) = params
                .get("plate_voltage")
                .or_else(|| params.get("plate_voltage_v"))
            {
                node.plate_voltage_v = plate;
            }
            if let Some(&sag) = params.get("sag_compression") {
                node.sag_compression = sag;
            }
            if let Some(&asym) = params.get("asymmetry") {
                node.asymmetry = asym;
            }
            if let Some(&warmth) = params.get("warmth") {
                node.warmth = warmth;
            }
            if let Some(&mix) = params.get("mix").or_else(|| params.get("dry_wet")) {
                if mix.is_finite() {
                    node.dry_wet = mix.clamp(0.0, 1.0);
                }
            }
            if let Some(&gain) = params.get("output_gain") {
                if gain.is_finite() {
                    node.output_gain = gain.clamp(0.0, 2.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "ConsoleEmulationNode",
        aliases: &["ConsoleEmulation"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let mode = summoner_dsp::ConsoleMode::from_f32(*params.get("mode").unwrap_or(&0.0));
            let drive = *params.get("drive").unwrap_or(&1.5);
            let mut node = summoner_dsp::ConsoleEmulationNode::new(mode, drive);
            if let Some(&warmth) = params.get("warmth") {
                if warmth.is_finite() {
                    node.warmth = warmth.clamp(0.0, 1.0);
                    node.update_filters();
                }
            }
            if let Some(&iron) = params
                .get("transformer_iron")
                .or_else(|| params.get("iron"))
            {
                node.transformer_iron = iron;
            }
            if let Some(&crosstalk) = params.get("crosstalk") {
                node.crosstalk = crosstalk;
            }
            if let Some(&mix) = params.get("mix").or_else(|| params.get("dry_wet")) {
                if mix.is_finite() {
                    node.dry_wet = mix.clamp(0.0, 1.0);
                }
            }
            if let Some(&gain) = params.get("output_gain") {
                if gain.is_finite() {
                    node.output_gain = gain.clamp(0.0, 2.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "DistortionNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let mut node = DistortionNode::new(
                DistortionType::SoftClipping,
                *params.get("drive").unwrap_or(&2.0),
            );
            if let Some(&v) = params.get("mix").or_else(|| params.get("dry_wet")) {
                if v.is_finite() {
                    node.mix = v.clamp(0.0, 1.0);
                }
            }
            if let Some(&v) = params.get("tone") {
                if v.is_finite() {
                    node.tone = v.clamp(0.1, 1.0);
                }
            }
            if let Some(&v) = params.get("bit_depth") {
                if v.is_finite() {
                    node.bit_depth = v.round().clamp(1.0, 16.0) as u8;
                }
            }
            if let Some(&v) = params
                .get("sample_reduction")
                .or_else(|| params.get("sample_rate_reduction"))
            {
                if v.is_finite() {
                    node.sample_reduction = v.round().clamp(1.0, 32.0) as u32;
                }
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "NoiseGateNode",
        aliases: &["NoiseGate"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::NoiseGateNode::with_params(
                    *params
                        .get("threshold")
                        .or_else(|| params.get("threshold_db"))
                        .unwrap_or(&-40.0),
                    *params.get("ratio").unwrap_or(&4.0),
                    *params
                        .get("attack")
                        .or_else(|| params.get("attack_ms"))
                        .unwrap_or(&5.0),
                    *params
                        .get("release")
                        .or_else(|| params.get("release_ms"))
                        .unwrap_or(&100.0),
                ),
            ))
        },
    },
    NodeRegistration {
        canonical: "DeesserNode",
        aliases: &["Deesser"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let mut ds = summoner_dsp::DeesserNode::new();
            if let Some(&v) = params.get("frequency").or_else(|| params.get("freq")) {
                if v.is_finite() {
                    ds.frequency = v.clamp(1500.0, 16000.0);
                }
            }
            if let Some(&v) = params
                .get("threshold")
                .or_else(|| params.get("threshold_db"))
            {
                if v.is_finite() {
                    ds.threshold_db = v.clamp(-60.0, 0.0);
                }
            }
            if let Some(&v) = params.get("ratio") {
                if v.is_finite() {
                    ds.ratio = v.clamp(1.0, 20.0);
                }
            }
            if let Some(&v) = params.get("attack").or_else(|| params.get("attack_ms")) {
                if v.is_finite() {
                    ds.attack = (v * 0.001).max(0.0001);
                }
            }
            if let Some(&v) = params.get("release").or_else(|| params.get("release_ms")) {
                if v.is_finite() {
                    ds.release = (v * 0.001).max(0.001);
                }
            }
            Box::new(ProcessorNodeAdapter::new(ds))
        },
    },
    NodeRegistration {
        canonical: "HarmonicExciterNode",
        aliases: &["HarmonicExciter"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let mut ex = summoner_dsp::HarmonicExciterNode::new();
            if let Some(&v) = params.get("frequency").or_else(|| params.get("freq")) {
                if v.is_finite() {
                    ex.frequency = v.clamp(500.0, 16000.0);
                }
            }
            if let Some(&v) = params.get("drive") {
                if v.is_finite() {
                    ex.drive = v.clamp(0.1, 10.0);
                }
            }
            if let Some(&v) = params
                .get("blend")
                .or_else(|| params.get("mix"))
                .or_else(|| params.get("dry_wet"))
            {
                if v.is_finite() {
                    ex.blend = v.clamp(0.0, 1.0);
                }
            }
            Box::new(ProcessorNodeAdapter::new(ex))
        },
    },
    NodeRegistration {
        canonical: "NamAmpNode",
        aliases: &["NamAmp"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::NamAmpNode::new(
                *params.get("drive").unwrap_or(&1.5),
                *params.get("output_gain").unwrap_or(&1.0),
                *params.get("gate_threshold").unwrap_or(&-60.0),
            )))
        },
    },
];

pub struct NodeFactory;

impl NodeFactory {
    /// Return every canonical node kind registered in `NODE_REGISTRY` and `EXTENDED_NODE_REGISTRY`.
    pub fn registered_kinds() -> Vec<&'static str> {
        let mut kinds = Vec::with_capacity(
            NODE_REGISTRY.len()
                + super::factory_extended::EXTENDED_NODE_REGISTRY.len()
                + super::factory_extended_b::EXTENDED_NODE_REGISTRY_B.len(),
        );
        for reg in NODE_REGISTRY
            .iter()
            .chain(super::factory_extended::EXTENDED_NODE_REGISTRY.iter())
            .chain(super::factory_extended_b::EXTENDED_NODE_REGISTRY_B.iter())
        {
            if !kinds.contains(&reg.canonical) {
                kinds.push(reg.canonical);
            }
        }
        kinds
    }

    /// Resolve a canonical name, local alias, or catalog alias to its canonical entry.
    pub fn resolve_canonical(kind: &str) -> Option<&'static str> {
        for reg in NODE_REGISTRY
            .iter()
            .chain(super::factory_extended::EXTENDED_NODE_REGISTRY.iter())
            .chain(super::factory_extended_b::EXTENDED_NODE_REGISTRY_B.iter())
        {
            if reg.canonical == kind || reg.aliases.contains(&kind) {
                return Some(reg.canonical);
            }
        }
        if let Ok(idx) =
            super::catalog_aliases_a::CATALOG_ALIASES_A.binary_search_by_key(&kind, |&(k, _)| k)
        {
            return Some(super::catalog_aliases_a::CATALOG_ALIASES_A[idx].1);
        }
        if let Ok(idx) =
            super::catalog_aliases_b::CATALOG_ALIASES_B.binary_search_by_key(&kind, |&(k, _)| k)
        {
            return Some(super::catalog_aliases_b::CATALOG_ALIASES_B[idx].1);
        }
        None
    }

    /// Create a node at the default 44.1 kHz rate (prefer create_node_with_rate).
    pub fn create_node(config: &NodeConfig) -> Option<Box<dyn AudioNode>> {
        Self::create_node_with_rate(config, 44100)
    }

    /// Create a node whose internal state is sized for sample_rate.
    pub fn create_node_with_rate(
        config: &NodeConfig,
        sample_rate: u32,
    ) -> Option<Box<dyn AudioNode>> {
        let canonical = Self::resolve_canonical(&config.kind)?;
        let reg = NODE_REGISTRY
            .iter()
            .chain(super::factory_extended::EXTENDED_NODE_REGISTRY.iter())
            .chain(super::factory_extended_b::EXTENDED_NODE_REGISTRY_B.iter())
            .find(|r| r.canonical == canonical)?;
        Some((reg.create)(config, sample_rate))
    }
}

pub fn graph_from_project(project: &ProjectConfig, max_block_size: usize) -> NodeGraph {
    let mut graph = NodeGraph::new(project.name.clone(), max_block_size, 2);

    if let Some(track) = project.tracks.first() {
        for nc in &track.nodes {
            if let Some(node) =
                NodeFactory::create_node_with_rate(nc, project.transport.sample_rate)
            {
                graph.add_node(node);
            } else {
                eprintln!(
                    "Warning: Unknown node kind '{}'; using passthrough",
                    nc.kind
                );
                graph.add_node(Box::new(summoner_core::node::PassthroughNode));
            }
        }

        for conn in &track.connections {
            let parts_from: Vec<&str> = conn.from.split(':').collect();
            let parts_to: Vec<&str> = conn.to.split(':').collect();
            if parts_from.len() == 2 && parts_to.len() == 2 {
                if let (Ok(f_node), Ok(f_port), Ok(t_node), Ok(t_port)) = (
                    parts_from[0].parse::<usize>(),
                    parts_from[1].parse::<usize>(),
                    parts_to[0].parse::<usize>(),
                    parts_to[1].parse::<usize>(),
                ) {
                    graph.add_edge(Edge {
                        from_node: f_node,
                        from_port: f_port,
                        to_node: t_node,
                        to_port: t_port,
                    });
                }
            }
        }
    }

    graph.compile();
    graph
}
