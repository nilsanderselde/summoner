// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Curated device catalog, parameter ranges, and harmony/tuning helpers.

use std::collections::HashMap;

/// Category for quick-add device chips in the Devices view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceCategory {
    Instrument,
    Effect,
}

/// Curated device preset entry shown in the Devices quick-picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DevicePreset {
    pub kind: &'static str,
    pub label: &'static str,
    pub category: DeviceCategory,
}

/// Curated playable synthesizers and instruments backed by `NodeFactory`.
pub const QUICK_INSTRUMENTS: &[DevicePreset] = &[
    DevicePreset {
        kind: "AetherSynth",
        label: "Aether Synth",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "PluckSynth",
        label: "Pluck Synth",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "FmOperatorPair",
        label: "FM Pair",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "AtmosphericPadSynth",
        label: "Atmospheric Pad",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "CyberpunkSubSynth",
        label: "Sub Bass",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "GlitchPercussionSynth",
        label: "Glitch Perc",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "DrumMachineDevice",
        label: "Drum Machine",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "ElectricPianoNode",
        label: "Electric Piano",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "ConcertGrandPiano",
        label: "Grand Piano",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "TonewheelOrganNode",
        label: "Tonewheel Organ",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "BowedString",
        label: "Bowed String",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "Koto",
        label: "Koto",
        category: DeviceCategory::Instrument,
    },
    DevicePreset {
        kind: "GranularSynthNode",
        label: "Granular Synth",
        category: DeviceCategory::Instrument,
    },
];

/// Curated audio effects backed by `NodeFactory`.
pub const QUICK_EFFECTS: &[DevicePreset] = &[
    DevicePreset {
        kind: "FilterSVF",
        label: "SVF Filter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "FilterLadder",
        label: "Ladder Filter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "ParametricEqNode",
        label: "Parametric EQ",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "EffectDelay",
        label: "Delay",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "EffectReverb",
        label: "Reverb",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "EffectChorus",
        label: "Chorus",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "EffectPhaser",
        label: "Phaser",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "CompressorNode",
        label: "Compressor",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "LimiterNode",
        label: "Limiter",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "TapeSaturationNode",
        label: "Tape Sat",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "TubeSaturationNode",
        label: "Tube Sat",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "DistortionNode",
        label: "Distortion",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "BitcrusherNode",
        label: "Bitcrusher",
        category: DeviceCategory::Effect,
    },
    DevicePreset {
        kind: "WavefolderNode",
        label: "Wavefolder",
        category: DeviceCategory::Effect,
    },
];

/// Category tabs for browsing all registered `NodeFactory` devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceBrowserFilter {
    All,
    Synths,
    Filters,
    Dynamics,
    Space,
    Drive,
}

