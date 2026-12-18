// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

//! External sample library mounts, `.spack` open archive reader (zero extraction),
//! pack registry, and `pack://` / `lib://` / `<archive>#<entry>` URI resolution.

use crate::audio_import::{decode_audio_bytes, decode_audio_file, DecodedAudio};
use crate::schema::ProjectConfig;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use zip::ZipArchive;

/// Metadata stored in `PACK.toml` at the root of every `.spack` archive or pack folder.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PackManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub license_spdx: String,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub upstream_url: Option<String>,
    #[serde(default)]
    pub attribution: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub sample_count: usize,
    #[serde(default)]
    pub preset_count: usize,
    #[serde(default)]
    pub sfz_count: usize,
}

fn default_registry_version() -> String {
    "1.0".to_string()
}

/// Top-level `packs/registry.toml` manifest of downloadable official & community packs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PackRegistry {
    #[serde(default = "default_registry_version")]
    pub version: String,
    #[serde(default)]
    pub packs: Vec<PackRegistryEntry>,
}

/// Single downloadable `.spack` entry inside `packs/registry.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PackRegistryEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub filename: String,
    pub download_url: String,
    pub blake3: String,
    #[serde(default)]
    pub size_bytes: u64,
    pub license_spdx: String,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default)]
    pub upstream_url: String,
    #[serde(default)]
    pub attribution: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub presets: Vec<String>,
}

impl PackRegistry {
    /// Load a `PackRegistry` from a TOML file on disk.
    pub fn load_from_path(path: &Path) -> Result<Self, String> {
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read registry '{}': {}", path.display(), e))?;
        toml::from_str(&raw)
            .map_err(|e| format!("Failed to parse registry '{}': {}", path.display(), e))
    }

    /// Look up a pack entry by ID (case-insensitive).
    pub fn find(&self, id: &str) -> Option<&PackRegistryEntry> {
        self.packs.iter().find(|p| p.id.eq_ignore_ascii_case(id))
    }
}

/// External library mount configuration (persisted in `mounts.toml` or `ProjectConfig::library_mounts`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryMountConfig {
    pub name: String,
    pub path: String,
    #[serde(default = "default_read_only")]
    pub read_only: bool,
}

fn default_read_only() -> bool {
    true
}

/// Persistent user-level mounts file (`mounts.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct UserMountsConfig {
    #[serde(default)]
    pub mounts: Vec<LibraryMountConfig>,
}

impl UserMountsConfig {
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create config dir: {}", e))?;
        }
        let body = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, body).map_err(|e| format!("Failed to write '{}': {}", path.display(), e))
    }
}

