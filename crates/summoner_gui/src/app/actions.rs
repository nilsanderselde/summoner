use super::*;

impl SummonerApp {
    pub fn new(project: ProjectConfig, param_bus: Arc<ParamBus>) -> Self {
        let sample_rate = project.transport.sample_rate;
        let bpm = project.transport.bpm;

        // Pre-register ParamIds for each track and node on the shared ParamBus
        for track in &project.tracks {
            let tid = track.id as u32;
            for p_idx in 0..64 {
                if param_bus
                    .get(summoner_core::param_bus::ParamId(tid * 1000 + p_idx))
                    .is_none()
                {
                    param_bus.register_shared(
                        summoner_core::param_bus::ParamId(tid * 1000 + p_idx),
                        0.5,
                    );
                }
            }
            for p_idx in 0..16 {
                if param_bus
                    .get(summoner_core::param_bus::ParamId(tid * 1000 + 100 + p_idx))
                    .is_none()
                {
                    param_bus.register_shared(
                        summoner_core::param_bus::ParamId(tid * 1000 + 100 + p_idx),
                        0.5,
                    );
                }
            }
        }

        let mut oscilloscope_buffers = HashMap::new();
        for track in &project.tracks {
            oscilloscope_buffers.insert(track.id, Arc::new(Oscilloscope::new()));
        }
        let spectrum_analyzer = SpectrumAnalyzer::new();
        let mut stage_view = StageView::new();
        stage_view.populate_from_project(&project);

        let lock_file = summoner_core::paths::state_file(".summoner_dirty.lock");
        let show_crash_recovery_dialog = lock_file.exists();
        let _ = std::fs::write(&lock_file, "dirty");

        let mut app = Self {
            project: project.clone(),
            project_path: None,
            param_bus: param_bus.clone(),
            transport_running: false,
            playhead_beat: 0.0,
            current_beat: 0.0,
            pixels_per_beat: 40.0,
            current_view: ViewMode::Arranger,
            node_graph_state: NodeGraphState::default(),
            piano_roll_state: PianoRollState::default(),
            dummy_graph: NodeGraph::new("Main Track", 64, 2),
            recording_all: false,
            selected_track_id: Some(1),
            stage_view,
            command_palette: CommandPalette::new(),
            automation_registry: AutomationRegistry::new(),
            automation_timeline: AutomationTimeline::new(),
            transport: Transport::new(sample_rate, bpm),
            show_rack: true,
            oscilloscope_buffers,
            spectrum_analyzer,
            show_about_dialog: false,
            status_message: None,
            grid_division: 0.25,
            track_header_width: 225.0,
            macro_rack_height: 200.0,
            waveform_cache: crate::waveform_cache::WaveformCache::new(),
            midi_learn_mode: false,
            midi_learn_target: None,
            dark_theme: true,
            show_shortcuts_modal: false,
            shortcut_search_query: String::new(),
            is_rendering: false,
            progress_message: None,
            harmonic_context: HarmonicContext::default(),
            show_scala_browser_modal: false,
            scala_browser_state: crate::views::scala_browser::ScalaBrowserState::default(),
            cpu_usage: 14.2,
            show_first_run_wizard: false,
            wizard_step: 0,
            wizard_project_name: "My First Track".to_string(),
            wizard_bpm: 120.0,
            wizard_track_type: "Synth Lead".to_string(),
            wizard_preset: "Default Sine".to_string(),
            show_tutorial_tooltips: true,
            show_tips_modal: false,
            show_user_manual_modal: false,
            user_manual: summoner_project::user_manual::UserManual::new(),
            help_search_query: String::new(),
            selected_help_topic_id: "sample_packs".to_string(),
            current_tip_index: 0,
            beginner_mode: false,
            show_crash_recovery_dialog,
            last_auto_save: std::time::Instant::now(),
            auto_save_interval_secs: 300,
            recent_projects: Vec::new(),
            patch_browser_state: crate::views::patch_browser::PatchBrowserState::default(),
            show_patch_browser: false,
            co_producer_state: crate::views::co_producer::CoProducerState::default(),
            high_contrast_mode: false,
            colorblind_mode: crate::views::theme_customizer::ColorblindMode::None,
            ui_scale: 1.0,
            font_size: 14.0,
            reduce_motion: false,
            keyboard_navigation: true,
            show_accessibility_modal: false,
            tempo_tap_times: std::collections::VecDeque::new(),
            min_bpm: 20.0,
            max_bpm: 300.0,
            show_go_to_bar_modal: false,
            go_to_bar_input: String::from("1"),
            half_speed_playback: false,
            metronome_enabled: false,
            show_virtual_keyboard: false,
            window_pos: None,
            window_size: None,
            multi_monitor_enabled: false,
            detached_panels: Vec::new(),
            panel_dock_edge: "Left".to_string(),
            snap_to_edges: true,
            dragged_clip_info: None,
            dragged_preset_id: None,
            show_project_notes_panel: false,
            project_notes_text: String::from(
                "# Project Notes\n\nAdd session notes, lyrics, or ideas here.",
            ),
            last_share_action_message: None,
            display_mode: GuiDisplayMode::SimpleMode,
            live_session_recorder: summoner_dsp::LiveSessionRecorder::new(),
            spectrogram_art_engine: summoner_dsp::SpectrogramArtEngine::new(
                summoner_dsp::SpectrogramArtConfig::default(),
            ),
            visualizer_engine: summoner_dsp::VisualizerIntegrationEngine::new(),
            audio_driver_panel: crate::visualizer::AudioDriverSelectorPanel::default(),
            show_audio_driver_modal: false,
            ebu_r128_meter: summoner_dsp::EbuR128LoudnessMeter::default(),
            peak_headroom_analyzer: summoner_dsp::PeakHeadroomAnalyzer::default(),
            show_loudness_meter_panel: false,
            mpe_editor: summoner_core::mpe::MpeExpressionCurveEditor::default(),
            show_mpe_editor_modal: false,
            show_backup_manager_modal: false,
            style_transfer_renderer:
                summoner_dsp::neural_dsp::NeuralAudioStyleTransferPreviewRenderer::new(),
            style_transfer_preset: summoner_dsp::neural_dsp::AudioStylePreset::VintageTape,
            style_transfer_mix: 0.5,
            show_style_transfer_modal: false,
            spectral_eq: summoner_dsp::MultiChannelSpectralEqualizerNode::new(sample_rate, 2, 8),
            show_spectral_eq_modal: false,
            docking_manager: crate::docking_layout::DockingLayoutManager::default(),
            show_docking_layout_modal: false,
            patch_matrix: crate::patch_matrix::PatchMatrixView::new(),
            show_patch_matrix_modal: false,
            oscilloscope_view: crate::oscilloscope_view::OscilloscopeView::new(),
            show_oscilloscope_modal: false,
            transport_bar: crate::transport_bar::TransportBarView::new(),
            show_transport_bar: true,
            show_touch_controls_modal: false,
            // Tier 49 (Steps 1301-1310)
            spatial_panner: crate::views::spatial_panner_view::SpatialPannerView::new(
                summoner_core::audio::ChannelLayout::Surround7_1_4,
            ),
            show_spatial_panner_modal: false,
            sample_editor: crate::views::sample_editor_view::SampleEditorView::new(),
            show_sample_editor_modal: false,
            theme_customizer: crate::views::theme_customizer::ThemeCustomizerView::new(),
            show_theme_customizer_modal: false,
            hud_overlay: crate::hud_overlay::HudOverlayView::new(),
            show_hud_overlay: false,
            // Tier 50 (Steps 1321-1330)
            live_macro_rack: crate::views::live_macro_rack::LiveMacroRackView::new(),
            show_live_macro_rack_modal: false,
            spectrogram_3d: crate::views::spectrogram_3d_view::Spectrogram3DView::new(),
            show_spectrogram_3d_modal: false,
            keybinding_editor: crate::views::keybinding_editor::KeybindingEditorView::new(
                crate::layout_math::OperatingSystem::current(),
            ),
            show_keybinding_editor_modal: false,
            meter_bridge: crate::views::meter_bridge_view::MeterBridgeView::new(),
            show_meter_bridge_modal: false,
            dpi_scale_panel: crate::views::dpi_scale_panel::DpiScalePanelView::new(
                crate::layout_math::OperatingSystem::current(),
            ),
            show_dpi_scale_panel_modal: false,
            award_winning_view: crate::views::award_winning_gui_view::AwardWinningGuiView::new(),
            audio_engine: None,
            audio_recorder: summoner_engine::recorder::AudioRecorder::new(sample_rate, bpm),
            midi_recorder: summoner_engine::midi_recorder::MidiRecorder::new(),
            preview_runner: summoner_engine::graph::GraphRunner::new(&project),
            synced_graph_track_id: None,
            session_dag: summoner_project::git_dag::GitSessionDag::new(
                project.clone(),
                "Summoner User",
            ),
            show_preferences_window: false,
            preferences_state: crate::param_controls::PreferencesState::default(),
            screenshot_tour: None,
        };
        app.award_winning_view.live_param_bus = Some(param_bus.clone());

        if let Some(state) = GuiState::load() {
            if let Some(pref) = state.preferences_state {
                app.preferences_state = pref;
            }
            app.current_view = state.current_view;
            app.selected_track_id = state.selected_track_id;
            app.show_rack = state.show_rack;
            app.pixels_per_beat = state.pixels_per_beat.clamp(10.0, 400.0);
            app.macro_rack_height = state.macro_rack_height.clamp(120.0, 400.0);
            app.track_header_width = state.track_header_width.clamp(210.0, 360.0);
            app.dark_theme = state.dark_theme;
            app.beginner_mode = state.beginner_mode;
            app.recent_projects = state.recent_projects;
            app.auto_save_interval_secs = state.auto_save_interval_secs;
            app.show_tutorial_tooltips = state.show_tutorial_tooltips;
            app.show_first_run_wizard = state.first_run;
            app.high_contrast_mode = state.high_contrast_mode;
            app.colorblind_mode = state.colorblind_mode;
            app.ui_scale = state.ui_scale.clamp(0.75, 2.5);
            app.font_size = state.font_size.clamp(11.0, 24.0);
            app.reduce_motion = state.reduce_motion;
            app.keyboard_navigation = state.keyboard_navigation;
            app.window_pos = state.window_pos;
            app.window_size = state.window_size;
            app.multi_monitor_enabled = state.multi_monitor_enabled;
            app.detached_panels = state.detached_panels;
            app.panel_dock_edge = state.panel_dock_edge;
            app.snap_to_edges = state.snap_to_edges;
            app.show_project_notes_panel = state.show_project_notes_panel;
            if let Some(panel) = state.audio_driver_panel {
                app.audio_driver_panel = panel;
            }
        } else {
            app.show_first_run_wizard = true;
        }

        app
    }

