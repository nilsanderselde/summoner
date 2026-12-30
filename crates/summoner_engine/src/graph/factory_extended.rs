// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Extended `NodeFactory` registrations for all additional `summoner_dsp` `AudioNode`s:
//! `ai_mixing`, `spectrogram_art`, `neuro_synthesis`, `quantum_audio`,
//! `zero_gravity_fluid`, `control_io`, and `ecosystem_hardware`.

use super::factory::NodeRegistration;

use summoner_dsp::traits::ProcessorNodeAdapter;

pub static EXTENDED_NODE_REGISTRY: &[NodeRegistration] = &[
    NodeRegistration {
        canonical: "RnnoiseNode",
        aliases: &["Rnnoise"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(summoner_dsp::RnnoiseNode::new(
                *params.get("suppression").unwrap_or(&-12.0),
            ))
        },
    },
    NodeRegistration {
        canonical: "AiAutoGainNode",
        aliases: &["AiAutoGain"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(summoner_dsp::AiAutoGainNode::new(
                *params.get("target_lufs").unwrap_or(&-18.0),
            ))
        },
    },
    NodeRegistration {
        canonical: "DdspTimbreTransferNode",
        aliases: &["DdspTimbreTransfer"],
        create: |config, _sample_rate| {
            let params = &config.params;
            Box::new(summoner_dsp::DdspTimbreTransferNode::new(
                *params.get("harmonics").unwrap_or(&32.0) as usize,
                *params.get("noise").unwrap_or(&0.05),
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
        create: |_config, _sample_rate| Box::new(summoner_dsp::NeuralDereverbNode::new()),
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
            const DRAWBAR_KEYS: [&str; 9] = [
                "drawbar_1",
                "drawbar_2",
                "drawbar_3",
                "drawbar_4",
                "drawbar_5",
                "drawbar_6",
                "drawbar_7",
                "drawbar_8",
                "drawbar_9",
            ];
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
            if let Some(&perc) = params.get("percussion_enabled") {
                if perc.is_finite() {
                    organ.percussion_enabled = perc >= 0.5;
                }
            }
            if let Some(&vib) = params.get("vibrato_mode") {
                if vib.is_finite() {
                    use summoner_dsp::tonewheel_organ::VibratoChorusMode;
                    organ.vibrato_mode = match vib.round().clamp(0.0, 6.0) as u8 {
                        0 => VibratoChorusMode::Off,
                        1 => VibratoChorusMode::V1,
                        2 => VibratoChorusMode::C1,
                        3 => VibratoChorusMode::V2,
                        4 => VibratoChorusMode::C2,
                        5 => VibratoChorusMode::V3,
                        _ => VibratoChorusMode::C3,
                    };
                }
            }
            for (idx, key) in DRAWBAR_KEYS.iter().enumerate() {
                if let Some(&level) = params.get(*key) {
                    if level.is_finite() {
                        organ.set_drawbar(idx, level);
                    }
                }
            }
            Box::new(summoner_dsp::StudioStageNode::new(
                ProcessorNodeAdapter::new(organ),
                1.0,
                None,
                Some(summoner_dsp::StereoRoomDecorrelator::new(
                    131, 223, 0.14, 0.06,
                )),
            ))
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
            Box::new(summoner_dsp::RotarySpeakerNode { speaker })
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
        create: |config, sample_rate| {
            let params = &config.params;
            let mut node = summoner_dsp::ConcertGrandPianoNode::new(sample_rate);
            if let Some(&v) = params.get("sustain_pedal") {
                if v.is_finite() {
                    node.piano.set_sustain_pedal(v);
                }
            }
            if let Some(&v) = params.get("una_corda_pedal") {
                if v.is_finite() {
                    node.piano.set_una_corda_pedal(v);
                }
            }
            if let Some(&v) = params.get("sostenuto_pedal") {
                if v.is_finite() {
                    node.piano.set_sostenuto_pedal(v > 0.5);
                }
            }
            Box::new(node)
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
        create: |_config, sample_rate| {
            let mut clav = summoner_dsp::Clavinet::new(sample_rate);
            clav.master_level *= 0.42;
            Box::new(clav)
        },
    },
    NodeRegistration {
        canonical: "BowedString",
        aliases: &["BowedStringNode", "BowedStringModel"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut node = summoner_dsp::BowedStringNode::new(sample_rate);
            if let Some(&v) = params.get("bow_force") {
                if v.is_finite() {
                    node.bowed_string.set_bow_force(v);
                }
            }
            if let Some(&v) = params.get("bow_position") {
                if v.is_finite() {
                    node.bowed_string.set_bow_position(v);
                }
            }
            if let Some(&v) = params.get("vibrato_depth") {
                if v.is_finite() {
                    node.bowed_string.vibrato_depth = v.clamp(0.0, 2.0);
                }
            }
            if let Some(&v) = params.get("string_damping") {
                if v.is_finite() {
                    node.bowed_string.set_string_damping(v);
                }
            }
            if let Some(&v) = params.get("body_mix") {
                if v.is_finite() {
                    node.bowed_string.set_body_mix(v);
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Violin",
        aliases: &["SoloViolin"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut node = summoner_dsp::BowedStringNode::new_with_instrument(
                sample_rate,
                summoner_dsp::bowed_string::BowedInstrument::Violin,
            );
            if let Some(&v) = params.get("bow_force") {
                if v.is_finite() {
                    node.bowed_string.set_bow_force(v);
                }
            }
            if let Some(&v) = params.get("bow_position") {
                if v.is_finite() {
                    node.bowed_string.set_bow_position(v);
                }
            }
            if let Some(&v) = params.get("vibrato_depth") {
                if v.is_finite() {
                    node.bowed_string.vibrato_depth = v.clamp(0.0, 2.0);
                }
            }
            if let Some(&v) = params.get("string_damping") {
                if v.is_finite() {
                    node.bowed_string.set_string_damping(v);
                }
            }
            if let Some(&v) = params.get("body_mix") {
                if v.is_finite() {
                    node.bowed_string.set_body_mix(v);
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Viola",
        aliases: &["SoloViola"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut node = summoner_dsp::BowedStringNode::new_with_instrument(
                sample_rate,
                summoner_dsp::bowed_string::BowedInstrument::Viola,
            );
            if let Some(&v) = params.get("bow_force") {
                if v.is_finite() {
                    node.bowed_string.set_bow_force(v);
                }
            }
            if let Some(&v) = params.get("bow_position") {
                if v.is_finite() {
                    node.bowed_string.set_bow_position(v);
                }
            }
            if let Some(&v) = params.get("vibrato_depth") {
                if v.is_finite() {
                    node.bowed_string.vibrato_depth = v.clamp(0.0, 2.0);
                }
            }
            if let Some(&v) = params.get("string_damping") {
                if v.is_finite() {
                    node.bowed_string.set_string_damping(v);
                }
            }
            if let Some(&v) = params.get("body_mix") {
                if v.is_finite() {
                    node.bowed_string.set_body_mix(v);
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Cello",
        aliases: &["SoloCello", "Violoncello"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut node = summoner_dsp::BowedStringNode::new_with_instrument(
                sample_rate,
                summoner_dsp::bowed_string::BowedInstrument::Cello,
            );
            if let Some(&v) = params.get("bow_force") {
                if v.is_finite() {
                    node.bowed_string.set_bow_force(v);
                }
            }
            if let Some(&v) = params.get("bow_position") {
                if v.is_finite() {
                    node.bowed_string.set_bow_position(v);
                }
            }
            if let Some(&v) = params.get("vibrato_depth") {
                if v.is_finite() {
                    node.bowed_string.vibrato_depth = v.clamp(0.0, 2.0);
                }
            }
            if let Some(&v) = params.get("string_damping") {
                if v.is_finite() {
                    node.bowed_string.set_string_damping(v);
                }
            }
            if let Some(&v) = params.get("body_mix") {
                if v.is_finite() {
                    node.bowed_string.set_body_mix(v);
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "DoubleBass",
        aliases: &["Contrabass", "UprightBass"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut node = summoner_dsp::BowedStringNode::new_with_instrument(
                sample_rate,
                summoner_dsp::bowed_string::BowedInstrument::DoubleBass,
            );
            if let Some(&v) = params.get("bow_force") {
                if v.is_finite() {
                    node.bowed_string.set_bow_force(v);
                }
            }
            if let Some(&v) = params.get("bow_position") {
                if v.is_finite() {
                    node.bowed_string.set_bow_position(v);
                }
            }
            if let Some(&v) = params.get("vibrato_depth") {
                if v.is_finite() {
                    node.bowed_string.vibrato_depth = v.clamp(0.0, 2.0);
                }
            }
            if let Some(&v) = params.get("string_damping") {
                if v.is_finite() {
                    node.bowed_string.set_string_damping(v);
                }
            }
            if let Some(&v) = params.get("body_mix") {
                if v.is_finite() {
                    node.bowed_string.set_body_mix(v);
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Shakuhachi",
        aliases: &["ShakuhachiNode", "ShakuhachiModel"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut shaku = summoner_dsp::Shakuhachi::new(sample_rate);
            shaku.master_gain = 0.42;
            if let Some(&v) = params
                .get("blowing_pressure")
                .or_else(|| params.get("pressure"))
            {
                if v.is_finite() {
                    shaku.set_blowing_pressure(v);
                }
            }
            if let Some(&v) = params.get("meri_kari") {
                if v.is_finite() {
                    shaku.set_meri_kari(v);
                }
            }
            if let Some(&v) = params.get("embouchure_angle") {
                if v.is_finite() {
                    shaku.set_embouchure_angle(v);
                }
            }
            if let Some(&v) = params.get("murai_iki") {
                if v.is_finite() {
                    shaku.set_murai_iki(v);
                }
            }
            if let Some(&v) = params.get("gain").or_else(|| params.get("master_gain")) {
                if v.is_finite() {
                    shaku.master_gain = v.clamp(0.0, 2.0);
                }
            }
            Box::new(summoner_dsp::StudioStageNode::new(
                shaku,
                1.0,
                Some((24.0, sample_rate)),
                Some(summoner_dsp::StereoRoomDecorrelator::new(
                    157, 251, 0.15, 0.07,
                )),
            ))
        },
    },
    NodeRegistration {
        canonical: "Koto",
        aliases: &["KotoNode"],
        create: |config, sample_rate| {
            let params = &config.params;
            let mut koto = summoner_dsp::Koto::new(sample_rate);
            koto.master_gain *= 0.25;
            if let Some(&v) = params.get("oshi_ite") {
                if v.is_finite() {
                    for i in 0..koto.strings.len() {
                        koto.set_oshi_ite(i, v);
                    }
                }
            }
            if let Some(&v) = params.get("hiki_iro") {
                if v.is_finite() {
                    for i in 0..koto.strings.len() {
                        koto.set_hiki_iro(i, v);
                    }
                }
            }
            if let Some(&v) = params.get("bridge_offset") {
                if v.is_finite() {
                    for i in 0..koto.strings.len() {
                        koto.set_bridge_offset(i, v);
                    }
                }
            }
            Box::new(koto)
        },
    },
    NodeRegistration {
        canonical: "HurdyGurdy",
        aliases: &["HurdyGurdyNode"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::StudioStageNode::new(
                summoner_dsp::HurdyGurdy::new_instrument(sample_rate),
                0.65,
                Some((20.0, sample_rate)),
                Some(summoner_dsp::StereoRoomDecorrelator::new(
                    191, 293, 0.16, 0.07,
                )),
            ))
        },
    },
    NodeRegistration {
        canonical: "GlassArmonica",
        aliases: &["GlassArmonicaNode"],
        create: |_config, sample_rate| {
            let mut arm = summoner_dsp::GlassArmonica::new(sample_rate);
            arm.master_gain *= 0.36;
            Box::new(summoner_dsp::StudioStageNode::new(
                arm,
                1.0,
                Some((20.0, sample_rate)),
                None,
            ))
        },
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
        create: |config, sample_rate| {
            let mut node = summoner_dsp::WaveguideBrassNode::new(sample_rate);
            if let Some(&v) = config.params.get("blowing_pressure") {
                if v.is_finite() {
                    node.brass.set_blowing_pressure(v);
                }
            }
            if let Some(&v) = config.params.get("lip_tension") {
                if v.is_finite() {
                    node.brass.set_lip_tension(v);
                }
            }
            if let Some(&v) = config.params.get("slide") {
                if v.is_finite() {
                    node.brass.set_slide(v);
                }
            }
            if let Some(&v) = config.params.get("brassiness") {
                if v.is_finite() {
                    node.brass.set_brassiness(v);
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "WaveguideMesh",
        aliases: &["WaveguideMeshNode"],
        create: |_config, sample_rate| Box::new(summoner_dsp::WaveguideMeshNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "WoodwindJet",
        aliases: &["WoodwindJetNode", "WoodwindJetModel", "TurkishNeyModel"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::WoodwindJetNode::new_midi(sample_rate);
            if let Some(&v) = config
                .params
                .get("blowing_pressure")
                .or_else(|| config.params.get("pressure"))
            {
                if v.is_finite() {
                    node.woodwind.set_blowing_pressure(v.clamp(0.0, 4.0));
                }
            }
            if let Some(&v) = config.params.get("breath_noise") {
                if v.is_finite() {
                    node.woodwind.set_breath_noise(v.clamp(0.0, 1.0));
                }
            }
            if let Some(&v) = config.params.get("vibrato_depth") {
                if v.is_finite() {
                    node.woodwind.vibrato_depth = v.clamp(0.0, 1.0);
                }
            }
            if let Some(&v) = config.params.get("flutter_rate_hz") {
                if v.is_finite() {
                    node.woodwind.flutter_rate_hz = v.clamp(0.0, 40.0);
                }
            }
            Box::new(node)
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
            let mut mem =
                summoner_dsp::percussion_membrane::PercussionMembraneNode::new(sample_rate);
            mem.output_gain = 1.6;
            Box::new(mem)
        },
    },
    NodeRegistration {
        canonical: "PlateTank",
        aliases: &["PlateTankNode"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::PlateTankNode::new(sample_rate);
            let mut dirty = false;
            if let Some(&v) = config.params.get("decay_t60_sec") {
                node.plate.decay_t60_sec = v.clamp(0.1, 20.0);
                dirty = true;
            }
            if let Some(&v) = config.params.get("high_damping") {
                node.plate.high_damping = v.clamp(0.0, 1.0);
                dirty = true;
            }
            if let Some(&v) = config.params.get("dispersion_factor") {
                node.plate.dispersion_factor = v.clamp(0.0, 1.0);
                dirty = true;
            }
            if dirty {
                node.plate.update_parameters();
            }
            if let Some(&v) = config.params.get("wet_mix") {
                node.plate.wet_mix = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = config.params.get("stereo_width") {
                node.plate.stereo_width = v.clamp(0.0, 1.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "SpringLattice",
        aliases: &["SpringLatticeNode"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::SpringLatticeNode::new(sample_rate);
            let mut dirty = false;
            if let Some(&v) = config
                .params
                .get("freq")
                .or_else(|| config.params.get("frequency"))
            {
                if v.is_finite() {
                    node.lattice.fundamental_hz = v.clamp(20.0, 4000.0);
                    dirty = true;
                }
            }
            if let Some(&v) = config.params.get("ground_damping") {
                node.lattice.ground_damping = v.clamp(0.001, 0.5);
                dirty = true;
            }
            if let Some(&v) = config.params.get("duffing_nonlinearity") {
                node.lattice.duffing_nonlinearity = v.clamp(0.0, 5.0);
            }
            if let Some(&v) = config.params.get("boundary_tension") {
                node.lattice.boundary_tension = v.clamp(0.0, 2.0);
                dirty = true;
            }
            if dirty {
                node.lattice.update_physics();
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "CommutedPluckedString",
        aliases: &["CommutedPluckedStringNode"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::CommutedPluckedStringNode::new(sample_rate);
            if let Some(&v) = config.params.get("pluck_position") {
                if v.is_finite() {
                    node.plucked_string.set_pluck_position(v.clamp(0.05, 0.5));
                }
            }
            if let Some(&v) = config.params.get("palm_mute") {
                if v.is_finite() {
                    node.plucked_string.set_palm_mute(v.clamp(0.0, 1.0));
                }
            }
            if let Some(&v) = config.params.get("string_stiffness") {
                if v.is_finite() {
                    node.plucked_string.set_string_stiffness(v.clamp(0.0, 1.0));
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "AcousticGuitar",
        aliases: &["AcousticSteelGuitar", "SteelStringGuitar"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::CommutedPluckedStringNode::new_with_profile(
                sample_rate,
                summoner_dsp::PluckedInstrumentProfile::AcousticSteel,
            );
            if let Some(&v) = config.params.get("pluck_position") {
                if v.is_finite() {
                    node.plucked_string.set_pluck_position(v.clamp(0.05, 0.5));
                }
            }
            if let Some(&v) = config.params.get("palm_mute") {
                if v.is_finite() {
                    node.plucked_string.set_palm_mute(v.clamp(0.0, 1.0));
                }
            }
            if let Some(&v) = config.params.get("string_stiffness") {
                if v.is_finite() {
                    node.plucked_string.set_string_stiffness(v.clamp(0.0, 1.0));
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "ClassicalGuitar",
        aliases: &["NylonGuitar", "ClassicalNylonGuitar"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::CommutedPluckedStringNode::new_with_profile(
                sample_rate,
                summoner_dsp::PluckedInstrumentProfile::ClassicalNylon,
            );
            if let Some(&v) = config.params.get("pluck_position") {
                if v.is_finite() {
                    node.plucked_string.set_pluck_position(v.clamp(0.05, 0.5));
                }
            }
            if let Some(&v) = config.params.get("palm_mute") {
                if v.is_finite() {
                    node.plucked_string.set_palm_mute(v.clamp(0.0, 1.0));
                }
            }
            if let Some(&v) = config.params.get("string_stiffness") {
                if v.is_finite() {
                    node.plucked_string.set_string_stiffness(v.clamp(0.0, 1.0));
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Banjo",
        aliases: &["BanjoNode", "FiveStringBanjo"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::CommutedPluckedStringNode::new_with_profile(
                sample_rate,
                summoner_dsp::PluckedInstrumentProfile::Banjo,
            );
            if let Some(&v) = config.params.get("pluck_position") {
                if v.is_finite() {
                    node.plucked_string.set_pluck_position(v.clamp(0.05, 0.5));
                }
            }
            if let Some(&v) = config.params.get("palm_mute") {
                if v.is_finite() {
                    node.plucked_string.set_palm_mute(v.clamp(0.0, 1.0));
                }
            }
            if let Some(&v) = config.params.get("string_stiffness") {
                if v.is_finite() {
                    node.plucked_string.set_string_stiffness(v.clamp(0.0, 1.0));
                }
            }
            Box::new(node)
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
        create: |config, sample_rate| {
            let mut node = summoner_dsp::GranularCloudNode::new_with_fallback(sample_rate);
            if let Some(&v) = config.params.get("grain_duration_ms") {
                node.grain_duration_ms = v.clamp(5.0, 500.0);
            }
            if let Some(&v) = config.params.get("density") {
                node.density = v.clamp(1.0, 250.0);
            }
            if let Some(&v) = config.params.get("scrub_position") {
                node.scrub_position = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = config.params.get("spray") {
                node.spray = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = config.params.get("dry_wet") {
                node.dry_wet = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = config.params.get("freeze") {
                node.freeze = v >= 0.5;
            }
            if let Some(&v) = config.params.get("feedback") {
                node.feedback = v.clamp(0.0, 0.95);
            }
            if let Some(&v) = config.params.get("reverse_probability") {
                node.reverse_probability = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = config.params.get("stereo_spread") {
                node.stereo_spread = v.clamp(0.0, 1.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "AutoWah",
        aliases: &["AutoWahNode"],
        create: |config, _sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::AutoWah::new();
            if let Some(&v) = p.get("base_freq_hz").or_else(|| p.get("freq")) {
                node.base_freq_hz = v.clamp(60.0, 4000.0);
            }
            if let Some(&v) = p.get("mix") {
                node.mix = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p.get("resonance_q").or_else(|| p.get("q")) {
                node.resonance_q = v.clamp(0.5, 12.0);
            }
            if let Some(&v) = p.get("sensitivity") {
                node.sensitivity = v.clamp(0.0, 2.0);
            }
            if let Some(&v) = p.get("sweep_range_octaves") {
                node.sweep_range_octaves = v.clamp(0.5, 6.0);
            }
            if let Some(&v) = p.get("drive_db").or_else(|| p.get("drive")) {
                node.drive_db = v.clamp(0.0, 24.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "AutoTune",
        aliases: &["AutoTuneNode"],
        create: |_config, _sample_rate| Box::new(summoner_dsp::autotune::AutoTuneNode::default()),
    },
    NodeRegistration {
        canonical: "TruePeakLimiter",
        aliases: &[],
        create: |config, _sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::TruePeakLimiter::default();
            if let Some(&v) = p.get("threshold_db").or_else(|| p.get("threshold")) {
                node.threshold_db = v.clamp(-40.0, 0.0);
            }
            if let Some(&v) = p.get("ceiling_db").or_else(|| p.get("ceiling")) {
                node.ceiling_db = v.clamp(-12.0, 0.0);
            }
            if let Some(&v) = p.get("knee_db") {
                node.knee_db = v.clamp(0.0, 12.0);
            }
            if let Some(&v) = p.get("release_ms") {
                node.release_ms = v.clamp(5.0, 2000.0);
            }
            if let Some(&v) = p.get("isp_protection") {
                node.isp_protection = v >= 0.5;
            }
            Box::new(node)
        },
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
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::MultibandDynamicsProcessor::new(sample_rate as f32);
            if let Some(&v) = p.get("master_output_gain_db").or_else(|| p.get("gain")) {
                node.master_output_gain_db = v.clamp(-24.0, 24.0);
            }
            if let Some(&v) = p.get("master_dry_wet").or_else(|| p.get("mix")) {
                node.master_dry_wet = v.clamp(0.0, 1.0);
            }
            Box::new(node)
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
];