/// Drum kit preset TOML format (compatible with existing `local/samples/presets/drum_machines/*.preset.toml`
/// and extended for velocity layers, round-robin, choke groups, panning, and `pack://` / `lib://` URIs).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DrumKitPreset {
    pub meta: DrumKitMeta,
    #[serde(default)]
    pub pads: Vec<DrumKitPadConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct DrumKitMeta {
    pub name: String,
    #[serde(default = "default_kit_version")]
    pub version: String,
    #[serde(default = "default_instrument_type")]
    pub instrument_type: String,
    #[serde(default)]
    pub samples_base_dir: String,
    #[serde(default)]
    pub pad_count: usize,
    #[serde(default)]
    pub pack_id: Option<String>,
    #[serde(default)]
    pub license_spdx: Option<String>,
    #[serde(default)]
    pub attribution: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

fn default_kit_version() -> String {
    "1.0".to_string()
}

fn default_instrument_type() -> String {
    "DrumMachineDevice".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DrumKitPadEnvelope {
    #[serde(default = "default_pad_attack")]
    pub attack: f32,
    #[serde(default = "default_pad_decay")]
    pub decay: f32,
    #[serde(default)]
    pub sustain: f32,
    #[serde(default = "default_pad_release")]
    pub release: f32,
}

impl Default for DrumKitPadEnvelope {
    fn default() -> Self {
        Self {
            attack: 0.001,
            decay: 0.6,
            sustain: 0.0,
            release: 0.15,
        }
    }
}

fn default_pad_attack() -> f32 {
    0.001
}
fn default_pad_decay() -> f32 {
    0.6
}
fn default_pad_release() -> f32 {
    0.15
}
fn default_pad_gain() -> f32 {
    1.0
}
fn default_hivel() -> u8 {
    127
}
fn default_one_shot() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DrumKitPadConfig {
    pub name: String,
    pub midi_note: u8,
    #[serde(default = "default_pad_gain")]
    pub gain: f32,
    #[serde(default)]
    pub pan: f32,
    #[serde(default)]
    pub pitch_semitones: f32,
    #[serde(default)]
    pub choke_group: Option<u8>,
    #[serde(default = "default_one_shot")]
    pub one_shot: bool,
    #[serde(default)]
    pub envelope: DrumKitPadEnvelope,
    #[serde(default)]
    pub samples: Vec<DrumKitSampleLayer>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DrumKitSampleLayer {
    pub sample_path: String,
    #[serde(default)]
    pub lokey: Option<u8>,
    #[serde(default)]
    pub hikey: Option<u8>,
    #[serde(default)]
    pub pitch_keycenter: Option<u8>,
    #[serde(default)]
    pub lovel: u8,
    #[serde(default = "default_hivel")]
    pub hivel: u8,
    #[serde(default)]
    pub round_robin_group: u8,
    #[serde(default)]
    pub round_robin_index: u8,
    #[serde(default)]
    pub round_robin_count: u8,
    #[serde(default)]
    pub loop_mode: String,
}

impl DrumKitPreset {
    pub fn parse_toml(raw: &str) -> Result<Self, String> {
        toml::from_str(raw).map_err(|e| format!("Failed to parse drum kit preset: {}", e))
    }
}

/// Parsed external asset reference URI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExternalAssetRef {
    /// `pack://<pack-id>/<inner/path>`
    Pack { pack_id: String, inner_path: String },
    /// `lib://<mount-name>/<relative/path>`
    Mount {
        mount_name: String,
        rel_path: String,
    },
    /// `<archive.spack|.dslibrary|.zip>#<inner/path>`
    ArchiveEntry {
        archive_path: PathBuf,
        inner_path: String,
    },
    /// Plain filesystem path.
    FilePath(PathBuf),
}

/// Normalize an archive/relative path to forward slashes and reject parent-traversal (`..`).
pub fn normalize_safe_inner_path(raw: &str) -> Result<String, String> {
    let replaced = raw.replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in replaced.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return Err(format!("Path traversal '..' rejected in '{}'", raw));
        }
        parts.push(seg);
    }
    Ok(parts.join("/"))
}

impl ExternalAssetRef {
    /// Parse a URI or filesystem path into a structured `ExternalAssetRef`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if let Some(rest) = trimmed.strip_prefix("pack://") {
            let (pack_id, inner) = rest
                .split_once('/')
                .ok_or_else(|| format!("Invalid pack URI (missing inner path): '{}'", trimmed))?;
            if pack_id.is_empty() {
                return Err(format!("Empty pack id in URI '{}'", trimmed));
            }
            let inner_path = normalize_safe_inner_path(inner)?;
            return Ok(Self::Pack {
                pack_id: pack_id.to_string(),
                inner_path,
            });
        }
        if let Some(rest) = trimmed.strip_prefix("lib://") {
            let (mount_name, rel) = rest
                .split_once('/')
                .ok_or_else(|| format!("Invalid lib URI (missing path): '{}'", trimmed))?;
            if mount_name.is_empty() {
                return Err(format!("Empty mount name in URI '{}'", trimmed));
            }
            let rel_path = normalize_safe_inner_path(rel)?;
            return Ok(Self::Mount {
                mount_name: mount_name.to_string(),
                rel_path,
            });
        }
        if let Some((left, right)) = trimmed.split_once('#') {
            let lower = left.to_ascii_lowercase();
            if lower.ends_with(".spack") || lower.ends_with(".dslibrary") || lower.ends_with(".zip")
            {
                let inner_path = normalize_safe_inner_path(right)?;
                return Ok(Self::ArchiveEntry {
                    archive_path: PathBuf::from(left),
                    inner_path,
                });
            }
        }
        Ok(Self::FilePath(PathBuf::from(trimmed)))
    }

    /// Resolve a possibly relative path against a base URI (e.g. a preset or SFZ URI).
    pub fn resolve_relative(base_uri: &str, child: &str) -> Result<String, String> {
        let child_trim = child.trim();
        if child_trim.starts_with("pack://")
            || child_trim.starts_with("lib://")
            || child_trim.contains(".spack#")
            || child_trim.contains(".dslibrary#")
            || child_trim.contains(".zip#")
        {
            return Ok(child_trim.to_string());
        }
        let child_norm = child_trim.replace('\\', "/");

        if let Some(rest) = base_uri.trim().strip_prefix("pack://") {
            let (pack_id, base_inner) = rest.split_once('/').unwrap_or((rest, ""));
            let combined = join_virtual_path(base_inner, &child_norm)?;
            return Ok(format!("pack://{}/{}", pack_id, combined));
        }
        if let Some(rest) = base_uri.trim().strip_prefix("lib://") {
            let (mount_name, base_inner) = rest.split_once('/').unwrap_or((rest, ""));
            let combined = join_virtual_path(base_inner, &child_norm)?;
            return Ok(format!("lib://{}/{}", mount_name, combined));
        }
        if let Some((archive, base_inner)) = base_uri.trim().split_once('#') {
            let combined = join_virtual_path(base_inner, &child_norm)?;
            return Ok(format!("{}#{}", archive, combined));
        }

        let base_path = Path::new(base_uri.trim());
        let dir = if base_path.extension().is_some() && !base_path.is_dir() {
            base_path.parent().unwrap_or_else(|| Path::new("."))
        } else {
            base_path
        };
        Ok(dir.join(child_trim).to_string_lossy().to_string())
    }
}

