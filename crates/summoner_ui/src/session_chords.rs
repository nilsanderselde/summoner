// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Pure polyphonic chord voicing, orchestral voice-leading, and lane curve helpers.

use crate::catalog;
use crate::session::track_clip_mut;
use crate::session_articulation::AcousticFamily;
use summoner_project::schema::{ProjectConfig, TrackerStepConfig};

/// Voicing presets applied to active steps inside the Piano Roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordVoicingPreset {
    Triad,
    Seventh,
    OpenSpread,
    Drop2,
    Sus2,
    Sus4,
    Power5,
    Add9,
    ClearChord,
}

impl ChordVoicingPreset {
    pub const ALL: &'static [Self] = &[
        Self::Triad,
        Self::Seventh,
        Self::OpenSpread,
        Self::Drop2,
        Self::Sus2,
        Self::Sus4,
        Self::Power5,
        Self::Add9,
        Self::ClearChord,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Triad => "Triad (1-3-5)",
            Self::Seventh => "Seventh (1-3-5-7)",
            Self::OpenSpread => "Open Spread (1-5-10)",
            Self::Drop2 => "Drop-2 Voicing",
            Self::Sus2 => "Sus2 (1-2-5)",
            Self::Sus4 => "Sus4 (1-4-5)",
            Self::Power5 => "Power 5th (1-5-8)",
            Self::Add9 => "Add9 (1-3-5-9)",
            Self::ClearChord => "Clear Chord Tones",
        }
    }
}

/// Orchestral voice-leading and inversion operators for polyphonic clips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceLeadingOp {
    InvertUp,
    InvertDown,
    SmoothVoiceLead,
    DoubleOctaveBass,
}

impl VoiceLeadingOp {
    pub const ALL: &'static [Self] = &[
        Self::InvertUp,
        Self::InvertDown,
        Self::SmoothVoiceLead,
        Self::DoubleOctaveBass,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::InvertUp => "Invert Up",
            Self::InvertDown => "Invert Down",
            Self::SmoothVoiceLead => "Smooth Voice Lead",
            Self::DoubleOctaveBass => "Double Octave Bass",
        }
    }
}

/// Curve drawing shapes available across Piano Roll parameter lanes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LaneCurveShape {
    #[default]
    Freehand,
    Line,
    ExpRamp,
    SineArch,
    Triangle,
    AccentBeats,
}

impl LaneCurveShape {
    pub const DRAW_TOOLS: &'static [Self] = &[
        Self::Freehand,
        Self::Line,
        Self::ExpRamp,
        Self::SineArch,
        Self::Triangle,
        Self::AccentBeats,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Freehand => "Draw",
            Self::Line => "Line",
            Self::ExpRamp => "Ramp",
            Self::SineArch => "Swell",
            Self::Triangle => "Tri",
            Self::AccentBeats => "Beats",
        }
    }

    pub fn evaluate(self, t: f32, start_val: f32, end_val: f32, step_idx: usize) -> f32 {
        let t = t.clamp(0.0, 1.0);
        let lo = start_val.min(end_val);
        let hi = start_val.max(end_val).max(lo + 0.15).min(1.0);
        match self {
            Self::Freehand | Self::Line => start_val + (end_val - start_val) * t,
            Self::ExpRamp => start_val + (end_val - start_val) * t.powf(1.8),
            Self::SineArch => lo + (hi - lo) * (std::f32::consts::PI * t).sin(),
            Self::Triangle => {
                let tri = 1.0 - (2.0 * t - 1.0).abs();
                lo + (hi - lo) * tri
            }
            Self::AccentBeats => {
                if step_idx.is_multiple_of(4) {
                    hi
                } else {
                    lo
                }
            }
        }
        .clamp(0.0, 1.0)
    }
}

/// Target lane for curve drawing edits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaneTarget {
    Velocity,
    Gate,
    Probability,
    Expression(String),
}

fn collect_sorted_pitches(step: &TrackerStepConfig) -> Vec<f64> {
    let mut pitches = Vec::with_capacity(1 + step.chord_notes.len());
    pitches.push(step.note.clamp(0.0, 127.0));
    for &cn in &step.chord_notes {
        let clamped = cn.clamp(0.0, 127.0);
        if !pitches.iter().any(|&p| (p - clamped).abs() < 0.1) {
            pitches.push(clamped);
        }
    }
    pitches.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    pitches
}

fn write_sorted_pitches(step: &mut TrackerStepConfig, mut pitches: Vec<f64>) -> bool {
    pitches.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    pitches.dedup_by(|a, b| (*a - *b).abs() < 0.1);
    if pitches.is_empty() {
        let changed = step.active || !step.chord_notes.is_empty();
        step.active = false;
        step.chord_notes.clear();
        return changed;
    }
    let next_note = pitches[0].clamp(0.0, 127.0);
    let next_chords: Vec<f64> = pitches[1..].iter().map(|p| p.clamp(0.0, 127.0)).collect();
    let changed = (step.note - next_note).abs() > 1e-4
        || step.chord_notes.len() != next_chords.len()
        || step
            .chord_notes
            .iter()
            .zip(&next_chords)
            .any(|(a, b)| (a - b).abs() > 1e-4);
    step.note = next_note;
    step.chord_notes = next_chords;
    changed
}

