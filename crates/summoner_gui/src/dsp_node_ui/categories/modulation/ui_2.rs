// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "Chord" => Box::new(
            GenericDspNodeUi::new("Chord", "Neo-Riemannian Tonnetz Harmonic Chord Voicing", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("root_step", "Chromatic Root Scale Step (0-11)", 0.0, 11.0, 0.0, "semi", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("chord_quality", "Harmonic Triad & 7th Quality", vec!["Major Triad".into(), "Minor Triad".into(), "Dominant 7th".into(), "Major 7th".into(), "Minor 7th".into(), "Diminished".into(), "Augmented".into(), "Half-Diminished 7th".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("inversion", "Harmonic Voice Inversion", vec!["Root Position".into(), "1st Inversion (6)".into(), "2nd Inversion (6/4)".into(), "3rd Inversion (4/2)".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("voice_spread", "Polyphonic Voicing Register Spread", 0.0, 24.0, 12.0, "semi", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("strum_delay_ms", "Humanized Note Strum Arpeggiation", 0.0, 100.0, 12.5, "ms", (34, 197, 94)))
        ),
        "Scale" => Box::new(
            GenericDspNodeUi::new("Scale", "Microtonal & Chromatic Scale Tuning Geometry", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_log("tonic_frequency_hz", "Concert Root Tonic Frequency", 20.0, 2000.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("scale_mode", "Modal Pitch Scale System", vec!["Major (Ionian)".into(), "Natural Minor (Aeolian)".into(), "Dorian".into(), "Phrygian".into(), "Lydian".into(), "Mixolydian".into(), "Harmonic Minor".into(), "Whole Tone".into(), "Pentatonic Minor".into(), "Bohlen-Pierce Non-Octave".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("temperament", "Microtonal Historical Temperament", vec!["12-TET Equal Temperament".into(), "Just Intonation (5-limit)".into(), "Quarter-Comma Meantone".into(), "Pythagorean Pure 5ths".into(), "24-EDO Quarter-Tone".into(), "31-EDO Microtonal".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("octave_ratio", "Formal Octave Equivalence Ratio", 1.5, 3.5, 2.0, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("root_offset_cents", "Microtonal Cent Detuning Offset", -50.0, 50.0, 0.0, "cents", (34, 197, 94)))
        ),
        "NoteEvent" => Box::new(
            GenericDspNodeUi::new("NoteEvent", "Expressive MPE Polyphonic Note Event", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("note_number", "MIDI Note Pitch Number (0-127)", 0.0, 127.0, 60.0, "note", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity", "Note Strike Velocity Amplitude", 0.0, 127.0, 100.0, "vel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("release_velocity", "Note-Off Release Velocity", 0.0, 127.0, 64.0, "rel_vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("microtuning_cents", "Per-Note Microtonal Cent Detune", -100.0, 100.0, 0.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("timbre", "MPE Continuous Y-Axis Timbre Modulation", 0.0, 1.0, 0.5, "val", (34, 197, 94)))
        ),
        "PatternStep" => Box::new(
            GenericDspNodeUi::new("PatternStep", "Step Sequencer Discrete Metric Step Event", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("pitch_semitones", "Step Chromatic Pitch Transposition", -24.0, 24.0, 0.0, "semi", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity", "Step Trigger Velocity Level", 0.0, 127.0, 100.0, "vel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gate_ratio", "Step Gate Duration Ratio", 0.05, 1.0, 0.8, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("probability", "Step Stochastic Trigger Probability", 0.0, 100.0, 100.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("ratchet_count", "Sub-Step Ratcheting Multi-Pulse Count", 1.0, 8.0, 1.0, "pulses", (34, 197, 94)))
        ),
        "PatternNote" => Box::new(
            GenericDspNodeUi::new("PatternNote", "Polyphonic Metric Pattern Note Descriptor", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("pitch", "Scale Degree Pitch Index", 0.0, 127.0, 60.0, "pitch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("duration_beats", "Metric Note Beat Duration", 0.125, 16.0, 1.0, "beats", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("velocity", "Note Strike Dynamics Velocity", 0.0, 127.0, 96.0, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("micro_timing_ms", "Humanized Microtiming Groove Offset", -50.0, 50.0, 0.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chance_percent", "Playback Execution Chance Percentage", 0.0, 100.0, 100.0, "%", (34, 197, 94)))
        ),
        "RotaryGesturePattern" => Box::new(
            GenericDspNodeUi::new("RotaryGesturePattern", "Dual-Rotor Leslie Horn & Drum Acceleration Controller", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("horn_speed_rpm", "High-Frequency Treble Horn Rotor Speed", 0.0, 450.0, 390.0, "RPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("drum_speed_rpm", "Low-Frequency Bass Drum Rotor Speed", 0.0, 400.0, 340.0, "RPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("inertia_seconds", "Speed Change Acceleration Inertia Time", 0.2, 8.0, 2.2, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mic_distance_m", "Stereo Microphone Capture Distance", 0.2, 3.0, 0.75, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("belt_slip_percent", "Mechanical Drive Belt Elastic Slip Ratio", 0.0, 15.0, 2.5, "%", (34, 197, 94)))
        ),
        "RotaryCabinetModel" => Box::new(
            GenericDspNodeUi::new("RotaryCabinetModel", "Leslie Vintage Rotary Speaker Enclosure Cabinet Profile", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("cabinet_topology_mode", "Rotary Cabinet Enclosure Model", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("horn_rotor_acceleration", "Treble Horn Spin Acceleration Time", 0.5, 8.0, 2.2, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bass_drum_acceleration", "Bass Drum Spin Acceleration Time", 1.0, 12.0, 4.8, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tube_preamp_drive_db", "6550 Tube Preamp Saturation Drive", -12.0, 24.0, 6.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mic_distance_meters", "Stereo Microphone Capture Distance", 0.2, 3.0, 0.85, "m", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("stereo_binaural_spread_sync", "Dual Counter-Rotating Stereo Field Sync", true, (16, 185, 129)))
        ),
        "BellowsInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("BellowsInterpolationCurve", "Accordion Bellows Gesture Keyframe Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_type_mode", "Bellows Waypoint Curve Topology", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tension_catmull_rom", "Catmull-Rom Spline Tension Parameter", 0.0, 1.0, 0.5, "tau", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bezier_handle_in_x", "Cubic Bezier Inflow Tangent Handle X", 0.0, 1.0, 0.25, "inX", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bezier_handle_out_x", "Cubic Bezier Outflow Tangent Handle X", 0.0, 1.0, 0.75, "outX", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("smoothing_window_beats", "Sub-Beat Transient Smoothing Window", 0.05, 4.0, 0.25, "beats", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("isochronous_timeline_sync", "Transport Clock Isochronous Quantization Sync", true, (16, 185, 129)))
        ),
        "BowingInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("BowingInterpolationCurve", "Orchestral Cello & Bowing Gesture Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_type_mode", "Bowing Waypoint Curve Topology", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bow_velocity_smoothing", "Bow Stroke Velocity Smoothing Time", 0.001, 0.5, 0.04, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("force_hysteresis_gamma", "Normal Bow Force Gamma Response", 0.5, 3.0, 1.2, "gamma", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bridge_distance_curvature", "Sul Ponticello / Tasto Distance Shape", 0.1, 2.0, 1.0, "curv", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bezier_tangent_angle", "Bow Reversal Tangent Angle", -60.0, 60.0, 0.0, "deg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("continuous_helmholtz_sync", "Helmholtz Wave Stick-Slip Phase Locking", true, (16, 185, 129)))
        ),
        "ClavinetInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("ClavinetInterpolationCurve", "Clavinet Tangent Strike Gesture Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_type_mode", "Tangent Strike Curve Topology", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity_gamma", "Key Strike Velocity Mapping Exponent", 0.2, 3.0, 1.0, "gamma", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("anvil_contact_duration_ms", "Tangent-to-Anvil Metal Dwell Duration", 1.0, 80.0, 15.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("yarn_damping_curve_slope", "Woven Yarn String Damping Envelope", 0.1, 5.0, 1.5, "slope", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("key_release_snap_time_ms", "Return Spring Key Snap Release Duration", 0.5, 40.0, 5.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("tangent_impact_physics_sync", "Sub-Sample Tangent Strike Synchronization", true, (16, 185, 129)))
        ),
        "EpInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("EpInterpolationCurve", "Electric Piano Tine Excitation Gesture Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_type_mode", "EP Tine Strike Curve Topology", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hammer_strike_velocity_exp", "Neoprene Tip Strike Velocity Exponent", 0.5, 3.5, 1.8, "exp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tonebar_coupling_time_ms", "Tonebar Sympathetic Bleed Rise Time", 5.0, 250.0, 45.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pickup_nonlinear_curve_shape", "Variable-Reluctance Pickup Distortion Shape", 0.1, 2.5, 1.0, "shape", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("key_off_damper_time_ms", "Felt Damper Arm Mute Decay Time", 10.0, 500.0, 85.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("asymmetric_tine_dynamics_sync", "Bimodal Tine & Tonebar Phase Alignment", true, (16, 185, 129)))
        ),
        "GlassInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("GlassInterpolationCurve", "Glass Armonica Spindle Rotation Gesture Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_type_mode", "Glass Armonica Waypoint Curve Topology", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spindle_omega_smoothing_s", "Treadle Spindle Angular Smoothing Time", 0.01, 2.0, 0.20, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("finger_pressure_contour_gamma", "Moist Finger Normal Force Gamma Contour", 0.4, 2.5, 1.0, "gamma", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("water_film_damping_slope", "Aqueous Lubricant Boundary Damping Slope", 0.05, 3.0, 0.8, "slope", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("modal_chirp_slew_rate", "Water Level Pitch Detuning Slew Rate", 0.1, 10.0, 1.5, "st/s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("boundary_friction_physics_sync", "Stribeck Friction Boundary Phase Synchronization", true, (16, 185, 129)))
        ),
        "GrandPianoInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("GrandPianoInterpolationCurve", "Concert Grand Escapement Felt Gesture Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_type_mode", "Grand Piano Waypoint Curve Topology", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("escapement_release_speed", "Double Escapement Jack Drop-Off Velocity", 0.1, 1.0, 0.85, "speed", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hammer_felt_hysteresis_exp", "Nonlinear Felt Compression Exponent", 1.5, 4.0, 2.5, "exp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("damper_lift_timeline_curve", "Sustain Damper Rail Lift Trajectory", 0.0, 1.0, 0.0, "lift", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("una_corda_shift_slew_ms", "Una Corda Keyboard Shift Slew Time", 10.0, 400.0, 120.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("three_string_unison_sync", "Tri-Chord Unison Coupling Sync", true, (16, 185, 129)))
        ),
        "HurdyGurdyInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyInterpolationCurve", "Hurdy-Gurdy Rosin Wheel Crank Gesture Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_type_mode", "Hurdy-Gurdy Waypoint Curve Topology", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("crank_wheel_inertia_tau", "Solid Pearwood Wheel Inertia Time Constant", 0.05, 3.0, 0.45, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chien_pressure_response_curve", "Buzzing Chien Pressure Response Curve", 0.2, 3.0, 1.0, "gamma", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("drone_damping_transition_ms", "Drone String Tangent Mute Transition", 5.0, 200.0, 35.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rosin_stick_slip_slew_rate", "Rosin Stick-Slip Dynamic Slew Rate", 0.1, 20.0, 4.0, "rate", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("percussive_coup_de_poignet_sync", "Coup de Poignet Wrist Snap Transient Sync", true, (16, 185, 129)))
        ),
        "KotoInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("KotoInterpolationCurve", "Koto Tsume Pluck & Ji Bridge Gesture Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_type_mode", "Koto Articulation Curve Topology", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tsume_strike_attack_tau_ms", "Ivory Tsume Pick Attack Transient Duration", 0.5, 30.0, 3.5, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("oshite_bend_slew_semitones_s", "Oshite Left-Hand Press Slew Rate", 0.5, 24.0, 6.0, "st/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bridge_sliding_damping_slope", "Movable Ji Bridge Friction Damping Slope", 0.1, 4.0, 1.2, "slope", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("hiki_iro_vibrato_envelope", "Hiki-Iro Pull Vibrato Modulation Depth", 0.0, 1.0, 0.5, "vib", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("dual_polarization_string_sync", "In-Plane & Out-of-Plane Polarization Sync", true, (16, 185, 129)))
        ),
        "MalletInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("MalletInterpolationCurve", "Tuned Mallet Percussion Strike Gesture Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_type_mode", "Mallet Strike Curve Topology", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_hardness_ramp_exp", "Dynamic Velocity-to-Hardness Exponent", 0.5, 3.0, 1.5, "exp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("radial_position_interpolation", "Center-to-Rim Strike Trajectory Position", 0.0, 1.0, 0.35, "pos", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("resonator_tube_bleed_tau_ms", "Tuned Resonator Tube Inrush Decay Time", 10.0, 1000.0, 180.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("damped_dead_stroke_cutoff_ms", "Dead Stroke Damped Contact Cutoff Time", 2.0, 150.0, 25.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("modal_dispersion_vector_sync", "Harmonic Mode Phase Coherence Sync", true, (16, 185, 129)))
        ),
        "LuaRandomEngine" => Box::new(
            GenericDspNodeUi::new("LuaRandomEngine", "Lua Deterministic Chaos & PRNG Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("distribution_algorithm", "PRNG Distribution Curve", 0.0, 4.0, 0.0, "dist", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("random_seed_offset", "Deterministic Integer Random Seed", 1.0, 65535.0, 1337.0, "seed", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("entropy_injection_rate", "Dynamic Entropy Injection Rate", 0.0, 100.0, 12.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("brownian_motion_inertia", "Brownian Random Walk Inertia Slope", 0.0, 1.0, 0.45, "slope", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chaos_attractor_lyapunov", "Lyapunov Exponent / Chaos Scaling", 0.1, 5.0, 1.2, "exp", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("quantum_seed_entanglement", "Synchronize Seed with Transport Bar", true, (16, 185, 129)))
        ),
        "LuaTimer" => Box::new(
            GenericDspNodeUi::new("LuaTimer", "Lua Sample-Accurate Timing & Clock Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("time_base_sync_mode", "Clock Synchronization Source", 0.0, 4.0, 0.0, "sync", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("timer_frequency_hz", "Free-Running Timer Repetition Frequency", 0.01, 100.0, 4.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tempo_division_ratio", "Musical Beat Sub-Division Multiplier", 0.125, 32.0, 1.0, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("jitter_attenuation_damping", "Phase Jitter Lowpass Filter Smoothing", 0.0, 1.0, 0.85, "damp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("swing_shuffle_percentage", "Groove Swing Sub-Beat Delay Percentage", 50.0, 75.0, 50.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("phase_reset_on_transport_start", "Hard Phase Reset on DAW Playback Trigger", true, (16, 185, 129)))
        ),
        "LuaCoroutinePattern" => Box::new(
            GenericDspNodeUi::new("LuaCoroutinePattern", "Lua Coroutine Algorithmic Pattern Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("pattern_yield_quantization", "Coroutine Resume Step Quantization", 0.0, 4.0, 0.0, "quant", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pattern_length_steps", "Sequence Loop Cycle Length In Steps", 1.0, 64.0, 16.0, "steps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("recursion_stack_depth", "Maximum Nested Generator Depth", 1.0, 16.0, 4.0, "depth", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stochastic_mutation_chance", "Algorithmic Step Mutation Probability", 0.0, 1.0, 0.15, "prob", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("gate_pulse_width_percent", "Trigger Gate Output Duration Duty Cycle", 5.0, 95.0, 65.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("polyphonic_tuple_yielding", "Support Simultaneous Multi-Pitch Polyphonic Yields", true, (16, 185, 129)))
        ),
        "RagaScaleTuning" => Box::new(
            GenericDspNodeUi::new("RagaScaleTuning", "Classical Indian Raga 22-Shruti Microtonal Tuning Matrix", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("selected_raga_scale", "Classical Raga Just-Intonation Scale", 0.0, 5.0, 0.0, "raga", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sa_tonic_reference_hz", "Shadja (Sa) Fundamental Tonic Base Pitch", 110.0, 440.0, 138.59, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("komal_re_microtonal_cents", "Komal Rishabh (re) Microtonal Flat Detuning", 90.0, 135.0, 112.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("teevra_ma_sharp_cents", "Teevra Madhyam (Ma) Augmented Fourth Pitch", 570.0, 630.0, 610.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tanpura_drone_coupling", "Continuous Tanpura Drone String Harmonization", 0.0, 1.0, 0.6, "gain", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_gamaka_ornament_glide", "Microtonal Gamaka Oscillatory Pitch Glide", true, (14, 165, 233)))
        ),
        "KotoTuningSchema" => Box::new(
            GenericDspNodeUi::new("KotoTuningSchema", "Traditional 13-String Japanese Koto Modal Tuning Schema", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("koto_modal_schema", "Traditional 13-String Koto Modal Scale", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ichi_no_o_root_pitch_hz", "First String (Ichi-no-O) Root Fundamental", 130.0, 330.0, 220.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("left_hand_oshi_ite_semitones", "Oshi-Ite Left-Hand String Press Range", 1.0, 4.0, 2.0, "semi", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("silk_string_elastic_nonlinearity", "Traditional Yellow Silk String Stretch Compliance", 0.05, 0.5, 0.22, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_ji_bridge_coupling", "Inter-String Mutual Coupling Across Soundboard", 0.0, 1.0, 0.45, "gain", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_tsume_ivory_pick_click", "Model Curved Ivory Finger Tsume Plectrum Click", true, (14, 165, 233)))
        ),
        "CadenceResolutionType" => Box::new(
            GenericDspNodeUi::new("CadenceResolutionType", "Harmonic Cadence Progression & Chord Resolution Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("harmonic_cadence_mode", "Harmonic Cadence Progression Type", 0.0, 5.0, 0.0, "prog", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cadence_resolution_tempo_bpm", "Cadence Progression Tempo / Pacing", 40.0, 240.0, 120.0, "BPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("voice_leading_smoothness", "Voice Leading Minimal Distance Metric", 0.0, 1.0, 0.85, "smooth", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tension_suspension_hold_beats", "Dissonance Suspension Duration", 0.25, 4.0, 1.0, "beats", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("harmonic_spread_octaves", "Multi-Voice Spatial / Harmonic Spread", 1.0, 4.0, 2.5, "oct", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_picardy_third_major_lift", "Resolve Minor Keys with Picardy Major Third", true, (14, 165, 233)))
        ),
        "ChordQuality" => Box::new(
            GenericDspNodeUi::new("ChordQuality", "Modal Chord Quality & Polyphonic Voicing Matrix", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("chord_harmonic_quality", "Harmonic Chord Quality Archetype", 0.0, 7.0, 3.0, "chord", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("inversion_voicing_shift", "Chord Inversion Register Shift", 0.0, 3.0, 0.0, "inv", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("microtonal_just_intonation_cents", "Pure Just Intonation Thirds Tuning", -16.0, 16.0, -13.7, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("voicing_openness_drop2", "Drop-2 Open Voicing Dispersion", 0.0, 1.0, 0.50, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cluster_dissonance_factor", "Close Semitone Cluster Harmonic Friction", 0.0, 1.0, 0.15, "fric", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("auto_voice_leading_damping", "Damp Resonance Rings on Chord Changes", true, (14, 165, 233)))
        ),
        "VibratoChorusMode" => Box::new(
            GenericDspNodeUi::new("VibratoChorusMode", "Electromechanical Scanner Vibrato & Chorus Multi-Stage Matrix", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("scanner_vibrato_chorus_stage", "Scanner Vibrato & Chorus Dial Selection", 0.0, 6.0, 5.0, "stage", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("scanner_rotor_speed_hz", "Mechanical Scanner Rotor Rotation Speed", 4.0, 10.0, 6.85, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("scanner_depth_delay_ms", "Delay Line Total Phase Shift Depth", 0.5, 8.0, 2.8, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wet_dry_chorus_mix_ratio", "Dry Organ to Vibrato Summing Mix", 0.0, 1.0, 0.50, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("box_enclosure_acoustic_spread", "Stereo Phase Offset for Dual Channels", 0.0, 180.0, 90.0, "deg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("simulate_scanner_contact_flutter", "Simulate Mechanical Rotor Brush Contact Noise", true, (14, 165, 233)))
        ),
        "EnvState" => Box::new(
            GenericDspNodeUi::new("EnvState", "5-Stage Multi-Segment Envelope Phase State Controller & Monitor", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("envelope_phase_state", "Current Active Envelope Stage Phase", 0.0, 4.0, 0.0, "phase", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("attack_phase_time_ms", "Attack Segment Rising Duration", 0.1, 10000.0, 15.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("decay_phase_time_ms", "Decay Segment Falling Duration", 1.0, 10000.0, 120.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sustain_phase_level_ratio", "Sustain Plateau Held Amplitude", 0.0, 1.0, 0.70, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("release_phase_time_ms", "Release Segment Tail Duration", 1.0, 15000.0, 350.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_exponential_stage_curves", "Render Natural Analog Exponential Curves", true, (14, 165, 233)))
        ),
        "ExpressionCurveType" => Box::new(
            GenericDspNodeUi::new("ExpressionCurveType", "MPE Multi-Dimensional Polyphonic Expression Dynamic Curve Shaper", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("expression_curve_geometry", "Mathematical Transfer Curve Geometry", 0.0, 3.0, 3.0, "curve", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("curve_curvature_gamma", "Curvature Non-Linearity Gamma Exponent", 0.1, 10.0, 2.2, "gamma", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("deadzone_initial_threshold", "Initial Touch Deadband Threshold", 0.0, 0.25, 0.03, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("maximum_saturation_ceiling", "Maximum Saturation Output Ceiling", 0.75, 1.0, 0.98, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("per_finger_pressure_slew_rate_ms", "Per-Finger Pressure Smoothing Slew Rate", 0.5, 100.0, 8.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_bipolar_pitch_curve_mirroring", "Symmetrical Bipolar Pitch Bend Mirroring", true, (14, 165, 233)))
        ),
        "LfoShape" => Box::new(
            GenericDspNodeUi::new("LfoShape", "Multi-Waveform Low-Frequency Modulation Oscillator Shaper", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("lfo_oscillator_shape", "LFO Primary Modulation Waveform", 0.0, 3.0, 0.0, "shape", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lfo_rate_frequency_hz", "LFO Speed / Modulation Cycling Rate", 0.01, 100.0, 2.5, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lfo_phase_offset_deg", "Cycle Starting Phase Angle Offset", 0.0, 360.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("symmetry_pulse_width_ratio", "Waveform Symmetry / Pulse-Width Duty Cycle", 0.05, 0.95, 0.50, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("random_snh_smooth_slew_ms", "Sample & Hold Stepped Transition Slew", 0.0, 200.0, 15.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_bpm_beat_tempo_sync", "Lock Frequency to DAW Master Song BPM", true, (14, 165, 233)))
        ),
        "ModulationCurve" => Box::new(
            GenericDspNodeUi::new("ModulationCurve", "Modulation Transfer Curve Transformation & Non-Linear Shaper", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_transformation_shape", "Mathematical Transformation Curve Shape", 0.0, 4.0, 4.0, "geom", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("curve_bipolar_bias", "Modulation Signal Bipolar DC Bias Offset", -1.0, 1.0, 0.0, "bias", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("curvature_depth_intensity", "Curvature Non-Linearity Depth Scaling", 0.0, 2.0, 1.0, "depth", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("smoothing_slew_ms", "Post-Shaping Lowpass Slew Filter Time", 0.1, 100.0, 5.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("deadzone_center_threshold", "Zero-Crossing Center Deadband Threshold", 0.0, 0.5, 0.02, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_bipolar_output_mirroring", "Symmetrical Bipolar Curve Mirroring", true, (14, 165, 233)))
        ),
        "ModulationSourceId" => Box::new(
            GenericDspNodeUi::new("ModulationSourceId", "Modulation Matrix Signal Source Selector & Bus Dispatcher", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("active_source_type", "Modulation Signal Generator Type", 0.0, 5.0, 0.0, "src", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("source_channel_index", "Modulator Instance / Channel Sub-Index", 0.0, 15.0, 0.0, "idx", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("scaling_attenuation_ratio", "Modulation Bus Scaling Gain & Phase", -2.0, 2.0, 1.0, "gain", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dc_offset_injection", "Direct Current (DC) Offset Voltage Level", -1.0, 1.0, 0.0, "offset", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sample_and_hold_clock_hz", "Sample & Hold Quantization Clock Rate", 0.0, 1000.0, 0.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_zero_lag_direct_bus_stream", "Direct Zero-Allocation Audio-Rate Modulation", true, (14, 165, 233)))
        ),
        "RingModWaveform" => Box::new(
            GenericDspNodeUi::new("RingModWaveform", "Four-Quadrant Multiplier Carrier Waveform Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("carrier_waveform_type", "Ring Modulator Internal Carrier Waveform", 0.0, 3.0, 0.0, "wave", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("carrier_frequency_hz", "Internal Carrier Center Frequency", 0.5, 8000.0, 440.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("carrier_feedthrough_bleed_db", "Analog Circuit Carrier Bleedthrough Level", -96.0, 0.0, -60.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("ring_mod_depth_mix", "Ring Modulation Wet/Dry Blend Ratio", 0.0, 1.0, 0.85, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("envelope_frequency_follow_amt", "Dynamic Input Envelope Pitch Tracking", -2.0, 2.0, 0.0, "amt", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_quadrature_hilbert_ssb", "Single Sideband (SSB) Frequency Shifting", false, (14, 165, 233)))
        ),
        "RotarySpeed" => Box::new(
            GenericDspNodeUi::new("RotarySpeed", "Leslie Electromechanical Rotary Speaker Speed Governor", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("rotary_operational_speed", "Rotary Motor Speed State", 0.0, 3.0, 2.0, "speed", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("horn_acceleration_time_sec", "High-Frequency Treble Horn Ramp Time", 0.2, 5.0, 1.2, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("drum_acceleration_time_sec", "Low-Frequency Bass Rotor Drum Ramp Time", 0.5, 10.0, 4.5, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("doppler_pitch_deviation_cents", "Maximum Doppler Frequency Shift Depth", 0.0, 100.0, 35.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cabinet_mic_angle_spread", "Stereo Virtual Microphone Spread Angle", 30.0, 180.0, 90.0, "deg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dual_counter_rotation", "Dual Horn Counter-Rotating Phase Motion", true, (14, 165, 233)))
        ),
        "ArpDirection" => Box::new(
            GenericDspNodeUi::new("ArpDirection", "Real-Time MIDI Arpeggiator Step Trajectory & Direction Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("arpeggiator_direction_mode", "Arpeggiator Step Trajectory Pattern", 0.0, 5.0, 1.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("octave_range_expansion", "Arpeggiator Octave Transposition Range", 1.0, 4.0, 1.0, "oct", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("note_gate_duration_ratio", "Note Gate Length Subdivision Ratio", 0.1, 1.0, 0.85, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rate_subdivision_beats", "Arpeggiator Step Beat Subdivision Rate", 0.0625, 1.0, 0.25, "beats", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("swing_accent_intensity", "Groove Shuffle Swing Micro-Timing Offset", 0.0, 1.0, 0.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_chord_hold_latch", "Latch Held Keys into Continuous Sequence", true, (14, 165, 233)))
        ),
        "GrooveTemplate" => Box::new(
            GenericDspNodeUi::new("GrooveTemplate", "Micro-Timing Shuffle & Velocity Swing Humanization Template", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("microtiming_shuffle_swing", "Micro-Timing Swing Percentage Deviation", 50.0, 75.0, 54.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("even_subdivision_delay_ticks", "Even Beat Subdivision Delay Tick Offset", -48.0, 48.0, 6.0, "ticks", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("velocity_accent_humanization", "Dynamic Velocity Accent Humanization Depth", 0.0, 40.0, 12.0, "vel", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("push_pull_groove_offset_ms", "Track Groove Push / Pull Micro-Offset Time", -30.0, 30.0, 0.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("template_groove_quantize_strength", "Groove Template Attraction Pull Intensity", 0.0, 100.0, 80.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dilla_unquantized_organic_drift", "Enable J Dilla Unquantized Natural Drift", true, (14, 165, 233)))
        ),
        "MarkovOrder" => Box::new(
            GenericDspNodeUi::new("MarkovOrder", "Higher-Order Markov Chain Sequence Mutator Conditioning Engine", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("markov_chain_model_order", "Markov Sequence History Conditioning Order", 2.0, 3.0, 2.0, "order", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transition_temperature_scaling", "Transition Matrix Probability Temperature", 0.1, 3.0, 0.85, "temp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("entropy_pruning_threshold", "Unlikely Transition Cutoff Probability", 0.001, 0.1, 0.01, "prob", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fallback_uniform_stochastic_bias", "Stochastic Random Jitter Fallback Weight", 0.0, 0.5, 0.05, "bias", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("context_history_lookback_steps", "Preceding Step History Ring Buffer Depth", 2.0, 8.0, 3.0, "steps", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_learned_transition_matrix_caching", "Cache Learned Pattern Transitions to Disk", true, (14, 165, 233)))
        ),
        "MutationStrategy" => Box::new(
            GenericDspNodeUi::new("MutationStrategy", "Algorithmic Generative Sequence Mutation Strategy Selection", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("generative_algorithm_strategy", "Algorithmic Sequence Mutation Algorithm", 0.0, 3.0, 1.0, "strat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ratchet_subdivision_factor", "Step Ratchet Repetition Multiplication", 2.0, 8.0, 4.0, "subdiv", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("euclidean_pulse_distribution", "Bjorklund Euclidean Active Pulse Count", 1.0, 16.0, 7.0, "pulses", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cellular_automata_wolfram_rule", "1D Cellular Automata Wolfram Rule Code", 0.0, 255.0, 110.0, "rule", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mutation_probability_rate", "Step Mutation Trigger Stochastic Probability", 0.0, 1.0, 0.25, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_harmonic_scale_constrain_quantize", "Quantize Mutated Pitches to Key/Scale", true, (14, 165, 233)))
        ),
        "PolyrhythmicDivision" => Box::new(
            GenericDspNodeUi::new("PolyrhythmicDivision", "Polyrhythmic Step Division Duration & Fractional Beat Timing", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("step_division_metric", "Metric Duration Subdivision Grid Archetype", 0.0, 9.0, 2.0, "div", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("fractional_beat_multiplier", "Effective Step Duration in Quarter Beats", 0.125, 4.0, 0.25, "beats", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cross_metric_polymeter_pulse", "Cross-Metric Polymeter Step Pattern Length", 2.0, 15.0, 5.0, "pulse", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("triplet_swing_skew_percentage", "Odd Micro-Division Time Deviation Ratio", -25.0, 25.0, 0.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("accent_syncopation_weight", "Polyrhythmic Inter-Beat Accent Strength", 0.0, 1.0, 0.50, "weight", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_master_tempo_bpm_synchronization", "Synchronize Fractional Steps to Transport BPM", true, (14, 165, 233)))
        ),
        "StrumDirection" => Box::new(
            GenericDspNodeUi::new("StrumDirection", "MIDI Keyboard Polyphonic Chord Strum Direction & Speed Shaper", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("chord_strum_direction_trajectory", "Chord Note Strum Directional Order", 0.0, 2.0, 0.0, "dir", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strum_duration_time_ms", "Total Multi-Note Strum Spread Duration", 5.0, 200.0, 35.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("strum_velocity_curve_slope", "Dynamic Velocity Accent Tilt across Notes", 0.2, 3.0, 1.0, "slope", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("inter_string_delay_curve", "Inter-Note Pluck Timing Acceleration", 0.5, 2.0, 1.1, "accel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("human_random_strum_jitter_ms", "Organic Human Hand Pluck Timing Variance", 0.0, 15.0, 3.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_alternating_pick_strum", "Alternate Up/Down Strumming on Successive Chords", true, (14, 165, 233)))
        ),
        "AudioOnsetDetector" => Box::new(
            GenericDspNodeUi::new("AudioOnsetDetector", "Spectral Flux & Energy Derivative Transient Onset Detector", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("onset_detection_algorithm", "Transient Onset Detection Calculation Method", 0.0, 3.0, 0.0, "algo", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("detection_sensitivity_threshold", "Transient Peak Trigger Sensitivity Threshold", 0.01, 1.0, 0.15, "thresh", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("minimum_inter_onset_distance_ms", "Minimum Inter-Onset Refractory Lockout Time", 10.0, 200.0, 50.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_emphasis_tilt", "High-Frequency Spectral Energy Pre-Emphasis", 0.0, 12.0, 6.0, "dB/oct", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tempo_bpm_candidate_smoothing_sec", "Periodic Tempo Rhythm Candidate Smoothing", 0.5, 10.0, 2.0, "sec", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_sub_bass_transient_rejection", "Reject Non-Percussive Sub-Bass Rumble", true, (14, 165, 233)))
        ),
        "GestureInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("GestureInterpolationCurve", "Bowing Gesture Expression Trajectory Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("interpolation_profile", "Bowing Phrase Interpolation Profile", 0.0, 4.0, 1.0, "prof", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bow_velocity_ease_curvature", "Bow Stroke Attack Velocity Ease Curvature", 0.1, 5.0, 1.2, "curve", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("frog_to_tip_transition_bias", "Frog to Tip Mechanical Weighting Bias", 0.0, 1.0, 0.5, "bias", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("string_contact_damping", "String Rosin Stick-Slip Damping Factor", 0.05, 0.95, 0.35, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("retargeting_slew_rate_hz", "Real-Time Gesture Re-targeting Slew Bandwidth", 5.0, 200.0, 40.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_sub_beat_tremolo_burst", "Enable Micro-Tremolo Stroke Retriggering", false, (14, 165, 233)))
        ),
        "PipeOrganInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("PipeOrganInterpolationCurve", "Pipe Organ Tracker Keyframe Action Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("tracker_curve_type", "Organ Tracker Touch Resistance Profile", 0.0, 3.0, 1.0, "curve", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pallet_opening_travel_mm", "Pallet Chest Valve Maximum Travel Opening", 1.0, 15.0, 6.0, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wind_chest_attack_t90_ms", "Wind Attack Transient Aerodynamic Rise Time", 2.0, 80.0, 18.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("valve_chatter_bounce_ratio", "Mechanical Pallet Closure Bounce Coefficient", 0.0, 0.5, 0.08, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tracker_friction_damping", "Wood Roller Board & Tracker Wire Friction", 0.05, 0.80, 0.22, "fric", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_pneumatic_assist_lever", "Engage Barker Lever Pneumatic Motor Assist", true, (14, 165, 233)))
        ),
        "PluckInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("PluckInterpolationCurve", "Plucked String Plectrum Gesture Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("pluck_curve_mode", "Plectrum Displacement Snap Transition Mode", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plectrum_stiffness_elasticity", "Pick Material Flexural Bending Stiffness", 0.1, 3.0, 1.0, "stiff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("string_deflection_depth_mm", "Initial String Transverse Deflection Depth", 0.2, 8.0, 2.5, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("snap_release_velocity_mps", "Plectrum Slip Separation Release Velocity", 0.5, 15.0, 4.2, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("fretboard_contact_noise_gain", "Pick Guard and Fret Slap Acoustic Gain", 0.0, 2.0, 0.45, "gain", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_binaural_finger_squeak", "Synthesize Finger Flesh Slide Gliss Noise", true, (14, 165, 233)))
        ),
        "RotaryInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("RotaryInterpolationCurve", "Rotary Speaker Dual-Rotor Acceleration Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("rotor_ramp_curve", "Horn & Drum Motor Acceleration Profile", 0.0, 3.0, 0.0, "ramp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("horn_rotor_accel_time_sec", "Upper Horn Rotor Acceleration Duration", 0.2, 6.0, 1.4, "sec", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("horn_rotor_decel_time_sec", "Upper Horn Rotor Deceleration Coast Time", 0.5, 8.0, 2.8, "sec", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("drum_rotor_accel_time_sec", "Bass Drum Rotor Acceleration Inertia Time", 0.5, 12.0, 4.5, "sec", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("drum_rotor_decel_time_sec", "Bass Drum Rotor Coasting Stop Duration", 1.0, 15.0, 6.0, "sec", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_mechanical_belt_slip", "Simulate Dynamic Rubber Belt Friction Slip", true, (14, 165, 233)))
        ),
        "ShakuhachiInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("ShakuhachiInterpolationCurve", "Shakuhachi Meri-Kari Microtonal Pitch & Breath Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("flute_gesture_curve", "Meri-Kari Embouchure Tilt Trajectory Type", 0.0, 3.0, 0.0, "curve", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("meri_pitch_bend_depth_cents", "Maximum Head Angle Meri Downward Pitch Drop", 10.0, 600.0, 200.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("kari_overblow_resonance_boost", "Kari Upward Pitch & Harmonic Brightness Boost", 0.0, 12.0, 3.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("muraiki_breath_burst_intensity", "Muraiki Explosive Breath Inrush Intensity", 0.0, 2.0, 0.8, "burst", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("utaguchi_jet_angle_slew_ms", "Utaguchi Blowing Edge Jet Re-alignment Speed", 5.0, 150.0, 35.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_nayashi_inflection_portamento", "Engage Nayashi Microtonal Portamento Curve", true, (14, 165, 233)))
        ),
        "SitarInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("SitarInterpolationCurve", "Sitar Meend String Pulling Gesture Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("meend_pull_curve", "Curved Fret Lateral Deflection Curve Shape", 0.0, 3.0, 0.0, "shape", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_meend_pitch_bend_semitones", "Maximum Fret Lateral Pulling Semitone Range", 1.0, 7.0, 5.0, "semi", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("string_tension_restoration_rate", "Bronze String Mechanical Restoring Elasticity", 0.1, 5.0, 1.8, "rate", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("jawari_grazing_height_offset_mm", "Dynamic Bridge Grazing Height Displacement", 0.0, 1.5, 0.25, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tarab_excitation_bleed_ratio", "Sympathetic Tarab Resonator Energy Bleed", 0.0, 1.0, 0.65, "bleed", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_gamaka_oscillatory_vibrato", "Engage Gamaka Rapid Micro-Pulling Trill", false, (14, 165, 233)))
        ),
        "SpringInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("SpringInterpolationCurve", "Spring Reverb Mechanical Tank Dispersion Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("spring_dispersion_profile", "Helical Coil Chirp Wave Dispersion Mode", 0.0, 3.0, 0.0, "disp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transducer_input_drive_db", "Magnetic Transducer Driver Coil Saturation", -12.0, 18.0, 2.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spring_group_delay_spread_ms", "High vs Low Frequency Dispersion Time Spread", 5.0, 120.0, 45.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("damper_bead_reflection_loss", "End Terminal Silicone Damping Bead Loss", 0.05, 0.95, 0.40, "loss", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tank_boing_transient_intensity", "Spring Dynamic Tension Boing Chirp Gain", 0.0, 2.0, 1.1, "boing", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dual_tank_anti_phase_wiring", "Wire Secondary Spring Coil in Inverse Phase", true, (14, 165, 233)))
        ),
        "WoodwindInterpolationCurve" => Box::new(
            GenericDspNodeUi::new("WoodwindInterpolationCurve", "Woodwind Tonehole Jet Transition Interpolation Curve", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("tonehole_transition_mode", "Tonehole Acoustic Aperture Opening Trajectory", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("finger_pad_lift_duration_ms", "Physical Finger Pad Lifting Transient Speed", 2.0, 60.0, 15.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("acoustic_end_correction_shift_mm", "Tonehole Radiation Acoustic End Correction", 0.5, 10.0, 3.2, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("air_column_vortex_shedding", "Bore Step Discontinuity Vortex Shedding Loss", 0.0, 1.0, 0.35, "vortex", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("embouchure_lip_pressure_kpa", "Player Lip Clamping Force on Cane Reed", 0.5, 8.0, 2.8, "kPa", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_cross_fingering_fork_modes", "Model Forked & Cross-Fingered Resonances", true, (14, 165, 233)))
        ),
        "AutomationInterpolation" => Box::new(
            GenericDspNodeUi::new("AutomationInterpolation", "Timeline Automation Envelope Breakpoint Interpolation", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("interpolation_algorithm", "Breakpoint Envelope Interpolation Algorithm", 0.0, 3.0, 2.0, "algo", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bezier_handle_tension", "Cubic Bezier Spline Handle Tangent Tension", -1.0, 1.0, 0.0, "tens", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("exponential_curvature_factor", "Exponential Decay & Growth Power Curvature", 0.1, 10.0, 1.0, "curve", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sample_accurate_chase_slew_ms", "Parameter Chase Slew Smoothing Duration", 0.0, 50.0, 5.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("quantization_step_resolution", "Discrete Value Grid Quantization Step Size", 0.0, 1.0, 0.0, "step", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_anti_zipper_dc_blocking", "Engage Anti-Zipper DC Blocker on Jump Cuts", true, (14, 165, 233)))
        ),
        "AutomationEventConfig" => Box::new(
            GenericDspNodeUi::new("AutomationEventConfig", "Automation Timeline Breakpoint Keyframe Event", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("event_beat_timestamp", "Sub-Sample Timeline Timestamp Position", 0.0, 4096.0, 1.0, "beats", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("event_target_value", "Normalized Floating-Point Parameter Target Value", 0.0, 1.0, 0.5, "val", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("curve_tension_weight", "Preceding Segment Curvature Inflection Tension", -1.0, 1.0, 0.0, "weight", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("breakpoint_group_id", "Multi-Selection Keyframe Editing Group Identifier", 0.0, 64.0, 0.0, "group", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("time_jitter_humanization_ms", "Playback Trigger Time Jitter Humanization", 0.0, 25.0, 0.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("is_breakpoint_locked", "Lock Breakpoint to Prevent Accidental Edits", false, (14, 165, 233)))
        ),
        "TrackerStepConfig" => Box::new(
            GenericDspNodeUi::new("TrackerStepConfig", "FastTracker/ProTracker Step Sequence Cell Config", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("chromatic_note_index", "Chromatic Note Pitch Value (0-127, 255=KeyOff)", 0.0, 255.0, 60.0, "note", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("instrument_slot_index", "Sample / Instrument Slot Index Number", 0.0, 64.0, 1.0, "inst", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("volume_velocity_column", "Track Step Volume / Velocity Column Value", 0.0, 64.0, 64.0, "vol", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("effect_command_byte", "Hexadecimal Effect Command Opcode (0-F)", 0.0, 15.0, 0.0, "FX", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("effect_parameter_value", "Effect Parameter Value Payload (0-255)", 0.0, 255.0, 0.0, "val", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_microtonal_fine_detune", "Engage 1/64-Semitone Microtonal Fine Detune", false, (14, 165, 233)))
        ),
        "CadenceType" => Box::new(
            GenericDspNodeUi::new("CadenceType", "Harmonic Cadence Progression Resolution Target", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("cadence_target", "Harmonic Cadence Progression Resolution Target", 0.0, 3.0, 0.0, "cadence", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resolution_strength", "Tonal Gravity Resolution Completeness", 0.0, 1.0, 0.95, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("leading_tone_gravity", "Leading-Tone Half-Step Resolution Pull", 0.0, 1.0, 0.88, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bass_leap_penalty", "Bass Voice Large Leap Avoidance Penalty", 0.0, 1.0, 0.25, "weight", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("voice_overlap_tolerance", "Polyphonic Voice Crossing Overlap Tolerance", 0.0, 1.0, 0.10, "ratio", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("suspension_retention_beats", "Non-Harmonic Suspension Delay in Beats", 0.0, 4.0, 1.0, "beats", (52, 211, 153)))
        ),
        "Interpolation" => Box::new(
            GenericDspNodeUi::new("Interpolation", "Automation Curve Interpolation Transfer Mathematical Model", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("curve_type", "Automation Transition Mathematical Interpolation", 0.0, 5.0, 4.0, "interp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bezier_control_x", "Cubic Bezier Spline First Control Handle X", 0.0, 1.0, 0.25, "x", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bezier_control_y", "Cubic Bezier Spline First Control Handle Y", -1.0, 2.0, 0.75, "y", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tension_skew", "Hermite Spline Tension & S-Curve Skew Factor", -1.0, 1.0, 0.0, "skew", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("quantize_grid_divisions", "Automation Step Value Quantization Divisions", 0.0, 64.0, 0.0, "div", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("jitter_smoothing_ms", "Sub-Sample Interpolation Jitter Filter Window", 0.0, 50.0, 2.0, "ms", (52, 211, 153)))
        ),
        "CliMelodyGenerator" => Box::new(
            GenericDspNodeUi::new("CliMelodyGenerator", "Algorithmic Markov & Genetic Melody Motif Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("melody_contour", "Melodic Contour Shape Trajectory", 0.0, 4.0, 0.0, "shape", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("phrase_length_bars", "Generated Melodic Motif Length in Measures", 1.0, 16.0, 4.0, "bars", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("scale_conformity_ratio", "Diatonic Scale & Modal Harmony Enforcement Ratio", 0.5, 1.0, 0.95, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("syncopation_density", "Rhythmic Off-Beat Syncopation Probability", 0.0, 1.0, 0.35, "prob", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("chord_tone_gravity", "Anchor Downbeats to Strong Harmonic Chord Tones", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("octave_jump_probability", "Dramatic Wide Octave Interval Jump Chance", 0.0, 0.5, 0.08, "prob", (239, 68, 68)))
        ),
        "CliPatternGenerator" => Box::new(
            GenericDspNodeUi::new("CliPatternGenerator", "Cellular Automata & Polyrhythmic Markov Rhythm Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("wolfram_rule_number", "Elementary Cellular Automaton Wolfram Rule (0-255)", 0.0, 255.0, 30.0, "rule", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pattern_step_length", "Step Sequencer Pattern Resolution Length", 8.0, 64.0, 16.0, "steps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("euclidean_hit_density", "Euclidean Metric Hit Density Distribution", 0.0, 3.0, 0.0, "dist", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mutation_probability", "Generational Pattern Mutation Rate", 0.0, 1.0, 0.15, "rate", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("velocity_accent_curves", "Dynamic Exponential Accent Velocity Dynamics", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("swing_groove_offset", "Micro-Timing Swing Shuffle Percentage", 50.0, 75.0, 58.0, "%", (239, 68, 68)))
        ),
        "CliHarmonySuggester" => Box::new(
            GenericDspNodeUi::new("CliHarmonySuggester", "Intelligent Modal Harmony & Functional Cadence Suggester", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("harmony_style", "Harmonic Idiom & Voice Leading Style", 0.0, 4.0, 0.0, "style", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tension_release_target", "Desired Harmonic Tension vs Resolution Balance", 0.0, 1.0, 0.65, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("root_motion_preference", "Circle-of-Fifths vs Chromatic Step Root Preference", 0.0, 1.0, 0.45, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("smooth_voice_leading", "Minimize Total Semitone Voice Leading Displacement", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("extended_chord_complexity", "Chord Extensions & Alteration Tier (7th/9th/11th/13th)", 1.0, 4.0, 2.0, "tier", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("prevent_parallel_fifths", "Enforce Strict Prohibition on Parallel Octaves and Fifths", false, (239, 68, 68)))
        ),
        "CliGrooveHumanizer" => Box::new(
            GenericDspNodeUi::new("CliGrooveHumanizer", "Sub-Sample Micro-Groove Swing & Humanize Quantizer", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("timing_jitter_ms", "Micro-Timing Jitter Randomization", 0.0, 25.0, 3.5, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity_variation_range", "MIDI Velocity Humanization Spread", 0.0, 40.0, 8.0, "vel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("groove_template", "Rhythmic Groove Swing Template", 0.0, 4.0, 1.0, "groove", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pitch_drift_cents", "Acoustic Pitch Micro-Drift", 0.0, 15.0, 1.2, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("preserve_downbeats", "Preserve Strict Downbeat Bar Timing", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("humanize_release_timing", "Humanize Note Release Durations", true, (239, 68, 68)))
        ),
        "CliAutomationThinner" => Box::new(
            GenericDspNodeUi::new("CliAutomationThinner", "Ramer-Douglas-Peucker Curve Optimization Thinner", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("rdp_epsilon_tolerance", "RDP Algorithmic Error Tolerance", 0.0, 0.1, 0.0, "eps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("min_distance_between_points_ms", "Minimum Temporal Point Separation", 1.0, 100.0, 10.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("preserve_sharp_corners", "Preserve Sharp Corner Discontinuities", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("corner_angle_threshold_deg", "Corner Angle Detection Threshold", 15.0, 90.0, 45.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("thin_dense_midi_cc", "Process High-Density MIDI CC Steams", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("dry_run_point_count_diff", "Display Point Count Reduction Statistics", true, (239, 68, 68)))
        ),
        "CliTempoMapExtractor" => Box::new(
            GenericDspNodeUi::new("CliTempoMapExtractor", "Dynamic Tempo Map & Metric Beat Grid Extractor", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("transient_sensitivity", "Onset Transient Detection Sensitivity", 0.1, 1.0, 0.7, "sens", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("min_expected_bpm", "Minimum Expected Song Tempo", 40.0, 120.0, 70.0, "BPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_expected_bpm", "Maximum Expected Song Tempo", 120.0, 300.0, 180.0, "BPM", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("smooth_tempo_curves", "Apply Spline Smoothing to Tempo Curve", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("auto_align_time_signature", "Time Signature Metric Meter Alignment", 0.0, 4.0, 0.0, "meter", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("quantize_grid_resolution", "Timeline Beat Grid Quantization Resolution", 0.0, 3.0, 2.0, "grid", (56, 189, 248)))
        ),
        "CliAutomationCsvExporter" => Box::new(
            GenericDspNodeUi::new("CliAutomationCsvExporter", "High-Resolution Automation Curve CSV Data Logger", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("time_column_format", "Timeline Timestamp Format", 0.0, 3.0, 1.0, "fmt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("float_precision_decimals", "Floating Point Decimal Precision", 2.0, 8.0, 5.0, "dec", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("normalize_values_0_to_1", "Normalize Output Values to 0.0 - 1.0 Range", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("export_curve_tangents", "Include Bézier Slope & Tangent Values", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("downsample_dense_points", "Downsample Collinear Sample Points", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("include_lane_header_metadata", "Write Header Row with Parameter Metadata", true, (56, 189, 248)))
        ),
        "CliAutomationCsvImporter" => Box::new(
            GenericDspNodeUi::new("CliAutomationCsvImporter", "External Sensor & Curve Data CSV Automation Importer", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("interpolation_mode", "Point Interpolation Algorithm", 0.0, 3.0, 0.0, "interp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("timestamp_column_index", "Timestamp Column Index (0-Based)", 0.0, 8.0, 0.0, "col", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("value_column_index", "Parameter Value Column Index (0-Based)", 0.0, 8.0, 1.0, "col", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("auto_scale_to_parameter_range", "Auto-Scale Normalized Values to Target Parameter", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("time_offset_seconds", "Timeline Playhead Time Offset", -10.0, 10.0, 0.0, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("jitter_smoothing_window_ms", "Savitzky-Golay Smoothing Filter Window", 0.0, 50.0, 5.0, "ms", (56, 189, 248)))
        ),
        "CliScriptAutomationRunner" => Box::new(
            GenericDspNodeUi::new("CliScriptAutomationRunner", "Headless Project Mutation & Generative Automation Runner", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("batch_execution_mode", "Project Mutation Save Policy", 0.0, 2.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("random_seed_value", "Deterministic Pseudo-Random Generator Seed", 0.0, 999999.0, 42.0, "seed", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("audit_parameter_bounds", "Clamp Parameter Values to Safe Audio Bounds", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("preserve_manual_automation", "Preserve Existing User Automation Envelopes", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("max_mutation_passes", "Maximum Iterative Script Mutation Passes", 1.0, 16.0, 1.0, "passes", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("verbose_mutation_logs", "Log Parameter Modifications to Console", true, (56, 189, 248)))
        ),
        "LuaCustomDspSandbox" => Box::new(
            GenericDspNodeUi::new("LuaCustomDspSandbox", "Isolated Lua JIT Virtual Machine Sandbox for Custom Algorithmic Synthesis", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("instruction_step_limit_per_sample", "Instruction Step Limit Per Sample", 100.0, 10000.0, 1000.0, "steps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vm_execution_backend", "Virtual Machine Execution Engine", 0.0, 2.0, 0.0, "vm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("expose_spectral_fft_api", "Expose Native Spectral FFT API", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("expose_sample_table_ram", "Expose Sample Table Memory Access", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("denormal_number_flushing", "Flush Denormals & Subnormals to Zero", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_scaling_oversample", "Internal Oversampling Ratio", 0.0, 2.0, 0.0, "rate", (14, 165, 233)))
        ),
        "LuaSpectralBufferHook" => Box::new(
            GenericDspNodeUi::new("LuaSpectralBufferHook", "Real-Time STFT / FFT Spectral Frame Interception Hook for Lua Scripts", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("fft_frame_size", "Spectral FFT Bin Frame Size", 0.0, 3.0, 1.0, "bins", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("window_overlap_factor", "STFT Analysis Overlap Ratio", 0.0, 2.0, 1.0, "over", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_data_representation", "Spectral Complex Data Format", 0.0, 2.0, 0.0, "rep", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("phase_vocoder_lock_phases", "Phase Vocoder Identity Phase Locking", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spectral_magnitude_gain_db", "Spectral Pre-Hook Gain Trim", -24.0, 24.0, 0.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("freeze_spectral_frame_buffer", "Infinite Spectral Freeze Latch", false, (14, 165, 233)))
        ),
        "LuaTimerScheduler" => Box::new(
            GenericDspNodeUi::new("LuaTimerScheduler", "Sample-Accurate Musical Beat Timer & Deferred Task Scheduler", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("transport_sync_quantization", "Transport Beat Sync Quantization", 0.0, 4.0, 0.0, "quant", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("timer_repeat_interval_beats", "Recurring Timer Interval", 0.25, 64.0, 4.0, "beats", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("timing_jitter_tolerance_samples", "Timing Jitter Tolerance", 0.0, 128.0, 0.0, "samples", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("shuffle_swing_percentage", "Groove Swing & Shuffle Offset", 0.0, 75.0, 0.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_drift_compensation", "Tempo Map Drift Compensation", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("active_timer_instances_count", "Concurrent Active Timers Limit", 1.0, 32.0, 4.0, "timers", (14, 165, 233)))
        ),
        "MidiMpeVoiceDistributor" => Box::new(
            GenericDspNodeUi::new("MidiMpeVoiceDistributor", "MPE Multi-Dimensional Polyphonic Expression Channel Router", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("mpe_zone_channel_count", "MPE Zone Member Channels", 2.0, 15.0, 7.0, "ch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pitch_bend_range_semitones", "Per-Note Pitch Bend Range", 2.0, 96.0, 48.0, "semi", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("voice_stealing_policy", "Voice Stealing Allocation Heuristic", 0.0, 3.0, 1.0, "steal", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("glide_slew_smoothing_ms", "Pitch & Pressure Slew Time", 0.0, 50.0, 5.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("reassign_stuck_notes_guard", "Stuck Note Watchdog Sentinel", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("filter_redundant_controller_data", "Thinner Redundant Controller Data", true, (14, 165, 233)))
        ),
        "GenerativeEuclideanArpeggiator" => Box::new(
            GenericDspNodeUi::new("GenerativeEuclideanArpeggiator", "Bjorklund Euclidean Pattern Arpeggiator & Polyrhythm Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("euclidean_step_length", "Sequence Grid Step Length", 2.0, 32.0, 16.0, "steps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("euclidean_pulse_count", "Active Pulse Hits Count", 1.0, 32.0, 7.0, "hits", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pattern_phase_rotation", "Pattern Step Phase Rotation", 0.0, 31.0, 0.0, "shift", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("note_arpeggio_direction", "Chord Arpeggio Direction", 0.0, 4.0, 0.0, "dir", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("accent_velocity_ratio", "Downbeat Accent Velocity Multiplier", 1.0, 2.0, 1.35, "mult", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("gate_length_percentage", "Gate Duration Percentage", 10.0, 100.0, 75.0, "%", (14, 165, 233)))
        ),
        "MicrotonalScaleQuantizer" => Box::new(
            GenericDspNodeUi::new("MicrotonalScaleQuantizer", "Scala SCL / KBM Microtonal Retuner & Interval Quantizer", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("tuning_scale_temperament", "Microtonal Scale System", 0.0, 5.0, 1.0, "temp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("edo_division_divisions_per_octave", "EDO Divisions Per Octave", 5.0, 72.0, 19.0, "steps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("root_reference_frequency_hz", "Concert Pitch A4 Frequency", 415.0, 466.0, 440.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("scala_kbm_mapping_center_note", "KBM Mapping Anchor Center Note", 0.0, 127.0, 60.0, "midi", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pitch_bend_retune_smoothness_ms", "Pitch Bend Retune Smoothness", 0.0, 100.0, 10.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("auto_correct_out_of_gamut_intervals", "Clamp Out-of-Gamut Intervals", true, (14, 165, 233)))
        ),
        "HarmonicCadenceAnalyzer" => Box::new(
            GenericDspNodeUi::new("HarmonicCadenceAnalyzer", "Roman Numeral Harmonic Functional Cadence & Voice Leading Analyzer", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("analysis_time_window_beats", "Analysis Harmonic Window", 0.25, 8.0, 1.0, "beats", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("key_detection_modality", "Tonal Key Center Detection", 0.0, 4.0, 4.0, "mode", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cadence_resolution_trigger", "Cadence Trigger Event", 0.0, 3.0, 0.0, "trig", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("harmonic_tension_threshold", "Harmonic Tension Sensitivity", 0.1, 1.0, 0.65, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("emit_root_bass_cv_voltage", "Output Fundamental Root Bass Pitch CV", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("suppress_passing_tones", "Filter Non-Harmonic Passing Tones", true, (14, 165, 233)))
        ),
        "AnalogTapeFluttersWowGenerator" => Box::new(
            GenericDspNodeUi::new("AnalogTapeFluttersWowGenerator", "Mechanical Capstan Wow & High-Frequency Scrape Flutter Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("capstan_wow_depth", "Capstan Motor Wow Depth", 0.0, 1.0, 0.15, "depth", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("capstan_wow_speed_hz", "Capstan Wow Frequency Rate", 0.2, 6.0, 1.2, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("scrape_flutter_depth", "Tape Scrape Flutter Depth", 0.0, 1.0, 0.1, "depth", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("scrape_flutter_frequency_hz", "Tape Scrape Flutter Rate", 20.0, 200.0, 60.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tape_speed_standard", "Reel-To-Reel Tape Speed", 0.0, 3.0, 1.0, "speed", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("tape_slip_random_dropouts", "Simulate Tape Slippage & Dropouts", false, (14, 165, 233)))
        ),
        "GenerativeMarkovRhythmSequencer" => Box::new(
            GenericDspNodeUi::new("GenerativeMarkovRhythmSequencer", "Higher-Order Markov Polyrhythmic Pattern & Velocity Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("markov_transition_entropy", "Markov Transition Randomness Entropy", 0.01, 1.0, 0.35, "entropy", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sequence_length_beats", "Pattern Cycle Length in Beats", 2.0, 64.0, 16.0, "beats", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("polyrhythmic_metric_division", "Polyrhythmic Step Subdivision", 0.0, 3.0, 0.0, "div", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("velocity_humanize_depth", "Dynamic Velocity Humanization", 0.0, 40.0, 12.0, "vel", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pattern_mutation_period_bars", "Pattern Generative Mutation Rate", 1.0, 32.0, 4.0, "bars", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("lock_downbeat_accents", "Anchor Downbeat Kick & Snare Accents", true, (14, 165, 233)))
        ),
        "StribeckFrictionDriver" => Box::new(
            GenericDspNodeUi::new("StribeckFrictionDriver", "Non-Linear Stribeck Stick-Slip Friction Exciter", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("static_friction_coeff", "Static Friction Breakaway Coefficient", 0.2, 1.8, 0.85, "mu_s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("dynamic_coulomb_coeff", "Kinetic Coulomb Sliding Resistance", 0.1, 1.0, 0.38, "mu_k", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stribeck_velocity_threshold_m_s", "Stribeck Dip Transition Velocity", 0.01, 1.0, 0.12, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("viscous_damping_coeff", "High-Speed Viscous Damping Drag", 0.001, 0.2, 0.02, "visc", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("thermal_rosin_softening", "Thermal Rosin Friction Softening", 0.0, 1.0, 0.25, "soft", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("hysteresis_memory_depth", "Friction State Hysteresis Memory", 0.0, 1.0, 0.5, "depth", (14, 165, 233)))
        ),
        "AnalogTapeDeckTransport" => Box::new(
            GenericDspNodeUi::new("AnalogTapeDeckTransport", "Reel-to-Reel Capstan Servo Wow & Pinch Roller Flutter Transport", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("tape_speed_ips", "Nominal Tape Transport Speed", 0.0, 3.0, 2.0, "speed", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("capstan_wow_frequency_hz", "Capstan Motor Hunting Wow Rate", 0.1, 4.0, 0.8, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pinch_roller_flutter_depth", "Pinch Roller Eccentricity Flutter", 0.0, 1.0, 0.35, "depth", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tape_elastic_stretch_ratio", "Mylar Tape Longitudinal Elasticity", 0.0, 1.0, 0.22, "stretch", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("scrape_flutter_resonance_khz", "Scrape Flutter High Resonance", 2.0, 10.0, 4.2, "kHz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("transport_start_stop_lag_ms", "Inertial Transport Spool Ramp Time", 20.0, 2000.0, 250.0, "ms", (14, 165, 233)))
        ),
        "ChaoticAttractorModulator" => Box::new(
            GenericDspNodeUi::new("ChaoticAttractorModulator", "Nonlinear Dynamical Strange Attractor CV Modulation Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("attractor_system_type", "Dynamical Attractor Topology", 0.0, 4.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chaotic_evolution_speed", "Attractor Temporal Evolution Speed", 0.01, 20.0, 1.0, "rate", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("system_damping_parameter_a", "Nonlinear Parameter Alpha", 0.1, 10.0, 2.5, "alpha", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("coupling_constant_parameter_b", "Nonlinear Coupling Beta", 0.1, 10.0, 1.8, "beta", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("orbit_scale_amplitude", "CV Output Modulation Amplitude", 0.0, 5.0, 1.0, "V", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("modulation_output_mapping", "Multi-Axis Output Coordinate Mapping", 0.0, 3.0, 0.0, "map", (14, 165, 233)))
        ),
        "StochasticMarkovArpeggiator" => Box::new(
            GenericDspNodeUi::new("StochasticMarkovArpeggiator", "Probabilistic Markov Matrix Generative Melodic Arpeggiator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("markov_entropy_randomness", "Markov State Transition Entropy", 0.0, 1.0, 0.35, "rand", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("octave_leap_probability", "Probabilistic Octave Jump Chance", 0.0, 1.0, 0.22, "prob", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("rhythmic_gate_length_percent", "Step Note Gate Length", 10.0, 120.0, 75.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("harmonic_scale_constraint", "Modal Scale Quantization Grid", 0.0, 4.0, 0.0, "scale", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("clock_division_rate", "Transport Tempo Clock Division", 0.0, 4.0, 2.0, "div", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("swing_shuffle_amount_percent", "Rhythmic Swing / Shuffle Timing", 0.0, 75.0, 18.0, "%", (14, 165, 233)))
        ),
        "NonlinearTubeBiasTremolo" => Box::new(
            GenericDspNodeUi::new("NonlinearTubeBiasTremolo", "Vacuum Tube Cathode Bias Modulation & Harmonic Tremolo", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("tremolo_modulation_rate_hz", "LFO Tremolo Modulation Speed", 0.1, 15.0, 4.2, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tremolo_depth_percent", "Tremolo Modulation Depth", 0.0, 100.0, 65.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tube_bias_operating_point", "Cathode Grid Bias Operating Point", 0.0, 1.0, 0.45, "bias", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("harmonic_split_mode", "Harmonic Band Modulation Mode", 0.0, 2.0, 1.0, "mode", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("optical_bulb_photocell_lag", "Photocell Filament Thermal Lag", 1.0, 40.0, 12.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("drive_saturation_amount", "Preamp Tube Overdrive Saturation", 0.0, 1.0, 0.35, "drive", (14, 165, 233)))
        ),
        "HarmonicRotaryDopplerHorn" => Box::new(
            GenericDspNodeUi::new("HarmonicRotaryDopplerHorn", "Dual-Rotor Leslie Doppler Horn & Wooden Baffle Simulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("horn_rotation_speed_hz", "Treble Rotor Horn Angular Speed", 0.5, 10.0, 6.8, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("drum_rotation_speed_hz", "Bass Rotor Drum Angular Speed", 0.2, 8.0, 5.4, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("horn_rotor_inertia_sec", "Mechanical Rotor Inertia Acceleration", 0.1, 4.0, 1.2, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("doppler_frequency_deviation_cents", "Acoustic Doppler Pitch Deviation", 0.0, 120.0, 38.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mic_placement_angle_deg", "Stereo Microphone Separation Angle", 45.0, 180.0, 90.0, "deg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("horn_drum_crossover_hz", "Acoustic Crossover Split Frequency", 400.0, 1200.0, 800.0, "Hz", (14, 165, 233)))
        ),
        "MultistagePhaserMatrix" => Box::new(
            GenericDspNodeUi::new("MultistagePhaserMatrix", "12-Stage Analog All-Pass Phaser with Envelope Modulation", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("phase_stage_count", "Cascaded All-Pass Stage Count", 0.0, 3.0, 2.0, "stg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lfo_sweep_rate_hz", "LFO Sweep Modulation Frequency", 0.05, 15.0, 0.45, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sweep_frequency_depth", "Notch Sweep Frequency Range Depth", 0.0, 1.0, 0.75, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("feedback_resonance_amount", "Regenerative Feedback Resonance", -0.95, 0.95, 0.65, "fb", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("envelope_follower_modulation_depth", "Dynamic Envelope Sweep Intensity", -1.0, 1.0, 0.35, "mod", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("stereo_phase_offset_deg", "Stereo Channel LFO Quadrature Phase", 0.0, 180.0, 90.0, "deg", (14, 165, 233)))
        ),
        "JustIntonationCommaCompensator" => Box::new(
            GenericDspNodeUi::new("JustIntonationCommaCompensator", "Dynamic Microtonal Comma Tuning Compensator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("comma_target_system", "Harmonic Target Tuning Framework", 0.0, 3.0, 0.0, "sys", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("compensation_depth_cents", "Maximum Allowed Comma Shift Cents", 0.0, 50.0, 21.5, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pitch_tracking_confidence", "Fundamental Detection Confidence Gate", 0.1, 1.0, 0.85, "conf", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("fundamental_root_note", "Harmonic Reference Root Keynote", 0.0, 11.0, 0.0, "note", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("transient_preservation_bypass", "Bypass Comma Shift During Drum Transients", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("retune_speed_ms", "Microtonal Glide Tracking Response Time", 1.0, 100.0, 15.0, "ms", (14, 165, 233)))
        ),
        "PhaseCompensatedAllpassPhaser" => Box::new(
            GenericDspNodeUi::new("PhaseCompensatedAllpassPhaser", "16-Pole Cascade All-Pass Phaser & Stereo Quadrature LFO", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("phaser_sweep_rate_hz", "Quadrature LFO Sweep Frequency", 0.01, 20.0, 0.35, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_feedback_gain", "Resonant Notch Feedback Coefficient", -0.95, 0.95, 0.65, "fb", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("manual_center_freq_hz", "Baseline All-Pass Center Frequency", 80.0, 8000.0, 1200.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stereo_quadrature_offset_deg", "Stereo LFO Quadrature Phase Offset", 0.0, 180.0, 90.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wet_dry_blend", "Phaser Wet/Dry Output Ratio", 0.0, 1.0, 0.5, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("invert_wet_sum_phase", "Invert Wet Signal Summing Polarity", false, (14, 165, 233)))
        ),
        "StereoRotaryDopplerFlanger" => Box::new(
            GenericDspNodeUi::new("StereoRotaryDopplerFlanger", "Dual-Rotor Doppler-Shift Rotary Flanger & Vibrato", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("horn_rotor_speed_rpm", "Treble Horn Rotation Speed", 10.0, 600.0, 340.0, "RPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("baffle_rotor_speed_rpm", "Bass Rotor Baffle Rotation Speed", 10.0, 500.0, 290.0, "RPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("doppler_frequency_deviation_cents", "Doppler Pitch Modulation Depth", 5.0, 100.0, 35.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("flanging_feedback_resonance", "Flanging Comb Filter Feedback", -0.95, 0.95, 0.45, "fb", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("virtual_mic_distance_meters", "Virtual Pickup Microphone Distance", 0.2, 3.0, 0.8, "m", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_slow_fast_motor_inertia", "Simulate Mechanical Motor Inertia", true, (14, 165, 233)))
        ),
        "ChaoticStrangeAttractorLfo" => Box::new(
            GenericDspNodeUi::new("ChaoticStrangeAttractorLfo", "Lorenz-Rössler Non-Linear Chaotic Attractor Modulation Generator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("lorenz_prandtl_sigma_rate", "Attractor Evolution Velocity Rate", 0.1, 50.0, 10.0, "rate", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rayleigh_instability_rho", "Rayleigh Instability Parameter (Rho)", 0.1, 60.0, 28.0, "param", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase_space_dimension_coupling", "Phase Space Inter-Axis Coupling", 0.0, 1.0, 0.7, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("chaotic_modulation_smoothing_ms", "Trajectory Slew Rate Smoothing", 0.1, 100.0, 5.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("attractor_geometry_mode", "Attractor Phase Topology Mode", 0.0, 3.0, 0.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("phase_lock_attractor_to_transport", "Transport Reset Attractor Origin", false, (14, 165, 233)))
        ),
        "PolyphonicVoiceUnisonDetuner" => Box::new(
            GenericDspNodeUi::new("PolyphonicVoiceUnisonDetuner", "Multi-Voice Hyper-Unison Detune & Stereo Spatial Spreader", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("unison_voice_count", "Virtual Unison Layer Voice Count", 2.0, 16.0, 7.0, "voices", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("detune_spread_cents", "Microtonal Detune Pitch Spread", 0.0, 100.0, 18.0, "ct", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stereo_pan_distribution", "Stereo Panorama Layer Spread", 0.0, 1.0, 0.85, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("voice_phase_randomization", "Voice Initial Phase Randomization", 0.0, 1.0, 1.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("detune_distribution_curve", "Voice Detune Interval Spacing Mode", 0.0, 3.0, 1.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_pitch_drift_lfo", "Slow Random Phase Drifting LFO", true, (14, 165, 233)))
        ),
        "AnalogBucketBrigadeFlanger" => Box::new(
            GenericDspNodeUi::new("AnalogBucketBrigadeFlanger", "Reticon SAD1024 BBD Clock-Driven Stereo Flanger & Comb Resonator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("clock_sweep_speed_hz", "LFO High-Frequency Clock Sweep Speed", 0.05, 15.0, 0.25, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("delay_depth_clock_ms", "BBD Analog Nominal Delay Depth", 0.2, 10.0, 3.2, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("positive_negative_feedback", "Comb Resonance Feedback (Pos/Neg)", -0.98, 0.98, 0.82, "fb", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bbd_clock_noise_leakage", "High-Frequency Clock Bleed Whine", 0.0, 1.0, 0.08, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bbd_stage_count", "BBD Capacitive Stage Count Mode", 0.0, 3.0, 1.0, "stg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("through_zero_flanging_invert", "Through-Zero Flanging Phase Cancellation", true, (14, 165, 233)))
        ),
        "ThroughZeroAnalogTapeChorus" => Box::new(
            GenericDspNodeUi::new("ThroughZeroAnalogTapeChorus", "Authentic Dual-Capstan Mechanical Tape Flanger & TZF Chorus", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("capstan_motor_flutter_speed_hz", "Capstan Motor Modulation Speed", 0.05, 10.0, 0.35, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("through_zero_delay_bias_ms", "Through-Zero Center Delay Bias", 0.0, 20.0, 4.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lfo_sweep_modulation_depth_ms", "Tape Transport Sweep Modulation Depth", 0.1, 15.0, 3.8, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mechanical_wow_drift_amount", "Mechanical Reel Wow Speed Drift", 0.0, 1.0, 0.15, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("feedback_regeneration_amount", "Tape Flanging Feedback Regeneration", -0.95, 0.95, 0.65, "fb", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_manual_capstan_scrub", "Manual Capstan Braking Pressure", false, (14, 165, 233)))
        ),
        "PolyphonicMicrotonalModulator" => Box::new(
            GenericDspNodeUi::new("PolyphonicMicrotonalModulator", "Dynamic Frequency-Ratio Hermode Just Intonation Tuning LFO", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("just_intonation_ratio_numerator", "Harmonic Integer Ratio Numerator", 1.0, 32.0, 5.0, "num", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("harmonic_scale_lattice_depth", "Tonality Diamond Lattice Limit", 3.0, 31.0, 7.0, "lim", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("detune_spread_cents", "Microtonal Retuning Depth", 0.0, 50.0, 14.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lfo_retuning_rate_hz", "LFO Adaptive Retuning Glissando Speed", 0.1, 20.0, 4.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("scale_center_key_midi", "Harmonic Root Key Center Note Mode", 0.0, 6.0, 0.0, "key", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_hermode_pure_harmony_lock", "Hermode Pure Chords Active Lock", true, (14, 165, 233)))
        ),
        "RingModulatorFrequencyShifter" => Box::new(
            GenericDspNodeUi::new("RingModulatorFrequencyShifter", "Dual Quadrature Hilbert Transform & Carrier Balance Frequency Shifter", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("carrier_shift_frequency_hz", "Frequency Shift Offset Carrier", -5000.0, 5000.0, 120.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("carrier_phase_quadrature_deg", "Hilbert Transform Quadrature Phase Error", -15.0, 15.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sideband_upper_lower_balance", "Upper vs Lower Sideband Output Balance", -1.0, 1.0, 1.0, "bal", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("drive_saturation_pre_shift_db", "Input Carrier Diode Overdrive", 0.0, 18.0, 2.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("carrier_waveform_morph_shape", "Internal Carrier Oscillator Waveform Mode", 0.0, 3.0, 0.0, "wave", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_thru_zero_quadrature_mode", "Through-Zero Carrier Frequency Transition", true, (14, 165, 233)))
        ),
        "AcousticLevitationStandingWaveTrap" => Box::new(
            GenericDspNodeUi::new("AcousticLevitationStandingWaveTrap", "Phased Ultrasonic Acoustic Levitation Radiation Force Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("ultrasonic_trap_carrier_khz", "Ultrasonic Transducer Carrier Frequency", 20.0, 100.0, 40.0, "kHz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gorkov_acoustic_potential_depth", "Gor'kov Potential Well Acoustic Trap Depth", 0.01, 1.0, 0.65, "J", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("trapped_particle_mass_mg", "Levitated Particulate Virtual Mass", 0.1, 50.0, 2.5, "mg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("standing_wave_phase_shift_deg", "Transducer Array Relative Phase Shift", -180.0, 180.0, 0.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("acoustic_streaming_vorticity_ratio", "Acoustic Rayleigh Streaming Vorticity", 0.0, 1.0, 0.28, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dynamic_levitation_wobble", "Dynamic Node Harmonic Restoring Wobble", false, (14, 165, 233)))
        ),
        "MagnetohydrodynamicPlasmaModulator" => Box::new(
            GenericDspNodeUi::new("MagnetohydrodynamicPlasmaModulator", "Alfvén Wave Magnetohydrodynamic (MHD) Plasma Flux Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("magnetic_flux_density_tesla", "Background Magnetic Field Flux Density", 0.1, 10.0, 2.4, "T", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("alfven_wave_velocity_km_s", "Alfvén Transverse Wave Velocity", 10.0, 1000.0, 150.0, "km/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("plasma_beta_pressure_ratio", "Plasma Thermal to Magnetic Pressure (Beta)", 0.01, 2.0, 0.35, "beta", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("magnetic_shear_modulation_rate_hz", "Magnetic Field Shear Rotation Rate", 0.05, 50.0, 2.8, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("magnetic_reconnection_burst_intensity", "Magnetic Reconnection Pulse Energy", 0.0, 1.0, 0.22, "burst", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_frozen_in_flux_conservation", "Alfvén Frozen-in Flux Theorem Constraint", true, (14, 165, 233)))
        ),
        "MicrotonalPolychromaticMatrix" => Box::new(
            GenericDspNodeUi::new("MicrotonalPolychromaticMatrix", "Polychromatic Wilson Scale Microtonal Tuning Matrix", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("root_fundamental_hz", "Microtonal Scale Anchor Root", 20.0, 880.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wilson_generator_interval_cents", "Wilson MOS Generator Step", 10.0, 1200.0, 415.3, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("scale_division_steps", "Tuning Octave Division Count", 5.0, 72.0, 31.0, "steps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dynamic_just_intonation_pull", "Dynamic JI Pure Ratio Snap Pull", 0.0, 1.0, 0.5, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("comma_drift_compensation_rate", "Pythagorean Comma Drift Leveler", 0.0, 1.0, 0.35, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_adaptive_consonance_tracking", "Adaptive Psychoacoustic Consonance Snap", true, (14, 165, 233)))
        ),
        "HalvorsenChaoticAttractorLfo" => Box::new(
            GenericDspNodeUi::new("HalvorsenChaoticAttractorLfo", "Halvorsen 3D Smooth Cyclic Chaotic Attractor LFO", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("attractor_evolution_speed_hz", "Attractor Phase Evolution Speed", 0.01, 50.0, 0.85, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("halvorsen_dissipation_param_a", "Halvorsen Dissipation Constant (a)", 1.0, 3.5, 1.89, "a", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase_dimension_cross_coupling", "3D Axis Phase Cross-Coupling Blend", 0.0, 1.0, 0.5, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cyclic_orbit_eccentricity", "Orbital Torus Eccentricity Factor", 0.1, 5.0, 1.25, "ecc", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lfo_output_smooth_damping_ms", "Chaos Slew Rate Smoothing Time", 0.0, 100.0, 5.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_phase_space_limit_cycling", "Boundary Trajectory Limit Constrainer", true, (14, 165, 233)))
        ),
        "AdaptiveJustIntonationMapper" => Box::new(
            GenericDspNodeUi::new("AdaptiveJustIntonationMapper", "Hermode Adaptive Just Intonation Pitch Drift Corrector", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("tuning_purity_depth_pct", "Pure Harmonic Interval Purity Depth", 0.0, 100.0, 80.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("root_detection_window_ms", "Harmonic Center Analysis Time Window", 10.0, 500.0, 65.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("fifth_tuning_offset_cents", "Pure 3:2 Perfect Fifth Offset", -10.0, 10.0, 1.96, "ct", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("third_tuning_offset_cents", "Pure 5:4 Major Third Offset", -25.0, 5.0, -13.69, "ct", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pitch_drift_restoration_rate_ms", "Tonal Center Drift Recovery Time", 50.0, 2000.0, 350.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_seventh_ratio_optimization", "Optimize Natural 7:4 Harmonic Ratio", true, (14, 165, 233)))
        ),
        "FrequencyShifterRingModulator" => Box::new(
            GenericDspNodeUi::new("FrequencyShifterRingModulator", "Single-Sideband (SSB) Analytic Frequency Shifter & Ring Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("linear_frequency_shift_hz", "Linear Frequency Shift Offset", -5000.0, 5000.0, 120.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("single_sideband_carrier_selection", "SSB Sideband Quadrature Selection", 0.0, 2.0, 0.0, "mode", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hilbert_quadrature_filter_taps", "Hilbert FIR Quadrature Filter Order", 32.0, 512.0, 128.0, "taps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("carrier_bleed_suppression_db", "Residual Carrier Feedthrough Rejection", 20.0, 90.0, 65.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("feedback_frequency_recirculation", "Frequency Shifter Delay Recirculation", -0.95, 0.95, 0.45, "fb", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_exponential_fine_tune_mode", "Sub-Hertz Exponential Fine-Tuning", true, (14, 165, 233)))
        ),
        "OpticalTremoloPanner" => Box::new(
            GenericDspNodeUi::new("OpticalTremoloPanner", "Dual-LDR Vintage Optical Harmonic Tremolo & Auto-Panner", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("tremolo_lfo_frequency_hz", "Optical LFO Tremolo Speed", 0.1, 25.0, 4.5, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tremolo_modulation_depth_pct", "LDR Attenuation Modulation Depth", 0.0, 100.0, 75.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("optical_bulb_photoconductive_lag_ms", "Photoconductive Filament Lag Constant", 2.0, 80.0, 18.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stereo_panning_phase_offset_deg", "Stereo Channel Phase Panning Angle", 0.0, 180.0, 90.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("harmonic_tremolo_crossover_hz", "Harmonic Frequency Splitting Crossover", 200.0, 2000.0, 800.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_harmonic_vibrato_split_mode", "Anti-Phase Harmonic Vibrato Mode", true, (14, 165, 233)))
        ),
        "ChuaChaoticModulationOscillator" => Box::new(
            GenericDspNodeUi::new("ChuaChaoticModulationOscillator", "Chua Circuit Strange Attractor Chaotic LFO", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("attractor_evolution_rate_hz", "Strange Attractor Orbit Velocity Rate", 0.01, 60.0, 2.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chua_resistor_alpha_param", "Chua Resistor Conductance Parameter (α)", 5.0, 18.0, 10.0, "α", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chua_inductor_beta_param", "Chua Inductor Coupling Constant (β)", 8.0, 30.0, 15.0, "β", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("nonlinear_breakpoint_slope", "Chua Diode Piecewise Slope (m0)", -2.0, -0.5, -1.14, "m0", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("output_smoothing_slew_ms", "Attractor Output Slew Lowpass Smoothing", 0.0, 50.0, 2.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_attractor_orbit_bounding", "Attractor Manifold Boundary Lock", true, (14, 165, 233)))
        ),
        "OpticalRotarySpeakerHorn" => Box::new(
            GenericDspNodeUi::new("OpticalRotarySpeakerHorn", "Dual-Rotor Doppler Rotary Horn & Drum Simulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("horn_rotation_speed_hz", "Treble Horn Rotor Velocity", 0.5, 10.0, 6.8, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("drum_rotation_speed_hz", "Bass Drum Baffle Velocity", 0.3, 8.0, 5.8, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("doppler_pitch_shift_depth_cents", "Doppler Acoustic Frequency Deviation", 0.0, 50.0, 18.0, "ct", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("acoustic_crossover_hz", "Baffle Horn/Drum Acoustic Crossover", 400.0, 1200.0, 800.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rotor_spin_acceleration_s", "Mechanical Inertia Acceleration Ramp", 0.5, 8.0, 2.2, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_wood_cabinet_early_reflections", "Vented Wood Cabinet Room Acoustic", true, (14, 165, 233)))
        ),
        "MicrotonalScaleHarmonizer" => Box::new(
            GenericDspNodeUi::new("MicrotonalScaleHarmonizer", "Intelligent Microtonal & Scala Scale Harmonizer", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("harmony_interval_mode", "Microtonal Harmony Mode Selection", 0.0, 8.0, 3.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pitch_tracking_confidence_pct", "Pitch Tracking Lock Certainty Gate", 50.0, 99.0, 90.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("harmony_voice_mix_level_db", "Synthesized Harmony Voice Amplitude", -40.0, 6.0, -3.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("formant_timbre_correction_ratio", "Formant Preservation Timbre Guard", 0.0, 1.0, 0.85, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("harmony_voice_pan_spread", "Harmony Voice Stereo Spatial Spread", -1.0, 1.0, 0.6, "pan", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_just_intonation_third_correction", "Pure 5:4 Harmonic Major Third Tuning", true, (14, 165, 233)))
        ),
        "LorenzRosslerBifurcationAttractor" => Box::new(
            GenericDspNodeUi::new("LorenzRosslerBifurcationAttractor", "Lorenz & Rössler Chaotic Bifurcation Attractor", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("orbit_integration_rate_hz", "Phase Space Integration Speed", 0.01, 50.0, 1.2, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chaotic_bifurcation_parameter", "Attractor Bifurcation Order", 0.1, 32.0, 14.0, "param", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("attractor_coordinate_projection", "Coordinate Axis Projection Plane", 0.0, 3.0, 0.0, "axis", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("nonlinearity_damping_coefficient", "Phase Orbit Damping Loss", 0.0, 1.0, 0.15, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("attractor_perturbation_injection", "Stochastic Thermal Perturbation", 0.0, 0.5, 0.05, "noise", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_phase_space_bounding", "Attractor Limit-Cycle Bounding", true, (14, 165, 233)))
        ),
        "DualRotorAcousticLeslieCabinet" => Box::new(
            GenericDspNodeUi::new("DualRotorAcousticLeslieCabinet", "Dual-Rotor Acoustic Leslie Speaker Cabinet", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("horn_rotor_speed_rpm", "Treble Horn Rotor Speed", 40.0, 450.0, 380.0, "rpm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("drum_rotor_speed_rpm", "Bass Rotor Drum Speed", 30.0, 380.0, 320.0, "rpm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("motor_ramp_acceleration_time_s", "Chorale-to-Tremolo Motor Ramp Rate", 0.5, 8.0, 2.2, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("doppler_pitch_modulation_depth", "Microphone Acoustic Doppler Shift", 0.0, 1.0, 0.65, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wooden_cabinet_reflection_resonance", "Slotted Wooden Cabinet Reflection Q", 0.0, 1.0, 0.45, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_binaural_dual_mic_capture", "Stereo Dual-Microphone 90° Angle", true, (14, 165, 233)))
        ),
        "RotaryDualHornDopplerModulator" => Box::new(
            GenericDspNodeUi::new("RotaryDualHornDopplerModulator", "Dual-Rotor Doppler Rotary Speaker Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("horn_rotor_speed_rpm", "Treble Horn Rotation Speed", 30.0, 500.0, 380.0, "RPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("drum_rotor_speed_rpm", "Bass Drum Rotor Rotation Speed", 20.0, 450.0, 340.0, "RPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("doppler_frequency_deviation_cents", "Doppler Pitch Deviation Range", 0.0, 100.0, 35.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("amplitude_am_modulation_depth", "Directional AM Modulation Depth", 0.0, 1.0, 0.65, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rotor_acceleration_time_s", "Rotor Inertia Spin-Up Time", 0.2, 10.0, 1.8, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_virtual_microphone_stereo_spread", "Stereo Microphone Angular Placement", true, (14, 165, 233)))
        ),
        "AdaptiveKalmanPitchTrackingFilter" => Box::new(
            GenericDspNodeUi::new("AdaptiveKalmanPitchTrackingFilter", "Kalman Filter Optimal State Pitch Tracker", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("kalman_process_covariance_q", "State Process Covariance Q", 0.0001, 0.1, 0.005, "cov", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("sensor_measurement_noise_r", "Observation Noise Covariance R", 0.01, 10.0, 0.5, "cov", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pitch_tracking_lower_bound_hz", "Low-Frequency Pitch Detection Limit", 20.0, 200.0, 40.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_tracking_upper_bound_hz", "High-Frequency Pitch Detection Limit", 500.0, 4000.0, 1500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("instantaneous_pitch_slew_smoothing", "Pitch Output Glissando Slew Time", 0.0, 100.0, 5.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_harmonic_octave_error_rejection", "Harmonic Octave Jump Rejection", true, (14, 165, 233)))
        ),
        "RotarySpeakerAcousticDeflector" => Box::new(
            GenericDspNodeUi::new("RotarySpeakerAcousticDeflector", "Leslie Rotating Horn & Bass Rotor Acoustic Deflector", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("horn_rotor_rotation_speed_rpm", "High-Frequency Horn Rotation Speed", 0.0, 450.0, 380.0, "RPM", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("bass_rotor_rotation_speed_rpm", "Low-Frequency Drum Rotation Speed", 0.0, 400.0, 340.0, "RPM", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mechanical_acceleration_inertia_sec", "Motor Spin-Up Inertia Time", 0.2, 8.0, 2.5, "sec", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("doppler_frequency_deviation_cents", "Acoustic Doppler Pitch Swing", 0.0, 60.0, 25.0, "cents", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("cabinet_interior_acoustic_reflection", "Wooden Cabinet Resonant Coloration", 0.0, 1.0, 0.55, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_chorale_tremolo_speed_switch", "Fast Tremolo Speed Engagement", true, (14, 165, 233)))
        ),
        "HarmonicCombModulatedChorus" => Box::new(
            GenericDspNodeUi::new("HarmonicCombModulatedChorus", "Multi-Phase Resonant Comb Flanger & Ensemble Chorus", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("comb_center_delay_ms", "Base Chorus Center Delay Time", 1.0, 40.0, 14.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("modulation_depth_cents", "LFO Pitch Excursion Depth", 0.0, 100.0, 35.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lfo_sweep_rate_hz", "Ensemble Modulation LFO Rate", 0.05, 10.0, 0.85, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("feedback_resonance_damping", "Comb Filter Matrix Feedback Damp", -0.95, 0.95, 0.35, "fb", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stereo_phase_quadrature_deg", "Inter-Channel LFO Phase Offset", 0.0, 180.0, 90.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_negative_feedback_flange", "Negative Feedback Hollow Flanging", false, (14, 165, 233)))
        ),
        "RotaryDualDrumDopplerSpeaker" => Box::new(
            GenericDspNodeUi::new("RotaryDualDrumDopplerSpeaker", "Dual Wooden Drum & Treble Horn Leslie Speaker Simulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("treble_horn_target_speed_rpm", "Treble Horn Rotor Velocity", 0.0, 450.0, 395.0, "RPM", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("bass_drum_target_speed_rpm", "Bass Woofer Wooden Rotor Velocity", 0.0, 400.0, 345.0, "RPM", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("belt_friction_acceleration_rate", "Drive Belt Tension Acceleration Time", 0.2, 10.0, 3.2, "sec", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("microphone_placement_distance_cm", "Virtual Stereo Microphone Distance", 10.0, 250.0, 65.0, "cm", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("stereo_mic_angle_spread_deg", "Stereo XY Microphone Angle", 45.0, 180.0, 110.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_horn_reflection_cabinet_color", "Wooden Cabinet Louvre Slats Reflection", true, (14, 165, 233)))
        ),
        "QuadratureChaoticLfoModulator" => Box::new(
            GenericDspNodeUi::new("QuadratureChaoticLfoModulator", "Quadrature Chaotic Orbit LFO Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("lfo_oscillation_rate_hz", "Chaotic LFO Base Frequency", 0.01, 30.0, 0.65, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("bifurcation_chaos_drive", "Nonlinear Bifurcation Drive Parameter", 0.1, 5.0, 1.85, "drive", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("quadrature_phase_offset_deg", "Quadrature Output Phase Shift", 0.0, 180.0, 90.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("fractal_dimension_complexity", "Chaotic Attractor Fractal Density", 1.0, 3.0, 2.15, "dim", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("smoothing_filter_slew_ms", "Trajectory Slew Smoothing Time", 0.0, 200.0, 15.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_tempo_sync_reset", "Beat-Clock Phase Sync Alignment", false, (245, 158, 11)))
        ),
        "BucketBrigadeAnalogFlangerModulator" => Box::new(
            GenericDspNodeUi::new("BucketBrigadeAnalogFlangerModulator", "Analog Bucket-Brigade Delay (BBD) Flanger", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("bbd_clock_sweep_rate_hz", "BBD Clock Modulation LFO Rate", 0.02, 10.0, 0.45, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("manual_delay_center_ms", "Manual Delay Base Center Time", 0.2, 15.0, 2.8, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("feedback_resonance_depth_pct", "Regenerative Feedback Intensity", -0.95, 0.95, 0.72, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bbd_clock_bleed_frequency_hz", "Capacitor Clock Bleed Frequency", 4000.0, 40000.0, 16000.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stereo_phase_spread_deg", "Inter-Channel LFO Phase Separation", 0.0, 180.0, 90.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_through_zero_flanging", "Through-Zero Delay Crossing Mode", true, (245, 158, 11)))
        ),
        "HarmonicResonanceEnvelopeFollower" => Box::new(
            GenericDspNodeUi::new("HarmonicResonanceEnvelopeFollower", "Dynamic Harmonic Resonance Tracking Envelope Follower", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("envelope_attack_time_ms", "Envelope Detector Attack Speed", 0.1, 100.0, 5.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("envelope_release_time_ms", "Envelope Detector Release Decay", 5.0, 2000.0, 120.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spectral_centroid_modulation_depth", "Centroid Brightness Modulation Send", 0.0, 1.0, 0.5, "mod", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sidechain_low_cut_frequency_hz", "Internal Detector Highpass Filter", 20.0, 1000.0, 120.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cv_output_expansion_curve", "Control Voltage Output Transfer Curve", 0.2, 5.0, 1.0, "gamma", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_peak_rms_hybrid_mode", "Hybrid Peak/RMS Detector Fusion", true, (239, 68, 68)))
        ),
        "MultiStageBiquadPhaserModulator" => Box::new(
            GenericDspNodeUi::new("MultiStageBiquadPhaserModulator", "12-Stage Optical Allpass Biquad Phaser", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("phaser_sweep_rate_hz", "LFO Modulation Sweep Rate", 0.02, 20.0, 0.4, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("phaser_sweep_depth_octaves", "Allpass Pole Frequency Sweep Width", 0.5, 6.0, 3.2, "oct", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("feedback_resonance_amount", "Regenerative Notch Feedback Intensity", -0.95, 0.95, 0.65, "fdbk", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("center_pole_frequency_hz", "Modulation Center Frequency", 100.0, 8000.0, 1100.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stereo_quadrature_phase_offset_deg", "Stereo LFO Quadrature Phase Spread", 0.0, 180.0, 90.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_photocell_light_dependent_lag", "Photocell Optical LDR Lag Emulation", true, (99, 102, 241)))
        ),
        "LogarithmicBesselFilterEnvelopeFollower" => Box::new(
            GenericDspNodeUi::new("LogarithmicBesselFilterEnvelopeFollower", "Bessel Filter Linear-Phase Envelope Follower", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("detector_attack_time_ms", "Envelope Detection Attack Time Constant", 0.1, 200.0, 5.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("detector_release_time_ms", "Envelope Detection Release Decay Time", 5.0, 2500.0, 140.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("bessel_filter_cutoff_hz", "Smoothing Bessel Filter Cutoff", 5.0, 500.0, 45.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("logarithmic_decibel_range_db", "Logarithmic Dynamic Range Span", 12.0, 96.0, 60.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("peak_to_rms_ballistics_blend", "Peak vs RMS Detection Ballistics Blend", 0.0, 1.0, 0.35, "blend", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_hysteresis_gate_squelch", "Noise Floor Squelch Hysteresis Gate", true, (34, 197, 94)))
        ),
        "DualRotorLeslieDopplerSpeaker" => Box::new(
            GenericDspNodeUi::new("DualRotorLeslieDopplerSpeaker", "Dual-Rotor Doppler Horn & Drum Rotary Speaker", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("treble_horn_rotation_speed_hz", "Upper Treble Horn Rotor Speed", 0.5, 12.0, 6.8, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bass_drum_rotation_speed_hz", "Lower Bass Drum Rotor Speed", 0.4, 10.0, 5.9, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("doppler_frequency_shift_depth_cents", "Doppler Acoustic Pitch Modulation Depth", 0.0, 100.0, 32.0, "cents", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("cabinet_wooden_cavity_reflection_mix", "Cabinet Wooden Chamber Reflection Flare", 0.0, 1.0, 0.65, "mix", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stereo_microphone_placement_angle_deg", "Stereo Microphone Capture Angle", 30.0, 180.0, 90.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_slow_fast_motor_inertia_ramp", "Two-Speed Motor Acceleration Inertia Ramp", true, (34, 197, 94)))
        ),
        "QuadratureSineCosineBesselModulator" => Box::new(
            GenericDspNodeUi::new("QuadratureSineCosineBesselModulator", "Dual Quadrature Sine/Cosine Bessel Modulation LFO", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("lfo_cycle_rate_hz", "LFO Modulation Cycle Frequency", 0.01, 50.0, 1.25, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("quadrature_phase_offset_deg", "Sine vs Cosine Quadrature Phase Angle Offset", 0.0, 180.0, 90.0, "deg", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("bessel_filter_smoothing_time_ms", "Bessel Polynomial Slew Smoothing Rate", 0.0, 50.0, 8.5, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chaotic_orbit_lorenz_wobble", "Strange Attractor Orbital Phase Wobble", 0.0, 1.0, 0.22, "wob", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("through_zero_bipolar_depth", "Bipolar Through-Zero Cross-Modulation Depth", 0.0, 1.0, 0.85, "depth", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_midi_clock_tempo_sync", "Host DAW Transport Beat & Tempo Synchronization", false, (34, 197, 94)))
        ),
        "ChaoticStrangeAttractorLfoModulator" => Box::new(
            GenericDspNodeUi::new("ChaoticStrangeAttractorLfoModulator", "Rossler & Lorenz Strange Attractor Multi-Output Chaotic LFO", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("attractor_evolution_speed_rate", "Chaotic Strange Attractor Evolution Speed", 0.01, 50.0, 1.5, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chaotic_attractor_model_select", "Attractor Mathematical System Selection", 0.0, 2.0, 0.0, "model", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase_space_radius_scale", "Phase Space Trajectory Coordinate Scaling", 0.1, 5.0, 1.2, "scale", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bifurcation_parameter_tuning", "Bifurcation Control Parameter (r / c)", 5.0, 50.0, 28.0, "param", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("tri_axis_xyz_quadrature_spread", "Tri-Axis X/Y/Z Output Quadrature Phase Spread", 0.0, 1.0, 0.65, "spread", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_tempo_beat_resync_pulse", "DAW Bar/Beat Transport Phase Perturbation Sync", false, (34, 197, 94)))
        ),
        "StochasticBrownianMotionRandomWalkModulator" => Box::new(
            GenericDspNodeUi::new("StochasticBrownianMotionRandomWalkModulator", "Fractional Brownian Motion (fBm) Random Walk LFO", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("hurst_exponent_roughness_h", "Fractal Hurst Self-Similarity Exponent (H)", 0.05, 0.95, 0.5, "H", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diffusion_rate_step_speed", "Stochastic Particle Diffusion Step Speed", 0.1, 100.0, 5.0, "step/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ornstein_uhlenbeck_mean_reversion", "Ornstein-Uhlenbeck Mean-Reverting Pull", 0.0, 5.0, 0.65, "pull", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("potential_barrier_boundary_range", "Bounded Range Amplitude Limit Scale", 0.1, 10.0, 1.0, "range", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("quadrature_channel_correlation", "Multi-Channel Cross-Correlation Coefficient", -1.0, 1.0, 0.0, "corr", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_slewed_continuous_spline", "Cubic Hermite Spline Output Smoothing", true, (34, 197, 94)))
        ),
        "ChaoticDuffingOscillatorDoubleWellModulator" => Box::new(
            GenericDspNodeUi::new("ChaoticDuffingOscillatorDoubleWellModulator", "Chaotic Duffing Double-Well Potential Modulator & Complex LFO", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("forcing_amplitude_gamma", "Duffing Harmonic Forcing Amplitude (Gamma)", 0.0, 2.0, 0.45, "force", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("forcing_frequency_omega_hz", "Duffing Drive Frequency (Omega)", 0.01, 30.0, 1.25, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("linear_stiffness_alpha", "Linear Restoring Stiffness (Alpha)", -2.0, 2.0, -1.0, "stiff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cubic_nonlinearity_beta", "Nonlinear Hardening Restoring Force (Beta)", 0.1, 5.0, 1.0, "beta", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("viscous_damping_delta", "Viscous Friction Damping (Delta)", 0.01, 1.0, 0.25, "damp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_well_hopping_gate", "Inter-Well Transition Gate Pulse", true, (34, 197, 94)))
        ),
        "ChaoticLorenzAttractorTripleAxisLfoModulator" => Box::new(
            GenericDspNodeUi::new("ChaoticLorenzAttractorTripleAxisLfoModulator", "3D Lorenz Strange Attractor Chaotic Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("attractor_cycle_speed_hz", "Chaotic Orbit Integration Speed Rate", 0.02, 40.0, 1.5, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("lorenz_sigma_prandtl", "Lorenz Prandtl Fluid Parameter (Sigma)", 1.0, 30.0, 10.0, "sigma", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lorenz_rho_rayleigh", "Lorenz Rayleigh Convection Parameter (Rho)", 5.0, 60.0, 28.0, "rho", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lorenz_beta_geometry", "Lorenz Geometric Aspect Ratio (Beta)", 0.5, 5.0, 2.67, "beta", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("modulation_axis_blend_ratio", "Triple-Axis (X, Y, Z) Signal Blend", 0.0, 1.0, 0.33, "blend", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_bipolar_modulation_output", "Bipolar Modulation Range (-1.0 to +1.0)", true, (34, 197, 94)))
        ),
        "FractionalOrderBrownianMotionLfoModulator" => Box::new(
            GenericDspNodeUi::new("FractionalOrderBrownianMotionLfoModulator", "Fractional Brownian Motion LFO Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("lfo_rate", "Base Stochastic Walk Speed", 0.01, 50.0, 0.5, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("hurst_exponent", "Hurst Memory Exponent (H)", 0.05, 0.95, 0.72, "H", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("octave_octaves", "Fractal Detail Octaves", 1.0, 8.0, 4.0, "oct", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("smoothing_factor", "Output Lowpass Smoothing", 0.0, 1.0, 0.40, "smooth", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bipolar_depth", "Modulation Output Depth", 0.0, 1.0, 0.80, "depth", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("chaos_inject", "Randomized Burst Injection", 0.0, 1.0, 0.20, "chaos", (239, 68, 68)))
        ),
        "ChaoticRosslerAttractorLfoModulator" => Box::new(
            GenericDspNodeUi::new("ChaoticRosslerAttractorLfoModulator", "Chaotic Rössler Attractor LFO Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("integration_rate", "Attractor Integration Clock Speed", 0.01, 30.0, 0.6, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("attractor_param_a", "Spiral Expansion Parameter (a)", 0.05, 0.4, 0.2, "a", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("attractor_param_b", "Z-Axis Threshold Parameter (b)", 0.05, 0.5, 0.2, "b", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("attractor_param_c", "Fold-Back Limit Parameter (c)", 2.0, 18.0, 5.7, "c", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("output_bipolar_depth", "Peak Modulation Output Depth", 0.0, 1.0, 0.85, "depth", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mod_axis_projection", "Orbital Coordinate Axis Projection", 0.0, 2.0, 0.0, "axis", (99, 102, 241)))
        ),
        "ChaoticDoubleWellDuffingLfoModulator" => Box::new(
            GenericDspNodeUi::new("ChaoticDoubleWellDuffingLfoModulator", "Chaotic Double-Well Duffing LFO Modulator", DspNodeCategory::Modulation)
                .with_param(DspParamDescriptor::new_linear("driving_frequency_hz", "External Sinusoidal Driving Clock", 0.01, 20.0, 0.4, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("driving_amplitude_force", "Periodic Driving Force Magnitude", 0.1, 2.0, 0.35, "force", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("viscous_damping_gamma", "Potential Well Viscous Friction", 0.01, 0.8, 0.15, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("potential_well_depth", "Double-Well Barrier Height", 0.1, 3.0, 1.0, "barrier", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bipolar_modulation_depth", "LFO Output Modulation Depth", 0.0, 1.0, 0.80, "depth", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("phase_space_axis_select", "State Variable Output (X / Velocity)", 0.0, 1.0, 0.0, "axis", (34, 197, 94)))
        ),
        _ => return None,
    };
    Some(node)
}
