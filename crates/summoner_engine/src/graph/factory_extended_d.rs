// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Extended `NodeFactory` registrations (part D) split from `factory_extended_b.rs`.

use super::factory::NodeRegistration;

pub static EXTENDED_NODE_REGISTRY_D: &[NodeRegistration] = &[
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
