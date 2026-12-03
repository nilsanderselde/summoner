// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "Atmos916Spatializer" => Box::new(
            GenericDspNodeUi::new("Atmos916Spatializer", "Dolby Atmos 9.1.6 Object Panner with HRTF", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth", "Horizontal Azimuth", -180.0, 180.0, 0.0, "deg", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("elevation", "Vertical Elevation", -90.0, 90.0, 0.0, "deg", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("distance", "Virtual Distance", 0.5, 20.0, 2.0, "m", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("spread", "Object Size Spread", 0.0, 100.0, 15.0, "%", (0, 230, 118)))
        ),
        "AmbisonicRadarSpatializer" => Box::new(
            GenericDspNodeUi::new("AmbisonicRadarSpatializer", "Higher-Order Ambisonics HOA-5 Spherical Radar", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("yaw", "Radar Yaw", -180.0, 180.0, 0.0, "deg", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("pitch", "Radar Pitch", -90.0, 90.0, 0.0, "deg", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("roll", "Radar Roll", -180.0, 180.0, 0.0, "deg", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_int("hoa_order", "Ambisonics Order", 1, 5, 3, "order", (153, 102, 255)))
        ),
        "Auro3dSpatializer" => Box::new(
            GenericDspNodeUi::new("Auro3dSpatializer", "Auro-3D 13.1 Tri-Layer Immersive Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("lower_layer", "Lower Ear-Level Gain", -12.0, 6.0, 0.0, "dB", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("height_layer", "Height Layer Gain", -12.0, 6.0, 0.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("top_voice", "Top Voice of God", -12.0, 6.0, -3.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("spread", "Surround Width Spread", 0.0, 1.0, 0.7, "%", (0, 230, 118)))
        ),
        "Nhk222Spatializer" => Box::new(
            GenericDspNodeUi::new("Nhk222Spatializer", "NHK 22.2 Super Hi-Vision Multi-Channel Matrix", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("top_gain", "Top Layer (9ch)", -12.0, 6.0, 0.0, "dB", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("mid_gain", "Middle Layer (10ch)", -12.0, 6.0, 0.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("bottom_gain", "Bottom Layer (3ch)", -12.0, 6.0, -2.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("lfe_sub", "Dual LFE Subwoofers", -12.0, 6.0, 0.0, "dB", (255, 61, 113)))
        ),
        "BinauralBrirSpatializer" => Box::new(
            GenericDspNodeUi::new("BinauralBrirSpatializer", "Binaural Room Impulse Response Convolver", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("room_size", "Room Dimensions", 5.0, 50.0, 15.0, "m", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_enum("hrtf", "HRTF Profile", vec!["KEMAR Dummy Head".into(), "CIPIC High-Res".into(), "Listen Individual".into(), "Sphaero HRIR".into()], 0, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("early_gain", "Early Reflections Gain", -24.0, 6.0, 0.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("late_diffuse", "Late Diffuse Field", -24.0, 6.0, -6.0, "dB", (153, 102, 255)))
        ),
        "BinauralSpatializerNode" => Box::new(
            GenericDspNodeUi::new("BinauralSpatializerNode", "3D Binaural HRTF Spatializer with ITD & ILD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azim_deg", "Azimuth Angle", -180.0, 180.0, 0.0, "deg", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("elev_deg", "Elevation Angle", -90.0, 90.0, 0.0, "deg", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("dist_m", "Source Distance", 0.2, 20.0, 1.5, "m", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("itd_ild_mode", "Interaural Delay & Level On", true, (0, 230, 118)))
        ),
        "HyperDimensionalTensorSpatializer" => Box::new(
            GenericDspNodeUi::new("HyperDimensionalTensorSpatializer", "11-Dimensional Calabi-Yau Spatial Tensor Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_int("calabi_yau_dim", "Calabi-Yau Manifold Dims", 4, 11, 11, "dims", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("manifold_curvature", "Ricci Curvature Scaling", 0.1, 5.0, 1.8, "k", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("subspace_rotation_deg", "Subspace Rotation Angle", 0.0, 360.0, 45.0, "deg", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("dimensional_spread", "High-Dim Sound Spread", 0.0, 1.0, 0.7, "%", (0, 230, 118)))
        ),
        "Holographic3dSpatialSoundfield" => Box::new(
            GenericDspNodeUi::new("Holographic3dSpatialSoundfield", "Holographic 3D Spherical Wavefield Synthesizer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("spherical_radius_m", "Wavefield Sphere Radius", 0.5, 25.0, 3.0, "m", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("azimuth_rad", "Source Azimuth Angle", -3.14, 3.14, 0.0, "rad", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("elevation_rad", "Source Elevation Angle", -1.57, 1.57, 0.0, "rad", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("wavefront_curvature", "Virtual Wave Curvature", 0.1, 5.0, 1.2, "", (0, 230, 118)))
        ),
        "AcousticCloakingSpatializer" => Box::new(
            GenericDspNodeUi::new("AcousticCloakingSpatializer", "Acoustic Cloaking Phase Cancellation Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("cloaking_radius_m", "Cloaking Shell Radius", 0.5, 10.0, 2.0, "m", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("scattering_cancellation", "Phase Scattering Cancel", 0.0, 1.0, 0.9, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("shadow_attenuation_db", "Acoustic Shadow Depth", -40.0, 0.0, -18.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("phase_invert_blend", "Metasurface Anti-Phase Blend", 0.0, 1.0, 1.0, "%", (0, 230, 118)))
        ),
        "AtmosProximityNode" => Box::new(
            GenericDspNodeUi::new("AtmosProximityNode", "Dolby Atmos Proximity Effect & Distance Attenuator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("distance_m", "Acoustic Source Distance", 0.1, 50.0, 2.5, "m", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("air_absorption_hf_loss_db", "Air Absorption HF Loss", 0.0, 24.0, 4.5, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("proximity_bass_boost_db", "Proximity Bass Boost", 0.0, 18.0, 3.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("itd_spread", "Interaural Distance Spread", 0.0, 1.0, 0.6, "%", (0, 230, 118)))
        ),
        "AtmosSurroundNode" => Box::new(
            GenericDspNodeUi::new("AtmosSurroundNode", "7.1.4 Immersive Atmos Surround Bed Renderer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("surround_azimuth", "Bed Horizontal Azimuth", -180.0, 180.0, 0.0, "deg", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("height_elevation", "Height Overhead Angle", 0.0, 90.0, 35.0, "deg", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("lfe_send_level", "LFE Subwoofer Send", -40.0, 6.0, 0.0, "dB", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("divergence_spread", "Center-Surround Divergence", 0.0, 1.0, 0.5, "%", (0, 230, 118)))
        ),
        "HoaSpatializer" => Box::new(
            GenericDspNodeUi::new("HoaSpatializer", "4th/5th-Order High Order Ambisonic Spherical Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("spherical_yaw", "Ambisonic Yaw Angle", -180.0, 180.0, 0.0, "deg", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("spherical_pitch", "Ambisonic Pitch Angle", -90.0, 90.0, 0.0, "deg", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_int("ambisonic_order", "HOA Spatial Order", 1, 5, 4, "order", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("in_phase_weighting", "In-Phase Max-rE Weighting", 0.0, 1.0, 0.75, "%", (0, 230, 118)))
        ),
        "Hoa5BinauralSpatializer" => Box::new(
            GenericDspNodeUi::new("Hoa5BinauralSpatializer", "5th-Order Ambisonic Binaural Decoder with SOFA HRTF", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_enum("sofa_profile", "SOFA HRIR Profile", vec!["KEMAR High-Precision".into(), "Genelec Aural ID".into(), "SADIE II Dummy".into(), "IRCAM Listen Subject 1002".into()], 0, (101, 84, 171)))
                .with_param(DspParamDescriptor::new_enum("binaural_rendering_mode", "Binaural Decoder Kernel", vec!["Dual-Parabolic SVD".into(), "Spherical Harmonics Least-Squares".into(), "Diffuse Field Equalized".into()], 1, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("nearfield_compensation", "Nearfield Bass Compensation", 0.0, 12.0, 2.5, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("itd_emphasis", "Psychoacoustic ITD Emphasis", 0.5, 2.0, 1.0, "x", (0, 230, 118)))
        ),
        "Mpegh3DSpatializer" => Box::new(
            GenericDspNodeUi::new("Mpegh3DSpatializer", "MPEG-H 3D Immersive Audio Channel Bed Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_enum("bed_layout", "MPEG-H Target Bed", vec!["5.1.4 Surround".into(), "7.1.4 Immersive".into(), "9.1.6 3D Master".into(), "22.2 Hi-Vision".into()], 1, (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("elevation_gain", "Overhead Layer Trim", -12.0, 6.0, 0.0, "dB", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("object_spread", "Object Spherical Divergence", 0.0, 100.0, 20.0, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("lfe_gain", "LFE Subwoofer Level", -24.0, 6.0, 0.0, "dB", (255, 61, 113)))
        ),
        "MpeghTrajectorySpatializer" => Box::new(
            GenericDspNodeUi::new("MpeghTrajectorySpatializer", "3D Trajectory Bezier Spline Audio Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("trajectory_speed_bpm", "Spline Trajectory Speed", 1.0, 240.0, 60.0, "BPM", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("spline_tension", "Bezier Spline Tension", 0.0, 1.0, 0.5, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("path_radius_m", "Orbital Path Radius", 0.5, 20.0, 3.5, "m", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("elevation_range_m", "Vertical Elevation Sweep", 0.0, 10.0, 2.0, "m", (0, 230, 118)))
        ),
        "WfsArraySpatializerNode" => Box::new(
            GenericDspNodeUi::new("WfsArraySpatializerNode", "Wave Field Synthesis Multi-Transducer Array Engine", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_int("array_elements_count", "WFS Transducer Count", 16, 128, 64, "speakers", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("speaker_spacing_cm", "Transducer Element Pitch", 2.0, 30.0, 8.0, "cm", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("focused_source_depth_m", "Focused Virtual Depth", -5.0, 15.0, 2.5, "m", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("spatial_aliasing_cut", "Spatial Aliasing Lowpass", 1000.0, 15000.0, 4500.0, "Hz", (0, 230, 118)))
        ),
        "DiffractivePropagationNode" => Box::new(
            GenericDspNodeUi::new("DiffractivePropagationNode", "Acoustic Obstacle Diffraction & Shadow Zone Simulator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("obstacle_width_m", "Obstacle Barrier Width", 0.2, 20.0, 3.0, "m", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("diffraction_angle_deg", "Bending Diffraction Angle", 0.0, 180.0, 45.0, "deg", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_log("shadow_zone_lowpass_hz", "Shadow Zone High Cut", 200.0, 10000.0, 1200.0, "Hz", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("edge_scattering_gain", "Edge Scattering Amplitude", 0.0, 1.0, 0.35, "%", (0, 230, 118)))
        ),
        "BinauralPannerNode" => Box::new(
            GenericDspNodeUi::new("BinauralPannerNode", "Precision Interaural Time & Level Difference 3D Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_deg", "Source Azimuth Angle", -180.0, 180.0, 0.0, "deg", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("elevation_deg", "Source Elevation Angle", -90.0, 90.0, 0.0, "deg", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("itd_us", "Interaural Time Difference", -700.0, 700.0, 0.0, "us", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("ild_db", "Interaural Level Difference", -24.0, 24.0, 0.0, "dB", (0, 230, 118)))
        ),
        "WavefrontReflectionNode" => Box::new(
            GenericDspNodeUi::new("WavefrontReflectionNode", "Early Specular & Diffuse Wavefront Room Reflection Engine", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("room_dimensions_xyz", "Room Scale Multiplier", 0.5, 5.0, 1.0, "x", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_linear("wall_absorption_coeff", "Boundary Absorption", 0.05, 0.95, 0.2, "", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_int("specular_order", "Ray Image Source Order", 1, 8, 4, "orders", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("diffuse_scatter_mix", "Diffuse Lambertian Scatter", 0.0, 1.0, 0.4, "%", (0, 230, 118)))
        ),
        "MultibandSpatialNode" => Box::new(
            GenericDspNodeUi::new("MultibandSpatialNode", "Tri-Band Frequency-Dependent Stereo & Spatial Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("low_band_pan", "Low Band Panning (<200Hz)", -1.0, 1.0, 0.0, "pan", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("mid_band_pan", "Mid Band Panning", -1.0, 1.0, 0.25, "pan", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("high_band_pan", "High Band Panning (>4kHz)", -1.0, 1.0, -0.3, "pan", (101, 84, 171)))
                .with_param(DspParamDescriptor::new_log("crossover_freq_hz", "Mid-High Crossover Point", 500.0, 8000.0, 2500.0, "Hz", (0, 230, 118)))
        ),
        "AtmosphericDensityNode" => Box::new(
            GenericDspNodeUi::new("AtmosphericDensityNode", "Atmospheric Gas Composition & Speed of Sound Simulator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("ambient_pressure_kpa", "Atmospheric Pressure", 1.0, 1000.0, 101.3, "kPa", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("temperature_celsius", "Ambient Temperature", -100.0, 200.0, 20.0, "degC", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("helium_fraction_ratio", "Helium Gas Ratio (Speed Boost)", 0.0, 1.0, 0.0, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("co2_fraction_ratio", "CO2 Gas Ratio (Speed Drop)", 0.0, 1.0, 0.0, "%", (0, 230, 118)))
        ),
        "SpeakerCalibrationMatrix" => Box::new(
            GenericDspNodeUi::new("SpeakerCalibrationMatrix", "Studio Monitor Layout Calibration Matrix", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("num_channels", "Speaker Channel Count", 2.0, 16.0, 8.0, "ch", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("master_trim_db", "Master Alignment Trim", -24.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("delay_compensation_ms", "Inter-Channel Delay Align", 0.0, 50.0, 0.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_enum("target_curve", "Target EQ Curve", vec!["Flat Studio".into(), "Harman Target".into(), "B&K 1974 House".into(), "Diffuse Field".into()], 0, (56, 189, 248)))
        ),
        "AmbisonicsDecoder3D" => Box::new(
            GenericDspNodeUi::new("AmbisonicsDecoder3D", "Higher-Order Ambisonics (HOA) Spherical Decoder", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("ambisonic_order", "Ambisonic Decoding Order", 1.0, 5.0, 3.0, "ord", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("target_layout", "Target Speaker Layout", vec!["Binaural HRTF".into(), "5.1 Surround".into(), "7.1.4 Dolby Atmos".into(), "22.2 NHK Immersive".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("decode_mode", "Energy Optimization Mode", vec!["In-Phase".into(), "Max-rE".into(), "Basic Energy Preserving".into()], 1, (99, 102, 241)))
                .with_param(DspParamDescriptor::new_log("lfe_sub_cutoff", "LFE Sub Crossover", 40.0, 160.0, 80.0, "Hz", (239, 68, 68)))
        ),
        "AmbisonicsEncoder3D" => Box::new(
            GenericDspNodeUi::new("AmbisonicsEncoder3D", "Higher-Order Ambisonics (HOA) Spherical Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth", "Spherical Azimuth Angle", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation", "Spherical Elevation Angle", -90.0, 90.0, 0.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("distance", "Source Radial Distance", 0.1, 50.0, 1.5, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("encoding_order", "HOA Spherical Harmonic Order", 1.0, 5.0, 3.0, "ord", (245, 158, 11)))
        ),
        "PartitionedBinauralHrtfConvolver" => Box::new(
            GenericDspNodeUi::new("PartitionedBinauralHrtfConvolver", "Zero-Latency Partitioned FFT Binaural Convolver", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth", "Source Azimuth Angle", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation", "Source Elevation Angle", -90.0, 90.0, 0.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("hrtf_distance", "Virtual Source Distance", 0.2, 20.0, 1.2, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("partition_size", "FFT Partition Block Size", vec!["32 Samples (Sub-1ms)".into(), "64 Samples (Ultra-low)".into(), "128 Samples (Balanced)".into(), "256 Samples (Economy)".into()], 1, (245, 158, 11)))
        ),
        "AcousticHologramFilter" => Box::new(
            GenericDspNodeUi::new("AcousticHologramFilter", "Spatial Acoustic Hologram Reconstruction Wavefield Filter", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("num_speakers", "Loudspeaker Count", 4.0, 128.0, 16.0, "spk", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("array_curvature", "Array Curvature Radius", 1.0, 20.0, 5.0, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("distance_attenuation", "Distance Falloff Exponent", 0.1, 2.0, 0.5, "p", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("focus_mode", "Wavefront Curvature Mode", vec!["Convergent Focal Point".into(), "Divergent Plane Wave".into(), "Focused Point Source".into(), "Curved Acoustic Lens".into()], 0, (99, 102, 241)))
        ),
        "HyperDimensionalHrtfLoader" => Box::new(
            GenericDspNodeUi::new("HyperDimensionalHrtfLoader", "Hyper-Dimensional Spatial HRTF Dataset Interpolator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_deg", "Spherical Azimuth Angle", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_deg", "Spherical Elevation Angle", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("distance_m", "Source Radial Distance", 0.2, 10.0, 1.5, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pinna_morph", "Anthropometric Pinna Scale", 0.5, 2.0, 1.0, "x", (99, 102, 241)))
        ),
        "AcousticCloakingSpatializerNode" => Box::new(
            GenericDspNodeUi::new("AcousticCloakingSpatializerNode", "Acoustic Cloaking Spatializer & Soundfield Invisibility Zone", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("inner_radius_m", "Inner Cloak Boundary", 0.1, 10.0, 1.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("outer_radius_m", "Outer Cloak Shell", 0.2, 20.0, 2.5, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cloaking_factor", "Cloaking Attenuation Factor", 0.0, 1.0, 0.95, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("cloak_profile", "Metamaterial Gradient Profile", vec!["Linear Anisotropic".into(), "Exponential Conformal".into(), "Layered Acoustic Pentamode".into(), "Lattice Phononic Crystal".into()], 0, (99, 102, 241)))
        ),
        "SurroundStemSplitterBedObject" => Box::new(
            GenericDspNodeUi::new("SurroundStemSplitterBedObject", "7.1.4 Dolby Atmos & MPEG-H Bed & Dynamic Object Stem Splitter", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("object_cluster_radius", "Object Cluster Radius", 0.1, 10.0, 1.5, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spatial_divergence", "Spatial Divergence", 0.0, 1.0, 0.35, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("height_gain_trim_db", "Height Bed Gain Trim", -12.0, 6.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("binaural_bed_render", "Binaural Headphone Monitor", true, (16, 185, 129)))
        ),
        "HeadTrackerReceiver" => Box::new(
            GenericDspNodeUi::new("HeadTrackerReceiver", "6-DOF OSC / BLE IMU Binaural Head-Tracking Receiver", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("yaw_deg", "Head Yaw Rotation", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pitch_deg", "Head Pitch Tilt", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("roll_deg", "Head Roll Angle", -180.0, 180.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("drift_correction_tau", "Gyro Drift Time Constant", 0.1, 10.0, 2.5, "s", (16, 185, 129)))
        ),
        "SpatialAutomationEngine" => Box::new(
            GenericDspNodeUi::new("SpatialAutomationEngine", "Spatial Trajectory Path Interpolator & Dynamic 3D Automation Engine", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_log("orbit_radius_m", "Trajectory Orbit Radius", 0.2, 25.0, 3.5, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("orbit_speed_cycles", "Orbit Speed Per Beat", 0.05, 10.0, 0.5, "cyc/b", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("orbit_tilt_deg", "Orbit Plane Inclination", -90.0, 90.0, 15.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("spline_smooth_easing", "Catmull-Rom Spline Easing", true, (16, 185, 129)))
        ),
        "SpatialBus" => Box::new(
            GenericDspNodeUi::new("SpatialBus", "Real-Time 64-Channel 3D Atomic Coordinate Coordination Bus", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("cartesian_x", "Source Cartesian X Position", -20.0, 20.0, 0.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cartesian_y", "Source Cartesian Y Position", -20.0, 20.0, 2.0, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cartesian_z", "Source Cartesian Z Position", -10.0, 10.0, 0.0, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("atomic_slot_lockless", "Lockless Double-Buffer Sync", true, (16, 185, 129)))
        ),
        "SpatialObjectAutomation" => Box::new(
            GenericDspNodeUi::new("SpatialObjectAutomation", "3D Spatial Audio Vector Trajectory Engine", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_deg", "Horizontal Azimuth", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_deg", "Vertical Elevation", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("distance_m", "Radial Distance", 0.1, 100.0, 2.5, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("orbit_speed_hz", "Orbit Angular Velocity", 0.01, 10.0, 0.25, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("doppler_tracking", "Acoustic Doppler Shift", true, (16, 185, 129)))
        ),
        "ImageReflection" => Box::new(
            GenericDspNodeUi::new("ImageReflection", "Shoebox Room Geometric Acoustic Image-Source Engine", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("room_length_m", "Room Length", 2.0, 50.0, 10.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("room_width_m", "Room Width", 2.0, 40.0, 7.5, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("room_height_m", "Room Ceiling Height", 2.0, 20.0, 3.8, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wall_absorption_coeff", "Wall Absorption Alpha", 0.05, 0.95, 0.25, "alpha", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("specular_diffusion_mix", "Diffusion Blend", 0.0, 1.0, 0.30, "diff", (16, 185, 129)))
        ),
        "StereoPanner" => Box::new(
            GenericDspNodeUi::new("StereoPanner", "Equal-Power Stereo Coordinate Panner & Balance Trimmer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("pan_position", "Pan Coordinate", -1.0, 1.0, 0.0, "pan", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stereo_width", "Stereo Image Width", 0.0, 2.0, 1.0, "width", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("center_attenuation_db", "Center Attenuation", -6.0, 0.0, -3.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("balance_trim_db", "Fine Balance Trim", -12.0, 12.0, 0.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("phase_invert_right", "Invert Right Polarity", false, (16, 185, 129)))
        ),
        "StereoWidth" => Box::new(
            GenericDspNodeUi::new("StereoWidth", "Psychoacoustic Mid/Side Stereo Width & Haas Expander", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("width", "Stereo Field Width", 0.0, 2.0, 1.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stereo_balance", "Left / Right Balance", -1.0, 1.0, 0.0, "bal", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("side_hpf_hz", "Bass Mono Filter Cutoff", 20.0, 1000.0, 120.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mono_correlation_threshold", "Phase Safety Guard", 0.0, 1.0, 0.20, "r", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dry_wet_mix", "Stereo Effect Blend", 0.0, 1.0, 1.0, "%", (16, 185, 129)))
        ),
        "SpatialTrajectoryTrack" => Box::new(
            GenericDspNodeUi::new("SpatialTrajectoryTrack", "Ambisonics 3D Automated Trajectory Orbit Engine", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("orbit_speed_hz", "Orbit Revolution Rate", 0.01, 10.0, 0.25, "Hz", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("orbit_radius_m", "Soundfield Orbit Radius", 0.5, 20.0, 4.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("trajectory_shape", "Spatial Trajectory Path", vec!["Circle XY".into(), "Vertical Spiral XYZ".into(), "Figure-8 Lissajous".into(), "Chaotic Lorenz".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("elevation_angle_deg", "Orbit Center Elevation", -90.0, 90.0, 15.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("doppler_intensity", "Doppler Pitch Warp Ratio", 0.0, 1.0, 0.35, "%", (168, 85, 247)))
        ),
        "Hoa4Spatializer" => Box::new(
            GenericDspNodeUi::new("Hoa4Spatializer", "Higher-Order Ambisonics 4th-Order (25-Ch) 3D Spatial Energy HUD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_enum("hoa_profile", "Ambisonics HOA4 Decoding Profile", vec!["25-Ch HOA4 Sphere".into(), "Binaural HOA4 HRIR".into(), "22.2 Broadcast".into(), "7.1.4 Dome Decode".into(), "Energy-Max rE".into()], 0, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("azimuth_deg", "Soundfield Azimuth Angle", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_deg", "Soundfield Elevation Angle", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("distance_m", "3D Radial Distance Radius", 0.5, 15.0, 2.5, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("diffuse_energy_ratio", "Diffuse-Field Ambient Energy Ratio", 0.0, 1.0, 0.20, "%", (168, 85, 247)))
        ),
        "MpeghSpatializer" => Box::new(
            GenericDspNodeUi::new("MpeghSpatializer", "Broadcast MPEG-H 3D Audio Multi-Object Spatial Bus HUD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_enum("mpegh_format", "MPEG-H Target Output Layout", vec!["MPEG-H 7.1.4".into(), "5.1 Surround".into(), "22.2 NHK Dome".into(), "SOFA Binaural".into(), "Dynamic 6-DoF Objects".into()], 0, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_enum("hrtf_profile", "Binaural Personalized HRTF Profile", vec!["KEMAR Standard".into(), "Genelec Aural".into(), "Analytical Spherical".into(), "Photogrammetry 3D Mesh".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("azimuth_deg", "Spatial Object Azimuth Angle", -180.0, 180.0, 30.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("elevation_deg", "Spatial Object Elevation Angle", -90.0, 90.0, 15.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("distance_m", "Spatial Object Distance", 0.1, 10.0, 2.0, "m", (168, 85, 247)))
        ),
        "SpatialIrConfig" => Box::new(
            GenericDspNodeUi::new("SpatialIrConfig", "3D Spatial Impulse Response Acoustic Environment HUD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_rotation_deg", "Acoustic Sphere Azimuth Rotation", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_tilt_deg", "Acoustic Sphere Elevation Tilt Angle", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("direct_to_reverberant_ratio_db", "Direct Path to Diffuse Field Ratio", -30.0, 30.0, 6.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spatial_width_percent", "Ambisonic B-Format Spatial Spread", 0.0, 200.0, 100.0, "%", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("room_absorption_hf", "Air Viscosity & Surface High-Freq Absorption", 0.1, 1.0, 0.65, "%", (34, 197, 94)))
        ),
        "PeerMeshNetwork" => Box::new(
            GenericDspNodeUi::new("PeerMeshNetwork", "Collaborative WebRTC Peer Mesh Network HUD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("max_mesh_peers_limit", "Maximum Connected Collaborative Peer Nodes", 2.0, 16.0, 6.0, "peers", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jitter_buffer_target_ms", "Adaptive Dynamic Audio Jitter Buffer Target", 10.0, 250.0, 40.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("packet_loss_concealment", "Audio Packet Loss Concealment (PLC) Mode", vec!["Silence on Loss".into(), "Zero-Order Hold".into(), "Waveform Linear Fade".into(), "Neural Spectral Inpainting".into()], 3, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("peer_audio_compression_mode", "Collaborative Stream Audio Codec Mode", vec!["Opus High-Fidelity 128kbps".into(), "Opus Studio 256kbps".into(), "FLAC Ultra-Low-Loss".into(), "PCM 16-bit Uncompressed".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("end_to_end_encryption_enable", "DTLS-SRTP End-to-End Stream Encryption", true, (34, 197, 94)))
        ),
        "AdmSpatialBwfExporter" => Box::new(
            GenericDspNodeUi::new("AdmSpatialBwfExporter", "ITU-R BS.2076 ADM Dolby Atmos Spatial BWF Exporter HUD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_enum("adm_channel_configuration", "Spatial Speaker Bed & Object Profile", vec!["Dolby Atmos 7.1.4".into(), "Binaural Spatial BWF".into(), "Ambisonics 3rd Order (16ch)".into(), "NHK 22.2 Spatial".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("speaker_layout_bed_channels", "Fixed Speaker Bed Channel Count", 2.0, 12.0, 8.0, "ch", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spatial_audio_objects_count", "Dynamic 3D Positional Audio Objects", 1.0, 128.0, 64.0, "objs", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("metadata_refresh_rate_hz", "Positional Coordinate Refresh Cadence", 24.0, 120.0, 60.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("embed_itu_r_bs2076_xml", "Embed Compliant ITU-R BS.2076 XML Chunks", true, (34, 197, 94)))
        ),
        "BinauralHrtfInterpolator" => Box::new(
            GenericDspNodeUi::new("BinauralHrtfInterpolator", "Continuous Spherical Harmonic 3D Binaural HRTF Interpolator HUD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_angle_deg", "Horizontal Virtual Sound Source Azimuth Coordinate", -180.0, 180.0, 45.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_angle_deg", "Vertical Virtual Sound Source Elevation Angle", -90.0, 90.0, 15.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("source_distance_meters", "Listener-to-Source Distance Inverse-Square Attenuation", 0.2, 25.0, 2.0, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("hrtf_dataset_model", "Acoustic Anatomical HRTF Impulse Response Dataset", vec!["KEMAR Dummy Head Studio".into(), "CIPIC High-Resolution Grid".into(), "LISTEN Individualized Subject".into(), "Spherical Approximation (Low CPU)".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pinna_spectral_notch_depth", "Anatomical Pinna Notch Reflection Intensity", 0.0, 1.0, 0.85, "%", (34, 197, 94)))
        ),
        "SurroundDownmixer" => Box::new(
            GenericDspNodeUi::new("SurroundDownmixer", "ITU-R BS.775 7.1.4 to Stereo Downmixing & Fold-Down Matrix HUD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("center_channel_attenuation_db", "Center Dialogue Channel Fold-Down Attenuation", -6.0, 0.0, -3.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("surround_channel_attenuation_db", "Left/Right Surround and Height Channel Fold-Down Attenuation", -6.0, 0.0, -3.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lfe_sub_channel_gain_db", "Low-Frequency Effects (LFE) Subwoofer Blend Level", -24.0, 0.0, -10.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("surround_phase_shift_90deg", "Apply 90° Hilbert Phase Shift to Surrounds for Mono Compatibility", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("downmix_output_mode", "Output Audio Channel Matrix & Downmix Profile", vec!["Stereo Standard (Lo/Ro)".into(), "Pro Logic Compatible (Lt/Rt)".into(), "Direct Mono Sum (M)".into(), "Binaural Virtual Surround".into()], 0, (34, 197, 94)))
        ),
        "AtmosphericDensity" => Box::new(
            GenericDspNodeUi::new("AtmosphericDensity", "Acoustic Humidity, Barometric Air Damping & Propagation HUD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("ambient_temperature_celsius", "Ambient Environment Air Temperature", -20.0, 50.0, 20.0, "C", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("relative_humidity_pct", "Atmospheric Relative Humidity Percentage", 5.0, 100.0, 50.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("barometric_pressure_kpa", "Atmospheric Static Barometric Air Pressure", 70.0, 115.0, 101.3, "kPa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("propagation_distance_meters", "Acoustic Path Propagation Distance in Air", 1.0, 500.0, 25.0, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("doppler_wind_speed_m_per_s", "Vector Wind Speed Along Acoustic Propagation Axis", -30.0, 30.0, 0.0, "m/s", (34, 197, 94)))
        ),
        "AcousticLevitationTrap" => Box::new(
            GenericDspNodeUi::new("AcousticLevitationTrap", "40kHz Ultrasonic Phased-Array Acoustic Levitation Trap HUD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("ultrasonic_carrier_freq_khz", "Ultrasonic Transducer Array Carrier Frequency", 20.0, 80.0, 40.0, "kHz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transducer_array_power_watts", "Total Electrical Acoustic Array Driving Power", 0.5, 100.0, 24.0, "W", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("trap_focal_point_x_mm", "3D Standing Wave Node Focal Point X Coordinate", -100.0, 100.0, 0.0, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("trap_focal_point_y_mm", "3D Standing Wave Node Focal Point Y Coordinate", -100.0, 100.0, 0.0, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("trap_focal_point_z_height_mm", "3D Standing Wave Node Levitation Height Z", 0.0, 200.0, 50.0, "mm", (34, 197, 94)))
        ),
        "MultichannelAudioBuffer" => Box::new(
            GenericDspNodeUi::new("MultichannelAudioBuffer", "N-Channel Immersive & Surround Bus Audio Buffer HUD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_enum("channels", "Discrete Audio Channel Layout Bus", vec!["Stereo (2)".into(), "Quadraphonic (4)".into(), "5.1 Surround (6)".into(), "7.1.4 Atmos (12)".into(), "22.2 Immersive (24)".into()], 2, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("frame_capacity", "Per-Channel Frame Allocation Length", 64.0, 2048.0, 512.0, "frames", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("interleaved", "Channel Sample Interleaving Memory Layout", 0.0, 1.0, 0.0, "bool", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("master_gain", "Surround Master Bus Gain Multiplier", 0.0, 2.0, 1.0, "gain", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lfe_sub_cutoff_hz", "Low-Frequency Effects Subwoofer Crossover", 40.0, 200.0, 120.0, "Hz", (34, 197, 94)))
        ),
        "SpatialWaypoint" => Box::new(
            GenericDspNodeUi::new("SpatialWaypoint", "3D Spatial Trajectory Coordinate Node HUD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("coord_x", "Cartesian Sound Source X Position (Left-Right)", -50.0, 50.0, 0.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("coord_y", "Cartesian Sound Source Y Position (Front-Back)", -50.0, 50.0, 5.0, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("coord_z", "Cartesian Sound Source Z Position (Height-Elevation)", -20.0, 20.0, 0.0, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("curve_tension", "Hermite Spline Trajectory Curve Tension", 0.0, 1.0, 0.5, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("arrival_time_ms", "Waypoint Trajectory Arrival Timestamp", 0.0, 60000.0, 2500.0, "ms", (34, 197, 94)))
        ),
        "AtomicSpatialSlot" => Box::new(
            GenericDspNodeUi::new("AtomicSpatialSlot", "Lock-Free Atomic 3D Spatial Audio Coordinate Slot", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_deg", "Azimuth Angle", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_deg", "Elevation Angle", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("distance_m", "Source Distance", 0.1, 100.0, 1.5, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spread_factor", "Sound Source Directivity Spread", 0.0, 1.0, 0.2, "spread", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("doppler_factor", "Relativistic Doppler Pitch Factor", 0.0, 2.0, 1.0, "x", (34, 197, 94)))
        ),
        "Position3D" => Box::new(
            GenericDspNodeUi::new("Position3D", "Cartesian 3D Spatial Position & Distance Coordinates", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("pos_x", "Lateral Right/Left X Position", -50.0, 50.0, 0.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pos_y", "Vertical Elevation Y Position", -50.0, 50.0, 0.0, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pos_z", "Depth Front/Back Z Position", -50.0, 50.0, 2.0, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("air_absorption_hf_db", "High-Frequency Atmospheric Damping", -18.0, 0.0, -2.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("inverse_square_attenuation", "Enable Physical 1/R Distance Attenuation", true, (34, 197, 94)))
        ),
        "SpatialImpulseResponse" => Box::new(
            GenericDspNodeUi::new("SpatialImpulseResponse", "Binaural Room Acoustic Spatial Transfer Impulse", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("sample_rate", "Acoustic Sampling Rate", 22050.0, 192000.0, 48000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rt60_sec", "RT60 Reverberation Decay Time", 0.05, 15.0, 1.8, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("direct_delay_ms", "Direct Path Arrival Pre-Delay", 0.0, 100.0, 4.5, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("elevation_damping_db", "Spherical Elevation HRIR Damping", -18.0, 0.0, -3.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("air_absorption_hf", "Air Molecular High Damping", true, (34, 197, 94)))
        ),
        "SpatialVector3D" => Box::new(
            GenericDspNodeUi::new("SpatialVector3D", "Spherical & Cartesian 3D Spatial Audio Vector", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_rad", "Horizontal Azimuth Angle", -3.14159, 3.14159, 0.0, "rad", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_rad", "Vertical Elevation Angle", -1.5708, 1.5708, 0.0, "rad", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("distance_m", "Listener Radial Distance Radius", 0.1, 100.0, 2.0, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("doppler_factor", "Acoustic Doppler Pitch Shift Ratio", 0.0, 2.0, 1.0, "x", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spread_deg", "Virtual Sound Source Spread Aperture", 0.0, 180.0, 30.0, "deg", (34, 197, 94)))
        ),
        "RoomAcousticModel" => Box::new(
            GenericDspNodeUi::new("RoomAcousticModel", "3D Spatial Acoustic Room Geometry & Early Reflections", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("simulation_acoustic_topology", "Room Acoustics Simulation Topology", 0.0, 3.0, 3.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("room_length_meters", "Acoustic Chamber Length Dimension", 2.0, 50.0, 12.0, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("room_width_meters", "Acoustic Chamber Width Dimension", 2.0, 40.0, 8.5, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("room_height_meters", "Acoustic Chamber Ceiling Height", 2.0, 20.0, 5.0, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("air_absorption_humidity_pct", "Relative Ambient Air Humidity for HF Loss", 10.0, 90.0, 45.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_doppler_moving_source", "Calculate Moving Source Doppler Acoustic Shift", true, (14, 165, 233)))
        ),
        "WallAcousticMaterial" => Box::new(
            GenericDspNodeUi::new("WallAcousticMaterial", "Acoustic Boundary Surface Material & Scattering Coefficient", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("boundary_wall_material", "Surface Construction Material & Absorption", 0.0, 4.0, 2.0, "mat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("scattering_diffusion_coefficient", "Surface Lambertian Roughness Diffusion", 0.0, 1.0, 0.4, "coeff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("low_freq_absorption_125hz", "125 Hz Sub-Bass Absorption Factor", 0.02, 0.8, 0.15, "alpha", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mid_freq_absorption_1khz", "1 kHz Mid-Frequency Absorption Factor", 0.05, 0.95, 0.35, "alpha", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_freq_absorption_8khz", "8 kHz High-Frequency Absorption Factor", 0.1, 0.99, 0.65, "alpha", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("model_diaphragmatic_bass_trapping", "Simulate Panel Flexure Bass Trapping", true, (14, 165, 233)))
        ),
        "TrajectoryPathType" => Box::new(
            GenericDspNodeUi::new("TrajectoryPathType", "3D Spatial Trajectory Path Generator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("path_mode", "Parametric Trajectory Geometry Profile", 0.0, 4.0, 0.0, "path", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("orbit_radius_m", "Orbital Radius from Listener Center", 0.5, 50.0, 3.0, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("speed_cycles_per_beat", "Trajectory Orbital Velocity per Beat", 0.01, 8.0, 0.25, "cyc/b", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("elevation_tilt_rad", "Spatial Orbital Plane Elevation Tilt", -3.14, 3.14, 0.0, "rad", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("orbit_eccentricity", "Elliptical Orbit Eccentricity Ratio", 0.0, 0.99, 0.0, "ecc", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_catmull_rom_smoothing", "Engage Cubic Catmull-Rom Spline Easing", true, (14, 165, 233)))
        ),
        "SpatialInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("SpatialInterpolationCurve", "Spatial 3D Trajectory Keyframe Interpolation Curve", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("curve_type", "Spatial Keyframe Curve Transition Algorithm", 0.0, 3.0, 1.0, "curve", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spline_tension", "Catmull-Rom Hermite Spline Tension Factor", 0.0, 1.0, 0.5, "tension", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("smoothing_window_ms", "Position Smoothing Slew Window Duration", 0.1, 100.0, 10.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("azimuth_deadzone_rad", "Azimuth Micro-Movement Noise Deadzone", 0.0, 0.2, 0.01, "rad", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("distance_damping_ratio", "Radial Distance Slew Velocity Damping", 0.1, 2.0, 1.0, "damp", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_elevation_clamping", "Clamp Elevation Vector to Hemispherical Limits", true, (14, 165, 233)))
        ),
        "WallMaterial" => Box::new(
            GenericDspNodeUi::new("WallMaterial", "Acoustic Space Boundary Wall Material & Absorption Spectrum", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("material_type", "Acoustic Boundary Surface Material", 0.0, 5.0, 2.0, "mat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("absorption_low", "Low-Frequency Absorption Coefficient (<250 Hz)", 0.01, 0.99, 0.15, "coeff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("absorption_mid", "Mid-Frequency Absorption Coefficient (250-2000 Hz)", 0.01, 0.99, 0.55, "coeff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("absorption_high", "High-Frequency Absorption Coefficient (>2000 Hz)", 0.01, 0.99, 0.85, "coeff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("scattering_roughness", "Diffuse Lambertian Surface Scattering Ratio", 0.0, 1.0, 0.42, "ratio", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("transmission_loss_db", "Through-Wall Acoustic Sound Transmission Loss", 5.0, 80.0, 45.0, "dB", (52, 211, 153)))
        ),
        "CliAdmSpatialExporter" => Box::new(
            GenericDspNodeUi::new("CliAdmSpatialExporter", "ITU-R BS.2076 ADM & Dolby Atmos Broadcast Audio Exporter", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("adm_channel_configuration", "ADM Speaker Bed & Object Configuration", 0.0, 4.0, 0.0, "conf", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spatial_trajectory_fps", "Object Vector Metadata Trajectory Frame Rate", 24.0, 120.0, 60.0, "fps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("binaural_distance_attenuation_db", "Binaural Head Shadow & Distance Rolloff", 0.0, 24.0, 6.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enforce_ebu_r128_loudness", "Strict EBU R128 (-23 LUFS) Loudness Compliance Check", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("lfe_crossover_hz", "Subwoofer LFE Channel Low-Pass Crossover", 40.0, 160.0, 80.0, "Hz", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("write_xml_metadata_chunk", "Embed Complete BS.2076 axml and chna WAV Metadata", true, (239, 68, 68)))
        ),
        "BinauralHeadphoneEqualizer" => Box::new(
            GenericDspNodeUi::new("BinauralHeadphoneEqualizer", "Diffuse-Field & Harman Curve Headphone Calibration Filter", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("target_equalization_curve", "Target Acoustic EQ Target", 0.0, 3.0, 0.0, "tgt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("crossfeed_frequency_cutoff_hz", "Crossfeed Acoustic Cutoff", 300.0, 1200.0, 650.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("crossfeed_feed_gain_db", "Crossfeed Bleed Gain", -18.0, -3.0, -9.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("inter_aural_time_delay_us", "Interaural Head Delay (ITD)", 100.0, 450.0, 280.0, "us", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bass_shelf_boost_db", "Target Bass Shelf Boost", 0.0, 12.0, 4.5, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("high_treble_air_damping", "Smooth High-Treble Air Damping", true, (14, 165, 233)))
        ),
        "TransientSplayStereoWidener" => Box::new(
            GenericDspNodeUi::new("TransientSplayStereoWidener", "Transient Decorrelation & Haas Effect Stereo Imager", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("stereo_spread_width_percentage", "Stereo Spatial Spread Width", 0.0, 200.0, 120.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("haas_delay_offset_ms", "Haas Micro-Delay Offset", 0.1, 25.0, 7.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transient_detector_sensitivity", "Transient Trigger Sensitivity", 0.1, 1.0, 0.6, "sens", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("low_frequency_mono_crossover_hz", "Bass Mono Crossover Frequency", 60.0, 350.0, 150.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("decorrelation_filter_stages", "Allpass Phase Decorrelation Stages", 0.0, 2.0, 1.0, "stages", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("strict_mono_compatibility_guard", "Strict Mono Cancellation Guard", true, (14, 165, 233)))
        ),
        "MidSideSpectralHarmonizer" => Box::new(
            GenericDspNodeUi::new("MidSideSpectralHarmonizer", "Mid/Side Spectral Harmonic Enhancer & Spatial Stereo Widener", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("mid_tube_saturation_drive", "Mid Channel Tube Saturation Drive", 0.0, 1.0, 0.25, "drive", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("side_air_exciter_gain_db", "Side Channel Air Harmonic Exciter", -12.0, 12.0, 2.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stereo_spread_width_ratio", "Global Stereo Field Width", 0.5, 2.5, 1.25, "width", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("crossover_bass_mono_hz", "Bass Mono Fold Crossover", 60.0, 400.0, 140.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("harmonic_odd_even_balance", "Harmonic Order Odd/Even Balance", -1.0, 1.0, 0.0, "bal", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("mono_phase_guard_enabled", "Strict Mono Cancellation Guard", true, (14, 165, 233)))
        ),
        "BinauralAmbisonicDecoder" => Box::new(
            GenericDspNodeUi::new("BinauralAmbisonicDecoder", "Higher-Order Ambisonics (HOA 7th-Order) to Binaural HRTF Renderer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("ambisonic_order_order", "Ambisonic Spherical Order", 0.0, 3.0, 1.0, "order", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hrtf_profile_database", "HRTF Head Profile Database", 0.0, 3.0, 0.0, "hrtf", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("head_tracking_yaw_deg", "Head-Tracking Horizontal Yaw", -180.0, 180.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("head_tracking_pitch_deg", "Head-Tracking Vertical Pitch", -90.0, 90.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("near_field_compensation_distance", "Near-Field Parallax Distance", 0.2, 10.0, 1.5, "m", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("diffuse_field_sound_correction", "Diffuse-Field Equalization Correction", true, (14, 165, 233)))
        ),
        "DolbyAtmosBedDownmixer" => Box::new(
            GenericDspNodeUi::new("DolbyAtmosBedDownmixer", "Dolby Atmos 7.1.4 / 9.1.6 Bed Downmixer & ITU Fold-Down Matrix", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("input_bed_format", "Source Immersive Speaker Bed", 0.0, 3.0, 0.0, "bed", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("center_downmix_level_db", "Center Channel Fold-Down Gain", -6.0, 0.0, -3.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("surround_downmix_level_db", "Surround Channel Fold-Down Gain", -9.0, 0.0, -3.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("height_channel_gain_db", "Overhead Height Channels Gain", -12.0, 0.0, -4.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lfe_subwoofer_downmix_mode", "Subwoofer LFE Channel Routing", 0.0, 2.0, 0.0, "lfe", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_itu_r_bs775_gain_normalizer", "ITU-R BS.775 Normalization Coefficient", true, (14, 165, 233)))
        ),
        "AcousticRoomRaytracer" => Box::new(
            GenericDspNodeUi::new("AcousticRoomRaytracer", "Acoustic Boundary Raytracing Engine & Diffuse Wavefront Simulator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("sound_ray_count", "Dispatched Sound Rays Count", 500.0, 20000.0, 4000.0, "rays", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("maximum_reflection_bounces", "Maximum Reflection Bounces Depth", 1.0, 32.0, 8.0, "bounces", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("room_wall_absorption_coefficient", "Boundary Wall Absorption Factor", 0.01, 0.95, 0.25, "alpha", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("diffuse_scattering_fraction", "Lambertian Diffuse Scattering Ratio", 0.0, 1.0, 0.35, "scat", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("room_air_humidity_percentage", "Ambient Room Air Humidity", 10.0, 90.0, 45.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_edge_diffraction_modeling", "Simulate Obstacle Edge Diffraction", true, (14, 165, 233)))
        ),
        "SpatialBinauralPanner3D" => Box::new(
            GenericDspNodeUi::new("SpatialBinauralPanner3D", "7th-Order Ambisonic Spherical HRTF Binaural Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_angle_degrees", "Horizontal Sound Azimuth Angle", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_angle_degrees", "Vertical Elevation Angle", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("source_distance_meters", "Acoustic Radial Source Distance", 0.1, 50.0, 2.0, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pinna_spectral_notch_depth", "Pinna Concha Spectral Notch Depth", 0.0, 1.0, 0.7, "depth", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("head_shadow_dispersion_ratio", "Acoustic Head Shadow Dispersion", 0.1, 1.0, 0.65, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("doppler_motion_tracking", "Dynamic Doppler Frequency Shift", true, (14, 165, 233)))
        ),
        "AmbisonicRotatorBinaural" => Box::new(
            GenericDspNodeUi::new("AmbisonicRotatorBinaural", "3D Ambisonic B-Format Yaw/Pitch/Roll Spherical Rotator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("yaw_rotation_degrees", "Horizontal Yaw Rotation Angle", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pitch_tilt_degrees", "Vertical Pitch Tilt Angle", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("roll_bank_degrees", "Sideways Roll Banking Angle", -90.0, 90.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("ambisonic_decoding_order", "Ambisonic Spherical Order", 0.0, 2.0, 1.0, "order", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("head_tracker_smoothing_ms", "Head-Tracker Smoothing Constant", 0.0, 50.0, 12.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("near_field_effect_compensation", "Near-Field Bass Distance Compensation", true, (14, 165, 233)))
        ),
        "BinauralNearfieldSimulator" => Box::new(
            GenericDspNodeUi::new("BinauralNearfieldSimulator", "Spherical Head Parallax Nearfield HRTF Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_angle_deg", "Horizontal Azimuth Direction", -180.0, 180.0, 35.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_angle_deg", "Vertical Elevation Direction", -90.0, 90.0, 15.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("radial_distance_meters", "Radial Proximity Distance", 0.05, 3.0, 0.45, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("head_circumference_cm", "Anthropometric Head Circumference", 48.0, 64.0, 56.0, "cm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pinna_spectral_contour", "Pinna Notch Acoustic Profile", 0.0, 3.0, 0.0, "idx", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_head_tracking_compensation", "Dynamic Head-Tracking Yaw Lock", false, (14, 165, 233)))
        ),
        "HarmonicStereoSpreadWidener" => Box::new(
            GenericDspNodeUi::new("HarmonicStereoSpreadWidener", "Frequency-Comb Psychoacoustic Stereo Imager & Mono Guard", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("stereo_spread_width_percent", "Stereo Panorama Expansion", 0.0, 250.0, 135.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("comb_filter_spacing_hz", "Comb Interference Frequency Spacing", 50.0, 800.0, 240.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("center_channel_retention", "Phantom Center Anchor Retention", 0.0, 1.0, 0.85, "ret", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bass_mono_cutoff_frequency_hz", "Bass Mono Collapse Frequency", 40.0, 350.0, 120.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("haas_micro_delay_ms", "Psychoacoustic Haas Delay Offset", 0.5, 25.0, 8.5, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("mono_correlation_safety_guard", "Enforce Mono Correlation Safety", true, (14, 165, 233)))
        ),
        "MultichannelSurroundBedUpmixer" => Box::new(
            GenericDspNodeUi::new("MultichannelSurroundBedUpmixer", "Stereo to 7.1.4 Immersive 3D Audio Bed Upmixer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("center_extraction_divergence", "Center Dialog Extraction Divergence", 0.0, 1.0, 0.65, "div", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("surround_diffuse_decorrelation", "Surround Diffuse Decorrelation", 0.0, 1.0, 0.55, "diff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("height_layer_level_db", "Top / Height Ceiling Layer Gain", -24.0, 6.0, -4.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lfe_subwoofer_crossover_hz", "LFE Subwoofer Extraction Crossover", 40.0, 160.0, 80.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("surround_bed_target_format", "Speaker Layout Target Bed", 0.0, 3.0, 3.0, "fmt", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("front_to_back_balance", "Front / Rear Surround Energy Balance", -1.0, 1.0, 0.1, "bal", (14, 165, 233)))
        ),
        "DynamicAirAbsorptionAcoustics" => Box::new(
            GenericDspNodeUi::new("DynamicAirAbsorptionAcoustics", "ISO 9613-1 Atmospheric Ultrasonic Damping & Humidity Filter", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("propagation_distance_meters", "Acoustic Path Propagation Distance", 1.0, 200.0, 25.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ambient_temperature_celsius", "Ambient Medium Temperature", -10.0, 45.0, 20.0, "C", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("relative_humidity_percent", "Atmospheric Relative Humidity", 10.0, 99.0, 50.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("barometric_pressure_kpa", "Atmospheric Static Pressure", 80.0, 110.0, 101.3, "kPa", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("air_viscosity_relaxation_mode", "Molecular Relaxation Model", 0.0, 3.0, 0.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_high_frequency_air_roll_off", "Apply Ultrasonic Air Dissipation", true, (14, 165, 233)))
        ),
        "MidSideSpectralStereoImager" => Box::new(
            GenericDspNodeUi::new("MidSideSpectralStereoImager", "3-Band Psychoacoustic Mid/Side Phase Correlation Expander", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("low_band_stereo_width", "Sub-Bass Stereo Field Width", 0.0, 2.0, 0.0, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mid_band_stereo_width", "Midrange Body Stereo Field Width", 0.0, 2.0, 1.15, "x", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_band_stereo_width", "Air Band Treble Stereo Width", 0.0, 2.5, 1.35, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bass_mono_crossover_hz", "Mono Bass Crossover Cutoff Frequency", 40.0, 300.0, 120.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("side_harmonic_presence_db", "Side-Channel Harmonic Presence Boost", -12.0, 12.0, 1.5, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_linear_phase_midside_crossover", "Linear Phase Crossover Filtering", true, (14, 165, 233)))
        ),
        "AmbisonicBFormatDecoder" => Box::new(
            GenericDspNodeUi::new("AmbisonicBFormatDecoder", "Higher-Order Ambisonic (HOA) Spherical Harmonic to Speaker Decoder", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("ambisonic_order", "Spherical Harmonic Ambisonic Order", 0.0, 2.0, 1.0, "ord", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("speaker_layout_configuration", "Loudspeaker Target Layout Array", 0.0, 4.0, 2.0, "layout", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spatial_decoding_matrix_mode", "Ambisonic Energy Vector Decoding Mode", 0.0, 2.0, 1.0, "mode", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("distance_compensation_delay_ms", "Speaker Ring Distance Alignment Delay", 0.0, 20.0, 2.5, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("nearfield_distance_compensation_hz", "Nearfield Acoustic Bass Compensation", 20.0, 250.0, 60.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("subwoofer_lfe_crossover_hz", "LFE Bass Management Crossover", 40.0, 160.0, 80.0, "Hz", (14, 165, 233)))
        ),
        "BinauralSphericalHeadModel" => Box::new(
            GenericDspNodeUi::new("BinauralSphericalHeadModel", "Continuous Spherical Head Shadow & Diffraction Simulator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("head_radius_meters", "Listener Cranial Radius Dimension", 0.06, 0.12, 0.0875, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("source_azimuth_deg", "Virtual Source Horizontal Azimuth Angle", -180.0, 180.0, 45.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("source_elevation_deg", "Virtual Source Vertical Elevation Angle", -90.0, 90.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("source_distance_meters", "Virtual Sound Source Distance", 0.2, 50.0, 2.0, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("woodworth_itd_weight", "Woodworth Analytical Time Delay Weight", 0.5, 1.5, 1.0, "wt", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("torso_shoulder_bounce_mix", "Shoulder & Torso Acoustic Reflection Level", 0.0, 1.0, 0.25, "%", (14, 165, 233)))
        ),
        "BinauralDopplerMotionPanner" => Box::new(
            GenericDspNodeUi::new("BinauralDopplerMotionPanner", "3D Trajectory Doppler-Shifted Binaural Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_angle_deg", "Horizontal Azimuth Angle", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_angle_deg", "Vertical Elevation Angle", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("source_distance_meters", "Sound Source Distance", 0.1, 100.0, 3.0, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("trajectory_speed_m_s", "Source Trajectory Velocity", 0.0, 340.0, 15.0, "m/s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("atmospheric_absorption_db", "Atmospheric Ultrasonic Absorption", 0.0, 12.0, 2.5, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_doppler_pitch_shift", "Enable Real-Time Doppler Pitch Modulation", true, (14, 165, 233)))
        ),
        "AmbisonicDiffractionEncoder" => Box::new(
            GenericDspNodeUi::new("AmbisonicDiffractionEncoder", "Higher-Order Ambisonic Spherical Diffraction Encoder", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("source_azimuth_deg", "Spherical Coordinate Azimuth", -180.0, 180.0, 30.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("source_elevation_deg", "Spherical Coordinate Elevation", -90.0, 90.0, 15.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("acoustic_shadow_diffraction", "Barrier Acoustic Shadow Damping", 0.0, 1.0, 0.6, "diff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wall_boundary_reflection_db", "First-Order Specular Reflection Gain", -36.0, 0.0, -12.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spherical_spread_radius", "Spherical Source Sound Field Radius", 0.1, 10.0, 1.0, "m", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("distance_nearfield_compensation", "Radial Nearfield Bass Compensation", true, (14, 165, 233)))
        ),
        "MasteringStereoWidthMaximizer" => Box::new(
            GenericDspNodeUi::new("MasteringStereoWidthMaximizer", "Psychoacoustic Stereo Width Maximizer & Mono Bass Guard", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("stereo_spread_width_percent", "Total Panoramic Stereo Width Expansion", 0.0, 250.0, 120.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mono_bass_crossover_hz", "Mono Bass Summing Elliptic Crossover", 30.0, 250.0, 100.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("side_band_eq_tilt_db", "Side Channel High-Shelf Equalizer Tilt", -6.0, 6.0, 1.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("haas_delay_spread_ms", "Haas Precedence Micro-Delay Time", 0.0, 25.0, 6.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("phase_correlation_safety_ceiling", "Minimum Phase Correlation Floor", 0.0, 1.0, 0.35, "corr", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("audition_side_channel_solo", "Solo Isolated Stereo Side Channel (L-R)", false, (14, 165, 233)))
        ),
        "BinauralRoomImpulseSpatializer" => Box::new(
            GenericDspNodeUi::new("BinauralRoomImpulseSpatializer", "Ray-Traced Binaural Room Impulse Response Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_angle_degrees", "Horizontal Azimuth Sound Angle", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_angle_degrees", "Vertical Elevation Sound Angle", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("source_distance_meters", "Listener Radial Distance", 0.2, 30.0, 2.5, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("room_wall_absorption_coeff", "Acoustic Wall Boundary Absorption", 0.05, 0.95, 0.35, "abs", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diffuse_reverb_blend", "Late Diffuse Soundfield Reverb Blend", 0.0, 1.0, 0.25, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_interaural_time_delay", "Model Head Shadow & ITD Delay", true, (14, 165, 233)))
        ),
        "MidSidePsychoacousticImager" => Box::new(
            GenericDspNodeUi::new("MidSidePsychoacousticImager", "Frequency-Dependent Mid/Side Psychoacoustic Imager", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("low_band_mono_crossover_hz", "Elliptic Mono Bass Crossover Cutoff", 40.0, 300.0, 110.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mid_band_stereo_width_percent", "Mid-Band Panorama Stereo Width", 0.0, 200.0, 100.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_band_stereo_width_percent", "High-Frequency Airy Stereo Spread", 0.0, 250.0, 135.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("center_mid_channel_gain_db", "Center Mid (M) Channel Balance", -12.0, 6.0, 0.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_side_channel_gain_db", "Stereo Side (S) Channel Balance", -12.0, 6.0, 0.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_binaural_crossfeed_filter", "Binaural Interaural Crossfeed Filter", true, (14, 165, 233)))
        ),
        "AmbisonicBinauralDecoderSpatializer" => Box::new(
            GenericDspNodeUi::new("AmbisonicBinauralDecoderSpatializer", "3rd-Order Higher-Order Ambisonics (HOA) to Binaural HRIR Spherical Decoder", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("soundfield_yaw_rotation_deg", "Spherical Soundfield Yaw Azimuth", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("soundfield_pitch_tilt_deg", "Spherical Soundfield Pitch Tilt", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soundfield_roll_rotation_deg", "Spherical Soundfield Roll Rotation", -180.0, 180.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("binaural_head_radius_cm", "Acoustic Anthropomorphic Head Radius", 6.0, 12.0, 8.75, "cm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diffuse_field_equalization_blend", "Diffuse-Field HRIR Equalization Blend", 0.0, 1.0, 0.5, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_nearfield_compensation", "Near-Field Wavefront Curvature Compensation", true, (14, 165, 233)))
        ),
        "DynamicStereoMicroDelayPanner" => Box::new(
            GenericDspNodeUi::new("DynamicStereoMicroDelayPanner", "Haas-Effect Micro-Delay Spatializer & Psychoacoustic Precedence Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("haas_delay_offset_ms", "Interaural Haas Time Delay Offset", 0.0, 35.0, 12.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("interaural_intensity_diff_db", "Interaural Level Difference (ILD)", -18.0, 18.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("comb_filter_anti_phase_reduction", "Comb Filter Anti-Phase Attenuation", 0.0, 1.0, 0.65, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_pinna_shadow_hz", "Pinna Ear Shadow Cutoff Filter", 2000.0, 16000.0, 6500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("precedence_effect_mode", "Psychoacoustic Spatial Delay Mode", 0.0, 3.0, 0.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("mono_sum_compatibility_guard", "Mono-Sum Phase Cancellation Guard", true, (14, 165, 233)))
        ),
        "BinauralDistanceRoomRenderer" => Box::new(
            GenericDspNodeUi::new("BinauralDistanceRoomRenderer", "Directivity & Parallax-Aware Binaural Acoustic Distance Modeler", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("sound_source_distance_meters", "Acoustic Source Distance to Listener", 0.2, 50.0, 3.5, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("atmospheric_absorption_hf_damping", "Air Humidity Absorption High Damping", 0.1, 2.0, 1.0, "coef", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("binaural_parallax_azimuth_deg", "Source Azimuth Angle Positioning", -180.0, 180.0, 30.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("initial_delay_gap_ms", "Direct-to-Early Reflection Delay Offset", 0.0, 80.0, 12.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wall_absorption_coefficient", "Boundary Boundary Absorption Material", 0.05, 0.95, 0.35, "abs", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_early_ground_reflection", "Specular Floor Reflection Simulation", true, (14, 165, 233)))
        ),
        "DolbyAtmos714BedEncoder" => Box::new(
            GenericDspNodeUi::new("DolbyAtmos714BedEncoder", "7.1.4 Immersive Audio Multi-Speaker Height Bus Matrix Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("bed_azimuth_panning_deg", "Horizontal Surround Azimuth Pan", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation_height_spread_deg", "Overhead Height Elevation Angle", 0.0, 90.0, 35.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lfe_subwoofer_crossover_send_db", "LFE Subwoofer Dedicated Send Gain", -60.0, 6.0, -12.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("center_channel_divergence_ratio", "Center Speaker Phantom Divergence", 0.0, 1.0, 0.25, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("surround_decorrelation_width", "Decorrelation Diffuse Surround Width", 0.0, 1.0, 0.5, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_discrete_height_isolation", "Discrete Height Channel Isolation", false, (14, 165, 233)))
        ),
        "AtmosphericDensityAbsorption" => Box::new(
            GenericDspNodeUi::new("AtmosphericDensityAbsorption", "Barometric Pressure & Humidity Acoustic Wavefront Absorption", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("altitude_elevation_meters", "Geographic Altitude Elevation", -500.0, 9000.0, 0.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ambient_temperature_celsius", "Ambient Atmospheric Temperature", -40.0, 50.0, 20.0, "deg C", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("relative_air_humidity_pct", "Relative Atmospheric Humidity", 5.0, 100.0, 50.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("barometric_static_pressure_kpa", "Static Barometric Pressure", 30.0, 110.0, 101.3, "kPa", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("distance_propagation_meters", "Wavefront Distance Traveled", 1.0, 500.0, 25.0, "m", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_molecular_nitrogen_relaxation", "Diatomic Nitrogen Molecular Relaxation", true, (14, 165, 233)))
        ),
        "AcousticCloakingTransformationPanner" => Box::new(
            GenericDspNodeUi::new("AcousticCloakingTransformationPanner", "Transformation Optics Acoustic Cloaking & Wavefront Curvature Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("cloaking_shell_inner_radius_m", "Acoustic Cloak Inner Core Radius", 0.1, 5.0, 0.75, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cloaking_shell_outer_radius_m", "Acoustic Cloak Outer Shell Radius", 0.2, 10.0, 1.8, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("anisotropic_density_radial_ratio", "Radial vs Azimuthal Anisotropy", 0.1, 10.0, 2.2, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wavefront_deflection_angle_deg", "Curvature Deflection Steering Angle", -180.0, 180.0, 45.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("shadowless_transparency_factor", "Shadowless Acoustic Transparency", 0.0, 1.0, 0.95, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_ideal_transformation_coordinate_map", "Exact Non-Euclidean Metric Tensor Mapping", true, (14, 165, 233)))
        ),
        "DynamicLobeBeamformerSpatializer" => Box::new(
            GenericDspNodeUi::new("DynamicLobeBeamformerSpatializer", "Spherical Harmonics Adaptive Beamforming Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("beam_azimuth_angle_deg", "Beam Steering Azimuth Angle", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("beam_elevation_angle_deg", "Beam Steering Elevation Angle", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lobe_focus_directivity_q", "Spatial Directivity Main Lobe Q", 1.0, 32.0, 6.0, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("side_lobe_suppression_db", "Side Lobe Attenuation Rejection", 0.0, 60.0, 24.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("array_radius_aperture_cm", "Virtual Transducer Array Aperture", 5.0, 200.0, 35.0, "cm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_superdirective_null_steering", "Adaptive Null Interference Steering", true, (14, 165, 233)))
        ),
        "PhasedArrayUltrasoundTransducer" => Box::new(
            GenericDspNodeUi::new("PhasedArrayUltrasoundTransducer", "Self-Demodulating Parametric Ultrasound Audio Spotlight", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("ultrasonic_carrier_freq_khz", "Parametric Ultrasonic Carrier Freq", 30.0, 80.0, 40.0, "kHz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("carrier_modulation_depth", "AM Carrier Modulation Index", 0.1, 1.0, 0.85, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("acoustic_nonlinearity_param_b_a", "Air Non-Linear Acoustic Factor (B/A)", 0.1, 2.0, 0.7, "B/A", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("projection_spotlight_throw_m", "Parametric Beam Throw Distance", 0.5, 30.0, 5.0, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spotlight_spot_radius_cm", "Acoustic Focus Spot Radius", 5.0, 100.0, 25.0, "cm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_berktay_demodulation_filter", "Berktay Envelope Self-Demodulation Model", true, (14, 165, 233)))
        ),
        "BinauralNearFieldCrosstalkCanceller" => Box::new(
            GenericDspNodeUi::new("BinauralNearFieldCrosstalkCanceller", "Transaural Acoustic Crosstalk Cancellation & Head Model", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("speaker_spread_angle_deg", "Stereo Monitor Spacing Angle", 15.0, 90.0, 60.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("listener_distance_meters", "Listener-to-Speaker Distance", 0.5, 5.0, 1.8, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("interaural_distance_head_cm", "Interaural Head Breadth Spacing", 12.0, 25.0, 17.5, "cm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("crosstalk_cancellation_depth_db", "Contralateral Crosstalk Attenuation", 6.0, 40.0, 22.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spectral_pinna_coloration_trim", "Pinna Notch Coloration Compensation", 0.0, 1.0, 0.45, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_transaural_sweet_spot_boost", "Sweet-Spot Widening High-Frequency Guard", true, (14, 165, 233)))
        ),
        "SphericalHarmonicSoundfieldRotator" => Box::new(
            GenericDspNodeUi::new("SphericalHarmonicSoundfieldRotator", "Higher-Order Ambisonic Spherical Soundfield Rotator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("yaw_azimuth_rotation_deg", "Soundfield Yaw Azimuth Rotation", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pitch_elevation_tilt_deg", "Soundfield Pitch Elevation Tilt", -90.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("roll_barrel_rotation_deg", "Soundfield Roll Barrel Rotation", -180.0, 180.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spherical_order_processing_limit", "Ambisonic Rotation Order Depth", 1.0, 5.0, 3.0, "order", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("doppler_motion_smearing_ms", "Dynamic Angular Slew Interpolation", 0.0, 100.0, 10.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_wigner_matrix_normalization", "Spherical Energy Conservation Norm", true, (14, 165, 233)))
        ),
        "HilbertTransformStereoPanner" => Box::new(
            GenericDspNodeUi::new("HilbertTransformStereoPanner", "Hilbert Transform Analytic Stereo Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("quadrature_phase_angle_deg", "Analytic Quadrature Phase Angle", -180.0, 180.0, 90.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stereo_expansion_width_pct", "Hilbert Decorrelation Stereo Width", 0.0, 200.0, 120.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hilbert_fir_taps_count", "Hilbert FIR Filter Tap Order", 16.0, 256.0, 64.0, "taps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("frequency_split_low_shelf_hz", "Mono Low-End Anchor Crossover", 50.0, 500.0, 180.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("correlation_guard_attenuation_db", "Anti-Phase Correlation Limiter", -12.0, 0.0, -3.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_binaural_crossfeed_filter", "Binaural Head-Shadow Crossfeed", true, (14, 165, 233)))
        ),
        "BinauralPinnaReflectionEngine" => Box::new(
            GenericDspNodeUi::new("BinauralPinnaReflectionEngine", "Binaural Pinna & Torso Acoustic Reflection Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("sound_elevation_angle_deg", "Vertical Pinna Elevation Angle", -45.0, 90.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sound_azimuth_angle_deg", "Horizontal Head Azimuth Angle", -180.0, 180.0, 30.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("torso_reflection_delay_ms", "Shoulder & Clavicle Reflection Delay", 0.5, 4.0, 1.2, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("concha_cavity_notch_depth_db", "Concha Resonance Elevation Notch Depth", 0.0, 24.0, 12.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("head_shadow_damping_loss_db", "Contralateral Acoustic Head Shadow Loss", 0.0, 18.0, 6.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_near_field_interaural_level_boost", "Proximity Low-Frequency Bass Boost", true, (14, 165, 233)))
        ),
        "PsychoacousticStereoImager" => Box::new(
            GenericDspNodeUi::new("PsychoacousticStereoImager", "Multi-Band Psychoacoustic Stereo Width Imager", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("stereo_spread_width_pct", "Frequency-Dependent Stereo Width Scale", 0.0, 250.0, 135.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("haas_delay_offset_ms", "Interaural Haas Micro-Delay Depth", 0.0, 20.0, 8.5, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("low_band_mono_crossover_hz", "Sub-Bass Mono Collapse Crossover", 60.0, 400.0, 160.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_shelf_air_widening_db", "Ultra-High Air Side Channel Boost", -6.0, 6.0, 2.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("phase_correlation_safety_ceiling", "Dynamic Phase Correlation Floor Guard", 0.0, 1.0, 0.75, "corr", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_mid_side_listen_audition", "Audition Isolated Side Channel Audio", false, (14, 165, 233)))
        ),
        "HigherOrderAmbisonicMicrophoneEncoder" => Box::new(
            GenericDspNodeUi::new("HigherOrderAmbisonicMicrophoneEncoder", "5th-Order Ambisonic Spherical Microphone Encoder", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("capsule_array_radius_mm", "Microphone Sphere Array Radius", 10.0, 150.0, 32.0, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ambisonic_hoa_order", "Ambisonic Truncation Order", 1.0, 5.0, 3.0, "order", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("radial_nearfield_distance_m", "Near-Field Proximity Distance Filter", 0.1, 10.0, 1.5, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("capsule_polar_directivity_ratio", "Capsule Polar Pattern (Cardioid to Omni)", 0.0, 1.0, 0.5, "dir", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diffuse_field_equalization_db", "Diffuse Field High-Frequency Boost", 0.0, 12.0, 2.5, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_strict_phase_alignment", "Capsule Delay Skew Correction", true, (14, 165, 233)))
        ),
        "EllipticalStereoPhaseCorrelator" => Box::new(
            GenericDspNodeUi::new("EllipticalStereoPhaseCorrelator", "Elliptical Stereo Equalizer & Phase Correlator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("mono_sum_crossover_hz", "Elliptical Bass Mono Crossover Cutoff", 40.0, 400.0, 140.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stereo_side_channel_gain_db", "Side Channel Spatial Gain Boost", -12.0, 12.0, 1.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("anti_phase_clamp_threshold", "Phase Correlation Limit Threshold", -1.0, 0.5, 0.1, "corr", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_shelf_widening_frequency_hz", "High-Frequency Spatial Air Crossover", 2000.0, 16000.0, 8000.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mid_channel_tilt_balance_db", "Mid Channel Spectral Tilt EQ", -6.0, 6.0, 0.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_correlation_safety_attenuation", "Mono Summing Safety Gain Attenuation", true, (14, 165, 233)))
        ),
        "VolumetricRaytracedRoomAcoustics" => Box::new(
            GenericDspNodeUi::new("VolumetricRaytracedRoomAcoustics", "Volumetric Ray-Traced 3D Room Acoustics Engine", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("room_length_meters", "Room Acoustic Enclosure Length", 3.0, 80.0, 18.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("room_width_meters", "Room Acoustic Enclosure Width", 3.0, 60.0, 12.0, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wall_absorption_coefficient_pct", "Boundary Wall Acoustic Absorption", 5.0, 95.0, 25.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("air_humidity_absorption_db", "High Frequency Air Moisture Damping", 0.0, 12.0, 3.2, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stochastic_ray_trace_count", "Simulated Monte Carlo Rays per Frame", 64.0, 2048.0, 512.0, "rays", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_specular_edge_diffraction", "Obstacle Edge Diffraction Scattering", true, (14, 165, 233)))
        ),
        "AmbisonicDistanceCuesBinauralizer" => Box::new(
            GenericDspNodeUi::new("AmbisonicDistanceCuesBinauralizer", "Ambisonic Distance & Air Absorption Binauralizer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("sound_source_distance_meters", "Acoustic Virtual Source Distance", 0.2, 50.0, 2.5, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("atmospheric_relative_humidity_pct", "Air Relative Humidity", 10.0, 95.0, 50.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("air_temperature_celsius", "Atmospheric Air Temperature", -10.0, 45.0, 20.0, "degC", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("head_rotation_yaw_degrees", "Listener Head Yaw Rotation Angle", -180.0, 180.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("binaural_pinna_diffraction_amount", "Pinna Notch & Flange Diffraction Depth", 0.0, 1.0, 0.8, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_ground_reflection_specular", "Specular Floor Boundary Bounce", true, (14, 165, 233)))
        ),
        "BinauralConchaReflectionSpatializer" => Box::new(
            GenericDspNodeUi::new("BinauralConchaReflectionSpatializer", "Concha & Ear Canal Anatomical Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("concha_cavity_depth_mm", "Anatomical Concha Cavity Depth", 5.0, 25.0, 14.0, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sound_elevation_angle_degrees", "Source Elevation Trajectory Angle", -60.0, 90.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sound_azimuth_angle_degrees", "Source Azimuth Horizontal Angle", -180.0, 180.0, 30.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("ear_canal_resonant_frequency_hz", "Ear Canal Resonance Peak Tuning", 2000.0, 5000.0, 3200.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("interaural_time_delay_microsec", "Head Shadow ITD Delay Multiplier", 0.0, 900.0, 650.0, "us", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_interaural_spectral_diffraction", "Torso & Shoulder Acoustic Diffraction", true, (14, 165, 233)))
        ),
        "RelativisticDopplerLorentzTransform" => Box::new(
            GenericDspNodeUi::new("RelativisticDopplerLorentzTransform", "Relativistic Doppler & Lorentz Contraction Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("source_velocity_mach", "Source Relative Velocity", 0.0, 5.0, 0.85, "Mach", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("lorentz_dilation_factor", "Lorentz Acoustic Contraction Factor", 0.5, 1.0, 0.98, "gamma", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("sonic_boom_shockwave_steepness", "Mach Cone Shockwave Steepness", 0.1, 10.0, 3.5, "slope", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("binaural_observer_azimuth_deg", "Observer Azimuth Trajectory Angle", -180.0, 180.0, 45.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("head_shadow_dispersion_damping", "Atmospheric Hypersonic Dispersion", 0.01, 1.0, 0.35, "loss", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_mach_cone_transonic_singularity", "Transonic Shock Singularity Modeling", true, (34, 197, 94)))
        ),
        "BinauralPinnaDiffractionSpatializer" => Box::new(
            GenericDspNodeUi::new("BinauralPinnaDiffractionSpatializer", "3D Head-Related Anatomical Pinna Diffraction Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth_horizontal_angle_deg", "3D Azimuth Direction Angle", -180.0, 180.0, 30.0, "deg", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("elevation_vertical_angle_deg", "3D Elevation Height Angle", -90.0, 90.0, 15.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("head_radius_measurement_cm", "Anatomical Head Radius Size", 6.0, 14.0, 8.75, "cm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pinna_concha_notch_frequency_khz", "Upper Pinna Spectral Notch", 4.0, 12.0, 7.2, "kHz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("distance_attenuation_meters", "Virtual Sound Source Distance", 0.1, 50.0, 2.0, "m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_torso_shoulder_bounce_reflection", "Torso & Shoulder Reflection Modeling", true, (34, 197, 94)))
        ),
        "BinauralNearFieldAcousticScattering" => Box::new(
            GenericDspNodeUi::new("BinauralNearFieldAcousticScattering", "Near-Field Head & Torso HRTF Acoustic Scatterer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("radial_source_distance_cm", "Radial Distance to Listener Head", 5.0, 200.0, 35.0, "cm", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("parallax_azimuth_angle_deg", "Horizontal Parallax Azimuth Angle", -180.0, 180.0, 25.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("torso_acoustic_scattering_radius", "Anatomical Torso Width Radius", 15.0, 45.0, 26.0, "cm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("interaural_low_frequency_boost_db", "Near-Field Bass Curvature Boost", 0.0, 18.0, 5.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("head_boundary_absorption_alpha", "Cranial Acoustic Absorption Coefficient", 0.01, 0.5, 0.12, "alpha", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_pinna_micro_multipath", "Pinna Micro-Multipath Reflections", true, (34, 197, 94)))
        ),
        "AmbisonicBFormatDopplerSpatialPanner" => Box::new(
            GenericDspNodeUi::new("AmbisonicBFormatDopplerSpatialPanner", "Higher-Order Ambisonic (HOA) Spherical Kinematic Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("source_trajectory_radius_meters", "Spatial Distance Radius to Center", 0.2, 50.0, 3.5, "m", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("spherical_azimuth_bearing_deg", "Spherical Horizontal Azimuth Bearing", -180.0, 180.0, 45.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("spherical_elevation_tilt_deg", "Spherical Vertical Elevation Angle", -90.0, 90.0, 20.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("kinematic_doppler_velocity_mps", "Radial Trajectory Velocity (Doppler)", -150.0, 150.0, 0.0, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("air_damping_high_frequency_loss", "Atmospheric Air Damping Coefficient", 0.001, 0.2, 0.035, "loss", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_third_order_hoa_coefficients", "Higher-Order Ambisonic (3rd Order) Output", true, (34, 197, 94)))
        ),
        "SphericalHarmonicEigenmikeBeamformer" => Box::new(
            GenericDspNodeUi::new("SphericalHarmonicEigenmikeBeamformer", "Spherical Microphone Array Beamformer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("beam_steering_azimuth_deg", "Beamformer Look Direction Azimuth", -180.0, 180.0, 0.0, "deg", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("beam_steering_elevation_deg", "Beamformer Look Direction Elevation", -90.0, 90.0, 15.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("spherical_order_directivity", "Spherical Harmonic Expansion Order", 1.0, 4.0, 3.0, "order", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("null_steering_suppression_db", "Spatial Interference Null Attenuation", 0.0, 40.0, 24.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diffuse_soundfield_energy_blend", "Diffuse Ambient Soundfield Preservation", 0.0, 1.0, 0.25, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_binaural_ear_synthesis", "Spherical Array to Binaural HRTF Synthesis", true, (34, 197, 94)))
        ),
        "BinauralRaytracedEarlyReflectionSpatializer" => Box::new(
            GenericDspNodeUi::new("BinauralRaytracedEarlyReflectionSpatializer", "Binaural Raytraced Early Reflection Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("virtual_room_length_meters", "Virtual Acoustic Room Length", 2.0, 40.0, 12.0, "m", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("virtual_room_width_meters", "Virtual Acoustic Room Width", 2.0, 30.0, 8.5, "m", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("virtual_room_height_meters", "Virtual Acoustic Room Height", 2.0, 15.0, 4.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wall_surface_absorption_alpha", "Boundary Acoustic Absorption Alpha", 0.05, 0.95, 0.35, "alpha", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("direct_to_reverberant_ratio_db", "Direct Sound vs Reflection Ratio", -24.0, 24.0, 4.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_high_order_corner_scattering", "Second-Order Corner Scattering Rays", true, (34, 197, 94)))
        ),
        "AmbisonicRadialDistanceFilterBinaural" => Box::new(
            GenericDspNodeUi::new("AmbisonicRadialDistanceFilterBinaural", "Higher-Order Ambisonic Radial Distance Filter (RDF)", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("sound_source_radial_distance_m", "Virtual Source Radial Distance", 0.1, 50.0, 1.8, "m", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("near_field_bass_boost_boost_db", "Acoustic Proximity Bass Shelf Boost", 0.0, 24.0, 6.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("air_absorption_humidity_percent", "Atmospheric Relative Humidity", 10.0, 100.0, 50.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spherical_wave_order_truncation", "Ambisonic Radial Expansion Order", 1.0, 7.0, 4.0, "order", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("parallax_elevation_compensation_deg", "Distance Parallax Elevation Angle", -90.0, 90.0, 0.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_inverse_square_law_decay", "Physical 1/R Amplitude Attenuation", true, (34, 197, 94)))
        ),
        "AmbisonicSphericalMicrophonePanner" => Box::new(
            GenericDspNodeUi::new("AmbisonicSphericalMicrophonePanner", "Spherical HOA 3D Spatial Panner & Doppler Engine", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("source_azimuth_angle_deg", "Spatial Horizontal Azimuth", -180.0, 180.0, 0.0, "deg", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("source_elevation_angle_deg", "Spatial Vertical Elevation", -90.0, 90.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("source_radial_distance_m", "Radial Spatial Distance from Center", 0.2, 30.0, 2.5, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("doppler_motion_velocity_mps", "Source Motion Velocity (Doppler)", -50.0, 50.0, 0.0, "m/s", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("acoustic_head_shadow_strength", "Pinna & Head Acoustic Shadow Filter", 0.0, 1.0, 0.7, "shadow", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_binaural_diffuse_field_eq", "Diffuse-Field Equalization Filter", true, (34, 197, 94)))
        ),
        "TransauralAcousticDipoleSpatializer" => Box::new(
            GenericDspNodeUi::new("TransauralAcousticDipoleSpatializer", "Transaural Acoustic Dipole 3D Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("dipole_axis_azimuth_angle_deg", "Dipole Acoustic Axis Azimuth Angle", -180.0, 180.0, 45.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("dipole_figure_eight_purity", "Figure-8 Dipole Polar Dispersion Ratio", 0.0, 1.0, 0.85, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("distance_radiation_falloff_m", "Dipole Near-Field Distance Attenuation", 0.2, 50.0, 2.5, "m", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("contralateral_pinna_diffraction_db", "Contralateral Ear Pinna Diffraction", 0.0, 18.0, 7.5, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("spatial_crosstalk_cancellation_depth", "Stereo Speaker Crosstalk Cancellation", 0.0, 1.0, 0.6, "depth", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_ground_reflection_bounce", "Virtual Floor Boundary Acoustic Bounce", true, (34, 197, 94)))
        ),
        "AmbisonicDistanceAirAbsorptionFilter" => Box::new(
            GenericDspNodeUi::new("AmbisonicDistanceAirAbsorptionFilter", "ISO 9613-1 Ambisonic Atmospheric Air Absorption", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("virtual_source_distance_meters", "Virtual Sound Source Distance", 0.5, 500.0, 18.0, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ambient_air_temperature_celsius", "Atmospheric Air Temperature", -20.0, 50.0, 20.0, "C", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("relative_air_humidity_percent", "Atmospheric Relative Humidity", 10.0, 99.0, 50.0, "%", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("inverse_square_gain_attenuation_db", "Spherical Inverse-Square Law Falloff", 0.0, 60.0, 24.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("ambisonic_order_proximity_bass_boost", "Near-Field Wavefront Curvature Proximity Bass", 0.0, 18.0, 4.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_doppler_pitch_shift_air_motion", "Wind Vector Atmospheric Doppler Frequency Shift", false, (34, 197, 94)))
        ),
        "SphericalBinauralPinnaDiffractionSpatializer" => Box::new(
            GenericDspNodeUi::new("SphericalBinauralPinnaDiffractionSpatializer", "Spherical BEM HRTF Pinna & Torso Diffraction 3D Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("sound_source_azimuth_deg", "Horizontal Soundfield Azimuth Angle", -180.0, 180.0, 30.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sound_source_elevation_deg", "Vertical Soundfield Elevation Angle", -90.0, 90.0, 15.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("ear_pinna_size_scaling_factor", "Anatomical Pinna Cavum Dimension Scaling", 0.7, 1.4, 1.0, "scale", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("torso_chest_shadowing_attenuation_db", "Torso Shadowing Acoustic Attenuation", 0.0, 18.0, 6.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("head_acoustic_diameter_cm", "Interaural Spherical Head Diameter", 12.0, 24.0, 17.5, "cm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_interaural_spectral_cross_talk", "Diffuse Field Equalization Compensation", true, (34, 197, 94)))
        ),
        "AcousticParabolicReflectorSpatializer" => Box::new(
            GenericDspNodeUi::new("AcousticParabolicReflectorSpatializer", "Acoustic Parabolic Dish Concentrator & Focal Beam Spatializer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("parabolic_dish_diameter_meters", "Parabolic Reflector Dish Aperture Diameter", 0.3, 5.0, 1.2, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("focal_point_distance_offset_cm", "Focal Microphone Position Axial Offset", -20.0, 20.0, 0.0, "cm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("acoustic_beam_directivity_q", "Directional Acoustic Beam Sharpness (Q)", 1.0, 30.0, 8.5, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rim_edge_diffraction_cancellation", "Dish Perimeter Rim Edge Wave Diffraction", 0.0, 1.0, 0.42, "diff", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("distance_air_viscous_attenuation_db", "High-Frequency Atmospheric Distance Loss", 0.0, 30.0, 4.0, "dB", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_spherical_aberration_modeling", "Deep Dish Off-Axis Spherical Aberration", true, (34, 197, 94)))
        ),
        "WfsAcousticCircularArrayRenderer" => Box::new(
            GenericDspNodeUi::new("WfsAcousticCircularArrayRenderer", "Wave Field Synthesis (WFS) Circular Speaker Array Renderer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("virtual_source_distance_meters", "Virtual Sound Source Radial Distance", -15.0, 15.0, 3.5, "m", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("virtual_source_angle_degrees", "Virtual Sound Source Angular Direction", -180.0, 180.0, 45.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("array_diameter_meters", "Loudspeaker Circular Array Physical Diameter", 1.5, 20.0, 5.0, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spatial_aliasing_cutoff_hz", "Discrete Transducer Spatial Aliasing Frequency", 800.0, 8000.0, 1650.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("attenuation_prefilter_slope_db", "Half-Derivative 3 dB/Oct Wavefront Prefilter", 0.0, 6.0, 3.0, "dB/oct", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_focused_source_room_compensation", "Focused Source Evaporation Boundary Compensation", true, (34, 197, 94)))
        ),
        "AmbisonicBinauralEarCanalOcclusion" => Box::new(
            GenericDspNodeUi::new("AmbisonicBinauralEarCanalOcclusion", "Ambisonic HRTF Concha & Ear Canal Occlusion Resonator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("ear_canal_length_mm", "Anatomical Ear Canal Physical Depth Length", 18.0, 35.0, 26.0, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("occlusion_seal_depth_factor", "Earbud Silicone Tip Ear Canal Occlusion Seal", 0.0, 1.0, 0.85, "seal", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("concha_cavity_anti_resonance_hz", "Pinna Concha Anti-Resonance Pin Hole Notch", 6000.0, 12000.0, 8400.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("interaural_time_delay_us", "Interaural Head Diffraction Time Delay (ITD)", 0.0, 800.0, 450.0, "us", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("tympanic_membrane_acoustic_impedance", "Eardrum Acoustic Terminal Compliance (Z0)", 0.1, 2.0, 0.95, "Z0", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_head_motion_yaw_compensation", "Low-Latency Head Tracker Yaw Angular Compensation", false, (34, 197, 94)))
        ),
        "AmbisonicSphericalHeadShadowDiffraction" => Box::new(
            GenericDspNodeUi::new("AmbisonicSphericalHeadShadowDiffraction", "Higher-Order Ambisonic Spherical Head Shadow & ITD", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("head_radius_meters", "Rigid Sphere Cranial Radius (Anatomical Head Size)", 0.06, 0.12, 0.0875, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("creeping_wave_diffraction_damping", "Contralateral Creeping Wave Shadow Attenuation", 0.0, 24.0, 12.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("interaural_time_delay_scaling", "Woodworth-Schlosberg ITD Geometric Time Delay", 0.5, 1.5, 1.0, "scale", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("elevation_pinna_notch_frequency_hz", "Ear Pinna Elevation Concha Notch Tuning", 5000.0, 11000.0, 7800.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("torso_shoulder_bounce_delay_ms", "Shoulder & Torso Acoustic Reflection Delay", 0.5, 4.0, 1.2, "ms", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_near_field_curvature_correction", "Near-Field Wavefront Curvature Correction", true, (34, 197, 94)))
        ),
        "WfsPlanarLinearArrayAcousticSynthesizer" => Box::new(
            GenericDspNodeUi::new("WfsPlanarLinearArrayAcousticSynthesizer", "Wave Field Synthesis Linear Speaker Array Synthesizer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("virtual_source_x_pos_meters", "Virtual Sound Source Lateral Position (X)", -10.0, 10.0, 0.0, "m", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("virtual_source_depth_z_meters", "Virtual Sound Source Depth Distance (Z)", -8.0, 12.0, 2.5, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("loudspeaker_spacing_pitch_meters", "Physical Speaker Array Element Spacing Pitch", 0.05, 0.5, 0.12, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spatial_tapering_window_width", "Array Edge Cosine Window Tapering Width", 0.0, 1.0, 0.35, "win", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wavefront_curvature_comp_db", "Distance Attenuation 1/sqrt(r) Gain Correction", -12.0, 6.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_focused_point_source_rendering", "Focused Point Source Interior Wavefront Mode", false, (34, 197, 94)))
        ),
        "AmbisonicSphericalMicrophoneArrayBinauralizer" => Box::new(
            GenericDspNodeUi::new("AmbisonicSphericalMicrophoneArrayBinauralizer", "Higher-Order Ambisonic Spherical Array Binauralizer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("hoa_spherical_order", "Spherical Harmonics Ambisonic Order (1st-5th)", 1.0, 5.0, 3.0, "order", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("rigid_sphere_radius_cm", "Microphone Array Sphere Radius", 2.0, 20.0, 8.5, "cm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pinna_spectral_diffraction_db", "Pinna Concha Spectral Notch Intensity", 0.0, 18.0, 9.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("interaural_cross_talk_damping_db", "Transaural Acoustic Shadow Attenuation", 0.0, 24.0, 14.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("head_yaw_rotation_deg", "Binaural Listener Head Yaw Angle", -180.0, 180.0, 0.0, "deg", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_diffuse_field_equalization", "Diffuse-Field HRIR Equalization", true, (34, 197, 94)))
        ),
        "TransauralStereoDipoleCrosstalkCanceller" => Box::new(
            GenericDspNodeUi::new("TransauralStereoDipoleCrosstalkCanceller", "Transaural Stereo Dipole Loudspeaker Crosstalk Canceller", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("loudspeaker_span_angle_deg", "Stereo Dipole Loudspeaker Span Angle", 5.0, 60.0, 12.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("listener_distance_meters", "Listener Distance from Loudspeakers", 0.5, 4.0, 1.8, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("crosstalk_cancellation_depth_db", "Contralateral Crosstalk Cancellation Depth", 6.0, 36.0, 22.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sweet_spot_width_tolerance", "Sweet Spot Off-Axis Tolerance Window", 0.1, 1.0, 0.5, "tol", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("low_frequency_bass_monomaker_hz", "Bass Monomaker Crossover Frequency", 40.0, 250.0, 90.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_head_motion_robustness", "Head Motion Robustness Pre-Filtering", true, (34, 197, 94)))
        ),
        "HigherOrderAmbisonicBinauralNearFieldCompensator" => Box::new(
            GenericDspNodeUi::new("HigherOrderAmbisonicBinauralNearFieldCompensator", "Higher-Order Ambisonic Near-Field Distance Compensator", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("source_radial_distance_meters", "Virtual Source Radial Distance", 0.1, 10.0, 0.45, "m", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("ambisonic_spherical_order_limit", "Maximum HOA Spherical Expansion Order", 1.0, 5.0, 3.0, "order", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("acoustic_reference_radius_meters", "Acoustic Far-Field Normalization Radius", 0.5, 5.0, 1.5, "m", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("proximity_bass_boost_damping", "Spherical Proximity Bass Boost Damping", 0.0, 1.0, 0.25, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("air_absorption_humidity_percent", "Atmospheric Relative Humidity Percentage", 10.0, 95.0, 50.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_spherical_wave_parallax_shift", "Interaural Spherical Wave Parallax Shift", true, (34, 197, 94)))
        ),
        "TransauralAcousticCrossfeedHeadphoneOptimizer" => Box::new(
            GenericDspNodeUi::new("TransauralAcousticCrossfeedHeadphoneOptimizer", "Transaural Acoustic Crossfeed Headphone Optimizer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("crossfeed_blend_intensity_db", "Contralateral Crossfeed Blend Depth", -24.0, -6.0, -12.0, "dB", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("head_shadow_crossover_hz", "Acoustic Head-Shadow Baffle Crossover", 300.0, 1200.0, 650.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("interaural_time_delay_microsec", "Interaural Time Delay (ITD) Path Length", 100.0, 450.0, 260.0, "us", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("natural_room_reflection_ambience", "Binaural Early Ambience Blend", 0.0, 1.0, 0.22, "amb", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("low_frequency_mono_depth", "Sub-Bass Mono Anchor Convergence", 0.0, 1.0, 0.4, "mono", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_harman_target_tilt_equalization", "Harman Headphone Target Tilt Curve", true, (34, 197, 94)))
        ),
        "InterauralPinnaSpectralNotchFilter" => Box::new(
            GenericDspNodeUi::new("InterauralPinnaSpectralNotchFilter", "Interaural Pinna Spectral Notch Filter", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("elevation_angle", "Vertical Elevation Angle", -45.0, 90.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("notch_depth", "Pinna Concha Notch Depth", 0.0, 36.0, 18.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pinna_scale", "Ear Anthropometric Scaling", 0.8, 1.2, 1.0, "scale", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("torso_reflection", "Shoulder & Torso Reflection", 0.0, 1.0, 0.30, "refl", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("interaural_balance", "Interaural Asymmetry Balance", -1.0, 1.0, 0.0, "pan", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spectral_smoothing", "HRTF Curve Smoothing", 0.0, 1.0, 0.20, "smooth", (34, 197, 94)))
        ),
        "AmbisonicSphericalCapMicrophonePanner" => Box::new(
            GenericDspNodeUi::new("AmbisonicSphericalCapMicrophonePanner", "Ambisonic Spherical Cap Microphone Panner", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("azimuth", "Horizontal Azimuth Angle", -180.0, 180.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("elevation", "Vertical Elevation Angle", -90.0, 90.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("distance", "Virtual Source Radial Distance", 0.1, 20.0, 2.0, "m", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("cap_aperture", "Capsule Cap Opening Angle", 10.0, 180.0, 90.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hoa_order", "Ambisonic Spherical Harmonic Order", 1.0, 7.0, 3.0, "order", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("divergence", "Source Divergence Spread", 0.0, 1.0, 0.15, "spread", (34, 197, 94)))
        ),
        "BinauralSpectralNotchElevationSynthesizer" => Box::new(
            GenericDspNodeUi::new("BinauralSpectralNotchElevationSynthesizer", "Binaural Spectral Notch Elevation Synthesizer", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("elevation_angle", "Vertical Elevation Angle", -45.0, 90.0, 15.0, "deg", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("concha_notch_attenuation", "Concha Destructive Notch Depth", 0.0, 40.0, 22.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("ear_canal_resonance", "Ear Canal 3kHz Acoustic Peaking", 0.0, 12.0, 4.5, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("shoulder_delay_time", "Shoulder Reflection Delay Offset", 0.2, 2.5, 0.85, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("head_shadow_falloff", "Interaural Head Shadow Damping", 0.0, 1.0, 0.65, "loss", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("diffuse_field_equalization", "Diffuse-Field Calibration Curve", 0.0, 1.0, 0.85, "eq", (34, 197, 94)))
        ),
        "AmbisonicSphericalHarmonicRotatorMatrix" => Box::new(
            GenericDspNodeUi::new("AmbisonicSphericalHarmonicRotatorMatrix", "Ambisonic Spherical Harmonic Rotator Matrix", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("yaw_heading_angle", "Yaw Horizontal Heading Angle", -180.0, 180.0, 0.0, "deg", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("pitch_elevation_angle", "Pitch Vertical Tilt Angle", -90.0, 90.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("roll_tilt_angle", "Roll Lateral Tumble Angle", -180.0, 180.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("hoa_order_selection", "Spherical Harmonics HOA Order", 1.0, 5.0, 3.0, "order", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spatial_energy_normalization", "Acoustic Energy Conservation", 0.0, 1.0, 1.0, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("angular_smoothing_lag", "Gimbal Smoothing Lag Constant", 5.0, 500.0, 50.0, "ms", (34, 197, 94)))
        ),
        "BinauralConchaReflectionPinnaFilter" => Box::new(
            GenericDspNodeUi::new("BinauralConchaReflectionPinnaFilter", "Binaural Concha Reflection & Pinna Notch Filter", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("elevation_angle_degrees", "Sound Source Elevation Angle", -45.0, 90.0, 15.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("azimuth_angle_degrees", "Sound Source Horizontal Azimuth", -180.0, 180.0, 30.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("concha_cavity_depth", "Anatomical Concha Cavity Depth", 5.0, 25.0, 14.0, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pinna_notch_frequency", "Primary Pinna Spectral Notch", 4000.0, 12000.0, 7800.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("torso_shoulder_reflection", "Shoulder Reflection Delay Offset", 0.1, 2.5, 0.8, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("head_shadow_dispersion", "Spherical Head Acoustic Shadowing", 0.0, 1.0, 0.75, "damp", (34, 197, 94)))
        ),
        "AmbisonicThirdOrderPlanarSoundfieldDecoder" => Box::new(
            GenericDspNodeUi::new("AmbisonicThirdOrderPlanarSoundfieldDecoder", "Ambisonic 3rd-Order Planar Soundfield Decoder", DspNodeCategory::SpatialSurround)
                .with_param(DspParamDescriptor::new_linear("ambisonic_order_limit", "Active Ambisonic Decomposition Order", 1.0, 3.0, 3.0, "ord", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_re_energy_weighting", "Max-rE Acoustic Energy Beamforming", 0.0, 1.0, 0.85, "ratio", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("distance_compensation_m", "Listener-to-Speaker Radius", 0.5, 10.0, 2.2, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_shelf_cutoff", "Dual-Band Shelf Crossover Freq", 200.0, 2000.0, 700.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("binaural_decoding_matrix", "Decoded Loudspeaker Count", 4.0, 16.0, 8.0, "spk", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spatial_blur_width", "Diffuse Soundfield Spread Angle", 0.0, 90.0, 12.0, "deg", (34, 197, 94)))
        ),
        _ => return None,
    };
    Some(node)
}