impl DeviceBrowserFilter {
    pub const ALL: &'static [DeviceBrowserFilter] = &[
        DeviceBrowserFilter::All,
        DeviceBrowserFilter::Synths,
        DeviceBrowserFilter::Filters,
        DeviceBrowserFilter::Dynamics,
        DeviceBrowserFilter::Space,
        DeviceBrowserFilter::Drive,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DeviceBrowserFilter::All => "All",
            DeviceBrowserFilter::Synths => "Synths",
            DeviceBrowserFilter::Filters => "Filters",
            DeviceBrowserFilter::Dynamics => "Dynamics",
            DeviceBrowserFilter::Space => "Space/Mod",
            DeviceBrowserFilter::Drive => "Drive",
        }
    }

    pub fn matches(self, kind: &str) -> bool {
        if self == DeviceBrowserFilter::All {
            return true;
        }
        let low = kind.to_ascii_lowercase();
        match self {
            DeviceBrowserFilter::All => true,
            DeviceBrowserFilter::Synths => {
                low.contains("synth")
                    || low.contains("osc")
                    || low.contains("piano")
                    || low.contains("organ")
                    || low.contains("string")
                    || low.contains("drum")
                    || low.contains("koto")
                    || low.contains("sampler")
                    || low.contains("sitar")
                    || low.contains("clav")
                    || low.contains("flute")
                    || low.contains("brass")
                    || low.contains("vocal")
                    || low.contains("bell")
            }
            DeviceBrowserFilter::Filters => {
                low.contains("filter") || low.contains("eq") || low.contains("formant")
            }
            DeviceBrowserFilter::Dynamics => {
                low.contains("comp")
                    || low.contains("limit")
                    || low.contains("gate")
                    || low.contains("deess")
                    || low.contains("transient")
                    || low.contains("autogain")
            }
            DeviceBrowserFilter::Space => {
                low.contains("reverb")
                    || low.contains("delay")
                    || low.contains("chorus")
                    || low.contains("flanger")
                    || low.contains("phaser")
                    || low.contains("rotary")
                    || low.contains("pitchshift")
            }
            DeviceBrowserFilter::Drive => {
                low.contains("dist")
                    || low.contains("sat")
                    || low.contains("tape")
                    || low.contains("tube")
                    || low.contains("fold")
                    || low.contains("crush")
                    || low.contains("amp")
                    || low.contains("exciter")
            }
        }
    }
}

/// Return all registered canonical device kinds (excluding `PassthroughNode`), sorted alphabetically.
pub fn all_device_kinds() -> Vec<&'static str> {
    let mut kinds: Vec<&'static str> = summoner_engine::NodeFactory::registered_kinds()
        .into_iter()
        .filter(|&k| k != "PassthroughNode")
        .collect();
    kinds.sort_unstable();
    kinds
}

