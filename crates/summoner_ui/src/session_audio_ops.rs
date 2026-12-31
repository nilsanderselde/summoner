// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Session mutation helpers for offline audio clip manipulation (`auto-slice` and `stem-split`).

use std::path::Path;
use summoner_engine::AudioSliceMode;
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
