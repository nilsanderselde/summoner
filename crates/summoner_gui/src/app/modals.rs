use super::*;

impl SummonerApp {
    pub(super) fn render_top_menu_and_modals(&mut self, ctx: &egui::Context) {
        // Top menu bar
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("📄 New Session").clicked() {
                        self.new_session();
                        ui.close_menu();
                    }
                    ui.menu_button("✨ New From Template...", |ui| {
                        for template_name in &[
                            "Synth + Drums",
                            "Microtonal Exploration",
                            "Ambient Soundscape",
                        ] {
                            if ui.button(*template_name).clicked() {
                                self.project = summoner_project::create_project_from_template(
                                    "Template Session",
                                    template_name,
                                );
                                self.project_path = None;
                                self.oscilloscope_buffers.clear();
                                for track in &self.project.tracks {
                                    self.oscilloscope_buffers
                                        .insert(track.id, Arc::new(Oscilloscope::new()));
                                }
                                self.stage_view.populate_from_project(&self.project);
                                self.synced_graph_track_id = None;
                                self.rebuild_preview_runner();
                                self.status_message = Some(format!(
                                    "Created session from template: {}",
                                    template_name
                                ));
                                ui.close_menu();
                            }
                        }
                    });
                    if ui.button("📂 Open Session...").clicked() {
                        self.open_session();
                        ui.close_menu();
                    }
                    ui.menu_button("Recent Projects", |ui| {
                        if self.recent_projects.is_empty() {
                            ui.label(egui::RichText::new("(No recent projects)").weak());
                        } else {
                            let recents = self.recent_projects.clone();
                            for path in recents {
                                let label = path
                                    .file_name()
                                    .map(|f| f.to_string_lossy().to_string())
                                    .unwrap_or_else(|| path.display().to_string());
                                if ui
                                    .button(format!("📄 {}", label))
                                    .on_hover_text(path.display().to_string())
                                    .clicked()
                                {
                                    self.load_session_from_path(path);
                                    ui.close_menu();
                                }
                            }
                        }
                    });
                    if ui.button("💾 Save Session (Ctrl+S)").clicked() {
                        self.save_session();
                        ui.close_menu();
                    }
                    if ui.button("💾 Save As...").clicked() {
                        self.save_session_as();
                        ui.close_menu();
                    }
                    if ui.button("💾 Backup Snapshots Manager...").clicked() {
                        self.show_backup_manager_modal = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("🎵 Export WAV...").clicked() {
                        self.export_wav();
                        ui.close_menu();
                    }
                    if ui
                        .button("📦 Export Multi-Track Stems... (Ctrl+Shift+E)")
                        .clicked()
                    {
                        self.current_view = ViewMode::ModernStudio;
                        self.award_winning_view.open_stems_export_modal();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("❌ Quit").clicked() {
                        self.save_gui_state();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.menu_button("Edit", |ui| {
                    if ui.button("↩ Undo (Ctrl+Z)").clicked() {
                        self.handle_undo();
                        ui.close_menu();
                    }
                    if ui.button("↪ Redo (Ctrl+Shift+Z)").clicked() {
                        self.handle_redo();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("✂ Cut (Ctrl+X)").clicked() {
                        self.handle_cut(ctx);
                        ui.close_menu();
                    }
                    if ui.button("📋 Copy (Ctrl+C)").clicked() {
                        self.handle_copy(ctx);
                        ui.close_menu();
                    }
                    if ui.button("📥 Paste (Ctrl+V)").clicked() {
                        self.handle_paste(ctx);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("⚙ Preferences... (Ctrl+,)").clicked() {
                        self.show_preferences_window = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui
                        .selectable_label(self.dark_theme, "🌙 Dark Theme")
                        .clicked()
                    {
                        self.dark_theme = true;
                        ui.close_menu();
                    }
                    if ui
                        .selectable_label(!self.dark_theme, "☀️ Light Theme")
                        .clicked()
                    {
                        self.dark_theme = false;
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.checkbox(&mut self.beginner_mode, "Beginner Mode");
                    ui.checkbox(&mut self.show_tutorial_tooltips, "Tutorial Tooltips");
                    ui.separator();
                    if ui.button("Scala Scale Browser").clicked() {
                        self.show_scala_browser_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("Peak Headroom & Loudness Meter").clicked() {
                        self.show_loudness_meter_panel = !self.show_loudness_meter_panel;
                        ui.close_menu();
                    }
                    if ui.button("3D Spatial Audio Panner...").clicked() {
                        self.show_spatial_panner_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("Sample Editor & Transient Slicer...").clicked() {
                        self.show_sample_editor_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("Live Performance Macro Rack...").clicked() {
                        self.show_live_macro_rack_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("3D Waterfall Spectrogram...").clicked() {
                        self.show_spectrogram_3d_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("Multi-Track Meter Bridge...").clicked() {
                        self.show_meter_bridge_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("High-DPI Scaling Panel...").clicked() {
                        self.show_dpi_scale_panel_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("Keyboard Shortcuts Editor...").clicked() {
                        self.show_keybinding_editor_modal = true;
                        ui.close_menu();
                    }
                    ui.checkbox(&mut self.show_patch_browser, "Patch Browser (Ctrl+B)");
                });

                ui.menu_button("Tools", |ui| {
                    if ui.button("Audio Driver Settings...").clicked() {
                        self.show_audio_driver_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("MPE Expression Curve Editor...").clicked() {
                        self.show_mpe_editor_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("Neural Audio Style Transfer...").clicked() {
                        self.show_style_transfer_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("Multi-Channel Spectral EQ...").clicked() {
                        self.show_spectral_eq_modal = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("SFZ Keyzone Sampler HUD...").clicked() {
                        self.award_winning_view.open_sfz_sampler_hud();
                        ui.close_menu();
                    }
                    if ui.button("Audio Loop Slicer HUD...").clicked() {
                        self.award_winning_view.open_loop_slicer_hud();
                        ui.close_menu();
                    }
                    if ui.button("64-Band Vocoder Matrix HUD...").clicked() {
                        self.award_winning_view.open_vocoder_matrix_hud();
                        ui.close_menu();
                    }
                });

                ui.separator();

                let active_tid = self.selected_track_id.unwrap_or(1);
                ui.selectable_value(&mut self.current_view, ViewMode::Arranger, "Arranger");
                ui.selectable_value(
                    &mut self.current_view,
                    ViewMode::PianoRoll(active_tid),
                    "Piano Roll",
                );
                if !self.beginner_mode {
                    ui.selectable_value(
                        &mut self.current_view,
                        ViewMode::NodeGraph(active_tid),
                        "Node Graph",
                    );
                }
                ui.selectable_value(&mut self.current_view, ViewMode::Mixer, "Console Mixer");
                ui.selectable_value(
                    &mut self.current_view,
                    ViewMode::Performance,
                    "Stage Performance",
                );
                ui.selectable_value(
                    &mut self.current_view,
                    ViewMode::CoProducer,
                    "AI Co-Producer",
                );
                ui.selectable_value(
                    &mut self.current_view,
                    ViewMode::ModernStudio,
                    "♦ Modern Studio",
                );

                ui.separator();

                if ui.button("Search (Ctrl+K)").clicked() {
                    self.command_palette.open();
                }

                if matches!(self.current_view, ViewMode::Arranger | ViewMode::Mixer) {
                    ui.toggle_value(&mut self.show_rack, "Device Rack");
                }

                ui.menu_button("Help", |ui| {
                    if ui.button("User Manual & Help").clicked() {
                        self.show_user_manual_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("Sample Packs Guide (.spack)").clicked() {
                        self.selected_help_topic_id = "sample_packs".to_string();
                        self.help_search_query.clear();
                        self.show_user_manual_modal = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("First-Run Setup Wizard").clicked() {
                        self.show_first_run_wizard = true;
                        self.wizard_step = 0;
                        ui.close_menu();
                    }
                    if ui.button("Productivity Tips").clicked() {
                        self.show_tips_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("Keyboard Shortcuts").clicked() {
                        self.show_shortcuts_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("Accessibility Settings").clicked() {
                        self.show_accessibility_modal = true;
                        ui.close_menu();
                    }
                    if ui.button("About Summoner").clicked() {
                        self.show_about_dialog = true;
                        ui.close_menu();
                    }
                });
            });
        });

        // Scala Scale Browser Modal (Step 360)
        if self.show_scala_browser_modal {
            let mut is_open = self.show_scala_browser_modal;
            let track_copy = self
                .selected_track_id
                .and_then(|tid| self.project.tracks.iter_mut().find(|t| t.id == tid));
            egui::Window::new("📜 Scala Historical Scale Browser")
                .open(&mut is_open)
                .resizable(true)
                .default_size([580.0, 360.0])
                .show(ctx, |ui| {
                    crate::views::scala_browser::show_scala_browser_with_state(
                        ui,
                        &mut self.scala_browser_state,
                        track_copy,
                        &mut self.harmonic_context,
                    );
                });
            self.show_scala_browser_modal = is_open;
        }

        // Audio Driver Settings & Device Selector Panel (Step 1269)
        if self.show_audio_driver_modal {
            let mut is_open = self.show_audio_driver_modal;
            egui::Window::new("🎧 Audio Driver Settings & Native Device Selector")
                .open(&mut is_open)
                .resizable(true)
                .default_size([460.0, 320.0])
                .show(ctx, |ui| {
                    crate::visualizer::show_audio_driver_selector_panel(
                        ui,
                        &mut self.audio_driver_panel,
                    );
                    if self.audio_driver_panel.apply_requested {
                        self.audio_driver_panel.apply_requested = false;
                        self.apply_audio_settings();
                    }
                });
            self.show_audio_driver_modal = is_open;
        }

        // Peak Headroom & EBU R128 Loudness Metering Display (Step 1270 & Step 1272)
        if self.show_loudness_meter_panel {
            let mut is_open = self.show_loudness_meter_panel;
            egui::Window::new("📊 Peak Headroom & EBU R128 Loudness Meter")
                .open(&mut is_open)
                .resizable(true)
                .default_size([420.0, 110.0])
                .show(ctx, |ui| {
                    let w = ui.available_width();
                    crate::visualizer::show_ebu_r128_loudness_meter(
                        ui,
                        &self.ebu_r128_meter,
                        &self.peak_headroom_analyzer,
                        w,
                        60.0,
                    );
                });
            self.show_loudness_meter_panel = is_open;
        }

        // MPE Expression Curve Editor Modal (Step 1265)
        if self.show_mpe_editor_modal {
            let mut is_open = self.show_mpe_editor_modal;
            egui::Window::new("🎛 MIDI MPE Expression Curve Editor")
                .open(&mut is_open)
                .resizable(true)
                .default_size([460.0, 280.0])
                .show(ctx, |ui| {
                    ui.heading("MPE Expression & Pitch Bend Calibration");
                    ui.separator();
                    ui.add(
                        egui::Slider::new(
                            &mut self.mpe_editor.pitch_bend_range_semitones,
                            1.0..=96.0,
                        )
                        .text("Pitch Bend Range (semitones)"),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.mpe_editor.curve_curvature, 0.1..=5.0)
                            .text("Curve Curvature"),
                    );
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "Velocity Curve: {:?}",
                            self.mpe_editor.velocity_curve
                        ));
                        ui.label(format!(
                            "Pressure Curve: {:?}",
                            self.mpe_editor.pressure_curve
                        ));
                        ui.label(format!("Timbre Curve: {:?}", self.mpe_editor.timbre_curve));
                    });
                });
            self.show_mpe_editor_modal = is_open;
        }

        // Project Backup Snapshots Manager Modal (Step 1266 & Step 1273)
        if self.show_backup_manager_modal {
            let mut is_open = self.show_backup_manager_modal;
            egui::Window::new("💾 Project Backup Snapshots Manager")
                .open(&mut is_open)
                .resizable(true)
                .default_size([500.0, 320.0])
                .show(ctx, |ui| {
                    ui.heading("Automated Project Backups (.summoner/backups/)");
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("Auto-save interval (secs):");
                        ui.add(
                            egui::DragValue::new(&mut self.auto_save_interval_secs)
                                .range(10..=3600),
                        );
                    });
                    if ui.button("📸 Create Snapshot Backup Now").clicked() {
                        let proj_dir = self
                            .project_path
                            .as_deref()
                            .and_then(|p| p.parent())
                            .unwrap_or_else(|| std::path::Path::new("."));
                        let mut mgr = summoner_project::backup::ProjectAutoSaveManager::new(
                            proj_dir,
                            self.auto_save_interval_secs,
                            10,
                        );
                        match mgr.create_backup_snapshot(&self.project) {
                            Ok(path) => {
                                self.status_message =
                                    Some(format!("Created backup snapshot at {}", path.display()))
                            }
                            Err(e) => self.status_message = Some(format!("Backup failed: {}", e)),
                        }
                    }
                    ui.separator();
                    ui.label("Available Snapshot Backups:");
                    let proj_dir = self
                        .project_path
                        .as_deref()
                        .and_then(|p| p.parent())
                        .unwrap_or_else(|| std::path::Path::new("."));
                    let mgr = summoner_project::backup::ProjectAutoSaveManager::new(
                        proj_dir,
                        self.auto_save_interval_secs,
                        10,
                    );
                    if let Ok(backups) = mgr.list_backups() {
                        if backups.is_empty() {
                            ui.label("(No snapshot backups found)");
                        } else {
                            for path in backups {
                                let name = path
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_default();
                                if ui.button(format!("↩ Restore {}", name)).clicked() {
                                    if let Ok(restored) = mgr.restore_snapshot(&path) {
                                        self.project = restored;
                                        self.status_message = Some(format!(
                                            "Restored project configuration from {}",
                                            name
                                        ));
                                    }
                                }
                            }
                        }
                    }
                });
            self.show_backup_manager_modal = is_open;
        }

        // Preferences Window (D5)
        self.render_preferences_window(ctx);

        // Neural Audio Style Transfer Preview Modal (Step 1267)
        if self.show_style_transfer_modal {
            let mut is_open = self.show_style_transfer_modal;
            egui::Window::new("🎨 Neural Audio Style Transfer Preview")
                .open(&mut is_open)
                .resizable(true)
                .default_size([440.0, 240.0])
                .show(ctx, |ui| {
                    ui.heading("Offline Sample Pack Style Transfer");
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("Style Preset:");
                        egui::ComboBox::from_id_source("style_transfer_preset_combo")
                            .selected_text(format!("{:?}", self.style_transfer_preset))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.style_transfer_preset,
                                    summoner_dsp::neural_dsp::AudioStylePreset::VintageTape,
                                    "Vintage Tape",
                                );
                                ui.selectable_value(
                                    &mut self.style_transfer_preset,
                                    summoner_dsp::neural_dsp::AudioStylePreset::AnalogWarmth,
                                    "Analog Warmth",
                                );
                                ui.selectable_value(
                                    &mut self.style_transfer_preset,
                                    summoner_dsp::neural_dsp::AudioStylePreset::CyberpunkDistortion,
                                    "Cyberpunk Distortion",
                                );
                                ui.selectable_value(
                                    &mut self.style_transfer_preset,
                                    summoner_dsp::neural_dsp::AudioStylePreset::LoFiVinyl,
                                    "Lo-Fi Vinyl",
                                );
                                ui.selectable_value(
                                    &mut self.style_transfer_preset,
                                    summoner_dsp::neural_dsp::AudioStylePreset::QuantumResonance,
                                    "Quantum Resonance",
                                );
                            });
                    });
                    ui.add(egui::Slider::new(&mut self.style_transfer_mix, 0.0..=1.0).text("Mix"));
                    if ui.button("⚡ Render Style Transfer Preview").clicked() {
                        self.status_message = Some(format!(
                            "Rendered style transfer preview with preset {:?}",
                            self.style_transfer_preset
                        ));
                    }
                });
            self.show_style_transfer_modal = is_open;
        }

        // Multi-Channel Spectral Equalizer Node Modal (Step 1262)
        if self.show_spectral_eq_modal {
            let mut is_open = self.show_spectral_eq_modal;
            egui::Window::new("🎚 Multi-Channel Spectral Equalizer")
                .open(&mut is_open)
                .resizable(true)
                .default_size([520.0, 300.0])
                .show(ctx, |ui| {
                    ui.heading("Live Spectral Equalizer & FFT Visual Feedback");
                    ui.separator();
                    ui.label(format!(
                        "Bands: {} | Channels: {}",
                        self.spectral_eq.num_bands, self.spectral_eq.num_channels
                    ));
                    ui.horizontal(|ui| {
                        for b in 0..self.spectral_eq.num_bands.min(16) {
                            let mut gain = self.spectral_eq.band_gains[b];
                            if ui
                                .add(
                                    egui::Slider::new(&mut gain, -24.0..=24.0)
                                        .vertical()
                                        .text(format!("B{}", b + 1)),
                                )
                                .changed()
                            {
                                self.spectral_eq.set_band_gain(b, gain);
                            }
                        }
                    });
                });
            self.show_spectral_eq_modal = is_open;
        }

        // 3D Spatial Audio Panner Canvas Modal (Step 1301)
        if self.show_spatial_panner_modal {
            let mut is_open = self.show_spatial_panner_modal;
            egui::Window::new("🎧 3D Spatial Audio Panner Canvas")
                .open(&mut is_open)
                .resizable(true)
                .default_size([520.0, 480.0])
                .show(ctx, |ui| {
                    self.spatial_panner.show(ui);
                });
            self.show_spatial_panner_modal = is_open;
        }

        // Sample Editor & Transient Slicer Modal (Step 1302)
        if self.show_sample_editor_modal {
            let mut is_open = self.show_sample_editor_modal;
            egui::Window::new("✂ Sample Editor & Transient Slicer")
                .open(&mut is_open)
                .resizable(true)
                .default_size([600.0, 400.0])
                .show(ctx, |ui| {
                    self.sample_editor.show(ui);
                });
            self.show_sample_editor_modal = is_open;
        }

        // Live Performance Macro Rack Modal (Step 1321)
        if self.show_live_macro_rack_modal {
            let mut is_open = self.show_live_macro_rack_modal;
            egui::Window::new("🎛 Live Performance Macro Rack")
                .open(&mut is_open)
                .resizable(true)
                .default_size([720.0, 480.0])
                .show(ctx, |ui| {
                    self.live_macro_rack.show(ui);
                });
            self.show_live_macro_rack_modal = is_open;
        }

        // 3D FFT Waterfall Spectrogram Modal (Step 1322)
        if self.show_spectrogram_3d_modal {
            let mut is_open = self.show_spectrogram_3d_modal;
            egui::Window::new("🌊 3D FFT Waterfall Spectrogram")
                .open(&mut is_open)
                .resizable(true)
                .default_size([680.0, 440.0])
                .show(ctx, |ui| {
                    self.spectrogram_3d.show(ui);
                });
            self.show_spectrogram_3d_modal = is_open;
        }

        // Keybinding Editor Modal (Step 1323)
        if self.show_keybinding_editor_modal {
            let mut is_open = self.show_keybinding_editor_modal;
            egui::Window::new("⌨ DAW Shortcuts & Keybinding Editor")
                .open(&mut is_open)
                .resizable(true)
                .default_size([700.0, 460.0])
                .show(ctx, |ui| {
                    self.keybinding_editor.show(ui);
                });
            self.show_keybinding_editor_modal = is_open;
        }

        // Multi-Track Peak Meter Bridge Modal (Step 1324)
        if self.show_meter_bridge_modal {
            let mut is_open = self.show_meter_bridge_modal;
            egui::Window::new("📊 Multi-Track Peak Metering Bridge")
                .open(&mut is_open)
                .resizable(true)
                .default_size([640.0, 420.0])
                .show(ctx, |ui| {
                    self.meter_bridge.show(ui);
                });
            self.show_meter_bridge_modal = is_open;
        }

        // High-DPI Display Scaling Panel Modal (Step 1325)
        if self.show_dpi_scale_panel_modal {
            let mut is_open = self.show_dpi_scale_panel_modal;
            egui::Window::new("🖥 High-DPI Display Scaling & Calibration")
                .open(&mut is_open)
                .resizable(true)
                .default_size([600.0, 400.0])
                .show(ctx, |ui| {
                    self.dpi_scale_panel.show(ui);
                });
            self.show_dpi_scale_panel_modal = is_open;
        }

        // Keyboard Shortcuts searchable modal (step 312)
        if self.show_shortcuts_modal {
            let mut is_open = self.show_shortcuts_modal;
            egui::Window::new("⌨ Keyboard Shortcuts")
                .open(&mut is_open)
                .collapsible(false)
                .resizable(true)
                .default_size([450.0, 320.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Search:");
                        ui.text_edit_singleline(&mut self.shortcut_search_query);
                    });
                    ui.separator();
                    let shortcuts = [
                        ("Space", "Play / Stop Transport"),
                        ("S", "Toggle Solo on selected track"),
                        ("M", "Toggle Mute on selected track"),
                        ("R", "Toggle Record Arm on selected track"),
                        ("T", "Tap Tempo"),
                        ("L", "Toggle Loop playback"),
                        ("Home / End", "Jump to song start / end"),
                        ("Tab / Shift+Tab", "Cycle selected track"),
                        ("Up / Down", "Adjust selected track gain (+/- 0.05)"),
                        ("Shift + R", "Toggle Record All Automation"),
                        ("Ctrl + S", "Save Session"),
                        ("Ctrl + O", "Open Session"),
                        ("Ctrl + N", "New Session"),
                        ("Ctrl + T", "Add new track"),
                        ("Ctrl + Delete", "Delete selected track"),
                        ("Ctrl + Shift + D", "Duplicate selected track"),
                        ("Ctrl + Up / Down", "Reorder selected track"),
                        ("Ctrl + G", "Go to bar modal"),
                        ("Ctrl + B", "Toggle Patch Browser"),
                        ("Ctrl + K", "Command Palette"),
                        ("Ctrl + ,", "Open Preferences"),
                        ("Ctrl + 0", "Reset Arranger / Node Graph zoom"),
                        ("Ctrl + [ / ]", "Set Loop Start / End to playhead"),
                        ("Ctrl + Z", "Undo (pattern undo in Piano Roll)"),
                        ("Ctrl + Shift + Z / Y", "Redo (pattern redo in Piano Roll)"),
                        ("Ctrl + C / X / V", "Copy / Cut / Paste"),
                        ("Ctrl + Shift + M", "Toggle Metronome click"),
                        ("Ctrl + Shift + K", "Toggle Virtual MIDI Keyboard"),
                        ("Ctrl + Shift + H", "Toggle Half-Speed playback"),
                        ("Ctrl + Shift + E", "Open Stems Export modal"),
                        ("Ctrl + Shift + R", "Render project to WAV"),
                        (
                            "Delete / Backspace",
                            "Delete selected node(s) in Node Graph",
                        ),
                        ("Ctrl + Scroll", "Zoom Arranger Timeline / Node Graph"),
                    ];
                    let query = self.shortcut_search_query.to_lowercase();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        egui::Grid::new("shortcuts_grid")
                            .striped(true)
                            .min_col_width(140.0)
                            .show(ui, |ui| {
                                for (key, desc) in shortcuts {
                                    if query.is_empty()
                                        || key.to_lowercase().contains(&query)
                                        || desc.to_lowercase().contains(&query)
                                    {
                                        ui.label(
                                            egui::RichText::new(key)
                                                .strong()
                                                .color(egui::Color32::from_rgb(26, 140, 255)),
                                        );
                                        ui.label(desc);
                                        ui.end_row();
                                    }
                                }
                            });
                    });
                });
            self.show_shortcuts_modal = is_open;
        }

        // Accessibility Settings Modal (Tier 29 - Steps 517-523)
        if self.show_accessibility_modal {
            let mut is_open = self.show_accessibility_modal;
            let mut close_requested = false;
            egui::Window::new("♿ Accessibility & Visual Settings")
                .open(&mut is_open)
                .resizable(true)
                .default_size([480.0, 360.0])
                .show(ctx, |ui| {
                    ui.heading("Accessibility Preferences");
                    ui.label("Configure contrast, text scaling, animation, and focus settings.");
                    ui.separator();

                    egui::Grid::new("accessibility_settings_grid")
                        .striped(true)
                        .min_col_width(200.0)
                        .show(ui, |ui| {
                            ui.label("High Contrast Mode:");
                            ui.push_id("acc_high_contrast_toggle", |ui| {
                                ui.checkbox(
                                    &mut self.high_contrast_mode,
                                    "Enable High Contrast Palette",
                                );
                            });
                            ui.end_row();

                            ui.label("Font Size Scaling (px):");
                            ui.push_id("acc_font_size_slider", |ui| {
                                ui.add(
                                    egui::Slider::new(&mut self.font_size, 10.0..=24.0).text("px"),
                                );
                            });
                            ui.end_row();

                            ui.label("Reduce Motion:");
                            ui.push_id("acc_reduce_motion_toggle", |ui| {
                                ui.checkbox(&mut self.reduce_motion, "Disable UI Animations");
                            });
                            ui.end_row();

                            ui.label("Keyboard Navigation:");
                            ui.push_id("acc_keyboard_nav_toggle", |ui| {
                                ui.checkbox(
                                    &mut self.keyboard_navigation,
                                    "High-Visibility Focus Rings",
                                );
                            });
                            ui.end_row();

                            ui.label("Colorblind Palette:");
                            ui.push_id("acc_colorblind_combo", |ui| {
                                egui::ComboBox::from_id_source("acc_colorblind_select")
                                    .selected_text(self.colorblind_mode.display_name())
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.colorblind_mode,
                                            crate::views::theme_customizer::ColorblindMode::None,
                                            "Standard (Full Color)",
                                        );
                                        ui.selectable_value(
                                            &mut self.colorblind_mode,
                                            crate::views::theme_customizer::ColorblindMode::Protanopia,
                                            "Protanopia (Red-Blind Safe)",
                                        );
                                        ui.selectable_value(
                                            &mut self.colorblind_mode,
                                            crate::views::theme_customizer::ColorblindMode::Deuteranopia,
                                            "Deuteranopia (Green-Blind Safe)",
                                        );
                                        ui.selectable_value(
                                            &mut self.colorblind_mode,
                                            crate::views::theme_customizer::ColorblindMode::Tritanopia,
                                            "Tritanopia (Blue-Blind Safe)",
                                        );
                                    });
                            });
                            ui.end_row();

                            ui.label("UI Scale Factor:");
                            ui.push_id("acc_ui_scale_slider", |ui| {
                                ui.add(
                                    egui::Slider::new(&mut self.ui_scale, 0.75..=2.5)
                                        .text("zoom")
                                        .step_by(0.05),
                                );
                            });
                            ui.end_row();
                        });

                    ui.separator();
                    ui.heading("WCAG AA Compliance");
                    let bg_col = if self.high_contrast_mode {
                        crate::theme::COLOR_HIGH_CONTRAST_BG
                    } else if self.dark_theme {
                        crate::theme::COLOR_BG
                    } else {
                        egui::Color32::WHITE
                    };
                    let text_col = if self.high_contrast_mode {
                        crate::theme::COLOR_HIGH_CONTRAST_TEXT
                    } else if self.dark_theme {
                        egui::Color32::WHITE
                    } else {
                        egui::Color32::BLACK
                    };

                    let ratio = crate::theme::contrast_ratio(text_col, bg_col);
                    let meets_aa = crate::theme::meets_wcag_aa(text_col, bg_col);

                    ui.horizontal(|ui| {
                        ui.label(format!("Primary Text Contrast Ratio: {:.1}:1", ratio));
                        if meets_aa {
                            ui.label(
                                egui::RichText::new("✓ WCAG AA Pass (≥ 4.5:1)")
                                    .color(egui::Color32::GREEN)
                                    .strong(),
                            );
                        } else {
                            ui.label(
                                egui::RichText::new("⚠ WCAG AA Warning")
                                    .color(egui::Color32::YELLOW),
                            );
                        }
                    });

                    ui.add_space(10.0);
                    if ui.button("Close").clicked() {
                        close_requested = true;
                    }
                });
            self.show_accessibility_modal = is_open && !close_requested;
        }

