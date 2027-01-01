// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Clip and step mutation helpers separated from `session.rs`.

use crate::catalog;
use crate::patterns::{PatternPreset, VelocityShape};
use crate::session::{track_clip, track_clip_count, track_clip_mut};
use crate::session_starter::empty_clip;
use summoner_project::schema::{ProjectConfig, TrackerStepConfig};

pub fn add_clip(
    project: &mut ProjectConfig,
    track_id: u64,
    start_beat: f64,
    steps: usize,
    step_division: f64,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let label = format!("Clip {}", track_clip_count(track) + 1);
    track
        .clips
        .push(empty_clip(start_beat, steps, step_division, &label));
    true
}

pub fn duplicate_clip(project: &mut ProjectConfig, track_id: u64, clip_idx: usize) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(src) = track_clip(track, clip_idx) else {
        return false;
    };
    track.clips.push(src.duplicate());
    true
}

pub fn remove_clip(project: &mut ProjectConfig, track_id: u64, clip_idx: usize) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.sequence.is_some() {
        if clip_idx == 0 {
            track.sequence = None;
            return true;
        }
        let ci = clip_idx - 1;
        if ci < track.clips.len() {
            track.clips.remove(ci);
            return true;
        }
    } else if clip_idx < track.clips.len() {
        track.clips.remove(clip_idx);
        return true;
    }
    false
}

pub fn set_clip_timing(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    start_beat: f64,
    step_division: f64,
) -> bool {
    if !start_beat.is_finite() || !step_division.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let s = start_beat.max(0.0);
    let d = step_division.clamp(0.0625, 4.0);
    if (clip.start_beat - s).abs() < 1e-6 && (clip.step_division - d).abs() < 1e-6 {
        return false;
    }
    clip.start_beat = s;
    clip.step_division = d;
    true
}

pub fn resize_clip_steps(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    num_steps: usize,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let n = num_steps.clamp(1, 64);
    if clip.steps.len() == n {
        return false;
    }
    let template_note = clip.steps.last().map(|s| s.note).unwrap_or(60.0);
    clip.steps.resize_with(n, || TrackerStepConfig {
        note: template_note,
        velocity: 0.8,
        gate: 0.75,
        active: false,
        ..Default::default()
    });
    true
}

pub fn toggle_step(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let Some(step) = clip.steps.get_mut(step_idx) else {
        return false;
    };
    step.active = !step.active;
    true
}

pub fn toggle_step_mute(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let Some(step) = clip.steps.get_mut(step_idx) else {
        return false;
    };
    step.muted = !step.muted;
    true
}

pub fn set_step_active(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    active: bool,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let Some(step) = clip.steps.get_mut(step_idx) else {
        return false;
    };
    if step.active == active {
        return false;
    }
    step.active = active;
    true
}

pub fn clear_clip_steps(project: &mut ProjectConfig, track_id: u64, clip_idx: usize) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let mut changed = false;
    for step in &mut clip.steps {
        if step.active {
            step.active = false;
            changed = true;
        }
    }
    changed
}

pub fn unmute_all_clip_steps(project: &mut ProjectConfig, track_id: u64, clip_idx: usize) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let mut changed = false;
    for step in &mut clip.steps {
        if step.muted {
            step.muted = false;
            changed = true;
        }
    }
    changed
}

