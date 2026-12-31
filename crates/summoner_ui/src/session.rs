// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Pure project session state, undo/redo history, and command execution.

use crate::command::Command;
pub use crate::session_starter::starter_project;
use std::fs;
use std::path::{Path, PathBuf};
use summoner_project::schema::{ProjectConfig, SequenceConfig, TrackConfig};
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
        crate::session_dispatch::apply_command(&mut self.project, cmd)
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

#[cfg(test)]
#[path = "session_tests_m3.rs"]
mod tests_m3;

#[cfg(test)]
#[path = "session_tests_m5.rs"]
mod tests_m5;

#[cfg(test)]
#[path = "session_tests_m6.rs"]
mod tests_m6;