    pub fn rebuild_preview_runner(&mut self) {
        self.preview_runner = summoner_engine::graph::GraphRunner::new(&self.project);
        if let Some(ref engine) = self.audio_engine {
            engine.reload_project(self.project.clone());
        }
    }

    pub fn start_recording_session(&mut self) {
        let rec_dir = self
            .project_path
            .as_ref()
            .and_then(|p| p.parent())
            .map(|p| p.join("recordings"))
            .unwrap_or_else(|| {
                summoner_core::paths::AppDirs::current()
                    .data
                    .join("recordings")
            });
        let _ = std::fs::create_dir_all(&rec_dir);

        let sr = self.project.transport.sample_rate.max(1) as f64;
        let bpm = self.project.transport.bpm.max(1.0);
        let frames_per_beat = (sr * 60.0) / bpm;
        let start_frame = (self.playhead_beat * frames_per_beat).round().max(0.0) as u64;

        let mut armed_any = false;
        for track in &self.project.tracks {
            if track.record_armed {
                armed_any = true;
                let source = match track.hardware_input_channels {
                    Some((l, r)) if l == r => summoner_engine::recorder::AudioInputSource::Mono(l),
                    Some((l, r)) => summoner_engine::recorder::AudioInputSource::Stereo(l, r),
                    None => summoner_engine::recorder::AudioInputSource::Stereo(0, 1),
                };
                self.audio_recorder.arm_track(
                    track.id,
                    source,
                    &rec_dir,
                    &format!("track_{}", track.id),
                );
                self.midi_recorder.arm_track(track.id);
            } else {
                self.audio_recorder.disarm_track(track.id);
                self.midi_recorder.disarm_track(track.id);
            }
        }

        let loop_cfg = if self.project.loop_enabled
            && self.project.loop_end_beat > self.project.loop_start_beat
        {
            Some(summoner_engine::recorder::LoopRecordSettings {
                loop_enabled: true,
                loop_start_frame: (self.project.loop_start_beat * frames_per_beat)
                    .round()
                    .max(0.0) as u64,
                loop_end_frame: (self.project.loop_end_beat * frames_per_beat)
                    .round()
                    .max(0.0) as u64,
            })
        } else {
            None
        };

        if armed_any {
            self.audio_recorder
                .start_recording(start_frame, 0, None, loop_cfg);
            self.midi_recorder.start_recording(self.playhead_beat);
        }
        self.recording_all = true;
        self.transport_running = true;
        self.automation_registry.start_record_all();
        self.status_message = Some(if armed_any {
            "Recording armed audio/MIDI tracks and automation".to_string()
        } else {
            "Recording automation (no tracks record-armed)".to_string()
        });
    }

