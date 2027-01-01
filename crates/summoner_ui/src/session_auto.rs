// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Automation lane and step expression mutations separated from `session.rs`.

use crate::session::track_clip_mut;
use summoner_project::schema::{
    AutomationCurve, AutomationEventConfig, AutomationLaneConfig, ProjectConfig,
    SidechainRouteConfig,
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

pub fn set_step_micro_shift(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    micro_shift: i32,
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
    let next = micro_shift.clamp(-50, 50);
    if step.micro_shift == next {
        return false;
    }
    step.micro_shift = next;
    true
}

pub fn set_step_pitch_offset(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    pitch_offset: f32,
) -> bool {
    if !pitch_offset.is_finite() {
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
    let next = pitch_offset.clamp(-12.0, 12.0);
    if (step.pitch_offset - next).abs() < 1e-4 {
        return false;
    }
    step.pitch_offset = next;
    true
}

pub fn set_step_param_lock(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    step_idx: usize,
    param: String,
    value: Option<f32>,
) -> bool {
    let trimmed = param.trim();
    if trimmed.is_empty() {
        return false;
    }
    if let Some(v) = value {
        if !v.is_finite() {
            return false;
        }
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
    match value {
        Some(v) => {
            if step
                .param_locks
                .get(trimmed)
                .is_some_and(|&prev| (prev - v).abs() < 1e-5)
            {
                return false;
            }
            step.param_locks.insert(trimmed.to_string(), v);
            true
        }
        None => step.param_locks.remove(trimmed).is_some(),
    }
}

pub fn double_clip(project: &mut ProjectConfig, track_id: u64, clip_idx: usize) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    if clip.steps.is_empty() || clip.steps.len() >= 64 {
        return false;
    }
    let mut copy = clip.steps.clone();
    let max_add = 64 - clip.steps.len();
    copy.truncate(max_add);
    clip.steps.extend(copy);
    true
}

pub fn reverse_clip(project: &mut ProjectConfig, track_id: u64, clip_idx: usize) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    if clip.steps.len() <= 1 {
        return false;
    }
    clip.steps.reverse();
    true
}

pub fn humanize_clip(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    seed: u64,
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
    crate::patterns::humanize_steps(&mut clip.steps, seed);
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

pub fn set_point_tension(
    project: &mut ProjectConfig,
    track_id: u64,
    node_idx: Option<usize>,
    param_id: &str,
    event_idx: usize,
    tension: f32,
) -> bool {
    if !tension.is_finite() {
        return false;
    }
    let Some(lane) = project
        .automation_lanes
        .iter_mut()
        .find(|l| l.matches_target(track_id, node_idx, param_id))
    else {
        return false;
    };
    if event_idx + 1 >= lane.events.len() {
        return false;
    }
    let next_val = lane.events[event_idx + 1].value;
    let ev = &mut lane.events[event_idx];
    if matches!(ev.curve, AutomationCurve::Hold) {
        return false;
    }
    let clamped = tension.clamp(-1.0, 1.0);
    if matches!(ev.curve, AutomationCurve::Bezier | AutomationCurve::Smooth) {
        let mid = 0.5 * (ev.value + next_val);
        let half_span = (next_val - ev.value).abs().max(0.1) * 0.65;
        let c = mid + clamped * half_span;
        let next_bez = (clamped.abs() > 1e-3).then_some([c, c]);
        if ev.curve == AutomationCurve::Bezier && ev.bezier == next_bez && ev.tension.is_none() {
            return false;
        }
        ev.curve = AutomationCurve::Bezier;
        ev.tension = None;
        ev.bezier = next_bez;
        return true;
    }
    let next_tension = (clamped.abs() > 1e-3).then_some(clamped);
    if ev.tension == next_tension {
        return false;
    }
    ev.tension = next_tension;
    true
}

#[allow(clippy::too_many_arguments)]
pub fn transform_points(
    project: &mut ProjectConfig,
    track_id: u64,
    node_idx: Option<usize>,
    param_id: &str,
    indices: &[usize],
    beat_delta: f64,
    value_delta: f32,
    value_scale: f32,
    min: f32,
    max: f32,
    delete: bool,
) -> bool {
    if indices.is_empty()
        || !beat_delta.is_finite()
        || !value_delta.is_finite()
        || !value_scale.is_finite()
        || !min.is_finite()
        || !max.is_finite()
    {
        return false;
    }
    let sr = project.transport.sample_rate;
    let bpm = project.transport.bpm;
    let Some(lane_idx) = project
        .automation_lanes
        .iter()
        .position(|l| l.matches_target(track_id, node_idx, param_id))
    else {
        return false;
    };
    let lane = &mut project.automation_lanes[lane_idx];
    let mut valid: Vec<usize> = indices
        .iter()
        .copied()
        .filter(|&i| i < lane.events.len())
        .collect();
    valid.sort_unstable();
    valid.dedup();
    if valid.is_empty() {
        return false;
    }
    if delete {
        for &i in valid.iter().rev() {
            lane.events.remove(i);
        }
        if lane.events.is_empty() {
            project.automation_lanes.remove(lane_idx);
        }
        return true;
    }
    let lo = min.min(max);
    let hi = max.max(lo + 1e-4);
    let mean_val = valid.iter().map(|&i| lane.events[i].value).sum::<f32>() / valid.len() as f32;
    let mut changed = false;
    for &i in &valid {
        let ev = &mut lane.events[i];
        let old_b = ev.resolved_beat(sr, bpm);
        let new_b = (old_b + beat_delta).max(0.0);
        let scaled = mean_val + (ev.value - mean_val) * value_scale;
        let new_v = (scaled + value_delta).clamp(lo, hi);
        if (new_b - old_b).abs() > 1e-6 || (new_v - ev.value).abs() > 1e-6 {
            ev.beat = Some(new_b);
            ev.value = new_v;
            changed = true;
        }
    }
    if changed {
        lane.events.sort_by(|a, c| {
            a.resolved_beat(sr, bpm)
                .total_cmp(&c.resolved_beat(sr, bpm))
        });
    }
    changed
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

pub fn invert_lane(
    project: &mut ProjectConfig,
    track_id: u64,
    node_idx: Option<usize>,
    param_id: &str,
    min: f32,
    max: f32,
) -> bool {
    if !min.is_finite() || !max.is_finite() || max <= min {
        return false;
    }
    let Some(lane) = project
        .automation_lanes
        .iter_mut()
        .find(|l| l.matches_target(track_id, node_idx, param_id))
    else {
        return false;
    };
    if lane.events.is_empty() {
        return false;
    }
    for ev in &mut lane.events {
        ev.value = (min + max - ev.value).clamp(min, max);
    }
    true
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

#[allow(clippy::too_many_arguments)]
pub fn apply_shape(
    project: &mut ProjectConfig,
    track_id: u64,
    node_idx: Option<usize>,
    param_id: &str,
    start_beat: f64,
    end_beat: f64,
    min: f32,
    max: f32,
    shape: crate::command::AutomationShape,
    seed: u64,
) -> bool {
    use crate::command::AutomationShape;
    if !start_beat.is_finite() || !end_beat.is_finite() || !min.is_finite() || !max.is_finite() {
        return false;
    }
    let s = start_beat.max(0.0);
    let e = end_beat.max(s + 0.25);
    let lo = min.min(max);
    let hi = min.max(max);
    let span = hi - lo;
    let step = match shape {
        AutomationShape::Sine1Bar | AutomationShape::Random16th => 0.25,
        AutomationShape::Sine4Bar
        | AutomationShape::SawRise
        | AutomationShape::SawDrop
        | AutomationShape::SquareGate => 0.5,
        AutomationShape::Triangle1Bar => 2.0,
    };
    let mut state = seed ^ 0x9e37_79b9_7f4a_7c15;
    clear_lane(project, track_id, node_idx, param_id);
    let mut beat = s;
    let mut idx = 0usize;
    while beat <= e + 1e-6 && idx < 256 {
        let rel = (beat - s).max(0.0);
        let (norm, curve) = match shape {
            AutomationShape::Sine1Bar => (
                (0.5 - 0.5 * (std::f64::consts::TAU * rel / 4.0).cos()) as f32,
                AutomationCurve::Smooth,
            ),
            AutomationShape::Sine4Bar => (
                (0.5 - 0.5 * (std::f64::consts::TAU * rel / 16.0).cos()) as f32,
                AutomationCurve::Smooth,
            ),
            AutomationShape::Triangle1Bar => (
                if idx.is_multiple_of(2) { 0.0 } else { 1.0 },
                AutomationCurve::Linear,
            ),
            AutomationShape::SawRise => (((rel % 4.0) / 4.0) as f32, AutomationCurve::Linear),
            AutomationShape::SawDrop => ((1.0 - (rel % 4.0) / 4.0) as f32, AutomationCurve::Linear),
            AutomationShape::SquareGate => (
                if idx.is_multiple_of(2) { 1.0 } else { 0.0 },
                AutomationCurve::Hold,
            ),
            AutomationShape::Random16th => {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (
                    ((state >> 40) as f32) / ((1u64 << 24) as f32),
                    AutomationCurve::Hold,
                )
            }
        };
        upsert_point(
            project,
            track_id,
            node_idx,
            param_id,
            beat,
            lo + norm.clamp(0.0, 1.0) * span,
            curve,
        );
        beat += step;
        idx += 1;
    }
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

pub fn set_track_filters(
    project: &mut ProjectConfig,
    track_id: u64,
    low_cut_hz: Option<f32>,
    high_cut_hz: Option<f32>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let lc = low_cut_hz
        .filter(|v| v.is_finite() && *v > 10.0)
        .map(|v| v.clamp(20.0, 2000.0));
    let hc = high_cut_hz
        .filter(|v| v.is_finite() && *v < 20_000.0)
        .map(|v| v.clamp(500.0, 20_000.0));
    if track.low_cut_hz == lc && track.high_cut_hz == hc {
        return false;
    }
    track.low_cut_hz = lc;
    track.high_cut_hz = hc;
    true
}

pub fn cycle_track_color(project: &mut ProjectConfig, track_id: u64) -> bool {
    const PALETTE: [[u8; 3]; 8] = [
        [0x4f, 0xb3, 0xff],
        [0x34, 0xd3, 0x99],
        [0xa7, 0x8b, 0xfa],
        [0xfb, 0x92, 0x3c],
        [0xf4, 0x72, 0xb6],
        [0x38, 0xbd, 0xf8],
        [0xfa, 0xcc, 0x15],
        [0xf8, 0x71, 0x71],
    ];
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next_idx = track
        .color
        .and_then(|c| PALETTE.iter().position(|&p| p == c))
        .map(|i| (i + 1) % PALETTE.len())
        .unwrap_or(0);
    track.color = Some(PALETTE[next_idx]);
    true
}

pub fn set_clip_fx(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    fade_in: f64,
    fade_out: f64,
    is_reversed: bool,
) -> bool {
    if !fade_in.is_finite() || !fade_out.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let fi = fade_in.clamp(0.0, 16.0);
    let fo = fade_out.clamp(0.0, 16.0);
    if (clip.fade_in - fi).abs() < 1e-5
        && (clip.fade_out - fo).abs() < 1e-5
        && clip.is_reversed == is_reversed
    {
        return false;
    }
    clip.fade_in = fi;
    clip.fade_out = fo;
    clip.is_reversed = is_reversed;
    true
}

pub fn set_clip_swing(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    swing: f32,
) -> bool {
    if !swing.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    let clamped = swing.clamp(-0.5, 0.5);
    let mut changed = false;
    for step in &mut clip.steps {
        if (step.swing - clamped).abs() > 1e-4 {
            step.swing = clamped;
            changed = true;
        }
    }
    changed
}

pub fn rename_project(project: &mut ProjectConfig, name: String) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() || project.name == trimmed {
        return false;
    }
    project.name = trimmed.to_string();
    true
}

pub fn set_time_signature(project: &mut ProjectConfig, time_sig: String) -> bool {
    let trimmed = time_sig.trim();
    if trimmed.is_empty() || project.transport.time_signature == trimmed {
        return false;
    }
    project.transport.time_signature = trimmed.to_string();
    true
}

pub fn set_track_tuning_preset(
    project: &mut ProjectConfig,
    track_id: u64,
    edo: Option<u32>,
    scl_path: Option<String>,
    root_hz: Option<f32>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next_hz = root_hz
        .filter(|h| h.is_finite())
        .map(|h| h.clamp(20.0, 2000.0));
    if track.tuning_edo == edo
        && track.tuning_scl_path == scl_path
        && track.tuning_root_hz == next_hz
    {
        return false;
    }
    track.tuning_edo = edo;
    track.tuning_scl_path = scl_path;
    track.tuning_root_hz = next_hz;
    true
}

pub fn add_return_track(project: &mut ProjectConfig, name: String, effect_kind: String) -> bool {
    let ret_id = project.create_return_track(&name);
    let palette = crate::session_starter::TRACK_PALETTE;
    let color = palette[project.tracks.len() % palette.len()];
    if let Some(track) = project.tracks.iter_mut().find(|t| t.id == ret_id) {
        track.color = Some(color);
        track.gain = 0.85;
        let mut params = crate::catalog::default_params_for_kind(&effect_kind);
        if params.contains_key("mix") {
            params.insert("mix".to_string(), 1.0);
        }
        track.nodes.push(summoner_project::schema::NodeConfig {
            kind: effect_kind,
            params,
            plugin_state: None,
        });
    }
    true
}

pub fn set_track_send(
    project: &mut ProjectConfig,
    source_track_id: u64,
    target_return_id: u64,
    amount: f32,
) -> bool {
    if !amount.is_finite() || source_track_id == target_return_id {
        return false;
    }
    let clamped = amount.clamp(0.0, 1.0);
    if clamped <= 0.001 {
        let Some(track) = project.tracks.iter_mut().find(|t| t.id == source_track_id) else {
            return false;
        };
        let before = track.sends.len();
        track
            .sends
            .retain(|s| s.target_track_id != target_return_id);
        return track.sends.len() != before;
    }
    let existing_active = project
        .tracks
        .iter()
        .find(|t| t.id == source_track_id)
        .is_some_and(|t| {
            t.sends
                .iter()
                .any(|s| s.target_track_id == target_return_id && s.amount > 0.001)
        });
    if !existing_active
        && crate::session_graph::would_create_track_routing_cycle(
            project,
            source_track_id,
            target_return_id,
        )
    {
        return false;
    }
    let (existing_pre, existing_muted) = project
        .tracks
        .iter()
        .find(|t| t.id == source_track_id)
        .and_then(|t| {
            t.sends
                .iter()
                .find(|s| s.target_track_id == target_return_id)
        })
        .map(|s| (s.is_pre_fader, s.muted))
        .unwrap_or((false, false));
    let ok = project.add_track_send(source_track_id, target_return_id, clamped, existing_pre);
    if ok && existing_muted {
        if let Some(send) = project
            .tracks
            .iter_mut()
            .find(|t| t.id == source_track_id)
            .and_then(|t| {
                t.sends
                    .iter_mut()
                    .find(|s| s.target_track_id == target_return_id)
            })
        {
            send.muted = true;
        }
    }
    ok
}

pub fn toggle_track_send_mute(
    project: &mut ProjectConfig,
    source_track_id: u64,
    target_return_id: u64,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == source_track_id) else {
        return false;
    };
    let Some(send) = track
        .sends
        .iter_mut()
        .find(|s| s.target_track_id == target_return_id)
    else {
        return false;
    };
    send.muted = !send.muted;
    true
}

pub fn set_track_mute_group(
    project: &mut ProjectConfig,
    track_id: u64,
    group: Option<u32>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next = group.map(|g| g.clamp(1, 4));
    if track.mute_group == next {
        return false;
    }
    track.mute_group = next;
    true
}

pub fn toggle_track_send_pre_fader(
    project: &mut ProjectConfig,
    source_track_id: u64,
    target_return_id: u64,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == source_track_id) else {
        return false;
    };
    let Some(send) = track
        .sends
        .iter_mut()
        .find(|s| s.target_track_id == target_return_id)
    else {
        return false;
    };
    send.is_pre_fader = !send.is_pre_fader;
    true
}

pub fn toggle_track_dc_block(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    track.dc_block = !track.dc_block;
    true
}

pub fn toggle_track_solo_safe(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    track.solo_safe = !track.solo_safe;
    true
}

pub fn set_track_sidechain(
    project: &mut ProjectConfig,
    dest_track_id: u64,
    source_track_id: Option<u64>,
    threshold_db: f32,
    ratio: f32,
    release_ms: f32,
    route_to_aux_input: bool,
) -> bool {
    if !threshold_db.is_finite() || !ratio.is_finite() || !release_ms.is_finite() {
        return false;
    }
    if !project.tracks.iter().any(|t| t.id == dest_track_id) {
        return false;
    }
    let next_route = match source_track_id {
        None => None,
        Some(src_id) => {
            if src_id == dest_track_id || !project.tracks.iter().any(|t| t.id == src_id) {
                return false;
            }
            let already_active = project
                .sidechain_routes
                .iter()
                .any(|r| r.dest_track_id == dest_track_id && r.source_track_id == src_id);
            if !already_active
                && crate::session_graph::would_create_track_routing_cycle(
                    project,
                    src_id,
                    dest_track_id,
                )
            {
                return false;
            }
            Some(SidechainRouteConfig {
                source_track_id: src_id,
                dest_track_id,
                dest_node_idx: None,
                threshold_db: threshold_db.clamp(-60.0, 0.0),
                ratio: ratio.clamp(1.0, 20.0),
                release_ms: release_ms.clamp(10.0, 1000.0),
                route_to_aux_input,
                ..Default::default()
            })
        }
    };

    let mut next_routes: Vec<SidechainRouteConfig> = project
        .sidechain_routes
        .iter()
        .filter(|r| r.dest_track_id != dest_track_id)
        .cloned()
        .collect();
    if let Some(route) = next_route {
        next_routes.push(route);
    }
    if next_routes == project.sidechain_routes {
        return false;
    }
    project.sidechain_routes = next_routes;
    if let Some(track) = project.tracks.iter_mut().find(|t| t.id == dest_track_id) {
        track.sidechain_source_track_id = source_track_id;
        if source_track_id.is_none() {
            track.sidechain_audition = false;
        }
    }
    true
}

pub fn clear_all_mutes(project: &mut ProjectConfig) -> bool {
    let mut changed = false;
    for t in &mut project.tracks {
        if t.muted {
            t.muted = false;
            changed = true;
        }
    }
    changed
}

pub fn clear_all_solos(project: &mut ProjectConfig) -> bool {
    let mut changed = false;
    for t in &mut project.tracks {
        if t.soloed {
            t.soloed = false;
            changed = true;
        }
    }
    changed
}

pub fn randomize_clip(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    seed: u64,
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
    crate::patterns::randomize_steps(&mut clip.steps, seed, root, &scale);
    true
}

pub fn paste_clip_steps(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    steps: Vec<summoner_project::schema::TrackerStepConfig>,
) -> bool {
    if steps.is_empty() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track_clip_mut(track, clip_idx) else {
        return false;
    };
    clip.steps = steps;
    true
}

pub fn move_track(project: &mut ProjectConfig, from_idx: usize, to_idx: usize) -> bool {
    if from_idx >= project.tracks.len() || to_idx >= project.tracks.len() || from_idx == to_idx {
        return false;
    }
    let track = project.tracks.remove(from_idx);
    project.tracks.insert(to_idx, track);
    true
}

pub fn set_project_metadata(
    project: &mut ProjectConfig,
    genre: Option<String>,
    key: Option<String>,
    tags: Vec<String>,
    notes: Option<String>,
) -> bool {
    let norm = |s: Option<String>| s.filter(|v| !v.trim().is_empty());
    let genre = norm(genre);
    let key = norm(key);
    let notes = norm(notes);
    let mut clean_tags = Vec::new();
    for t in tags {
        let trimmed = t.trim();
        if !trimmed.is_empty()
            && !clean_tags
                .iter()
                .any(|e: &String| e.eq_ignore_ascii_case(trimmed))
        {
            clean_tags.push(trimmed.to_string());
        }
    }
    let bpm = project.meta.as_ref().and_then(|m| m.bpm);
    let next = if genre.is_none()
        && key.is_none()
        && notes.is_none()
        && bpm.is_none()
        && clean_tags.is_empty()
    {
        None
    } else {
        Some(summoner_project::schema::ProjectMetadata {
            tags: clean_tags,
            genre,
            bpm,
            key,
            notes,
        })
    };
    if project.meta == next {
        return false;
    }
    project.meta = next;
    true
}

/// Remove redundant collinear plain-linear breakpoints from a single automation lane.
pub fn thin_automation_lane(
    project: &mut ProjectConfig,
    track_id: u64,
    node_idx: Option<usize>,
    param_id: &str,
    tolerance: f32,
) -> bool {
    let tol = tolerance.max(1e-5);
    let sr = project.transport.sample_rate;
    let bpm = project.transport.bpm;
    let Some(lane) = project
        .automation_lanes
        .iter_mut()
        .find(|l| l.matches_target(track_id, node_idx, param_id))
    else {
        return false;
    };
    let orig_len = lane.events.len();
    if orig_len <= 2 {
        return false;
    }
    let mut thinned = Vec::with_capacity(orig_len);
    thinned.push(lane.events[0]);
    for i in 1..orig_len {
        let prev = *thinned.last().unwrap();
        let curr = lane.events[i];
        if i + 1 < orig_len && prev.is_plain_linear() && curr.is_plain_linear() {
            let next = lane.events[i + 1];
            let pb = prev.resolved_beat(sr, bpm);
            let cb = curr.resolved_beat(sr, bpm);
            let nb = next.resolved_beat(sr, bpm);
            let span = nb - pb;
            let expected = if span > 1e-6 {
                let t = ((cb - pb) / span).clamp(0.0, 1.0) as f32;
                prev.value + (next.value - prev.value) * t
            } else {
                prev.value
            };
            if (curr.value - expected).abs() <= tol {
                continue;
            }
        }
        thinned.push(curr);
    }
    if thinned.len() == orig_len {
        return false;
    }
    lane.events = thinned;
    true
}
