use eframe::egui;
use std::collections::HashSet;
use summoner_harmony::bus::HarmonicContext;
use summoner_harmony::edo::EdoTuning;
use summoner_project::schema::{SequenceConfig, TrackerStepConfig};

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PianoRollMode {
    StepGrid,
    PianoRoll,
    DrumGrid,
}

/// Bottom lane view mode beneath piano roll (Task D2).
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum BottomLaneMode {
    Velocity,
    ModWheel,
    Volume,
    Pan,
    Expression,
    Sustain,
    Timbre,
    MpePitch,
}

/// Musical scale types for background grid highlighting (Task D2).
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum MusicalScaleType {
    Major,
    NaturalMinor,
    HarmonicMinor,
    MelodicMinor,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    PentatonicMajor,
    PentatonicMinor,
    WholeTone,
    Blues,
    Chromatic,
}

impl MusicalScaleType {
    pub fn intervals(&self) -> &'static [u8] {
        match self {
            MusicalScaleType::Major => &[0, 2, 4, 5, 7, 9, 11],
            MusicalScaleType::NaturalMinor => &[0, 2, 3, 5, 7, 8, 10],
            MusicalScaleType::HarmonicMinor => &[0, 2, 3, 5, 7, 8, 11],
            MusicalScaleType::MelodicMinor => &[0, 2, 3, 5, 7, 9, 11],
            MusicalScaleType::Dorian => &[0, 2, 3, 5, 7, 9, 10],
            MusicalScaleType::Phrygian => &[0, 1, 3, 5, 7, 8, 10],
            MusicalScaleType::Lydian => &[0, 2, 4, 6, 7, 9, 11],
            MusicalScaleType::Mixolydian => &[0, 2, 4, 5, 7, 9, 10],
            MusicalScaleType::PentatonicMajor => &[0, 2, 4, 7, 9],
            MusicalScaleType::PentatonicMinor => &[0, 3, 5, 7, 10],
            MusicalScaleType::WholeTone => &[0, 2, 4, 6, 8, 10],
            MusicalScaleType::Blues => &[0, 3, 5, 6, 7, 10],
            MusicalScaleType::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        }
    }

    pub fn contains_pitch(&self, root_note: u8, pitch: usize) -> bool {
        let pc = (pitch as isize - root_note as isize).rem_euclid(12) as u8;
        self.intervals().contains(&pc)
    }

    /// Resolve a `MusicalScaleType` from a scale name stored on `TransportConfig` / `TrackConfig`.
    pub fn from_scale_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "minor" | "naturalminor" | "natural minor" | "aeolian" => Self::NaturalMinor,
            "harmonicminor" | "harmonic minor" => Self::HarmonicMinor,
            "melodicminor" | "melodic minor" => Self::MelodicMinor,
            "dorian" => Self::Dorian,
            "phrygian" => Self::Phrygian,
            "lydian" => Self::Lydian,
            "mixolydian" => Self::Mixolydian,
            "pentatonic" | "pentatonicmajor" | "pentatonic major" => Self::PentatonicMajor,
            "pentatonicminor" | "pentatonic minor" => Self::PentatonicMinor,
            "wholetone" | "whole tone" => Self::WholeTone,
            "blues" => Self::Blues,
            "chromatic" => Self::Chromatic,
            _ => Self::Major,
        }
    }
}

/// Per-beat scale & root guide resolved from `"track.scale"` / `"track.root_note"` automation (`U3.2`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeatScaleGuide {
    pub beat: usize,
    pub root_note: u8,
    pub scale: MusicalScaleType,
    pub scale_name: String,
}

/// One-click chord stamp presets (Task D2).
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ChordStamp {
    MajorTriad,
    MinorTriad,
    Diminished,
    Augmented,
    Maj7,
    Min7,
    Dom7,
    Sus4,
    Add9,
    Min9,
}

impl ChordStamp {
    pub fn intervals(&self) -> &'static [i32] {
        match self {
            ChordStamp::MajorTriad => &[0, 4, 7],
            ChordStamp::MinorTriad => &[0, 3, 7],
            ChordStamp::Diminished => &[0, 3, 6],
            ChordStamp::Augmented => &[0, 4, 8],
            ChordStamp::Maj7 => &[0, 4, 7, 11],
            ChordStamp::Min7 => &[0, 3, 7, 10],
            ChordStamp::Dom7 => &[0, 4, 7, 10],
            ChordStamp::Sus4 => &[0, 5, 7],
            ChordStamp::Add9 => &[0, 4, 7, 14],
            ChordStamp::Min9 => &[0, 3, 7, 10, 14],
        }
    }
}

