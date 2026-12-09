// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! GUI persistent state schema and lifecycle management.

use crate::app::ViewMode;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GuiState {
    pub current_view: ViewMode,
    pub selected_track_id: Option<u64>,
    pub show_rack: bool,
    pub pixels_per_beat: f32,
    #[serde(default = "default_macro_rack_height")]
    pub macro_rack_height: f32,
    #[serde(default = "default_track_header_width")]
    pub track_header_width: f32,
    #[serde(default = "default_dark_theme")]
    pub dark_theme: bool,
    #[serde(default = "default_true")]
    pub first_run: bool,
    #[serde(default)]
    pub beginner_mode: bool,
    #[serde(default)]
    pub recent_projects: Vec<PathBuf>,
    #[serde(default = "default_auto_save_interval")]
    pub auto_save_interval_secs: u64,
    #[serde(default = "default_true")]
    pub show_tutorial_tooltips: bool,
    #[serde(default)]
    pub high_contrast_mode: bool,
    #[serde(default)]
    pub colorblind_mode: crate::views::theme_customizer::ColorblindMode,
    #[serde(default = "default_ui_scale")]
    pub ui_scale: f32,
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    #[serde(default)]
    pub reduce_motion: bool,
    #[serde(default = "default_true")]
    pub keyboard_navigation: bool,
    #[serde(default)]
    pub window_pos: Option<[f32; 2]>,
    #[serde(default)]
    pub window_size: Option<[f32; 2]>,
    #[serde(default)]
    pub multi_monitor_enabled: bool,
    #[serde(default)]
    pub detached_panels: Vec<String>,
    #[serde(default = "default_panel_dock_edge")]
    pub panel_dock_edge: String,
    #[serde(default = "default_true")]
    pub snap_to_edges: bool,
    #[serde(default)]
    pub show_project_notes_panel: bool,
    #[serde(default)]
    pub audio_driver_panel: Option<crate::visualizer::AudioDriverSelectorPanel>,
    #[serde(default)]
    pub preferences_state: Option<crate::param_controls::PreferencesState>,
}

pub fn default_panel_dock_edge() -> String {
    "Left".to_string()
}

pub fn default_macro_rack_height() -> f32 {
    200.0
}
pub fn default_track_header_width() -> f32 {
    225.0
}
pub fn default_dark_theme() -> bool {
    true
}
pub fn default_ui_scale() -> f32 {
    1.0
}
pub fn default_true() -> bool {
    true
}
pub fn default_font_size() -> f32 {
    14.0
}
pub fn default_auto_save_interval() -> u64 {
    300
}

impl Default for GuiState {
    fn default() -> Self {
        Self {
            current_view: ViewMode::Arranger,
            selected_track_id: Some(1),
            show_rack: true,
            pixels_per_beat: 40.0,
            macro_rack_height: default_macro_rack_height(),
            track_header_width: default_track_header_width(),
            dark_theme: true,
            first_run: false,
            beginner_mode: false,
            recent_projects: Vec::new(),
            auto_save_interval_secs: default_auto_save_interval(),
            show_tutorial_tooltips: true,
            high_contrast_mode: false,
            colorblind_mode: crate::views::theme_customizer::ColorblindMode::None,
            ui_scale: default_ui_scale(),
            font_size: default_font_size(),
            reduce_motion: false,
            keyboard_navigation: true,
            window_pos: None,
            window_size: None,
            multi_monitor_enabled: false,
            detached_panels: Vec::new(),
            panel_dock_edge: default_panel_dock_edge(),
            snap_to_edges: true,
            show_project_notes_panel: false,
            audio_driver_panel: None,
            preferences_state: None,
        }
    }
}

#[cfg(test)]
std::thread_local! {
    static TEST_GUI_STATE_PATH: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// RAII test helper isolating `GuiState::load()` / `GuiState::save()` onto a per-test temp file
/// so parallel `cargo test -p summoner_gui` runs never contend on `.summoner_gui_state.toml` (`M2.4`).
#[cfg(test)]
pub struct ScopedGuiStateTestFile {
    prev: Option<PathBuf>,
    path: PathBuf,
}

#[cfg(test)]
impl ScopedGuiStateTestFile {
    pub fn new(label: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!(
            "summoner_gui_state_{}_{}_{:?}.toml",
            label,
            nanos,
            std::thread::current().id()
        ));
        let prev = TEST_GUI_STATE_PATH.with(|cell| cell.borrow_mut().replace(path.clone()));
        Self { prev, path }
    }
}

#[cfg(test)]
impl Drop for ScopedGuiStateTestFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        TEST_GUI_STATE_PATH.with(|cell| {
            *cell.borrow_mut() = self.prev.take();
        });
    }
}

impl GuiState {
    pub const STATE_FILE: &'static str = ".summoner_gui_state.toml";

    fn active_state_path() -> PathBuf {
        #[cfg(test)]
        {
            if let Some(override_path) = TEST_GUI_STATE_PATH.with(|cell| cell.borrow().clone()) {
                override_path
            } else {
                std::env::temp_dir().join(format!(
                    "summoner_gui_default_{}_{:?}.toml",
                    std::process::id(),
                    std::thread::current().id()
                ))
            }
        }
        #[cfg(not(test))]
        {
            summoner_core::paths::state_file(Self::STATE_FILE)
        }
    }

    pub fn load_from_path(path: &Path) -> Option<Self> {
        let content = std::fs::read_to_string(path).ok()?;
        toml::from_str(&content).ok()
    }

    pub fn load() -> Option<Self> {
        Self::load_from_path(&Self::active_state_path())
    }

    pub fn save_to_path(&self, path: &Path) {
        if let Ok(serialized) = toml::to_string(self) {
            let _ = std::fs::write(path, serialized);
        }
    }

    pub fn save(&self) {
        self.save_to_path(&Self::active_state_path());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GuiDisplayMode {
    SimpleMode,
    AdvancedMode,
}
