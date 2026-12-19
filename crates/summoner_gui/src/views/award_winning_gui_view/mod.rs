// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// AGPLv3 License

//! Master Award-Winning DAW GUI View tying together the Triad Architecture.
//! Features fixed operational zones, tactile controls, and high-fidelity deterministic PNG rendering.

use crate::views::modern_asset_browser::{show_modern_asset_browser, ModernAssetBrowserState};
use crate::views::modern_device_rack::{
    show_modern_device_rack_with_context, ModernDeviceRackState,
};
use crate::views::modern_inspector::{show_modern_inspector_with_context, ModernInspectorState};
use crate::views::modern_top_bar::{show_modern_top_bar, ModernTopBarState};
use summoner_core::node::AudioNode;

#[cfg(feature = "gui")]
use eframe::egui::{self, Color32, FontId, Rect, RichText, Rounding, Stroke, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackVisualData {
    pub id: u64,
    pub name: String,
    pub color_rgb: [u8; 3],
    pub is_audio: bool,
    pub gain: f32,
    pub pan: f32,
    pub is_muted: bool,
    pub is_soloed: bool,
    pub is_armed: bool,
    pub clip_start_beat: f32,
    pub clip_length_beats: f32,
    #[serde(default)]
    pub clips: Vec<ArrangerClipVisual>,
    #[serde(default)]
    pub active_clip_idx: Option<usize>,
    #[serde(default)]
    pub device_names: Vec<String>,
    #[serde(default)]
    pub device_kinds: Vec<String>,
}

/// Interactive Arranger Clip visual data representation supporting slicing, trimming, and crossfading.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ArrangerClipVisual {
    pub id: usize,
    pub name: String,
    pub start_beat: f32,
    pub length_beats: f32,
    pub fade_in: f32,
    pub fade_out: f32,
    pub gain: f32,
    pub is_selected: bool,
}

impl Default for ArrangerClipVisual {
    fn default() -> Self {
        Self {
            id: 0,
            name: "Clip".to_string(),
            start_beat: 0.0,
            length_beats: 4.0,
            fade_in: 0.0,
            fade_out: 0.0,
            gain: 1.0,
            is_selected: false,
        }
    }
}

/// Active tool mode for the Arranger timeline canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ArrangerToolMode {
    #[default]
    Pointer,
    Slice,
    Fade,
}

/// Snap grid resolution for the Arranger timeline canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ArrangerSnapResolution {
    Bar1, // 4.0 beats (1 measure)
    #[default]
    BeatQuarter, // 1.0 beat (1/4 note)
    BeatEighth, // 0.5 beat (1/8 note)
    BeatSixteenth, // 0.25 beat (1/16 note)
    Free, // 0.0 (off)
}

impl ArrangerSnapResolution {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Bar1 => "1 Bar (4b)",
            Self::BeatQuarter => "1/4 Beat (1b)",
            Self::BeatEighth => "1/8 Beat (0.5b)",
            Self::BeatSixteenth => "1/16 Beat (0.25b)",
            Self::Free => "Off (Free)",
        }
    }

    pub fn step_beats(&self) -> f32 {
        match self {
            Self::Bar1 => 4.0,
            Self::BeatQuarter => 1.0,
            Self::BeatEighth => 0.5,
            Self::BeatSixteenth => 0.25,
            Self::Free => 0.0,
        }
    }

    pub fn snap(&self, beat: f32) -> f32 {
        let step = self.step_beats();
        if step <= 0.0 {
            beat
        } else {
            (beat / step).round() * step
        }
    }
}

/// Quantization resolution for live clip/scene launching in the Stage view matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum StageLaunchQuantize {
    #[default]
    Bar1, // 4.0 beats (1 measure)
    BarHalf, // 2.0 beats (1/2 measure)
    Beat1,   // 1.0 beat (1/4 note)
    Instant, // 0.0 (immediate launch)
}

impl StageLaunchQuantize {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Bar1 => "1 Bar (4b)",
            Self::BarHalf => "1/2 Bar (2b)",
            Self::Beat1 => "1 Beat (1b)",
            Self::Instant => "Instant (0b)",
        }
    }

    pub fn step_beats(&self) -> f32 {
        match self {
            Self::Bar1 => 4.0,
            Self::BarHalf => 2.0,
            Self::Beat1 => 1.0,
            Self::Instant => 0.0,
        }
    }

    pub fn next_boundary(&self, current_beat: f32) -> f32 {
        let step = self.step_beats();
        if step <= 0.0 {
            current_beat
        } else {
            (current_beat / step).ceil() * step
        }
    }
}

impl TrackVisualData {
    /// Ensure the track has at least one active DSP device in its inventory.
    pub fn ensure_devices(&mut self) {
        if self.device_names.is_empty() {
            self.device_names.push("AetherSynth".to_string());
            self.device_kinds.push("AetherSynth".to_string());
        }
    }

    /// Return the primary/first DSP device display name for this track.
    pub fn primary_device_name(&self) -> &str {
        self.device_names
            .first()
            .map(|s| s.as_str())
            .unwrap_or("Synth")
    }

    /// Return the primary/first DSP device kind identifier for this track.
    pub fn primary_device_kind(&self) -> &str {
        self.device_kinds
            .first()
            .map(|s| s.as_str())
            .unwrap_or("AetherSynth")
    }

    /// Return total number of DSP devices in the track chain.
    pub fn device_count(&self) -> usize {
        self.device_names.len()
    }

    /// Return (kind, name) for device at specific slot index.
    pub fn device_at(&self, idx: usize) -> Option<(&str, &str)> {
        if idx < self.device_names.len() && idx < self.device_kinds.len() {
            Some((&self.device_kinds[idx], &self.device_names[idx]))
        } else {
            None
        }
    }

    /// Return display name of device at specific slot index.
    pub fn device_name_at(&self, idx: usize) -> Option<&str> {
        self.device_names.get(idx).map(|s| s.as_str())
    }