fn join_virtual_path(base: &str, child: &str) -> Result<String, String> {
    let base_norm = base.replace('\\', "/");
    // If `base` points to a file (has a known preset/sfz/toml extension), step up to its directory.
    let base_dir = if base_norm.ends_with(".toml")
        || base_norm.ends_with(".sfz")
        || base_norm.ends_with(".dspreset")
    {
        base_norm.rsplit_once('/').map(|(d, _)| d).unwrap_or("")
    } else {
        base_norm.trim_end_matches('/')
    };

    let mut stack: Vec<&str> = base_dir.split('/').filter(|s| !s.is_empty()).collect();
    for seg in child.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            if stack.pop().is_none() {
                return Err(format!(
                    "Relative path '{}' escapes root of '{}'",
                    child, base
                ));
            }
        } else {
            stack.push(seg);
        }
    }
    Ok(stack.join("/"))
}

/// Backing storage for a mounted pack.
#[derive(Debug, Clone)]
pub enum PackSource {
    /// Open `.spack` ZIP archive (read directly by entry offset, never extracted to disk).
    Archive(PathBuf),
    /// Unpacked pack directory on disk containing `PACK.toml`.
    Directory(PathBuf),
}

/// Indexed pack mounted in a `LibraryResolver`.
#[derive(Debug, Clone)]
pub struct MountedPack {
    pub manifest: PackManifest,
    pub source: PackSource,
    /// Normalized forward-slash list of entries inside the pack.
    pub entries: Vec<String>,
}

impl MountedPack {
    /// List all preset URIs (`pack://<id>/presets/...preset.toml`) in this pack.
    pub fn preset_uris(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.ends_with(".preset.toml"))
            .map(|e| format!("pack://{}/{}", self.manifest.id, e))
            .collect()
    }

    /// List all SFZ URIs (`pack://<id>/...sfz`) in this pack.
    pub fn sfz_uris(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.to_ascii_lowercase().ends_with(".sfz"))
            .map(|e| format!("pack://{}/{}", self.manifest.id, e))
            .collect()
    }

    /// List all audio sample URIs (`pack://<id>/...`) in this pack.
    pub fn sample_uris(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| is_audio_extension(e))
            .map(|e| format!("pack://{}/{}", self.manifest.id, e))
            .collect()
    }
}

fn is_audio_extension(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".flac")
        || lower.ends_with(".wav")
        || lower.ends_with(".aif")
        || lower.ends_with(".aiff")
        || lower.ends_with(".ogg")
        || lower.ends_with(".mp3")
        || lower.ends_with(".m4a")
}

/// Verification summary for a `.spack` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpackVerificationReport {
    pub path: PathBuf,
    pub manifest: PackManifest,
    pub blake3: String,
    pub size_bytes: u64,
    pub has_license: bool,
    pub has_attribution: bool,
    pub sample_entries: usize,
    pub preset_entries: usize,
    pub sfz_entries: usize,
    pub stored_audio_entries: usize,
    pub compressed_audio_entries: usize,
}

/// Compute the streaming BLAKE3 hex digest of a file on disk.
pub fn compute_file_blake3(path: &Path) -> Result<(String, u64), String> {
    let mut file = File::open(path)
        .map_err(|e| format!("Failed to open '{}' for hashing: {}", path.display(), e))?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Failed to read '{}': {}", path.display(), e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((hasher.finalize().to_hex().to_string(), total))
}

