// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Native file picker dialogs via `rfd`.

use std::path::PathBuf;

/// Prompt the user to choose an existing Summoner `.toml` project file.
pub fn open_toml() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Open Summoner Project")
        .add_filter("Summoner Project", &["toml"])
        .pick_file()
}

/// Prompt the user for a destination `.toml` path to save the project.
pub fn save_toml(default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Save Summoner Project")
        .set_file_name(default_name)
        .add_filter("Summoner Project", &["toml"])
        .save_file()
}

/// Prompt the user for a destination `.wav` path for offline audio export.
pub fn export_wav(default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Export Audio (WAV)")
        .set_file_name(default_name)
        .add_filter("WAV Audio", &["wav"])
        .save_file()
}

/// Prompt the user for a folder to export per-track WAV stems into.
pub fn export_stems_dir() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Export Stems Folder")
        .pick_folder()
}