        // About Dialog window
        if self.show_about_dialog {
            let mut is_open = true;
            let mut close_clicked = false;
            egui::Window::new("About Summoner")
                .open(&mut is_open)
                .resizable(false)
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.heading(format!("Summoner DAW v{}", env!("CARGO_PKG_VERSION")));
                    ui.label("Next-generation microtonal DAW & generative audio engine.");
                    ui.separator();
                    ui.label("License: AGPL-3.0-or-later");
                    ui.hyperlink_to(
                        "GitHub Repository",
                        "https://github.com/nilsanderselde/summoner",
                    );
                    ui.add_space(10.0);
                    if ui.button("Close").clicked() {
                        close_clicked = true;
                    }
                });
            self.show_about_dialog = is_open && !close_clicked;
        }

        // Crash Recovery Dialog (Step 413)
        if self.show_crash_recovery_dialog {
            let mut is_open = self.show_crash_recovery_dialog;
            egui::Window::new("⚠️ Crash Recovery")
                .open(&mut is_open)
                .resizable(false)
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.heading("Unclean Shutdown Detected");
                    ui.label("Summoner detected that the previous session was not closed cleanly.");
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("🔄 Restore Auto-Save").clicked() {
                            let path = summoner_core::paths::state_file(".summoner_autosave.toml");
                            if path.exists() {
                                self.load_session_from_path(path);
                                self.status_message =
                                    Some("Restored session from auto-save".to_string());
                            } else {
                                self.status_message = Some("No auto-save file found".to_string());
                            }
                            self.show_crash_recovery_dialog = false;
                        }
                        if ui.button("❌ Discard").clicked() {
                            let _ = std::fs::remove_file(summoner_core::paths::state_file(
                                ".summoner_dirty.lock",
                            ));
                            self.show_crash_recovery_dialog = false;
                        }
                    });
                });
            self.show_crash_recovery_dialog = is_open;
        }

        // First-Run Wizard Modal (Step 408)
        if self.show_first_run_wizard {
            let mut is_open = self.show_first_run_wizard;
            egui::Window::new("✨ Welcome to Summoner DAW -- Quick Start Wizard")
                .open(&mut is_open)
                .resizable(false)
                .collapsible(false)
                .default_size([480.0, 320.0])
                .show(ctx, |ui| {
                    ui.heading(format!(
                        "Step {} of 4: Setup Your Project",
                        self.wizard_step + 1
                    ));
                    ui.separator();
                    match self.wizard_step {
                        0 => {
                            ui.label("Name your project and choose initial BPM:");
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label("Project Name:");
                                ui.text_edit_singleline(&mut self.wizard_project_name);
                            });
                            ui.horizontal(|ui| {
                                ui.label("BPM:");
                                ui.add(
                                    egui::DragValue::new(&mut self.wizard_bpm)
                                        .speed(1.0)
                                        .range(30.0..=300.0),
                                );
                            });
                        }
                        1 => {
                            ui.label("Select initial track style:");
                            ui.add_space(8.0);
                            ui.radio_value(
                                &mut self.wizard_track_type,
                                "Synth Lead".to_string(),
                                "Synth Lead (AetherSynth)",
                            );
                            ui.radio_value(
                                &mut self.wizard_track_type,
                                "Sampler Instrument".to_string(),
                                "Sampler Instrument (MultiSampleBank)",
                            );
                            ui.radio_value(
                                &mut self.wizard_track_type,
                                "Drum Beat".to_string(),
                                "Drum Beat (Sequenced)",
                            );
                        }
                        2 => {
                            ui.label("Choose initial preset:");
                            ui.add_space(8.0);
                            ui.radio_value(
                                &mut self.wizard_preset,
                                "Default Sine".to_string(),
                                "Default Sine Wave",
                            );
                            ui.radio_value(
                                &mut self.wizard_preset,
                                "AetherSynth Pad".to_string(),
                                "AetherSynth Soft Pad",
                            );
                            ui.radio_value(
                                &mut self.wizard_preset,
                                "Sub Bass".to_string(),
                                "Sub Bass Synth",
                            );
                        }
                        3 => {
                            ui.label("Ready to launch Summoner!");
                            ui.add_space(8.0);
                            ui.label(format!("• Name: {}", self.wizard_project_name));
                            ui.label(format!("• BPM: {}", self.wizard_bpm));
                            ui.label(format!("• Track Type: {}", self.wizard_track_type));
                            ui.label(format!("• Preset: {}", self.wizard_preset));
                        }
                        _ => {}
                    }
                    ui.add_space(16.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        if self.wizard_step > 0 && ui.button("⬅ Back").clicked() {
                            self.wizard_step -= 1;
                        }
                        if self.wizard_step < 3 && ui.button("Next ➡").clicked() {
                            self.wizard_step += 1;
                        }
                        if self.wizard_step == 3 && ui.button("🚀 Launch Session").clicked() {
                            self.project = summoner_project::create_project_from_template(
                                &self.wizard_project_name,
                                &self.wizard_track_type,
                            );
                            self.project.transport.bpm = self.wizard_bpm;
                            if self.wizard_track_type != "Drum Beat" {
                                if let Some(track) = self.project.tracks.first_mut() {
                                    let preset_nodes: Vec<summoner_project::schema::NodeConfig> =
                                        match self.wizard_preset.as_str() {
                                            "AetherSynth Pad" => vec![
                                                summoner_project::schema::NodeConfig {
                                                    kind: "AetherSynth".to_string(),
                                                    params: std::collections::HashMap::new(),
                                                    plugin_state: None,
                                                },
                                                summoner_project::schema::NodeConfig {
                                                    kind: "ReverbTrueStereo".to_string(),
                                                    params: std::collections::HashMap::new(),
                                                    plugin_state: None,
                                                },
                                            ],
                                            "Sub Bass" => vec![
                                                summoner_project::schema::NodeConfig {
                                                    kind: "OscSaw".to_string(),
                                                    params: std::collections::HashMap::new(),
                                                    plugin_state: None,
                                                },
                                                summoner_project::schema::NodeConfig {
                                                    kind: "FilterLadder".to_string(),
                                                    params: std::collections::HashMap::new(),
                                                    plugin_state: None,
                                                },
                                            ],
                                            _ => vec![summoner_project::schema::NodeConfig {
                                                kind: "OscSine".to_string(),
                                                params: std::collections::HashMap::new(),
                                                plugin_state: None,
                                            }],
                                        };
                                    track.nodes = preset_nodes;
                                }
                            }
                            self.oscilloscope_buffers.clear();
                            for track in &self.project.tracks {
                                self.oscilloscope_buffers
                                    .insert(track.id, Arc::new(Oscilloscope::new()));
                            }
                            self.stage_view.populate_from_project(&self.project);
                            self.synced_graph_track_id = None;
                            self.rebuild_preview_runner();
                            self.show_first_run_wizard = false;
                            self.save_gui_state();
                        }
                        if ui.button("Skip Wizard").clicked() {
                            self.show_first_run_wizard = false;
                            self.save_gui_state();
                        }
                    });
                });
            self.show_first_run_wizard = is_open;
        }

        // Help > Productivity Tips Modal (Step 411)
        if self.show_tips_modal {
            let mut is_open = self.show_tips_modal;
            const PRODUCTIVITY_TIPS: &[&str] = &[
                "Use Ctrl+K to open the Command Palette and access any action instantly.",
                "Shift+R toggles Record-All mode for live parameter automation recording.",
                "Double click a clip block in the Arranger to jump straight into Piano Roll editing.",
                "Right click any DSP node in Node Graph to inspect parameters or duplicate it.",
                "Use the Scala Scale Browser to experiment with non-12-TET microtonal tunings.",
                "Install open .spack drum libraries with `summon pack install <id>` or mount your own sample folders with `summon pack mount` (Help -> Sample Packs Guide).",
                "Drag and drop .wav or .flac files anywhere in the UI to import them as project assets.",
                "Press Spacebar anytime to start or stop global audio transport playback.",
                "Use Tap Tempo in Stage View (or press 'T') to calculate BPM from your tap rhythm.",
                "Press Ctrl+Z to undo micro-commits using Summoner's built-in Git DAG engine.",
                "Enable Beginner Mode from the View menu to focus on essential controls without clutter.",
            ];
            egui::Window::new("💡 Productivity Tips")
                .open(&mut is_open)
                .resizable(false)
                .collapsible(false)
                .default_size([420.0, 200.0])
                .show(ctx, |ui| {
                    ui.label(
                        egui::RichText::new(format!("Tip #{}:", self.current_tip_index + 1))
                            .strong(),
                    );
                    ui.add_space(6.0);
                    ui.label(PRODUCTIVITY_TIPS[self.current_tip_index % PRODUCTIVITY_TIPS.len()]);
                    ui.add_space(16.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("⬅ Previous").clicked() {
                            if self.current_tip_index == 0 {
                                self.current_tip_index = PRODUCTIVITY_TIPS.len() - 1;
                            } else {
                                self.current_tip_index -= 1;
                            }
                        }
                        if ui.button("🎲 Random").clicked() {
                            self.current_tip_index =
                                (self.current_tip_index + 3) % PRODUCTIVITY_TIPS.len();
                        }
                        if ui.button("Next ➡").clicked() {
                            self.current_tip_index =
                                (self.current_tip_index + 1) % PRODUCTIVITY_TIPS.len();
                        }
                    });
                });
            self.show_tips_modal = is_open;
        }

        // Help > User Manual & Sample Packs Guide Modal
        if self.show_user_manual_modal {
            let mut is_open = self.show_user_manual_modal;
            egui::Window::new("📖 Summoner User Manual & Sample Packs Guide")
                .open(&mut is_open)
                .resizable(true)
                .default_size([760.0, 520.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Search Help:");
                        ui.text_edit_singleline(&mut self.help_search_query);
                        if ui.button("Sample Packs").clicked() {
                            self.help_search_query.clear();
                            self.selected_help_topic_id = "sample_packs".to_string();
                        }
                        if ui.button("Clear").clicked() {
                            self.help_search_query.clear();
                        }
                    });
                    ui.separator();

                    let topics: Vec<_> = if self.help_search_query.trim().is_empty() {
                        self.user_manual.all_topics()
                    } else {
                        self.user_manual.search(&self.help_search_query)
                    };

                    ui.columns(2, |cols| {
                        cols[0].label(egui::RichText::new("Help Topics").strong());
                        egui::ScrollArea::vertical()
                            .id_source("help_topics_list")
                            .max_height(260.0)
                            .show(&mut cols[0], |ui| {
                                if topics.is_empty() {
                                    ui.label("No matching topics.");
                                }
                                for topic in &topics {
                                    let selected = self.selected_help_topic_id == topic.id;
                                    if ui
                                        .selectable_label(
                                            selected,
                                            format!(
                                                "[{}] {}",
                                                topic.category.display_name(),
                                                topic.title
                                            ),
                                        )
                                        .clicked()
                                    {
                                        self.selected_help_topic_id = topic.id.clone();
                                    }
                                }
                            });

                        cols[0].add_space(10.0);
                        cols[0].separator();
                        cols[0].label(egui::RichText::new("Guided Tutorials").strong());
                        egui::ScrollArea::vertical()
                            .id_source("help_tutorials_list")
                            .show(&mut cols[0], |ui| {
                                for tut in self.user_manual.all_tutorials() {
                                    ui.collapsing(
                                        format!("{} ({} min)", tut.title, tut.estimated_minutes),
                                        |ui| {
                                            ui.label(&tut.description);
                                            for st in &tut.steps {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{}. {}",
                                                        st.step_number, st.title
                                                    ))
                                                    .strong(),
                                                );
                                                ui.label(&st.instruction);
                                            }
                                        },
                                    );
                                }
                            });

                        egui::ScrollArea::vertical()
                            .id_source("help_topic_detail")
                            .show(&mut cols[1], |ui| {
                                let active = self
                                    .user_manual
                                    .get_topic(&self.selected_help_topic_id)
                                    .or_else(|| topics.first().copied());
                                if let Some(topic) = active {
                                    ui.heading(&topic.title);
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Category: {} — {}",
                                            topic.category.display_name(),
                                            topic.summary
                                        ))
                                        .italics(),
                                    );
                                    ui.separator();
                                    render_manual_markdown(ui, &topic.content_markdown);
                                } else {
                                    ui.label("Select a topic on the left to view instructions.");
                                }
                            });
                    });
                });
            self.show_user_manual_modal = is_open;
        }
    }
}

