// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "CompressorNode" => Box::new(
            GenericDspNodeUi::new("CompressorNode", "VCA Studio Compressor with RMS Detection", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold", "Threshold", -48.0, 0.0, -18.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("ratio", "Compression Ratio", 1.0, 20.0, 4.0, ":1", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_log("attack", "Attack Time", 0.1, 200.0, 15.0, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_log("release", "Release Time", 10.0, 2000.0, 150.0, "ms", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("makeup", "Makeup Gain", 0.0, 24.0, 3.0, "dB", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("knee", "Soft Knee Width", 0.0, 18.0, 3.0, "dB", (180, 195, 215)))
        ),
        "MultibandCompressorNode" => Box::new(
            GenericDspNodeUi::new("MultibandCompressorNode", "3-Band SVF Multiband Dynamics Processor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("low_thresh", "Low Band Threshold", -40.0, 0.0, -18.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("mid_thresh", "Mid Band Threshold", -40.0, 0.0, -16.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("high_thresh", "High Band Threshold", -40.0, 0.0, -14.0, "dB", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_log("low_cross", "Low/Mid Crossover", 60.0, 500.0, 180.0, "Hz", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_log("high_cross", "Mid/High Crossover", 1000.0, 10000.0, 3500.0, "Hz", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("master_gain", "Master Output Trim", -12.0, 12.0, 0.0, "dB", (180, 195, 215)))
        ),
        "MultibandCompressor8Node" => Box::new(
            GenericDspNodeUi::new("MultibandCompressor8Node", "8-Band LR4 Multiband Compressor + TruePeakLimiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("drive_db", "Input Drive", -12.0, 24.0, 0.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("ceiling_db", "True-Peak Ceiling", -12.0, 0.0, -0.3, "dBTP", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_log("limiter_release_ms", "Limiter Release", 10.0, 500.0, 80.0, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_bool("maximizer_enabled", "Maximizer Enabled", true, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("mix", "Dry/Wet Mix", 0.0, 1.0, 1.0, "", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("output_gain_db", "Output Gain", -12.0, 12.0, 0.0, "dB", (180, 195, 215)))
        ),
        "MultibandDynamicsProcessor" => Box::new(
            GenericDspNodeUi::new("MultibandDynamicsProcessor", "Tri-Band Expander/Compressor Dynamics Matrix", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("low_comp", "Low Band Compression", 0.0, 100.0, 35.0, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("mid_comp", "Mid Band Compression", 0.0, 100.0, 30.0, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("high_comp", "High Band Compression", 0.0, 100.0, 25.0, "%", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_log("crossover_1", "Low/Mid Crossover", 80.0, 600.0, 200.0, "Hz", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_log("crossover_2", "Mid/High Crossover", 1500.0, 8000.0, 4000.0, "Hz", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("saturation", "Tape Saturation Drive", 0.0, 1.0, 0.2, "%", (180, 195, 215)))
        ),
        "OpticalCompressorNode" => Box::new(
            GenericDspNodeUi::new("OpticalCompressorNode", "Vintage LA-2A Optical Photocell Dynamics", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("peak_reduct", "Peak Reduction", 0.0, 100.0, 45.0, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("gain", "Output Gain", 0.0, 100.0, 50.0, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_bool("limit_mode", "Compress / Limit Mode", false, (255, 61, 113)))
        ),
        "NoiseGateNode" => Box::new(
            GenericDspNodeUi::new("NoiseGateNode", "Fast Transient Expander & Noise Gate", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold", "Gate Threshold", -80.0, 0.0, -45.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_log("attack", "Fast Attack", 0.05, 50.0, 1.0, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("hold", "Hold Duration", 0.0, 500.0, 20.0, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_log("release", "Smooth Release", 5.0, 1000.0, 80.0, "ms", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("range", "Floor Attenuation Range", -80.0, 0.0, -60.0, "dB", (255, 61, 113)))
        ),
        "DeesserNode" => Box::new(
            GenericDspNodeUi::new("DeesserNode", "Dynamic High-Frequency Sibilance Suppressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold", "De-Esser Threshold", -40.0, 0.0, -20.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_log("freq", "Sibilance Center Freq", 3000.0, 12000.0, 6500.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_bool("listen", "Delta Audition Listen", false, (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("reduction", "Max Reduction Cap", -24.0, 0.0, -12.0, "dB", (153, 102, 255)))
        ),
        "MultibandClipperNode" => Box::new(
            GenericDspNodeUi::new("MultibandClipperNode", "Tri-Band Mastering Clipper & Saturation Stage", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("low_clip_ceiling_db", "Low Band Ceiling", -12.0, 0.0, -0.5, "dBFS", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("mid_clip_ceiling_db", "Mid Band Ceiling", -12.0, 0.0, -0.3, "dBFS", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("high_clip_ceiling_db", "High Band Ceiling", -12.0, 0.0, -0.1, "dBFS", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("softness_knee", "Soft Clipping Knee", 0.0, 1.0, 0.35, "%", (0, 230, 118)))
        ),
        "MultibandDecompressorNode" => Box::new(
            GenericDspNodeUi::new("MultibandDecompressorNode", "Multiband Upward Dynamic Range Decompressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("expansion_ratio", "Upward Expansion Ratio", 1.0, 4.0, 1.5, ":1", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("upward_threshold_db", "Decompression Threshold", -40.0, -10.0, -24.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_log("crossover_low_hz", "Low/Mid Split Frequency", 60.0, 500.0, 160.0, "Hz", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_log("crossover_high_hz", "Mid/High Split Frequency", 1500.0, 10000.0, 4000.0, "Hz", (153, 102, 255)))
        ),
        "MultibandExpanderNode" => Box::new(
            GenericDspNodeUi::new("MultibandExpanderNode", "Tri-Band Downward Transient Expander", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("downward_ratio", "Expansion Ratio", 1.0, 8.0, 2.0, ":1", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("gate_threshold_db", "Expansion Floor Gate", -60.0, -10.0, -32.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("range_cap_db", "Max Dynamic Range Cap", -40.0, 0.0, -18.0, "dB", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("release_time_ms", "Expander Recovery Time", 10.0, 500.0, 85.0, "ms", (0, 230, 118)))
        ),
        "MultibandSaturatorNode" => Box::new(
            GenericDspNodeUi::new("MultibandSaturatorNode", "3-Band Frequency-Split Saturation Warmer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("low_drive_x", "Low Band Tape Warmth", 1.0, 10.0, 2.0, "x", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("mid_drive_x", "Mid Band Tube Drive", 1.0, 10.0, 3.2, "x", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("high_drive_x", "High Band Diode Sheen", 1.0, 10.0, 1.8, "x", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("tape_tube_blend", "Tape vs Tube Color Blend", 0.0, 1.0, 0.5, "%", (255, 61, 113)))
        ),
        "UpwardCompressorNode" => Box::new(
            GenericDspNodeUi::new("UpwardCompressorNode", "OTT-Style Upward Audio Compressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("upward_depth", "Upward Compression Depth", 0.0, 100.0, 65.0, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("downward_depth", "Downward Compression Depth", 0.0, 100.0, 40.0, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("dynamics_speed", "Dynamics Ballistics Speed", 0.1, 10.0, 2.5, "x", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("high_lift_db", "High Air Presence Lift", 0.0, 18.0, 4.0, "dB", (153, 102, 255)))
        ),
        "VariMuMasterNode" => Box::new(
            GenericDspNodeUi::new("VariMuMasterNode", "Vintage Fairchild 670 Vari-Mu Tube Mastering Compressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_enum("time_constant", "Fairchild Time Constant", vec!["Pos 1 (Fast 0.2s/0.3s)".into(), "Pos 2 (0.2s/0.8s)".into(), "Pos 3 (0.4s/2.0s)".into(), "Pos 4 (0.8s/5.0s)".into(), "Pos 5 (Auto Fast)".into(), "Pos 6 (Auto Program)".into()], 4, (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("dc_threshold", "Vari-Mu Tube Threshold", -30.0, 0.0, -12.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_enum("tube_bias_mode", "Tube Bias Configuration", vec!["Standard Push-Pull".into(), "Aggressive Mid Push".into(), "Clean Master Linear".into()], 0, (255, 61, 113)))
                .with_param(DspParamDescriptor::new_bool("link_channels", "Stereo Linked Sidechain", true, (0, 230, 118)))
        ),
        "DynamicCrestShaperNode" => Box::new(
            GenericDspNodeUi::new("DynamicCrestShaperNode", "Intelligent Peak-to-RMS Crest Factor Shaper", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_crest_db", "Target Crest Factor", 6.0, 20.0, 12.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("transient_priority", "Transient vs Body Weight", 0.0, 1.0, 0.6, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("smoothing_window_ms", "RMS Detection Window", 10.0, 500.0, 100.0, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_bool("auto_makeup", "Auto Crest Makeup Gain", true, (153, 102, 255)))
        ),
        "ParallelTransientSaturatorNode" => Box::new(
            GenericDspNodeUi::new("ParallelTransientSaturatorNode", "Parallel Wet/Dry Transient Driver & Saturator", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("transient_drive_db", "Transient Punch Drive", 0.0, 24.0, 6.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("sustain_warmth_db", "Sustain Body Saturation", 0.0, 24.0, 4.5, "dB", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("parallel_mix", "Parallel Wet Blend", 0.0, 1.0, 0.4, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_enum("clipping_mode", "Clipping Topology", vec!["Soft Germanium Diode".into(), "Hard Silicon Diode".into(), "Asymmetric Tube Triode".into()], 0, (153, 102, 255)))
        ),
        "TransientClipperNode" => Box::new(
            GenericDspNodeUi::new("TransientClipperNode", "Sub-Millisecond True Transient Soft Clipper", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold_db", "Clipping Knee Threshold", -18.0, 0.0, -3.0, "dBFS", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("clip_hardness", "Clipper Hardness Exponent", 0.1, 5.0, 1.2, "", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_int("oversampling_order", "Anti-Aliasing Oversampling", 1, 16, 4, "x", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("ceiling_db", "True Peak Limit Ceiling", -6.0, 0.0, -0.1, "dBTP", (0, 230, 118)))
        ),
        "TransientDeclickerNode" => Box::new(
            GenericDspNodeUi::new("TransientDeclickerNode", "Surgical Sample De-Clicker & Pop Filter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("sensitivity", "Detection Threshold", 0.0, 1.0, 0.7, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_int("click_width_samples", "Max Click Width", 2, 128, 16, "samples", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("spectral_inpaint_depth", "Inpainting Reconstruction", 0.0, 1.0, 0.9, "%", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_bool("listen_delta", "Audition Isolated Clicks", false, (255, 61, 113)))
        ),
        "TransientDesignerNode" => Box::new(
            GenericDspNodeUi::new("TransientDesignerNode", "Dual-Band Attack & Sustain Transient Designer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("attack_gain_db", "Attack Transient Gain", -15.0, 15.0, 3.5, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("sustain_gain_db", "Sustain Tail Gain", -15.0, 15.0, -2.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_log("split_frequency_hz", "Band Split Frequency", 100.0, 5000.0, 1200.0, "Hz", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("output_gain_db", "Master Output Level", -12.0, 12.0, 0.0, "dB", (0, 230, 118)))
        ),
        "TransientGateNode" => Box::new(
            GenericDspNodeUi::new("TransientGateNode", "Envelope-Triggered Transient Noise Gate", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold_db", "Trigger Threshold", -70.0, 0.0, -40.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("attack_fast_ms", "Fast Attack Speed", 0.01, 10.0, 0.5, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("hold_time_ms", "Hold Gate Duration", 0.0, 250.0, 15.0, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("floor_attenuation_db", "Gate Attenuation Floor", -80.0, 0.0, -50.0, "dB", (255, 61, 113)))
        ),
        "TransientReconstructorNode" => Box::new(
            GenericDspNodeUi::new("TransientReconstructorNode", "Spectral Attack Transient Reconstructor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("attack_restoration_db", "Attack Restoration Boost", 0.0, 18.0, 5.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("harmonic_synthesis_q", "Harmonic Phase Match Q", 1.0, 20.0, 6.0, "Q", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("onset_sensitivity", "Onset Trigger Sensitivity", 0.0, 1.0, 0.8, "%", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("wet_dry", "Reconstructed Blend", 0.0, 1.0, 0.6, "%", (153, 102, 255)))
        ),
        "TransientShaperNode" => Box::new(
            GenericDspNodeUi::new("TransientShaperNode", "Zero-Latency Transient Punch & Sustain Shaper", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("punch_level_db", "Transient Punch Level", -12.0, 12.0, 4.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("body_level_db", "Body / Sustain Tail Level", -12.0, 12.0, 0.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("recovery_speed_ms", "Transient Recovery Speed", 5.0, 200.0, 45.0, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_bool("clip_protection", "Soft Clip Brickwall Guard", true, (255, 61, 113)))
        ),
        "TransientUnwrapperNode" => Box::new(
            GenericDspNodeUi::new("TransientUnwrapperNode", "De-Compression & Dynamic Unwrapper", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("crest_expansion_ratio", "Dynamic Unwrapping Ratio", 1.0, 3.5, 1.6, "x", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("unwrapper_threshold_db", "Unwrapping Floor Level", -36.0, -6.0, -18.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_bool("transient_preserve", "Preserve Fast Transients", true, (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("gain_trim_db", "Post-Unwrap Output Trim", -12.0, 12.0, -1.0, "dB", (153, 102, 255)))
        ),
        "LimiterNode" => Box::new(
            GenericDspNodeUi::new("LimiterNode", "True-Peak Lookahead Mastering Brickwall Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("ceiling", "True Peak Ceiling", -12.0, 0.0, -0.3, "dBFS", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("threshold", "Limiter Threshold", -24.0, 0.0, -3.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("release_ms", "Lookahead Release", 5.0, 500.0, 50.0, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_bool("oversampling", "4x ISP Oversampling", true, (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("lookahead_ms", "Lookahead Buffer", 0.5, 10.0, 3.0, "ms", (153, 102, 255)))
        ),
        "EbuLoudnessRadar" => Box::new(
            GenericDspNodeUi::new("EbuLoudnessRadar", "ITU-R BS.1770 / EBU R128 Loudness Radar Meter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_lufs", "Target Integrated Loudness", -24.0, -9.0, -14.0, "LUFS", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("integrated_gate", "Relative Silence Gate", -70.0, -10.0, -23.0, "LUFS", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("max_momentary", "Max Momentary True Peak", -18.0, 0.0, -1.0, "dBTP", (255, 61, 113)))
        ),
        "LufsMeterNode" => Box::new(
            GenericDspNodeUi::new("LufsMeterNode", "Multi-Scale Momentary & Integrated LUFS Meter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("momentary_window", "Momentary Window", 100.0, 1000.0, 400.0, "ms", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("short_term_window", "Short-Term Window", 1000.0, 5000.0, 3000.0, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("relative_threshold", "Relative Gate Threshold", -20.0, -5.0, -10.0, "LU", (255, 171, 0)))
        ),
        "MidSideNode" => Box::new(
            GenericDspNodeUi::new("MidSideNode", "Mid/Side Matrix Encoder & Stereo Width Imager", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("width", "Stereo Field Width", 0.0, 3.0, 1.0, "x", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("mid_gain", "Mid Channel Gain", -12.0, 12.0, 0.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("side_gain", "Side Channel Gain", -12.0, 12.0, 0.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_log("mono_sub", "Mono Bass Crossover", 20.0, 250.0, 90.0, "Hz", (0, 230, 118)))
        ),
        "StereoImager" => Box::new(
            GenericDspNodeUi::new("StereoImager", "Phase-Safe Psychoacoustic Stereo Imager", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("width_factor", "Stereo Width Expansion", 0.0, 2.5, 1.2, "x", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_log("bass_mono_cutoff", "Bass Mono Filter Corner", 30.0, 300.0, 120.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_bool("phase_correlation_protect", "Phase Correlation Protection", true, (0, 230, 118)))
        ),
        "TpdfDitherNode" => Box::new(
            GenericDspNodeUi::new("TpdfDitherNode", "Triangular PDF Dither & Noise Shaping Quantizer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_enum("bit_depth", "Target Bit Depth", vec!["24-bit HD".into(), "16-bit Red Book CD".into(), "12-bit Vintage".into(), "8-bit Lo-Fi".into()], 1, (255, 51, 153)))
                .with_param(DspParamDescriptor::new_enum("noise_shaping", "Noise Shaping Curve", vec!["None (Flat TPDF)".into(), "Lipshitz Moderate".into(), "High-Pass Ultra".into(), "Psychoacoustic F-Weight".into()], 1, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_bool("auto_blank", "Auto Blank On Digital Silence", true, (0, 230, 118)))
        ),
        "AdaptivePsychoacousticLoudness" => Box::new(
            GenericDspNodeUi::new("AdaptivePsychoacousticLoudness", "ISO 226 Equal Loudness Contour Balancing Engine", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_phon", "Target Phon Loudness", 40.0, 100.0, 75.0, "phon", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("phon_compensation_intensity", "Equal Loudness Compensation", 0.0, 1.0, 0.8, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("low_contour_boost_db", "Fletcher-Munson Sub Boost", 0.0, 12.0, 3.5, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("high_contour_presence_db", "Treble Contour Presence", 0.0, 6.0, 1.8, "dB", (0, 230, 118)))
        ),
        "DynamicStereoWidthNode" => Box::new(
            GenericDspNodeUi::new("DynamicStereoWidthNode", "Frequency-Dependent Mid/Side Dynamic Stereo Widener", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("stereo_expansion_factor", "Side Band Expansion", 0.0, 3.0, 1.35, "x", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_log("bass_mono_crossover_hz", "Mono Bass Frequency Cut", 30.0, 250.0, 100.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("high_side_air_gain_db", "Side Channel Air Boost", 0.0, 6.0, 1.5, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("phase_correlation_protect", "Auto Anti-Phase Limiter", true, (0, 230, 118)))
        ),
        "KSystemMeterNode" => Box::new(
            GenericDspNodeUi::new("KSystemMeterNode", "Bob Katz K-12 / K-14 / K-20 Metering Bridge", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_enum("meter_scale", "K-Scale Target Reference", vec!["K-12 (Broadcast / Pop)".into(), "K-14 (Standard Music)".into(), "K-20 (Audiophile / Film Dynamic)".into()], 1, (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("headroom_target_db", "0 VU Calibration Offset", 0.0, 20.0, 14.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("peak_hold_time_ms", "Peak Hold Persistence", 100.0, 3000.0, 1500.0, "ms", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("monitor_calibration_db", "SPL Reference Calibration", 60.0, 90.0, 83.0, "dBSPL", (0, 230, 118)))
        ),
        "EqualLoudnessContourNode" => Box::new(
            GenericDspNodeUi::new("EqualLoudnessContourNode", "Fletcher-Munson Psychoacoustic Equal Loudness Compensator", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("phon_level", "Listening Volume (Phon)", 30.0, 100.0, 80.0, "phon", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_enum("curve_version", "Contour Standard", vec!["ISO 226:2003 Standard".into(), "Fletcher-Munson (1933)".into(), "Robinson-Dadson (1956)".into()], 0, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("bass_contour_trim", "Low Contour Trim", -6.0, 6.0, 0.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("treble_contour_trim", "High Contour Trim", -6.0, 6.0, 0.0, "dB", (0, 230, 118)))
        ),
        "MasterLimiterRadarNode" => Box::new(
            GenericDspNodeUi::new("MasterLimiterRadarNode", "True-Peak Limiter with Integrated Loudness Radar", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("true_peak_ceiling_dbtp", "True-Peak Ceiling", -6.0, 0.0, -0.3, "dBTP", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("target_integrated_lufs", "Target Integrated LUFS", -24.0, -8.0, -14.0, "LUFS", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("lookahead_time_ms", "True-Peak Lookahead", 1.0, 10.0, 4.0, "ms", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("release_curve_adaptive", "Adaptive Program Release", true, (0, 230, 118)))
        ),
        "MeterBridgeNode" => Box::new(
            GenericDspNodeUi::new("MeterBridgeNode", "32-Channel VU, RMS, & True-Peak Mastering Meter Bridge", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_enum("meter_type", "Ballistics Standard", vec!["True-Peak ISP (ITU-R BS.1770)".into(), "VU Meter (ANSI C16.5)".into(), "Nordic PPM (IEC 60268-10)".into(), "BBC Type II PPM".into()], 0, (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("integration_window_ms", "RMS Integration Window", 50.0, 1000.0, 300.0, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("vu_reference_db", "VU Zero Reference", -24.0, -10.0, -18.0, "dBFS", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("peak_decay_speed", "Decay Ballistics Rate", 5.0, 60.0, 20.0, "dB/s", (0, 230, 118)))
        ),
        "MidSideFocuserNode" => Box::new(
            GenericDspNodeUi::new("MidSideFocuserNode", "Surgical Mid/Side Bass Mono & High-Side Air Focuser", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_log("bass_mono_freq_hz", "Mono Bass Frequency Cut", 30.0, 300.0, 110.0, "Hz", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("high_side_boost_db", "Side Channel Air Sheen", 0.0, 6.0, 1.8, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("side_dynamic_compression", "Side Band Dynamic Tame", 0.0, 1.0, 0.4, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("mid_presence_gain_db", "Mid Channel Vocal Presence", -6.0, 6.0, 0.8, "dB", (0, 230, 118)))
        ),
        "MultibandImagerNode" => Box::new(
            GenericDspNodeUi::new("MultibandImagerNode", "4-Band Mastering Stereo Width & Phase Correlator", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("band1_sub_width", "Sub Width (<120Hz)", 0.0, 2.0, 0.0, "x", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("band2_low_width", "Low-Mid Width (120-1kHz)", 0.0, 2.0, 0.9, "x", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("band3_mid_width", "High-Mid Width (1k-6kHz)", 0.0, 2.0, 1.25, "x", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("band4_high_width", "Air Width (>6kHz)", 0.0, 2.0, 1.4, "x", (0, 230, 118)))
        ),
        "OversampledLimiterNode" => Box::new(
            GenericDspNodeUi::new("OversampledLimiterNode", "16x Polyphase Oversampled Intersample Peak Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_enum("oversampling_rate", "Polyphase Oversampling", vec!["2x Polyphase".into(), "4x High Quality".into(), "8x Mastering Grade".into(), "16x Ultra Fidelity".into()], 2, (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("brickwall_ceiling_dbfs", "Ceiling Level", -6.0, 0.0, -0.2, "dBFS", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("release_time_ms", "Lookahead Release Speed", 5.0, 400.0, 45.0, "ms", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("isp_guard_active", "Intersample Peak Guard", true, (0, 230, 118)))
        ),
        "PolarPhaseCorrelatorNode" => Box::new(
            GenericDspNodeUi::new("PolarPhaseCorrelatorNode", "Polar Goniometer Lissajous Phase Correlation Display", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("phosphor_persistence_ms", "Goniometer Phosphor Decay", 50.0, 1000.0, 300.0, "ms", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("polar_scaling", "Polar Radius Scale", 0.5, 3.0, 1.0, "x", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_int("lissajous_resolution", "Display Point Resolution", 128, 2048, 512, "pts", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("phase_cancel_alert", "Phase Inversion Warning", true, (255, 61, 113)))
        ),
        "ResonanceSuppressorNode" => Box::new(
            GenericDspNodeUi::new("ResonanceSuppressorNode", "Automatic Dynamic Harmonic Notch Resonance Suppressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("suppression_depth_db", "Dynamic Notch Depth", 0.0, 18.0, 6.0, "dB", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("notch_q_sharpness", "Dynamic Q Sharpness", 2.0, 50.0, 15.0, "Q", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("attack_speed_ms", "Resonance Lock Attack", 1.0, 100.0, 12.0, "ms", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_int("max_active_notches", "Concurrent Notch Filters", 1, 16, 6, "filters", (0, 230, 118)))
        ),
        "StereoWidenerNode" => Box::new(
            GenericDspNodeUi::new("StereoWidenerNode", "Haas Effect & Phase-Coherent Stereo Field Widener", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("haas_delay_ms", "Haas Delay Offset", 0.1, 30.0, 12.0, "ms", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("mid_side_ratio", "Side vs Mid Ratio", 0.0, 3.0, 1.25, "x", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("center_channel_retention", "Center Lead Vocal Retain", 0.0, 1.0, 0.85, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("phase_filter_q", "Allpass Phase Filter Q", 0.5, 5.0, 1.2, "Q", (0, 230, 118)))
        ),
        "TapeFluxMasterNode" => Box::new(
            GenericDspNodeUi::new("TapeFluxMasterNode", "Half-Inch Mastering Tape Saturation & Flux Density Engine", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("tape_flux_nanoweber", "Reference Fluxivity", 185.0, 510.0, 355.0, "nWb/m", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_enum("tape_formulation", "Mastering Tape Stock", vec!["SM900 High Output (+9dB)".into(), "ATR Magnetics Master (+6dB)".into(), "GP9 Grand Master (+9dB)".into(), "Scotch 250 Vintage (+3dB)".into()], 0, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("bias_hf_saturation", "High-Frequency Bias Saturation", -3.0, 6.0, 1.5, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("flux_compression_db", "Head Hysteresis Compression", 0.0, 6.0, 1.8, "dB", (0, 230, 118)))
        ),
        "DialogGatingNode" => Box::new(
            GenericDspNodeUi::new("DialogGatingNode", "ITU-R BS.1770 Dialogue-Aware Gating Loudness Engine", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("speech_presence_threshold_db", "Speech Presence Gate", -40.0, -10.0, -24.0, "dB", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("gating_window_ms", "Voice Energy Gating Window", 100.0, 1000.0, 400.0, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("ambient_noise_attenuation_db", "Background Attenuation", -30.0, 0.0, -12.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("voice_clarity_lift_db", "Formant Intelligibility Lift", 0.0, 6.0, 2.0, "dB", (0, 230, 118)))
        ),
        "SonarHydrophoneNode" => Box::new(
            GenericDspNodeUi::new("SonarHydrophoneNode", "Underwater Acoustic Hydrophone & Thermal Layer Simulation", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("hydrophone_depth_m", "Sensor Water Depth", 1.0, 1000.0, 75.0, "m", (255, 51, 153)))
                .with_param(DspParamDescriptor::new_linear("water_salinity_ppt", "Ocean Salinity", 0.0, 45.0, 35.0, "ppt", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("sound_channel_axis_depth_m", "SOFAR Channel Axis Depth", 100.0, 1500.0, 800.0, "m", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("cavitation_noise_level", "Propeller Cavitation Ambient", 0.0, 1.0, 0.2, "%", (0, 230, 118)))
        ),
        "AiAutonomousMasteringEngine" => Box::new(
            GenericDspNodeUi::new("AiAutonomousMasteringEngine", "AI Autonomous Mastering Engine", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_enum("target_curve", "Target Curve", vec!["Modern Pop".into(), "EDM Club".into(), "Warm Vintage".into(), "Acoustic Folk".into(), "Classical Concert".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("target_lufs", "Target LUFS", -24.0, -6.0, -14.0, "LUFS", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("ceiling_db", "Ceiling dBFS", -2.0, 0.0, -0.3, "dBFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("punch", "Transient Punch", 0.0, 1.0, 0.50, "%", (239, 68, 68)))
        ),
        "PeakHeadroomAnalyzer" => Box::new(
            GenericDspNodeUi::new("PeakHeadroomAnalyzer", "Real-Time Inter-Sample True Peak & Headroom Analyzer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_headroom_db", "Target Headroom", 0.0, 12.0, 1.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("peak_sample_db", "Sample Peak Level", -120.0, 6.0, -12.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("true_peak_db", "Inter-Sample True Peak", -120.0, 6.0, -11.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("oversampling_mode", "8x Sinc Oversampling", true, (99, 102, 241)))
        ),
        "EbuR128LoudnessMeter" => Box::new(
            GenericDspNodeUi::new("EbuR128LoudnessMeter", "EBU R128 & ITU-R BS.1770 Broadcast Loudness Radar & Meter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_lufs", "Target Loudness", -36.0, -6.0, -23.0, "LUFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("integrated_lufs", "Integrated LUFS", -70.0, 0.0, -23.0, "LUFS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("momentary_lufs", "Momentary LUFS", -70.0, 6.0, -21.0, "LUFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("short_term_lufs", "Short-Term LUFS", -70.0, 6.0, -22.5, "LUFS", (16, 185, 129)))
        ),
        "SidechainMatrix" => Box::new(
            GenericDspNodeUi::new("SidechainMatrix", "Multi-Channel Dynamic Sidechain Matrix & Routing Cross-Bar Hub", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("source_bus_index", "Sidechain Key Source Bus", 1.0, 16.0, 1.0, "bus", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("sidechain_highpass_hz", "Key Highpass Filter", 20.0, 1000.0, 120.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("sidechain_lowpass_hz", "Key Lowpass Filter", 1000.0, 20000.0, 12000.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("key_listen", "Key Signal Audition", false, (16, 185, 129)))
        ),
        "BandDynamics" => Box::new(
            GenericDspNodeUi::new("BandDynamics", "Per-Band Multiband Dynamic Compressor & Expander Stage", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold_db", "Band Threshold", -60.0, 0.0, -18.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("compression_ratio", "Compression Ratio", 1.0, 20.0, 3.5, ":1", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("attack_time_ms", "Attack Response", 0.1, 250.0, 15.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("release_time_ms", "Release Response", 5.0, 1500.0, 120.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("expansion_ratio", "Expansion Ratio", 0.2, 1.0, 1.0, "exp", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("makeup_gain_db", "Band Makeup Gain", -12.0, 24.0, 2.5, "dB", (168, 85, 247)))
        ),
        "MasterLimiter" => Box::new(
            GenericDspNodeUi::new("MasterLimiter", "Lookahead Inter-Sample True-Peak Brickwall Mastering Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold_db", "Limiter Ceiling Threshold", -24.0, 0.0, -0.2, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("input_gain_db", "Pre-Limiter Input Boost", 0.0, 24.0, 4.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lookahead_ms", "True Peak Lookahead Time", 0.5, 10.0, 4.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("release_time_ms", "Auto Dynamic Release Time", 10.0, 1000.0, 120.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("soft_knee_db", "Soft Knee Transition", 0.0, 6.0, 1.5, "dB", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_bool("true_peak_oversampling", "4x Inter-Sample Oversampling", true, (236, 72, 153)))
        ),
        "SidechainRoute" => Box::new(
            GenericDspNodeUi::new("SidechainRoute", "Lock-Free Dynamic Sidechain Ducking & Routing Matrix", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("sidechain_source_ch", "Sidechain Source Bus ID", 1.0, 16.0, 1.0, "bus", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ducking_amount_db", "Gain Reduction Depth", 0.0, 36.0, 12.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("ducking_release_ms", "Ducking Release Time", 10.0, 1000.0, 120.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("sidechain_hpf_hz", "Sidechain Filter Low Cut", 20.0, 1000.0, 120.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("listen_sidechain", "Audition Sidechain Trigger Input", false, (16, 185, 129)))
        ),
        "ExportPresetManager" => Box::new(
            GenericDspNodeUi::new("ExportPresetManager", "Multi-Format Stem Export & Mastering Batch HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_enum("export_sample_rate", "Export Master Audio Sample Rate", vec!["44100 Hz (CD)".into(), "48000 Hz (Broadcast)".into(), "88200 Hz (High-Res)".into(), "96000 Hz (Studio Pro)".into(), "192000 Hz (Mastering)".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("export_bit_depth", "Export Audio Bit Depth & Lossless Codec", vec!["16-bit PCM".into(), "24-bit PCM".into(), "32-bit Float".into(), "FLAC Lossless".into(), "MP3 320kbps".into()], 2, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("peak_normalization_target_db", "True-Peak Master Normalization Ceiling", -6.0, 0.0, -0.3, "dBFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("dither_noise_shaping_mode", "Quantization Dither & Noise Shaping Mode", vec!["None (Truncate)".into(), "Rectangular TPDF".into(), "Triangular TPDF".into(), "High-Pass Shaped Dither".into()], 2, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("stem_auto_naming_pattern", "Multi-Track Stem File Naming Template", vec!["{track_num}_{track_name}".into(), "{bpm}_{key}_{track_name}".into(), "{project}_{track_name}_{date}".into(), "Custom Pattern".into()], 0, (34, 197, 94)))
        ),
        "SessionAnalyticsDashboard" => Box::new(
            GenericDspNodeUi::new("SessionAnalyticsDashboard", "Real-Time Telemetry & DSP Headroom HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("dsp_load_sampling_window_ms", "DSP Processing Load Averaging Window", 10.0, 1000.0, 100.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("peak_cpu_overrun_alert_threshold_pct", "Audio Buffer Overrun Alert Threshold", 50.0, 99.0, 90.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("track_memory_allocations_active", "Monitor Real-Time Audio Heap Allocations", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("audio_underrun_event_counter_reset", "Zero Cumulative Audio Buffer Dropouts Counter", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("history_graph_retention_minutes", "Telemetry Performance Timeline History Scope", 5.0, 120.0, 30.0, "min", (34, 197, 94)))
        ),
        "GoldenRenderSuite" => Box::new(
            GenericDspNodeUi::new("GoldenRenderSuite", "Bit-Exact DSP Regression Test Harness HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_enum("golden_reference_sample_rate", "Regression Test Benchmark Sample Rate", vec!["44100 Hz".into(), "48000 Hz".into(), "96000 Hz".into(), "192000 Hz".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rms_tolerance_threshold_db", "Null-Test RMS Cancellation Floor", -140.0, -60.0, -96.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_phase_correlation_min", "Minimum Acceptable Phase Correlation", 0.90, 1.0, 0.999, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("generate_spectral_difference_map", "Generate 2D Spectral Difference Waterfall", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("abort_suite_on_first_divergence", "Halt Test Suite on First Regression Error", false, (34, 197, 94)))
        ),
        "VideoExportConfig" => Box::new(
            GenericDspNodeUi::new("VideoExportConfig", "Video Soundtrack Sync & Video Renderer HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_enum("video_codec_encoder", "Hardware Accelerated Video Codec", vec!["H.264 / AVC Hardware".into(), "H.265 / HEVC 10-bit".into(), "Apple ProRes 422 HQ".into(), "AV1 Open Source".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("output_video_resolution", "Video Output Resolution & Aspect Ratio", vec!["1080p Full HD (1920x1080)".into(), "4K UHD (3840x2160)".into(), "720p HD (1280x720)".into(), "Instagram Square (1080x1080)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("video_framerate_fps", "Video Master Timeline Framerate", vec!["24.0 fps (Film)".into(), "25.0 fps (PAL)".into(), "29.97 fps (NTSC)".into(), "30.0 fps".into(), "60.0 fps (Smooth)".into()], 3, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("render_waveform_overlay", "Burn Oscilloscope Waveform Overlay Into Video", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("video_bitrate_mbps", "Video Stream Compression Target Bitrate", 5.0, 100.0, 25.0, "Mbps", (34, 197, 94)))
        ),
        "AiMixBalanceInspector" => Box::new(
            GenericDspNodeUi::new("AiMixBalanceInspector", "AI Spectral Masking & Autonomous Balance Inspector HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_enum("target_spectral_tilt", "Target Genre Psychoacoustic Spectral Curve", vec!["Balanced Commercial Curve".into(), "Warm Analog Tilt".into(), "Bright Pop Presentation".into(), "Heavy Bass Heavy-End".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("masking_detection_sensitivity_db", "Spectral Masking Collision Detection Threshold", 1.0, 18.0, 6.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("low_end_phase_correlation_threshold", "Sub-Bass Minimum Monocompatibility Phase Floor", 0.5, 1.0, 0.85, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_suggest_eq_cuts", "Generate Intelligent Parametric EQ Cut Offsets", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("visual_masking_heatmap", "Render 2D Multi-Track Energy Collision Heatmap", true, (34, 197, 94)))
        ),
        "AudioPhaseAligner" => Box::new(
            GenericDspNodeUi::new("AudioPhaseAligner", "Sub-Sample Audio Phase Cross-Correlator & Aligner HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("max_correlation_search_window_ms", "Cross-Correlation Maximum Time Search Window", 1.0, 50.0, 15.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("sub_sample_fir_sinc_interpolation", "Sub-Sample Sinc Interpolation Precision", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("phase_inversion_flip", "Invert Signal 180-Degree Absolute Polarity", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("allpass_dispersion_rotation_deg", "Frequency-Dependent Allpass Phase Rotation", 0.0, 180.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("measured_delay_time_samples", "Detected Acoustic Time-of-Flight Latency", -1000.0, 1000.0, 0.0, "samples", (34, 197, 94)))
        ),
        "AudioProjectNormalizer" => Box::new(
            GenericDspNodeUi::new("AudioProjectNormalizer", "True-Peak Headroom & Project Gain Normalization HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_loudness_lufs", "Target Integrated Loudness Level", -24.0, -6.0, -14.0, "LUFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("true_peak_ceiling_dbfs", "Maximum Intersample True-Peak Ceiling", -3.0, 0.0, -1.0, "dBTP", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("bit_depth_requantize", "Output Word Length & Re-quantization", vec!["32-bit Float (Preserve)".into(), "24-bit Fixed (Studio Standard)".into(), "16-bit Fixed (Red Book CD)".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("dither_algorithm", "Re-quantization Dither & Noise Shaping", vec!["None (Truncate)".into(), "TPDF Triangular".into(), "Noise Shaped Lipshitz".into(), "Psychoacoustic High-Pass".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("batch_normalize_all_stems", "Apply Matched Gain Staging Across All Stems", true, (34, 197, 94)))
        ),
        "PerceptualQualityVerifier" => Box::new(
            GenericDspNodeUi::new("PerceptualQualityVerifier", "ITU-R BS.1387 PEAQ Perceptual Audio Quality Verifier HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_peaq_objective_difference_grade", "Minimum Target PEAQ Difference Grade (ODG)", -4.0, 0.0, -0.2, "ODG", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("perceptual_noise_floor_masking_db", "Psychoacoustic Masking Noise Threshold", -120.0, -40.0, -84.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_flux_harmonic_distortion_max", "Total Harmonic Distortion (THD+N) Tolerance", 0.001, 1.0, 0.05, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("generate_peaq_difference_spectrogram", "Render 2D Difference Spectrogram Heatmap", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("strict_compliance_pass_fail", "Enforce Strict Automated Pass/Fail Verdict", true, (34, 197, 94)))
        ),
        "InputOutputGainTrim" => Box::new(
            GenericDspNodeUi::new("InputOutputGainTrim", "Dual-Stage Pre/Post Track Channel Gain Trim & Headroom Attenuator HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("pre_dsp_input_gain_trim_db", "Pre-DSP Channel Input Gain Trim", -24.0, 24.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("post_dsp_output_gain_trim_db", "Post-DSP Channel Output Gain Trim", -24.0, 24.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("gain_stage_linking_mode", "Dual-Stage Gain Linking Coupling", vec!["Independent Trim".into(), "Inverse Gain Match (Pre + Post = 0dB)".into(), "Input Mute Safe".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("analog_headroom_soft_clip", "Analog Headroom Soft Clipping Profile", vec!["Off (Linear Clean)".into(), "Gentle Analog Warmth (-0.5dB)".into(), "Tape Soft Saturation (-1.0dB)".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_gain_staging_bypass", "Bypass Gain Staging Trim Circuit", false, (34, 197, 94)))
        ),
        "TransientShaperMatrix" => Box::new(
            GenericDspNodeUi::new("TransientShaperMatrix", "Multi-Band Attack & Sustain Transient Sculpting Matrix HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("attack_gain_db", "Initial Attack Transient Punch Gain", -24.0, 24.0, 3.5, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sustain_gain_db", "Late Ringing Sustain Tail Level Gain", -24.0, 24.0, -2.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("low_band_crossover_hz", "Low-to-Mid Transient Frequency Crossover Split", 40.0, 500.0, 160.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_log("high_band_crossover_hz", "Mid-to-High Transient Frequency Crossover Split", 1000.0, 12000.0, 4500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transient_detection_sensitivity", "Wavelet-Based Transient Onset Detection Threshold", 0.0, 1.0, 0.75, "%", (34, 197, 94)))
        ),
        "DitherNoiseShaper" => Box::new(
            GenericDspNodeUi::new("DitherNoiseShaper", "Psychoacoustic Lipshitz Noise-Shaping & TPDF Dither HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_enum("target_bit_depth", "Destination Word Length Bit Truncation Target", vec!["16-bit Red Book CD".into(), "24-bit Studio Master".into(), "12-bit Vintage Sampler".into(), "8-bit Lo-Fi Arcade".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("noise_shaping_curve", "Noise Shaping Spectral Contour & Psychoacoustic Weighting", vec!["Flat Triangular TPDF (Zero Coloration)".into(), "Lipshitz Psychoacoustic Optimal".into(), "Modified E-Weighted High-Pass".into(), "Ultra High-Order F-Weighting".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("auto_blank_digital_silence", "Auto-Mute Dither Noise Floor During Zero Audio Signal", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dither_amplitude_lsb", "Dither Injection Level in Least Significant Bits", 0.5, 2.0, 1.0, "LSB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("anti_aliasing_dither_filter", "Engage Ultrasonic Reconstruction Anti-Aliasing Filter", true, (34, 197, 94)))
        ),
        "SidechainSpectralDucker" => Box::new(
            GenericDspNodeUi::new("SidechainSpectralDucker", "Spectral Multi-Band Dynamic Sidechain Frequency Ducker HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("ducking_depth_db", "Maximum Attenuation Cut Applied at Masking Frequencies", 0.0, 30.0, 9.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("sidechain_channel_select", "Trigger Signal Routing Input Channel Source", vec!["Sidechain Bus 1 (Kick Key)".into(), "Sidechain Bus 2 (Snare Key)".into(), "Sidechain Bus 3 (Lead Vocal)".into(), "Aux External Key Input".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("low_frequency_anchor_hz", "Sub-Bass Spectral Carving Corner Frequency", 30.0, 300.0, 80.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("recovery_release_speed_ms", "Spectral Ducker Envelope Recovery Duration", 5.0, 500.0, 45.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("listen_spectral_delta", "Audition Isolated Subtracted Audio Delta Difference", false, (34, 197, 94)))
        ),
        "LinearPhaseDeEsser" => Box::new(
            GenericDspNodeUi::new("LinearPhaseDeEsser", "Split-Band Linear-Phase High-Frequency Sibilance Suppressor HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_log("sibilance_detection_freq_hz", "Sibilance Detector Center Tuning Frequency", 3000.0, 12000.0, 6500.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sibilance_reduction_threshold_db", "De-Esser Gain Reduction Activation Threshold", -40.0, 0.0, -16.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gain_reduction_limit_db", "Maximum Allowed High-Frequency Sibilance Clamp Limit", -24.0, 0.0, -8.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("deesser_filter_bandwidth_q", "Detector Bandpass Sibilance Sensitivity Bandwidth", 0.5, 5.0, 1.8, "Q", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("solo_sibilant_band", "Solo Extracted Sibilant Band for Accurate Center Frequency Tuning", false, (34, 197, 94)))
        ),
        "StereoGoniometerVisualizer" => Box::new(
            GenericDspNodeUi::new("StereoGoniometerVisualizer", "Lissajous Vector Scope & Stereo Phase Alignment HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("display_gain_scale", "Lissajous Vector Beam Amplitude Scaling", 0.5, 4.0, 1.2, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("phosphor_persistence_ms", "Virtual Oscilloscope CRT Phosphor Decay Time", 20.0, 1000.0, 180.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("vector_scope_rotation_mode", "Vector Scope Axis Orientation & Geometry", vec!["45° Diamond Scope (Left/Right)".into(), "90° Cartesian Scope (X/Y)".into(), "Polar Spatial Imager".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("phase_correlation_alert_threshold", "Negative Phase Correlation Warning Alert Boundary", -1.0, 0.0, -0.2, "coeff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("mono_fold_sum_check", "Sum Audio Channels to Mono to Inspect Comb-Filtering Cancellation", false, (34, 197, 94)))
        ),
        "MasterSafetyClipper" => Box::new(
            GenericDspNodeUi::new("MasterSafetyClipper", "True-Peak Master Safety Brickwall Clipper & DC Offset Barrier HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("brickwall_ceiling_dbtp", "Maximum Hard Safety Ceiling True-Peak Level", -6.0, 0.0, -0.1, "dBTP", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("clipper_knee_softness", "Hyperbolic Soft-Clipping Knee Transition Width", 0.0, 6.0, 1.2, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("dc_offset_highpass_cutoff_hz", "Sub-Audible DC Blocking High-Pass Filter Corner", 5.0, 40.0, 15.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_mute_on_infinite_nan", "Auto-Mute Master Bus If Inf or NaN Sample Values Detected", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("emergency_attenuation_guard_db", "Emergency Headroom Pad Attenuation Level", -24.0, 0.0, 0.0, "dB", (34, 197, 94)))
        ),
        "MaskingReport" => Box::new(
            GenericDspNodeUi::new("MaskingReport", "AI Spectral Masking & Collision Diagnostic HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("overall_masking_score", "Overall Masking Overlap Dissonance Score", 0.0, 1.0, 0.25, "score", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("conflict_center_freq_hz", "Dominant Frequency Masking Conflict Center", 20.0, 16000.0, 250.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("conflict_bandwidth_q", "Psychoacoustic Masking Critical Bandwidth", 0.5, 8.0, 1.4, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("recommended_eq_dip_db", "Recommended Dynamic EQ Carve Attenuation", -18.0, 0.0, -3.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("temporal_overlap_pct", "Temporal Collision Duty Cycle Overlap", 0.0, 100.0, 35.0, "%", (34, 197, 94)))
        ),
        "AlignmentResult" => Box::new(
            GenericDspNodeUi::new("AlignmentResult", "Multi-Track Phase Alignment & Polarity Match HUD", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("phase_delay_samples", "Phase Delay Offset in Samples", -512.0, 512.0, 0.0, "samples", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("phase_offset_ms", "Phase Shift Sub-Millisecond Time Delay", -15.0, 15.0, 0.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cross_correlation_score", "Normalized Cross-Correlation Peak Alignment", 0.0, 1.0, 0.98, "corr", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("polarity_flip", "Invert Polarity 180 Degrees for Cancellation Check", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_hz", "Reference Alignment Sample Rate", 44100.0, 192000.0, 48000.0, "Hz", (34, 197, 94)))
        ),
        "ControlEvent" => Box::new(
            GenericDspNodeUi::new("ControlEvent", "Dynamic Sidechain Ducking & Control Matrix Message", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("frame_offset", "Sample Frame Sub-Block Offset", 0.0, 2048.0, 0.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("value", "Sidechain Control Peak Level", -60.0, 12.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("source_id", "Source Track Key Channel Index", 0.0, 64.0, 1.0, "ch", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("attack_time_ms", "Detector Attack Smoothing Response", 0.1, 100.0, 2.5, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("hold_samples", "Peak Hold Gate Duration", 0.0, 4800.0, 128.0, "samples", (34, 197, 94)))
        ),
        "SidechainBusId" => Box::new(
            GenericDspNodeUi::new("SidechainBusId", "Sidechain Compressor Multi-Bus Routing Matrix Slot", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("bus_index", "Auxiliary Send Channel Bus Index", 0.0, 32.0, 1.0, "bus", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gain_db", "Sidechain Send Input Gain Trim", -48.0, 18.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("highpass_cutoff_hz", "Detector High-Pass Key Filter", 20.0, 2000.0, 120.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_log("lowpass_cutoff_hz", "Detector Low-Pass Key Filter", 500.0, 20000.0, 8000.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("listen_sidechain", "Solo & Audition Key Detector Signal", false, (34, 197, 94)))
        ),
        "RenderResult" => Box::new(
            GenericDspNodeUi::new("RenderResult", "DSP Render Block Performance & Signal Metrics Analyzer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("peak_db", "Rendered Audio True Peak Level", -96.0, 6.0, -0.3, "dBFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rms_db", "Rendered Audio RMS Energy Level", -96.0, 0.0, -14.0, "dBFS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lufs_integrated", "EBU R128 Integrated Loudness", -48.0, -6.0, -14.0, "LUFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("underruns", "Real-Time Audio Buffer Underrun Count", 0.0, 100.0, 0.0, "count", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("render_time_ms", "Block Computation Execution Latency", 0.01, 20.0, 1.25, "ms", (34, 197, 94)))
        ),
        "DynamicsBandIndex" => Box::new(
            GenericDspNodeUi::new("DynamicsBandIndex", "Multi-Band Dynamics Crossover Band Frequency Indexing", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("crossover_slope_order", "Linkwitz-Riley Crossover Filter Slope", 0.0, 2.0, 1.0, "slope", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("low_mid_crossover_hz", "Low to Mid Crossover Frequency", 50.0, 500.0, 140.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mid_high_crossover_hz", "Mid to High Crossover Frequency", 1000.0, 10000.0, 3200.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("active_band_solo_mute_mask", "Selected Band Solo / Mute Routing", 0.0, 4.0, 0.0, "mask", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sidechain_band_coupling", "Cross-Band Dynamic Sidechain Leakage", 0.0, 1.0, 0.20, "leak", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_linear_phase_crossover", "Linear-Phase FIR Spectral Splitting", false, (14, 165, 233)))
        ),
        "DitherType" => Box::new(
            GenericDspNodeUi::new("DitherType", "Mastering Triangular PDF & Psychoacoustic Noise-Shaped Dither", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("dither_noise_algorithm", "Quantization Noise Shaping Profile", 0.0, 2.0, 1.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_bit_depth", "Target Quantization Bit Resolution", 0.0, 2.0, 0.0, "bits", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("noise_shaping_curve_order", "Psychoacoustic Noise Filter Order", 1.0, 5.0, 3.0, "ord", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_contour_shelf_db", "High-Frequency Ultrasonic Noise Shelf", -12.0, 12.0, 4.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dither_level_lsb_amplitude", "Dither Peak Injection Amplitude", 0.5, 2.0, 1.0, "LSB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_auto_blanking_on_silence", "Auto-Mute Dither Noise During Absolute Silence", true, (14, 165, 233)))
        ),
        "KSystemScale" => Box::new(
            GenericDspNodeUi::new("KSystemScale", "Bob Katz K-System Broadcast Loudness & Dynamic Range Metering", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("k_meter_standard", "Bob Katz K-Meter Headroom Calibration", 0.0, 2.0, 1.0, "scale", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_headroom_db", "Target Dynamic Range Headroom", 6.0, 24.0, 14.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("meter_ballistics_integration_ms", "RMS Integration Window Ballistics", 50.0, 1000.0, 300.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("red_zone_warning_threshold_db", "Over-Compression Warning Threshold", -3.0, 6.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spl_acoustic_reference_db", "Calibrated Monitor Listening Level", 60.0, 95.0, 83.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_true_peak_intersample_detection", "4x Oversampled True Peak Inter-Sample Metering", true, (14, 165, 233)))
        ),
        "BitDepth" => Box::new(
            GenericDspNodeUi::new("BitDepth", "Master Audio Export Word Length & Quantization Bit Depth", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("quantization_word_length", "Audio File Encoding Word Length Bits", 0.0, 3.0, 1.0, "bits", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("noise_shaping_curve_order", "Psychoacoustic Noise-Shaping Filter Order", 0.0, 3.0, 1.0, "order", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dither_amplitude_lsb", "Triangular Dither PDF Amplitude in LSBs", 0.5, 2.0, 1.0, "LSB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("inter_sample_peak_headroom_db", "True Peak Inter-Sample Headroom Guard", -3.0, 0.0, -0.3, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dc_offset_rejection_hz", "Highpass DC Offset Rejection Cutoff", 1.0, 20.0, 5.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_tpdf_triangular_dither", "Enable High-Pass Shaped TPDF Dithering", true, (14, 165, 233)))
        ),
        "StemExportFormat" => Box::new(
            GenericDspNodeUi::new("StemExportFormat", "Multi-Track Stem Batch Audio Encoding & Export Container", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("audio_container_format", "Audio File Encoding Format Container", 0.0, 3.0, 0.0, "fmt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_export_hz", "Stem Export Resampling Target Rate", 44100.0, 192000.0, 48000.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("flac_compression_level", "Lossless FLAC Encoding Compression Ratio", 0.0, 8.0, 5.0, "level", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mp3_cbr_bitrate_kbps", "MP3 Constant Bitrate Stream Bandwidth", 128.0, 320.0, 320.0, "kbps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("true_peak_margin_headroom_db", "Export Brickwall Limiter Margin Ceiling", -3.0, 0.0, -1.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_individual_stem_normalization", "Individually Normalize Stems to -14 LUFS", true, (14, 165, 233)))
        ),
        "BitDepthDitherQuantizer" => Box::new(
            GenericDspNodeUi::new("BitDepthDitherQuantizer", "TPDF Psychoacoustic Noise-Shaped Dither & Wordlength Reducer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_wordlength_bits", "Target Wordlength Bit Depth", 0.0, 3.0, 1.0, "bits", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("noise_shaping_curve", "Psychoacoustic Noise Shaping", 0.0, 3.0, 1.0, "shape", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dither_amplitude_lsb", "Dither Noise Amplitude", 0.5, 4.0, 2.0, "LSB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_mute_dither_on_digital_black", "Auto-Mute on Digital Silence", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("dc_dither_bias_guard", "DC Bias Rejection Guard", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("vintage_quantization_distortion", "Emulate Vintage ADC Truncation", false, (14, 165, 233)))
        ),
        "LoudnessEbuR128Normalizer" => Box::new(
            GenericDspNodeUi::new("LoudnessEbuR128Normalizer", "ITU-R BS.1770-4 & EBU R128 Dual-Stage Loudness Normalizer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_integrated_lufs", "Target Integrated Loudness", -24.0, -8.0, -14.0, "LUFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("maximum_true_peak_dbfs", "Maximum Intersample True Peak", -3.0, 0.0, -1.0, "dBFS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("streaming_target_preset", "Broadcasting & Streaming Profile", 0.0, 4.0, 0.0, "prof", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_loudness_range_expansion", "Allow Dynamic Loudness Expansion", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("gating_threshold_absolute_lufs", "Absolute Gating Threshold", -70.0, -50.0, -70.0, "LUFS", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("apply_brickwall_limiter_catch", "Apply Safety True-Peak Catch Limiter", true, (14, 165, 233)))
        ),
        "TruePeakIntersampleLimiter" => Box::new(
            GenericDspNodeUi::new("TruePeakIntersampleLimiter", "4x Oversampled True-Peak Brickwall Intersample Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("ceiling_threshold_dbfs", "True-Peak Ceiling Limit", -6.0, 0.0, -0.3, "dBFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lookahead_time_ms", "Lookahead Buffer Time", 0.5, 10.0, 2.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("release_time_constant_ms", "Limiter Release Envelope Time", 5.0, 500.0, 50.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("oversampling_rate", "Polyphase Oversampling Multiplier", 0.0, 2.0, 0.0, "over", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transient_character_mode", "Transient Saturation Character", 0.0, 3.0, 0.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("auto_release_envelope", "Adaptive Auto-Release Envelope", true, (14, 165, 233)))
        ),
        "DynamicMultibandGate" => Box::new(
            GenericDspNodeUi::new("DynamicMultibandGate", "4-Band Spectral Transient Noise Gate & Drum Bleed Reducer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("gate_crossover_low_hz", "Low / Low-Mid Crossover Cutoff", 60.0, 300.0, 120.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gate_crossover_mid_hz", "Low-Mid / High-Mid Crossover", 500.0, 3000.0, 1500.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gate_crossover_high_hz", "High-Mid / Air Crossover", 3000.0, 12000.0, 6000.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("low_band_threshold_db", "Low Band Kick Gate Threshold", -60.0, 0.0, -28.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_band_bleed_attenuation_db", "Treble Band Max Bleed Attenuation", -60.0, 0.0, -18.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_transient_lookahead_buffer", "2 ms Anticipatory Lookahead Buffer", true, (14, 165, 233)))
        ),
        "NonlinearHammerStrike" => Box::new(
            GenericDspNodeUi::new("NonlinearHammerStrike", "Nonlinear Felt/Wood Hammer Strike & Hysteresis Impact Engine", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("hammer_felt_elasticity_exponent", "Nonlinear Felt Compression Exponent", 1.5, 3.8, 2.6, "exp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hammer_mass_grams", "Striking Hammer Effective Mass", 1.0, 30.0, 8.5, "g", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("felt_hysteresis_damping", "Viscoelastic Hysteresis Damping Loss", 0.01, 0.8, 0.25, "hyst", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity_m_s", "Keybed Dynamic Strike Velocity", 0.1, 8.0, 2.2, "m/s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("string_strike_position_ratio", "String Fractional Strike Location", 0.05, 0.5, 0.125, "pos", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("tangent_rebound_clearance_ms", "Escapement Rebound Clearance Time", 0.5, 20.0, 3.5, "ms", (14, 165, 233)))
        ),
        "AdaptiveNeuralDeEsser" => Box::new(
            GenericDspNodeUi::new("AdaptiveNeuralDeEsser", "Predictive Psychoacoustic Neural Sibilance Suppressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("sibilance_detection_threshold_db", "Sibilance Detection Threshold", -48.0, 0.0, -18.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("adaptive_crossover_frequency_hz", "Dynamic Crossover Split Point", 3000.0, 12000.0, 6800.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("maximum_suppression_limit_db", "Maximum Sibilance Gain Reduction", -36.0, 0.0, -10.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lookahead_prediction_ms", "Neural Predictive Lookahead Window", 0.0, 10.0, 2.5, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("formant_envelope_retention", "Formant Envelope Naturalness Retention", 0.0, 1.0, 0.8, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("audition_delta_sibilance_solo", "Audition Removed Sibilance Solo", false, (14, 165, 233)))
        ),
        "MultibandUpwardCompressor" => Box::new(
            GenericDspNodeUi::new("MultibandUpwardCompressor", "Three-Band Upward/Downward Dynamic OTT Detail Compressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("upward_compression_depth_db", "Upward Compression Boost Depth", 0.0, 36.0, 12.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("downward_limiting_ratio", "Downward Limiting Compression Ratio", 1.0, 20.0, 4.0, ":1", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("low_mid_crossover_hz", "Bass to Mid Crossover Frequency", 50.0, 800.0, 180.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mid_high_crossover_hz", "Mid to Treble Crossover Frequency", 800.0, 10000.0, 2800.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("band_time_constant_preset", "Dynamic Time Constants Profile", 0.0, 3.0, 0.0, "preset", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("global_dynamics_mix_ratio", "Parallel Dry/Wet Compression Mix", 0.0, 1.0, 0.65, "mix", (14, 165, 233)))
        ),
        "SubharmonicTransientExciter" => Box::new(
            GenericDspNodeUi::new("SubharmonicTransientExciter", "Phase-Aligned Transient-Triggered Sub-Bass Synthesizer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("sub_harmonic_tuning_hz", "Synthesized Sub-Bass Frequency", 20.0, 90.0, 48.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transient_detection_threshold_db", "Kick Transient Detector Threshold", -36.0, 0.0, -12.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sub_pulse_decay_ms", "Sub-Bass Pulse Decay Envelope", 20.0, 800.0, 180.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("fundamental_phase_sync_deg", "Phase Lock Angle to Transient", 0.0, 360.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("harmonic_drive_saturation", "Sub Overdrive Saturation Drive", 0.0, 1.0, 0.18, "drive", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("direct_sub_clean_mix", "Direct Sub-Bass Output Mix", 0.0, 1.5, 0.75, "gain", (14, 165, 233)))
        ),
        "TruePeakOversampledLimiter" => Box::new(
            GenericDspNodeUi::new("TruePeakOversampledLimiter", "8x Polyphase FIR True-Peak Mastering Brickwall Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("ceiling_true_peak_db", "True-Peak Output Ceiling", -6.0, 0.0, -0.3, "dBFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("threshold_input_gain_db", "Limiter Input Drive Gain", 0.0, 24.0, 4.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lookahead_time_ms", "Transient Lookahead Horizon", 0.1, 10.0, 1.5, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("auto_release_profile", "Adaptive Auto-Release Curve", 0.0, 3.0, 1.0, "mode", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("oversampling_ratio", "FIR Oversampling Factor", 0.0, 3.0, 2.0, "mult", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dither_tpdf", "TPDF Mastering Triangular Dither", true, (14, 165, 233)))
        ),
        "DynamicTransientDeEsser" => Box::new(
            GenericDspNodeUi::new("DynamicTransientDeEsser", "Adaptive Frequency-Tracking Dynamic Sibilance De-Esser", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("deesser_threshold_db", "Sibilance Detection Threshold", -48.0, 0.0, -22.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sibilance_center_frequency_hz", "Sibilant Center Frequency", 3000.0, 14000.0, 6800.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("attenuation_reduction_depth_db", "Maximum Sibilance Gain Reduction", 0.0, 24.0, 8.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tracking_bandwidth_octaves", "Sidechain Filter Bandwidth", 0.2, 2.5, 0.8, "oct", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("deess_attack_time_ms", "Fast Attack Response Time", 0.1, 20.0, 1.2, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("sidechain_audition_solo", "Audition Sidechain Filter Band Solo", false, (14, 165, 233)))
        ),
        "SubharmonicBassReinforcer" => Box::new(
            GenericDspNodeUi::new("SubharmonicBassReinforcer", "Phase-Locked Sub-Octave Fundamental Synthesizer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("subharmonic_gain_db", "Synthesized Sub-Bass Level", -36.0, 12.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sub_octave_interval", "Subharmonic Frequency Divider", 0.0, 2.0, 0.0, "intv", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("upper_cutoff_frequency_hz", "Sub-Bass Synthesis Low-Pass Filter", 40.0, 150.0, 85.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("phase_lock_tracking_speed_ms", "Pitch Tracking Phase Lock Speed", 1.0, 30.0, 5.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dynamics_ducking_sensitivity", "Kick Drum Masking Ducking", 0.0, 1.0, 0.45, "duck", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("saturation_odd_harmonics_mix", "Sub-Bass Harmonic Drive Saturation", 0.0, 1.0, 0.25, "sat", (14, 165, 233)))
        ),
        "AdaptiveSpectralDenoiser" => Box::new(
            GenericDspNodeUi::new("AdaptiveSpectralDenoiser", "Psychoacoustic Multiband FFT Noise Profiler & Spectral Gate", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("noise_reduction_depth_db", "Spectral Denoising Attenuation Depth", 0.0, 40.0, 14.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("masking_threshold_bias_db", "Auditory Masking Sensitivity Offset", -12.0, 12.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_smoothing_factor", "Temporal Spectral Envelope Smoothing", 0.0, 1.0, 0.65, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("fft_window_size_bins", "FFT Transform Resolution", 0.0, 3.0, 1.0, "bins", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("learn_noise_fingerprint", "Profile Background Stationary Noise", false, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("audition_noise_residual_delta", "Audition Attenuated Noise Residual", false, (14, 165, 233)))
        ),
        "TruePeakMasteringClipper" => Box::new(
            GenericDspNodeUi::new("TruePeakMasteringClipper", "Polyphase Oversampled Inter-Sample Peak Hard/Soft Clipper", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("ceiling_threshold_dbfs", "Brickwall Clipping Peak Ceiling", -6.0, 0.0, -0.3, "dBFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("clipper_input_gain_db", "Pre-Clipper Input Drive Gain", 0.0, 18.0, 3.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soft_knee_radius_db", "Clipping Transition Soft-Knee Radius", 0.0, 6.0, 1.2, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("clipper_transfer_curve", "Nonlinear Clipping Transfer Curve", 0.0, 3.0, 0.0, "curve", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("oversampling_polyphase_factor", "Polyphase Oversampling Multiplier", 0.0, 3.0, 2.0, "x", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("dither_noise_shaping_curve", "Mastering Dither & Noise Shaping", 0.0, 3.0, 2.0, "dith", (14, 165, 233)))
        ),
        "HarmonicSubBassExciter" => Box::new(
            GenericDspNodeUi::new("HarmonicSubBassExciter", "Pitch-Tracking Subharmonic Waveform Generator & Bass Enhancer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("subharmonic_octave_blend_db", "Sub-Octave Synthesizer Blend Level", -30.0, 6.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("direct_fundamental_reinforce_db", "Original Fundamental Presence Boost", -12.0, 12.0, 2.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tracking_frequency_cutoff_hz", "Sub-Bass Tracking Low-Pass Ceiling", 40.0, 200.0, 90.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("harmonic_waveform_shape", "Synthesized Sub-Harmonic Waveform", 0.0, 3.0, 0.0, "wave", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dynamics_envelope_attack_ms", "Subharmonic Follower Attack Time", 0.5, 50.0, 8.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("dynamics_envelope_release_ms", "Subharmonic Follower Release Time", 10.0, 500.0, 120.0, "ms", (14, 165, 233)))
        ),
        "OpticalVactrolCompressor" => Box::new(
            GenericDspNodeUi::new("OpticalVactrolCompressor", "Dual-Time-Constant Optoelectronic Vactrol Leveling Amplifier", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("peak_reduction_drive_db", "Optical Cell Peak Reduction Drive", 0.0, 40.0, 18.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("output_make_up_gain_db", "Tube Make-Up Amplifier Gain", 0.0, 30.0, 8.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("compression_ratio_mode", "Dynamic Compression Ratio Characteristic", 0.0, 1.0, 0.0, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vactrol_photocell_decay_memory", "Photoresistor Chemical Memory Lag", 0.0, 1.0, 0.65, "mem", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("emphasis_hf_sidechain_filter_db", "High-Frequency Sidechain Pre-Emphasis", 0.0, 12.0, 4.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("tube_output_stage_warmth", "12AX7 Vacuum Tube Output Saturation", 0.0, 1.0, 0.35, "warm", (14, 165, 233)))
        ),
        "DynamicLoudnessTargetLeveler" => Box::new(
            GenericDspNodeUi::new("DynamicLoudnessTargetLeveler", "EBU R128 / ITU-R BS.1770-4 Automated Loudness Leveler", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_loudness_lufs", "Target Program Integrated Loudness", -30.0, -9.0, -14.0, "LUFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("maximum_true_peak_dbfs", "Ceiling Inter-Sample Peak Limit", -6.0, 0.0, -1.0, "dBTP", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("leveler_speed_response", "Adaptive RMS/LUFS Gain Ride Speed", 0.1, 5.0, 1.0, "spd", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("maximum_boost_gain_db", "Maximum Allowable Upward Leveling Boost", 0.0, 18.0, 6.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("maximum_cut_gain_db", "Maximum Allowable Downward Attenuation", 0.0, 24.0, 12.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("dialogue_gating_speech", "Apply ITU-R BS.1770-4 -10 LU Relative Gating", true, (14, 165, 233)))
        ),
        "MultibandTransientHarmonizer" => Box::new(
            GenericDspNodeUi::new("MultibandTransientHarmonizer", "4-Band Dynamic Transient vs. Sustain Harmonizer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("low_band_transient_boost_db", "Bass Band Attack Transient Punch", -12.0, 12.0, 3.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("low_mid_sustain_warmth_db", "Low-Mid Sustain Harmonic Warmth Drive", 0.0, 18.0, 2.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_mid_transient_crisp_db", "High-Mid Transient Snap & Crack", -12.0, 12.0, 2.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_band_air_sustain_db", "Air Band Shimmer & Sustain Extension", -12.0, 12.0, 1.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transient_detection_sensitivity", "Envelope Differential Attack Sensitivity", 0.1, 2.0, 1.0, "sens", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("audition_isolated_transients", "Solo Transient Signal Layer Across All Bands", false, (14, 165, 233)))
        ),
        "MasteringTruePeakDeClipper" => Box::new(
            GenericDspNodeUi::new("MasteringTruePeakDeClipper", "Inter-Sample True Peak Spectral De-Clipper & Reconstructor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("clipping_threshold_dbfs", "Flat-Top Digital Clipping Detection Threshold", -6.0, 0.0, -0.2, "dBFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("reconstruction_crest_headroom_db", "Dynamic Headroom Expansion Restoration", 0.0, 12.0, 3.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spline_interpolation_order", "Peak Reconstruction Interpolation Algorithm", 0.0, 3.0, 1.0, "alg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("harmonic_decay_estimation", "High-Order Clipping Harmonic Attenuation", 0.0, 1.0, 0.7, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("audition_clipped_spikes_solo", "Solo Isolated Reconstructed Clipping Spikes", false, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("post_repair_true_peak_limit", "True-Peak Brickwall Inter-Sample Safety Guard", true, (14, 165, 233)))
        ),
        "SpectralTransientDeClicker" => Box::new(
            GenericDspNodeUi::new("SpectralTransientDeClicker", "Surgical Sub-Millisecond Spectral De-Clicker & Plosive Tamer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("click_sensitivity_threshold", "Click Detection Sensitivity Ratio", 0.1, 10.0, 3.5, "sens", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transient_burst_width_us", "Maximum Click Burst Duration", 20.0, 2000.0, 250.0, "us", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_smoothing_decay_ms", "Autoregressive Repair Window", 0.5, 20.0, 3.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_bias_weight", "High Frequency Detection Weight", 0.0, 2.0, 1.2, "bias", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("crest_factor_headroom_db", "Permitted Crest Factor Headroom", 0.0, 12.0, 4.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("audition_delta_clicks_solo", "Solo Removed Click Signal Delta", false, (14, 165, 233)))
        ),
        "MultichannelLoudnessRadarMeter" => Box::new(
            GenericDspNodeUi::new("MultichannelLoudnessRadarMeter", "EBU R128 / ITU-R BS.1770 Real-Time Loudness Radar Meter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_integrated_lufs", "Target Program Integrated Loudness", -30.0, -9.0, -14.0, "LUFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("momentary_ceiling_lufs", "Momentary Over-Compression Ceiling", -18.0, -3.0, -9.0, "LUFS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("loudness_range_target_lu", "Target Loudness Range (LRA) Bracket", 2.0, 20.0, 8.0, "LU", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("true_peak_hold_ms", "True-Peak Intersample Peak Hold Time", 500.0, 10000.0, 3000.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("radar_history_speed", "Radar History Refresh Interval", 0.1, 5.0, 1.0, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_relative_gate_metering", "Apply ITU -10 LU Relative Gating", true, (14, 165, 233)))
        ),
        "TubeOptoMasterCompressor" => Box::new(
            GenericDspNodeUi::new("TubeOptoMasterCompressor", "Dual-Stage Vacuum Tube & Optoelectronic Mastering Compressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("compression_threshold_db", "Optical Compression Threshold", -36.0, 0.0, -16.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("compression_ratio", "Leveling Compression Ratio Slope", 1.2, 20.0, 3.5, ":1", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("opto_cell_memory_decay", "Optocell Memory Lag Release Time", 50.0, 2500.0, 350.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tube_harmonic_color_db", "Triode Plate Saturation Harmonic Drive", 0.0, 18.0, 4.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sidechain_hpf_cutoff_hz", "Detector Sidechain Highpass Filter", 20.0, 300.0, 90.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("stereo_sidechain_link", "Link Left/Right Optical Detectors", true, (14, 165, 233)))
        ),
        "DynamicSidechainSpectralDucker" => Box::new(
            GenericDspNodeUi::new("DynamicSidechainSpectralDucker", "Frequency-Selective Real-Time Sidechain Spectral Ducker", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("sidechain_trigger_sensitivity_db", "Sidechain Trigger Detection Threshold", -40.0, 0.0, -18.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("maximum_ducking_attenuation_db", "Maximum Spectral Carving Cut Depth", 0.0, 24.0, 6.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("attack_carving_speed_ms", "Spectral Ducking Attack Response Time", 0.5, 50.0, 5.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("release_recovery_speed_ms", "Spectral Restoration Release Time", 10.0, 500.0, 80.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spectral_focus_center_hz", "Primary Masking Conflict Frequency", 40.0, 10000.0, 1200.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("listen_carved_masking_delta", "Audition Removed Masking Energy Delta", false, (14, 165, 233)))
        ),
        "VariMuMasterLimiter" => Box::new(
            GenericDspNodeUi::new("VariMuMasterLimiter", "Variable-Mu Valve Mastering Peak Limiter & Bus Glue", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold_ceiling_db", "Variable-Mu Limiting Threshold", -24.0, 0.0, -10.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tube_recovery_time_ms", "Triode Discharge Recovery Time", 50.0, 2000.0, 250.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("detector_sidechain_hpf_hz", "Sidechain High-Pass Bass Filter", 20.0, 300.0, 80.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("master_glue_compression_ratio", "Peak Compression Dynamic Ratio", 1.5, 12.0, 4.0, ":1", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("output_makeup_gain_db", "Clean Transformer Makeup Gain", -6.0, 18.0, 2.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("dual_mono_independent_detectors", "Dual-Mono Independent Detector Cell", false, (14, 165, 233)))
        ),
        "TransientSustainDecomposer" => Box::new(
            GenericDspNodeUi::new("TransientSustainDecomposer", "Dual-Path Transient & Sustained Harmonic Splitter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("transient_detection_sensitivity", "Transient Attack Detection Sensitivity", 0.1, 10.0, 2.0, "sens", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transient_path_gain_db", "Isolated Transient Stream Gain", -24.0, 12.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sustain_path_gain_db", "Isolated Sustained Body Gain", -24.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("smoothing_transition_time_ms", "Stream Crossfade Transition Time", 1.0, 50.0, 8.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transient_channel_stereo_width", "Transient Layer Stereo Panorama Width", 0.0, 200.0, 100.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("solo_transient_layer_only", "Solo Isolated Transient Stream", false, (14, 165, 233)))
        ),
        "ParallelUpwardExpansionMaximizer" => Box::new(
            GenericDspNodeUi::new("ParallelUpwardExpansionMaximizer", "Parallel Upward Dynamic Expander & Micro-Dynamic Maximizer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("expansion_threshold_floor_db", "Upward Expansion Detection Floor", -60.0, -18.0, -36.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("upward_expansion_ratio", "Low-Level Dynamic Expansion Slope", 1.1, 4.0, 1.8, ":1", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("micro_dynamics_boost_gain_db", "Micro-Detail Parallel Boost Gain", 0.0, 18.0, 4.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("attack_envelope_window_ms", "Detector Window Attack Response", 0.5, 100.0, 15.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("release_recovery_envelope_ms", "Upward Gain Smooth Decay Release", 20.0, 1000.0, 180.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("audition_expanded_component_solo", "Solo Isolated Low-Level Details", false, (14, 165, 233)))
        ),
        "OpticalTubeCompressorLimiter" => Box::new(
            GenericDspNodeUi::new("OpticalTubeCompressorLimiter", "Classic Electro-Optical Teletronix Attenuator & Valve Gain Cell", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("peak_reduction_attenuation_db", "Optical Peak Reduction Attenuation", 0.0, 40.0, 10.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("electro_optical_lag_hysteresis", "Photocell Memory Lag Hysteresis", 0.0, 1.0, 0.45, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("vacuum_tube_makeup_gain_db", "Triode Tube Makeup Amplifier Gain", 0.0, 30.0, 8.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sidechain_emphasis_freq_hz", "Sidechain Pre-Emphasis Center Frequency", 100.0, 10000.0, 1000.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("opto_cell_response_mode", "Optical Response Speed Profile Mode", 0.0, 2.0, 0.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("link_stereo_optical_detectors", "Stereo Optical Detector Cell Link", true, (14, 165, 233)))
        ),
        "TransientShaperDualBand" => Box::new(
            GenericDspNodeUi::new("TransientShaperDualBand", "Dual-Band Frequency-Split Transient & Sustain Envelope Shaper", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("crossover_frequency_hz", "Bass / Treble Split Crossover", 80.0, 2000.0, 350.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("low_band_attack_gain_db", "Low Band Punch Attack Gain", -24.0, 24.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("low_band_sustain_gain_db", "Low Band Resonance Sustain Gain", -24.0, 24.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_band_attack_gain_db", "High Band Snap Attack Gain", -24.0, 24.0, 3.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_band_sustain_gain_db", "High Band Room Sustain Gain", -24.0, 24.0, -2.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("clip_transient_peaks_soft_knee", "Soft-Knee Peak Clipper Safety Guard", true, (14, 165, 233)))
        ),
        "SubharmonicBassExciter" => Box::new(
            GenericDspNodeUi::new("SubharmonicBassExciter", "Analog Subharmonic Waveform Synthesizer & Low-End Bass Extender", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("sub_fundamental_octave_blend", "1st Subharmonic (-1 Octave) Level", 0.0, 1.0, 0.5, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sub_second_octave_blend", "2nd Subharmonic (-2 Octaves) Level", 0.0, 1.0, 0.2, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lowpass_isolation_cutoff_hz", "Sub Detection Lowpass Filter", 40.0, 250.0, 90.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dynamic_sub_drive_saturation", "Subharmonic Drive & Saturation", 0.0, 1.0, 0.35, "drive", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bass_mono_fold_hz", "Low Bass Mono Summing Frequency", 30.0, 200.0, 100.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("phase_invert_subharmonics", "Phase-Invert Synthesized Subharmonics", false, (14, 165, 233)))
        ),
        "MasteringTruePeakDitherLimiter" => Box::new(
            GenericDspNodeUi::new("MasteringTruePeakDitherLimiter", "Integrated True-Peak Intersample Brickwall Limiter & Psychoacoustic Dither", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("ceiling_true_peak_dbfs", "Master True-Peak Brickwall Ceiling", -6.0, 0.0, -0.3, "dBFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("intersample_oversampling_ratio", "Oversampling True-Peak Factor", 1.0, 16.0, 8.0, "x", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("release_dynamic_auto_recovery_ms", "Program-Adaptive Release Recovery Time", 5.0, 500.0, 45.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("psychoacoustic_noise_shaping_db", "F-Weighting Dither Noise Shaping Depth", 0.0, 18.0, 6.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dither_target_bit_depth", "Target Quantization Export Bit Depth Mode", 0.0, 2.0, 0.0, "bits", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("compliance_itu_r_bs1770_check", "ITU-R BS.1770 True-Peak Compliance", true, (14, 165, 233)))
        ),
        "MultibandUpwardDownwardCompressor" => Box::new(
            GenericDspNodeUi::new("MultibandUpwardDownwardCompressor", "4-Band OTT-Style Upward/Downward Dynamic Range Squeezer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("crossover_low_hz", "Sub-Bass / Low-Mid Crossover", 40.0, 500.0, 120.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("crossover_high_hz", "High-Mid / Treble Crossover", 1500.0, 12000.0, 4500.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("upward_expansion_depth_db", "Upward Compression Lift Gain", 0.0, 36.0, 14.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("downward_compression_ratio", "Downward Peak Compression Ratio", 1.0, 20.0, 6.0, ":1", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dynamics_response_time_ms", "Attack / Release Envelope Ballistics", 1.0, 100.0, 25.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_true_stereo_sidechain_link", "Stereo Detector Sidechain Linking", true, (14, 165, 233)))
        ),
        "MasterTapeSaturatorMaximizer" => Box::new(
            GenericDspNodeUi::new("MasterTapeSaturatorMaximizer", "Precision Mastering Tape Saturation, Head Bump & Loudness Maximizer", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("tape_flux_drive_level_db", "Magnetic Tape Flux Drive Gain", 0.0, 20.0, 4.5, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("low_head_bump_resonance_hz", "Reproduce Head Bump Bass Tuning", 30.0, 90.0, 55.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_tape_soften_khz", "High-Frequency Tape Roll-Off Knee", 10.0, 24.0, 18.5, "kHz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("even_odd_harmonic_saturation_blend", "Even vs Odd Harmonic Saturation Balance", -1.0, 1.0, 0.2, "bal", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("brickwall_output_margin_dbfs", "Master Output Brickwall Ceiling", -3.0, 0.0, -0.1, "dBFS", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_constant_loudness_monitoring", "Auto-Gain Loudness Matched Auditioning", true, (14, 165, 233)))
        ),
        "StereoDynamicDeClipper" => Box::new(
            GenericDspNodeUi::new("StereoDynamicDeClipper", "Adaptive Audio Forensic Waveform Restoration & Peak De-Clipper", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("clip_detection_threshold_dbfs", "Clipping Flat-Top Detection Threshold", -6.0, 0.0, -0.2, "dBFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cubic_spline_reconstruction_sharpness", "Cubic Spline Polynomial Tension", 0.1, 2.0, 0.95, "tens", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dynamic_headroom_expansion_db", "Post-Restoration Headroom Attenuation", 0.0, 12.0, 3.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transient_edge_smoothing_ms", "Discontinuity Edge Smoothing Filter", 0.05, 5.0, 0.4, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("harmonic_aliasing_filter_mode", "Reconstruction Anti-Aliasing Oversampling Mode", 0.0, 2.0, 1.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("audition_isolated_reconstructed_peaks", "Solo Reconstructed Peak Material (Delta)", false, (14, 165, 233)))
        ),
        "SonoluminescenceCavitationSonifier" => Box::new(
            GenericDspNodeUi::new("SonoluminescenceCavitationSonifier", "Acoustic Cavitation Bubble Picosecond Shockwave & Luminescence Sonifier", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("cavitation_drive_amplitude_db", "Acoustic Pressure Drive Intensity", 0.0, 36.0, 18.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ambient_bubble_radius_microns", "Equilibrium Bubble Equilibrium Radius", 1.0, 50.0, 5.0, "um", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("liquid_viscous_damping_poise", "Liquid Medium Viscosity Damping", 0.005, 0.1, 0.01, "P", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("shockwave_hypersonic_compression", "Hypersonic In-Rushing Gas Shock Mach", 0.1, 5.0, 1.8, "Mach", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("luminescence_thermal_flash_target", "Core Quasi-Thermal Flash Temperature", 1000.0, 50000.0, 12000.0, "K", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_single_bubble_synchronous_mode", "Synchronous Single-Bubble Cavitation Mode", true, (14, 165, 233)))
        ),
        "AiAutonomousMasteringChain" => Box::new(
            GenericDspNodeUi::new("AiAutonomousMasteringChain", "Autonomous Multi-Stage AI Mastering Balance & Loudness Chain", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_integrated_lufs", "Master Integrated Loudness Target", -24.0, -6.0, -14.0, "LUFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spectral_profile_matching_strength", "Genre Spectral Reference Matching", 0.0, 1.0, 0.75, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dynamic_crest_expansion_factor", "Dynamic Crest Factor Transient Preserver", 0.5, 2.0, 1.0, "factor", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stereo_image_clarity_enhancement", "Stereo Width & Correlation Enhancer", 0.0, 1.0, 0.35, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("ceiling_true_peak_margin_db", "Brickwall True-Peak Output Ceiling", -3.0, 0.0, -0.8, "dBTP", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_intersample_oversampled_guard", "8x Oversampled Intersample Peak Sentry", true, (14, 165, 233)))
        ),
        "SpectralEntropyTransientGate" => Box::new(
            GenericDspNodeUi::new("SpectralEntropyTransientGate", "Spectral Entropy & Shannon Information Transient Dynamic Gate", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("entropy_gate_threshold", "Shannon Entropy Gate Threshold", 0.1, 1.0, 0.45, "entropy", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spectral_crest_factor_bias", "High-Frequency Spectral Crest Weight", 0.0, 1.0, 0.7, "weight", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gate_open_attack_time_ms", "Gate Response Trigger Attack Time", 0.1, 50.0, 2.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("gate_closure_hold_time_ms", "Gate Open Hold Duration", 5.0, 500.0, 45.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("ambient_floor_attenuation_db", "Closed Gate Floor Attenuation Depth", -80.0, 0.0, -36.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_lookahead_transient_window", "Zero-Phase Lookahead Transient Detection", true, (14, 165, 233)))
        ),
        "OptoelectronicVactrolOptocoupler" => Box::new(
            GenericDspNodeUi::new("OptoelectronicVactrolOptocoupler", "Cadmium Sulfide (CdS) Dual-Vactrol Non-Linear Leveler", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("optocoupler_drive_level_db", "Optical LED Driver Excitation Level", -30.0, 20.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("photoresistor_dark_resistance_mohm", "Photoresistor Dark Resistance", 0.5, 50.0, 10.0, "MOhm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("light_history_memory_decay_s", "Photoconductive Memory Decay Lag", 0.05, 5.0, 0.8, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("optical_compression_ratio", "Optocoupler Compression Slope", 1.5, 20.0, 4.0, ":1", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vintage_vactrol_cell_type", "Vintage Vactrol Cell Selection", 0.0, 3.0, 0.0, "cell", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_parasitic_capacitance_lag", "Parasitic Junction Capacitance Filter", true, (14, 165, 233)))
        ),
        "EbuLoudnessAutoTargetLeveler" => Box::new(
            GenericDspNodeUi::new("EbuLoudnessAutoTargetLeveler", "EBU R128 / ITU-R BS.1770 Autonomous Broadcast Leveler", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("target_integrated_lufs", "Target Integrated Broadcast LUFS", -24.0, -9.0, -14.0, "LUFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("loudness_range_lra_max_lu", "Maximum Permitted Loudness Range (LRA)", 2.0, 18.0, 7.0, "LU", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("momentary_lookahead_time_ms", "Momentary Loudness Lookahead Window", 5.0, 250.0, 50.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("maximum_recovery_rate_db_s", "Slow Automatic Gain Recovery Rate", 0.1, 5.0, 0.8, "dB/s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("gating_relative_threshold_lu", "ITU-R BS.1770 Gating Silence Threshold", -20.0, -8.0, -10.0, "LU", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_k_weighting_psychoacoustic_filter", "Pre-Filter K-Weighting High-Shelf & HPF", true, (14, 165, 233)))
        ),
        "DynamicSpectralDeEsser" => Box::new(
            GenericDspNodeUi::new("DynamicSpectralDeEsser", "Phase-Neutral Spectral Sibilance Suppressor & Split-Band De-Esser", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("deesser_frequency_crossover_hz", "Sibilance Band High Crossover", 2000.0, 14000.0, 6200.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sibilance_reduction_threshold_db", "Sibilance Dynamic Detection Threshold", -40.0, 0.0, -18.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("attenuation_reduction_depth_db", "Maximum Sibilant Suppression Depth", 0.0, 24.0, 8.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spectral_listen_monitoring_mode", "Sidechain Sibilance Band Audition Mode", 0.0, 1.0, 0.0, "mode", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("adaptive_release_recovery_speed_ms", "Adaptive Ballistics Recovery Release", 5.0, 150.0, 25.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_split_band_dynamic_ducking", "Split-Band Selective Frequency Ducking", true, (14, 165, 233)))
        ),
        "AdaptiveNoiseGateTransientExpander" => Box::new(
            GenericDspNodeUi::new("AdaptiveNoiseGateTransientExpander", "Adaptive Noise Gate & Transient Downward Expander", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("gate_threshold_db", "Downward Expander Detection Threshold", -80.0, -10.0, -42.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("expansion_ratio", "Dynamic Downward Expansion Ratio", 1.0, 20.0, 4.0, ":1", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hysteresis_headroom_db", "Chatter Suppression Hysteresis Margin", 0.0, 12.0, 3.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("gate_lookahead_ms", "Optical Transient Lookahead Buffer", 0.0, 20.0, 2.5, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("release_envelope_decay_ms", "Smooth Envelope Decay Release Speed", 5.0, 1000.0, 80.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_sidechain_bandpass_filter", "Critical Band Vocal Sidechain Isolation", true, (14, 165, 233)))
        ),
        "MasteringTruePeakLimiterOversampled" => Box::new(
            GenericDspNodeUi::new("MasteringTruePeakLimiterOversampled", "8x Oversampled Linear-Phase True Peak Brickwall Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("ceiling_threshold_dbfs", "True-Peak Maximum Output Ceiling", -12.0, 0.0, -0.3, "dBFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("input_makeup_boost_gain_db", "Loudness Maximizer Makeup Boost", 0.0, 24.0, 4.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("limiter_lookahead_time_ms", "Inter-Sample Lookahead Window", 0.5, 15.0, 4.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("adaptive_release_time_ms", "Program-Dependent Adaptive Release", 10.0, 500.0, 65.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("intersample_peak_headroom_margin_db", "Codec Streaming ISP Safety Margin", 0.05, 1.0, 0.2, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_tpdf_triangular_dither", "Triangular Probability Density Dither", true, (14, 165, 233)))
        ),
        "LookaheadDynamicDeEsserSibilance" => Box::new(
            GenericDspNodeUi::new("LookaheadDynamicDeEsserSibilance", "Lookahead Dynamic Spectral De-Esser", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("sibilance_center_frequency_hz", "Sibilance Detection Center Frequency", 3000.0, 12000.0, 6500.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("deesser_threshold_dbfs", "Dynamic Attenuation Engagement Threshold", -40.0, 0.0, -18.0, "dBFS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sibilance_reduction_ratio", "Downward Compression Ratio Slope", 1.5, 10.0, 4.0, ":1", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lookahead_buffer_time_ms", "Transient Lookahead Anticipation Time", 0.5, 10.0, 2.5, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sibilance_recovery_release_ms", "Adaptive Sibilance Gain Recovery Time", 5.0, 150.0, 35.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_audition_sidechain_monitor", "Solo Sibilance Detection Filter Path", false, (14, 165, 233)))
        ),
        "MultibandDownwardSpillExpander" => Box::new(
            GenericDspNodeUi::new("MultibandDownwardSpillExpander", "Multiband Downward Drum & Stage Spill Expander", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("low_band_expansion_threshold_db", "Low Band Bleed Threshold", -60.0, -10.0, -36.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mid_band_expansion_threshold_db", "Mid Band Bleed Threshold", -60.0, -10.0, -32.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_band_expansion_threshold_db", "High Band Bleed Threshold", -60.0, -10.0, -28.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("expansion_ratio_attenuation_slope", "Downward Expansion Attenuation Ratio", 1.2, 8.0, 2.5, ":1", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("release_envelope_hysteresis_ms", "Hold & Release Smoothing Envelope", 10.0, 500.0, 60.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_sidechain_frequency_weighting", "Vocal/Snare Sidechain Spectral Weighting", true, (14, 165, 233)))
        ),
        "DynamicSpectralCompressorDeEsser" => Box::new(
            GenericDspNodeUi::new("DynamicSpectralCompressorDeEsser", "Dynamic Multi-Band Spectral De-Esser", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("sibilance_center_frequency_hz", "Sibilance Target Center Frequency", 3000.0, 14000.0, 6800.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sibilance_bandwidth_octaves", "Sibilance Detection Bandwidth", 0.5, 3.0, 1.2, "oct", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dynamic_reduction_threshold_db", "Dynamic Suppression Threshold", -40.0, 0.0, -18.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("compression_ratio", "Gain Reduction Compression Ratio", 1.0, 20.0, 4.5, ":1", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("detector_lookahead_ms", "Lookahead Transient Buffer Delay", 0.0, 10.0, 2.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_split_band_solo", "Solo Sibilance Sidechain Band", false, (14, 165, 233)))
        ),
        "MultibandTruePeakMasterLimiter" => Box::new(
            GenericDspNodeUi::new("MultibandTruePeakMasterLimiter", "Multiband Inter-Sample True-Peak Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("master_ceiling_level_dbfs", "Limiter True-Peak Output Ceiling", -6.0, 0.0, -0.3, "dBFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("master_pre_gain_drive_db", "Master Input Threshold Pre-Gain", -6.0, 24.0, 3.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("release_recovery_time_ms", "Transient Envelope Release Recovery", 5.0, 500.0, 45.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("low_band_saturation_guard_db", "Sub-Bass Limiting Soft-Clip Saturation", 0.0, 6.0, 1.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("oversampling_order_factor", "Linear Phase Oversampling Rate (2x/4x/8x)", 2.0, 8.0, 4.0, "x", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dither_noise_shaping", "TPDF Dither & Psychoacoustic Noise Shaping", true, (14, 165, 233)))
        ),
        "NonlinearOptocouplerOpticalCompressor" => Box::new(
            GenericDspNodeUi::new("NonlinearOptocouplerOpticalCompressor", "Electro-Optical Optocoupler Program-Dependent Compressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("peak_reduction_gain_db", "Optical Cell Peak Reduction", -60.0, 0.0, -18.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("luminescent_primary_release_ms", "Electroluminescent Primary Decay", 10.0, 500.0, 60.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("photocell_memory_lag_seconds", "CdS Photoconductive Memory Secondary Lag", 0.1, 10.0, 1.5, "sec", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("frequency_weighted_pre_emphasis_db", "HF Sidechain Pre-Emphasis Boost", 0.0, 12.0, 3.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("makeup_amplification_gain_db", "Tube Output Makeup Stage Gain", 0.0, 40.0, 12.0, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_program_dependent_dual_knees", "Historical Program-Dependent Dual Knee", true, (34, 197, 94)))
        ),
        "MultibandMidSideMasteringCompressor" => Box::new(
            GenericDspNodeUi::new("MultibandMidSideMasteringCompressor", "Tri-Band Mid-Side Precision Mastering Compressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("low_mid_crossover_frequency_hz", "Low-to-Mid Crossover Frequency", 60.0, 400.0, 140.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mid_high_crossover_frequency_hz", "Mid-to-High Crossover Frequency", 1500.0, 8000.0, 3200.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mid_channel_compression_ratio", "Mid Center Punch Compression Ratio", 1.0, 10.0, 2.2, ":1", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("side_channel_compression_ratio", "Side Ambience Compression Ratio", 1.0, 10.0, 1.8, ":1", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("stereo_side_channel_gain_db", "Stereo Spatial Width Makeup Gain", -12.0, 6.0, 1.2, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_linear_phase_crossover_filter", "FIR Linear-Phase Crossover Lattice", true, (34, 197, 94)))
        ),
        "MultibandTransientKneeExpander" => Box::new(
            GenericDspNodeUi::new("MultibandTransientKneeExpander", "Quad-Band Downward Spill & Transient Expander", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("expansion_ratio_slope", "Downward Expansion Ratio", 1.1, 8.0, 2.5, ":1", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("downward_threshold_db", "Global Expansion Floor Threshold", -60.0, -10.0, -32.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("quad_crossover_low_hz", "Low-to-Mid Crossover Split Frequency", 60.0, 500.0, 160.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("quad_crossover_high_hz", "Mid-to-High Crossover Split Frequency", 1500.0, 12000.0, 4500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("envelope_hold_duration_ms", "Transient Peak Hold Duration", 0.0, 100.0, 15.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_transient_lookahead_gate", "Zero-Distortion Lookahead Detection", true, (34, 197, 94)))
        ),
        "DualStageOpticalVactrolLimiter" => Box::new(
            GenericDspNodeUi::new("DualStageOpticalVactrolLimiter", "Dual-Cell Vactrol Optoisolator Fast Peak Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("vactrol_led_threshold_db", "Vactrol LED Conduction Threshold", -40.0, 0.0, -14.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("primary_peak_limiting_ratio", "Optical Compression Ratio", 2.0, 40.0, 10.0, ":1", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vactrol_photoresistor_memory_ms", "CdS Photoconductive Memory Decay", 50.0, 5000.0, 850.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("analog_tube_warmth_drive_db", "Post-Limiter Tube Makeup Drive", 0.0, 24.0, 6.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("output_ceiling_brickwall_db", "Absolute Output Safety Ceiling", -12.0, 0.0, -0.5, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_fast_transient_led_shunting", "Ultra-Fast Shunt Diode Peak Protection", true, (34, 197, 94)))
        ),
        "MultibandUpwardDownwardDynamicExpander" => Box::new(
            GenericDspNodeUi::new("MultibandUpwardDownwardDynamicExpander", "Dual-Direction Multiband Dynamic Expander", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("upward_expansion_ratio", "Upward Dynamic Expansion Ratio", 1.0, 4.0, 1.6, ":1", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("upward_expansion_threshold_db", "Upward Peak Threshold Level", -24.0, 0.0, -10.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("downward_gate_threshold_db", "Downward Noise Floor Threshold", -70.0, -20.0, -42.0, "dB", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("crossover_split_frequency_hz", "Mid-Band Boundary Crossover Frequency", 200.0, 5000.0, 1200.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hysteresis_chatter_protection_db", "Dynamic Gate Hysteresis Window", 0.5, 12.0, 3.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_sidechain_rms_detection", "True RMS Energy Detector Smoothing", true, (34, 197, 94)))
        ),
        "MasterStereoVariMuLimiter" => Box::new(
            GenericDspNodeUi::new("MasterStereoVariMuLimiter", "Stereo Variable-Mu Remote-Cutoff Tube Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("threshold_input_drive_db", "Vari-Mu Tube Grid Threshold Drive", -30.0, 20.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("compression_ratio_slope", "Progressive Compression Ratio", 1.5, 20.0, 4.0, ":1", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("attack_time_constant_ms", "Limiter Attack Response Speed", 0.1, 50.0, 12.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("release_time_constant_ms", "Program-Dependent Release Recovery", 50.0, 2500.0, 350.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("sidechain_highpass_filter_hz", "Sidechain Bass Isolation Highpass", 20.0, 300.0, 90.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_dual_mono_unlinked_mode", "Unlinked Stereo Channel Detection", false, (34, 197, 94)))
        ),
        "ParallelMultibandTransientMasterLimiter" => Box::new(
            GenericDspNodeUi::new("ParallelMultibandTransientMasterLimiter", "Parallel 5-Band Transient Clamping Master Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("master_ceiling_margin_db", "True Peak Brickwall Ceiling", -6.0, 0.0, -0.3, "dBFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transient_clip_threshold_db", "Inter-Band Transient Clip Threshold", -12.0, 0.0, -1.5, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("multiband_release_ballistics_ms", "Program-Adaptive Release Time", 5.0, 500.0, 45.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("low_band_crest_factor_clamp", "Sub-Bass Crest Factor Density", 0.5, 3.0, 1.2, "crest", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stereo_link_coupling_percent", "Stereo Gain Reduction Linking", 0.0, 100.0, 85.0, "%", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_intersample_oversampling", "8x True-Peak Polyphase Oversampling", true, (34, 197, 94)))
        ),
        "DualDiodeBridgeCompressorLimiter" => Box::new(
            GenericDspNodeUi::new("DualDiodeBridgeCompressorLimiter", "Discrete Diode Bridge Vintage Dynamic Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("compressor_threshold_level_db", "Diode Bridge Gain Reduction Threshold", -40.0, 10.0, -14.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("compression_ratio_setting", "Compression Slope Ratio Factor", 1.5, 20.0, 4.0, ":1", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("compressor_attack_speed_us", "Ultra-Fast Transient Attack Time", 100.0, 10000.0, 1200.0, "us", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("compressor_auto_recovery_release_ms", "Dynamic Release Recovery Time", 50.0, 1500.0, 200.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("makeup_gain_level_db", "Post-Attenuation Output Makeup Gain", 0.0, 30.0, 8.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_sidechain_highpass_filter", "120 Hz Sidechain Highpass Filter", true, (34, 197, 94)))
        ),
        "MultibandMasteringLinearPhaseLimiter" => Box::new(
            GenericDspNodeUi::new("MultibandMasteringLinearPhaseLimiter", "Mastering 5-Band Linear-Phase Peak Limiter", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("master_brickwall_ceiling_dbfs", "True-Peak Output Brickwall Ceiling", -6.0, 0.0, -0.3, "dBFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("limiter_threshold_input_drive_db", "Input Drive Maximizer Threshold", -18.0, 12.0, 0.0, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("multiband_spectral_balance_weight", "Low-High Dynamic Band Linking", 0.0, 1.0, 0.65, "link", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("adaptive_release_inertia_ms", "Adaptive Psychoacoustic Release Inertia", 10.0, 500.0, 85.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("inter_sample_oversampling_factor", "ISP True-Peak Oversampling Rate", 1.0, 8.0, 4.0, "x", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_auto_makeup_gain", "Auto Equal-Loudness Makeup Gain", true, (34, 197, 94)))
        ),
        "OpticalVactrolPeakMasterCompressor" => Box::new(
            GenericDspNodeUi::new("OpticalVactrolPeakMasterCompressor", "Vintage Optical Cadmium Sulfide Vactrol Compressor", DspNodeCategory::DynamicsMaster)
                .with_param(DspParamDescriptor::new_linear("vactrol_peak_reduction_gain_db", "Vactrol Peak Reduction Drive", 0.0, 40.0, 16.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("compression_ratio_slope", "Vactrol Dynamic Attenuation Ratio", 1.5, 20.0, 4.0, ":1", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cds_photoresistor_memory_decay_ms", "CdS Photoresistor Primary Decay Memory", 20.0, 1500.0, 320.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("secondary_slow_tail_lag_ms", "Secondary Deep Memory Tail Decay Lag", 100.0, 5000.0, 1800.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_emphasis_sidechain", "High-Frequency Sidechain Pre-Emphasis", 0.0, 1.0, 0.45, "emph", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_compressor_limiter_mode_switch", "Limiter vs Compressor Ratio Profile", false, (34, 197, 94)))
        ),
        _ => return None,
    };
    Some(node)
}
