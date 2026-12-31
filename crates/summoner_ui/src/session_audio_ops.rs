// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Session mutation helpers for offline audio clip manipulation, warp markers, gain envelopes,
//! crossfades, and comping/arranger lanes.

use std::path::Path;
use summoner_engine::AudioSliceMode;
use summoner_project::audio_clip::{ArrangerLaneConfig, ClipWarpMarker, GainEnvelopePoint};
use summoner_project::schema::ProjectConfig;

pub fn auto_slice_clip(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    threshold: f32,
    mode: AudioSliceMode,
) -> bool {
    summoner_engine::auto_slice_audio_clip(project, track_id, clip_idx, threshold, mode)
        .map(|n| n > 0)
        .unwrap_or(false)
}

pub fn stem_split_clip(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    output_dir: Option<&Path>,
) -> bool {
    summoner_engine::stem_split_audio_clip(project, track_id, clip_idx, output_dir)
        .map(|ids| !ids.is_empty())
        .unwrap_or(false)
}

pub fn set_audio_clip_warp_markers(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    warp_markers: Vec<ClipWarpMarker>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track.audio_clips.get_mut(clip_idx) else {
        return false;
    };
    let mut cleaned: Vec<ClipWarpMarker> = warp_markers
        .into_iter()
        .filter(|m| m.target_beat.is_finite() && m.transient_strength.is_finite())
        .map(|mut m| {
            m.target_beat = m.target_beat.max(0.0);
            m.transient_strength = m.transient_strength.clamp(0.0, 2.0);
            m
        })
        .collect();
    cleaned.sort_by(|a, b| a.target_beat.total_cmp(&b.target_beat));
    let next_warp_enabled = clip.warp_enabled || !cleaned.is_empty();
    if clip.warp_markers == cleaned && clip.warp_enabled == next_warp_enabled {
        return false;
    }
    clip.warp_markers = cleaned;
    clip.warp_enabled = next_warp_enabled;
    true
}

pub fn quantize_audio_clip_warp_markers(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    grid_beats: f64,
    strength: f32,
) -> bool {
    if !grid_beats.is_finite() || grid_beats <= 1e-6 || !strength.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track.audio_clips.get_mut(clip_idx) else {
        return false;
    };
    let before = clip.warp_markers.clone();
    clip.quantize_warp_markers(grid_beats, strength);
    clip.warp_markers != before
}

pub fn slice_audio_clip_at_warp_markers(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
) -> bool {
    let sr = project.transport.sample_rate.max(1);
    let bpm = project.transport.bpm.max(1.0);
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track.audio_clips.get(clip_idx) else {
        return false;
    };
    if clip.warp_markers.is_empty() {
        return false;
    }
    let slices = clip.slice_at_warp_markers(sr, bpm);
    if slices.len() <= 1 {
        return false;
    }
    track.audio_clips.splice(clip_idx..=clip_idx, slices);
    true
}

pub fn set_audio_clip_gain_envelope(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    points: Vec<GainEnvelopePoint>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track.audio_clips.get_mut(clip_idx) else {
        return false;
    };
    let mut cleaned: Vec<GainEnvelopePoint> = points
        .into_iter()
        .filter(|p| p.beat_offset.is_finite() && p.gain.is_finite())
        .map(|p| GainEnvelopePoint {
            beat_offset: p.beat_offset.max(0.0),
            gain: p.gain.clamp(0.0, 2.0),
        })
        .collect();
    cleaned.sort_by(|a, b| a.beat_offset.total_cmp(&b.beat_offset));
    if clip.gain_envelope == cleaned {
        return false;
    }
    clip.gain_envelope = cleaned;
    true
}

pub fn crossfade_audio_clips(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_a_idx: usize,
    clip_b_idx: usize,
    crossfade_beats: f64,
) -> bool {
    if clip_a_idx == clip_b_idx || !crossfade_beats.is_finite() {
        return false;
    }
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    if clip_a_idx >= track.audio_clips.len() || clip_b_idx >= track.audio_clips.len() {
        return false;
    }
    let dur = crossfade_beats.clamp(0.05, 8.0);
    if clip_a_idx < clip_b_idx {
        let (left, right) = track.audio_clips.split_at_mut(clip_b_idx);
        let a = &mut left[clip_a_idx];
        let b = &mut right[0];
        a.create_crossfade(b, dur);
    } else {
        let (left, right) = track.audio_clips.split_at_mut(clip_a_idx);
        let b = &mut left[clip_b_idx];
        let a = &mut right[0];
        a.create_crossfade(b, dur);
    }
    true
}

pub fn set_audio_clip_lane(
    project: &mut ProjectConfig,
    track_id: u64,
    clip_idx: usize,
    lane_index: usize,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let Some(clip) = track.audio_clips.get_mut(clip_idx) else {
        return false;
    };
    let changed = clip.lane_index != lane_index;
    clip.lane_index = lane_index;
    let mut added_lane = false;
    if lane_index > 0 || !track.arranger_lanes.is_empty() {
        for idx in 0..=lane_index {
            if !track.arranger_lanes.iter().any(|l| l.lane_index == idx) {
                track.arranger_lanes.push(ArrangerLaneConfig {
                    id: format!("lane_{idx}"),
                    name: format!("Lane {}", idx + 1),
                    lane_index: idx,
                    muted: false,
                    soloed: false,
                    height_px: 64.0,
                });
                added_lane = true;
            }
        }
        if added_lane {
            track.arranger_lanes.sort_by_key(|l| l.lane_index);
        }
    }
    changed || added_lane
}

pub fn upsert_track_arranger_lane(
    project: &mut ProjectConfig,
    track_id: u64,
    lane_index: usize,
    name: String,
    muted: bool,
    soloed: bool,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let label = if name.trim().is_empty() {
        format!("Lane {}", lane_index + 1)
    } else {
        name.trim().to_string()
    };
    if let Some(existing) = track
        .arranger_lanes
        .iter_mut()
        .find(|l| l.lane_index == lane_index)
    {
        if existing.name == label && existing.muted == muted && existing.soloed == soloed {
            return false;
        }
        existing.name = label;
        existing.muted = muted;
        existing.soloed = soloed;
        return true;
    }
    track.arranger_lanes.push(ArrangerLaneConfig {
        id: format!("lane_{lane_index}"),
        name: label,
        lane_index,
        muted,
        soloed,
        height_px: 64.0,
    });
    track.arranger_lanes.sort_by_key(|l| l.lane_index);
    true
}

pub fn remove_track_arranger_lane(
    project: &mut ProjectConfig,
    track_id: u64,
    lane_index: usize,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let before_len = track.arranger_lanes.len();
    track.arranger_lanes.retain(|l| l.lane_index != lane_index);
    let mut moved = false;
    for clip in &mut track.audio_clips {
        if clip.lane_index == lane_index {
            clip.lane_index = 0;
            moved = true;
        }
    }
    track.arranger_lanes.len() != before_len || moved
}