/// Ghost note from external track for harmonic reference (Task D2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GhostNote {
    pub beat: f64,
    pub duration_beats: f64,
    pub pitch: f64,
}

pub struct PianoRollState {
    pub mode: PianoRollMode,
    pub scroll_offset: egui::Vec2,
    pub snap_division: f64,
    pub selected_notes: HashSet<usize>,
    pub clipboard: Vec<(usize, TrackerStepConfig)>,
    pub pattern_clipboard: Option<Vec<TrackerStepConfig>>,
    pub loop_start: f64,
    pub loop_end: f64,
    pub euclidean_pulses: u32,
    pub euclidean_steps: u32,
    pub show_euclidean_popup: bool,

    // Tier 22 Advanced Features
    pub lock_scale: bool,
    pub step_record: bool,
    pub step_record_head: usize,
    pub mutate_amount: f32,
    pub history: Vec<Vec<TrackerStepConfig>>,
    pub history_idx: usize,
    pub chord_input: String,
    pub auto_color_notes: bool,
    pub midi_chord_detect: bool,
    pub show_hertz: bool,
    pub drag_ramp_start: Option<(usize, f32, f32)>, // (start_step_idx, initial_velocity, initial_probability)
    pub selected_groove_idx: usize,
    pub groove_amount: f32,

    // Steps 616-625 Pattern Controls
    pub random_seed: u64,
    pub random_density: f32,
    pub triplet_steps: bool,
    pub pattern_density: f32,
    pub copied_step: Option<TrackerStepConfig>,

    // Steps 626-630 Scale/Chord Controls
    pub root_note: u8,
    pub scale_type: String,

    // Task D2 Parity Features
    pub bottom_lane_mode: BottomLaneMode,
    pub musical_scale: MusicalScaleType,
    pub highlight_scale: bool,
    pub ghost_notes: Vec<GhostNote>,
    pub show_ghost_notes: bool,
    pub selected_chord_stamp: ChordStamp,
    pub quantize_strength: f32,
    pub humanize_gate_jitter: f32,
    pub humanize_velocity_jitter: f32,
    pub per_beat_scale_guides: Vec<BeatScaleGuide>,
    pub show_out_of_scale_shading: bool,
}

impl Default for PianoRollState {
    fn default() -> Self {
        Self {
            mode: PianoRollMode::PianoRoll,
            scroll_offset: egui::Vec2::ZERO,
            snap_division: 0.25,
            selected_notes: HashSet::new(),
            clipboard: Vec::new(),
            pattern_clipboard: None,
            loop_start: 0.0,
            loop_end: 16.0,
            euclidean_pulses: 4,
            euclidean_steps: 16,
            show_euclidean_popup: false,

            lock_scale: false,
            step_record: false,
            step_record_head: 0,
            mutate_amount: 0.25,
            history: Vec::new(),
            history_idx: 0,
            chord_input: "Cmaj7".to_string(),
            auto_color_notes: false,
            midi_chord_detect: false,
            show_hertz: false,
            drag_ramp_start: None,
            selected_groove_idx: 0,
            groove_amount: 0.5,

            random_seed: 42,
            random_density: 0.5,
            triplet_steps: false,
            pattern_density: 0.75,
            copied_step: None,

            root_note: 0,
            scale_type: "Major".to_string(),

            bottom_lane_mode: BottomLaneMode::Velocity,
            musical_scale: MusicalScaleType::Major,
            highlight_scale: true,
            ghost_notes: Vec::new(),
            show_ghost_notes: true,
            selected_chord_stamp: ChordStamp::MajorTriad,
            quantize_strength: 1.0,
            humanize_gate_jitter: 0.05,
            humanize_velocity_jitter: 0.1,
            per_beat_scale_guides: Vec::new(),
            show_out_of_scale_shading: true,
        }
    }
}

impl PianoRollState {
    /// Synchronize active scale highlight from project transport key points at `beat` (`MID-3`).
    pub fn sync_scale_from_transport(
        &mut self,
        transport: &summoner_project::schema::TransportConfig,
        beat: f64,
    ) {
        let (root, scale_name) = transport.active_key_at_beat(beat);
        self.root_note = root;
        self.scale_type = scale_name.to_string();
        self.musical_scale = MusicalScaleType::from_scale_name(scale_name);
    }

