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
            let sup = params
                .get("suppression_db")
                .or_else(|| params.get("suppression"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(-12.0);
            Box::new(summoner_dsp::RnnoiseNode::new(sup))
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
            let harmonics = params
                .get("harmonic_count")
                .or_else(|| params.get("harmonics"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(32.0) as usize;
            let noise = params
                .get("noise_level")
                .or_else(|| params.get("noise"))
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.05);
            Box::new(summoner_dsp::DdspTimbreTransferNode::new(harmonics, noise))
        },
    },
    NodeRegistration {
        canonical: "VocalHarmonyGeneratorNode",
        aliases: &["VocalHarmonizer"],
        create: |config, _sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::VocalHarmonyGeneratorNode::default();
            if let Some(&v) = p
                .get("harmony_mix")
                .or_else(|| p.get("mix"))
                .filter(|v| v.is_finite())
            {
                node.harmony_mix = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p
                .get("harmony_voices")
                .or_else(|| p.get("voices"))
                .filter(|v| v.is_finite())
            {
                node.harmony_voices = (v.round() as usize).clamp(1, 4);
            }
            for (idx, key) in [(0usize, "interval_1"), (1, "interval_2")] {
                if let Some(&v) = p.get(key).filter(|v| v.is_finite()) {
                    node.voice_intervals[idx] = v.round().clamp(-24.0, 24.0) as i8;
                }
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "NeuralDereverbNode",
        aliases: &["NeuralDereverb"],
        create: |config, _sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::NeuralDereverbNode::new();
            if let Some(&v) = p
                .get("suppression")
                .or_else(|| p.get("amount"))
                .filter(|v| v.is_finite())
            {
                node.suppression = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p
                .get("release")
                .or_else(|| p.get("decay"))
                .filter(|v| v.is_finite())
            {
                node.release = v.clamp(0.90, 0.9995);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "NeuralSuperResolutionNode",
        aliases: &["NeuralSuperResolution"],
        create: |config, _sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::NeuralSuperResolutionNode::new();
            if let Some(&v) = p
                .get("brilliance")
                .or_else(|| p.get("exciter"))
                .filter(|v| v.is_finite())
            {
                node.brilliance = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p
                .get("mix")
                .or_else(|| p.get("dry_wet"))
                .filter(|v| v.is_finite())
            {
                node.mix = v.clamp(0.0, 1.0);
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "SamplerDevice",
        aliases: &[],
        create: |config, sample_rate| {
            let p = &config.params;
            let bank = super::sampler_loader::load_multi_sample_bank(config, sample_rate, false);
            let mut dev = summoner_dsp::SamplerDevice::new(bank);
            if let Some(&v) = p
                .get("filter_cutoff")
                .or_else(|| p.get("cutoff"))
                .filter(|v| v.is_finite())
            {
                dev.macro_view.filter_cutoff.value = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p
                .get("filter_res")
                .or_else(|| p.get("resonance"))
                .filter(|v| v.is_finite())
            {
                dev.macro_view.filter_res.value = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p.get("gain").filter(|v| v.is_finite()) {
                dev.macro_view.gain.value = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p
                .get("attack")
                .or_else(|| p.get("amp_attack"))
                .filter(|v| v.is_finite())
            {
                let c = v.clamp(0.001, 3.0);
                dev.macro_view.amp_attack.value = c;
                dev.amp_env.attack = c;
            }
            if let Some(&v) = p
                .get("release")
                .or_else(|| p.get("amp_release"))
                .filter(|v| v.is_finite())
            {
                let c = v.clamp(0.01, 5.0);
                dev.macro_view.amp_release.value = c;
                dev.amp_env.release = c;
            }
            Box::new(ProcessorNodeAdapter::new(dev))
        },
    },
    NodeRegistration {
        canonical: "MultiSamplerNode",
        aliases: &[],
        create: |config, sample_rate| {
            let bank = super::sampler_loader::load_multi_sample_bank(config, sample_rate, false);
            let mut node = summoner_dsp::sampler::MultiSamplerNode::new(bank);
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
        canonical: "Sf2SoundFont",
        aliases: &["SoundFontNode", "SfzSampler"],
        create: |config, sample_rate| {
            let bank = super::sampler_loader::load_multi_sample_bank(config, sample_rate, true);
            let mut node = summoner_dsp::sampler::MultiSamplerNode::new(bank);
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
            for (k, &v) in &config.params {
                if v.is_finite() {
                    node.set_parameter_by_name(k, v);
                }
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
            if let Some(&speed_val) = params.get("speed").filter(|v| v.is_finite()) {
                let speed = match speed_val.round().clamp(0.0, 2.0) as u8 {
                    0 => summoner_dsp::RotarySpeed::Chorale,
                    1 => summoner_dsp::RotarySpeed::Brake,
                    _ => summoner_dsp::RotarySpeed::Tremolo,
                };
                speaker.set_speed(speed);
            }
            if let Some(&drive) = params
                .get("drive")
                .or_else(|| params.get("drive_saturation_db"))
                .filter(|v| v.is_finite())
            {
                speaker.drive_saturation_db = drive.clamp(0.0, 24.0);
            }
            if let Some(&mix) = params
                .get("mix")
                .or_else(|| params.get("wet_mix"))
                .or_else(|| params.get("dry_wet"))
                .filter(|v| v.is_finite())
            {
                speaker.wet_mix = mix.clamp(0.0, 1.0);
            }
            if let Some(&bal) = params
                .get("horn_drum_balance")
                .or_else(|| params.get("horn_drum_balance_pct"))
                .filter(|v| v.is_finite())
            {
                speaker.horn_drum_balance_pct = bal.clamp(0.0, 100.0);
            }
            if let Some(&spread) = params
                .get("mic_spread_deg")
                .or_else(|| params.get("mic_spread"))
                .filter(|v| v.is_finite())
            {
                speaker.mic_spread_deg = spread.clamp(0.0, 180.0);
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
            let p = &config.params;
            let mut node = summoner_dsp::ConcertGrandPianoNode::new(sample_rate);
            if let Some(&v) = p.get("profile").filter(|v| v.is_finite()) {
                node.piano
                    .set_profile(summoner_dsp::GrandPianoProfile::from_param(v));
            }
            if let Some(&v) = p.get("sustain_pedal").filter(|v| v.is_finite()) {
                node.piano.set_sustain_pedal(v);
            }
            if let Some(&v) = p.get("una_corda_pedal").filter(|v| v.is_finite()) {
                node.piano.set_una_corda_pedal(v);
            }
            if let Some(&v) = p.get("sostenuto_pedal").filter(|v| v.is_finite()) {
                node.piano.set_sostenuto_pedal(v > 0.5);
            }
            if let Some(&v) = p.get("unison_detune_cents").filter(|v| v.is_finite()) {
                node.piano.unison_detune_cents = v.clamp(0.0, 5.0);
            }
            if let Some(&v) = p.get("string_inharmonicity_b").filter(|v| v.is_finite()) {
                node.piano.string_inharmonicity_b = v.clamp(0.000_05, 0.005);
            }
            if let Some(&v) = p
                .get("gain")
                .or_else(|| p.get("master_gain"))
                .filter(|v| v.is_finite())
            {
                node.piano.master_gain = v.clamp(0.0, 2.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "PipeOrgan",
        aliases: &["PipeOrganNode", "PipeOrganModel"],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::PipeOrganNode::new(sample_rate);
            if let Some(&v) = p
                .get("gain")
                .or_else(|| p.get("master_gain"))
                .filter(|v| v.is_finite())
            {
                node.organ.master_gain = v.clamp(0.0, 2.0);
            }
            if let Some(&v) = p.get("cutup_ratio").filter(|v| v.is_finite()) {
                node.organ.cutup_ratio = v.clamp(0.15, 0.50);
            }
            if let Some(&v) = p.get("chiff_duration_ms").filter(|v| v.is_finite()) {
                node.organ.chiff_duration_ms = v.clamp(5.0, 80.0);
            }
            if let Some(&v) = p.get("tracker_speed").filter(|v| v.is_finite()) {
                node.organ.tracker_speed = v.clamp(0.5, 2.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Clavinet",
        aliases: &["ClavinetNode", "ClavinetModel"],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut clav = summoner_dsp::Clavinet::new(sample_rate);
            clav.master_level *= 0.42;
            if let Some(&v) = p
                .get("gain")
                .or_else(|| p.get("master_level"))
                .filter(|v| v.is_finite())
            {
                clav.master_level = v.clamp(0.0, 2.0);
            }
            if let Some(&v) = p
                .get("anvil_hardness")
                .or_else(|| p.get("hardness"))
                .filter(|v| v.is_finite())
            {
                clav.anvil_hardness = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p
                .get("yarn_damping")
                .or_else(|| p.get("damping"))
                .filter(|v| v.is_finite())
            {
                clav.yarn_damping = v.clamp(0.0, 1.0);
                clav.apply_voice_parameters();
            }
            if let Some(&v) = p
                .get("pickup_blend")
                .or_else(|| p.get("blend"))
                .filter(|v| v.is_finite())
            {
                clav.pickup_blend = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p.get("auto_wah_enabled").filter(|v| v.is_finite()) {
                clav.auto_wah.enabled = v >= 0.5;
            }
            if let Some(&v) = p
                .get("auto_wah_mix")
                .or_else(|| p.get("wah_mix"))
                .filter(|v| v.is_finite())
            {
                clav.auto_wah.mix = v.clamp(0.0, 1.0);
            }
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
        create: |config, sample_rate| {
            let p = &config.params;
            let mut hg = summoner_dsp::HurdyGurdy::new_instrument(sample_rate);
            if let Some(&v) = p.get("crank_speed").filter(|v| v.is_finite()) {
                hg.set_crank_speed(v);
            }
            if let Some(&v) = p.get("chien_clearance").filter(|v| v.is_finite()) {
                hg.set_chien_clearance(v);
            }
            if let Some(&v) = p.get("wrist_acceleration").filter(|v| v.is_finite()) {
                hg.set_wrist_acceleration(v);
            }
            Box::new(summoner_dsp::StudioStageNode::new(
                hg,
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
        create: |config, sample_rate| {
            let p = &config.params;
            let mut arm = summoner_dsp::GlassArmonica::new(sample_rate);
            arm.master_gain *= 0.36;
            if let Some(&v) = p.get("spindle_speed").filter(|v| v.is_finite()) {
                arm.set_spindle_speed(v);
            }
            if let Some(&v) = p.get("water_fill").filter(|v| v.is_finite()) {
                arm.set_water_fill(v);
            }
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
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::FreeReedNode::new(sample_rate);
            if let Some(&v) = p
                .get("bellows_pressure")
                .or_else(|| p.get("pressure"))
                .filter(|v| v.is_finite())
            {
                node.free_reed.set_bellows_pressure(v);
            }
            if let Some(&v) = p.get("cassotto_aperture").filter(|v| v.is_finite()) {
                node.free_reed.set_cassotto_aperture(v);
            }
            if let Some(&v) = p.get("musette_detune").filter(|v| v.is_finite()) {
                node.free_reed.set_musette_detune(v);
            }
            if let Some(&v) = p.get("register_mask").filter(|v| v.is_finite()) {
                node.free_reed.set_register_mask(v.max(0.0) as u32);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "VocalTract",
        aliases: &["VocalTractNode"],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::VocalTractNode::new_midi(sample_rate);
            if let Some(&v) = p.get("vowel_preset").filter(|v| v.is_finite()) {
                let preset = match v.round().clamp(0.0, 7.0) as u8 {
                    0 => summoner_dsp::vocal_tract::VowelPreset::A,
                    1 => summoner_dsp::vocal_tract::VowelPreset::E,
                    2 => summoner_dsp::vocal_tract::VowelPreset::I,
                    3 => summoner_dsp::vocal_tract::VowelPreset::O,
                    4 => summoner_dsp::vocal_tract::VowelPreset::U,
                    5 => summoner_dsp::vocal_tract::VowelPreset::Ash,
                    6 => summoner_dsp::vocal_tract::VowelPreset::OpenO,
                    _ => summoner_dsp::vocal_tract::VowelPreset::Schwa,
                };
                node.tract.set_vowel_preset(preset);
            }
            let tp = p
                .get("tongue_position")
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(node.tract.tongue_position);
            let th = p
                .get("tongue_height")
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(node.tract.tongue_height);
            if p.contains_key("tongue_position") || p.contains_key("tongue_height") {
                node.tract.update_tongue_articulation(tp, th);
            }
            if let Some(&v) = p.get("velum_opening").filter(|v| v.is_finite()) {
                node.tract.set_velum_opening(v);
            }
            if let Some(&v) = p.get("lip_opening").filter(|v| v.is_finite()) {
                node.tract.set_lip_opening(v);
            }
            if let Some(&v) = p
                .get("gain")
                .or_else(|| p.get("master_gain"))
                .filter(|v| v.is_finite())
            {
                node.tract.master_gain = v.clamp(0.0, 3.0);
            }
            Box::new(node)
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
        create: |config, sample_rate| {
            let mut node = summoner_dsp::WaveguideMeshNode::new(sample_rate);
            if let Some(&v) = config.params.get("courant").filter(|v| v.is_finite()) {
                node.mesh.courant = v.clamp(0.10, 0.68);
            }
            if let Some(&v) = config.params.get("damping").filter(|v| v.is_finite()) {
                node.mesh.damping = v.clamp(0.90, 0.9999);
            }
            if let Some(&v) = config.params.get("material").filter(|v| v.is_finite()) {
                let mat = match v.round() as i32 {
                    0 => summoner_dsp::MeshMaterialProfile::Membrane,
                    1 => summoner_dsp::MeshMaterialProfile::Plate,
                    _ => summoner_dsp::MeshMaterialProfile::AcousticBar,
                };
                node.mesh.set_material(mat);
            }
            Box::new(node)
        },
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
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::GlottalPulseNode::new_instrument(sample_rate);
            if let Some(&v) = p.get("open_quotient").filter(|v| v.is_finite()) {
                node.pulse.open_quotient = v.clamp(0.2, 0.9);
            }
            if let Some(&v) = p.get("speed_quotient").filter(|v| v.is_finite()) {
                node.pulse.speed_quotient = v.clamp(0.5, 4.0);
            }
            if let Some(&v) = p.get("voicing_amplitude").filter(|v| v.is_finite()) {
                node.pulse.voicing_amplitude = v.clamp(0.0, 1.5);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "PercussionMembrane",
        aliases: &["PercussionMembraneNode"],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut mem =
                summoner_dsp::percussion_membrane::PercussionMembraneNode::new(sample_rate);
            mem.output_gain = 1.6;
            if let Some(&v) = p.get("profile").filter(|v| v.is_finite()) {
                mem.membrane.set_instrument(
                    summoner_dsp::percussion_membrane::MembraneInstrumentProfile::from_param(v),
                );
            }
            if let Some(&v) = p.get("radial_position").filter(|v| v.is_finite()) {
                mem.membrane.set_radial_position(v.clamp(0.0, 1.0));
            }
            if let Some(&v) = p.get("air_cavity_depth").filter(|v| v.is_finite()) {
                mem.membrane.air_cavity_depth = v.clamp(0.0, 1.0);
                mem.membrane.recalculate_modes();
            }
            if let Some(&v) = p.get("tension_pitch_drop").filter(|v| v.is_finite()) {
                mem.membrane.tension_pitch_drop = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p
                .get("gain")
                .or_else(|| p.get("output_gain"))
                .filter(|v| v.is_finite())
            {
                mem.output_gain = v.clamp(0.0, 5.0);
            }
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
            if let Some(&v) = config
                .params
                .get("wet_mix")
                .or_else(|| config.params.get("mix"))
                .or_else(|| config.params.get("dry_wet"))
            {
                if v.is_finite() {
                    node.plate.wet_mix = v.clamp(0.0, 1.0);
                }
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
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node =
                summoner_dsp::idiophone_resonator::StruckIdiophoneResonatorNode::new(sample_rate);
            if let Some(&v) = p.get("profile").filter(|v| v.is_finite()) {
                node.resonator.set_instrument(
                    summoner_dsp::idiophone_resonator::IdiophoneInstrumentProfile::from_param(v),
                );
            }
            if let Some(&v) = p.get("tube_mix").filter(|v| v.is_finite()) {
                node.resonator.tube_mix = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p.get("tremolo_depth").filter(|v| v.is_finite()) {
                node.resonator.tremolo_depth = v.clamp(0.0, 1.0);
                node.resonator.tremolo_enabled = node.resonator.tremolo_depth > 0.01;
            }
            if let Some(&v) = p.get("tremolo_rate_hz").filter(|v| v.is_finite()) {
                node.resonator.tremolo_rate_hz = v.clamp(0.2, 20.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "ModalSynthesis",
        aliases: &["ModalSynthesisNode"],
        create: |config, sample_rate| {
            let p = &config.params;
            let mut node = summoner_dsp::ModalSynthesisNode::new(sample_rate);
            if let Some(&v) = p.get("strike_position").filter(|v| v.is_finite()) {
                node.engine.strike_position = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p.get("mallet_hardness").filter(|v| v.is_finite()) {
                node.engine.mallet_hardness = v.clamp(0.0, 1.0);
            }
            if let Some(&v) = p.get("bow_pressure").filter(|v| v.is_finite()) {
                node.engine.bow_pressure = v.clamp(0.0, 1.0);
            }
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "DailySubtractiveSynth",
        aliases: &[],
        create: |config, _sample_rate| {
            let mut node = summoner_dsp::DailySubtractiveSynth::new();
            let p = &config.params;
            for (idx, keys) in [
                (0, ["filter_norm", "cutoff"].as_slice()),
                (1, ["res_norm", "resonance"].as_slice()),
                (2, ["drive_norm", "drive"].as_slice()),
                (3, ["sub_level"].as_slice()),
                (4, ["filter_env"].as_slice()),
                (5, ["lfo_wobble"].as_slice()),
                (6, ["attack_norm", "attack"].as_slice()),
                (7, ["release_norm", "release"].as_slice()),
            ] {
                if let Some(&v) = keys
                    .iter()
                    .find_map(|k| p.get(*k))
                    .filter(|v| v.is_finite())
                {
                    node.macros.set_macro(idx, v.clamp(0.0, 1.0));
                }
            }
            node.sync_dsp_parameters();
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "DailyWavetableSynth",
        aliases: &[],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::DailyWavetableSynth::new(sample_rate);
            let p = &config.params;
            for (idx, keys) in [
                (0, ["table_pos"].as_slice()),
                (1, ["morph"].as_slice()),
                (2, ["filter_norm", "cutoff"].as_slice()),
                (3, ["res_norm", "resonance"].as_slice()),
                (4, ["detune_spread"].as_slice()),
                (5, ["drive_norm", "drive"].as_slice()),
                (6, ["attack_norm", "attack"].as_slice()),
                (7, ["release_norm", "release"].as_slice()),
            ] {
                if let Some(&v) = keys
                    .iter()
                    .find_map(|k| p.get(*k))
                    .filter(|v| v.is_finite())
                {
                    node.macros.set_macro(idx, v.clamp(0.0, 1.0));
                }
            }
            node.sync_dsp_parameters();
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "DailyFmSynth",
        aliases: &[],
        create: |config, _sample_rate| {
            let mut node = summoner_dsp::DailyFmSynth::new();
            let p = &config.params;
            for (idx, keys) in [
                (0, ["fm_depth"].as_slice()),
                (1, ["harmonic_ratio"].as_slice()),
                (2, ["op2_level"].as_slice()),
                (3, ["op3_level"].as_slice()),
                (4, ["feedback"].as_slice()),
                (5, ["brightness"].as_slice()),
                (6, ["decay_norm", "decay"].as_slice()),
                (7, ["release_norm", "release"].as_slice()),
            ] {
                if let Some(&v) = keys
                    .iter()
                    .find_map(|k| p.get(*k))
                    .filter(|v| v.is_finite())
                {
                    node.macros.set_macro(idx, v.clamp(0.0, 1.0));
                }
            }
            node.sync_dsp_parameters();
            Box::new(ProcessorNodeAdapter::new(node))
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
        create: |config, sample_rate| {
            let bank = super::sampler_loader::load_multi_sample_bank(config, sample_rate, false);
            let mut node = summoner_dsp::DailySampler::new(bank);
            let p = &config.params;
            for (idx, keys) in [
                (0, ["filter_cutoff", "cutoff"].as_slice()),
                (1, ["filter_res", "resonance"].as_slice()),
                (2, ["tune"].as_slice()),
                (3, ["drive_norm", "drive"].as_slice()),
                (4, ["attack_norm", "attack"].as_slice()),
                (5, ["decay_norm", "decay"].as_slice()),
                (6, ["release_norm", "release"].as_slice()),
                (7, ["volume", "gain"].as_slice()),
            ] {
                if let Some(&v) = keys
                    .iter()
                    .find_map(|k| p.get(*k))
                    .filter(|v| v.is_finite())
                {
                    node.macros.set_macro(idx, v.clamp(0.0, 1.0));
                }
            }
            node.sync_dsp_parameters();
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "StreamingSamplerNode",
        aliases: &[],
        create: |config, sample_rate| {
            let bank = super::sampler_loader::load_streaming_bank(config, sample_rate);
            let mut node = summoner_dsp::StreamingSamplerNode::new(std::sync::Arc::new(bank));
            if let Some(&v) = config
                .params
                .get("gain")
                .or_else(|| config.params.get("master_gain"))
                .filter(|v| v.is_finite())
            {
                node.master_gain = v.clamp(0.0, 2.0);
            }
            if let Some(&v) = config
                .params
                .get("release")
                .or_else(|| config.params.get("release_sec"))
                .filter(|v| v.is_finite())
            {
                node.release_sec = v.clamp(0.002, 4.0);
            }
            Box::new(ProcessorNodeAdapter::new(node))
        },
    },
    NodeRegistration {
        canonical: "GranularCloudNode",
        aliases: &[],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::GranularCloudNode::new_with_fallback(sample_rate);
            if let Some(buf) = super::sampler_loader::load_single_sample_buffer(config) {
                node.load_sample_buffer(buf);
            }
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
];
