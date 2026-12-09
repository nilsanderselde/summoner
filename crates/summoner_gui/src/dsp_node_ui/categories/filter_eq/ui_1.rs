// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "FilterSVF" => Box::new(
            GenericDspNodeUi::new("FilterSVF", "State-Variable Multi-Mode Filter (LP/HP/BP/Notch)", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_enum("mode", "Filter Topology", vec!["Lowpass 12dB".into(), "Highpass 12dB".into(), "Bandpass".into(), "Notch".into()], 0, (153, 102, 255)))
                .with_param(DspParamDescriptor::new_log("cutoff", "Cutoff Frequency", 20.0, 20000.0, 1500.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("resonance", "Resonance Q", 0.1, 10.0, 1.2, "", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("drive", "Pre-filter Drive", 0.0, 18.0, 0.0, "dB", (255, 61, 113)))
        ),
        "FilterLadder" => Box::new(
            GenericDspNodeUi::new("FilterLadder", "24dB/Oct Transistor Moog-Style Ladder Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("cutoff", "Cutoff Frequency", 20.0, 20000.0, 1200.0, "Hz", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("resonance", "Resonance Q", 0.1, 10.0, 1.5, "", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("drive", "Drive Saturation", 0.0, 24.0, 3.0, "dB", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("key_track", "Key Tracking", 0.0, 1.0, 0.5, "%", (0, 229, 255)))
        ),
        "FilterLadder8" => Box::new(
            GenericDspNodeUi::new("FilterLadder8", "8-Pole 48dB/Oct Ultra-Steep Resonant Ladder Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("cutoff", "Cutoff Frequency", 20.0, 20000.0, 1000.0, "Hz", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("resonance", "Resonance Q", 0.1, 12.0, 2.0, "", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_int("pole_count", "Cascaded Poles", 2, 8, 8, "poles", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("saturation", "Non-linear Warmth", 0.0, 1.0, 0.4, "%", (255, 61, 113)))
        ),
        "FilterComb" => Box::new(
            GenericDspNodeUi::new("FilterComb", "Feedback Comb Resonator Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("delay_ms", "Delay Time", 0.1, 50.0, 5.0, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("feedback", "Feedback Loop", -0.99, 0.99, 0.7, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("damping", "High Damping", 0.0, 1.0, 0.2, "%", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("dry_wet", "Dry / Wet Mix", 0.0, 1.0, 0.5, "%", (0, 230, 118)))
        ),
        "FilterBiquad" => Box::new(
            GenericDspNodeUi::new("FilterBiquad", "Direct Form II Transposed Biquad Multi-Mode Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_enum("filter_type", "Biquad Mode", vec!["Lowpass".into(), "Highpass".into(), "Bandpass".into(), "Notch".into(), "Peaking".into(), "LowShelf".into(), "HighShelf".into()], 0, (153, 102, 255)))
                .with_param(DspParamDescriptor::new_log("cutoff", "Center / Cutoff Freq", 20.0, 20000.0, 1000.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("q_factor", "Filter Q Factor", 0.1, 20.0, 1.0, "Q", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("gain_db", "Band Boost / Cut", -24.0, 24.0, 0.0, "dB", (0, 230, 118)))
        ),
        "DcBlockFilter" => Box::new(
            GenericDspNodeUi::new("DcBlockFilter", "Zero-Phase DC Offset Removal Highpass Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("pole_radius", "Pole Radius (R)", 0.9, 0.9999, 0.995, "", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("highpass_hz", "Corner Highpass Freq", 1.0, 50.0, 10.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_bool("enabled", "DC Block Active", true, (0, 230, 118)))
        ),
        "LowCutFilter" => Box::new(
            GenericDspNodeUi::new("LowCutFilter", "Precision Sub-Sonic Low-Cut Highpass Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("cutoff", "Low Cut Frequency", 10.0, 1000.0, 30.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_enum("slope_order", "Filter Slope", vec!["6 dB/oct".into(), "12 dB/oct".into(), "18 dB/oct".into(), "24 dB/oct".into(), "48 dB/oct".into()], 1, (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("resonance", "Resonance Q", 0.1, 2.0, 0.707, "Q", (255, 171, 0)))
        ),
        "HighCutFilter" => Box::new(
            GenericDspNodeUi::new("HighCutFilter", "Anti-Aliasing High-Cut Lowpass Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("cutoff", "High Cut Frequency", 1000.0, 20000.0, 16000.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_enum("slope_order", "Filter Slope", vec!["6 dB/oct".into(), "12 dB/oct".into(), "18 dB/oct".into(), "24 dB/oct".into(), "48 dB/oct".into()], 1, (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("resonance", "Resonance Q", 0.1, 2.0, 0.707, "Q", (255, 171, 0)))
        ),
        "ParametricEqNode" => Box::new(
            GenericDspNodeUi::new("ParametricEqNode", "4-Band Precision Parametric Equalizer", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("low_shelf", "Low Shelf (100Hz)", -18.0, 18.0, 0.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("low_mid", "Low Mid Gain", -18.0, 18.0, 0.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("high_mid", "High Mid Gain", -18.0, 18.0, 0.0, "dB", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("high_shelf", "High Shelf (10kHz)", -18.0, 18.0, 0.0, "dB", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_log("mid_freq", "Parametric Mid Freq", 200.0, 8000.0, 1000.0, "Hz", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("mid_q", "Parametric Mid Q", 0.2, 10.0, 1.0, "Q", (0, 184, 217)))
        ),
        "FormantFilterNode" => Box::new(
            GenericDspNodeUi::new("FormantFilterNode", "Vowel Formant Filter Matrix", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_enum("vowel", "Target Vowel", vec!["Vowel A (Ah)".into(), "Vowel E (Eh)".into(), "Vowel I (Ee)".into(), "Vowel O (Oh)".into(), "Vowel U (Oo)".into()], 0, (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("formant_shift", "Formant Shift", -12.0, 12.0, 0.0, "st", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("throat_len", "Acoustic Throat Length", 0.5, 2.0, 1.0, "x", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("resonance_q", "Formant Resonance Q", 1.0, 20.0, 5.0, "Q", (0, 230, 118)))
        ),
        "ModalFilterNode" => Box::new(
            GenericDspNodeUi::new("ModalFilterNode", "High-Order Acoustic Modal Resonator Bank", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("base_freq", "Fundamental Modal Freq", 50.0, 8000.0, 440.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_int("mode_count", "Active Modal Poles", 1, 16, 8, "modes", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("decay_rate", "Modal Decay Time", 0.05, 5.0, 1.2, "s", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("inharmonicity", "Inharmonic Mode Shift", 0.0, 2.0, 0.15, "", (0, 230, 118)))
        ),
        "HornReflectionFilter" => Box::new(
            GenericDspNodeUi::new("HornReflectionFilter", "Acoustic Bell Flare & Throat Reflection Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("bell_flare", "Bell Flare Expansion", 0.1, 3.0, 1.0, "x", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("throat_diameter", "Throat Diameter", 5.0, 50.0, 15.0, "mm", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("reflection_coeff", "End Reflection Coefficient", 0.0, 1.0, 0.65, "%", (255, 171, 0)))
        ),
        "AutomatedDynamicEqNode" => Box::new(
            GenericDspNodeUi::new("AutomatedDynamicEqNode", "AI-Driven Intelligent Masking Reduction Dynamic EQ", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("target_lufs", "Target Program LUFS", -24.0, -8.0, -14.0, "LUFS", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("low_dynamic_cut", "Dynamic Mud Cut (250Hz)", 0.0, 12.0, 3.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("high_air_lift", "Dynamic Air Presence (12kHz)", 0.0, 12.0, 2.5, "dB", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("adaptation_speed", "Neural Adaptation Speed", 10.0, 500.0, 100.0, "ms", (255, 171, 0)))
        ),
        "SubharmonicQuantumTunnelingFilter" => Box::new(
            GenericDspNodeUi::new("SubharmonicQuantumTunnelingFilter", "Subharmonic Quantum Tunneling Resonant Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("barrier_width_nm", "Quantum Barrier Width", 0.5, 10.0, 2.5, "nm", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("tunneling_prob", "Tunneling Probability", 0.01, 1.0, 0.35, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("resonance_q", "Subharmonic Q Factor", 1.0, 30.0, 8.0, "Q", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_log("cutoff_hz", "Filter Cutoff Corner", 20.0, 12000.0, 800.0, "Hz", (0, 230, 118)))
        ),
        "MetamaterialRefractionFilter" => Box::new(
            GenericDspNodeUi::new("MetamaterialRefractionFilter", "Negative Index Acoustic Metamaterial Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("refractive_index", "Negative Index (n)", -5.0, -0.1, -1.4, "n", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("slab_thickness_mm", "Metamaterial Thickness", 1.0, 50.0, 12.0, "mm", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("evanescent_gain", "Evanescent Amplification", 0.0, 12.0, 3.5, "dB", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("resonance_q", "Acoustic Bandgap Q", 1.0, 25.0, 6.0, "Q", (153, 102, 255)))
        ),
        "SpatialAcousticHologramFilter" => Box::new(
            GenericDspNodeUi::new("SpatialAcousticHologramFilter", "Spatial Acoustic Hologram Reconstruction Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_int("hologram_resolution", "Holographic Phase Steps", 16, 256, 64, "steps", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("phase_offset_rad", "Acoustic Phase Bias", 0.0, 6.28, 0.0, "rad", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("depth_focus_m", "Focal Distance", 0.2, 10.0, 2.0, "m", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("spatial_dispersion", "Diffractive Smear", 0.0, 1.0, 0.2, "%", (0, 230, 118)))
        ),
        "LinearPhaseCrossoverNode" => Box::new(
            GenericDspNodeUi::new("LinearPhaseCrossoverNode", "4-Way Linear Phase Mastering Crossover Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("low_cross_hz", "Low Crossover Split", 40.0, 300.0, 120.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_log("mid_cross_hz", "Mid Crossover Split", 400.0, 3000.0, 1200.0, "Hz", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_log("high_cross_hz", "High Crossover Split", 3000.0, 16000.0, 6000.0, "Hz", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_int("fir_tap_order", "FIR Filter Tap Count", 256, 4096, 1024, "taps", (0, 230, 118)))
        ),
        "CombResonatorNode" => Box::new(
            GenericDspNodeUi::new("CombResonatorNode", "Tuned Feedback Comb Filter Resonator", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("frequency_hz", "Comb Fundamental Pitch", 20.0, 5000.0, 440.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("feedback_gain", "Feedback Loop Resonance", -0.99, 0.99, 0.85, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("damping_ratio", "High Frequency Damping", 0.0, 1.0, 0.25, "%", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("dry_wet", "Dry / Wet Blend", 0.0, 1.0, 0.5, "%", (0, 230, 118)))
        ),
        "HeadBumpFilter" => Box::new(
            GenericDspNodeUi::new("HeadBumpFilter", "Magnetic Tape Head-Bump Resonator & Low-End Peaking", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_enum("speed_ips", "Tape Operational Speed", vec!["7.5 IPS (Warm 50Hz)".into(), "15 IPS (Punchy 80Hz)".into(), "30 IPS (HiFi 120Hz)".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("center_freq_hz", "Resonance Center", 30.0, 200.0, 80.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("q_factor", "Peaking Q", 0.5, 3.0, 1.2, "Q", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("boost_db", "Head Bump Boost", 0.0, 6.0, 2.5, "dB", (16, 185, 129)))
        ),
        "LinkwitzRiley4BandCrossover" => Box::new(
            GenericDspNodeUi::new("LinkwitzRiley4BandCrossover", "Linkwitz-Riley 4-Band 24dB/oct Phase-Flat Mastering Crossover", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("split_low_hz", "Low/Mid Crossover", 40.0, 500.0, 120.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("split_mid_hz", "Mid/High Crossover", 500.0, 4000.0, 2500.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("split_air_hz", "High/Air Crossover", 4000.0, 16000.0, 8000.0, "Hz", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_bool("phase_align", "Linear Phase Summation", true, (16, 185, 129)))
        ),
        "FormantVowelMatrix" => Box::new(
            GenericDspNodeUi::new("FormantVowelMatrix", "5-Formant Acoustic Vowel Morphing Filter Matrix", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("vowel_formant_morph", "Vowel Formant Morph A-E-I-O-U", 0.0, 4.0, 0.0, "idx", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("vocal_tract_size", "Vocal Tract Geometry Scale", 0.5, 2.0, 1.0, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("formant_resonance_q", "Formant Filter Resonance Q", 1.0, 30.0, 8.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("consonant_brightness", "Fricative Consonant Air", 0.0, 1.0, 0.35, "%", (16, 185, 129)))
        ),
        "SubHarmonicQuantumTunnelingFilter" => Box::new(
            GenericDspNodeUi::new("SubHarmonicQuantumTunnelingFilter", "Sub-Harmonic Quantum Tunneling Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("barrier_height", "Tunneling Potential Barrier V0", 0.1, 5.0, 1.2, "V", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("subharmonic_ratio", "Subharmonic Frequency Division", 0.1, 4.0, 1.0, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transmission_prob", "Tunneling Probability T", 0.01, 1.0, 0.45, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("harmonic_mix", "Subharmonic Wet Level", 0.0, 1.0, 0.30, "%", (99, 102, 241)))
        ),
        "CrystalModalFilter" => Box::new(
            GenericDspNodeUi::new("CrystalModalFilter", "Narrowband Piezoelectric Crystal Modal Resonant Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("center_freq", "Crystal Resonance Frequency", 50.0, 15000.0, 2400.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("crystal_q", "Crystal Quality Factor Q", 10.0, 500.0, 85.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("piezo_gain", "Piezoelectric Coupling Gain", 0.0, 4.0, 1.2, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("damping_factor", "Crystal Mechanical Loss", 0.0001, 0.05, 0.005, "eta", (99, 102, 241)))
        ),
        "LinkwitzRiley4WaySplitter" => Box::new(
            GenericDspNodeUi::new("LinkwitzRiley4WaySplitter", "Linkwitz-Riley 4-Way Phase-Aligned Crossover Splitter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("crossover_freq_hz", "Crossover Frequency", 40.0, 16000.0, 1000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("phase_compensation", "Allpass Phase Alignment", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("branch_attenuation_db", "Crossfade Bleed", -12.0, 0.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("solo_split_branch", "Solo High Branch", false, (16, 185, 129)))
        ),
        "DispersionAllpassChain" => Box::new(
            GenericDspNodeUi::new("DispersionAllpassChain", "Multi-Stage Allpass Phase Dispersion Delay Ladder", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("dispersion_stages_count", "Cascaded Stages", 1.0, 32.0, 8.0, "stages", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("inharmonicity_coefficient_b", "Inharmonicity Factor B", 0.0001, 0.1, 0.012, "coeff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dispersion_cutoff_hz", "Corner Break Freq", 100.0, 18000.0, 2400.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("delay_phase_warp", "Phase Warp Angle", 0.0, 1.0, 0.45, "warp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bypass_high_frequencies", "Bypass High Frequencies", false, (16, 185, 129)))
        ),
        "TineDispersionAllpass" => Box::new(
            GenericDspNodeUi::new("TineDispersionAllpass", "Electric Piano Tine Inharmonic Dispersion Allpass Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("tine_inharmonicity", "Tine Inharmonicity", 0.001, 0.5, 0.065, "disp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("center_frequency_hz", "Center Frequency", 50.0, 8000.0, 880.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase_slope_q", "Phase Dispersion Q", 0.1, 10.0, 1.8, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("clamping_stiffness", "Mount Clamping Rigidity", 0.1, 2.0, 1.0, "stiff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pickup_coupling_depth", "Pickup Flux Coupling", 0.0, 1.0, 0.70, "%", (16, 185, 129)))
        ),
        "SitarDispersionAllpass" => Box::new(
            GenericDspNodeUi::new("SitarDispersionAllpass", "Sitar String Stiff Dispersion Allpass Stage", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("string_stiffness_parameter", "String Stiffness B", 0.0001, 0.05, 0.008, "B", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("taraf_coupling_cutoff_hz", "Taraf Coupling Cutoff", 200.0, 12000.0, 3500.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("non_linear_tension_mod", "Tension Modulation Depth", 0.0, 1.0, 0.40, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_freq_allpass_damping", "High Freq Dispersion Loss", 0.01, 1.0, 0.15, "loss", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bridge_offset_phase", "Jawari Contact Angle", 0.0, 360.0, 45.0, "deg", (16, 185, 129)))
        ),
        "MetamaterialRefractionFilterNode" => Box::new(
            GenericDspNodeUi::new("MetamaterialRefractionFilterNode", "Negative-Index Acoustic Metamaterial Refractive Prism Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("center_frequency_hz", "Refraction Band Center", 100.0, 16000.0, 1200.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("refractive_index", "Effective Acoustic Index n", -3.0, 3.0, -1.2, "n", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("unit_cell_resonance_q", "Unit-Cell Resonator Q", 1.0, 50.0, 12.0, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dispersion_steepness", "Spatial Dispersion Gradient", 0.1, 10.0, 2.5, "grad", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("evanescent_gain_db", "Evanescent Wave Amplification", -24.0, 24.0, 6.0, "dB", (16, 185, 129)))
        ),
        "Butterworth2ndOrder" => Box::new(
            GenericDspNodeUi::new("Butterworth2ndOrder", "2nd-Order Maximally Flat Butterworth Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_enum("filter_type", "Filter Response Mode", vec!["Lowpass (12 dB/oct)".into(), "Highpass (12 dB/oct)".into(), "Allpass Phase Match".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("cutoff_frequency_hz", "Cutoff Frequency (-3 dB)", 10.0, 20000.0, 1000.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("q_resonance", "Quality Factor (Q)", 0.1, 10.0, 0.707, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("gain_db", "Section Gain Offset", -24.0, 24.0, 0.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bypass", "Hard Bypass Filter", false, (16, 185, 129)))
        ),
        "ModalFilterSection" => Box::new(
            GenericDspNodeUi::new("ModalFilterSection", "Narrowband Resonant Modal Filter Section", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("freq_hz", "Modal Peak Frequency", 20.0, 16000.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("t60_sec", "Modal Ringdown Decay T60", 0.01, 20.0, 2.0, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("amplitude", "Modal Relative Amplitude", 0.0, 2.0, 1.0, "amp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("phase", "Initial Mode Phase", 0.0, 360.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("damping_scale", "Damping Coefficient Scale", 0.1, 5.0, 1.0, "scale", (16, 185, 129)))
        ),
        "DispersionAllpass" => Box::new(
            GenericDspNodeUi::new("DispersionAllpass", "1st-Order Inharmonic Phase Dispersion Allpass", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("coefficient", "Allpass Alpha Coefficient", -0.95, 0.95, 0.35, "α", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("frequency_warp_hz", "Dispersion Corner Frequency", 100.0, 10000.0, 2000.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("inharmonicity_b", "Stiffness Inharmonicity B", 0.0001, 0.05, 0.005, "B", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("phase_delay_samples", "Group Delay at DC", 0.1, 10.0, 1.2, "smp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bypass", "Bypass Dispersion", false, (16, 185, 129)))
        ),
        "ConsoleBiquad" => Box::new(
            GenericDspNodeUi::new("ConsoleBiquad", "Analog Console Desk Transformer Peaking EQ Biquad", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("freq_hz", "EQ Center Frequency", 10.0, 20000.0, 1000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gain_db", "EQ Boost / Cut Gain", -24.0, 24.0, 3.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("q_factor", "Bandwidth Q Factor", 0.1, 10.0, 1.0, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("analog_warmth", "Non-linear Analog Warmth", 0.0, 1.0, 0.40, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bypass", "Bypass Equalizer Band", false, (16, 185, 129)))
        ),
        "VowelGraph" => Box::new(
            GenericDspNodeUi::new("VowelGraph", "Acoustic Vowel Formant Transition & Trajectory Graph", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("formant_f1_hz", "Formant F1 Frequency", 150.0, 1500.0, 500.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("formant_f2_hz", "Formant F2 Frequency", 500.0, 4000.0, 1500.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("vowel_position_x", "Vowel Chart Openness X", 0.0, 1.0, 0.50, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vowel_position_y", "Vowel Chart Backness Y", 0.0, 1.0, 0.50, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("nasalization", "Velum Nasalization", 0.0, 1.0, 0.15, "%", (16, 185, 129)))
        ),
        "LadderFilterBode" => Box::new(
            GenericDspNodeUi::new("LadderFilterBode", "Moog 24dB/oct Diode/Transistor Ladder Filter Bode Plot HUD", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("cutoff_freq_hz", "Moog Ladder Cutoff Frequency", 20.0, 20000.0, 1450.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonance_q", "4-Pole Ladder Resonance Q", 0.0, 10.0, 6.5, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("drive_saturation", "Transistor Non-Linear Saturation Drive", 0.0, 100.0, 35.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("topology", "Circuit Topology Emulation", vec!["Moog Transistor 4-Pole".into(), "TB-303 Diode Ladder".into(), "SEM 2-Pole SVF".into(), "Korg MS-20 Sallen-Key".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("key_tracking_percent", "Keyboard Pitch Tracking Amount", 0.0, 100.0, 50.0, "%", (34, 197, 94)))
        ),
        "VowelSpace" => Box::new(
            GenericDspNodeUi::new("VowelSpace", "2D IPA International Phonetic Alphabet Vowel Space Formant HUD", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("f1_hz", "Formant F1 Frequency (Vowel Height / Openness)", 200.0, 950.0, 280.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_log("f2_hz", "Formant F2 Frequency (Vowel Backness)", 600.0, 2600.0, 2250.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("f3_hz", "Formant F3 Frequency", 1800.0, 3200.0, 2500.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("vowel_selection", "Target IPA Vowel Anchor", vec!["Close Front [i]".into(), "Close Back [u]".into(), "Open Front [a]".into(), "Open Back [ɑ]".into(), "Mid Central Schwa [ə]".into(), "Near-Close [ɪ]".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("morph_slew_ms", "Formant Transition Glide Time", 5.0, 500.0, 45.0, "ms", (34, 197, 94)))
        ),
        "SpectralMorphEngine" => Box::new(
            GenericDspNodeUi::new("SpectralMorphEngine", "FFT Spectral Morphing & Cross-Synthesis Engine HUD", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("morph_factor", "Spectral Magnitude Morph Position", 0.0, 1.0, 0.50, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("fft_window_size", "Short-Time Fourier Transform Window Size", vec!["256 Bins (Ultra Fast)".into(), "512 Bins (Transient)".into(), "1024 Bins (Balanced)".into(), "2048 Bins (High Res)".into(), "4096 Bins (Deep Lows)".into()], 2, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_tilt_db", "Spectral Envelope Spectral Tilt Balance", -12.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("transient_bypass", "Transient Phase Preservation Bypass", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_enum("phase_lock_mode", "FFT Bin Phase Synchronization Mode", vec!["Strict Phase Lock".into(), "Randomized Diffusion".into(), "Minimum Phase Warping".into()], 0, (168, 85, 247)))
        ),
        "BesselFilterBank" => Box::new(
            GenericDspNodeUi::new("BesselFilterBank", "Bessel Linear-Phase Group-Delay Preserving Filter Bank HUD", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_enum("filter_order", "Bessel Polynomial Filter Topology & Slope Steepness", vec!["2nd-Order (12dB/oct)".into(), "4th-Order (24dB/oct)".into(), "6th-Order (36dB/oct)".into(), "8th-Order (48dB/oct)".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("filter_mode", "Active Spectral Passband Filtering Response", vec!["Lowpass Transient Preserving".into(), "Highpass DC/Rumble Cleanse".into(), "Bandpass Resonance Band".into(), "Notch Band Reject".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("cutoff_frequency_hz", "Corner Cutoff Transition Frequency", 20.0, 20000.0, 2500.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("group_delay_flatness_factor", "Group Delay Flatness Slew Factor", 0.5, 2.0, 1.0, "factor", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("time_domain_overshoot_suppression", "Suppress Time-Domain Step-Response Overshoot / Ringing", true, (34, 197, 94)))
        ),
        "StateVariableOversampler" => Box::new(
            GenericDspNodeUi::new("StateVariableOversampler", "8x Polyphase Oversampling State-Variable Multi-Mode Filter HUD", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("cutoff_frequency_hz", "Cutoff Corner Resonant Frequency", 20.0, 20000.0, 1200.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_q", "Self-Oscillating Resonance Peak Sharpness", 0.5, 25.0, 2.8, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("filter_output_blend", "State-Variable Multi-Mode Output Pole Selection", vec!["12dB/oct Lowpass".into(), "12dB/oct Highpass".into(), "6dB/oct Bandpass".into(), "Variable Notch Reject".into(), "Allpass Phase Disperser".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("polyphase_oversampling_factor", "Anti-Aliasing Polyphase FIR Oversampling Multiplier", vec!["1x (Native Sample Rate)".into(), "2x Low-Latency Polyphase".into(), "4x Studio Standard".into(), "8x Ultra Mastering Quality".into()], 3, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("analog_transistor_saturation", "Nonlinear Transistor Core Overdrive & Thermal Saturation", 0.0, 12.0, 1.5, "dB", (34, 197, 94)))
        ),
        "ParametricDynamicEq" => Box::new(
            GenericDspNodeUi::new("ParametricDynamicEq", "4-Band Dynamic Parametric Equalizer with Envelope Detectors HUD", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("band2_center_frequency_hz", "Mid-Band Dynamic Resonant Peak Frequency", 100.0, 10000.0, 1000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("band2_dynamic_range_db", "Maximum Dynamic Gain Expansion or Cut Attenuation", -18.0, 18.0, -6.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("band2_threshold_db", "Dynamic Detector Level Activation Threshold", -48.0, 0.0, -18.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("band2_ratio", "Dynamic Compression/Expansion Slope Ratio", 1.0, 10.0, 2.5, ":1", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("band2_attack_ms", "Transient Attack Smoothing Time Constant", 0.5, 100.0, 12.0, "ms", (34, 197, 94)))
        ),
        "EqBand" => Box::new(
            GenericDspNodeUi::new("EqBand", "Parametric Equalizer Biquad Filter Band", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("frequency_hz", "Center Frequency", 20.0, 20000.0, 1000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gain_db", "Bell Gain Boost/Cut", -24.0, 24.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("q_factor", "Bandwidth Quality Factor Q", 0.1, 30.0, 1.414, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("filter_slope", "Filter Response Slope & Shape", vec!["Bell Peaking".into(), "Low Shelf".into(), "High Shelf".into(), "Bandpass".into(), "Notch".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dynamic_threshold_db", "Dynamic Expansion/Compression Threshold", -60.0, 0.0, -18.0, "dB", (34, 197, 94)))
        ),
        "AutoWahFilterMode" => Box::new(
            GenericDspNodeUi::new("AutoWahFilterMode", "Dynamic Auto-Wah State-Variable Filter & Envelope Sweep Engine", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("filter_sweep_topology", "Auto-Wah Filter Sweep Topology", 0.0, 3.0, 0.0, "topo", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("envelope_sensitivity", "Input Level Envelope Detection Sensitivity", 0.1, 10.0, 2.5, "gain", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("filter_resonance_q", "Filter Resonant Peak Sharpness Q", 0.5, 30.0, 8.0, "Q", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sweep_direction", "Envelope Cutoff Frequency Sweep Direction", 0.0, 2.0, 0.0, "dir", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("base_frequency_hz", "Base Filter Frequency at Zero Input", 100.0, 2500.0, 450.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("attack_release_speed_ms", "Envelope Follower Reaction Time", 5.0, 200.0, 25.0, "ms", (249, 115, 22)))
        ),
        "SpectralMorphMode" => Box::new(
            GenericDspNodeUi::new("SpectralMorphMode", "Frequency-Domain FFT Partial Morphing & Cross-Synthesis", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("spectral_interpolation_algorithm", "Spectral Frequency Morphing Algorithm", 0.0, 3.0, 1.0, "algo", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("morph_interpolation_factor", "Source A to Source B Morph Position", 0.0, 1.0, 0.5, "pos", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_tilt_balance", "High-to-Low Frequency Energy Tilt", -6.0, 6.0, 0.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("formant_center_frequency_shift", "Formant Envelope Pitch Scaling Offset", 0.5, 2.0, 1.0, "scale", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spectral_smearing_time_ms", "Inter-Frame FFT Smearing & Ghosting", 0.0, 100.0, 15.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("lock_spectral_phase_coherence", "Enforce Instantaneous Phase Coherence", true, (14, 165, 233)))
        ),
        "AutoWahDirection" => Box::new(
            GenericDspNodeUi::new("AutoWahDirection", "Envelope Follower Auto-Wah Frequency Sweep Direction", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("sweep_direction_mode", "Envelope Follower Sweep Direction", 0.0, 3.0, 0.0, "dir", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("envelope_attack_time_ms", "Detector Attack Ballistics", 1.0, 100.0, 12.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("envelope_release_time_ms", "Detector Release Ballistics", 10.0, 1000.0, 180.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("filter_resonance_q", "Peak Resonance Q Sharpness", 1.0, 25.0, 8.5, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("envelope_sensitivity_db", "Input Dynamic Sensitivity Threshold", -40.0, 10.0, -14.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("invert_sweep_polarities", "Invert Sweep Polarities on High Transients", false, (14, 165, 233)))
        ),
        "FilterType" => Box::new(
            GenericDspNodeUi::new("FilterType", "Universal Biquad Direct-Form II Transposed Filter Topology Engine", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("filter_topology_type", "Biquad Filter Transfer Mode", 0.0, 6.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cutoff_center_frequency_hz", "Cutoff / Center Resonant Frequency", 20.0, 20000.0, 1000.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("resonance_q_factor", "Resonance Quality Q Factor / Bandwidth", 0.1, 30.0, 0.707, "Q", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("peaking_shelf_gain_db", "Bell Peaking / Shelf Boost Gain", -24.0, 24.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("saturation_drive_amount", "Internal Core Saturation Drive", 0.0, 1.0, 0.15, "drv", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_double_precision_64bit_eval", "64-Bit Double Precision Internal Float DSP", true, (14, 165, 233)))
        ),
        "DcOffsetRemoverFilter" => Box::new(
            GenericDspNodeUi::new("DcOffsetRemoverFilter", "Subsonic Zero-Phase DC Offset Eliminator & High-Pass Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency_hz", "High-Pass Cutoff Frequency", 1.0, 30.0, 10.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("filter_slope_steepness", "Filter Slope Steepness", 0.0, 3.0, 1.0, "slope", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("linear_phase_mode", "Linear-Phase Zero Group Delay", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dc_tracker_time_constant_sec", "DC Tracking Time Constant", 0.1, 5.0, 1.0, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bipolar_asymmetry_correction", "Correct Asymmetric Waveforms", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("infrasonic_energy_meter", "Display Infrasonic Energy Readout", true, (14, 165, 233)))
        ),
        "MasterLinearPhaseEq" => Box::new(
            GenericDspNodeUi::new("MasterLinearPhaseEq", "64-Bit Linear-Phase Mastering Equalizer & Brickwall Crossover", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("filter_bands_count", "Active Linear Phase Bands", 2.0, 12.0, 8.0, "bands", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("fir_impulse_length_taps", "FIR Convolution Tap Resolution", 0.0, 3.0, 2.0, "taps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("crossover_phase_coupling", "Adjacent Band Phase Coupling", 0.0, 1.0, 1.0, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pre_ringing_suppression_db", "Pre-Ringing Transient Suppression", -48.0, 0.0, -24.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("analog_phase_morph_ratio", "Minimum-to-Linear Phase Morph", 0.0, 1.0, 0.0, "morph", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_high_precision_64bit", "64-Bit Float Double Precision Processing", true, (14, 165, 233)))
        ),
        "DynamicResonanceSuppressor" => Box::new(
            GenericDspNodeUi::new("DynamicResonanceSuppressor", "Spectral Auto-Tracking Dynamic Resonance Suppressor & De-Ringer", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("spectral_detection_sensitivity", "Resonance Detection Sensitivity", 0.1, 1.0, 0.65, "sens", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("suppression_depth_db", "Maximum Dynamic Suppression Depth", -24.0, 0.0, -6.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sharpness_q_selectivity", "Filter Bandwidth Selectivity Q", 1.0, 50.0, 12.0, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("attack_response_time_ms", "Detector Attack Response Time", 0.5, 50.0, 5.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("release_recovery_time_ms", "Detector Release Recovery Time", 5.0, 500.0, 60.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("monitor_delta_audition", "Audition Suppressed Delta Signal Solo", false, (14, 165, 233)))
        ),
        "SpectralDeHumFilter" => Box::new(
            GenericDspNodeUi::new("SpectralDeHumFilter", "Adaptive AC Mains Hum & Harmonic Buzz Eliminator Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("mains_base_frequency_hz", "AC Mains Fundamental Frequency", 0.0, 2.0, 1.0, "base", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("harmonic_notch_count", "Tracked Harmonic Notches Count", 1.0, 32.0, 16.0, "harmonics", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("notch_bandwidth_q", "Surgical Notch Filter Q-Factor", 10.0, 100.0, 40.0, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("attenuation_notch_depth_db", "Hum Notch Attenuation Depth", -80.0, -12.0, -48.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("dynamic_harmonic_tracking", "Dynamic Frequency Drift Tracking", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("high_pass_ground_lift_hz", "Sub-Bass Highpass Ground Lift", 10.0, 60.0, 20.0, "Hz", (14, 165, 233)))
        ),
        "NonlinearJawariBridge" => Box::new(
            GenericDspNodeUi::new("NonlinearJawariBridge", "Sitar Non-Linear Curved Jawari Bridge & Tarab Sympathetic Resonator", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("bridge_curvature_profile", "Jawari Parabolic Curvature Saddle", 0.0, 3.0, 1.0, "curve", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jawari_buzz_contact_depth", "Grazing String Buzz Contact Depth", 0.0, 1.0, 0.75, "depth", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("raga_scale_tuning", "Sympathetic Tarab Raga Tuning Scale", 0.0, 6.0, 0.0, "raga", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tarab_sympathetic_coupling", "Tarab Sympathetic Acoustic Transfer", 0.0, 1.0, 0.65, "gain", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("kaddu_gourd_air_resonance", "Kaddu Gourd Helmholtz Air Cavity", 80.0, 400.0, 142.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("tabli_spruce_wood_warmth", "Flat Spruce Tabli Soundboard Warmth", 0.0, 1.0, 0.8, "warmth", (14, 165, 233)))
        ),
        "CassottoToneChamber" => Box::new(
            GenericDspNodeUi::new("CassottoToneChamber", "Cassotto Wooden Tone Chamber & Soundbox Resonator", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("chamber_acoustic_profile", "Cassotto Tone Chamber Geometry Profile", 0.0, 4.0, 0.0, "profile", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cassotto_warmth_factor", "Low-Mid Cavity Formant Warmth", 0.0, 1.0, 0.82, "warmth", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_harmonic_attenuation_db", "Upper Metallic Overtones Attenuation", -36.0, 0.0, -18.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("chamber_volume_liters", "Internal Chamber Enclosure Volume", 0.5, 8.0, 2.4, "L", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reedblock_air_coupling", "Reedblock to Chamber Air Coupling", 0.1, 1.0, 0.7, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("box_wood_resonance_q", "Cavity Air Resonance Q Factor", 1.0, 10.0, 3.5, "Q", (14, 165, 233)))
        ),
        "WoodwindToneholeGrid" => Box::new(
            GenericDspNodeUi::new("WoodwindToneholeGrid", "Woodwind Tonehole Lattice Acoustic Scattering Junction", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("active_fingering_pattern", "Acoustic Woodwind Fingering State", 0.0, 4.0, 0.0, "fingering", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tonehole_chimney_height_mm", "Tonehole Chimney Height / Wall", 1.0, 8.0, 2.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tonehole_inner_radius_mm", "Tonehole Aperture Inner Radius", 1.5, 8.0, 4.5, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("radiation_loss_damping", "Open Tonehole Acoustic Radiation Damping", 0.0, 1.0, 0.45, "loss", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("end_correction_ratio", "Aperture Acoustic End Correction", 0.2, 1.5, 0.61, "delta", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("bore_thermal_viscous_losses", "Bore Wall Thermal Viscous Loss", 0.01, 0.5, 0.08, "loss/m", (14, 165, 233)))
        ),
        "AcousticHornReflection" => Box::new(
            GenericDspNodeUi::new("AcousticHornReflection", "Acoustic Horn Bell Impedance Matcher & Flare Radiator", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("horn_flare_geometry", "Acoustic Flare Geometry Curve", 0.0, 3.0, 0.0, "geom", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bell_opening_radius_cm", "Bell Aperture Mouth Radius", 2.0, 40.0, 12.5, "cm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("horn_axial_length_cm", "Horn Axial Flare Length", 10.0, 200.0, 65.0, "cm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("flare_cutoff_frequency_hz", "Calculated Radiation Cutoff Freq", 100.0, 1500.0, 380.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("radiation_directivity_factor", "High-Frequency Axial Directivity", 0.0, 1.0, 0.7, "dir", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("viscous_throat_wall_loss", "Throat Wall Viscous Dissipation", 0.01, 0.5, 0.06, "loss", (14, 165, 233)))
        ),
        "SoundboardBridgeCoupler" => Box::new(
            GenericDspNodeUi::new("SoundboardBridgeCoupler", "Spruce Soundboard Downbearing Bridge Impedance Matrix", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("spruce_grain_orientation", "Orthotropic Spruce Plate Grain Profile", 0.0, 3.0, 1.0, "grain", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bridge_downbearing_angle_deg", "Bridge Downbearing Break Angle", 0.5, 6.0, 2.2, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soundboard_rib_stiffening", "Perpendicular Rib Stiffening Profile", 0.1, 1.0, 0.65, "stiff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("plate_modal_density_cutoff_hz", "Plate Modal Transition Frequency", 100.0, 1200.0, 450.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bridge_admittance_mobility", "Bridge Mechanical Mobility Admittance", 0.01, 0.8, 0.18, "mob", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("soundboard_rim_clamping_stiffness", "Rim Perimeter Boundary Clamping", 0.1, 1.0, 0.75, "clamp", (14, 165, 233)))
        ),
        "SpectralTransientIsolator" => Box::new(
            GenericDspNodeUi::new("SpectralTransientIsolator", "High-Resolution STFT Transient/Tonal Splitter & Isolator", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("transient_threshold_sensitivity", "Transient Detection Sensitivity", 0.1, 1.0, 0.55, "sens", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("separation_smoothness_ms", "Spectral Mask Temporal Smoothing", 0.5, 50.0, 8.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_fft_resolution", "STFT Transform Window Resolution", 0.0, 3.0, 1.0, "res", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transient_boost_db", "Isolated Transient Channel Gain", -24.0, 18.0, 0.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tonal_decay_preservation", "Tonal Resonance Sustain Preservation", 0.0, 1.0, 0.85, "pres", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("audition_transient_channel_only", "Audition Separated Transient Solo", false, (14, 165, 233)))
        ),
        "BesselLinearPhaseCrossover" => Box::new(
            GenericDspNodeUi::new("BesselLinearPhaseCrossover", "Linear-Phase Bessel Multi-Band Crossover Splitter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("crossover_split_frequency_hz", "Band Crossover Split Frequency", 60.0, 8000.0, 450.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("fir_tap_order", "FIR Impulse Kernel Resolution", 0.0, 3.0, 1.0, "taps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stopband_attenuation_db", "Stopband Rejection Attenuation", -96.0, -24.0, -60.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sub_band_phase_alignment_deg", "Crossover Band Phase Alignment", -180.0, 180.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transient_smear_damping", "Pre-Ringing Smear Damping Factor", 0.0, 1.0, 0.7, "damp", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_band_phase_inversion", "Invert Split Band Polarity", false, (14, 165, 233)))
        ),
        "DynamicPhaseRotator" => Box::new(
            GenericDspNodeUi::new("DynamicPhaseRotator", "Vocal Crest-Factor Phase Rotation & Asymmetry Optimizer", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("center_rotation_frequency_hz", "Phase Rotation Center Frequency", 50.0, 1000.0, 160.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("allpass_cascade_stages", "Allpass Filter Cascaded Stages", 0.0, 3.0, 1.0, "stages", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase_angle_shift_deg", "Manual Phase Shift Angle", 0.0, 180.0, 90.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("dynamic_pitch_tracking_lock", "Pitch-Tracked Center Frequency Lock", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("highpass_rumble_cutoff_hz", "Sub-Sonic DC Rumble Highpass Cutoff", 10.0, 80.0, 30.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("peak_crest_factor_reduction_db", "Target Crest Factor Headroom Gain", 0.5, 6.0, 2.5, "dB", (14, 165, 233)))
        ),
        "ResonantCombLatticeFilter" => Box::new(
            GenericDspNodeUi::new("ResonantCombLatticeFilter", "Multi-Tap Resonant Comb Lattice & Allpass Dispersion Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("fundamental_comb_tuning_hz", "Lattice Fundamental Tuning", 20.0, 2000.0, 146.83, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("feedback_comb_gain", "Lattice Feedback Gain", -0.99, 0.99, 0.88, "fb", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("allpass_dispersion_stages", "Allpass Delay Dispersion Stages", 0.0, 3.0, 1.0, "stg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("damping_high_frequency_hz", "Internal High-Cut Loss Damping", 500.0, 20000.0, 6500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_comb_cross_coupling", "Stereo Channel Cross-Coupling", 0.0, 1.0, 0.35, "cross", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("feedforward_ratio", "Feedforward Direct Interference", -1.0, 1.0, 0.5, "ff", (14, 165, 233)))
        ),
        "LinearPhaseMultibandSplitter" => Box::new(
            GenericDspNodeUi::new("LinearPhaseMultibandSplitter", "5-Band Zero-Phase FIR Mastering Crossover Splitter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("crossover_1_sub_bass_hz", "Band 1/2 Sub-Bass Split Frequency", 40.0, 200.0, 90.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("crossover_2_low_mid_hz", "Band 2/3 Low-Mid Split Frequency", 150.0, 800.0, 350.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("crossover_3_mid_high_hz", "Band 3/4 Mid-High Split Frequency", 800.0, 4000.0, 2400.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("crossover_4_air_band_hz", "Band 4/5 High Air Split Frequency", 4000.0, 16000.0, 8500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fir_filter_taps_count", "Linear-Phase FIR Filter Kernel Length", 0.0, 3.0, 2.0, "taps", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("solo_active_band_channel", "Band Monitoring & Audition Solo", 0.0, 5.0, 0.0, "solo", (14, 165, 233)))
        ),
        "BilinearDiodeLadderFilter" => Box::new(
            GenericDspNodeUi::new("BilinearDiodeLadderFilter", "4-Pole Bilinear Transform Non-Linear Diode Ladder Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_log("cutoff_frequency_hz", "Filter Cutoff Frequency", 20.0, 20000.0, 850.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_amount", "Feedback Resonance Intensity", 0.0, 1.0, 0.65, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("diode_thermal_voltage_mv", "Diode Junction Thermal Voltage", 15.0, 45.0, 26.0, "mV", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("diode_saturation_drive_db", "Diode Ladder Input Overdrive", 0.0, 24.0, 4.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("slope_topology_mode", "Ladder Pole Configuration", 0.0, 3.0, 0.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_zdf_anti_cramping", "Zero-Delay Feedback Anti-Cramping", true, (14, 165, 233)))
        ),
        "PiezoelectricCrystalFilter" => Box::new(
            GenericDspNodeUi::new("PiezoelectricCrystalFilter", "High-Q Quartz Crystal Lattice Bandpass Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("crystal_center_freq_hz", "Motional Series Resonant Frequency", 100.0, 18000.0, 1000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("motional_q_factor", "Quartz Crystal Mechanical Quality Factor Q", 100.0, 50000.0, 5000.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("parallel_resonance_offset_cents", "Anti-Resonant Pole Frequency Offset", 5.0, 200.0, 35.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("crystal_electrode_capacitance_pf", "Holder Electrostatic Shunt Capacitance", 1.0, 50.0, 7.5, "pF", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("drive_level_nonlinearity", "High-Drive Crystal Nonlinear Elasticity", 0.0, 1.0, 0.25, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("temperature_drift_ppm", "Ambient Temperature Frequency Drift", -50.0, 50.0, 0.0, "ppm", (14, 165, 233)))
        ),
        "PhaseAlignedStereoCrossover" => Box::new(
            GenericDspNodeUi::new("PhaseAlignedStereoCrossover", "All-Pass Phase-Compensated Linear Crossover Matrix", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("low_crossover_freq_hz", "Sub/Low Splitting Crossover Frequency", 40.0, 250.0, 90.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mid_crossover_freq_hz", "Low-Mid/High-Mid Crossover Frequency", 250.0, 2500.0, 800.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_crossover_freq_hz", "High-Mid/Treble Crossover Frequency", 2500.0, 12000.0, 4500.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("filter_slope_steepness", "Crossover Filter Slope Order", 0.0, 2.0, 1.0, "slope", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("delay_phase_fine_trim_us", "Sub-Sample Inter-Band Phase Alignment Trim", -500.0, 500.0, 0.0, "us", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_allpass_phase_matching", "Cascaded All-Pass Group Delay Equalization", true, (14, 165, 233)))
        ),
        "BilinearStateVariableMorphFilter" => Box::new(
            GenericDspNodeUi::new("BilinearStateVariableMorphFilter", "Zero-Delay Feedback State-Variable Morphing Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency_hz", "Filter Corner Cutoff Frequency", 10.0, 22000.0, 1500.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_q_factor", "Resonance Peak Quality Factor (Q)", 0.5, 30.0, 2.8, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("morph_crossfade_ratio", "Continuous Morph Interpolation Ratio", 0.0, 1.0, 0.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("drive_saturation_gain", "Nonlinear Diode Feedback Drive", 1.0, 10.0, 1.5, "drv", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("keytrack_pitch_scaling", "Keyboard Pitch Tracking Amount", 0.0, 2.0, 1.0, "amt", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_analog_saturation", "Model Diode Soft Clipping Non-Linearity", true, (14, 165, 233)))
        ),
        "HarmonicResonanceCombBank" => Box::new(
            GenericDspNodeUi::new("HarmonicResonanceCombBank", "64-Tap Tuned Harmonic Comb Filter Resonator Bank", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("fundamental_frequency_hz", "Base Harmonic Series Pitch", 20.0, 2000.0, 110.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("comb_decay_time_seconds", "Resonant Ringing Decay Time", 0.05, 10.0, 1.5, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_damping_hz", "Feedback High Frequency Damping", 500.0, 20000.0, 6000.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("odd_even_harmonic_balance", "Odd vs Even Harmonic Tooth Balance", -1.0, 1.0, 0.0, "bal", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_comb_detune_cents", "Stereo Comb Spread Detuning", 0.0, 50.0, 8.0, "cents", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("bipolar_comb_phase_invert", "Invert Feedback Polarity (Peak/Notch)", false, (14, 165, 233)))
        ),
        "LinearPhaseMultibandIsolator" => Box::new(
            GenericDspNodeUi::new("LinearPhaseMultibandIsolator", "5-Band FIR Linear-Phase Frequency Isolator & Crossover", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("crossover_low_hz", "Sub / Bass Crossover Frequency", 40.0, 400.0, 120.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("crossover_low_mid_hz", "Low-Mid / Mid Crossover Frequency", 200.0, 2000.0, 600.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("crossover_high_mid_hz", "Mid / High-Mid Crossover Frequency", 1000.0, 8000.0, 3200.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("crossover_high_hz", "Presence / Air Crossover Frequency", 4000.0, 16000.0, 9000.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fir_filter_order_taps", "FIR Filter Kernel Length Mode", 0.0, 2.0, 1.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_pre_ringing_suppression", "Psychoacoustic Pre-Ringing Suppression", true, (14, 165, 233)))
        ),
        "MicrotonalSpectralResonatorBank" => Box::new(
            GenericDspNodeUi::new("MicrotonalSpectralResonatorBank", "MTS-ESP Microtonal Spectral Resonator Filter Bank", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("fundamental_anchor_pitch_hz", "Concert Root Tuning Pitch (A4)", 20.0, 1000.0, 220.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonator_q_bandwidth", "Resonant Tooth Quality Factor (Q)", 2.0, 200.0, 45.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("resonance_ringdown_decay_seconds", "Harmonic Resonator Ringdown Time", 0.1, 15.0, 2.5, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tuning_scale_selection", "Microtonal Scale Mode", 0.0, 5.0, 0.0, "scale", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("excitation_input_gain_db", "Excitation Signal Drive Gain", -24.0, 12.0, 0.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_mts_esp_realtime_tuning_sync", "MTS-ESP Dynamic Tuning Broadcast Sync", true, (14, 165, 233)))
        ),
        "BesselFilterArrayEqualizer" => Box::new(
            GenericDspNodeUi::new("BesselFilterArrayEqualizer", "Maximally Flat Linear Delay Bessel Filter Array EQ", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("low_shelf_cutoff_frequency_hz", "Bessel Low-Shelf Corner Frequency", 20.0, 500.0, 80.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("low_shelf_gain_boost_db", "Bessel Low-Shelf Gain Adjustment", -18.0, 18.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("parametric_mid_frequency_hz", "Bessel Mid-Band Center Frequency", 200.0, 8000.0, 1200.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("parametric_mid_gain_db", "Bessel Mid-Band Gain Adjustment", -18.0, 18.0, 0.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_shelf_cutoff_frequency_hz", "Bessel High-Shelf Corner Frequency", 2000.0, 20000.0, 8000.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_analog_phase_matching", "Analog Group Delay Symmetrical Match", true, (14, 165, 233)))
        ),
        "SallenKeyResonantFilter" => Box::new(
            GenericDspNodeUi::new("SallenKeyResonantFilter", "Discrete Sallen-Key 12 dB/Oct Dual-Pole Resonant Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("filter_cutoff_frequency_hz", "Sallen-Key Cutoff Corner Frequency", 15.0, 22000.0, 1200.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_q_factor", "Filter Resonance Quality Factor (Q)", 0.5, 25.0, 2.5, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("op_amp_saturation_drive", "Op-Amp Slew & Voltage Clipping Drive", 1.0, 10.0, 1.2, "drv", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("filter_key_tracking_amount", "MIDI Note Pitch Cutoff Tracking", 0.0, 2.0, 1.0, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("filter_response_mode", "Filter Response Topology", 0.0, 2.0, 0.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_soft_diode_feedback_clip", "Diode Clipper Feedback Stabilization", true, (14, 165, 233)))
        ),
        "StateVariableMorphLadderFilter" => Box::new(
            GenericDspNodeUi::new("StateVariableMorphLadderFilter", "Cascaded Transistor Ladder & 4-Pole State-Variable Hybrid Morphing Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency_hz", "Master Filter Cutoff Frequency", 10.0, 22000.0, 1200.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_q_feedback", "Resonant Peak Q Feedback Ratio", 0.5, 25.0, 2.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("filter_topology_morph_ratio", "Continuous Topology Mode Morph", 0.0, 3.0, 0.0, "mode", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transistor_saturation_drive", "Transistor Ladder Input Overdrive", 0.0, 1.0, 0.25, "drive", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("self_oscillation_damping", "Self-Oscillation Peak Limiter Damping", 0.0, 1.0, 0.6, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_zero_delay_feedback", "Zero-Delay Feedback (ZDF) Trapezoidal Solver", true, (14, 165, 233)))
        ),
        "SpectralPeakTrackingFilter" => Box::new(
            GenericDspNodeUi::new("SpectralPeakTrackingFilter", "Autonomous Fundamental & Spectral Peak Tracking Adaptive Dynamic Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("pitch_tracking_sensitivity", "Pitch Tracker Detector Sensitivity", 0.1, 1.0, 0.85, "sens", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tracking_bandwidth_q", "Bandwidth Resonance Q Factor", 1.0, 30.0, 8.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("peak_boost_cut_gain_db", "Tracked Frequency Boost / Cut Gain", -18.0, 18.0, 4.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tracking_glide_speed_ms", "Pitch Tracking Slewing Time", 1.0, 200.0, 25.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("harmonic_tracking_order", "Tracked Harmonic Overtone Target Mode", 0.0, 3.0, 0.0, "ord", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("freeze_tracked_frequency", "Freeze Current Center Frequency", false, (14, 165, 233)))
        ),
        "ResonantDiodeLadderFilter" => Box::new(
            GenericDspNodeUi::new("ResonantDiodeLadderFilter", "TB-303 Style 18/24 dB Diode Ladder Lowpass Filter with Saturation", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency_hz", "Diode Ladder Cutoff Frequency", 20.0, 18000.0, 1500.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_feedback_q", "Acid Squelch Resonance Q Peak", 0.5, 30.0, 4.5, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("diode_conduction_saturation", "Diode Conduction Soft Saturation", 0.0, 1.0, 0.45, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("highpass_bass_bleed_compensation", "Resonance Low-End Pass-Through Bleed", 0.0, 1.0, 0.3, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("envelope_modulation_depth", "Filter Cutoff Envelope Modulation", -1.0, 1.0, 0.6, "amt", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_exponential_thermal_drift", "Analog Thermal Component Drift", true, (14, 165, 233)))
        ),
        "MultibandMidSideEqualizer" => Box::new(
            GenericDspNodeUi::new("MultibandMidSideEqualizer", "5-Band Precision Mastering Mid/Side Minimum Phase EQ", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("mid_low_shelf_gain_db", "Mid Channel Sub Bass Shelf Gain", -12.0, 12.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("side_high_shelf_gain_db", "Side Channel Air Band Shelf Gain", -12.0, 12.0, 1.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mid_presence_bell_hz", "Mid Channel Vocal Presence Frequency", 1000.0, 8000.0, 3200.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("side_presence_bell_hz", "Side Channel Width Focus Frequency", 1000.0, 8000.0, 5500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mono_low_cutoff_hz", "Mono Low Bass Guard Cutoff Frequency", 20.0, 200.0, 75.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("solo_side_channel_monitoring", "Solo Side Channel Stereo Difference", false, (14, 165, 233)))
        ),
        "BiquadFormantMorphFilter" => Box::new(
            GenericDspNodeUi::new("BiquadFormantMorphFilter", "3-Vowel Morphing Triple-Biquad Vocal Resonator", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("vowel_morph_xy_coordinate", "2D Formant Vowel Coordinate (A-E-I-O-U)", 0.0, 4.0, 1.2, "pos", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("formant_q_bandwidth_focus", "Formant Peak Resonant Sharpness (Q)", 2.0, 35.0, 12.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("nasal_cavity_anti_resonance_db", "Nasal Cavity Anti-Resonant Notch Depth", -24.0, 0.0, -6.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("throat_vocal_tract_length_cm", "Acoustic Vocal Tract Length", 10.0, 24.0, 17.5, "cm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("morph_transition_slew_ms", "Vowel Transition Slewing Speed", 5.0, 300.0, 45.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_parallel_formant_routing", "Parallel vs Series Filter Architecture", true, (14, 165, 233)))
        ),
        "LinearPhaseTiltEqualizer" => Box::new(
            GenericDspNodeUi::new("LinearPhaseTiltEqualizer", "Zero-Phase 180-Degree Pivot Spectral Balance & Sub Sentry", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("tilt_pivot_frequency_hz", "Spectral Tilt Center Pivot Frequency", 200.0, 3000.0, 1000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spectral_tilt_slope_db_oct", "Spectral Tilt Slope Angle", -6.0, 6.0, 1.5, "dB/oct", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sub_acoustic_infrasound_cutoff_hz", "Infrasonic Sub-Bass High-Pass Cutoff", 15.0, 60.0, 25.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("air_band_lift_gain_db", "Ultra-High Air Band Radiance Shelf", -6.0, 12.0, 2.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fir_filter_order_taps", "Linear-Phase FIR Convolution Length Mode", 0.0, 2.0, 1.0, "taps", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("bypass_phase_linearization", "Minimum Phase Low-Latency Mode", false, (14, 165, 233)))
        ),
        "ResonantMoogLadderDualCutoff" => Box::new(
            GenericDspNodeUi::new("ResonantMoogLadderDualCutoff", "Dual-Slope Transistor Ladder Filter with Asymmetric Diode Saturation", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("ladder_cutoff_frequency_hz", "Transistor Ladder Cutoff Frequency", 15.0, 22000.0, 850.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_feedback_intensity", "Ladder Self-Oscillation Resonance", 0.0, 4.0, 1.8, "res", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("passband_gain_loss_compensation", "Bass Passband Drop Compensation", 0.0, 1.0, 0.75, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("ladder_drive_saturation_db", "Input Differential Amplifier Drive", 0.0, 24.0, 6.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("slope_steepness_db_oct", "Ladder Slope Filter Order Mode", 0.0, 2.0, 2.0, "pole", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_self_oscillation_limiter", "Soft-Saturating Feedback Peak Limiter", true, (14, 165, 233)))
        ),
        "MetamaterialNegativeIndexFilter" => Box::new(
            GenericDspNodeUi::new("MetamaterialNegativeIndexFilter", "Negative Effective Bulk Modulus Acoustic Metamaterial Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("negative_modulus_center_freq_hz", "Metamaterial Negative Modulus Center", 100.0, 15000.0, 1250.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("metamaterial_bandgap_width_cents", "Acoustic Bandgap Rejection Bandwidth", 50.0, 2400.0, 450.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("effective_refractive_index", "Effective Acoustic Refractive Index (n)", -5.0, -0.1, -1.2, "n", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("subwavelength_labyrinth_cells", "Labyrinth Unit Cell Cascades", 2.0, 16.0, 6.0, "cells", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("evanescent_wave_amplification_db", "Evanescent Subwavelength Amplification", 0.0, 24.0, 6.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_backward_phase_propagation", "Backward Wave Phase Propagation Mode", true, (14, 165, 233)))
        ),
        "AutomatedDynamicPsychoacousticEq" => Box::new(
            GenericDspNodeUi::new("AutomatedDynamicPsychoacousticEq", "Automated Psychoacoustic Spectral Masking & Collision Dynamic EQ", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("masking_detection_sensitivity", "Critical Bark Masking Detection Sens", 0.1, 2.0, 1.0, "sens", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("dynamic_carve_max_cut_db", "Maximum Dynamic Spectral Cut Depth", 0.0, 18.0, 6.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("critical_band_bark_resolution", "Auditory Filter Bank Bark Resolution", 1.0, 24.0, 12.0, "bands", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dynamic_attack_recovery_ms", "Dynamic Carving Attack & Recovery Time", 5.0, 500.0, 65.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sidechain_unmask_listening_focus", "External Sidechain Unmask Priority", 0.0, 1.0, 0.5, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_equal_loudness_fletcher_munson", "ISO 226 Fletcher-Munson Equal Loudness", true, (14, 165, 233)))
        ),
        "AsymmetricClippingDiodeLadder" => Box::new(
            GenericDspNodeUi::new("AsymmetricClippingDiodeLadder", "Asymmetric Germanium Diode Ladder Resonant Lowpass Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("filter_cutoff_frequency_hz", "Ladder Filter Cutoff Frequency", 20.0, 20000.0, 1200.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ladder_resonance_q", "Four-Pole Feedback Resonance", 0.0, 10.0, 3.5, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("diode_drive_saturation", "Diode Stage Non-Linear Saturation", 0.0, 24.0, 8.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("germanium_forward_voltage_drop", "Diode Forward Voltage Drop (Vf)", 0.1, 0.8, 0.28, "V", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("thermal_drift_detuning_cents", "Diode Junction Thermal Drift", 0.0, 50.0, 5.0, "cents", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_self_oscillation_limiting", "Limit Self-Oscillation Peak Amplitude", true, (14, 165, 233)))
        ),
        "CavityResonanceFormantFilter" => Box::new(
            GenericDspNodeUi::new("CavityResonanceFormantFilter", "Coupled Acoustic Cavity Multi-Chamber Formant Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cavity_f1_pharyngeal_cutoff_hz", "Pharyngeal Cavity Formant F1", 150.0, 1200.0, 500.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cavity_f2_oral_chamber_cutoff_hz", "Oral Cavity Formant F2", 500.0, 3500.0, 1800.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cavity_f3_nasal_coupling_cutoff_hz", "Nasal Apex Formant F3", 1800.0, 6000.0, 2800.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("inter_cavity_acoustic_coupling", "Inter-Chamber Acoustic Impedance Coupling", 0.0, 1.0, 0.45, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vocal_tract_wall_damping_loss", "Compliant Wall Flesh Absorption Loss", 0.01, 0.99, 0.18, "loss", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_nasal_velum_port_bypass", "Nasal Port Velum Anti-Resonances", false, (14, 165, 233)))
        ),
        "ResonantPhasedCombArray" => Box::new(
            GenericDspNodeUi::new("ResonantPhasedCombArray", "Stereo Cross-Feedback Phased Comb Resonator Array", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("comb_pitch_fundamental_hz", "Comb Tooth Fundamental Frequency", 20.0, 4000.0, 220.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("feedback_resonance_amount", "Regenerative Comb Feedback Ratio", -0.99, 0.99, 0.88, "fb", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stereo_cross_coupling_ratio", "Stereo Cross-Coupled Channel Feedback", 0.0, 1.0, 0.35, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_damping_cutoff_hz", "Feedback High-Frequency Damping", 1000.0, 20000.0, 8500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fractional_delay_detune_cents", "Stereo Delay Fractional Detune Offset", 0.0, 100.0, 12.0, "ct", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_allpass_phase_dispersion_chain", "Allpass Phase Dispersive Bell Cascade", true, (14, 165, 233)))
        ),
        "NonlinearWaveguideFeedbackComb" => Box::new(
            GenericDspNodeUi::new("NonlinearWaveguideFeedbackComb", "Nonlinear Waveguide Feedback Comb Resonator", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("comb_delay_time_ms", "Resonant Comb Delay Base Period", 0.1, 100.0, 12.5, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("feedback_saturation_gain_db", "Feedback Nonlinear Saturation Drive", 0.0, 24.0, 6.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("damping_lowpass_cutoff_hz", "Feedback Damping Lowpass Cutoff", 200.0, 20000.0, 6500.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cross_channel_phase_inversion", "Stereo Anti-Phase Cross-Feedback", 0.0, 1.0, 0.25, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cubic_nonlinearity_blend", "Odd Harmonic Cubic Distortion Ratio", 0.0, 1.0, 0.4, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dc_blocking_filter", "Feedback DC-Blocking Highpass", true, (14, 165, 233)))
        ),
        "MultiResonanceFormantBank" => Box::new(
            GenericDspNodeUi::new("MultiResonanceFormantBank", "8-Pole Parallel Acoustic Formant Filter Bank", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("vowel_phoneme_morph", "Anthropomorphic Vowel Phoneme Morph", 0.0, 5.0, 1.0, "vowel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("formant_bandwidth_q", "Formant Peak Resonance Sharpness", 1.0, 30.0, 8.5, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("formant_shift_semitones", "Global Formant Transposition", -24.0, 24.0, 0.0, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("nasal_cavity_coupling_ratio", "Nasal Cavity Velum Anti-Resonance", 0.0, 1.0, 0.3, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("formant_even_odd_blend", "Even vs Odd Formant Harmonic Bias", -1.0, 1.0, 0.0, "bal", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_linear_phase_anti_comb", "Linear-Phase Inter-Pole Phase Alignment", true, (14, 165, 233)))
        ),
        "ZeroPhaseLinearMasteringEqualizer" => Box::new(
            GenericDspNodeUi::new("ZeroPhaseLinearMasteringEqualizer", "8-Band Zero-Phase Linear-Phase Mastering EQ", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("fir_impulse_length_samples", "Linear Phase FIR Partition Window", 1024.0, 16384.0, 8192.0, "smp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pre_ringing_suppression_pct", "Psychoacoustic Pre-Echo Suppressor", 0.0, 100.0, 75.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sub_low_band_gain_db", "Band 1 Sub-Bass Precision Gain", -18.0, 18.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mid_presence_band_gain_db", "Band 4 Vocal Presence Center Gain", -18.0, 18.0, 0.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_air_band_gain_db", "Band 8 Ultra-High Air Silk Gain", -18.0, 18.0, 1.2, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dual_mono_stereo_unlink", "Dual-Mono Channel Independent Processing", false, (14, 165, 233)))
        ),
        "MorphingStateVariableLadderFilter" => Box::new(
            GenericDspNodeUi::new("MorphingStateVariableLadderFilter", "Morphing State-Variable Ladder Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency_hz", "Filter Cutoff Frequency", 20.0, 20000.0, 1200.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_emphasis_q", "Resonant Peak Resonance Q", 0.5, 30.0, 3.5, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("filter_topology_morph_position", "Topology Morph (LP -> BP -> HP -> Notch)", 0.0, 3.0, 0.0, "mode", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("resonance_diode_saturation_drive", "Diode Feedback Soft-Clipper Drive", 0.0, 18.0, 4.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("slope_steepness_poles", "Filter Attenuation Slope (6/12/18/24 dB/oct)", 1.0, 4.0, 4.0, "poles", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_analog_drift_warmth", "Thermal Component Drift Warmth", true, (14, 165, 233)))
        ),
        "FerrofluidMagneticViscosityAbsorber" => Box::new(
            GenericDspNodeUi::new("FerrofluidMagneticViscosityAbsorber", "Ferrofluid Magnetic Core Variable-Q Notch Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("electromagnet_flux_density_tesla", "Magnetic Field Flux Density", 0.0, 2.5, 0.85, "T", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("nanoparticle_carrier_viscosity_cst", "Carrier Fluid Kinematic Viscosity", 1.0, 100.0, 25.0, "cSt", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("filter_center_frequency_hz", "Active Resonant Center Frequency", 50.0, 16000.0, 1200.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("magnetic_shear_damping_q", "Magnetic Rheological Q Resonance", 0.5, 40.0, 8.5, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("filter_notch_attenuation_depth_db", "Rejection Notch Attenuation Depth", -60.0, 0.0, -36.0, "dB", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_magnetic_hysteresis_loop", "Magnetic Core Hysteresis Saturation", true, (34, 197, 94)))
        ),
        "NonlinearDiodeLadderStereoFilter" => Box::new(
            GenericDspNodeUi::new("NonlinearDiodeLadderStereoFilter", "Vintage EMS Diode Ladder Filter with Voltage Sag", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency_hz", "Ladder Filter Cutoff Frequency", 20.0, 20000.0, 1400.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonance_self_oscillation", "Diode Ladder Q Resonance", 0.0, 1.2, 0.75, "res", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("diode_thermal_voltage_mv", "Diode Junction Thermal Voltage Ut", 20.0, 35.0, 26.0, "mV", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("input_overdrive_saturation_db", "Input Preamp Diode Clipping Drive", -12.0, 36.0, 6.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("power_rail_voltage_sag_pct", "Power Rail Dynamic Voltage Sag", 0.0, 1.0, 0.3, "%", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_stereo_spread_offset", "Dual Channel Stereo Cutoff Spread", true, (34, 197, 94)))
        ),
        "AdaptiveFormantMorphingResonator" => Box::new(
            GenericDspNodeUi::new("AdaptiveFormantMorphingResonator", "Vocal Tract Vowel Space Morphing Formant Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("vowel_phoneme_position_x", "Front-to-Back Vowel Position (X)", -1.0, 1.0, 0.0, "pos", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vowel_tongue_height_position_y", "Open-to-Close Tongue Height (Y)", -1.0, 1.0, 0.35, "pos", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("formant_bandwidth_q_scaling", "Resonant Formant Peak Q Sharpness", 0.5, 20.0, 6.0, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("nasal_cavity_anti_resonance_hz", "Velopharyngeal Nasal Antizero", 800.0, 3000.0, 1400.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("throat_formant_depth_db", "Subglottal Throat Resonance Gain", 0.0, 24.0, 12.0, "dB", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_vocal_tract_lip_radiation", "Spherical Lip Aperture Radiation", true, (34, 197, 94)))
        ),
        "ResonantCapacitorSwitchedLadderFilter" => Box::new(
            GenericDspNodeUi::new("ResonantCapacitorSwitchedLadderFilter", "Switched-Capacitor Discrete Analog Emulation Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("filter_cutoff_clock_frequency_hz", "Switching Master Clock Cutoff", 20.0, 20000.0, 2200.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("switched_capacitor_charge_q", "Resonance Feedback Q Factor", 0.5, 30.0, 8.5, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("clock_leakage_feedthrough_db", "MOSFET Clock Feedthrough Leakage", -80.0, -12.0, -42.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("charge_transfer_nonlinearity", "Nonlinear Switch On-Resistance", 0.01, 1.0, 0.22, "ron", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_feedback_damping", "High-Frequency Self-Oscillation Damping", 0.01, 0.5, 0.08, "loss", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_discrete_charge_injection", "Dynamic Charge Injection Modeling", true, (34, 197, 94)))
        ),
        "MorphingEllipticCauerLadderFilter" => Box::new(
            GenericDspNodeUi::new("MorphingEllipticCauerLadderFilter", "Morphing Elliptic / Cauer Active Ladder Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("filter_cutoff_frequency_hz", "Elliptic Filter Cutoff Frequency", 20.0, 20000.0, 1800.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("passband_equiripple_db", "Passband Ripple Toleration", 0.01, 3.0, 0.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stopband_attenuation_floor_db", "Stopband Rejection Floor", 24.0, 96.0, 60.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("resonance_pole_q_factor", "Cutoff Resonance Peak Q Factor", 0.5, 25.0, 4.5, "Q", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("morph_filter_topology_type", "Filter Response Shape Morph (LP to HP)", 0.0, 2.0, 0.0, "type", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_zero_delay_feedback", "Zero-Delay Feedback (ZDF) Solvers", true, (34, 197, 94)))
        ),
        "DualPeakFormantVowelBiquadFilter" => Box::new(
            GenericDspNodeUi::new("DualPeakFormantVowelBiquadFilter", "Dual-Peak Vocal Vowel Formant Biquad Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("formant_f1_frequency_hz", "Formant F1 Frequency (Jaw Opening)", 200.0, 1200.0, 650.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("formant_f2_frequency_hz", "Formant F2 Frequency (Tongue Shape)", 500.0, 3500.0, 1800.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("formant_q_sharpness_factor", "Formant Resonant Peak Sharpness Q", 1.0, 30.0, 8.0, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vowel_crossfade_morph_index", "Vowel Preset Morph (A-E-I-O-U)", 0.0, 4.0, 0.0, "morph", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("throat_resonance_saturation_db", "Subglottic Throat Drive Saturation", 0.0, 24.0, 5.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_speech_lip_radiation_boost", "High-Frequency Lip Radiation (+6dB)", true, (34, 197, 94)))
        ),
        "SpectralFormantMorphingVowelMatrix" => Box::new(
            GenericDspNodeUi::new("SpectralFormantMorphingVowelMatrix", "Multi-Vowel 5-Formant Dynamic Morphing Matrix", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("vowel_xy_space_interpolation_x", "Vowel Space Dimension X (Front-Back)", 0.0, 1.0, 0.35, "pos", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vowel_xy_space_interpolation_y", "Vowel Space Dimension Y (High-Low)", 0.0, 1.0, 0.65, "pos", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("larynx_tract_length_scaling", "Vocal Tract Physical Length Scale", 0.7, 1.4, 1.0, "scale", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("formant_bandwidth_q_scaling", "Formant Resonance Bandwidth Q", 0.5, 8.0, 2.8, "Q", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("nasal_cavity_anti_resonance_depth_db", "Velopharyngeal Nasal Anti-Pole Depth", -24.0, 0.0, -8.0, "dB", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_formant_glottal_coupling", "Dynamic Fundamental Pitch Coupling", true, (34, 197, 94)))
        ),
        "MultibandSpectralDeEsserDynamic" => Box::new(
            GenericDspNodeUi::new("MultibandSpectralDeEsserDynamic", "Linear-Phase Dynamic Sibilance Spectral De-Esser", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("sibilance_detection_center_hz", "De-Esser Detection Frequency Center", 3000.0, 12000.0, 6800.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dynamic_reduction_threshold_db", "Sibilance Suppression Threshold", -36.0, 0.0, -18.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("attenuation_range_limit_db", "Maximum De-Essing Attenuation Depth", -24.0, 0.0, -9.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sibilance_bandwidth_q_width", "Detection Filter Bandwidth Q Factor", 0.5, 5.0, 1.6, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("deesser_attack_lookahead_ms", "Lookahead Transient Buffer Delay", 0.0, 10.0, 2.5, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_listen_sibilance_delta_mode", "Listen Sibilance Delta Solo Audition", false, (34, 197, 94)))
        ),
        "MorphingStateVariableLadderCombFilter" => Box::new(
            GenericDspNodeUi::new("MorphingStateVariableLadderCombFilter", "Hybrid ZDF SVF & Resonant Comb Filter Matrix", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("filter_cutoff_frequency_hz", "ZDF Filter Master Cutoff Frequency", 20.0, 20000.0, 1200.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonance_peak_q_factor", "State Variable Resonance Peak (Q)", 0.5, 25.0, 3.8, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("comb_delay_frequency_tuning_hz", "Feedback Comb Resonant Pitch Tuning", 20.0, 5000.0, 240.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("comb_recirculation_feedback", "Comb Loop Resonance Feedback Ratio", -0.99, 0.99, 0.78, "fdbk", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("svf_to_comb_morph_blend", "SVF to Comb Filter Morphology Blend", 0.0, 1.0, 0.5, "morph", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_filter_nonlinear_saturation", "ZDF Resonant Non-linear Core Saturation", true, (34, 197, 94)))
        ),
        "DualSvfMorphingResonanceEqualizer" => Box::new(
            GenericDspNodeUi::new("DualSvfMorphingResonanceEqualizer", "Dual Parallel State-Variable Morphing Equalizer", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("filter_a_cutoff_frequency_hz", "Filter A Center Cutoff Frequency", 20.0, 20000.0, 480.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("filter_b_cutoff_frequency_hz", "Filter B Center Cutoff Frequency", 20.0, 20000.0, 2800.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("filter_a_morph_topology", "Filter A Response Topology Morph", 0.0, 3.0, 0.0, "topo", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("filter_b_morph_topology", "Filter B Response Topology Morph", 0.0, 3.0, 2.0, "topo", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("filter_cross_resonance_coupling", "Filter A/B Cross-Resonance Coupling Feedback", 0.0, 1.0, 0.28, "coup", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_stereo_anti_phase_spread", "Stereo Anti-Phase Cutoff Panning Spread", true, (34, 197, 94)))
        ),
        "PassivePultecInductorProgramEqualizer" => Box::new(
            GenericDspNodeUi::new("PassivePultecInductorProgramEqualizer", "Passive Inductor-Capacitor Vintage Program Equalizer", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("low_shelf_frequency_select_hz", "Low-End Stepped Frequency Selector", 20.0, 100.0, 60.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("low_shelf_boost_gain_db", "Simultaneous Low-Frequency Boost Amount", 0.0, 16.0, 5.5, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("low_shelf_attenuate_gain_db", "Simultaneous Low-Frequency Dip Attenuation", 0.0, 16.0, 4.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_peak_bandwidth_q", "Toroidal Inductor High-Frequency Peak Q", 0.5, 10.0, 2.5, "Q", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("high_peak_boost_gain_db", "Toroidal Inductor High Bell Peak Boost", 0.0, 18.0, 4.5, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_inter_winding_transformer_core", "Triad Input/Output Transformer Magnetics", true, (34, 197, 94)))
        ),
        "MorphingLadderSallenKeyHybridFilter" => Box::new(
            GenericDspNodeUi::new("MorphingLadderSallenKeyHybridFilter", "Hybrid ZDF Moog Ladder & Sallen-Key State Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("master_cutoff_frequency_hz", "Master Cutoff Corner Frequency", 15.0, 22000.0, 1800.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonance_feedback_intensity", "Self-Oscillation Resonance Feedback Amount", 0.0, 1.05, 0.68, "res", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("ladder_to_sallen_morph_ratio", "Transistor Ladder vs Sallen-Key Topology Morph", 0.0, 1.0, 0.35, "morph", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("diode_limiter_saturation_drive", "Feedback Diode Symmetrical Limiter Drive", 0.1, 8.0, 1.8, "drive", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("four_pole_bass_compensation", "Resonance Bass Drop Makeup Compensation", 0.0, 1.0, 0.5, "comp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_analog_thermal_frequency_drift", "Transistor Junction Thermal Drift Simulation", true, (34, 197, 94)))
        ),
        "DualResonantMorphingEllipticFilter" => Box::new(
            GenericDspNodeUi::new("DualResonantMorphingEllipticFilter", "Cauer Elliptic ZDF Dual-Resonant Equal-Ripple Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency_hz", "Elliptic Filter Cutoff Corner Frequency", 20.0, 20000.0, 1500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stopband_attenuation_depth_db", "Stopband Minimum Attenuation Floor", 24.0, 96.0, 60.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("passband_equiripple_peak_db", "Passband Equiripple Resonant Peak Height", 0.1, 6.0, 1.2, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dual_pole_resonance_split_octaves", "Dual Resonant Peaks Spectral Separation", 0.0, 4.0, 1.5, "oct", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("lowpass_to_highpass_morph_blend", "Lowpass to Highpass Topology Continuous Morph", 0.0, 1.0, 0.0, "morph", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_nonlinear_zdf_saturation", "ZDF Integrator Diode Clipping Feedback Loop", true, (34, 197, 94)))
        ),
        "ParametricStateVariableFormantPeakFilter" => Box::new(
            GenericDspNodeUi::new("ParametricStateVariableFormantPeakFilter", "Parametric Vocal Formant Peak State-Variable Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("vowel_coordinate_x_front_back", "Vocal Vowel Trajectory Front/Back Position (F2)", 0.0, 1.0, 0.45, "pos", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vowel_coordinate_y_open_closed", "Vocal Vowel Trajectory Open/Closed Jaw (F1)", 0.0, 1.0, 0.65, "open", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vocal_tract_length_scale_factor", "Anatomical Vocal Tract Length Scale (Throat Size)", 0.7, 1.5, 1.0, "scale", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("formant_bandwidth_q_sharpness", "Formant Resonant Bandwidth Sharpness (Q)", 2.0, 30.0, 12.0, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("formant_glottal_breath_drive_db", "Glottal Whisper Breath Harmonic Drive", 0.0, 18.0, 3.5, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_subharmonic_laryngeal_growl", "Laryngeal Ventricular Band Subharmonic Growl", false, (34, 197, 94)))
        ),
        "MorphingButterworthChebyshevHybridFilter" => Box::new(
            GenericDspNodeUi::new("MorphingButterworthChebyshevHybridFilter", "ZDF Morphing Butterworth / Chebyshev Hybrid Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency_hz", "Master Filter Cutoff Corner Frequency", 20.0, 20000.0, 1200.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("butterworth_to_chebyshev_morph", "Filter Polynomial Characteristic Morph", 0.0, 1.0, 0.0, "morph", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chebyshev_passband_ripple_db", "Chebyshev Passband Equiripple Depth", 0.05, 3.0, 0.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("filter_resonance_q_peak", "Resonance Feedback Quality Factor (Q)", 0.5, 25.0, 2.5, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("filter_slope_steepness_poles", "Filter Order Pole Count (12/24/36 dB/oct)", 2.0, 6.0, 4.0, "poles", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_diode_ladder_saturation", "Nonlinear Sallen-Key Diode Limiting Feedback", true, (34, 197, 94)))
        ),
        "FormantVocalTractNasalBranchResonator" => Box::new(
            GenericDspNodeUi::new("FormantVocalTractNasalBranchResonator", "Biomechanical Vocal Tract Nasal Branch Resonator", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("velum_opening_aperture_ratio", "Velopharyngeal Port Velum Opening Ratio", 0.0, 1.0, 0.45, "velum", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("nasal_cavity_volume_scale", "Nasal Cavity Acoustic Volume Scaling", 0.5, 2.0, 1.0, "scale", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("oral_tract_tongue_position_x", "Oral Tract Tongue Front/Back Position", 0.0, 1.0, 0.5, "pos", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("oral_tract_jaw_openness_y", "Oral Tract Jaw Mandible Openness", 0.0, 1.0, 0.6, "open", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("nasal_wall_mucous_absorption_damping", "Nasal Mucosa Viscous Acoustic Absorption", 0.1, 2.0, 0.85, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_turbulent_nasal_fricative_air", "Nasal Airflow Turbulence & Fricative Whistle", false, (34, 197, 94)))
        ),
        "NonlinearMoogTransistorLadder24dbFilter" => Box::new(
            GenericDspNodeUi::new("NonlinearMoogTransistorLadder24dbFilter", "ZDF 4-Pole 24 dB/oct Transistor Ladder Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("ladder_cutoff_frequency_hz", "Ladder Filter Cutoff Frequency", 20.0, 20000.0, 1800.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonance_feedback_amount", "Ladder Resonance Self-Oscillation (Q)", 0.0, 4.2, 2.8, "res", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transistor_tanh_saturation_drive", "Differential Pair Tanh Overdrive", 0.0, 24.0, 8.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("passband_bass_drop_compensation", "Resonance Bass Drop Loss Compensation", 0.0, 1.0, 0.65, "comp", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("thermal_drift_voltage_mv", "Ladder Semiconductor Thermal Drift", -10.0, 10.0, 0.5, "mV", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_smooth_resonance_limiting", "Nonlinear Feedback Diode Resonance Limiter", true, (34, 197, 94)))
        ),
        "MorphingFormantVowelBandpassFilterBank" => Box::new(
            GenericDspNodeUi::new("MorphingFormantVowelBandpassFilterBank", "5-Formant Phonetic Vowel Resonator Filter Bank", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("vowel_phoneme_morph_position", "Vowel Phoneme Morph (A - E - I - O - U)", 0.0, 4.0, 1.0, "pos", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("formant_frequency_shift_semitones", "Formant Frequency Transpose Shift", -12.0, 12.0, 0.0, "st", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("formant_resonance_q_bandwidth", "Formant Resonator Peak Sharpness (Q)", 2.0, 30.0, 12.0, "Q", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("throat_depth_sub_formant_db", "Sub-Glottal Throat Resonance Boost", 0.0, 12.0, 3.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vocal_tract_gender_scaling", "Vocal Tract Anatomy Scale (Child to Bass)", 0.6, 1.4, 1.0, "scale", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_dynamic_nasal_coupling", "Secondary Nasal Cavity Coupling Pole", true, (34, 197, 94)))
        ),
        "NonlinearDiodeLadderZdf24dbLowpassFilter" => Box::new(
            GenericDspNodeUi::new("NonlinearDiodeLadderZdf24dbLowpassFilter", "Nonlinear Diode Ladder ZDF 24dB/oct Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency_hz", "Ladder Cutoff Corner Frequency", 20.0, 20000.0, 1200.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonance_feedback_q", "Diode Ladder Resonance Feedback (Q)", 0.5, 12.0, 4.2, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("diode_saturation_thermal_voltage_mv", "Diode Junction Thermal Voltage (Vt)", 15.0, 45.0, 26.0, "mV", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("passband_bass_drop_compensation", "Passband Low-End Punch Compensation", 0.0, 1.0, 0.6, "comp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("input_overdrive_drive_gain_db", "Input Diode Stage Drive Amplification", 0.0, 24.0, 6.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_adaa_second_order_antialiasing", "Second-Order ADAA Anti-Aliasing", true, (34, 197, 94)))
        ),
        "MorphingSpectralVowelResonanceFilter" => Box::new(
            GenericDspNodeUi::new("MorphingSpectralVowelResonanceFilter", "3-Formant Morphing Vowel Resonance Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("vowel_interpolation_x", "Horizontal Formant Coordinate (Front-Back)", 0.0, 1.0, 0.25, "X", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vowel_interpolation_y", "Vertical Formant Coordinate (Open-Closed)", 0.0, 1.0, 0.5, "Y", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vocal_tract_length_scaling", "Vocal Tract Length Scaling Factor", 0.7, 1.4, 1.0, "scale", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("formant_resonance_q_sharpness", "Formant Peak Q Sharpness / Articulation", 2.0, 25.0, 8.5, "Q", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("nasal_coupling_bandwidth_hz", "Velum Nasal Cavity Anti-Resonance Width", 50.0, 500.0, 180.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_formant_jitter_vibrato", "Organic Vocal Fold Jitter / Vibrato", true, (34, 197, 94)))
        ),
        "NonlinearSallenKeyActive12dbFilter" => Box::new(
            GenericDspNodeUi::new("NonlinearSallenKeyActive12dbFilter", "Nonlinear Sallen-Key Active 12dB Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff", "Filter Resonant Cutoff Frequency", 10.0, 22000.0, 1200.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonance_q", "Feedback Resonance Q Factor", 0.5, 25.0, 4.2, "Q", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("opamp_slew_rate", "Op-Amp Slew Rate Limit", 0.1, 50.0, 8.0, "V/us", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("diode_feedback_clip", "Feedback Diode Soft-Clipping", 0.0, 1.0, 0.35, "sat", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("filter_mode", "Filter State Low/High Morph", 0.0, 1.0, 0.0, "morph", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("input_drive", "Core Preamplifier Input Drive", 0.0, 24.0, 3.0, "dB", (34, 197, 94)))
        ),
        "SpectralCombFilterBankFormantMorpher" => Box::new(
            GenericDspNodeUi::new("SpectralCombFilterBankFormantMorpher", "Spectral Comb Filter Bank Formant Morpher", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("formant_vowel", "Vowel Formant Morph Target", 0.0, 4.0, 0.0, "vowel", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonance_feedback", "Comb Peak Feedback Intensity", 0.0, 0.99, 0.88, "fb", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("comb_spacing", "Harmonic Comb Spacing Ratio", 0.5, 2.0, 1.0, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pitch_tracking", "Key Pitch Tracking Amount", 0.0, 1.0, 0.50, "track", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("damping_hf", "Comb Loop High Damping", 1000.0, 20000.0, 9500.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dry_wet_mix", "Formant Resonator Wet / Dry", 0.0, 1.0, 0.70, "mix", (34, 197, 94)))
        ),
        "NonlinearKorg35StateVariable24dbFilter" => Box::new(
            GenericDspNodeUi::new("NonlinearKorg35StateVariable24dbFilter", "Nonlinear Korg 35 State Variable 24dB Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency", "Filter Cutoff Corner Frequency", 15.0, 22000.0, 950.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonance_peak", "Feedback Screaming Resonance Peak", 0.0, 1.0, 0.75, "peak", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lowpass_highpass_morph", "Filter Mode Lowpass/Highpass Morph", 0.0, 1.0, 0.0, "morph", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("diode_saturation_threshold", "Diode Limiter Clamping Voltage", 0.1, 1.5, 0.65, "V", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("pre_filter_gain", "Core Input Overdrive Gain", 0.0, 24.0, 6.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("key_pitch_tracking", "Keyboard Note Pitch Tracking", 0.0, 1.0, 0.50, "track", (34, 197, 94)))
        ),
        "SpectralMultiNotchPhaseCombFilter" => Box::new(
            GenericDspNodeUi::new("SpectralMultiNotchPhaseCombFilter", "Spectral Multi-Notch Phase Comb Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("center_frequency", "Notch Bank Center Anchor Frequency", 50.0, 10000.0, 1200.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("notch_spread_octaves", "Notch Frequency Spread Width", 0.2, 4.0, 1.5, "oct", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stage_cascade_depth", "Active Allpass Stage Count", 4.0, 24.0, 12.0, "stages", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("feedback_phase_color", "Resonant Notch Feedback Amount", -0.95, 0.95, 0.60, "fb", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lfo_sweep_speed", "Triangular LFO Sweep Frequency", 0.02, 10.0, 0.45, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("stereo_phase_quadrature", "Stereo L/R Sweep Phase Offset", 0.0, 180.0, 90.0, "deg", (34, 197, 94)))
        ),
        "NonlinearSteinerParkerSynth12dbFilter" => Box::new(
            GenericDspNodeUi::new("NonlinearSteinerParkerSynth12dbFilter", "Nonlinear Steiner-Parker Synth 12dB Multi-Mode Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency_hz", "Filter Cutoff Tuning Frequency", 20.0, 20000.0, 1000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_peak_q", "Steiner Resonance Feedback", 0.5, 25.0, 4.5, "res", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("filter_topology_mode", "Multi-Mode (LP / BP / HP / Notch)", 0.0, 3.0, 0.0, "mode", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diode_drive_saturation", "Diode Switching Asymmetry Drive", 0.0, 1.0, 0.50, "drive", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("envelope_mod_depth", "Bi-Polar Envelope Mod Depth", -1.0, 1.0, 0.60, "env", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("keytrack_pitch_scaling", "Keyboard Center Note Tracking", 0.0, 1.0, 1.0, "track", (34, 197, 94)))
        ),
        "MorphingSpectralFormantResonatorBank" => Box::new(
            GenericDspNodeUi::new("MorphingSpectralFormantResonatorBank", "Morphing Spectral Formant Resonator Bank", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("vowel_morph_position", "Continuous Vowel Morph Coordinate", 0.0, 4.0, 0.0, "vowel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("vocal_tract_gender_scale", "Vocal Tract Throat Length Scale", 0.5, 1.5, 1.0, "scale", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("formant_bandwidth_q", "Resonance Formant Peak Sharpness", 2.0, 30.0, 8.0, "Q", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("nasal_cavity_injection", "Nasal Cavity Resonant Antiformant", 0.0, 1.0, 0.25, "nasal", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("harmonic_drive_overtone", "Excitation Non-Linear Saturation", 0.0, 1.0, 0.30, "drive", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("filter_wet_dry_mix", "Formant Bank Parallel Output Mix", 0.0, 1.0, 1.0, "mix", (34, 197, 94)))
        ),
        "FormantMorphFilterNode" => Box::new(
            GenericDspNodeUi::new("FormantMorphFilterNode", "Formant Morph Vowel Filter", DspNodeCategory::FilterEq)
                .with_param(DspParamDescriptor::new_linear("vowel_morph", "Vowel Morph (A-E-I-O-U)", 0.0, 4.0, 0.0, "vowel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("formant_shift", "Throat Formant Shift", -12.0, 12.0, 0.0, "st", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance", "Formant Resonance Q", 2.0, 20.0, 8.0, "Q", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mix", "Dry / Wet Mix", 0.0, 1.0, 0.85, "", (34, 197, 94)))
        ),
        _ => return None,
    };
    Some(node)
}