    /// Synchronize per-beat scale/root guides from `"track.scale"` / `"track.root_note"` lanes (`U3.2`).
    pub fn sync_per_beat_scale_automation(
        &mut self,
        lanes: &[summoner_project::schema::AutomationLaneConfig],
        track: &summoner_project::schema::TrackConfig,
        transport: &summoner_project::schema::TransportConfig,
        total_beats: usize,
    ) {
        self.per_beat_scale_guides.clear();
        let beats = total_beats.max(1);
        let mut any_active = false;
        let mut guides = Vec::with_capacity(beats);
        for b in 0..beats {
            let (root, scale_name, active) =
                crate::views::automation_lanes::evaluate_track_scale_at_beat(
                    lanes, track, transport, b as f64,
                );
            any_active |= active;
            guides.push(BeatScaleGuide {
                beat: b,
                root_note: root,
                scale: MusicalScaleType::from_scale_name(&scale_name),
                scale_name,
            });
        }
        if any_active {
            if let Some(first) = guides.first() {
                self.root_note = first.root_note;
                self.scale_type = first.scale_name.clone();
                self.musical_scale = first.scale;
            }
            self.per_beat_scale_guides = guides;
        }
    }

    /// Snap `pitch` to the nearest in-scale MIDI note at `beat` (using automated guides if active).
    pub fn snap_pitch_at_beat(&self, beat: usize, pitch: u8) -> u8 {
        let (root, scale) = self
            .per_beat_scale_guides
            .get(beat)
            .or_else(|| self.per_beat_scale_guides.last())
            .map(|g| (g.root_note, g.scale))
            .unwrap_or((self.root_note, self.musical_scale));

        if scale.contains_pitch(root, pitch as usize) {
            return pitch;
        }
        for delta in 1..=12i16 {
            let down = pitch as i16 - delta;
            if down >= 0 && scale.contains_pitch(root, down as usize) {
                return down as u8;
            }
            let up = pitch as i16 + delta;
            if up <= 127 && scale.contains_pitch(root, up as usize) {
                return up as u8;
            }
        }
        pitch
    }
}

pub struct Viewport {
    pub width: f32,
    pub height: f32,
}

pub fn push_history(state: &mut PianoRollState, steps: &[TrackerStepConfig]) {
    if state.history_idx < state.history.len() {
        state.history.truncate(state.history_idx + 1);
    }
    state.history.push(steps.to_vec());
    if state.history.len() > 10 {
        state.history.remove(0);
    }
    state.history_idx = state.history.len().saturating_sub(1);
}

pub fn undo_pattern(state: &mut PianoRollState, steps: &mut Vec<TrackerStepConfig>) {
    if !state.history.is_empty() && state.history_idx > 0 {
        state.history_idx -= 1;
        *steps = state.history[state.history_idx].clone();
    }
}

pub fn redo_pattern(state: &mut PianoRollState, steps: &mut Vec<TrackerStepConfig>) {
    if state.history_idx + 1 < state.history.len() {
        state.history_idx += 1;
        *steps = state.history[state.history_idx].clone();
    }
}

pub fn snap_pitch_to_scale(
    pitch: f64,
    tuning: &EdoTuning,
    harmonic_ctx: Option<&HarmonicContext>,
) -> f64 {
    if let Some(hc) = harmonic_ctx {
        let keys_per_oct = (tuning.divisions as usize).max(1);
        let pitch_int = pitch.round() as i32;
        let octave = pitch_int.div_euclid(keys_per_oct as i32);
        let pc = pitch_int.rem_euclid(keys_per_oct as i32) as u16;
        let root_pc = (hc.root_note % keys_per_oct as u16) as usize;

        let rel_pc = ((pc as i32 - root_pc as i32).rem_euclid(keys_per_oct as i32)) as u16;
        if hc.scale.degrees.contains(&rel_pc) {
            return pitch;
        }

        let mut min_diff = i32::MAX;
        let mut best_rel = rel_pc;
        for &deg in &hc.scale.degrees {
            let diff = (deg as i32 - rel_pc as i32).abs();
            if diff < min_diff {
                min_diff = diff;
                best_rel = deg;
            }
        }
        let best_pc = (root_pc as i32 + best_rel as i32).rem_euclid(keys_per_oct as i32);
        (octave * keys_per_oct as i32 + best_pc) as f64
    } else {
        pitch
    }
}

