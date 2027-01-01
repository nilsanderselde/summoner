// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Track, node, clip, sequence, and tracker step schema definitions.

use super::{default_stereo_width, AutomationMode, SoloMode, VoiceMode};
use crate::audio_clip::{ArrangerLaneConfig, AudioClipConfig};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Individual track layout definition.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrackConfig {
    pub id: u64,
    pub name: String,
    #[serde(default = "default_channels")]
    pub channels: usize,
    #[serde(default = "default_gain")]
    pub gain: f32,
    #[serde(default)]
    pub pan: f32,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub soloed: bool,
    #[serde(default)]
    pub send_level: f32,
    #[serde(default)]
    pub nodes: Vec<NodeConfig>,
    #[serde(default)]
    pub sequence: Option<SequenceConfig>,
    #[serde(default)]
    pub clips: Vec<SequenceConfig>,
    #[serde(default)]
    pub audio_clips: Vec<AudioClipConfig>,
    #[serde(default)]
    pub arranger_lanes: Vec<ArrangerLaneConfig>,
    #[serde(default)]
    pub connections: Vec<ConnectionConfig>,
    #[serde(default)]
    pub tuning_edo: Option<u32>,
    #[serde(default)]
    pub tuning_root_hz: Option<f32>,
    #[serde(default)]
    pub tuning_scl_path: Option<String>,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub color: Option<[u8; 3]>,
    #[serde(default)]
    pub group_bus: Option<String>,
    #[serde(default)]
    pub record_armed: bool,
    #[serde(default)]
    pub input_monitoring: bool,
    #[serde(default = "default_true")]
    pub send_to_master: bool,
    #[serde(default)]
    pub is_frozen: bool,
    #[serde(default)]
    pub frozen_buffer: Option<Vec<f32>>,
    #[serde(default)]
    pub root_note: u8,
    #[serde(default = "default_scale_type")]
    pub scale_type: String,
    #[serde(default)]
    pub midi_transpose: i8,
    #[serde(default)]
    pub midi_channel_filter: Option<u8>,
    #[serde(default)]
    pub input_echo: bool,
    #[serde(default)]
    pub fine_tune_cents: f32,
    #[serde(default)]
    pub split_key: Option<u8>,
    #[serde(default)]
    pub layer_target_ids: Vec<u64>,
    #[serde(default)]
    pub sidechain_source_track_id: Option<u64>,
    #[serde(default)]
    pub bus_target: Option<String>,
    #[serde(default)]
    pub phase_flip: bool,
    #[serde(default)]
    pub dc_block: bool,
    #[serde(default)]
    pub low_cut_hz: Option<f32>,
    #[serde(default)]
    pub high_cut_hz: Option<f32>,
    #[serde(default)]
    pub input_gain_db: f32,
    #[serde(default)]
    pub output_gain_db: f32,
    #[serde(default)]
    pub sends: Vec<TrackSendConfig>,
    #[serde(default)]
    pub is_return_track: bool,
    #[serde(default)]
    pub is_bus_track: bool,
    #[serde(default)]
    pub is_vca: bool,
    #[serde(default)]
    pub vca_target_ids: Vec<u64>,
    #[serde(default)]
    pub vca_group: Option<u32>,
    #[serde(default)]
    pub mute_group: Option<u32>,
    #[serde(default)]
    pub solo_safe: bool,
    #[serde(default)]
    pub sidechain_audition: bool,
    #[serde(default)]
    pub hardware_input_channels: Option<(usize, usize)>,
    #[serde(default)]
    pub hardware_output_channels: Option<(usize, usize)>,
    #[serde(default)]
    pub scale_lock: bool,
    #[serde(default)]
    pub follow_chord_track: bool,
    #[serde(default)]
    pub automation_mode: AutomationMode,
    #[serde(default)]
    pub is_folder_track: bool,
    #[serde(default)]
    pub parent_folder_id: Option<u64>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub comments: String,
    #[serde(default)]
    pub pan_law: summoner_core::panner::PanLaw,
    #[serde(default = "default_stereo_width")]
    pub stereo_width: f32,
    #[serde(default)]
    pub solo_mode: SoloMode,
    /// Optional external drum kit (`.preset.toml`) or SFZ (`.sfz`) instrument URI
    /// (e.g. `"pack://virtuosity-drums/presets/virtuosity_studio.preset.toml"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_preset: Option<String>,
    /// Deterministic voice handling policy (`Poly`, `Mono`, or `Legato`).
    #[serde(default)]
    pub voice_mode: VoiceMode,
    /// Optional articulation keyswitches mapping silent trigger notes (e.g. C0=12..E0=16)
    /// to physical-modeling parameter overrides emitted at the trigger frame.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keyswitches: Vec<KeyswitchConfig>,
}

