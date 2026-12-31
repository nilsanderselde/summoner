// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Pure headless Project Doctor helpers: schema migration, canonical normalization,
//! project validation warnings, diff summaries, and repo directory resolution.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use summoner_project::schema::ProjectConfig;
use summoner_project::serialize_project_toml;

fn path_exists_with_base(raw_path: &str, project_dir: Option<&Path>) -> bool {
    let p = Path::new(raw_path);
    p.exists() || (p.is_relative() && project_dir.is_some_and(|dir| dir.join(p).exists()))
}

/// Validate project schema version, track IDs, assets, track/master node kinds, and audio clips.
pub fn validate_project_warnings(proj: &ProjectConfig, project_dir: Option<&Path>) -> Vec<String> {
    let mut warnings = Vec::new();

    if proj.version.trim() == "1.0" {
        warnings.push(
            "Legacy schema version 1.0 detected — run Migrate Schema to upgrade to 1.1.0"
                .to_string(),
        );
    }

    let mut seen_ids = HashSet::new();
    for track in &proj.tracks {
        if !seen_ids.insert(track.id) {
            warnings.push(format!("Duplicate track ID detected: {}", track.id));
        }
    }

    for asset in &proj.assets {
        if !path_exists_with_base(&asset.path, project_dir) {
            warnings.push(format!("Missing asset file: {}", asset.path));
        }
    }

    for track in &proj.tracks {
        for node in &track.nodes {
            if summoner_engine::graph::NodeFactory::create_node_with_rate(
                node,
                proj.transport.sample_rate,
            )
            .is_none()
            {
                warnings.push(format!(
                    "Track {} contains unknown node kind: {}",
                    track.id, node.kind
                ));
            }
        }
        for clip in &track.audio_clips {
            if let Some(ref clip_path) = clip.file_path {
                let trimmed = clip_path.trim();
                if !trimmed.is_empty()
                    && !trimmed.starts_with("pack://")
                    && !trimmed.starts_with("summoner://")
                    && !path_exists_with_base(trimmed, project_dir)
                {
                    warnings.push(format!(
                        "Track {} audio clip '{}' references missing file: {}",
                        track.id, clip.id, clip_path
                    ));
                }
            }
        }
    }

    for node in &proj.master_nodes {
        if summoner_engine::graph::NodeFactory::create_node_with_rate(
            node,
            proj.transport.sample_rate,
        )
        .is_none()
        {
            warnings.push(format!(
                "Master bus contains unknown node kind: {}",
                node.kind
            ));
        }
    }

    warnings
}

/// Migrate a project in place via `ProjectConfig::migrate_schema`, preserving in-memory frozen buffers.
pub fn migrate_project_in_place(proj: &mut ProjectConfig) -> bool {
    let mut clean = proj.clone();
    crate::session_routing::strip_frozen_buffers(&mut clean);
    let Ok(before) = serialize_project_toml(&clean) else {
        return false;
    };
    let Ok(migrated) = ProjectConfig::migrate_schema(&before) else {
        return false;
    };
    let Ok(after) = serialize_project_toml(&migrated) else {
        return false;
    };
    if proj.version != migrated.version || before != after {
        proj.version = migrated.version;
        true
    } else {
        false
    }
}

/// Deterministically sort tracks, clips, automation lanes, timeline points, and routing tables.
pub fn normalize_project_in_place(proj: &mut ProjectConfig) -> bool {
    let mut before_clean = proj.clone();
    crate::session_routing::strip_frozen_buffers(&mut before_clean);
    let Ok(before) = serialize_project_toml(&before_clean) else {
        return false;
    };
    summoner_project::normalize_project_order(proj);
    let mut after_clean = proj.clone();
    crate::session_routing::strip_frozen_buffers(&mut after_clean);
    let Ok(after) = serialize_project_toml(&after_clean) else {
        return false;
    };
    before != after
}

/// Replace the active project with a restored snapshot.
pub fn restore_project_snapshot(proj: &mut ProjectConfig, snapshot: ProjectConfig) -> bool {
    *proj = snapshot;
    true
}

/// Resolve the Git repository directory corresponding to a saved session `.toml` path.
pub fn project_repo_dir(session_path: Option<&Path>) -> Option<PathBuf> {
    let path = session_path?;
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => Some(parent.to_path_buf()),
        _ => Some(PathBuf::from(".")),
    }
}

/// Summarize key differences between two projects (matching `summon diff`).
#[allow(dead_code)]
pub fn diff_projects_summary(a: &ProjectConfig, b: &ProjectConfig) -> Vec<String> {
    let mut diffs = Vec::new();
    if a.version != b.version {
        diffs.push(format!("version: {} -> {}", a.version, b.version));
    }
    if a.name != b.name {
        diffs.push(format!("name: {} -> {}", a.name, b.name));
    }
    if (a.transport.bpm - b.transport.bpm).abs() > f64::EPSILON {
        diffs.push(format!("bpm: {} -> {}", a.transport.bpm, b.transport.bpm));
    }
    if a.tracks.len() != b.tracks.len() {
        diffs.push(format!("tracks: {} -> {}", a.tracks.len(), b.tracks.len()));
    }
    for t_a in &a.tracks {
        if let Some(t_b) = b.tracks.iter().find(|t| t.id == t_a.id) {
            if t_a.name != t_b.name {
                diffs.push(format!(
                    "track {}: name '{}' -> '{}'",
                    t_a.id, t_a.name, t_b.name
                ));
            }
            if (t_a.gain - t_b.gain).abs() > f32::EPSILON {
                diffs.push(format!(
                    "track {}: gain {:.3} -> {:.3}",
                    t_a.id, t_a.gain, t_b.gain
                ));
            }
        } else {
            diffs.push(format!("track {}: '{}' removed", t_a.id, t_a.name));
        }
    }
    for t_b in &b.tracks {
        if !a.tracks.iter().any(|t| t.id == t_b.id) {
            diffs.push(format!("track {}: '{}' added", t_b.id, t_b.name));
        }
    }
    diffs
}
