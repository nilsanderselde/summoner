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

//! Declarative session configuration schema for `.toml` project files.

pub mod automation;
pub use automation::*;

pub mod tracks;
use serde::{Deserialize, Serialize};
pub use tracks::*;
use tracks::{default_gain, default_scale_type, default_true};

/// Root project session definition.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectConfig {
    #[serde(default = "default_schema_version")]
    pub version: String,
    pub name: String,
    #[serde(default)]
    pub tuning_file: Option<String>,
    pub transport: TransportConfig,
    #[serde(default)]
    pub tracks: Vec<TrackConfig>,
    #[serde(default)]
    pub assets: Vec<AssetConfig>,
    #[serde(default)]
    pub automation_lanes: Vec<AutomationLaneConfig>,
    #[serde(default)]
    pub midi_mappings: Vec<MidiMappingConfig>,
    #[serde(default)]
    pub markers: Vec<MarkerConfig>,
    #[serde(default)]
    pub loop_start_beat: f64,
    #[serde(default = "default_loop_end")]
    pub loop_end_beat: f64,
    #[serde(default)]
    pub loop_enabled: bool,
    #[serde(default)]
    pub punch_in_beat: Option<f64>,
    #[serde(default)]
    pub punch_out_beat: Option<f64>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub loop_record_comp: bool,
    #[serde(default)]
    pub locator_a_beat: Option<f64>,
    #[serde(default)]
    pub locator_b_beat: Option<f64>,
    #[serde(default)]
    pub meta: Option<ProjectMetadata>,
    #[serde(default)]
    pub scripts: Vec<LuaScriptConfig>,
    #[serde(default)]
    pub lua_state: Option<String>,
    #[serde(default)]
    pub sidechain_routes: Vec<SidechainRouteConfig>,
    #[serde(default)]
    pub reference_track_id: Option<u64>,
    #[serde(default)]
    pub reference_ab_active: bool,
    #[serde(default)]
    pub k_system_scale: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub library_mounts: Vec<crate::library::LibraryMountConfig>,
    /// Optional master bus insert DSP chain processed after summing all tracks (zero-alloc).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub master_nodes: Vec<NodeConfig>,
    /// Declarative multi-target macro knob bindings (fans out `macro.<name>` lanes deterministically).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub macro_bindings: Vec<MacroBindingConfig>,
    /// Continuous control-rate cross-track modulation links (zero-alloc envelope follower / LFO routing).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modulation_links: Vec<ModulationLinkConfig>,
}

/// Signal extraction mode for a [`ModulationLinkConfig`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ModulationLinkMode {
    /// Smoothed RMS/peak envelope follower mapped from `0.0..=1.0` to `min..=max`.
    #[default]
    EnvelopeFollower,
    /// Mean signed block value mapped from `-1.0..=1.0` to `min..=max` (ideal for `OscLFO` tracks).
    BipolarAudio,
    /// Mean positive half-wave block value mapped from `0.0..=1.0` to `min..=max`.
    UnipolarPositive,
}

/// Declarative cross-track modulation link (source track envelope/LFO -> dest node `SetParam`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModulationLinkConfig {
    pub source_track_id: u64,
    pub dest_track_id: u64,
    #[serde(default)]
    pub dest_node_idx: Option<usize>,
    pub param_id: String,
    pub min: f32,
    pub max: f32,
    #[serde(default = "default_mod_attack_ms")]
    pub attack_ms: f32,
    #[serde(default = "default_mod_release_ms")]
    pub release_ms: f32,
    #[serde(default = "default_gain")]
    pub depth: f32,
    #[serde(default)]
    pub inverted: bool,
    #[serde(default)]
    pub mode: ModulationLinkMode,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_mod_attack_ms() -> f32 {
    5.0
}

fn default_mod_release_ms() -> f32 {
    80.0
}

/// Single destination parameter driven by a [`MacroBindingConfig`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MacroTargetConfig {
    pub track_id: u64,
    #[serde(default)]
    pub node_idx: Option<usize>,
    pub param_id: String,
    pub min: f32,
    pub max: f32,
    #[serde(default)]
    pub inverted: bool,
}

/// Named macro knob that fans a normalized `0.0..=1.0` value out to multiple track/node parameters.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MacroBindingConfig {
    pub name: String,
    #[serde(default)]
    pub value: f32,
    #[serde(default)]
    pub targets: Vec<MacroTargetConfig>,
}

