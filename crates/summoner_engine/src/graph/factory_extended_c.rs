// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Extended `NodeFactory` registrations (part C) split from `factory.rs` and `factory_extended.rs`.

use super::factory::NodeRegistration;
use super::factory_extended::apply_brass_params;
use summoner_dsp::traits::ProcessorNodeAdapter;
use summoner_dsp::{DistortionNode, DistortionType};

fn apply_plucked_params(
    node: &mut summoner_dsp::CommutedPluckedStringNode,
    params: &std::collections::HashMap<String, f32>,
) {
    if let Some(&v) = params.get("pluck_position").filter(|v| v.is_finite()) {
        node.plucked_string.set_pluck_position(v.clamp(0.05, 0.5));
    }
    if let Some(&v) = params.get("palm_mute").filter(|v| v.is_finite()) {
        node.plucked_string.set_palm_mute(v.clamp(0.0, 1.0));
    }
    if let Some(&v) = params.get("string_stiffness").filter(|v| v.is_finite()) {
        node.plucked_string.set_string_stiffness(v.clamp(0.0, 1.0));
    }
    if let Some(&v) = params.get("fret_buzz").filter(|v| v.is_finite()) {
        node.plucked_string.set_fret_buzz(v);
    }
    if let Some(&v) = params.get("sympathetic_mix").filter(|v| v.is_finite()) {
        node.plucked_string.set_sympathetic_mix(v);
    }
    if let Some(&v) = params.get("soundboard_mix").filter(|v| v.is_finite()) {
        node.plucked_string.set_soundboard_mix(v);
    }
}

fn apply_idiophone_params(
    node: &mut summoner_dsp::idiophone_resonator::StruckIdiophoneResonatorNode,
    params: &std::collections::HashMap<String, f32>,
) {
    if let Some(&v) = params.get("profile").filter(|v| v.is_finite()) {
        node.resonator.set_instrument(
            summoner_dsp::idiophone_resonator::IdiophoneInstrumentProfile::from_param(v),
        );
    }
    if let Some(&v) = params.get("tube_mix").filter(|v| v.is_finite()) {
        node.resonator.tube_mix = v.clamp(0.0, 1.0);
    }
    if let Some(&v) = params.get("tremolo_depth").filter(|v| v.is_finite()) {
        node.resonator.tremolo_depth = v.clamp(0.0, 1.0);
        node.resonator.tremolo_enabled = node.resonator.tremolo_depth > 0.01;
    }
    if let Some(&v) = params.get("tremolo_rate_hz").filter(|v| v.is_finite()) {
        node.resonator.tremolo_rate_hz = v.clamp(0.2, 20.0);
    }
    if let Some(&v) = params.get("mallet_hardness").filter(|v| v.is_finite()) {
        node.mallet_hardness = v.clamp(0.0, 1.0);
    }
    if let Some(&v) = params.get("strike_position").filter(|v| v.is_finite()) {
        node.strike_position = v.clamp(0.05, 0.50);
    }
    if let Some(&v) = params.get("sustain_pedal").filter(|v| v.is_finite()) {
        node.sustain_pedal = v.clamp(0.0, 1.0);
    }
}

fn apply_woodwind_jet_params(
    node: &mut summoner_dsp::WoodwindJetNode,
    params: &std::collections::HashMap<String, f32>,
) {
    use summoner_core::node::{AudioNode, NodeEvent, ProcessContext};
    let dummy_ctx = ProcessContext::new(48_000, 120.0, 0);
    if let Some(&v) = params
        .get("blowing_pressure")
        .or_else(|| params.get("pressure"))
        .filter(|v| v.is_finite())
    {
        node.woodwind.set_blowing_pressure(v.clamp(0.0, 4.0));
    }
    if let Some(&v) = params.get("breath_noise").filter(|v| v.is_finite()) {
        node.handle_event(&NodeEvent::SetParam { id: 2, value: v }, &dummy_ctx);
    }
    if let Some(&v) = params.get("vibrato_depth").filter(|v| v.is_finite()) {
        node.woodwind.vibrato_depth = v.clamp(0.0, 1.0);
    }
    if let Some(&v) = params.get("flutter_rate_hz").filter(|v| v.is_finite()) {
        node.woodwind.flutter_rate_hz = v.clamp(0.0, 40.0);
    }
    if let Some(&v) = params
        .get("overblow")
        .or_else(|| params.get("register"))
        .filter(|v| v.is_finite())
    {
        node.overblow = v.clamp(0.0, 1.0);
    }
    if let Some(&v) = params
        .get("breath_tilt")
        .or_else(|| params.get("tilt"))
        .filter(|v| v.is_finite())
    {
        node.breath_tilt = v.clamp(-1.0, 1.0);
    }
}