    pub fn stop_recording_session(&mut self) {
        self.recording_all = false;
        self.automation_registry.stop_record_all();

        let takes = self.audio_recorder.stop_recording();
        let mut existing_seqs = HashMap::new();
        for track in &self.project.tracks {
            if let Some(ref seq) = track.sequence {
                existing_seqs.insert(track.id, seq.clone());
            }
        }
        let recorded_midi = self
            .midi_recorder
            .stop_recording(self.playhead_beat, &existing_seqs);

        let bpm = self.project.transport.bpm.max(1.0);
        let mut committed_any = false;

        for take in takes {
            if take.total_frames == 0 {
                continue;
            }
            if let Some(track) = self
                .project
                .tracks
                .iter_mut()
                .find(|t| t.id == take.track_id)
            {
                let clip_idx = track.audio_clips.len() + 1;
                let clip_id = format!(
                    "rec_t{}_{}_take{}",
                    take.track_id, clip_idx, take.take_index
                );
                let clip_name = format!("{} Take {}", track.name, take.take_index);
                let clip = take.to_audio_clip_config(&clip_id, &clip_name, bpm);
                let asset_id = clip.asset_id.clone();
                let path_str = take.file_path.to_string_lossy().to_string();
                track.audio_clips.push(clip);
                self.project
                    .assets
                    .push(summoner_project::schema::AssetConfig {
                        id: asset_id,
                        hash: "recorded_take".to_string(),
                        path: path_str,
                        auto_slice: false,
                        slice_threshold: 0.15,
                    });
                committed_any = true;
            }
        }

        for (tid, seq) in recorded_midi {
            if !seq.steps.is_empty() {
                if let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == tid) {
                    track.sequence = Some(seq);
                    committed_any = true;
                }
            }
        }