/// Articulation keyswitch mapping a silent trigger MIDI note to parameter overrides.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct KeyswitchConfig {
    pub note: u8,
    #[serde(default)]
    pub label: String,
    #[serde(default, serialize_with = "serialize_sorted_f32_map")]
    pub params: HashMap<String, f32>,
}

/// Auxiliary send routing configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrackSendConfig {
    pub target_track_id: u64,
    pub amount: f32,
    #[serde(default)]
    pub is_pre_fader: bool,
    #[serde(default)]
    pub muted: bool,
}

pub(super) fn default_scale_type() -> String {
    "Major".to_string()
}

pub(super) fn default_true() -> bool {
    true
}

impl Default for TrackConfig {
    fn default() -> Self {
        Self {
            id: 1,
            name: "Track 1".to_string(),
            channels: 2,
            gain: 1.0,
            pan: 0.0,
            muted: false,
            soloed: false,
            send_level: 0.0,
            nodes: Vec::new(),
            sequence: None,
            clips: Vec::new(),
            audio_clips: Vec::new(),
            arranger_lanes: Vec::new(),
            connections: Vec::new(),
            tuning_edo: None,
            tuning_root_hz: None,
            tuning_scl_path: None,
            collapsed: false,
            color: None,
            group_bus: None,
            record_armed: false,
            input_monitoring: false,
            send_to_master: true,
            is_frozen: false,
            frozen_buffer: None,
            root_note: 0,
            scale_type: "Major".to_string(),
            midi_transpose: 0,
            midi_channel_filter: None,
            input_echo: false,
            fine_tune_cents: 0.0,
            split_key: None,
            layer_target_ids: Vec::new(),
            sidechain_source_track_id: None,
            bus_target: None,
            phase_flip: false,
            dc_block: false,
            low_cut_hz: None,
            high_cut_hz: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            sends: Vec::new(),
            is_return_track: false,
            is_bus_track: false,
            is_vca: false,
            vca_target_ids: Vec::new(),
            vca_group: None,
            mute_group: None,
            solo_safe: false,
            sidechain_audition: false,
            hardware_input_channels: None,
            hardware_output_channels: None,
            scale_lock: false,
            follow_chord_track: false,
            automation_mode: AutomationMode::default(),
            is_folder_track: false,
            parent_folder_id: None,
            icon: None,
            comments: String::new(),
            pan_law: summoner_core::panner::PanLaw::default(),
            stereo_width: 1.0,
            solo_mode: SoloMode::default(),
            instrument_preset: None,
            voice_mode: VoiceMode::default(),
            keyswitches: Vec::new(),
        }
    }
}

impl TrackConfig {
    pub fn all_sequences(&self) -> Vec<&SequenceConfig> {
        let mut list = Vec::new();
        if let Some(ref seq) = self.sequence {
            list.push(seq);
        }
        for clip in &self.clips {
            list.push(clip);
        }
        list
    }

    pub fn all_sequences_mut(&mut self) -> Vec<&mut SequenceConfig> {
        let mut list = Vec::new();
        if let Some(ref mut seq) = self.sequence {
            list.push(seq);
        }
        for clip in &mut self.clips {
            list.push(clip);
        }
        list
    }

    pub fn add_audio_clip(&mut self, clip: AudioClipConfig) {
        self.audio_clips.push(clip);
    }

    pub fn remove_audio_clip(&mut self, clip_id: &str) -> Option<AudioClipConfig> {
        if let Some(pos) = self.audio_clips.iter().position(|c| c.id == clip_id) {
            Some(self.audio_clips.remove(pos))
        } else {
            None
        }
    }

    pub fn audio_clips_at_beat(&self, beat: f64) -> Vec<&AudioClipConfig> {
        self.audio_clips
            .iter()
            .filter(|c| c.contains_beat(beat))
            .collect()
    }

    pub fn audio_clips_in_range(&self, start_beat: f64, end_beat: f64) -> Vec<&AudioClipConfig> {
        self.audio_clips
            .iter()
            .filter(|c| c.start_beat < end_beat && c.end_beat() > start_beat)
            .collect()
    }
}

/// Routing connection configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConnectionConfig {
    pub from: String,
    pub to: String,
}

fn default_channels() -> usize {
    2
}

pub(super) fn default_gain() -> f32 {
    1.0
}

