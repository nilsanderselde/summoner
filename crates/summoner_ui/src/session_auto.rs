// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Automation lane and step expression mutations separated from `session.rs`.

use crate::session::track_clip_mut;
use summoner_project::schema::{
    AutomationCurve, AutomationEventConfig, AutomationLaneConfig, ChordEventConfig, MarkerConfig,
    ProjectConfig, SidechainRouteConfig,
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

pub fn apply_chord_progression(
    project: &mut ProjectConfig,
    root_note: u8,
    chords: Vec<(u8, String)>,
    bar_beats: f64,
) -> bool {
    if chords.is_empty() || !bar_beats.is_finite() {
        return false;
    }
    let dur = bar_beats.clamp(1.0, 16.0);
    project.transport.chord_track = chords
        .into_iter()
        .enumerate()
        .map(|(i, (offset, quality))| ChordEventConfig {
            beat: i as f64 * dur,
            duration_beats: dur,
            root_note: (root_note % 12 + offset) % 12,
            quality,
            bass_note: None,
        })
        .collect();
    true
}

pub fn clear_chord_track(project: &mut ProjectConfig) -> bool {
    if project.transport.chord_track.is_empty() {
        return false;
    }
    project.transport.chord_track.clear();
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

pub fn clear_markers(project: &mut ProjectConfig) -> bool {
    if project.markers.is_empty() {
        return false;
    }
    project.markers.clear();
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

pub fn upsert_key_point(
    project: &mut ProjectConfig,
    beat: f64,
    root_note: u8,
    scale_type: String,
) -> bool {
    if !beat.is_finite() {
        return false;
    }
    let scale = scale_type.trim();
    if scale.is_empty() {
        return false;
    }
    let b = beat.max(0.0);
    let r = root_note % 12;
    let kp = summoner_project::schema::KeyPointConfig {
        beat: b,
        root_note: r,
        scale_type: scale.to_string(),
    };
    if let Some(existing) = project
        .transport
        .key_points
        .iter_mut()
        .find(|p| (p.beat - b).abs() < 1e-4)
    {
        if *existing == kp {
            return false;
        }
        *existing = kp;
    } else {
        project.transport.key_points.push(kp);
    }
    project
        .transport
        .key_points
        .sort_by(|a, b| a.beat.total_cmp(&b.beat));
    true
}

pub fn remove_key_point(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.transport.key_points.len() {
        return false;
    }
    project.transport.key_points.remove(index);
    true
}

pub fn clear_key_points(project: &mut ProjectConfig) -> bool {
    if project.transport.key_points.is_empty() {
        return false;
    }
    project.transport.key_points.clear();
    true
}

pub fn upsert_tempo_point(
    project: &mut ProjectConfig,
    beat: f64,
    bpm: f64,
    ramp_length_beats: f64,
) -> bool {
    if !beat.is_finite() || !bpm.is_finite() || !ramp_length_beats.is_finite() {
        return false;
    }
    let b = beat.max(0.0);
    let next_bpm = bpm.clamp(20.0, 300.0);
    let ramp = ramp_length_beats.clamp(0.0, 64.0);
    let tp = if ramp > 0.0 {
        let start_bpm = project
            .transport
            .tempo_points
            .iter()
            .filter(|p| p.beat < b - 1e-4)
            .max_by(|x, y| x.beat.total_cmp(&y.beat))
            .map(|p| p.target_bpm.unwrap_or(p.bpm))
            .unwrap_or(project.transport.bpm);
        summoner_project::schema::TempoPointConfig {
            beat: b,
            bpm: start_bpm.clamp(20.0, 300.0),
            curve: "ramp".to_string(),
            target_bpm: Some(next_bpm),
            ramp_length_beats: ramp,
        }
    } else {
        summoner_project::schema::TempoPointConfig {
            beat: b,
            bpm: next_bpm,
            curve: "jump".to_string(),
            target_bpm: None,
            ramp_length_beats: 0.0,
        }
    };
    if let Some(existing) = project
        .transport
        .tempo_points
        .iter_mut()
        .find(|p| (p.beat - b).abs() < 1e-4)
    {
        if *existing == tp {
            return false;
        }
        *existing = tp;
    } else {
        project.transport.tempo_points.push(tp);
    }
    project
        .transport
        .tempo_points
        .sort_by(|a, b| a.beat.total_cmp(&b.beat));
    true
}

pub fn remove_tempo_point(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.transport.tempo_points.len() {
        return false;
    }
    project.transport.tempo_points.remove(index);
    true
}

pub fn clear_tempo_points(project: &mut ProjectConfig) -> bool {
    if project.transport.tempo_points.is_empty() {
        return false;
    }
    project.transport.tempo_points.clear();
    true
}
