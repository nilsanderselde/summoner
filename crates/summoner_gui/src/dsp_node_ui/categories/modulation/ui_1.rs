// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "EnvADSR" => Box::new(
            GenericDspNodeUi::new("EnvADSR", "Exponential Multi-Stage ADSR Envelope", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_log("attack", "Attack Time", 0.5, 5000.0, 10.0, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_log("decay", "Decay Time", 1.0, 10000.0, 250.0, "ms", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("sustain", "Sustain Level", 0.0, 1.0, 0.7, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_log("release", "Release Time", 1.0, 10000.0, 400.0, "ms", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("curve", "Curve Curvature", 0.1, 5.0, 1.0, "exp", (255, 61, 113)))
        ),
        "OscLFO" => Box::new(
            GenericDspNodeUi::new("OscLFO", "Multi-Waveform Syncable LFO Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_log("rate", "LFO Frequency", 0.05, 50.0, 2.0, "Hz", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_enum("shape", "Waveform Shape", vec!["Sine".into(), "Triangle".into(), "Saw Up".into(), "Saw Down".into(), "Square".into(), "Sample & Hold".into()], 0, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("depth", "Modulation Depth", 0.0, 1.0, 0.8, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("phase", "Phase Offset", 0.0, 360.0, 0.0, "deg", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_bool("tempo_sync", "BPM Tempo Sync", false, (255, 61, 113)))
        ),
        "EnvelopeFollowerNode" => Box::new(
            GenericDspNodeUi::new("EnvelopeFollowerNode", "Real-Time Peak/RMS Sidechain Envelope Follower", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("attack_ms", "Attack Smoothing", 0.1, 200.0, 10.0, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("release_ms", "Release Smoothing", 5.0, 1000.0, 150.0, "ms", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("sensitivity", "Follower Sensitivity", 0.0, 1.0, 0.7, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_bool("peak_mode", "Peak (True) vs RMS (False)", false, (153, 102, 255)))
        ),
        "ModulationMatrix" => Box::new(
            GenericDspNodeUi::new("ModulationMatrix", "16x16 Modulation Cross-Routing Matrix", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("master_depth", "Master Matrix Scale", 0.0, 2.0, 1.0, "x", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("slew_rate", "Slew Limiter Smoothing", 0.0, 500.0, 5.0, "ms", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_bool("bipolar", "Bipolar Signal Range", true, (0, 230, 118)))
        ),
        "PitchShifterNode" => Box::new(
            GenericDspNodeUi::new("PitchShifterNode", "Real-time Granular Pitch & Formant Shifter", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("pitch_shift", "Pitch Shift", -24.0, 24.0, 0.0, "st", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("fine_tune", "Fine Detune", -100.0, 100.0, 0.0, "cents", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("formant_lock", "Preserve Formants", true, (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("window_ms", "Grain Window Size", 10.0, 200.0, 50.0, "ms", (0, 230, 118)))
        ),
        "AutoWahNode" => Box::new(
            GenericDspNodeUi::new("AutoWahNode", "Dynamic Envelope-Controlled Auto-Wah", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("sensitivity", "Envelope Sensitivity", 0.0, 1.0, 0.65, "%", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_log("sweep_range", "Wah Center Freq", 200.0, 6000.0, 2400.0, "Hz", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("attack_ms", "Attack Speed", 1.0, 200.0, 15.0, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("decay_ms", "Decay Speed", 10.0, 1000.0, 180.0, "ms", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("resonance", "Resonance Q", 1.0, 15.0, 4.5, "Q", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("dry_wet", "Dry / Wet Mix", 0.0, 1.0, 1.0, "%", (0, 229, 255)))
        ),
        "AutoTuneNode" => Box::new(
            GenericDspNodeUi::new("AutoTuneNode", "Real-time Microtonal Scale Quantizer & Pitch Corrector", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("target_scale", "Target Scale", vec!["Chromatic".into(), "Major".into(), "Natural Minor".into(), "Harmonic Minor".into(), "Pentatonic".into(), "Dorian".into()], 0, (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("speed_ms", "Retune Speed", 0.0, 200.0, 25.0, "ms", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("humanize", "Vocal Humanize", 0.0, 1.0, 0.3, "%", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("amount", "Correction Depth", 0.0, 1.0, 0.85, "%", (153, 102, 255)))
        ),
        "AutotuneNode" => Box::new(
            GenericDspNodeUi::new("AutotuneNode", "Vocal Scale Intonation & Pitch Quantizer", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("scale", "Scale Preset", vec!["Chromatic".into(), "Equal Temperament".into(), "Just Intonation".into(), "Pythagorean".into(), "Quarter Tone 24-EDO".into()], 0, (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("snap_speed", "Snap Transition Rate", 0.0, 100.0, 15.0, "ms", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("depth", "Quantize Amount", 0.0, 1.0, 0.9, "%", (0, 230, 118)))
        ),
        "VocalPitchFormantCorrectorNode" => Box::new(
            GenericDspNodeUi::new("VocalPitchFormantCorrectorNode", "Surgical Formant & Gender Vocal Pitch Shifter", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("pitch_shift", "Chromatic Pitch Shift", -12.0, 12.0, 0.0, "st", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("formant_shift", "Formant Throat Shift", -12.0, 12.0, 0.0, "st", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("gender_morph", "Gender Timbre Morph", -1.0, 1.0, 0.0, "", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("throat_model", "Throat Length Scale", 0.5, 2.0, 1.0, "x", (0, 230, 118)))
        ),
        "GlitchBufferNode" => Box::new(
            GenericDspNodeUi::new("GlitchBufferNode", "Stutter, Shuffle, & Reverse Glitch Buffer Matrix", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("slice_size", "Glitch Slice Window", 10.0, 500.0, 80.0, "ms", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("stutter_prob", "Stutter Probability", 0.0, 1.0, 0.3, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("reverse_prob", "Reverse Probability", 0.0, 1.0, 0.2, "%", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("pitch_drop", "Tape Stop Pitch Drop", 0.0, 1.0, 0.15, "%", (0, 230, 118)))
        ),
        "EffectChorus" => Box::new(
            GenericDspNodeUi::new("EffectChorus", "Multi-Voice BBD Stereo Chorus", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_log("rate", "Modulation Rate", 0.1, 10.0, 1.2, "Hz", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("depth", "Modulation Depth", 0.0, 1.0, 0.6, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_int("voices", "Chorus Voice Count", 2, 8, 4, "voices", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("mix", "Dry / Wet Mix", 0.0, 1.0, 0.5, "%", (0, 230, 118)))
        ),
        "EffectFlanger" => Box::new(
            GenericDspNodeUi::new("EffectFlanger", "Through-Zero Flanger & Comb Sweep", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_log("rate", "Sweep Rate", 0.05, 5.0, 0.4, "Hz", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("depth", "Flange Depth", 0.0, 1.0, 0.75, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("feedback", "Regeneration Feedback", -0.95, 0.95, 0.65, "%", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("mix", "Dry / Wet Mix", 0.0, 1.0, 0.5, "%", (0, 230, 118)))
        ),
        "EffectPhaser" => Box::new(
            GenericDspNodeUi::new("EffectPhaser", "Multi-Stage Allpass Phase Shifter", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_log("rate", "Phase Sweep Rate", 0.05, 10.0, 0.8, "Hz", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_enum("stages", "Allpass Stage Count", vec!["2 Stages".into(), "4 Stages".into(), "6 Stages".into(), "8 Stages".into(), "12 Stages".into()], 1, (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("feedback", "Phase Feedback", 0.0, 0.95, 0.5, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("mix", "Dry / Wet Mix", 0.0, 1.0, 0.5, "%", (0, 230, 118)))
        ),
        "RingModulator" => Box::new(
            GenericDspNodeUi::new("RingModulator", "Carrier Multiplier Ring Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_log("freq", "Carrier Frequency", 20.0, 5000.0, 320.0, "Hz", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_enum("waveform", "Carrier Waveform", vec!["Sine".into(), "Triangle".into(), "Square".into()], 0, (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("mix", "Dry / Wet Mix", 0.0, 1.0, 0.7, "%", (0, 230, 118)))
        ),
        "FrequencyShifter" => Box::new(
            GenericDspNodeUi::new("FrequencyShifter", "Single-Sideband Frequency Shifter", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("shift_hz", "Frequency Shift", -1000.0, 1000.0, 25.0, "Hz", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("feedback", "Feedback Loop", 0.0, 0.95, 0.0, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("mix", "Dry / Wet Mix", 0.0, 1.0, 0.6, "%", (0, 230, 118)))
        ),
        "ChaoticFractalAttractorModulator" => Box::new(
            GenericDspNodeUi::new("ChaoticFractalAttractorModulator", "Lorenz / Rossler Chaotic Strange Attractor LFO", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("attractor_type", "Attractor Topology", vec!["Lorenz Butterfly".into(), "Rossler Spiral".into(), "Chua Circuit".into(), "Clifford Torus".into()], 0, (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("sigma_rate", "Prandtl Sigma Rate", 1.0, 20.0, 10.0, "sigma", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("rho_chaos", "Rayleigh Chaos Rho", 5.0, 50.0, 28.0, "rho", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("modulation_depth", "Modulation Amplitude", 0.0, 1.0, 0.75, "%", (0, 230, 118)))
        ),
        "QuantumEntanglementModulationRouting" => Box::new(
            GenericDspNodeUi::new("QuantumEntanglementModulationRouting", "Quantum Entangled Bidirectional Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("bell_state", "Entangled Bell State", vec!["Phi+ Superposition".into(), "Phi- Phase Inverted".into(), "Psi+ Symmetric".into(), "Psi- Anti-Symmetric".into()], 0, (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("entanglement_fidelity", "Quantum State Fidelity", 0.5, 1.0, 0.95, "%", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("measurement_basis", "Measurement Angle", 0.0, 360.0, 45.0, "deg", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("routing_depth", "Entangled Cross-Route", 0.0, 1.0, 0.85, "%", (255, 171, 0)))
        ),
        "MhdPlasmaWaveModulator" => Box::new(
            GenericDspNodeUi::new("MhdPlasmaWaveModulator", "Magnetohydrodynamic Plasma Wave Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("alfven_speed_ms", "Alfvén Wave Speed", 50.0, 2000.0, 450.0, "m/s", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("plasma_beta", "Plasma Beta Factor", 0.01, 2.0, 0.4, "beta", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("magnetic_shear", "Magnetic Shear Angle", 0.0, 90.0, 15.0, "deg", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_log("wave_frequency_hz", "Modulation Carrier Freq", 0.1, 50.0, 4.5, "Hz", (0, 230, 118)))
        ),
        "BbdChorusNode" => Box::new(
            GenericDspNodeUi::new("BbdChorusNode", "Bucket-Brigade Analog Stereo Chorus Ensemble", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_int("bucket_stages", "BBD Delay Stages", 256, 4096, 1024, "stages", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("clock_rate_khz", "BBD Clock Rate", 10.0, 100.0, 45.0, "kHz", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("modulation_depth", "LFO Sweep Depth", 0.0, 1.0, 0.65, "%", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("stereo_spread", "Stereo Ensemble Width", 0.0, 1.0, 0.8, "%", (153, 102, 255)))
        ),
        "ThroughZeroFlangerNode" => Box::new(
            GenericDspNodeUi::new("ThroughZeroFlangerNode", "Tape-Style Through-Zero Flanger & Comb Phase", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("zero_crossing_ms", "Zero Cross Delay Point", 0.0, 10.0, 2.5, "ms", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("flange_rate_hz", "Sweep Rate", 0.05, 5.0, 0.35, "Hz", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("regen_feedback", "Regenerative Feedback", -0.98, 0.98, 0.7, "%", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_bool("phase_invert", "Phase Cancellation Invert", true, (153, 102, 255)))
        ),
        "TapeFlutterNode" => Box::new(
            GenericDspNodeUi::new("TapeFlutterNode", "Capstan Wow & Tape Flutter Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("wow_rate_hz", "Capstan Wow Speed", 0.2, 4.0, 1.2, "Hz", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("wow_depth", "Capstan Wow Depth", 0.0, 1.0, 0.25, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("flutter_rate_hz", "Scrape Flutter Speed", 5.0, 50.0, 18.0, "Hz", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("flutter_depth", "Scrape Flutter Depth", 0.0, 1.0, 0.15, "%", (255, 61, 113)))
        ),
        "GranularFreezeNode" => Box::new(
            GenericDspNodeUi::new("GranularFreezeNode", "Infinite Granular Audio Buffer Freeze Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_bool("freeze_active", "Buffer Freeze Locked", false, (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("grain_size_ms", "Grain Size Window", 10.0, 500.0, 80.0, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("grain_jitter", "Playback Random Jitter", 0.0, 1.0, 0.3, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("diffusion_mix", "Stereo Diffusion Blend", 0.0, 1.0, 0.65, "%", (153, 102, 255)))
        ),
        "GranularPitchShifter" => Box::new(
            GenericDspNodeUi::new("GranularPitchShifter", "Dual-Grain Pitch Transposition & Shifter", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("pitch_semitones", "Pitch Transposition", -24.0, 24.0, 7.0, "st", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("fine_cents", "Fine Detuning", -50.0, 50.0, 0.0, "cents", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("window_size_ms", "Grain Overlap Window", 15.0, 250.0, 60.0, "ms", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_bool("formant_preserve", "Lock Vocal Formants", true, (153, 102, 255)))
        ),
        "PitchCorrectorNode" => Box::new(
            GenericDspNodeUi::new("PitchCorrectorNode", "Scale-Quantized Microtonal Vocal Pitch Corrector", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("scale_mode", "Quantize Tuning Grid", vec!["12-EDO Equal".into(), "19-EDO Microtonal".into(), "31-EDO Fokker".into(), "Bohlen-Pierce".into(), "Arabic Maqam Bayati".into()], 0, (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("snap_speed_ms", "Correction Transition Rate", 0.0, 150.0, 20.0, "ms", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("correction_strength", "Intonation Pull Amount", 0.0, 1.0, 0.85, "%", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("formant_shift", "Vocal Formant Offset", -6.0, 6.0, 0.0, "st", (153, 102, 255)))
        ),
        "TapeStop" => Box::new(
            GenericDspNodeUi::new("TapeStop", "Analog Tape-Stop Deceleration & Inertia Pitch Dive", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("stop_duration_s", "Stop Duration", 0.05, 5.0, 0.8, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("start_duration_s", "Start Duration", 0.05, 5.0, 0.5, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("curve", "Decel Curve", 0.5, 3.0, 1.5, "x", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_bool("is_stopping", "Trigger Tape Stop", false, (239, 68, 68)))
        ),
        "MpeExpressionCurveEditor" => Box::new(
            GenericDspNodeUi::new("MpeExpressionCurveEditor", "MPE 5D Per-Note Continuous Expression Curve Shaper", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("pressure_curve", "Pressure Curve Shape", -1.0, 1.0, 0.0, "", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("slide_curve", "Slide CC74 Curve", -1.0, 1.0, 0.0, "", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pitch_bend_range", "MPE Bend Range", 1.0, 96.0, 48.0, "st", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("sensor_deadzone_pct", "Touch Deadzone", 0.0, 20.0, 2.0, "%", (16, 185, 129)))
        ),
        "HrvTempoSyncEngine" => Box::new(
            GenericDspNodeUi::new("HrvTempoSyncEngine", "Biometric Heart-Rate Variability (HRV) Tempo Synchronizer", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("baseline_bpm", "Resting Cardiac Baseline", 40.0, 100.0, 65.0, "BPM", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("coupling_strength", "Tempo Bio-Coupling", 0.0, 1.0, 0.40, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("rr_filter_smooth", "R-R Glitch Rejection", 0.1, 1.0, 0.80, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("phase_lock_cardiac", "Cardiac Beat Phase Lock", false, (16, 185, 129)))
        ),
        "EmgGestureDriver" => Box::new(
            GenericDspNodeUi::new("EmgGestureDriver", "Electromyography (EMG) Muscle Gesture Control Driver", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("muscle_gain", "Electrode Sensitivity", 0.1, 10.0, 1.0, "x", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gesture_thresh", "Trigger Threshold", 0.05, 0.95, 0.35, "%", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("envelope_ms", "Integration Time", 5.0, 150.0, 25.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("haptic_link", "Bidirectional Haptic Response", true, (16, 185, 129)))
        ),
        "TuningMatrix" => Box::new(
            GenericDspNodeUi::new("TuningMatrix", "Dynamic Microtonal Tuning Remapping Matrix", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_log("root_hz", "Root Reference Pitch", 200.0, 800.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("morph_pos", "Temperament Morph", 0.0, 1.0, 0.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cent_offset", "Global Cent Offset", -100.0, 100.0, 0.0, "cents", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_enum("remap_mode", "Remapping Mode", vec!["Direct Frequency".into(), "Cent Offset".into(), "Temperament Interpolation".into(), "Scale Quantize".into()], 0, (16, 185, 129)))
        ),
        "AutoWah" => Box::new(
            GenericDspNodeUi::new("AutoWah", "Dynamic Optical Envelope-Following Auto-Wah", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_log("center_freq", "Base Center Frequency", 100.0, 3000.0, 450.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sensitivity", "Envelope Follower Sensitivity", 0.0, 1.0, 0.65, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("resonance", "Peak Resonance Q", 0.5, 20.0, 6.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("attack_ms", "Envelope Attack Time", 1.0, 200.0, 15.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("decay_ms", "Envelope Decay Time", 10.0, 1000.0, 180.0, "ms", (16, 185, 129)))
        ),
        "GlitchShuffle" => Box::new(
            GenericDspNodeUi::new("GlitchShuffle", "Stochastic Grid Slice Buffer Shuffler", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("grid_div", "Buffer Slice Division", vec!["1/4 Note".into(), "1/8 Note".into(), "1/16 Note".into(), "1/32 Note".into(), "Triplet 1/8".into(), "Dotted 1/16".into()], 2, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("shuffle_chance", "Shuffle Probability", 0.0, 1.0, 0.50, "%", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("reverse_chance", "Slice Reverse Probability", 0.0, 1.0, 0.20, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("crossfade_ms", "Buffer Suture Crossfade", 0.5, 20.0, 4.0, "ms", (16, 185, 129)))
        ),
        "GlitchStutter" => Box::new(
            GenericDspNodeUi::new("GlitchStutter", "Granular Variable-Rate Stutter Repeater", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("repeat_rate", "Stutter Repeat Rate", 1.0, 64.0, 16.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("gate_length", "Stutter Gate Duty Cycle", 0.05, 0.95, 0.75, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("feedback", "Stutter Feedback Loop Gain", 0.0, 0.95, 0.30, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pitch_ramp", "Pitch Ramp Envelope", -24.0, 24.0, 0.0, "st", (99, 102, 241)))
        ),
        "OpticalTremolo" => Box::new(
            GenericDspNodeUi::new("OpticalTremolo", "Vintage Optocoupler LDR Optical Tremolo", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("tremolo_rate", "Tremolo LFO Speed", 0.5, 15.0, 4.5, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("depth", "Modulation Intensity Depth", 0.0, 1.0, 0.75, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lamp_inertia", "LDR Optical Bulb Inertia", 0.0, 100.0, 25.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("asymmetric_wave", "Optocoupler Asymmetry", 0.0, 1.0, 0.35, "%", (99, 102, 241)))
        ),
        "QuantumEntanglementRouter" => Box::new(
            GenericDspNodeUi::new("QuantumEntanglementRouter", "Quantum Entanglement Modulation Routing Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("bell_state_fidelity", "Bell State Fidelity", 0.5, 1.0, 0.98, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("correlation_coeff", "EPR Non-Local Correlation", -1.0, 1.0, 0.85, "", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("teleport_depth", "Quantum Teleportation Depth", 0.0, 1.0, 0.70, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("spin_pairing", "Entangled Pair Basis", vec!["Singlet State (|01>-|10>)".into(), "Triplet Plus (|01>+|10>)".into(), "Phi Plus (|00>+|11>)".into(), "Phi Minus (|00>-|11>)".into()], 0, (99, 102, 241)))
        ),
        "MhdPlasmaWaveModulatorNode" => Box::new(
            GenericDspNodeUi::new("MhdPlasmaWaveModulatorNode", "Magnetohydrodynamic (MHD) Plasma Wave Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("magnetic_field_tesla", "Magnetic Flux Density", 0.1, 50.0, 8.5, "T", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plasma_density", "Plasma Particle Density", 0.001, 10.0, 0.85, "kg/m³", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("alfven_velocity", "Alfvén Wave Speed", 10.0, 5000.0, 920.0, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wave_coupling", "Magnetic Coupling Depth", 0.0, 1.0, 0.60, "%", (99, 102, 241)))
        ),
        "GlitchGate" => Box::new(
            GenericDspNodeUi::new("GlitchGate", "Patterned Rhythm Glitch & Euclidean Rhythmic Gate", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("gate_rate_hz", "Chop Chop Speed", 1.0, 64.0, 16.0, "steps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("duty_cycle", "Gate Open Duration", 0.05, 0.95, 0.40, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("euclidean_hits", "Euclidean Rhythm Pulses", 1.0, 16.0, 7.0, "hits", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("random_choke", "Random Slice Choke Probability", 0.0, 1.0, 0.15, "%", (99, 102, 241)))
        ),
        "MidiFilterEngine" => Box::new(
            GenericDspNodeUi::new("MidiFilterEngine", "Precision MIDI Event Filter, Channel Router & Velocity Curve Transformer", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("channel_mask", "Active MIDI Channel", 1.0, 16.0, 1.0, "ch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("note_range_low", "Key Zone Split Low", 0.0, 127.0, 21.0, "key", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("note_range_high", "Key Zone Split High", 0.0, 127.0, 108.0, "key", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("velocity_curve_exp", "Velocity Curve Gamma", 0.25, 4.0, 1.0, "gamma", (16, 185, 129)))
        ),
        "PolymetricSequencer" => Box::new(
            GenericDspNodeUi::new("PolymetricSequencer", "Multi-Track Polymetric & Euclidean Step Sequencer Pattern Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("track1_length", "Track 1 Loop Steps", 1.0, 64.0, 16.0, "steps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("track2_length", "Track 2 Loop Steps", 1.0, 64.0, 12.0, "steps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("track3_length", "Track 3 Loop Steps", 1.0, 64.0, 7.0, "steps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("groove_swing", "Groove Swing Ratio", 0.50, 0.75, 0.50, "%", (16, 185, 129)))
        ),
        "LockFreeTuningRemapper" => Box::new(
            GenericDspNodeUi::new("LockFreeTuningRemapper", "Lock-Free Dynamic Microtonal SCL Temperament Remapper & Pitch Morpher", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_log("root_freq_hz", "Concert Pitch A4 Reference", 200.0, 800.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cent_warp", "Global Temperament Cent Warp", -50.0, 50.0, 0.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("morph_slew_ms", "Scale Morph Transition Slew", 0.0, 2000.0, 150.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("lock_free_updates", "Atomic Double-Buffered Remap", true, (16, 185, 129)))
        ),
        "MarkovSequenceMutator" => Box::new(
            GenericDspNodeUi::new("MarkovSequenceMutator", "Generative Polyrhythmic Sequence Mutator & Higher-Order Markov Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("temperature", "Markov Temperature", 0.1, 2.5, 1.0, "temp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mutation_rate", "Step Mutation Rate", 0.0, 1.0, 0.35, "prob", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("order_order3_active", "3rd-Order Chain Active", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("pitch_only_mutation", "Mutate Pitch Only", false, (16, 185, 129)))
        ),
        "RotaryGestureEngine" => Box::new(
            GenericDspNodeUi::new("RotaryGestureEngine", "Rotary Speaker Horn & Rotor Inertia Acceleration Controller", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("horn_speed_mode", "Speed Mode (0=Stop, 1=Slow, 2=Fast)", 0.0, 2.0, 1.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("horn_accel_time_sec", "Horn Acceleration Time", 0.2, 10.0, 1.8, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("rotor_accel_time_sec", "Rotor Acceleration Time", 0.5, 15.0, 4.5, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("doppler_depth", "Doppler Frequency Modulation", true, (16, 185, 129)))
        ),
        "RotarySpeakerNode" => Box::new(
            GenericDspNodeUi::new("RotarySpeakerNode", "Dual-Rotor Leslie Rotating Horn & Drum Doppler Cabinet", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("speed_mode", "Rotor Speed Setting", vec!["Brake (Off)".into(), "Chorale (Slow)".into(), "Tremolo (Fast)".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("horn_rate_hz", "Treble Horn Speed", 0.5, 12.0, 6.8, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("drum_rate_hz", "Bass Drum Speed", 0.4, 10.0, 5.9, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("horn_accel_time_s", "Horn Acceleration Time", 0.5, 8.0, 2.2, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("drum_accel_time_s", "Drum Acceleration Time", 1.0, 15.0, 4.5, "s", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("mic_distance_cm", "Microphone Distance", 10.0, 200.0, 45.0, "cm", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("doppler_depth", "Doppler Pitch Modulation", 0.0, 1.0, 0.55, "%", (99, 102, 241)))
        ),
        "LFO" => Box::new(
            GenericDspNodeUi::new("LFO", "Multi-Waveform Low-Frequency Modulation Oscillator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_log("frequency", "LFO Modulation Rate", 0.01, 50.0, 2.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("shape", "LFO Waveform Shape", vec!["Sine Wave".into(), "Triangle Wave".into(), "Square Wave".into(), "Sample & Hold (Random Stepped)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase", "Initial Phase Offset", 0.0, 1.0, 0.0, "cyc", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("depth", "Modulation Output Depth", 0.0, 1.0, 1.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bipolar", "Bipolar Waveform Mode", true, (16, 185, 129)))
        ),
        "MacroKnob" => Box::new(
            GenericDspNodeUi::new("MacroKnob", "Tactile Performance Macro Dial & Route Transformer", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("value", "Macro Dial Position", 0.0, 1.0, 0.5, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("smoothing_ms", "De-zippering Slew Filter", 0.0, 200.0, 10.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("curve_exponent", "Response Curve Taper", 0.2, 5.0, 1.0, "exp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("invert", "Invert Response Direction", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bipolar", "Center-Zero Bipolar Mode", false, (16, 185, 129)))
        ),
        "CadenceEngine" => Box::new(
            GenericDspNodeUi::new("CadenceEngine", "Real-Time Harmonic Cadence Resolution Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("resolution_speed", "Cadence Resolution Speed", 0.1, 10.0, 2.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("deceptive_prob", "Deceptive Resolution Prob", 0.0, 1.0, 0.20, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("harmonic_anticipation", "Harmonic Anticipation", 0.0, 500.0, 50.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("pedal_point_hold", "Bass Pedal Point Hold", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cadence_strength", "Tonal Pull Strength", 0.0, 1.0, 0.80, "%", (34, 197, 94)))
        ),
        "VoiceLeadingOptimizer" => Box::new(
            GenericDspNodeUi::new("VoiceLeadingOptimizer", "Parsimonious Minimal-Motion Voice Leading Optimizer", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("voice_count", "Active Polyphonic Voices", 2.0, 8.0, 4.0, "voices", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("distance_penalty", "Motion Distance Penalty", 0.0, 10.0, 2.5, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("allow_voice_crossing", "Allow Voice Crossing", false, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("contrary_motion_bias", "Contrary Motion Bias", 0.0, 1.0, 0.60, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stepwise_preference", "Stepwise Preference", 0.0, 1.0, 0.85, "%", (34, 197, 94)))
        ),
        "AutomationTimeline" => Box::new(
            GenericDspNodeUi::new("AutomationTimeline", "Sample-Accurate Multi-Curve Parameter Automation Timeline", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("smoothing_tau_ms", "Parameter Slew Smoothing", 0.1, 50.0, 5.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("curve_tension", "Bézier Spline Tension", -1.0, 1.0, 0.0, "tension", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("thinning_tolerance", "Automation Point Thinning", 0.0, 0.1, 0.005, "eps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("record_latch_mode", "Automation Automation Mode", vec!["Touch".into(), "Latch".into(), "Read".into(), "Write".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("oversample_eval", "Sub-Sample Interpolation", true, (34, 197, 94)))
        ),
        "GenerativeEngine" => Box::new(
            GenericDspNodeUi::new("GenerativeEngine", "Euclidean & Algorithmic Polyrhythmic Pattern Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("euclidean_hits", "Euclidean Pulse Hits", 1.0, 32.0, 7.0, "hits", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("euclidean_steps", "Total Step Division", 1.0, 32.0, 16.0, "steps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rotation_offset", "Pattern Rotation Offset", 0.0, 31.0, 0.0, "steps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mutation_rate", "Stochastic Mutation Rate", 0.0, 1.0, 0.15, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("swing_factor", "Micro-Timing Groove Swing", 50.0, 75.0, 58.0, "%", (34, 197, 94)))
        ),
        "Arpeggiator" => Box::new(
            GenericDspNodeUi::new("Arpeggiator", "Polyphonic Pattern & Chord Arpeggiator Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("arp_mode", "Arpeggiator Mode", vec!["Up".into(), "Down".into(), "UpDown".into(), "DownUp".into(), "Random".into(), "AsPlayed".into(), "ChordRepeat".into()], 0, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_enum("rate_division", "Clock Rate Division", vec!["1/4".into(), "1/8".into(), "1/8T".into(), "1/16".into(), "1/16T".into(), "1/32".into()], 3, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("octave_range", "Octave Cycle Span", 1.0, 4.0, 2.0, "oct", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gate_length", "Note Gate Duration", 0.10, 1.50, 0.85, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("latch_mode", "Key Latch Memory", false, (168, 85, 247)))
        ),
        "ChordMemory" => Box::new(
            GenericDspNodeUi::new("ChordMemory", "Polyphonic One-Touch Harmonizer & Chord Memory", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("voicing_preset", "Harmonic Voicing Preset", vec!["Major 9th".into(), "Minor 11th".into(), "Dominant 7#9".into(), "Quartal Stack".into(), "Drop-2 Minor 7th".into(), "Power 5th".into()], 0, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("velocity_spread", "Chord Velocity Stagger", 0.0, 1.0, 0.25, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("strum_delay_ms", "Strum Inter-Voice Delay", 0.0, 80.0, 12.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("root_octave_drop", "Double Bass Root Down 1 Oct", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("humanize_timing_ms", "Chord Timing Jitter", 0.0, 25.0, 3.5, "ms", (168, 85, 247)))
        ),
        "Strummer" => Box::new(
            GenericDspNodeUi::new("Strummer", "Acoustic Pluck & Guitar Strumming Humanizer Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("strum_speed_ms", "Total Strum Sweep Duration", 5.0, 250.0, 45.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("strum_direction", "Strum Pick Direction", vec!["Alternate Up/Down".into(), "Downstroke Only".into(), "Upstroke Only".into(), "Velocity Sensitive".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("plectrum_stiffness", "Plectrum Pick Stiffness", 0.0, 1.0, 0.70, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("string_damping", "Palm Mute Acoustic Damping", 0.0, 1.0, 0.20, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("flam_intensity", "Flam Embellishment Depth", 0.0, 1.0, 0.15, "%", (34, 197, 94)))
        ),
        "TrackerStep" => Box::new(
            GenericDspNodeUi::new("TrackerStep", "Classic Tracker Pattern Micro-Timing & Hex FX Step Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("ticks_per_line", "Speed Ticks Per Step Line", 1.0, 32.0, 6.0, "ticks", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("groove_shuffle_ticks", "Even/Odd Tick Shuffle", 0.0, 4.0, 0.0, "ticks", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("retrigger_speed", "Retrigger Step Rate", 1.0, 16.0, 3.0, "ticks", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("hex_fx_command", "Hexadecimal Effect Command", vec!["None (00)".into(), "Arpeggio (0xy)".into(), "Portamento (3xx)".into(), "Vibrato (4xy)".into(), "Sample Offset (9xx)".into(), "Retrig (Ex9)".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("hex_fx_param", "Hex Command Parameter Value", 0.0, 255.0, 0.0, "val", (34, 197, 94)))
        ),
        "RotaryDoppler" => Box::new(
            GenericDspNodeUi::new("RotaryDoppler", "Leslie Dual-Rotor Acoustic Horn & Drum Doppler Accelerator HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("cabinet_model", "Rotary Cabinet Acoustic Profile", vec!["Leslie 122 Vintage Tube".into(), "Leslie 147 Open-Back".into(), "Leslie 760 Solid-State".into(), "Custom Twin-Horn Spatial".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("speed_state", "Rotor Doppler Speed Mode", vec!["Slow Chorale".into(), "Fast Tremolo".into(), "Brake Stop".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("horn_drum_balance", "High Horn vs Low Drum Acoustic Balance", -1.0, 1.0, 0.15, "bal", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mic_angle_deg", "Dual Stereo Mic Angle", 0.0, 180.0, 90.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tube_drive_percent", "6550 Power Tube Saturation Drive", 0.0, 100.0, 30.0, "%", (34, 197, 94)))
        ),
        "BezierAutomation" => Box::new(
            GenericDspNodeUi::new("BezierAutomation", "Tactile Multi-Point Bézier Spline Parameter Automation HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_tension", "Global Bézier Spline Tension", -1.0, 1.0, 0.0, "tension", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("quantize_grid", "Automation Node Snap Grid", vec!["Free (Sample-Accurate)".into(), "1/64 Note".into(), "1/32 Note".into(), "1/16 Note".into(), "1/8 Note".into(), "1/4 Note".into(), "1 Bar".into()], 3, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("smoothing_ms", "Sub-Sample Parameter De-zipper Slew", 0.1, 50.0, 4.5, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("oversample_eval", "4x Oversampled Automation Evaluation", true, (16, 185, 129)))
                .with_param(DspParamDescriptor::new_enum("record_mode", "DAW Automation Fader Automation Mode", vec!["Touch".into(), "Latch".into(), "Read".into(), "Write".into()], 0, (168, 85, 247)))
        ),
        "ClapAutomationHost" => Box::new(
            GenericDspNodeUi::new("ClapAutomationHost", "CLAP Sample-Accurate Automation & Parameter Modulator HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("interp_mode", "Automation Point Interpolation Algorithm", vec!["Linear Slew".into(), "Hermite Cubic Spline".into(), "Sample-Hold Raw".into(), "Cosine S-Curve".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("automation_resolution", "Sub-Sample Parameter Evaluation Cadence", vec!["Per-Sample (1:1)".into(), "4-Sample Chunks".into(), "16-Sample Sub-Buffers".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("polyphonic_modulation", "Polyphonic Voice Modulation Matrix", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("smoothing_tau_ms", "De-zipper Parameter Time Constant Tau", 0.1, 100.0, 5.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("voice_allocation_priority", "Polyphonic Voice Stealing Priority", vec!["Oldest Note Steal".into(), "Lowest Volume".into(), "Soft Voice Release".into()], 0, (168, 85, 247)))
        ),
        "NeuroAffectiveEngine" => Box::new(
            GenericDspNodeUi::new("NeuroAffectiveEngine", "EEG Neuro-Affective Biofeedback & Brainwave Modulator HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("affective_valence", "Emotional Affect Valence Dimension (Pleasure)", -1.0, 1.0, 0.35, "valence", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("affective_arousal", "Physiological Arousal Dimension (Activation)", 0.0, 1.0, 0.45, "arousal", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("target_brainwave_band", "Dominant Brainwave Entrainment Target Band", vec!["Delta (0.5-4 Hz Deep)".into(), "Theta (4-8 Hz Meditative)".into(), "Alpha (8-13 Hz Relaxed)".into(), "Beta (13-30 Hz Focused)".into(), "Gamma (30-50 Hz Insight)".into()], 2, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("entrainment_depth", "Sub-Audible Brainwave Entrainment Depth", 0.0, 100.0, 60.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_log("binaural_beat_carrier_hz", "Binaural Beat Auditory Carrier Frequency", 100.0, 500.0, 216.0, "Hz", (34, 197, 94)))
        ),
        "LuaScriptEngine" => Box::new(
            GenericDspNodeUi::new("LuaScriptEngine", "Lua Real-Time DSP Script Runner & Modulator HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("execution_budget_micros", "Audio Block Execution Time Quota", 10.0, 2000.0, 250.0, "us", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("sandbox_security_mode", "Lua Sandbox Security Privilege Level", vec!["Strict Isolated".into(), "File Read Only".into(), "Network Permitted".into(), "Full Dev Unrestricted".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hot_reload_debounce_ms", "Hot-Reload File Modification Watch Debounce", 50.0, 2000.0, 300.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("heap_memory_limit_mb", "Lua Virtual Machine Heap Memory Cap", 1.0, 64.0, 8.0, "MB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("script_cycle_profile_enable", "Microsecond Call Profiling & Benchmark", true, (34, 197, 94)))
        ),
        "SessionMarkerNavigationManager" => Box::new(
            GenericDspNodeUi::new("SessionMarkerNavigationManager", "Session Marker & Chapter Navigation HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("marker_snap_quantization", "Timeline Grid Marker Placement Quantize", vec!["Off (Free)".into(), "1/4 Beat".into(), "1/2 Beat".into(), "1 Beat".into(), "1 Bar".into(), "4 Bars".into()], 4, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("marker_jump_preroll_ms", "Live Marker Jump Pre-Roll Lead Time", 0.0, 2000.0, 250.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("cue_marker_loop_enable", "Engage Transport Loop Across Cue Region", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("timecode_display_format", "Timeline Display Timecode Coordinates Format", vec!["Bars:Beats:Ticks".into(), "Minutes:Seconds:Millis".into(), "SMPTE 24fps".into(), "SMPTE 30fps Drop".into(), "Sample Frames".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("marker_color_theme", "Marker Visual Flag Highlighting Theme", vec!["Rainbow Spectra".into(), "Section Functional".into(), "Monochrome Slate".into(), "High-Contrast Neon".into()], 1, (34, 197, 94)))
        ),
        "LivePerformanceSync" => Box::new(
            GenericDspNodeUi::new("LivePerformanceSync", "Stage Performance Sync & Wireless PTP Clock HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("sync_protocol_mode", "Stage Performance Timing Master Protocol", vec!["IEEE 1588 Precision Time Protocol".into(), "Ableton Link".into(), "MIDI 2.0 Clock".into(), "Analog DIN Sync 24".into(), "Internal Master Clock".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jitter_smoothing_window_ms", "Wireless Clock Jitter Smoothing Window", 5.0, 200.0, 35.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tempo_drift_correction_rate", "Maximum Tempo Slewing Pitch-Bend Rate", 0.01, 1.0, 0.15, "%/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("stage_panic_mute_all_enable", "Emergency Master Stage Panic Hardware Mute", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_enum("quantum_step_quantization", "Transport Start/Stop Musical Quantization", vec!["Instant (No Quantize)".into(), "1/16 Beat".into(), "1/4 Beat".into(), "1 Beat Bar Lock".into()], 3, (168, 85, 247)))
        ),
        "MidiFileParser" => Box::new(
            GenericDspNodeUi::new("MidiFileParser", "Standard MIDI File Import & Velocity Scaler HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("ppq_timebase_resolution", "Ticks Per Quarter Note (PPQ) Resolution", vec!["96 PPQ (Vintage)".into(), "192 PPQ".into(), "480 PPQ (Standard)".into(), "960 PPQ (High-Res)".into(), "1920 PPQ (Micro)".into()], 2, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity_scaling_curve", "MIDI Note Dynamic Velocity Scaling Power", 0.2, 3.0, 1.0, "exp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("tempo_map_extraction_mode", "Project Tempo Map & Signature Import Policy", vec!["Import Project Tempo".into(), "Flatten to Fixed Tempo".into(), "Stretch to Current BPM".into(), "Extract Markers Only".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("multi_channel_track_split", "Auto-Split Channels Into Individual Tracks", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("pitch_bend_range_semitones", "Imported Pitch Bend Range Interpretation", 1.0, 24.0, 2.0, "st", (168, 85, 247)))
        ),
        "SharedAnnotationPanel" => Box::new(
            GenericDspNodeUi::new("SharedAnnotationPanel", "Timeline Annotation & Voice Memo HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("annotation_quantize_grid", "Annotation Marker Quantization Alignment", vec!["Free Cursor".into(), "1/16 Beat".into(), "1/4 Beat".into(), "1 Bar".into(), "Region Boundary".into()], 3, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("voice_memo_max_duration_sec", "Maximum Audio Voice Memo Clip Duration", 5.0, 180.0, 30.0, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("show_author_avatar_flags", "Render Profile Avatar Pins on Timeline", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("notification_ping_collaborators", "Broadcast Real-Time Notification on New Comment", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("comment_thread_export_format", "Production Feedback Export Document Format", vec!["Markdown Log".into(), "JSON Audit".into(), "PDF Production Sheet".into(), "CSV Summary".into()], 0, (34, 197, 94)))
        ),
        "WebRtcMidiStreamer" => Box::new(
            GenericDspNodeUi::new("WebRtcMidiStreamer", "Low-Latency WebRTC MIDI Jam Streamer HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("midi_channel_routing_mask", "Midi Channel Broadcast Routing Mask", vec!["All Channels (Omni)".into(), "Ch 1-4 (Performance)".into(), "Ch 5-8 (Synths)".into(), "Ch 9-16 (Aux/Drums)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jitter_buffer_depth_ms", "Jitter Buffer Smoothing Delay Depth", 2.0, 50.0, 10.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("clock_timestamp_sync_precision", "Packet Timestamp Synchronization Mode", vec!["Sub-Millisecond PTP".into(), "MTC Quarter-Frame".into(), "Standard MIDI Clock".into(), "Best Effort".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("quantize_outgoing_events", "Quantize Outgoing MIDI to Beat Grid", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("stream_encryption_dtls", "Enforce DTLS Transport Security", true, (34, 197, 94)))
        ),
        "LuaDebugger" => Box::new(
            GenericDspNodeUi::new("LuaDebugger", "Interactive Lua DSP Script Debugger HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("debugger_listen_port", "Embedded Debugger Remote DAP Socket Port", 1024.0, 65535.0, 8172.0, "port", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("break_on_runtime_exceptions", "Pause Execution on Script Runtime Exceptions", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_callstack_display_frames", "Maximum Visible Callstack Frame Depth", 5.0, 100.0, 32.0, "frames", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("variable_inspection_depth", "Table Variable Hierarchical Unfold Depth", 1.0, 10.0, 3.0, "levels", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("step_execution_mode", "Debugger Step Navigation Mode", vec!["Continue (Running)".into(), "Step Into (Line)".into(), "Step Over (Function)".into(), "Step Out".into()], 0, (34, 197, 94)))
        ),
        "MidiPerformanceHub" => Box::new(
            GenericDspNodeUi::new("MidiPerformanceHub", "Performance MIDI Key-Split, Strum & Chord Memory HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("keyboard_split_point_note", "Master Keyboard Zone Split Point", 0.0, 127.0, 60.0, "MIDI note", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("guitar_strum_speed_ms", "Acoustic Guitar Strum Duration", 5.0, 200.0, 35.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("strum_direction_mode", "Strum Directional Pick Trajectory", vec!["Down-Stroke".into(), "Up-Stroke".into(), "Alternating".into(), "Random".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("chord_memory_preset", "One-Key Harmonization Chord Memory", vec!["Triad Major/Minor".into(), "Dominant 7th".into(), "Major 9th Extension".into(), "Suspended 4th".into(), "Quartal Voicing".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("velocity_humanize_depth", "Velocity Jitter Humanization Depth", 0.0, 40.0, 12.0, "vel", (34, 197, 94)))
        ),
        "AutomationTimelineManager" => Box::new(
            GenericDspNodeUi::new("AutomationTimelineManager", "Bézier Automation Curve & Timeline Lane Manager HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("bezier_smoothing_factor", "Cubic Bézier Tangent Curvature Smoothing", 0.01, 1.0, 0.25, "ratio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("point_thinning_tolerance_db", "Douglas-Peucker Thinning Error Tolerance", 0.01, 2.0, 0.1, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("automation_record_latch_mode", "Automation Punch & Latch Record Behavior", vec!["Touch / Latch".into(), "Write (Destructive)".into(), "Read / Lock".into(), "Trim Relative".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("return_time_ms", "Touch Release Return Ramp Duration", 10.0, 1000.0, 200.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("curve_color_by_target_param", "Color Code Lanes by Destination Parameter", true, (34, 197, 94)))
        ),
        "GenerativeStochasticEngine" => Box::new(
            GenericDspNodeUi::new("GenerativeStochasticEngine", "Stochastic Generative Pattern & Markov Mutation Engine HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("mutation_probability", "Algorithmic Pattern Mutation Probability", 0.0, 1.0, 0.25, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("markov_order_level", "Markov Transition Matrix Context Order", 1.0, 4.0, 2.0, "order", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pitch_entropy_spread_semitones", "Stochastic Pitch Random Walk Variance", 0.0, 24.0, 7.0, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("scale_quantization_lock", "Enforce Project Scale Harmonic Clamping", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("density_activity_ratio", "Generative Event Density & Gate Activity", 0.1, 1.0, 0.75, "ratio", (34, 197, 94)))
        ),
        "IsomorphicKeyboardRouter" => Box::new(
            GenericDspNodeUi::new("IsomorphicKeyboardRouter", "Hexagonal Wicki-Hayden Isomorphic Note Router HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("isomorphic_layout_pattern", "Hexagonal Lattice Coordinate Geometry", vec!["Wicki-Hayden (Major 2nd/4th)".into(), "Gerhard (Minor 3rd/Major 3rd)".into(), "Harmonic Table (Minor 3rd/5th)".into(), "Bosson Axis".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("root_transpose_offset", "Global Transposition Shift Semitones", -24.0, 24.0, 0.0, "st", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hex_grid_rows_display", "Visible Hexagonal Matrix Row Count", 4.0, 16.0, 8.0, "rows", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mpe_pitch_bend_range", "MPE Continuous Horizontal Glissando Range", 1.0, 48.0, 24.0, "st", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("per_finger_pressure_tracking", "Per-Key Polyphonic Pressure Tracking", true, (34, 197, 94)))
        ),
        "HarmonicCadenceEngine" => Box::new(
            GenericDspNodeUi::new("HarmonicCadenceEngine", "Harmonic Cadence Tension & Functional Progression HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("target_cadence_type", "Target Harmonic Cadence Formula", vec!["Authentic Perfect (V-I)".into(), "Plagal (IV-I)".into(), "Deceptive (V-vi)".into(), "Half-Cadence (I-V)".into(), "Neapolitan Sixth (bII6-V)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("harmonic_tension_threshold", "Peak Tension Accumulation Threshold", 0.0, 1.0, 0.65, "tension", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("voice_leading_strictness", "Classical Voice Leading Constraint Rigor", 0.0, 1.0, 0.85, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("allow_chromatic_mediants", "Enable Chromatic Mediant Modal Interchange", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("bass_inversion_motion", "Bass Line Counterpoint Inversion Mode", vec!["Root Position Only".into(), "Smooth Stepwise Bass".into(), "Free Walking Bass".into()], 1, (34, 197, 94)))
        ),
        "VoiceLeadingGraph" => Box::new(
            GenericDspNodeUi::new("VoiceLeadingGraph", "Topological Voice Leading Path & Energy Cost Graph HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("max_voice_leading_cost", "Maximum Permissible Voice Leading Cost", 1.0, 24.0, 6.0, "cost", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("parallel_fifths_octaves_penalty", "Consecutive Parallel Fifths/Octaves Penalty", 0.0, 50.0, 25.0, "penalty", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("smooth_parsimonious_motion", "Parsimonious Stepwise Voice Minimization", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("contrary_motion_bonus", "Contrary Motion Heuristic Weight Bonus", 0.0, 10.0, 4.0, "weight", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("voice_count", "SATB Polyphonic Texture Voice Count", 2.0, 8.0, 4.0, "voices", (34, 197, 94)))
        ),
        "PolymetricTrackerSequencer" => Box::new(
            GenericDspNodeUi::new("PolymetricTrackerSequencer", "Polymetric Micro-Tracker Pattern Matrix & Groove HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("track_1_step_count", "Track 1 Independent Pattern Step Length", 1.0, 64.0, 16.0, "steps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("track_2_step_count", "Track 2 Independent Pattern Step Length", 1.0, 64.0, 12.0, "steps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("track_3_step_count", "Track 3 Independent Pattern Step Length", 1.0, 64.0, 7.0, "steps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tracker_groove_swing_percent", "Tracker Groove Swing Micro-Timing", 50.0, 75.0, 50.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("tracker_hex_values_display", "Display Values in Hexadecimal Notation", true, (34, 197, 94)))
        ),
        "DynamicMicrotonalRemapper" => Box::new(
            GenericDspNodeUi::new("DynamicMicrotonalRemapper", "Lock-Free Dynamic Microtonal Retuner & Scale Remapper HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("temperament_system", "Microtonal Temperament / EDO System", vec!["12-EDO Standard".into(), "19-EDO Equal".into(), "24-EDO Quarter-Tone".into(), "31-EDO Microtonal".into(), "53-EDO Just Approximant".into(), "Custom Scala SCL".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("reference_frequency_hz", "Concert Pitch Reference Frequency (A4)", 415.0, 466.0, 440.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("root_key_cents_offset", "Master Tuning Key Micro-Cent Detune Offset", -100.0, 100.0, 0.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("glide_between_scales_ms", "Continuous Temperament Morphing Glide Duration", 0.0, 500.0, 50.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("preserve_octave_equivalency", "Enforce Strict 2:1 Octave Equivalence", true, (34, 197, 94)))
        ),
        "DynamicTempoMapAnalyzer" => Box::new(
            GenericDspNodeUi::new("DynamicTempoMapAnalyzer", "Transient-Based Dynamic Tempo Grid & Beat Map Extraction HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("transient_detection_sensitivity", "Onset Transient Detection Threshold", 10.0, 100.0, 75.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("tempo_search_range_bpm", "Tempo Estimation Prior Search Window", vec!["40 - 120 BPM (Downtempo)".into(), "80 - 160 BPM (Standard)".into(), "120 - 240 BPM (Fast/DnB)".into(), "Automatic Wide Sweep".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tempo_smoothing_inertia", "Kalman Filter Rubato Drift Inertia", 0.1, 0.99, 0.75, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("subdivision_grid_resolution", "Quantization Beat Grid Subdivision", vec!["1/4 Quarter Notes".into(), "1/8 Eighth Notes".into(), "1/16 Sixteenth Notes".into(), "Triplet 1/12th Notes".into()], 2, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("lock_project_transport_to_map", "Slave Master Transport to Dynamic Tempo Map", true, (34, 197, 94)))
        ),
        "CurveThinningOptimizer" => Box::new(
            GenericDspNodeUi::new("CurveThinningOptimizer", "Douglas-Peucker Parameter Curve Thinning & Reduction HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("douglas_peucker_tolerance", "Douglas-Peucker Epsilon Error Tolerance", 0.001, 0.5, 0.05, "ratio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("preserve_knot_tangents", "Preserve Peak Inflexion Knot Tangents", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("target_reduction_percentage", "Target Automation Data Reduction Ratio", 10.0, 95.0, 70.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("min_time_delta_ms", "Minimum Temporal Distance Between Knots", 1.0, 50.0, 10.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("color_visualize_pruned_points", "Render Pruned Points in Ghost Overlay", true, (34, 197, 94)))
        ),
        "GrooveHumanizeTransformer" => Box::new(
            GenericDspNodeUi::new("GrooveHumanizeTransformer", "Micro-Timing Jitter & Velocity Groove Humanization HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("timing_jitter_gaussian_ms", "Gaussian Micro-Timing Jitter Spread", 0.0, 40.0, 8.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity_random_spread", "Dynamic Velocity Random Variance", 0.0, 30.0, 10.0, "vel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("swing_groove_percentage", "Even vs Odd Sixteenth Note Swing Bias", 50.0, 75.0, 58.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("humanize_note_duration_ratio", "Natural Gate Length Articulation Jitter", 0.0, 0.5, 0.15, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("musical_style_template", "Groove Template Articulation Style", vec!["Linear Gaussian".into(), "Funk Pocket Behind-the-Beat".into(), "Laid Back Neo-Soul".into(), "Pushing Ahead Up-Tempo".into(), "Micro-Clave Cuban".into()], 1, (34, 197, 94)))
        ),
        "AiHarmonySuggester" => Box::new(
            GenericDspNodeUi::new("AiHarmonySuggester", "AI Harmonic Cadence & Leading Tone Suggestion HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("harmonic_complexity_level", "Chord Extension & Chromatic Complexity", 1.0, 10.0, 5.0, "level", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("leading_tone_voice_leading_weight", "Leading Tone Voice-Leading Preference", 0.1, 1.0, 0.85, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cadential_tension_target", "Harmonic Tension Equilibrium Target", 0.0, 1.0, 0.65, "tension", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("genre_stylistic_prior", "Stylistic Harmony Genre Prior", vec!["Cinematic Modal Film Score".into(), "Neo-Soul / Jazz Extensions".into(), "Baroque Counterpoint / Bach".into(), "Ambient Minimalist Drone".into(), "Progressive Electronic".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_audition_suggestions", "Auto-Audition Chords on UI Hover", true, (34, 197, 94)))
        ),
        "MicrotonalScalaTuner" => Box::new(
            GenericDspNodeUi::new("MicrotonalScalaTuner", "Scala .scl Microtonal Tuning & .kbm Keyboard Remapper HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("root_reference_pitch_hz", "Concert Reference Pitch Frequency (A4)", 415.0, 466.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("edo_divisions_per_octave", "Equal Divisions of the Octave (EDO)", 5.0, 120.0, 19.0, "EDO", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("scala_cents_deviation_display", "Display Deviation Cents Grid from 12-TET", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("continuous_pitch_glide_time_ms", "Scale Retuning Interpolation Glide", 0.0, 500.0, 35.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("scale_file_format", "Microtonal Definition Protocol", vec!["Scala .scl File".into(), "Keyboard Mapping .kbm".into(), "MTS-ESP Real-Time Broadcast".into(), "Direct Ratio Fractions".into()], 0, (34, 197, 94)))
        ),
        "BatchAutomationRunner" => Box::new(
            GenericDspNodeUi::new("BatchAutomationRunner", "Headless Parameter Automation Script & Curve Runner HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("automation_target_parameter", "Target Audio Parameter Destination", vec!["Filter Cutoff Frequency".into(), "Resonance / Q-Factor".into(), "Spatial Panning X-Coord".into(), "Drive / Saturation Level".into(), "Reverb Wet/Dry Ratio".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("curve_generator_shape", "Mathematical Curve Topology Function", vec!["Sine LFO Sweep".into(), "Exponential Decay Swell".into(), "Perlin Noise Random Drift".into(), "Euclidean Stepped Pulses".into(), "Stochastic Markov Walk".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cycle_rate_bars", "Modulation Period Duration in Musical Bars", 0.25, 64.0, 4.0, "bars", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("modulation_amplitude_depth", "Peak Modulation Depth Percentage", 0.0, 100.0, 75.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("overwrite_existing_curves", "Non-Destructive Layering vs Overwrite", false, (34, 197, 94)))
        ),
        "CellularAutomataRhythmGenerator" => Box::new(
            GenericDspNodeUi::new("CellularAutomataRhythmGenerator", "Wolfram Elementary Cellular Automata Rhythm Generator HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("ca_wolfram_rule", "Wolfram Cellular Automata Rule", vec!["Rule 30 (Chaotic Transient Generator)".into(), "Rule 110 (Turing-Complete Complex Evolution)".into(), "Rule 90 (Sierpinski Fractal Rhythm)".into(), "Rule 150 (Self-Similar Polyrhythmic Pulse)".into(), "Rule 54 (Class IV Interacting Gliders)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("evolution_generations", "Cellular Step Evolution Generations", 1.0, 32.0, 8.0, "gen", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("step_grid_subdivision", "Sequencer Step Clock Grid Subdivision", vec!["1/4 Note".into(), "1/8 Note".into(), "1/16 Note".into(), "1/32 Note".into(), "1/16 Triplet".into(), "1/8 Triplet".into()], 2, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("seed_initial_density", "Initial Seed Bitmask Active Density", 0.05, 1.0, 0.35, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("gate_probability_damping", "Stochastic Gate Emission Probability", 10.0, 100.0, 90.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("wrap_periodic_boundary", "Periodic Toroidal Boundary Wrap", true, (59, 130, 246)))
        ),
        "NeuralOnnxMelodyGenerator" => Box::new(
            GenericDspNodeUi::new("NeuralOnnxMelodyGenerator", "ONNX Neural Diatonic Melody Tensor Composer HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("neural_sequence_length", "Generated Sequence Step Length", 4.0, 64.0, 16.0, "steps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("interval_leap_constraint_st", "Maximum Melodic Interval Leap", 1.0, 24.0, 7.0, "semitones", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("temperature_sampling_variance", "Neural Softmax Temperature Variance", 0.1, 2.5, 0.85, "temp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("diatonic_scale_quantization", "Target Modal Scale Quantization", vec!["Chromatic 12-TET".into(), "Ionian / Major".into(), "Aeolian / Natural Minor".into(), "Dorian Mode".into(), "Phrygian Dominant".into(), "Lydian Augmented".into(), "Harmonic Minor".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("octave_register_range", "Octave Pitch Register Bounding Box", vec!["C2 - C4 (Bass/Tenor)".into(), "C3 - C5 (Alto/Soprano)".into(), "C4 - C6 (Lead/Arpeggio)".into(), "Full 88-Key Range".into()], 1, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("tie_repeated_notes", "Legato Tie Consecutive Identical Notes", true, (59, 130, 246)))
        ),
        "MidiVelocityCurveShaper" => Box::new(
            GenericDspNodeUi::new("MidiVelocityCurveShaper", "Dynamic MIDI Velocity Response Curve Shaper HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("velocity_transfer_curve", "Velocity Transfer Function Topology", vec!["Linear 1:1 Direct".into(), "Logarithmic Concave (Soft Touch / High Sensitivity)".into(), "Exponential Convex (Hard Touch / Dynamic Control)".into(), "S-Curve Sigmoid (Mid-Range Expansion)".into(), "Fixed Constant Velocity".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity_input_trim_db", "Velocity Input Gain Trim", -12.0, 12.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("velocity_floor_clamping", "Minimum Velocity Floor Clamping", 1.0, 64.0, 1.0, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("velocity_ceiling_clamping", "Maximum Velocity Ceiling Clamping", 64.0, 127.0, 127.0, "vel", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fixed_override_velocity_value", "Fixed Override Velocity (When Fixed Selected)", 1.0, 127.0, 100.0, "vel", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("audition_test_pad_trigger", "Send Interactive Test Note On Strike", false, (59, 130, 246)))
        ),
        "MidiControllerMappingMatrix" => Box::new(
            GenericDspNodeUi::new("MidiControllerMappingMatrix", "Global MIDI CC & Controller Mapping Cross-Bar Matrix HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("midi_target_channel_filter", "MIDI Hardware Channel Scope Filter", vec!["All Channels (Omni Mode)".into(), "Channel 1 (Primary Synth)".into(), "Channel 2 (Bass / Lead)".into(), "Channel 10 (Drums / Percussion)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("controller_mapping_mode", "Input Controller Event Type", vec!["MIDI CC (Continuous Controller)".into(), "Polyphonic / Channel Aftertouch".into(), "Pitch Bend Wheel".into(), "NRPN 14-Bit High-Resolution".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mapping_scaling_minimum", "Normalized Parameter Target Minimum Value", 0.0, 1.0, 0.0, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mapping_scaling_maximum", "Normalized Parameter Target Maximum Value", 0.0, 1.0, 1.0, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("invert_controller_polarity", "Invert Mapping Transfer Polarity", false, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("smoothing_filter_time_ms", "MIDI Value Slew Smoothing Filter Time", 0.0, 100.0, 10.0, "ms", (59, 130, 246)))
        ),
        "DeterministicPatternRandomizer" => Box::new(
            GenericDspNodeUi::new("DeterministicPatternRandomizer", "LCG Pseudo-Random Sequence Pattern Generator HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("lcg_random_seed_value", "Deterministic PRNG Integer Seed", 1.0, 65535.0, 1337.0, "seed", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pattern_active_density_pct", "Active Note Step Trigger Density", 0.0, 100.0, 60.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pitch_boundary_lowest_note", "Lowest Permitted MIDI Pitch Boundary", 24.0, 84.0, 48.0, "MIDI", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_boundary_highest_note", "Highest Permitted MIDI Pitch Boundary", 48.0, 108.0, 72.0, "MIDI", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("gate_duration_fraction", "Nominal Note Gate Hold Duration", 0.1, 1.0, 0.5, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("force_diatonic_root_c", "Quantize Generated Pitches to C Major / A Minor", true, (59, 130, 246)))
        ),
        "VelocityLevelQuantizer" => Box::new(
            GenericDspNodeUi::new("VelocityLevelQuantizer", "Step Velocity Discrete Dynamics Level Quantizer HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("dynamic_quantization_levels", "Discrete Dynamics Quantization Profile", vec!["Classical 8-Level (ppp to fff)".into(), "4-Level Dynamic Steps (Soft/Med/Hard/Acc)".into(), "2-Level Binary Velocity (Ghost vs Accent)".into(), "Unquantized Full 128-Level".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("accent_velocity_boost", "Accent Velocity Boost Level", 0.0, 32.0, 12.0, "vel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("ghost_note_velocity_ceiling", "Ghost Note Soft Velocity Ceiling", 10.0, 60.0, 35.0, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("preserve_relative_variations", "Preserve Relative Micro-Variations (+-3 vel)", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("apply_to_all_session_tracks", "Apply Quantization Globally Across All Tracks", false, (34, 197, 94)))
        ),
        "PatternDensityFilter" => Box::new(
            GenericDspNodeUi::new("PatternDensityFilter", "Step Sequence Density Decimation & Rank Pruner HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("target_density_percentage", "Target Retained Step Density Percentage", 0.0, 100.0, 75.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("pruning_ranking_metric", "Step Importance Ranking Metric", vec!["Velocity Amplitude Order (Loudest First)".into(), "Metric Downbeat Prominence (Downbeats First)".into(), "Pitch Extremes (Highest/Lowest First)".into(), "Uniform Stochastic Decimation".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("downbeat_protection_weight", "Measure Downbeat Protection Weight", 0.0, 1.0, 0.8, "weight", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("non_destructive_mute_mode", "Mute Steps Instead of Permanent Deletion", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("invert_density_filter", "Invert Filter (Retain Sparse Off-Beat Ghosts)", false, (34, 197, 94)))
        ),
        "GrooveQuantizeEngine" => Box::new(
            GenericDspNodeUi::new("GrooveQuantizeEngine", "Funk/House/HipHop Groove Quantizer & Micro-Shift Humanizer HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("groove_template_style", "Genre Micro-Timing Groove Template", vec!["Funk (Push 2 & 4 + 16th Swing)".into(), "House (4-on-Floor + 16th Late)".into(), "HipHop (Heavy Laid-Back Snare)".into(), "Bossa Nova (Syncopated Clave)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("groove_application_amount_pct", "Groove Template Intensity Strength", 0.0, 100.0, 75.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("micro_shift_jitter_amount_ms", "Micro-Timing Timing Jitter Offset", 0.0, 20.0, 3.5, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("velocity_accent_boost_db", "Metric Accent Velocity Gain Boost", 0.0, 6.0, 2.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("quantize_only_selected_notes", "Apply Groove Only to Selected Notes", false, (34, 197, 94)))
        ),
        "CadencePathResolver" => Box::new(
            GenericDspNodeUi::new("CadencePathResolver", "Graph-Based Dynamic Harmonic Progression Path Resolver HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("target_cadence_resolution", "Target Cadential Resolution Type", vec!["Authentic (V -> I)".into(), "Plagal (IV -> I)".into(), "Deceptive (V -> vi)".into(), "Half Cadence (Any -> V)".into(), "Neapolitan Sub (bII -> V)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("voice_leading_cost_metric", "Voice-Leading Distance Optimization Metric", vec!["Tymoczko L1 Minimal Distance".into(), "L2 Euclidean Distance".into(), "Smooth Contrapuntal Contrary Motion".into(), "Parallel Motion Tolerance".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_search_depth_steps", "Cadence Graph Tree Search Depth", 2.0, 8.0, 4.0, "steps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tension_escalation_gradient", "Harmonic Tension Escalation Gradient", 0.0, 1.0, 0.6, "gradient", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("avoid_parallel_fifths_and_octaves", "Strict Classical Parallel Fifth/Octave Avoidance", true, (34, 197, 94)))
        ),
        "DynamicParameterSmoother" => Box::new(
            GenericDspNodeUi::new("DynamicParameterSmoother", "One-Pole Exponential Slew Limiter & Parameter Smoother HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("smoothing_time_constant_ms", "Exponential Transition Time Constant", 0.1, 200.0, 10.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("slew_interpolation_curve", "Parameter Slew Response Profile", vec!["One-Pole Exponential Lowpass".into(), "Linear Slew Ramp".into(), "Logarithmic Fast-Attack".into(), "Hermite Cubic Spline".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cutoff_frequency_tracking", "Slew Filter Cutoff Frequency Corner", 5.0, 500.0, 40.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("anti_zipper_noise_filter", "Anti-Zipper Noise Precision Mode", vec!["Enabled (Standard 24-Bit)".into(), "High Precision (32-Bit Float)".into(), "Bypass Smoothing".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("instant_jump_on_scene_change", "Instantaneous Jump on Scene / Pattern Switch", true, (34, 197, 94)))
        ),
        "Rank2TemperamentGenerator" => Box::new(
            GenericDspNodeUi::new("Rank2TemperamentGenerator", "Generalized Rank-2 Scale Degree & Interval Lattice Generator HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("generator_interval_cents", "Rank-2 Generator Step Interval", 500.0, 800.0, 696.58, "cents", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("period_interval_cents", "Scale Equave / Period Interval", 1100.0, 1300.0, 1200.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("scale_size_notes_count", "Generated Scale Tone Count", 5.0, 53.0, 12.0, "notes", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("historical_temperament_preset", "Rank-2 Historical Temperament Archetype", vec!["Quarter-Comma Meantone (696.58c)".into(), "Pythagorean 3-Limit (701.96c)".into(), "Porcupine Temperament (163c)".into(), "Hanson Blackwood (685.7c)".into(), "Custom Generator/Period".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("normalize_to_octave_period", "Fold Generated Pitches into Primary Equave", true, (34, 197, 94)))
        ),
        "HarmonicTensionFlow" => Box::new(
            GenericDspNodeUi::new("HarmonicTensionFlow", "Real-Time Lerdahl-Jackendoff Tonal Pitch Space & Tension Flow HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("tonal_center_root", "Primary Key Center & Tonic Center Root Reference", vec!["C".into(), "C# / Db".into(), "D".into(), "D# / Eb".into(), "E".into(), "F".into(), "F# / Gb".into(), "G".into(), "G# / Ab".into(), "A".into(), "A# / Bb".into(), "B".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("harmonic_mode", "Tonal Scale Mode & Harmonic Field Architecture", vec!["Major (Ionian)".into(), "Natural Minor (Aeolian)".into(), "Dorian Mode".into(), "Mixolydian Modal".into(), "Harmonic Minor".into(), "Atonal / Chromatic".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tension_smoothing_window_ms", "Tonal Tension Curve Moving Average Smoothing Window", 50.0, 2000.0, 350.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dissonance_weighting_scale", "Sensory Dissonance Penalty Multiplier for Minor Seconds and Tritones", 0.5, 3.0, 1.2, "weight", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_route_tension_to_macro", "Route Tension Metric Directly to Master Expression Macro Bus", true, (34, 197, 94)))
        ),
        "EuclideanPolyrhythmGenerator" => Box::new(
            GenericDspNodeUi::new("EuclideanPolyrhythmGenerator", "Multi-Track Bjorklund Euclidean Polyrhythm Pulse Generator HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("track1_pulses", "Track 1 Active Euclidean Pulse Count", 1.0, 32.0, 5.0, "hits", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("track1_steps", "Track 1 Total Cycle Step Length", 1.0, 32.0, 16.0, "steps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("track1_rotation", "Track 1 Phase Step Offset Shift", 0.0, 31.0, 0.0, "steps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("groove_shuffle_amount", "Micro-Timing Swing and Shuffle Percentage", 50.0, 75.0, 54.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stochastic_ghost_note_probability", "Probability of Emitting Low-Velocity Ghost Hits", 0.0, 1.0, 0.15, "%", (34, 197, 94)))
        ),
        "MidiPatternHumanizer" => Box::new(
            GenericDspNodeUi::new("MidiPatternHumanizer", "Gaussian Velocity & Micro-Timing Groove Humanizer Engine HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("timing_jitter_ms", "Random Gaussian Micro-Timing Deviation Standard Deviation", 0.0, 30.0, 4.5, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity_randomization_pct", "Dynamic Velocity Spread and Randomization Range", 0.0, 50.0, 8.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("groove_push_pull_ms", "Deterministic Timing Bias (Negative = Rushed, Positive = Laid Back)", -25.0, 25.0, 0.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("flam_probability_pct", "Probability of Injecting Acoustic Double-Strike Flam Grace Notes", 0.0, 100.0, 10.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("preserve_downbeat_accents", "Lock Measure Downbeat Transient Accents to Strict Tempo Grid", true, (34, 197, 94)))
        ),
        "PitchDriftModulator" => Box::new(
            GenericDspNodeUi::new("PitchDriftModulator", "Analog VCO Thermal Temperature Drift & Wow/Flutter Generator HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("thermal_drift_amount_cents", "Slow Random Walk Thermal Pitch Wander Amplitude", 0.0, 50.0, 8.5, "cents", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("drift_rate_hz", "Temperature Wander Evolution Rate", 0.01, 2.0, 0.15, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wow_flutter_speed_hz", "Capstan Mechanical Wow and Flutter Modulation Frequency", 0.5, 15.0, 5.5, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wow_flutter_depth_cents", "Fast Motor Jitter Wow and Flutter Pitch Deviation", 0.0, 25.0, 3.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("independent_voice_randomization", "De-Correlate Pitch Drift Separately Across Polyphonic Voices", true, (34, 197, 94)))
        ),
        "AutomationRegistry" => Box::new(
            GenericDspNodeUi::new("AutomationRegistry", "Global Sample-Accurate Parameter Automation Registry HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("sample_accurate_interpolation", "Sub-Sample Parameter Curve Interpolation Method", vec!["Hermite Cubic Spline".into(), "Linear Ramp".into(), "Constant Step Hold".into(), "Exponential Bezier".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("curve_thinning_tolerance_pct", "Real-Time Automation Curve Thinning Error Tolerance", 0.01, 5.0, 0.25, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("recording_write_mode", "Automation Hardware Fader Recording Write Mode", vec!["Touch (Release Returns)".into(), "Latch (Hold Last Value)".into(), "Write (Continuous Overwrite)".into(), "Read Only".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("chase_events_on_seek", "Chase Past Automation Keyframes on Playhead Seek", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_active_lanes_budget", "Maximum Real-Time Active Automation Lanes Budget", 16.0, 256.0, 64.0, "lanes", (34, 197, 94)))
        ),
        "FollowAction" => Box::new(
            GenericDspNodeUi::new("FollowAction", "Non-Linear Matrix Clip Launching & Follow Action Evaluator HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("action_a_type", "Primary Follow Action Target (Outcome A)", vec!["Next Clip in Track".into(), "Previous Clip".into(), "Random Clip in Group".into(), "Jump to First Clip".into(), "Stop Playback".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("action_b_type", "Alternative Follow Action Target (Outcome B)", vec!["Stop Playback".into(), "Repeat Current Clip".into(), "Random Clip in Group".into(), "Next Clip in Track".into(), "Jump to Scene Marker".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("action_a_chance_pct", "Probability Weight Ratio Favoring Outcome A Over B", 0.0, 100.0, 70.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("follow_action_time_bars", "Clip Playback Duration Before Triggering Follow Action", 1.0, 32.0, 4.0, "bars", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("launch_quantize_division", "Follow Action Event Launch Quantize Synchronization", vec!["1 Bar (Downbeat)".into(), "1/2 Note".into(), "1/4 Note".into(), "1/8 Note (Groove)".into(), "Immediate (Unquantized)".into()], 0, (34, 197, 94)))
        ),
        "HarmonicContext" => Box::new(
            GenericDspNodeUi::new("HarmonicContext", "Global Harmonic Bus Key, Scale & Tonal Gravity Bridge HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("global_root_note", "Global Harmonization Tonic Root Anchor Pitch", vec!["C".into(), "C#".into(), "D".into(), "D#".into(), "E".into(), "F".into(), "F#".into(), "G".into(), "G#".into(), "A".into(), "A#".into(), "B".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("global_scale_type", "Global Modal Pitch-Class Hierarchy & Scale Set", vec!["Major / Ionian".into(), "Natural Minor / Aeolian".into(), "Harmonic Minor".into(), "Dorian".into(), "Mixolydian".into(), "Pentatonic Minor".into(), "Bhairav Raga".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tonal_gravity_pull_strength", "Harmonic Tonal Gravity Pull & Degree Attractor Force", 0.0, 1.0, 0.65, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("chord_remapping_behavior", "Non-Diatonic Note Quantization & Remapping Rule", vec!["Force Diatonic Nearest Degree".into(), "Pitch Shift Transpose".into(), "Harmonize Dyad".into(), "Bypass Scale Filter".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("broadcast_to_dsp_modulators", "Stream Tonal Tension Metrics to DSP Modulation Matrix", true, (34, 197, 94)))
        ),
        "IsomorphicVoiceState" => Box::new(
            GenericDspNodeUi::new("IsomorphicVoiceState", "Polyphonic Microtonal Voice & Isomorphic Key Layout HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("isomorphic_layout_pattern", "Hexagonal Geometric Keyboard Note Grid Architecture", vec!["Wicki-Hayden Hexagonal (Minor3/Major3)".into(), "Harmonic Table (Major3/Fifth)".into(), "Janko Piano Layout".into(), "Bosquet 19-Tone Matrix".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_polyphonic_voices", "Maximum Dynamic Polyphonic Voice Pool Allocation", 1.0, 32.0, 12.0, "voices", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pitch_bend_range_semitones", "Per-Voice Continuous MPE Pitch Bend Range", 1.0, 48.0, 24.0, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("mpe_pressure_expression_curve", "Per-Note Aftertouch Pressure Dynamic Response Curve", vec!["Linear 1:1 Response".into(), "Exponential S-Curve".into(), "Logarithmic Feather".into(), "Threshold Gated".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tuning_reference_hz", "Concert Master Pitch Reference Tuning Frequency", 415.0, 466.0, 440.0, "Hz", (34, 197, 94)))
        ),
        "ParamBus" => Box::new(
            GenericDspNodeUi::new("ParamBus", "Lock-Free Atomic Parameter Bus & Modulation Dispatcher HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("active_slots", "Active Parameter Distribution Slots", 1.0, 1024.0, 128.0, "slots", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("smoothing_filter", "Parameter Interpolation Filter Curve", vec!["Bilinear One-Pole".into(), "S-Curve Cubic".into(), "Instant Step (No Smoothing)".into(), "Spring Damper".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("sample_rate_reduction", "Parameter Update Temporal Resolution", vec!["Sample-Accurate (1:1)".into(), "Block-Accurate (Sub-sampled)".into(), "Control Rate 1 kHz".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("broadcast_rate_hz", "Internal Bus Parameter Update Frequency", 100.0, 48000.0, 48000.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("saturation_protect", "Floating-Point Range Clamp Guard", 0.0, 1.0, 1.0, "bool", (34, 197, 94)))
        ),
        "SequenceTrack" => Box::new(
            GenericDspNodeUi::new("SequenceTrack", "Polyphonic Tracker & Step Sequencer Musical Track HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("step_length", "Total Sequence Step Grid Length", vec!["16 Steps".into(), "32 Steps".into(), "64 Steps".into(), "128 Steps".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("time_division", "Clock Step Metric Time Division", vec!["1/16 Standard".into(), "1/8 Straight".into(), "1/16 Triplet".into(), "1/32 Fast".into(), "1/4 Slow".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("swing_percent", "Groove Shuffle Swing Percentage", 50.0, 75.0, 50.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("playback_direction", "Sequence Step Playback Trajectory", vec!["Forward".into(), "Backward".into(), "Ping-Pong".into(), "Random Walker".into(), "Brownian".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("humanize_velocity_range", "Velocity Micro-Variation Jitter", 0.0, 30.0, 5.0, "vel", (34, 197, 94)))
        ),
        "SequenceEvent" => Box::new(
            GenericDspNodeUi::new("SequenceEvent", "Sample-Accurate MIDI & Automation Sequencer Step Event HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("note", "Musical Pitch Note Number", 0.0, 127.0, 60.0, "MIDI", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity", "Note Strike Attack Velocity", 1.0, 127.0, 100.0, "vel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gate_fraction", "Step Duration Gate Length", 0.05, 2.0, 0.80, "gate", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("probability", "Conditional Trigger Probability", 0.0, 1.0, 1.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("ratchet_count", "Step Micro-Ratcheting Subdivisions", vec!["1 (No Ratchet)".into(), "2 (Double)".into(), "3 (Triplet)".into(), "4 (Quad)".into(), "8 (Burst)".into()], 0, (34, 197, 94)))
        ),
        "DrumStepEvent" => Box::new(
            GenericDspNodeUi::new("DrumStepEvent", "Neural AI Percussion Step Trigger & Groove Event HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("voice_select", "Percussive Drum Kit Voice Type", vec!["Kick Drum".into(), "Snare Drum".into(), "Closed Hi-Hat".into(), "Open Hi-Hat".into(), "Clap".into(), "Percussion Tom".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("velocity", "Hit Impact Velocity Intensity", 1.0, 127.0, 110.0, "vel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("probability", "Step Generative Fire Probability", 0.0, 1.0, 1.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("micro_timing_offset_ms", "Micro-Timing Groove Offset", -25.0, 25.0, 0.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("flam_accent", "Double-Hit Flam Transient Accent", 0.0, 1.0, 0.0, "flam", (34, 197, 94)))
        ),
        "TranscribedNote" => Box::new(
            GenericDspNodeUi::new("TranscribedNote", "Neural Pitch Tracking & Audio-to-MIDI Transcription Note HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("pitch_midi", "Estimated Fundamental Note Index", 0.0, 127.0, 60.0, "MIDI", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("frequency_hz", "Exact Detected Fundamental Frequency", 20.0, 5000.0, 261.63, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("onset_confidence", "Transient Onset Detection Confidence", 0.0, 1.0, 0.90, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_bend_cents", "Continuous Vocal Pitch Glide Bend", -100.0, 100.0, 0.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("transcription_model", "Pitch Tracking Neural Backend", vec!["High-Precision Polyphonic".into(), "Fast Monophonic Pitch Tracker".into(), "Percussive Transient Only".into()], 0, (34, 197, 94)))
        ),
        "ClipSlot" => Box::new(
            GenericDspNodeUi::new("ClipSlot", "Live Session Clip Slot & Quantized Launch Trigger HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("launch_quantize", "Global Bar / Beat Launch Quantization", vec!["1 Bar".into(), "1/2 Bar".into(), "1/4 Beat".into(), "1/8 Beat".into(), "None (Instant)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("launch_mode", "Slot Trigger Gate Playback Mode", vec!["Trigger".into(), "Toggle".into(), "Gate".into(), "Repeat".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("playback_speed", "Clip Playback Pitch & Speed Ratio", 0.25, 4.0, 1.0, "x", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("loop_enabled", "Continuous Loop Region Cycling", 0.0, 1.0, 1.0, "bool", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("gain_db", "Clip Level Attenuation & Gain", -36.0, 12.0, 0.0, "dB", (239, 68, 68)))
        ),
        "Scene" => Box::new(
            GenericDspNodeUi::new("Scene", "Master Multi-Track Scene Launch Strip HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("scene_tempo_bpm", "Scene Dedicated Tempo Override", 20.0, 300.0, 120.0, "BPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tempo_override_enable", "Enable Scene-Specific Tempo", 0.0, 1.0, 0.0, "bool", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("time_signature_numerator", "Metric Signature Beats Per Bar", 1.0, 16.0, 4.0, "beats", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("launch_quantize_beats", "Scene Launch Quantization Interval", 0.0, 16.0, 4.0, "beats", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("scene_color_hue", "Visual Scene Identity Color Hue", 0.0, 360.0, 210.0, "deg", (34, 197, 94)))
        ),
        "MarkovMutatorConfig" => Box::new(
            GenericDspNodeUi::new("MarkovMutatorConfig", "Algorithmic Stochastic Markov Pattern Mutator HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("mutation_rate", "Generative Sequence Mutation Probability", 0.0, 1.0, 0.25, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("memory_order", "Markov Chain History Memory Order", 1.0, 4.0, 2.0, "order", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pitch_spread_semitones", "Maximum Pitch Mutation Interval", 0.0, 24.0, 7.0, "semi", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rhythm_subdivision_jitter", "Rhythmic Subdivision Micro-Jitter", 0.0, 1.0, 0.15, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("scale_constraint_mode", "Modal Harmonic Scale Clamping", vec!["Strict Modal Scale".into(), "Chromatic Passing".into(), "Pentatonic Core".into(), "Blues Scale".into()], 0, (34, 197, 94)))
        ),
        "MarkovTransitionMatrix" => Box::new(
            GenericDspNodeUi::new("MarkovTransitionMatrix", "Statistical Markov State Transition Matrix HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("entropy_temperature", "State Selection Boltzmann Entropy Temperature", 0.1, 5.0, 1.0, "temp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("matrix_dimension", "Active Discrete State Matrix Dimension", 2.0, 32.0, 12.0, "states", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("deterministic_seed", "Pseudo-Random Repeatable Generative Seed", 1.0, 99999.0, 42.0, "seed", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diagonal_persistence", "Self-Transition State Persistence Weight", 0.0, 1.0, 0.35, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("normalize_probabilities", "Auto-Normalize Row Probabilities to 1.0", 0.0, 1.0, 1.0, "bool", (34, 197, 94)))
        ),
        "MarkovStepEvent" => Box::new(
            GenericDspNodeUi::new("MarkovStepEvent", "Markov Generative Step Event Trigger HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("target_pitch_midi", "Emitted Markov Melodic Note Pitch", 0.0, 127.0, 60.0, "MIDI", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity_weight", "Note Strike Dynamic Velocity Intensity", 1.0, 127.0, 100.0, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("gate_ratio", "Step Legato / Staccato Gate Duration", 0.05, 2.0, 0.85, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("probability_gate", "Event Execution Probability Barrier", 0.0, 1.0, 0.90, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("articulation_mode", "Step Performance Articulation Type", vec!["Normal Trigger".into(), "Hammer-On / Pull-Off".into(), "Slide Glissando".into(), "Ghost Accent".into()], 0, (34, 197, 94)))
        ),
        "AutomationLane" => Box::new(
            GenericDspNodeUi::new("AutomationLane", "Sample-Accurate Spline Automation Lane HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("lane_bypass", "Bypass Automation Lane Playback", 0.0, 1.0, 0.0, "bool", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("min_value_clamp", "Automation Minimum Output Floor", 0.0, 1.0, 0.0, "norm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_value_clamp", "Automation Maximum Output Ceiling", 0.0, 1.0, 1.0, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("smoothing_time_ms", "Anti-Zipper Parameter Smoothing Filter", 0.0, 50.0, 5.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lane_opacity", "GUI Automation Visual Lane Opacity", 0.1, 1.0, 0.85, "%", (34, 197, 94)))
        ),
        "AutomationCurve" => Box::new(
            GenericDspNodeUi::new("AutomationCurve", "Parametric Automation Bézier Curve Segment HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_tension", "Bézier Spline Curvature Tension Factor", -1.0, 1.0, 0.0, "tens", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("curve_algorithm", "Interpolation Spline Math Model", vec!["Linear Straight".into(), "Cubic Bézier Spline".into(), "Exponential Audio Taper".into(), "Logarithmic Rise".into(), "Hold Step (Square)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("start_value_norm", "Segment Initial Normalized Value", 0.0, 1.0, 0.0, "val", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("end_value_norm", "Segment Terminal Normalized Value", 0.0, 1.0, 1.0, "val", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("duration_beats", "Curve Segment Musical Span Duration", 0.0625, 64.0, 4.0, "beats", (34, 197, 94)))
        ),
        "AutomationPoint" => Box::new(
            GenericDspNodeUi::new("AutomationPoint", "Timeline Automation Coordinate Node HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("point_value", "Normalized Parameter Control Value", 0.0, 1.0, 0.5, "val", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("timestamp_samples", "Timeline Absolute Sample Coordinate", 0.0, 10000000.0, 44100.0, "smp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("handle_tension", "Point Departure Curve Curvature Handle", -1.0, 1.0, 0.0, "tens", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("point_selected", "Point Selected in Graphical Timeline", 0.0, 1.0, 0.0, "bool", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("snap_to_grid", "Quantize Point to Musical Metric Grid", 0.0, 1.0, 1.0, "bool", (34, 197, 94)))
        ),
        "BreathBusSnapshot" => Box::new(
            GenericDspNodeUi::new("BreathBusSnapshot", "Continuous Acoustic Wind Human Breath Pressure Controller HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("breath_pressure", "Normalized Exhalation Air Pressure", 0.0, 1.0, 0.65, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lip_bite_tension", "Embouchure Lip Squeeze Bite Tension", 0.0, 1.0, 0.4, "norm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("flutter_tongue_rate", "Tongue Flutter Flutter-Tongue Rate", 0.0, 40.0, 0.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("vibrato_humanize_depth", "Diaphragm Tremor Humanize Depth", 0.0, 100.0, 25.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("noise_coupling_ratio", "Acoustic Airway Noise Injection", 0.0, 1.0, 0.15, "ratio", (34, 197, 94)))
        ),
        "CadenceBusSnapshot" => Box::new(
            GenericDspNodeUi::new("CadenceBusSnapshot", "Harmonic Progression Tension & Voice-Leading Detector HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("harmonic_tension_index", "Psychoacoustic Harmonic Tension Index", 0.0, 1.0, 0.35, "tens", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("resolution_pull_rate", "Tonal Center Resolution Pull Rate", 0.1, 10.0, 2.5, "sec", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("circle_fifths_distance", "Circle Of Fifths Step Distance", 0.0, 6.0, 1.0, "steps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("voice_leading_parsimony", "Voice Leading Parsimony Smoothness", 0.0, 1.0, 0.85, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("cadence_resolution_type", "Target Harmonic Cadence Archetype", vec!["Authentic (V -> I)".into(), "Plagal (IV -> I)".into(), "Deceptive (V -> vi)".into(), "Half-Cadence (I -> V)".into(), "Phrygian Half".into()], 0, (34, 197, 94)))
        ),
        "RotaryBusSnapshot" => Box::new(
            GenericDspNodeUi::new("RotaryBusSnapshot", "Dual Rotor Leslie Speaker Doppler Shift & Cabinet Horn HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_enum("horn_speed_mode", "Dual Rotor Velocity State", vec!["Brake (Stopped)".into(), "Slow (Chorale)".into(), "Fast (Tremolo)".into()], 2, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("horn_rotor_accel_sec", "Treble Horn Motor Acceleration", 0.2, 5.0, 1.4, "sec", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("drum_rotor_accel_sec", "Bass Drum Wooden Rotor Inertia", 1.0, 10.0, 4.5, "sec", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("doppler_depth_cents", "Acoustic Doppler Pitch Deviation", 0.0, 100.0, 42.0, "cents", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cabinet_mic_angle_deg", "Stereo Microphone Placement Angle", 30.0, 180.0, 90.0, "deg", (168, 85, 247)))
        ),
        "RotaryWaypoint" => Box::new(
            GenericDspNodeUi::new("RotaryWaypoint", "Dual Rotor Leslie Speaker Velocity & Overdrive Waypoint HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("tube_drive_db", "Rotary Tube Overdrive Gain", 0.0, 24.0, 6.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("horn_drum_balance_pct", "Horn vs Drum Acoustic Balance", 0.0, 100.0, 55.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("percussion_decay_ms", "Harmonic Percussion Fast Decay", 50.0, 1000.0, 200.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("speed_state_index", "Rotary Rotor Velocity State", 0.0, 3.0, 1.0, "state", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("drawbar_sub_octave", "16-Foot Sub-Octave Drawbar Level", 0.0, 8.0, 8.0, "step", (34, 197, 94)))
        ),
        "MpeVoiceState" => Box::new(
            GenericDspNodeUi::new("MpeVoiceState", "MIDI Polyphonic Expression Real-Time Voice Telemetry HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("base_note", "MPE Voice Fundamental Note Number", 0.0, 127.0, 60.0, "note", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity", "Initial Strike Note Velocity", 0.0, 1.0, 0.80, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_bend_semitones", "Per-Note Expressive Pitch Bend", -48.0, 48.0, 0.0, "semi", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pressure", "Polyphonic Key Channel Pressure", 0.0, 1.0, 0.35, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("timbre", "MPE Slide Timbre CC74 Brightness", 0.0, 1.0, 0.50, "norm", (34, 197, 94)))
        ),
        "SidechainConfig" => Box::new(
            GenericDspNodeUi::new("SidechainConfig", "Multi-Bus Dynamic Sidechain Matrix Route Topology HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("send_gain", "Sidechain Routing Bus Send Gain", 0.0, 4.0, 1.0, "gain", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("detector_hpf_hz", "Detector Highpass Filter Cutoff", 20.0, 2000.0, 120.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("detector_lpf_hz", "Detector Lowpass Filter Cutoff", 500.0, 20000.0, 8000.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("route_generation", "Atomic Topology Generation Index", 0.0, 1000.0, 1.0, "gen", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("aux_bus_index", "Destination Auxiliary Bus Index", 0.0, 31.0, 0.0, "bus", (34, 197, 94)))
        ),
        "HarmonicTension" => Box::new(
            GenericDspNodeUi::new("HarmonicTension", "Real-Time Harmonic Dissonance & Tonal Distance Telemetry HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("roughness", "Sensory Dissonance Interval Roughness", 0.0, 1.0, 0.25, "disson", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tonal_distance", "Circle-of-Fifths Distance from Tonic", 0.0, 1.0, 0.40, "dist", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("total_tension", "Consolidated Harmonic Tension Score", 0.0, 1.0, 0.35, "tens", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("resolution_urgency", "Cadence Resolution Urgency", 0.0, 1.0, 0.50, "urg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("predicted_cadence_type", "Predicted Cadence Resolution Type", 0.0, 3.0, 0.0, "type", (34, 197, 94)))
        ),
        "CadenceEdge" => Box::new(
            GenericDspNodeUi::new("CadenceEdge", "Harmonic Transition Graph Edge & Progression Penalty HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("transition_cost", "Idiomatic Progression Base Cost", 0.0, 10.0, 1.2, "cost", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tension_delta", "Harmonic Tension Change Delta", -1.0, 1.0, -0.3, "delta", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("voice_leading_cost", "Parallel Fifths & Voice-Leading Cost", 0.0, 5.0, 0.8, "cost", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cadence_resolution_type", "Cadence Resolution Classification", 0.0, 3.0, 0.0, "cad", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chord_affinity", "Target Chord Root Affinity Weight", 0.0, 1.0, 0.75, "wt", (34, 197, 94)))
        ),
        "HarmonicPathStep" => Box::new(
            GenericDspNodeUi::new("HarmonicPathStep", "Resolved Cadence Path Step & 4-Voice Voicing Inspector HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("root_step", "Chord Root Degree Relative to Tonic", 0.0, 11.0, 0.0, "step", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chord_tension", "Inherent Chord Tension Level", 0.0, 1.0, 0.15, "tens", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("voice_leading_cost", "Step Voice-Leading Penalty Metric", 0.0, 10.0, 1.5, "cost", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bass_voicing_pitch", "Bass Voice Semitone Step", 24.0, 60.0, 36.0, "midi", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("soprano_voicing_pitch", "Soprano Voice Semitone Step", 60.0, 96.0, 72.0, "midi", (34, 197, 94)))
        ),
        "HexCoordinate" => Box::new(
            GenericDspNodeUi::new("HexCoordinate", "Isomorphic Hexagonal Lattice Pitch Coordinate Router HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("coord_q", "Hexagonal Axial Coordinate Q", -64.0, 64.0, 0.0, "q", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("coord_r", "Hexagonal Axial Coordinate R", -64.0, 64.0, 0.0, "r", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("redundant_s", "Cube Coordinate S (-Q - R)", -64.0, 64.0, 0.0, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("distance_from_origin", "Lattice Distance from Origin", 0.0, 64.0, 0.0, "dist", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("layout_generator_scale", "Pitch Class Generator Scale Steps", 1.0, 31.0, 7.0, "steps", (34, 197, 94)))
        ),
        "FastPrng" => Box::new(
            GenericDspNodeUi::new("FastPrng", "Non-Allocating 32-Bit XorShift Noise & Chaos HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("prng_seed", "32-Bit XorShift Pseudo-Random Seed", 1.0, 4294967295.0, 1420333315.0, "seed", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("noise_density", "Stochastic Pulse Emission Density", 0.01, 1.0, 0.85, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pink_filter_slope", "Spectral Noise Coloring Pink/Brownian Rolloff", -12.0, 0.0, -3.0, "dB/oct", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("entropy_injection_rate", "Audio Thread Entropy Injection Cadence", 10.0, 1000.0, 250.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("amplitude_rms_target", "Generated Noise Target RMS Level", -60.0, 0.0, -18.0, "dBFS", (34, 197, 94)))
        ),
        "ExtractedChordEvent" => Box::new(
            GenericDspNodeUi::new("ExtractedChordEvent", "Polyphonic Audio-to-MIDI Chord Extractor HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("root_pitch", "Extracted Chord Fundamental Root MIDI Pitch", 0.0, 127.0, 60.0, "MIDI", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("detection_confidence", "Polyphonic Harmonic Detection Certainty", 0.0, 1.0, 0.92, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chord_complexity", "Detected Harmonic Extension & Color Complexity", 1.0, 5.0, 1.0, "ext", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("voicing_spread_octaves", "Chord Voicing Interval Spread", 0.5, 4.0, 1.5, "oct", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("harmonic_entropy", "Polyphonic Spectral Roughness & Ambiguity", 0.0, 1.0, 0.15, "entr", (34, 197, 94)))
        ),
        "EegBands" => Box::new(
            GenericDspNodeUi::new("EegBands", "BCI Neural Brainwave Spectral Bands HUD", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("delta_band_power", "Delta Brainwave Deep Sleep Power (0.5-3.5 Hz)", 0.0, 1.0, 0.20, "norm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("theta_band_power", "Theta Meditative Twilight Power (4.0-7.5 Hz)", 0.0, 1.0, 0.20, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("alpha_band_power", "Alpha Relaxed Focus Power (8.0-12.5 Hz)", 0.0, 1.0, 0.50, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("beta_band_power", "Beta Active Cognitive Power (13.0-30.0 Hz)", 0.0, 1.0, 0.30, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("gamma_band_power", "Gamma High-Frequency Perception Power (30-100 Hz)", 0.0, 1.0, 0.10, "norm", (34, 197, 94)))
        ),
        "ClapMpeEvent" => Box::new(
            GenericDspNodeUi::new("ClapMpeEvent", "CLAP Multi-Dimensional Polyphonic Expression Event", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("target_note_id", "MPE Target Note Identifier", 0.0, 127.0, 60.0, "note", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("timbre_brightness", "Timbre Slide Brightness CC74", 0.0, 1.0, 0.5, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pressure_depth", "Polyphonic Key Pressure / Aftertouch", 0.0, 1.0, 0.0, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_bend_semitones", "Per-Note Pitch Bend Deflection", -48.0, 48.0, 0.0, "st", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("release_velocity", "Key Release Velocity Sensitivity", 0.0, 1.0, 0.64, "norm", (34, 197, 94)))
        ),
        "ClapSampleAccurateAutomation" => Box::new(
            GenericDspNodeUi::new("ClapSampleAccurateAutomation", "CLAP Sample-Accurate Automation Ramp Interpolator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("sample_offset", "Sample In-Block Precise Offset", 0.0, 1024.0, 0.0, "samples", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_normalized_value", "Destination Parameter Normalized Value", 0.0, 1.0, 0.75, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("interpolation_curve", "Automation Curve Trajectory", vec!["Linear Ramp".into(), "Cubic Hermite Spline".into(), "Exponential Audio Curve".into(), "S-Curve Sigmoid".into(), "Instantaneous Step".into()], 1, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("slew_time_ms", "Ramp Transition Slew Time", 0.0, 500.0, 2.5, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("sub_sample_smoothing", "Enable Sub-Sample Hermite Anti-Zipper Filter", true, (34, 197, 94)))
        ),
        "HarmonicNode" => Box::new(
            GenericDspNodeUi::new("HarmonicNode", "Riemannian Tonnetz Harmonic Lattice Vertex", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("root_pitch_class", "Pitch Class Chroma", 0.0, 11.0, 0.0, "chroma", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tonnetz_dimension_p", "Parallel P-Transformation Weight", 0.0, 1.0, 0.6, "wt", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tonnetz_dimension_l", "Leading-Tone L-Transformation Weight", 0.0, 1.0, 0.4, "wt", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tonnetz_dimension_r", "Relative R-Transformation Weight", 0.0, 1.0, 0.5, "wt", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("harmonic_entropy", "Information-Theoretic Tonality Entropy", 0.0, 4.0, 1.2, "bits", (34, 197, 94)))
        ),
        "MarkovChain2" => Box::new(
            GenericDspNodeUi::new("MarkovChain2", "Second-Order Algorithmic Markov Melodic Transition Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("stochastic_temperature", "Markov State Transition Randomness", 0.1, 3.0, 0.8, "temp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("memory_depth_history", "Past State History Memory Context", 1.0, 8.0, 2.0, "steps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("scale_constraint_bias", "Scale Degree Attractor Weight", 0.0, 1.0, 0.9, "wt", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("repetition_penalty", "Immediate Pitch Loop Repetition Penalty", 0.0, 1.0, 0.45, "pen", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mutation_rate", "Spontaneous Novelty Exploration Probability", 0.0, 1.0, 0.05, "prob", (34, 197, 94)))
        ),
        "MidiStepEvent" => Box::new(
            GenericDspNodeUi::new("MidiStepEvent", "Micro-Timed Step Sequencer Trigger Event", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("step_index", "Step Position in Sequence", 1.0, 64.0, 1.0, "step", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("micro_timing_offset_ticks", "Micro-Timing Groove Shift", -120.0, 120.0, 0.0, "ticks", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gate_length_percent", "Gate Duration Duty Cycle", 5.0, 200.0, 75.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("event_velocity", "Step Output Trigger Velocity", 0.0, 127.0, 100.0, "vel", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("ratchet_count", "Sub-Division Ratchet Burst Multiplier", 1.0, 8.0, 1.0, "bursts", (34, 197, 94)))
        ),
        "ModulationAssignment" => Box::new(
            GenericDspNodeUi::new("ModulationAssignment", "Dynamic Modulation Matrix Routing Crosspoint", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("amount", "Modulation Depth / Attenuation Scale", -1.0, 1.0, 0.5, "scale", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("transfer_curve", "Transfer Curve Nonlinearity", vec!["Linear".into(), "Exponential".into(), "Logarithmic".into(), "S-Curve".into(), "Threshold Gate".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("smoothing_ms", "Modulation Signal Slew Smoothing", 0.0, 250.0, 5.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("bipolar_operation", "Center Signal to Bipolar Range (-1 to +1)", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bypass_route", "Temporary Modulation Bypass", false, (34, 197, 94)))
        ),
        "ModulationTarget" => Box::new(
            GenericDspNodeUi::new("ModulationTarget", "Destination Parameter Modulation Endpoint", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("base_value", "Base Unmodulated Parameter Value", 0.0, 1.0, 0.5, "norm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("min_clamp_bound", "Hard Minimum Range Bound", 0.0, 1.0, 0.0, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_clamp_bound", "Hard Maximum Range Bound", 0.0, 1.0, 1.0, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("summing_mode", "Modulator Summing Topology", vec!["Additive Sum".into(), "Multiplicative Ring".into(), "Maximum Priority".into(), "Minimum Restrict".into(), "Exponential Mod".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("slew_filter_hz", "Low-Pass Anti-Aliasing Modulation Filter", 1.0, 500.0, 120.0, "Hz", (34, 197, 94)))
        ),
        "PadTriggerEvent" => Box::new(
            GenericDspNodeUi::new("PadTriggerEvent", "Tactile Performance Pad Strike & Pressure Event", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Initial Strike Impact Velocity", 0.0, 127.0, 96.0, "vel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_acceleration", "Initial Strike Sensor G-Force Impulse", 1.0, 50.0, 12.5, "G", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("continuous_pressure", "Polyphonic Continuous Z-Axis Force", 0.0, 1.0, 0.0, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("off_axis_position", "X/Y Sensor Strike Center Deflection", -1.0, 1.0, 0.0, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("retrigger_mask_ms", "Debounce Retrigger Suppress Window", 1.0, 50.0, 8.0, "ms", (34, 197, 94)))
        ),
        "PatternClip" => Box::new(
            GenericDspNodeUi::new("PatternClip", "Polyphonic Timeline Pattern Clip Matrix", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("clip_length_beats", "Total Clip Duration in Beats", 0.25, 64.0, 16.0, "beats", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("loop_start_beat", "Loop Playback In-Point Offset", 0.0, 64.0, 0.0, "beats", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("launch_quantization", "Launch Sync Trigger Grid", vec!["Global Bar".into(), "1/2 Bar".into(), "1/4 Beat".into(), "1/8 Note".into(), "1/16 Note".into(), "None None".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transpose_semitones", "Real-Time Pattern Clip Transposition", -36.0, 36.0, 0.0, "st", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("groove_shuffle_percent", "Global Groove Swing Percentage", 0.0, 75.0, 0.0, "%", (34, 197, 94)))
        ),
        "ModulationTargetId" => Box::new(
            GenericDspNodeUi::new("ModulationTargetId", "Matrix Routing Target Slot & Modulation Identifier", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("target_slot_index", "Target Destination Slot Index", 0.0, 128.0, 1.0, "slot", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bipolar_depth", "Modulation Excursion Scaler", -1.0, 1.0, 0.5, "mod", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("smoothing_ms", "Route Slew Low-Pass Filter", 0.0, 250.0, 5.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lag_compensation_samples", "Phase Lag Pre-Delay Compensation", 0.0, 512.0, 0.0, "samples", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("route_active", "Enable Modulation Coupling", true, (34, 197, 94)))
        ),
        "AtomicParam" => Box::new(
            GenericDspNodeUi::new("AtomicParam", "Lock-Free Atomic Thread-Safe Parameter Bus Cell", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("normalized_value", "Inter-Thread Shared Normalized Level", 0.0, 1.0, 0.5, "norm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("slew_rate_ms", "Lock-Free Atomic Slew Time Constant", 0.1, 500.0, 10.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("quantize_bits", "Atomic Bit Depth Resolution", vec!["32-bit Float Continuous".into(), "14-bit High-Res MIDI".into(), "10-bit Standard".into(), "7-bit Legacy MIDI".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("lock_free_guard", "Enforce Real-Time Wait-Free Guard", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("modulation_depth", "External Modulation Excursion Depth", 0.0, 1.0, 0.0, "mod", (34, 197, 94)))
        ),
        "AutomationEvent" => Box::new(
            GenericDspNodeUi::new("AutomationEvent", "Sub-Sample Timeline Parameter Automation Point", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("frame", "Timeline Absolute Sample Timestamp", 0.0, 10000000.0, 0.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("value", "Target Parameter Normalized Level", 0.0, 1.0, 0.5, "val", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("curve_tension", "Bezier Spline Curvature Tension", -1.0, 1.0, 0.0, "tension", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("snap_grid", "Quantize Breakpoint to Beat Grid", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enabled", "Breakpoint Active Execution Flag", true, (34, 197, 94)))
        ),
        "AutomationEventBuffer" => Box::new(
            GenericDspNodeUi::new("AutomationEventBuffer", "Lock-Free Real-Time Automation Event Ring Buffer", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("count", "Instantaneous Queued Event Count", 0.0, 1024.0, 16.0, "events", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("capacity", "Circular Ring Buffer Allocation Capacity", 64.0, 4096.0, 512.0, "events", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lookahead_frames", "Predictive Spline Lookahead Window", 0.0, 512.0, 64.0, "frames", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("interpolation_mode", "Automation Point Interpolation Filter", vec!["Linear Ramp".into(), "Hermite Cubic Spline".into(), "Exponential S-Curve".into(), "Instantaneous Step".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("drop_overrun_events", "Overrun Buffer Discard Recovery", false, (34, 197, 94)))
        ),
        _ => return None,
    };
    Some(node)
}
