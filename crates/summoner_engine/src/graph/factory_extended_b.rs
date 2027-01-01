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

fn apply_reed_params(
    node: &mut summoner_dsp::ReedWoodwindNode,
    params: &std::collections::HashMap<String, f32>,
) {
    node.apply_config_params(
        params
            .get("pressure")
            .or_else(|| params.get("blowing_pressure"))
            .copied(),
        params.get("reed_stiffness").copied(),
        params.get("breath_noise").copied(),
        params.get("vibrato_depth").copied(),
    );
    node.apply_extended_params(
        params
            .get("key_click")
            .or_else(|| params.get("click"))
            .copied(),
        params
            .get("register_vent")
            .or_else(|| params.get("register"))
            .or_else(|| params.get("overblow"))
            .copied(),
        params.get("subtone").copied(),
    );
}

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
            apply_reed_params(&mut node, &config.params);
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
            apply_reed_params(&mut node, &config.params);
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
            apply_reed_params(&mut node, &config.params);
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
            apply_reed_params(&mut node, &config.params);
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
            apply_reed_params(&mut node, &config.params);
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
];
