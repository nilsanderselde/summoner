// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Pure project session state, undo/redo history, and command execution.

use crate::catalog;
use crate::command::{Command, DeviceTarget};
use std::fs;
use std::path::{Path, PathBuf};
use summoner_project::schema::{
    NodeConfig, ProjectConfig, SequenceConfig, TrackConfig, TrackerStepConfig, TransportConfig,
};
use summoner_project::serialize_project_toml;

const MAX_UNDO_STEPS: usize = 64;

const TRACK_PALETTE: [[u8; 3]; 8] = [
    [0x4f, 0xb3, 0xff], // sky blue
    [0x34, 0xd3, 0x99], // emerald
    [0xa7, 0x8b, 0xfa], // violet
    [0xfb, 0x92, 0x3c], // orange
    [0xf4, 0x72, 0xb6], // pink
    [0x38, 0xbd, 0xf8], // cyan
    [0xfa, 0xcc, 0x15], // yellow
    [0xf8, 0x71, 0x71], // coral
];

/// Thin state wrapper around `ProjectConfig` with bounded undo/redo and coalescing.
pub struct Session {
    pub project: ProjectConfig,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    undo_stack: Vec<ProjectConfig>,
    redo_stack: Vec<ProjectConfig>,
    revision: u64,
    last_coalesce_key: Option<String>,
}

/// Number of clips visible on a track (counting optional legacy `track.sequence` plus `track.clips`).
pub fn track_clip_count(track: &TrackConfig) -> usize {
    usize::from(track.sequence.is_some()) + track.clips.len()
}

/// Borrow clip `idx` from a track (`0` is `track.sequence` if present, then `track.clips`).
pub fn track_clip(track: &TrackConfig, idx: usize) -> Option<&SequenceConfig> {
    if let Some(ref seq) = track.sequence {
        if idx == 0 {
            return Some(seq);
        }
        track.clips.get(idx - 1)
    } else {
        track.clips.get(idx)
    }
}

/// Mutably borrow clip `idx` from a track.
pub fn track_clip_mut(track: &mut TrackConfig, idx: usize) -> Option<&mut SequenceConfig> {
    if let Some(ref mut seq) = track.sequence {
        if idx == 0 {
            return Some(seq);
        }
        track.clips.get_mut(idx - 1)
    } else {
        track.clips.get_mut(idx)
    }
}

fn empty_clip(start_beat: f64, steps: usize, step_division: f64, name: &str) -> SequenceConfig {
    let steps_vec = (0..steps.clamp(1, 64))
        .map(|_| TrackerStepConfig {
            note: 60.0,
            velocity: 0.8,
            gate: 0.75,
            active: false,
            ..Default::default()
        })
        .collect();
    SequenceConfig {
        start_beat: start_beat.max(0.0),
        step_division: step_division.clamp(0.0625, 4.0),
        clip_name: Some(name.to_string()),
        name: name.to_string(),
        steps: steps_vec,
        ..Default::default()
    }
}

