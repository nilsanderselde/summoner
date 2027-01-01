// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Summoner UI: a thin, intuitive egui shell over `summoner_project` with
//! three main views: Sequencer, Mixer, and Devices.

pub mod catalog;
pub mod catalog_defaults;
pub mod catalog_music;
pub mod catalog_params;
pub mod command;
pub mod patterns;
pub mod preset_catalog;
pub mod session;
mod session_articulation;
mod session_assets;
mod session_audio_ops;
mod session_auto;
pub mod session_chords;
mod session_clips;
mod session_devices;
mod session_dispatch;
mod session_doctor;
mod session_graph;
mod session_interop;
mod session_routing;
mod session_scripts;
mod session_starter;
mod session_timeline;
mod session_tracks;

#[cfg(feature = "gui")]
mod analyzer;
#[cfg(feature = "gui")]
mod app;
#[cfg(feature = "gui")]
mod app_actions;
#[cfg(feature = "gui")]
mod app_input;
#[cfg(feature = "gui")]
mod assets_modal;
#[cfg(feature = "gui")]
mod audio_clip_bar;
#[cfg(feature = "gui")]
mod audio_settings;
#[cfg(feature = "gui")]
mod automation_view;
#[cfg(feature = "gui")]
mod device_mod;
#[cfg(feature = "gui")]
mod devices;
#[cfg(feature = "gui")]
mod export_settings;
#[cfg(feature = "gui")]
mod file_dialog;
#[cfg(feature = "gui")]
mod history_modal;
#[cfg(feature = "gui")]
mod knob;
#[cfg(feature = "gui")]
mod lua_modal;
#[cfg(feature = "gui")]
mod mini_keyboard;
#[cfg(feature = "gui")]
mod mixer;
#[cfg(feature = "gui")]
mod mixer_master;
#[cfg(feature = "gui")]
mod mixer_routing;
#[cfg(feature = "gui")]
mod mixer_strip;
#[cfg(feature = "gui")]
mod node_graph_ui;
#[cfg(feature = "gui")]
mod piano_roll;
#[cfg(feature = "gui")]
mod piano_roll_tools;
#[cfg(feature = "gui")]
mod plugin_ui;
#[cfg(feature = "gui")]
mod preset_browser;
#[cfg(feature = "gui")]
mod scope;
#[cfg(feature = "gui")]
mod sequencer;
#[cfg(feature = "gui")]
mod shortcuts_modal;
#[cfg(feature = "gui")]
mod sidebar;
#[cfg(feature = "gui")]
mod step_grid;
#[cfg(feature = "gui")]
mod theme;
#[cfg(feature = "gui")]
mod timeline;
#[cfg(feature = "gui")]
mod timeline_markers;
#[cfg(feature = "gui")]
mod transport;

#[cfg(all(test, feature = "gui"))]
mod ui_smoke_tests;
#[cfg(all(test, feature = "gui"))]
mod ui_smoke_tests_ext;

/// Open the UI window for `project` (blocks until closed).
#[cfg(feature = "gui")]
pub fn launch(
    project: summoner_project::schema::ProjectConfig,
    path: Option<std::path::PathBuf>,
) -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 840.0])
            .with_min_inner_size([960.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Summoner",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx, theme::ThemeMode::Dark);
            Ok(Box::new(app::App::new(project, path)))
        }),
    )
    .map_err(|e| e.to_string())
}
