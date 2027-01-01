// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Headless preset catalog, multi-tag filtering, persistent favorites store,
//! and A/B device-chain comparison state.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use summoner_project::schema::{NodeConfig, ProjectConfig};

/// Curated multi-tag filter chips displayed in the Devices preset browser.
pub const BROWSER_FILTER_TAGS: &[&str] = &[
    "acoustic",
    "synth",
    "microtonal",
    "warm",
    "bright",
    "dark",
    "keys",
    "strings",
    "brass",
    "woodwinds",
    "plucked",
    "percussive",
    "ethereal",
    "pack",
];

/// A browsable instrument/synth/pack preset entry.
#[derive(Debug, Clone, PartialEq)]
pub struct PresetEntry {
    pub id: String,
    pub name: String,
    pub device_kind: String,
    pub family: String,
    pub tags: Vec<String>,
    pub params: HashMap<String, f32>,
    pub tuning_edo: Option<u32>,
    pub pack_uri: Option<String>,
}

fn entry(
    id: &str,
    name: &str,
    device_kind: &str,
    family: &str,
    tags: &[&str],
    params: &[(&str, f32)],
    tuning_edo: Option<u32>,
) -> PresetEntry {
    PresetEntry {
        id: id.to_string(),
        name: name.to_string(),
        device_kind: device_kind.to_string(),
        family: family.to_string(),
        tags: tags.iter().map(|s| s.to_string()).collect(),
        params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        tuning_edo,
        pack_uri: None,
    }
}