pub fn parse_chord_notes(chord_str: &str, base_octave: u8) -> Vec<f64> {
    let chord_str = chord_str.trim();
    if chord_str.is_empty() {
        return vec![];
    }
    let mut chars = chord_str.char_indices();
    let Some((_, first_ch)) = chars.next() else {
        return vec![];
    };
    let split_idx = match chars.next() {
        Some((idx, '#' | 'b')) => idx + 1,
        Some((idx, _)) => idx,
        None => first_ch.len_utf8(),
    };
    let (root_name, suffix) = chord_str.split_at(split_idx);

    let root_pc: i32 = match root_name.to_uppercase().as_str() {
        "C" => 0,
        "C#" | "DB" => 1,
        "D" => 2,
        "D#" | "EB" => 3,
        "E" => 4,
        "F" => 5,
        "F#" | "GB" => 6,
        "G" => 7,
        "G#" | "AB" => 8,
        "A" => 9,
        "A#" | "BB" => 10,
        "B" => 11,
        _ => 0,
    };

    let intervals: &[i32] = match suffix.to_lowercase().as_str() {
        "min" | "m" => &[0, 3, 7],
        "maj" | "m7" | "maj7" if suffix.to_lowercase().starts_with("maj7") => &[0, 4, 7, 11],
        "min7" | "m7" => &[0, 3, 7, 10],
        "7" | "dom7" => &[0, 4, 7, 10],
        "dim" | "dim7" => &[0, 3, 6, 9],
        "aug" => &[0, 4, 8],
        "sus4" => &[0, 5, 7],
        "sus2" => &[0, 2, 7],
        _ => &[0, 4, 7],
    };

    let base_midi = (base_octave as i32 + 1) * 12 + root_pc;
    intervals
        .iter()
        .map(|&semi| (base_midi + semi) as f64)
        .collect()
}

pub fn arpeggiate_selected_notes(
    sequence: &mut SequenceConfig,
    selected: &HashSet<usize>,
    pattern_mode: &str,
) {
    let active_indices: Vec<usize> = if selected.is_empty() {
        (0..sequence.steps.len())
            .filter(|&i| sequence.steps[i].active)
            .collect()
    } else {
        let mut v: Vec<usize> = selected.iter().copied().collect();
        v.sort_unstable();
        v
    };
    if active_indices.is_empty() {
        return;
    }
    let notes: Vec<f64> = active_indices
        .iter()
        .map(|&i| sequence.steps[i].note)
        .collect();
    let mut sorted_notes = notes.clone();
    sorted_notes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    match pattern_mode {
        "Down" => sorted_notes.reverse(),
        "UpDown" => {
            let mut updown = sorted_notes.clone();
            let mut down = sorted_notes.clone();
            down.reverse();
            if down.len() > 2 {
                down.remove(0);
                down.pop();
            }
            updown.extend(down);
            sorted_notes = updown;
        }
        "Random" => {
            let len = sorted_notes.len();
            for i in 0..len {
                let j = (i * 7 + 3) % len;
                sorted_notes.swap(i, j);
            }
        }
        _ => {} // "Up" is default ascending
    }

    for (idx, &step_idx) in active_indices.iter().enumerate() {
        sequence.steps[step_idx].note = sorted_notes[idx % sorted_notes.len()];
    }
}

