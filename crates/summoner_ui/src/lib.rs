// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Summoner UI: a thin egui shell over `summoner_project`. The project is the
//! only source of truth; the UI holds ephemeral state only.

#[cfg(feature = "gui")]
mod app;
#[cfg(feature = "gui")]
mod theme;

/// Open the UI window for `project` (blocks until closed).
#[cfg(feature = "gui")]
pub fn launch(project: summoner_project::schema::ProjectConfig) -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Summoner",
        options,
        Box::new(|cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(app::App::new(project)))
        }),
    )
    .map_err(|e| e.to_string())
}
