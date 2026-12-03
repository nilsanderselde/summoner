use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn show_plugin_host_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_plugin_host_modal {
            return;
        }

        let mut is_open = self.show_plugin_host_modal;
        let mut close_modal = false;

        egui::Window::new("🔌 VST3 / CLAP / WebAssembly Plugin Host & Automapper HUD")
            .id(egui::Id::new("plugin_host_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 500.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("PluginAudioNode + ClapHostEngine + WasmDspRuntime + IsolatedPluginScanner (Milestones 33 & 34)")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.plugin_host_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_plugin_host_modal = is_open;
        self.sync_plugin_host_hud_state();
    }

    pub fn sync_plugin_host_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let wet = self.plugin_host_view.wet_mix;
        let cutoff = self.plugin_host_view.cutoff_hz;
        let gain = self.plugin_host_view.plugin_gain;
        let mpe = self.plugin_host_view.mpe_timbre;

        self.device_rack_state
            .node_param_values
            .insert("wet_mix".to_string(), wet);
        self.device_rack_state
            .node_param_values
            .insert("cutoff_hz".to_string(), cutoff);
        self.device_rack_state
            .node_param_values
            .insert("plugin_gain".to_string(), gain);
        self.device_rack_state
            .node_param_values
            .insert("mpe_timbre".to_string(), mpe);

        self.inspector_state
            .node_param_values
            .insert("wet_mix".to_string(), wet);
        self.inspector_state
            .node_param_values
            .insert("cutoff_hz".to_string(), cutoff);
        self.inspector_state
            .node_param_values
            .insert("plugin_gain".to_string(), gain);
        self.inspector_state
            .node_param_values
            .insert("mpe_timbre".to_string(), mpe);

        if let Some(ref bus) = self.live_param_bus {
            let pid_wet = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_cut = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_gain = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_mpe = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_wet).is_some() {
                bus.set(pid_wet, wet);
            }
            if bus.get(pid_cut).is_some() {
                bus.set(pid_cut, cutoff);
            }
            if bus.get(pid_gain).is_some() {
                bus.set(pid_gain, gain);
            }
            if bus.get(pid_mpe).is_some() {
                bus.set(pid_mpe, mpe);
            }
        }
    }

    pub fn open_ai_autonomous_mastering_hud(&mut self) {
        self.show_ai_autonomous_mastering_modal = true;
    }

    pub fn close_ai_autonomous_mastering_hud(&mut self) {
        self.show_ai_autonomous_mastering_modal = false;
    }

    pub fn is_ai_autonomous_mastering_hud_open(&self) -> bool {
        self.show_ai_autonomous_mastering_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_ai_autonomous_mastering_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_ai_autonomous_mastering_modal {
            return;
        }

        let mut is_open = self.show_ai_autonomous_mastering_modal;
        let mut close_modal = false;

        egui::Window::new("👑 AI Autonomous Mastering, Drum Replacer & Room Acoustic Matcher HUD")
            .id(egui::Id::new("ai_autonomous_mastering_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 500.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("AiAutonomousMasteringEngine + AutomatedDrumReplacer + NeuralRoomAcousticMatcher (Milestones 33 & 34)")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.ai_autonomous_mastering_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_ai_autonomous_mastering_modal = is_open;
        self.sync_ai_autonomous_mastering_hud_state();
    }

    pub fn sync_ai_autonomous_mastering_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let lufs = self.ai_autonomous_mastering_view.target_lufs;
        let ceil = self.ai_autonomous_mastering_view.ceiling_db;
        let drum_blend = self.ai_autonomous_mastering_view.drum_blend;
        let rt60 = self.ai_autonomous_mastering_view.room_rt60_sec;

        self.device_rack_state
            .node_param_values
            .insert("target_lufs".to_string(), lufs);
        self.device_rack_state
            .node_param_values
            .insert("ceiling_db".to_string(), ceil);
        self.device_rack_state
            .node_param_values
            .insert("drum_blend".to_string(), drum_blend);
        self.device_rack_state
            .node_param_values
            .insert("room_rt60_sec".to_string(), rt60);

        self.inspector_state
            .node_param_values
            .insert("target_lufs".to_string(), lufs);
        self.inspector_state
            .node_param_values
            .insert("ceiling_db".to_string(), ceil);
        self.inspector_state
            .node_param_values
            .insert("drum_blend".to_string(), drum_blend);
        self.inspector_state
            .node_param_values
            .insert("room_rt60_sec".to_string(), rt60);

        if let Some(ref bus) = self.live_param_bus {
            let pid_lufs = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_ceil = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_drum = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_rt60 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_lufs).is_some() {
                bus.set(pid_lufs, lufs);
            }
            if bus.get(pid_ceil).is_some() {
                bus.set(pid_ceil, ceil);
            }
            if bus.get(pid_drum).is_some() {
                bus.set(pid_drum, drum_blend);
            }
            if bus.get(pid_rt60).is_some() {
                bus.set(pid_rt60, rt60);
            }
        }
    }

    pub fn open_hardware_control_surface_hud(&mut self) {
        self.show_hardware_control_surface_modal = true;
    }

    pub fn close_hardware_control_surface_hud(&mut self) {
        self.show_hardware_control_surface_modal = false;
    }

    pub fn is_hardware_control_surface_hud_open(&self) -> bool {
        self.show_hardware_control_surface_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_hardware_control_surface_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_hardware_control_surface_modal {
            return;
        }

        let mut is_open = self.show_hardware_control_surface_modal;
        let mut close_modal = false;

        egui::Window::new("🎛 Hardware Control Surface, CV/Gate Modular Output & DIN Sync24 Bridge HUD")
            .id(egui::Id::new("hardware_control_surface_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 500.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("PushControllerDriver + McuControllerDriver + CvGateGenerator + DinSyncGenerator (Milestones 33 & 34)")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.hardware_control_surface_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_hardware_control_surface_modal = is_open;
        self.sync_hardware_control_surface_hud_state();
    }

    pub fn sync_hardware_control_surface_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let cv = self.hardware_control_surface_view.cv_voltage;
        let offset = self.hardware_control_surface_view.clock_offset_ms;
        let vpo = self.hardware_control_surface_view.volts_per_octave;
        let bpm = self.hardware_control_surface_view.din_sync_bpm;

        self.device_rack_state
            .node_param_values
            .insert("cv_voltage".to_string(), cv);
        self.device_rack_state
            .node_param_values
            .insert("clock_offset_ms".to_string(), offset);
        self.device_rack_state
            .node_param_values
            .insert("volts_per_octave".to_string(), vpo);
        self.device_rack_state
            .node_param_values
            .insert("din_sync_bpm".to_string(), bpm);

        self.inspector_state
            .node_param_values
            .insert("cv_voltage".to_string(), cv);
        self.inspector_state
            .node_param_values
            .insert("clock_offset_ms".to_string(), offset);
        self.inspector_state
            .node_param_values
            .insert("volts_per_octave".to_string(), vpo);
        self.inspector_state
            .node_param_values
            .insert("din_sync_bpm".to_string(), bpm);

        if let Some(ref bus) = self.live_param_bus {
            let pid_cv = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_off = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_vpo = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_bpm = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_cv).is_some() {
                bus.set(pid_cv, cv);
            }
            if bus.get(pid_off).is_some() {
                bus.set(pid_off, offset);
            }
            if bus.get(pid_vpo).is_some() {
                bus.set(pid_vpo, vpo);
            }
            if bus.get(pid_bpm).is_some() {
                bus.set(pid_bpm, bpm);
            }
        }
    }

    pub fn open_parametric_eq_hud(&mut self) {
        self.show_parametric_eq_modal = true;
    }

    pub fn close_parametric_eq_hud(&mut self) {
        self.show_parametric_eq_modal = false;
    }

    pub fn is_parametric_eq_hud_open(&self) -> bool {
        self.show_parametric_eq_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_parametric_eq_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_parametric_eq_modal {
            return;
        }

        let mut is_open = self.show_parametric_eq_modal;
        let mut close_modal = false;

        egui::Window::new("🎚 8-Band Parametric Equalizer & Biquad Magnitude Response HUD")
            .id(egui::Id::new("parametric_eq_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 500.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("ParametricEqNode + FilterBiquad RBJ Transfer Function (Milestones 33 & 34)")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.parametric_eq_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_parametric_eq_modal = is_open;
        self.sync_parametric_eq_hud_state();
    }

    pub fn sync_parametric_eq_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let freq = self.parametric_eq_view.active_freq_hz;
        let gain = self.parametric_eq_view.active_gain_db;
        let q = self.parametric_eq_view.active_q;
        let trim = self.parametric_eq_view.output_trim_db;

        self.device_rack_state
            .node_param_values
            .insert("eq_freq_hz".to_string(), freq);
        self.device_rack_state
            .node_param_values
            .insert("eq_gain_db".to_string(), gain);
        self.device_rack_state
            .node_param_values
            .insert("eq_q".to_string(), q);
        self.device_rack_state
            .node_param_values
            .insert("eq_output_trim_db".to_string(), trim);

        self.inspector_state
            .node_param_values
            .insert("eq_freq_hz".to_string(), freq);
        self.inspector_state
            .node_param_values
            .insert("eq_gain_db".to_string(), gain);
        self.inspector_state
            .node_param_values
            .insert("eq_q".to_string(), q);
        self.inspector_state
            .node_param_values
            .insert("eq_output_trim_db".to_string(), trim);

        if let Some(ref bus) = self.live_param_bus {
            let pid_freq = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_gain = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_q = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_trim = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_freq).is_some() {
                bus.set(pid_freq, freq);
            }
            if bus.get(pid_gain).is_some() {
                bus.set(pid_gain, gain);
            }
            if bus.get(pid_q).is_some() {
                bus.set(pid_q, q);
            }
            if bus.get(pid_trim).is_some() {
                bus.set(pid_trim, trim);
            }
        }
    }

    pub fn open_sfz_sampler_hud(&mut self) {
        self.show_sfz_sampler_modal = true;
    }

    pub fn close_sfz_sampler_hud(&mut self) {
        self.show_sfz_sampler_modal = false;
    }

    pub fn is_sfz_sampler_hud_open(&self) -> bool {
        self.show_sfz_sampler_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_sfz_sampler_modal_window(&mut self, ui: &mut egui::Ui) {
        self.show_sfz_sampler_modal_window_with_track(ui, None);
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_sfz_sampler_modal_window_with_track(
        &mut self,
        ui: &mut egui::Ui,
        track: Option<&mut summoner_project::schema::TrackConfig>,
    ) {
        if !self.show_sfz_sampler_modal {
            return;
        }

        let mut is_open = self.show_sfz_sampler_modal;
        let mut close_modal = false;

        egui::Window::new("🎹 Multi-Sample SFZ Keyzone & Velocity Layer Mapper HUD")
            .id(egui::Id::new("sfz_sampler_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 500.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("MultiSamplerNode + MultiSampleBank + LoopMode Engine (Milestones 33 & 34)")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.sfz_sampler_view.show_with_track(ui, track);
            });

        if close_modal {
            is_open = false;
        }
        self.show_sfz_sampler_modal = is_open;
        self.sync_sfz_sampler_hud_state();
    }

    pub fn sync_sfz_sampler_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let l_start = self.sfz_sampler_view.loop_start_norm;
        let l_len = self.sfz_sampler_view.loop_length_norm;
        let fine = self.sfz_sampler_view.fine_tune_cents;
        let xfade = self.sfz_sampler_view.crossfade_ms;

        self.device_rack_state
            .node_param_values
            .insert("sfz_loop_start".to_string(), l_start);
        self.device_rack_state
            .node_param_values
            .insert("sfz_loop_length".to_string(), l_len);
        self.device_rack_state
            .node_param_values
            .insert("sfz_fine_tune_cents".to_string(), fine);
        self.device_rack_state
            .node_param_values
            .insert("sfz_crossfade_ms".to_string(), xfade);

        self.inspector_state
            .node_param_values
            .insert("sfz_loop_start".to_string(), l_start);
        self.inspector_state
            .node_param_values
            .insert("sfz_loop_length".to_string(), l_len);
        self.inspector_state
            .node_param_values
            .insert("sfz_fine_tune_cents".to_string(), fine);
        self.inspector_state
            .node_param_values
            .insert("sfz_crossfade_ms".to_string(), xfade);

        if let Some(ref bus) = self.live_param_bus {
            let pid_start = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_len = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_fine = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_xfade = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_start).is_some() {
                bus.set(pid_start, l_start);
            }
            if bus.get(pid_len).is_some() {
                bus.set(pid_len, l_len);
            }
            if bus.get(pid_fine).is_some() {
                bus.set(pid_fine, fine);
            }
            if bus.get(pid_xfade).is_some() {
                bus.set(pid_xfade, xfade);
            }
        }
    }

    pub fn open_aether_synth_hud(&mut self) {
        self.show_aether_synth_modal = true;
    }

    pub fn close_aether_synth_hud(&mut self) {
        self.show_aether_synth_modal = false;
    }

    pub fn is_aether_synth_hud_open(&self) -> bool {
        self.show_aether_synth_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_aether_synth_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_aether_synth_modal {
            return;
        }

        let mut is_open = self.show_aether_synth_modal;
        let mut close_modal = false;

        egui::Window::new("🌌 Aether Subtractive & Glitch Composite Synthesizer HUD")
            .id(egui::Id::new("aether_synth_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 500.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("AetherSynth + GlitchAetherMachine + CyberpunkSubSynth (Milestones 33 & 34)")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.aether_synth_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_aether_synth_modal = is_open;
        self.sync_aether_synth_hud_state();
    }

    pub fn sync_aether_synth_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let mix = self.aether_synth_view.osc_mix;
        let cut = self.aether_synth_view.filter_cutoff_hz;
        let res = self.aether_synth_view.filter_resonance;
        let lfo = self.aether_synth_view.lfo_rate_hz;

        self.device_rack_state
            .node_param_values
            .insert("aether_osc_mix".to_string(), mix);
        self.device_rack_state
            .node_param_values
            .insert("aether_cutoff_hz".to_string(), cut);
        self.device_rack_state
            .node_param_values
            .insert("aether_resonance".to_string(), res);
        self.device_rack_state
            .node_param_values
            .insert("aether_lfo_hz".to_string(), lfo);

        self.inspector_state
            .node_param_values
            .insert("aether_osc_mix".to_string(), mix);
        self.inspector_state
            .node_param_values
            .insert("aether_cutoff_hz".to_string(), cut);
        self.inspector_state
            .node_param_values
            .insert("aether_resonance".to_string(), res);
        self.inspector_state
            .node_param_values
            .insert("aether_lfo_hz".to_string(), lfo);

        if let Some(ref bus) = self.live_param_bus {
            let pid_mix = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_cut = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_res = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_lfo = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_mix).is_some() {
                bus.set(pid_mix, mix);
            }
            if bus.get(pid_cut).is_some() {
                bus.set(pid_cut, cut);
            }
            if bus.get(pid_res).is_some() {
                bus.set(pid_res, res);
            }
            if bus.get(pid_lfo).is_some() {
                bus.set(pid_lfo, lfo);
            }
        }
    }

    pub fn open_polyphase_oversampler_hud(&mut self) {
        self.show_polyphase_oversampler_modal = true;
    }

    pub fn close_polyphase_oversampler_hud(&mut self) {
        self.show_polyphase_oversampler_modal = false;
    }

    pub fn is_polyphase_oversampler_hud_open(&self) -> bool {
        self.show_polyphase_oversampler_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_polyphase_oversampler_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_polyphase_oversampler_modal {
            return;
        }

        let mut is_open = self.show_polyphase_oversampler_modal;
        let mut close_modal = false;

        egui::Window::new("📈 Polyphase 12-Tap Half-Band FIR Anti-Aliasing Oversampler HUD")
            .id(egui::Id::new("polyphase_oversampler_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 500.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Oversampler 2x/4x/8x Zero-Stuffing + 12-Tap Half-Band FIR (Milestones 33 & 34)")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.polyphase_oversampler_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_polyphase_oversampler_modal = is_open;
        self.sync_polyphase_oversampler_hud_state();
    }

    pub fn sync_polyphase_oversampler_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let drive = self.polyphase_oversampler_view.nonlinear_drive;
        let stop_db = self.polyphase_oversampler_view.stopband_attenuation_db;
        let cut_frac = self.polyphase_oversampler_view.cutoff_nyquist_fraction;
        let wet = self.polyphase_oversampler_view.wet_mix;

        self.device_rack_state
            .node_param_values
            .insert("oversample_drive".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("oversample_stopband_db".to_string(), stop_db);
        self.device_rack_state
            .node_param_values
            .insert("oversample_cutoff_fraction".to_string(), cut_frac);
        self.device_rack_state
            .node_param_values
            .insert("oversample_wet_mix".to_string(), wet);

        self.inspector_state
            .node_param_values
            .insert("oversample_drive".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("oversample_stopband_db".to_string(), stop_db);
        self.inspector_state
            .node_param_values
            .insert("oversample_cutoff_fraction".to_string(), cut_frac);
        self.inspector_state
            .node_param_values
            .insert("oversample_wet_mix".to_string(), wet);

        if let Some(ref bus) = self.live_param_bus {
            let pid_drv = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_stp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_cut = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_wet = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_drv).is_some() {
                bus.set(pid_drv, drive);
            }
            if bus.get(pid_stp).is_some() {
                bus.set(pid_stp, stop_db);
            }
            if bus.get(pid_cut).is_some() {
                bus.set(pid_cut, cut_frac);
            }
            if bus.get(pid_wet).is_some() {
                bus.set(pid_wet, wet);
            }
        }
    }

    pub fn open_simd_poly_wavetable_hud(&mut self) {
        self.show_simd_poly_wavetable_modal = true;
    }

    pub fn close_simd_poly_wavetable_hud(&mut self) {
        self.show_simd_poly_wavetable_modal = false;
    }

    pub fn is_simd_poly_wavetable_hud_open(&self) -> bool {
        self.show_simd_poly_wavetable_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_simd_poly_wavetable_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_simd_poly_wavetable_modal {
            return;
        }

        let mut is_open = self.show_simd_poly_wavetable_modal;
        let mut close_modal = false;

        egui::Window::new("🌊 SIMD 4-Wide Polyphonic Wavetable Oscillator HUD")
            .id(egui::Id::new("simd_poly_wavetable_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 500.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("SimdPolyWavetableOscillator + 4-Pt Hermite AA (2048-pt / 16 Voices) (Milestones 33 & 34)")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.simd_poly_wavetable_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_simd_poly_wavetable_modal = is_open;
        self.sync_simd_poly_wavetable_hud_state();
    }

    pub fn sync_simd_poly_wavetable_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let morph = self.simd_poly_wavetable_view.morph;
        let freq = self.simd_poly_wavetable_view.fundamental_freq_hz;
        let voices = self.simd_poly_wavetable_view.active_voices as f32;
        let atk = self.simd_poly_wavetable_view.attack_rate;

        self.device_rack_state
            .node_param_values
            .insert("poly_wavetable_morph".to_string(), morph);
        self.device_rack_state
            .node_param_values
            .insert("poly_wavetable_freq_hz".to_string(), freq);
        self.device_rack_state
            .node_param_values
            .insert("poly_wavetable_voices".to_string(), voices);
        self.device_rack_state
            .node_param_values
            .insert("poly_wavetable_attack".to_string(), atk);

        self.inspector_state
            .node_param_values
            .insert("poly_wavetable_morph".to_string(), morph);
        self.inspector_state
            .node_param_values
            .insert("poly_wavetable_freq_hz".to_string(), freq);
        self.inspector_state
            .node_param_values
            .insert("poly_wavetable_voices".to_string(), voices);
        self.inspector_state
            .node_param_values
            .insert("poly_wavetable_attack".to_string(), atk);

        if let Some(ref bus) = self.live_param_bus {
            let pid_m = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_f = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_v = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_a = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_m).is_some() {
                bus.set(pid_m, morph);
            }
            if bus.get(pid_f).is_some() {
                bus.set(pid_f, freq);
            }
            if bus.get(pid_v).is_some() {
                bus.set(pid_v, voices);
            }
            if bus.get(pid_a).is_some() {
                bus.set(pid_a, atk);
            }
        }
    }

    pub fn open_multiband_compressor_hud(&mut self) {
        self.show_multiband_compressor_modal = true;
    }

    pub fn close_multiband_compressor_hud(&mut self) {
        self.show_multiband_compressor_modal = false;
    }

    pub fn is_multiband_compressor_hud_open(&self) -> bool {
        self.show_multiband_compressor_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_multiband_compressor_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_multiband_compressor_modal {
            return;
        }

        let mut is_open = self.show_multiband_compressor_modal;
        let mut close_modal = false;

        egui::Window::new("🎚 3-Band SVF Crossover Multiband Compressor HUD")
            .id(egui::Id::new("multiband_compressor_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 500.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("MultibandCompressorNode + FilterSVF Low/Mid/High Crossovers (Milestones 33 & 34)")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.multiband_compressor_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_multiband_compressor_modal = is_open;
        self.sync_multiband_compressor_hud_state();
    }
}
