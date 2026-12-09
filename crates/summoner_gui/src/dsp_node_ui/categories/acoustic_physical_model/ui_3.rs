// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "WindchestTracker" => Box::new(
            GenericDspNodeUi::new("WindchestTracker", "Pipe Organ Windchest Aerodynamics & Dynamic Air Reservoir", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("windchest_pallet_system", "Windchest Pallet Chest Valve Action Archetype", 0.0, 3.0, 0.0, "pallet", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("nominal_static_pressure_mmh2o", "Nominal Static Reservoir Wind Pressure", 40.0, 160.0, 75.0, "mmH2O", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bellows_compliance_sag_factor", "Bellows Elastic Compliance Wind Sag Ratio", 0.001, 0.05, 0.015, "sag", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("blower_replenishment_rate_sec", "Motor Blower Airflow Recovery Time Constant", 0.01, 0.50, 0.08, "sec", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pneumatic_tremulant_rate_hz", "Pneumatic Tremulant Air Modulation Speed", 2.0, 10.0, 5.5, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_pneumatic_tremulant_pulsing", "Engage Pneumatic Bellows Tremulant Beating", false, (14, 165, 233)))
        ),
        "CassottoChamberShutter" => Box::new(
            GenericDspNodeUi::new("CassottoChamberShutter", "Acoustic Cassotto Wooden Tone Chamber & Shutter Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("cassotto_wood_chamber_profile", "Cassotto Resonator Chamber Wood Material", 0.0, 3.0, 0.0, "wood", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cassotto_direct_blend_ratio", "Cassotto Chamber vs Direct Open Reed Mix", 0.0, 1.0, 0.65, "mix", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("acoustic_lowpass_cutoff_hz", "Chamber Wooden Baffle High-Frequency Cutoff", 1000.0, 12000.0, 2600.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chamber_formant_q_factor", "Cassotto Cavity Formant Resonance Sharpness", 0.5, 8.0, 3.5, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("soundbox_swelled_air_radiation", "Accordion Soundbox Enclosure Air Radiation", 0.1, 2.0, 1.0, "rad", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_mechanical_shutter_aperture", "Enable Swell Shutter Mechanical Aperture", true, (14, 165, 233)))
        ),
        "GrandPianoProfile" => Box::new(
            GenericDspNodeUi::new("GrandPianoProfile", "Concert Grand Piano Acoustic Geometry & Voicing Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("profile_preset", "Grand Piano Profile Preset", 0.0, 5.0, 0.0, "preset", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bridge_impedance", "Soundboard Bridge Wave Impedance Zb", 100.0, 1000.0, 420.0, "kg/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_bleed", "Duplex Sympathetic Coupling Bleed", 0.0, 1.0, 0.35, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("string_inharmonicity_b", "String Stiffness Inharmonicity Factor B", 0.00001, 0.001, 0.00018, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("una_corda_shift", "Una Corda Soft Pedal Keyboard Shift", 0.0, 1.0, 0.0, "pos", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("damper_lift", "Continuous Damper Felt Lift Position", 0.0, 1.0, 0.0, "pos", (52, 211, 153)))
        ),
        "JawariProfile" => Box::new(
            GenericDspNodeUi::new("JawariProfile", "Indian Sitar & Veena Dynamic Obstacle Jawari Bridge Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("jawari_profile", "Jawari Obstacle Profile Model", 0.0, 5.0, 0.0, "profile", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("clearance_gap_mm", "Bridge Apex String Clearance Gap h0", 0.01, 1.50, 0.18, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("curvature_c", "Bridge Curvature Contour Factor c", 20.0, 300.0, 120.0, "1/m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("contact_stiffness_k", "Obstacle Unilateral Contact Stiffness Kc", 1.0e6, 1.0e8, 4.5e7, "N/m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("jiva_thread_pos", "Jiva Fine Cotton Thread Tuning Position", 0.0, 1.0, 0.45, "pos", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("jiva_damping", "Jiva Cotton Damping Dissipation mu", 0.05, 0.90, 0.35, "mu", (52, 211, 153)))
        ),
        "ModalExcitationType" => Box::new(
            GenericDspNodeUi::new("ModalExcitationType", "Physical Resonator Modal Excitation Mechanism", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("excitation_mode", "Modal Excitation Mechanism Mode", 0.0, 2.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_position", "Resonator Strike / Bow Contact Position", 0.01, 0.99, 0.35, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mallet_hardness", "Percussive Mallet Tip Elastic Hardness", 0.05, 1.0, 0.60, "hardness", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bow_pressure", "Continuous Bowing Normal Force Pressure", 0.0, 2.0, 0.50, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bow_velocity", "Continuous Bowing Relative Surface Velocity", 0.0, 1.5, 0.40, "m/s", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("mode_count", "Active Resonant Modes Count", 1.0, 32.0, 8.0, "modes", (52, 211, 153)))
        ),
        "BowedInstrument" => Box::new(
            GenericDspNodeUi::new("BowedInstrument", "Physical Bowed String Instrument Geometry & Body Voicing", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("instrument_mode", "Bowed String Physical Resonator Mode", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("body_scaling", "Acoustic Cavity Geometry Scale Multiplier", 0.5, 2.5, 1.0, "x", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soundpost_coupling", "Soundpost Transverse Mechanical Coupling", 0.0, 1.0, 0.85, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("f_hole_radiation", "F-Hole Air Cavity Acoustic Radiation Ratio", 0.0, 1.0, 0.72, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wolf_tone_damping", "Main Body Resonance Wolf-Tone Suppressor", 0.0, 1.0, 0.45, "ratio", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("wood_plate_varnish", "Acoustic Varnish High-Frequency Loss Damping", 0.0, 1.0, 0.60, "ratio", (52, 211, 153)))
        ),
        "ExcitationType" => Box::new(
            GenericDspNodeUi::new("ExcitationType", "Acoustic String Strike, Pluck & Slap Excitation Dynamics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("excitation_mode", "Physical String Excitation Interaction Mode", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_hardness", "Exciter Surface Dynamic Hardness", 0.01, 1.0, 0.65, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("contact_duration_ms", "Mechanical Contact Time Duration in Milliseconds", 0.1, 30.0, 2.5, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("flesh_damping_ratio", "Fingertip Flesh Viscoelastic Absorption", 0.0, 1.0, 0.35, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("strike_position_ratio", "Normalized String Length Excitation Position", 0.01, 0.5, 0.12, "pos", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("fret_buzz_threshold", "Non-linear Fretboard Collision Buzz Threshold", 0.0, 1.0, 0.15, "thresh", (52, 211, 153)))
        ),
        "HornFlarePreset" => Box::new(
            GenericDspNodeUi::new("HornFlarePreset", "Brass Waveguide Horn Flare Acoustic Impedance Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("flare_preset", "Brass Bell Flare Physical Profile", 0.0, 3.0, 0.0, "preset", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("cutoff_freq_hz", "High-Pass Bell Radiation Cutoff Frequency", 100.0, 3000.0, 1200.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bell_radius_cm", "Bell Flare Termination Physical Radius", 2.0, 45.0, 12.5, "cm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("radiation_resistance", "Acoustic Radiation Impedance Scaling", 0.1, 2.0, 1.0, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("reflection_coefficient", "Bore Return Wave Reflection Amplitude", 0.0, 1.0, 0.68, "ratio", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("flare_curvature", "Bessel / Exponential Flare Curvature Exponent", 0.1, 5.0, 1.8, "exp", (52, 211, 153)))
        ),
        "HornMuteType" => Box::new(
            GenericDspNodeUi::new("HornMuteType", "Acoustic Brass Instrument Bell Mute Characteristic", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mute_mode", "Acoustic Brass Mute Insertion Mode", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stem_insertion_depth", "Harmon Mute Extendable Stem Extension Depth", 0.0, 1.0, 0.5, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("cavity_resonance_hz", "Internal Mute Cavity Helmholtz Center Frequency", 500.0, 6000.0, 2100.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("low_cut_attenuation_db", "Low-Frequency Shelf Attenuation Depth", 0.0, 36.0, 12.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("nasal_formant_boost_db", "Nasal Resonant Peak Gain Amplification", 0.0, 18.0, 6.5, "dB", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("plunger_hand_cover", "Dynamic Wah-Wah Plunger Hand Aperture", 0.0, 1.0, 0.0, "ratio", (52, 211, 153)))
        ),
        "MeshBoundaryType" => Box::new(
            GenericDspNodeUi::new("MeshBoundaryType", "2D/3D Waveguide Resonator Mesh Boundary Physics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("boundary_mode", "Resonator Mesh Edge Termination Boundary", 0.0, 2.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("reflection_loss_db", "Per-Reflection High-Frequency Energy Loss", 0.0, 12.0, 0.8, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dispersion_factor", "Phase Velocity Frequency Dispersion Factor", 0.0, 1.0, 0.35, "disp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("boundary_stiffness", "Rim Clamp Mechanical Elastic Stiffness", 0.1, 10.0, 1.5, "N/m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("phase_inversion", "Invert Wave Phase on Outer Perimeter Reflection", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("corner_damping", "Mesh Corner Dispersion Damping Coefficient", 0.0, 1.0, 0.22, "ratio", (52, 211, 153)))
        ),
        "RagaScale" => Box::new(
            GenericDspNodeUi::new("RagaScale", "North Indian Classical Raga Sympathetic Tuning & Microtonal Shruti Matrix", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("raga_selection", "Indian Classical Raga Modal Tuning", 0.0, 4.0, 0.0, "raga", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("tonic_root_hz", "Sa Fundamental Drone Reference Frequency", 65.4, 523.25, 138.59, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("meend_portamento_ms", "Continuous Meend Glissando Glide Time", 10.0, 1200.0, 280.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("andolan_oscillation_cents", "Slow Andolan Pitch Oscillation Depth", 0.0, 80.0, 22.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vadi_emphasis", "Sonant Vadi Note Harmonic Amplitude Weight", 1.0, 3.0, 1.8, "gain", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_sustain_sec", "Taraf Sympathetic String Ring Sustain", 0.5, 15.0, 6.5, "s", (52, 211, 153)))
        ),
        "RosinType" => Box::new(
            GenericDspNodeUi::new("RosinType", "Bowed String Stick-Slip Rosin Friction Formulation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("rosin_formula", "Bow Hair Rosin Chemical Formulation", 0.0, 3.0, 0.0, "form", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("static_friction_coeff", "Static Stick-Phase Friction Coefficient", 0.2, 2.0, 0.85, "mu", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dynamic_friction_coeff", "Dynamic Slip-Phase Kinetic Friction Coefficient", 0.05, 0.8, 0.25, "mu", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("thermal_melting_point_c", "Rosin Friction-Induced Thermal Melting Temperature", 40.0, 90.0, 62.0, "C", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tackiness_adhesion", "Residual Rosin Tackiness Adhesion Strength", 0.0, 1.0, 0.60, "ratio", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("slip_velocity_threshold", "Kinetic Slip Transition Velocity Threshold", 0.01, 2.0, 0.35, "m/s", (52, 211, 153)))
        ),
        "AeroacousticWhistleExciter" => Box::new(
            GenericDspNodeUi::new("AeroacousticWhistleExciter", "Vortex Shedding Acoustic Jet & Labium Whistle Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("blowing_jet_velocity_ms", "Air Jet Stream Velocity", 5.0, 80.0, 28.0, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jet_channel_length_mm", "Windway Flue Channel Length", 5.0, 50.0, 18.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("labium_wedge_angle_deg", "Labium Splitting Wedge Angle", 15.0, 60.0, 32.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("turbulent_vortex_noise_ratio", "Hydrodynamic Turbulent Noise", 0.0, 1.0, 0.18, "noise", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonant_cavity_feedback", "Acoustic Bore Pressure Feedback", 0.0, 1.0, 0.72, "fb", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("breath_jitter_vibrato_depth", "Player Breath Pressure Tremor", 0.0, 1.0, 0.08, "jit", (14, 165, 233)))
        ),
        "AcousticStringSympatheticResonator" => Box::new(
            GenericDspNodeUi::new("AcousticStringSympatheticResonator", "12-String Sympathetic Resonance & Soundboard Coupling Bank", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("sympathetic_coupling_amount", "Bridge Mechanical Sympathetic Admittance", 0.0, 1.0, 0.45, "coup", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("string_bank_tuning_profile", "Sympathetic Open String Tuning", 0.0, 3.0, 0.0, "tune", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bridge_mechanical_impedance", "Soundboard Acoustic Bridge Impedance", 0.1, 5.0, 1.8, "imp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("string_decay_damping_time_s", "Sympathetic String Resonance Decay", 0.5, 15.0, 4.5, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("harmonic_strike_admittance", "Harmonic Node Resonance Admittance", 0.0, 1.0, 0.6, "admit", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("pedal_damper_lift_mode", "Piano Damper Pedal Lift (All Open)", false, (14, 165, 233)))
        ),
        "BowedPhysicalCelloModel" => Box::new(
            GenericDspNodeUi::new("BowedPhysicalCelloModel", "Digital Waveguide Nonlinear Bow-String Friction Cello Synthesizer", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bow_velocity_mps", "Bowing Stroke Linear Velocity", 0.01, 2.0, 0.45, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bow_force_newtons", "Normal Bow-to-String Downward Force", 0.1, 8.0, 1.8, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bow_contact_position_ratio", "Bow Contact Point (Ponticello/Tasto)", 0.05, 0.4, 0.12, "pos", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rosin_friction_coefficient", "Rosin Static/Dynamic Friction Delta", 0.1, 1.5, 0.72, "mu", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cello_body_resonance_blend", "Acoustic Spruce Soundboard Blend", 0.0, 1.0, 0.85, "mix", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("vibrato_frequency_hz", "Left-Hand Acoustic Finger Vibrato Rate", 2.0, 9.0, 5.2, "Hz", (14, 165, 233)))
        ),
        "ModalIdiophoneChimeBank" => Box::new(
            GenericDspNodeUi::new("ModalIdiophoneChimeBank", "Metallic Chime & Glass Bar Tuned Resonator Matrix", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("root_fundamental_tuning_hz", "Idiophone Root Resonance Tuning", 55.0, 1760.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chime_material_composition", "Resonator Bar Acoustic Metallurgy", 0.0, 3.0, 0.0, "mat", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("modal_inharmonicity_stretch", "Overtone Dispersion Inharmonicity Factor", 0.5, 3.0, 1.25, "str", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mallet_strike_hardness", "Striking Mallet Excitation Hardness", 0.0, 1.0, 0.65, "hard", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonator_decay_sustain_seconds", "Modal Resonance T60 Decay Sustain", 0.2, 20.0, 4.5, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("chime_strike_strike_point", "Mallet Impact Longitudinal Strike Point", 0.05, 0.5, 0.22, "pos", (14, 165, 233)))
        ),
        "ZeroGravityFluidAcousticModel" => Box::new(
            GenericDspNodeUi::new("ZeroGravityFluidAcousticModel", "Zero-Gravity Hydrodynamic Fluid Acoustic Cavitation Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("fluid_viscosity_cst", "Kinematic Fluid Viscosity", 0.5, 100.0, 1.0, "cSt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("surface_tension_nm", "Fluid Surface Tension Coefficient", 10.0, 90.0, 72.8, "mN/m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bubble_cavitation_threshold", "Acoustic Cavitation Nucleation Threshold", 0.0, 1.0, 0.45, "thresh", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("droplet_radius_mm", "Spherical Fluid Mass Radius", 5.0, 200.0, 50.0, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("boundary_acoustic_reflection", "Container Wall Acoustic Reflection", 0.0, 1.0, 0.85, "refl", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("capillary_wave_speed_mps", "Surface Capillary Ripple Speed", 0.1, 5.0, 0.9, "m/s", (14, 165, 233)))
        ),
        "CassottoToneChamberResonator" => Box::new(
            GenericDspNodeUi::new("CassottoToneChamberResonator", "Double Cassotto Wooden Acoustic Tone Chamber", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("chamber_volume_liters", "Cassotto Wooden Resonant Volume", 0.2, 5.0, 1.2, "L", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("acoustic_deflection_angle_deg", "Chamber Baffle Deflection Angle", 45.0, 135.0, 90.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pallet_valve_click_level_db", "Leather Pallet Valve Impact Transients", -48.0, 0.0, -18.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wood_grain_hf_absorption", "Walnut Wood Grain High Absorption", 0.0, 1.0, 0.55, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reed_block_acoustic_coupling", "Inter-Reed Block Sympathetic Resonance", 0.0, 1.0, 0.4, "coup", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("helmholtz_port_tuning_hz", "Chamber Acoustic Helmholtz Frequency", 80.0, 600.0, 240.0, "Hz", (14, 165, 233)))
        ),
        "SplitJetFluePipeExciter" => Box::new(
            GenericDspNodeUi::new("SplitJetFluePipeExciter", "Aeroacoustic Flue Pipe Split-Jet & Vortex Exciter", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("jet_blowing_pressure_pa", "Windchest Acoustic Blowing Pressure", 50.0, 2500.0, 650.0, "Pa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mouth_height_cutup_mm", "Pipe Mouth Cutup Aperture Height", 2.0, 30.0, 12.0, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("labium_offset_distance_mm", "Laminar Jet Offset from Labium Edge", -2.0, 2.0, 0.2, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vortex_shedding_noise_db", "Edge-Tone Vortex Shedding Turbulence", -40.0, 0.0, -16.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("flue_width_mm", "Windway Flue Slit Width", 0.2, 3.0, 0.8, "mm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("pipe_resonator_bore_q", "Resonator Bore Acoustic Resonance Q", 10.0, 200.0, 85.0, "Q", (14, 165, 233)))
        ),
        "HurdyGurdyTrompetteBridge" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyTrompetteBridge", "Nonlinear Buzzing Trompette Bridge & Chien Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wheel_crank_velocity_rpm", "Rosin Wheel Cranking Velocity", 30.0, 240.0, 110.0, "RPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chien_foot_clearance_um", "Buzzing Dog Foot Soundboard Clearance", 5.0, 500.0, 80.0, "um", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tirant_string_tension_n", "Tirant Tuning String Dynamic Tension", 10.0, 150.0, 65.0, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("impact_damping_coefficient", "Wood-on-Wood Impact Restitution Damping", 0.0, 1.0, 0.65, "damp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("buzz_harmonic_multiplier", "High-Order Buzzing Harmonic Multiplier", 1.0, 16.0, 8.0, "mult", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("body_soundboard_blend", "Acoustic Soundboard Cavity Projection", 0.0, 1.0, 0.85, "%", (14, 165, 233)))
        ),
        "CurvedJawariSitarBridge" => Box::new(
            GenericDspNodeUi::new("CurvedJawariSitarBridge", "Curved Parabolic Jawari Sitar Bridge Simulator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bridge_curvature_parabola", "Parabolic Bridge Surface Curvature", 0.001, 0.1, 0.025, "curv", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("string_rest_clearance_mm", "String Grazing Rest Contact Clearance", 0.01, 1.0, 0.15, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("material_hardness_rating", "Bridge Material Composition", 0.0, 3.0, 1.0, "mat", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sizzle_harmonic_expansion", "Grazing Harmonic Sizzle Expansion", 0.0, 1.0, 0.78, "sizz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_taraf_coupling", "Sympathetic Taraf Resonator String Coupling", 0.0, 1.0, 0.6, "taraf", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("gourd_acoustic_resonance_hz", "Main Resonating Gourd Tuning", 60.0, 300.0, 135.0, "Hz", (14, 165, 233)))
        ),
        "LuGreBowedFrictionExciter" => Box::new(
            GenericDspNodeUi::new("LuGreBowedFrictionExciter", "LuGre Elastic Bristle Bow-String Friction Exciter", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bow_normal_force_newtons", "Bow Normal Vertical Contact Force", 0.05, 5.0, 1.2, "N", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bow_relative_velocity_mps", "Bow Transverse Linear Velocity", 0.01, 2.0, 0.35, "m/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bristle_stiffness_n_m", "Microscopic Contact Bristle Stiffness", 1000.0, 50000.0, 15000.0, "N/m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rosin_static_friction_coeff", "Static Rosin Shear Friction Coefficient", 0.4, 1.8, 0.95, "mu", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rosin_kinetic_friction_coeff", "Dynamic Sliding Rosin Friction Coefficient", 0.1, 0.8, 0.38, "mu", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("thermal_softening_rate", "Friction Thermal Softening Decay", 0.0, 1.0, 0.3, "soft", (14, 165, 233)))
        ),
        "AcousticMembraneResonanceMatrix" => Box::new(
            GenericDspNodeUi::new("AcousticMembraneResonanceMatrix", "2D Rectangular & Circular Membrane Eigenmode Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("membrane_diameter_cm", "Acoustic Membrane Physical Diameter", 5.0, 120.0, 35.0, "cm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("surface_tension_n_m", "Radial Surface Elastic Tension", 50.0, 5000.0, 800.0, "N/m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("air_cavity_damping_ratio", "Air Enclosure Cavity Damping Ratio", 0.01, 1.0, 0.15, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("modal_dispersion_decay", "High-Order Modal Eigenmode Decay", 0.1, 10.0, 1.8, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("strike_radial_position", "Excitation Strike Radial Coordinate", 0.0, 1.0, 0.7, "pos", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_rim_reflection", "Rim Wave Boundary Reflections", true, (14, 165, 233)))
        ),
        "AeroacousticFluteJetExciter" => Box::new(
            GenericDspNodeUi::new("AeroacousticFluteJetExciter", "Nonlinear Embouchure Air-Jet & Vortex Flue Exciter", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("blowing_jet_pressure_kpa", "Blowing Air Jet Static Pressure", 0.1, 5.0, 1.2, "kPa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jet_length_lip_distance_mm", "Lip-to-Labium Jet Transit Distance", 1.0, 15.0, 6.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("vortex_shedding_turbulence", "Sharp Edge Vortex Turbulence", 0.0, 1.0, 0.35, "turb", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("embouchure_angle_degrees", "Incident Jet Blowing Angle", -20.0, 20.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pipe_acoustic_feedback_gain", "Bore Acoustic Wave Feedback Gain", 0.0, 1.0, 0.85, "fb", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("breath_noise_harmonic_mix", "Aerodynamic Breath Noise Proportion", 0.0, 1.0, 0.25, "%", (14, 165, 233)))
        ),
        "StochasticStrummedStringMatrix" => Box::new(
            GenericDspNodeUi::new("StochasticStrummedStringMatrix", "6-String Digital Waveguide Strum & Body Resonator Matrix", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("strum_speed_tempo_ms", "Inter-String Strumming Gesture Speed", 5.0, 250.0, 45.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strum_direction_tilt", "Pick Strum Stroke Direction Tilt", -1.0, 1.0, 1.0, "dir", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pick_hardness_dynamic", "Plectrum Stiffness Strike Hardness", 0.1, 1.0, 0.65, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("body_wood_resonance_decay", "Wooden Soundboard Body Decay", 0.2, 8.0, 2.2, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fret_buzz_nonlinearity", "Fretboard Barrier Collision Buzz", 0.0, 1.0, 0.25, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("palm_mute_damping_ratio", "Simulated Palm Muting Damping", 0.0, 1.0, 0.0, "mute", (14, 165, 233)))
        ),
        "AcousticUprightBassBodyModel" => Box::new(
            GenericDspNodeUi::new("AcousticUprightBassBodyModel", "Acoustic Double Bass Carved Body & Bridge Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("body_internal_cavity_volume_liters", "Internal Acoustic Cavity Volume", 50.0, 250.0, 140.0, "L", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("soundpost_coupling_stiffness", "Soundpost Bridge Impedance Coupling", 0.1, 2.0, 1.0, "stiff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wood_damping_viscoelasticity", "Spruce & Maple Internal Damping", 0.001, 0.05, 0.012, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("f_hole_helmholtz_tuning_hz", "F-Hole Helmholtz Main Air Resonance", 40.0, 120.0, 68.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("string_bridge_admittance", "Bridge Mechanical Admittance Transfer", 0.1, 1.0, 0.55, "adm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_soundboard_body_radiation", "Radiate Omnidirectional Sound Field", true, (14, 165, 233)))
        ),
        "AcousticSnareDrumPhysicalModel" => Box::new(
            GenericDspNodeUi::new("AcousticSnareDrumPhysicalModel", "Coupled Membrane & Snare Wire Collision Drum Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("drum_shell_diameter_inches", "Wooden Shell Acoustic Diameter", 10.0, 16.0, 14.0, "in", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("drum_shell_depth_inches", "Cylindrical Shell Depth", 4.0, 10.0, 5.5, "in", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("batter_head_tension_tuning_hz", "Top Batter Drumhead Tuning Pitch", 150.0, 450.0, 240.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("snare_wire_tension_pressure", "Snare Wire Strain & Contact Pressure", 0.0, 1.0, 0.65, "press", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("snare_wire_buzz_decay_seconds", "Snare Steel Wire Rattle Decay Time", 0.05, 2.5, 0.35, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("rimshot_cross_stick_strike", "Simulate Wood Rimshot Strike", false, (14, 165, 233)))
        ),
        "AcousticConcertGrandBodyModel" => Box::new(
            GenericDspNodeUi::new("AcousticConcertGrandBodyModel", "9-Foot Concert Grand Piano Soundboard & Cast-Iron Plate Modal Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("spruce_soundboard_stiffness", "Sitka Spruce Soundboard Elasticity", 50.0, 500.0, 210.0, "N/m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cast_iron_plate_mass_damping", "Cast-Iron Plate Resonant Damping", 0.1, 10.0, 2.4, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_string_coupling_ratio", "Sympathetic String Bridge Coupling", 0.0, 1.0, 0.4, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("piano_lid_reflection_angle_deg", "Piano Lid Reflection Propping Angle", 0.0, 70.0, 45.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bridge_impedance_admittance", "Bridge Mechanical Admittance Transfer", 0.01, 2.0, 0.65, "adm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("duplex_scale_resonance_enabled", "Duplex Scale Aliquot Resonators", true, (14, 165, 233)))
        ),
        "AeroacousticFluteTurbulenceModel" => Box::new(
            GenericDspNodeUi::new("AeroacousticFluteTurbulenceModel", "Aeroacoustic Boundary-Layer Vortex Shedding & Flute Pipe Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("embouchure_jet_velocity", "Air-Jet Mouthpiece Flow Velocity", 10.0, 100.0, 35.0, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vortex_turbulence_noise_level", "Boundary Vortex Turbulence Noise", 0.0, 1.0, 0.18, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pipe_bore_radius_mm", "Internal Cylindrical Bore Radius", 5.0, 30.0, 10.0, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("end_reflection_loss_factor", "Open Pipe Bell Radiative Loss", 0.01, 0.5, 0.08, "loss", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chimney_length_mm", "Embouchure Chimney Riser Height", 1.0, 15.0, 5.2, "mm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("model_open_hole_acoustics", "Open French Tone Hole Acoustic Modeling", true, (14, 165, 233)))
        ),
        "AcousticCelloBodyResonator" => Box::new(
            GenericDspNodeUi::new("AcousticCelloBodyResonator", "Spruce & Maple Cello Chamber Modal Resonator with F-Hole Radiation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wolf_tone_suppression_filter_hz", "Wolf Tone Resonant Notch Filter", 150.0, 250.0, 180.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spruce_top_plate_resonance_q", "Spruce Soundboard Resonance Q", 5.0, 80.0, 28.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("maple_back_plate_coupling", "Flamed Maple Back Plate Coupling", 0.1, 1.0, 0.65, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("f_hole_air_cavity_volume_liters", "Internal Air Cavity Volume (Helmholtz)", 8.0, 25.0, 14.5, "L", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bridge_rocking_mode_admittance", "Bridge Rocking Mechanical Admittance", 0.0, 1.0, 0.5, "adm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("mute_sordina_clamping", "Clamped Rubber Tourte Mute (Sordina)", false, (14, 165, 233)))
        ),
        "AcousticMarimbaRosewoodModel" => Box::new(
            GenericDspNodeUi::new("AcousticMarimbaRosewoodModel", "Honduran Rosewood Tone-Bar & Tuned Resonator Tube Acoustic Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bar_strike_hardness_factor", "Mallet Striking Hardness & Contact Time", 0.05, 1.0, 0.45, "hard", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rosewood_grain_anisotropy", "Rosewood Fiber Grain Elasticity", 0.2, 2.0, 1.1, "mod", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tubular_resonator_air_column_q", "Under-Bar Tubular Resonator Q", 2.0, 40.0, 18.0, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mallet_strike_offset_position", "Bar Strike Position (Node vs Anti-Node)", 0.0, 1.0, 0.5, "pos", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("undercut_arch_inharmonicity_ratio", "Arch Undercut Harmonic Ratio", 0.8, 1.2, 1.0, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_buzzing_membrane_resonator", "African Balafon Buzzing Membrane", false, (14, 165, 233)))
        ),
        "AcousticHarpSoundboardModel" => Box::new(
            GenericDspNodeUi::new("AcousticHarpSoundboardModel", "Triangular Soundboard & 47-String Coupled Acoustic Sympathy Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("soundboard_spruce_thickness_mm", "Tapered Spruce Soundboard Thickness", 2.0, 10.0, 4.8, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pillar_frame_tension_compliance", "Harp Frame Structural Mechanical Compliance", 0.01, 1.0, 0.22, "comp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_drone_string_damping", "Sympathetic String Resonance Bleed", 0.0, 1.0, 0.6, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("string_pluck_angular_direction", "Fingertip Flesh vs Nail Pluck Angle", 0.0, 1.0, 0.3, "flesh", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("body_soundbox_helmholtz_freq_hz", "Soundbox Cavity Helmholtz Resonance", 60.0, 200.0, 115.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_pedal_semitone_revoicing", "Pedal Mechanism Disc Detune Noise", false, (14, 165, 233)))
        ),
        "BrassLipReedInstrumentModel" => Box::new(
            GenericDspNodeUi::new("BrassLipReedInstrumentModel", "Non-Linear Lip Brass Instrument Bernoulli Flow & Exp-Horn Waveguide", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("player_lip_tension_stiffness", "Player Lip Muscle Tension Stiffness", 50.0, 1000.0, 320.0, "N/m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mouthpiece_cup_volume_cc", "Mouthpiece Cup Acoustic Volume", 1.0, 25.0, 8.5, "cc", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("exponential_bell_flare_coefficient", "Instrument Bell Flare Radiation Rate", 0.5, 4.0, 1.8, "rate", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("embouchure_air_pressure_kpa", "Blowing Air Breath Overpressure", 0.5, 20.0, 4.2, "kPa", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("valve_tubing_length_meters", "Resonant Acoustic Tubing Length", 0.5, 6.0, 1.48, "m", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_nonlinear_shockwave_steepening", "Fortissimo Non-Linear Shockwave Brassy Glare", true, (14, 165, 233)))
        ),
        "NavierStokesFluidSolver" => Box::new(
            GenericDspNodeUi::new("NavierStokesFluidSolver", "3D Zero-Gravity Navier-Stokes Fluid Dynamics Acoustic Solver", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("fluid_viscosity_coefficient", "Fluid Viscosity Coefficient", 0.0001, 1.0, 0.05, "visc", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("fluid_sound_speed_mps", "Acoustic Medium Speed of Sound", 100.0, 2000.0, 343.0, "m/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pressure_relaxation_damping", "Pressure Poisson Relaxation Damping", 0.90, 0.999, 0.995, "decay", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spatial_grid_resolution_cells", "3D Fluid Grid Subdivisions", 4.0, 32.0, 16.0, "cells", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("impulse_injection_position_ratio", "Acoustic Impulse Injection Center", 0.0, 1.0, 0.5, "pos", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_laplacian_diffusion_smoothing", "Laplacian Velocity Field Smoothing", true, (14, 165, 233)))
        ),
        "SupersonicVortexWhistleModel" => Box::new(
            GenericDspNodeUi::new("SupersonicVortexWhistleModel", "Swirling Fluid Vortex Breakdown Acoustic Whistle Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("swirl_velocity_ratio", "Swirl Flow Velocity Ratio (S)", 0.1, 5.0, 1.25, "S", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("nozzle_expansion_diameter_mm", "Vortex Chamber Exit Diameter", 5.0, 100.0, 28.0, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("vortex_core_precession_freq_hz", "Precessing Vortex Core Frequency", 50.0, 3000.0, 480.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("acoustic_feedback_coupling", "Nozzle Acoustic Cavity Coupling", 0.0, 1.0, 0.65, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("turbulence_dissipation_damping", "Turbulent Viscous Shear Damping", 0.01, 0.99, 0.12, "visc", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_helical_vortex_breakdown", "Bistable Helical Vortex Breakdown", true, (14, 165, 233)))
        ),
        "AcousticWindInstrumentBoreProfile" => Box::new(
            GenericDspNodeUi::new("AcousticWindInstrumentBoreProfile", "Webster Horn Acoustic Bore Waveguide Transmission Line", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("instrument_bore_length_cm", "Total Acoustic Bore Tube Length", 10.0, 300.0, 65.0, "cm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mouthpiece_throat_radius_mm", "Mouthpiece Throat Entrance Radius", 2.0, 25.0, 8.0, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bell_flare_exit_radius_mm", "Instrument Bell Flare Exit Radius", 10.0, 150.0, 45.0, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("flare_expansion_coefficient", "Horn Flare Expansion Flare (Webster m)", 0.1, 5.0, 1.8, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wall_viscothermal_loss_alpha", "Viscothermal Boundary Layer Loss", 0.001, 0.1, 0.02, "alpha", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_end_correction_radiation", "Open-End Acoustic Radiative Impedance", true, (14, 165, 233)))
        ),
        "AeroacousticVocalChordGlottis" => Box::new(
            GenericDspNodeUi::new("AeroacousticVocalChordGlottis", "Two-Mass Vocal Fold Aeroacoustic Glottal Flow Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("subglottal_lung_pressure_cmh2o", "Subglottal Lung Air Pressure", 2.0, 50.0, 10.0, "cmH2O", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vocal_fold_tension_stiffness", "Vocal Cord Tissue Tension (c1/c2)", 0.5, 5.0, 1.5, "stiff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("glottal_chink_leakage_area_mm2", "Posterior Glottal Chink Air Leakage", 0.0, 20.0, 2.5, "mm^2", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mucosal_wave_phase_lag_deg", "Upper/Lower Mass Mucosal Wave Lag", 10.0, 90.0, 42.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vocal_fry_asymmetry_ratio", "Bilateral Asymmetry Vocal Fry Index", 0.0, 1.0, 0.1, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_bernoulli_negative_pressure_snap", "Bernoulli Dynamic Dynamic Fold Closure", true, (14, 165, 233)))
        ),
        "AeroacousticReedJetExciter" => Box::new(
            GenericDspNodeUi::new("AeroacousticReedJetExciter", "Aeroacoustic Woodwind & Brass Reed Jet Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("blowing_breath_pressure_kpa", "Blowing Breath Mouthpiece Pressure", 0.1, 8.0, 2.2, "kPa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("reed_stiffness_elasticity", "Cane Reed Natural Elastic Stiffness", 100.0, 8000.0, 2400.0, "N/m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lip_damping_aperture_position", "Lip Embouchure Damping Position", 0.0, 1.0, 0.45, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bernoulli_vortex_suction_coefficient", "Bernoulli Vortex Aperture Suction", 0.1, 3.0, 1.1, "coef", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reed_table_beating_saturation", "Mouthpiece Table Collision Clatter", 0.0, 1.0, 0.35, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_vortical_turbulence_breath_noise", "Aeroacoustic Vortical Breath Turbulence", true, (14, 165, 233)))
        ),
        "ConcertGrandHarpPhysicalModel" => Box::new(
            GenericDspNodeUi::new("ConcertGrandHarpPhysicalModel", "47-String Concert Grand Harp Physical Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("string_tension_elasticity", "String Longitudinal Elasticity", 50.0, 5000.0, 1200.0, "N/m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pedal_semitone_transposition", "Pedal Chromatic Action Transpose", -2.0, 2.0, 0.0, "st", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soundboard_sympathetic_resonance", "Spruce Soundboard Sympathetic Resonance", 0.0, 1.0, 0.45, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("finger_flesh_pluck_hardness", "Fingertip Pluck Plectrum Hardness", 0.0, 1.0, 0.35, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("gut_string_inharmonicity", "Bass Gut Core Inharmonic Dispersion", 0.0, 0.8, 0.12, "disp", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_pedal_felt_damping", "Pedal Mechanism Felt Damping", false, (14, 165, 233)))
        ),
        "NonlinearSpeakerCabinetEmulator" => Box::new(
            GenericDspNodeUi::new("NonlinearSpeakerCabinetEmulator", "Dynamic Nonlinear Speaker Cabinet Modeler", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("speaker_cone_compliance_mm_per_n", "Speaker Suspension Mechanical Compliance", 0.1, 5.0, 0.8, "mm/N", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("voice_coil_temperature_celsius", "Voice Coil Operating Temperature", 20.0, 250.0, 65.0, "degC", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bass_reflex_port_tuning_hz", "Cabinet Helmholz Port Tuning Frequency", 25.0, 120.0, 48.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("motor_bl_asymmetry_factor", "Magnet BL Curve Forward/Back Asymmetry", 0.0, 0.5, 0.08, "coef", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cabinet_baffle_diffraction_q", "Baffle Step Diffraction Resonance Q", 0.5, 6.0, 1.8, "Q", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_cone_eddy_current_damping", "Voice Coil Eddy Current Damping", true, (14, 165, 233)))
        ),
        "AcousticSpruceViolinBodyResonator" => Box::new(
            GenericDspNodeUi::new("AcousticSpruceViolinBodyResonator", "Acoustic Carved Spruce Violin Body Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("helmholtz_f_hole_resonance_hz", "F-Hole Helmholtz Air Resonance", 200.0, 400.0, 280.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spruce_plate_wood_stiffness", "Spruce Top Plate Young's Modulus", 500.0, 8000.0, 3400.0, "MPa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soundpost_coupling_efficiency", "Soundpost Transverse Force Transmission", 0.0, 1.0, 0.75, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("maple_back_plate_damping_loss", "Maple Back Plate Modal Damping", 0.01, 0.5, 0.06, "loss", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bridge_rocking_mode_frequency_hz", "Acoustic Bridge Rocking Peak", 1500.0, 4500.0, 3000.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_aged_varnish_damping_model", "Aged Italian Varnish Damping Layer", true, (14, 165, 233)))
        ),
        "ResonantHelmholtzVocalTractCavity" => Box::new(
            GenericDspNodeUi::new("ResonantHelmholtzVocalTractCavity", "Coupled Helmholtz Vocal Tract Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pharynx_cavity_volume_cm3", "Pharyngeal Cavity Air Volume", 10.0, 150.0, 65.0, "cm3", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("oral_cavity_constriction_area_mm2", "Tongue Constriction Aperture Area", 5.0, 300.0, 80.0, "mm2", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lip_radiation_aperture_radius_mm", "Lip Opening Radiation Aperture Radius", 2.0, 25.0, 11.0, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vocal_wall_viscoelastic_damping", "Vocal Tract Mucosa Viscoelastic Loss", 0.01, 0.5, 0.08, "coef", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("nasal_velum_coupling_ratio", "Velopharyngeal Port Acoustic Coupling", 0.0, 1.0, 0.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_bernoulli_glottal_suction", "Bernoulli Glottal Pressure Drop", true, (14, 165, 233)))
        ),
        "AcousticSpruceClassicalGuitarBody" => Box::new(
            GenericDspNodeUi::new("AcousticSpruceClassicalGuitarBody", "Concert Classical Guitar Body Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("torrefied_spruce_top_rigidity", "Soundboard Spruce Longitudinal Stiffness", 100.0, 3000.0, 850.0, "N/m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("body_helmholtz_air_mode_hz", "A0 Air Cavity Resonance Tuning", 80.0, 130.0, 98.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("back_plate_coupling_factor", "Mahogany Back Plate Sympathetic Coupling", 0.0, 1.0, 0.4, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rosewood_bridge_mass_grams", "Bridge Transducer Mechanical Mass", 10.0, 50.0, 22.0, "g", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("soundhole_radiation_damping", "Soundhole Acoustic Radiation Loss", 0.01, 0.5, 0.09, "coef", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_nylon_string_end_reflection", "Nylon Knot Boundary Dispersion", true, (14, 165, 233)))
        ),
        "AcousticSnareDrumWireSnares" => Box::new(
            GenericDspNodeUi::new("AcousticSnareDrumWireSnares", "Bottom Head Wire Snare Rattle Physical Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("snare_wire_mechanical_tension_n", "Snare Bed Strain Wire Tension", 5.0, 200.0, 45.0, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wire_contact_restitution_coefficient", "Metal Wire Head Collision Elasticity", 0.1, 0.95, 0.65, "e", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("individual_wire_strand_count", "Snare Strands Element Count", 6.0, 42.0, 20.0, "wires", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("snare_bed_curvature_depth_mm", "Snare Bed Shell Curvature Depth", 0.5, 5.0, 2.2, "mm", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("dry_wire_buzz_dissipation_rate", "Contact Friction Buzz Dissipation", 0.1, 10.0, 3.2, "rate", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_individual_wire_decoupling", "Asymmetric Wire Decoupling Simulation", true, (34, 197, 94)))
        ),
        "ConcertHarpPedalMechanismMatrix" => Box::new(
            GenericDspNodeUi::new("ConcertHarpPedalMechanismMatrix", "Double-Action Pedal Harp Mechanism Physical Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pedal_action_clutch_friction", "Pedal Disc Mechanical Friction", 0.01, 1.0, 0.2, "fric", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pinched_bridge_reflection_loss", "Disc String Pinch Boundary Damping", 0.01, 0.5, 0.06, "loss", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gut_string_inharmonicity_b", "Gut String Inharmonicity Constant", 0.00001, 0.002, 0.00035, "B", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("soundboard_sympathetic_open_strings", "Unplayed String Sympathetic Resonance", 0.0, 1.0, 0.45, "%", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("string_release_chiff_transient_db", "Finger Pluck Release Chiff Transient", -30.0, 12.0, -6.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_double_action_detent_buzz", "Double-Action Detent Buzz Modeling", true, (34, 197, 94)))
        ),
        "AeroacousticVortexSheddingOscillator" => Box::new(
            GenericDspNodeUi::new("AeroacousticVortexSheddingOscillator", "Von Kármán Vortex Street Wind Aeolian Harp Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("flow_velocity_meters_per_sec", "Laminar Wind Flow Velocity", 0.5, 60.0, 12.0, "m/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cylinder_diameter_mm", "Obstacle Wire Physical Diameter", 0.2, 25.0, 1.8, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strouhal_number_constant", "Empirical Strouhal Number", 0.15, 0.25, 0.21, "St", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fluid_kinematic_viscosity", "Air Kinematic Viscosity Scale", 0.5, 5.0, 1.0, "x10^-5", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("turbulence_intensity_pct", "Atmospheric Wind Gust Turbulence", 0.0, 1.0, 0.35, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_lock_in_resonance_coupling", "Lock-In Structural Oscillation Resonance", true, (34, 197, 94)))
        ),
        "AcousticBassClarinetWoodwindModel" => Box::new(
            GenericDspNodeUi::new("AcousticBassClarinetWoodwindModel", "Single-Reed Cylindrical Bore Bass Clarinet Physical Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("reed_stiffness_elasticity", "Cane Reed Mechanical Stiffness", 0.1, 5.0, 1.45, "stiff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("blowing_breath_pressure_kpa", "Mouth Breath Excitation Pressure", 0.2, 8.0, 2.6, "kPa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bore_cylindrical_length_cm", "Acoustic Bore Physical Length", 40.0, 220.0, 115.0, "cm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("register_vent_hole_displacement", "Speaker Register Vent Opening", 0.0, 1.0, 0.0, "open", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bell_radiation_impedance_cutoff_hz", "Curved Wooden Bell Radiation Loss", 100.0, 2500.0, 850.0, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_embouchure_lip_bite_pressure", "Player Lip Damping Bite Pressure", true, (34, 197, 94)))
        ),
        "AcousticConcertFluteAirJetModel" => Box::new(
            GenericDspNodeUi::new("AcousticConcertFluteAirJetModel", "Acoustic Concert Flute & Split Air Jet Physical Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("embouchure_jet_velocity_mps", "Labium Air Jet Velocity", 5.0, 80.0, 24.0, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lip_to_edge_distance_mm", "Lip-to-Labium Aperture Distance", 2.0, 15.0, 6.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cylindrical_bore_length_cm", "Acoustic Bore Physical Tube Length", 20.0, 120.0, 67.0, "cm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("end_correction_radiation_loss", "Open End Acoustic Radiation Loss", 0.01, 0.5, 0.14, "alpha", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("breath_noise_turbulence_pct", "Acoustic Jet Vortex Turbulence", 0.0, 1.0, 0.28, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_vibrato_diaphragm_flutter", "Diaphragm Pressure Flutter Vibrato", true, (34, 197, 94)))
        ),
        "AcousticClassicalNylonGuitarBody" => Box::new(
            GenericDspNodeUi::new("AcousticClassicalNylonGuitarBody", "Classical Nylon Guitar Soundboard & Cavity Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("soundboard_top_plate_stiffness", "Cedar/Spruce Top Plate Elasticity", 0.5, 3.0, 1.35, "stiff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("helmholtz_soundhole_tuning_hz", "Soundhole Helmholtz Air Resonance", 70.0, 140.0, 98.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bridge_string_admittance_coupling", "Bridge Termination Wave Admittance", 0.01, 0.5, 0.12, "admit", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fan_strutting_bracing_damping", "Torres Fan Bracing Internal Damping", 0.1, 5.0, 1.2, "damp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("nylon_string_internal_dispersion", "Nylon String Inharmonic Dispersion", 0.0, 0.05, 0.008, "B", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_sympathetic_string_resonance", "Sympathetic Open String Resonances", true, (34, 197, 94)))
        ),
        "AeroacousticWhistleVortexResonator" => Box::new(
            GenericDspNodeUi::new("AeroacousticWhistleVortexResonator", "Acoustic Steam & Jet Whistle Vortex Cavity Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("jet_blowing_pressure_kpa", "Jet Mouth Blowing Pressure", 0.1, 10.0, 3.2, "kPa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("resonant_cavity_volume_cm3", "Resonant Chamber Volume", 5.0, 250.0, 35.0, "cm3", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("edge_distance_aperture_mm", "Labium Edge Standoff Distance", 0.5, 15.0, 4.2, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("turbulent_vortex_shedding_rate", "Vortex Shedding Strouhal Frequency", 100.0, 8000.0, 1850.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("wall_acoustic_absorption_loss", "Chamber Wall Acoustic Damping", 0.01, 0.5, 0.08, "loss", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_nonlinear_jet_saturation", "Nonlinear Jet Velocity Saturation", true, (239, 68, 68)))
        ),
        "AcousticDoubleBassSpruceBody" => Box::new(
            GenericDspNodeUi::new("AcousticDoubleBassSpruceBody", "Orchestral Double Bass Carved Spruce & Chamber Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("body_chamber_air_helmholtz_freq_hz", "F-Hole Cavity Helmholtz Resonance", 40.0, 120.0, 62.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("top_spruce_plate_wood_flexibility", "Carved Spruce Soundboard Compliance", 0.1, 2.0, 0.92, "flex", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("soundpost_asymmetry_coupling", "Soundpost Transverse Coupling Ratio", 0.0, 1.0, 0.65, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bass_bar_stiffness_reinforcement", "Bass Bar Longitudinal Reinforcement", 0.5, 3.0, 1.4, "stiff", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("body_radiation_acoustic_efficiency", "Far-Field Acoustic Radiation Factor", 0.1, 1.0, 0.78, "rad", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_wolf_tone_resonance_node", "Acoustic Wolf Tone Resonator", true, (34, 197, 94)))
        ),
        "PneumaticPipeOrganFluteRank" => Box::new(
            GenericDspNodeUi::new("PneumaticPipeOrganFluteRank", "Baroque Church Pipe Organ Open Flute 8' Rank", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("windchest_pressure_millibar", "Windchest Bellows Air Pressure", 20.0, 120.0, 65.0, "mbar", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pipe_mouth_chiff_transient_mix", "Starting Chiff Attack Noise Transient", 0.0, 1.0, 0.48, "mix", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("flue_pipe_aspect_ratio_scale", "Pipe Length-to-Diameter Scale (Mensur)", 0.5, 2.0, 1.0, "scale", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("octave_harmonic_intonation_tuning", "Harmonic Tuning Stretch Intonation", -50.0, 50.0, 0.0, "cents", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("wind_jitter_air_turbulence_depth", "Bellows Air Turbulence Tremulant Jitter", 0.0, 0.2, 0.03, "jit", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_palatal_valve_key_click", "Mechanical Pallet Valve Key Noise", true, (34, 197, 94)))
        ),
        "AcousticGrandMarimbaRosewoodBar" => Box::new(
            GenericDspNodeUi::new("AcousticGrandMarimbaRosewoodBar", "Concert Grand Marimba Tuned Rosewood Bar", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("undercut_arch_depth_ratio", "Arch Undercut Overtone Tuning Ratio", 1.0, 4.0, 2.75, "ratio", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("bar_nodal_suspension_damping", "Cord Suspension Nodal Damping", 0.001, 0.5, 0.045, "damp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("mallet_yarn_core_hardness", "Mallet Head Core Dynamic Hardness", 0.0, 1.0, 0.55, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tubular_resonator_air_coupling", "Tubular Resonator Cavity Acoustic Coupling", 0.0, 1.0, 0.72, "coup", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("temperature_air_tuning_drift_cents", "Ambient Temperature Thermal Pitch Drift", -50.0, 50.0, 0.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_dual_mallet_roll_smoothing", "Continuous Mallet Tremolo Roll Smoothing", true, (34, 197, 94)))
        ),
        "AcousticSteelStringAcousticGuitarTop" => Box::new(
            GenericDspNodeUi::new("AcousticSteelStringAcousticGuitarTop", "Dreadnought X-Braced Spruce Acoustic Guitar Body", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("soundboard_spruce_wood_stiffness", "Sitka Spruce Soundboard Longitudinal Stiffness", 0.2, 3.0, 1.15, "stiff", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("x_bracing_scallop_profile_depth", "X-Brace Scalloped Carve Depth", 0.0, 1.0, 0.62, "carve", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soundhole_helmholtz_air_tuning_hz", "Air Cavity Helmholtz Resonance Pitch", 80.0, 150.0, 102.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bridge_torque_string_rocking_gain", "Bridge Saddle Rocking Torque Transmission", 0.0, 2.0, 0.85, "torque", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("body_back_rosewood_reflection", "Rosewood Back & Sides Internal Reflection", 0.0, 1.0, 0.74, "refl", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_sympathetic_open_string_drone", "Sympathetic Open String Resonance", true, (34, 197, 94)))
        ),
        "AcousticConcertBassoonBocalDoubleReed" => Box::new(
            GenericDspNodeUi::new("AcousticConcertBassoonBocalDoubleReed", "Concert Heckel Bassoon Bocal & Cane Double Reed", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("cane_reed_aperture_opening_mm", "Double-Reed Tip Opening Aperture", 0.2, 2.5, 0.95, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bocal_conical_flare_angle_deg", "Bocal Conical Taper Flare Angle", 0.5, 3.5, 1.25, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("whisper_key_venting_attenuation", "Whisper Key Crook Pad Venting Leak", 0.0, 1.0, 0.0, "vent", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cane_damping_viscoelasticity", "Arundo Donax Cane Viscoelastic Damping", 0.01, 0.8, 0.15, "damp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("embouchure_lip_damping_force", "Lip Embouchure Pinching Pressure", 0.0, 3.0, 1.1, "N", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_subharmonic_reed_cackle", "Double-Reed Asymmetric Cackle Flutter", true, (34, 197, 94)))
        ),
        "AcousticSteelStringDobroResonatorCone" => Box::new(
            GenericDspNodeUi::new("AcousticSteelStringDobroResonatorCone", "Spun Aluminum Dobro Spider Resonator Cone", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("spider_bridge_aluminum_mass_grams", "Cast Spider Bridge Arm Mechanical Mass", 10.0, 80.0, 38.0, "g", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("resonator_cone_corrugation_rings", "Spun Aluminum Diaphragm Corrugations", 1.0, 8.0, 3.0, "rings", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("soundwell_plywood_cavity_q", "Birch Soundwell Acoustic Chamber Q", 1.0, 20.0, 6.5, "Q", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("metallic_biscuit_rattle_decay", "Biscuit Bridge Mechanical Contact Chatter", 0.0, 1.0, 0.28, "rattle", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hand_palm_damping_pressure", "Palm Mute Resonator Edge Damping", 0.0, 1.0, 0.0, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_baffle_soundhole_screen_resonance", "Dual Screened Soundhole Baffle Ports", true, (34, 197, 94)))
        ),
        "AcousticNyckelharpaUnderstringDroneResonator" => Box::new(
            GenericDspNodeUi::new("AcousticNyckelharpaUnderstringDroneResonator", "Swedish Nyckelharpa Sympathetic Understring Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("sympathetic_coupling_strength", "Understring Acoustic Deck Coupling", 0.0, 1.0, 0.72, "coup", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_strings_t60_decay_sec", "Sympathetic Ringing Reverberant Decay T60", 0.5, 8.0, 3.8, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wooden_key_tangent_clack_db", "Wooden Key Tangent Mechanical Impact", -36.0, 0.0, -18.0, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("short_bow_hair_rosin_grip", "Short Bow Horsehair Rosin Stick-Slip Grip", 0.1, 2.0, 0.85, "grip", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("carved_spruce_arching_resonance_hz", "Carved Top Plate Arching Air Resonance", 180.0, 450.0, 285.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_three_row_tangent_action", "Three-Row Keybox Tangent Polyphony", true, (34, 197, 94)))
        ),
        "AcousticCavityAirColumnResonator" => Box::new(
            GenericDspNodeUi::new("AcousticCavityAirColumnResonator", "Cylindrical Bore Waveguide Acoustic Air Column", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("air_column_length_centimeters", "Resonant Cylindrical Tube Physical Length", 5.0, 300.0, 68.0, "cm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bore_internal_diameter_mm", "Bore Acoustic Cross-Section Diameter", 5.0, 50.0, 18.0, "mm", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("open_end_radiation_inertance", "Bell Open End Flanged Acoustic Radiation", 0.1, 1.0, 0.82, "rad", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tonehole_lattice_cutoff_frequency_hz", "Tonehole Lattice High-Pass Acoustic Cutoff", 500.0, 8000.0, 2400.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("thermal_viscous_wall_loss_damping", "Boundary Layer Viscous Friction Acoustic Loss", 0.0, 1.0, 0.25, "damp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_closed_stopped_pipe_tuning", "Stopped Pipe Closed-End Boundary Inversion", false, (34, 197, 94)))
        ),
        "AcousticBaroqueHarpsichordJackPlectrum" => Box::new(
            GenericDspNodeUi::new("AcousticBaroqueHarpsichordJackPlectrum", "Baroque Double-Manual Harpsichord Jack & Crow-Quill Plectrum", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("plectrum_crow_quill_stiffness", "Crow-Quill Plectrum Mechanical Flexural Stiffness", 0.1, 3.0, 1.25, "stiff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("jack_damping_felt_release_sec", "Jack Damper Felt Release Time", 0.05, 1.5, 0.22, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("brass_string_dispersion_coefficient", "Brass Wire String Inharmonic Inelastic Dispersion", 0.0001, 0.02, 0.0028, "B", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("double_manual_coupling_blend", "Upper 4' & Lower 8' Choir Coupler Blend", 0.0, 1.0, 0.65, "blend", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spruce_soundboard_rib_resonance_hz", "Resonant Spruce Soundboard Fundamental Rib Node", 80.0, 350.0, 165.0, "Hz", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_buff_stop_harp_mute", "Buff Stop Vegetable-Tanned Leather Harp Mute", false, (34, 197, 94)))
        ),
        "AcousticConcertGrandTubularChime" => Box::new(
            GenericDspNodeUi::new("AcousticConcertGrandTubularChime", "Orchestral Concert Brass Tubular Bell & Chime Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("brass_tube_wall_thickness_mm", "Drawn Brass Cylindrical Wall Thickness", 1.0, 6.0, 2.8, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tube_length_meters", "Tubular Bell Physical Column Length", 0.5, 3.0, 1.45, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rawhide_mallet_hardness", "Weighted Rawhide Striking Mallet Impact Hardness", 0.1, 2.0, 0.95, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sustain_ring_t60_sec", "Tubular Bell Free Decay Ringing Time T60", 1.0, 25.0, 9.5, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("flexural_overtone_inharmonicity", "Cylindrical Bessel Flexural Inharmonicity", 0.0, 1.0, 0.78, "inharm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_felt_sustain_damper_pad", "Sustain Pedal Mechanical Felt Damper", false, (34, 197, 94)))
        ),
        "AcousticTurkishOudTearSoundboard" => Box::new(
            GenericDspNodeUi::new("AcousticTurkishOudTearSoundboard", "Turkish 11-String Fretless Oud & Rosewood Bowl Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("floating_boxwood_bridge_coupling", "Floating Boxwood Bridge Deck Transverse Coupling", 0.1, 1.0, 0.74, "coup", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stave_bowl_reverberant_decay_sec", "Walnut Rib Stave Bowl Reverberant Decay T60", 0.2, 4.0, 1.6, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("fretless_fingerboard_flesh_damping", "Fretless Fingerboard Fingertip Flesh Damping", 0.0, 1.0, 0.38, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tortoiseshell_risha_plectrum_snap", "Tortoiseshell Risha Plectrum Dynamic Snap", 0.1, 2.0, 1.15, "snap", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("carved_rosette_helmholtz_freq_hz", "Carved Wooden Rosette Helmholtz Cavity Resonance", 120.0, 320.0, 198.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_eleven_string_paired_courses", "11-String Paired Double-Course Sympathetic Resonance", true, (34, 197, 94)))
        ),
        "AcousticVocalFoldAsymmetricGlottisModel" => Box::new(
            GenericDspNodeUi::new("AcousticVocalFoldAsymmetricGlottisModel", "Two-Mass Biomechanical Vocal Fold & Mucosal Wave Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("subglottal_lung_pressure_cm_h2o", "Subglottal Lung Air Pressure", 2.0, 40.0, 12.0, "cmH2O", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vocal_fold_mass_stiffness_k", "Thyroarytenoid Muscle Longitudinal Stiffness", 0.2, 5.0, 1.35, "stiff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mucosal_wave_vertical_phase_delay_ms", "Mucosal Wave Lower-to-Upper Mass Phase Delay", 0.1, 3.0, 0.85, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("glottal_chink_aspiration_noise_db", "Posterior Glottal Chink Breath Aspiration Noise", -60.0, -12.0, -32.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vocal_fold_collision_impact_hardness", "Vocal Fold Midline Collision Impact Damping", 0.1, 3.0, 1.45, "hard", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_falsetto_thin_edge_mode", "Falsetto Thin-Margin Vocalis Relaxation Mode", false, (34, 197, 94)))
        ),
        "AcousticConcertCelestaSteelBarResonator" => Box::new(
            GenericDspNodeUi::new("AcousticConcertCelestaSteelBarResonator", "Orchestral Concert Celesta Struck Steel Bar Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("steel_bar_thickness_mm", "Tempered Steel Bar Nominal Thickness", 2.0, 10.0, 4.5, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wood_box_cavity_volume_liters", "Cavity Resonator Box Volume", 0.05, 1.5, 0.35, "L", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("felt_striking_hammer_hardness", "Felt-Covered Celesta Hammer Impact Hardness", 0.1, 2.5, 1.1, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("steel_chime_sustain_decay_sec", "Steel Bar Free Decay Ringing Time T60", 0.5, 12.0, 4.8, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("bar_inharmonic_mode_ratio", "Euler-Bernoulli Bar Inharmonic Mode Ratio", 1.0, 4.0, 2.76, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_pedal_damper_felt", "Mechanical Sustain Damper Felt Bar", false, (34, 197, 94)))
        ),
        "AcousticConcertBassClarinetBoehmRegister" => Box::new(
            GenericDspNodeUi::new("AcousticConcertBassClarinetBoehmRegister", "Concert Boehm Bass Clarinet & Register Vent Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("reed_cane_flexural_stiffness", "Arundo Donax Cane Single Reed Flexural Stiffness", 0.2, 5.0, 1.8, "stiff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cylindrical_bore_length_meters", "Bass Clarinet Cylindrical Acoustic Bore Length", 0.8, 2.5, 1.4, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("register_vent_hole_aperture", "Speaker Register Vent Key Hole Open Area", 0.0, 1.0, 0.0, "vent", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("player_lip_embouchure_pressure", "Player Lip Embouchure Damping Pressure", 0.05, 2.0, 0.65, "press", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("curved_metal_bell_cutoff_hz", "Upward-Curved Brass Bell Highpass Cutoff", 300.0, 2500.0, 950.0, "Hz", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_subharmonic_growl_flutter", "Subharmonic Flutter Tongue & Throat Growl", false, (34, 197, 94)))
        ),
        "AcousticFlamencoCajonSnareTensionWire" => Box::new(
            GenericDspNodeUi::new("AcousticFlamencoCajonSnareTensionWire", "Peruvian / Flamenco Wooden Box Cajon & Snare Wire Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tapa_striking_plate_thickness_mm", "Birch Plywood Tapa Striking Plate Thickness", 1.5, 5.0, 2.8, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rear_bass_port_helmholtz_hz", "Rear Soundhole Cavity Helmholtz Tuning", 40.0, 140.0, 68.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("snare_wire_contact_tension", "Internal Snare Wire Tension Against Tapa", 0.0, 1.0, 0.72, "tens", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("snare_buzz_rattle_decay_ms", "Snare Wire Acoustic Chatter & Buzz Decay", 10.0, 300.0, 85.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("corner_slap_acoustic_accent_db", "Corner Screw Loose Plate Slap Accent", 0.0, 12.0, 4.5, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_bass_reflex_port_compression", "Bass Reflex Port Aerodynamic Air Chuffing", true, (34, 197, 94)))
        ),
        "AcousticTromboneSlideWaveguideResonator" => Box::new(
            GenericDspNodeUi::new("AcousticTromboneSlideWaveguideResonator", "Tenor Trombone Continuous Slide Brass Waveguide", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("slide_position_extension_fraction", "Trombone Slide Position (1st to 7th Position)", 0.0, 6.0, 0.0, "pos", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("player_lip_tension_frequency_hz", "Brass Player Lip-Reed Resonance Frequency", 40.0, 800.0, 116.5, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mouthpiece_cup_volume_cc", "Mouthpiece Cup Acoustic Chamber Volume", 5.0, 25.0, 12.0, "cc", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("brass_bell_flare_flare_rate", "Flaring Bell Bessel Acoustic Radiation Rate", 0.5, 3.0, 1.4, "flare", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("lip_mass_nonlinearity_drive", "Lip Reed Pressure Nonlinearity Overdrive", 0.1, 3.0, 1.1, "drive", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_straight_mute_damping", "Aluminum Straight Mute Acoustic Insertion", false, (34, 197, 94)))
        ),
        "AcousticConcertGrandTimpaniBowlResonator" => Box::new(
            GenericDspNodeUi::new("AcousticConcertGrandTimpaniBowlResonator", "Orchestral Concert Kettle Timpani Bowl Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("kettle_cavity_volume_liters", "Copper Kettle Cavity Air Volume", 50.0, 300.0, 140.0, "L", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("membrane_head_tuning_hz", "Calfskin Membrane Fundamental Pitch", 40.0, 220.0, 82.4, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("circular_membrane_damping", "Air Loading & Head Modal Damping", 0.1, 5.0, 1.2, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mallet_impact_hardness", "Felt-Covered Mallet Impact Hardness", 0.2, 4.0, 1.4, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("strike_eccentricity_ratio", "Radial Strike Impact Distance Ratio", 0.1, 0.95, 0.72, "rad", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_kettle_bottom_air_vent", "Kettle Bottom Air Venting Port", true, (34, 197, 94)))
        ),
        "AcousticVibraphoneMotorizedTremoloButterfly" => Box::new(
            GenericDspNodeUi::new("AcousticVibraphoneMotorizedTremoloButterfly", "Concert Vibraphone Bar & Motorized Tremolo Butterfly", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("aluminum_bar_tuning_hz", "Aluminum Bar Fundamental Pitch", 110.0, 1760.0, 440.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("motor_tremolo_speed_hz", "Motorized Pulsator Butterfly Speed", 0.5, 12.0, 4.2, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tremolo_amplitude_depth", "Butterfly Tube Acoustic Occlusion Depth", 0.0, 1.0, 0.78, "depth", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mallet_cord_wound_hardness", "Cord-Wound Mallet Strike Hardness", 0.2, 3.0, 1.1, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("damper_pedal_felt_damping", "Felt Damper Bar Damping Pressure", 0.0, 1.0, 0.0, "damp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_motor_phase_quadrature", "Stereo Resonator Quadrature Phase Offset", true, (34, 197, 94)))
        ),
        "AcousticSteelTongueDrumCavityResonator" => Box::new(
            GenericDspNodeUi::new("AcousticSteelTongueDrumCavityResonator", "Steel Tongue Drum & Toroidal Cavity Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tongue_fundamental_pitch_hz", "Tuned Steel Tongue Fundamental Pitch", 65.0, 880.0, 220.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("toroidal_shell_helmholtz_hz", "Toroidal Cavity Helmholtz Resonance", 50.0, 300.0, 115.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rubber_mallet_hardness", "Soft Rubber Striking Mallet Hardness", 0.1, 2.5, 0.85, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_tongue_bleed", "Adjacent Tongue Sympathetic Resonance", 0.0, 1.0, 0.42, "bleed", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("tongue_overtone_tuning_ratio", "Secondary Flexural Overtone Ratio", 2.0, 4.5, 3.0, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_magnetic_micro_tuning", "Magnetic Micro-Tuning Mass Loading", false, (34, 197, 94)))
        ),
        "AcousticRenaissanceLuteRosewoodRibBowl" => Box::new(
            GenericDspNodeUi::new("AcousticRenaissanceLuteRosewoodRibBowl", "Renaissance 8-Course Rosewood Lute & Vaulted Rib Bowl", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("vaulted_rib_bowl_volume_liters", "Vaulted Rosewood Rib Bowl Cavity Volume", 3.0, 18.0, 8.5, "L", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spruce_soundboard_thickness_mm", "Alpine Spruce Soundboard Thickness", 0.8, 2.5, 1.2, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("course_unison_detune_cents", "Dual-String Course Unison Detuning", 0.0, 15.0, 2.8, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("fingertip_flesh_pluck_roundness", "Fingertip Flesh vs Nail Pluck Ratio", 0.0, 1.0, 0.75, "flesh", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("gut_string_inharmonicity", "Traditional Gut String Inharmonicity", 0.0001, 0.02, 0.0035, "inharm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_tied_gut_fret_buzz", "Tied Gut Fret Acoustic Contact Chatter", true, (34, 197, 94)))
        ),
        "AcousticConcertPedalHarpSpruceSoundboard" => Box::new(
            GenericDspNodeUi::new("AcousticConcertPedalHarpSpruceSoundboard", "Orchestral Concert Pedal Harp Soundboard", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("soundboard_spruce_area_sqm", "Sitka Spruce Soundboard Resonant Area", 0.4, 2.0, 0.95, "m2", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soundboard_radial_admittance", "Bridge Vibrational Admittance Ratio", 0.1, 2.5, 0.85, "adm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gut_string_inharmonicity_b", "Gut String Inharmonicity Constant (B)", 0.0001, 0.015, 0.0022, "B", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_string_coupling", "Sympathetic String Resonance Coupling", 0.0, 1.0, 0.45, "bleed", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("pedal_disc_fret_buzz_intensity", "Pedal Disc Intonation Pin Chatter", 0.0, 1.0, 0.15, "buzz", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_soundboard_air_cavity_helmholtz", "Soundbox Lower Port Helmholtz Resonance", true, (34, 197, 94)))
        ),
        "AcousticConcertGlockenspielSteelBar" => Box::new(
            GenericDspNodeUi::new("AcousticConcertGlockenspielSteelBar", "Concert Glockenspiel Tuned Carbon Steel Bar", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("steel_bar_fundamental_pitch_hz", "Steel Bar Fundamental Pitch Frequency", 523.0, 4186.0, 1046.5, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mallet_material_hardness", "Striking Mallet Impact Hardness", 0.2, 5.0, 2.2, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("flexural_overtone_damping", "High-Order Flexural Mode Damping", 0.5, 8.0, 2.8, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("nodal_mounting_pin_loss", "Felt Bed Nodal Pin Energy Loss", 0.01, 0.5, 0.08, "loss", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mallet_strike_offset_ratio", "Longitudinal Mallet Strike Location", 0.05, 0.5, 0.28, "pos", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_wooden_case_shallow_resonator", "Oak Instrument Case Shallow Cavity Coupling", true, (34, 197, 94)))
        ),
        "AcousticWestAfricanBalafonGourdResonator" => Box::new(
            GenericDspNodeUi::new("AcousticWestAfricanBalafonGourdResonator", "West African Balafon Hardwood Bar & Gourd Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("ben_wood_bar_density_kgm3", "Tropical Rosewood (Ben) Density", 600.0, 1300.0, 950.0, "kg/m3", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("calabash_gourd_helmholtz_tuning_hz", "Calabash Gourd Cavity Helmholtz Tuning", 80.0, 1200.0, 261.6, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mirliton_membrane_buzz_depth", "Spider Egg-Sac Mirliton Buzz Depth", 0.0, 1.0, 0.68, "buzz", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("rubber_wrapped_mallet_bounce", "Natural Rubber Mallet Impact Restitution", 0.1, 2.0, 0.9, "bounce", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("leather_thong_frame_coupling", "Bamboo Support Frame Vibrational Bleed", 0.0, 1.0, 0.35, "bleed", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_mirliton_chatter_distortion", "Dynamic Membrane Buzzing Saturation", true, (34, 197, 94)))
        ),
        "AcousticNorthIndianSarodTeakResonator" => Box::new(
            GenericDspNodeUi::new("AcousticNorthIndianSarodTeakResonator", "North Indian Classical Sarod & Steel Fingerboard", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("goatskin_belly_membrane_tension", "Goatskin Belly Parchment Tension", 50.0, 400.0, 185.0, "N/m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("steel_fingerboard_contact_glissando", "Steel Fingerboard Slide Definition", 0.0, 1.0, 0.72, "slide", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("taraf_sympathetic_resonance_gain", "Sympathetic Taraf String Resonance", 0.0, 2.0, 0.85, "taraf", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("coconut_shell_plectrum_strike_angle", "Jawa (Coconut Shell) Strike Angle", 10.0, 80.0, 42.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("teak_soundbox_helmholtz_coupling", "Teak Soundbox Internal Acoustic Coupling", 0.1, 2.0, 0.75, "box", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_brass_chikari_drone_chatter", "Brass Chikari Rhythmic Drone String Chatter", true, (34, 197, 94)))
        ),
        "AcousticTubularBellChimeResonator" => Box::new(
            GenericDspNodeUi::new("AcousticTubularBellChimeResonator", "Orchestral Tubular Bell Chime Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("strike_hardness", "Striking Mallet Hardness", 0.0, 1.0, 0.65, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tube_length", "Resonant Tube Length", 0.2, 3.0, 1.25, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tube_damping", "Internal Brass Damping", 0.001, 1.0, 0.15, "loss", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("modal_dispersion", "Non-Harmonic Dispersion", 0.0, 1.0, 0.40, "disp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("wall_thickness", "Tube Wall Thickness", 0.5, 5.0, 2.0, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("strike_position", "Strike Position Ratio", 0.01, 0.5, 0.08, "pos", (34, 197, 94)))
        ),
        "AcousticOrchestralGongTamTamResonator" => Box::new(
            GenericDspNodeUi::new("AcousticOrchestralGongTamTamResonator", "Symphonic Chau Gong Tam-Tam Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Beater Strike Velocity", 0.0, 1.0, 0.70, "vel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gong_diameter", "Gong Disc Diameter", 0.3, 2.5, 1.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("nonlinear_wash", "Crashing Wash Energy Transfer", 0.0, 1.0, 0.60, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rim_damping", "Turned Rim Damping", 0.01, 1.0, 0.18, "loss", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("metal_thickness", "Hammered Bronze Thickness", 0.5, 6.0, 2.2, "mm", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("strike_point", "Radial Strike Radius", 0.0, 1.0, 0.35, "rad", (34, 197, 94)))
        ),
        "AcousticHardangerFiddleSympatheticStrings" => Box::new(
            GenericDspNodeUi::new("AcousticHardangerFiddleSympatheticStrings", "Hardanger Fiddle Sympathetic String Array", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bow_pressure", "Bowing Excitation Pressure", 0.0, 1.0, 0.55, "press", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_coupling", "Bridge Sympathetic Coupling", 0.0, 1.0, 0.70, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("under_string_count", "Sympathetic String Count", 4.0, 8.0, 5.0, "strings", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spruce_top_resonance", "Spruce Soundboard Resonance", 0.0, 1.0, 0.65, "gain", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("string_decay", "Sympathetic Ring Decay Time", 0.1, 10.0, 3.5, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("f_hole_air_coupling", "F-Hole Air Cavity Coupling", 0.0, 1.0, 0.50, "air", (34, 197, 94)))
        ),
        "AcousticPersianTarMulberryResonator" => Box::new(
            GenericDspNodeUi::new("AcousticPersianTarMulberryResonator", "Persian Tar Mulberry Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("plectrum_hardness", "Brass Mezrab Plectrum Hardness", 0.0, 1.0, 0.75, "hard", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("skin_membrane_tension", "Lambskin Membrane Tuning", 50.0, 500.0, 220.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("double_bowl_resonance", "Double-Bowl Acoustic Coupling", 0.0, 1.0, 0.68, "gain", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bone_bridge_friction", "Bone Bridge Friction", 0.0, 1.0, 0.30, "fric", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("body_decay", "Mulberry Body Sustain Decay", 0.05, 5.0, 1.8, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("pluck_position", "Pluck Bridge Distance Ratio", 0.05, 0.95, 0.22, "pos", (34, 197, 94)))
        ),
        "AcousticCelestaResonantSteelPlate" => Box::new(
            GenericDspNodeUi::new("AcousticCelestaResonantSteelPlate", "Orchestral Celesta Resonant Steel Plate", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hammer_felt_hardness", "Striking Felt Hammer Hardness", 0.0, 1.0, 0.55, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("plate_fundamental_tune", "Steel Tone Plate Tuning", 200.0, 4000.0, 1046.5, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wooden_box_resonance", "Wooden Resonator Box Coupling", 0.0, 1.0, 0.75, "gain", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("damping_felt_decay", "Damping Felt Ring Decay", 0.1, 8.0, 2.8, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("strike_contact_time", "Mallet Contact Dwell Time", 0.5, 10.0, 2.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("inharmonic_overtone_stretch", "Plate Inharmonic Dispersion", 0.0, 1.0, 0.35, "disp", (34, 197, 94)))
        ),
        "AcousticOrchestralBassDrumCalfskinResonator" => Box::new(
            GenericDspNodeUi::new("AcousticOrchestralBassDrumCalfskinResonator", "Orchestral Concert Bass Drum Calfskin Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mallet_wool_softness", "Wool Mallet Head Softness", 0.0, 1.0, 0.70, "soft", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("batter_head_tension", "Batter Calfskin Membrane Tuning", 30.0, 120.0, 55.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonant_head_tension", "Resonant Membrane Tuning Offset", -12.0, 12.0, 3.0, "semi", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("shell_cavity_coupling", "36-Inch Shell Air Coupling", 0.0, 1.0, 0.82, "ratio", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("membrane_rim_damping", "Leather Rim Damping Collar", 0.01, 1.0, 0.22, "loss", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("strike_radial_position", "Striking Point Radial Radius", 0.0, 0.95, 0.30, "rad", (34, 197, 94)))
        ),
        "AcousticRenaissanceViolaDaGambaResonator" => Box::new(
            GenericDspNodeUi::new("AcousticRenaissanceViolaDaGambaResonator", "Renaissance Viola da Gamba Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("gut_string_gauge", "Gut String Thickness Gauge", 0.5, 3.0, 1.4, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bow_hair_drag_friction", "Bow Rosin Stick-Slip Friction", 0.0, 1.0, 0.65, "fric", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("arched_spruce_belly", "Carved Spruce Top Resonance", 0.0, 1.0, 0.70, "gain", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("flat_back_flexibility", "Sloping Flat Back Coupling", 0.0, 1.0, 0.60, "flex", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("gut_fret_buzz_factor", "Tied Gut Fret Contact Buzz", 0.0, 1.0, 0.18, "buzz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("body_decay_time", "Instrument Cavity Decay Time", 0.1, 6.0, 2.4, "s", (34, 197, 94)))
        ),
        "AcousticTurkishOudWalnutBowlResonator" => Box::new(
            GenericDspNodeUi::new("AcousticTurkishOudWalnutBowlResonator", "Turkish Classical Oud Walnut Bowl Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("risha_quill_stiffness", "Plastic/Eagle Risha Quill Plectrum", 0.0, 1.0, 0.68, "stiff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("walnut_rib_bowl_volume", "21-Rib Walnut Shell Resonance", 0.0, 1.0, 0.72, "gain", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soundboard_spruce_tuning", "Spruce Soundboard Tuning", 80.0, 400.0, 185.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("string_tension_balance", "Course Pair Detune Shimmer", 0.0, 15.0, 2.5, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rosette_air_damping", "Carved Rosette Acoustic Damping", 0.0, 1.0, 0.35, "damp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("pluck_bridge_offset", "Risha Attack Distance from Bridge", 0.05, 0.8, 0.20, "pos", (34, 197, 94)))
        ),
        "AcousticRenaissanceCornettIvoryMouthpiece" => Box::new(
            GenericDspNodeUi::new("AcousticRenaissanceCornettIvoryMouthpiece", "Renaissance Curved Wood Cornett & Horn Mouthpiece", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mouthpiece_cup_depth", "Horn Mouthpiece Cup Depth", 4.0, 18.0, 10.5, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lip_reed_aperture_tension", "Lip Aperture Muscular Tension", 100.0, 1200.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("leather_wrapped_wood_bore", "Leather-Bound Wooden Bore Resonance", 0.0, 1.0, 0.72, "gain", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("fingerhole_radiation_impedance", "Side Fingerhole Radiation Impedance", 0.1, 1.0, 0.65, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("meri_breath_instability", "Vocalized Flutter Breath Instability", 0.0, 1.0, 0.15, "loss", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("bell_cutoff_transition", "Conical Flared Bore Reflection Cutoff", 500.0, 8000.0, 3200.0, "Hz", (34, 197, 94)))
        ),
        "AcousticJapaneseBiwaSilkStringPlectrum" => Box::new(
            GenericDspNodeUi::new("AcousticJapaneseBiwaSilkStringPlectrum", "Japanese Satsuma Biwa Silk String & Bachi Plectrum", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bachi_plectrum_velocity", "Bachi Wooden Plectrum Impact Force", 0.0, 1.0, 0.75, "force", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sawari_buzz_clearance", "Sawari Non-Linear Fret Buzz Gap", 0.01, 2.0, 0.35, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("silk_string_tension_bend", "Silk String Lateral Pull Tension", 0.0, 600.0, 45.0, "cents", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mulberry_casing_resonance", "Mulberry Wood Soundbox Coupling", 0.0, 1.0, 0.78, "gain", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("fret_contact_damping", "Hardwood Ju Fret Damping Decay", 0.05, 5.0, 1.8, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("slap_soundboard_transient", "Bachi Soundboard Slap Transient", 0.0, 1.0, 0.50, "gain", (34, 197, 94)))
        ),
        "AcousticBalineseGamelanJegoganBronzeBar" => Box::new(
            GenericDspNodeUi::new("AcousticBalineseGamelanJegoganBronzeBar", "Balinese Gamelan Jegogan Resonant Bronze Bar & Bamboo", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("rubber_mallet_hardness", "Padded Rubber Mallet Elasticity", 0.0, 1.0, 0.45, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bronze_bar_fundamental", "Forged Bronze Bar Tuned Pitch", 50.0, 300.0, 110.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ombak_beating_detune", "Balinese Ombak Shimmer Detune", 0.1, 12.0, 4.5, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bamboo_resonator_q", "Vertical Bamboo Tube Q Resonance", 1.0, 50.0, 18.0, "Q", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("inharmonic_torsional_modes", "Bronze Slab Torsional Modal Ratio", 0.0, 1.0, 0.28, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("decay_damping_time", "Acoustic Sustain Ringdown Decay", 0.5, 15.0, 6.2, "s", (34, 197, 94)))
        ),
        "AcousticCelticBodhranGoatskinTipper" => Box::new(
            GenericDspNodeUi::new("AcousticCelticBodhranGoatskinTipper", "Celtic Bodhrán Goatskin Drum & Wooden Tipper", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tipper_strike_dynamics", "Wooden Tipper Double-Strike Velocity", 0.0, 1.0, 0.65, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("goatskin_head_tuning", "Goatskin Membrane Tension Pitch", 40.0, 180.0, 78.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("interior_hand_pressure", "Interior Palm Rim Damping & Pitch Bend", 0.0, 1.0, 0.35, "press", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("frame_ash_resonance", "18-Inch Ash Wood Frame Resonance", 0.0, 1.0, 0.60, "gain", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("taped_rim_sub_decay", "Electrical Tape Rim Sub-Damping", 0.01, 1.0, 0.25, "loss", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("brush_stroke_friction", "Tipper Skin Drag Friction Noise", 0.0, 1.0, 0.20, "fric", (34, 197, 94)))
        ),
        _ => return None,
    };
    Some(node)
}