pub fn set_step_note(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    note: f64,
) -> bool {
    if !note.is_finite() {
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
    let clamped = note.clamp(0.0, 127.0);
    let next = if lock {
        catalog::snap_note_to_scale(clamped, root, &scale)
    } else {
        clamped
    };
    if (step.note - next).abs() < 1e-4 {
        return false;
    }
    step.note = next;
    true
}

pub fn set_step_velocity(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    velocity: f32,
) -> bool {
    if !velocity.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let Some(step) = clip.steps.get_mut(step_idx) else {
        return false;
    };
    let next = velocity.clamp(0.0, 1.0);
    if (step.velocity - next).abs() < 1e-5 {
        return false;
    }
    step.velocity = next;
    true
}

pub fn set_step_gate(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    gate: f32,
) -> bool {
    if !gate.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let Some(step) = clip.steps.get_mut(step_idx) else {
        return false;
    };
    let next = gate.clamp(0.05, 1.0);
    if (step.gate - next).abs() < 1e-5 {
        return false;
    }
    step.gate = next;
    true
}

pub fn transpose_clip(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    semitones: i32,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let root = track.root_note;
    let scale = track.scale_type.clone();
    let lock = track.scale_lock;
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    if clip.steps.is_empty() || semitones == 0 {
        return false;
    }
    crate::patterns::transpose_steps(&mut clip.steps, semitones, root, &scale, lock);
    true
}

pub fn transpose_clip_diatonic(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    degrees: i32,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let root = track.root_note;
    let scale = track.scale_type.clone();
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    if clip.steps.is_empty() || degrees == 0 {
        return false;
    }
    crate::patterns::transpose_steps_diatonic(&mut clip.steps, degrees, root, &scale);
    true
}

pub fn rotate_clip_steps(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    delta: isize,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    if clip.steps.len() <= 1 || delta == 0 {
        return false;
    }
    crate::patterns::rotate_steps(&mut clip.steps, delta);
    true
}

pub fn generate_pattern(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    preset: PatternPreset,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let root = track.root_note;
    let scale = track.scale_type.clone();
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    if clip.steps.is_empty() {
        return false;
    }
    crate::patterns::apply_pattern_preset(&mut clip.steps, preset, root, &scale);
    true
}

pub fn apply_velocity_shape(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    shape: VelocityShape,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    if !clip.steps.iter().any(|s| s.active) {
        return false;
    }
    crate::patterns::apply_velocity_shape(&mut clip.steps, shape);
    true
}

pub fn generate_euclidean(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    pulses: usize,
    rotation: isize,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let root = track.root_note;
    let scale = track.scale_type.clone();
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    if clip.steps.is_empty() {
        return false;
    }
    crate::patterns::apply_euclidean_steps(&mut clip.steps, pulses, rotation, root, &scale);
    true
}

pub fn rename_clip(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    name: String,
) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    if clip.clip_name.as_deref() == Some(trimmed) && clip.name == trimmed {
        return false;
    }
    clip.clip_name = Some(trimmed.to_string());
    clip.name = trimmed.to_string();
    true
}

pub fn split_clip(project: &mut ProjectConfig, track_id: u64, clip_idx: usize) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let has_legacy = track.sequence.is_some();
    let (mid, right_clip) = {
        let Some(clip) = track_clip_mut(track, clip_idx) else {
            return false;
        };
        if clip.steps.len() < 2 {
            return false;
        }
        let mid = clip.steps.len() / 2;
        let right_steps = clip.steps.split_off(mid);
        let div = clip.step_division.max(0.0625);
        let base_name = clip.clip_name.clone().unwrap_or_else(|| clip.name.clone());
        let mut right = clip.duplicate();
        right.steps = right_steps;
        right.start_beat = clip.start_beat + mid as f64 * div;
        let rname = format!("{base_name} (B)");
        right.clip_name = Some(rname.clone());
        right.name = rname;
        (mid, right)
    };
    if mid == 0 {
        return false;
    }
    let insert_idx = if has_legacy {
        if clip_idx == 0 {
            0
        } else {
            clip_idx.min(track.clips.len())
        }
    } else {
        (clip_idx + 1).min(track.clips.len())
    };
    track.clips.insert(insert_idx, right_clip);
    true
}

pub fn clear_clip_param_locks(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    param: Option<&str>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let mut changed = false;
    for step in &mut clip.steps {
        match param {
            Some(key) => {
                if step.param_locks.remove(key).is_some() {
                    changed = true;
                }
            }
            None => {
                if !step.param_locks.is_empty() {
                    step.param_locks.clear();
                    changed = true;
                }
            }
        }
    }
    changed
}

fn bar_beats_from_time_sig(time_sig: &str) -> f64 {
    let mut parts = time_sig.split('/');
    let num = parts
        .next()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(4.0);
    let den = parts
        .next()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(4.0);
    if num > 0.0 && den > 0.0 {
        (num * (4.0 / den)).max(1.0)
    } else {
        4.0
    }
}

