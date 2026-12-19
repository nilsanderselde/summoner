use eframe::egui;
use std::path::PathBuf;
use std::sync::Arc;
use summoner_core::param_bus::ParamBus;
use summoner_project::schema::ProjectConfig;

use crate::command_palette::CommandPalette;
use crate::stage_view::{show_stage_view, StageView};
use crate::views::arranger::show_arranger;
use crate::views::macro_rack::show_macro_rack;
use crate::views::mixer::show_mixer;
use crate::views::node_graph::{show_node_graph, NodeGraphState};
use crate::views::piano_roll::{show_piano_roll, PianoRollState, Viewport};
use summoner_core::graph::NodeGraph;
use summoner_core::transport::Transport;
use summoner_harmony::edo::EdoTuning;
use summoner_sequencer::automation::AutomationRegistry;
use summoner_sequencer::automation_timeline::AutomationTimeline;

use summoner_harmony::bus::HarmonicContext;

use crate::visualizer::{Oscilloscope, SpectrumAnalyzer};
use std::collections::HashMap;

#[derive(PartialEq, Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub enum ViewMode {
    #[default]
    Arranger,
    PianoRoll(u64),
    NodeGraph(u64),
    Mixer,
    Performance,
    CoProducer,
    ModernStudio,
}

pub use crate::app_state::*;

pub struct SummonerApp {
    pub project: ProjectConfig,
    pub project_path: Option<PathBuf>,
    pub param_bus: Arc<ParamBus>,
    pub transport_running: bool,
    pub playhead_beat: f64,
    pub current_beat: f64,
    pub pixels_per_beat: f32,
    pub current_view: ViewMode,
    pub node_graph_state: NodeGraphState,
    pub piano_roll_state: PianoRollState,
    pub dummy_graph: NodeGraph,
    pub recording_all: bool,
    pub selected_track_id: Option<u64>,
    pub stage_view: StageView,
    pub command_palette: CommandPalette,
    pub automation_registry: AutomationRegistry,
    pub automation_timeline: AutomationTimeline,
    pub transport: Transport,
    pub show_rack: bool,
    pub oscilloscope_buffers: HashMap<u64, Arc<Oscilloscope>>,
    pub spectrum_analyzer: SpectrumAnalyzer,
    pub show_about_dialog: bool,
    pub status_message: Option<String>,
    pub grid_division: f64,
    pub track_header_width: f32,
    pub macro_rack_height: f32,
    pub waveform_cache: crate::waveform_cache::WaveformCache,
    pub midi_learn_mode: bool,
    pub midi_learn_target: Option<String>,
    pub dark_theme: bool,
    pub show_shortcuts_modal: bool,
    pub shortcut_search_query: String,
    pub is_rendering: bool,
    pub progress_message: Option<(String, f32)>,
    pub harmonic_context: HarmonicContext,
    pub show_scala_browser_modal: bool,
    pub scala_browser_state: crate::views::scala_browser::ScalaBrowserState,
    pub cpu_usage: f32,
    // Tier 20 Onboarding & UX fields (Steps 408-416)
    pub show_first_run_wizard: bool,
    pub wizard_step: usize,
    pub wizard_project_name: String,
    pub wizard_bpm: f64,
    pub wizard_track_type: String,
    pub wizard_preset: String,
    pub show_tutorial_tooltips: bool,
    pub show_tips_modal: bool,
    pub show_user_manual_modal: bool,
    pub user_manual: summoner_project::user_manual::UserManual,
    pub help_search_query: String,
    pub selected_help_topic_id: String,
    pub current_tip_index: usize,
    pub beginner_mode: bool,
    pub show_crash_recovery_dialog: bool,
    pub last_auto_save: std::time::Instant,
    pub auto_save_interval_secs: u64,
    pub recent_projects: Vec<PathBuf>,
    pub co_producer_state: crate::views::co_producer::CoProducerState,
    pub patch_browser_state: crate::views::patch_browser::PatchBrowserState,
    pub show_patch_browser: bool,
    pub high_contrast_mode: bool,
    pub colorblind_mode: crate::views::theme_customizer::ColorblindMode,
    pub ui_scale: f32,
    pub font_size: f32,
    pub reduce_motion: bool,
    pub keyboard_navigation: bool,
    pub show_accessibility_modal: bool,
    // Tier 32 fields (Steps 577, 579)
    pub tempo_tap_times: std::collections::VecDeque<std::time::Instant>,
    pub min_bpm: f64,
    pub max_bpm: f64,