fn scale_degree_notes(root_note: u8, scale_type: &str) -> Vec<i32> {
    (0..=127)
        .filter(|&m| catalog::is_note_in_scale(m, root_note, scale_type))
        .collect()
}

fn diatonic_offset(scale_notes: &[i32], base_note: f64, degree_offset: isize) -> f64 {
    if scale_notes.is_empty() {
        return (base_note + degree_offset as f64 * 2.0).clamp(0.0, 127.0);
    }
    let cur = base_note.round() as i32;
    let (mut best_i, mut best_d) = (0usize, i32::MAX);
    for (i, &m) in scale_notes.iter().enumerate() {
        let d = (m - cur).abs();
        if d < best_d {
            best_d = d;
            best_i = i;
        }
    }
    let idx = (best_i as isize + degree_offset).clamp(0, (scale_notes.len() - 1) as isize) as usize;
    scale_notes[idx] as f64
}

/// Toggle an individual MIDI pitch inside a step's polyphonic chord stack.
pub fn toggle_step_chord_note(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    midi_note: f64,
) -> bool {
    if !midi_note.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let root = track.root_note;
    let scale = track.scale_type.clone();
    let lock = track.scale_lock;
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let Some(step) = clip.steps.get_mut(step_idx) else {
        return false;
    };
    let clamped = midi_note.clamp(0.0, 127.0);
    let snapped = if lock {
        catalog::snap_note_to_scale(clamped, root, &scale)
    } else {
        clamped
    };
    if !step.active {
        step.active = true;
        step.note = snapped;
        step.chord_notes.clear();
        return true;
    }
    let mut pitches = collect_sorted_pitches(step);
    if let Some(pos) = pitches.iter().position(|&p| (p - snapped).abs() < 0.1) {
        pitches.remove(pos);
    } else {
        pitches.push(snapped);
    }
    write_sorted_pitches(step, pitches)
}

/// Apply a chord voicing preset to every active, non-muted step in a clip.
pub fn apply_clip_chord_voicing(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    preset: ChordVoicingPreset,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let scale_notes = scale_degree_notes(track.root_note, &track.scale_type);
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let mut changed = false;
    for step in &mut clip.steps {
        if !step.active || step.muted {
            continue;
        }
        let base = step.note.clamp(0.0, 127.0);
        let pitches = match preset {
            ChordVoicingPreset::ClearChord => {
                if !step.chord_notes.is_empty() {
                    step.chord_notes.clear();
                    changed = true;
                }
                continue;
            }
            ChordVoicingPreset::Triad => vec![
                base,
                diatonic_offset(&scale_notes, base, 2),
                diatonic_offset(&scale_notes, base, 4),
            ],
            ChordVoicingPreset::Seventh => vec![
                base,
                diatonic_offset(&scale_notes, base, 2),
                diatonic_offset(&scale_notes, base, 4),
                diatonic_offset(&scale_notes, base, 6),
            ],
            ChordVoicingPreset::OpenSpread => vec![
                base,
                diatonic_offset(&scale_notes, base, 4),
                diatonic_offset(&scale_notes, base, 9),
            ],
            ChordVoicingPreset::Drop2 => {
                let mut seventh = vec![
                    base,
                    diatonic_offset(&scale_notes, base, 2),
                    diatonic_offset(&scale_notes, base, 4),
                    diatonic_offset(&scale_notes, base, 6),
                ];
                seventh.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                if seventh.len() >= 3 {
                    let drop_idx = seventh.len() - 2;
                    seventh[drop_idx] = (seventh[drop_idx] - 12.0).max(0.0);
                }
                seventh
            }
            ChordVoicingPreset::Add9 => vec![
                base,
                diatonic_offset(&scale_notes, base, 2),
                diatonic_offset(&scale_notes, base, 4),
                diatonic_offset(&scale_notes, base, 8),
            ],
            ChordVoicingPreset::Sus2 => {
                vec![base, (base + 2.0).min(127.0), (base + 7.0).min(127.0)]
            }
            ChordVoicingPreset::Sus4 => {
                vec![base, (base + 5.0).min(127.0), (base + 7.0).min(127.0)]
            }
            ChordVoicingPreset::Power5 => {
                vec![base, (base + 7.0).min(127.0), (base + 12.0).min(127.0)]
            }
        };
        if write_sorted_pitches(step, pitches) {
            changed = true;
        }
    }
    changed
}

fn invert_up_once(mut pitches: Vec<f64>) -> Vec<f64> {
    if pitches.len() >= 2 {
        let low = pitches.remove(0);
        pitches.push((low + 12.0).min(127.0));
        pitches.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    }
    pitches
}

