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
        create: |_config, sample_rate| {
            let mut clav = summoner_dsp::Clavinet::new(sample_rate);
            clav.master_level *= 0.42;
            Box::new(clav)
        },
    },
    NodeRegistration {
        canonical: "BowedString",
        aliases: &["BowedStringNode", "BowedStringModel"],
        create: |_config, sample_rate| Box::new(summoner_dsp::BowedStringNode::new(sample_rate)),
    },
    NodeRegistration {
        canonical: "Shakuhachi",
        aliases: &["ShakuhachiNode", "ShakuhachiModel"],
        create: |_config, sample_rate| {
            let mut shaku = summoner_dsp::Shakuhachi::new(sample_rate);
            shaku.master_gain = 0.42;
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
        create: |_config, sample_rate| {
            let mut koto = summoner_dsp::Koto::new(sample_rate);
            koto.master_gain *= 0.25;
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
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::SpatialRoomNode::new(sample_rate);
            if let Some(&v) = p.get("rt60") {
                node.set_rt60(v.clamp(0.05, 10.0));
            }
            if let Some(&v) = p.get("dry_wet").or_else(|| p.get("mix")) {
                node.dry_wet = v.clamp(0.0, 1.0);
            }
            Box::new(node)
        },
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
    // =========================================================================
    // Single- & Double-Reed Physical Woodwind Waveguides (5)
    // =========================================================================
    NodeRegistration {
        canonical: "ReedWoodwindNode",
        aliases: &["SingleReed", "DoubleReed", "ReedWoodwind"],
        create: |config, sample_rate| {
            let inst = config
                .params
                .get("instrument")
                .copied()
                .map(summoner_dsp::ReedInstrument::from_param)
                .unwrap_or(summoner_dsp::ReedInstrument::Clarinet);
            Box::new(summoner_dsp::ReedWoodwindNode::new(sample_rate, inst))
        },
    },
    NodeRegistration {
        canonical: "Clarinet",
        aliases: &["ClarinetNode", "BassClarinet"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::ReedWoodwindNode::new(
                sample_rate,
                summoner_dsp::ReedInstrument::Clarinet,
            ))
        },
    },
    NodeRegistration {
        canonical: "Saxophone",
        aliases: &["SaxophoneNode", "AltoSax", "TenorSax"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::ReedWoodwindNode::new(
                sample_rate,
                summoner_dsp::ReedInstrument::Saxophone,
            ))
        },
    },
    NodeRegistration {
        canonical: "Oboe",
        aliases: &["OboeNode", "EnglishHorn"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::ReedWoodwindNode::new(
                sample_rate,
                summoner_dsp::ReedInstrument::Oboe,
            ))
        },
    },
    NodeRegistration {
        canonical: "Bassoon",
        aliases: &["BassoonNode", "Contrabassoon"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::ReedWoodwindNode::new(
                sample_rate,
                summoner_dsp::ReedInstrument::Bassoon,
            ))
        },
    },
    // =========================================================================
    // AI / Neural Mixing Nodes (7)
    // =========================================================================
    NodeRegistration {
        canonical: "SpectralNeuralResynthesizerNode",
        aliases: &["SpectralNeuralResynthesizer"],
        create: |config, _sample_rate| {
            let timbre = match config.params.get("timbre").copied().unwrap_or(0.0).round() as i32 {
                1 => summoner_dsp::ai_mixing::TargetTimbre::Brass,
                2 => summoner_dsp::ai_mixing::TargetTimbre::Flute,
                3 => summoner_dsp::ai_mixing::TargetTimbre::AnalogSynth,
                _ => summoner_dsp::ai_mixing::TargetTimbre::Violin,
            };
            let morph = *config.params.get("morph").unwrap_or(&0.5);
            Box::new(summoner_dsp::ai_mixing::SpectralNeuralResynthesizerNode::new(timbre, morph))
        },
    },
    NodeRegistration {
        canonical: "VocalPitchFormantCorrectorNode",
        aliases: &["VocalPitchFormantCorrector"],
        create: |config, _sample_rate| {
            let speed = *config.params.get("speed").unwrap_or(&0.65);
            let formant = *config.params.get("formant_shift").unwrap_or(&0.0);
            Box::new(
                summoner_dsp::ai_mixing::VocalPitchFormantCorrectorNode::new(
                    vec![0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0],
                    speed,
                    formant,
                ),
            )
        },
    },
    NodeRegistration {
        canonical: "NeuralAudioRepairNode",
        aliases: &["NeuralAudioRepair"],
        create: |config, _sample_rate| {
            let thresh = *config.params.get("click_threshold").unwrap_or(&0.25);
            Box::new(summoner_dsp::ai_mixing::NeuralAudioRepairNode::new(thresh))
        },
    },
    NodeRegistration {
        canonical: "NeuralHarmonicExciterNode",
        aliases: &["NeuralHarmonicExciter"],
        create: |config, _sample_rate| {
            let drive = *config.params.get("drive").unwrap_or(&1.5);
            let mix = *config.params.get("mix").unwrap_or(&0.35);
            Box::new(summoner_dsp::ai_mixing::NeuralHarmonicExciterNode::new(
                drive, mix,
            ))
        },
    },
    NodeRegistration {
        canonical: "AutomatedDynamicEqNode",
        aliases: &["AutomatedDynamicEq"],
        create: |config, _sample_rate| {
            let freq = *config.params.get("freq").unwrap_or(&1000.0);
            let max_cut = *config.params.get("max_cut_db").unwrap_or(&-6.0);
            let thresh = *config.params.get("threshold").unwrap_or(&0.25);
            Box::new(summoner_dsp::ai_mixing::AutomatedDynamicEqNode::new(
                freq, max_cut, thresh,
            ))
        },
    },
    NodeRegistration {
        canonical: "NeuralTransientShaperNode",
        aliases: &["NeuralTransientShaper"],
        create: |config, _sample_rate| {
            let attack = *config.params.get("attack_gain").unwrap_or(&1.2);
            let sustain = *config.params.get("sustain_gain").unwrap_or(&1.0);
            Box::new(summoner_dsp::ai_mixing::NeuralTransientShaperNode::new(
                attack, sustain,
            ))
        },
    },
    NodeRegistration {
        canonical: "NeuralBassGeneratorNode",
        aliases: &["NeuralBassGenerator"],
        create: |config, _sample_rate| {
            let sub_mix = *config.params.get("sub_octave_mix").unwrap_or(&0.4);
            Box::new(summoner_dsp::ai_mixing::NeuralBassGeneratorNode::new(
                sub_mix,
            ))
        },
    },
    // =========================================================================
    // Spectrogram Art Nodes (2)
    // =========================================================================
    NodeRegistration {
        canonical: "SpectrogramArtNode",
        aliases: &["SpectrogramArt"],
        create: |config, _sample_rate| {
            let mut art_cfg = summoner_dsp::spectrogram_art::SpectrogramArtConfig::default();
            if let Some(&v) = config.params.get("min_freq") {
                art_cfg.min_freq_hz = v.clamp(20.0, 2000.0);
            }
            if let Some(&v) = config.params.get("max_freq") {
                art_cfg.max_freq_hz = v.clamp(200.0, 20000.0);
            }
            let image = summoner_dsp::spectrogram_art::SpectrogramImage::default_watermark(32, 16);
            Box::new(summoner_dsp::spectrogram_art::SpectrogramArtNode::new_midi(
                art_cfg, image,
            ))
        },
    },
    NodeRegistration {
        canonical: "SpectrogramArtMorphNode",
        aliases: &["SpectrogramArtMorph"],
        create: |config, _sample_rate| {
            let morph_cfg = summoner_dsp::spectrogram_art::SpectralMorphConfig::default();
            let morph = *config.params.get("morph").unwrap_or(&0.5);
            let img_a = summoner_dsp::spectrogram_art::SpectrogramImage::default_watermark(32, 16);
            let img_b = summoner_dsp::spectrogram_art::SpectrogramImage::default_watermark(32, 16);
            Box::new(summoner_dsp::spectrogram_art::SpectrogramArtMorphNode::new(
                morph_cfg, img_a, img_b, morph,
            ))
        },
    },
    // =========================================================================
    // Neuro-Synthesis Nodes (9)
    // =========================================================================
    NodeRegistration {
        canonical: "BciEegDecoderNode",
        aliases: &["BciEegDecoder"],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::neuro_synthesis::BciEegDecoderNode::new(
                sample_rate,
            ))
        },
    },
    NodeRegistration {
        canonical: "AuditoryCortexIrSynthesizer",
        aliases: &["AuditoryCortexIr"],
        create: |config, sample_rate| {
            let delay_ms = *config.params.get("delay_ms").unwrap_or(&18.0);
            let feedback = *config.params.get("feedback").unwrap_or(&0.45);
            Box::new(
                summoner_dsp::neuro_synthesis::AuditoryCortexIrSynthesizer::new(
                    sample_rate,
                    delay_ms,
                    feedback,
                ),
            )
        },
    },
    NodeRegistration {
        canonical: "HolographicSpatializer",
        aliases: &[],
        create: |config, _sample_rate| {
            let x = *config.params.get("x").unwrap_or(&0.0);
            let y = *config.params.get("y").unwrap_or(&1.0);
            let z = *config.params.get("z").unwrap_or(&0.0);
            Box::new(summoner_dsp::neuro_synthesis::HolographicSpatializer::new(
                x, y, z,
            ))
        },
    },
    NodeRegistration {
        canonical: "NeuroFeedbackOscillator",
        aliases: &[],
        create: |config, sample_rate| {
            let freq = *config
                .params
                .get("freq")
                .or_else(|| config.params.get("frequency"))
                .unwrap_or(&220.0);
            Box::new(summoner_dsp::neuro_synthesis::NeuroFeedbackOscillator::new(
                freq,
                sample_rate,
            ))
        },
    },
    NodeRegistration {
        canonical: "AcousticHologramFilter",
        aliases: &[],
        create: |config, _sample_rate| {
            let speakers = (*config.params.get("num_speakers").unwrap_or(&8.0))
                .round()
                .clamp(2.0, 32.0) as usize;
            Box::new(summoner_dsp::neuro_synthesis::AcousticHologramFilter::new(
                speakers,
            ))
        },
    },
    NodeRegistration {
        canonical: "NeuroFatigueDetector",
        aliases: &[],
        create: |_config, sample_rate| {
            Box::new(summoner_dsp::neuro_synthesis::NeuroFatigueDetector::new(
                sample_rate,
            ))
        },
    },
    NodeRegistration {
        canonical: "AudiogramLoudnessModel",
        aliases: &[],
        create: |config, _sample_rate| {
            let low = *config.params.get("loss_low").unwrap_or(&0.0);
            let mid = *config.params.get("loss_mid").unwrap_or(&0.0);
            let high = *config.params.get("loss_high").unwrap_or(&0.0);
            Box::new(summoner_dsp::neuro_synthesis::AudiogramLoudnessModel::new(
                low, mid, high,
            ))
        },
    },
    NodeRegistration {
        canonical: "BinauralEntrainmentGen",
        aliases: &["BinauralEntrainment"],
        create: |config, sample_rate| {
            let carrier = *config.params.get("carrier_freq").unwrap_or(&200.0);
            let beat = *config.params.get("beat_freq").unwrap_or(&10.0);
            Box::new(
                summoner_dsp::neuro_synthesis::BinauralEntrainmentGen::new_midi(
                    carrier,
                    beat,
                    sample_rate,
                ),
            )
        },
    },
    NodeRegistration {
        canonical: "HapticTransducerNode",
        aliases: &["HapticTransducer"],
        create: |_config, _sample_rate| {
            Box::new(summoner_dsp::neuro_synthesis::HapticTransducerNode::new())
        },
    },
    // =========================================================================
    // Quantum Audio Nodes (5)
    // =========================================================================
    NodeRegistration {
        canonical: "QuantumStateVectorOscillator",
        aliases: &["QuantumOscillator"],
        create: |config, sample_rate| {
            let freq = *config
                .params
                .get("freq")
                .or_else(|| config.params.get("frequency"))
                .unwrap_or(&220.0);
            Box::new(
                summoner_dsp::quantum_audio::QuantumStateVectorOscillator::new_midi(
                    freq,
                    sample_rate,
                ),
            )
        },
    },
    NodeRegistration {
        canonical: "SubHarmonicQuantumTunnelingFilter",
        aliases: &["QuantumTunnelingFilter"],
        create: |config, _sample_rate| {
            let barrier = *config.params.get("barrier_height").unwrap_or(&0.5);
            let ratio = *config.params.get("subharmonic_ratio").unwrap_or(&0.5);
            Box::new(
                summoner_dsp::quantum_audio::SubHarmonicQuantumTunnelingFilter::new(barrier, ratio),
            )
        },
    },
    NodeRegistration {
        canonical: "RelativisticDopplerShiftNode",
        aliases: &["RelativisticDopplerShift"],
        create: |config, _sample_rate| {
            let beta = *config.params.get("beta").unwrap_or(&0.15);
            Box::new(summoner_dsp::quantum_audio::RelativisticDopplerShiftNode::new(beta))
        },
    },
    NodeRegistration {
        canonical: "StochasticQuantumDecoherenceNoise",
        aliases: &["QuantumDecoherenceNoise"],
        create: |config, _sample_rate| {
            let rate = *config.params.get("decoherence_rate").unwrap_or(&0.25);
            Box::new(summoner_dsp::quantum_audio::StochasticQuantumDecoherenceNoise::new(rate))
        },
    },
    NodeRegistration {
        canonical: "HyperbolicReverbNode",
        aliases: &["HyperbolicReverb"],
        create: |config, sample_rate| {
            let radius = *config.params.get("room_radius").unwrap_or(&2.5);
            let len = (*config
                .params
                .get("length_samples")
                .unwrap_or(&(sample_rate as f32 * 0.25)))
            .round()
            .clamp(256.0, 96000.0) as usize;
            Box::new(summoner_dsp::quantum_audio::HyperbolicReverbNode::new(
                radius, len,
            ))
        },
    },
    // =========================================================================
    // Zero-Gravity / Physics / Plasma / Fluid DSP Nodes (15)
    // =========================================================================
    NodeRegistration {
        canonical: "NavierStokesFluidNode",
        aliases: &["NavierStokesFluid"],
        create: |config, _sample_rate| {
            let viscosity = *config.params.get("viscosity").unwrap_or(&0.02);
            let sound_speed = *config.params.get("sound_speed").unwrap_or(&343.0);
            Box::new(
                summoner_dsp::zero_gravity_fluid::NavierStokesFluidNode::new(
                    viscosity,
                    sound_speed,
                ),
            )
        },
    },
    NodeRegistration {
        canonical: "MolecularVibrationResonatorNode",
        aliases: &["MolecularVibrationResonator"],
        create: |config, _sample_rate| {
            let lattice = match config.params.get("lattice").copied().unwrap_or(0.0).round() as i32
            {
                1 => summoner_dsp::zero_gravity_fluid::CrystallineLattice::Diamond,
                2 => summoner_dsp::zero_gravity_fluid::CrystallineLattice::Graphene,
                _ => summoner_dsp::zero_gravity_fluid::CrystallineLattice::Quartz,
            };
            let freq = *config.params.get("fundamental_hz").unwrap_or(&220.0);
            Box::new(
                summoner_dsp::zero_gravity_fluid::MolecularVibrationResonatorNode::new(
                    lattice, freq,
                ),
            )
        },
    },
    NodeRegistration {
        canonical: "PlasmaArcSynthesizerNode",
        aliases: &["PlasmaArcSynthesizer"],
        create: |config, _sample_rate| {
            let kv = *config.params.get("breakdown_voltage_kv").unwrap_or(&15.0);
            let rate = *config.params.get("spark_rate_hz").unwrap_or(&120.0);
            Box::new(summoner_dsp::zero_gravity_fluid::PlasmaArcSynthesizerNode::new_midi(kv, rate))
        },
    },
    NodeRegistration {
        canonical: "AtmosphericDensityNode",
        aliases: &["AtmosphericDensity"],
        create: |config, _sample_rate| {
            let pressure = *config.params.get("pressure_kpa").unwrap_or(&101.325);
            let temp = *config.params.get("temperature_c").unwrap_or(&20.0);
            Box::new(summoner_dsp::zero_gravity_fluid::AtmosphericDensityNode::new(pressure, temp))
        },
    },
    NodeRegistration {
        canonical: "QuantumDotTransducerNode",
        aliases: &["QuantumDotTransducer"],
        create: |config, _sample_rate| {
            let nm = *config.params.get("wavelength_nm").unwrap_or(&520.0);
            Box::new(summoner_dsp::zero_gravity_fluid::QuantumDotTransducerNode::new(nm))
        },
    },
    NodeRegistration {
        canonical: "AcousticLevitationTrapNode",
        aliases: &["AcousticLevitationTrap"],
        create: |config, _sample_rate| {
            let khz = *config.params.get("ultrasound_freq_khz").unwrap_or(&40.0);
            let nodes = (*config.params.get("trap_nodes").unwrap_or(&4.0))
                .round()
                .clamp(1.0, 32.0) as u32;
            Box::new(summoner_dsp::zero_gravity_fluid::AcousticLevitationTrapNode::new(khz, nodes))
        },
    },
    NodeRegistration {
        canonical: "SupercriticalFluidNoiseNode",
        aliases: &["SupercriticalFluidNoise"],
        create: |config, _sample_rate| {
            let temp_k = *config.params.get("critical_temp_k").unwrap_or(&304.1);
            let pressure_bar = *config.params.get("critical_pressure_bar").unwrap_or(&73.8);
            Box::new(
                summoner_dsp::zero_gravity_fluid::SupercriticalFluidNoiseNode::new(
                    temp_k,
                    pressure_bar,
                ),
            )
        },
    },
    NodeRegistration {
        canonical: "MhdPlasmaWaveModulatorNode",
        aliases: &["MhdPlasmaWaveModulator"],
        create: |config, _sample_rate| {
            let tesla = *config.params.get("magnetic_field_tesla").unwrap_or(&1.5);
            let density = *config.params.get("plasma_density").unwrap_or(&0.5);
            Box::new(
                summoner_dsp::zero_gravity_fluid::MhdPlasmaWaveModulatorNode::new(tesla, density),
            )
        },
    },
    NodeRegistration {
        canonical: "SonoluminescenceSonifierNode",
        aliases: &["SonoluminescenceSonifier"],
        create: |config, _sample_rate| {
            let freq = *config.params.get("drive_freq_hz").unwrap_or(&220.0);
            let radius = *config.params.get("bubble_radius_um").unwrap_or(&5.0);
            Box::new(
                summoner_dsp::zero_gravity_fluid::SonoluminescenceSonifierNode::new(freq, radius),
            )
        },
    },
    NodeRegistration {
        canonical: "MetamaterialRefractionFilterNode",
        aliases: &["MetamaterialRefractionFilter"],
        create: |config, _sample_rate| {
            let idx = *config.params.get("refractive_index").unwrap_or(&-1.2);
            let freq = *config.params.get("resonance_freq_hz").unwrap_or(&1200.0);
            Box::new(
                summoner_dsp::zero_gravity_fluid::MetamaterialRefractionFilterNode::new(idx, freq),
            )
        },
    },
    NodeRegistration {
        canonical: "IsmShockwaveReverbNode",
        aliases: &["IsmShockwaveReverb"],
        create: |config, _sample_rate| {
            let vel = *config.params.get("shock_velocity_kms").unwrap_or(&150.0);
            let radius = *config.params.get("blast_radius_pc").unwrap_or(&2.0);
            Box::new(summoner_dsp::zero_gravity_fluid::IsmShockwaveReverbNode::new(vel, radius))
        },
    },
    NodeRegistration {
        canonical: "GravitationalWaveChirpNode",
        aliases: &["GravitationalWaveChirp"],
        create: |config, _sample_rate| {
            let m1 = *config.params.get("mass1_solar").unwrap_or(&36.0);
            let m2 = *config.params.get("mass2_solar").unwrap_or(&29.0);
            Box::new(summoner_dsp::zero_gravity_fluid::GravitationalWaveChirpNode::new(m1, m2))
        },
    },
    NodeRegistration {
        canonical: "CasimirVacuumNoiseNode",
        aliases: &["CasimirVacuumNoise"],
        create: |config, _sample_rate| {
            let dist = *config.params.get("plate_distance_nm").unwrap_or(&100.0);
            let area = *config.params.get("plate_area_mm2").unwrap_or(&10.0);
            Box::new(summoner_dsp::zero_gravity_fluid::CasimirVacuumNoiseNode::new(dist, area))
        },
    },
    NodeRegistration {
        canonical: "AcousticCloakingSpatializerNode",
        aliases: &["AcousticCloakingSpatializer"],
        create: |config, _sample_rate| {
            let inner = *config.params.get("inner_radius_m").unwrap_or(&0.5);
            let outer = *config.params.get("outer_radius_m").unwrap_or(&1.5);
            Box::new(
                summoner_dsp::zero_gravity_fluid::AcousticCloakingSpatializerNode::new(
                    inner, outer,
                ),
            )
        },
    },
    NodeRegistration {
        canonical: "FusionResonanceSynthNode",
        aliases: &["FusionResonanceSynth"],
        create: |config, _sample_rate| {
            let temp = *config.params.get("ion_temperature_kev").unwrap_or(&15.0);
            let icrf = *config.params.get("icrf_freq_mhz").unwrap_or(&45.0);
            Box::new(summoner_dsp::zero_gravity_fluid::FusionResonanceSynthNode::new(temp, icrf))
        },
    },
    // =========================================================================
    // Control I/O & WASM DSP Runtime Nodes (4)
    // =========================================================================
    NodeRegistration {
        canonical: "OscControlNode",
        aliases: &["OscControl"],
        create: |config, _sample_rate| {
            let min_v = *config.params.get("min").unwrap_or(&0.0);
            let max_v = *config.params.get("max").unwrap_or(&1.0);
            Box::new(summoner_dsp::control_io::OscControlNode::new(
                "/summoner/ctrl",
                min_v,
                max_v,
            ))
        },
    },
    NodeRegistration {
        canonical: "UdpControlNode",
        aliases: &["UdpControl"],
        create: |config, _sample_rate| {
            let min_v = *config.params.get("min").unwrap_or(&0.0);
            let max_v = *config.params.get("max").unwrap_or(&1.0);
            Box::new(summoner_dsp::control_io::UdpControlNode::new(min_v, max_v))
        },
    },
    NodeRegistration {
        canonical: "SerialControlNode",
        aliases: &["SerialControl"],
        create: |_config, _sample_rate| Box::new(summoner_dsp::control_io::SerialControlNode::new()),
    },
    NodeRegistration {
        canonical: "WasmDspRuntime",
        aliases: &["WasmDspNode"],
        create: |config, _sample_rate| {
            let pages = (*config.params.get("memory_pages").unwrap_or(&4.0))
                .round()
                .clamp(1.0, 64.0) as usize;
            Box::new(summoner_dsp::ecosystem_hardware::WasmDspRuntime::new(
                "wasm_dsp", pages,
            ))
        },
    },
];
