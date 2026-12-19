// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use crate::dsp_node_ui::types::*;
use crate::dsp_node_ui::{DspNodeUi, GenericDspNodeUi};

pub(in crate::dsp_node_ui) fn create_node_ui(
    target_name: &str,
) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "SpringLatticeNode" => Box::new(
            GenericDspNodeUi::new("SpringLatticeNode", "Non-linear Spring Reverb Lattice & Dispersion", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tension", "Spring Lattice Tension", 0.1, 1.0, 0.65, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_int("spring_count", "Coupled Springs", 2, 12, 6, "springs", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("dispersion", "Chirp Dispersion Rate", 0.0, 1.0, 0.55, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("decay_t60", "Decay Time (T60)", 0.5, 15.0, 3.5, "s", (153, 102, 255)))
        ),
        "PlateTankNode" => Box::new(
            GenericDspNodeUi::new("PlateTankNode", "EMT 140 Plate Reverb Tank & Transducer Dispersion", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tension", "Steel Plate Tension", 0.1, 1.0, 0.8, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("damping_pad", "Felt Damper Distance", 0.0, 1.0, 0.35, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("pickup_spread", "Stereo Pickup Spread", 0.0, 1.0, 0.85, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("decay_t60", "Reverberation Time", 0.5, 20.0, 4.2, "s", (153, 102, 255)))
        ),
        "RaytracedRoomReverb" => Box::new(
            GenericDspNodeUi::new("RaytracedRoomReverb", "Geometric Raytraced Acoustic Room Simulator", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("room_width", "Room Width", 2.0, 100.0, 12.0, "m", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("room_length", "Room Length", 2.0, 100.0, 18.0, "m", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("room_height", "Room Ceiling Height", 2.0, 30.0, 6.0, "m", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("wall_absorption", "Wall Acoustic Absorption", 0.05, 0.95, 0.25, "", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("scattering", "Diffusive Surface Scattering", 0.0, 1.0, 0.4, "%", (0, 230, 118)))
        ),
        "EffectDelay" => Box::new(
            GenericDspNodeUi::new("EffectDelay", "Stereo Ping-Pong Feedback Echo Delay", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("time_s", "Delay Time", 0.01, 2.0, 0.35, "s", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("feedback", "Delay Feedback", 0.0, 0.95, 0.45, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("mix", "Dry / Wet Mix", 0.0, 1.0, 0.3, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("ping_pong", "Stereo Ping-Pong Mode", true, (0, 230, 118)))
                .with_param(DspParamDescriptor::new_log("high_cut", "Feedback High Cut Filter", 1000.0, 20000.0, 8000.0, "Hz", (153, 102, 255)))
        ),
        "EffectReverb" => Box::new(
            GenericDspNodeUi::new("EffectReverb", "Algorithmic Feedback Delay Network (FDN) Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("room_size", "Virtual Room Size", 0.0, 1.0, 0.75, "%", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("damping", "High Frequency Damping", 0.0, 1.0, 0.3, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("mix", "Reverb Wet Mix", 0.0, 1.0, 0.35, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("predelay_ms", "Pre-delay Time", 0.0, 250.0, 25.0, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("decay_s", "Decay Time (T60)", 0.2, 10.0, 2.8, "s", (153, 102, 255)))
        ),
        "FdnReverbNode" => Box::new(
            GenericDspNodeUi::new("FdnReverbNode", "High-Density Feedback Delay Network Reverb Core", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_int("matrix_size", "FDN Matrix Delay Lines", 4, 16, 8, "lines", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("t60_decay", "T60 Reverberation Time", 0.5, 20.0, 3.2, "s", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("diffusion", "Orthogonal Matrix Diffusion", 0.0, 1.0, 0.8, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("modal_density", "Modal Echo Density", 0.1, 2.0, 1.0, "x", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("dry_wet", "Dry / Wet Mix", 0.0, 1.0, 0.35, "%", (0, 230, 118)))
        ),
        "ConvolutionReverbNode" => Box::new(
            GenericDspNodeUi::new("ConvolutionReverbNode", "Zero-Latency Partitioned Convolution Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("ir_decay", "Impulse Response Decay", 0.1, 10.0, 2.0, "s", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("predelay", "Pre-delay", 0.0, 200.0, 10.0, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("high_damp", "High Frequency Damping", 0.0, 1.0, 0.2, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("dry_wet", "Dry / Wet Mix", 0.0, 1.0, 0.4, "%", (0, 230, 118)))
        ),
        "NonEuclideanHyperbolicReverb" => Box::new(
            GenericDspNodeUi::new("NonEuclideanHyperbolicReverb", "Hyperbolic Geometry Non-Euclidean Reverb Tank", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("poincare_curvature", "Poincaré Disk Curvature", -5.0, -0.1, -1.5, "K", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("geodesic_diffusion", "Hyperbolic Geodesic Diffusion", 0.0, 1.0, 0.85, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("hyperbolic_t60_s", "Hyperbolic Decay Time", 0.5, 30.0, 5.5, "s", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("reflections_mix", "Infinite Horizon Reflection Mix", 0.0, 1.0, 0.4, "%", (0, 230, 118)))
        ),
        "IsmShockwaveReverb" => Box::new(
            GenericDspNodeUi::new("IsmShockwaveReverb", "Interstellar Medium Shockwave Convolution Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("shockwave_radius_au", "Shock Front Radius", 0.1, 50.0, 5.0, "AU", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("density_per_cm3", "Plasma Proton Density", 1.0, 1000.0, 150.0, "cm3", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("plasma_cooling_t60", "Radiative Cooling Decay", 1.0, 60.0, 12.0, "s", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("reverb_gain", "Interstellar Reverb Output", 0.0, 1.0, 0.75, "%", (0, 230, 118)))
        ),
        "ReverbSpaceNode" => Box::new(
            GenericDspNodeUi::new("ReverbSpaceNode", "Parametric Multi-Room Acoustic Space Simulator", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_enum("space_geometry", "Room Architecture Profile", vec!["Concert Hall (Gold)".into(), "Cathedral Nave".into(), "Recording Studio Live Room".into(), "Tiled Chamber".into()], 0, (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("decay_time_t60", "Reverberant T60 Time", 0.3, 20.0, 2.6, "s", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("early_to_late_ratio", "Early to Late Diffuse Mix", 0.0, 1.0, 0.5, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_log("high_damping_hz", "High-Frequency Air Loss Cut", 1000.0, 20000.0, 6500.0, "Hz", (0, 230, 118)))
        ),
        "MultitapDelayNode" => Box::new(
            GenericDspNodeUi::new("MultitapDelayNode", "8-Tap Modulated Stereo Spatial Delay Line", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_int("tap_count", "Active Delay Taps", 2, 8, 8, "taps", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("spatial_spread", "Stereo Tap Ping-Pong Spread", 0.0, 1.0, 0.85, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("feedback_matrix_gain", "Cross-Tap Feedback", 0.0, 0.95, 0.45, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("modulation_depth", "Tap Delay Time LFO Wobble", 0.0, 1.0, 0.2, "%", (0, 230, 118)))
        ),
        "HyperbolicReverbNode" => Box::new(
            GenericDspNodeUi::new("HyperbolicReverbNode", "Non-Euclidean Spacetime Hyperbolic Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("room_radius", "Poincaré Disk Boundary", 0.1, 0.99, 0.85, "r", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("geodesic_curvature", "Spacetime Curvature Constant", 0.5, 5.0, 1.8, "k", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spacetime_decay", "Hyperbolic Geodesic T60", 0.5, 20.0, 4.5, "s", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("hyperbolic_mix", "Hyperbolic Reverb Wet Mix", 0.0, 1.0, 0.35, "%", (16, 185, 129)))
        ),
        "ProceduralSpatialIrGenerator" => Box::new(
            GenericDspNodeUi::new("ProceduralSpatialIrGenerator", "Procedural 3D Ray-Traced Acoustic Room Impulse Response Generator", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("room_length_m", "Room Dimension X", 1.0, 60.0, 12.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("room_width_m", "Room Dimension Y", 1.0, 60.0, 9.0, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("room_height_m", "Room Dimension Z", 1.0, 25.0, 4.5, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wall_absorption", "Surface Acoustic Absorption", 0.01, 0.95, 0.18, "alpha", (16, 185, 129)))
        ),
        "SpringGestureEngine" => Box::new(
            GenericDspNodeUi::new("SpringGestureEngine", "Mechanical Spring Reverb Tank Impulse Exciter & Kick Generator", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("transducer_drive", "Coil Transducer Drive", 0.0, 1.0, 0.65, "drv", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("spring_decay_sec", "Helical Spring Decay", 0.5, 12.0, 3.2, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tank_kick_impulse", "Mechanical Chassis Thump", 0.0, 1.0, 0.0, "thump", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("helical_chirp_dispersion", "Helical Chirp Dispersion", true, (16, 185, 129)))
        ),
        "IsmShockwaveReverbNode" => Box::new(
            GenericDspNodeUi::new("IsmShockwaveReverbNode", "Image-Source Supersonic Shockwave Wavefront Diffuse Reverberator", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("room_length_m", "Enclosure Length X", 3.0, 80.0, 18.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("room_width_m", "Enclosure Width Y", 3.0, 80.0, 14.0, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("room_height_m", "Enclosure Ceiling Height Z", 2.5, 40.0, 8.0, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("shockwave_mach_number", "Source Mach Number M", 1.0, 3.0, 1.35, "M", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wall_absorption", "Boundary Reflection Loss", 0.05, 0.9, 0.25, "loss", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("rt60_decay_s", "Diffuse Reverberation Time RT60", 0.5, 20.0, 3.2, "s", (236, 72, 153)))
        ),
        "PlateTank" => Box::new(
            GenericDspNodeUi::new("PlateTank", "Electro-Mechanical Steel Plate Reverb Tank Model", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_enum("profile", "Plate Material Profile", vec!["Vintage EMT 140 Steel".into(), "Compact Gold Foil 240".into(), "Modern Titanium High-Density".into(), "Dense Dark Plate".into(), "Resonant Damped Steel".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("decay_t60_sec", "Reverberation Decay T60", 0.2, 10.0, 2.8, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dispersion_factor", "Flexural Wave Dispersion", 0.0, 1.0, 0.65, "disp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_damping", "High-Frequency Damping", 0.0, 1.0, 0.40, "damp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("low_damping", "Low-Frequency Roll-off", 0.0, 1.0, 0.20, "damp", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("driver_saturation", "Driver Coil Saturation", 0.0, 1.0, 0.35, "drive", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("stereo_width", "Pickup Separation Width", 0.0, 1.0, 0.85, "width", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wet_mix", "Reverb Wet / Dry Blend", 0.0, 1.0, 0.40, "%", (245, 158, 11)))
        ),
        "SpringLattice" => Box::new(
            GenericDspNodeUi::new("SpringLattice", "Non-Linear Spring-Mass Lattice Helical Reverb Tank", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_enum("profile", "Spring Lattice Profile", vec!["Vintage Accutronics Spring".into(), "Metallic Sheet Resonator".into(), "Non-Linear Slinky Chirp".into(), "Heavy Industrial Tank".into(), "Tight Modal Membrane".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("fundamental_hz", "Lattice Fundamental Freq", 20.0, 4000.0, 110.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("duffing_nonlinearity", "Duffing Cubic Hardening (β)", 0.0, 1000.0, 150.0, "β", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("inter_node_damping", "Internal Inter-Node Loss", 0.0001, 0.05, 0.002, "loss", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("boundary_tension", "Perimeter Boundary Clamping", 0.0, 1.0, 0.85, "tension", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("drive_force", "Electromagnetic Coil Drive", 0.1, 5.0, 1.2, "drive", (236, 72, 153)))
        ),
        "ConvolutionImpulse" => Box::new(
            GenericDspNodeUi::new("ConvolutionImpulse", "Partitioned True-Stereo Convolution Reverb Impulse Response HUD", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_enum("ir_preset", "Impulse Response Acoustic Profile", vec!["Cathedral Stone".into(), "Vintage Plate 140".into(), "Studio Live Room".into(), "Spring Tank Triple".into(), "Gated Non-Linear".into(), "Custom WAV IR".into()], 0, (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("pre_delay_ms", "Reverb Pre-Delay Time", 0.0, 250.0, 18.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rt60_decay_s", "Late Decay Tail Time RT60", 0.1, 20.0, 3.8, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("er_late_mix_percent", "Early Reflections vs Late Tail Mix", 0.0, 100.0, 45.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_log("hf_damping_hz", "High-Frequency Air Absorption Damping", 500.0, 20000.0, 8500.0, "Hz", (168, 85, 247)))
        ),
        "ConvolutionMorph" => Box::new(
            GenericDspNodeUi::new("ConvolutionMorph", "Dual Impulse Response Convolution Reverb Spectral Morph HUD", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("morph_position", "IR A to IR B Spectral Morph Position", 0.0, 1.0, 0.5, "%", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_enum("morph_mode", "Convolution Morphing Algorithm", vec!["Linear Spectral".into(), "Minimum Phase Morph".into(), "Logarithmic FFT Crossfade".into(), "Spectral Warping".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("ir_a_preset", "Impulse Response Primary A", vec!["Cathedral Gothic".into(), "Plate Shimmer 140".into(), "Concrete Chamber".into(), "Scattered Cave".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("ir_b_preset", "Impulse Response Secondary B", vec!["Cathedral Gothic".into(), "Plate Shimmer 140".into(), "Concrete Chamber".into(), "Scattered Cave".into()], 1, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spectral_smoothing", "Spectral Magnitude Slew Smoothing", 0.0, 1.0, 0.60, "%", (168, 85, 247)))
        ),
        "AudioWarpMarker" => Box::new(
            GenericDspNodeUi::new("AudioWarpMarker", "Elastic Audio Warp Marker & Pitch-Time Grid HUD", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("warp_stretch_ratio", "Time-Stretch Duration Scaling Ratio", 0.25, 4.0, 1.0, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transient_sensitivity", "Transient Onset Detection Sensitivity", 0.0, 100.0, 65.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("stretch_algorithm", "Audio Time-Stretching DSP Engine Mode", vec!["Phase Vocoder Pro".into(), "Elastique Granular".into(), "Transient Preserve Beat".into(), "Tape Resample".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_shift_semitones", "Chromatic Pitch Shift Transposition", -24.0, 24.0, 0.0, "st", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("formant_preservation", "Spectral Formant Profile Preservation", true, (34, 197, 94)))
        ),
        "OpusAudioRelay" => Box::new(
            GenericDspNodeUi::new("OpusAudioRelay", "Low-Latency Opus Streaming Audio Relay HUD", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_enum("opus_streaming_bitrate_kbps", "Opus Audio Streaming Target Bitrate", vec!["48 kbps (Voice/Lo-Fi)".into(), "96 kbps (Standard)".into(), "160 kbps (High)".into(), "256 kbps (Studio Master)".into(), "320 kbps (Lossless Near)".into()], 2, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("opus_frame_size_ms", "Opus Compression Packet Frame Duration", vec!["2.5 ms (Ultra Low)".into(), "5.0 ms".into(), "10.0 ms (Low Latency)".into(), "20.0 ms (Default)".into(), "40.0 ms".into()], 3, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("packet_loss_recovery_dtx", "Discontinuous Transmission (DTX) Silence Suppression", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("inband_fec_redundancy", "In-Band Forward Error Correction (FEC)", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_relay_gain_db", "Collaborative Relay Master Bus Gain", -24.0, 12.0, 0.0, "dB", (34, 197, 94)))
        ),
        "SpringBusSnapshot" => Box::new(
            GenericDspNodeUi::new("SpringBusSnapshot", "Electro-Mechanical Spring Reverb Multi-Coil Dispersion HUD", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("spring_tank_decay", "Helical Spring Tank Reverberant Decay", 0.5, 12.0, 3.8, "sec", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chirp_dispersion_lag", "Dispersive Chirp Propagation Lag", 0.1, 10.0, 2.4, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spring_drive_saturation", "Input Transducer Magnetic Saturation", 0.0, 30.0, 8.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spring_boing_intensity", "Mechanical Chassis Transient Boing", 0.0, 1.0, 0.45, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("coil_count_mode", "Mechanical Coil Array Configuration", vec!["Single Helical Coil".into(), "Dual Counter-Wound".into(), "Triple Balanced Coil".into(), "Quad Long-Delay Array".into()], 2, (34, 197, 94)))
        ),
        "SpringWaypoint" => Box::new(
            GenericDspNodeUi::new("SpringWaypoint", "Spring Tank Reverb Dispersion & Duffing Non-Linearity Waypoint HUD", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("drive_force", "Transducer Electromagnetic Drive", 0.0, 1.0, 0.70, "drive", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dispersion_factor", "Flexural Chirp Wave Dispersion", 0.0, 1.0, 0.55, "disp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("boundary_tension", "Outer Suspension Frame Tension", 0.0, 1.0, 0.45, "tens", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spring_nonlinearity", "Duffing Cubic Spring Non-Linearity", 0.0, 1.0, 0.35, "nonl", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("plate_decay_t60", "Helical Coil Reverberation T60", 0.1, 15.0, 4.2, "sec", (34, 197, 94)))
        ),
        "AcousticMaterial" => Box::new(
            GenericDspNodeUi::new("AcousticMaterial", "3D Spatial Room Acoustics Surface Material Profile", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("absorption_low_freq", "Low Frequency Bass Absorption (125 Hz)", 0.01, 1.0, 0.15, "coeff", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("absorption_mid_freq", "Mid Frequency Speech Absorption (1 kHz)", 0.01, 1.0, 0.35, "coeff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("absorption_high_freq", "High Frequency Treble Absorption (8 kHz)", 0.01, 1.0, 0.70, "coeff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diffusion_scattering", "Random Spatial Surface Scattering Ratio", 0.0, 1.0, 0.45, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("transmission_loss_db", "Acoustic Partition Wall Transmission Loss", 5.0, 80.0, 34.0, "dB", (239, 68, 68)))
        ),
        "PlateReverbProfile" => Box::new(
            GenericDspNodeUi::new("PlateReverbProfile", "EMT-140 & 240 Precision Suspension Plate Reverb Profile", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("plate_material_mode", "Plate Resonator Material Topology", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plate_tension_kn", "Perimeter Suspension Spring Tension", 5.0, 50.0, 24.0, "kN", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("damping_pad_distance_mm", "Felt Damping Pad Proximity Gap", 0.5, 30.0, 8.0, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transducer_drive_level", "Electrodynamic Input Drive Level", 0.0, 1.0, 0.70, "drive", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diffusion_rate", "Modal Reflection Diffusion Rate", 0.0, 1.0, 0.85, "diff", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("dual_piezo_pickup_sync", "Dual Piezo Sensor Stereo Sync", true, (16, 185, 129)))
        ),
        "SpringLatticeProfile" => Box::new(
            GenericDspNodeUi::new("SpringLatticeProfile", "Mechanical Helical Spring Reverb Tank Lattice Profile", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tank_topology_mode", "Spring Reverb Tank Construction", 0.0, 5.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("helical_coil_turns", "Total Helical Wire Turns Count", 50.0, 800.0, 320.0, "turns", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("duffing_nonlinearity_beta", "Duffing Cubic Hardening Coefficient", 0.0, 1.0, 0.28, "beta", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("chirp_dispersion_gradient", "High-to-Low Dispersion Gradient", 0.1, 5.0, 1.6, "disp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chassis_transducer_drive", "Drive Transducer Coil Overdrive", 0.0, 1.0, 0.65, "drive", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("antipodal_coil_coupling_sync", "Antipodal Phase Cancelation Sync", true, (16, 185, 129)))
        ),
        "PlateReverbTank" => Box::new(
            GenericDspNodeUi::new("PlateReverbTank", "Continuous Dispersion Mechanical Plate Reverb Tank Engine", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("plate_alloy_construction", "Mechanical Metal Sheet Alloy & Suspension Type", 0.0, 3.0, 0.0, "alloy", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("decay_time_t60_sec", "Motorized Damper Pad Reverberation Decay T60", 0.4, 8.0, 3.5, "sec", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("flexural_wave_dispersion_factor", "Biharmonic High-Frequency Wave Dispersion", 0.0, 1.0, 0.65, "disp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("damper_pad_high_frequency_loss", "Damper Pad High-Frequency Absorption Damping", 0.05, 0.95, 0.45, "loss", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("driver_coil_magnetic_saturation_db", "Transducer Electromagnetic Driver Coil Drive", 0.0, 18.0, 3.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dual_transducer_stereo_pickup", "Dual Piezoelectric Pickup Phase Offset", true, (14, 165, 233)))
        ),
        "AcousticImpulseResponseTruncator" => Box::new(
            GenericDspNodeUi::new("AcousticImpulseResponseTruncator", "Acoustic Impulse Response De-Noiser, Fade Shaper & Truncator", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("direct_sound_onset_trim_ms", "Direct Sound Onset Trim", 0.0, 50.0, 0.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tail_truncation_duration_sec", "Impulse Tail Truncation Length", 0.2, 10.0, 3.0, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("exponential_decay_fade_curve", "Tail Fade Envelope Shaper", 0.0, 3.0, 0.0, "fade", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spectral_noise_floor_gate_db", "Noise Floor Suppression Gate", -120.0, -40.0, -90.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("normalize_peak_to_zero_dbfs", "Normalize Impulse Peak to 0 dBFS", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("minimum_phase_transform", "Convert to Minimum-Phase IR", false, (14, 165, 233)))
        ),
        "ZeroLatencyConvolutionEngine" => Box::new(
            GenericDspNodeUi::new("ZeroLatencyConvolutionEngine", "Partitioned FFT Zero-Latency Direct Impulse Convolution Engine", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("direct_partition_block_size", "Direct Time-Domain Partition Size", 0.0, 3.0, 1.0, "part", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_impulse_duration_seconds", "Maximum Impulse Tail Length", 0.5, 15.0, 4.0, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wet_dry_mix_percentage", "Reverberation Wet / Dry Mix", 0.0, 100.0, 35.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("predelay_time_ms", "Reverb Pre-Delay Time", 0.0, 200.0, 0.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("stereo_cross_convolution", "True Stereo Cross-Convolution (4 Channels)", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("simd_avx2_acceleration_enabled", "Enable AVX2 SIMD Convolution Kernel", true, (14, 165, 233)))
        ),
        "DynamicConvolutionMorpher" => Box::new(
            GenericDspNodeUi::new("DynamicConvolutionMorpher", "Dual-IR Continuous Interpolation & Acoustic Space Morph Engine", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("ir_morph_blend_ratio", "Acoustic Space Morph Blend", 0.0, 1.0, 0.5, "morph", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("morph_interpolation_mode", "Interpolation Algorithm", 0.0, 2.0, 0.0, "mode", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("decay_time_scale_factor", "Global Decay Scaling Factor", 0.2, 3.0, 1.0, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_damping_factor", "High Frequency Air Damping", 0.1, 1.0, 0.7, "damp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("phase_alignment_cross_correlation", "Cross-Correlate Onset Phases", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("binaural_spread_width", "Binaural Spatial Spread Width", 0.0, 200.0, 100.0, "%", (14, 165, 233)))
        ),
        "GranularFreezeReverb" => Box::new(
            GenericDspNodeUi::new("GranularFreezeReverb", "Micro-Grain Granular Cloud Buffer & Infinite Ambient Freeze Tank", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("grain_cloud_density_rate", "Grain Cloud Generation Rate", 5.0, 120.0, 40.0, "grains/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("grain_duration_ms", "Micro-Grain Duration Window", 10.0, 800.0, 120.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("infinite_freeze_latch", "Infinite Audio Freeze Buffer Latch", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cloud_pitch_shift_semitones", "Grain Cloud Pitch Transposition", -24.0, 24.0, 0.0, "semi", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diffusion_network_decay_time_sec", "Feedback Network Decay Time RT60", 0.5, 30.0, 8.0, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("stereo_shimmer_feedback_ratio", "Shimmer Octave Feedback Ratio", 0.0, 0.99, 0.3, "shimmer", (14, 165, 233)))
        ),
        "AnalogSpringReverbTank" => Box::new(
            GenericDspNodeUi::new("AnalogSpringReverbTank", "Triple-Spring Helical Coil Mechanical Reverb Tank Physical Model", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("spring_helical_coils_count", "Mechanical Spring Arrangement", 0.0, 2.0, 1.0, "coils", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spring_tension_stiffness", "Helical Spring Restoring Tension", 0.1, 3.0, 1.0, "tension", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dispersion_chirp_coefficient", "Acoustic High-Frequency Chirp Dispersion", 0.0, 2.0, 0.65, "chirp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("magnetic_transducer_drive", "Input Magnetic Transducer Drive", 0.0, 1.0, 0.4, "drive", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tank_decay_damping_time_sec", "Spring Physical Damping Time RT60", 0.5, 10.0, 3.5, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("simulate_mechanical_tank_kick", "Simulate Mechanical Tank Crash Impact", false, (14, 165, 233)))
        ),
        "SpringLatticeReverberator" => Box::new(
            GenericDspNodeUi::new("SpringLatticeReverberator", "Multi-Axis Helical Mechanical Spring Reverberator Lattice", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("spring_tank_topology", "Mechanical Spring Tank Configuration", 0.0, 3.0, 1.0, "topo", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("torsional_dispersion_chirp", "Wave Dispersion Chirp Boing Amount", 0.0, 1.0, 0.68, "chirp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transducer_damping_decay_sec", "Magnetic Transducer Decay Time", 0.5, 8.0, 2.8, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spring_clatter_threshold_db", "Violent Tank Kick Clatter Threshold", -24.0, 0.0, -6.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("input_magnetic_drive_gain", "Input Coil Magnetic Drive Gain", -12.0, 18.0, 0.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("tank_chassis_isolation_springs", "Chassis Suspension Shock Isolation", 0.0, 1.0, 0.85, "iso", (14, 165, 233)))
        ),
        "RectilinearWaveguideMesh" => Box::new(
            GenericDspNodeUi::new("RectilinearWaveguideMesh", "2D Rectilinear Acoustic Waveguide Mesh Plate", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mesh_grid_dimensions", "Spatial Discretization Mesh Grid", 0.0, 3.0, 1.0, "grid", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plate_aspect_ratio", "Rectangular Plate Aspect Ratio", 0.5, 2.0, 1.25, "X:Y", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("boundary_reflection_coeff", "Boundary Outer Perimeter Reflection", 0.5, 0.999, 0.96, "refl", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("boundary_damping_filter_cutoff_hz", "Edge Damping Absorption Cutoff", 500.0, 18000.0, 6500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("internal_air_wave_propagation_speed", "Grid Wave Propagation Speed", 100.0, 1200.0, 343.0, "m/s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("excitation_injection_node_x", "Excitation Strike Injection Node X", 0.05, 0.95, 0.35, "norm", (14, 165, 233)))
        ),
        "CryogenicLatticeReverb" => Box::new(
            GenericDspNodeUi::new("CryogenicLatticeReverb", "Sub-Zero Crystalline Lattice Waveguide Network Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("crystal_lattice_geometry", "Crystalline Lattice Geometry", 0.0, 3.0, 0.0, "geom", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("crystal_temperature_kelvin", "Lattice Temperature", 4.0, 300.0, 77.0, "K", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phonon_scattering_loss", "Internal Phonon Scattering Loss", 0.001, 0.5, 0.04, "loss", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dispersion_curvature_ratio", "Acoustic Dispersion Curvature", 0.0, 2.0, 0.85, "disp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("freeze_infinite_sustain", "Cryogenic Infinite Phonon Freeze", false, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("spatial_crystallization_spread", "Multichannel Crystallization Spread", 0.0, 1.0, 0.75, "spread", (14, 165, 233)))
        ),
        "StochasticGranularCloud" => Box::new(
            GenericDspNodeUi::new("StochasticGranularCloud", "Asynchronous Brownian Motion Micro-Grain Granular Cloud", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("grain_density_per_second", "Grain Emission Density Rate", 1.0, 500.0, 85.0, "grains/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("grain_duration_ms", "Individual Grain Duration", 5.0, 500.0, 65.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pitch_spray_semitones", "Stochastic Pitch Randomization Spray", 0.0, 24.0, 3.5, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("position_jitter_ratio", "Playback Cursor Position Jitter", 0.0, 1.0, 0.35, "jitter", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("grain_envelope_window", "Grain Amplitude Envelope Window", 0.0, 3.0, 0.0, "win", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("reverse_grain_probability", "Reverse Playback Grain Probability", 0.0, 1.0, 0.15, "prob", (14, 165, 233)))
        ),
        "AnalogBucketBrigadeChorus" => Box::new(
            GenericDspNodeUi::new("AnalogBucketBrigadeChorus", "BBD Dual-Clock Analog Chorus & Charge Transfer Flanger", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("bbd_stage_count", "BBD Capacitive Stage Count", 0.0, 3.0, 2.0, "stg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lfo_chorus_rate_hz", "Analog Clock Modulation Rate", 0.05, 10.0, 0.85, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lfo_modulation_depth", "Clock Sweep Modulation Depth", 0.0, 1.0, 0.55, "depth", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("charge_transfer_inefficiency", "Charge Transfer Inefficiency Loss", 0.0, 0.1, 0.025, "loss", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("clock_bleed_frequency_khz", "Heterodyne Clock Bleed Frequency", 12.0, 45.0, 24.0, "kHz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("compander_noise_reduction", "NE570 Compander Pre/De-Emphasis", true, (14, 165, 233)))
        ),
        "ConvolutionImpulseReverbMorpher" => Box::new(
            GenericDspNodeUi::new("ConvolutionImpulseReverbMorpher", "Dual-IR Partitioned Zero-Latency Reverb & Impulse Morpher", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("impulse_crossfade_morph_ratio", "Acoustic Impulse Crossfade Morph", 0.0, 1.0, 0.5, "morph", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("decay_time_scaling_ratio", "Impulse Envelope Decay Time Scaling", 0.2, 3.0, 1.0, "mult", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("predelay_time_ms", "Initial Pre-Delay Offset", 0.0, 250.0, 15.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_shelf_damping_gain_db", "Air Absorption High-Shelf Damping", -18.0, 0.0, -4.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_image_width_percent", "Impulse Stereo Image Width", 0.0, 200.0, 120.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("wet_dry_mix_ratio", "Reverberation Wet / Dry Mix", 0.0, 1.0, 0.35, "mix", (14, 165, 233)))
        ),
        "GranularFreezeBuffer" => Box::new(
            GenericDspNodeUi::new("GranularFreezeBuffer", "Infinite Drone Grain Cloud Freeze & Spectral Scrambler", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("grain_size_ms", "Granular Grain Envelope Duration", 10.0, 500.0, 85.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("grain_density_hz", "Grain Generation Cloud Density", 2.0, 80.0, 28.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("freeze_buffer_position", "Circular Buffer Playhead Position", 0.0, 1.0, 0.42, "pos", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("position_jitter_spread", "Stochastic Playhead Position Jitter", 0.0, 1.0, 0.25, "jit", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pitch_transpose_semitones", "Grain Resampling Pitch Transposition", -24.0, 24.0, 0.0, "st", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("reverse_grain_probability", "Reverse Grain Playback Probability", 0.0, 1.0, 0.15, "%", (14, 165, 233)))
        ),
        "DiffusivePlateReverberator" => Box::new(
            GenericDspNodeUi::new("DiffusivePlateReverberator", "Acoustic Steel Sheet Plate Reverb with High-Frequency Dispersion", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("plate_decay_time_seconds", "Plate RT60 Reverberation Decay Time", 0.3, 15.0, 2.8, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("damping_pad_high_loss", "Mechanical Felt Damper Treble Absorption", 0.0, 1.0, 0.45, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("plate_metal_tension_factor", "Cold-Rolled Steel Sheet Tension", 0.5, 2.0, 1.05, "tens", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transducer_pickup_separation", "Stereo Transducer Pickup Separation", 0.1, 1.0, 0.65, "sep", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diffusion_network_density", "Feedback All-Pass Diffusion Density", 0.0, 1.0, 0.85, "diff", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("input_low_cut_filter_hz", "Exciter Coil High-Pass Cutoff Filter", 20.0, 500.0, 100.0, "Hz", (14, 165, 233)))
        ),
        "BBDAnalogFlangerChorus" => Box::new(
            GenericDspNodeUi::new("BBDAnalogFlangerChorus", "Bucket-Brigade Device Reticon SAD-1024 Delay Clock Matrix", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("delay_clock_rate_khz", "Master BBD Clock Driving Frequency", 10.0, 200.0, 45.0, "kHz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lfo_sweep_modulation_depth", "Exponential LFO Clock Sweep Depth", 0.0, 1.0, 0.72, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("flange_resonance_regeneration", "Comb Filter Feedback Regeneration Amount", -0.98, 0.98, 0.78, "regen", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bbd_stage_bucket_count", "BBD Physical Bucket Stage Count", 0.0, 3.0, 2.0, "bkt", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("charge_transfer_loss_factor", "Capacitor Charge-Transfer Inefficiency Loss", 0.0, 0.2, 0.04, "loss", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_analog_compander_circuit", "NE570 Compander Pre-Emphasis Noise Reduction", true, (14, 165, 233)))
        ),
        "MultiHelicalSpringLatticeReverb" => Box::new(
            GenericDspNodeUi::new("MultiHelicalSpringLatticeReverb", "Non-Linear Multi-Helical Spring-Mass Lattice Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("coil_count", "Parallel Coupled Helical Spring Count", 1.0, 6.0, 3.0, "coils", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spring_tension_sag", "Coil Physical Suspension Tension Sag", 0.1, 2.0, 1.0, "sag", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chirp_dispersion_amount", "High-Frequency Helical Dispersion Boing", 0.0, 1.0, 0.75, "boing", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("damping_fluid_resistance", "Mechanical Viscous Damping Resistance", 0.0, 1.0, 0.35, "damp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transducer_drive_saturation", "Input Inductive Drive Coil Saturation", 0.0, 24.0, 3.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("tank_kick_excitation_pulse", "Audition Mechanical Spring Tank Kick", false, (14, 165, 233)))
        ),
        "GranularScatterFreezeCloud" => Box::new(
            GenericDspNodeUi::new("GranularScatterFreezeCloud", "Asynchronous Multi-Head Granular Scatter Cloud", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("grain_size_ms", "Grain Window Duration", 10.0, 500.0, 80.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("grain_density_hz", "Grain Emission Rate", 1.0, 200.0, 40.0, "grains/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("grain_spray_spread_ms", "Playhead Position Jitter Spray", 0.0, 1000.0, 120.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_scatter_semitones", "Grain Microtonal Pitch Scatter", -24.0, 24.0, 0.0, "st", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_pan_dispersion", "Spatial Stereo Grain Dispersion", 0.0, 1.0, 0.75, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("infinite_freeze_hold", "Infinite Buffer Audio Freeze", false, (14, 165, 233)))
        ),
        "AnalogSpringMassTankReverb" => Box::new(
            GenericDspNodeUi::new("AnalogSpringMassTankReverb", "Physical Spring-Mass Coupled Transmission Line Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("spring_tension_stiffness", "Mechanical Spring Elastic Stiffness", 10.0, 500.0, 120.0, "N", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("decay_damping_time_s", "Reverberation Damped Decay Time", 0.5, 12.0, 3.5, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("boing_transient_dispersion", "Non-Linear Coil Collision Dispersion", 0.0, 1.0, 0.75, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transducer_drive_saturation", "Transducer Inductive Core Saturation", 0.0, 1.0, 0.4, "sat", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spring_reverb_wet_mix", "Spring Tank Reverb Wet Blend", 0.0, 1.0, 0.35, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("mechanical_tank_kick_shock", "Simulate Physical Reverb Tank Kick", false, (14, 165, 233)))
        ),
        "DiffusionNetworkReverb" => Box::new(
            GenericDspNodeUi::new("DiffusionNetworkReverb", "Hadamard Matrix Feedback Diffusion Network Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("reverberation_decay_t60_seconds", "Reverberant Field T60 Decay Time", 0.2, 20.0, 2.8, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("network_diffusion_density", "FDN Matrix Diffusion Density", 0.0, 1.0, 0.85, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_shelf_damping_cutoff_hz", "Air Absorption High Damping Corner", 1000.0, 20000.0, 7500.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("low_shelf_decay_multiplier", "Bass Resonance Decay Time Scaling", 0.2, 2.0, 1.0, "x", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_cross_mix_scattering", "Stereo Cross-Channel Scattering", 0.0, 1.0, 0.5, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_delay_line_modulation", "Chorused Delay Line LFO Modulation", true, (14, 165, 233)))
        ),
        "NonlinearTapeEchoDeck" => Box::new(
            GenericDspNodeUi::new("NonlinearTapeEchoDeck", "Multi-Head Capstan Tape Delay & Saturation Deck", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("head_1_tap_gain_db", "Playback Head 1 Tap Gain (Short)", -36.0, 0.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("head_2_tap_gain_db", "Playback Head 2 Tap Gain (Medium)", -36.0, 0.0, -4.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("head_3_tap_gain_db", "Playback Head 3 Tap Gain (Long)", -36.0, 0.0, -8.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("magnetic_tape_drive_db", "Tape Oxide Overdrive Saturation", 0.0, 24.0, 6.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("capstan_wow_and_flutter_percent", "Mechanical Wow, Flutter & Drift", 0.0, 2.0, 0.25, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("sound_on_sound_loop_mode", "Sound-On-Sound Endless Looper Mode", false, (14, 165, 233)))
        ),
        "ConvolutionReverbTrueStereo" => Box::new(
            GenericDspNodeUi::new("ConvolutionReverbTrueStereo", "4-Channel True-Stereo Impulse Response Convolution Acoustic Engine", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("ir_decay_time_scale_ratio", "Impulse Response Decay Time Scaling", 0.1, 5.0, 1.0, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pre_delay_time_ms", "Early Reflection Pre-Delay Gap", 0.0, 250.0, 15.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("ir_high_frequency_damping_hz", "Late Reverberant High Damping", 1000.0, 20000.0, 8000.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("true_stereo_crossfeed_bleed", "True-Stereo Crossfeed Channel Bleed", 0.0, 1.0, 0.3, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wet_reverberation_mix", "Wet Acoustic Reverberation Level", 0.0, 1.0, 0.35, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("reverse_impulse_response", "Reverse Impulse Response Tail", false, (14, 165, 233)))
        ),
        "GranularFreezeReverbBuffer" => Box::new(
            GenericDspNodeUi::new("GranularFreezeReverbBuffer", "Infinite Granular Freeze Buffer & Ambient Drone Cloud Extender", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("grain_cloud_size_ms", "Circular Grain Slice Duration", 10.0, 500.0, 90.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pitch_dispersion_cents", "Microtonal Pitch Dispersion Jitter", 0.0, 1200.0, 35.0, "ct", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("time_smear_diffusion", "Acoustic Time Smear Diffusion", 0.0, 1.0, 0.8, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("feedback_regeneration_gain", "Granular Buffer Regeneration Feedback", 0.0, 1.2, 0.95, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_cut_damping_hz", "Feedback High-Frequency Damping", 500.0, 20000.0, 7000.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("freeze_buffer_infinite_hold", "Infinite Buffer Audio Freeze Hold", false, (14, 165, 233)))
        ),
        "MultiTapModulatedDiffuser" => Box::new(
            GenericDspNodeUi::new("MultiTapModulatedDiffuser", "16-Tap Cross-Coupled Delay Line with Feedback Delay Network", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tap_delay_spread_spacing_ms", "Multitap Time Base Delay Spread", 5.0, 500.0, 85.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("diffuser_matrix_feedback_ratio", "Feedback Delay Network (FDN) Regeneration", 0.0, 0.98, 0.72, "fb", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("multitap_damping_hf_cutoff_hz", "Late Tail High-Frequency Damping", 800.0, 20000.0, 6500.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_modulation_depth_cents", "Tap Modulation Pitch Detune Depth", 0.0, 50.0, 8.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_cross_feedback_bleed", "Left / Right Cross-Coupled Feedback", 0.0, 1.0, 0.4, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_orthogonal_householder_matrix", "Orthogonal Householder Energy Conservation", true, (14, 165, 233)))
        ),
        "BucketBrigadeAnalogDelayUnit" => Box::new(
            GenericDspNodeUi::new("BucketBrigadeAnalogDelayUnit", "Dual Panasonic MN3005 BBD Delay with Dark Analog Anti-Aliasing Filter", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("bbd_delay_time_clock_ms", "BBD Analog Sampling Delay Time", 20.0, 800.0, 320.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("clock_regeneration_feedback", "Delay Echo Regeneration Feedback", 0.0, 1.15, 0.65, "fb", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lowpass_anti_aliasing_cutoff_hz", "Analog Reconstruction Lowpass Cutoff", 800.0, 8000.0, 3200.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("analog_compander_breathing_ratio", "NE570 Compander Noise Gate Breathing", 0.0, 1.0, 0.35, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bbd_bucket_charge_loss_decay", "Capacitor Bucket Charge Transfer Loss", 0.0, 1.0, 0.18, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_self_oscillation_limiting", "Soft-Knee Oscillation Feedback Limiter", true, (14, 165, 233)))
        ),
        "InterstellarMediumShockwaveReverb" => Box::new(
            GenericDspNodeUi::new("InterstellarMediumShockwaveReverb", "Astrophysical Interstellar Dust Cloud Supersonic Shockwave Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("shockwave_expansion_radius_parsecs", "Supernova Blast Wave Radius", 0.1, 20.0, 3.5, "pc", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("interstellar_gas_density_atoms_cc", "Ambient Interstellar Gas Density", 0.01, 100.0, 1.2, "atoms/cc", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mach_number_supersonic_shock", "Front Compression Shock Mach Number", 1.1, 50.0, 8.5, "Mach", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dust_grain_scattering_albedo", "Silicate Dust Grain Scattering Albedo", 0.0, 1.0, 0.65, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cooling_timescale_decay_seconds", "Radiative Post-Shock Cooling Decay", 0.5, 30.0, 8.0, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_synchrotron_energy_dissipation", "Relativistic Electron Synchrotron Losses", false, (14, 165, 233)))
        ),
        "NeuralRoomImpulseMatcher" => Box::new(
            GenericDspNodeUi::new("NeuralRoomImpulseMatcher", "Neural Room Acoustic Transfer Function & Impulse Response Matcher", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("acoustic_profile_match_accuracy", "Acoustic Target Matching Convergence", 0.0, 1.0, 0.9, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("room_volume_target_cubic_meters", "Target Virtual Acoustic Room Volume", 10.0, 5000.0, 250.0, "m^3", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("rt60_reverberation_decay_seconds", "Broadband RT60 Reverberation Time", 0.1, 10.0, 1.4, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wall_material_absorption_hf", "Boundary Wall High-Frequency Absorption", 0.05, 0.95, 0.35, "alpha", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("direct_to_reverberant_ratio_db", "Direct-to-Reverberant Energy Ratio", -24.0, 24.0, 4.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_binaural_parallax_matching", "Binaural Interaural Time Delay Matching", true, (14, 165, 233)))
        ),
        "DiffusiveSchroederAllpassDiffuser" => Box::new(
            GenericDspNodeUi::new("DiffusiveSchroederAllpassDiffuser", "Nested Orthogonal Schroeder Allpass Echo Diffuser", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("diffusion_cascade_stages", "Allpass Cascade Diffusion Stages", 2.0, 12.0, 6.0, "stages", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("allpass_feedback_gain", "Allpass Stage Feedback Gain", 0.1, 0.85, 0.618, "gain", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("prime_delay_scale_factor_ms", "Prime Delay Line Scale Base", 1.0, 100.0, 22.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_absorption_damping", "Internal Loop Treble Absorption", 0.05, 0.95, 0.4, "decay", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_diffusion_decorrelation", "Left/Right Prime Ratio Decorrelation", 0.0, 1.0, 0.75, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_nested_inner_loop_modulation", "Modulate Internal Allpass Delays", true, (14, 165, 233)))
        ),
        "TapeHissModulatedReverb" => Box::new(
            GenericDspNodeUi::new("TapeHissModulatedReverb", "Analog Magnetic Tape Flutter Reverb & Hiss Modulation Tank", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("reverb_tank_decay_time_s", "Metallic Delay Tank Reverb Decay", 0.2, 20.0, 3.2, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("capstan_flutter_modulation_rate_hz", "Capstan Motor Flutter Modulation Rate", 0.1, 15.0, 1.8, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tape_wow_drift_depth_ms", "Non-Concentric Reel Pitch Drift", 0.0, 10.0, 2.2, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("magnetic_head_saturation_db", "Feedback Loop Magnetic Saturation", 0.0, 24.0, 8.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tape_hiss_diffuse_blend_db", "Diffuse Analog Tape Hiss Bleed", -60.0, -12.0, -38.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_high_frequency_bias_filtering", "AC Bias High-Frequency Trap Filter", true, (14, 165, 233)))
        ),
        "NonlinearSpringReverbTank" => Box::new(
            GenericDspNodeUi::new("NonlinearSpringReverbTank", "Triple-Spring Electro-Mechanical Reverb Tank with Dispersion", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("spring_coil_torsion_decay_s", "Helical Coiled Spring Torsion Decay", 0.5, 8.0, 2.8, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("frequency_dispersion_chirp_amount", "High-Frequency Chirp Dispersion", 0.0, 1.0, 0.75, "chirp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spring_count_interlace_geometry", "Coupled Steel Spring Interlace Count", 1.0, 6.0, 3.0, "springs", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transducer_saturation_drive_db", "Transducer Inductive Core Saturation", 0.0, 24.0, 6.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spring_clash_impact_threshold_db", "Mechanical Spring Clash Threshold", -24.0, 0.0, -6.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_pickup_hum_induction_rejection", "Humbucking Coil Mains Hum Rejection", true, (14, 165, 233)))
        ),
        "ParametricAirDampingAtmosphere" => Box::new(
            GenericDspNodeUi::new("ParametricAirDampingAtmosphere", "Acoustic Atmospheric Air Absorption & Doppler Flight Simulator", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("air_relative_humidity_pct", "Atmospheric Relative Air Humidity", 5.0, 100.0, 50.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ambient_temperature_celsius", "Ambient Air Temperature", -20.0, 50.0, 20.0, "°C", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("source_flight_velocity_kmh", "Sound Source Flight Velocity (Doppler)", -250.0, 250.0, 0.0, "km/h", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sound_travel_distance_meters", "Acoustic Flight Travel Distance", 1.0, 500.0, 45.0, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("inverse_square_law_attenuation_db", "Inverse Square Law Wavefront Drop", 0.0, 36.0, 12.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_ground_reflection_interference", "Ground Acoustic Boundary Cancellation", true, (14, 165, 233)))
        ),
        "AnalogMatrixTapeDelay" => Box::new(
            GenericDspNodeUi::new("AnalogMatrixTapeDelay", "Space Echo 3-Head Analog Tape Delay & Sound-on-Sound Matrix", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tape_transport_motor_speed_ms", "Capstan Motor Base Delay Speed", 40.0, 1200.0, 320.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("head_1_short_echo_send_pct", "Playback Head 1 Slapback Send Level", 0.0, 100.0, 60.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("head_2_medium_echo_send_pct", "Playback Head 2 Medium Bounce Level", 0.0, 100.0, 40.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("head_3_long_echo_send_pct", "Playback Head 3 Ambient Echo Level", 0.0, 100.0, 80.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("feedback_intensity_saturation", "Tape Saturation Feedback Regeneration", 0.0, 1.2, 0.72, "fb", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_sound_on_sound_loop_hold", "Sound-On-Sound Endless Tape Loop Hold", false, (14, 165, 233)))
        ),
        "DiffusivePlateReverbTank" => Box::new(
            GenericDspNodeUi::new("DiffusivePlateReverbTank", "2D Wave Mesh Diffusive Plate Reverb Tank", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("plate_decay_time_s", "Stainless Steel Mechanical Decay", 0.5, 30.0, 4.5, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plate_tension_elasticity", "Plate Sheet Mechanical Tension", 0.1, 2.0, 1.0, "ten", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_damping_absorption", "Air Friction & Damper Felt Loss", 0.05, 0.95, 0.35, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("piezo_transducer_drive_db", "Driver Coil Magnetic Input Overdrive", 0.0, 24.0, 8.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pickup_stereo_separation_cm", "Piezo Sensor Stereo Separation Distance", 20.0, 200.0, 110.0, "cm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dispersive_shear_wave_chirp", "Dispersive Flexural Shear Wave Chirp", true, (14, 165, 233)))
        ),
        "AsynchronousMultiTapDelayArray" => Box::new(
            GenericDspNodeUi::new("AsynchronousMultiTapDelayArray", "8-Tap Asynchronous Golden-Ratio Delay Array", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("master_delay_base_tempo_ms", "Base Multi-Tap Delay Period Anchor", 20.0, 2000.0, 375.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tap_ratio_dispersion_curvature", "Golden Ratio Tap Spacing Curvature (φ)", 0.5, 2.0, 1.618, "φ", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("multi_tap_feedback_decay_pct", "Cross-Tap Recirculation Feedback Decay", 0.0, 100.0, 65.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tap_spatial_pingpong_width", "Successive Tap Stereo Pan Dispersion", 0.0, 1.0, 0.85, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dynamic_ducking_attenuation_db", "Sidechain Lead Vocal Ducking Depth", 0.0, 24.0, 8.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_analog_tape_damping_saturation", "Analog Head Saturation & Air Loss", true, (14, 165, 233)))
        ),
        "VariableCapstanMagneticFlanger" => Box::new(
            GenericDspNodeUi::new("VariableCapstanMagneticFlanger", "Variable-Capstan Dual-Head Magnetic Tape Flanger", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("capstan_motor_speed_sweep_hz", "Capstan Servo Sweep Frequency", 0.02, 10.0, 0.25, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("through_zero_cross_offset_ms", "Through-Zero Delay Alignment Offset", -5.0, 5.0, 0.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("reel_mechanical_inertia_lag_ms", "Heavy Reel Mechanical Inertia Response", 10.0, 500.0, 80.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tape_flux_core_saturation_db", "Tape Head Flux Magnetic Core Saturation", 0.0, 24.0, 5.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tape_wow_flutter_depth_pct", "Micro-Capstan Wow & Flutter Jitter", 0.0, 100.0, 22.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_through_zero_phase_invert", "Negative Comb Cancellation Phase Invert", true, (14, 165, 233)))
        ),
        "BucketBrigadeAnalogDelayChorus" => Box::new(
            GenericDspNodeUi::new("BucketBrigadeAnalogDelayChorus", "BBD Bucket-Brigade Analog Delay & Ensemble", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("bbd_clock_rate_delay_ms", "BBD Clock Rate Base Delay Time", 10.0, 600.0, 180.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bbd_feedback_saturation_pct", "Analog BBD Regeneration Feedback", 0.0, 115.0, 45.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("charge_transfer_loss_dispersion", "Stage Charge Transfer Inefficiency", 0.0, 1.0, 0.25, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("compander_dynamic_breathing", "NE570 Compander Dynamic Modulation", 0.0, 1.0, 0.4, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lfo_chorus_modulation_depth_ms", "Ensemble LFO Delay Sweep Depth", 0.0, 20.0, 3.5, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_analog_clock_noise_injection", "Clock Feedthrough High-Pitch Whine", true, (14, 165, 233)))
        ),
        "AnalogBucketBrigadeChorusVibrato" => Box::new(
            GenericDspNodeUi::new("AnalogBucketBrigadeChorusVibrato", "Analog Bucket Brigade Chorus & True Vibrato", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("bbd_clock_rate_frequency_khz", "BBD High-Frequency Clock Rate", 10.0, 100.0, 45.0, "kHz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lfo_vibrato_modulation_rate_hz", "Chorus LFO Modulation Sweep Speed", 0.1, 15.0, 1.2, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("modulation_sweep_depth_pct", "Chorus Delay Modulation Depth", 0.0, 1.0, 0.65, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dry_wet_chorus_blend_ratio", "Dry/Modulated Mix (100% = True Vibrato)", 0.0, 1.0, 0.5, "mix", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("analog_compander_warmth", "NE570 Compander Dynamic Splay", 0.0, 1.0, 0.45, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_clock_leakage_anti_aliasing", "Reconstruction Low-Pass Clock Filter", true, (14, 165, 233)))
        ),
        "OrthogonalFrequencyWaveguideLattice" => Box::new(
            GenericDspNodeUi::new("OrthogonalFrequencyWaveguideLattice", "Orthogonal Matrix Waveguide Mesh Diffuse Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("lattice_dimension_grid_size", "Waveguide Mesh Dimensional Width", 2.0, 16.0, 8.0, "nodes", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("scattering_junction_reflection_alpha", "Unitary Junction Reflection Coefficient", 0.1, 0.99, 0.707, "alpha", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("boundary_porous_absorption_damping", "Boundary Porous Air Absorption", 0.001, 0.5, 0.08, "coef", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("modal_dispersion_frequency_warp", "Spatial Mesh Modal Dispersion Warp", 0.0, 1.0, 0.3, "warp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diffuse_decay_time_t60_seconds", "Reverberation Decay Time T60", 0.2, 30.0, 4.2, "sec", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("enable_unitary_energy_conservation", "Unitary Energy Conservation Matrix", true, (34, 197, 94)))
        ),
        "WaveguidePlateSpringDispersionReverb" => Box::new(
            GenericDspNodeUi::new("WaveguidePlateSpringDispersionReverb", "Hybrid Helical Spring & Steel Plate Dispersion Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("spring_chirp_dispersion_strength", "Helical Spring Dispersion Chirp", 0.0, 1.0, 0.68, "chirp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("plate_thickness_dispersion_mm", "Cold-Rolled Steel Plate Thickness", 0.5, 5.0, 1.5, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transducer_damping_loss_db_per_sec", "Electrodynamic Transducer Damping", 1.0, 40.0, 12.0, "dB/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("coupling_spring_to_plate_blend", "Spring-to-Plate Structural Coupling", 0.0, 1.0, 0.5, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reverberation_tail_t60_seconds", "Global Reverberant T60 Decay", 0.5, 20.0, 3.8, "sec", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("enable_impulsive_drop_spring_clang", "Physical Chassis Shock Collision Clang", false, (34, 197, 94)))
        ),
        "AnalogStereoTapeWowFlutterSimulator" => Box::new(
            GenericDspNodeUi::new("AnalogStereoTapeWowFlutterSimulator", "Capstan Motor Eccentricity & Mechanical Tape Wow/Flutter", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("capstan_wow_depth_cents", "Capstan Rotation Wow Pitch Swing (1-4 Hz)", 0.0, 50.0, 12.0, "cents", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("pinch_roller_flutter_depth_cents", "Pinch Roller Flutter (10-30 Hz)", 0.0, 35.0, 8.5, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("scrape_flutter_micro_jitter", "Tape Guide Scrape Flutter (2-5 kHz)", 0.0, 1.0, 0.25, "jitter", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tape_elastic_tension_stretch", "Cellulose Tape Ribbon Elastic Stretch", 0.01, 1.0, 0.18, "mod", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_flutter_decorrelation_deg", "Inter-Channel Tape Skew Decorrelation", 0.0, 180.0, 45.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_belt_slip_random_drag", "Flywheel Belt Slip & Motor Drag Jitter", true, (34, 197, 94)))
        ),
        "NonlinearFeedbackDelayNetworkReverb" => Box::new(
            GenericDspNodeUi::new("NonlinearFeedbackDelayNetworkReverb", "16-Channel Orthogonal Householder FDN Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("reverb_t60_decay_time_sec", "Reverberant Decay Time T60", 0.2, 30.0, 4.2, "sec", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("householder_matrix_rotation_deg", "Unitary Householder Matrix Rotation", 0.0, 180.0, 45.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("delay_junction_saturation_drive", "Feedback Junction Soft Saturation", 0.0, 1.0, 0.28, "drive", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_damping_cutoff_hz", "Air Absorption HF Damping Cutoff", 1000.0, 20000.0, 5500.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("early_reflection_spatial_diffusion", "Temporal Reflection Diffusion Density", 0.1, 1.0, 0.85, "diff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_chaotic_modulation_wander", "Chaotic Delay Length Modulator", true, (34, 197, 94)))
        ),
        "MultiTapMagneticDrumEchoSimulator" => Box::new(
            GenericDspNodeUi::new("MultiTapMagneticDrumEchoSimulator", "Magnetic Spinning Drum Multi-Tap Echo Simulator", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("drum_rotation_speed_rpm", "Magnetic Drum Rotation Velocity", 100.0, 600.0, 320.0, "RPM", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("head_playback_combination_mask", "4-Head Playback Combination Pattern", 1.0, 15.0, 11.0, "mask", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("magnetic_wire_saturation_drive", "Steel Wire Core Saturation Drive", 0.0, 36.0, 14.0, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("feedback_recirculation_repeats", "Multi-Tap Swell Feedback Amount", 0.0, 1.1, 0.65, "swell", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("motor_drag_flutter_amount_cents", "Mechanical Capstan Flutter Jitter", 0.0, 35.0, 7.5, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_tube_makeup_preamp", "12AX7 Valve Input Preamplifier Stage", true, (34, 197, 94)))
        ),
        "AcousticCoupledPlateSpringChamber" => Box::new(
            GenericDspNodeUi::new("AcousticCoupledPlateSpringChamber", "Hybrid Coupled Metallic Plate & Multi-Spring Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("plate_tension_damping_decay", "Steel Plate Tension Decay Rate", 0.5, 20.0, 3.8, "sec", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("spring_helical_chirp_dispersion", "Helical Spring Dispersion Chirp", 0.0, 1.0, 0.55, "chirp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plate_spring_cross_coupling_mix", "Plate-Spring Acoustical Coupling Ratio", 0.0, 1.0, 0.42, "mix", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transducer_drive_saturation_level", "Electromagnetic Transducer Overdrive", 0.0, 1.0, 0.2, "drive", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_damper_pad_cutoff_hz", "Felt Mechanical Damper Cutoff", 500.0, 18000.0, 4200.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_stereo_pickup_decorrelation", "Stereo Magnetic Pickup Decorrelation", true, (34, 197, 94)))
        ),
        "MagneticTapeHeadAzimuthDemagnetizer" => Box::new(
            GenericDspNodeUi::new("MagneticTapeHeadAzimuthDemagnetizer", "Reel-to-Reel Tape Head Azimuth & Saturation Simulator", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tape_speed_ips_setting", "Tape Transport Speed (IPS)", 3.75, 30.0, 15.0, "ips", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("tape_head_azimuth_tilt_mrad", "Repro Head Azimuth Mechanical Alignment", -5.0, 5.0, 0.0, "mrad", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("magnetic_flux_saturation_level", "Tape Formulation Overflux Drive", 0.0, 2.0, 0.5, "flux", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("tape_bias_calibration_db", "HF AC Bias Current Overbias Tuning", -3.0, 6.0, 3.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tape_hiss_noise_floor_db", "Barkhausen Grain Noise Floor Level", -90.0, -40.0, -68.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_high_frequency_tape_bump", "Head Contour Resonance Bump (60-120 Hz)", true, (34, 197, 94)))
        ),
        "FeedbackTapeLoopEchoFlanger" => Box::new(
            GenericDspNodeUi::new("FeedbackTapeLoopEchoFlanger", "Vintage Magnetic Tape Loop Sound-on-Sound Echo", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tape_loop_delay_time_ms", "Tape Loop Read Head Delay Time", 10.0, 2500.0, 380.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("sound_on_sound_feedback_gain", "Sound-on-Sound Regenerative Feedback", 0.0, 1.2, 0.68, "fdbk", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("capstan_motor_wow_flutter_depth", "Capstan Motor Wow & Flutter Modulation", 0.0, 1.0, 0.28, "wow", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tape_erase_head_attenuation_db", "Overdub Erase Head Attenuation per Loop", 0.0, 18.0, 3.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("playback_tone_filtering_damping", "High-Frequency Tape Loop Damping", 1000.0, 18000.0, 6200.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_motor_varispeed_tape_brake", "Varispeed Motor Inertia Braking", false, (34, 197, 94)))
        ),
        "BesselWaveguideCylinderAcousticChamber" => Box::new(
            GenericDspNodeUi::new("BesselWaveguideCylinderAcousticChamber", "Cylindrical Bessel Waveguide Reverberation Chamber", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("cylinder_radius_meters", "Chamber Cylinder Cavity Radius", 0.5, 25.0, 4.8, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cylinder_height_meters", "Chamber Cylinder Cavity Height", 1.0, 30.0, 6.2, "m", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("wall_surface_acoustic_absorption", "Boundary Wall Surface Acoustic Absorption", 0.01, 0.9, 0.18, "abs", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("air_viscosity_thermal_damping", "Atmospheric Air Thermal Loss Damping", 0.0, 1.0, 0.35, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bessel_modal_density_resolution", "Radial Bessel Eigenfunction Modal Density", 4.0, 64.0, 24.0, "modes", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_diffuse_boundary_scattering", "Diffuse Wall Surface Micro-Roughness Scattering", true, (34, 197, 94)))
        ),
        "StereoTapeHeadGapLossEqualizer" => Box::new(
            GenericDspNodeUi::new("StereoTapeHeadGapLossEqualizer", "Magnetic Tape Repro Head Gap Loss & Bump Simulator", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tape_speed_transport_ips", "Tape Machine Transport Speed (IPS)", 3.75, 30.0, 15.0, "ips", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("head_gap_width_micrometers", "Playback Head Gap Mechanical Dimension", 1.0, 10.0, 3.2, "um", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("head_bump_resonance_frequency_hz", "Pole Piece Contour Head Bump Frequency", 30.0, 150.0, 68.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("head_bump_resonance_boost_db", "Contour Head Bump Resonance Peak", 0.0, 9.0, 3.5, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("tape_spacing_loss_coating_um", "Tape Coating Surface Spacing Separation", 0.1, 5.0, 0.6, "um", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_calibrated_nab_ccir_eq", "NAB / CCIR Standard Pre-Emphasis Decoupling", true, (34, 197, 94)))
        ),
        "EllipticalAcousticPlateReverbChamber" => Box::new(
            GenericDspNodeUi::new("EllipticalAcousticPlateReverbChamber", "Cold-Rolled Steel Elliptical Plate Acoustic Reverberator", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("plate_major_axis_dimension_meters", "Elliptical Steel Plate Major Axis Length", 1.0, 5.0, 2.4, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plate_minor_axis_dimension_meters", "Elliptical Steel Plate Minor Axis Width", 0.6, 3.0, 1.5, "m", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("motorized_felt_damper_coverage", "Motorized Porous Felt Pad Damper Coverage", 0.0, 1.0, 0.35, "cov", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("steel_flexural_dispersion_damping", "High-Frequency Steel Waveguide Dispersion", 0.0, 1.0, 0.68, "disp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("piezo_pickup_focal_placement_ratio", "Dual Piezo Pickups Focal Distance Offset", 0.1, 0.9, 0.55, "pos", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_torsional_wave_coupling", "Flexural & Torsional Acoustic Wave Coupling", true, (34, 197, 94)))
        ),
        "StereoAnalogBucketBrigadeChorusFlanger" => Box::new(
            GenericDspNodeUi::new("StereoAnalogBucketBrigadeChorusFlanger", "Dual MN3007 1024-Stage BBD Analog Chorus & Flanger", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("bbd_clock_rate_frequency_khz", "Clock Generator Sampling Rate Frequency", 10.0, 200.0, 65.0, "kHz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lfo_delay_time_modulation_depth", "LFO Bucket-Brigade Time Sweep Depth", 0.0, 1.0, 0.62, "depth", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("recirculation_resonance_feedback", "Resonant Feedback Recirculation Amount", -0.95, 0.95, 0.55, "fdbk", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("charge_transfer_loss_damping", "Stage-to-Stage Incomplete Charge Transfer Loss", 0.0001, 0.05, 0.008, "loss", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("analog_compander_recovery_ms", "NE570 Compander Dynamic Recovery Inertia", 2.0, 100.0, 18.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_through_zero_flanging_invert", "Through-Zero Delay Subtractive Flanging Invert", false, (34, 197, 94)))
        ),
        "BesselWaveguideHelicalSpringReverb" => Box::new(
            GenericDspNodeUi::new("BesselWaveguideHelicalSpringReverb", "Triple Interlaced Helical Spring Tank Acoustic Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("spring_wire_torsional_dispersion", "Helical Wire High-Frequency Chirp Dispersion", 0.0, 1.0, 0.72, "disp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("decay_t60_reverberation_sec", "Mechanical Spring Damping Reverberation Decay T60", 0.5, 8.0, 3.2, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("input_transducer_saturation_drive", "Magnetic Transducer Core Saturation Drive", 0.0, 2.0, 0.65, "drive", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spring_interlace_coupling_crossfeed", "Triple Spring Mechanical Bead Cross-Coupling", 0.0, 1.0, 0.45, "coup", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tank_chassis_rattle_intensity_db", "Physical Steel Chassis Rattle & Chatter Level", -48.0, -6.0, -24.0, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_tank_kick_boing_impulse", "Physical Spring Crash Kick Boing Excitation", false, (34, 197, 94)))
        ),
        "StereoTapeHeadMagneticAzimuthEcho" => Box::new(
            GenericDspNodeUi::new("StereoTapeHeadMagneticAzimuthEcho", "Vintage 3-Head Magnetic Tape Echo & Azimuth Skew Delay", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tape_transport_speed_ips", "Tape Capstan Transport Speed (IPS)", 3.75, 30.0, 15.0, "ips", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("head_azimuth_mechanical_tilt_mrad", "Repro Head Azimuth Alignment Tilt", -6.0, 6.0, 0.0, "mrad", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("multitap_echo_head_spacing_ratio", "3-Head Physical Distance Spacing Ratio", 0.2, 1.0, 0.66, "ratio", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("capstan_wow_flutter_depth", "Capstan Eccentricity Wow & Flutter Depth", 0.0, 0.05, 0.012, "depth", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("magnetic_tape_drive_saturation_db", "Ferric Oxide Tape Saturation Drive Level", -12.0, 18.0, 6.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_endless_loop_tape_splice", "Endless Tape Loop Splicing Joint Click & Drop", true, (34, 197, 94)))
        ),
        "HyperbolicNonEuclideanGeometricReverb" => Box::new(
            GenericDspNodeUi::new("HyperbolicNonEuclideanGeometricReverb", "Non-Euclidean Lobachevsky Hyperbolic Space Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("hyperbolic_space_curvature_kappa", "Lobachevsky Negative Space Curvature (-Kappa)", 0.01, 2.0, 0.45, "kappa", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reverberation_decay_t60_sec", "Hyperbolic Chamber Decay Time T60", 0.5, 30.0, 4.5, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("modal_dispersion_damping_khz", "High-Frequency Geometric Absorption Damping", 1.0, 20.0, 8.5, "kHz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("early_refraction_clustering", "Non-Euclidean Early Wavefront Echo Clustering", 0.0, 1.0, 0.72, "dens", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spatial_manifold_stereo_spread", "Hyperbolic Manifold Multichannel Panning Spread", 0.0, 1.0, 0.9, "spread", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_infinite_decay_freeze", "Infinite Non-Euclidean Soundfield Freeze Mode", false, (34, 197, 94)))
        ),
        "StereoAnalogBucketBrigadeMultiTapDelay" => Box::new(
            GenericDspNodeUi::new("StereoAnalogBucketBrigadeMultiTapDelay", "Stereo MN3005 BBD Multi-Tap Analog Delay Line", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("clock_frequency_delay_time_ms", "BBD Clock Master Delay Time", 20.0, 800.0, 280.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("feedback_regeneration_amount", "Delay Feedback Regeneration Gain", 0.0, 1.15, 0.55, "fdbk", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("clock_leakage_whine_level_db", "Heterodyne Clock Frequency Leakage Whine", -72.0, -18.0, -48.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("analog_compander_breathing", "NE570 Compander Dynamic Slew Breathing", 0.0, 1.0, 0.45, "breath", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("multitap_spacing_tap_ratio", "Secondary Tap Delay Time Offset Ratio", 0.25, 0.875, 0.667, "ratio", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_anti_aliasing_chebyshev_filter", "7th-Order Chebyshev Reconstruction Filter", true, (34, 197, 94)))
        ),
        "AnalogOpticalSpringTankReverbSimulator" => Box::new(
            GenericDspNodeUi::new("AnalogOpticalSpringTankReverbSimulator", "Electromechanical 3-Spring Tank & Opto Driver Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("spring_decay_time_t60", "Triple Spring Free Decay Time (T60)", 1.0, 8.0, 3.8, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("helical_spring_dispersion", "Chirp Chirp Spring Frequency Dispersion", 0.1, 2.0, 1.2, "disp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transducer_saturation_drive", "Electromagnetic Coil Drive Saturation", 0.0, 24.0, 6.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spring_chatter_rattle_level", "Physical Spring Rattle & Slap Buzz", 0.0, 1.0, 0.35, "buzz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tank_chassis_acoustic_damping", "Steel Tank Chassis Low-End Damping", 0.1, 2.0, 0.9, "damp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_chassis_kick_impact", "Simulated Tank Kick Spring Clang Impact", false, (34, 197, 94)))
        ),
        "DualTapeHeadPingPongEchoMatrix" => Box::new(
            GenericDspNodeUi::new("DualTapeHeadPingPongEchoMatrix", "Dual-Head Reel-to-Reel Ping-Pong Tape Echo Matrix", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tape_loop_speed_ips", "Capstan Tape Transport Speed", 3.75, 30.0, 15.0, "ips", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("head_a_playback_delay_ms", "Playback Head 1 Delay Time", 20.0, 1500.0, 240.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("head_b_pingpong_ratio", "Playback Head 2 Stereo Stagger Ratio", 0.25, 2.0, 0.75, "ratio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cross_feedback_regeneration", "Stereo Ping-Pong Cross-Feedback Gain", 0.0, 1.1, 0.58, "fb", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("magnetic_tape_hysteresis_drive", "Magnetic Oxide Core Saturation Drive", 0.0, 18.0, 7.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_motor_wow_flutter_drift", "Capstan Motor Wow & Flutter Fluctuation", true, (34, 197, 94)))
        ),
        "AnalogMultiHeadMagneticTapeDelayMatrix" => Box::new(
            GenericDspNodeUi::new("AnalogMultiHeadMagneticTapeDelayMatrix", "4-Head Vintage Magnetic Tape Echo Matrix", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tape_motor_speed_ips", "Capstan Tape Speed (Inches Per Second)", 3.75, 30.0, 15.0, "ips", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("playhead_matrix_feedback_gain", "Multi-Head Recirculating Feedback Matrix", 0.0, 1.2, 0.65, "gain", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("motor_wow_and_flutter_depth", "Capstan Motor Wow & Scrape Flutter", 0.0, 1.0, 0.35, "w/f", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("magnetic_oxide_tape_drive_db", "Ferric Oxide Tape Saturation Drive", 0.0, 24.0, 8.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tape_head_azimuth_alignment_loss", "Magnetic Playhead Azimuth Tilt Loss", 0.0, 1.0, 0.18, "loss", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_sound_on_sound_looping", "Sound-On-Sound Endless Looping Mode", false, (34, 197, 94)))
        ),
        "NonEuclideanSphericalChamberAcousticReverb" => Box::new(
            GenericDspNodeUi::new("NonEuclideanSphericalChamberAcousticReverb", "Non-Euclidean Spherical Chamber Acoustic Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("spherical_chamber_radius_meters", "Spherical Chamber Enclosure Radius", 1.0, 40.0, 12.0, "m", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("acoustic_wall_absorption_coefficient", "Curved Wall Mid-Frequency Absorption", 0.05, 0.8, 0.22, "alpha", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_air_damping_t60_sec", "High-Frequency Air Viscothermal Loss T60", 0.5, 20.0, 4.2, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("boundary_curvature_dispersion", "Curvature Specular-to-Diffuse Wash Factor", 0.0, 1.0, 0.75, "curve", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("listener_eccentricity_from_center", "Listener Distance from Focal Center", 0.0, 0.95, 0.45, "ecc", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("enable_spherical_harmonics_binaural_spread", "Spherical Harmonics 3D Binaural Spread", true, (34, 197, 94)))
        ),
        "AnalogDualBucketBrigadeChorusFlangerMatrix" => Box::new(
            GenericDspNodeUi::new("AnalogDualBucketBrigadeChorusFlangerMatrix", "Analog Dual Bucket-Brigade Chorus Flanger Matrix", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("delay_time", "BBD Center Stage Delay Time", 0.5, 30.0, 7.5, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("modulation_depth", "Quadrature LFO Sweep Depth", 0.0, 1.0, 0.60, "depth", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("modulation_rate", "Analog LFO Modulation Speed", 0.05, 10.0, 0.85, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("regeneration", "Resonant Feedback Regeneration", -0.95, 0.95, 0.45, "fb", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("compander_emphasis", "NE570 Compander Breathing", 0.0, 1.0, 0.70, "comp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stereo_phase_offset", "L/R Clock Quadrature Phase", 0.0, 180.0, 90.0, "deg", (34, 197, 94)))
        ),
        "ToroidalAcousticDiffuserGeometricReverb" => Box::new(
            GenericDspNodeUi::new("ToroidalAcousticDiffuserGeometricReverb", "Toroidal Acoustic Diffuser Geometric Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("torus_major_radius", "Torus Major Ring Radius", 1.0, 50.0, 12.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("torus_tube_radius", "Cross-Sectional Tube Radius", 0.5, 15.0, 4.5, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diffusion_roughness", "Boundary Wall Scattering Index", 0.0, 1.0, 0.78, "diff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("decay_time", "Reverberation T60 Decay Time", 0.2, 20.0, 3.2, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("air_absorption", "Atmospheric High Damping", 1000.0, 20000.0, 8500.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("winding_mode_mix", "Topological Winding Echo Presence", 0.0, 1.0, 0.50, "ratio", (34, 197, 94)))
        ),
        "VintageGermaniumTapeDelayEcho" => Box::new(
            GenericDspNodeUi::new("VintageGermaniumTapeDelayEcho", "Vintage Germanium Tape Delay Echo", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("tape_speed_ips", "Tape Transport Speed", 3.75, 30.0, 15.0, "ips", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("capstan_wow_flutter", "Capstan Motor Wow & Flutter", 0.0, 1.0, 0.38, "drift", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("germanium_preamp_drive", "Germanium Transistor Preamp Drive", 0.0, 30.0, 12.0, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("feedback_regeneration", "Tape Loop Echo Regeneration", 0.0, 1.15, 0.55, "fb", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("tape_head_configuration", "Active Playback Head Configuration", 0.0, 3.0, 1.0, "head", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_bias_loss", "HF Bias Decay per Recirculation", 2000.0, 20000.0, 7500.0, "Hz", (34, 197, 94)))
        ),
        "EllipsoidalWhisperingGalleryGeometricReverb" => Box::new(
            GenericDspNodeUi::new("EllipsoidalWhisperingGalleryGeometricReverb", "Ellipsoidal Whispering Gallery Geometric Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("ellipsoid_eccentricity", "Ellipsoid Geometry Eccentricity", 0.1, 0.95, 0.75, "ecc", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("semi_major_axis", "Semi-Major Room Axis Length", 5.0, 80.0, 25.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("dual_focus_balance", "Focal Caustic Energy Convergence", 0.0, 1.0, 0.65, "focus", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wall_absorption_hf", "Boundary Wall High Damping", 1000.0, 20000.0, 8000.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("ray_diffusion_scattering", "Surface Specular Scattering Index", 0.0, 1.0, 0.40, "diff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("t60_decay_duration", "Reverberation T60 Decay Time", 0.3, 18.0, 3.6, "s", (34, 197, 94)))
        ),
        "VintageCapstanFlywheelTapeEchoMachine" => Box::new(
            GenericDspNodeUi::new("VintageCapstanFlywheelTapeEchoMachine", "Vintage Capstan Flywheel Tape Echo Machine", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("capstan_motor_speed", "Capstan Motor Speed Delay Time", 40.0, 1200.0, 280.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("flywheel_wow_and_flutter", "Mechanical Flywheel Wow & Flutter", 0.0, 1.0, 0.28, "w&f", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tape_head_feedback", "Multi-Repeat Echo Regeneration", 0.0, 1.15, 0.55, "fb", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("magnetic_tape_drive_sat", "Tape Oxide Saturation Drive", 0.0, 1.0, 0.45, "sat", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("head_alignment_azimuth", "Dual Playback Head Azimuth Tilt", -10.0, 10.0, 0.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("tape_splice_dropout_rate", "Loop Splice Joint Gap Thump", 0.0, 1.0, 0.12, "drop", (34, 197, 94)))
        ),
        "HyperbolicTorusGeometricAcousticReverb" => Box::new(
            GenericDspNodeUi::new("HyperbolicTorusGeometricAcousticReverb", "Hyperbolic Torus Geometric Acoustic Reverb", DspNodeCategory::TimeSpace)
                .with_param(DspParamDescriptor::new_linear("torus_major_radius", "Torus Major Ring Diameter", 1.0, 50.0, 12.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("torus_minor_radius", "Torus Minor Cross-Section Radius", 0.5, 15.0, 3.5, "m", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("hyperbolic_curvature", "Negative Space Curvature Factor", 0.0, 1.0, 0.65, "curv", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reverberation_decay_time", "Acoustic RT60 Reverberation Time", 0.3, 20.0, 3.2, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("surface_absorption_hf", "Wall High-Frequency Air Damping", 1000.0, 16000.0, 6500.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("early_reflections_mix", "Early Toroidal Reflection Ratio", 0.0, 1.0, 0.40, "mix", (34, 197, 94)))
        ),
        _ => return None,
    };
    Some(node)
}
