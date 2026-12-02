use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn show_multiband_decompressor_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_multiband_decompressor_modal {
            return;
        }

        let mut is_open = self.show_multiband_decompressor_modal;
        let mut close_modal = false;

        egui::Window::new("📈 Mastering Linear-Phase Multiband Upward De-Compressor HUD")
            .id(egui::Id::new("multiband_decompressor_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mastering Upward Dynamic Expansion, Crest Headroom Restoration & FIR Crossover (Milestones 33 & 34)")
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
                self.multiband_decompressor_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_multiband_decompressor_modal = is_open;
        self.sync_multiband_decompressor_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_multiband_decompressor_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let band_idx = self.multiband_decompressor_view.selected_band.min(3);
        let thresh = self.multiband_decompressor_view.threshold_db[band_idx];
        let ratio = self.multiband_decompressor_view.ratio[band_idx];
        let range = self.multiband_decompressor_view.range_db[band_idx];
        let crest = self.multiband_decompressor_view.dynamic_crest_factor_db;

        self.device_rack_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("threshold".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("ratio".to_string(), ratio);
        self.device_rack_state
            .node_param_values
            .insert("range_db".to_string(), range);
        self.device_rack_state
            .node_param_values
            .insert("range".to_string(), range);
        self.device_rack_state
            .node_param_values
            .insert("dynamic_crest_factor_db".to_string(), crest);

        self.inspector_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("threshold".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("ratio".to_string(), ratio);
        self.inspector_state
            .node_param_values
            .insert("range_db".to_string(), range);
        self.inspector_state
            .node_param_values
            .insert("range".to_string(), range);
        self.inspector_state
            .node_param_values
            .insert("dynamic_crest_factor_db".to_string(), crest);

        if let Some(ref bus) = self.live_param_bus {
            let pid_th = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_rt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_rg = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_cr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_th).is_some() {
                bus.set(pid_th, thresh);
            }
            if bus.get(pid_rt).is_some() {
                bus.set(pid_rt, ratio);
            }
            if bus.get(pid_rg).is_some() {
                bus.set(pid_rg, range);
            }
            if bus.get(pid_cr).is_some() {
                bus.set(pid_cr, crest);
            }
        }
    }

    pub fn open_dynamic_stereo_width_hud(&mut self) {
        self.show_dynamic_stereo_width_modal = true;
    }

    pub fn close_dynamic_stereo_width_hud(&mut self) {
        self.show_dynamic_stereo_width_modal = false;
    }

    pub fn is_dynamic_stereo_width_hud_open(&self) -> bool {
        self.show_dynamic_stereo_width_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_dynamic_stereo_width_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_dynamic_stereo_width_modal {
            return;
        }

        let mut is_open = self.show_dynamic_stereo_width_modal;
        let mut close_modal = false;

        egui::Window::new("🌐 Mastering Dynamic Stereo Width & Side Phase Unmasker HUD")
            .id(egui::Id::new("dynamic_stereo_width_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mastering Multi-Band Stereo Width, Elliptical Bass Mono & Side Phase Correlation (Milestones 33 & 34)")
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
                self.dynamic_stereo_width_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_dynamic_stereo_width_modal = is_open;
        self.sync_dynamic_stereo_width_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_dynamic_stereo_width_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let bass_hz = self.dynamic_stereo_width_view.elliptical_bass_hz;
        let width_ratio = self.dynamic_stereo_width_view.side_width_ratio;
        let correlation = self.dynamic_stereo_width_view.phase_correlation;
        let mono_compat = self.dynamic_stereo_width_view.mono_compatibility;

        self.device_rack_state
            .node_param_values
            .insert("elliptical_bass_hz".to_string(), bass_hz);
        self.device_rack_state
            .node_param_values
            .insert("bass_cutoff_hz".to_string(), bass_hz);
        self.device_rack_state
            .node_param_values
            .insert("side_width_ratio".to_string(), width_ratio);
        self.device_rack_state
            .node_param_values
            .insert("width".to_string(), width_ratio);
        self.device_rack_state
            .node_param_values
            .insert("phase_correlation".to_string(), correlation);
        self.device_rack_state
            .node_param_values
            .insert("mono_compatibility".to_string(), mono_compat);

        self.inspector_state
            .node_param_values
            .insert("elliptical_bass_hz".to_string(), bass_hz);
        self.inspector_state
            .node_param_values
            .insert("bass_cutoff_hz".to_string(), bass_hz);
        self.inspector_state
            .node_param_values
            .insert("side_width_ratio".to_string(), width_ratio);
        self.inspector_state
            .node_param_values
            .insert("width".to_string(), width_ratio);
        self.inspector_state
            .node_param_values
            .insert("phase_correlation".to_string(), correlation);
        self.inspector_state
            .node_param_values
            .insert("mono_compatibility".to_string(), mono_compat);

        if let Some(ref bus) = self.live_param_bus {
            let pid_b = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_w = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_c = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_m = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_b).is_some() {
                bus.set(pid_b, bass_hz);
            }
            if bus.get(pid_w).is_some() {
                bus.set(pid_w, width_ratio);
            }
            if bus.get(pid_c).is_some() {
                bus.set(pid_c, correlation);
            }
            if bus.get(pid_m).is_some() {
                bus.set(pid_m, mono_compat);
            }
        }
    }

    pub fn open_dynamic_crest_shaper_hud(&mut self) {
        self.show_dynamic_crest_shaper_modal = true;
    }

    pub fn close_dynamic_crest_shaper_hud(&mut self) {
        self.show_dynamic_crest_shaper_modal = false;
    }

    pub fn is_dynamic_crest_shaper_hud_open(&self) -> bool {
        self.show_dynamic_crest_shaper_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_dynamic_crest_shaper_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_dynamic_crest_shaper_modal {
            return;
        }

        let mut is_open = self.show_dynamic_crest_shaper_modal;
        let mut close_modal = false;

        egui::Window::new("💥 Mastering Multi-Band Dynamic Crest Shaper & Punch Leveler HUD")
            .id(egui::Id::new("dynamic_crest_shaper_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mastering Peak-to-RMS Headroom Sculpting, Upward Expansion & Punch Leveling (Milestones 33 & 34)")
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
                self.dynamic_crest_shaper_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_dynamic_crest_shaper_modal = is_open;
        self.sync_dynamic_crest_shaper_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_dynamic_crest_shaper_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let target_crest = self.dynamic_crest_shaper_view.target_crest_db;
        let expansion = self.dynamic_crest_shaper_view.expansion_ratio;
        let comp = self.dynamic_crest_shaper_view.downward_comp_ratio;
        let attack = self.dynamic_crest_shaper_view.attack_ms;
        let release = self.dynamic_crest_shaper_view.release_ms;

        self.device_rack_state
            .node_param_values
            .insert("target_crest_db".to_string(), target_crest);
        self.device_rack_state
            .node_param_values
            .insert("crest".to_string(), target_crest);
        self.device_rack_state
            .node_param_values
            .insert("expansion_ratio".to_string(), expansion);
        self.device_rack_state
            .node_param_values
            .insert("ratio".to_string(), expansion);
        self.device_rack_state
            .node_param_values
            .insert("downward_comp_ratio".to_string(), comp);
        self.device_rack_state
            .node_param_values
            .insert("attack_ms".to_string(), attack);
        self.device_rack_state
            .node_param_values
            .insert("release_ms".to_string(), release);

        self.inspector_state
            .node_param_values
            .insert("target_crest_db".to_string(), target_crest);
        self.inspector_state
            .node_param_values
            .insert("crest".to_string(), target_crest);
        self.inspector_state
            .node_param_values
            .insert("expansion_ratio".to_string(), expansion);
        self.inspector_state
            .node_param_values
            .insert("ratio".to_string(), expansion);
        self.inspector_state
            .node_param_values
            .insert("downward_comp_ratio".to_string(), comp);
        self.inspector_state
            .node_param_values
            .insert("attack_ms".to_string(), attack);
        self.inspector_state
            .node_param_values
            .insert("release_ms".to_string(), release);

        if let Some(ref bus) = self.live_param_bus {
            let pid_cr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_ex = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_co = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_at = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_cr).is_some() {
                bus.set(pid_cr, target_crest);
            }
            if bus.get(pid_ex).is_some() {
                bus.set(pid_ex, expansion);
            }
            if bus.get(pid_co).is_some() {
                bus.set(pid_co, comp);
            }
            if bus.get(pid_at).is_some() {
                bus.set(pid_at, attack);
            }
        }
    }

    pub fn open_linear_phase_crossover_hud(&mut self) {
        self.show_linear_phase_crossover_modal = true;
    }

    pub fn close_linear_phase_crossover_hud(&mut self) {
        self.show_linear_phase_crossover_modal = false;
    }

    pub fn is_linear_phase_crossover_hud_open(&self) -> bool {
        self.show_linear_phase_crossover_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_linear_phase_crossover_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_linear_phase_crossover_modal {
            return;
        }

        let mut is_open = self.show_linear_phase_crossover_modal;
        let mut close_modal = false;

        egui::Window::new("🎚 Mastering Dynamic Linear-Phase Crossover & Multiband Limiter HUD")
            .id(egui::Id::new("linear_phase_crossover_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mastering 4-Band Linear-Phase FIR Split, Zero Group Delay & Dynamic Brickwall Limiter (Milestones 33 & 34)")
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
                self.linear_phase_crossover_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_linear_phase_crossover_modal = is_open;
        self.sync_linear_phase_crossover_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_linear_phase_crossover_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let low_hz = self.linear_phase_crossover_view.split_low_hz;
        let mid_hz = self.linear_phase_crossover_view.split_mid_hz;
        let high_hz = self.linear_phase_crossover_view.split_high_hz;
        let ceiling = self.linear_phase_crossover_view.ceiling_db;
        let delay = self.linear_phase_crossover_view.group_delay_ms;

        self.device_rack_state
            .node_param_values
            .insert("split_low_hz".to_string(), low_hz);
        self.device_rack_state
            .node_param_values
            .insert("split_mid_hz".to_string(), mid_hz);
        self.device_rack_state
            .node_param_values
            .insert("split_high_hz".to_string(), high_hz);
        self.device_rack_state
            .node_param_values
            .insert("ceiling_db".to_string(), ceiling);
        self.device_rack_state
            .node_param_values
            .insert("ceiling".to_string(), ceiling);
        self.device_rack_state
            .node_param_values
            .insert("group_delay_ms".to_string(), delay);

        self.inspector_state
            .node_param_values
            .insert("split_low_hz".to_string(), low_hz);
        self.inspector_state
            .node_param_values
            .insert("split_mid_hz".to_string(), mid_hz);
        self.inspector_state
            .node_param_values
            .insert("split_high_hz".to_string(), high_hz);
        self.inspector_state
            .node_param_values
            .insert("ceiling_db".to_string(), ceiling);
        self.inspector_state
            .node_param_values
            .insert("ceiling".to_string(), ceiling);
        self.inspector_state
            .node_param_values
            .insert("group_delay_ms".to_string(), delay);

        if let Some(ref bus) = self.live_param_bus {
            let pid_low = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_mid = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_hig = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_cei = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_low).is_some() {
                bus.set(pid_low, low_hz);
            }
            if bus.get(pid_mid).is_some() {
                bus.set(pid_mid, mid_hz);
            }
            if bus.get(pid_hig).is_some() {
                bus.set(pid_hig, high_hz);
            }
            if bus.get(pid_cei).is_some() {
                bus.set(pid_cei, ceiling);
            }
        }
    }

    pub fn open_parallel_transient_saturator_hud(&mut self) {
        self.show_parallel_transient_saturator_modal = true;
    }

    pub fn close_parallel_transient_saturator_hud(&mut self) {
        self.show_parallel_transient_saturator_modal = false;
    }

    pub fn is_parallel_transient_saturator_hud_open(&self) -> bool {
        self.show_parallel_transient_saturator_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_parallel_transient_saturator_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_parallel_transient_saturator_modal {
            return;
        }

        let mut is_open = self.show_parallel_transient_saturator_modal;
        let mut close_modal = false;

        egui::Window::new("🔥 Mastering Multi-Bus Parallel Dynamic Transient / Body Saturator HUD")
            .id(egui::Id::new("parallel_transient_saturator_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mastering Parallel Wet/Dry Transient & Body Sustain Saturation Stage (Milestones 33 & 34)")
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
                self.parallel_transient_saturator_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_parallel_transient_saturator_modal = is_open;
        self.sync_parallel_transient_saturator_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_parallel_transient_saturator_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let blend = self.parallel_transient_saturator_view.blend_ratio;
        let drive = self.parallel_transient_saturator_view.transient_drive_db;
        let body = self.parallel_transient_saturator_view.body_sustain_drive_db;
        let thd = self.parallel_transient_saturator_view.thd_percent;
        let crest = self.parallel_transient_saturator_view.crest_factor_db;

        self.device_rack_state
            .node_param_values
            .insert("blend_ratio".to_string(), blend);
        self.device_rack_state
            .node_param_values
            .insert("blend".to_string(), blend);
        self.device_rack_state
            .node_param_values
            .insert("transient_drive_db".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("body_sustain_drive_db".to_string(), body);
        self.device_rack_state
            .node_param_values
            .insert("thd_percent".to_string(), thd);
        self.device_rack_state
            .node_param_values
            .insert("crest_factor_db".to_string(), crest);

        self.inspector_state
            .node_param_values
            .insert("blend_ratio".to_string(), blend);
        self.inspector_state
            .node_param_values
            .insert("blend".to_string(), blend);
        self.inspector_state
            .node_param_values
            .insert("transient_drive_db".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("body_sustain_drive_db".to_string(), body);
        self.inspector_state
            .node_param_values
            .insert("thd_percent".to_string(), thd);
        self.inspector_state
            .node_param_values
            .insert("crest_factor_db".to_string(), crest);

        if let Some(ref bus) = self.live_param_bus {
            let pid_bl = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_dr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_bo = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );

            if bus.get(pid_bl).is_some() {
                bus.set(pid_bl, blend);
            }
            if bus.get(pid_dr).is_some() {
                bus.set(pid_dr, drive);
            }
            if bus.get(pid_bo).is_some() {
                bus.set(pid_bo, body);
            }
        }
    }

    pub fn open_midside_focuser_hud(&mut self) {
        self.show_midside_focuser_modal = true;
    }

    pub fn close_midside_focuser_hud(&mut self) {
        self.show_midside_focuser_modal = false;
    }

    pub fn is_midside_focuser_hud_open(&self) -> bool {
        self.show_midside_focuser_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_midside_focuser_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_midside_focuser_modal {
            return;
        }

        let mut is_open = self.show_midside_focuser_modal;
        let mut close_modal = false;

        egui::Window::new("🎯 Mastering Linear-Phase Stereo Mid/Side Dynamic Punch & Mono-Bass Focuser HUD")
            .id(egui::Id::new("midside_focuser_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Surgical Mid/Side Bass Mono Elliptical Filter, Mid Punch & Stereo Correlation (Milestones 33 & 34)")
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
                self.midside_focuser_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_midside_focuser_modal = is_open;
        self.sync_midside_focuser_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_midside_focuser_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let cutoff = self.midside_focuser_view.mono_cutoff_hz;
        let punch = self.midside_focuser_view.mid_punch_boost_db;
        let width = self.midside_focuser_view.side_width_ratio;
        let corr = self.midside_focuser_view.stereo_correlation;

        self.device_rack_state
            .node_param_values
            .insert("mono_cutoff_hz".to_string(), cutoff);
        self.device_rack_state
            .node_param_values
            .insert("cutoff_hz".to_string(), cutoff);
        self.device_rack_state
            .node_param_values
            .insert("mid_punch_boost_db".to_string(), punch);
        self.device_rack_state
            .node_param_values
            .insert("mid_punch".to_string(), punch);
        self.device_rack_state
            .node_param_values
            .insert("side_width_ratio".to_string(), width);
        self.device_rack_state
            .node_param_values
            .insert("width".to_string(), width);
        self.device_rack_state
            .node_param_values
            .insert("stereo_correlation".to_string(), corr);

        self.inspector_state
            .node_param_values
            .insert("mono_cutoff_hz".to_string(), cutoff);
        self.inspector_state
            .node_param_values
            .insert("cutoff_hz".to_string(), cutoff);
        self.inspector_state
            .node_param_values
            .insert("mid_punch_boost_db".to_string(), punch);
        self.inspector_state
            .node_param_values
            .insert("mid_punch".to_string(), punch);
        self.inspector_state
            .node_param_values
            .insert("side_width_ratio".to_string(), width);
        self.inspector_state
            .node_param_values
            .insert("width".to_string(), width);
        self.inspector_state
            .node_param_values
            .insert("stereo_correlation".to_string(), corr);

        if let Some(ref bus) = self.live_param_bus {
            let pid_co = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_pu = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_wi = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );

            if bus.get(pid_co).is_some() {
                bus.set(pid_co, cutoff);
            }
            if bus.get(pid_pu).is_some() {
                bus.set(pid_pu, punch);
            }
            if bus.get(pid_wi).is_some() {
                bus.set(pid_wi, width);
            }
        }
    }

    pub fn open_transient_clipper_hud(&mut self) {
        self.show_transient_clipper_modal = true;
    }

    pub fn close_transient_clipper_hud(&mut self) {
        self.show_transient_clipper_modal = false;
    }

    pub fn is_transient_clipper_hud_open(&self) -> bool {
        self.show_transient_clipper_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_transient_clipper_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_transient_clipper_modal {
            return;
        }

        let mut is_open = self.show_transient_clipper_modal;
        let mut close_modal = false;

        egui::Window::new("💥 Mastering Multi-Band Dynamic Transient Clipper & Oversampled Ceiling HUD")
            .id(egui::Id::new("transient_clipper_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Sub-Millisecond Dynamic Transient Soft/Hard Clipper, True-Peak Oversampling & Crest Control (Milestones 33 & 34)")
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
                self.transient_clipper_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_transient_clipper_modal = is_open;
        self.sync_transient_clipper_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_transient_clipper_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let drive = self.transient_clipper_view.clip_drive_db;
        let knee = self.transient_clipper_view.knee_softness_db;
        let ceil = self.transient_clipper_view.ceiling_dbfs;
        let crest = self.transient_clipper_view.crest_factor_reduction_db;
        let os = self.transient_clipper_view.oversampling_factor as f32;

        self.device_rack_state
            .node_param_values
            .insert("clip_drive_db".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("threshold_db".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("knee_softness_db".to_string(), knee);
        self.device_rack_state
            .node_param_values
            .insert("clip_hardness".to_string(), knee);
        self.device_rack_state
            .node_param_values
            .insert("ceiling_dbfs".to_string(), ceil);
        self.device_rack_state
            .node_param_values
            .insert("ceiling_db".to_string(), ceil);
        self.device_rack_state
            .node_param_values
            .insert("crest_factor_reduction_db".to_string(), crest);
        self.device_rack_state
            .node_param_values
            .insert("oversampling_order".to_string(), os);

        self.inspector_state
            .node_param_values
            .insert("clip_drive_db".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("threshold_db".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("knee_softness_db".to_string(), knee);
        self.inspector_state
            .node_param_values
            .insert("clip_hardness".to_string(), knee);
        self.inspector_state
            .node_param_values
            .insert("ceiling_dbfs".to_string(), ceil);
        self.inspector_state
            .node_param_values
            .insert("ceiling_db".to_string(), ceil);
        self.inspector_state
            .node_param_values
            .insert("crest_factor_reduction_db".to_string(), crest);
        self.inspector_state
            .node_param_values
            .insert("oversampling_order".to_string(), os);

        if let Some(ref bus) = self.live_param_bus {
            let pid_dr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_kn = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_ce = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );

            if bus.get(pid_dr).is_some() {
                bus.set(pid_dr, drive);
            }
            if bus.get(pid_kn).is_some() {
                bus.set(pid_kn, knee);
            }
            if bus.get(pid_ce).is_some() {
                bus.set(pid_ce, ceil);
            }
        }
    }

    pub fn open_tape_flux_master_hud(&mut self) {
        self.show_tape_flux_master_modal = true;
    }

    pub fn close_tape_flux_master_hud(&mut self) {
        self.show_tape_flux_master_modal = false;
    }

    pub fn is_tape_flux_master_hud_open(&self) -> bool {
        self.show_tape_flux_master_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_tape_flux_master_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_tape_flux_master_modal {
            return;
        }

        let mut is_open = self.show_tape_flux_master_modal;
        let mut close_modal = false;

        egui::Window::new("📼 Mastering Multi-Stage Magnetic Tape Flux Saturation & Hysteresis HUD")
            .id(egui::Id::new("tape_flux_master_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Half-Inch Mastering Tape Saturation, Ferromagnetic Hysteresis & HF Bias Compression (Milestones 33 & 34)")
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
                self.tape_flux_master_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_tape_flux_master_modal = is_open;
        self.sync_tape_flux_master_hud_state();
    }
}