/// Sensible, audible default parameters for a newly added device.
pub fn default_params_for_kind(kind: &str) -> HashMap<String, f32> {
    let mut m = HashMap::new();
    match kind {
        "AetherSynth" | "AtmosphericPadSynth" | "CyberpunkSubSynth" => {
            m.insert("freq".to_string(), 220.0);
            m.insert("cutoff".to_string(), 2400.0);
            m.insert("resonance".to_string(), 0.25);
        }
        "PluckSynth" | "FmOperatorPair" | "OscSaw" | "OscSine" | "OscTriangle" => {
            m.insert("freq".to_string(), 220.0);
        }
        "OscPulse" => {
            m.insert("freq".to_string(), 220.0);
            m.insert("pw".to_string(), 0.5);
        }
        "OscWavetable" => {
            m.insert("freq".to_string(), 220.0);
            m.insert("morph".to_string(), 0.35);
        }
        "FilterSVF" | "FilterLadder" | "FilterComb" | "BiquadFilter" => {
            m.insert("cutoff".to_string(), 1800.0);
            m.insert("resonance".to_string(), 0.35);
        }
        "EffectReverb" => {
            m.insert("room_size".to_string(), 0.7);
            m.insert("damp".to_string(), 0.4);
            m.insert("mix".to_string(), 0.3);
        }
        "EffectDelay" => {
            m.insert("delay_time".to_string(), 0.25);
            m.insert("feedback".to_string(), 0.4);
            m.insert("mix".to_string(), 0.3);
        }
        "EffectChorus" => {
            m.insert("rate".to_string(), 0.8);
            m.insert("depth".to_string(), 0.4);
            m.insert("mix".to_string(), 0.35);
        }
        "EffectFlanger" => {
            m.insert("rate".to_string(), 0.4);
            m.insert("depth".to_string(), 0.5);
            m.insert("feedback".to_string(), 0.35);
            m.insert("mix".to_string(), 0.4);
        }
        "EffectPhaser" => {
            m.insert("rate".to_string(), 0.5);
            m.insert("depth".to_string(), 0.6);
            m.insert("mix".to_string(), 0.4);
        }
        "CompressorNode" => {
            m.insert("threshold".to_string(), -14.0);
            m.insert("ratio".to_string(), 4.0);
            m.insert("attack".to_string(), 10.0);
            m.insert("release".to_string(), 100.0);
        }
        "LimiterNode" => {
            m.insert("threshold".to_string(), -1.0);
            m.insert("release".to_string(), 50.0);
        }
        "NoiseGateNode" => {
            m.insert("threshold".to_string(), -40.0);
            m.insert("ratio".to_string(), 8.0);
            m.insert("attack".to_string(), 5.0);
            m.insert("release".to_string(), 80.0);
        }
        "DeesserNode" => {
            m.insert("freq".to_string(), 6500.0);
            m.insert("threshold".to_string(), -18.0);
            m.insert("ratio".to_string(), 4.0);
        }
        "TapeSaturationNode" | "TubeSaturationNode" => {
            m.insert("drive".to_string(), 1.5);
            m.insert("warmth".to_string(), 0.5);
        }
        "HarmonicExciterNode" => {
            m.insert("freq".to_string(), 3200.0);
            m.insert("drive".to_string(), 1.5);
            m.insert("mix".to_string(), 0.35);
        }
        "DistortionNode" => {
            m.insert("drive".to_string(), 2.0);
            m.insert("mix".to_string(), 0.5);
        }
        "BitcrusherNode" => {
            m.insert("bits".to_string(), 8.0);
            m.insert("downsample".to_string(), 4.0);
            m.insert("mix".to_string(), 0.5);
        }
        "WavefolderNode" => {
            m.insert("drive".to_string(), 2.0);
            m.insert("mix".to_string(), 0.5);
        }
        "GainNode" => {
            m.insert("gain".to_string(), 1.0);
        }
        _ => {}
    }
    m
}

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
    if lower == "freq" || lower == "frequency" || lower == "cutoff" || lower.ends_with("_hz") {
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
            | "room_size"
            | "damp"
            | "damping"
            | "feedback"
            | "resonance"
            | "depth"
            | "pw"
            | "morph"
            | "warmth"
            | "blend"
    ) {
        ParamSpec {
            min: 0.0,
            max: 1.0,
            logarithmic: false,
            unit: "",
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
    } else if lower == "rate" {
        ParamSpec {
            min: 0.05,
            max: 20.0,
            logarithmic: true,
            unit: "Hz",
        }
    } else if lower.contains("db") || lower.starts_with("threshold") {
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
    } else if lower == "attack" || lower == "release" {
        ParamSpec {
            min: 0.5,
            max: 1000.0,
            logarithmic: true,
            unit: "ms",
        }
    } else if lower == "bits" {
        ParamSpec {
            min: 1.0,
            max: 16.0,
            logarithmic: false,
            unit: "bit",
        }
    } else if lower == "downsample" {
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

/// Suggested parameter names for a device kind shown in the Devices `+ Param ▾` menu.
pub fn known_params_for_kind(kind: &str) -> &'static [&'static str] {
    match kind {
        "EffectDelay" => &["delay_time", "feedback", "damp", "mix"],
        "EffectReverb" => &["room_size", "damp", "mix"],
        "EffectChorus" => &["rate", "depth", "mix"],
        "EffectFlanger" => &["rate", "depth", "feedback", "mix"],
        "EffectPhaser" => &["rate", "depth", "feedback", "stages", "mix"],
        "FilterSVF" | "FilterLadder" | "FilterComb" | "BiquadFilter" => &["cutoff", "resonance"],
        "CompressorNode" => &["threshold", "ratio", "attack", "release"],
        "LimiterNode" => &["threshold", "release"],
        "NoiseGateNode" => &["threshold", "ratio", "attack", "release"],
        "DeesserNode" => &["freq", "threshold", "ratio"],
        "TapeSaturationNode" | "TubeSaturationNode" => &["drive", "warmth", "mix"],
        "DistortionNode" | "WavefolderNode" => &["drive", "mix"],
        "BitcrusherNode" => &["bits", "downsample", "mix"],
        "HarmonicExciterNode" => &["freq", "drive", "mix"],
        "NamAmpNode" => &["drive", "output_gain", "gate_threshold"],
        "GainNode" => &["gain"],
        "OscSaw" | "OscSine" | "OscTriangle" | "OscLFO" => &["freq"],
        "OscPulse" => &["freq", "pw"],
        "OscWavetable" => &["freq", "morph"],
        "AetherSynth"
        | "PluckSynth"
        | "FmOperatorPair"
        | "AtmosphericPadSynth"
        | "CyberpunkSubSynth" => &["freq", "cutoff", "resonance"],
        _ => &["freq", "cutoff", "resonance", "drive", "mix", "gain"],
    }
}

/// Chromatic pitch-class names.
pub const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// Scale choices shown in the Sequencer and Devices harmony controls.
pub const SCALE_TYPES: &[&str] = &[
    "Major",
    "Minor",
    "Dorian",
    "Phrygian",
    "Lydian",
    "Mixolydian",
    "Pentatonic",
    "WholeTone",
    "Chromatic",
];

/// Format a MIDI note number (e.g. `60.0` -> `"C4"`, `60.5` -> `"C4+50c"`).
pub fn midi_note_name(note: f64) -> String {
    let nearest = note.round() as i32;
    let cents = ((note - nearest as f64) * 100.0).round() as i32;
    let pitch_class = nearest.rem_euclid(12) as usize;
    let octave = nearest.div_euclid(12) - 1;
    if cents == 0 {
        format!("{}{}", NOTE_NAMES[pitch_class], octave)
    } else {
        format!("{}{}{:+}c", NOTE_NAMES[pitch_class], octave, cents)
    }
}

fn scale_intervals(scale_type: &str) -> Option<&'static [i32]> {
    match scale_type {
        "Major" => Some(&[0, 2, 4, 5, 7, 9, 11]),
        "Minor" => Some(&[0, 2, 3, 5, 7, 8, 10]),
        "Dorian" => Some(&[0, 2, 3, 5, 7, 9, 10]),
        "Phrygian" => Some(&[0, 1, 3, 5, 7, 8, 10]),
        "Lydian" => Some(&[0, 2, 4, 6, 7, 9, 11]),
        "Mixolydian" => Some(&[0, 2, 4, 5, 7, 9, 10]),
        "Pentatonic" => Some(&[0, 2, 4, 7, 9]),
        "WholeTone" => Some(&[0, 2, 4, 6, 8, 10]),
        "Chromatic" => None,
        _ => Some(&[0, 2, 4, 5, 7, 9, 11]),
    }
}