pub fn pitch_to_color(pitch: f64, keys_per_octave: usize) -> egui::Color32 {
    let pc = (pitch.round() as usize) % keys_per_octave.max(1);
    let hue = pc as f32 / keys_per_octave.max(1) as f32;
    let h = hue * 6.0;
    let c = 0.85;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    egui::Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

pub fn note_name_for_pitch(pitch: f64, keys_per_octave: usize) -> String {
    let p = pitch.round() as usize;
    let oct = p / keys_per_octave.max(1);
    let pc = p % keys_per_octave.max(1);
    if keys_per_octave == 12 {
        let names = [
            "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
        ];
        format!("{}{}", names[pc], oct)
    } else {
        format!("d{}{}", pc, oct)
    }
}

pub fn quantize_notes(sequence: &mut SequenceConfig, snap_div: f64, selected: &HashSet<usize>) {
    let snap = snap_div.max(0.01);
    for (i, step) in sequence.steps.iter_mut().enumerate() {
        if selected.is_empty() || selected.contains(&i) {
            let snapped_gate = ((step.gate as f64 / snap).round() * snap).max(snap);
            step.gate = snapped_gate as f32;
        }
    }
}

/// Quantize note gates and timing with configurable strength blend (0.0 to 1.0) (Task D2).
pub fn quantize_notes_with_strength(
    sequence: &mut SequenceConfig,
    snap_div: f64,
    strength: f32,
    selected: &HashSet<usize>,
) {
    let snap = snap_div.max(0.01);
    let s = strength.clamp(0.0, 1.0);
    for (i, step) in sequence.steps.iter_mut().enumerate() {
        if selected.is_empty() || selected.contains(&i) {
            let target_gate = ((step.gate as f64 / snap).round() * snap).max(snap) as f32;
            step.gate = step.gate * (1.0 - s) + target_gate * s;
        }
    }
}

/// Apply deterministic humanize timing and velocity jitter to notes (Task D2).
pub fn humanize_notes(
    sequence: &mut SequenceConfig,
    gate_jitter: f32,
    velocity_jitter: f32,
    seed: u64,
    selected: &HashSet<usize>,
) {
    let mut rng_state = seed.wrapping_add(1);
    for (i, step) in sequence.steps.iter_mut().enumerate() {
        if selected.is_empty() || selected.contains(&i) {
            rng_state = rng_state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let rand_val = ((rng_state >> 33) as f32 / 2147483648.0) * 2.0 - 1.0;
            rng_state = rng_state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let rand_vel = ((rng_state >> 33) as f32 / 2147483648.0) * 2.0 - 1.0;

            let new_gate = (step.gate + rand_val * gate_jitter).max(0.05);
            step.gate = new_gate;

            let new_vel = (step.velocity + rand_vel * velocity_jitter).clamp(0.05, 1.0);
            step.velocity = new_vel;
        }
    }
}

/// Stamp a chord at the targeted step index (Task D2).
pub fn stamp_chord_notes(
    sequence: &mut SequenceConfig,
    target_step_idx: usize,
    root_pitch: f64,
    stamp: ChordStamp,
) {
    if target_step_idx >= sequence.steps.len() {
        return;
    }
    let intervals = stamp.intervals();
    sequence.steps[target_step_idx].note = root_pitch;
    sequence.steps[target_step_idx].velocity = 0.8;
    sequence.steps[target_step_idx].gate = 1.0;
    sequence.steps[target_step_idx].active = true;

    if !intervals.is_empty() {
        sequence.steps[target_step_idx].note = root_pitch + intervals[0] as f64;
    }
}

/// Standard General MIDI percussion drum pad names (Task D2).
pub fn drum_pad_name(pitch: usize) -> &'static str {
    match pitch {
        35 => "Acoustic Bass Drum",
        36 => "Kick Drum 1",
        37 => "Side Stick",
        38 => "Snare Drum 1",
        39 => "Hand Clap",
        40 => "Snare Drum 2",
        41 => "Low Floor Tom",
        42 => "Closed Hi-Hat",
        43 => "High Floor Tom",
        44 => "Pedal Hi-Hat",
        45 => "Low Tom",
        46 => "Open Hi-Hat",
        47 => "Low-Mid Tom",
        48 => "Hi-Mid Tom",
        49 => "Crash Cymbal 1",
        50 => "High Tom",
        51 => "Ride Cymbal 1",
        52 => "Chinese Cymbal",
        53 => "Ride Bell",
        54 => "Tambourine",
        55 => "Splash Cymbal",
        56 => "Cowbell",
        57 => "Crash Cymbal 2",
        58 => "Vibraslap",
        59 => "Ride Cymbal 2",
        60 => "Hi Bongo",
        61 => "Low Bongo",
        62 => "Mute Hi Conga",
        63 => "Open Hi Conga",
        64 => "Low Conga",
        65 => "High Timbale",
        66 => "Low Timbale",
        67 => "High Agogo",
        68 => "Low Agogo",
        69 => "Cabasa",
        70 => "Maracas",
        71 => "Short Whistle",
        72 => "Long Whistle",
        73 => "Short Guiro",
        74 => "Long Guiro",
        75 => "Claves",
        76 => "Hi Wood Block",
        77 => "Low Wood Block",
        78 => "Mute Cuica",
        79 => "Open Cuica",
        80 => "Mute Triangle",
        81 => "Open Triangle",
        _ => "Percussion",
    }
}

pub mod harmony_mpe;
mod render;
mod toolbar;
pub use render::show_piano_roll;
use toolbar::show_piano_roll_toolbar;

#[cfg(test)]
mod tests;