/// Create a valid `.spack` archive (standard ZIP using `STORE` for audio entries)
/// containing `PACK.toml`, `LICENSE`, `ATTRIBUTION.md`, and the provided `(inner_path, bytes)` files.
pub fn write_spack_archive(
    dest: &Path,
    manifest: &PackManifest,
    license_text: &str,
    attribution_md: &str,
    files: &[(&str, &[u8])],
) -> Result<SpackVerificationReport, String> {
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            format!(
                "Failed to create parent dir for '{}': {}",
                dest.display(),
                e
            )
        })?;
    }
    let file =
        File::create(dest).map_err(|e| format!("Failed to create '{}': {}", dest.display(), e))?;
    let mut zip = zip::ZipWriter::new(file);
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

    let manifest_toml = toml::to_string_pretty(manifest).map_err(|e| e.to_string())?;
    zip.start_file("PACK.toml", stored)
        .map_err(|e| e.to_string())?;
    zip.write_all(manifest_toml.as_bytes())
        .map_err(|e| e.to_string())?;

    zip.start_file("LICENSE", stored)
        .map_err(|e| e.to_string())?;
    zip.write_all(license_text.as_bytes())
        .map_err(|e| e.to_string())?;

    zip.start_file("ATTRIBUTION.md", stored)
        .map_err(|e| e.to_string())?;
    zip.write_all(attribution_md.as_bytes())
        .map_err(|e| e.to_string())?;

    for &(inner_path, bytes) in files {
        let norm = normalize_safe_inner_path(inner_path)?;
        zip.start_file(&norm, stored).map_err(|e| e.to_string())?;
        zip.write_all(bytes).map_err(|e| e.to_string())?;
    }

    zip.finish().map_err(|e| e.to_string())?;
    verify_spack_file(dest, None)
}

/// Validate a `.spack` archive's structure, legal files (`PACK.toml`, `LICENSE`, `ATTRIBUTION.md`),
/// compression method, and optional expected BLAKE3 hash.
pub fn verify_spack_file(
    path: &Path,
    expected_blake3: Option<&str>,
) -> Result<SpackVerificationReport, String> {
    let (blake3, size_bytes) = compute_file_blake3(path)?;
    if let Some(expected) = expected_blake3 {
        if !expected.is_empty() && !blake3.eq_ignore_ascii_case(expected) {
            return Err(format!(
                "BLAKE3 mismatch for '{}': expected {}, got {}",
                path.display(),
                expected,
                blake3
            ));
        }
    }

    let file =
        File::open(path).map_err(|e| format!("Failed to open '{}': {}", path.display(), e))?;
    let mut zip = ZipArchive::new(file)
        .map_err(|e| format!("Invalid .spack ZIP '{}': {}", path.display(), e))?;

    let mut manifest_raw: Option<String> = None;
    let mut has_license = false;
    let mut has_attribution = false;
    let mut sample_entries = 0usize;
    let mut preset_entries = 0usize;
    let mut sfz_entries = 0usize;
    let mut stored_audio_entries = 0usize;
    let mut compressed_audio_entries = 0usize;

    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| format!("Failed reading ZIP entry {}: {}", i, e))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .name()
            .map_err(|e| format!("Invalid ZIP entry name {}: {}", i, e))?
            .replace('\\', "/");
        if name.eq_ignore_ascii_case("PACK.toml") {
            let mut s = String::new();
            entry
                .read_to_string(&mut s)
                .map_err(|e| format!("Failed reading PACK.toml: {}", e))?;
            manifest_raw = Some(s);
        } else if name.eq_ignore_ascii_case("LICENSE") || name.eq_ignore_ascii_case("LICENSE.txt") {
            has_license = entry.size() > 0;
        } else if name.eq_ignore_ascii_case("ATTRIBUTION.md")
            || name.eq_ignore_ascii_case("ATTRIBUTION.txt")
        {
            has_attribution = entry.size() > 0;
        } else if name.ends_with(".preset.toml") {
            preset_entries += 1;
        } else if name.to_ascii_lowercase().ends_with(".sfz") {
            sfz_entries += 1;
        } else if is_audio_extension(&name) {
            sample_entries += 1;
            if entry.compression() == zip::CompressionMethod::Stored {
                stored_audio_entries += 1;
            } else {
                compressed_audio_entries += 1;
            }
        }
    }

    let manifest_str =
        manifest_raw.ok_or_else(|| format!("Missing PACK.toml in '{}'", path.display()))?;
    let manifest: PackManifest = toml::from_str(&manifest_str)
        .map_err(|e| format!("Invalid PACK.toml in '{}': {}", path.display(), e))?;

    if !has_license {
        return Err(format!("Missing non-empty LICENSE in '{}'", path.display()));
    }
    if !has_attribution {
        return Err(format!(
            "Missing non-empty ATTRIBUTION.md in '{}'",
            path.display()
        ));
    }

    Ok(SpackVerificationReport {
        path: path.to_path_buf(),
        manifest,
        blake3,
        size_bytes,
        has_license,
        has_attribution,
        sample_entries,
        preset_entries,
        sfz_entries,
        stored_audio_entries,
        compressed_audio_entries,
    })
}