pub static EXTENDED_NODE_REGISTRY_C: &[NodeRegistration] = &[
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
            apply_brass_params(&mut node, &config.params);
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Trumpet",
        aliases: &["SoloTrumpet"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::WaveguideBrassNode::new_with_instrument(
                sample_rate,
                summoner_dsp::waveguide_brass::BrassInstrumentType::Trumpet,
            );
            apply_brass_params(&mut node, &config.params);
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "FrenchHorn",
        aliases: &["Horn"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::WaveguideBrassNode::new_with_instrument(
                sample_rate,
                summoner_dsp::waveguide_brass::BrassInstrumentType::FrenchHorn,
            );
            apply_brass_params(&mut node, &config.params);
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Trombone",
        aliases: &["TenorTrombone"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::WaveguideBrassNode::new_with_instrument(
                sample_rate,
                summoner_dsp::waveguide_brass::BrassInstrumentType::Trombone,
            );
            apply_brass_params(&mut node, &config.params);
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Tuba",
        aliases: &["BassTuba"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::WaveguideBrassNode::new_with_instrument(
                sample_rate,
                summoner_dsp::waveguide_brass::BrassInstrumentType::Tuba,
            );
            apply_brass_params(&mut node, &config.params);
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
            apply_woodwind_jet_params(&mut node, &config.params);
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Flute",
        aliases: &["FluteNode", "ConcertFlute"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::WoodwindJetNode::new_midi_with_profile(
                sample_rate,
                summoner_dsp::woodwind_jet::WoodwindInstrumentProfile::FluteC,
            );
            apply_woodwind_jet_params(&mut node, &config.params);
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Recorder",
        aliases: &["RecorderNode", "BaroqueRecorder"],
        create: |config, sample_rate| {
            let mut node = summoner_dsp::WoodwindJetNode::new_midi_with_profile(
                sample_rate,
                summoner_dsp::woodwind_jet::WoodwindInstrumentProfile::RecorderAlto,
            );
            apply_woodwind_jet_params(&mut node, &config.params);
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
            apply_plucked_params(&mut node, &config.params);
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
            apply_plucked_params(&mut node, &config.params);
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
            apply_plucked_params(&mut node, &config.params);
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
            apply_plucked_params(&mut node, &config.params);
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
            let mut node =
                summoner_dsp::idiophone_resonator::StruckIdiophoneResonatorNode::new(sample_rate);
            apply_idiophone_params(&mut node, &config.params);
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Marimba",
        aliases: &["MarimbaNode"],
        create: |config, sample_rate| {
            let mut node =
                summoner_dsp::idiophone_resonator::StruckIdiophoneResonatorNode::new_with_profile(
                    sample_rate,
                    summoner_dsp::idiophone_resonator::IdiophoneInstrumentProfile::MarimbaWood,
                );
            apply_idiophone_params(&mut node, &config.params);
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Vibraphone",
        aliases: &["VibraphoneNode"],
        create: |config, sample_rate| {
            let mut node =
                summoner_dsp::idiophone_resonator::StruckIdiophoneResonatorNode::new_with_profile(
                    sample_rate,
                    summoner_dsp::idiophone_resonator::IdiophoneInstrumentProfile::VibraphoneAluminum,
                );
            apply_idiophone_params(&mut node, &config.params);
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Xylophone",
        aliases: &["XylophoneNode"],
        create: |config, sample_rate| {
            let mut node =
                summoner_dsp::idiophone_resonator::StruckIdiophoneResonatorNode::new_with_profile(
                    sample_rate,
                    summoner_dsp::idiophone_resonator::IdiophoneInstrumentProfile::XylophoneRosewood,
                );
            apply_idiophone_params(&mut node, &config.params);
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Glockenspiel",
        aliases: &["GlockenspielNode"],
        create: |config, sample_rate| {
            let mut node =
                summoner_dsp::idiophone_resonator::StruckIdiophoneResonatorNode::new_with_profile(
                    sample_rate,
                    summoner_dsp::idiophone_resonator::IdiophoneInstrumentProfile::GlockenspielBell,
                );
            apply_idiophone_params(&mut node, &config.params);
            Box::new(node)
        },
    },
    NodeRegistration {
        canonical: "Kalimba",
        aliases: &["KalimbaNode", "Mbira"],
        create: |config, sample_rate| {
            let mut node =
                summoner_dsp::idiophone_resonator::StruckIdiophoneResonatorNode::new_with_profile(
                    sample_rate,
                    summoner_dsp::idiophone_resonator::IdiophoneInstrumentProfile::KalimbaMbira,
                );
            apply_idiophone_params(&mut node, &config.params);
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