/// One-click track template entry for `+ Track ▾` menus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackTemplate {
    pub label: &'static str,
    pub default_name: &'static str,
    pub instrument: &'static str,
}

/// Starter track templates shown in Mixer and Track sidebar menus.
pub const QUICK_TRACK_TEMPLATES: &[TrackTemplate] = &[
    TrackTemplate {
        label: "Synth Lead",
        default_name: "Lead",
        instrument: "AetherSynth",
    },
    TrackTemplate {
        label: "Sub Bass",
        default_name: "Bass",
        instrument: "CyberpunkSubSynth",
    },
    TrackTemplate {
        label: "Warm Pad",
        default_name: "Pad",
        instrument: "AtmosphericPadSynth",
    },
    TrackTemplate {
        label: "Drums",
        default_name: "Drums",
        instrument: "DrumMachineDevice",
    },
    TrackTemplate {
        label: "Electric Piano",
        default_name: "Keys",
        instrument: "ElectricPianoNode",
    },
    TrackTemplate {
        label: "Pluck",
        default_name: "Pluck",
        instrument: "PluckSynth",
    },
    TrackTemplate {
        label: "Empty Track",
        default_name: "Track",
        instrument: "",
    },
];

/// One-click device signal chain preset for the Devices picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceChainPreset {
    pub label: &'static str,
    pub kinds: &'static [&'static str],
}