/// Return the default OS user directory for installed Summoner `.spack` packs.
pub fn default_user_packs_dir() -> PathBuf {
    if let Ok(env_dir) = std::env::var("SUMMONER_PACKS_DIR") {
        if !env_dir.trim().is_empty() {
            return PathBuf::from(env_dir);
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local_app_data).join("Summoner").join("packs");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Summoner")
                .join("packs");
        }
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.trim().is_empty() {
                return PathBuf::from(xdg).join("summoner").join("packs");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("summoner")
                .join("packs");
        }
    }
    PathBuf::from("local").join("packs")
}

/// Return the default OS user config path for `mounts.toml`.
pub fn default_user_mounts_file() -> PathBuf {
    default_user_packs_dir()
        .parent()
        .map(|p| p.join("mounts.toml"))
        .unwrap_or_else(|| PathBuf::from("local").join("mounts.toml"))
}

/// Read-only external library & `.spack` resolver (zero extraction, zero project copying).
#[derive(Debug, Default, Clone)]
pub struct LibraryResolver {
    packs: HashMap<String, MountedPack>,
    mounts: HashMap<String, PathBuf>,
}

impl LibraryResolver {
    /// Create an empty resolver with no mounts.
    pub fn new() -> Self {
        Self::default()
    }

    /// Build a resolver automatically scanning `SUMMONER_PACKS_DIR`, `./local/packs`,
    /// `./packs`, the OS user packs dir, and user `mounts.toml`.
    pub fn with_default_search_paths() -> Self {
        let mut resolver = Self::new();
        let mut dirs = Vec::new();
        if let Ok(env_dir) = std::env::var("SUMMONER_PACKS_DIR") {
            if !env_dir.trim().is_empty() {
                dirs.push(PathBuf::from(env_dir));
            }
        }
        dirs.push(PathBuf::from("local").join("packs"));
        dirs.push(PathBuf::from("packs"));
        dirs.push(default_user_packs_dir());

        for dir in dirs {
            if dir.is_dir() {
                resolver.scan_packs_dir(&dir);
            }
        }

        let mounts_cfg = UserMountsConfig::load(&default_user_mounts_file());
        for m in mounts_cfg.mounts {
            let _ = resolver.mount_external(&m.name, PathBuf::from(&m.path));
        }

        resolver
    }

    /// Build a resolver initialized with default search paths plus any per-project `library_mounts`.
    pub fn for_project(project: &ProjectConfig) -> Self {
        let mut resolver = Self::with_default_search_paths();
        for m in &project.library_mounts {
            let p = PathBuf::from(&m.path);
            let lower = m.path.to_ascii_lowercase();
            if lower.ends_with(".spack") && p.is_file() {
                let _ = resolver.mount_spack(&p);
            }
            let _ = resolver.mount_external(&m.name, p);
        }
        resolver
    }

