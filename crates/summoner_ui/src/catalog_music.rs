// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Music-theory, harmony, tuning, and starter session-template presets.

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
    DeviceChainPreset {
        label: "Broadcast True-Peak",
        kinds: &[
            "ConsoleEmulationNode",
            "MultibandDynamicsProcessor",
            "TruePeakLimiter",
        ],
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

/// Display label for a track's effective tuning, falling back to `project_tuning_file` when set.
pub fn active_track_tuning_label(
    edo: Option<u32>,
    track_scl: Option<&str>,
    project_scl: Option<&str>,
) -> String {
    if edo.is_some() || track_scl.is_some() {
        return active_tuning_label(edo, track_scl);
    }
    if let Some(p) = project_scl.map(str::trim).filter(|s| !s.is_empty()) {
        let base = std::path::Path::new(p)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(p);
        return format!("Proj: {base}");
    }
    "12-TET".to_string()
}

/// Calibrated Bob Katz K-System metering scale (`K-12`, `K-14`, `K-20`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KSystemScale {
    K12,
    K14,
    K20,
}

impl KSystemScale {
    pub fn reference_db(self) -> f32 {
        match self {
            KSystemScale::K12 => -12.0,
            KSystemScale::K14 => -14.0,
            KSystemScale::K20 => -20.0,
        }
    }
}

/// Compute calibrated K-System headroom (`dBr`) relative to `scale`.
pub fn k_system_headroom(lufs_or_rms_db: f32, scale: KSystemScale) -> f32 {
    lufs_or_rms_db - scale.reference_db()
}

/// Parse a project `k_system_scale` string (`"K-12"`, `"K-14"`, `"K-20"`) into `KSystemScale`.
pub fn parse_k_system_scale(opt: Option<&str>) -> Option<KSystemScale> {
    match opt?.trim().to_ascii_uppercase().as_str() {
        "K-12" | "K12" => Some(KSystemScale::K12),
        "K-14" | "K14" => Some(KSystemScale::K14),
        "K-20" | "K20" => Some(KSystemScale::K20),
        _ => None,
    }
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
