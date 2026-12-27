// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Automation lane and step expression mutations separated from `session.rs`.

use crate::session::track_clip_mut;
use summoner_project::schema::{
    AutomationCurve, AutomationEventConfig, AutomationLaneConfig, ChordEventConfig, MarkerConfig,
    ProjectConfig,
};

pub fn set_step_probability(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    probability: f32,
) -> bool {
    if !probability.is_finite() {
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
    let next = probability.clamp(0.0, 1.0);
    if (step.probability - next).abs() < 1e-5 {
        return false;
    }
    step.probability = next;
    true
}

pub fn set_step_ratchet(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    ratchet: u32,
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
    let next = ratchet.clamp(1, 8);
    if step.ratchet == next {
        return false;
    }
    step.ratchet = next;
    true
}

pub fn upsert_point(
    project: &mut ProjectConfig,
    track_id: u64,
    node_idx: Option<usize>,
    param_id: &str,
    beat: f64,
    value: f32,
    curve: AutomationCurve,
) -> bool {
    if !beat.is_finite() || !value.is_finite() || param_id.trim().is_empty() {
        return false;
    }
    let sr = project.transport.sample_rate;
    let bpm = project.transport.bpm;
    let b = beat.max(0.0);

    let lane_idx = project
        .automation_lanes
        .iter()
        .position(|l| l.matches_target(track_id, node_idx, param_id))
        .unwrap_or_else(|| {
            project.automation_lanes.push(AutomationLaneConfig {
                param_id: param_id.trim().to_string(),
                track_id,
                node_idx,
                events: Vec::new(),
            });
            project.automation_lanes.len() - 1
        });

    let lane = &mut project.automation_lanes[lane_idx];
    if let Some(ev) = lane
        .events
        .iter_mut()
        .find(|e| (e.resolved_beat(sr, bpm) - b).abs() < 0.04)
    {
        ev.beat = Some(b);
        ev.value = value;
        ev.curve = curve;
    } else {
        lane.events
            .push(AutomationEventConfig::at_beat(b, value).with_curve(curve));
    }
    lane.events.sort_by(|a, c| {
        a.resolved_beat(sr, bpm)
            .total_cmp(&c.resolved_beat(sr, bpm))
    });
    true
}

pub fn remove_point(
    project: &mut ProjectConfig,
    track_id: u64,
    node_idx: Option<usize>,
    param_id: &str,
    event_idx: usize,
) -> bool {
    let Some(lane_idx) = project
        .automation_lanes
        .iter()
        .position(|l| l.matches_target(track_id, node_idx, param_id))
    else {
        return false;
    };
    let lane = &mut project.automation_lanes[lane_idx];
    if event_idx >= lane.events.len() {
        return false;
    }
    lane.events.remove(event_idx);
    if lane.events.is_empty() {
        project.automation_lanes.remove(lane_idx);
    }
    true
}

pub fn clear_lane(
    project: &mut ProjectConfig,
    track_id: u64,
    node_idx: Option<usize>,
    param_id: &str,
) -> bool {
    let before = project.automation_lanes.len();
    project
        .automation_lanes
        .retain(|l| !l.matches_target(track_id, node_idx, param_id));
    project.automation_lanes.len() != before
}

#[allow(clippy::too_many_arguments)]
pub fn apply_fade(
    project: &mut ProjectConfig,
    track_id: u64,
    node_idx: Option<usize>,
    param_id: &str,
    start_beat: f64,
    end_beat: f64,
    from_value: f32,
    to_value: f32,
    curve: AutomationCurve,
) -> bool {
    if !start_beat.is_finite()
        || !end_beat.is_finite()
        || !from_value.is_finite()
        || !to_value.is_finite()
    {
        return false;
    }
    let s = start_beat.max(0.0);
    let e = end_beat.max(s + 0.25);
    clear_lane(project, track_id, node_idx, param_id);
    upsert_point(project, track_id, node_idx, param_id, s, from_value, curve);
    upsert_point(
        project,
        track_id,
        node_idx,
        param_id,
        e,
        to_value,
        AutomationCurve::Linear,
    );
    true
}

pub fn set_track_stereo_width(project: &mut ProjectConfig, track_id: u64, width: f32) -> bool {
    if !width.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next = width.clamp(0.0, 2.0);
    if (track.stereo_width - next).abs() < 1e-4 {
        return false;
    }
    track.stereo_width = next;
    true
}

pub fn toggle_track_phase_flip(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    track.phase_flip = !track.phase_flip;
    true
}

pub fn add_chord_event(
    project: &mut ProjectConfig,
    beat: f64,
    duration_beats: f64,
    root_note: u8,
    quality: String,
) -> bool {
    if !beat.is_finite() || !duration_beats.is_finite() || quality.trim().is_empty() {
        return false;
    }
    project.transport.chord_track.push(ChordEventConfig {
        beat: beat.max(0.0),
        duration_beats: duration_beats.max(0.5),
        root_note: root_note % 12,
        quality: quality.trim().to_string(),
        bass_note: None,
    });
    project
        .transport
        .chord_track
        .sort_by(|a, b| a.beat.total_cmp(&b.beat));
    true
}

pub fn remove_chord_event(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.transport.chord_track.len() {
        return false;
    }
    project.transport.chord_track.remove(index);
    true
}

pub fn duplicate_track(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(pos) = project.tracks.iter().position(|t| t.id == track_id) else {
        return false;
    };
    let mut dup = project.tracks[pos].clone();
    dup.id = project.next_track_id();
    dup.name = format!("{} (Copy)", dup.name);
    project.tracks.insert(pos + 1, dup);
    true
}

pub fn set_track_follow_chords(project: &mut ProjectConfig, track_id: u64, follow: bool) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if track.follow_chord_track == follow {
        return false;
    }
    track.follow_chord_track = follow;
    true
}

pub fn set_track_transpose(project: &mut ProjectConfig, track_id: u64, semitones: i8) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next = semitones.clamp(-24, 24);
    if track.midi_transpose == next {
        return false;
    }
    track.midi_transpose = next;
    true
}

pub fn add_marker(project: &mut ProjectConfig, name: String, beat: f64) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() || !beat.is_finite() {
        return false;
    }
    project.markers.push(MarkerConfig {
        name: trimmed.to_string(),
        beat: beat.max(0.0),
        ..Default::default()
    });
    project.markers.sort_by(|a, b| a.beat.total_cmp(&b.beat));
    true
}

pub fn remove_marker(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.markers.len() {
        return false;
    }
    project.markers.remove(index);
    true
}