    /// Return kind identifier of device at specific slot index.
    pub fn device_kind_at(&self, idx: usize) -> Option<&str> {
        self.device_kinds.get(idx).map(|s| s.as_str())
    }

    /// Ensure the track has at least one active Arranger clip based on defaults.
    pub fn ensure_clips(&mut self) {
        if self.clips.is_empty() && self.clip_length_beats > 0.0 {
            self.clips.push(ArrangerClipVisual {
                id: 1,
                name: self.name.clone(),
                start_beat: self.clip_start_beat,
                length_beats: self.clip_length_beats,
                fade_in: 0.0,
                fade_out: 0.0,
                gain: 1.0,
                is_selected: false,
            });
        }
    }

    /// Split a clip into two distinct clips at a given beat offset along the timeline.
    pub fn split_clip_at_beat(&mut self, clip_id: usize, beat: f32) -> bool {
        self.ensure_clips();
        if let Some(pos) = self.clips.iter().position(|c| c.id == clip_id) {
            let clip = &self.clips[pos];
            if beat > clip.start_beat && beat < clip.start_beat + clip.length_beats {
                let first_len = beat - clip.start_beat;
                let second_len = clip.length_beats - first_len;
                let second_start = beat;
                let orig_name = clip.name.clone();
                let orig_gain = clip.gain;
                let orig_fade_out = clip.fade_out;

                // Truncate first clip
                self.clips[pos].length_beats = first_len;
                self.clips[pos].fade_out = 0.05_f32.min(first_len * 0.25);

                // Add second clip
                let next_id = self.clips.iter().map(|c| c.id).max().unwrap_or(0) + 1;
                let second_clip = ArrangerClipVisual {
                    id: next_id,
                    name: format!("{} (2)", orig_name),
                    start_beat: second_start,
                    length_beats: second_len,
                    fade_in: 0.05_f32.min(second_len * 0.25),
                    fade_out: orig_fade_out,
                    gain: orig_gain,
                    is_selected: false,
                };
                self.clips.insert(pos + 1, second_clip);
                return true;
            }
        }
        false
    }

    /// Duplicate a clip, placing the copy immediately adjacent along the timeline.
    pub fn duplicate_clip(&mut self, clip_id: usize) -> Option<usize> {
        self.ensure_clips();
        if let Some(pos) = self.clips.iter().position(|c| c.id == clip_id) {
            let orig = &self.clips[pos];
            let next_id = self.clips.iter().map(|c| c.id).max().unwrap_or(0) + 1;
            let dup = ArrangerClipVisual {
                id: next_id,
                name: format!("{} (Copy)", orig.name),
                start_beat: orig.start_beat + orig.length_beats,
                length_beats: orig.length_beats,
                fade_in: orig.fade_in,
                fade_out: orig.fade_out,
                gain: orig.gain,
                is_selected: false,
            };
            self.clips.insert(pos + 1, dup);
            Some(next_id)
        } else {
            None
        }
    }

    /// Delete a clip with the specified id.
    pub fn delete_clip(&mut self, clip_id: usize) -> bool {
        let initial_len = self.clips.len();
        self.clips.retain(|c| c.id != clip_id);
        let removed = self.clips.len() < initial_len;
        if self.clips.is_empty() {
            self.clip_length_beats = 0.0;
        }
        removed
    }

    /// Quantize clip start_beat to the specified snap grid step.
    pub fn quantize_clip(&mut self, clip_id: usize, snap_step: f32) -> bool {
        if snap_step <= 0.0 {
            return false;
        }
        if let Some(clip) = self.clips.iter_mut().find(|c| c.id == clip_id) {
            clip.start_beat = ((clip.start_beat / snap_step).round() * snap_step).max(0.0);
            true
        } else {
            false
        }
    }

    /// Move a clip by delta_beats along the timeline.
    pub fn move_clip(&mut self, clip_id: usize, delta_beats: f32) -> bool {
        if let Some(clip) = self.clips.iter_mut().find(|c| c.id == clip_id) {
            clip.start_beat = (clip.start_beat + delta_beats).max(0.0);
            true
        } else {
            false
        }
    }

    /// Detect overlapping regions between clips on this track for crossfading.
    /// Returns vector of (overlap_start_beat, overlap_end_beat, clip1_id, clip2_id).
    pub fn detect_crossfades(&self) -> Vec<(f32, f32, usize, usize)> {
        let mut xfades = Vec::new();
        for i in 0..self.clips.len() {
            for j in (i + 1)..self.clips.len() {
                let c1 = &self.clips[i];
                let c2 = &self.clips[j];
                let s1 = c1.start_beat;
                let e1 = c1.start_beat + c1.length_beats;
                let s2 = c2.start_beat;
                let e2 = c2.start_beat + c2.length_beats;
                let o_start = s1.max(s2);
                let o_end = e1.min(e2);
                if o_end > o_start {
                    xfades.push((o_start, o_end, c1.id, c2.id));
                }
            }
        }
        xfades
    }
}

/// Canvas display mode for Pro Modular view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ModularCanvasMode {
    #[default]
    PatchCords,
    RoutingMatrix,
}

impl ModularCanvasMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::PatchCords => "∿ Patch Cords",
            Self::RoutingMatrix => "▦ Routing Matrix",
        }
    }
}

/// Port socket signal type for modular nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModularPortKind {
    AudioIn,
    AudioOut,
    ModulationIn,
    ModulationOut,
    GateIn,
    GateOut,
}

impl ModularPortKind {
    pub fn color_rgb(&self) -> (u8, u8, u8) {
        match self {
            Self::AudioIn | Self::AudioOut => (56, 189, 248), // Cyan
            Self::ModulationIn | Self::ModulationOut => (245, 158, 11), // Amber
            Self::GateIn | Self::GateOut => (236, 72, 153),   // Neon Pink
        }
    }