    /// Scan `dir` for `*.spack` archives and unpacked pack directories containing `PACK.toml`.
    pub fn scan_packs_dir(&mut self, dir: &Path) -> usize {
        let mut mounted = 0usize;
        let Ok(entries) = fs::read_dir(dir) else {
            return 0;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("spack"))
            {
                if self.mount_spack(&path).is_ok() {
                    mounted += 1;
                }
            } else if path.is_dir()
                && path.join("PACK.toml").is_file()
                && self.mount_pack_dir(&path).is_ok()
            {
                mounted += 1;
            }
        }
        mounted
    }

    /// Mount a `.spack` ZIP archive by indexing its central directory only (zero extraction).
    pub fn mount_spack(&mut self, path: &Path) -> Result<PackManifest, String> {
        let file = File::open(path)
            .map_err(|e| format!("Failed to open pack '{}': {}", path.display(), e))?;
        let mut zip = ZipArchive::new(file)
            .map_err(|e| format!("Failed to read .spack ZIP '{}': {}", path.display(), e))?;

        let mut manifest_str = None;
        let mut entries = Vec::with_capacity(zip.len());
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| {
                format!(
                    "Failed to inspect entry {} in '{}': {}",
                    i,
                    path.display(),
                    e
                )
            })?;
            if entry.is_dir() {
                continue;
            }
            let norm = entry
                .name()
                .map_err(|e| format!("Invalid ZIP entry name {}: {}", i, e))?
                .replace('\\', "/");
            if norm.eq_ignore_ascii_case("PACK.toml") {
                let mut s = String::new();
                entry
                    .read_to_string(&mut s)
                    .map_err(|e| format!("Failed to read PACK.toml: {}", e))?;
                manifest_str = Some(s);
            }
            entries.push(norm);
        }

        let raw_manifest = manifest_str
            .ok_or_else(|| format!("Archive '{}' does not contain PACK.toml", path.display()))?;
        let manifest: PackManifest = toml::from_str(&raw_manifest)
            .map_err(|e| format!("Invalid PACK.toml in '{}': {}", path.display(), e))?;

        let key = manifest.id.to_ascii_lowercase();
        self.packs.insert(
            key,
            MountedPack {
                manifest: manifest.clone(),
                source: PackSource::Archive(path.to_path_buf()),
                entries,
            },
        );
        Ok(manifest)
    }

    /// Mount an unpacked pack directory containing `PACK.toml` without copying any files.
    pub fn mount_pack_dir(&mut self, dir: &Path) -> Result<PackManifest, String> {
        let manifest_path = dir.join("PACK.toml");
        let raw = fs::read_to_string(&manifest_path)
            .map_err(|e| format!("Failed to read '{}': {}", manifest_path.display(), e))?;
        let manifest: PackManifest = toml::from_str(&raw)
            .map_err(|e| format!("Invalid PACK.toml in '{}': {}", dir.display(), e))?;

        let mut entries = Vec::new();
        collect_dir_entries(dir, dir, &mut entries);

        let key = manifest.id.to_ascii_lowercase();
        self.packs.insert(
            key,
            MountedPack {
                manifest: manifest.clone(),
                source: PackSource::Directory(dir.to_path_buf()),
                entries,
            },
        );
        Ok(manifest)
    }

    /// Mount an external directory or archive under `lib://<name>/...` (zero copying).
    pub fn mount_external(&mut self, name: impl Into<String>, path: PathBuf) -> Result<(), String> {
        let name_str = name.into();
        if name_str.trim().is_empty() {
            return Err("Mount name cannot be empty".to_string());
        }
        self.mounts.insert(name_str.to_ascii_lowercase(), path);
        Ok(())
    }

    /// Return all currently mounted packs sorted by ID.
    pub fn mounted_packs(&self) -> Vec<&MountedPack> {
        let mut list: Vec<&MountedPack> = self.packs.values().collect();
        list.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
        list
    }

    /// Look up a mounted pack by ID (case-insensitive).
    pub fn get_pack(&self, pack_id: &str) -> Option<&MountedPack> {
        self.packs.get(&pack_id.to_ascii_lowercase())
    }

    /// Return all mounted external `lib://` mounts.
    pub fn external_mounts(&self) -> Vec<(String, PathBuf)> {
        let mut out: Vec<(String, PathBuf)> = self
            .mounts
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Read raw bytes from any supported URI (`pack://`, `lib://`, `<archive>#<entry>`, or file path)
    /// without extracting archives to disk.
    pub fn read_bytes(&self, uri: &str) -> Result<Vec<u8>, String> {
        match ExternalAssetRef::parse(uri)? {
            ExternalAssetRef::Pack {
                pack_id,
                inner_path,
            } => {
                let pack = self.get_pack(&pack_id).ok_or_else(|| {
                    format!(
                        "Pack '{}' is not mounted (referenced by '{}'). Install via `summon pack install {}`.",
                        pack_id, uri, pack_id
                    )
                })?;
                match &pack.source {
                    PackSource::Archive(archive_path) => {
                        read_zip_entry_bytes(archive_path, &inner_path)
                    }
                    PackSource::Directory(dir) => {
                        let target = safe_join_dir(dir, &inner_path)?;
                        fs::read(&target)
                            .map_err(|e| format!("Failed to read '{}': {}", target.display(), e))
                    }
                }
            }
            ExternalAssetRef::Mount {
                mount_name,
                rel_path,
            } => {
                let root = self
                    .mounts
                    .get(&mount_name.to_ascii_lowercase())
                    .ok_or_else(|| format!("External mount '{}' is not configured", mount_name))?;
                if root.is_file() {
                    read_zip_entry_bytes(root, &rel_path)
                } else {
                    let target = safe_join_dir(root, &rel_path)?;
                    fs::read(&target)
                        .map_err(|e| format!("Failed to read '{}': {}", target.display(), e))
                }
            }
            ExternalAssetRef::ArchiveEntry {
                archive_path,
                inner_path,
            } => read_zip_entry_bytes(&archive_path, &inner_path),
            ExternalAssetRef::FilePath(path) => {
                fs::read(&path).map_err(|e| format!("Failed to read '{}': {}", path.display(), e))
            }
        }
    }

    /// Read UTF-8 text from any supported URI.
    pub fn read_text(&self, uri: &str) -> Result<String, String> {
        let bytes = self.read_bytes(uri)?;
        String::from_utf8(bytes)
            .map_err(|e| format!("Asset '{}' is not valid UTF-8 text: {}", uri, e))
    }

    /// Decode an audio sample from any supported URI directly in memory via `symphonia`.
    pub fn decode_audio(&self, uri: &str) -> Result<DecodedAudio, String> {
        match ExternalAssetRef::parse(uri)? {
            ExternalAssetRef::FilePath(path) => decode_audio_file(&path),
            _ => {
                let bytes = self.read_bytes(uri)?;
                let ext = Path::new(uri.split('#').next_back().unwrap_or(uri))
                    .extension()
                    .and_then(|e| e.to_str());
                decode_audio_bytes(bytes, ext, uri)
            }
        }
    }

    /// Load a `DrumKitPreset` from any supported URI (`pack://...`, `lib://...`, or file path).
    pub fn load_drum_kit_preset(&self, uri: &str) -> Result<DrumKitPreset, String> {
        let text = self.read_text(uri)?;
        DrumKitPreset::parse_toml(&text)
    }

    /// Return `true` if `uri` can be resolved by this resolver right now.
    pub fn exists(&self, uri: &str) -> bool {
        match ExternalAssetRef::parse(uri) {
            Ok(ExternalAssetRef::Pack {
                pack_id,
                inner_path,
            }) => self.get_pack(&pack_id).is_some_and(|pack| {
                pack.entries
                    .iter()
                    .any(|e| e.eq_ignore_ascii_case(&inner_path))
            }),
            Ok(ExternalAssetRef::Mount {
                mount_name,
                rel_path,
            }) => self
                .mounts
                .get(&mount_name.to_ascii_lowercase())
                .is_some_and(|root| {
                    if root.is_file() {
                        read_zip_entry_bytes(root, &rel_path).is_ok()
                    } else {
                        safe_join_dir(root, &rel_path).is_ok_and(|p| p.is_file())
                    }
                }),
            Ok(ExternalAssetRef::ArchiveEntry {
                archive_path,
                inner_path,
            }) => {
                archive_path.is_file() && read_zip_entry_bytes(&archive_path, &inner_path).is_ok()
            }
            Ok(ExternalAssetRef::FilePath(path)) => path.is_file(),
            Err(_) => false,
        }
    }
}