/// Solo listening mode for a mixer channel (MIX-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SoloMode {
    #[default]
    SoloInPlace,
    Pfl,
    Afl,
}

/// Deterministic sequencer voice-allocation policy for a track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VoiceMode {
    /// Overlapping notes play independently (default).
    #[default]
    Poly,
    /// Overlapping notes choke the preceding note immediately before retriggering.
    Mono,
    /// Overlapping notes retune the active voice via `SetParam(id=0)` without retriggering envelopes.
    Legato,
}

impl SoloMode {
    /// Short badge label for channel strips.
    pub fn label(self) -> &'static str {
        match self {
            Self::SoloInPlace => "SIP",
            Self::Pfl => "PFL",
            Self::Afl => "AFL",
        }
    }

    /// Cycle through Solo-in-Place, PFL, and AFL modes.
    pub fn next(self) -> Self {
        match self {
            Self::SoloInPlace => Self::Pfl,
            Self::Pfl => Self::Afl,
            Self::Afl => Self::SoloInPlace,
        }
    }
}

fn default_sc_threshold() -> f32 {
    -18.0
}

fn default_sc_ratio() -> f32 {
    4.0
}

fn default_sc_attack() -> f32 {
    5.0
}

fn default_sc_release() -> f32 {
    120.0
}

pub(super) fn default_stereo_width() -> f32 {
    1.0
}

/// Declarative sidechain route between tracks/devices (MIX-2).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SidechainRouteConfig {
    pub source_track_id: u64,
    pub dest_track_id: u64,
    #[serde(default)]
    pub dest_node_idx: Option<usize>,
    #[serde(default = "default_gain")]
    pub send_gain: f32,
    #[serde(default)]
    pub is_pre_fader: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub hpf_hz: f32,
    #[serde(default)]
    pub lpf_hz: f32,
    #[serde(default = "default_sc_threshold")]
    pub threshold_db: f32,
    #[serde(default = "default_sc_ratio")]
    pub ratio: f32,
    #[serde(default = "default_sc_attack")]
    pub attack_ms: f32,
    #[serde(default = "default_sc_release")]
    pub release_ms: f32,
    /// When `true`, routes the source track audio into the destination track's auxiliary input
    /// channel (`in[1]`, e.g. external carrier for `VocoderNode`) instead of ducking gain.
    #[serde(default)]
    pub route_to_aux_input: bool,
}

impl Default for SidechainRouteConfig {
    fn default() -> Self {
        Self {
            source_track_id: 1,
            dest_track_id: 2,
            dest_node_idx: None,
            send_gain: 1.0,
            is_pre_fader: false,
            enabled: true,
            hpf_hz: 80.0,
            lpf_hz: 16000.0,
            threshold_db: -18.0,
            ratio: 4.0,
            attack_ms: 5.0,
            release_ms: 120.0,
            route_to_aux_input: false,
        }
    }
}

/// Step 869: Persistent Lua script configuration stored in project TOML.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct LuaScriptConfig {
    pub name: String,
    pub script: String,
    #[serde(default)]
    pub bound_cc: Option<u8>,
    #[serde(default)]
    pub bound_lane: Option<String>,
    #[serde(default)]
    pub sandbox_fs: bool,
}

/// Step 838: Project tags/genre/BPM/key stored in project TOML [meta] section.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ProjectMetadata {
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub bpm: Option<f64>,
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

fn default_schema_version() -> String {
    "1.0".to_string()
}

fn is_false(v: &bool) -> bool {
    !*v
}

fn default_loop_end() -> f64 {
    16.0
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            version: "1.0".to_string(),
            name: "New Project".to_string(),
            tuning_file: None,
            transport: TransportConfig::default(),
            tracks: Vec::new(),
            assets: Vec::new(),
            automation_lanes: Vec::new(),
            midi_mappings: Vec::new(),
            markers: Vec::new(),
            loop_start_beat: 0.0,
            loop_end_beat: 16.0,
            loop_enabled: false,
            punch_in_beat: None,
            punch_out_beat: None,
            loop_record_comp: false,
            locator_a_beat: None,
            locator_b_beat: None,
            meta: None,
            scripts: Vec::new(),
            lua_state: None,
            sidechain_routes: Vec::new(),
            reference_track_id: None,
            reference_ab_active: false,
            k_system_scale: None,
            library_mounts: Vec::new(),
            master_nodes: Vec::new(),
            macro_bindings: Vec::new(),
            modulation_links: Vec::new(),
        }
    }
}