/// 18 curated presets spanning Summoner's acoustic physical models, microtonal tunings, and synths.
pub fn builtin_presets() -> Vec<PresetEntry> {
    vec![
        entry(
            "builtin:grand_steinway_d",
            "Concert Grand — Steinway D (Player)",
            "ConcertGrandPiano",
            "keys",
            &["acoustic", "keys", "warm"],
            &[
                ("profile", 0.0),
                ("sympathetic_resonance", 0.55),
                ("damper_resonance", 0.35),
                ("duplex_mix", 0.35),
                ("mic_perspective", 0.0),
                ("gain", 1.0),
            ],
            None,
        ),
        entry(
            "builtin:grand_audience_hall",
            "Concert Grand — Audience Hall",
            "ConcertGrandPiano",
            "keys",
            &["acoustic", "keys", "warm", "ethereal"],
            &[
                ("profile", 1.0),
                ("sustain_pedal", 0.65),
                ("sympathetic_resonance", 0.80),
                ("damper_resonance", 0.55),
                ("mic_perspective", 0.90),
                ("gain", 1.0),
            ],
            None,
        ),
        entry(
            "builtin:violin_cantabile",
            "Solo Violin — Cantabile",
            "Violin",
            "strings",
            &["acoustic", "strings", "warm"],
            &[
                ("bow_force", 0.58),
                ("bow_position", 0.14),
                ("vibrato_depth", 0.35),
                ("legato_ms", 45.0),
            ],
            None,
        ),
        entry(
            "builtin:cello_pizzicato",
            "Solo Cello — Pizzicato",
            "Cello",
            "strings",
            &["acoustic", "strings", "dark", "percussive"],
            &[("articulation", 3.0), ("bow_force", 0.35), ("gain", 1.0)],
            None,
        ),
        entry(
            "builtin:french_horn_noble",
            "French Horn — Noble Open",
            "FrenchHorn",
            "brass",
            &["acoustic", "brass", "warm"],
            &[
                ("lip_tension", 0.52),
                ("breath_pressure", 0.65),
                ("bell_angle", 0.25),
            ],
            None,
        ),
        entry(
            "builtin:trumpet_harmon",
            "Jazz Trumpet — Harmon Mute",
            "Trumpet",
            "brass",
            &["acoustic", "brass", "bright"],
            &[
                ("mute", 2.0),
                ("bell_brightness", 0.72),
                ("gesture", 1.0),
                ("bell_angle", 0.15),
            ],
            None,
        ),
        entry(
            "builtin:flute_airy",
            "Concert Flute — Airy Breathy",
            "Flute",
            "woodwinds",
            &["acoustic", "woodwinds", "bright", "ethereal"],
            &[
                ("blowing_pressure", 0.62),
                ("breath_noise", 0.22),
                ("breath_tilt", 0.55),
                ("overblow", 0.0),
            ],
            None,
        ),
        entry(
            "builtin:shakuhachi_bamboo",
            "Shakuhachi — Deep Bamboo",
            "Shakuhachi",
            "woodwinds",
            &["acoustic", "woodwinds", "dark", "ethereal"],
            &[
                ("breath_noise", 0.28),
                ("jet_distance_mm", 4.6),
                ("profile", 1.0),
            ],
            None,
        ),
        entry(
            "builtin:clarinet_chalumeau",
            "Clarinet — Warm Chalumeau",
            "Clarinet",
            "woodwinds",
            &["acoustic", "woodwinds", "warm", "dark"],
            &[
                ("pressure", 0.58),
                ("reed_stiffness", 0.45),
                ("subtone", 0.50),
            ],
            None,
        ),
        entry(
            "builtin:pipe_organ_cathedral",
            "Cathedral Pipe Organ — Full Principal",
            "PipeOrgan",
            "keys",
            &["acoustic", "keys", "warm", "bright"],
            &[
                ("cutup_ratio", 0.26),
                ("chiff_duration_ms", 28.0),
                ("chest_width", 0.85),
                ("tremulant_depth", 0.08),
            ],
            None,
        ),
        entry(
            "builtin:classical_guitar_nylon",
            "Classical Guitar — Nylon Warm",
            "ClassicalGuitar",
            "plucked",
            &["acoustic", "plucked", "warm"],
            &[
                ("pluck_position", 0.24),
                ("soundboard_mix", 0.72),
                ("gain", 0.95),
            ],
            None,
        ),
        entry(
            "builtin:concert_harp",
            "Concert Harp — Shimmering Arpeggio",
            "ConcertHarp",
            "plucked",
            &["acoustic", "plucked", "bright", "ethereal"],
            &[("pluck_position", 0.20), ("soundboard_mix", 0.85)],
            None,
        ),
        entry(
            "builtin:marimba_rosewood",
            "Rosewood Marimba — Soft Mallet",
            "Marimba",
            "percussive",
            &["acoustic", "percussive", "warm"],
            &[
                ("profile", 0.0),
                ("mallet_hardness", 0.32),
                ("tube_mix", 0.75),
            ],
            None,
        ),
        entry(
            "builtin:harp_19edo",
            "19-EDO Microtonal Harp",
            "ConcertHarp",
            "plucked",
            &["acoustic", "plucked", "microtonal", "ethereal"],
            &[("pluck_position", 0.18), ("soundboard_mix", 0.80)],
            Some(19),
        ),
        entry(
            "builtin:grand_31edo",
            "31-EDO Just Grand Piano",
            "ConcertGrandPiano",
            "keys",
            &["acoustic", "keys", "microtonal", "warm"],
            &[
                ("profile", 4.0),
                ("una_corda_pedal", 0.45),
                ("sympathetic_resonance", 0.75),
                ("mic_perspective", 0.35),
            ],
            Some(31),
        ),
        entry(
            "builtin:aether_lush_pad",
            "Aether Synth — Lush Ethereal Pad",
            "AetherSynth",
            "synth",
            &["synth", "warm", "ethereal"],
            &[("gain", 0.75)],
            None,
        ),
        entry(
            "builtin:cyberpunk_sub",
            "Cyberpunk Sub Bass — Dark Punch",
            "CyberpunkSubSynth",
            "synth",
            &["synth", "dark"],
            &[("gain", 0.80)],
            None,
        ),
        entry(
            "builtin:glitch_perc_kit",
            "Glitch Percussion — Crisp IDM",
            "GlitchPercussionSynth",
            "percussive",
            &["synth", "percussive", "bright"],
            &[("gain", 0.80)],
            None,
        ),
    ]
}

