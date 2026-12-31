// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Extended `NodeFactory` registrations (part B): spatial, neural, quantum,
//! zero-gravity fluid, control I/O, and hardware/ecosystem nodes.

use super::factory::NodeRegistration;

pub static EXTENDED_NODE_REGISTRY_B: &[NodeRegistration] = &[
    NodeRegistration {
        canonical: "BinauralSpatialPannerNode",
        aliases: &[],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::BinauralSpatialPannerNode::new(sample_rate);
            if let Some(&v) = p
                .get("x")
                .or_else(|| p.get("pos_x"))
                .or_else(|| p.get("azimuth_x"))
                .filter(|v| v.is_finite())
            {
                node.position.x = v.clamp(-50.0, 50.0);
            }
            if let Some(&v) = p
                .get("y")
                .or_else(|| p.get("pos_y"))
                .or_else(|| p.get("depth_y"))
                .filter(|v| v.is_finite())
            {
                node.position.y = v.clamp(-50.0, 50.0);
            }
            if let Some(&v) = p
                .get("z")
                .or_else(|| p.get("pos_z"))
                .or_else(|| p.get("height_z"))
                .filter(|v| v.is_finite())
            {
                node.position.z = v.clamp(-50.0, 50.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "AmbisonicsBinauralConvolver3D",
        aliases: &[],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::AmbisonicsBinauralConvolver3D::new(sample_rate, 64);
            if let Some(&v) = p.get("x").filter(|v| v.is_finite()) {
                node.encoder.position.x = v.clamp(-50.0, 50.0);
            }
            if let Some(&v) = p.get("y").filter(|v| v.is_finite()) {
                node.encoder.position.y = v.clamp(-50.0, 50.0);
            }
            if let Some(&v) = p.get("z").filter(|v| v.is_finite()) {
                node.encoder.position.z = v.clamp(-50.0, 50.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "ContinuousSpatialPannerDoppler3D",
        aliases: &[],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::ContinuousSpatialPannerDoppler3D::new(sample_rate);
            if let Some(&v) = p.get("x").filter(|v| v.is_finite()) {
                let c = v.clamp(-50.0, 50.0);
                node.position.x = c;
                node.target_position.x = c;
            }
            if let Some(&v) = p.get("y").filter(|v| v.is_finite()) {
                let c = v.clamp(-50.0, 50.0);
                node.position.y = c;
                node.target_position.y = c;
            }
            if let Some(&v) = p.get("z").filter(|v| v.is_finite()) {
                let c = v.clamp(-50.0, 50.0);
                node.position.z = c;
                node.target_position.z = c;
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "MultichannelSpatialPannerNode",
        aliases: &[],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::MultichannelSpatialPannerNode::new(
                summoner_dsp::SpatialOutputFormat::DolbyAtmos7_1_4,
                sample_rate as f32,
            );
            let az = p
                .get("azimuth_deg")
                .or_else(|| p.get("azimuth"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.0);
            let el = p
                .get("elevation_deg")
                .or_else(|| p.get("elevation"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.0);
            let dist = p
                .get("distance_m")
                .or_else(|| p.get("distance"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(1.0);
            node.set_position(az, el, dist);
            if let Some(&v) = p.get("lfe_send").filter(|v| v.is_finite()) {
                node.lfe_send = v.clamp(0.0, 1.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "SpatialRoomNode",
        aliases: &[],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::SpatialRoomNode::new(sample_rate);
            if let Some(&v) = p
                .get("rt60")
                .or_else(|| p.get("decay"))
                .filter(|v| v.is_finite())
            {
                node.set_rt60(v.clamp(0.1, 20.0));
            }
            if let Some(&v) = p
                .get("dry_wet")
                .or_else(|| p.get("mix"))
                .filter(|v| v.is_finite())
            {
                node.dry_wet = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p
                .get("damping")
                .or_else(|| p.get("damp"))
                .filter(|v| v.is_finite())
            {
                node.damping = v.clamp(0.0, 0.98);
            }
            let rw = p
                .get("room_width")
                .or_else(|| p.get("width"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(node.room_width)
                .clamp(2.0, 50.0);
            let rd = p
                .get("room_depth")
                .or_else(|| p.get("depth"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(node.room_depth)
                .clamp(2.0, 50.0);
            if (rw - node.room_width).abs() > 1e-4 || (rd - node.room_depth).abs() > 1e-4 {
                node.set_room_dimensions(rw, rd, node.room_height);
            }
            if let Some(&v) = p
                .get("early_gain")
                .or_else(|| p.get("early"))
                .filter(|v| v.is_finite())
            {
                node.early_gain = v.clamp(0.0, 2.0);
            }
            if let Some(&v) = p
                .get("late_gain")
                .or_else(|| p.get("late"))
                .filter(|v| v.is_finite())
            {
                node.late_gain = v.clamp(0.0, 2.0);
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
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::SpectralResynthesisEngine::new(sample_rate);
            if let Some(&v) = p
                .get("fundamental_hz")
                .or_else(|| p.get("freq"))
                .filter(|v| v.is_finite())
            {
                node.set_fundamental(v);
            }
            if let Some(&v) = p
                .get("morph_amount")
                .or_else(|| p.get("morph"))
                .filter(|v| v.is_finite())
            {
                node.set_morph(v);
            }
            if let Some(&v) = p.get("inharmonicity").filter(|v| v.is_finite()) {
                node.set_inharmonicity(v);
            }
            if let Some(&v) = p.get("odd_even_balance").filter(|v| v.is_finite()) {
                node.set_odd_even_balance(v);
            }
            if let Some(&v) = p.get("spectral_tilt_db").filter(|v| v.is_finite()) {
                node.set_spectral_tilt(v);
            }
            if let Some(&v) = p.get("formant_shift").filter(|v| v.is_finite()) {
                node.set_formant_shift(v);
            }
            if let Some(&v) = p
                .get("noise_residual_gain")
                .or_else(|| p.get("noise"))
                .filter(|v| v.is_finite())
            {
                node.set_noise_residual_gain(v);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "GenCodeNode",
        aliases: &[],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::GenCodeNode::new(sample_rate as f32);
            for idx in 0..8 {
                let key = format!("param_{idx}");
                if let Some(&v) = config.params.get(&key).filter(|v| v.is_finite()) {
                    node.set_param(idx, v);
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "DcCoupledCvNode",
        aliases: &[],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::DcCoupledCvNode::new(
                summoner_dsp::ExpertSleepersModel::Es8,
                sample_rate as f32,
            );
            if let Some(&v) = config.params.get("trigger_mode").filter(|v| v.is_finite()) {
                node.trigger_mode = if v >= 0.5 {
                    summoner_dsp::TriggerMode::STrig
                } else {
                    summoner_dsp::TriggerMode::VTrig
                };
            }
            if let Some(&v) = config.params.get("aux_cv").filter(|v| v.is_finite()) {
                node.aux_cv_value = v.clamp(-1.0, 1.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "WsolaTimeStretcher",
        aliases: &["ElasticWarpEngine", "RealtimeWarpNode"],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::RealtimeWarpNode::new(sample_rate);
            let ctx = summoner_core::node::ProcessContext::new(sample_rate, 120.0, 0);
            for (id, val) in [
                (
                    0u32,
                    p.get("pitch_semitones")
                        .or_else(|| p.get("semitones"))
                        .copied(),
                ),
                (
                    1,
                    p.get("stretch_ratio").or_else(|| p.get("stretch")).copied(),
                ),
                (2, p.get("grain_ms").copied()),
                (3, p.get("flux").copied()),
                (4, p.get("mix").or_else(|| p.get("dry_wet")).copied()),
                (5, p.get("mode").copied()),
            ] {
                if let Some(value) = val.filter(|v| v.is_finite()) {
                    summoner_core::node::AudioNode::handle_event(
                        &mut node,
                        &summoner_core::node::NodeEvent::SetParam { id, value },
                        &ctx,
                    );
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "SliceSampler",
        aliases: &[
            "SliceSamplerNode",
            "LoopSlicer",
            "LoopSlicerNode",
            "SampleSlicerNode",
        ],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node =
                if let Some(buf) = super::sampler_loader::load_single_sample_buffer(config) {
                    let sens = p
                        .get("sensitivity")
                        .copied()
                        .filter(|v| v.is_finite())
                        .unwrap_or(0.35)
                        .clamp(0.05, 0.99);
                    summoner_dsp::SliceSamplerNode::from_buffer(buf, sens)
                } else {
                    summoner_dsp::SliceSamplerNode::new(sample_rate)
                };
            let ctx = summoner_core::node::ProcessContext::new(sample_rate, 120.0, 0);
            if let Some(&v) = p
                .get("slice_mode")
                .or_else(|| p.get("mode"))
                .filter(|v| v.is_finite())
            {
                summoner_core::node::AudioNode::handle_event(
                    &mut node,
                    &summoner_core::node::NodeEvent::SetParam { id: 0, value: v },
                    &ctx,
                );
            }
            if let Some(&v) = p
                .get("pitch_semitones")
                .or_else(|| p.get("semitones"))
                .filter(|v| v.is_finite())
            {
                summoner_core::node::AudioNode::handle_event(
                    &mut node,
                    &summoner_core::node::NodeEvent::SetParam { id: 1, value: v },
                    &ctx,
                );
            }
            if let Some(&v) = p.get("one_shot").filter(|v| v.is_finite()) {
                summoner_core::node::AudioNode::handle_event(
                    &mut node,
                    &summoner_core::node::NodeEvent::SetParam { id: 2, value: v },
                    &ctx,
                );
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "ChiptuneSynth",
        aliases: &["ChiptuneTracker", "ChiptuneTrackerNode"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::ChiptuneTrackerNode::new(sample_rate);
            let ctx = summoner_core::node::ProcessContext::new(sample_rate, 120.0, 0);
            for (id, key) in [
                (0u32, "waveform"),
                (1, "arp_1"),
                (2, "arp_2"),
                (3, "portamento"),
                (4, "vibrato_depth"),
            ] {
                if let Some(&v) = config.params.get(key).filter(|v| v.is_finite()) {
                    summoner_core::node::AudioNode::handle_event(
                        &mut node,
                        &summoner_core::node::NodeEvent::SetParam { id, value: v },
                        &ctx,
                    );
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Vocoder",
        aliases: &["VocoderNode", "VocoderMatrix", "VocoderMatrixNode"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::VocoderNode::new(sample_rate);
            let ctx = summoner_core::node::ProcessContext::new(sample_rate, 120.0, 0);
            let p = &config.params;
            for (id, val) in [
                (
                    0u32,
                    p.get("formant_shift").or_else(|| p.get("formant")).copied(),
                ),
                (1, p.get("release_ms").or_else(|| p.get("release")).copied()),
                (
                    2,
                    p.get("sibilance_mix")
                        .or_else(|| p.get("sibilance"))
                        .copied(),
                ),
                (3, p.get("freeze").copied()),
                (
                    4,
                    p.get("wet_mix")
                        .or_else(|| p.get("mix"))
                        .or_else(|| p.get("dry_wet"))
                        .copied(),
                ),
            ] {
                if let Some(value) = val.filter(|v| v.is_finite()) {
                    summoner_core::node::AudioNode::handle_event(
                        &mut node,
                        &summoner_core::node::NodeEvent::SetParam { id, value },
                        &ctx,
                    );
                }
            }
            Box::new(node)
        },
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
            let mut node = summoner_dsp::ReedWoodwindNode::new(sample_rate, inst);
            node.apply_config_params(
                config
                    .params
                    .get("pressure")
                    .or_else(|| config.params.get("blowing_pressure"))
                    .copied(),
                config.params.get("reed_stiffness").copied(),
                config.params.get("breath_noise").copied(),
                config.params.get("vibrato_depth").copied(),
            );
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Clarinet",
        aliases: &["ClarinetNode", "BassClarinet"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::ReedWoodwindNode::new(
                sample_rate,
                summoner_dsp::ReedInstrument::Clarinet,
            );
            node.apply_config_params(
                config
                    .params
                    .get("pressure")
                    .or_else(|| config.params.get("blowing_pressure"))
                    .copied(),
                config.params.get("reed_stiffness").copied(),
                config.params.get("breath_noise").copied(),
                config.params.get("vibrato_depth").copied(),
            );
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Saxophone",
        aliases: &["SaxophoneNode", "AltoSax", "TenorSax"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::ReedWoodwindNode::new(
                sample_rate,
                summoner_dsp::ReedInstrument::Saxophone,
            );
            node.apply_config_params(
                config
                    .params
                    .get("pressure")
                    .or_else(|| config.params.get("blowing_pressure"))
                    .copied(),
                config.params.get("reed_stiffness").copied(),
                config.params.get("breath_noise").copied(),
                config.params.get("vibrato_depth").copied(),
            );
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Oboe",
        aliases: &["OboeNode", "EnglishHorn"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::ReedWoodwindNode::new(
                sample_rate,
                summoner_dsp::ReedInstrument::Oboe,
            );
            node.apply_config_params(
                config
                    .params
                    .get("pressure")
                    .or_else(|| config.params.get("blowing_pressure"))
                    .copied(),
                config.params.get("reed_stiffness").copied(),
                config.params.get("breath_noise").copied(),
                config.params.get("vibrato_depth").copied(),
            );
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Bassoon",
        aliases: &["BassoonNode", "Contrabassoon"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::ReedWoodwindNode::new(
                sample_rate,
                summoner_dsp::ReedInstrument::Bassoon,
            );
            node.apply_config_params(
                config
                    .params
                    .get("pressure")
                    .or_else(|| config.params.get("blowing_pressure"))
                    .copied(),
                config.params.get("reed_stiffness").copied(),
                config.params.get("breath_noise").copied(),
                config.params.get("vibrato_depth").copied(),
            );
            Box::new(node)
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
            let speed = config
                .params
                .get("correction_speed")
                .or_else(|| config.params.get("speed"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.8);
            let formant = config
                .params
                .get("formant_shift")
                .or_else(|| config.params.get("formant"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(1.0);
            Box::new(
                summoner_dsp::ai_mixing::VocalPitchFormantCorrectorNode::new(
                    vec![261.63, 293.66, 329.63, 349.23, 392.00, 440.00, 493.88],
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
            let p = &config.params;
            let freq = p
                .get("notch_frequency_hz")
                .or_else(|| p.get("freq"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(1000.0);
            let max_cut = p
                .get("max_cut_db")
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(-6.0);
            let thresh = p
                .get("sidechain_threshold")
                .or_else(|| p.get("threshold"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.25);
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
        create: |config, sample_rate| {
            let mut art_cfg = summoner_dsp::spectrogram_art::SpectrogramArtConfig::default();
            if let Some(&v) = config
                .params
                .get("min_freq_hz")
                .or_else(|| config.params.get("min_freq"))
                .filter(|v| v.is_finite())
            {
                art_cfg.min_freq_hz = v.clamp(20.0, 2000.0);
            }
            if let Some(&v) = config
                .params
                .get("max_freq_hz")
                .or_else(|| config.params.get("max_freq"))
                .filter(|v| v.is_finite())
            {
                art_cfg.max_freq_hz = v.clamp(200.0, 20000.0);
            }
            let image = summoner_dsp::spectrogram_art::SpectrogramImage::default_watermark(32, 16);
            let mut node =
                summoner_dsp::spectrogram_art::SpectrogramArtNode::new_midi(art_cfg, image);
            if let Some(&v) = config.params.get("pitch_scale").filter(|v| v.is_finite()) {
                let ctx = summoner_core::node::ProcessContext::new(sample_rate, 120.0, 0);
                summoner_core::node::AudioNode::handle_event(
                    &mut node,
                    &summoner_core::node::NodeEvent::SetParam { id: 2, value: v },
                    &ctx,
                );
            }
            Box::new(node)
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
        create: |config, sample_rate| {
            let mut node = summoner_dsp::neuro_synthesis::NeuroFatigueDetector::new(sample_rate);
            if let Some(&v) = config.params.get("fatigue_index").filter(|v| v.is_finite()) {
                node.fatigue_index = v.clamp(0.0, 1.0);
            }
            Box::new(node)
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
        create: |config, _sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::autotune::AutoTuneNode::default();
            if let Some(&v) = p
                .get("correction_speed")
                .or_else(|| p.get("speed"))
                .filter(|v| v.is_finite())
            {
                node.correction_speed = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p
                .get("formant_preservation")
                .or_else(|| p.get("formant"))
                .filter(|v| v.is_finite())
            {
                node.formant_preservation = v >= 0.5;
            }
            if let Some(&v) = p
                .get("mix")
                .or_else(|| p.get("dry_wet"))
                .filter(|v| v.is_finite())
            {
                let ctx = summoner_core::node::ProcessContext::new(_sample_rate, 120.0, 0);
                summoner_core::node::AudioNode::handle_event(
                    &mut node,
                    &summoner_core::node::NodeEvent::SetParam { id: 2, value: v },
                    &ctx,
                );
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "TruePeakLimiter",
        aliases: &[],
        create: |config, _sample_rate| {
            let p = &config.params;
            let threshold_db = p
                .get("threshold_db")
                .or_else(|| p.get("threshold"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(-0.1)
                .clamp(-40.0, 0.0);
            let ceiling_db = p
                .get("ceiling_db")
                .or_else(|| p.get("ceiling"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(-0.1)
                .clamp(-12.0, 0.0);
            let knee_db = p
                .get("knee_db")
                .or_else(|| p.get("knee"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(1.5)
                .clamp(0.0, 12.0);
            let release_ms = p
                .get("release_ms")
                .or_else(|| p.get("release"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(50.0)
                .clamp(5.0, 2000.0);
            let mut node = summoner_dsp::TruePeakLimiter::new(
                threshold_db,
                ceiling_db,
                knee_db,
                release_ms,
                64,
            );
            if let Some(&v) = p.get("isp_protection").or_else(|| p.get("isp")) {
                if v.is_finite() {
                    node.isp_protection = v >= 0.5;
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "ConvolutionReverb",
        aliases: &["ConvolutionReverbNode"],
        create: |config, sample_rate| {
            let params = &config.params;
            let ir = if let Some(buf) = super::sampler_loader::load_single_sample_buffer(config) {
                if !buf.data.is_empty() {
                    let ch = buf.channels.max(1);
                    buf.data.iter().step_by(ch).take(8192).copied().collect()
                } else {
                    summoner_dsp::ConvolutionReverbNode::default_hall_ir(sample_rate)
                }
            } else {
                summoner_dsp::ConvolutionReverbNode::default_hall_ir(sample_rate)
            };
            let mix = params
                .get("mix")
                .or_else(|| params.get("dry_wet"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.3);
            Box::new(summoner_dsp::traits::ProcessorNodeAdapter::new(
                summoner_dsp::ConvolutionReverbNode::new(ir, mix),
            ))
        },
    },
    NodeRegistration {
        canonical: "MultibandDynamicsProcessor",
        aliases: &[],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::MultibandDynamicsProcessor::new(sample_rate as f32);
            if let Some(&v) = p
                .get("master_output_gain_db")
                .or_else(|| p.get("output_gain_db"))
                .or_else(|| p.get("gain"))
            {
                if v.is_finite() {
                    node.master_output_gain_db = v.clamp(-24.0, 24.0);
                }
            }
            if let Some(&v) = p
                .get("master_dry_wet")
                .or_else(|| p.get("mix"))
                .or_else(|| p.get("dry_wet"))
            {
                if v.is_finite() {
                    node.master_dry_wet = v.clamp(0.0, 1.0);
                }
            }
            let fc1 = p
                .get("low_mid_freq")
                .or_else(|| p.get("crossover_0_hz"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(node.crossover.f_c1);
            let fc2 = p
                .get("mid_freq")
                .or_else(|| p.get("crossover_1_hz"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(node.crossover.f_c2);
            let fc3 = p
                .get("mid_high_freq")
                .or_else(|| p.get("crossover_2_hz"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(node.crossover.f_c3);
            node.set_crossover_frequencies(fc1, fc2, fc3, sample_rate as f32);
            for (idx, key) in [
                "low_threshold",
                "low_mid_threshold",
                "high_mid_threshold",
                "high_threshold",
            ]
            .iter()
            .enumerate()
            {
                if let Some(&v) = p.get(*key).filter(|v| v.is_finite()) {
                    node.bands[idx].comp_threshold_db = v.clamp(-60.0, 0.0);
                }
            }
            if let Some(&v) = p
                .get("saturation_drive")
                .or_else(|| p.get("drive"))
                .filter(|v| v.is_finite())
            {
                let drive = v.clamp(0.0, 4.0);
                for b in &mut node.bands {
                    b.saturation_drive = drive;
                }
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "GlitchGate",
        aliases: &[],
        create: |config, _sample_rate| {
            let params = &config.params;
            let rate = params
                .get("rate_hz")
                .or_else(|| params.get("rate"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(4.0);
            let pw = params
                .get("pulse_width")
                .or_else(|| params.get("pw"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.5);
            Box::new(summoner_dsp::traits::ProcessorNodeAdapter::new(
                summoner_dsp::GlitchGate::new(rate, pw),
            ))
        },
    },
    NodeRegistration {
        canonical: "GlitchStutter",
        aliases: &[],
        create: |config, _sample_rate| {
            let p = &config.params;
            let len = p
                .get("stutter_len_frames")
                .or_else(|| p.get("length"))
                .copied()
                .filter(|v| v.is_finite())
                .map(|v| v.round().clamp(64.0, 4095.0) as usize)
                .unwrap_or(512);
            let mut st = summoner_dsp::GlitchStutter::new(len);
            if let Some(&v) = p
                .get("active")
                .or_else(|| p.get("enabled"))
                .filter(|v| v.is_finite())
            {
                st.set_active(v >= 0.5);
            }
            Box::new(summoner_dsp::traits::ProcessorNodeAdapter::new(st))
        },
    },
    NodeRegistration {
        canonical: "GlitchShuffle",
        aliases: &[],
        create: |config, _sample_rate| {
            let amt = config
                .params
                .get("shuffle_amount")
                .or_else(|| config.params.get("amount"))
                .or_else(|| config.params.get("shuffle"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.3);
            Box::new(summoner_dsp::traits::ProcessorNodeAdapter::new(
                summoner_dsp::GlitchShuffle::new(amt),
            ))
        },
    },
    NodeRegistration {
        canonical: "TapeStop",
        aliases: &[],
        create: |config, _sample_rate| {
            let p = &config.params;
            let stop_t = p
                .get("stop_time_sec")
                .or_else(|| p.get("stop_time"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.5);
            let start_t = p
                .get("start_time_sec")
                .or_else(|| p.get("start_time"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.5);
            let mut ts = summoner_dsp::TapeStop::new(stop_t, start_t);
            if let Some(&v) = p
                .get("active")
                .or_else(|| p.get("stop"))
                .or_else(|| p.get("trigger"))
                .filter(|v| v.is_finite())
            {
                ts.trigger_stop(v >= 0.5);
            }
            Box::new(summoner_dsp::traits::ProcessorNodeAdapter::new(ts))
        },
    },
    NodeRegistration {
        canonical: "AudioReverse",
        aliases: &[],
        create: |config, _sample_rate| {
            let block_size = config
                .params
                .get("block_size")
                .copied()
                .filter(|v| v.is_finite())
                .map(|v| v.round().clamp(64.0, 2048.0) as usize)
                .unwrap_or(512);
            Box::new(summoner_dsp::traits::ProcessorNodeAdapter::new(
                summoner_dsp::AudioReverse::new(block_size),
            ))
        },
    },
];