impl ProjectConfig {
    /// Migrate or parse legacy project TOML into the current schema version (1.1.0).
    pub fn migrate_schema(raw_toml: &str) -> Result<Self, String> {
        match toml::from_str::<ProjectConfig>(raw_toml) {
            Ok(mut proj) => {
                if proj.version == "1.0" {
                    proj.version = "1.1.0".to_string();
                }
                Ok(proj)
            }
            Err(_) => {
                let mut val: toml::Value = toml::from_str(raw_toml).map_err(|e| e.to_string())?;
                if let Some(table) = val.as_table_mut() {
                    table.insert(
                        "version".to_string(),
                        toml::Value::String("1.1.0".to_string()),
                    );
                    if let Some(tracks) = table.get_mut("tracks").and_then(|t| t.as_array_mut()) {
                        for track in tracks {
                            if let Some(t_table) = track.as_table_mut() {
                                if !t_table.contains_key("audio_clips") {
                                    t_table.insert(
                                        "audio_clips".to_string(),
                                        toml::Value::Array(Vec::new()),
                                    );
                                }
                                if !t_table.contains_key("arranger_lanes") {
                                    t_table.insert(
                                        "arranger_lanes".to_string(),
                                        toml::Value::Array(Vec::new()),
                                    );
                                }
                            }
                        }
                    }
                }
                val.try_into().map_err(|e: toml::de::Error| e.to_string())
            }
        }
    }

    /// Record a parameter automation point onto `track_id` / `param_id` according to the track's `AutomationMode`.
    /// Returns `true` if a point was written, or `false` if the track is missing or in `Read`/`Off` mode.
    pub fn record_automation_point(
        &mut self,
        track_id: u64,
        param_id: &str,
        frame: u64,
        value: f32,
    ) -> bool {
        let (parsed_node, clean_param) = AutomationLaneConfig::parse_node_param_prefix(param_id);
        self.record_node_automation_point(track_id, parsed_node, clean_param, frame, value)
    }

    /// Record a parameter automation point targeting an optional DSP node (`node_idx`) on `track_id`.
    /// Returns `true` if a point was written, or `false` if the track is missing or in `Read`/`Off` mode.
    pub fn record_node_automation_point(
        &mut self,
        track_id: u64,
        node_idx: Option<usize>,
        param_id: &str,
        frame: u64,
        value: f32,
    ) -> bool {
        let Some(mode) = self
            .tracks
            .iter()
            .find(|t| t.id == track_id)
            .map(|t| t.automation_mode)
        else {
            return false;
        };

        match mode {
            AutomationMode::Read | AutomationMode::Off => return false,
            AutomationMode::Touch
            | AutomationMode::Latch
            | AutomationMode::Write
            | AutomationMode::Trim => {}
        }

        let (parsed_node, clean_param) = AutomationLaneConfig::parse_node_param_prefix(param_id);
        let effective_node = node_idx.or(parsed_node);

        let lane_idx = self
            .automation_lanes
            .iter()
            .position(|l| l.matches_target(track_id, effective_node, clean_param))
            .unwrap_or_else(|| {
                self.automation_lanes.push(AutomationLaneConfig {
                    param_id: clean_param.to_string(),
                    track_id,
                    node_idx: effective_node,
                    events: Vec::new(),
                });
                self.automation_lanes.len() - 1
            });

        let sample_rate = self.transport.sample_rate;
        let bpm = self.transport.bpm;
        let lane = &mut self.automation_lanes[lane_idx];
        lane.events
            .sort_by_key(|e| e.resolved_frame(sample_rate, bpm));

        let recorded_value = if mode == AutomationMode::Trim {
            evaluate_automation_lane_at_frame_with_transport(lane, frame, sample_rate, bpm)
                .unwrap_or(0.0)
                + value
        } else {
            value
        };

        if let Some(existing) = lane
            .events
            .iter_mut()
            .find(|e| e.resolved_frame(sample_rate, bpm) == frame)
        {
            existing.value = recorded_value;
        } else {
            let pos = lane
                .events
                .partition_point(|e| e.resolved_frame(sample_rate, bpm) < frame);
            lane.events
                .insert(pos, AutomationEventConfig::at_frame(frame, recorded_value));
        }

        true
    }