    // Tier 33 fields (Steps 816, 817, 818, 819, 820, 821-840)
    pub show_go_to_bar_modal: bool,
    pub go_to_bar_input: String,
    pub half_speed_playback: bool,
    pub metronome_enabled: bool,
    pub show_virtual_keyboard: bool,
    pub window_pos: Option<[f32; 2]>,
    pub window_size: Option<[f32; 2]>,
    pub multi_monitor_enabled: bool,
    pub detached_panels: Vec<String>,
    pub panel_dock_edge: String,
    pub snap_to_edges: bool,
    pub dragged_clip_info: Option<(u64, usize)>,
    pub dragged_preset_id: Option<String>,
    pub show_project_notes_panel: bool,
    pub project_notes_text: String,
    pub last_share_action_message: Option<String>,
    // Tier 45 fields (Steps 1223, 1224, 1226)
    pub display_mode: GuiDisplayMode,
    pub live_session_recorder: summoner_dsp::LiveSessionRecorder,
    pub spectrogram_art_engine: summoner_dsp::SpectrogramArtEngine,
    pub visualizer_engine: summoner_dsp::VisualizerIntegrationEngine,
    // Tier 47 fields (Steps 1261-1270)
    pub audio_driver_panel: crate::visualizer::AudioDriverSelectorPanel,
    pub show_audio_driver_modal: bool,
    pub ebu_r128_meter: summoner_dsp::EbuR128LoudnessMeter,
    pub peak_headroom_analyzer: summoner_dsp::PeakHeadroomAnalyzer,
    pub show_loudness_meter_panel: bool,
    pub mpe_editor: summoner_core::mpe::MpeExpressionCurveEditor,
    pub show_mpe_editor_modal: bool,
    pub show_backup_manager_modal: bool,
    pub style_transfer_renderer: summoner_dsp::neural_dsp::NeuralAudioStyleTransferPreviewRenderer,
    pub style_transfer_preset: summoner_dsp::neural_dsp::AudioStylePreset,
    pub style_transfer_mix: f32,
    pub show_style_transfer_modal: bool,
    pub spectral_eq: summoner_dsp::MultiChannelSpectralEqualizerNode,
    pub show_spectral_eq_modal: bool,
    // Tier 48 fields (Steps 1281-1300)
    pub docking_manager: crate::docking_layout::DockingLayoutManager,
    pub show_docking_layout_modal: bool,
    pub patch_matrix: crate::patch_matrix::PatchMatrixView,
    pub show_patch_matrix_modal: bool,
    pub oscilloscope_view: crate::oscilloscope_view::OscilloscopeView,
    pub show_oscilloscope_modal: bool,
    pub transport_bar: crate::transport_bar::TransportBarView,
    pub show_transport_bar: bool,
    pub show_touch_controls_modal: bool,
    // Tier 49 fields (Steps 1301-1310)
    pub spatial_panner: crate::views::spatial_panner_view::SpatialPannerView,
    pub show_spatial_panner_modal: bool,
    pub sample_editor: crate::views::sample_editor_view::SampleEditorView,
    pub show_sample_editor_modal: bool,
    pub theme_customizer: crate::views::theme_customizer::ThemeCustomizerView,
    pub show_theme_customizer_modal: bool,
    pub hud_overlay: crate::hud_overlay::HudOverlayView,
    pub show_hud_overlay: bool,
    // Tier 50 fields (Steps 1321-1330)
    pub live_macro_rack: crate::views::live_macro_rack::LiveMacroRackView,
    pub show_live_macro_rack_modal: bool,
    pub spectrogram_3d: crate::views::spectrogram_3d_view::Spectrogram3DView,
    pub show_spectrogram_3d_modal: bool,
    pub keybinding_editor: crate::views::keybinding_editor::KeybindingEditorView,
    pub show_keybinding_editor_modal: bool,
    pub meter_bridge: crate::views::meter_bridge_view::MeterBridgeView,
    pub show_meter_bridge_modal: bool,
    pub dpi_scale_panel: crate::views::dpi_scale_panel::DpiScalePanelView,
    pub show_dpi_scale_panel_modal: bool,
    pub award_winning_view: crate::views::award_winning_gui_view::AwardWinningGuiView,
    pub audio_engine: Option<summoner_engine::LiveEngineHandle>,
    pub audio_recorder: summoner_engine::recorder::AudioRecorder,
    pub midi_recorder: summoner_engine::midi_recorder::MidiRecorder,
    pub preview_runner: summoner_engine::graph::GraphRunner,
    pub synced_graph_track_id: Option<u64>,
    pub session_dag: summoner_project::git_dag::GitSessionDag,
    pub show_preferences_window: bool,
    pub preferences_state: crate::param_controls::PreferencesState,
    pub screenshot_tour: Option<screenshot_tour::ScreenshotTourState>,
}