    pub fn is_output(&self) -> bool {
        matches!(self, Self::AudioOut | Self::ModulationOut | Self::GateOut)
    }

    pub fn is_modulation(&self) -> bool {
        matches!(
            self,
            Self::ModulationIn | Self::ModulationOut | Self::GateIn | Self::GateOut
        )
    }
}

/// A socket port on a modular node.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModularPort {
    pub id: String,
    pub name: String,
    pub kind: ModularPortKind,
    pub rel_pos: (f32, f32),
}

/// A tactile parameter on a modular DSP node faceplate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModularNodeParam {
    pub id: String,
    pub name: String,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub default_value: f32,
    pub step: Option<f32>,
    pub unit: String,
    pub rel_pos: (f32, f32),
}

/// An instantiated modular DSP node in the modular canvas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModularNodeInstance {
    pub id: String,
    pub kind_id: String,
    pub display_name: String,
    pub category: crate::dsp_node_ui::DspNodeCategory,
    pub pos: (f32, f32),
    pub size: (f32, f32),
    pub ports: Vec<ModularPort>,
    #[serde(default)]
    pub params: Vec<ModularNodeParam>,
    #[serde(default)]
    pub graph_node_idx: Option<usize>,
    #[serde(default)]
    pub bypassed: bool,
}

/// A routed patch cord between two modular node ports.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModularPatchCord {
    pub from_node_id: String,
    pub from_port_id: String,
    pub to_node_id: String,
    pub to_port_id: String,
    pub is_audio: bool,
    pub intensity: f32,
}

/// Interactive MIDI note block inside Piano Roll Canvas.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PianoRollNote {
    pub id: usize,
    pub pitch_idx: usize, // 0..num_pitches - 1
    pub start_beat: f32,
    pub length_beats: f32,
    pub velocity: f32,
}

/// Microtonal and standard tuning systems supported by the Piano Roll canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PianoRollTuningSystem {
    Edo12,
    Edo19,
    Edo31,
    BohlenPierce,
}

impl PianoRollTuningSystem {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Edo12 => "12-EDO (Standard)",
            Self::Edo19 => "19-EDO (Microtonal)",
            Self::Edo31 => "31-EDO (Fokker Meantone)",
            Self::BohlenPierce => "Bohlen-Pierce (Tritave 3:1)",
        }
    }

    pub fn pitch_names(&self) -> Vec<String> {
        match self {
            Self::Edo12 => {
                vec![
                    "C5".into(),
                    "B4".into(),
                    "A#4".into(),
                    "A4".into(),
                    "G#4".into(),
                    "G4".into(),
                    "F#4".into(),
                    "F4".into(),
                    "E4".into(),
                    "D#4".into(),
                    "D4".into(),
                    "C#4".into(),
                    "C4".into(),
                ]
            }
            Self::Edo19 => {
                vec![
                    "C5".into(),
                    "B#4".into(),
                    "B4".into(),
                    "A#4".into(),
                    "Bb4".into(),
                    "A4".into(),
                    "G#4".into(),
                    "Ab4".into(),
                    "G4".into(),
                    "F#4".into(),
                    "Gb4".into(),
                    "F4".into(),
                    "E#4".into(),
                    "E4".into(),
                    "D#4".into(),
                    "Eb4".into(),
                    "D4".into(),
                    "C#4".into(),
                    "Db4".into(),
                    "C4".into(),
                ]
            }
            Self::Edo31 => (0..=31)
                .rev()
                .map(|step| {
                    if step == 31 {
                        "C5 (1200¢)".into()
                    } else if step == 0 {
                        "C4 (0¢)".into()
                    } else {
                        format!("S{:02} ({:.0}¢)", step, (step as f32 * 1200.0 / 31.0))
                    }
                })
                .collect(),
            Self::BohlenPierce => {
                let bp = [
                    "C", "C#", "D", "E", "F", "F#", "G", "H", "H#", "J", "A", "A#", "B", "C'",
                ];
                bp.iter().rev().map(|&s| s.to_string()).collect()
            }
        }
    }

    pub fn pitch_to_hz(&self, p_idx: usize, total_pitches: usize) -> f32 {
        let base_c4 = 261.6256_f32;
        let step_from_bottom = (total_pitches.saturating_sub(1)).saturating_sub(p_idx) as f32;
        match self {
            Self::Edo12 => base_c4 * 2.0_f32.powf(step_from_bottom / 12.0),
            Self::Edo19 => base_c4 * 2.0_f32.powf(step_from_bottom / 19.0),
            Self::Edo31 => base_c4 * 2.0_f32.powf(step_from_bottom / 31.0),
            Self::BohlenPierce => base_c4 * 3.0_f32.powf(step_from_bottom / 13.0),
        }
    }
}

/// Snap grid quantization resolutions for note editing in Piano Roll canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PianoRollSnapResolution {
    BeatQuarter,      // 1.0 beat
    BeatEighth,       // 0.5 beat
    BeatSixteenth,    // 0.25 beat
    BeatThirtySecond, // 0.125 beat
    Free,             // 0.0 (off)
}

impl PianoRollSnapResolution {
    pub fn name(&self) -> &'static str {
        match self {
            Self::BeatQuarter => "1/4 Beat",
            Self::BeatEighth => "1/8 Beat",
            Self::BeatSixteenth => "1/16 Beat",
            Self::BeatThirtySecond => "1/32 Beat",
            Self::Free => "Off (Free)",
        }
    }

    pub fn step_beats(&self) -> f32 {
        match self {
            Self::BeatQuarter => 1.0,
            Self::BeatEighth => 0.5,
            Self::BeatSixteenth => 0.25,
            Self::BeatThirtySecond => 0.125,
            Self::Free => 0.0,
        }
    }

    pub fn snap(&self, beat: f32) -> f32 {
        let step = self.step_beats();
        if step <= 0.0 {
            beat
        } else {
            (beat / step).round() * step
        }
    }
}

