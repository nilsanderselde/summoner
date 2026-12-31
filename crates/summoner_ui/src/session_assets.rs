// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Session mutations and read-only helpers for `ProjectConfig::assets` (BLAKE3),
//! `ProjectConfig::library_mounts`, `.spack` packs, and `TrackConfig::instrument_preset`.

use std::path::Path;
use summoner_project::library::{compute_file_blake3, LibraryMountConfig, LibraryResolver};
use summoner_project::schema::{AssetConfig, ProjectConfig};

/// Verification outcome for one `ProjectConfig::assets` entry (matches `summon asset-verify`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetCheckStatus {
    Ok {
        hash_prefix: String,
    },
    Missing,
    HashMismatch {
        expected_prefix: String,
        actual_prefix: String,
    },
    ReadError(String),
}

/// UI-friendly summary of a mounted `.spack` or pack folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackSummary {
    pub id: String,
    pub name: String,
    pub version: String,
    pub license_spdx: String,
    pub preset_uris: Vec<String>,
    pub sfz_uris: Vec<String>,
    pub sample_uris: Vec<String>,
}

fn short_hex(s: &str) -> String {
    s.chars().take(12).collect()
}

pub fn add_project_asset(
    project: &mut ProjectConfig,
    path: String,
    auto_slice: bool,
    slice_threshold: f32,
) -> bool {
    let trimmed = path.trim();
    if trimmed.is_empty() || !slice_threshold.is_finite() {
        return false;
    }
    let p = Path::new(trimmed);
    let Ok((hash, _)) = compute_file_blake3(p) else {
        return false;
    };
    let stem = p
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("asset");
    let mut id = stem.to_string();
    let mut suffix = 2usize;
    while project.assets.iter().any(|a| a.id == id) {
        id = format!("{stem}_{suffix}");
        suffix += 1;
    }
    project.assets.push(AssetConfig {
        id,
        hash,
        path: trimmed.to_string(),
        auto_slice,
        slice_threshold: slice_threshold.clamp(0.01, 0.95),
    });
    true
}

pub fn relink_project_asset(project: &mut ProjectConfig, index: usize, new_path: String) -> bool {
    let trimmed = new_path.trim();
    if trimmed.is_empty() {
        return false;
    }
    let Some(asset) = project.assets.get_mut(index) else {
        return false;
    };
    let Ok((hash, _)) = compute_file_blake3(Path::new(trimmed)) else {
        return false;
    };
    asset.path = trimmed.to_string();
    asset.hash = hash;
    true
}

pub fn remove_project_asset(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.assets.len() {
        return false;
    }
    project.assets.remove(index);
    true
}

/// Verify BLAKE3 integrity of every asset in `project.assets`.
pub fn verify_project_assets(project: &ProjectConfig) -> Vec<(String, String, AssetCheckStatus)> {
    project
        .assets
        .iter()
        .map(|asset| {
            let p = Path::new(&asset.path);
            let status = if !p.exists() {
                AssetCheckStatus::Missing
            } else {
                match compute_file_blake3(p) {
                    Ok((actual, _)) if actual.eq_ignore_ascii_case(&asset.hash) => {
                        AssetCheckStatus::Ok {
                            hash_prefix: short_hex(&actual),
                        }
                    }
                    Ok((actual, _)) => AssetCheckStatus::HashMismatch {
                        expected_prefix: short_hex(&asset.hash),
                        actual_prefix: short_hex(&actual),
                    },
                    Err(e) => AssetCheckStatus::ReadError(e),
                }
            };
            (asset.id.clone(), asset.path.clone(), status)
        })
        .collect()
}

pub fn add_library_mount(
    project: &mut ProjectConfig,
    name: String,
    path: String,
    read_only: bool,
) -> bool {
    let clean_path = path.trim();
    if clean_path.is_empty() {
        return false;
    }
    let clean_name = if name.trim().is_empty() {
        Path::new(clean_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("library")
            .to_string()
    } else {
        name.trim().to_string()
    };
    if let Some(existing) = project
        .library_mounts
        .iter_mut()
        .find(|m| m.name.eq_ignore_ascii_case(&clean_name))
    {
        if existing.path == clean_path && existing.read_only == read_only {
            return false;
        }
        existing.path = clean_path.to_string();
        existing.read_only = read_only;
        return true;
    }
    project.library_mounts.push(LibraryMountConfig {
        name: clean_name,
        path: clean_path.to_string(),
        read_only,
    });
    true
}

pub fn remove_library_mount(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.library_mounts.len() {
        return false;
    }
    project.library_mounts.remove(index);
    true
}

pub fn set_track_instrument_preset(
    project: &mut ProjectConfig,
    track_id: u64,
    preset_uri: Option<String>,
) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    let next = preset_uri
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    if track.instrument_preset == next {
        return false;
    }
    track.instrument_preset = next;
    true
}

/// Inspect all mounted `.spack` archives and pack directories for `project`.
pub fn list_project_pack_summaries(project: &ProjectConfig) -> Vec<PackSummary> {
    let resolver = LibraryResolver::for_project(project);
    resolver
        .mounted_packs()
        .into_iter()
        .map(|pack| PackSummary {
            id: pack.manifest.id.clone(),
            name: pack.manifest.name.clone(),
            version: pack.manifest.version.clone(),
            license_spdx: pack.manifest.license_spdx.clone(),
            preset_uris: pack.preset_uris(),
            sfz_uris: pack.sfz_uris(),
            sample_uris: pack.sample_uris(),
        })
        .collect()
}