/// Plugin state representation for project TOML session serialization (Step 510).
fn serialize_sorted_f32_map<S>(map: &HashMap<String, f32>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    use serde::ser::SerializeMap;
    let mut entries: Vec<(&String, &f32)> = map.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    let mut ser_map = serializer.serialize_map(Some(entries.len()))?;
    for (k, v) in entries {
        ser_map.serialize_entry(k, v)?;
    }
    ser_map.end()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct PluginStateConfig {
    pub plugin_name: String,
    pub plugin_path: String,
    pub format: String,
    #[serde(default)]
    pub is_bypassed: bool,
    #[serde(default)]
    pub state_base64: String,
    #[serde(default, serialize_with = "serialize_sorted_f32_map")]
    pub parameters: HashMap<String, f32>,
}

/// Node configuration in audio pipeline.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeConfig {
    pub kind: String,
    #[serde(default, serialize_with = "serialize_sorted_f32_map")]
    pub params: HashMap<String, f32>,
    #[serde(default)]
    pub plugin_state: Option<PluginStateConfig>,
}

/// Polymetric sequence configuration for a track.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SequenceConfig {
    #[serde(default)]
    pub start_beat: f64,
    #[serde(default = "default_step_division")]
    pub step_division: f64,
    #[serde(default)]
    pub clip_color: Option<[u8; 3]>,
    #[serde(default)]
    pub clip_name: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub is_unique: bool,
    #[serde(default)]
    pub steps: Vec<TrackerStepConfig>,
    #[serde(default)]
    pub fade_in: f64,
    #[serde(default)]
    pub fade_out: f64,
    #[serde(default)]
    pub is_reversed: bool,
    #[serde(default = "default_one_f64")]
    pub time_stretch: f64,
    #[serde(default = "default_one_f64")]
    pub gain: f64,
    #[serde(default)]
    pub pitch_offset: f64,
    #[serde(default)]
    pub trim_start: f64,
    #[serde(default)]
    pub trim_end: f64,
}

fn default_one_f64() -> f64 {
    1.0
}

impl Default for SequenceConfig {
    fn default() -> Self {
        Self {
            start_beat: 0.0,
            step_division: 0.25,
            clip_color: None,
            clip_name: None,
            name: "Sequence".to_string(),
            is_unique: true,
            steps: Vec::new(),
            fade_in: 0.0,
            fade_out: 0.0,
            is_reversed: false,
            time_stretch: 1.0,
            gain: 1.0,
            pitch_offset: 0.0,
            trim_start: 0.0,
            trim_end: 0.0,
        }
    }
}

impl SequenceConfig {
    pub fn restore(&mut self) {
        self.trim_start = 0.0;
        self.trim_end = 0.0;
        self.fade_in = 0.0;
        self.fade_out = 0.0;
        self.gain = 1.0;
        self.pitch_offset = 0.0;
    }
}

impl SequenceConfig {
    pub fn duplicate(&self) -> Self {
        let mut dup = self.clone();
        let clip_len = self.steps.len() as f64 * self.step_division;
        dup.start_beat += if clip_len > 0.0 { clip_len } else { 4.0 };
        if let Some(ref cname) = self.clip_name {
            dup.clip_name = Some(format!("{} (Copy)", cname));
        }
        dup
    }

    pub fn make_unique(&mut self) {
        self.is_unique = true;
    }
}

fn default_step_division() -> f64 {
    0.25
}

/// Tracker step configuration in project document.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrackerStepConfig {
    pub note: f64,
    /// Additional simultaneous MIDI pitches stacked on this step for polyphonic chords.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chord_notes: Vec<f64>,
    pub velocity: f32,
    pub gate: f32,
    #[serde(default = "default_probability")]
    pub probability: f32,
    #[serde(default = "default_ratchet")]
    pub ratchet: u32,
    #[serde(default = "default_micro_shift")]
    pub micro_shift: i32,
    #[serde(default)]
    pub swing: f32,
    #[serde(default)]
    pub pan: f32,
    #[serde(default)]
    pub pitch_offset: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mpe_pitch_curve: Vec<crate::harmony_lane::MpePitchPoint>,
    /// Per-step parameter locks (parameter name or numeric ID -> value), emitted as `SetParam`
    /// right after the step's `NoteOn` for Elektron/tracker-style step modulation.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub param_locks: std::collections::BTreeMap<String, f32>,
    #[serde(default = "default_active")]
    pub active: bool,
    #[serde(default)]
    pub muted: bool,
}

impl Default for TrackerStepConfig {
    fn default() -> Self {
        Self {
            note: 60.0,
            chord_notes: Vec::new(),
            velocity: 0.8,
            gate: 0.5,
            probability: 1.0,
            ratchet: 1,
            micro_shift: 0,
            swing: 0.0,
            pan: 0.0,
            pitch_offset: 0.0,
            mpe_pitch_curve: Vec::new(),
            param_locks: std::collections::BTreeMap::new(),
            active: true,
            muted: false,
        }
    }
}

fn default_probability() -> f32 {
    1.0
}

fn default_active() -> bool {
    true
}

fn default_ratchet() -> u32 {
    1
}

fn default_micro_shift() -> i32 {
    0
}