fn safe_join_dir(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let norm = normalize_safe_inner_path(rel)?;
    let mut out = root.to_path_buf();
    for comp in Path::new(&norm).components() {
        match comp {
            Component::Normal(seg) => out.push(seg),
            Component::CurDir => {}
            _ => return Err(format!("Unsafe relative path '{}'", rel)),
        }
    }
    Ok(out)
}

fn read_zip_entry_bytes(archive_path: &Path, inner_path: &str) -> Result<Vec<u8>, String> {
    let file = File::open(archive_path)
        .map_err(|e| format!("Failed to open archive '{}': {}", archive_path.display(), e))?;
    let mut zip = ZipArchive::new(file)
        .map_err(|e| format!("Invalid ZIP archive '{}': {}", archive_path.display(), e))?;

    if let Ok(mut entry) = zip.by_name(inner_path) {
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        entry
            .read_to_end(&mut bytes)
            .map_err(|e| format!("Failed reading '{}': {}", inner_path, e))?;
        return Ok(bytes);
    }

    // Case-insensitive & backslash fallback for cross-platform safety.
    let target_lower = inner_path.to_ascii_lowercase();
    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| format!("Failed reading ZIP entry {}: {}", i, e))?;
        let name_norm = entry
            .name()
            .map_err(|e| format!("Invalid ZIP entry name {}: {}", i, e))?
            .replace('\\', "/");
        if name_norm.to_ascii_lowercase() == target_lower {
            let mut bytes = Vec::with_capacity(entry.size() as usize);
            entry
                .read_to_end(&mut bytes)
                .map_err(|e| format!("Failed reading '{}': {}", inner_path, e))?;
            return Ok(bytes);
        }
    }

    Err(format!(
        "Entry '{}' not found inside '{}'",
        inner_path,
        archive_path.display()
    ))
}