/// Clean 2-track musical starter session (no continuous 440 Hz drone).
pub fn starter_project() -> ProjectConfig {
    let lead_notes: [Option<f64>; 16] = [
        Some(60.0),
        None,
        Some(63.0),
        None,
        Some(67.0),
        None,
        Some(70.0),
        None,
        Some(67.0),
        None,
        Some(63.0),
        Some(65.0),
        Some(67.0),
        None,
        Some(63.0),
        None,
    ];
    let lead_steps = lead_notes
        .iter()
        .map(|opt| TrackerStepConfig {
            note: opt.unwrap_or(60.0),
            velocity: if opt.is_some() { 0.82 } else { 0.75 },
            gate: 0.75,
            active: opt.is_some(),
            ..Default::default()
        })
        .collect();

    let bass_notes: [Option<f64>; 16] = [
        Some(36.0),
        None,
        None,
        Some(36.0),
        None,
        None,
        Some(39.0),
        None,
        Some(43.0),
        None,
        None,
        Some(41.0),
        None,
        None,
        Some(39.0),
        None,
    ];
    let bass_steps = bass_notes
        .iter()
        .map(|opt| TrackerStepConfig {
            note: opt.unwrap_or(36.0),
            velocity: if opt.is_some() { 0.88 } else { 0.8 },
            gate: 0.8,
            active: opt.is_some(),
            ..Default::default()
        })
        .collect();

    ProjectConfig {
        name: "Starter Session".to_string(),
        transport: TransportConfig {
            bpm: 120.0,
            sample_rate: 48_000,
            time_signature: "4/4".to_string(),
            ..Default::default()
        },
        loop_enabled: true,
        loop_start_beat: 0.0,
        loop_end_beat: 4.0,
        tracks: vec![
            TrackConfig {
                id: 1,
                name: "Lead".to_string(),
                gain: 0.75,
                pan: -0.1,
                color: Some(TRACK_PALETTE[0]),
                root_note: 0,
                scale_type: "Minor".to_string(),
                nodes: vec![
                    NodeConfig {
                        kind: "AetherSynth".to_string(),
                        params: catalog::default_params_for_kind("AetherSynth"),
                        plugin_state: None,
                    },
                    NodeConfig {
                        kind: "EffectReverb".to_string(),
                        params: catalog::default_params_for_kind("EffectReverb"),
                        plugin_state: None,
                    },
                ],
                clips: vec![SequenceConfig {
                    start_beat: 0.0,
                    step_division: 0.25,
                    clip_name: Some("Lead Pattern".to_string()),
                    name: "Lead Pattern".to_string(),
                    steps: lead_steps,
                    ..Default::default()
                }],
                ..Default::default()
            },
            TrackConfig {
                id: 2,
                name: "Bass".to_string(),
                gain: 0.8,
                pan: 0.05,
                color: Some(TRACK_PALETTE[1]),
                root_note: 0,
                scale_type: "Minor".to_string(),
                nodes: vec![NodeConfig {
                    kind: "CyberpunkSubSynth".to_string(),
                    params: catalog::default_params_for_kind("CyberpunkSubSynth"),
                    plugin_state: None,
                }],
                clips: vec![SequenceConfig {
                    start_beat: 0.0,
                    step_division: 0.25,
                    clip_name: Some("Bass Pattern".to_string()),
                    name: "Bass Pattern".to_string(),
                    steps: bass_steps,
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

impl Session {
    /// Wrap an existing project in a clean `Session`.
    pub fn new(project: ProjectConfig, path: Option<PathBuf>) -> Self {
        Self {
            project,
            path,
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            revision: 0,
            last_coalesce_key: None,
        }
    }

    /// Open a project `.toml` file using schema migration.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let path_buf = path.as_ref().to_path_buf();
        let raw = fs::read_to_string(&path_buf)
            .map_err(|e| format!("Failed to read '{}': {}", path_buf.display(), e))?;
        let project = ProjectConfig::migrate_schema(&raw)
            .map_err(|e| format!("Failed to parse '{}': {}", path_buf.display(), e))?;
        Ok(Self::new(project, Some(path_buf)))
    }

    /// Save the current project to TOML (using `override_path` if supplied, else `self.path`).
    pub fn save(&mut self, override_path: Option<PathBuf>) -> Result<PathBuf, String> {
        let target = override_path
            .or_else(|| self.path.clone())
            .ok_or_else(|| "No save path specified.".to_string())?;
        let serialized = serialize_project_toml(&self.project)
            .map_err(|e| format!("Failed to serialize project: {}", e))?;
        fs::write(&target, serialized)
            .map_err(|e| format!("Failed to write '{}': {}", target.display(), e))?;
        self.path = Some(target.clone());
        self.dirty = false;
        Ok(target)
    }

    /// Apply a `Command` to the project. Returns `true` if the project changed.
    pub fn apply(&mut self, cmd: Command) -> bool {
        if let Command::LoadProject { project, path } = cmd {
            self.project = *project;
            self.path = path;
            self.dirty = false;
            self.undo_stack.clear();
            self.redo_stack.clear();
            self.last_coalesce_key = None;
            self.revision = self.revision.wrapping_add(1);
            return true;
        }

        let coalesce = cmd.coalesce_key();
        let snapshot = self.project.clone();
        let changed = self.mutate(cmd);
        if !changed {
            return false;
        }

        let should_push_undo = !matches!((&self.last_coalesce_key, &coalesce), (Some(prev), Some(curr)) if prev == curr);
        if should_push_undo {
            if self.undo_stack.len() >= MAX_UNDO_STEPS {
                self.undo_stack.remove(0);
            }
            self.undo_stack.push(snapshot);
        }
        self.last_coalesce_key = coalesce;
        self.redo_stack.clear();
        self.dirty = true;
        self.revision = self.revision.wrapping_add(1);
        true
    }

    fn devices_mut(&mut self, target: DeviceTarget) -> Option<&mut Vec<NodeConfig>> {
        match target {
            DeviceTarget::Track(id) => self
                .project
                .tracks
                .iter_mut()
                .find(|t| t.id == id)
                .map(|t| &mut t.nodes),
            DeviceTarget::Master => Some(&mut self.project.master_nodes),
        }
    }

    fn mutate(&mut self, cmd: Command) -> bool {
        match cmd {
            Command::LoadProject { .. } => false,
            Command::SetBpm(bpm) => {
                if !bpm.is_finite() {
                    return false;
                }
                let next = bpm.clamp(20.0, 300.0);
                if (self.project.transport.bpm - next).abs() < 1e-6 {
                    return false;
                }
                self.project.transport.bpm = next;
                true
            }
            Command::SetLoopEnabled(en) => {
                if self.project.loop_enabled == en {
                    return false;
                }
                self.project.loop_enabled = en;
                true
            }
            Command::SetLoopRange { start, end } => {
                if !start.is_finite() || !end.is_finite() {
                    return false;
                }
                let s = start.max(0.0);
                let e = end.max(s + 0.25);
                if (self.project.loop_start_beat - s).abs() < 1e-6
                    && (self.project.loop_end_beat - e).abs() < 1e-6
                {
                    return false;
                }
                self.project.loop_start_beat = s;
                self.project.loop_end_beat = e;
                true
            }
            Command::SetMasterTrimDb(db) => {
                if !db.is_finite() {
                    return false;
                }
                let next = db.clamp(-36.0, 12.0);
                if (self.project.transport.master_trim_db - next).abs() < 1e-5 {
                    return false;
                }
                self.project.transport.master_trim_db = next;
                true
            }
            Command::SetMasterTuneCents(cents) => {
                if !cents.is_finite() {
                    return false;
                }
                let next = cents.clamp(-100.0, 100.0);
                if (self.project.transport.master_tune_cents - next).abs() < 1e-5 {
                    return false;
                }
                self.project.transport.master_tune_cents = next;
                true
            }
            Command::AddTrack { name, instrument } => {
                let id = self.project.next_track_id();
                let color = TRACK_PALETTE[self.project.tracks.len() % TRACK_PALETTE.len()];
                let nodes = if instrument.trim().is_empty() {
                    Vec::new()
                } else {
                    vec![NodeConfig {
                        params: catalog::default_params_for_kind(&instrument),
                        kind: instrument,
                        plugin_state: None,
                    }]
                };
                let clip_name = format!("{name} 1");
                self.project.tracks.push(TrackConfig {
                    id,
                    name,
                    gain: 0.8,
                    color: Some(color),
                    nodes,
                    clips: vec![empty_clip(0.0, 16, 0.25, &clip_name)],
                    ..Default::default()
                });
                true
            }
            Command::DuplicateTrack { track_id } => {
                crate::session_auto::duplicate_track(&mut self.project, track_id)
            }
            Command::RemoveTrack { track_id } => {
                let before = self.project.tracks.len();
                self.project.tracks.retain(|t| t.id != track_id);
                self.project.tracks.len() != before
            }
            Command::RenameTrack { track_id, name } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                if track.name == name {
                    return false;
                }
                track.name = name;
                true
            }
            Command::SetTrackGain { track_id, gain } => {
                if !gain.is_finite() {
                    return false;
                }
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let next = gain.clamp(0.0, 2.0);
                if (track.gain - next).abs() < 1e-5 {
                    return false;
                }
                track.gain = next;
                true
            }
            Command::SetTrackPan { track_id, pan } => {
                if !pan.is_finite() {
                    return false;
                }
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let next = pan.clamp(-1.0, 1.0);
                if (track.pan - next).abs() < 1e-5 {
                    return false;
                }
                track.pan = next;
                true
            }
            Command::ToggleTrackMute { track_id } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                track.muted = !track.muted;
                true
            }
            Command::ToggleTrackSolo { track_id } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                track.soloed = !track.soloed;
                true
            }
            Command::SetTrackStereoWidth { track_id, width } => {
                crate::session_auto::set_track_stereo_width(&mut self.project, track_id, width)
            }
            Command::ToggleTrackPhaseFlip { track_id } => {
                crate::session_auto::toggle_track_phase_flip(&mut self.project, track_id)
            }
            Command::SetTrackFilters {
                track_id,
                low_cut_hz,
                high_cut_hz,
            } => crate::session_auto::set_track_filters(
                &mut self.project,
                track_id,
                low_cut_hz,
                high_cut_hz,
            ),
            Command::CycleTrackColor { track_id } => {
                crate::session_auto::cycle_track_color(&mut self.project, track_id)
            }
            Command::AddChordEvent {
                beat,
                duration_beats,
                root_note,
                quality,
            } => crate::session_auto::add_chord_event(
                &mut self.project,
                beat,
                duration_beats,
                root_note,
                quality,
            ),
            Command::RemoveChordEvent { index } => {
                crate::session_auto::remove_chord_event(&mut self.project, index)
            }
            Command::SetTrackHarmony {
                track_id,
                root_note,
                scale_type,
                scale_lock,
            } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let root = root_note % 12;
                if track.root_note == root
                    && track.scale_type == scale_type
                    && track.scale_lock == scale_lock
                {
                    return false;
                }
                track.root_note = root;
                track.scale_type = scale_type;
                track.scale_lock = scale_lock;
                true
            }
            Command::SetTrackFollowChords { track_id, follow } => {
                crate::session_auto::set_track_follow_chords(&mut self.project, track_id, follow)
            }
            Command::SetTrackTranspose {
                track_id,
                semitones,
            } => crate::session_auto::set_track_transpose(&mut self.project, track_id, semitones),
            Command::AddMarker { name, beat } => {
                crate::session_auto::add_marker(&mut self.project, name, beat)
            }
            Command::RemoveMarker { index } => {
                crate::session_auto::remove_marker(&mut self.project, index)
            }
            Command::SetTrackTuning {
                track_id,
                edo,
                root_hz,
            } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let next_hz = root_hz
                    .filter(|h| h.is_finite())
                    .map(|h| h.clamp(20.0, 2000.0));
                if track.tuning_edo == edo && track.tuning_root_hz == next_hz {
                    return false;
                }
                track.tuning_edo = edo;
                track.tuning_root_hz = next_hz;
                true
            }
            Command::SetTrackVoiceMode { track_id, mode } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                if track.voice_mode == mode {
                    return false;
                }
                track.voice_mode = mode;
                true
            }
            Command::AddClip {
                track_id,
                start_beat,
                steps,
                step_division,
            } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let label = format!("Clip {}", track_clip_count(track) + 1);
                track
                    .clips
                    .push(empty_clip(start_beat, steps, step_division, &label));
                true
            }
            Command::DuplicateClip { track_id, clip_idx } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let Some(src) = track_clip(track, clip_idx) else {
                    return false;
                };
                track.clips.push(src.duplicate());
                true
            }
            Command::RemoveClip { track_id, clip_idx } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                if track.sequence.is_some() {
                    if clip_idx == 0 {
                        track.sequence = None;
                        return true;
                    }
                    let ci = clip_idx - 1;
                    if ci < track.clips.len() {
                        track.clips.remove(ci);
                        return true;
                    }
                } else if clip_idx < track.clips.len() {
                    track.clips.remove(clip_idx);
                    return true;
                }
                false
            }
            Command::SetClipTiming {
                track_id,
                clip_idx,
                start_beat,
                step_division,
            } => {
                if !start_beat.is_finite() || !step_division.is_finite() {
                    return false;
                }
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                let s = start_beat.max(0.0);
                let d = step_division.clamp(0.0625, 4.0);
                if (clip.start_beat - s).abs() < 1e-6 && (clip.step_division - d).abs() < 1e-6 {
                    return false;
                }
                clip.start_beat = s;
                clip.step_division = d;
                true
            }
            Command::ResizeClipSteps {
                track_id,
                clip_idx,
                num_steps,
            } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                let n = num_steps.clamp(1, 64);
                if clip.steps.len() == n {
                    return false;
                }
                let template_note = clip.steps.last().map(|s| s.note).unwrap_or(60.0);
                clip.steps.resize_with(n, || TrackerStepConfig {
                    note: template_note,
                    velocity: 0.8,
                    gate: 0.75,
                    active: false,
                    ..Default::default()
                });
                true
            }
            Command::ToggleStep {
                track_id,
                clip_idx,
                step_idx,
            } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                let Some(step) = clip.steps.get_mut(step_idx) else {
                    return false;
                };
                step.active = !step.active;
                true
            }
            Command::SetStepNote {
                track_id,
                clip_idx,
                step_idx,
                note,
            } => {
                if !note.is_finite() {
                    return false;
                }
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let root = track.root_note;
                let scale = track.scale_type.clone();
                let lock = track.scale_lock;
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                let Some(step) = clip.steps.get_mut(step_idx) else {
                    return false;
                };
                let clamped = note.clamp(0.0, 127.0);
                let next = if lock {
                    catalog::snap_note_to_scale(clamped, root, &scale)
                } else {
                    clamped
                };
                if (step.note - next).abs() < 1e-6 {
                    return false;
                }
                step.note = next;
                true
            }
            Command::SetStepVelocity {
                track_id,
                clip_idx,
                step_idx,
                velocity,
            } => {
                if !velocity.is_finite() {
                    return false;
                }
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                let Some(step) = clip.steps.get_mut(step_idx) else {
                    return false;
                };
                let next = velocity.clamp(0.0, 1.0);
                if (step.velocity - next).abs() < 1e-5 {
                    return false;
                }
                step.velocity = next;
                true
            }
            Command::SetStepGate {
                track_id,
                clip_idx,
                step_idx,
                gate,
            } => {
                if !gate.is_finite() {
                    return false;
                }
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                let Some(step) = clip.steps.get_mut(step_idx) else {
                    return false;
                };
                let next = gate.clamp(0.05, 1.0);
                if (step.gate - next).abs() < 1e-5 {
                    return false;
                }
                step.gate = next;
                true
            }
            Command::SetStepProbability {
                track_id,
                clip_idx,
                step_idx,
                probability,
            } => crate::session_auto::set_step_probability(
                &mut self.project,
                track_id,
                clip_idx,
                step_idx,
                probability,
            ),
            Command::SetStepRatchet {
                track_id,
                clip_idx,
                step_idx,
                ratchet,
            } => crate::session_auto::set_step_ratchet(
                &mut self.project,
                track_id,
                clip_idx,
                step_idx,
                ratchet,
            ),
            Command::UpsertAutomationPoint {
                track_id,
                node_idx,
                param_id,
                beat,
                value,
                curve,
            } => crate::session_auto::upsert_point(
                &mut self.project,
                track_id,
                node_idx,
                &param_id,
                beat,
                value,
                curve,
            ),
            Command::RemoveAutomationPoint {
                track_id,
                node_idx,
                param_id,
                event_idx,
            } => crate::session_auto::remove_point(
                &mut self.project,
                track_id,
                node_idx,
                &param_id,
                event_idx,
            ),
            Command::ClearAutomationLane {
                track_id,
                node_idx,
                param_id,
            } => crate::session_auto::clear_lane(&mut self.project, track_id, node_idx, &param_id),
            Command::ApplyAutomationFade {
                track_id,
                node_idx,
                param_id,
                start_beat,
                end_beat,
                from_value,
                to_value,
                curve,
            } => crate::session_auto::apply_fade(
                &mut self.project,
                track_id,
                node_idx,
                &param_id,
                start_beat,
                end_beat,
                from_value,
                to_value,
                curve,
            ),
            Command::AddDevice { target, kind } => {
                let trimmed = kind.trim();
                if trimmed.is_empty() {
                    return false;
                }
                let Some(nodes) = self.devices_mut(target) else {
                    return false;
                };
                nodes.push(NodeConfig {
                    kind: trimmed.to_string(),
                    params: catalog::default_params_for_kind(trimmed),
                    plugin_state: None,
                });
                true
            }
            Command::RemoveDevice { target, node_idx } => {
                let Some(nodes) = self.devices_mut(target) else {
                    return false;
                };
                if node_idx >= nodes.len() {
                    return false;
                }
                nodes.remove(node_idx);
                true
            }
            Command::MoveDevice {
                target,
                from_idx,
                to_idx,
            } => {
                let Some(nodes) = self.devices_mut(target) else {
                    return false;
                };
                if from_idx >= nodes.len() || to_idx >= nodes.len() || from_idx == to_idx {
                    return false;
                }
                let node = nodes.remove(from_idx);
                nodes.insert(to_idx, node);
                true
            }
            Command::SetDeviceParam {
                target,
                node_idx,
                param,
                value,
            } => {
                if !value.is_finite() {
                    return false;
                }
                let trimmed = param.trim();
                if trimmed.is_empty() {
                    return false;
                }
                let Some(nodes) = self.devices_mut(target) else {
                    return false;
                };
                let Some(node) = nodes.get_mut(node_idx) else {
                    return false;
                };
                if let Some(&prev) = node.params.get(trimmed) {
                    if (prev - value).abs() < 1e-5 {
                        return false;
                    }
                }
                node.params.insert(trimmed.to_string(), value);
                true
            }
            Command::RemoveDeviceParam {
                target,
                node_idx,
                param,
            } => {
                let Some(nodes) = self.devices_mut(target) else {
                    return false;
                };
                let Some(node) = nodes.get_mut(node_idx) else {
                    return false;
                };
                node.params.remove(&param).is_some()
            }
            Command::SetStepActive {
                track_id,
                clip_idx,
                step_idx,
                active,
            } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                let Some(step) = clip.steps.get_mut(step_idx) else {
                    return false;
                };
                if step.active == active {
                    return false;
                }
                step.active = active;
                true
            }
            Command::ClearClipSteps { track_id, clip_idx } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                if clip.steps.iter().all(|s| !s.active) {
                    return false;
                }
                for step in &mut clip.steps {
                    step.active = false;
                }
                true
            }
            Command::TransposeClip {
                track_id,
                clip_idx,
                semitones,
            } => {
                if semitones == 0 {
                    return false;
                }
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let root = track.root_note;
                let scale = track.scale_type.clone();
                let lock = track.scale_lock;
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                if clip.steps.is_empty() {
                    return false;
                }
                crate::patterns::transpose_steps(&mut clip.steps, semitones, root, &scale, lock);
                true
            }
            Command::RotateClipSteps {
                track_id,
                clip_idx,
                delta,
            } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                if clip.steps.len() <= 1 || delta == 0 {
                    return false;
                }
                crate::patterns::rotate_steps(&mut clip.steps, delta);
                true
            }
            Command::GeneratePattern {
                track_id,
                clip_idx,
                preset,
            } => {
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let root = track.root_note;
                let scale = track.scale_type.clone();
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                if clip.steps.is_empty() {
                    return false;
                }
                crate::patterns::apply_pattern_preset(&mut clip.steps, preset, root, &scale);
                true
            }
            Command::RenameClip {
                track_id,
                clip_idx,
                name,
            } => {
                let trimmed = name.trim();
                if trimmed.is_empty() {
                    return false;
                }
                let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) else {
                    return false;
                };
                let Some(clip) = track_clip_mut(track, clip_idx) else {
                    return false;
                };
                if clip.clip_name.as_deref() == Some(trimmed) && clip.name == trimmed {
                    return false;
                }
                clip.clip_name = Some(trimmed.to_string());
                clip.name = trimmed.to_string();
                true
            }
            Command::SetClipFx {
                track_id,
                clip_idx,
                fade_in,
                fade_out,
                is_reversed,
            } => crate::session_auto::set_clip_fx(
                &mut self.project,
                track_id,
                clip_idx,
                fade_in,
                fade_out,
                is_reversed,
            ),
            Command::ApplyDeviceChain { target, kinds } => {
                let Some(nodes) = self.devices_mut(target) else {
                    return false;
                };
                let next_nodes: Vec<NodeConfig> = kinds
                    .into_iter()
                    .filter(|k| !k.trim().is_empty())
                    .map(|k| {
                        let params = catalog::default_params_for_kind(&k);
                        NodeConfig {
                            kind: k,
                            params,
                            plugin_state: None,
                        }
                    })
                    .collect();
                *nodes = next_nodes;
                true
            }
        }
    }

    /// Clear gesture coalescing state (call when mouse pointer is released).
    pub fn end_gesture(&mut self) {
        self.last_coalesce_key = None;
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        let curr = std::mem::replace(&mut self.project, prev);
        self.redo_stack.push(curr);
        self.last_coalesce_key = None;
        self.dirty = true;
        self.revision = self.revision.wrapping_add(1);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        let curr = std::mem::replace(&mut self.project, next);
        self.undo_stack.push(curr);
        self.last_coalesce_key = None;
        self.dirty = true;
        self.revision = self.revision.wrapping_add(1);
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Total arrangement length in beats (at least 16 beats for timeline usability).
    pub fn total_beats(&self) -> f64 {
        let mut max_beat = self.project.loop_end_beat.max(16.0);
        for track in &self.project.tracks {
            for seq in track.all_sequences() {
                let end = seq.start_beat + seq.steps.len() as f64 * seq.step_division.max(0.0625);
                if end > max_beat {
                    max_beat = end;
                }
            }
        }
        max_beat
    }
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
