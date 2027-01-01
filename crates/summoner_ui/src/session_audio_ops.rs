// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Session mutation helpers for offline audio clip manipulation, warp markers, gain envelopes,
//! crossfades, and comping/arranger lanes.

use std::path::Path;
use summoner_engine::AudioSliceMode;
use summoner_project::audio_clip::{
    ArrangerLaneConfig, AudioClipConfig, ClipWarpMarker, GainEnvelopePoint,
};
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

pub fn activate_only_arranger_lane(
    project: &mut ProjectConfig,
    track_id: u64,
    lane_index: usize,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let max_existing = track
        .arranger_lanes
        .iter()
        .map(|l| l.lane_index)
        .chain(track.audio_clips.iter().map(|c| c.lane_index))
        .max()
        .unwrap_or(0);
    let target_max = max_existing.max(lane_index);
    let mut changed = false;
    for idx in 0..=target_max {
        if !track.arranger_lanes.iter().any(|l| l.lane_index == idx) {
            track.arranger_lanes.push(ArrangerLaneConfig {
                id: format!("lane_{idx}"),
                name: format!("Lane {}", idx + 1),
                lane_index: idx,
                muted: false,
                soloed: false,
                height_px: 64.0,
            });
            changed = true;
        }
    }
    track.arranger_lanes.sort_by_key(|l| l.lane_index);
    for lane in &mut track.arranger_lanes {
        let should_mute = lane.lane_index != lane_index;
        if lane.muted != should_mute || lane.soloed {
            lane.muted = should_mute;
            lane.soloed = false;
            changed = true;
        }
    }
    changed
}

pub fn create_record_take_pass(
    project: &mut ProjectConfig,
    track_id: u64,
    name: Option<String>,
    start_beat: f64,
    duration_beats: f64,
    file_path: Option<String>,
) -> bool {
    if !start_beat.is_finite() || !duration_beats.is_finite() {
        return false;
    }
    let sr = project.transport.sample_rate.max(1) as f64;
    let bpm = project.transport.bpm.max(1.0);
    let raw_start = start_beat.max(0.0);
    let raw_dur = duration_beats.clamp(0.25, 256.0);
    let (eff_start, eff_dur) =
        if project.punch_in_beat.is_some() || project.punch_out_beat.is_some() {
            let s = project.punch_in_beat.unwrap_or(raw_start).max(0.0);
            let e = project.punch_out_beat.unwrap_or(s + raw_dur).max(s + 0.25);
            (s, (e - s).clamp(0.25, 256.0))
        } else {
            (raw_start, raw_dur)
        };
    let auto_activate = project.loop_record_comp;

    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next_lane = if track.arranger_lanes.is_empty() && track.audio_clips.is_empty() {
        0
    } else {
        track
            .arranger_lanes
            .iter()
            .map(|l| l.lane_index)
            .chain(track.audio_clips.iter().map(|c| c.lane_index))
            .max()
            .unwrap_or(0)
            + 1
    };
    for idx in 0..next_lane {
        if !track.arranger_lanes.iter().any(|l| l.lane_index == idx) {
            track.arranger_lanes.push(ArrangerLaneConfig {
                id: format!("lane_{idx}"),
                name: format!("Take {}", idx + 1),
                lane_index: idx,
                muted: false,
                soloed: false,
                height_px: 64.0,
            });
        }
    }
    let take_label = name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("Take {}", next_lane + 1));
    track.arranger_lanes.push(ArrangerLaneConfig {
        id: format!("lane_{next_lane}"),
        name: take_label.clone(),
        lane_index: next_lane,
        muted: false,
        soloed: false,
        height_px: 64.0,
    });
    track.arranger_lanes.sort_by_key(|l| l.lane_index);

    let clip_id = format!("take_{}_{}", track_id, next_lane + 1);
    let path = file_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("takes/track_{track_id}_take_{}.wav", next_lane + 1));
    let mut clip = AudioClipConfig::new(clip_id.clone(), take_label, clip_id, eff_start, eff_dur);
    clip.file_path = Some(path);
    clip.lane_index = next_lane;
    clip.duration_frames = Some((eff_dur * sr * 60.0 / bpm).round().max(1.0) as u64);
    track.audio_clips.push(clip);

    if auto_activate {
        let _ = activate_only_arranger_lane(project, track_id, next_lane);
    }
    true
}
