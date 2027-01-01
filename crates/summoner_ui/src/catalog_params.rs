// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Parameter range specs and suggested parameter lists for DSP catalog entries.

/// Slider range and display metadata inferred from a parameter name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamSpec {
    pub min: f32,
    pub max: f32,
    pub logarithmic: bool,
    pub unit: &'static str,
}

/// Infer a clean UI slider range from a parameter name.
pub fn param_spec(name: &str) -> ParamSpec {
    let lower = name.to_ascii_lowercase();
    if lower == "tremolo_rate_hz" {
        ParamSpec {
            min: 0.2,
            max: 20.0,
            logarithmic: false,
            unit: "Hz",
        }
    } else if lower == "flutter_rate_hz" {
        ParamSpec {
            min: 0.0,
            max: 40.0,
            logarithmic: false,
            unit: "Hz",
        }
    } else if lower == "rate_hz" {
        ParamSpec {
            min: 0.1,
            max: 40.0,
            logarithmic: true,
            unit: "Hz",
        }
    } else if lower == "base_freq_hz" {
        ParamSpec {
            min: 60.0,
            max: 4000.0,
            logarithmic: true,
            unit: "Hz",
        }
    } else if lower == "freq"
        || lower == "frequency"
        || lower == "cutoff"
        || lower.ends_with("_hz")
        || lower.ends_with("_freq")
    {
        ParamSpec {
            min: 20.0,
            max: 20_000.0,
            logarithmic: true,
            unit: "Hz",
        }
    } else if matches!(
        lower.as_str(),
        "mix"
            | "dry_wet"
            | "wet_mix"
            | "room_size"
            | "damp"
            | "damping"
            | "high_damping"
            | "string_damping"
            | "body_mix"
            | "dispersion_factor"
            | "feedback"
            | "resonance"
            | "depth"
            | "pw"
            | "morph"
            | "warmth"
            | "blend"
            | "env_mod"
            | "accent"
            | "waveform"
            | "hardness"
            | "bark"
            | "tonebar"
            | "damper_clunk"
            | "tarab_bleed"
            | "key_click"
            | "crosstalk"
            | "blur"
            | "freeze"
            | "scrub_position"
            | "spray"
            | "reverse_probability"
            | "stereo_spread"
            | "stereo_width"
            | "sustain_pedal"
            | "una_corda_pedal"
            | "sostenuto_pedal"
            | "sympathetic_resonance"
            | "mic_perspective"
            | "damper_resonance"
            | "vibrato_depth"
            | "hiki_iro"
            | "percussion_enabled"
            | "maximizer_enabled"
            | "transformer_iron"
            | "hysteresis"
            | "wow_flutter"
            | "saturation"
            | "murai_iki"
            | "palm_mute"
            | "string_stiffness"
            | "fret_buzz"
            | "soundboard_mix"
            | "slide"
            | "brassiness"
            | "register_vent"
            | "subtone"
            | "cassotto_aperture"
            | "water_fill"
            | "tongue_position"
            | "tongue_height"
            | "velum_opening"
            | "lip_opening"
            | "radial_position"
            | "air_cavity_depth"
            | "tension_pitch_drop"
            | "tube_mix"
            | "tremolo_depth"
            | "overblow"
            | "chest_width"
            | "strike_position"
            | "mallet_hardness"
            | "bow_pressure"
            | "wah_mix"
            | "filter_cutoff"
            | "filter_res"
            | "tune"
            | "volume"
            | "one_shot"
            | "filter_norm"
            | "res_norm"
            | "drive_norm"
            | "sub_level"
            | "filter_env"
            | "lfo_wobble"
            | "attack_norm"
            | "decay_norm"
            | "release_norm"
            | "table_pos"
            | "bypass"
            | "detune_spread"
            | "fm_depth"
            | "harmonic_ratio"
            | "op2_level"
            | "op3_level"
            | "brightness"
            | "portamento"
            | "isp_protection"
            | "master_dry_wet"
            | "correction_speed"
            | "formant_preservation"
            | "sibilance_mix"
            | "pulse_width"
            | "active"
            | "shuffle_amount"
            | "harmony_mix"
            | "suppression"
            | "brilliance"
            | "sidechain_threshold"
            | "flux"
            | "morph_amount"
            | "inharmonicity"
            | "viscosity"
            | "noise_level"
    ) {
        ParamSpec {
            min: 0.0,
            max: 1.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "playback_rate" {
        ParamSpec {
            min: 0.25,
            max: 4.0,
            logarithmic: true,
            unit: "x",
        }
    } else if lower == "slice_mode" {
        ParamSpec {
            min: 0.0,
            max: 4.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "pitch_semitones" {
        ParamSpec {
            min: -24.0,
            max: 24.0,
            logarithmic: false,
            unit: "st",
        }
    } else if lower == "chopper_rate" {
        ParamSpec {
            min: 0.1,
            max: 100.0,
            logarithmic: true,
            unit: "Hz",
        }
    } else if lower == "arp_1" || lower == "arp_2" {
        ParamSpec {
            min: 0.0,
            max: 24.0,
            logarithmic: false,
            unit: "st",
        }
    } else if lower == "profile" {
        ParamSpec {
            min: 0.0,
            max: 5.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "vowel_preset" {
        ParamSpec {
            min: 0.0,
            max: 7.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "unison_detune_cents" {
        ParamSpec {
            min: 0.0,
            max: 5.0,
            logarithmic: false,
            unit: "c",
        }
    } else if lower == "string_inharmonicity_b" {
        ParamSpec {
            min: 0.000_05,
            max: 0.005,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "cutup_ratio" {
        ParamSpec {
            min: 0.15,
            max: 0.50,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "chiff_duration_ms" {
        ParamSpec {
            min: 5.0,
            max: 80.0,
            logarithmic: false,
            unit: "ms",
        }
    } else if lower == "tracker_speed" {
        ParamSpec {
            min: 0.5,
            max: 2.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "bellows_pressure" {
        ParamSpec {
            min: -1200.0,
            max: 1200.0,
            logarithmic: false,
            unit: "Pa",
        }
    } else if lower == "musette_detune" {
        ParamSpec {
            min: 0.0,
            max: 35.0,
            logarithmic: false,
            unit: "c",
        }
    } else if lower == "crank_speed" {
        ParamSpec {
            min: 0.0,
            max: 12.56,
            logarithmic: false,
            unit: "rad/s",
        }
    } else if lower == "spindle_speed" {
        ParamSpec {
            min: 0.0,
            max: 18.84,
            logarithmic: false,
            unit: "rad/s",
        }
    } else if lower == "chien_clearance" {
        ParamSpec {
            min: 0.0,
            max: 2.0,
            logarithmic: false,
            unit: "mm",
        }
    } else if lower == "wrist_acceleration" {
        ParamSpec {
            min: 0.0,
            max: 20.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "open_quotient" {
        ParamSpec {
            min: 0.2,
            max: 0.9,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "breath_tilt" {
        ParamSpec {
            min: -1.0,
            max: 1.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "jet_distance_mm" {
        ParamSpec {
            min: 2.0,
            max: 25.0,
            logarithmic: false,
            unit: "mm",
        }
    } else if lower == "speed_quotient" {
        ParamSpec {
            min: 0.5,
            max: 4.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "voicing_amplitude" {
        ParamSpec {
            min: 0.0,
            max: 1.5,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "mute" {
        ParamSpec {
            min: 0.0,
            max: 3.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "pluck_position" {
        ParamSpec {
            min: 0.05,
            max: 0.5,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "bow_position" {
        ParamSpec {
            min: 0.02,
            max: 0.5,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "reed_stiffness" {
        ParamSpec {
            min: 0.4,
            max: 2.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "breath_noise" {
        ParamSpec {
            min: 0.0,
            max: 0.35,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "pressure" {
        ParamSpec {
            min: 0.0,
            max: 1.4,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "blowing_pressure" {
        ParamSpec {
            min: 0.0,
            max: 4000.0,
            logarithmic: false,
            unit: "Pa",
        }
    } else if lower == "meri_kari" {
        ParamSpec {
            min: -300.0,
            max: 200.0,
            logarithmic: false,
            unit: "c",
        }
    } else if lower == "embouchure_angle" {
        ParamSpec {
            min: 10.0,
            max: 60.0,
            logarithmic: false,
            unit: "deg",
        }
    } else if lower == "lip_tension" {
        ParamSpec {
            min: 0.01,
            max: 3.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "width" || lower == "vowel_morph" || lower == "kit" || lower == "mode" {
        ParamSpec {
            min: 0.0,
            max: 4.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "vibrato_mode" {
        ParamSpec {
            min: 0.0,
            max: 6.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower.starts_with("drawbar_") {
        ParamSpec {
            min: 0.0,
            max: 8.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "semitones" {
        ParamSpec {
            min: -24.0,
            max: 24.0,
            logarithmic: false,
            unit: "st",
        }
    } else if matches!(
        lower.as_str(),
        "shimmer_semitones" | "shimmer" | "formant_shift" | "meend"
    ) {
        ParamSpec {
            min: -12.0,
            max: 12.0,
            logarithmic: false,
            unit: "st",
        }
    } else if lower == "drive" {
        ParamSpec {
            min: 0.0,
            max: 10.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "gain" || lower == "output_gain" {
        ParamSpec {
            min: 0.0,
            max: 2.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "delay_time" || lower == "time" {
        ParamSpec {
            min: 0.001,
            max: 2.0,
            logarithmic: true,
            unit: "s",
        }
    } else if lower == "decay" {
        ParamSpec {
            min: 0.04,
            max: 1.5,
            logarithmic: false,
            unit: "s",
        }
    } else if lower == "decay_t60_sec" {
        ParamSpec {
            min: 0.1,
            max: 20.0,
            logarithmic: false,
            unit: "s",
        }
    } else if lower == "rate" {
        ParamSpec {
            min: 0.05,
            max: 20.0,
            logarithmic: true,
            unit: "Hz",
        }
    } else if lower.starts_with("band_") && lower.ends_with("_gain") {
        ParamSpec {
            min: -24.0,
            max: 24.0,
            logarithmic: false,
            unit: "dB",
        }
    } else if lower == "q" {
        ParamSpec {
            min: 0.1,
            max: 20.0,
            logarithmic: true,
            unit: "",
        }
    } else if lower == "filter_type" {
        ParamSpec {
            min: 0.0,
            max: 6.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "knee_db" {
        ParamSpec {
            min: 0.0,
            max: 12.0,
            logarithmic: false,
            unit: "dB",
        }
    } else if lower == "ceiling_db" {
        ParamSpec {
            min: -12.0,
            max: 0.0,
            logarithmic: false,
            unit: "dB",
        }
    } else if lower == "saturation_drive" {
        ParamSpec {
            min: 0.0,
            max: 4.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "pitch_scale" || lower == "stretch_ratio" {
        ParamSpec {
            min: 0.25,
            max: 4.0,
            logarithmic: true,
            unit: "x",
        }
    } else if lower == "courant" {
        ParamSpec {
            min: 0.1,
            max: 0.68,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "odd_even_balance" {
        ParamSpec {
            min: -1.0,
            max: 1.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "spectral_tilt_db" {
        ParamSpec {
            min: -24.0,
            max: 24.0,
            logarithmic: false,
            unit: "dB",
        }
    } else if lower == "noise_residual_gain" || lower == "plasma_heat" {
        ParamSpec {
            min: 0.0,
            max: 2.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "spark_rate_hz" {
        ParamSpec {
            min: 1.0,
            max: 2000.0,
            logarithmic: true,
            unit: "Hz",
        }
    } else if lower == "breakdown_voltage_kv" {
        ParamSpec {
            min: 1.0,
            max: 100.0,
            logarithmic: false,
            unit: "kV",
        }
    } else if lower == "lattice" {
        ParamSpec {
            min: 0.0,
            max: 2.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "suppression_db" {
        ParamSpec {
            min: -60.0,
            max: 0.0,
            logarithmic: false,
            unit: "dB",
        }
    } else if lower == "target_lufs" {
        ParamSpec {
            min: -40.0,
            max: 0.0,
            logarithmic: false,
            unit: "LUFS",
        }
    } else if lower == "harmonics" {
        ParamSpec {
            min: 1.0,
            max: 64.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "harmony_voices" {
        ParamSpec {
            min: 1.0,
            max: 4.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "interval_1" || lower == "interval_2" {
        ParamSpec {
            min: -24.0,
            max: 24.0,
            logarithmic: false,
            unit: "st",
        }
    } else if lower == "max_cut_db" {
        ParamSpec {
            min: -24.0,
            max: 24.0,
            logarithmic: false,
            unit: "dB",
        }
    } else if lower == "attack_gain" || lower == "sustain_gain" {
        ParamSpec {
            min: 0.5,
            max: 2.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "grain_ms" {
        ParamSpec {
            min: 10.0,
            max: 200.0,
            logarithmic: true,
            unit: "ms",
        }
    } else if lower == "pressure_damping" {
        ParamSpec {
            min: 0.8,
            max: 0.9999,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "sound_speed" {
        ParamSpec {
            min: 100.0,
            max: 2000.0,
            logarithmic: false,
            unit: "m/s",
        }
    } else if lower == "room_radius" {
        ParamSpec {
            min: 0.5,
            max: 20.0,
            logarithmic: false,
            unit: "m",
        }
    } else if lower == "speed" {
        ParamSpec {
            min: 0.0,
            max: 2.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "mic_spread_deg" {
        ParamSpec {
            min: 0.0,
            max: 180.0,
            logarithmic: false,
            unit: "deg",
        }
    } else if lower == "rt60" {
        ParamSpec {
            min: 0.1,
            max: 20.0,
            logarithmic: true,
            unit: "s",
        }
    } else if lower == "room_width" || lower == "room_depth" {
        ParamSpec {
            min: 2.0,
            max: 50.0,
            logarithmic: false,
            unit: "m",
        }
    } else if lower == "early_gain" || lower == "late_gain" || lower == "sensitivity" {
        ParamSpec {
            min: 0.0,
            max: 2.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "x" || lower == "y" || lower == "z" {
        ParamSpec {
            min: -20.0,
            max: 20.0,
            logarithmic: false,
            unit: "m",
        }
    } else if lower == "resonance_q" {
        ParamSpec {
            min: 0.5,
            max: 12.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "sweep_range_octaves" {
        ParamSpec {
            min: 0.5,
            max: 6.0,
            logarithmic: false,
            unit: "oct",
        }
    } else if lower == "drive_db" {
        ParamSpec {
            min: 0.0,
            max: 24.0,
            logarithmic: false,
            unit: "dB",
        }
    } else if lower == "stutter_len_frames" {
        ParamSpec {
            min: 64.0,
            max: 4095.0,
            logarithmic: false,
            unit: "smp",
        }
    } else if lower == "block_size" {
        ParamSpec {
            min: 64.0,
            max: 2048.0,
            logarithmic: false,
            unit: "smp",
        }
    } else if lower == "stop_time_sec" || lower == "start_time_sec" {
        ParamSpec {
            min: 0.05,
            max: 5.0,
            logarithmic: true,
            unit: "s",
        }
    } else if lower.contains("db")
        || lower.starts_with("threshold")
        || lower.ends_with("_threshold")
    {
        ParamSpec {
            min: -60.0,
            max: 12.0,
            logarithmic: false,
            unit: "dB",
        }
    } else if lower == "ratio" {
        ParamSpec {
            min: 1.0,
            max: 20.0,
            logarithmic: false,
            unit: ":1",
        }
    } else if lower == "release_ms" {
        ParamSpec {
            min: 5.0,
            max: 2000.0,
            logarithmic: true,
            unit: "ms",
        }
    } else if lower == "attack" || lower == "release" || lower == "limiter_release_ms" {
        ParamSpec {
            min: 0.5,
            max: 1000.0,
            logarithmic: true,
            unit: "ms",
        }
    } else if lower == "grain_size_ms" || lower == "grain_duration_ms" {
        ParamSpec {
            min: 5.0,
            max: 500.0,
            logarithmic: true,
            unit: "ms",
        }
    } else if lower == "density" {
        ParamSpec {
            min: 1.0,
            max: 250.0,
            logarithmic: false,
            unit: "gr/s",
        }
    } else if lower == "horn_drum_balance" || lower == "horn_drum_balance_pct" {
        ParamSpec {
            min: 0.0,
            max: 100.0,
            logarithmic: false,
            unit: "%",
        }
    } else if lower == "bow_force" {
        ParamSpec {
            min: 0.0,
            max: 5.0,
            logarithmic: false,
            unit: "N",
        }
    } else if lower == "oshi_ite" {
        ParamSpec {
            min: 0.0,
            max: 30.0,
            logarithmic: false,
            unit: "N",
        }
    } else if lower == "bridge_offset" {
        ParamSpec {
            min: -0.2,
            max: 0.2,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "air_gap" {
        ParamSpec {
            min: 0.2,
            max: 5.0,
            logarithmic: false,
            unit: "mm",
        }
    } else if lower == "jawari_gap" {
        ParamSpec {
            min: 0.0,
            max: 2.0,
            logarithmic: false,
            unit: "mm",
        }
    } else if lower == "ground_damping" {
        ParamSpec {
            min: 0.001,
            max: 0.5,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "duffing_nonlinearity" {
        ParamSpec {
            min: 0.0,
            max: 5.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "boundary_tension" {
        ParamSpec {
            min: 0.0,
            max: 2.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "folds" {
        ParamSpec {
            min: 1.0,
            max: 16.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "stages" {
        ParamSpec {
            min: 1.0,
            max: 6.0,
            logarithmic: false,
            unit: "",
        }
    } else if lower == "bits" || lower == "bit_depth" {
        ParamSpec {
            min: 1.0,
            max: 16.0,
            logarithmic: false,
            unit: "bit",
        }
    } else if lower == "downsample"
        || lower == "sample_reduction"
        || lower == "sample_rate_reduction"
    {
        ParamSpec {
            min: 1.0,
            max: 32.0,
            logarithmic: false,
            unit: "x",
        }
    } else {
        ParamSpec {
            min: -100.0,
            max: 100.0,
            logarithmic: false,
            unit: "",
        }
    }
}

/// Suggested parameter names for a device kind shown in the Devices `+ Param` menu.
pub fn known_params_for_kind(kind: &str) -> &'static [&'static str] {
    match kind {
        "EffectDelay" => &["delay_time", "feedback", "damp", "mix"],
        "EffectReverb" => &["room_size", "damp", "mix"],
        "PlateTank" => &[
            "decay_t60_sec",
            "high_damping",
            "dispersion_factor",
            "wet_mix",
            "stereo_width",
        ],
        "SpringLattice" => &["ground_damping", "duffing_nonlinearity", "boundary_tension"],
        "EffectChorus" => &["rate", "depth", "mix"],
        "EffectFlanger" => &["rate", "depth", "feedback", "mix"],
        "EffectPhaser" => &["rate", "depth", "feedback", "stages", "mix"],
        "FilterSVF" | "FilterLadder" => &["cutoff", "resonance"],
        "BiquadFilter" => &["cutoff", "q", "gain_db", "filter_type"],
        "FilterComb" => &["freq", "feedback"],
        "MultiChannelSpectralEqualizerNode" => &[
            "band_0_gain",
            "band_1_gain",
            "band_2_gain",
            "band_3_gain",
            "band_4_gain",
            "band_5_gain",
            "band_6_gain",
            "band_7_gain",
        ],
        "ParametricEqNode" => &[
            "band_0_freq",
            "band_0_gain",
            "band_1_freq",
            "band_1_gain",
            "band_2_freq",
            "band_2_gain",
            "band_3_freq",
            "band_3_gain",
            "band_4_freq",
            "band_4_gain",
            "band_5_freq",
            "band_5_gain",
            "band_6_freq",
            "band_6_gain",
            "band_7_freq",
            "band_7_gain",
        ],
        "FormantMorphFilterNode" => &["vowel_morph", "formant_shift", "resonance", "mix"],
        "SpectralFreezeNode" => &["freeze", "shimmer_semitones", "blur", "mix"],
        "GranularCloudNode" => &[
            "grain_duration_ms",
            "density",
            "scrub_position",
            "spray",
            "dry_wet",
            "freeze",
            "feedback",
            "reverse_probability",
            "stereo_spread",
        ],
        "RotarySpeakerNode" => &[
            "speed",
            "drive",
            "horn_drum_balance",
            "mic_spread_deg",
            "mix",
        ],
        "ConvolutionReverb" => &["mix"],
        "SpatialRoomNode" => &[
            "rt60",
            "mix",
            "damping",
            "room_width",
            "room_depth",
            "early_gain",
            "late_gain",
        ],
        "BinauralSpatialPannerNode" => &["x", "y", "z"],
        "AutoWah" => &[
            "base_freq_hz",
            "mix",
            "resonance_q",
            "sensitivity",
            "sweep_range_octaves",
            "drive_db",
        ],
        "AutoTune" => &["correction_speed", "formant_preservation", "mix"],
        "Vocoder" => &[
            "formant_shift",
            "release_ms",
            "sibilance_mix",
            "freeze",
            "mix",
        ],
        "VocalPitchFormantCorrectorNode" => &["correction_speed", "formant_shift"],
        "GlitchGate" => &["rate_hz", "pulse_width"],
        "GlitchStutter" => &["active", "stutter_len_frames"],
        "GlitchShuffle" => &["shuffle_amount"],
        "TapeStop" => &["active", "stop_time_sec", "start_time_sec"],
        "AudioReverse" => &["block_size"],
        "RingModulator" => &["freq", "waveform"],
        "FrequencyShifter" => &["freq"],
        "PitchShifterNode" => &["semitones", "mix"],
        "MidSideNode" => &["width"],
        "CompressorNode" => &["threshold", "ratio", "attack", "release"],
        "MultibandCompressorNode" => &[
            "low_mid_freq",
            "mid_high_freq",
            "low_threshold",
            "mid_threshold",
            "high_threshold",
        ],
        "MultibandCompressor8Node" => &[
            "drive_db",
            "ceiling_db",
            "limiter_release_ms",
            "maximizer_enabled",
            "mix",
            "output_gain_db",
        ],
        "LimiterNode" => &["threshold", "release"],
        "TruePeakLimiter" => &[
            "threshold_db",
            "ceiling_db",
            "knee_db",
            "release_ms",
            "isp_protection",
        ],
        "MultibandDynamicsProcessor" => &[
            "master_output_gain_db",
            "master_dry_wet",
            "low_mid_freq",
            "mid_freq",
            "mid_high_freq",
            "low_threshold",
            "low_mid_threshold",
            "high_mid_threshold",
            "high_threshold",
            "saturation_drive",
        ],
        "NoiseGateNode" => &["threshold", "ratio", "attack", "release"],
        "DeesserNode" => &["freq", "threshold", "ratio", "attack", "release"],
        "TapeSaturationNode" | "TubeSaturationNode" => &["drive", "warmth", "mix"],
        "ConsoleEmulationNode" => &[
            "mode",
            "drive",
            "warmth",
            "transformer_iron",
            "crosstalk",
            "output_gain",
            "mix",
        ],
        "DistortionNode" => &["drive", "mix"],
        "WavefolderNode" => &["drive", "threshold", "folds", "mix"],
        "BitcrusherNode" => &["bit_depth", "sample_reduction", "mix"],
        "HarmonicExciterNode" => &["freq", "drive", "mix"],
        "NamAmpNode" => &["drive", "output_gain", "gate_threshold"],
        "GainNode" => &["gain"],
        "SpectrogramArtNode" => &["min_freq_hz", "max_freq_hz", "pitch_scale"],
        "WaveguideMesh" => &["courant"],
        "SpectralResynthesisEngine" => &[
            "morph_amount",
            "inharmonicity",
            "odd_even_balance",
            "spectral_tilt_db",
            "noise_residual_gain",
        ],
        "QuantumStateVectorOscillator" => &["freq"],
        "PlasmaArcSynthesizerNode" => &["spark_rate_hz", "breakdown_voltage_kv", "plasma_heat"],
        "MolecularVibrationResonatorNode" => &["fundamental_hz", "lattice"],
        "RnnoiseNode" => &["suppression_db"],
        "AiAutoGainNode" => &["target_lufs"],
        "DdspTimbreTransferNode" => &["noise_level", "harmonics"],
        "VocalHarmonyGeneratorNode" => {
            &["harmony_mix", "harmony_voices", "interval_1", "interval_2"]
        }
        "NeuralDereverbNode" => &["suppression", "release"],
        "NeuralSuperResolutionNode" => &["brilliance", "mix"],
        "AutomatedDynamicEqNode" => &["notch_frequency_hz", "max_cut_db", "sidechain_threshold"],
        "NeuralTransientShaperNode" => &["attack_gain", "sustain_gain"],
        "WsolaTimeStretcher" => &[
            "pitch_semitones",
            "stretch_ratio",
            "grain_ms",
            "flux",
            "mix",
            "mode",
        ],
        "NavierStokesFluidNode" => &["viscosity", "pressure_damping", "sound_speed"],
        "HyperbolicReverbNode" => &["room_radius"],
        "OscSaw" | "OscSine" | "OscTriangle" | "OscLFO" => &["freq"],
        "OscPulse" => &["freq", "pw"],
        "OscWavetable" => &["freq", "morph"],
        "FmOperatorPair" => &["freq", "ratio"],
        "GlitchPercussionSynth" | "PluckedStringNode" => &["freq"],
        "DrumMachineDevice" => &["gain", "kit"],
        "ElectricPianoNode" => &[
            "gain",
            "hardness",
            "air_gap",
            "bark",
            "tonebar",
            "damper_clunk",
        ],
        "ConcertGrandPiano" | "SummonedPiano" => &[
            "profile",
            "sustain_pedal",
            "una_corda_pedal",
            "sostenuto_pedal",
            "unison_detune_cents",
            "string_inharmonicity_b",
            "duplex_mix",
            "sympathetic_resonance",
            "mic_perspective",
            "damper_resonance",
            "gain",
        ],
        "PipeOrgan" => &[
            "gain",
            "cutup_ratio",
            "chiff_duration_ms",
            "tracker_speed",
            "tremulant_depth",
            "tremulant_rate_hz",
            "profile",
            "chest_width",
        ],
        "FreeReed" => &["bellows_pressure", "cassotto_aperture", "musette_detune"],
        "Clavinet" => &["gain", "hardness", "damping", "blend", "wah_mix"],
        "HurdyGurdy" => &["crank_speed", "chien_clearance", "wrist_acceleration"],
        "GlassArmonica" => &["spindle_speed", "water_fill"],
        "VocalTract" => &[
            "vowel_preset",
            "tongue_position",
            "tongue_height",
            "velum_opening",
            "lip_opening",
            "gain",
        ],
        "GlottalPulse" => &["open_quotient", "speed_quotient", "voicing_amplitude"],
        "PercussionMembrane" => &[
            "profile",
            "radial_position",
            "air_cavity_depth",
            "tension_pitch_drop",
            "gain",
        ],
        "StruckIdiophoneResonator"
        | "Marimba"
        | "Vibraphone"
        | "Xylophone"
        | "Glockenspiel"
        | "Kalimba" => &[
            "profile",
            "tube_mix",
            "tremolo_depth",
            "tremolo_rate_hz",
            "mallet_hardness",
            "strike_position",
            "sustain_pedal",
        ],
        "ModalSynthesis" => &["strike_position", "mallet_hardness", "bow_pressure"],
        "TonewheelOrganNode" => &[
            "gain",
            "key_click",
            "crosstalk",
            "percussion_enabled",
            "vibrato_mode",
            "drawbar_1",
            "drawbar_2",
            "drawbar_3",
            "drawbar_4",
            "drawbar_5",
            "drawbar_6",
            "drawbar_7",
            "drawbar_8",
            "drawbar_9",
        ],
        "SitarNode" => &["gain", "meend", "jawari_gap", "tarab_bleed"],
        "BowedString" | "Violin" | "SummonedViolin" | "Viola" | "Cello" | "DoubleBass" => &[
            "bow_force",
            "bow_position",
            "vibrato_depth",
            "string_damping",
            "body_mix",
            "sympathetic_mix",
            "articulation",
            "legato_ms",
        ],
        "AcousticGuitar" | "ClassicalGuitar" | "Banjo" | "CommutedPluckedString" => &[
            "pluck_position",
            "palm_mute",
            "string_stiffness",
            "fret_buzz",
            "sympathetic_mix",
            "soundboard_mix",
        ],
        "WaveguideBrass" | "Trumpet" | "FrenchHorn" | "Trombone" | "Tuba" => &[
            "blowing_pressure",
            "lip_tension",
            "slide",
            "brassiness",
            "mute",
            "vibrato_depth",
            "gesture",
            "bell_angle",
        ],
        "ReedWoodwindNode" | "Clarinet" | "Saxophone" | "Oboe" | "Bassoon" => &[
            "pressure",
            "reed_stiffness",
            "breath_noise",
            "vibrato_depth",
            "key_click",
            "register_vent",
            "subtone",
        ],
        "Shakuhachi" => &[
            "blowing_pressure",
            "meri_kari",
            "embouchure_angle",
            "murai_iki",
            "jet_distance_mm",
            "profile",
            "gain",
        ],
        "WoodwindJet" | "Flute" | "Recorder" => &[
            "blowing_pressure",
            "breath_noise",
            "vibrato_depth",
            "flutter_rate_hz",
            "overblow",
            "breath_tilt",
        ],
        "Koto" => &["oshi_ite", "hiki_iro", "bridge_offset"],
        "GranularSynthNode" => &["grain_size_ms", "density", "spray"],
        "MultiSamplerNode" | "Sf2SoundFont" | "SamplerNode" => &["gain", "playback_rate"],
        "SamplerDevice" => &["filter_cutoff", "filter_res", "attack", "release", "gain"],
        "DailySampler" => &[
            "filter_cutoff",
            "filter_res",
            "tune",
            "drive_norm",
            "attack_norm",
            "decay_norm",
            "release_norm",
            "volume",
        ],
        "DailySubtractiveSynth" => &[
            "filter_norm",
            "res_norm",
            "drive_norm",
            "sub_level",
            "filter_env",
            "lfo_wobble",
            "attack_norm",
            "release_norm",
        ],
        "DailyWavetableSynth" => &[
            "table_pos",
            "morph",
            "filter_norm",
            "res_norm",
            "detune_spread",
            "drive_norm",
            "attack_norm",
            "release_norm",
        ],
        "DailyFmSynth" => &[
            "fm_depth",
            "harmonic_ratio",
            "op2_level",
            "op3_level",
            "feedback",
            "brightness",
            "decay_norm",
            "release_norm",
        ],
        "ChiptuneSynth" => &["waveform", "arp_1", "arp_2", "portamento", "vibrato_depth"],
        "GlitchAetherMachine" => &["cutoff", "resonance", "chopper_rate"],
        "SimdPolyWavetableOscillator" => &["morph"],
        "StreamingSamplerNode" => &["gain", "release"],
        "SliceSampler" => &["slice_mode", "pitch_semitones", "one_shot"],
        "Acid303Synth" => &[
            "cutoff",
            "resonance",
            "env_mod",
            "decay",
            "accent",
            "waveform",
        ],
        "AetherSynth" | "PluckSynth" | "AtmosphericPadSynth" | "CyberpunkSubSynth" => {
            &["freq", "cutoff", "resonance"]
        }
        "PluginNode" | "VstPluginNode" | "ClapPluginNode" => &["gain", "cutoff", "mix", "bypass"],
        _ => &["freq", "cutoff", "resonance", "drive", "mix", "gain"],
    }
}