/// Starter instrument+FX chains for tracks.
pub const QUICK_TRACK_CHAINS: &[DeviceChainPreset] = &[
    DeviceChainPreset {
        label: "Acid Lead",
        kinds: &[
            "AetherSynth",
            "FilterLadder",
            "DistortionNode",
            "EffectDelay",
        ],
    },
    DeviceChainPreset {
        label: "Warm Pad",
        kinds: &[
            "AtmosphericPadSynth",
            "FilterSVF",
            "EffectChorus",
            "EffectReverb",
        ],
    },
    DeviceChainPreset {
        label: "Sub Bass",
        kinds: &["CyberpunkSubSynth", "TubeSaturationNode", "CompressorNode"],
    },
    DeviceChainPreset {
        label: "Lo-Fi Keys",
        kinds: &[
            "ElectricPianoNode",
            "BitcrusherNode",
            "TapeSaturationNode",
            "EffectReverb",
        ],
    },
    DeviceChainPreset {
        label: "Punchy Drums",
        kinds: &["DrumMachineDevice", "CompressorNode", "TapeSaturationNode"],
    },
];

/// Starter insert chains for the Master bus.
pub const QUICK_MASTER_CHAINS: &[DeviceChainPreset] = &[
    DeviceChainPreset {
        label: "Master Glue",
        kinds: &["ParametricEqNode", "CompressorNode", "LimiterNode"],
    },
    DeviceChainPreset {
        label: "Tape Warmth",
        kinds: &["TapeSaturationNode", "LimiterNode"],
    },
];

/// Starter FX return track templates shown in Mixer and Track sidebar menus.
pub const QUICK_RETURN_TEMPLATES: &[TrackTemplate] = &[
    TrackTemplate {
        label: "Reverb Return",
        default_name: "Reverb Ret",
        instrument: "EffectReverb",
    },
    TrackTemplate {
        label: "Delay Return",
        default_name: "Delay Ret",
        instrument: "EffectDelay",
    },
    TrackTemplate {
        label: "Chorus Return",
        default_name: "Chorus Ret",
        instrument: "EffectChorus",
    },
];

/// First-class tuning choices combining N-EDO and Scala preset scales.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TuningChoice {
    pub label: &'static str,
    pub edo: Option<u32>,
    pub scl_preset: Option<&'static str>,
}

/// Curated tuning systems exposed in Sequencer and Devices.
pub const TUNING_CHOICES: &[TuningChoice] = &[
    TuningChoice {
        label: "12-TET",
        edo: None,
        scl_preset: None,
    },
    TuningChoice {
        label: "19-EDO",
        edo: Some(19),
        scl_preset: None,
    },
    TuningChoice {
        label: "24-EDO",
        edo: Some(24),
        scl_preset: None,
    },
    TuningChoice {
        label: "31-EDO",
        edo: Some(31),
        scl_preset: None,
    },
    TuningChoice {
        label: "Bohlen-Pierce",
        edo: Some(13),
        scl_preset: Some("preset:bohlen-pierce"),
    },
    TuningChoice {
        label: "5-Limit JI",
        edo: None,
        scl_preset: Some("preset:ji-5limit"),
    },
    TuningChoice {
        label: "Carlos Alpha",
        edo: None,
        scl_preset: Some("preset:carlos-alpha"),
    },
];

/// Return a compact display label for a track's active tuning configuration.
pub fn active_tuning_label(edo: Option<u32>, scl_path: Option<&str>) -> String {
    if let Some(choice) = TUNING_CHOICES
        .iter()
        .find(|c| c.edo == edo && c.scl_preset == scl_path)
    {
        return choice.label.to_string();
    }
    if let Some(p) = scl_path {
        return p.strip_prefix("preset:").unwrap_or(p).to_string();
    }
    if let Some(e) = edo {
        return format!("{e}-EDO");
    }
    "12-TET".to_string()
}

