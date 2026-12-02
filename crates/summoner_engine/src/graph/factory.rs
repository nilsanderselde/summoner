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
    BitcrusherNode, CompressorNode, DistortionNode, DistortionType, EffectChorus, EffectDelay,
    EffectFlanger, EffectPhaser, EffectReverb, FilterBiquad, FrequencyShifter, GranularSynthNode,
    LimiterNode, LufsMeterNode, MidSideNode, ParametricEqNode, PitchShifterNode, RingModulator,
    WavefolderNode,
};
use summoner_project::schema::{NodeConfig, ProjectConfig};

pub struct NodeFactory;

impl NodeFactory {
    /// Create a node at the default 44.1 kHz rate (prefer create_node_with_rate).
    pub fn create_node(config: &NodeConfig) -> Option<Box<dyn AudioNode>> {
        Self::create_node_with_rate(config, 44100)
    }

    /// Create a node whose internal state is sized for sample_rate.
    pub fn create_node_with_rate(
        config: &NodeConfig,
        sample_rate: u32,
    ) -> Option<Box<dyn AudioNode>> {
        let params = &config.params;
        match config.kind.as_str() {
            "OscSaw" => Some(Box::new(ProcessorNodeAdapter::new(OscSaw::new(
                *params.get("freq").unwrap_or(&440.0),
            )))),
            "OscPulse" => Some(Box::new(ProcessorNodeAdapter::new(OscPulse::new(
                *params.get("freq").unwrap_or(&440.0),
                *params.get("pw").unwrap_or(&0.5),
            )))),
            "OscSine" | "SineOscillatorNode" => {
                let freq = params
                    .get("freq")
                    .or_else(|| params.get("frequency"))
                    .copied()
                    .unwrap_or(440.0);
                Some(Box::new(ProcessorNodeAdapter::new(OscSine::new(freq))))
            }
            "OscTriangle" => Some(Box::new(ProcessorNodeAdapter::new(OscTriangle::new(
                *params.get("freq").unwrap_or(&440.0),
            )))),
            "OscWavetable" | "WavetableOscillator" => {
                let freq = params
                    .get("freq")
                    .or_else(|| params.get("frequency"))
                    .copied()
                    .unwrap_or(440.0);
                let morph = *params.get("morph").unwrap_or(&0.0);
                let osc = OscWavetable::new(freq, OscWavetable::default_saw())
                    .with_table2(OscWavetable::default_square(), morph);
                Some(Box::new(ProcessorNodeAdapter::new(osc)))
            }
            "OscLFO" | "LFO" => {
                let freq = params
                    .get("freq")
                    .or_else(|| params.get("frequency"))
                    .copied()
                    .unwrap_or(2.0);
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::modulators::LFO::new(
                        freq,
                        summoner_dsp::modulators::LfoShape::Sine,
                    ),
                )))
            }
            "MathAdd" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::math::MathAdd,
            ))),
            "MathMult" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::math::MathMult,
            ))),
            "PassthroughNode" | "Oscilloscope" => {
                Some(Box::new(summoner_core::node::PassthroughNode))
            }
            "AetherSynth" => {
                let freq = params
                    .get("freq")
                    .or_else(|| params.get("frequency"))
                    .copied()
                    .unwrap_or(440.0);
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::AetherSynth::new(freq),
                )))
            }
            "PluckSynth" => {
                let freq = params
                    .get("freq")
                    .or_else(|| params.get("frequency"))
                    .copied()
                    .unwrap_or(440.0);
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::PluckSynth::new(freq),
                )))
            }
            "FmOperatorPair" => {
                let freq = params
                    .get("freq")
                    .or_else(|| params.get("frequency"))
                    .copied()
                    .unwrap_or(440.0);
                let ratio = *params.get("ratio").unwrap_or(&2.0);
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::FmOperatorPair::new(freq, ratio),
                )))
            }
            "GlitchAetherMachine" => {
                let freq = params
                    .get("freq")
                    .or_else(|| params.get("frequency"))
                    .copied()
                    .unwrap_or(440.0);
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::GlitchAetherMachine::new(freq),
                )))
            }
            "CyberpunkSubSynth" => {
                let freq = params
                    .get("freq")
                    .or_else(|| params.get("frequency"))
                    .copied()
                    .unwrap_or(110.0);
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::CyberpunkSubSynth::new(freq),
                )))
            }
            "AtmosphericPadSynth" => {
                let freq = params
                    .get("freq")
                    .or_else(|| params.get("frequency"))
                    .copied()
                    .unwrap_or(220.0);
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::AtmosphericPadSynth::new(freq),
                )))
            }
            "GlitchPercussionSynth" => {
                let freq = params
                    .get("freq")
                    .or_else(|| params.get("frequency"))
                    .copied()
                    .unwrap_or(110.0);
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::GlitchPercussionSynth::new(freq),
                )))
            }
            "DrumMachineDevice" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::DrumMachineDevice::new("Default Kit"),
            ))),
            "PluckedStringNode" => {
                let freq = params
                    .get("freq")
                    .or_else(|| params.get("frequency"))
                    .copied()
                    .unwrap_or(440.0);
                Some(Box::new(summoner_dsp::PluckedStringNode::new(
                    freq,
                    sample_rate,
                )))
            }
            "NoiseGen" => Some(Box::new(ProcessorNodeAdapter::new(NoiseGen::new(
                summoner_dsp::oscillators::NoiseType::White,
            )))),
            "FilterLadder" => Some(Box::new(ProcessorNodeAdapter::new(FilterLadder::new(
                *params.get("cutoff").unwrap_or(&1000.0),
                *params.get("res").unwrap_or(&0.0),
            )))),
            "FilterSVF" | "StateVariableFilterNode" => {
                Some(Box::new(ProcessorNodeAdapter::new(FilterSVF::new(
                    *params.get("cutoff").unwrap_or(&1000.0),
                    *params.get("res").unwrap_or(&0.0),
                ))))
            }
            "FilterComb" => Some(Box::new(ProcessorNodeAdapter::new(FilterComb::new(
                *params.get("freq").unwrap_or(&440.0),
                *params.get("feedback").unwrap_or(&0.5),
            )))),
            "SamplerNode" => Some(Box::new(ProcessorNodeAdapter::new(SamplerNode::new()))),
            "GainNode" => Some(Box::new(GainNode::new(*params.get("gain").unwrap_or(&1.0)))),
            "EnvADSR" => Some(Box::new(ProcessorNodeAdapter::new(EnvADSR::new(
                *params.get("a").unwrap_or(&0.01),
                *params.get("d").unwrap_or(&0.1),
                *params.get("s").unwrap_or(&0.5),
                *params.get("r").unwrap_or(&0.1),
            )))),
            "VCA" => Some(Box::new(ProcessorNodeAdapter::new(VCA::new(
                *params.get("gain").unwrap_or(&1.0),
            )))),
            "BiquadFilter" | "FilterBiquad" => {
                Some(Box::new(ProcessorNodeAdapter::new(FilterBiquad::new(
                    summoner_dsp::biquad::FilterType::Lowpass,
                    *params.get("cutoff").unwrap_or(&1000.0),
                ))))
            }
            "CompressorNode" => Some(Box::new(ProcessorNodeAdapter::new(CompressorNode::new()))),
            "LimiterNode" => Some(Box::new(ProcessorNodeAdapter::new(LimiterNode::new(64)))),
            "EffectChorus" | "BbdChorusNode" => {
                Some(Box::new(ProcessorNodeAdapter::new(EffectChorus::new())))
            }
            "EffectFlanger" | "ThroughZeroFlangerNode" => {
                Some(Box::new(ProcessorNodeAdapter::new(EffectFlanger::new())))
            }
            "EffectPhaser" => Some(Box::new(ProcessorNodeAdapter::new(EffectPhaser::new()))),
            "RingModulator" => Some(Box::new(ProcessorNodeAdapter::new(RingModulator::new()))),
            "FrequencyShifter" => {
                Some(Box::new(ProcessorNodeAdapter::new(FrequencyShifter::new())))
            }
            "LufsMeterNode" => Some(Box::new(ProcessorNodeAdapter::new(LufsMeterNode::new()))),
            "GranularSynthNode" => Some(Box::new(ProcessorNodeAdapter::new(
                GranularSynthNode::new(sample_rate),
            ))),
            "EffectDelay" | "DelayNode" => {
                Some(Box::new(ProcessorNodeAdapter::new(EffectDelay::new(
                    *params.get("delay_time").unwrap_or(&0.3),
                    *params.get("feedback").unwrap_or(&0.4),
                    *params.get("mix").unwrap_or(&0.3),
                ))))
            }
            "EffectReverb" | "ReverbNode" => {
                Some(Box::new(ProcessorNodeAdapter::new(EffectReverb::new(
                    *params.get("room_size").unwrap_or(&0.7),
                    *params.get("mix").unwrap_or(&0.3),
                ))))
            }
            "WavefolderNode" => Some(Box::new(ProcessorNodeAdapter::new(WavefolderNode::new(
                *params.get("threshold").unwrap_or(&0.5),
                *params.get("folds").unwrap_or(&4.0) as u8,
                *params.get("drive").unwrap_or(&2.0),
            )))),
            "PitchShifterNode" => Some(Box::new(ProcessorNodeAdapter::new(PitchShifterNode::new(
                *params.get("semitones").unwrap_or(&0.0),
            )))),
            "BitcrusherNode" => Some(Box::new(ProcessorNodeAdapter::new(BitcrusherNode::new(
                *params.get("bit_depth").unwrap_or(&8.0) as u8,
                *params.get("sample_reduction").unwrap_or(&4.0) as u32,
            )))),
            "MidSideNode" => Some(Box::new(ProcessorNodeAdapter::new(MidSideNode::new(
                *params.get("width").unwrap_or(&1.0),
            )))),
            "ParametricEqNode" => {
                Some(Box::new(ProcessorNodeAdapter::new(ParametricEqNode::new())))
            }
            "MultiChannelSpectralEqualizerNode" | "SpectralEqualizer" => {
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::MultiChannelSpectralEqualizerNode::new(sample_rate, 2, 8),
                )))
            }
            "SimdPolyWavetableOscillator" | "SimdWavetableOscillator" => {
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::oscillators::SimdPolyWavetableOscillator::new(sample_rate),
                )))
            }
            "MultibandCompressorNode" | "MultibandCompressor" => Some(Box::new(
                ProcessorNodeAdapter::new(summoner_dsp::MultibandCompressorNode::new()),
            )),
            "TapeSaturationNode" | "TapeSaturation" => {
                let mut node = summoner_dsp::TapeSaturationNode::new(
                    *params.get("drive").unwrap_or(&2.0),
                    *params.get("saturation").unwrap_or(&0.5),
                );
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
                Some(Box::new(ProcessorNodeAdapter::new(node)))
            }
            "TubeSaturationNode" | "TubeSaturation" => {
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
                Some(Box::new(ProcessorNodeAdapter::new(node)))
            }
            "ConsoleEmulationNode" | "ConsoleEmulation" => {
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
                Some(Box::new(ProcessorNodeAdapter::new(node)))
            }
            "DistortionNode" => Some(Box::new(ProcessorNodeAdapter::new(DistortionNode::new(
                DistortionType::SoftClipping,
                *params.get("drive").unwrap_or(&2.0),
            )))),
            "NoiseGateNode" | "NoiseGate" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::NoiseGateNode::with_params(
                    *params.get("threshold").unwrap_or(&-40.0),
                    *params.get("ratio").unwrap_or(&4.0),
                    *params.get("attack").unwrap_or(&5.0),
                    *params.get("release").unwrap_or(&100.0),
                ),
            ))),
            "DeesserNode" | "Deesser" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::DeesserNode::new(),
            ))),
            "HarmonicExciterNode" | "HarmonicExciter" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::HarmonicExciterNode::new(),
            ))),
            "NamAmpNode" | "NamAmp" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::NamAmpNode::new(
                    *params.get("drive").unwrap_or(&1.5),
                    *params.get("output_gain").unwrap_or(&1.0),
                    *params.get("gate_threshold").unwrap_or(&-60.0),
                ),
            ))),
            "RnnoiseNode" | "Rnnoise" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::RnnoiseNode::new(*params.get("suppression").unwrap_or(&-12.0)),
            ))),
            "AiAutoGainNode" | "AiAutoGain" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::AiAutoGainNode::new(*params.get("target_lufs").unwrap_or(&-18.0)),
            ))),
            "DdspTimbreTransferNode" | "DdspTimbreTransfer" => Some(Box::new(
                ProcessorNodeAdapter::new(summoner_dsp::DdspTimbreTransferNode::new(
                    *params.get("harmonics").unwrap_or(&32.0) as usize,
                    *params.get("noise").unwrap_or(&0.05),
                )),
            )),
            "VocalHarmonyGeneratorNode" | "VocalHarmonizer" => Some(Box::new(
                ProcessorNodeAdapter::new(summoner_dsp::VocalHarmonyGeneratorNode::default()),
            )),
            "NeuralDereverbNode" | "NeuralDereverb" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::NeuralDereverbNode::new(),
            ))),
            "NeuralSuperResolutionNode" | "NeuralSuperResolution" => Some(Box::new(
                ProcessorNodeAdapter::new(summoner_dsp::NeuralSuperResolutionNode::new()),
            )),
            "SamplerDevice" => {
                let mut bank = summoner_dsp::sampler::MultiSampleBank::new();
                let base_dir = if std::path::Path::new("samples").exists() {
                    std::path::Path::new("samples")
                } else {
                    std::path::Path::new(".")
                };
                summoner_dsp::sampler::load_bank_buffers(&mut bank, base_dir);
                bank.ensure_default_fallback(sample_rate);
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::SamplerDevice::new(bank),
                )))
            }
            "MultiSamplerNode" => {
                let mut bank = summoner_dsp::sampler::MultiSampleBank::new();
                let base_dir = if std::path::Path::new("samples").exists() {
                    std::path::Path::new("samples")
                } else {
                    std::path::Path::new(".")
                };
                summoner_dsp::sampler::load_bank_buffers(&mut bank, base_dir);
                bank.ensure_default_fallback(sample_rate);
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::sampler::MultiSamplerNode::new(bank),
                )))
            }
            "Sf2SoundFont" | "SoundFontNode" | "SfzSampler" => {
                let mut bank = if let Some(ref ps) = config.plugin_state {
                    let path = std::path::Path::new(&ps.plugin_path);
                    if !ps.plugin_path.is_empty() && path.exists() {
                        if let Ok(bytes) = std::fs::read(path) {
                            if let Ok(sf2) = summoner_dsp::Sf2SoundFont::parse(&bytes) {
                                summoner_dsp::sampler::MultiSampleBank::from_sf2(&sf2, sample_rate)
                            } else {
                                summoner_dsp::sampler::MultiSampleBank::new_default_gm_bank(
                                    sample_rate,
                                )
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
                Some(Box::new(ProcessorNodeAdapter::new(
                    summoner_dsp::sampler::MultiSamplerNode::new(bank),
                )))
            }
            "PluginNode" | "VstPluginNode" | "ClapPluginNode" => {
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
                Some(Box::new(node))
            }

            "TonewheelOrganNode" | "TonewheelOrgan" | "TonewheelOrganModel" => {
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
                Some(Box::new(ProcessorNodeAdapter::new(organ)))
            }
            "RotarySpeakerNode" | "RotarySpeaker" | "RotarySpeakerModel" => {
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
                Some(Box::new(ProcessorNodeAdapter::new(speaker)))
            }
            "ElectricPianoNode" | "ElectricPiano" | "ElectricPianoModel" => {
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
                Some(Box::new(ProcessorNodeAdapter::new(ep)))
            }
            "SitarNode" | "Sitar" | "SitarModel" => {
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
                Some(Box::new(ProcessorNodeAdapter::new(sitar)))
            }
            "ConcertGrandPiano" | "ConcertGrandPianoNode" | "GrandPiano" | "GrandPianoModel" => {
                Some(Box::new(summoner_dsp::ConcertGrandPianoNode::new(
                    sample_rate,
                )))
            }
            "PipeOrgan" | "PipeOrganNode" | "PipeOrganModel" => {
                Some(Box::new(summoner_dsp::PipeOrganNode::new(sample_rate)))
            }
            "Clavinet" | "ClavinetNode" | "ClavinetModel" => {
                Some(Box::new(summoner_dsp::Clavinet::new(sample_rate)))
            }
            "BowedString" | "BowedStringNode" | "BowedStringModel" => {
                Some(Box::new(summoner_dsp::BowedStringNode::new(sample_rate)))
            }
            "Shakuhachi" | "ShakuhachiNode" | "ShakuhachiModel" => {
                Some(Box::new(summoner_dsp::Shakuhachi::new(sample_rate)))
            }
            "Koto" | "KotoNode" => Some(Box::new(summoner_dsp::Koto::new(sample_rate))),
            "HurdyGurdy" | "HurdyGurdyNode" => {
                Some(Box::new(summoner_dsp::HurdyGurdy::new(sample_rate)))
            }
            "GlassArmonica" | "GlassArmonicaNode" => {
                Some(Box::new(summoner_dsp::GlassArmonica::new(sample_rate)))
            }
            "FreeReed" | "FreeReedNode" => {
                Some(Box::new(summoner_dsp::FreeReedNode::new(sample_rate)))
            }
            "VocalTract" | "VocalTractNode" => {
                Some(Box::new(summoner_dsp::VocalTractNode::new(sample_rate)))
            }
            "WaveguideBrass" | "WaveguideBrassNode" | "WaveguideBrassModel" => {
                Some(Box::new(summoner_dsp::WaveguideBrassNode::new(sample_rate)))
            }
            "WaveguideMesh" | "WaveguideMeshNode" => {
                Some(Box::new(summoner_dsp::WaveguideMeshNode::new(sample_rate)))
            }
            "WoodwindJet" | "WoodwindJetNode" | "WoodwindJetModel" | "TurkishNeyModel" => {
                Some(Box::new(summoner_dsp::WoodwindJetNode::new(sample_rate)))
            }
            "GlottalPulse" | "GlottalPulseNode" => {
                Some(Box::new(summoner_dsp::GlottalPulseNode::new(sample_rate)))
            }
            "PercussionMembrane" | "PercussionMembraneNode" => Some(Box::new(
                summoner_dsp::percussion_membrane::PercussionMembraneNode::new(sample_rate),
            )),
            "PlateTank" | "PlateTankNode" => {
                Some(Box::new(summoner_dsp::PlateTankNode::new(sample_rate)))
            }
            "SpringLattice" | "SpringLatticeNode" => {
                Some(Box::new(summoner_dsp::SpringLatticeNode::new(sample_rate)))
            }
            "CommutedPluckedString" | "CommutedPluckedStringNode" => Some(Box::new(
                summoner_dsp::CommutedPluckedStringNode::new(sample_rate),
            )),
            "StruckIdiophoneResonator"
            | "StruckIdiophoneResonatorNode"
            | "SteelpanModel"
            | "GamelanGender" => Some(Box::new(
                summoner_dsp::idiophone_resonator::StruckIdiophoneResonatorNode::new(sample_rate),
            )),
            "ModalSynthesis" | "ModalSynthesisNode" => {
                Some(Box::new(summoner_dsp::ModalSynthesisNode::new(sample_rate)))
            }
            "DailySubtractiveSynth" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::DailySubtractiveSynth::new(),
            ))),
            "DailyWavetableSynth" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::DailyWavetableSynth::new(sample_rate),
            ))),
            "DailyFmSynth" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::DailyFmSynth::new(),
            ))),
            "DailySampler" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::DailySampler::new(summoner_dsp::sampler::MultiSampleBank::new()),
            ))),
            "StreamingSamplerNode" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::StreamingSamplerNode::new(std::sync::Arc::new(
                    summoner_dsp::StreamingSampleBank::new(),
                )),
            ))),
            "GranularCloudNode" => {
                Some(Box::new(summoner_dsp::GranularCloudNode::new(sample_rate)))
            }
            "AutoWah" | "AutoWahNode" => Some(Box::new(summoner_dsp::AutoWah::new())),
            "AutoTune" | "AutoTuneNode" => {
                Some(Box::new(summoner_dsp::autotune::AutoTuneNode::default()))
            }
            "TruePeakLimiter" => Some(Box::new(summoner_dsp::TruePeakLimiter::default())),
            "ConvolutionReverb" | "ConvolutionReverbNode" => Some(Box::new(
                ProcessorNodeAdapter::new(summoner_dsp::ConvolutionReverbNode::new(
                    vec![1.0, 0.5, 0.25, 0.125],
                    *params.get("mix").unwrap_or(&0.3),
                )),
            )),
            "MultibandDynamicsProcessor" => Some(Box::new(
                summoner_dsp::MultibandDynamicsProcessor::new(sample_rate as f32),
            )),
            "GlitchGate" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::GlitchGate::new(
                    *params.get("rate_hz").unwrap_or(&4.0),
                    *params.get("pw").unwrap_or(&0.5),
                ),
            ))),
            "GlitchStutter" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::GlitchStutter::new(512),
            ))),
            "GlitchShuffle" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::GlitchShuffle::new(*params.get("shuffle").unwrap_or(&0.3)),
            ))),
            "TapeStop" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::TapeStop::new(0.5, 0.5),
            ))),
            "AudioReverse" => Some(Box::new(ProcessorNodeAdapter::new(
                summoner_dsp::AudioReverse::new(512),
            ))),
            "BinauralSpatialPannerNode" => Some(Box::new(
                summoner_dsp::BinauralSpatialPannerNode::new(sample_rate),
            )),
            "AmbisonicsBinauralConvolver3D" => Some(Box::new(
                summoner_dsp::AmbisonicsBinauralConvolver3D::new(sample_rate, 64),
            )),
            "ContinuousSpatialPannerDoppler3D" => Some(Box::new(
                summoner_dsp::ContinuousSpatialPannerDoppler3D::new(sample_rate),
            )),
            "MultichannelSpatialPannerNode" => {
                Some(Box::new(summoner_dsp::MultichannelSpatialPannerNode::new(
                    summoner_dsp::SpatialOutputFormat::DolbyAtmos7_1_4,
                    sample_rate as f32,
                )))
            }
            "SpatialRoomNode" => Some(Box::new(summoner_dsp::SpatialRoomNode::new(sample_rate))),
            "DownmixMatrixNode" => Some(Box::new(summoner_dsp::DownmixMatrixNode::new(
                summoner_dsp::SpatialOutputFormat::DolbyAtmos7_1_4,
                summoner_dsp::SpatialOutputFormat::Stereo,
                summoner_dsp::DownmixConfig::default(),
            ))),
            "SpectralResynthesisEngine" => Some(Box::new(
                summoner_dsp::SpectralResynthesisEngine::new(sample_rate),
            )),
            "GenCodeNode" => Some(Box::new(summoner_dsp::GenCodeNode::new(sample_rate as f32))),
            "DcCoupledCvNode" => Some(Box::new(summoner_dsp::DcCoupledCvNode::new(
                summoner_dsp::ExpertSleepersModel::Es8,
                sample_rate as f32,
            ))),
            "WsolaTimeStretcher" | "ElasticWarpEngine" | "RealtimeWarpNode" => {
                Some(Box::new(summoner_dsp::RealtimeWarpNode::new(sample_rate)))
            }
            "SliceSampler" | "SliceSamplerNode" | "LoopSlicer" | "LoopSlicerNode"
            | "SampleSlicerNode" => {
                Some(Box::new(summoner_dsp::SliceSamplerNode::new(sample_rate)))
            }
            "ChiptuneSynth" | "ChiptuneTracker" | "ChiptuneTrackerNode" => Some(Box::new(
                summoner_dsp::ChiptuneTrackerNode::new(sample_rate),
            )),
            "Vocoder" | "VocoderNode" | "VocoderMatrix" | "VocoderMatrixNode" => {
                Some(Box::new(summoner_dsp::VocoderNode::new(sample_rate)))
            }
            _ => None,
        }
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