mod actions;
mod modals;
pub mod screenshot_tour;
mod shortcuts;
mod update;

impl eframe::App for SummonerApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_gui_state();
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.award_winning_view.is_plugin_host_hud_open()
            || self
                .award_winning_view
                .plugin_host_view
                .cached_os_parent_handle
                == 0
        {
            self.award_winning_view
                .plugin_host_view
                .sync_parent_window(frame);
        }
        self.render_ui_frame(ctx);
    }
}

impl SummonerApp {
    /// Render one full application frame into an `egui::Context` (used by `eframe::App::update` and tests).
    pub fn render_ui_frame(&mut self, ctx: &egui::Context) {
        self.handle_frame_prelude_and_shortcuts(ctx);
        self.handle_command_palette_and_transport(ctx);
        self.render_top_menu_and_modals(ctx);

        // Bottom transport panel
        egui::TopBottomPanel::bottom("transport_panel").show(ctx, |ui| {
            // Shift+R toggle Record All
            if ctx.input(|i| i.modifiers.shift && i.key_pressed(egui::Key::R)) {
                if self.recording_all {
                    self.stop_recording_session();
                } else {
                    self.start_recording_session();
                }
            }

            ui.horizontal(|ui| {
                if ui
                    .button(if self.transport_running {
                        "⏹ Stop"
                    } else {
                        "▶ Play"
                    })
                    .clicked()
                {
                    self.transport_running = !self.transport_running;
                    if !self.transport_running && self.recording_all {
                        self.stop_recording_session();
                    }
                }

                let mut record_btn = ui.button(if self.recording_all {
                    "REC Recording All"
                } else {
                    "REC Record All (Shift+R)"
                });
                if self.recording_all {
                    record_btn = record_btn.highlight();
                }
                if record_btn.clicked() {
                    if self.recording_all {
                        self.stop_recording_session();
                    } else {
                        self.start_recording_session();
                    }
                }

                ui.separator();

                ui.label(format!("Tempo: {:.1} BPM", self.project.transport.bpm));
                if ui.button("Tap Tempo (T)").clicked() {
                    self.tap_tempo();
                }
                ui.label("Min:");
                ui.add(
                    egui::DragValue::new(&mut self.min_bpm)
                        .speed(1.0)
                        .range(10.0..=100.0),
                );
                ui.label("Max:");
                ui.add(
                    egui::DragValue::new(&mut self.max_bpm)
                        .speed(1.0)
                        .range(100.0..=500.0),
                );
                self.project.transport.bpm =
                    self.project.transport.bpm.clamp(self.min_bpm, self.max_bpm);

                ui.separator();

                // Harmonic Context & Status Bar info
                let active_chord = self.harmonic_context.analyze_active_chord();
                let active_voices = self.harmonic_context.active_notes.len();
                let root_label = if self.harmonic_context.tuning.divisions == 12 {
                    const NAMES: [&str; 12] = [
                        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
                    ];
                    NAMES[(self.harmonic_context.root_note as usize) % 12].to_string()
                } else {
                    format!(
                        "{} ({}-EDO)",
                        self.harmonic_context.root_note, self.harmonic_context.tuning.divisions
                    )
                };
                ui.label(
                    egui::RichText::new(format!(
                        "♪ Chord: {} (Root: {}) | Voices: {}",
                        active_chord, root_label, active_voices
                    ))
                    .color(crate::theme::readable_accent(
                        ui,
                        egui::Color32::from_rgb(46, 204, 113),
                    )),
                );

                ui.separator();

                // CPU usage display (Step 381: green < 50%, yellow 50..80%, red > 80%)
                let cpu_color = if self.cpu_usage < 50.0 {
                    crate::theme::readable_accent(ui, egui::Color32::from_rgb(46, 204, 113))
                } else if self.cpu_usage < 80.0 {
                    crate::theme::readable_accent(ui, egui::Color32::from_rgb(241, 196, 15))
                } else {
                    crate::theme::readable_accent(ui, egui::Color32::from_rgb(231, 76, 60))
                };
                ui.label(
                    egui::RichText::new(format!("CPU: {:.1}%", self.cpu_usage)).color(cpu_color),
                );

                ui.separator();

                // Status bar & MIDI Learn indicator (steps 307, 317, 318)
                if self.midi_learn_mode {
                    ui.label(
                        egui::RichText::new("MIDI Learn Active")
                            .color(crate::theme::readable_accent(ui, egui::Color32::YELLOW)),
                    );
                    if ui.button("Cancel").clicked() {
                        self.midi_learn_mode = false;
                        self.midi_learn_target = None;
                    }
                } else if self.is_rendering {
                    ui.spinner();
                    ui.label("Rendering WAV audio...");
                } else if let Some(status) = &self.status_message {
                    ui.label(format!("Status: {}", status));
                } else {
                    ui.label("Ready");
                }

                if self.transport_running {
                    ctx.request_repaint();
                }
                if let Some(ref engine) = self.audio_engine {
                    engine.set_playing(self.transport_running);
                }
            });
        });

        // Left Side Panel: Patch Browser (hidden in ModernStudio which has its own Asset Browser)
        if self.show_patch_browser && self.current_view != ViewMode::ModernStudio {
            let track_copy = self
                .selected_track_id
                .and_then(|tid| self.project.tracks.iter_mut().find(|t| t.id == tid));
            let bus_ref = Arc::clone(&self.param_bus);
            let mut close_patch_browser = false;
            egui::SidePanel::left("patch_browser_side_panel")
                .default_width(250.0)
                .min_width(200.0)
                .max_width(300.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Patch Library").strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .small_button("×")
                                .on_hover_text("Close Patch Browser (Ctrl+B)")
                                .clicked()
                            {
                                close_patch_browser = true;
                            }
                        });
                    });
                    crate::views::patch_browser::show_patch_browser(
                        ui,
                        &mut self.patch_browser_state,
                        track_copy,
                        &bus_ref,
                    );
                });
            if close_patch_browser {
                self.show_patch_browser = false;
            }
        }

        // Docked Macro / Device Rack Panel above the bottom transport bar (Arranger & Mixer)
        if self.show_rack && matches!(self.current_view, ViewMode::Arranger | ViewMode::Mixer) {
            if let Some(tid) = self.selected_track_id {
                let osc = self.oscilloscope_buffers.get(&tid).map(|o| o.as_ref());
                let mut open_graph = false;
                if let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == tid) {
                    egui::TopBottomPanel::bottom("macro_rack_bottom_panel")
                        .resizable(true)
                        .default_height(255.0)
                        .min_height(215.0)
                        .max_height(340.0)
                        .show(ctx, |ui| {
                            egui::ScrollArea::vertical()
                                .id_source("macro_rack_panel_vscroll")
                                .show(ui, |ui| {
                                    show_macro_rack(ui, track, &self.param_bus, osc, &mut || {
                                        open_graph = true;
                                    });
                                });
                        });
                }
                if open_graph {
                    self.current_view = ViewMode::NodeGraph(tid);
                }
            }
        }

        // Central main view
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.current_view {
                ViewMode::Arranger => {
                    if self.show_tutorial_tooltips {
                        egui::Frame::none()
                            .fill(crate::theme::tinted_surface(
                                ui,
                                egui::Color32::from_rgb(56, 189, 248),
                            ))
                            .rounding(4.0)
                            .inner_margin(6.0)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("Arranger Tip: Drag clips to reorder | Shift+Scroll to pan | Ctrl+Scroll to zoom | Double click clip to edit notes")
                                            .color(crate::theme::readable_accent(
                                                ui,
                                                egui::Color32::from_rgb(56, 189, 248),
                                            )),
                                    );
                                });
                            });
                        ui.add_space(4.0);
                    }
                    if let Some(target_view) = show_arranger(
                        ui,
                        &mut self.project,
                        &mut self.selected_track_id,
                        &mut self.playhead_beat,
                        self.transport_running,
                        &mut self.pixels_per_beat,
                        Some(&self.automation_timeline),
                        &mut self.grid_division,
                        &mut self.track_header_width,
                        &mut self.waveform_cache,
                        Some(&self.oscilloscope_buffers),
                    ) {
                        self.current_view = target_view;
                    }
                }
                ViewMode::PianoRoll(track_id) => {
                    if let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) {
                        let (steps_len, step_div) = {
                            let sequence = track.sequence.get_or_insert_with(|| {
                                summoner_project::schema::SequenceConfig {
                                    start_beat: 0.0,
                                    step_division: 16.0,
                                    clip_color: None,
                                    clip_name: None,
                                    name: "Pattern Clip".to_string(),
                                    is_unique: true,
                                    steps: vec![
                                        summoner_project::schema::TrackerStepConfig {
                                            note: 60.0,
                                            velocity: 0.8,
                                            gate: 0.5,
                                            probability: 1.0,
                                            ratchet: 1,
                                            micro_shift: 0,
                                            swing: 0.0,
                                            pan: 0.0,
                                            pitch_offset: 0.0,
                                            mpe_pitch_curve: Vec::new(),
                                            param_locks: std::collections::BTreeMap::new(),
                                            active: true,
                                            muted: false,
                                        };
                                        16
                                    ],
                                    ..Default::default()
                                }
                            });
                            (sequence.steps.len(), sequence.step_division)
                        };
                        let total_beats = ((steps_len as f64)
                            / (step_div / 4.0).max(0.25))
                        .ceil()
                        .max(4.0) as usize;
                        let _ = crate::views::piano_roll::harmony_mpe::render_chord_and_tuning_bar(
                            ui,
                            &mut self.project.transport,
                            track,
                            total_beats.max(16) as f64,
                            40.0,
                        );
                        ui.add_space(4.0);
                        let lanes = &self.project.automation_lanes;
                        let transport = &self.project.transport;
                        self.piano_roll_state.sync_per_beat_scale_automation(
                            lanes,
                            track,
                            transport,
                            total_beats,
                        );
                        let tuning = EdoTuning::new(
                            track.tuning_edo.unwrap_or(12).clamp(1, u16::MAX as u32) as u16,
                            track.tuning_root_hz.unwrap_or(440.0) as f64,
                            69.0,
                        );
                        let viewport = Viewport { width: ui.available_width(), height: ui.available_height() };
                        if let Some(sequence) = track.sequence.as_mut() {
                            show_piano_roll(ui, sequence, &tuning, &mut self.piano_roll_state, &viewport, Some(&self.harmonic_context));
                        }
                    } else {
                        ui.heading("Track not found");
                    }
                }
                ViewMode::NodeGraph(track_id) => {
                    if self.synced_graph_track_id != Some(track_id) {
                        self.sync_track_to_graph(track_id);
                    }
                    if self.show_tutorial_tooltips {
                        egui::Frame::none()
                            .fill(crate::theme::tinted_surface(
                                ui,
                                egui::Color32::from_rgb(56, 189, 248),
                            ))
                            .rounding(4.0)
                            .inner_margin(6.0)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("Node Graph Tip: Right-click background to add DSP nodes | Drag ports to connect | Right-click node to inspect")
                                            .color(crate::theme::readable_accent(
                                                ui,
                                                egui::Color32::from_rgb(56, 189, 248),
                                            )),
                                    );
                                });
                            });
                        ui.add_space(4.0);
                    }
                    let prev_nodes = self.dummy_graph.nodes.len();
                    let prev_edges = self.dummy_graph.edges.len();
                    let mut selected_edge = None;
                    let osc = self.oscilloscope_buffers.get(&track_id).map(|o| o.as_ref());
                    show_node_graph(ui, &mut self.dummy_graph, &mut self.node_graph_state, &mut selected_edge, osc);
                    if self.dummy_graph.nodes.len() != prev_nodes
                        || self.dummy_graph.edges.len() != prev_edges
                    {
                        self.sync_graph_to_track(track_id);
                    }
                }
                ViewMode::Mixer => {
                    if let Some((nav_tid, nav_kind)) = show_mixer(ui, &mut self.project, &mut self.selected_track_id, Some(&self.spectrum_analyzer)) {
                        match nav_kind.as_str() {
                            "dag" => {
                                self.selected_track_id = Some(nav_tid);
                                self.sync_track_to_graph(nav_tid);
                                self.current_view = ViewMode::NodeGraph(nav_tid);
                            }
                            "rack" => {
                                self.selected_track_id = Some(nav_tid);
                                self.show_rack = true;
                                self.current_view = ViewMode::ModernStudio;
                            }
                            "auto" => {
                                self.selected_track_id = Some(nav_tid);
                                self.show_rack = true;
                                self.current_view = ViewMode::ModernStudio;
                            }
                            _ => {}
                        }
                    }
                }
                ViewMode::Performance => {
                    show_stage_view(ui, &mut self.stage_view, &mut self.transport);
                }
                ViewMode::CoProducer => {
                    crate::views::co_producer::show_co_producer_panel(ui, &self.project, &mut self.co_producer_state);
                }
                ViewMode::ModernStudio => {
                    // Feed live oscilloscope data for selected track
                    if let Some(tid) = self.selected_track_id {
                        if let Some(osc) = self.oscilloscope_buffers.get(&tid) {
                            let data = osc.read_all();
                            self.award_winning_view.current_oscilloscope_samples = Some(data.to_vec());
                        }
                    }

                    self.award_winning_view.sync_with_project(
                        &mut self.project,
                        &mut self.playhead_beat,
                        &mut self.transport_running,
                        &mut self.selected_track_id,
                    );
                    self.award_winning_view.live_param_bus = Some(self.param_bus.clone());
                    self.award_winning_view.sync_with_param_bus(
                        &self.project,
                        &self.param_bus,
                        &mut self.automation_registry,
                        &mut self.automation_timeline,
                        self.playhead_beat,
                        self.recording_all,
                    );
                    if matches!(
                        self.award_winning_view
                            .device_rack_state
                            .selected_node_kind
                            .as_deref(),
                        Some("ChiptuneTrackerNode") | Some("ChiptuneTracker")
                    ) {
                        self.award_winning_view
                            .sync_chiptune_tracker_params(&self.param_bus);
                    }
                    if let Some(sel_id) = self.selected_track_id {
                        if let Some(tr) = self.project.tracks.iter().find(|t| t.id == sel_id) {
                            self.award_winning_view.inspector_state.voice_mode = tr.voice_mode;
                        }
                    }
                    self.award_winning_view
                        .show_with_project(ui, &mut self.project);
                    if let Some(new_mode) = self
                        .award_winning_view
                        .inspector_state
                        .requested_voice_mode_change
                        .take()
                    {
                        if let Some(sel_id) = self.selected_track_id {
                            if let Some(tr) =
                                self.project.tracks.iter_mut().find(|t| t.id == sel_id)
                            {
                                tr.voice_mode = new_mode;
                            }
                        }
                    }
                    if self.award_winning_view.top_bar_state.requested_undo {
                        self.award_winning_view.top_bar_state.requested_undo = false;
                        self.handle_undo();
                    }
                    if self.award_winning_view.top_bar_state.requested_redo {
                        self.award_winning_view.top_bar_state.requested_redo = false;
                        self.handle_redo();
                    }
                }
            }

            // Tier 33 Modal: Jump to Bar (Step 816)
            if self.show_go_to_bar_modal {
                egui::Window::new("Jump to Bar (Ctrl+G)")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label("Enter bar number:");
                        let response = ui.text_edit_singleline(&mut self.go_to_bar_input);
                        if (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) || ui.button("Jump").clicked() {
                            if let Ok(bar) = self.go_to_bar_input.trim().parse::<f64>() {
                                let target_beat = ((bar - 1.0).max(0.0)) * 4.0;
                                self.playhead_beat = target_beat;
                                self.current_beat = target_beat;
                                self.status_message = Some(format!("Jumped to bar {} (beat {:.1})", bar, target_beat));
                                self.show_go_to_bar_modal = false;
                            }
                        }
                        if ui.button("Cancel").clicked() {
                            self.show_go_to_bar_modal = false;
                        }
                    });
            }

            // Tier 33 Panel: Virtual MIDI Keyboard (Step 819)
            if self.show_virtual_keyboard {
                egui::Window::new("Virtual MIDI Keyboard (Ctrl+Shift+K)")
                    .collapsible(true)
                    .resizable(true)
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            let notes = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
                            for (idx, note) in notes.iter().enumerate() {
                                let is_black = note.contains('#');
                                let fill = if is_black { egui::Color32::from_rgb(40, 40, 50) } else { egui::Color32::from_rgb(220, 220, 230) };
                                let text_color = if is_black { egui::Color32::WHITE } else { egui::Color32::BLACK };
                                let btn = egui::Button::new(egui::RichText::new(*note).color(text_color).strong())
                                    .fill(fill)
                                    .min_size(egui::vec2(if is_black { 24.0 } else { 32.0 }, 70.0));
                                if ui.add(btn).clicked() {
                                    let midi_note = 60 + idx as u8;
                                    self.status_message = Some(format!("Virtual Key Pressed: {} (MIDI {})", note, midi_note));
                                }
                            }
                        });
                    });
            }
        });

        if self.current_view != ViewMode::ModernStudio {
            self.award_winning_view
                .show_global_huds(ctx, &mut self.project);
        }

        self.tick_screenshot_tour(ctx);
    }
}

#[cfg(test)]
mod tests;
