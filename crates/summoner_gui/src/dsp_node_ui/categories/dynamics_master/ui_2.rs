// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "VariableMuDualSidechainMasterCompressor" => Box::new(
            GenericDspNodeUi::new("VariableMuDualSidechainMasterCompressor", "Mastering Variable-Mu Remote-Cutoff Tube Compressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("compressor_threshold_drive_db", "Input Drive Level Against Tube Threshold", -24.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tube_variable_mu_ratio_slope", "Variable-Mu Smooth Compression Ratio Curvature", 1.2, 8.0, 2.5, ":1", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("program_dependent_attack_ms", "Fast Transient Ballistic Attack Time", 0.5, 100.0, 12.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dual_stage_release_recovery_ms", "Dual-Stage Slow Program Release Recovery", 50.0, 2500.0, 380.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("sidechain_highpass_shelf_hz", "Sidechain Bass Attenuation High-Pass Shelf", 20.0, 300.0, 90.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_mid_side_unlinked_detection", "Mid/Side Dual Unlinked Sidechain Detection", true, (34, 197, 94)))
        ),
        "DynamicTransientMultiBandPeakClipper" => Box::new(
            GenericDspNodeUi::new("DynamicTransientMultiBandPeakClipper", "Linear-Phase 4-Band Dynamic Mastering Peak Clipper", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("master_ceiling_threshold_dbfs", "Master True-Peak Ceiling Clip Threshold", -6.0, 0.0, -0.2, "dBFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("low_band_clip_knee_softness", "Sub-Bass Soft Saturation Knee Rounding", 0.01, 1.0, 0.45, "knee", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("mid_band_transient_punch_boost", "Mid-Band Transient Snap Punch Preservation", 0.0, 6.0, 1.8, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_band_spectral_crest_protection", "High-Frequency Splash Harmonic Limiting", 0.0, 1.0, 0.72, "prot", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("linear_phase_crossover_steepness_db", "Linear-Phase FIR Crossover Filter Slope", 12.0, 96.0, 48.0, "dB/oct", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_sixteen_times_isp_oversampling", "16x Polyphase Inter-Sample Peak Oversampling", true, (34, 197, 94)))
        ),
        "OpticalVactrolFeedbackMasterLimiter" => Box::new(
            GenericDspNodeUi::new("OpticalVactrolFeedbackMasterLimiter", "Precision Optical Vactrol Program-Adaptive Master Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("ceiling_true_peak_limit_dbfs", "Master Output True-Peak Ceiling Limit", -6.0, 0.0, -0.3, "dBFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("input_drive_gain_db", "Limiter Threshold Input Drive Boost", 0.0, 18.0, 4.5, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("photocell_release_memory_inertia_ms", "Vactrol Photocell Cadmium-Sulfide Memory Inertia", 20.0, 1500.0, 140.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("lookahead_transient_buffer_ms", "Linear-Phase Transient Lookahead Buffer Delay", 0.5, 10.0, 3.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stereo_sidechain_link_percentage", "Stereo Sidechain Detection Link Ratio", 0.0, 100.0, 80.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_inter_sample_peak_clipping_guard", "4x Oversampled Inter-Sample Peak (ISP) Detector", true, (34, 197, 94)))
        ),
        "MultibandUpwardExpansionTransientSnap" => Box::new(
            GenericDspNodeUi::new("MultibandUpwardExpansionTransientSnap", "Linear-Phase 4-Band Dynamic Upward Expander & Transient Snapper", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("expansion_ratio_slope", "Dynamic Upward Expansion Slope Ratio", 1.0, 3.0, 1.45, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("expansion_threshold_level_db", "Upward Expansion Triggering Threshold", -40.0, -6.0, -18.0, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("low_band_punch_reinforcement_db", "Low-Band Kick Drum Punch Upward Boost", 0.0, 12.0, 3.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_band_snare_crack_boost_db", "High-Mid Snare & Percussion Attack Snap", 0.0, 12.0, 4.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fir_crossover_linear_phase_depth", "FIR Linear Phase Crossover Filter Steepness", 12.0, 72.0, 36.0, "dB/oct", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_envelope_crest_factor_detection", "Crest-Factor Dynamic Sniffing Mode", true, (34, 197, 94)))
        ),
        "ParallelFeedbackFeedforwardOptoCompressor" => Box::new(
            GenericDspNodeUi::new("ParallelFeedbackFeedforwardOptoCompressor", "Dual Feedback / Feedforward Mastering Optical Compressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold_level_db", "Master Compression Threshold Level", -36.0, 0.0, -14.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("optical_compression_ratio", "Optical Gain Reduction Compression Ratio", 1.2, 20.0, 3.5, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("feedback_feedforward_topology_blend", "Circuit Topology Blend (Feedback vs Feedforward)", 0.0, 1.0, 0.35, "blend", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("luminescent_panel_attack_time_ms", "Electro-Luminescent Panel Optical Attack Time", 0.5, 50.0, 10.0, "ms", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("photocell_two_stage_release_sec", "Photocell Dual-Stage Memory Release Time", 0.05, 3.0, 0.45, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_highpass_sidechain_filter", "120 Hz Low-Cut Sidechain Bass Protection", true, (34, 197, 94)))
        ),
        "MultibandSubHarmonicPunchTransientExpander" => Box::new(
            GenericDspNodeUi::new("MultibandSubHarmonicPunchTransientExpander", "Tri-Band Sub-Harmonic Punch & Transient Expander", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("sub_harmonic_thump_boost_db", "Sub-Harmonic Fundamental Thump Injection", 0.0, 18.0, 4.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transient_attack_crest_multiplier", "Transient Onset Crest Factor Expansion Gain", 1.0, 3.0, 1.5, "x", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("sub_crossover_corner_freq_hz", "Sub-Bass Crossover Split Frequency", 50.0, 160.0, 85.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transient_detection_hold_time_ms", "Attack Detection Window Hold Time", 1.0, 30.0, 8.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_center_mono_clamping", "Sub-Bass Stereo Field Mono Anchor", 0.0, 1.0, 1.0, "mono", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_soft_clip_headroom_safety", "Analog Diode Soft-Clip Peak Limiting Safety", true, (34, 197, 94)))
        ),
        "MultibandMasteringFeedForwardVcaCompressor" => Box::new(
            GenericDspNodeUi::new("MultibandMasteringFeedForwardVcaCompressor", "4-Band Mastering Feed-Forward VCA Compressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("vca_threshold_db", "Master Compressor Threshold Level", -40.0, 0.0, -16.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("logarithmic_vca_ratio", "Logarithmic VCA Compression Ratio", 1.2, 10.0, 2.5, "ratio", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("rms_integration_time_ms", "Sidechain RMS Integration Window", 5.0, 200.0, 35.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("program_dependent_release_ms", "Program-Adaptive Release Envelope", 20.0, 1200.0, 180.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("parallel_dry_wet_blend", "Parallel Compression Dry/Wet Mix", 0.0, 1.0, 0.4, "mix", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_sidechain_highpass_tilt", "6 dB/oct Sidechain Low-Cut Tilt Filter", true, (34, 197, 94)))
        ),
        "MidSidePsychoacousticPunchLimiter" => Box::new(
            GenericDspNodeUi::new("MidSidePsychoacousticPunchLimiter", "Mid/Side Psychoacoustic Brickwall Punch Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("ceiling_true_peak_db", "Master True-Peak Brickwall Ceiling", -3.0, -0.1, -0.8, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mid_channel_punch_drive_db", "Mid Channel Center Punch Input Drive", 0.0, 18.0, 4.5, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("side_channel_air_gain_db", "Side Channel Stereo Air Gain Offset", -6.0, 6.0, 0.5, "dB", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("lookahead_buffer_time_ms", "Anticipatory Lookahead Window", 0.5, 10.0, 3.5, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("psychoacoustic_transient_release", "Fast Transient Recovery Time Constant", 1.0, 50.0, 8.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_intersample_true_peak_4x", "4x ITU-R BS.1770 True-Peak Oversampling", true, (34, 197, 94)))
        ),
        "MultibandMasteringOpticalFeedbackLimiter" => Box::new(
            GenericDspNodeUi::new("MultibandMasteringOpticalFeedbackLimiter", "4-Band Mastering Optical Feedback Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("master_ceiling_threshold_dbtp", "True Peak Master Ceiling Output", -12.0, 0.0, -0.3, "dBFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("optical_cell_lag_attack_ms", "Photoconductive Optocell Lag Attack", 0.1, 10.0, 1.2, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dual_stage_optical_release_sec", "Program-Dependent Dual-Stage Release", 0.05, 2.5, 0.35, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("multiband_crossover_balance_db", "4-Band Crossover Dynamic Balance", -6.0, 6.0, 0.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lookahead_window_ms", "Lookahead Buffer Window Delay", 0.5, 10.0, 3.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_inter_sample_peak_detection", "4x Oversampled Inter-Sample Peak (ISP) Catcher", true, (34, 197, 94)))
        ),
        "DynamicTransientSpectralSnapProcessor" => Box::new(
            GenericDspNodeUi::new("DynamicTransientSpectralSnapProcessor", "Sub-Band Dynamic Transient Snap Processor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("transient_attack_boost_db", "Attack Wavefront Boost / Attenuation", -12.0, 18.0, 4.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sustain_body_length_multiplier", "Sustain Decay Body Duration Multiplier", 0.2, 3.0, 1.0, "x", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("transient_spectral_focus_hz", "Transient Sub-Band Detection Focus", 200.0, 8000.0, 2400.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("detection_sensitivity_threshold", "Wavefront Energy Derivative Sensitivity", 0.1, 1.0, 0.55, "sens", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soft_clip_output_safety_db", "Soft-Clip Peak Limiting Safety Threshold", -6.0, 0.0, -0.5, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_sidechain_highpass_detector", "Detector 80Hz Sub-Bass High-Pass Filter", true, (34, 197, 94)))
        ),
        "MultibandMasteringVcaFeedbackBusCompressor" => Box::new(
            GenericDspNodeUi::new("MultibandMasteringVcaFeedbackBusCompressor", "Multiband Mastering VCA Feedback Bus Compressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold", "Master Bus Compression Threshold", -40.0, 0.0, -16.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("ratio", "VCA Feedback Compression Ratio", 1.2, 10.0, 2.5, ":1", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("attack", "Envelope Attack Time", 0.1, 100.0, 30.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("auto_release_mix", "Program Auto-Release Weight", 0.0, 1.0, 0.75, "auto", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sidechain_highpass", "Sidechain Low-Cut Filter", 20.0, 250.0, 85.0, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("makeup_gain", "Master Output Makeup Gain", 0.0, 20.0, 2.5, "dB", (34, 197, 94)))
        ),
        "PsychoacousticSpectralCrestFactorLimiter" => Box::new(
            GenericDspNodeUi::new("PsychoacousticSpectralCrestFactorLimiter", "Psychoacoustic Spectral Crest Factor Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("ceiling", "True-Peak Output Ceiling", -6.0, 0.0, -0.3, "dBTP", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("crest_sensitivity", "Spectral Crest Sensitivity", 0.0, 1.0, 0.65, "sens", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transient_release", "Fast Micro-Transient Release", 1.0, 100.0, 8.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rms_recovery", "Sustained Body Recovery Time", 50.0, 1000.0, 180.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("psychoacoustic_masking", "Critical Band Masking Weight", 0.0, 1.0, 0.85, "mask", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("lookahead", "Zero-Distortion Lookahead Time", 0.5, 10.0, 3.0, "ms", (34, 197, 94)))
        ),
        "MasteringMidSideMultibandExpander" => Box::new(
            GenericDspNodeUi::new("MasteringMidSideMultibandExpander", "Mastering Mid-Side Multiband Expander", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("mid_expand_ratio", "Mid Channel Dynamic Expand Ratio", 1.0, 4.0, 1.4, ":1", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("side_expand_ratio", "Side Channel Dynamic Expand Ratio", 1.0, 4.0, 1.8, ":1", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("low_mid_crossover", "Low / Mid Crossover Frequency", 50.0, 500.0, 140.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mid_high_crossover", "Mid / High Crossover Frequency", 1000.0, 12000.0, 4500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("expansion_threshold", "Global Dynamic Expand Threshold", -50.0, -10.0, -28.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("release_ballistics_time", "Expander Release Recovery Time", 20.0, 1000.0, 180.0, "ms", (34, 197, 94)))
        ),
        "PsychoacousticMultiStageClippingLimiter" => Box::new(
            GenericDspNodeUi::new("PsychoacousticMultiStageClippingLimiter", "Psychoacoustic Multi-Stage Clipping Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("ceiling_threshold", "True-Peak Output Brickwall Ceiling", -6.0, 0.0, -0.2, "dBTP", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("soft_knee_clip_curve", "Asymptotic Soft-Clipper Knee", 0.0, 1.0, 0.45, "knee", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("oversampling_factor", "Polyphase Anti-Aliasing Oversampling", 2.0, 16.0, 8.0, "x", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transient_punch_drive", "Pre-Limiter Transient Punch Drive", 0.0, 18.0, 4.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lookahead_safety_ms", "Predictive Lookahead Window", 0.5, 8.0, 2.5, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("true_peak_inter_sample_clamp", "Inter-Sample Peak Guard Clamping", 0.0, 1.0, 1.0, "guard", (34, 197, 94)))
        ),
        "MultibandMasteringDiodeBridgeLimiter" => Box::new(
            GenericDspNodeUi::new("MultibandMasteringDiodeBridgeLimiter", "Multiband Mastering Diode-Bridge Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold_ceiling_db", "Master Limiting Threshold Ceiling", -20.0, 0.0, -0.3, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("diode_bridge_bias_current", "Diode Bridge Bias Operating Point", 0.1, 5.0, 1.2, "mA", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("crossover_low_mid_freq", "Low-Mid Band Crossover Split", 80.0, 600.0, 250.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("crossover_mid_high_freq", "Mid-High Band Crossover Split", 1000.0, 8000.0, 3500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fast_recovery_release_ms", "Adaptive Transient Release Speed", 5.0, 500.0, 45.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("stereo_sidechain_link", "Stereo Sidechain Detection Link", 0.0, 1.0, 0.85, "link", (34, 197, 94)))
        ),
        "DynamicPsychoacousticTransientExciter" => Box::new(
            GenericDspNodeUi::new("DynamicPsychoacousticTransientExciter", "Dynamic Psychoacoustic Transient Exciter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("transient_attack_boost", "Attack Edge Transient Gain", -12.0, 12.0, 4.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("harmonic_excitation_drive", "High-Frequency Harmonic Generator", 0.0, 1.0, 0.55, "drive", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("excitation_corner_frequency", "Exciter High-Pass Filter Cutoff", 2000.0, 12000.0, 5000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transient_decay_envelope", "Transient Window Integration Time", 2.0, 80.0, 18.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("dynamic_noise_gate_floor", "Background Ambience Gate Threshold", -80.0, -24.0, -54.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wet_dry_master_blend", "Transient Processor Wet/Dry Mix", 0.0, 1.0, 0.70, "mix", (34, 197, 94)))
        ),
        _ => return None,
    };
    Some(node)
}
