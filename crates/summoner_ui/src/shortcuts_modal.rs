// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Compact keyboard shortcuts & quick-workflow reference modal.

use crate::theme;
use egui::{Context, RichText};

const SHORTCUTS: &[(&str, &str)] = &[
    ("Space", "Play / Stop transport"),
    ("Home", "Stop and rewind to bar 1"),
    ("L", "Toggle transport loop"),
    ("R", "Arm / disarm live overdub recording"),
    ("M / S", "Mute / Solo selected track (off in Keys mode)"),
    (
        "Keys (A–K / Z,X)",
        "Play laptop keyboard piano / shift octave",
    ),
    ("1 / 2 / 3", "Switch Sequencer / Mixer / Devices"),
    ("Tab", "Cycle Sequencer > Mixer > Devices"),
    ("Ctrl+N", "New session"),
    ("Ctrl+Z", "Undo last edit"),
    ("Ctrl+Y / Ctrl+Shift+Z", "Redo edit"),
    ("Ctrl+S / Ctrl+Shift+S", "Save / Save As project (.toml)"),
    ("Ctrl+O", "Open project (.toml)"),
    ("Ctrl+E", "Export audio (WAV / FLAC / MP3 / OGG / AIFF)"),
    ("F1", "Toggle this shortcuts guide"),
    ("F2", "Toggle Lua Scripts & Automation modal"),
    ("F3", "Toggle Sample Packs & Assets manager"),
    ("F4", "Toggle History, Git Branches & Project Doctor"),
    (
        "Double-click slider",
        "Reset fader, pan, width, or device param",
    ),
    ("Drag on Timeline ruler", "Seek playhead"),
    ("Drag on Clip block", "Move clip horizontally"),
    ("Drag on Step / Piano Roll", "Paint active notes"),
    (
        "Right-click Auto / Marker",
        "Delete breakpoint or section marker",
    ),
];

/// Render the Shortcuts reference window when `open` is true.
pub fn show(ctx: &Context, open: &mut bool) {
    let pal = theme::palette(ctx);
    if !*open {
        return;
    }
    egui::Window::new("Shortcuts & Tips")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .default_width(380.0)
        .show(ctx, |ui| {
            egui::Grid::new("shortcuts_grid")
                .num_columns(2)
                .spacing([18.0, 6.0])
                .striped(true)
                .show(ui, |ui| {
                    for &(key, desc) in SHORTCUTS {
                        ui.label(RichText::new(key).monospace().strong().color(pal.accent));
                        ui.label(RichText::new(desc).color(pal.text));
                        ui.end_row();
                    }
                });
        });
}
