// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Pure project session state, undo/redo history, and command execution.

use crate::catalog;
use crate::command::Command;
pub use crate::session_starter::starter_project;
use crate::session_starter::{empty_clip, TRACK_PALETTE};
use std::fs;
use std::path::{Path, PathBuf};
use summoner_project::schema::{
    NodeConfig, ProjectConfig, SequenceConfig, TrackConfig, TrackerStepConfig,
};
use summoner_project::serialize_project_toml;

const MAX_UNDO_STEPS: usize = 64;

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
        let mut save_proj = self.project.clone();
        crate::session_routing::strip_frozen_buffers(&mut save_proj);
        let serialized = serialize_project_toml(&save_proj)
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
        let mut snapshot = self.project.clone();
        crate::session_routing::strip_frozen_buffers(&mut snapshot);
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

    fn mutate(&mut self, cmd: Command) -> bool {
        match cmd {
            Command::LoadProject { .. } => false,
            Command::RenameProject(name) => {
                crate::session_auto::rename_project(&mut self.project, name)
            }
            Command::SetTimeSignature(sig) => {
                crate::session_auto::set_time_signature(&mut self.project, sig)
            }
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
            Command::AddReturnTrack { name, effect_kind } => {
                crate::session_auto::add_return_track(&mut self.project, name, effect_kind)
            }
            Command::AddBusTrack { name } => {
                crate::session_routing::add_bus_track(&mut self.project, name)
            }
            Command::SetTrackBusTarget {
                track_id,
                bus_target,
            } => crate::session_routing::set_track_bus_target(
                &mut self.project,
                track_id,
                bus_target,
            ),
            Command::ToggleTrackFreeze { track_id } => {
                crate::session_routing::toggle_track_freeze(&mut self.project, track_id)
            }
            Command::ImportAudioClip {
                track_id,
                file_path,
                name,
                start_beat,
                duration_beats,
            } => crate::session_routing::import_audio_clip(
                &mut self.project,
                track_id,
                file_path,
                name,
                start_beat,
                duration_beats,
            ),
            Command::RemoveAudioClip { track_id, clip_idx } => {
                crate::session_routing::remove_audio_clip(&mut self.project, track_id, clip_idx)
            }
            Command::SetAudioClipProps {
                track_id,
                clip_idx,
                gain,
                pitch_shift_semitones,
                harmonize_to_project_scale,
            } => crate::session_routing::set_audio_clip_props(
                &mut self.project,
                track_id,
                clip_idx,
                gain,
                pitch_shift_semitones,
                harmonize_to_project_scale,
            ),
            Command::SetTrackSend {
                source_track_id,
                target_return_id,
                amount,
            } => crate::session_auto::set_track_send(
                &mut self.project,
                source_track_id,
                target_return_id,
                amount,
            ),
            Command::ToggleTrackSendPreFader {
                source_track_id,
                target_return_id,
            } => crate::session_auto::toggle_track_send_pre_fader(
                &mut self.project,
                source_track_id,
                target_return_id,
            ),
            Command::ToggleTrackSendMute {
                source_track_id,
                target_return_id,
            } => crate::session_auto::toggle_track_send_mute(
                &mut self.project,
                source_track_id,
                target_return_id,
            ),
            Command::SetTrackMuteGroup { track_id, group } => {
                crate::session_auto::set_track_mute_group(&mut self.project, track_id, group)
            }
            Command::ToggleTrackDcBlock { track_id } => {
                crate::session_auto::toggle_track_dc_block(&mut self.project, track_id)
            }
            Command::ToggleTrackSoloSafe { track_id } => {
                crate::session_auto::toggle_track_solo_safe(&mut self.project, track_id)
            }
            Command::SetTrackSidechain {
                dest_track_id,
                source_track_id,
                threshold_db,
                ratio,
                release_ms,
                route_to_aux_input,
            } => crate::session_auto::set_track_sidechain(
                &mut self.project,
                dest_track_id,
                source_track_id,
                threshold_db,
                ratio,
                release_ms,
                route_to_aux_input,
            ),
            Command::DuplicateTrack { track_id } => {
                crate::session_auto::duplicate_track(&mut self.project, track_id)
            }
            Command::MoveTrack { from_idx, to_idx } => {
                crate::session_auto::move_track(&mut self.project, from_idx, to_idx)
            }
            Command::RemoveTrack { track_id } => {
                let removed_bus_name = self
                    .project
                    .tracks
                    .iter()
                    .find(|t| t.id == track_id && t.is_bus_track)
                    .map(|t| t.name.clone());
                let before = self.project.tracks.len();
                self.project.tracks.retain(|t| t.id != track_id);
                if self.project.tracks.len() == before {
                    return false;
                }
                self.project
                    .sidechain_routes
                    .retain(|r| r.source_track_id != track_id && r.dest_track_id != track_id);
                for t in &mut self.project.tracks {
                    t.sends.retain(|s| s.target_track_id != track_id);
                    if let Some(ref bus_name) = removed_bus_name {
                        if t.bus_target.as_deref() == Some(bus_name.as_str()) {
                            t.bus_target = None;
                            t.send_to_master = true;
                        }
                    }
                }
                true
            }
            Command::RenameTrack { track_id, name } => {
                let (old_name, is_bus) = {
                    let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id)
                    else {
                        return false;
                    };
                    if track.name == name {
                        return false;
                    }
                    let old = track.name.clone();
                    let bus = track.is_bus_track;
                    track.name = name.clone();
                    (old, bus)
                };
                if is_bus {
                    for t in &mut self.project.tracks {
                        if t.bus_target.as_deref() == Some(old_name.as_str()) {
                            t.bus_target = Some(name.clone());
                        }
                    }
                }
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
            Command::ClearAllMutes => crate::session_auto::clear_all_mutes(&mut self.project),
            Command::ClearAllSolos => crate::session_auto::clear_all_solos(&mut self.project),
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
            Command::SetTrackTrimDb {
                track_id,
                input_gain_db,
                output_gain_db,
            } => crate::session_routing::set_track_trim_db(
                &mut self.project,
                track_id,
                input_gain_db,
                output_gain_db,
            ),
            Command::SetTrackPanLaw { track_id, pan_law } => {
                crate::session_routing::set_track_pan_law(&mut self.project, track_id, pan_law)
            }
            Command::SetTrackComments { track_id, comments } => {
                crate::session_routing::set_track_comments(&mut self.project, track_id, comments)
            }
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
            Command::SetTrackTuningPreset {
                track_id,
                edo,
                scl_path,
                root_hz,
            } => crate::session_auto::set_track_tuning_preset(
                &mut self.project,
                track_id,
                edo,
                scl_path,
                root_hz,
            ),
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
                crate::session_devices::add_device(&mut self.project, target, kind)
            }
            Command::RemoveDevice { target, node_idx } => {
                crate::session_devices::remove_device(&mut self.project, target, node_idx)
            }
            Command::MoveDevice {
                target,
                from_idx,
                to_idx,
            } => crate::session_devices::move_device(&mut self.project, target, from_idx, to_idx),
            Command::DuplicateDevice { target, node_idx } => {
                crate::session_devices::duplicate_device(&mut self.project, target, node_idx)
            }
            Command::ResetDeviceParams { target, node_idx } => {
                crate::session_devices::reset_device_params(&mut self.project, target, node_idx)
            }
            Command::SetDeviceParam {
                target,
                node_idx,
                param,
                value,
            } => crate::session_devices::set_device_param(
                &mut self.project,
                target,
                node_idx,
                param,
                value,
            ),
            Command::RemoveDeviceParam {
                target,
                node_idx,
                param,
            } => crate::session_devices::remove_device_param(
                &mut self.project,
                target,
                node_idx,
                param,
            ),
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
            Command::RandomizeClip {
                track_id,
                clip_idx,
                seed,
            } => crate::session_auto::randomize_clip(&mut self.project, track_id, clip_idx, seed),
            Command::DoubleClip { track_id, clip_idx } => {
                crate::session_auto::double_clip(&mut self.project, track_id, clip_idx)
            }
            Command::ReverseClip { track_id, clip_idx } => {
                crate::session_auto::reverse_clip(&mut self.project, track_id, clip_idx)
            }
            Command::HumanizeClip {
                track_id,
                clip_idx,
                seed,
            } => crate::session_auto::humanize_clip(&mut self.project, track_id, clip_idx, seed),
            Command::SetStepMicroShift {
                track_id,
                clip_idx,
                step_idx,
                micro_shift,
            } => crate::session_auto::set_step_micro_shift(
                &mut self.project,
                track_id,
                clip_idx,
                step_idx,
                micro_shift,
            ),
            Command::SetStepParamLock {
                track_id,
                clip_idx,
                step_idx,
                param,
                value,
            } => crate::session_auto::set_step_param_lock(
                &mut self.project,
                track_id,
                clip_idx,
                step_idx,
                param,
                value,
            ),
            Command::PasteClipSteps {
                track_id,
                clip_idx,
                steps,
            } => {
                crate::session_auto::paste_clip_steps(&mut self.project, track_id, clip_idx, steps)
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
            Command::SetClipSwing {
                track_id,
                clip_idx,
                swing,
            } => crate::session_auto::set_clip_swing(&mut self.project, track_id, clip_idx, swing),
            Command::ApplyDeviceChain { target, kinds } => {
                crate::session_devices::apply_device_chain(&mut self.project, target, kinds)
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

    pub fn undo_count(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_count(&self) -> usize {
        self.redo_stack.len()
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