fn infer_pack_tags(pack_id: &str, leaf: &str) -> Vec<String> {
    let hay = format!("{pack_id} {leaf}").to_lowercase();
    let mut tags = vec!["pack".to_string(), pack_id.to_lowercase()];
    if hay.contains("drum") || hay.contains("perc") || hay.contains("kit") {
        tags.push("percussive".to_string());
    }
    if hay.contains("piano") || hay.contains("keys") || hay.contains("organ") {
        tags.push("keys".to_string());
        tags.push("acoustic".to_string());
    }
    if hay.contains("string") || hay.contains("violin") || hay.contains("cello") {
        tags.push("strings".to_string());
        tags.push("acoustic".to_string());
    }
    if hay.contains("brass") || hay.contains("horn") || hay.contains("trumpet") {
        tags.push("brass".to_string());
        tags.push("acoustic".to_string());
    }
    if hay.contains("flute") || hay.contains("reed") || hay.contains("wind") {
        tags.push("woodwinds".to_string());
        tags.push("acoustic".to_string());
    }
    if hay.contains("guitar") || hay.contains("harp") || hay.contains("pluck") {
        tags.push("plucked".to_string());
        tags.push("acoustic".to_string());
    }
    tags
}

/// Build the combined index of built-in presets and mounted `.spack` presets/SFZ instruments.
pub fn build_preset_index(project: &ProjectConfig) -> Vec<PresetEntry> {
    let mut out = builtin_presets();
    for pack in crate::session_assets::list_project_pack_summaries(project) {
        for uri in pack.preset_uris.iter().chain(pack.sfz_uris.iter()) {
            let leaf = uri.rsplit('/').next().unwrap_or(uri.as_str());
            let clean_name = leaf
                .strip_suffix(".preset.toml")
                .or_else(|| leaf.strip_suffix(".sfz"))
                .unwrap_or(leaf)
                .replace('_', " ");
            out.push(PresetEntry {
                id: uri.clone(),
                name: clean_name,
                device_kind: if uri.ends_with(".sfz") {
                    "SFZ".to_string()
                } else {
                    "PackPreset".to_string()
                },
                family: "pack".to_string(),
                tags: infer_pack_tags(&pack.id, leaf),
                params: HashMap::new(),
                tuning_edo: None,
                pack_uri: Some(uri.clone()),
            });
        }
    }
    out
}

/// Search/filter query for the Preset Browser.
#[derive(Debug, Clone, Default)]
pub struct PresetFilterQuery {
    pub search: String,
    pub required_tags: Vec<String>,
    pub favorites_only: bool,
}

impl PresetFilterQuery {
    pub fn is_active(&self) -> bool {
        !self.search.trim().is_empty() || !self.required_tags.is_empty() || self.favorites_only
    }

    pub fn toggle_tag(&mut self, tag: &str) {
        let lower = tag.to_lowercase();
        if let Some(pos) = self
            .required_tags
            .iter()
            .position(|t| t.eq_ignore_ascii_case(&lower))
        {
            self.required_tags.remove(pos);
        } else {
            self.required_tags.push(lower);
        }
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.required_tags
            .iter()
            .any(|t| t.eq_ignore_ascii_case(tag))
    }

    pub fn clear(&mut self) {
        self.search.clear();
        self.required_tags.clear();
        self.favorites_only = false;
    }
}

/// Filter presets by favorites, AND-matched tags, and case-insensitive substring search.
pub fn filter_presets<'a>(
    entries: &'a [PresetEntry],
    query: &PresetFilterQuery,
    favorites: &BTreeSet<String>,
) -> Vec<&'a PresetEntry> {
    let needle = query.search.trim().to_lowercase();
    entries
        .iter()
        .filter(|e| {
            if query.favorites_only && !favorites.contains(&e.id) {
                return false;
            }
            for req in &query.required_tags {
                let matches_tag = e.family.eq_ignore_ascii_case(req)
                    || e.tags.iter().any(|t| t.eq_ignore_ascii_case(req));
                if !matches_tag {
                    return false;
                }
            }
            if !needle.is_empty() {
                let in_name = e.name.to_lowercase().contains(&needle);
                let in_kind = e.device_kind.to_lowercase().contains(&needle);
                let in_fam = e.family.to_lowercase().contains(&needle);
                let in_tags = e.tags.iter().any(|t| t.to_lowercase().contains(&needle));
                let in_uri = e
                    .pack_uri
                    .as_deref()
                    .is_some_and(|u| u.to_lowercase().contains(&needle));
                if !(in_name || in_kind || in_fam || in_tags || in_uri) {
                    return false;
                }
            }
            true
        })
        .collect()
}