    /// Simplify redundant nearly-collinear breakpoints on the specified automation lane using
    /// Ramer-Douglas-Peucker thinning with vertical tolerance `epsilon`.
    /// Returns the number of events removed.
    pub fn thin_automation_lane(&mut self, track_id: u64, param_id: &str, epsilon: f32) -> usize {
        let sample_rate = self.transport.sample_rate;
        let bpm = self.transport.bpm;
        let Some(lane) = self
            .automation_lanes
            .iter_mut()
            .find(|l| l.matches_target(track_id, None, param_id))
        else {
            return 0;
        };

        if lane.events.len() <= 2 {
            return 0;
        }

        lane.events
            .sort_by_key(|e| e.resolved_frame(sample_rate, bpm));
        let resolved: Vec<AutomationEventConfig> = lane
            .events
            .iter()
            .map(|e| {
                let mut c = *e;
                c.frame = e.resolved_frame(sample_rate, bpm);
                c
            })
            .collect();
        let original_len = lane.events.len();
        let eps = epsilon.max(0.0) as f64;
        let mut keep = vec![false; original_len];
        keep[0] = true;
        keep[original_len - 1] = true;
        rdp_mark_kept(&resolved, 0, original_len - 1, eps, &mut keep);

        let mut idx = 0usize;
        lane.events.retain(|_| {
            let k = keep[idx];
            idx += 1;
            k
        });
        original_len - lane.events.len()
    }

    /// Return the next unused numeric track ID (`max + 1`).
    pub fn next_track_id(&self) -> u64 {
        self.tracks.iter().map(|t| t.id).max().unwrap_or(0) + 1
    }

    /// Create and append a subgroup bus track (`MIX-1`), returning its assigned track ID.
    pub fn create_bus_track(&mut self, name: &str) -> u64 {
        let id = self.next_track_id();
        self.tracks.push(TrackConfig {
            id,
            name: name.to_string(),
            is_bus_track: true,
            solo_safe: true,
            ..Default::default()
        });
        id
    }

    /// Create and append an FX return track (`MIX-1`), returning its assigned track ID.
    pub fn create_return_track(&mut self, name: &str) -> u64 {
        let id = self.next_track_id();
        self.tracks.push(TrackConfig {
            id,
            name: name.to_string(),
            is_return_track: true,
            solo_safe: true,
            ..Default::default()
        });
        id
    }

    /// Create a folder stack track (`HUM-4`) and attach the specified child tracks to it.
    pub fn create_folder_stack(&mut self, name: &str, child_track_ids: &[u64]) -> u64 {
        let folder_id = self.next_track_id();
        for tr in &mut self.tracks {
            if child_track_ids.contains(&tr.id) {
                tr.parent_folder_id = Some(folder_id);
            }
        }
        self.tracks.push(TrackConfig {
            id: folder_id,
            name: name.to_string(),
            is_folder_track: true,
            ..Default::default()
        });
        folder_id
    }

    /// Create a VCA master fader track (`MIX-4`) controlling `target_track_ids`.
    pub fn create_vca_track(&mut self, name: &str, target_track_ids: &[u64]) -> u64 {
        let id = self.next_track_id();
        self.tracks.push(TrackConfig {
            id,
            name: name.to_string(),
            is_vca: true,
            vca_target_ids: target_track_ids.to_vec(),
            ..Default::default()
        });
        id
    }

    /// Add or update an auxiliary send on `source_track_id` targeting `target_return_id` (`MIX-1`).
    pub fn add_track_send(
        &mut self,
        source_track_id: u64,
        target_return_id: u64,
        amount: f32,
        is_pre_fader: bool,
    ) -> bool {
        let Some(track) = self.tracks.iter_mut().find(|t| t.id == source_track_id) else {
            return false;
        };
        if let Some(existing) = track
            .sends
            .iter_mut()
            .find(|s| s.target_track_id == target_return_id)
        {
            existing.amount = amount;
            existing.is_pre_fader = is_pre_fader;
            existing.muted = false;
        } else {
            track.sends.push(TrackSendConfig {
                target_track_id: target_return_id,
                amount,
                is_pre_fader,
                muted: false,
            });
        }
        true
    }