/// Editing mode for the lower lane in Piano Roll canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum PianoRollLaneMode {
    #[default]
    Velocity,
    Gate,
    PitchBend,
}

impl PianoRollLaneMode {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Velocity => "Velocity",
            Self::Gate => "Gate Length",
            Self::PitchBend => "Pitch Bend",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AwardWinningGuiView {
    pub top_bar_state: ModernTopBarState,
    pub asset_browser_state: ModernAssetBrowserState,
    pub inspector_state: ModernInspectorState,
    pub device_rack_state: ModernDeviceRackState,
    pub playhead_beat: f32,
    pub loop_start_beat: f32,
    pub loop_end_beat: f32,
    pub selected_track_idx: usize,
    pub tracks: Vec<TrackVisualData>,
    pub patch_matrix: crate::patch_matrix::PatchMatrixView,
    pub modular_mode: ModularCanvasMode,
    pub modular_nodes: Vec<ModularNodeInstance>,
    pub patch_cords: Vec<ModularPatchCord>,
    pub selected_modular_node_id: Option<String>,
    pub selected_patch_cord_idx: Option<usize>,
    pub pending_cord_source: Option<(String, String)>,
    pub arranger_tool_mode: ArrangerToolMode,
    pub arranger_snap_grid: ArrangerSnapResolution,
    pub selected_clip: Option<(usize, usize)>,
    pub audio_graph: std::sync::Arc<std::sync::Mutex<summoner_core::graph::NodeGraph>>,
    pub last_applied_preset: String,
    pub last_applied_macros: [f32; 4],
    pub last_synced_bpm: f64,
    pub last_synced_is_playing: bool,
    pub active_scene_idx: Option<usize>,
    pub panic_triggered: bool,
    pub stage_quantize: StageLaunchQuantize,
    pub last_tap_time: Option<std::time::Instant>,
    pub last_inspector_gain_db: f32,
    pub last_inspector_pan: f32,
    pub last_inspector_muted: bool,
    pub last_inspector_soloed: bool,
    pub last_inspector_armed: bool,
    pub last_inspector_phase: bool,
    pub last_inspector_trim_db: f32,
    pub last_selected_track_idx: usize,
    pub selected_node_idx: usize,
    pub last_selected_node_idx: usize,
    pub last_applied_master_gain: f32,
    pub master_chain_devices: Vec<crate::views::modern_device_rack::RackChainDeviceVisual>,
    pub selected_master_chain_idx: usize,
    pub piano_roll_notes: Vec<PianoRollNote>,
    pub selected_note_id: Option<usize>,
    pub auditioned_pitch_idx: Option<usize>,
    pub next_note_id: usize,
    pub last_synced_track_notes_idx: usize,
    pub current_oscilloscope_samples: Option<Vec<f32>>,
    pub last_device_rack_node_kind: Option<String>,
    pub last_inspector_node_kind: Option<String>,
    pub last_device_rack_node_param_values: std::collections::HashMap<String, f32>,
    pub last_inspector_node_param_values: std::collections::HashMap<String, f32>,
    pub modular_add_modal_open: bool,
    pub modular_search_query: String,
    pub modular_selected_category: Option<crate::dsp_node_ui::DspCategory>,
    pub device_catalog: crate::views::device_catalog::DeviceCatalogView,
    pub piano_roll_tuning: PianoRollTuningSystem,
    pub piano_roll_snap: PianoRollSnapResolution,
    pub piano_roll_resizing_note_id: Option<usize>,
    pub last_auditioned_pitch_hz: f32,
    pub last_auditioned_gate: f32,
    pub requested_modular_automation_param: Option<String>,
    pub show_automation_editor_window: bool,
    pub automation_editor:
        Option<crate::views::bezier_automation_editor::BezierAutomationEditorView>,
    pub is_master_muted: bool,
    pub unmuted_master_gain: f32,
    pub piano_roll_lane_mode: PianoRollLaneMode,
    pub is_piano_roll_audition_enabled: bool,
    pub is_master_mono: bool,
    pub inspecting_master: bool,
    pub master_trim_db: f32,
    pub last_applied_master_trim_db: f32,
    pub track_phase_inverted: std::collections::HashMap<u64, bool>,
    pub track_input_trim_db: std::collections::HashMap<u64, f32>,
    pub live_param_bus: Option<std::sync::Arc<summoner_core::param_bus::ParamBus>>,
    pub show_crystal_resonator_modal: bool,
    pub crystal_resonator_view: crate::views::crystal_resonator_view::CrystalResonatorView,
    pub show_glass_armonica_modal: bool,
    pub glass_armonica_view: crate::views::glass_armonica_view::GlassArmonicaView,
    pub show_hurdy_gurdy_modal: bool,
    pub hurdy_gurdy_view: crate::views::hurdy_gurdy_view::HurdyGurdyView,
    pub show_trompette_bridge_modal: bool,
    pub trompette_bridge_view: crate::views::trompette_bridge_view::TrompetteBridgeView,
    pub show_hoa5_radar_modal: bool,
    pub hoa5_radar_view: crate::views::hoa5_radar_view::Hoa5RadarView,
    pub show_neural_morph_modal: bool,
    pub neural_morph_orb_view: crate::views::neural_morph_orb_view::NeuralMorphOrbView,
    pub show_stems_export_modal: bool,
    pub stems_export_view: crate::views::stems_export_view::StemsExportView,
    pub show_bowed_string_modal: bool,
    pub bowed_string_view: crate::views::bowed_string_view::BowedStringView,
    pub show_shakuhachi_modal: bool,
    pub shakuhachi_view: crate::views::shakuhachi_view::ShakuhachiView,
    pub show_sitar_modal: bool,
    pub sitar_view: crate::views::sitar_view::SitarView,
    pub show_turkish_ney_modal: bool,
    pub turkish_ney_view: crate::views::turkish_ney_view::TurkishNeyView,
    pub show_steelpan_modal: bool,
    pub steelpan_view: crate::views::steelpan_drum_view::SteelpanDrumView,
    pub show_mbira_modal: bool,
    pub mbira_view: crate::views::mbira_kalimba_view::MbiraKalimbaView,
    pub show_koto_modal: bool,
    pub koto_view: crate::views::koto_view::KotoView,
    pub show_gamelan_modal: bool,
    pub gamelan_view: crate::views::gamelan_gender_view::GamelanGenderView,
    pub show_dulcimer_modal: bool,
    pub dulcimer_view: crate::views::dulcimer_cimbalom_view::DulcimerCimbalomView,
    pub show_clavinet_modal: bool,
    pub clavinet_view: crate::views::clavinet_view::ClavinetView,
    pub show_grand_piano_modal: bool,
    pub grand_piano_view: crate::views::grand_piano_view::GrandPianoView,
    pub show_pipe_organ_modal: bool,
    pub pipe_organ_view: crate::views::pipe_organ_view::PipeOrganView,
    pub show_electric_piano_modal: bool,
    pub electric_piano_view: crate::views::electric_piano_view::ElectricPianoView,
    pub show_tonewheel_organ_modal: bool,
    pub tonewheel_organ_view: crate::views::tonewheel_organ_view::TonewheelOrganView,
    pub show_waveguide_brass_modal: bool,
    pub waveguide_brass_view: crate::views::waveguide_brass_view::WaveguideBrassView,
    pub show_vocal_tract_modal: bool,
    pub vocal_tract_view: crate::views::vocal_tract_view::VocalTractView,
    pub show_rotary_speaker_modal: bool,
    pub rotary_speaker_view: crate::views::rotary_speaker_view::RotarySpeakerView,
    pub show_free_reed_modal: bool,
    pub free_reed_view: crate::views::free_reed_view::FreeReedView,
    pub show_granular_cloud_modal: bool,
    pub granular_cloud_view: crate::views::granular_cloud_view::GranularCloudView,
    pub show_spring_lattice_modal: bool,
    pub spring_lattice_view: crate::views::spring_lattice_view::SpringLatticeView,
    pub show_waveguide_mesh_modal: bool,
    pub waveguide_mesh_view: crate::views::waveguide_mesh_view::WaveguideMeshView,
    pub show_plucked_string_modal: bool,
    pub plucked_string_view: crate::views::plucked_string_view::PluckedStringView,
    pub show_bellows_modal: bool,
    pub bellows_view: crate::views::bellows_view::BellowsView,
    pub show_jawari_bridge_modal: bool,
    pub jawari_bridge_view: crate::views::jawari_bridge_view::JawariBridgeView,
    pub show_soundboard_modal: bool,
    pub soundboard_view: crate::views::soundboard_bridge_view::SoundboardBridgeView,
    pub show_sympathetic_modal: bool,
    pub sympathetic_view: crate::views::sympathetic_coupling_view::SympatheticCouplingView,
    pub show_woodwind_jet_modal: bool,
    pub woodwind_jet_view: crate::views::woodwind_jet_view::WoodwindJetView,
    pub show_tonehole_matrix_modal: bool,
    pub tonehole_matrix_view: crate::views::tonehole_matrix_view::ToneholeMatrixView,
    pub show_plate_dispersion_modal: bool,
    pub plate_dispersion_view: crate::views::plate_dispersion_view::PlateDispersionView,
    pub show_membrane_cavity_modal: bool,
    pub membrane_cavity_view: crate::views::membrane_cavity_view::MembraneCavityView,
    pub show_embouchure_angle_modal: bool,
    pub embouchure_angle_view: crate::views::embouchure_angle_view::EmbouchureAngleView,
    pub show_friction_orbit_modal: bool,
    pub friction_orbit_view: crate::views::friction_orbit_view::FrictionOrbitView,
    pub show_rank_voicing_modal: bool,
    pub rank_voicing_view: crate::views::rank_voicing_view::RankVoicingView,
    pub show_tine_resonator_modal: bool,
    pub tine_resonator_view: crate::views::tine_resonator_view::TineResonatorView,
    pub show_spring_reverb_modal: bool,
    pub spring_reverb_view: crate::views::spring_reverb_view::SpringReverbView,
    pub show_comb_resonator_modal: bool,
    pub comb_resonator_view: crate::views::comb_resonator_view::CombResonatorView,
    pub show_wavefront_reflection_modal: bool,
    pub wavefront_reflection_view: crate::views::wavefront_reflection_view::WavefrontReflectionView,
    pub show_diffractive_propagation_modal: bool,
    pub diffractive_propagation_view:
        crate::views::diffractive_propagation_view::DiffractivePropagationView,
    pub show_membrane_resonator_modal: bool,
    pub membrane_resonator_view: crate::views::membrane_resonator_view::MembraneResonatorView,
    pub show_membrane_plate_modal: bool,
    pub membrane_plate_view: crate::views::membrane_plate_view::MembranePlateView,
    pub show_idiophone_spectrum_modal: bool,
    pub idiophone_spectrum_view: crate::views::idiophone_spectrum_view::IdiophoneSpectrumView,
    pub show_sonar_hydrophone_modal: bool,
    pub sonar_hydrophone_view: crate::views::sonar_hydrophone_view::SonarHydrophoneView,
    pub show_hoa5_binaural_modal: bool,
    pub hoa5_binaural_view: crate::views::hoa5_binaural_view::Hoa5BinauralView,
    pub show_mpegh_3d_modal: bool,
    pub mpegh_3d_spatializer_view: crate::views::mpegh_3d_spatializer_view::Mpegh3DSpatializerView,
    pub show_atmos_916_spatializer_modal: bool,
    pub atmos_916_spatializer_view:
        crate::views::atmos_916_spatializer_view::Atmos916SpatializerView,
    pub show_auro3d_spatializer_modal: bool,
    pub auro3d_spatializer_view: crate::views::auro3d_spatializer_view::Auro3dSpatializerView,
    pub show_nhk222_spatializer_modal: bool,
    pub nhk222_spatializer_view: crate::views::nhk222_spatializer_view::Nhk222SpatializerView,
    pub show_wfs_array_spatializer_modal: bool,
    pub wfs_array_spatializer_view:
        crate::views::wfs_array_spatializer_view::WfsArraySpatializerView,
    pub show_binaural_panner_modal: bool,
    pub binaural_panner_view: crate::views::binaural_panner_view::BinauralPannerView,
    pub show_binaural_brir_modal: bool,
    pub binaural_brir_view: crate::views::binaural_brir_view::BinauralBrirView,
    pub show_continuous_doppler_modal: bool,
    pub continuous_doppler_view: crate::views::continuous_doppler_view::ContinuousDopplerView,
    pub show_spatial_room_modal: bool,
    pub spatial_room_view: crate::views::spatial_room_view::SpatialRoomView,
    pub show_rotary_doppler_modal: bool,
    pub rotary_doppler_view: crate::views::rotary_doppler_view::RotaryDopplerView,
    pub show_raytraced_reverb_modal: bool,
    pub raytraced_reverb_view: crate::views::raytraced_reverb_view::RaytracedReverbView,
    pub show_atmos_surround_modal: bool,
    pub atmos_surround_view: crate::views::atmos_surround_view::AtmosSurroundView,
    pub show_atmos_proximity_modal: bool,
    pub atmos_proximity_view: crate::views::atmos_proximity_view::AtmosProximityView,
    pub show_mpegh_trajectory_modal: bool,
    pub mpegh_trajectory_view: crate::views::mpegh_trajectory_view::MpeghTrajectoryView,
    pub show_nhk222_immersion_modal: bool,
    pub nhk222_immersion_view: crate::views::nhk222_immersion_view::Nhk222ImmersionView,
    pub show_hoa4_spatializer_modal: bool,
    pub hoa4_spatializer_view: crate::views::hoa4_spatializer_view::Hoa4SpatializerView,
    pub show_mpegh_spatializer_modal: bool,
    pub mpegh_spatializer_view: crate::views::mpegh_spatializer_view::MpeghSpatializerView,
    pub show_spatial_trajectory_modal: bool,
    pub spatial_trajectory_view: crate::views::spatial_trajectory_view::SpatialTrajectoryView,
    pub show_ambisonic_radar_modal: bool,
    pub ambisonic_radar_view: crate::views::ambisonic_radar_view::AmbisonicRadarView,
    pub show_hoa_spatializer_modal: bool,
    pub hoa_spatializer_view: crate::views::hoa_spatializer_view::HoaSpatializerView,
    pub show_neural_timbre_morph_modal: bool,
    pub neural_timbre_morph_view: crate::views::neural_timbre_morph_view::NeuralTimbreMorphView,
    pub show_neural_radiance_modal: bool,
    pub neural_radiance_view: crate::views::neural_radiance_view::NeuralRadianceView,
    pub show_neural_vocal_stylizer_modal: bool,
    pub neural_vocal_stylizer_view:
        crate::views::neural_vocal_stylizer_view::NeuralVocalStylizerView,
    pub show_neural_speech_to_singing_modal: bool,
    pub neural_speech_to_singing_view:
        crate::views::neural_speech_to_singing_view::NeuralSpeechToSingingView,
    pub show_neural_choir_formant_modal: bool,
    pub neural_choir_formant_view: crate::views::neural_choir_formant_view::NeuralChoirFormantView,
    pub show_neural_vocoder_morph_modal: bool,
    pub neural_vocoder_morph_view: crate::views::neural_vocoder_morph_view::NeuralVocoderMorphView,
    pub show_neural_wavetable_modal: bool,
    pub neural_wavetable_view: crate::views::neural_wavetable_view::NeuralWavetableView,
    pub show_neural_phoneme_modal: bool,
    pub neural_phoneme_view: crate::views::neural_phoneme_view::NeuralPhonemeView,
    pub show_neural_dereverb_modal: bool,
    pub neural_dereverb_view: crate::views::neural_dereverb_view::NeuralDereverbView,
    pub show_neural_super_resolution_modal: bool,
    pub neural_super_resolution_view:
        crate::views::neural_super_resolution_view::NeuralSuperResolutionView,
    pub show_nam_amp_modal: bool,
    pub nam_amp_view: crate::views::nam_amp_view::NamAmpView,
    pub show_neural_inpaint_modal: bool,
    pub neural_inpaint_view: crate::views::neural_inpaint_view::NeuralInpaintView,
    pub show_neural_timbre_modal: bool,
    pub neural_timbre_view: crate::views::neural_timbre_view::NeuralTimbreView,
    pub show_bitcrusher_morph_modal: bool,
    pub bitcrusher_morph_view: crate::views::bitcrusher_morph_view::BitcrusherMorphView,
    pub show_bbd_chorus_modal: bool,
    pub bbd_chorus_view: crate::views::bbd_chorus_view::BbdChorusView,
    pub show_tube_bias_modal: bool,
    pub tube_bias_view: crate::views::tube_bias_view::TubeBiasView,
    pub show_tape_saturation_modal: bool,
    pub tape_saturation_view: crate::views::tape_saturation_view::TapeSaturationView,
    pub show_ladder_filter_modal: bool,
    pub ladder_filter_view: crate::views::ladder_filter_view::LadderFilterView,
    pub show_granular_freeze_modal: bool,
    pub granular_freeze_view: crate::views::granular_freeze_view::GranularFreezeView,
    pub show_auto_wah_modal: bool,
    pub auto_wah_view: crate::views::auto_wah_view::AutoWahView,
    pub show_formant_filter_modal: bool,
    pub formant_filter_view: crate::views::formant_filter_view::FormantFilterView,
    pub show_oversampled_limiter_modal: bool,
    pub oversampled_limiter_view: crate::views::oversampled_limiter_view::OversampledLimiterView,
    pub show_vari_mu_master_modal: bool,
    pub vari_mu_master_view: crate::views::vari_mu_master_view::VariMuMasterView,
    pub show_through_zero_flanger_modal: bool,
    pub through_zero_flanger_view: crate::views::through_zero_flanger_view::ThroughZeroFlangerView,
    pub show_multitap_delay_modal: bool,
    pub multitap_delay_view: crate::views::multitap_delay_view::MultitapDelayView,
    pub show_frequency_shifter_modal: bool,
    pub frequency_shifter_view: crate::views::frequency_shifter_view::FrequencyShifterView,
    pub show_optical_compressor_modal: bool,
    pub optical_compressor_view: crate::views::optical_compressor_view::OpticalCompressorView,
    pub show_harmonic_exciter_modal: bool,
    pub harmonic_exciter_view: crate::views::harmonic_exciter_view::HarmonicExciterView,
    pub show_stereo_widener_modal: bool,
    pub stereo_widener_view: crate::views::stereo_widener_view::StereoWidenerView,
    pub show_subharmonic_synth_modal: bool,
    pub subharmonic_synth_view: crate::views::subharmonic_synth_view::SubharmonicSynthView,
    pub show_tape_flutter_modal: bool,
    pub tape_flutter_view: crate::views::tape_flutter_view::TapeFlutterView,
    pub show_transient_designer_modal: bool,
    pub transient_designer_view: crate::views::transient_designer_view::TransientDesignerView,
    pub show_upward_compressor_modal: bool,
    pub upward_compressor_view: crate::views::upward_compressor_view::UpwardCompressorView,
    pub show_resonance_suppressor_modal: bool,
    pub resonance_suppressor_view: crate::views::resonance_suppressor_view::ResonanceSuppressorView,
    pub show_fm_matrix_modal: bool,
    pub fm_matrix_view: crate::views::fm_matrix_view::FmMatrixView,
    pub show_spectral_deesser_modal: bool,
    pub spectral_deesser_view: crate::views::spectral_deesser_view::SpectralDeEsserView,
    pub show_spectral_matching_eq_modal: bool,
    pub spectral_matching_eq_view: crate::views::spectral_matching_eq_view::SpectralMatchingEqView,
    pub show_multiband_saturator_modal: bool,
    pub multiband_saturator_view: crate::views::multiband_saturator_view::MultibandSaturatorView,
    pub show_multiband_imager_modal: bool,
    pub multiband_imager_view: crate::views::multiband_imager_view::MultibandImagerView,
    pub show_multiband_clipper_modal: bool,
    pub multiband_clipper_view: crate::views::multiband_clipper_view::MultibandClipperView,
    pub show_multiband_expander_modal: bool,
    pub multiband_expander_view: crate::views::multiband_expander_view::MultibandExpanderView,
    pub show_multiband_decompressor_modal: bool,
    pub multiband_decompressor_view:
        crate::views::multiband_decompressor_view::MultibandDecompressorView,
    pub show_dynamic_stereo_width_modal: bool,
    pub dynamic_stereo_width_view: crate::views::dynamic_stereo_width_view::DynamicStereoWidthView,
    pub show_dynamic_crest_shaper_modal: bool,
    pub dynamic_crest_shaper_view: crate::views::dynamic_crest_shaper_view::DynamicCrestShaperView,
    pub show_linear_phase_crossover_modal: bool,
    pub linear_phase_crossover_view:
        crate::views::linear_phase_crossover_view::LinearPhaseCrossoverView,
    pub show_parallel_transient_saturator_modal: bool,
    pub parallel_transient_saturator_view:
        crate::views::parallel_transient_saturator_view::ParallelTransientSaturatorView,
    pub show_midside_focuser_modal: bool,
    pub midside_focuser_view: crate::views::midside_focuser_view::MidSideFocuserView,
    pub show_transient_clipper_modal: bool,
    pub transient_clipper_view: crate::views::transient_clipper_view::TransientClipperView,
    pub show_tape_flux_master_modal: bool,
    pub tape_flux_master_view: crate::views::tape_flux_master_view::TapeFluxMasterView,
    pub show_transient_declicker_modal: bool,
    pub transient_declicker_view: crate::views::transient_declicker_view::TransientDeclickerView,
    pub show_transient_gate_modal: bool,
    pub transient_gate_view: crate::views::transient_gate_view::TransientGateView,
    pub show_dialog_gating_modal: bool,
    pub dialog_gating_view: crate::views::dialog_gating_view::DialogGatingView,
    pub show_transient_reconstructor_modal: bool,
    pub transient_reconstructor_view:
        crate::views::transient_reconstructor_view::TransientReconstructorView,
    pub show_transient_unwrapper_modal: bool,
    pub transient_unwrapper_view: crate::views::transient_unwrapper_view::TransientUnwrapperView,
    pub show_spectral_unmasker_modal: bool,
    pub spectral_unmasker_view: crate::views::spectral_unmasker_view::SpectralUnmaskerView,
    pub show_spectral_debleed_modal: bool,
    pub spectral_debleed_view: crate::views::spectral_debleed_view::SpectralDebleedView,
    pub show_spectral_reshaper_modal: bool,
    pub spectral_reshaper_view: crate::views::spectral_reshaper_view::SpectralReshaperView,
    pub show_cassotto_chamber_modal: bool,
    pub cassotto_chamber_view: crate::views::cassotto_chamber_view::CassottoChamberView,
    pub show_zero_gravity_fluid_modal: bool,
    pub zero_gravity_fluid_view: crate::views::zero_gravity_fluid_view::ZeroGravityFluidView,
    pub show_horn_reflection_modal: bool,
    pub horn_reflection_view: crate::views::horn_reflection_view::HornReflectionView,
    pub show_glottal_pulse_modal: bool,
    pub glottal_pulse_view: crate::views::glottal_pulse_view::GlottalPulseView,
    pub show_hammer_strike_modal: bool,
    pub hammer_strike_view: crate::views::hammer_strike_view::HammerStrikeView,
    pub show_console_emulation_modal: bool,
    pub console_emulation_view: crate::views::console_emulation_view::ConsoleEmulationView,
    pub show_biwa_sawari_modal: bool,
    pub biwa_sawari_view: crate::views::biwa_sawari_view::BiwaSawariView,
    pub show_schottky_wavefolder_modal: bool,
    pub schottky_wavefolder_view: crate::views::schottky_wavefolder_view::SchottkyWavefolderView,
    pub show_windchest_reservoir_modal: bool,
    pub windchest_reservoir_view: crate::views::windchest_reservoir_view::WindchestReservoirView,
    pub show_tape_stop_glitch_modal: bool,
    pub tape_stop_glitch_view: crate::views::tape_stop_glitch_view::TapeStopGlitchView,
    pub show_quantum_bloch_sphere_modal: bool,
    pub quantum_bloch_sphere_view: crate::views::quantum_bloch_sphere_view::QuantumBlochSphereView,
    pub show_chaotic_attractor_modal: bool,
    pub chaotic_attractor_view: crate::views::chaotic_attractor_view::ChaoticAttractorView,
    pub show_spectrogram_art_modal: bool,
    pub spectrogram_art_view: crate::views::spectrogram_art_view::SpectrogramArtView,
    pub show_bci_eeg_decoder_modal: bool,
    pub bci_eeg_decoder_view: crate::views::bci_eeg_decoder_view::BciEegDecoderView,
    pub show_ring_mod_modal: bool,
    pub ring_mod_view: crate::views::ring_mod_view::RingModulatorView,
    pub show_dither_quantizer_modal: bool,
    pub dither_quantizer_view: crate::views::dither_quantizer_view::DitherQuantizerView,
    pub show_air_reed_modal: bool,
    pub air_reed_view: crate::views::air_reed_view::AirReedView,
    pub show_stem_separator_modal: bool,
    pub stem_separator_view: crate::views::stem_separator_view::StemSeparatorView,
    pub show_chromatic_tuner_modal: bool,
    pub chromatic_tuner_view: crate::views::chromatic_tuner_view::ChromaticTunerView,
    pub show_drum_machine_modal: bool,
    pub drum_machine_view: crate::views::drum_machine_view::DrumMachinePadView,
    pub show_live_session_recorder_modal: bool,
    pub live_session_recorder_view:
        crate::views::live_session_recorder_view::LiveSessionRecorderView,
    pub show_plugin_host_modal: bool,
    pub plugin_host_view: crate::views::plugin_host_view::PluginHostView,
    pub show_ai_autonomous_mastering_modal: bool,
    pub ai_autonomous_mastering_view:
        crate::views::ai_autonomous_mastering_view::AiAutonomousMasteringView,
    pub show_hardware_control_surface_modal: bool,
    pub hardware_control_surface_view:
        crate::views::hardware_control_surface_view::HardwareControlSurfaceView,
    pub show_parametric_eq_modal: bool,
    pub parametric_eq_view: crate::views::parametric_eq_view::ParametricEqView,
    pub show_sfz_sampler_modal: bool,
    pub sfz_sampler_view: crate::views::sfz_sampler_view::SfzSamplerView,
    pub show_aether_synth_modal: bool,
    pub aether_synth_view: crate::views::aether_synth_view::AetherSynthView,
    pub show_polyphase_oversampler_modal: bool,
    pub polyphase_oversampler_view:
        crate::views::polyphase_oversampler_view::PolyphaseOversamplerView,
    pub show_simd_poly_wavetable_modal: bool,
    pub simd_poly_wavetable_view: crate::views::simd_poly_wavetable_view::SimdPolyWavetableView,
    pub show_multiband_compressor_modal: bool,
    pub multiband_compressor_view: crate::views::multiband_compressor_view::MultibandCompressorView,
    pub show_loop_slicer_modal: bool,
    pub loop_slicer_view: crate::views::loop_slicer_view::LoopSlicerView,
    pub loop_slicer_node: summoner_dsp::SliceSamplerNode,
    pub show_vocoder_matrix_modal: bool,
    pub vocoder_matrix_view: crate::views::vocoder_matrix_view::VocoderMatrixView,
    pub vocoder_matrix_node: summoner_dsp::VocoderNode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomationQuickShape {
    Flat,
    RampUp,
    RampDown,
    SineLfo,
    ExpDrop,
    SCurve,
    Invert,
    Smooth,
}

impl Default for AwardWinningGuiView {
    fn default() -> Self {
        Self::new()
    }
}

mod methods_01;
mod methods_02;
mod methods_02_toolbar;
mod methods_03;
mod methods_04;
mod methods_05;
mod methods_06;
mod methods_07;
mod methods_08;
mod methods_09;
mod methods_10;
mod methods_11;
mod methods_12;
mod methods_13;
mod methods_14;
mod methods_15;
mod methods_16;
mod methods_17;
mod methods_18;
mod methods_19;
mod methods_20;
mod methods_21;
mod methods_22;
mod methods_23;
mod methods_24;
mod methods_25;
mod methods_26;
mod methods_27;
mod methods_28;
mod methods_29;
mod methods_30;
mod methods_31;
mod methods_32;
mod methods_33;
mod methods_34;
mod methods_35;
mod render_snapshot;
mod render_snapshot_canvas;
mod show;
mod show_hud_a;
mod show_hud_b;
mod snapshot_canvas;
pub(crate) use snapshot_canvas::save_png_file;