/// Persistent TOML-backed store of favorite preset IDs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PresetFavoritesStore {
    pub favorite_ids: BTreeSet<String>,
}

impl PresetFavoritesStore {
    pub fn default_path() -> PathBuf {
        if let Ok(override_path) = std::env::var("SUMMONER_PRESETS_FAVORITES") {
            let trimmed = override_path.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed);
            }
        }
        if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
            return PathBuf::from(home)
                .join(".summoner")
                .join("preset_favorites.toml");
        }
        PathBuf::from("local").join("preset_favorites.toml")
    }

    pub fn load_from_path(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut favorite_ids = BTreeSet::new();
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('#') || trimmed.is_empty() || trimmed.starts_with("favorite_ids")
            {
                continue;
            }
            if let Some(s) = trimmed
                .trim_end_matches(',')
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
            {
                let unescaped = s.replace("\\\"", "\"").replace("\\\\", "\\");
                if !unescaped.is_empty() {
                    favorite_ids.insert(unescaped);
                }
            }
        }
        // Also support single-line TOML array: favorite_ids = ["a", "b"]
        if favorite_ids.is_empty() {
            if let Some(rest) = raw
                .lines()
                .find_map(|l| l.trim().strip_prefix("favorite_ids"))
            {
                if let Some(inner) = rest
                    .split_once('[')
                    .and_then(|(_, r)| r.rsplit_once(']'))
                    .map(|(mid, _)| mid)
                {
                    for part in inner.split(',') {
                        let t = part.trim();
                        if let Some(s) = t.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                            let unescaped = s.replace("\\\"", "\"").replace("\\\\", "\\");
                            if !unescaped.is_empty() {
                                favorite_ids.insert(unescaped);
                            }
                        }
                    }
                }
            }
        }
        Self { favorite_ids }
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        let mut encoded = String::from("favorite_ids = [\n");
        for id in &self.favorite_ids {
            let esc = id.replace('\\', "\\\\").replace('"', "\\\"");
            encoded.push_str(&format!("  \"{esc}\",\n"));
        }
        encoded.push_str("]\n");
        fs::write(path, encoded).map_err(|e| e.to_string())
    }

    pub fn toggle(&mut self, id: &str) -> bool {
        if self.favorite_ids.contains(id) {
            self.favorite_ids.remove(id);
            false
        } else {
            self.favorite_ids.insert(id.to_string());
            true
        }
    }

    pub fn is_favorite(&self, id: &str) -> bool {
        self.favorite_ids.contains(id)
    }
}

/// Active slot in the Devices rack A/B chain comparison toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AbSlot {
    #[default]
    A,
    B,
}

/// Ephemeral two-slot A/B device chain comparator for instant auditioning.
#[derive(Debug, Clone, Default)]
pub struct ChainAbCompare {
    pub slot_a: Option<Vec<NodeConfig>>,
    pub slot_b: Option<Vec<NodeConfig>>,
    pub active: AbSlot,
}

impl ChainAbCompare {
    pub fn ensure_a_captured(&mut self, current: &[NodeConfig]) {
        if self.slot_a.is_none() {
            self.slot_a = Some(current.to_vec());
        }
    }

    pub fn copy_active_to_other(&mut self, current: &[NodeConfig]) {
        self.slot_a = Some(current.to_vec());
        self.slot_b = Some(current.to_vec());
    }

    /// Save `current` into the active slot, flip A <-> B, and return the newly active slot's nodes.
    pub fn toggle(&mut self, current: &[NodeConfig]) -> Option<Vec<NodeConfig>> {
        match self.active {
            AbSlot::A => {
                self.slot_a = Some(current.to_vec());
                if self.slot_b.is_none() {
                    self.slot_b = Some(current.to_vec());
                }
                self.active = AbSlot::B;
                self.slot_b.clone()
            }
            AbSlot::B => {
                self.slot_b = Some(current.to_vec());
                if self.slot_a.is_none() {
                    self.slot_a = Some(current.to_vec());
                }
                self.active = AbSlot::A;
                self.slot_a.clone()
            }
        }
    }
}
