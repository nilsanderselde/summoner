// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use crate::dsp_node_ui::types::*;
use crate::dsp_node_ui::{DspNodeUi, GenericDspNodeUi};

pub(in crate::dsp_node_ui) fn create_node_ui(
    target_name: &str,
) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "OscSine" => Box::new(
            GenericDspNodeUi::new("OscSine", "Pure Sine Wave Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("freq", "Frequency", 20.0, 20000.0, 440.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("phase", "Phase Offset", 0.0, 360.0, 0.0, "deg", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("gain", "Output Gain", 0.0, 1.0, 0.8, "%", (0, 229, 255)))
        ),
        "OscSaw" => Box::new(
            GenericDspNodeUi::new("OscSaw", "Band-limited Sawtooth Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("freq", "Frequency", 20.0, 20000.0, 440.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("phase", "Phase Offset", 0.0, 360.0, 0.0, "deg", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("gain", "Output Gain", 0.0, 1.0, 0.8, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_int("bandlimit", "Bandlimit Order", 1, 8, 4, "", (153, 102, 255)))
        ),
        "OscPulse" => Box::new(
            GenericDspNodeUi::new("OscPulse", "Pulse Width Modulation Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("freq", "Frequency", 20.0, 20000.0, 440.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("pulse_width", "Pulse Width", 0.01, 0.99, 0.5, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("pwm_rate", "PWM LFO Rate", 0.1, 20.0, 1.0, "Hz", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("gain", "Output Gain", 0.0, 1.0, 0.8, "%", (0, 229, 255)))
        ),
        "OscTriangle" => Box::new(
            GenericDspNodeUi::new("OscTriangle", "Anti-aliased Triangle Generator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("freq", "Frequency", 20.0, 20000.0, 440.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("symmetry", "Symmetry Ramp", 0.01, 0.99, 0.5, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("gain", "Output Gain", 0.0, 1.0, 0.8, "%", (0, 229, 255)))
        ),
        "OscWavetable" => Box::new(
            GenericDspNodeUi::new("OscWavetable", "SIMD Wavetable Morphing Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("freq", "Frequency", 20.0, 20000.0, 440.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("morph_pos", "Morph Position", 0.0, 1.0, 0.0, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_enum("table", "Table Bank", vec!["Basic Shapes".into(), "Harmonics".into(), "Formants".into(), "Metallic".into()], 0, (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("gain", "Output Gain", 0.0, 1.0, 0.8, "%", (0, 229, 255)))
        ),
        "SimdPolyWavetableOscillator" => Box::new(
            GenericDspNodeUi::new("SimdPolyWavetableOscillator", "AVX2/NEON Polyphonic Wavetable Voice Bank", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("morph_pos", "Morph Position", 0.0, 1.0, 0.0, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("unison_detune", "Unison Detune", 0.0, 50.0, 8.0, "cents", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_int("unison_voices", "Voice Count", 1, 16, 4, "voices", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("sub_osc_gain", "Sub Osc Level", 0.0, 1.0, 0.3, "%", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("stereo_spread", "Stereo Spread", 0.0, 1.0, 0.7, "%", (0, 184, 217)))
        ),
        "GranularSynthNode" => Box::new(
            GenericDspNodeUi::new("GranularSynthNode", "Cloud Granular Audio Streamer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("density", "Grain Density", 1.0, 100.0, 25.0, "grains/s", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("spray", "Position Spray", 0.0, 1.0, 0.15, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("pitch_ratio", "Pitch Ratio", 0.25, 4.0, 1.0, "x", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("grain_size", "Grain Size", 0.01, 0.5, 0.06, "s", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("reverse_prob", "Reverse Probability", 0.0, 1.0, 0.0, "%", (255, 61, 113)))
        ),
        "PlasmaArcSynthesizer" => Box::new(
            GenericDspNodeUi::new("PlasmaArcSynthesizer", "High-Voltage Plasma Arc Audio Generator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("arc_voltage", "Arc Voltage", 100.0, 5000.0, 1500.0, "V", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("plasma_density", "Plasma Density", 0.1, 1.0, 0.65, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("ionization", "Ionization Rate", 10.0, 500.0, 120.0, "kHz", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("hiss_level", "Sub-thermal Hiss", 0.0, 1.0, 0.1, "%", (180, 195, 215)))
        ),
        "NoiseGen" => Box::new(
            GenericDspNodeUi::new("NoiseGen", "Multi-Color Spectral Noise Generator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_enum("noise_type", "Noise Color", vec!["White".into(), "Pink (1/f)".into(), "Brownian".into(), "Blue".into()], 0, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_log("cutoff", "Filter Cutoff", 20.0, 20000.0, 12000.0, "Hz", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("gain", "Output Gain", 0.0, 1.0, 0.5, "%", (0, 230, 118)))
        ),
        "PluckSynth" => Box::new(
            GenericDspNodeUi::new("PluckSynth", "Karplus-Strong Plucked String Synthesis Core", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("damping", "String Damping Cutoff", 100.0, 10000.0, 3500.0, "Hz", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("tension", "Feedback Loop Tension", 0.5, 0.999, 0.98, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("decay", "Exciter Burst Decay", 0.001, 0.1, 0.015, "s", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("brightness", "Noise Exciter Brightness", 0.0, 1.0, 0.7, "%", (0, 230, 118)))
        ),
        "FmOperatorPair" => Box::new(
            GenericDspNodeUi::new("FmOperatorPair", "2-Operator Phase Modulation FM Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("carrier_freq", "Carrier Frequency", 20.0, 20000.0, 440.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("mod_ratio", "Modulator Ratio", 0.25, 16.0, 2.0, "x", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("fm_depth", "FM Modulation Depth", 0.0, 10.0, 2.0, "idx", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_log("mod_decay", "Modulator Env Decay", 10.0, 2000.0, 300.0, "ms", (0, 230, 118)))
        ),
        "AnalogDrumVoice" => Box::new(
            GenericDspNodeUi::new("AnalogDrumVoice", "808/909 Style Analog Synthesized Drum Voice", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("tune", "Fundamental Pitch", 30.0, 500.0, 60.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_log("decay", "Amp Envelope Decay", 10.0, 1500.0, 250.0, "ms", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("snap", "Click / Pitch Snap", 0.0, 1.0, 0.5, "%", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("punch", "Transient Punch", 0.0, 1.0, 0.7, "%", (0, 230, 118)))
        ),
        "QuantumStateVectorOscillator" => Box::new(
            GenericDspNodeUi::new("QuantumStateVectorOscillator", "Qubit Phase Superposition & Hadamard Gate Synth", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("freq", "Superposition Frequency", 20.0, 20000.0, 440.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("phase_alpha", "Qubit Alpha Phase", 0.0, 360.0, 45.0, "deg", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("phase_beta", "Qubit Beta Phase", 0.0, 360.0, 45.0, "deg", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("hadamard_mix", "Hadamard Transformation", 0.0, 1.0, 0.5, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("pauli_x", "Pauli-X State Flip", false, (255, 61, 113)))
        ),
        "QuantumHarmonicOscillatorVoice" => Box::new(
            GenericDspNodeUi::new("QuantumHarmonicOscillatorVoice", "Quantum Harmonic Oscillator Voice Bank", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_int("energy_level", "Quantum State Level (n)", 0, 10, 2, "n", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("wavefunction_sigma", "Wavefunction Spatial Width", 0.1, 5.0, 1.2, "sigma", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("potential_well", "Harmonic Well Depth", 0.1, 10.0, 4.0, "eV", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("output_gain", "Voice Output Gain", 0.0, 1.0, 0.85, "%", (0, 230, 118)))
        ),
        "NavierStokesFluidNode" => Box::new(
            GenericDspNodeUi::new("NavierStokesFluidNode", "Navier-Stokes 3D Acoustic Fluid Dynamics", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("sound_speed", "Fluid Sound Speed", 100.0, 2000.0, 343.0, "m/s", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("viscosity", "Kinematic Viscosity", 0.001, 1.0, 0.05, "", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("pressure_damping", "Poisson Pressure Damping", 0.9, 0.999, 0.995, "", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_int("grid_res", "3D Lattice Grid Size", 2, 8, 4, "cube", (0, 230, 118)))
        ),
        "MolecularVibrationResonator" => Box::new(
            GenericDspNodeUi::new("MolecularVibrationResonator", "Molecular Vibration Resonator Crystalline Lattice", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("fundamental_hz", "Lattice Base Frequency", 20.0, 10000.0, 520.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("resonance", "Modal Resonance Q", 0.1, 0.99, 0.85, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_enum("lattice_type", "Crystalline Lattice", vec!["Quartz (SiO2)".into(), "Diamond (Carbon)".into(), "Graphene 2D".into(), "Silicon Carbide".into()], 0, (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("thermal_damping", "Thermal Damping Loss", 0.0, 1.0, 0.15, "%", (0, 230, 118)))
        ),
        "ClosedLoopNeuroFeedbackOscillator" => Box::new(
            GenericDspNodeUi::new("ClosedLoopNeuroFeedbackOscillator", "Closed-Loop Neuro-Feedback Relaxation Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("target_alpha_hz", "Target Alpha Frequency", 7.0, 14.0, 10.5, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("feedback_gain", "Neuro-Feedback Loop Gain", 0.0, 1.0, 0.7, "%", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("relaxation_depth", "Entrainment Depth", 0.0, 1.0, 0.65, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_log("binaural_carrier", "Binaural Carrier Center", 100.0, 500.0, 216.0, "Hz", (153, 102, 255)))
        ),
        "BrainwaveEntrainmentBinauralBeat" => Box::new(
            GenericDspNodeUi::new("BrainwaveEntrainmentBinauralBeat", "Brainwave Entrainment Binaural Beat Generator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("carrier_freq_hz", "Binaural Carrier Pitch", 50.0, 800.0, 250.0, "Hz", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("beat_freq_hz", "Differential Beat Freq", 0.5, 30.0, 7.83, "Hz", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("entrainment_depth", "Modulation Amplitude", 0.0, 1.0, 0.8, "%", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_bool("isochronic_pulse", "Isochronic Pulse Mode", false, (153, 102, 255)))
        ),
        "SubharmonicSynthNode" => Box::new(
            GenericDspNodeUi::new("SubharmonicSynthNode", "Subharmonic Multi-Octave Sub Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("sub1_oct_gain", "Sub-1 Octave (-12st)", 0.0, 1.0, 0.8, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("sub2_oct_gain", "Sub-2 Octave (-24st)", 0.0, 1.0, 0.5, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_log("lowpass_cutoff", "Sub Lowpass Corner", 40.0, 400.0, 120.0, "Hz", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("drive", "Asymmetric Drive", 1.0, 5.0, 1.5, "x", (255, 61, 113)))
        ),
        "NeuroFeedbackOscillator" => Box::new(
            GenericDspNodeUi::new("NeuroFeedbackOscillator", "Closed-Loop Neuro-Feedback Relaxation Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_log("base_freq", "Base Carrier Frequency", 20.0, 2000.0, 432.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cents_offset", "Neuro Tuning Shift", -100.0, 100.0, 0.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("alpha_target", "Alpha Coherence Target", 8.0, 14.0, 10.5, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("feedback_depth", "Biofeedback Depth", 0.0, 1.0, 0.65, "%", (239, 68, 68)))
        ),
        "SpectrogramSoundGenerator" => Box::new(
            GenericDspNodeUi::new("SpectrogramSoundGenerator", "Visual Spectrogram Image-to-Audio Synthesizer HUD", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("playback_speed", "Spectrogram Image Playback Scan Speed", 0.1, 10.0, 1.0, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("frequency_range_mode", "Audio Frequency Mapping Spectrum Range", vec!["Full Audible (20Hz-20kHz)".into(), "Musical (55Hz-7kHz)".into(), "Sub-Bass (20Hz-250Hz)".into(), "Vocal Formant (200Hz-4kHz)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dynamic_contrast", "Visual Pixel Intensity Dynamic Contrast", 0.5, 4.0, 1.5, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("harmonic_quantization", "Frequency Bin Scale Quantization", vec!["Continuous Microtonal".into(), "12-EDO Chromatic".into(), "19-EDO Extended".into(), "31-EDO Just".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_image_spread", "Stereo Spatial Panorama Distribution", 0.0, 100.0, 50.0, "%", (34, 197, 94)))
        ),
        "SimdPolyVoice" => Box::new(
            GenericDspNodeUi::new("SimdPolyVoice", "SIMD Parallel Vectorized Synthesizer Voice Cell", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("note", "MIDI Key Note Number", 0.0, 127.0, 60.0, "midi", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("frequency", "Fundamental Pitch Frequency", 10.0, 20000.0, 261.63, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("velocity", "Key Strike Dynamic Velocity", 0.0, 127.0, 100.0, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("env_level", "Instantaneous Envelope Amplitude", 0.0, 1.0, 0.8, "amp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("active", "SIMD Voice Allocation Gate", true, (34, 197, 94)))
        ),
        "NoiseType" => Box::new(
            GenericDspNodeUi::new("NoiseType", "Zero-Allocation Multi-Color Noise Generator Core", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("noise_spectral_color", "Pseudo-Random Noise Spectral Distribution", 0.0, 2.0, 1.0, "color", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("output_level_db", "Master Noise Generation Level", -60.0, 12.0, -12.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("highpass_rumble_filter_hz", "Sub-Bass Highpass Rumble Cutoff", 5.0, 500.0, 20.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_decorrelation_width", "Stereo Phase Decorrelation Spread", 0.0, 2.0, 1.0, "width", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("entropy_seed_randomness", "PRNG Initial Entropy Seed Offset", 1.0, 100.0, 42.0, "seed", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_anti_aliased_bandlimited_noise", "Band-Limited Anti-Aliased PRNG Evaluation", true, (14, 165, 233)))
        ),
        "SubHarmonicBassSynthesizer" => Box::new(
            GenericDspNodeUi::new("SubHarmonicBassSynthesizer", "Waveform Sub-Octave Generator & Psychoacoustic Fundamental Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("sub_octave_interval", "Sub-Harmonic Pitch Interval", 0.0, 3.0, 0.0, "int", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sub_blend_level_db", "Sub-Harmonic Volume Level", -36.0, 6.0, -6.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("harmonic_saturation_drive", "Harmonic Saturation Drive", 0.0, 1.0, 0.25, "drive", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lowpass_cutoff_frequency_hz", "Sub-Bass Lowpass Filter Cutoff", 40.0, 180.0, 90.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tracking_sensitivity_threshold", "Pitch Tracking Sensitivity", 0.05, 0.8, 0.2, "sens", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("dynamic_envelope_following", "Dynamic Envelope Following", true, (14, 165, 233)))
        ),
        "WavetablePhaseDistortionOsc" => Box::new(
            GenericDspNodeUi::new("WavetablePhaseDistortionOsc", "Hybrid Wavetable & Resonant Phase Distortion Synthesizer Engine", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("wavetable_position_index", "Wavetable Scan Position Frame", 0.0, 64.0, 0.0, "pos", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("phase_distortion_intensity", "Phase Distortion Transfer Intensity", 0.0, 1.0, 0.5, "pd", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pd_resonant_window_form", "Resonant Window Envelope Shape", 0.0, 3.0, 0.0, "shape", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sub_oscillator_wave_mix", "Sub-Oscillator Blend Level", 0.0, 1.0, 0.25, "mix", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("hard_sync_frequency_ratio", "Slave Hard Sync Pitch Ratio", 1.0, 8.0, 1.0, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("anti_aliasing_simd_oversample", "Polyphase Anti-Aliasing Oversampling", true, (14, 165, 233)))
        ),
        "FranklinGlassArmonica" => Box::new(
            GenericDspNodeUi::new("FranklinGlassArmonica", "37-Bowl Franklin Glass Armonica Physical Acoustic Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("spindle_rotation_speed_rad_s", "Spindle Rotational Speed", 0.0, 20.0, 6.28, "rad/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("finger_rubbing_pressure_n", "Finger Rubbing Contact Pressure", 0.01, 5.0, 0.85, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("quartz_material_preset", "Quartz Formulation Profile", 0.0, 4.0, 0.0, "preset", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("water_mass_loading_ratio", "Hydro-Acoustic Water Mass Loading", 0.0, 1.0, 0.15, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("doublet_beating_shimmer_hz", "Thin-Shell Doublet Beating Shimmer", 0.0, 10.0, 1.8, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("mahogany_chassis_coupling", "Resonant Mahogany Chassis Coupling", 0.0, 1.0, 0.6, "ratio", (14, 165, 233)))
        ),
        "FrenchHurdyGurdy" => Box::new(
            GenericDspNodeUi::new("FrenchHurdyGurdy", "French Vielle à Roue Hurdy-Gurdy Physical Synthesizer", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wheel_crank_speed_rpm", "Rosined Wheel Cranking Speed", 20.0, 240.0, 110.0, "RPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wheel_rosin_friction_grip", "Rosin Stick-Slip Friction Grip", 0.1, 1.0, 0.72, "grip", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("trompette_buzz_dog_level", "Trompette Buzzing Dog Level", 0.0, 1.0, 0.55, "gain", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("coup_de_poignet_accent", "Coup de Poignet Wrist Accent Impulses", 0.0, 2.0, 0.3, "burst", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("drone_bourdon_mix", "Drone Bourdon Strings Acoustic Mix", 0.0, 1.0, 0.45, "mix", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_tarab_resonance", "Sympathetic Strings Resonant Coupling", 0.0, 1.0, 0.35, "res", (14, 165, 233)))
        ),
        "BilinearAirReedJet" => Box::new(
            GenericDspNodeUi::new("BilinearAirReedJet", "Non-Linear Flue Air-Reed Jet Excitation Generator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("blowing_jet_velocity_m_s", "Flue Air-Jet Stream Velocity", 5.0, 80.0, 24.0, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jet_to_labium_distance_mm", "Windway to Labium Edge Distance", 2.0, 20.0, 7.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("labium_edge_splitting_offset", "Jet-to-Labium Transverse Alignment", -1.0, 1.0, 0.05, "offset", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vortex_shedding_turbulence", "Labium Vortex Shedding Turbulence", 0.0, 1.0, 0.22, "turb", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("jet_drive_polynomial_order", "Nonlinear Jet Saturation Curve", 0.0, 2.0, 0.0, "order", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("feedback_bore_pressure_coupling", "Acoustic Bore Feedback Pressure", 0.1, 2.0, 1.0, "gain", (14, 165, 233)))
        ),
        "ModalIdiophoneResonator" => Box::new(
            GenericDspNodeUi::new("ModalIdiophoneResonator", "Undercut Tuned Idiophone Bar & Resonator Tube Bank", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("idiophone_bar_material", "Resonant Bar Material & Hardness", 0.0, 3.0, 0.0, "mat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("undercut_tuning_profile", "Undercut Arch Modal Tuning Ratio", 0.0, 3.0, 1.0, "tuning", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("resonator_tube_coupling", "Tubular Air Resonator Coupling", 0.0, 1.0, 0.75, "gain", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tube_q_tuning_sharpness", "Resonator Tube Q Sharpness", 5.0, 60.0, 24.0, "Q", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("strike_mallet_hardness", "Mallet Yarn/Rubber Strike Hardness", 0.1, 1.0, 0.45, "hard", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("vibraphone_tremolo_fan_speed_hz", "Vibraphone Tremolo Butterfly Fan Speed", 0.0, 8.0, 0.0, "Hz", (14, 165, 233)))
        ),
        "TineResonatorPickup" => Box::new(
            GenericDspNodeUi::new("TineResonatorPickup", "Asymmetric Tine-Tonebar Electro-Acoustic Pickup Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tine_to_pickup_gap_mm", "Tine Tip to Pickup Air Gap", 0.5, 10.0, 2.2, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pickup_vertical_alignment", "Pickup Neutral Axis Vertical Offset", -1.0, 1.0, 0.25, "align", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tonebar_mass_ratio", "Tonebar to Tine Mass Ratio", 5.0, 50.0, 22.0, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("neoprene_hammer_tip_hardness", "Neoprene Rubber Hammer Tip Grade", 0.0, 3.0, 1.0, "grade", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pickup_coil_inductance_h", "Electromagnetic Coil Inductance", 0.5, 5.0, 1.8, "H", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("magnetic_reluctance_distortion", "Magnetic Reluctance Bark Overdrive", 0.0, 1.0, 0.4, "drive", (14, 165, 233)))
        ),
        "PercussionMembrane2D" => Box::new(
            GenericDspNodeUi::new("PercussionMembrane2D", "2D Circular Bessel Drumhead Membrane & Air-Loaded Cavity", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("membrane_skin_material", "Drumhead Membrane Skin Material", 0.0, 3.0, 0.0, "skin", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("membrane_tuning_tension_n_m", "Radial Tension Lug Tuning Force", 500.0, 8000.0, 2400.0, "N/m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("kettle_air_cavity_depth_cm", "Enclosed Shell Air Cavity Depth", 5.0, 80.0, 32.0, "cm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("strike_radial_impact_point", "Drumstick Radial Impact Position", 0.0, 0.95, 0.65, "radius", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rimshot_hoop_impact_mix", "Rimshot Hoop Strike Transient Mix", 0.0, 1.0, 0.0, "mix", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("bottom_resonant_head_coupling", "Resonant Bottom Head & Snare Coupling", 0.0, 1.0, 0.7, "ratio", (14, 165, 233)))
        ),
        "WaveguideBrassMouthpiece" => Box::new(
            GenericDspNodeUi::new("WaveguideBrassMouthpiece", "Lip-Reed Waveguide Brass Acoustic Mouthpiece Exciter", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mouthpiece_cup_profile", "Brass Mouthpiece Cup Profile", 0.0, 3.0, 1.0, "cup", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lip_reed_equilibrium_bias", "Lip Embouchure Equilibrium Opening", 0.05, 0.8, 0.28, "bias", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("player_mouth_blowing_pressure_kpa", "Mouth Blowing Air Pressure", 0.5, 15.0, 4.2, "kPa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lip_mass_resonance_hz", "Lip Tissue Mechanical Resonance", 80.0, 1200.0, 349.23, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lip_reed_q_factor", "Lip Tissue Mechanical Q Factor", 2.0, 20.0, 6.5, "Q", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("bernoulli_flow_nonlinearity", "Bernoulli Hydrodynamic Closing Force", 0.1, 1.0, 0.75, "coeff", (14, 165, 233)))
        ),
        "GlottalPulseGenerator" => Box::new(
            GenericDspNodeUi::new("GlottalPulseGenerator", "Liljencrants-Fant (LF) Glottal Flow Acoustic Voice Source", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("open_quotient_oq", "Vocal Fold Open Quotient (OQ)", 0.3, 0.9, 0.58, "OQ", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("return_phase_abruptness_rg", "Closure Abruptness Return Phase", 0.005, 0.2, 0.04, "Ta", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("speed_quotient_opening_asymmetry", "Opening/Closing Speed Quotient", 1.0, 3.5, 2.2, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_jitter_percent", "Fundamental Frequency Jitter", 0.0, 5.0, 0.45, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("amplitude_shimmer_db", "Cycle Amplitude Shimmer Perturbation", 0.0, 2.0, 0.15, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("glottal_aspiration_breath_mix", "Transglottal Aspiration Breath Mix", 0.0, 1.0, 0.08, "mix", (14, 165, 233)))
        ),
        "ElectroAcousticResonator" => Box::new(
            GenericDspNodeUi::new("ElectroAcousticResonator", "Electromagnetic Pickup Feedback & Transducer Plate Resonator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("drive_current_ma", "Transducer Excitation Drive Current", 1.0, 500.0, 85.0, "mA", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plate_resonance_damping", "Sheet Metal Plate Viscous Loss", 0.01, 1.0, 0.22, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("magnetic_airgap_mm", "Pickup Reluctance Magnetic Air Gap", 0.2, 10.0, 2.0, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("feedback_pickup_mix", "Regenerative Magnetic Feedback Mix", 0.0, 1.5, 0.4, "mix", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transducer_saturation_ratio", "Core Magnetic Hysteresis Saturation", 0.0, 1.0, 0.35, "sat", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("subharmonic_hysteresis_flux", "Subharmonic Magnetostriction Flux", 0.0, 1.0, 0.15, "flux", (14, 165, 233)))
        ),
        "MorphologicalWaveTerrainOsc" => Box::new(
            GenericDspNodeUi::new("MorphologicalWaveTerrainOsc", "Dual-Axis Non-Euclidean 3D Wave Terrain Surface Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("terrain_surface_topology", "Mathematical Terrain Surface Function", 0.0, 4.0, 0.0, "topo", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("orbit_frequency_x_hz", "Trajectory Orbit X Frequency", 10.0, 2000.0, 110.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("orbit_frequency_y_hz", "Trajectory Orbit Y Frequency", 10.0, 2000.0, 165.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("orbit_radius_eccentricity", "Orbital Elliptic Eccentricity", 0.1, 5.0, 1.2, "ecc", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("terrain_depth_elevation", "Terrain Surface Peak Elevation", 0.1, 3.0, 1.0, "gain", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("chaotic_trajectory_drift", "Chaotic Orbit Precession Drift", 0.0, 1.0, 0.25, "drift", (14, 165, 233)))
        ),
        "AcousticSoundboardResonator" => Box::new(
            GenericDspNodeUi::new("AcousticSoundboardResonator", "Orthotropic Spruce Soundboard Finite-Element Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wood_grain_anisotropy_ratio", "Spruce Grain Acoustic Anisotropy", 1.5, 6.0, 3.8, "ratio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("soundboard_surface_area_m2", "Soundboard Total Radiating Area", 0.2, 4.0, 1.6, "m^2", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("rib_stiffening_factor", "Perpendicular Rib Reinforcement", 0.1, 2.0, 0.85, "stiff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bridge_mechanical_impedance", "Bridge Mechanical Load Impedance", 10.0, 500.0, 120.0, "kg/s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fundamental_plate_mode_hz", "Lowest Plate Eigenmode Resonance", 30.0, 300.0, 78.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("radiation_efficiency_loss", "High-Frequency Radiation Damping", 0.01, 0.8, 0.18, "loss", (14, 165, 233)))
        ),
        "VectorWaveSynthesisEngine" => Box::new(
            GenericDspNodeUi::new("VectorWaveSynthesisEngine", "Four-Quadrant 2D Planar Vector Wavetable Synthesis Engine", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("vector_position_x", "Vector Joystick X Position", -1.0, 1.0, 0.0, "X", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vector_position_y", "Vector Joystick Y Position", -1.0, 1.0, 0.0, "Y", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("quadrant_a_wavetable", "Quadrant A Wavetable (Top-Left)", 0.0, 3.0, 0.0, "table", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("quadrant_b_wavetable", "Quadrant B Wavetable (Top-Right)", 0.0, 3.0, 1.0, "table", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("quadrant_c_wavetable", "Quadrant C Wavetable (Bottom-Left)", 0.0, 3.0, 2.0, "table", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("vector_orbit_rate_hz", "Automated Vector Orbit LFO Rate", 0.0, 10.0, 0.5, "Hz", (14, 165, 233)))
        ),
        "QuantumSuperpositionOscillator" => Box::new(
            GenericDspNodeUi::new("QuantumSuperpositionOscillator", "Qubit Wavefunction Superposition & Entanglement Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("qubit_theta_angle_rad", "Bloch Sphere Superposition Polar Angle", 0.0, 3.14159, 1.57, "rad", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("qubit_phi_phase_rad", "Bloch Sphere Azimuthal Phase Angle", 0.0, 6.28318, 0.0, "rad", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("collapse_rate_hz", "Wavefunction Measurement Collapse Rate", 1.0, 2000.0, 440.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("entanglement_coupling", "Inter-Qubit Bell State Entanglement Depth", 0.0, 1.0, 0.65, "ent", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("decoherence_noise_db", "Quantum Environmental Decoherence Entropy", -60.0, 0.0, -36.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("hadamard_gate_probability", "Continuous Hadamard Transformation Spread", 0.0, 1.0, 0.5, "%", (14, 165, 233)))
        ),
        "NeuromorphicSpikingOscillator" => Box::new(
            GenericDspNodeUi::new("NeuromorphicSpikingOscillator", "Biomimetic Leaky Integrate-and-Fire Spiking Neural Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("membrane_threshold_mv", "Soma Action Potential Threshold", -60.0, -30.0, -50.0, "mV", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("leak_conductance_ns", "Membrane Leaky Conductance", 1.0, 50.0, 10.0, "nS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("synaptic_current_na", "Injected Synaptic Drive Current", 0.0, 10.0, 2.5, "nA", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("refractory_period_ms", "Post-Spike Absolute Refractory Time", 0.5, 10.0, 2.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spike_pulse_width_us", "Action Potential Spike Duration", 50.0, 1000.0, 250.0, "us", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("synaptic_noise_std_dev", "Membrane Voltage Thermal Noise Jitter", 0.0, 5.0, 0.8, "mV", (14, 165, 233)))
        ),
        "SubharmonicBassSynthesizerEngine" => Box::new(
            GenericDspNodeUi::new("SubharmonicBassSynthesizerEngine", "Phase-Locked Dual-Octave Subharmonic Bass Generator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("sub_octave_1_mix_db", "Subharmonic -1 Octave Synthesis Level", -36.0, 12.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sub_octave_2_mix_db", "Subharmonic -2 Octave Deep Bass Level", -36.0, 12.0, -6.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sub_tracking_crossover_hz", "Pitch Tracking Frequency Cutoff", 40.0, 250.0, 90.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("phase_lock_offset_deg", "Subharmonic Phase Lock Alignment", -180.0, 180.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("saturation_drive_sub", "Subharmonic Upper Harmonic Saturation", 0.0, 1.0, 0.35, "sat", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("direct_dry_sub_crossover_cut", "Highpass Filter Weak Dry Bass", true, (14, 165, 233)))
        ),
        "PolyphonicGranularCloudSynthesizer" => Box::new(
            GenericDspNodeUi::new("PolyphonicGranularCloudSynthesizer", "Polyphonic Asynchronous Granular Cloud Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("grain_density_grains_per_sec", "Asynchronous Grain Cloud Density", 1.0, 500.0, 65.0, "gr/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("grain_duration_ms", "Individual Grain Window Duration", 5.0, 1000.0, 85.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stochastic_pitch_jitter_semitones", "Grain Pitch Randomization Variance", 0.0, 24.0, 0.0, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stereo_spatial_dispersion", "Stereo Panorama Cloud Width", 0.0, 1.0, 0.7, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("grain_envelope_shape", "Grain Windowing Envelope Mode", 0.0, 3.0, 0.0, "shape", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("freeze_buffer_playback", "Freeze Audio Buffer Grain Loop", false, (14, 165, 233)))
        ),
        "PlasmaArcSonificationSynthesizer" => Box::new(
            GenericDspNodeUi::new("PlasmaArcSonificationSynthesizer", "Singing High-Voltage Plasma Arc Acoustic Spark Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("arc_breakdown_voltage_kv", "Dielectric Spark Breakdown Voltage", 1.0, 50.0, 15.0, "kV", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plasma_channel_current_ma", "Conduction Channel Arc Current", 1.0, 200.0, 35.0, "mA", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spark_gap_distance_mm", "Electrode Spark Gap Distance", 0.5, 30.0, 8.0, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("ionization_thermal_inertia_us", "Thermal Plasma Relaxation Inertia", 1.0, 500.0, 45.0, "us", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("corona_discharge_crackle_ratio", "Corona Discharge Stochastic Hiss", 0.0, 1.0, 0.15, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_high_frequency_spark_singing", "High-Frequency Ultrasonic PWM Singing", true, (14, 165, 233)))
        ),
        "SupercriticalFluidPhaseNoise" => Box::new(
            GenericDspNodeUi::new("SupercriticalFluidPhaseNoise", "Supercritical CO2 Phase-Transition Cavitation Noise Generator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("critical_point_temperature_k", "Fluid Thermodynamic Temperature", 250.0, 450.0, 304.13, "K", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("critical_pressure_megapascal", "Fluid Thermodynamic Static Pressure", 5.0, 20.0, 7.38, "MPa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("opalescence_density_fluctuation", "Critical Opalescence Density Fluctuation", 0.0, 1.0, 0.55, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cavitation_bubble_collapse_rate", "Micro-Cavitation Bubble Collapse Rate", 10.0, 5000.0, 420.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spectral_entropy_color_slope", "Noise Power Spectral Entropy Slope", -6.0, 6.0, -1.5, "dB/oct", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_critical_opalescence_resonance", "Critical Point Divergence Resonance", true, (14, 165, 233)))
        ),
        "GravitationalWaveBinaryChirp" => Box::new(
            GenericDspNodeUi::new("GravitationalWaveBinaryChirp", "Compact Binary Inspiral Quadrupole Gravitational Wave Chirp Synth", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("primary_component_mass_solar", "Primary Component Mass (Solar Masses)", 1.4, 100.0, 36.0, "M_sun", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("secondary_component_mass_solar", "Secondary Component Mass (Solar Masses)", 1.4, 100.0, 29.0, "M_sun", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("inspiral_starting_frequency_hz", "Inspiral Horizon Starting Frequency", 15.0, 200.0, 32.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("orbital_eccentricity_ratio", "Keplerian Orbital Eccentricity", 0.0, 0.8, 0.05, "e", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("ringdown_quasinormal_damping_q", "Post-Merger Ringdown Q-Factor", 1.0, 50.0, 12.0, "Q", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_spin_precession_polarization", "Orbital Plane Spin Precession Modulation", true, (14, 165, 233)))
        ),
        "CasimirQuantumVacuumNoise" => Box::new(
            GenericDspNodeUi::new("CasimirQuantumVacuumNoise", "Quantum Electrodynamic Vacuum Fluctuation & Casimir Force Noise", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("plate_separation_distance_nm", "Conductive Plate Gap Separation", 5.0, 500.0, 45.0, "nm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("quantum_vacuum_field_intensity", "Zero-Point Vacuum Field Intensity", 0.01, 2.0, 0.85, "E_0", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("thermal_blackbody_correction_k", "Thermal Photon Correction Temperature", 0.0, 500.0, 77.0, "K", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("finite_conductivity_skin_depth", "Boundary Plate Metal Skin Depth", 0.1, 50.0, 12.0, "nm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dynamic_casimir_photon_production", "Dynamical Casimir Real Photon Generation", 0.0, 1.0, 0.18, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_sub_kelvin_ground_state", "Pure Zero-Kelvin Quantum Ground State", true, (14, 165, 233)))
        ),
        "ThermonuclearFusionResonator" => Box::new(
            GenericDspNodeUi::new("ThermonuclearFusionResonator", "Tokamak Magnetic Confinement Fusion Plasma Resonance Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("toroidal_magnetic_field_tesla", "Toroidal Confinement Magnetic Field", 1.0, 15.0, 5.3, "T", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plasma_core_temperature_kev", "Core Plasma Kinetic Temperature", 1.0, 50.0, 15.0, "keV", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("ion_cyclotron_resonance_harmonic", "Ion Cyclotron Gyro-Frequency Harmonic", 1.0, 16.0, 3.0, "harm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("neoclassical_tearing_mode_drift", "Magnetic Island Tearing Mode Drift", 0.1, 20.0, 4.2, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("plasma_current_megaamperes", "Poloidal Ohmic Heating Plasma Current", 0.5, 20.0, 7.5, "MA", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_h_mode_edge_transport_barrier", "High-Confinement H-Mode Edge Barrier", true, (14, 165, 233)))
        ),
        "QuantumAnnealingOptimizerSynth" => Box::new(
            GenericDspNodeUi::new("QuantumAnnealingOptimizerSynth", "Quantum Annealing Energy Minimization Landscape Audio Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("annealing_schedule_time_ms", "Annealing Schedule Cooling Duration", 10.0, 5000.0, 250.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transverse_field_strength", "Transverse Magnetic Tunneling Field", 0.01, 10.0, 1.5, "T", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spin_glass_qubit_count", "Ising Spin Glass Qubit Dimensions", 4.0, 64.0, 16.0, "qubits", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("thermal_fluctuation_noise", "Thermal Bath Quantum Decoherence", 0.0, 1.0, 0.15, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("ground_state_convergence_ratio", "Ground State Convergence Factor", 0.1, 1.0, 0.85, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_quantum_tunneling_transitions", "Enable Non-Local Quantum Tunneling", true, (14, 165, 233)))
        ),
        "RiemannSurfaceComplexOscillator" => Box::new(
            GenericDspNodeUi::new("RiemannSurfaceComplexOscillator", "Conformal Mapping Multi-Sheeted Riemann Surface Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("branch_point_order_n", "Riemann Branch Point Order (n)", 1.0, 8.0, 2.0, "sheets", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("conformal_pole_offset_real", "Complex Pole Real Axis Offset", -2.0, 2.0, 0.25, "Re", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("conformal_pole_offset_imag", "Complex Pole Imaginary Offset", -2.0, 2.0, 0.75, "Im", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spiral_winding_number", "Surface Winding Angular Number", 1.0, 12.0, 3.0, "turns", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("analytic_continuation_drift", "Analytic Continuation Drift Rate", 0.0, 1.0, 0.2, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_biholomorphic_mapping", "Biholomorphic Invariant Normalization", true, (14, 165, 233)))
        ),
        "BicubicInterpolatedWavetableMorph" => Box::new(
            GenericDspNodeUi::new("BicubicInterpolatedWavetableMorph", "2D Grid Bicubic Spline Continuous Wavetable Morpher", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("wavetable_grid_coord_x", "Wavetable Terrain X-Axis Morpher", 0.0, 1.0, 0.0, "X", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wavetable_grid_coord_y", "Wavetable Terrain Y-Axis Morpher", 0.0, 1.0, 0.0, "Y", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_anti_aliasing_guard", "Band-Limited Harmonic Cutoff Margin", 0.5, 1.0, 0.95, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spline_tension_parameter", "Bicubic Spline Curve Tension", 0.0, 1.0, 0.5, "tau", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sub_harmonic_foundation_level", "Sub-Harmonic Foundation Sine Reinforce", 0.0, 1.0, 0.25, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_continuous_gradient_rotation", "Continuous Autonomous Terrain Rotation", false, (14, 165, 233)))
        ),
        "ChaoticChuaCircuitOscillator" => Box::new(
            GenericDspNodeUi::new("ChaoticChuaCircuitOscillator", "Chua Circuit Double-Scroll Strange Attractor Generator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("chua_resistor_conductance_g", "Chua Resistor Conductance (G)", 0.1, 2.0, 0.7, "mS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("inner_capacitance_c1_nf", "Primary Tank Capacitance (C1)", 1.0, 50.0, 10.0, "nF", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("outer_capacitance_c2_nf", "Coupled Tank Capacitance (C2)", 10.0, 500.0, 100.0, "nF", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("chua_diode_break_slope_ga", "Inner Piecewise Diode Slope (Ga)", -1.5, -0.1, -0.75, "slope", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chua_diode_outer_slope_gb", "Outer Piecewise Diode Slope (Gb)", -0.8, 0.5, -0.41, "slope", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_double_scroll_attractor_lock", "Enforce Chaotic Double-Scroll Regime", true, (14, 165, 233)))
        ),
        "SubwooferHarmonicSynthesizer" => Box::new(
            GenericDspNodeUi::new("SubwooferHarmonicSynthesizer", "Infrasonic Sub-Harmonic Waveform Extender & Chest-Thump Synth", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("sub_octave_1_mix_level_db", "Sub-Octave -1 Octave Synthesis Level", -40.0, 6.0, -3.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sub_octave_2_infrasonic_level_db", "Sub-Octave -2 Infrasonic Rumble Level", -40.0, 6.0, -12.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pitch_tracking_lock_speed_ms", "Zero-Crossing Pitch Tracking Response", 1.0, 50.0, 6.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("harmonic_saturation_overtones_db", "Sub-Bass Upper Harmonic Saturation", 0.0, 24.0, 6.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sub_bass_lowpass_cutoff_hz", "Infrasonic Sub-Bass Lowpass Filter", 30.0, 160.0, 85.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_monophonic_bass_phase_alignment", "Monophonic Center Phase-Locking", true, (14, 165, 233)))
        ),
        "InfrasonicSubBassExciter" => Box::new(
            GenericDspNodeUi::new("InfrasonicSubBassExciter", "Infrasonic Pitch-Locked Sub-Bass Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("sub_frequency_floor_hz", "Sub-Bass Lower Infrasonic Floor", 20.0, 80.0, 35.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("infrasonic_output_level_db", "Infrasonic Sub Waveform Output Gain", -36.0, 6.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pitch_tracking_latency_ms", "Fundamental Pitch Lock Speed", 2.0, 40.0, 8.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("harmonics_drive_saturation_db", "Audible Overtones Harmonic Saturation", 0.0, 18.0, 4.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dynamic_envelope_follow_speed_ms", "Dynamics Envelope Follower Response", 5.0, 200.0, 30.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_phase_lock_to_source", "Cycle-Accurate Center Phase-Locking", true, (14, 165, 233)))
        ),
        "PsychoacousticFundamentalSynthesizer" => Box::new(
            GenericDspNodeUi::new("PsychoacousticFundamentalSynthesizer", "Psychoacoustic Missing Fundamental Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("target_virtual_sub_frequency_hz", "Target Sub-Bass Virtual Fundamental", 30.0, 100.0, 45.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("harmonic_series_order_count", "Generated Harmonic Series Multiplier", 2.0, 8.0, 4.0, "harm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("harmonic_amplitude_decay_slope_db", "Harmonic Series Attenuation Slope", -12.0, -1.0, -4.5, "dB/oct", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sub_fundamental_cut_steepness_db", "Original Inaudible Sub Attenuation", 0.0, 48.0, 18.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sidechain_crossover_frequency_hz", "Sub-Bass Detection Crossover", 50.0, 250.0, 90.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_odd_harmonic_interlock", "Odd/Even Harmonic Dynamic Interlock", true, (14, 165, 233)))
        ),
        "GaussianStochasticGrainSynthesizer" => Box::new(
            GenericDspNodeUi::new("GaussianStochasticGrainSynthesizer", "Gaussian Stochastic Granular Cloud Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("grain_emission_density_hz", "Average Grain Cloud Generation Rate", 2.0, 300.0, 65.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("center_frequency_pitch_hz", "Gaussian Pitch Distribution Center", 40.0, 4000.0, 440.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("frequency_variance_spread_semitones", "Pitch Gaussian Spread Standard Deviation", 0.0, 24.0, 3.5, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("grain_duration_mean_ms", "Mean Grain Envelope Window Duration", 5.0, 500.0, 45.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spatial_binaural_spread_angle_deg", "Stereo Cloud Azimuth Angular Scatter", 0.0, 180.0, 90.0, "deg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_quasi_synchronous_bursts", "Rhythmic Synchronous Burst Mode", false, (14, 165, 233)))
        ),
        "HyperdimensionalQuaternionOscillator" => Box::new(
            GenericDspNodeUi::new("HyperdimensionalQuaternionOscillator", "4D Quaternion Rotation Waveform Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("quaternion_rotation_speed_hz", "4D Rotor Frequency Speed", 0.1, 2000.0, 110.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stereographic_projection_pole", "Hyperspherical Projection Focal Pole", -2.0, 2.0, 1.0, "coord", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("quaternion_rotor_axis_tilt", "Euler-Rodrigues Axis Nutation", 0.0, 360.0, 45.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spinor_phase_warp_curvature", "Spinor Trajectory Phase Curvature", 0.0, 1.0, 0.25, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("hypersurface_symmetry_folding", "4D Manifold Symmetry Fold Count", 1.0, 8.0, 2.0, "folds", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_symplectic_energy_conservation", "Symplectic Integrator Phase Lock", true, (14, 165, 233)))
        ),
        "SubharmonicBassReinforcementExciter" => Box::new(
            GenericDspNodeUi::new("SubharmonicBassReinforcementExciter", "Sub-Harmonic Resonant Bass Reinforcement", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("sub_octave_blend_gain_db", "Sub-Harmonic Output Blend Level", -30.0, 12.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sub_tracking_lowpass_cutoff_hz", "Pitch Tracker Input Low-Pass Cutoff", 40.0, 250.0, 110.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("envelope_attack_snap_ms", "Dynamic Envelope Attack Tracking Time", 0.5, 50.0, 4.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sub_waveform_saturation_drive", "Sub Waveform Harmonic Distortion Drive", 0.0, 18.0, 3.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("phase_alignment_offset_deg", "Sub-To-Dry Phase Alignment Offset", -180.0, 180.0, 0.0, "deg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_infrasonic_highpass_guard", "18Hz Infrasonic Subwoofer High-Pass Guard", true, (14, 165, 233)))
        ),
        "PolyphonicPulsarCloudSynthesizer" => Box::new(
            GenericDspNodeUi::new("PolyphonicPulsarCloudSynthesizer", "Polyphonic Pulsar Cloud Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("pulsar_emission_rate_hz", "Pulsar Train Emission Rate", 1.0, 500.0, 80.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pulsaret_duty_cycle_ratio", "Pulsaret Duty Cycle Formant Width", 0.01, 1.0, 0.25, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("formant_masking_frequency_hz", "Formant Envelope Center Frequency", 100.0, 10000.0, 1800.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pulsar_burst_jitter_ms", "Stochastic Pulsar Interval Jitter", 0.0, 100.0, 15.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_pulsar_dispersion_width", "Stereo Soundstage Aperture Width", 0.0, 1.0, 0.8, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_pulsaret_envelope_windowing", "Hann Window Envelope Smoothing", true, (14, 165, 233)))
        ),
        "StochasticChaoticJitterSynthesizer" => Box::new(
            GenericDspNodeUi::new("StochasticChaoticJitterSynthesizer", "Stochastic Chaotic Jitter Frequency Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("oscillator_fundamental_pitch_hz", "Oscillator Carrier Pitch Frequency", 20.0, 8000.0, 220.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("brownian_jitter_frequency_deviation_cents", "Brownian Motion Pitch Jitter Deviation", 0.0, 50.0, 8.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("fractal_hurst_exponent", "Fractal Drift Hurst Exponent (0.1-0.9)", 0.1, 0.9, 0.7, "H", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("thermal_amplitude_noise_db", "Thermal Shot Noise Floor Modulation", -90.0, -20.0, -54.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("oscillator_waveform_morph", "Waveform Morph (Sine -> Tri -> Saw -> Square)", 0.0, 3.0, 2.0, "wave", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_anti_aliased_polyblep", "PolyBLEP Band-Limited Edge Correction", true, (14, 165, 233)))
        ),
        "CavitationBubbleCollapseExciter" => Box::new(
            GenericDspNodeUi::new("CavitationBubbleCollapseExciter", "Sonoluminescent Cavitation Bubble Collapse Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("ambient_liquid_static_pressure_bar", "Liquid Static Ambient Pressure", 0.5, 50.0, 1.01, "bar", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("acoustic_driving_amplitude_kpa", "Ultrasonic Drive Acoustic Amplitude", 10.0, 500.0, 135.0, "kPa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bubble_equilibrium_radius_microns", "Bubble Equilibrium Radius", 1.0, 100.0, 5.0, "um", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("liquid_surface_tension_dyn_cm", "Fluid Solvent Surface Tension", 10.0, 80.0, 72.8, "dyn/cm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bubble_collapse_implosion_gain_db", "Cavitation Implosion Transient Output", -48.0, 24.0, 0.0, "dB", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_polytropic_gas_compression", "Polytropic Gas Heating & Plasma Luminescence", true, (34, 197, 94)))
        ),
        "MicrotonalHarmonicLatticeOscillator" => Box::new(
            GenericDspNodeUi::new("MicrotonalHarmonicLatticeOscillator", "Multi-Dimensional Just Intonation Harmonic Lattice", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("lattice_base_tuning_frequency_hz", "Lattice Master Root Pitch", 100.0, 880.0, 216.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("prime_limit_harmonic_expansion", "Prime Factor Harmonic Horizon (3-19)", 3.0, 19.0, 7.0, "limit", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("syntonic_comma_drift_depth_cents", "Syntonic Comma Microtonal Offset", -50.0, 50.0, 0.0, "cents", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("overtone_spectral_richness", "Harmonic Series Falloff Exponent", 0.1, 2.0, 1.0, "exp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chordal_voice_spread_count", "Active Microtonal Voices Count", 1.0, 16.0, 6.0, "voices", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_pythagorean_wolf_correction", "Pythagorean Wolf Fifth Correction", true, (34, 197, 94)))
        ),
        "PsychoacousticBarkScaleSubBassSynthesizer" => Box::new(
            GenericDspNodeUi::new("PsychoacousticBarkScaleSubBassSynthesizer", "Bark Critical-Band Sub-Bass Psychoacoustic Generator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("target_perceived_fundamental_hz", "Virtual Perceived Sub-Bass Pitch", 25.0, 120.0, 42.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bark_critical_band_spacing", "Harmonic Critical-Band Spacing Ratio", 1.0, 3.0, 1.35, "bark", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("harmonic_odd_even_color_blend", "Odd vs Even Overtone Distribution", -1.0, 1.0, -0.2, "color", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sub_harmonic_mix_level_db", "Direct Pure Sub Sine Injection", -60.0, 0.0, -12.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("psychoacoustic_overtone_saturation_db", "Virtual Harmonic Drive Amplification", 0.0, 24.0, 8.0, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_speaker_highpass_protection", "Speaker Excursion Protection High-Pass", true, (34, 197, 94)))
        ),
        "ChaoticStrangeAttractorSynthesizer" => Box::new(
            GenericDspNodeUi::new("ChaoticStrangeAttractorSynthesizer", "Lorenz & Rössler Strange Attractor Audio Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("attractor_fundamental_frequency_hz", "Chaotic Orbit Integration Rate", 10.0, 4000.0, 165.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("prandtl_parameter_sigma", "Lorenz Sigma Prandtl Number", 1.0, 30.0, 10.0, "sigma", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rayleigh_parameter_rho", "Lorenz Rho Rayleigh Number", 5.0, 60.0, 28.0, "rho", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("geometric_parameter_beta", "Lorenz Beta Geometric Damping", 0.5, 5.0, 2.667, "beta", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("trajectory_nonlinearity_drive", "Attractor Orbit Non-Linearity Drive", 0.1, 5.0, 1.2, "drive", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_chua_double_scroll_mode", "Chua Double-Scroll Attractor Mode", false, (34, 197, 94)))
        ),
        "DynamicSubharmonicResonanceExciter" => Box::new(
            GenericDspNodeUi::new("DynamicSubharmonicResonanceExciter", "Adaptive Frequency-Division Subharmonic Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("sub_octave_division_ratio", "Frequency Division Sub Ratio (1:2, 1:3)", 1.0, 4.0, 2.0, "div", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("envelope_tracking_attack_ms", "Subharmonic Attack Tracking Speed", 0.1, 50.0, 3.5, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("envelope_tracking_release_ms", "Subharmonic Release Tail Time", 10.0, 500.0, 85.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("sub_saturation_harmonics_db", "Sub Overtone Saturation Drive", 0.0, 30.0, 9.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("highpass_phase_align_deg", "Sub-Bass Phase Alignment Offset", -180.0, 180.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_octave_fundamental_blend", "Clean Fundamental Reinforcement Blend", true, (34, 197, 94)))
        ),
        "AsynchronousGranularWavetableOscillator" => Box::new(
            GenericDspNodeUi::new("AsynchronousGranularWavetableOscillator", "Granular Morphing Wavetable Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("wavetable_position_scan_speed", "Wavetable Frame Position Index", 0.0, 64.0, 16.5, "frame", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("grain_window_overlap_factor", "Granular Cloud Overlap Density", 1.0, 16.0, 4.0, "grains", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("spectral_wave_morph_index", "Nonlinear Spectral Table Morphing", 0.0, 1.0, 0.45, "morph", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("grain_pitch_micro_detune_cents", "Inter-Grain Detune Jitter Spread", 0.0, 100.0, 18.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("formant_center_frequency_hz", "Formant Filter Center Frequency", 100.0, 8000.0, 1200.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_window_sync_to_table_cycle", "Pitch-Synchronous Grain Windowing", true, (34, 197, 94)))
        ),
        "AdditiveHyperbolicPartialSynthesizer" => Box::new(
            GenericDspNodeUi::new("AdditiveHyperbolicPartialSynthesizer", "Hyperbolic Phase Additive Partial Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("spectral_centroid_tilt_slope", "Spectral Centroid Slope Tilt", -24.0, 12.0, -6.0, "dB/oct", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hyperbolic_phase_warp_factor", "Hyperbolic Phase Warp Modulation", 0.0, 2.0, 0.45, "warp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("odd_even_harmonic_balance", "Odd vs Even Harmonic Energy Balance", -1.0, 1.0, 0.15, "bal", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("partial_inharmonicity_stiffness", "String Inharmonicity Dispersion", 0.0, 0.1, 0.003, "B", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("dynamic_envelope_decay_damping", "High Partial Damping Rate", 0.1, 10.0, 2.2, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_polyblep_anti_aliasing", "Spectral Boundary Anti-Aliasing Clamp", true, (34, 197, 94)))
        ),
        "PhaseDistortionResonantCasioOscillator" => Box::new(
            GenericDspNodeUi::new("PhaseDistortionResonantCasioOscillator", "Phase Distortion Resonant Waveform Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("phase_distortion_amount_index", "Phase Distortion Modulation Index", 0.0, 1.0, 0.65, "mod", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonant_waveform_shape_type", "PD Resonant Waveform Algorithm", 0.0, 7.0, 1.0, "type", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("simulated_resonance_frequency_hz", "Simulated Filter Peak Resonance", 50.0, 12000.0, 1600.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("amplitude_window_decay_rate", "Envelope Window Decay Damping", 0.1, 10.0, 2.5, "damp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("sub_oscillator_detune_cents", "Second Line Phase Detuning Offset", 0.0, 50.0, 8.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_octave_ring_multiplication", "Ring Modulation Between PD Lines", false, (34, 197, 94)))
        ),
        "FractalIteratedFunctionNoiseSynthesizer" => Box::new(
            GenericDspNodeUi::new("FractalIteratedFunctionNoiseSynthesizer", "Iterated Function System (IFS) Fractal Noise Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("fractal_dimension_hausdorff", "Hausdorff Self-Similarity Dimension", 1.0, 2.0, 1.45, "dim", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("affine_contraction_factor", "IFS Transformation Contraction Ratio", 0.1, 0.99, 0.68, "scale", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("attractor_rotation_angle_deg", "Phase Space Affine Rotation", 0.0, 360.0, 72.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stochastic_perturbation_entropy", "Brownian Perturbation Jitter", 0.0, 1.0, 0.22, "chaos", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("bandpass_formant_tracking_hz", "Fractal Resonance Focus Center", 50.0, 12000.0, 680.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_deterministic_seed_lock", "Deterministic PRNG Playback Seed", false, (99, 102, 241)))
        ),
        "SubharmonicBassSynthesizerSubGenerator" => Box::new(
            GenericDspNodeUi::new("SubharmonicBassSynthesizerSubGenerator", "Subharmonic Sub-Octave Bass Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("sub_octave_blend_gain_db", "Subharmonic Level Blend Gain", -48.0, 6.0, -3.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sub_divider_octave_selector", "Sub-Octave Division Ratio (1 or 2 oct)", 1.0, 2.0, 1.0, "oct", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sub_harmonic_drive_saturation", "Low-End Soft Saturation Warmth", 0.0, 1.0, 0.35, "drive", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("pitch_tracking_lowpass_corner_hz", "Fundamental Pitch Tracker Lowpass Cutoff", 40.0, 300.0, 110.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sub_decay_damping_time_ms", "Sub-Bass Sustain Decay Smoothing", 10.0, 1000.0, 180.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_phase_alignment_lock", "Transient Phase Alignment Lock", true, (34, 197, 94)))
        ),
        "SuperformulaChaoticGeometryOscillator" => Box::new(
            GenericDspNodeUi::new("SuperformulaChaoticGeometryOscillator", "Gielis Superformula 3D Geometric Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("rotational_symmetry_m_lobes", "Rotational Symmetry Order (M Lobes)", 1.0, 24.0, 5.0, "lobes", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("superformula_exponent_n1", "Radial Curvature Shape Exponent (N1)", 0.1, 10.0, 1.2, "n1", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("superformula_exponent_n2", "Asymmetry Harmonic Exponent (N2)", 0.1, 10.0, 2.5, "n2", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("superformula_exponent_n3", "Quadrant Balance Exponent (N3)", 0.1, 10.0, 2.5, "n3", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("orbit_angular_velocity_rad_sec", "Phase Trajectory Orbital Rotation Rate", 0.0, 50.0, 3.14, "rad/s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_bandlimited_supersampling", "PolyBLEP Antialiased Oversampling", true, (34, 197, 94)))
        ),
        "AdditivePartialsResonatorBankOscillator" => Box::new(
            GenericDspNodeUi::new("AdditivePartialsResonatorBankOscillator", "128-Partial Spectral Inharmonic Resonator Bank", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("harmonic_inharmonicity_stiffness", "Inharmonic Dispersion Stiffness Factor", 0.0, 0.05, 0.0018, "stiff", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("spectral_tilt_slope_db_per_oct", "Spectral Partials Amplitude Roll-off Slope", -24.0, 0.0, -6.0, "dB/oct", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("odd_to_even_partial_ratio", "Odd vs Even Partials Amplitude Ratio", 0.0, 1.0, 0.5, "ratio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("partial_decay_time_damping_scale", "High-Frequency Partial Decay Time Damping", 0.1, 5.0, 1.0, "damp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("spectral_comb_notch_spread", "Spectral Formant Comb Notch Spacing", 0.0, 1.0, 0.35, "comb", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_simd_avx2_vectorized_evaluation", "AVX2 SIMD Vectorized Batch Evaluation", true, (34, 197, 94)))
        ),
        "RelativisticDopplerChaoticWaveformOscillator" => Box::new(
            GenericDspNodeUi::new("RelativisticDopplerChaoticWaveformOscillator", "Relativistic Spacetime Lorentz Waveform Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("relativistic_velocity_beta_c", "Velocity Ratio Relative to Speed of Light (v/c)", 0.0, 0.99, 0.45, "beta", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("lorentz_strange_attractor_prandtl", "Chaotic Prandtl Number Convection Parameter", 1.0, 30.0, 10.0, "sigma", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chaotic_rayleigh_instability_param", "Rayleigh Instability Strange Attractor Driving", 10.0, 60.0, 28.0, "rho", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase_space_orbital_radius", "Chaotic Phase Space Orbital Radius", 0.1, 5.0, 1.2, "rad", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("polyblep_subsample_smoothing", "Anti-Aliased PolyBLEP Waveform Smoothing", 0.0, 1.0, 0.85, "smooth", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_relativistic_headlight_beaming", "Relativistic Beam Forward Intensity Modulation", true, (34, 197, 94)))
        ),
        "FractionalPuckettGranularCloudOscillator" => Box::new(
            GenericDspNodeUi::new("FractionalPuckettGranularCloudOscillator", "Fractional Brownian Granular Particle Cloud Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("fractional_hurst_exponent_h", "Fractional Brownian Motion Hurst Exponent (H)", 0.05, 0.95, 0.62, "H", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("grain_emission_density_per_sec", "Granular Particle Emission Rate", 5.0, 500.0, 85.0, "grains/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("grain_window_gaussian_sigma_ms", "Gaussian Grain Window Half-Width", 2.0, 150.0, 25.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spectral_fractal_tilt_db_per_oct", "Fractal 1/f^alpha Spectral Slope", -18.0, 0.0, -4.5, "dB/oct", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("stochastic_pitch_dispersion_cents", "Granular Cloud Random Pitch Scatter", 0.0, 600.0, 45.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_quantum_shot_noise_burst", "Micro-Acoustic Quantum Shot Noise Bursts", true, (34, 197, 94)))
        ),
        "FractionalChaosDuffingOscillator" => Box::new(
            GenericDspNodeUi::new("FractionalChaosDuffingOscillator", "Fractional Duffing Double-Well Chaotic Waveform Generator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("cubic_nonlinearity_stiffness_beta", "Duffing Cubic Potential Well Nonlinearity (Beta)", 0.1, 10.0, 2.4, "beta", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("periodic_driving_force_gamma", "Sinusoidal External Driving Force Amplitude (Gamma)", 0.0, 5.0, 1.65, "amp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("fractional_damping_order_alpha", "Fractional Riemann-Liouville Damping Order (Alpha)", 0.1, 1.9, 0.85, "order", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("driving_frequency_omega_hz", "Periodic Driving Frequency (Omega)", 10.0, 2000.0, 128.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("phase_plane_orbit_cross_feedback", "Attractor Phase-Plane Position Velocity Cross-Mod", 0.0, 1.0, 0.35, "fdbk", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_polyblep_bifurcation_antialias", "PolyBLEP Sub-Sample Chaotic Attractor Anti-Aliasing", true, (34, 197, 94)))
        ),
        "SuperformulaStochasticMorphOscillator" => Box::new(
            GenericDspNodeUi::new("SuperformulaStochasticMorphOscillator", "Gielis 3D Superformula Stochastic Morphing Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("superformula_symmetry_rotations_m", "Rotational Radial Symmetry Index (m)", 1.0, 24.0, 6.0, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("radial_pinching_exponent_n1", "Superformula Radial Pinching Exponent (n1)", 0.1, 20.0, 2.2, "n1", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lobed_contour_asymmetry_n2_n3", "Quadrant Exponent Curvature Ratio (n2/n3)", 0.2, 5.0, 1.0, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stochastic_morph_orbit_speed_hz", "Chaotic Morphing Orbital Trajectory Speed", 0.02, 20.0, 0.45, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("wavetable_subsample_oversample_ratio", "Sub-Sample Sinc Kernel Oversampling Depth", 1.0, 8.0, 4.0, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_golden_ratio_phi_modulation", "Fibonacci Golden Ratio Phi Harmonics Lock", true, (34, 197, 94)))
        ),
        "CoupledChaoticVanDerPolNonlinearOscillator" => Box::new(
            GenericDspNodeUi::new("CoupledChaoticVanDerPolNonlinearOscillator", "Coupled Van der Pol Limit-Cycle Chaotic Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("base_oscillation_frequency_hz", "Master Oscillator Fundamental Limit-Cycle Frequency", 10.0, 2000.0, 110.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("nonlinear_damping_epsilon", "Van der Pol Nonlinear Damping Factor (Epsilon)", 0.01, 10.0, 1.8, "eps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cross_coupling_conductance_k", "Inter-Oscillator Mutual Coupling Conductance", 0.0, 5.0, 0.85, "coup", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("frequency_ratio_detuning", "Secondary Oscillator Detune Frequency Ratio", 0.5, 3.0, 1.333, "ratio", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("phase_space_limit_cycle_tilt", "Phase-Space Orbit Asymmetry Skew", -1.0, 1.0, 0.0, "skew", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_bifurcation_sync_reset", "Hard Phase Sync Reset on Transient Impulse", false, (34, 197, 94)))
        ),
        "GranularStochasticPoissonTextureSynthesizer" => Box::new(
            GenericDspNodeUi::new("GranularStochasticPoissonTextureSynthesizer", "Poisson Stochastic Asynchronous Granular Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("grain_density_poisson_rate_hz", "Poisson Mean Grain Emission Rate", 1.0, 1000.0, 120.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("grain_duration_length_ms", "Individual Audio Grain Duration Length", 2.0, 250.0, 35.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stochastic_pitch_scatter_semitones", "Grain Pitch Random Distribution Jitter", 0.0, 24.0, 3.5, "st", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("grain_envelope_window_morph", "Grain Envelope Window Shape Morphing", 0.0, 1.0, 0.5, "morph", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("stereo_spatial_cloud_spread", "Panoramic Stereo Cloud Position Scattering", 0.0, 1.0, 0.85, "spread", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_reverse_grain_probability", "Reverse Grain Playback Direction Probability", false, (34, 197, 94)))
        ),
        "HyperchaoticLorentzAttractorSynthesizer" => Box::new(
            GenericDspNodeUi::new("HyperchaoticLorentzAttractorSynthesizer", "4D Hyperchaotic Lorenz Strange Attractor Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("lorentz_prandtl_sigma", "Lorenz Prandtl Fluid Parameter (Sigma)", 1.0, 30.0, 10.0, "sigma", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lorentz_rayleigh_rho", "Lorenz Rayleigh Convection Parameter (Rho)", 5.0, 60.0, 28.0, "rho", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hyperchaotic_dimension_w_gain", "4th Hyperchaotic Dimension (w) Feedback", 0.0, 5.0, 1.8, "w", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("phase_space_integration_speed_hz", "Phase Space Trajectory Speed", 20.0, 4000.0, 220.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("attractor_butterfly_wing_bias", "Dual-Lobe Butterfly Symmetry Bias", -1.0, 1.0, 0.0, "bias", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_runaway_boundary_limiting", "Phase Space Elastic Boundary Clamping", true, (34, 197, 94)))
        ),
        "AdditiveMorphingInharmonicBellGenerator" => Box::new(
            GenericDspNodeUi::new("AdditiveMorphingInharmonicBellGenerator", "64-Partial Additive Inharmonic Bell Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("fundamental_strike_pitch_hz", "Bell Fundamental Strike Pitch (Hum Tone)", 30.0, 1200.0, 261.6, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("inharmonic_dispersion_morph", "Inharmonic Partial Distribution (Chime to Gong)", 0.5, 3.5, 1.85, "disp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_damping_rate", "High-Order Partial Decay Damping Rate", 0.1, 10.0, 2.5, "damp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("strike_transient_brightness", "Mallet Impact Noise & Upper Partial Burst", 0.0, 1.0, 0.65, "bright", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hum_tone_sustain_seconds", "Fundamental Hum Tone Free Decay Time", 0.5, 30.0, 8.0, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_clapper_double_strike", "Clapper Double-Strike Re-excitation", false, (34, 197, 94)))
        ),
        "NonlinearCoupledVanDerPolChaosSynthesizer" => Box::new(
            GenericDspNodeUi::new("NonlinearCoupledVanDerPolChaosSynthesizer", "Nonlinear Coupled Van der Pol Chaotic Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("oscillator1_natural_frequency_hz", "Master Oscillator 1 Natural Frequency", 20.0, 2000.0, 110.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("oscillator2_natural_frequency_hz", "Slave Oscillator 2 Natural Frequency", 20.0, 2000.0, 165.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("nonlinearity_parameter_mu", "Nonlinear Damping Coefficient (Mu)", 0.1, 10.0, 2.5, "mu", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mutual_coupling_strength_k", "Mutual Oscillator Cross-Coupling (k)", 0.0, 5.0, 1.2, "k", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("phase_state_variable_mix", "Position (x) vs Velocity (dx/dt) Mix", 0.0, 1.0, 0.5, "mix", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_subharmonic_period_doubling", "Bifurcation Subharmonic Period Doubling", true, (34, 197, 94)))
        ),
        "AdditiveSpectralInharmonicPartialsSynthesizer" => Box::new(
            GenericDspNodeUi::new("AdditiveSpectralInharmonicPartialsSynthesizer", "128-Partial Additive Inharmonic Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("partial_count", "Active Additive Sinusoid Count", 8.0, 128.0, 64.0, "parts", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("inharmonic_stretch_power", "Inharmonic Overtone Frequency Stretch Power", 0.5, 3.0, 1.0, "exp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_tilt_slope_db_oct", "Harmonic Roll-Off Slope Across Spectrum", -18.0, 0.0, -6.0, "dB/oct", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_partial_decay_acceleration", "High-Partial Decay Damping Acceleration", 0.5, 5.0, 2.2, "accel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("initial_phase_randomization_deg", "Initial Sinusoid Phase Randomization", 0.0, 360.0, 180.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_odd_even_partial_comb_balance", "Even Partial Attenuation (Hollow Square)", false, (34, 197, 94)))
        ),
        "NonlinearDoublePendulumChaosSynthesizer" => Box::new(
            GenericDspNodeUi::new("NonlinearDoublePendulumChaosSynthesizer", "Nonlinear Double Pendulum Chaos Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("pendulum_mass_ratio", "Pendulum Arm Mass Ratio", 0.1, 10.0, 1.5, "ratio", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("rod_length_ratio", "Rod Arm Length Ratio", 0.1, 5.0, 1.0, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("gravity_energy", "Gravitational Acceleration", 0.1, 50.0, 9.81, "m/s2", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("friction_damping", "Joint Bearing Friction Loss", 0.0, 0.5, 0.02, "fric", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("chaos_orbit_mod", "Orbit Audio Projection Depth", 0.0, 1.0, 0.70, "depth", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("frequency_warp", "Base Oscillator Fundamental", 20.0, 4000.0, 220.0, "Hz", (34, 197, 94)))
        ),
        "WavetableFormantGranularHybridOscillator" => Box::new(
            GenericDspNodeUi::new("WavetableFormantGranularHybridOscillator", "Wavetable Formant Granular Hybrid Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("wavetable_pos", "Wavetable Frame Scanning Position", 0.0, 1.0, 0.25, "pos", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("grain_size", "Granular Formant Window Length", 5.0, 250.0, 40.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("grain_density", "Grains Per Audio Cycle", 1.0, 64.0, 16.0, "grains", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("formant_shift", "Formant Center Transposition", -24.0, 24.0, 0.0, "semi", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spray_jitter", "Granular Stochastic Jitter", 0.0, 1.0, 0.15, "jitter", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("sub_osc_level", "Sub-Octave Sine Reinforcement", 0.0, 1.0, 0.30, "gain", (34, 197, 94)))
        ),
        "NonlinearChuaCircuitAttractorSynthesizer" => Box::new(
            GenericDspNodeUi::new("NonlinearChuaCircuitAttractorSynthesizer", "Nonlinear Chua Circuit Attractor Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("inductance_l", "Resonant Inductor Value (L)", 0.1, 10.0, 1.42, "H", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("capacitance_c1", "State Variable Fast Capacitor (C1)", 1.0, 50.0, 10.0, "nF", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("capacitance_c2", "State Variable Slow Capacitor (C2)", 10.0, 500.0, 100.0, "nF", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("diode_slope_inner", "Chua Diode Inner Slope (Ga)", -2.0, 0.0, -0.75, "mS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("diode_slope_outer", "Chua Diode Outer Slope (Gb)", -1.0, 1.0, -0.41, "mS", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("base_clock_frequency", "Simulation Audio Clock Rate", 20.0, 5000.0, 261.6, "Hz", (34, 197, 94)))
        ),
        "AdditiveSpectralFormantHarmonicOscillator" => Box::new(
            GenericDspNodeUi::new("AdditiveSpectralFormantHarmonicOscillator", "Additive Spectral Formant Harmonic Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("fundamental_freq", "Oscillator Fundamental Pitch", 20.0, 4000.0, 220.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("partial_count", "Simultaneous Active Partials", 8.0, 64.0, 32.0, "partials", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("formant_vowel_focus", "Vowel Formant Profile Index", 0.0, 4.0, 1.0, "vowel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_tilt_db", "Spectral High Roll-Off Tilt", -18.0, 0.0, -6.0, "dB/oct", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("odd_even_harmonic_ratio", "Odd vs Even Partials Ratio", 0.0, 1.0, 0.50, "ratio", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("inharmonic_spectral_stretch", "Partials Inharmonicity Stretch", 0.9, 1.5, 1.0, "warp", (34, 197, 94)))
        ),
        "NonlinearRabinovichFabrikantChaosSynthesizer" => Box::new(
            GenericDspNodeUi::new("NonlinearRabinovichFabrikantChaosSynthesizer", "Rabinovich-Fabrikant Chaotic Attractor Synthesizer", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("chaos_parameter_alpha", "Dissipation Parameter (Alpha)", 0.01, 0.5, 0.14, "alpha", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("chaos_parameter_gamma", "Bifurcation Control (Gamma)", 0.05, 1.5, 0.28, "gamma", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("integration_time_step", "Runge-Kutta Step Frequency", 20.0, 2000.0, 220.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("orbital_radius_projection", "Strange Attractor Orbit Scale", 0.1, 5.0, 1.2, "rad", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("attractor_axis_blend", "X/Y/Z Coordinate Projection Mix", 0.0, 2.0, 0.5, "axis", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("subharmonic_fold_feedback", "Nonlinear Cross-Axis Feedback", 0.0, 1.0, 0.40, "fb", (34, 197, 94)))
        ),
        "AdditiveHarmonicSpectralMorphOscillator" => Box::new(
            GenericDspNodeUi::new("AdditiveHarmonicSpectralMorphOscillator", "Additive Harmonic Spectral Morph Oscillator", DspNodeCategory::Oscillator)
                .with_param(DspParamDescriptor::new_linear("base_fundamental_frequency", "Oscillator Fundamental Tuning", 20.0, 2000.0, 130.81, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spectral_tilt_rolloff", "Partial Harmonic Spectral Tilt", -24.0, 6.0, -6.0, "dB/oct", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("odd_even_harmonic_balance", "Odd vs Even Partial Ratio", -1.0, 1.0, 0.0, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("inharmonic_frequency_stretch", "Inharmonic Partials Frequency Stretch", 0.0, 1.0, 0.12, "stretch", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("formant_peak_center", "Resonant Spectral Formant Center", 200.0, 5000.0, 1200.0, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("active_partials_count", "Simultaneous Partials Density", 8.0, 64.0, 32.0, "pts", (34, 197, 94)))
        ),
        _ => return None,
    };
    Some(node)
}