    /// Insert or update a sidechain routing connection (`MIX-2`).
    pub fn upsert_sidechain_route(&mut self, route: SidechainRouteConfig) {
        if let Some(existing) = self.sidechain_routes.iter_mut().find(|r| {
            r.source_track_id == route.source_track_id
                && r.dest_track_id == route.dest_track_id
                && r.dest_node_idx == route.dest_node_idx
        }) {
            *existing = route;
        } else {
            self.sidechain_routes.push(route);
        }
    }

    /// Filter visible track IDs by folder collapse state (empty query) or search text (`HUM-4`).
    pub fn filter_tracks(&self, query: &str) -> Vec<u64> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            let collapsed_folders: Vec<u64> = self
                .tracks
                .iter()
                .filter(|t| t.is_folder_track && t.collapsed)
                .map(|t| t.id)
                .collect();
            return self
                .tracks
                .iter()
                .filter(|t| {
                    t.parent_folder_id
                        .is_none_or(|pid| !collapsed_folders.contains(&pid))
                })
                .map(|t| t.id)
                .collect();
        }
        self.tracks
            .iter()
            .filter(|t| {
                t.name.to_lowercase().contains(&q)
                    || t.comments.to_lowercase().contains(&q)
                    || t.icon
                        .as_deref()
                        .is_some_and(|i| i.to_lowercase().contains(&q))
                    || t.bus_target
                        .as_deref()
                        .is_some_and(|b| b.to_lowercase().contains(&q))
                    || t.group_bus
                        .as_deref()
                        .is_some_and(|g| g.to_lowercase().contains(&q))
                    || t.nodes.iter().any(|n| n.kind.to_lowercase().contains(&q))
            })
            .map(|t| t.id)
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct MarkerConfig {
    pub name: String,
    pub beat: f64,
    #[serde(default)]
    pub color: Option<[u8; 3]>,
    #[serde(default)]
    pub end_beat: Option<f64>,
    #[serde(default)]
    pub chapter_type: Option<crate::session_markers::ChapterType>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub hotkey_binding: Option<String>,
}

/// Controller mapping operating mode (Task B3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ControllerMappingMode {
    #[default]
    Absolute,
    RelativeTwosComplement,
    RelativeSignedBit,
    RelativeBinOffset,
    Toggle,
    Momentary,
}

fn default_min_val() -> f32 {
    0.0
}

fn default_max_val() -> f32 {
    1.0
}

/// MIDI Learn mapping entry in project TOML (Task B3).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MidiMappingConfig {
    pub channel: u8,
    pub cc: u8,
    pub param_id: String,
    #[serde(default)]
    pub track_id: Option<u64>,
    #[serde(default)]
    pub mode: ControllerMappingMode,
    #[serde(default = "default_min_val")]
    pub min_val: f32,
    #[serde(default = "default_max_val")]
    pub max_val: f32,
    #[serde(default)]
    pub soft_takeover: bool,
    #[serde(default)]
    pub device_name: Option<String>,
}

/// Asset descriptor in project document.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AssetConfig {
    pub id: String,
    pub hash: String,
    pub path: String,
    #[serde(default)]
    pub auto_slice: bool,
    #[serde(default = "default_slice_threshold")]
    pub slice_threshold: f32,
}

fn default_slice_threshold() -> f32 {
    0.15
}

/// Tempo point configuration stored in project TOML.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct TempoPointConfig {
    pub beat: f64,
    pub bpm: f64,
    #[serde(default)]
    pub curve: String,
    #[serde(default)]
    pub target_bpm: Option<f64>,
    #[serde(default)]
    pub ramp_length_beats: f64,
}

/// Time signature / meter point configuration stored in project TOML.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct MeterPointConfig {
    pub beat: f64,
    pub numerator: u8,
    pub denominator: u8,
}

/// Key and scale change event on the master harmonic track.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct KeyPointConfig {
    pub beat: f64,
    /// Root pitch class `0..11` (`0 = C .. 11 = B`).
    #[serde(default)]
    pub root_note: u8,
    #[serde(default = "default_scale_type")]
    pub scale_type: String,
}

/// Chord event on the master chord track for harmonic lock and accompaniment.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ChordEventConfig {
    pub beat: f64,
    pub duration_beats: f64,
    /// Chord root pitch class `0..11` (`0 = C .. 11 = B`).
    #[serde(default)]
    pub root_note: u8,
    /// Chord quality symbol (e.g. `"Maj"`, `"min"`, `"dim"`, `"aug"`, `"dom7"`, `"min7"`).
    #[serde(default = "default_chord_quality")]
    pub quality: String,
    #[serde(default)]
    pub bass_note: Option<u8>,
}