pub fn duplicate_clip_to_next_bar(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
) -> bool {
    let bar_beats = bar_beats_from_time_sig(&project.transport.time_signature);
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let has_legacy = track.sequence.is_some();
    let Some(src) = track_clip(track, clip_idx) else {
        return false;
    };
    let stretch = if src.time_stretch > 0.0 {
        src.time_stretch
    } else {
        1.0
    };
    let len = (src.steps.len() as f64) * src.step_division.max(0.0625) * stretch;
    let next_start = if len <= 0.0 {
        src.start_beat + bar_beats
    } else {
        (((src.start_beat + len) / bar_beats) - 1e-9).ceil() * bar_beats
    };
    let base_name = src.clip_name.clone().unwrap_or_else(|| src.name.clone());
    let new_name = if base_name.ends_with(" (copy)") {
        base_name
    } else {
        format!("{base_name} (copy)")
    };
    let mut dup = src.duplicate();
    dup.start_beat = next_start;
    dup.clip_name = Some(new_name.clone());
    dup.name = new_name;
    let insert_idx = if has_legacy {
        if clip_idx == 0 {
            0
        } else {
            clip_idx.min(track.clips.len())
        }
    } else {
        (clip_idx + 1).min(track.clips.len())
    };
    track.clips.insert(insert_idx, dup);
    true
}

pub fn set_clip_time_stretch(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    time_stretch: f64,
) -> bool {
    if !time_stretch.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let next = time_stretch.clamp(0.25, 4.0);
    if (clip.time_stretch - next).abs() < 1e-4 {
        return false;
    }
    clip.time_stretch = next;
    true
}

pub fn set_step_mpe_curve(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    points: Vec<summoner_project::harmony_lane::MpePitchPoint>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let Some(step) = clip.steps.get_mut(step_idx) else {
        return false;
    };
    let mut clean: Vec<summoner_project::harmony_lane::MpePitchPoint> = points
        .into_iter()
        .filter(|p| p.time_norm.is_finite() && p.semitones.is_finite())
        .map(|p| summoner_project::harmony_lane::MpePitchPoint {
            time_norm: p.time_norm.clamp(0.0, 1.0),
            semitones: p.semitones.clamp(-24.0, 24.0),
        })
        .collect();
    clean.sort_by(|a, b| a.time_norm.total_cmp(&b.time_norm));
    if step.mpe_pitch_curve == clean {
        return false;
    }
    step.mpe_pitch_curve = clean;
    true
}

pub fn set_clip_gain_and_pitch(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    gain: f64,
    pitch_offset: f64,
) -> bool {
    if !gain.is_finite() || !pitch_offset.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let next_gain = gain.clamp(0.0, 2.0);
    let next_pitch = pitch_offset.clamp(-24.0, 24.0);
    if (clip.gain - next_gain).abs() < 1e-4 && (clip.pitch_offset - next_pitch).abs() < 1e-4 {
        return false;
    }
    clip.gain = next_gain;
    clip.pitch_offset = next_pitch;
    true
}

pub fn set_clip_trim(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    trim_start: f64,
    trim_end: f64,
) -> bool {
    if !trim_start.is_finite() || !trim_end.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let next_start = trim_start.max(0.0);
    let mut next_end = trim_end.max(0.0);
    if next_end > 0.0 && next_end < next_start {
        next_end = next_start;
    }
    if (clip.trim_start - next_start).abs() < 1e-6 && (clip.trim_end - next_end).abs() < 1e-6 {
        return false;
    }
    clip.trim_start = next_start;
    clip.trim_end = next_end;
    true
}

/// Quantize and overdub a live MIDI or laptop-keyboard note into the selected clip.
pub fn record_live_note_into_clip(
    session: &mut crate::session::Session,
    track_id: u64,
    clip_idx: usize,
    beat: f64,
    midi_note: u8,
    velocity: f32,
) -> bool {
    if !beat.is_finite() || !velocity.is_finite() {
        return false;
    }
    if let Some(pi) = session.project.punch_in_beat {
        if beat < pi {
            return false;
        }
    }
    if let Some(po) = session.project.punch_out_beat {
        if beat >= po {
            return false;
        }
    }
    let Some(track) = session.project.tracks.iter().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip(track, clip_idx) else {
        return false;
    };
    if clip.steps.is_empty() {
        return false;
    }
    let stretch = if clip.time_stretch > 0.0 {
        clip.time_stretch
    } else {
        1.0
    };
    let step_beats = (clip.step_division.max(0.0625)) * stretch;
    let rel = beat - clip.start_beat;
    let step_idx = ((rel / step_beats)
        .round()
        .rem_euclid(clip.steps.len() as f64)) as usize;
    let vel = velocity.clamp(0.05, 1.0);
    let mut changed = false;
    changed |= session.apply(crate::command::Command::SetStepActive {
        track_id,
        clip_idx,
        step_idx,
        active: true,
    });
    changed |= session.apply(crate::command::Command::SetStepNote {
        track_id,
        clip_idx,
        step_idx,
        note: midi_note as f64,
    });
    changed |= session.apply(crate::command::Command::SetStepVelocity {
        track_id,
        clip_idx,
        step_idx,
        velocity: vel,
    });
    changed
}