        if committed_any {
            self.rebuild_preview_runner();
            self.commit_current_state("Record session takes");
            self.status_message = Some("Recorded takes committed to timeline".to_string());
        }
    }

    pub fn commit_current_state(&mut self, message: &str) {
        self.session_dag.commit(message, self.project.clone());
    }

    pub fn handle_undo(&mut self) {
        let mut handled = false;
        if let Some(ref path) = self.project_path {
            let dir = if path.is_dir() {
                path.clone()
            } else {
                path.parent()
                    .unwrap_or_else(|| std::path::Path::new("."))
                    .to_path_buf()
            };
            if let Ok(repo) = summoner_project::git_dag::open_or_init_repo(&dir) {
                if summoner_project::git_dag::undo(&repo).is_ok() {
                    self.load_session_from_path(dir.join("summoner_session.toml"));
                    self.status_message = Some("Undid micro-commit via Git".to_string());
                    handled = true;
                }
            }
        }
        if !handled {
            if let Some(state) = self.session_dag.undo() {
                self.project = state.clone();
                self.synced_graph_track_id = None;
                self.rebuild_preview_runner();
                self.status_message = Some("Undid mutation via session history".to_string());
            } else {
                self.status_message = Some("Undo: no parent commit in history".to_string());
            }
        }
    }

    pub fn handle_redo(&mut self) {
        let mut handled = false;
        if let Some(ref path) = self.project_path {
            let dir = if path.is_dir() {
                path.clone()
            } else {
                path.parent()
                    .unwrap_or_else(|| std::path::Path::new("."))
                    .to_path_buf()
            };
            if let Ok(repo) = summoner_project::git_dag::open_or_init_repo(&dir) {
                if summoner_project::git_dag::redo(&repo).is_ok() {
                    self.load_session_from_path(dir.join("summoner_session.toml"));
                    self.status_message = Some("Redid micro-commit via Git".to_string());
                    handled = true;
                }
            }
        }
        if !handled {
            if let Some(state) = self.session_dag.redo() {
                self.project = state.clone();
                self.synced_graph_track_id = None;
                self.rebuild_preview_runner();
                self.status_message = Some("Redid mutation via session history".to_string());
            } else {
                self.status_message = Some("Redo: no further history".to_string());
            }
        }
    }

    pub fn save_gui_state(&self) {
        let state = GuiState {
            current_view: self.current_view.clone(),
            selected_track_id: self.selected_track_id,
            show_rack: self.show_rack,
            pixels_per_beat: self.pixels_per_beat,
            macro_rack_height: self.macro_rack_height,
            track_header_width: self.track_header_width,
            dark_theme: self.dark_theme,
            first_run: self.show_first_run_wizard,
            beginner_mode: self.beginner_mode,
            recent_projects: self.recent_projects.clone(),
            auto_save_interval_secs: self.auto_save_interval_secs,
            show_tutorial_tooltips: self.show_tutorial_tooltips,
            high_contrast_mode: self.high_contrast_mode,
            colorblind_mode: self.colorblind_mode,
            ui_scale: self.ui_scale,
            font_size: self.font_size,
            reduce_motion: self.reduce_motion,
            keyboard_navigation: self.keyboard_navigation,
            window_pos: self.window_pos,
            window_size: self.window_size,
            multi_monitor_enabled: self.multi_monitor_enabled,
            detached_panels: self.detached_panels.clone(),
            panel_dock_edge: self.panel_dock_edge.clone(),
            snap_to_edges: self.snap_to_edges,
            show_project_notes_panel: self.show_project_notes_panel,
            audio_driver_panel: Some(self.audio_driver_panel.clone()),
            preferences_state: Some(self.preferences_state.clone()),
        };
        state.save();
        let _ = std::fs::remove_file(summoner_core::paths::state_file(".summoner_dirty.lock"));
    }

    pub fn apply_audio_settings(&mut self) {
        let out_device = self
            .audio_driver_panel
            .device_list
            .get(self.audio_driver_panel.selected_device_index)
            .cloned();
        let in_device = self
            .audio_driver_panel
            .input_device_list
            .get(self.audio_driver_panel.selected_input_device_index)
            .cloned();
        let backend = match self
            .audio_driver_panel
            .selected_driver_name
            .to_lowercase()
            .as_str()
        {
            "wasapi" => Some(summoner_core::audio_drivers::AudioDriverBackendType::Wasapi),
            "asio" => Some(summoner_core::audio_drivers::AudioDriverBackendType::Asio),
            "coreaudio" => Some(summoner_core::audio_drivers::AudioDriverBackendType::CoreAudio),
            "alsa" => Some(summoner_core::audio_drivers::AudioDriverBackendType::Alsa),
            "jack" => Some(summoner_core::audio_drivers::AudioDriverBackendType::Jack),
            "pipewire" => Some(summoner_core::audio_drivers::AudioDriverBackendType::PipeWire),
            _ => None,
        };
        let settings = summoner_engine::AudioEngineSettings {
            backend,
            wasapi_exclusive: self.audio_driver_panel.exclusive_mode,
            output_device_name: out_device,
            input_device_name: in_device,
            enable_input: self.audio_driver_panel.enable_input,
            midi_input_device_name: None,
            enable_midi: true,
            requested_sample_rate: Some(self.audio_driver_panel.sample_rate),
            requested_buffer_size: Some(self.audio_driver_panel.buffer_size as u32),
        };
        let new_handle = summoner_engine::spawn_live_engine_with_settings(
            &self.project,
            Arc::clone(&self.param_bus),
            self.transport_running,
            &settings,
        );
        self.audio_engine = Some(new_handle);
        self.status_message =
            Some("Re-initialized live audio engine with selected settings".to_string());
    }

    pub fn handle_copy(&mut self, ctx: &egui::Context) {
        if let Ok(serialized) = toml::to_string(&self.project.tracks) {
            ctx.output_mut(|o| o.copied_text = serialized);
            self.status_message = Some("Copied selection to clipboard".to_string());
        }
    }

    pub fn handle_cut(&mut self, ctx: &egui::Context) {
        self.handle_copy(ctx);
        self.commit_current_state("Cut");
        self.status_message = Some("Cut selection to clipboard".to_string());
    }

    pub fn handle_paste(&mut self, ctx: &egui::Context) {
        let clipboard = ctx.input(|i| {
            for event in &i.raw.events {
                if let egui::Event::Paste(ref text) = event {
                    return Some(text.clone());
                }
            }
            None
        });
        if let Some(text) = clipboard {
            if let Ok(tracks) = toml::from_str::<Vec<summoner_project::schema::TrackConfig>>(&text)
            {
                for mut t in tracks {
                    t.id = (self.project.tracks.len() + 1) as u64;
                    t.name = format!("{} (Pasted)", t.name);
                    self.project.tracks.push(t);
                }
                self.commit_current_state("Paste");
                self.status_message = Some("Pasted tracks from clipboard".to_string());
            }
        }
    }

    pub fn render_preferences_window(&mut self, ctx: &egui::Context) {
        if !self.show_preferences_window {
            return;
        }

        let mut is_open = self.show_preferences_window;
        egui::Window::new("⚙ Preferences")
            .open(&mut is_open)
            .resizable(true)
            .default_width(700.0)
            .default_height(480.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(140.0);
                        if ui.selectable_label(self.preferences_state.active_category == crate::param_controls::PreferencesCategory::Audio, "🔊 Audio").clicked() {
                            self.preferences_state.active_category = crate::param_controls::PreferencesCategory::Audio;
                        }
                        if ui.selectable_label(self.preferences_state.active_category == crate::param_controls::PreferencesCategory::Midi, "🎹 MIDI").clicked() {
                            self.preferences_state.active_category = crate::param_controls::PreferencesCategory::Midi;
                        }
                        if ui.selectable_label(self.preferences_state.active_category == crate::param_controls::PreferencesCategory::Appearance, "🎨 Appearance").clicked() {
                            self.preferences_state.active_category = crate::param_controls::PreferencesCategory::Appearance;
                        }
                        if ui.selectable_label(self.preferences_state.active_category == crate::param_controls::PreferencesCategory::Shortcuts, "⌨ Shortcuts").clicked() {
                            self.preferences_state.active_category = crate::param_controls::PreferencesCategory::Shortcuts;
                        }
                        if ui.selectable_label(self.preferences_state.active_category == crate::param_controls::PreferencesCategory::Plugins, "🔌 Plugins").clicked() {
                            self.preferences_state.active_category = crate::param_controls::PreferencesCategory::Plugins;
                        }
                    });

                    ui.separator();

                    ui.vertical(|ui| {
                        match self.preferences_state.active_category {
                            crate::param_controls::PreferencesCategory::Audio => {
                                ui.heading("Audio Hardware Settings");
                                ui.label("Configure real-time audio output/input drivers, buffer size, and sample rate.");
                                ui.add_space(8.0);
                                self.audio_driver_panel.ui(ui);
                                if self.audio_driver_panel.apply_requested {
                                    self.audio_driver_panel.apply_requested = false;
                                    self.apply_audio_settings();
                                }
                            }
                            crate::param_controls::PreferencesCategory::Midi => {
                                ui.heading("MIDI Configuration");
                                ui.label("Hardware MIDI input/output ports and controller mappings.");
                                ui.add_space(8.0);
                                ui.label(format!("Input Routing: {}", self.preferences_state.midi.routing_mode));
                                ui.add(egui::Slider::new(&mut self.preferences_state.midi.latency_ms, 0.0..=50.0).text("Latency Compensation (ms)"));
                            }
                            crate::param_controls::PreferencesCategory::Appearance => {
                                ui.heading("Appearance & Display");
                                ui.label("Customize themes, high-DPI scaling, and accessibility options.");
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    if ui.selectable_label(self.dark_theme, "🌙 Dark Theme").clicked() {
                                        self.dark_theme = true;
                                    }
                                    if ui.selectable_label(!self.dark_theme, "☀️ Light Theme").clicked() {
                                        self.dark_theme = false;
                                    }
                                });
                                ui.checkbox(&mut self.show_tutorial_tooltips, "Show Informative Tooltips on Hover");
                                ui.checkbox(&mut self.beginner_mode, "Beginner Mode (Simplified Guides)");
                            }
                            crate::param_controls::PreferencesCategory::Shortcuts => {
                                ui.heading("Keyboard Shortcuts Customization");
                                ui.label("Customize application hotkeys and global DAW commands.");
                                ui.add_space(8.0);

                                egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                                    egui::Grid::new("shortcuts_grid").striped(true).show(ui, |ui| {
                                        ui.label(egui::RichText::new("Action").strong());
                                        ui.label(egui::RichText::new("Hotkey Binding").strong());
                                        ui.end_row();

                                        let mut keys_to_edit: Vec<(String, String)> = self
                                            .preferences_state
                                            .shortcuts
                                            .bindings
                                            .iter()
                                            .map(|(k, v)| (k.clone(), v.clone()))
                                            .collect();
                                        keys_to_edit.sort_by(|a, b| a.0.cmp(&b.0));

                                        for (action, mut binding) in keys_to_edit {
                                            ui.label(&action);
                                            if ui.text_edit_singleline(&mut binding).changed() {
                                                self.preferences_state.shortcuts.bindings.insert(action, binding);
                                            }
                                            ui.end_row();
                                        }
                                    });
                                });

                                if ui.button("↺ Reset All Shortcuts to Defaults").clicked() {
                                    self.preferences_state.shortcuts = crate::param_controls::ShortcutsPreferencesConfig::new_default();
                                }
                            }
                            crate::param_controls::PreferencesCategory::Plugins => {
                                ui.heading("Plugin Scanner & Sandboxing");
                                ui.label("VST3, CLAP, and AU plugin discovery locations.");
                                ui.add_space(8.0);
                                ui.checkbox(&mut self.preferences_state.plugins.safe_mode, "Out-of-Process Plugin Sandbox (Crash Protection)");
                                ui.add(egui::Slider::new(&mut self.preferences_state.plugins.cpu_budget_percent, 10.0..=100.0).text("CPU Budget Limit %"));
                                ui.separator();
                                ui.label("Scan Directories:");
                                for path in &self.preferences_state.plugins.scan_paths {
                                    ui.monospace(format!("• {}", path));
                                }
                            }
                        }
                    });
                });
            });

        self.show_preferences_window = is_open;
    }

    pub fn sync_track_to_graph(&mut self, track_id: u64) {
        if let Some(track) = self.project.tracks.iter().find(|t| t.id == track_id) {
            let mut graph = NodeGraph::new(format!("Track {} Graph", track_id), 64, 2);
            self.node_graph_state.positions.clear();
            for (idx, node_cfg) in track.nodes.iter().enumerate() {
                let node = summoner_engine::graph::NodeFactory::create_node_with_rate(
                    node_cfg,
                    self.project.transport.sample_rate,
                )
                .unwrap_or_else(|| Box::new(summoner_core::node::PassthroughNode));
                graph.nodes.push(node);
                self.node_graph_state.positions.insert(
                    idx,
                    egui::pos2(120.0 + (idx as f32) * 160.0, 120.0 + (idx as f32) * 30.0),
                );
            }
            if !track.connections.is_empty() {
                for conn in &track.connections {
                    let parts_from: Vec<&str> = conn.from.split(':').collect();
                    let parts_to: Vec<&str> = conn.to.split(':').collect();
                    if parts_from.len() == 2 && parts_to.len() == 2 {
                        if let (Ok(fn_idx), Ok(fp_idx), Ok(tn_idx), Ok(tp_idx)) = (
                            parts_from[0].parse::<usize>(),
                            parts_from[1].parse::<usize>(),
                            parts_to[0].parse::<usize>(),
                            parts_to[1].parse::<usize>(),
                        ) {
                            graph.edges.push(summoner_core::graph::Edge {
                                from_node: fn_idx,
                                from_port: fp_idx,
                                to_node: tn_idx,
                                to_port: tp_idx,
                            });
                        }
                    }
                }
            } else if graph.nodes.len() > 1 {
                for i in 0..(graph.nodes.len() - 1) {
                    graph.edges.push(summoner_core::graph::Edge {
                        from_node: i,
                        from_port: 0,
                        to_node: i + 1,
                        to_port: 0,
                    });
                }
            }
            graph.compile();
            self.dummy_graph = graph;
            self.synced_graph_track_id = Some(track_id);
        }
    }

    pub fn sync_graph_to_track(&mut self, track_id: u64) {
        if let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == track_id) {
            let old_nodes = track.nodes.clone();
            track.nodes = self
                .dummy_graph
                .nodes
                .iter()
                .enumerate()
                .map(|(idx, node)| {
                    let kind = node.name().to_string();
                    let prev = old_nodes.get(idx).filter(|p| p.kind == kind);
                    summoner_project::schema::NodeConfig {
                        kind,
                        params: prev.map(|p| p.params.clone()).unwrap_or_default(),
                        plugin_state: prev.and_then(|p| p.plugin_state.clone()),
                    }
                })
                .collect();
            track.connections = self
                .dummy_graph
                .edges
                .iter()
                .map(|e| summoner_project::schema::ConnectionConfig {
                    from: format!("{}:{}", e.from_node, e.from_port),
                    to: format!("{}:{}", e.to_node, e.to_port),
                })
                .collect();
            self.rebuild_preview_runner();
            self.commit_current_state("Update track DSP graph");
        }
    }

    /// Step 823: Handle dropped files from desktop (.wav, .flac, .toml).
    pub fn handle_dropped_file(&mut self, path: &std::path::Path) -> Result<String, String> {
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        match ext.as_str() {
            "wav" | "flac" => {
                let asset_id = format!("asset_{}", self.project.assets.len() + 1);
                let hash_str = match std::fs::read(path) {
                    Ok(bytes) => blake3::hash(&bytes).to_hex().to_string(),
                    Err(_) => blake3::hash(path.to_string_lossy().as_bytes())
                        .to_hex()
                        .to_string(),
                };
                self.project
                    .assets
                    .push(summoner_project::schema::AssetConfig {
                        id: asset_id.clone(),
                        hash: hash_str,
                        path: path.to_string_lossy().to_string(),
                        auto_slice: false,
                        slice_threshold: 0.15,
                    });
                self.commit_current_state(&format!("Add audio asset {}", asset_id));
                Ok(format!("Added audio asset: {}", asset_id))
            }
            "toml" => {
                let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                let loaded: ProjectConfig = toml::from_str(&content).map_err(|e| e.to_string())?;
                self.project = loaded;
                self.project_path = Some(path.to_path_buf());
                Ok(format!("Loaded project: {}", self.project.name))
            }
            _ => Err(format!("Unsupported file extension: .{}", ext)),
        }
    }

    /// Step 824: Move clip between tracks in Arranger.
    pub fn move_clip_between_tracks(
        &mut self,
        src_track_id: u64,
        clip_idx: usize,
        dst_track_id: u64,
    ) -> Result<(), String> {
        let clip = if let Some(src_track) = self
            .project
            .tracks
            .iter_mut()
            .find(|t| t.id == src_track_id)
        {
            if clip_idx < src_track.clips.len() {
                src_track.clips.remove(clip_idx)
            } else {
                return Err("Clip index out of bounds".to_string());
            }
        } else {
            return Err("Source track not found".to_string());
        };

        if let Some(dst_track) = self
            .project
            .tracks
            .iter_mut()
            .find(|t| t.id == dst_track_id)
        {
            dst_track.clips.push(clip);
            Ok(())
        } else {
            Err("Destination track not found".to_string())
        }
    }

    /// Step 825: Drag preset from browser into Arranger (creates new track).
    pub fn create_track_from_preset(&mut self, preset_id: &str) -> u64 {
        let new_id = (self.project.tracks.iter().map(|t| t.id).max().unwrap_or(0)) + 1;
        let new_track = summoner_project::schema::TrackConfig {
            id: new_id,
            name: format!("Track {}", preset_id),
            nodes: vec![summoner_project::schema::NodeConfig {
                kind: preset_id.to_string(),
                params: std::collections::HashMap::new(),
                plugin_state: None,
            }],
            ..Default::default()
        };
        self.project.tracks.push(new_track);
        new_id
    }

    /// Step 826: Get doc URL for Node Graph "Go to Definition".
    pub fn get_node_doc_url(&self, node_kind: &str) -> String {
        format!(
            "https://summoner.audio/docs/nodes/{}",
            node_kind.to_lowercase()
        )
    }

    /// Step 839: Share button helper.
    pub fn share_project_export(&mut self, export_path: &std::path::Path) {
        self.last_share_action_message = Some(format!(
            "Export ready for sharing: {}",
            export_path.display()
        ));
    }

    /// Step 1226: Toggle between Simple Mode and Advanced Mode GUI interface.
    pub fn toggle_display_mode(&mut self) {
        self.display_mode = match self.display_mode {
            GuiDisplayMode::SimpleMode => GuiDisplayMode::AdvancedMode,
            GuiDisplayMode::AdvancedMode => GuiDisplayMode::SimpleMode,
        };
    }

    pub fn add_recent_project(&mut self, path: PathBuf) {
        self.recent_projects.retain(|p| p != &path);
        self.recent_projects.insert(0, path);
        if self.recent_projects.len() > 10 {
            self.recent_projects.truncate(10);
        }
        self.save_gui_state();
    }

    /// Step 577 & 578: Calculate tap tempo average and update project transport BPM within min/max bounds.
    pub fn tap_tempo(&mut self) {
        let now = std::time::Instant::now();
        self.tempo_tap_times.push_back(now);
        while let Some(&first) = self.tempo_tap_times.front() {
            if now.duration_since(first).as_secs_f64() > 3.0 {
                self.tempo_tap_times.pop_front();
            } else {
                break;
            }
        }
        if self.tempo_tap_times.len() >= 2 {
            let slices = self.tempo_tap_times.make_contiguous();
            let intervals: Vec<f64> = slices
                .windows(2)
                .map(|w| w[1].duration_since(w[0]).as_secs_f64())
                .collect();
            if !intervals.is_empty() {
                let avg_sec = intervals.iter().sum::<f64>() / intervals.len() as f64;
                if avg_sec > 0.0 {
                    let calculated_bpm = 60.0 / avg_sec;
                    self.project.transport.bpm = calculated_bpm.clamp(self.min_bpm, self.max_bpm);
                    if let Some(ref engine) = self.audio_engine {
                        let _ = engine
                            .cmd_tx
                            .try_send(summoner_engine::EngineCommand::SetBpm(
                                self.project.transport.bpm,
                            ));
                    }
                }
            }
        }
    }

    pub fn check_auto_save(&mut self) {
        if self.auto_save_interval_secs > 0
            && self.last_auto_save.elapsed().as_secs() >= self.auto_save_interval_secs
        {
            self.last_auto_save = std::time::Instant::now();
            if let Ok(content) = summoner_project::serialize_project_toml(&self.project) {
                let path = summoner_core::paths::state_file(".summoner_autosave.toml");
                if std::fs::write(path, content).is_ok() {
                    self.status_message = Some("Auto-saved project".to_string());
                }
            }
        }
    }

    pub fn new_session(&mut self) {
        let default_project = summoner_project::create_default_project("New Project");
        self.project = default_project;
        self.project_path = None;
        self.playhead_beat = 0.0;
        self.current_beat = 0.0;
        self.transport_running = false;
        self.oscilloscope_buffers.clear();
        for track in &self.project.tracks {
            self.oscilloscope_buffers
                .insert(track.id, Arc::new(Oscilloscope::new()));
        }
        self.stage_view.populate_from_project(&self.project);
        self.synced_graph_track_id = None;
        self.rebuild_preview_runner();
        self.status_message = Some("Created new session".to_string());
    }

    pub fn open_session(&mut self) {
        #[cfg(feature = "gui")]
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Project TOML", &["toml"])
            .pick_file()
        {
            self.load_session_from_path(path);
        }
    }

    pub fn load_session_from_path(&mut self, path: PathBuf) {
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Ok(proj) = summoner_project::parse_project_toml(&content) {
                self.project = proj;
                self.project_path = Some(path.clone());
                self.oscilloscope_buffers.clear();
                for track in &self.project.tracks {
                    self.oscilloscope_buffers
                        .insert(track.id, Arc::new(Oscilloscope::new()));
                }
                self.stage_view.populate_from_project(&self.project);
                self.synced_graph_track_id = None;
                self.preview_runner = summoner_engine::graph::GraphRunner::new(&self.project);
                if let Some(ref engine) = self.audio_engine {
                    engine.reload_project(self.project.clone());
                }
                self.status_message = Some(format!("Loaded session: {}", path.display()));
                self.add_recent_project(path);
            } else {
                self.status_message = Some("Failed to parse project file".to_string());
            }
        }
    }

    pub fn save_session(&mut self) {
        if let Some(path) = self.project_path.clone() {
            if let Ok(content) = summoner_project::serialize_project_toml(&self.project) {
                if std::fs::write(&path, content).is_ok() {
                    self.status_message = Some(format!("Saved session to {}", path.display()));
                    self.add_recent_project(path);
                } else {
                    self.status_message = Some("Failed to write project file".to_string());
                }
            } else {
                self.status_message = Some("Failed to serialize project".to_string());
            }
        } else {
            self.save_session_as();
        }
    }

    pub fn save_session_as(&mut self) {
        #[cfg(feature = "gui")]
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Project TOML", &["toml"])
            .set_file_name("project.toml")
            .save_file()
        {
            if let Ok(content) = summoner_project::serialize_project_toml(&self.project) {
                if std::fs::write(&path, content).is_ok() {
                    self.project_path = Some(path.clone());
                    self.status_message = Some(format!("Saved session to {}", path.display()));
                    self.add_recent_project(path);
                } else {
                    self.status_message = Some("Failed to write project file".to_string());
                }
            } else {
                self.status_message = Some("Failed to serialize project".to_string());
            }
        }
    }

    pub fn start_live_audio(&mut self) {
        self.audio_engine = Some(summoner_engine::spawn_live_engine(
            &self.project,
            Arc::clone(&self.param_bus),
            self.transport_running,
        ));
    }

    pub fn export_wav_to_path(&self, path: &std::path::Path) -> Result<usize, String> {
        summoner_engine::render_project_to_wav(
            &self.project,
            path,
            None,
            Some(Arc::clone(&self.param_bus)),
        )
    }

    pub fn export_wav(&mut self) {
        #[cfg(feature = "gui")]
        {
            let save_path = rfd::FileDialog::new()
                .add_filter("WAV Audio", &["wav"])
                .set_file_name("render.wav")
                .save_file();
            if let Some(path) = save_path {
                let proj = self.project.clone();
                let bus = Arc::clone(&self.param_bus);
                self.status_message = Some(format!("Exporting WAV to {}...", path.display()));
                std::thread::spawn(move || {
                    match summoner_engine::render_project_to_wav(&proj, &path, None, Some(bus)) {
                        Ok(frames) => {
                            println!(
                                "Exported WAV render ({} frames) to {}",
                                frames,
                                path.display()
                            );
                        }
                        Err(e) => {
                            eprintln!("Failed to export WAV to {}: {}", path.display(), e);
                        }
                    }
                });
            }
        }
    }
}