fn default_chord_quality() -> String {
    "Maj".to_string()
}

/// Track automation read/write mode (MIX-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AutomationMode {
    #[default]
    Read,
    Touch,
    Latch,
    Write,
    Trim,
    Off,
}

/// Transport settings in project document.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TransportConfig {
    pub sample_rate: u32,
    pub bpm: f64,
    pub time_signature: String,
    #[serde(default)]
    pub master_tune_cents: f32,
    #[serde(default)]
    pub master_trim_db: f32,
    #[serde(default)]
    pub tempo_points: Vec<TempoPointConfig>,
    #[serde(default)]
    pub meter_points: Vec<MeterPointConfig>,
    #[serde(default)]
    pub key_points: Vec<KeyPointConfig>,
    #[serde(default)]
    pub chord_track: Vec<ChordEventConfig>,
}

impl Default for TransportConfig {
    fn default() -> Self {
        Self {
            sample_rate: 44100,
            bpm: 120.0,
            time_signature: "4/4".to_string(),
            master_tune_cents: 0.0,
            master_trim_db: 0.0,
            tempo_points: Vec::new(),
            meter_points: Vec::new(),
            key_points: Vec::new(),
            chord_track: Vec::new(),
        }
    }
}

impl TransportConfig {
    /// Convert project transport configuration into live core `TempoMap`.
    pub fn to_tempo_map(&self) -> summoner_core::TempoMap {
        let mut map = summoner_core::TempoMap::new(self.bpm, 4, 4, self.sample_rate);
        if let Some((num_str, den_str)) = self.time_signature.split_once('/') {
            if let (Ok(num), Ok(den)) = (num_str.trim().parse::<u8>(), den_str.trim().parse::<u8>())
            {
                map.meter_points[0] = summoner_core::MeterPoint::new(0.0, num, den);
            }
        }
        for tp in &self.tempo_points {
            if tp.curve.eq_ignore_ascii_case("ramp") {
                map.add_tempo_point(summoner_core::TempoPoint::ramp(
                    tp.beat,
                    tp.bpm,
                    tp.target_bpm.unwrap_or(tp.bpm),
                    tp.ramp_length_beats,
                ));
            } else {
                map.add_tempo_point(summoner_core::TempoPoint::jump(tp.beat, tp.bpm));
            }
        }
        for mp in &self.meter_points {
            map.add_meter_point(summoner_core::MeterPoint::new(
                mp.beat,
                mp.numerator,
                mp.denominator,
            ));
        }
        map
    }

    /// Resolve active harmonic key `(root_note, scale_type)` at `beat`.
    /// Defaults to `(0, "Major")` (C Major) if no key point precedes `beat`.
    pub fn active_key_at_beat(&self, beat: f64) -> (u8, &str) {
        let mut active: Option<&KeyPointConfig> = None;
        for kp in &self.key_points {
            if kp.beat <= beat + 1e-9 && active.is_none_or(|cur| kp.beat >= cur.beat) {
                active = Some(kp);
            }
        }
        match active {
            Some(kp) => (kp.root_note % 12, kp.scale_type.as_str()),
            None => (0, "Major"),
        }
    }

    /// Compute the signed shortest-interval semitone offset (`-5..=6`) from the active key root
    /// to the active chord root spanning `beat`, or `0` when no chord spans `beat`.
    pub fn active_chord_offset_at_beat(&self, beat: f64) -> i32 {
        let mut active: Option<&ChordEventConfig> = None;
        for ch in &self.chord_track {
            let end_beat = ch.beat + ch.duration_beats.max(0.0);
            if ch.beat <= beat + 1e-9
                && beat < end_beat - 1e-9
                && active.is_none_or(|cur| ch.beat >= cur.beat)
            {
                active = Some(ch);
            }
        }
        let Some(chord) = active else {
            return 0;
        };
        let (key_root, _) = self.active_key_at_beat(beat);
        let raw = ((chord.root_note % 12) as i32 - (key_root % 12) as i32).rem_euclid(12);
        if raw > 6 {
            raw - 12
        } else {
            raw
        }
    }
}

#[cfg(test)]
mod tests;