/// Supported time signatures shown in the top transport bar.
pub const TIME_SIGNATURES: &[&str] = &["4/4", "3/4", "5/4", "6/8", "7/8"];

/// Convert a `"N/D"` time signature into quarter-note beats per bar (defaults to `4.0`).
pub fn beats_per_bar(time_sig: &str) -> f64 {
    if let Some((num_s, den_s)) = time_sig.split_once('/') {
        if let (Ok(num), Ok(den)) = (num_s.trim().parse::<u32>(), den_s.trim().parse::<u32>()) {
            if num > 0 && den > 0 {
                return num as f64 * (4.0 / den as f64);
            }
        }
    }
    4.0
}

/// Pitch classes (`0..12`) belonging to `scale_type` rooted at `root_note`.
pub fn scale_pitch_classes(root_note: u8, scale_type: &str) -> Vec<u8> {
    let root = root_note % 12;
    let Some(intervals) = scale_intervals(scale_type) else {
        return (0..12).collect();
    };
    intervals
        .iter()
        .map(|&iv| ((root as i32 + iv).rem_euclid(12)) as u8)
        .collect()
}

/// Returns `true` when `midi_note` belongs to the given scale and root.
pub fn is_note_in_scale(midi_note: i32, root_note: u8, scale_type: &str) -> bool {
    let Some(intervals) = scale_intervals(scale_type) else {
        return true;
    };
    let rel = (midi_note - (root_note % 12) as i32).rem_euclid(12);
    intervals.contains(&rel)
}

/// Snap a MIDI note number to the nearest pitch class in the given scale and root.
pub fn snap_note_to_scale(note: f64, root_note: u8, scale_type: &str) -> f64 {
    let Some(intervals) = scale_intervals(scale_type) else {
        return note;
    };
    let rounded = note.round() as i32;
    let root = (root_note % 12) as i32;
    let rel = (rounded - root).rem_euclid(12);
    let mut best_interval = intervals[0];
    let mut best_dist = 12;
    for &iv in intervals {
        let diff = (rel - iv).abs();
        let dist = diff.min(12 - diff);
        if dist < best_dist {
            best_dist = dist;
            best_interval = iv;
        }
    }
    let mut delta = best_interval - rel;
    if delta > 6 {
        delta -= 12;
    } else if delta < -6 {
        delta += 12;
    }
    (rounded + delta).clamp(0, 127) as f64
}

/// Curated 4-chord progression preset relative to the active key root.
pub struct ChordProgressionPreset {
    pub label: &'static str,
    pub chords: &'static [(u8, &'static str)],
}

/// One-click chord progressions for the timeline Chord Track.
pub const QUICK_CHORD_PROGRESSIONS: &[ChordProgressionPreset] = &[
    ChordProgressionPreset {
        label: "i – VI – III – VII (EDM)",
        chords: &[(0, "min"), (8, "maj"), (3, "maj"), (10, "maj")],
    },
    ChordProgressionPreset {
        label: "i – iv – v – i (Dark Minor)",
        chords: &[(0, "min"), (5, "min"), (7, "min"), (0, "min")],
    },
    ChordProgressionPreset {
        label: "i – VII – VI – V (Andalusian)",
        chords: &[(0, "min"), (10, "maj"), (8, "maj"), (7, "maj")],
    },
    ChordProgressionPreset {
        label: "I – V – vi – IV (Pop)",
        chords: &[(0, "maj"), (7, "maj"), (9, "min"), (5, "maj")],
    },
    ChordProgressionPreset {
        label: "ii – V – I – vi (Jazz)",
        chords: &[(2, "min7"), (7, "dom7"), (0, "maj7"), (9, "min7")],
    },
    ChordProgressionPreset {
        label: "i – III – VII – IV (Ambient)",
        chords: &[(0, "min"), (3, "maj"), (10, "maj"), (5, "maj")],
    },
];
