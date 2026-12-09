// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "MultichannelLoudspeakerRoomCorrectionUtility" => Box::new(
            GenericDspNodeUi::new("MultichannelLoudspeakerRoomCorrectionUtility", "Multi-Channel Loudspeaker Acoustic Room Correction", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_house_curve_tilt_db", "Acoustic Target House Curve HF Tilt", -6.0, 3.0, -2.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("room_mode_sub_notch_hz", "Standing Wave Room Mode Anti-Notch Frequency", 25.0, 180.0, 63.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("notch_attenuation_depth_db", "Room Mode Notch Cut Depth", 0.0, 24.0, 9.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("speaker_inter_delay_ms", "Inter-Loudspeaker Arrival Time Delay", 0.0, 50.0, 2.1, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("channel_trim_gain_db", "Loudspeaker Channel Trim Calibration", -18.0, 6.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_calibration_pink_noise", "Internal Pink Noise Calibration Generator", false, (34, 197, 94)))
        ),
        "MasteringPhaseCorrelationGoniometerUtility" => Box::new(
            GenericDspNodeUi::new("MasteringPhaseCorrelationGoniometerUtility", "Mastering Phase Correlation Goniometer & Mono Maker", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("goniometer_persistence_ms", "Vector Beam Phosphor Glow Persistence", 20.0, 800.0, 180.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("correlation_integration_window_ms", "Phase Correlation Averaging Window", 50.0, 1000.0, 250.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mono_maker_cutoff_hz", "Elliptic Low-Frequency Mono-Maker Cutoff", 20.0, 300.0, 120.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("anti_phase_alarm_threshold", "Negative Phase Correlation Warning Level", -0.5, 0.2, 0.0, "corr", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stereo_balance_trim_db", "Stereo Left/Right Balance Gain Trim", -6.0, 6.0, 0.0, "dB", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_midside_solo_audition", "Audition Side-Channel Isolation (L-R)", false, (34, 197, 94)))
        ),
        "MultichannelStereoCorrelationSpectrogramUtility" => Box::new(
            GenericDspNodeUi::new("MultichannelStereoCorrelationSpectrogramUtility", "Multi-Channel Stereo Correlation Spectrogram Utility", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("spectrogram_fft_resolution_bins", "FFT Spectral Analysis Block Size", 256.0, 4096.0, 1024.0, "bins", (148, 163, 184)))
                .with_param(DspParamDescriptor::new_linear("lissajous_display_decay_time_ms", "Polar Vectorscope Beam Decay Persistence", 50.0, 1200.0, 300.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("phase_correlation_warning_threshold", "Negative Phase Cancellation Alarm Level", -0.8, 0.0, -0.2, "warn", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("low_frequency_mono_cross_hz", "Sub-Bass Elliptic Mono-Maker Cutoff", 40.0, 350.0, 120.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mid_side_balance_offset_db", "Mid / Side Energy Balance Offset", -12.0, 12.0, 0.0, "dB", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_peak_hold_anti_phase_retention", "Peak-Hold Anti-Phase Display Retention", true, (34, 197, 94)))
        ),
        "MasteringZeroPhaseNyquistAntiAliasingFilter" => Box::new(
            GenericDspNodeUi::new("MasteringZeroPhaseNyquistAntiAliasingFilter", "Mastering Zero-Phase Nyquist Anti-Aliasing Filter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("nyquist_cutoff_corner_frequency_hz", "Nyquist Corner Brickwall Cutoff", 18000.0, 24000.0, 21000.0, "Hz", (148, 163, 184)))
                .with_param(DspParamDescriptor::new_linear("stopband_rejection_steepness_db", "Ultrasonic Stopband Rejection Depth", 60.0, 140.0, 108.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("passband_ripple_tolerance_db", "Passband Flatness Ripple Tolerance", 0.0005, 0.05, 0.005, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("linear_phase_fir_tap_count", "Linear-Phase FIR Convolution Tap Count", 128.0, 2048.0, 512.0, "taps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transient_pre_ringing_suppressor", "Psychoacoustic Pre-Ringing Suppressor", 0.0, 1.0, 0.85, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_true_peak_overload_protection", "True-Peak Overshoot Safety Soft-Clipper", true, (34, 197, 94)))
        ),
        "MultichannelMidSidePhaseCorrelationScope" => Box::new(
            GenericDspNodeUi::new("MultichannelMidSidePhaseCorrelationScope", "Multichannel Mid-Side Phase Correlation Scope", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("integration_time", "Ballistic Integration Window", 10.0, 2000.0, 300.0, "ms", (148, 163, 184)))
                .with_param(DspParamDescriptor::new_linear("correlation_threshold", "Out-of-Phase Warning Threshold", -1.0, 1.0, 0.0, "thresh", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mid_side_balance", "Mid / Side Gain Trim Calibration", -12.0, 12.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vector_phosphor_decay", "Goniometer Phosphor Decay Time", 10.0, 1000.0, 120.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("goniometer_scale", "Lissajous Vector Magnification", 0.5, 4.0, 1.0, "zoom", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sub_mono_safe_split", "Sub-Bass Mono Audit Frequency", 20.0, 250.0, 90.0, "Hz", (34, 197, 94)))
        ),
        "MasteringTruePeakInterSampleOversamplingMeter" => Box::new(
            GenericDspNodeUi::new("MasteringTruePeakInterSampleOversamplingMeter", "Mastering True-Peak Inter-Sample Oversampling Meter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("oversampling_rate", "Polyphase Oversampling Factor", 2.0, 16.0, 8.0, "x", (148, 163, 184)))
                .with_param(DspParamDescriptor::new_linear("true_peak_ceiling", "True-Peak Intersample Ceiling", -3.0, 1.0, -0.1, "dBTP", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("peak_hold_time", "Maximum Peak Hold Duration", 0.5, 10.0, 3.0, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("filter_pre_emphasis", "BS.1770 K-Weighting Filter", 0.0, 1.0, 1.0, "on", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("clip_counter_reset", "Clip Warning Counter Reset", 0.0, 1.0, 0.0, "reset", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("meter_ballistics_rise", "Meter Ballistic Rise Response", 0.1, 100.0, 1.0, "ms", (34, 197, 94)))
        ),
        "MultichannelPhaseAlignmentDelayUtility" => Box::new(
            GenericDspNodeUi::new("MultichannelPhaseAlignmentDelayUtility", "Multichannel Phase Alignment Delay Utility", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("fine_delay_samples", "Discrete Integer Sample Delay", -2048.0, 2048.0, 0.0, "spl", (148, 163, 184)))
                .with_param(DspParamDescriptor::new_linear("sub_sample_delay_fraction", "Fractional Sub-Sample Delay Offset", -0.99, 0.99, 0.0, "frac", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hilbert_phase_offset", "Hilbert 90-Degree Phase Rotation", -180.0, 180.0, 0.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("phase_inversion_switch", "Absolute Polarity Inversion", 0.0, 1.0, 0.0, "inv", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cross_channel_balance", "Channel Gain Trim Matching", -12.0, 12.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("correlation_window_ms", "Correlation Meter Integration Window", 10.0, 1000.0, 150.0, "ms", (34, 197, 94)))
        ),
        "MasteringLufsLoudnessTargetNormalizer" => Box::new(
            GenericDspNodeUi::new("MasteringLufsLoudnessTargetNormalizer", "Mastering LUFS Loudness Target Normalizer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_integrated_lufs", "Target Integrated Loudness Level", -24.0, -8.0, -14.0, "LUFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("maximum_short_term_lufs", "Maximum Short-Term Ceiling Limit", -18.0, -4.0, -9.0, "LUFS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gating_threshold_db", "Silence Gating Floor Threshold", -80.0, -40.0, -70.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("auto_gain_trim_range", "Permitted Auto-Trim Gain Range", 0.0, 12.0, 4.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rms_ballistics_speed", "Gain Riding Ballistics Response", 50.0, 2000.0, 400.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("dither_bit_depth", "Master Output TPDF Dither Depth", 16.0, 24.0, 24.0, "bit", (34, 197, 94)))
        ),
        "MultichannelGoniometerPhaseVectorscope" => Box::new(
            GenericDspNodeUi::new("MultichannelGoniometerPhaseVectorscope", "Multichannel Goniometer Phase Vectorscope", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("display_phosphor_persistence", "CRT Phosphor Visual Decay Persistence", 0.05, 2.0, 0.35, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("vector_trace_gain", "Lissajous Vector Beam Brightness", -12.0, 12.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("midside_polar_orientation", "Vectorscope Polar Alignment Mode", 0.0, 1.0, 1.0, "mode", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase_cancellation_warning", "Negative Correlation Alert Threshold", -1.0, 0.0, -0.3, "corr", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("low_frequency_mono_guard", "Bass Mono Summing Filter Cutoff", 20.0, 300.0, 90.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("correlation_integration_window", "Statistical Integration Time Constant", 10.0, 1000.0, 120.0, "ms", (99, 102, 241)))
        ),
        "MasteringDynamicStereoWidthImager" => Box::new(
            GenericDspNodeUi::new("MasteringDynamicStereoWidthImager", "Mastering Dynamic Stereo Width Imager", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("low_band_stereo_width", "Sub/Bass Band Stereo Spread", 0.0, 1.0, 0.0, "width", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mid_band_stereo_width", "Midrange Instrumental Stereo Spread", 0.0, 2.0, 1.0, "width", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_band_stereo_width", "High-Frequency Air Stereo Spread", 0.0, 2.5, 1.35, "width", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("crossover_bass_split_freq", "Sub-to-Mid Crossover Split", 60.0, 400.0, 140.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("crossover_high_split_freq", "Mid-to-High Crossover Split", 2000.0, 10000.0, 4500.0, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("mono_compatibility_guard", "Phase Correlation Limiter Protection", 0.0, 1.0, 0.90, "guard", (34, 197, 94)))
        ),
        // Fallback dynamic generator for any unexpected or plugin node
        _ => return None,
    };
    Some(node)
}
