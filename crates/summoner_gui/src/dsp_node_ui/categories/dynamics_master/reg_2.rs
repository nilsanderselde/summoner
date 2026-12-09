// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use std::collections::HashMap;
use super::super::super::types::*;

pub(super) fn register_descriptors(descriptors: &mut HashMap<String, DspNodeDescriptor>) {
    descriptors.insert("MultibandMasteringDiodeBridgeLimiter".to_string(), DspNodeDescriptor::new("MultibandMasteringDiodeBridgeLimiter", "Multiband Mastering Diode-Bridge Limiter", DspNodeCategory::DynamicsMaster, "Class-A diode bridge mastering limiter with Linkwitz-Riley 4-band crossover, ultra-fast transient clamping, analog diode temperature compensation, and zero overshoots")
        .with_param(DspParamSchema::knob("threshold_ceiling_db", "Master Limiting Threshold Ceiling", -20.0, 0.0, -0.3, "dB", MacroRole::Punch, "Absolute brickwall limiting threshold ceiling for broadcast and streaming masters"))
        .with_param(DspParamSchema::knob("diode_bridge_bias_current", "Diode Bridge Bias Operating Point", 0.1, 5.0, 1.2, "mA", MacroRole::Character, "Diode bridge conduction quiescent current setting vintage limiting knee softness"))
        .with_param(DspParamSchema::knob("crossover_low_mid_freq", "Low-Mid Band Crossover Split", 80.0, 600.0, 250.0, "Hz", MacroRole::Tone, "Linkwitz-Riley 4th-order crossover dividing low and low-mid dynamics bands"))
        .with_param(DspParamSchema::knob("crossover_mid_high_freq", "Mid-High Band Crossover Split", 1000.0, 8000.0, 3500.0, "Hz", MacroRole::Tone, "Crossover frequency isolating presence and top-end sibilance for transparent limiting"))
        .with_param(DspParamSchema::knob("fast_recovery_release_ms", "Adaptive Transient Release Speed", 5.0, 500.0, 45.0, "ms", MacroRole::Punch, "Program-dependent dual-time constant release recovering smoothly after loud peaks"))
        .with_param(DspParamSchema::knob("stereo_sidechain_link", "Stereo Sidechain Detection Link", 0.0, 1.0, 0.85, "link", MacroRole::Space, "Inter-channel sidechain linking preventing stereo image shifting during heavy gain reduction"))
    );
    descriptors.insert("DynamicPsychoacousticTransientExciter".to_string(), DspNodeDescriptor::new("DynamicPsychoacousticTransientExciter", "Dynamic Psychoacoustic Transient Exciter", DspNodeCategory::DynamicsMaster, "Frequency-selective transient shaping processor generating psychoacoustic overtone harmonics in high-frequency bands during attack onsets without lifting background noise floors")
        .with_param(DspParamSchema::knob("transient_attack_boost", "Attack Edge Transient Gain", -12.0, 12.0, 4.5, "dB", MacroRole::Punch, "Differential envelope detector gain boosting or attenuating initial note attacks"))
        .with_param(DspParamSchema::knob("harmonic_excitation_drive", "High-Frequency Harmonic Generator", 0.0, 1.0, 0.55, "drive", MacroRole::Tone, "Psychoacoustic harmonic generator adding sheen and presence to percussive transients"))
        .with_param(DspParamSchema::knob("excitation_corner_frequency", "Exciter High-Pass Filter Cutoff", 2000.0, 12000.0, 5000.0, "Hz", MacroRole::Tone, "High-pass sidechain split ensuring only high-frequency attacks trigger excitation"))
        .with_param(DspParamSchema::knob("transient_decay_envelope", "Transient Window Integration Time", 2.0, 80.0, 18.0, "ms", MacroRole::Punch, "Duration of the transient attack detection window"))
        .with_param(DspParamSchema::knob("dynamic_noise_gate_floor", "Background Ambience Gate Threshold", -80.0, -24.0, -54.0, "dB", MacroRole::Character, "Downwards expander threshold muting excitation during steady sustain passages"))
        .with_param(DspParamSchema::knob("wet_dry_master_blend", "Transient Processor Wet/Dry Mix", 0.0, 1.0, 0.70, "mix", MacroRole::Space, "Parallel blend ratio between unprocessed audio and transient-enhanced signal"))
    );
}