fn invert_down_once(mut pitches: Vec<f64>) -> Vec<f64> {
    if pitches.len() >= 2 {
        if let Some(high) = pitches.pop() {
            pitches.push((high - 12.0).max(0.0));
            pitches.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        }
    }
    pitches
}

fn mean_pitch(pitches: &[f64]) -> f64 {
    if pitches.is_empty() {
        60.0
    } else {
        pitches.iter().sum::<f64>() / pitches.len() as f64
    }
}

/// Apply an inversion or orchestral voice-leading operation to active steps in a clip.
pub fn apply_clip_voice_leading(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    op: VoiceLeadingOp,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let mut changed = false;
    let mut prev_centroid: Option<f64> = None;

    for step in &mut clip.steps {
        if !step.active || step.muted {
            continue;
        }
        let pitches = collect_sorted_pitches(step);
        let next = match op {
            VoiceLeadingOp::InvertUp => invert_up_once(pitches),
            VoiceLeadingOp::InvertDown => invert_down_once(pitches),
            VoiceLeadingOp::DoubleOctaveBass => {
                let mut out = pitches;
                if let Some(&bass) = out.first() {
                    if bass >= 36.0 {
                        let oct_down = (bass - 12.0).max(24.0);
                        if !out.iter().any(|&p| (p - oct_down).abs() < 0.1) {
                            out.push(oct_down);
                        }
                    }
                }
                out
            }
            VoiceLeadingOp::SmoothVoiceLead => {
                if let Some(target_c) = prev_centroid {
                    if pitches.len() >= 2 {
                        let mut candidates = Vec::with_capacity(7);
                        candidates.push(pitches.clone());
                        let mut up = pitches.clone();
                        for _ in 0..3 {
                            up = invert_up_once(up);
                            if up.iter().all(|&p| (24.0..=108.0).contains(&p)) {
                                candidates.push(up.clone());
                            }
                        }
                        let mut dn = pitches.clone();
                        for _ in 0..3 {
                            dn = invert_down_once(dn);
                            if dn.iter().all(|&p| (24.0..=108.0).contains(&p)) {
                                candidates.push(dn.clone());
                            }
                        }
                        let mut best = pitches;
                        let mut best_cost = f64::INFINITY;
                        for cand in candidates {
                            let c_mean = mean_pitch(&cand);
                            let spread_cost: f64 = cand.iter().map(|&p| (p - target_c).abs()).sum();
                            let cost = spread_cost + 0.5 * (c_mean - target_c).abs();
                            if cost < best_cost {
                                best_cost = cost;
                                best = cand;
                            }
                        }
                        best
                    } else {
                        pitches
                    }
                } else {
                    pitches
                }
            }
        };
        prev_centroid = Some(mean_pitch(&next));
        if write_sorted_pitches(step, next) {
            changed = true;
        }
    }
    changed
}

/// Draw a curve across a step range inside Velocity, Gate, Probability, or Expression lane.
#[allow(clippy::too_many_arguments)]
pub fn apply_lane_curve(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    target: &LaneTarget,
    start_step: usize,
    end_step: usize,
    start_val: f32,
    end_val: f32,
    shape: LaneCurveShape,
) -> bool {
    if !start_val.is_finite() || !end_val.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    if clip.steps.is_empty() {
        return false;
    }
    let last_idx = clip.steps.len() - 1;
    let (lo, hi, v0, v1) = if start_step <= end_step {
        (
            start_step.min(last_idx),
            end_step.min(last_idx),
            start_val,
            end_val,
        )
    } else {
        (
            end_step.min(last_idx),
            start_step.min(last_idx),
            end_val,
            start_val,
        )
    };
    let span = (hi - lo) as f32;
    let mut changed = false;
    for (si, step) in clip.steps.iter_mut().enumerate().take(hi + 1).skip(lo) {
        let t = if span > 0.0 {
            (si - lo) as f32 / span
        } else {
            1.0
        };
        let norm = shape.evaluate(t, v0.clamp(0.0, 1.0), v1.clamp(0.0, 1.0), si);
        match target {
            LaneTarget::Velocity => {
                let next = norm.clamp(0.05, 1.0);
                if (step.velocity - next).abs() > 1e-5 {
                    step.velocity = next;
                    changed = true;
                }
            }
            LaneTarget::Gate => {
                let next = norm.clamp(0.05, 1.0);
                if (step.gate - next).abs() > 1e-5 {
                    step.gate = next;
                    changed = true;
                }
            }
            LaneTarget::Probability => {
                let next = norm.clamp(0.0, 1.0);
                if (step.probability - next).abs() > 1e-5 {
                    step.probability = next;
                    changed = true;
                }
            }
            LaneTarget::Expression(param) => {
                let (pmin, pmax) = AcousticFamily::expression_param_range(param);
                let next = (pmin + norm * (pmax - pmin)).clamp(pmin, pmax);
                let prev = step.param_locks.get(param).copied();
                if prev.is_none_or(|v| (v - next).abs() > 1e-5) {
                    step.param_locks.insert(param.clone(), next);
                    changed = true;
                }
            }
        }
    }
    changed
}