pub fn invert_clip_pitch(project: &mut ProjectConfig, track_id: u64, clip_idx: usize) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let root = track.root_note;
    let scale = track.scale_type.clone();
    let lock = track.scale_lock;
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let active_notes: Vec<f64> = clip
        .steps
        .iter()
        .filter(|s| s.active)
        .map(|s| s.note)
        .collect();
    if active_notes.len() < 2 {
        return false;
    }
    let pivot = (active_notes.iter().sum::<f64>() / active_notes.len() as f64).round();
    let mut changed = false;
    for step in &mut clip.steps {
        if !step.active {
            continue;
        }
        let mirrored = (2.0 * pivot - step.note).clamp(0.0, 127.0);
        let next = if lock {
            catalog::snap_note_to_scale(mirrored, root, &scale)
        } else {
            mirrored
        };
        if (step.note - next).abs() > 1e-4 {
            step.note = next;
            changed = true;
        }
    }
    changed
}

/// Mutate a clip using `summoner_sequencer::GenerativeEngine` (`Markov2` or `CellularAutomata`).
pub fn generate_clip_pattern(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    algo: crate::command::GenerativeAlgo,
    seed: u64,
) -> bool {
    use crate::command::GenerativeAlgo;
    use summoner_sequencer::generative::GenerativeEngine;
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let root = track.root_note;
    let scale = track.scale_type.clone();
    let lock = track.scale_lock;
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    if clip.steps.is_empty() {
        return false;
    }
    let before = clip.steps.clone();
    match algo {
        GenerativeAlgo::Markov2 => {
            let notes: Vec<u8> = clip
                .steps
                .iter()
                .filter(|s| s.active)
                .map(|s| s.note.round().clamp(0.0, 127.0) as u8)
                .collect();
            let train: Vec<u8> = if notes.len() >= 2 {
                notes
            } else {
                vec![
                    root.saturating_add(60).min(127),
                    root.saturating_add(63).min(127),
                    root.saturating_add(67).min(127),
                    root.saturating_add(70).min(127),
                ]
            };
            let gen_notes =
                GenerativeEngine::mutate_sequence_markov2(&train, clip.steps.len(), seed);
            for (step, &n) in clip.steps.iter_mut().zip(gen_notes.iter()) {
                let next_n = if lock {
                    catalog::snap_note_to_scale(n as f64, root, &scale)
                } else {
                    n as f64
                };
                step.note = next_n;
                step.active = true;
            }
        }
        GenerativeAlgo::OnnxMelody => {
            let active_notes: Vec<u8> = clip
                .steps
                .iter()
                .filter(|s| s.active)
                .map(|s| s.note.round().clamp(0.0, 127.0) as u8)
                .collect();
            let seeds: Vec<u8> = if active_notes.len() >= 3 {
                let start = (seed as usize) % active_notes.len();
                (0..3)
                    .map(|i| active_notes[(start + i) % active_notes.len()])
                    .collect()
            } else if !active_notes.is_empty() {
                active_notes
            } else {
                vec![
                    root.saturating_add(60).min(127),
                    root.saturating_add(62).min(127),
                    root.saturating_add(64).min(127),
                ]
            };
            let gen_notes = summoner_sequencer::generate_melody_onnx(&seeds, clip.steps.len());
            for (step, &n) in clip.steps.iter_mut().zip(gen_notes.iter()) {
                let next_n = if lock {
                    catalog::snap_note_to_scale(n as f64, root, &scale)
                } else {
                    n as f64
                };
                step.note = next_n;
                step.active = true;
            }
        }
        GenerativeAlgo::CellularAutomata { rule, generations } => {
            let mut init: Vec<bool> = clip.steps.iter().map(|s| s.active).collect();
            if !init.iter().any(|&b| b) {
                let mid = init.len() / 2;
                init[mid] = true;
            }
            let ca = GenerativeEngine::cellular_automata_multi_gen(&init, rule, generations.max(1));
            GenerativeEngine::apply_rhythm_to_sequence(&ca, &mut clip.steps);
        }
    }
    clip.steps != before
}
