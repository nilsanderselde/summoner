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
use summoner_project::schema::{NodeConfig, ProjectConfig, SequenceConfig, TrackConfig};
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
            Command::SetReferenceTrack(track_id) => {
                crate::session_routing::set_reference_track(&mut self.project, track_id)
            }
            Command::ToggleReferenceAb => {
                crate::session_routing::toggle_reference_ab(&mut self.project)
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
            Command::SetAudioClipTiming {
                track_id,
                clip_idx,
                start_beat,
                duration_beats,
            } => crate::session_routing::set_audio_clip_timing(
                &mut self.project,
                track_id,
                clip_idx,
                start_beat,
                duration_beats,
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
                if self.project.reference_track_id == Some(track_id) {
                    self.project.reference_track_id = None;
                    self.project.reference_ab_active = false;
                }
                self.project
                    .sidechain_routes
                    .retain(|r| r.source_track_id != track_id && r.dest_track_id != track_id);
                self.project
                    .modulation_links
                    .retain(|m| m.source_track_id != track_id && m.dest_track_id != track_id);
                for mb in &mut self.project.macro_bindings {
                    mb.targets.retain(|t| t.track_id != track_id);
                }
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
            Command::SetTrackMidiChannel { track_id, channel } => {
                crate::session_routing::set_track_midi_channel(&mut self.project, track_id, channel)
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
            Command::ApplyChordProgression {
                root_note,
                chords,
                bar_beats,
            } => crate::session_auto::apply_chord_progression(
                &mut self.project,
                root_note,
                chords,
                bar_beats,
            ),
            Command::ClearChordTrack => crate::session_auto::clear_chord_track(&mut self.project),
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
            } => crate::session_clips::add_clip(
                &mut self.project,
                track_id,
                start_beat,
                steps,
                step_division,
            ),
            Command::DuplicateClip { track_id, clip_idx } => {
                crate::session_clips::duplicate_clip(&mut self.project, track_id, clip_idx)
            }
            Command::RemoveClip { track_id, clip_idx } => {
                crate::session_clips::remove_clip(&mut self.project, track_id, clip_idx)
            }
            Command::SetClipTiming {
                track_id,
                clip_idx,
                start_beat,
                step_division,
            } => crate::session_clips::set_clip_timing(
                &mut self.project,
                track_id,
                clip_idx,
                start_beat,
                step_division,
            ),
            Command::ResizeClipSteps {
                track_id,
                clip_idx,
                num_steps,
            } => crate::session_clips::resize_clip_steps(
                &mut self.project,
                track_id,
                clip_idx,
                num_steps,
            ),
            Command::ToggleStep {
                track_id,
                clip_idx,
                step_idx,
            } => crate::session_clips::toggle_step(&mut self.project, track_id, clip_idx, step_idx),
            Command::ToggleStepMute {
                track_id,
                clip_idx,
                step_idx,
            } => crate::session_clips::toggle_step_mute(
                &mut self.project,
                track_id,
                clip_idx,
                step_idx,
            ),
            Command::SetStepNote {
                track_id,
                clip_idx,
                step_idx,
                note,
            } => crate::session_clips::set_step_note(
                &mut self.project,
                track_id,
                clip_idx,
                step_idx,
                note,
            ),
            Command::SetStepVelocity {
                track_id,
                clip_idx,
                step_idx,
                velocity,
            } => crate::session_clips::set_step_velocity(
                &mut self.project,
                track_id,
                clip_idx,
                step_idx,
                velocity,
            ),
            Command::SetStepGate {
                track_id,
                clip_idx,
                step_idx,
                gate,
            } => crate::session_clips::set_step_gate(
                &mut self.project,
                track_id,
                clip_idx,
                step_idx,
                gate,
            ),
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
            Command::SetParamModulation {
                dest_track_id,
                dest_node_idx,
                param_id,
                source_track_id,
                min,
                max,
                depth,
                inverted,
                mode,
            } => crate::session_routing::set_param_modulation(
                &mut self.project,
                dest_track_id,
                dest_node_idx,
                param_id,
                source_track_id,
                min,
                max,
                depth,
                inverted,
                mode,
            ),
            Command::AddMacro { name } => {
                crate::session_routing::add_macro(&mut self.project, name)
            }
            Command::RenameMacro { macro_idx, name } => {
                crate::session_routing::rename_macro(&mut self.project, macro_idx, name)
            }
            Command::RemoveMacro { macro_idx } => {
                crate::session_routing::remove_macro(&mut self.project, macro_idx)
            }
            Command::SetMacroValue { macro_idx, value } => {
                crate::session_routing::set_macro_value(&mut self.project, macro_idx, value)
            }
            Command::BindMacroTarget {
                macro_idx,
                track_id,
                node_idx,
                param_id,
                min,
                max,
                inverted,
            } => crate::session_routing::bind_macro_target(
                &mut self.project,
                macro_idx,
                track_id,
                node_idx,
                param_id,
                min,
                max,
                inverted,
            ),
            Command::UnbindMacroTarget {
                macro_idx,
                track_id,
                node_idx,
                param_id,
            } => crate::session_routing::unbind_macro_target(
                &mut self.project,
                macro_idx,
                track_id,
                node_idx,
                param_id,
            ),
            Command::SetStepActive {
                track_id,
                clip_idx,
                step_idx,
                active,
            } => crate::session_clips::set_step_active(
                &mut self.project,
                track_id,
                clip_idx,
                step_idx,
                active,
            ),
            Command::ClearClipSteps { track_id, clip_idx } => {
                crate::session_clips::clear_clip_steps(&mut self.project, track_id, clip_idx)
            }
            Command::TransposeClip {
                track_id,
                clip_idx,
                semitones,
            } => crate::session_clips::transpose_clip(
                &mut self.project,
                track_id,
                clip_idx,
                semitones,
            ),
            Command::RotateClipSteps {
                track_id,
                clip_idx,
                delta,
            } => crate::session_clips::rotate_clip_steps(
                &mut self.project,
                track_id,
                clip_idx,
                delta,
            ),
            Command::GeneratePattern {
                track_id,
                clip_idx,
                preset,
            } => crate::session_clips::generate_pattern(
                &mut self.project,
                track_id,
                clip_idx,
                preset,
            ),
            Command::ApplyVelocityShape {
                track_id,
                clip_idx,
                shape,
            } => crate::session_clips::apply_velocity_shape(
                &mut self.project,
                track_id,
                clip_idx,
                shape,
            ),
            Command::GenerateEuclidean {
                track_id,
                clip_idx,
                pulses,
                rotation,
            } => crate::session_clips::generate_euclidean(
                &mut self.project,
                track_id,
                clip_idx,
                pulses,
                rotation,
            ),
            Command::RandomizeClip {
                track_id,
                clip_idx,
                seed,
            } => crate::session_auto::randomize_clip(&mut self.project, track_id, clip_idx, seed),
            Command::DoubleClip { track_id, clip_idx } => {
                crate::session_auto::double_clip(&mut self.project, track_id, clip_idx)
            }
            Command::SplitClip { track_id, clip_idx } => {
                crate::session_clips::split_clip(&mut self.project, track_id, clip_idx)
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
            Command::SetStepPitchOffset {
                track_id,
                clip_idx,
                step_idx,
                pitch_offset,
            } => crate::session_auto::set_step_pitch_offset(
                &mut self.project,
                track_id,
                clip_idx,
                step_idx,
                pitch_offset,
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
            } => crate::session_clips::rename_clip(&mut self.project, track_id, clip_idx, name),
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
            Command::ReplaceDeviceNodes { target, nodes } => {
                crate::session_devices::replace_device_nodes(&mut self.project, target, nodes)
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

#[cfg(test)]
#[path = "session_tests_ext.rs"]
mod tests_ext;