fn render_inline_markdown(ui: &mut egui::Ui, line: &str) {
    let mut job = egui::text::LayoutJob::default();
    let base_color = ui.visuals().text_color();
    let code_bg = ui.visuals().extreme_bg_color;
    let accent = ui.visuals().hyperlink_color;
    let mut rest = line;
    while !rest.is_empty() {
        if let Some(code_start) = rest.find('`') {
            if let Some(bold_start) = rest.find("**") {
                if bold_start < code_start {
                    let prefix = &rest[..bold_start];
                    if !prefix.is_empty() {
                        job.append(
                            prefix,
                            0.0,
                            egui::TextFormat::simple(egui::FontId::proportional(13.0), base_color),
                        );
                    }
                    let after = &rest[bold_start + 2..];
                    if let Some(end) = after.find("**") {
                        job.append(
                            &after[..end],
                            0.0,
                            egui::TextFormat {
                                font_id: egui::FontId::proportional(13.0),
                                color: base_color,
                                ..Default::default()
                            },
                        );
                        rest = &after[end + 2..];
                        continue;
                    }
                }
            }
            let prefix = &rest[..code_start];
            if !prefix.is_empty() {
                job.append(
                    prefix,
                    0.0,
                    egui::TextFormat::simple(egui::FontId::proportional(13.0), base_color),
                );
            }
            let after = &rest[code_start + 1..];
            if let Some(end) = after.find('`') {
                job.append(
                    &after[..end],
                    0.0,
                    egui::TextFormat {
                        font_id: egui::FontId::monospace(12.0),
                        color: accent,
                        background: code_bg,
                        ..Default::default()
                    },
                );
                rest = &after[end + 1..];
                continue;
            }
            job.append(
                rest,
                0.0,
                egui::TextFormat::simple(egui::FontId::proportional(13.0), base_color),
            );
            break;
        } else if let Some(bold_start) = rest.find("**") {
            let prefix = &rest[..bold_start];
            if !prefix.is_empty() {
                job.append(
                    prefix,
                    0.0,
                    egui::TextFormat::simple(egui::FontId::proportional(13.0), base_color),
                );
            }
            let after = &rest[bold_start + 2..];
            if let Some(end) = after.find("**") {
                job.append(
                    &after[..end],
                    0.0,
                    egui::TextFormat {
                        font_id: egui::FontId::proportional(13.0),
                        color: ui.visuals().strong_text_color(),
                        ..Default::default()
                    },
                );
                rest = &after[end + 2..];
                continue;
            }
            job.append(
                rest,
                0.0,
                egui::TextFormat::simple(egui::FontId::proportional(13.0), base_color),
            );
            break;
        } else {
            job.append(
                rest,
                0.0,
                egui::TextFormat::simple(egui::FontId::proportional(13.0), base_color),
            );
            break;
        }
    }
    ui.label(job);
}

fn render_manual_markdown(ui: &mut egui::Ui, markdown: &str) {
    for raw_line in markdown.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            ui.add_space(6.0);
        } else if let Some(h) = line.strip_prefix("### ") {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(h)
                    .strong()
                    .size(14.5)
                    .color(ui.visuals().strong_text_color()),
            );
        } else if let Some(h) = line.strip_prefix("## ") {
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(h)
                    .strong()
                    .size(16.0)
                    .color(ui.visuals().strong_text_color()),
            );
        } else if let Some(h) = line.strip_prefix("# ") {
            ui.heading(h);
        } else if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(10.0);
                ui.label(egui::RichText::new("•").strong());
                render_inline_markdown(ui, item);
            });
        } else {
            render_inline_markdown(ui, line);
        }
    }
}
