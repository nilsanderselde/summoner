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
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::AetherSynth::new(
                freq,
            )))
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
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::PluckSynth::new(
                freq,
            )))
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
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::GlitchAetherMachine::new(freq),
            ))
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
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::CyberpunkSubSynth::new(freq),
            ))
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
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::AtmosphericPadSynth::new(freq),
            ))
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
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(NoiseGen::new(
                summoner_dsp::oscillators::NoiseType::White,
            )))
        },
    },
    NodeRegistration {
        canonical: "FilterLadder",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(FilterLadder::new(
                *params.get("cutoff").unwrap_or(&1000.0),
                *params.get("res").unwrap_or(&0.0),
            )))
        },
    },
    NodeRegistration {
        canonical: "FilterSVF",
        aliases: &["StateVariableFilterNode"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(FilterSVF::new(
                *params.get("cutoff").unwrap_or(&1000.0),
                *params.get("res").unwrap_or(&0.0),
            )))
        },
    },
    NodeRegistration {
        canonical: "FilterComb",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(FilterComb::new(
                *params.get("freq").unwrap_or(&440.0),
                *params.get("feedback").unwrap_or(&0.5),
            )))
        },
    },
    NodeRegistration {
        canonical: "SamplerNode",
        aliases: &[],
        create: |_config, sample_rate| {
            Box::new(ProcessorNodeAdapter::new(SamplerNode::new_with_fallback(
                sample_rate,
            )))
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
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(FilterBiquad::new(
                summoner_dsp::biquad::FilterType::Lowpass,
                *params.get("cutoff").unwrap_or(&1000.0),
            )))
        },
    },
    NodeRegistration {
        canonical: "CompressorNode",
        aliases: &[],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::StereoCompressorNode::new(),
            ))
        },
    },
    NodeRegistration {
        canonical: "LimiterNode",
        aliases: &[],
        create: |_config, _sample_rate| Box::new(ProcessorNodeAdapter::new(LimiterNode::new(64))),
    },
    NodeRegistration {
        canonical: "EffectChorus",
        aliases: &["BbdChorusNode"],
        create: |_config, _sample_rate| Box::new(ProcessorNodeAdapter::new(EffectChorus::new())),
    },
    NodeRegistration {
        canonical: "EffectFlanger",
        aliases: &["ThroughZeroFlangerNode"],
        create: |_config, _sample_rate| Box::new(ProcessorNodeAdapter::new(EffectFlanger::new())),
    },
    NodeRegistration {
        canonical: "EffectPhaser",
        aliases: &[],
        create: |_config, _sample_rate| Box::new(ProcessorNodeAdapter::new(EffectPhaser::new())),
    },
    NodeRegistration {
        canonical: "RingModulator",
        aliases: &[],
        create: |_config, _sample_rate| Box::new(ProcessorNodeAdapter::new(RingModulator::new())),
    },
    NodeRegistration {
        canonical: "FrequencyShifter",
        aliases: &[],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(FrequencyShifter::new()))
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
        create: |_config, sample_rate| {
            Box::new(ProcessorNodeAdapter::new(
                GranularSynthNode::new_with_fallback(sample_rate),
            ))
        },
    },
    NodeRegistration {
        canonical: "EffectDelay",
        aliases: &["DelayNode"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let mut delay = EffectDelay::new(
                *params.get("delay_time").unwrap_or(&0.3),
                *params.get("feedback").unwrap_or(&0.4),
                *params.get("mix").unwrap_or(&0.3),
            );
            if let Some(&d) = params.get("damp").or_else(|| params.get("damping")) {
                delay.damp = d.clamp(0.0, 0.99);
            }
            Box::new(ProcessorNodeAdapter::new(delay))
        },
    },
    NodeRegistration {
        canonical: "EffectReverb",
        aliases: &["ReverbNode"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(EffectReverb::new(
                *params.get("room_size").unwrap_or(&0.7),
                *params.get("mix").unwrap_or(&0.3),
            )))
        },
    },
    NodeRegistration {
        canonical: "WavefolderNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(WavefolderNode::new(
                *params.get("threshold").unwrap_or(&0.5),
                *params.get("folds").unwrap_or(&4.0) as u8,
                *params.get("drive").unwrap_or(&2.0),
            )))
        },
    },
    NodeRegistration {
        canonical: "PitchShifterNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(PitchShifterNode::new(
                *params.get("semitones").unwrap_or(&0.0),
            )))
        },
    },
    NodeRegistration {
        canonical: "BitcrusherNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(BitcrusherNode::new(
                *params.get("bit_depth").unwrap_or(&8.0) as u8,
                *params.get("sample_reduction").unwrap_or(&4.0) as u32,
            )))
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
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(ParametricEqNode::new()))
        },
    },
    NodeRegistration {
        canonical: "MultiChannelSpectralEqualizerNode",
        aliases: &["SpectralEqualizer"],
        create: |_config, sample_rate| {
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::MultiChannelSpectralEqualizerNode::new(sample_rate, 2, 8),
            ))
        },
    },
    NodeRegistration {
        canonical: "SimdPolyWavetableOscillator",
        aliases: &["SimdWavetableOscillator"],
        create: |_config, sample_rate| {
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::oscillators::SimdPolyWavetableOscillator::new(sample_rate),
            ))
        },
    },
    NodeRegistration {
        canonical: "MultibandCompressorNode",
        aliases: &["MultibandCompressor"],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::MultibandCompressorNode::new(),
            ))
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
        create: |config, _sample_rate| {
            let params = &config.params;
            let mut node = summoner_dsp::TapeSaturationNode::new(
                *params.get("drive").unwrap_or(&2.0),
                *params.get("saturation").unwrap_or(&0.5),
            );
            if let Some(&wf) = params.get("wow_flutter").or_else(|| params.get("flutter")) {
                node.wow_flutter = wf.clamp(0.0, 1.0);
            }
            if let Some(&h) = params.get("hysteresis") {
                node.hysteresis = h.clamp(0.0, 1.0);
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
                node.bias = bias;
            }
            if let Some(&hb) = params.get("head_bump") {
                node.head_bump = hb;
            }
            if let Some(&wf) = params.get("wow_flutter") {
                node.wow_flutter = wf;
            }
            if let Some(&hys) = params.get("hysteresis") {
                node.hysteresis = hys;
            }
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
                node.warmth = warmth;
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
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "DistortionNode",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(DistortionNode::new(
                DistortionType::SoftClipping,
                *params.get("drive").unwrap_or(&2.0),
            )))
        },
    },
    NodeRegistration {
        canonical: "NoiseGateNode",
        aliases: &["NoiseGate"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::NoiseGateNode::with_params(
                    *params.get("threshold").unwrap_or(&-40.0),
                    *params.get("ratio").unwrap_or(&4.0),
                    *params.get("attack").unwrap_or(&5.0),
                    *params.get("release").unwrap_or(&100.0),
                ),
            ))
        },
    },
    NodeRegistration {
        canonical: "DeesserNode",
        aliases: &["Deesser"],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::DeesserNode::new()))
        },
    },
    NodeRegistration {
        canonical: "HarmonicExciterNode",
        aliases: &["HarmonicExciter"],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::HarmonicExciterNode::new(),
            ))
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
    NodeRegistration {
        canonical: "RnnoiseNode",
        aliases: &["Rnnoise"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::RnnoiseNode::new(
                *params.get("suppression").unwrap_or(&-12.0),
            )))
        },
    },
    NodeRegistration {
        canonical: "AiAutoGainNode",
        aliases: &["AiAutoGain"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::AiAutoGainNode::new(*params.get("target_lufs").unwrap_or(&-18.0)),
            ))
        },
    },
    NodeRegistration {
        canonical: "DdspTimbreTransferNode",
        aliases: &["DdspTimbreTransfer"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::DdspTimbreTransferNode::new(
                    *params.get("harmonics").unwrap_or(&32.0) as usize,
                    *params.get("noise").unwrap_or(&0.05),
                ),
            ))
        },
    },
    NodeRegistration {
        canonical: "VocalHarmonyGeneratorNode",
        aliases: &["VocalHarmonizer"],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::VocalHarmonyGeneratorNode::default(),
            ))
        },
    },
    NodeRegistration {
        canonical: "NeuralDereverbNode",
        aliases: &["NeuralDereverb"],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::NeuralDereverbNode::new(),
            ))
        },
    },
    NodeRegistration {
        canonical: "NeuralSuperResolutionNode",
        aliases: &["NeuralSuperResolution"],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::NeuralSuperResolutionNode::new(),
            ))
        },
    },
    NodeRegistration {
        canonical: "SamplerDevice",
        aliases: &[],
        create: |_config, sample_rate| {
            let mut bank = summoner_dsp::sampler::MultiSampleBank::new();
            let base_dir = if std::path::Path::new("samples").exists() {
                std::path::Path::new("samples")
            } else {
                std::path::Path::new(".")
            };
            summoner_dsp::sampler::load_bank_buffers(&mut bank, base_dir);
            bank.ensure_default_fallback(sample_rate);
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::SamplerDevice::new(
                bank,
            )))
        },
    },
    NodeRegistration {
        canonical: "MultiSamplerNode",
        aliases: &[],
        create: |_config, sample_rate| {
            let mut bank = summoner_dsp::sampler::MultiSampleBank::new();
            let base_dir = if std::path::Path::new("samples").exists() {
                std::path::Path::new("samples")
            } else {
                std::path::Path::new(".")
            };
            summoner_dsp::sampler::load_bank_buffers(&mut bank, base_dir);
            bank.ensure_default_fallback(sample_rate);
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::sampler::MultiSamplerNode::new(bank),
            ))
        },
    },
    NodeRegistration {
        canonical: "Sf2SoundFont",
        aliases: &["SoundFontNode", "SfzSampler"],
        create: |config, sample_rate| {
            let mut bank = if let Some(ref ps) = config.plugin_state {
                let path = std::path::Path::new(&ps.plugin_path);
                if !ps.plugin_path.is_empty() && path.exists() {
                    if let Ok(bytes) = std::fs::read(path) {
                        if let Ok(sf2) = summoner_dsp::Sf2SoundFont::parse(&bytes) {
                            summoner_dsp::sampler::MultiSampleBank::from_sf2(&sf2, sample_rate)
                        } else {
                            summoner_dsp::sampler::MultiSampleBank::new_default_gm_bank(sample_rate)
                        }
                    } else {
                        summoner_dsp::sampler::MultiSampleBank::new_default_gm_bank(sample_rate)
                    }
                } else {
                    summoner_dsp::sampler::MultiSampleBank::new_default_gm_bank(sample_rate)
                }
            } else {
                summoner_dsp::sampler::MultiSampleBank::new_default_gm_bank(sample_rate)
            };
            bank.ensure_default_fallback(sample_rate);
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::sampler::MultiSamplerNode::new(bank),
            ))
        },
    },
    NodeRegistration {
        canonical: "PluginNode",
        aliases: &["VstPluginNode", "ClapPluginNode"],
        create: |config, _sample_rate| {
            let format = if config.kind.contains("Vst") {
                summoner_dsp::PluginFormat::Vst3
            } else {
                summoner_dsp::PluginFormat::Clap
            };
            let descriptor = summoner_dsp::PluginDescriptor {
                name: config
                    .params
                    .get("name_hash")
                    .map(|_| "Plugin")
                    .unwrap_or("HostedPluginNode")
                    .to_string(),
                vendor: "ThirdParty".to_string(),
                format,
                path: std::path::PathBuf::from("plugins/hosted.vst3"),
                version: "1.0.0".to_string(),
                category: "Audio Effect".to_string(),
                num_inputs: 2,
                num_outputs: 2,
            };
            let mut node = summoner_dsp::PluginAudioNode::new(descriptor);
            if let Some(ref ps) = config.plugin_state {
                let dsp_ps = summoner_dsp::PluginStateConfig {
                    plugin_name: ps.plugin_name.clone(),
                    plugin_path: ps.plugin_path.clone(),
                    format: ps.format.clone(),
                    is_bypassed: ps.is_bypassed,
                    state_base64: ps.state_base64.clone(),
                    parameters: ps.parameters.clone(),
                };
                node.restore_state(&dsp_ps);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "TonewheelOrganNode",
        aliases: &["TonewheelOrgan", "TonewheelOrganModel"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut organ = summoner_dsp::TonewheelOrgan::new(sample_rate);
            if let Some(&gain) = params.get("gain") {
                organ.master_gain = gain;
            }
            if let Some(&click) = params.get("key_click") {
                organ.key_click_amount = click;
            }
            if let Some(&leak) = params.get("crosstalk") {
                organ.crosstalk_amount = leak;
            }
            Box::new(ProcessorNodeAdapter::new(organ))
        },
    },
    NodeRegistration {
        canonical: "RotarySpeakerNode",
        aliases: &["RotarySpeaker", "RotarySpeakerModel"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut speaker = summoner_dsp::RotarySpeaker::new(sample_rate);
            if let Some(&drive) = params.get("drive") {
                speaker.drive_saturation_db = drive;
            }
            if let Some(&mix) = params.get("mix") {
                speaker.wet_mix = mix;
            }
            if let Some(&bal) = params.get("horn_drum_balance") {
                speaker.horn_drum_balance_pct = bal;
            }
            Box::new(ProcessorNodeAdapter::new(speaker))
        },
    },
    NodeRegistration {
        canonical: "ElectricPianoNode",
        aliases: &["ElectricPiano", "ElectricPianoModel"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut ep = summoner_dsp::ElectricPiano::new(sample_rate);
            if let Some(&gain) = params.get("gain") {
                ep.master_gain = gain;
            }
            if let Some(&hardness) = params.get("hardness") {
                ep.hammer_hardness = hardness;
            }
            if let Some(&gap) = params.get("air_gap") {
                ep.air_gap_mm = gap;
            }
            if let Some(&bark) = params.get("bark") {
                ep.bark_drive = bark;
            }
            if let Some(&tonebar) = params.get("tonebar") {
                ep.tonebar_coupling = tonebar;
            }
            if let Some(&clunk) = params.get("damper_clunk") {
                ep.damper_clunk_volume = clunk;
            }
            Box::new(ProcessorNodeAdapter::new(ep))
        },
    },
    NodeRegistration {
        canonical: "SitarNode",
        aliases: &["Sitar", "SitarModel"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut sitar = summoner_dsp::Sitar::new(sample_rate);
            if let Some(&gain) = params.get("gain") {
                sitar.master_gain = gain;
            }
            if let Some(&meend) = params.get("meend") {
                sitar.set_meend_pull(meend);
            }
            if let Some(&gap) = params.get("jawari_gap") {
                sitar.jawari.clearance_gap_mm = gap;
            }
            if let Some(&bleed) = params.get("tarab_bleed") {
                sitar.tarab.coupling_bleed = bleed;
            }
            Box::new(ProcessorNodeAdapter::new(sitar))
        },
    },
    NodeRegistration {
        canonical: "ConcertGrandPiano",
        aliases: &["ConcertGrandPianoNode", "GrandPiano", "GrandPianoModel"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::ConcertGrandPianoNode::new(sample_rate))
        },
    },
    NodeRegistration {
        canonical: "PipeOrgan",
        aliases: &["PipeOrganNode", "PipeOrganModel"],
        create: |_config, sample_rate| Box::new(summoner_dsp::PipeOrganNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "Clavinet",
        aliases: &["ClavinetNode", "ClavinetModel"],
        create: |_config, sample_rate| Box::new(summoner_dsp::Clavinet::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "BowedString",
        aliases: &["BowedStringNode", "BowedStringModel"],
        create: |_config, sample_rate| Box::new(summoner_dsp::BowedStringNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "Shakuhachi",
        aliases: &["ShakuhachiNode", "ShakuhachiModel"],
        create: |_config, sample_rate| Box::new(summoner_dsp::Shakuhachi::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "Koto",
        aliases: &["KotoNode"],
        create: |_config, sample_rate| Box::new(summoner_dsp::Koto::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "HurdyGurdy",
        aliases: &["HurdyGurdyNode"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::HurdyGurdy::new_instrument(sample_rate))
        },
    },
    NodeRegistration {
        canonical: "GlassArmonica",
        aliases: &["GlassArmonicaNode"],
        create: |_config, sample_rate| Box::new(summoner_dsp::GlassArmonica::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "FreeReed",
        aliases: &["FreeReedNode"],
        create: |_config, sample_rate| Box::new(summoner_dsp::FreeReedNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "VocalTract",
        aliases: &["VocalTractNode"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::VocalTractNode::new_midi(sample_rate))
        },
    },
    NodeRegistration {
        canonical: "WaveguideBrass",
        aliases: &["WaveguideBrassNode", "WaveguideBrassModel"],
        create: |_config, sample_rate| Box::new(summoner_dsp::WaveguideBrassNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "WaveguideMesh",
        aliases: &["WaveguideMeshNode"],
        create: |_config, sample_rate| Box::new(summoner_dsp::WaveguideMeshNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "WoodwindJet",
        aliases: &["WoodwindJetNode", "WoodwindJetModel", "TurkishNeyModel"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::WoodwindJetNode::new_midi(sample_rate))
        },
    },
    NodeRegistration {
        canonical: "GlottalPulse",
        aliases: &["GlottalPulseNode"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::GlottalPulseNode::new_instrument(sample_rate))
        },
    },
    NodeRegistration {
        canonical: "PercussionMembrane",
        aliases: &["PercussionMembraneNode"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::percussion_membrane::PercussionMembraneNode::new(sample_rate))
        },
    },
    NodeRegistration {
        canonical: "PlateTank",
        aliases: &["PlateTankNode"],
        create: |_config, sample_rate| Box::new(summoner_dsp::PlateTankNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "SpringLattice",
        aliases: &["SpringLatticeNode"],
        create: |_config, sample_rate| Box::new(summoner_dsp::SpringLatticeNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "CommutedPluckedString",
        aliases: &["CommutedPluckedStringNode"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::CommutedPluckedStringNode::new(sample_rate))
        },
    },
    NodeRegistration {
        canonical: "StruckIdiophoneResonator",
        aliases: &[
            "StruckIdiophoneResonatorNode",
            "SteelpanModel",
            "GamelanGender",
        ],
        create: |_config, sample_rate| {
            Box::new(
                summoner_dsp::idiophone_resonator::StruckIdiophoneResonatorNode::new(sample_rate),
            )
        },
    },
    NodeRegistration {
        canonical: "ModalSynthesis",
        aliases: &["ModalSynthesisNode"],
        create: |_config, sample_rate| Box::new(summoner_dsp::ModalSynthesisNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "DailySubtractiveSynth",
        aliases: &[],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::DailySubtractiveSynth::new(),
            ))
        },
    },
    NodeRegistration {
        canonical: "DailyWavetableSynth",
        aliases: &[],
        create: |_config, sample_rate| {
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::DailyWavetableSynth::new(sample_rate),
            ))
        },
    },
    NodeRegistration {
        canonical: "DailyFmSynth",
        aliases: &[],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::DailyFmSynth::new()))
        },
    },
    NodeRegistration {
        canonical: "Acid303Synth",
        aliases: &["Tb303", "Acid303"],
        create: |config, _sample_rate| {
            let params = &config.params;
            let mut synth = summoner_dsp::Acid303Synth::new();
            if let Some(&cutoff) = params.get("cutoff") {
                synth.cutoff = cutoff.clamp(60.0, 8000.0);
            }
            if let Some(&res) = params.get("resonance").or_else(|| params.get("res")) {
                synth.resonance = res.clamp(0.0, 0.99);
            }
            if let Some(&env_mod) = params.get("env_mod") {
                synth.env_mod = env_mod.clamp(0.0, 1.0);
            }
            if let Some(&decay) = params.get("decay") {
                synth.decay = decay.clamp(0.04, 1.5);
            }
            if let Some(&accent) = params.get("accent") {
                synth.accent = accent.clamp(0.0, 1.0);
            }
            if let Some(&waveform) = params.get("waveform") {
                synth.waveform = waveform.clamp(0.0, 1.0);
            }
            Box::new(ProcessorNodeAdapter::new(synth))
        },
    },
    NodeRegistration {
        canonical: "DailySampler",
        aliases: &[],
        create: |_config, sample_rate| {
            let mut bank = summoner_dsp::sampler::MultiSampleBank::new();
            bank.ensure_default_fallback(sample_rate);
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::DailySampler::new(
                bank,
            )))
        },
    },
    NodeRegistration {
        canonical: "StreamingSamplerNode",
        aliases: &[],
        create: |_config, sample_rate| {
            let mut bank = summoner_dsp::StreamingSampleBank::new();
            bank.ensure_default_fallback(sample_rate);
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::StreamingSamplerNode::new(std::sync::Arc::new(bank)),
            ))
        },
    },
    NodeRegistration {
        canonical: "GranularCloudNode",
        aliases: &[],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::GranularCloudNode::new_with_fallback(
                sample_rate,
            ))
        },
    },
    NodeRegistration {
        canonical: "AutoWah",
        aliases: &["AutoWahNode"],
        create: |_config, _sample_rate| Box::new(summoner_dsp::AutoWah::new()),
    },
    NodeRegistration {
        canonical: "AutoTune",
        aliases: &["AutoTuneNode"],
        create: |_config, _sample_rate| Box::new(summoner_dsp::autotune::AutoTuneNode::default()),
    },
    NodeRegistration {
        canonical: "TruePeakLimiter",
        aliases: &[],
        create: |_config, _sample_rate| Box::new(summoner_dsp::TruePeakLimiter::default()),
    },
    NodeRegistration {
        canonical: "ConvolutionReverb",
        aliases: &["ConvolutionReverbNode"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::ConvolutionReverbNode::new(
                    vec![1.0, 0.5, 0.25, 0.125],
                    *params.get("mix").unwrap_or(&0.3),
                ),
            ))
        },
    },
    NodeRegistration {
        canonical: "MultibandDynamicsProcessor",
        aliases: &[],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::MultibandDynamicsProcessor::new(
                sample_rate as f32,
            ))
        },
    },
    NodeRegistration {
        canonical: "GlitchGate",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::GlitchGate::new(
                *params.get("rate_hz").unwrap_or(&4.0),
                *params.get("pw").unwrap_or(&0.5),
            )))
        },
    },
    NodeRegistration {
        canonical: "GlitchStutter",
        aliases: &[],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::GlitchStutter::new(
                512,
            )))
        },
    },
    NodeRegistration {
        canonical: "GlitchShuffle",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::GlitchShuffle::new(
                *params.get("shuffle").unwrap_or(&0.3),
            )))
        },
    },
    NodeRegistration {
        canonical: "TapeStop",
        aliases: &[],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::TapeStop::new(
                0.5, 0.5,
            )))
        },
    },
    NodeRegistration {
        canonical: "AudioReverse",
        aliases: &[],
        create: |_config, _sample_rate| {
            Box::new(ProcessorNodeAdapter::new(summoner_dsp::AudioReverse::new(
                512,
            )))
        },
    },
    NodeRegistration {
        canonical: "BinauralSpatialPannerNode",
        aliases: &[],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::BinauralSpatialPannerNode::new(sample_rate))
        },
    },
    NodeRegistration {
        canonical: "AmbisonicsBinauralConvolver3D",
        aliases: &[],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::AmbisonicsBinauralConvolver3D::new(
                sample_rate,
                64,
            ))
        },
    },
    NodeRegistration {
        canonical: "ContinuousSpatialPannerDoppler3D",
        aliases: &[],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::ContinuousSpatialPannerDoppler3D::new(
                sample_rate,
            ))
        },
    },
    NodeRegistration {
        canonical: "MultichannelSpatialPannerNode",
        aliases: &[],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::MultichannelSpatialPannerNode::new(
                summoner_dsp::SpatialOutputFormat::DolbyAtmos7_1_4,
                sample_rate as f32,
            ))
        },
    },
    NodeRegistration {
        canonical: "SpatialRoomNode",
        aliases: &[],
        create: |_config, sample_rate| Box::new(summoner_dsp::SpatialRoomNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "DownmixMatrixNode",
        aliases: &[],
        create: |_config, _sample_rate| {
            Box::new(summoner_dsp::DownmixMatrixNode::new(
                summoner_dsp::SpatialOutputFormat::DolbyAtmos7_1_4,
                summoner_dsp::SpatialOutputFormat::Stereo,
                summoner_dsp::DownmixConfig::default(),
            ))
        },
    },
    NodeRegistration {
        canonical: "SpectralResynthesisEngine",
        aliases: &[],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::SpectralResynthesisEngine::new(sample_rate))
        },
    },
    NodeRegistration {
        canonical: "GenCodeNode",
        aliases: &[],
        create: |_config, sample_rate| Box::new(summoner_dsp::GenCodeNode::new(sample_rate as f32)),
    },
    NodeRegistration {
        canonical: "DcCoupledCvNode",
        aliases: &[],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::DcCoupledCvNode::new(
                summoner_dsp::ExpertSleepersModel::Es8,
                sample_rate as f32,
            ))
        },
    },
    NodeRegistration {
        canonical: "WsolaTimeStretcher",
        aliases: &["ElasticWarpEngine", "RealtimeWarpNode"],
        create: |_config, sample_rate| Box::new(summoner_dsp::RealtimeWarpNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "SliceSampler",
        aliases: &[
            "SliceSamplerNode",
            "LoopSlicer",
            "LoopSlicerNode",
            "SampleSlicerNode",
        ],
        create: |_config, sample_rate| Box::new(summoner_dsp::SliceSamplerNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "ChiptuneSynth",
        aliases: &["ChiptuneTracker", "ChiptuneTrackerNode"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::ChiptuneTrackerNode::new(sample_rate))
        },
    },
    NodeRegistration {
        canonical: "Vocoder",
        aliases: &["VocoderNode", "VocoderMatrix", "VocoderMatrixNode"],
        create: |_config, sample_rate| Box::new(summoner_dsp::VocoderNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "SpectralFreezeNode",
        aliases: &["SpectralFreeze"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::SpectralFreezeNode::new(sample_rate);
            if let Some(&v) = config.params.get("freeze") {
                node.freeze = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = config
                .params
                .get("shimmer_semitones")
                .or_else(|| config.params.get("shimmer"))
            {
                node.shimmer_semitones = v.clamp(-12.0, 12.0);
            }
            if let Some(&v) = config.params.get("blur") {
                node.blur = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = config.params.get("mix") {
                node.mix = v.clamp(0.0, 1.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "FormantMorphFilterNode",
        aliases: &["FormantMorphFilter", "FormantMorph"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::FormantMorphFilterNode::new(sample_rate);
            if let Some(&v) = config.params.get("vowel_morph") {
                node.vowel_morph = v.clamp(0.0, 4.0);
            }
            if let Some(&v) = config.params.get("formant_shift") {
                node.formant_shift = v.clamp(-12.0, 12.0);
            }
            if let Some(&v) = config.params.get("resonance") {
                node.resonance = v.clamp(2.0, 20.0);
            }
            if let Some(&v) = config.params.get("mix") {
                node.mix = v.clamp(0.0, 1.0);
            }
            node.update_coefficients();
            Box::new(node)
        },
    },
];

pub struct NodeFactory;

impl NodeFactory {
    /// Return every canonical node kind registered in `NODE_REGISTRY` and `EXTENDED_NODE_REGISTRY`.
    pub fn registered_kinds() -> Vec<&'static str> {
        let mut kinds = Vec::with_capacity(
            NODE_REGISTRY.len() + super::factory_extended::EXTENDED_NODE_REGISTRY.len(),
        );
        for reg in NODE_REGISTRY
            .iter()
            .chain(super::factory_extended::EXTENDED_NODE_REGISTRY.iter())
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