fn collect_dir_entries(root: &Path, cur: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(cur) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_dir_entries(root, &path, out);
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hound::{SampleFormat, WavSpec, WavWriter};
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    fn make_test_wav_bytes(freq_hz: f32) -> Vec<u8> {
        let mut cursor = std::io::Cursor::new(Vec::new());
        let spec = WavSpec {
            channels: 2,
            sample_rate: 48000,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        {
            let mut writer = WavWriter::new(&mut cursor, spec).unwrap();
            for i in 0..480 {
                let s =
                    ((i as f32 * freq_hz * std::f32::consts::TAU / 48000.0).sin() * 24000.0) as i16;
                writer.write_sample(s).unwrap();
                writer.write_sample(s).unwrap();
            }
            writer.finalize().unwrap();
        }
        cursor.into_inner()
    }

    fn write_test_spack(path: &Path) {
        let file = File::create(path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let stored =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

        let manifest = r#"
id = "test-drums"
name = "Test CC0 Drums"
version = "1.0.0"
license_spdx = "CC0-1.0"
authors = ["Test Author"]
attribution = "Test Author (CC0 1.0 Public Domain)"
tags = ["drums", "cc0"]
sample_count = 1
preset_count = 1
"#;
        zip.start_file("PACK.toml", stored).unwrap();
        zip.write_all(manifest.as_bytes()).unwrap();

        zip.start_file("LICENSE", stored).unwrap();
        zip.write_all(b"CC0 1.0 Universal Public Domain Dedication\n")
            .unwrap();

        zip.start_file("ATTRIBUTION.md", stored).unwrap();
        zip.write_all(b"# Attribution\nTest CC0 Drums by Test Author.\n")
            .unwrap();

        let preset = r#"
[meta]
name = "Test Kit"
samples_base_dir = "pack://test-drums/samples"

[[pads]]
name = "Kick"
midi_note = 36
gain = 1.0
[[pads.samples]]
sample_path = "kick.wav"
"#;
        zip.start_file("presets/test_kit.preset.toml", stored)
            .unwrap();
        zip.write_all(preset.as_bytes()).unwrap();

        let wav = make_test_wav_bytes(110.0);
        zip.start_file("samples/kick.wav", stored).unwrap();
        zip.write_all(&wav).unwrap();

        zip.finish().unwrap();
    }

    #[test]
    fn test_spack_mount_verify_and_zero_extraction_decode() {
        let temp_dir = std::env::temp_dir().join("summoner_test_spack_lib");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let spack_path = temp_dir.join("test-drums-1.0.0.spack");
        write_test_spack(&spack_path);

        // Verify archive structure, license, attribution, and blake3 hash
        let report = verify_spack_file(&spack_path, None).expect("verify spack");
        assert_eq!(report.manifest.id, "test-drums");
        assert!(report.has_license);
        assert!(report.has_attribution);
        assert_eq!(report.sample_entries, 1);
        assert_eq!(report.stored_audio_entries, 1);
        assert_eq!(report.compressed_audio_entries, 0);
        verify_spack_file(&spack_path, Some(&report.blake3)).expect("hash match");

        // Mount into LibraryResolver and decode directly from ZIP without extracting
        let mut resolver = LibraryResolver::new();
        resolver.scan_packs_dir(&temp_dir);
        assert_eq!(resolver.mounted_packs().len(), 1);
        assert!(resolver.exists("pack://test-drums/samples/kick.wav"));

        let decoded = resolver
            .decode_audio("pack://test-drums/samples/kick.wav")
            .expect("decode from pack://");
        assert_eq!(decoded.sample_rate, 48000);
        assert_eq!(decoded.channels, 2);
        assert_eq!(decoded.total_frames, 480);

        // Also test direct `<archive>.spack#<entry>` URI and `lib://` mount
        let direct_uri = format!("{}#samples/kick.wav", spack_path.display());
        let decoded2 = resolver
            .decode_audio(&direct_uri)
            .expect("decode from .spack#");
        assert_eq!(decoded2.total_frames, 480);

        resolver
            .mount_external("ext_drums", spack_path.clone())
            .unwrap();
        let decoded3 = resolver
            .decode_audio("lib://ext_drums/samples/kick.wav")
            .expect("decode from lib://");
        assert_eq!(decoded3.total_frames, 480);

        // Load drum kit preset directly from pack:// and resolve relative sample URI
        let kit = resolver
            .load_drum_kit_preset("pack://test-drums/presets/test_kit.preset.toml")
            .expect("load preset");
        assert_eq!(kit.pads.len(), 1);
        let sample_uri = ExternalAssetRef::resolve_relative(
            &kit.meta.samples_base_dir,
            &kit.pads[0].samples[0].sample_path,
        )
        .unwrap();
        assert_eq!(sample_uri, "pack://test-drums/samples/kick.wav");

        // Ensure path traversal is rejected
        assert!(ExternalAssetRef::parse("pack://test-drums/../../etc/passwd").is_err());

        // Confirm zero extra files were extracted into temp_dir
        let files_in_dir: Vec<_> = fs::read_dir(&temp_dir).unwrap().flatten().collect();
        assert_eq!(files_in_dir.len(), 1);

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
