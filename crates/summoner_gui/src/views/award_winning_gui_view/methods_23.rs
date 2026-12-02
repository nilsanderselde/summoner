use super::*;

impl AwardWinningGuiView {
    pub fn is_oversampled_limiter_hud_open(&self) -> bool {
        self.show_oversampled_limiter_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_oversampled_limiter_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_oversampled_limiter_modal {
            return;
        }

        let mut is_open = self.show_oversampled_limiter_modal;
        let mut close_modal = false;

        egui::Window::new("🛡️ Mastering True-Peak 8x Oversampled Limiter & Noise Shaping HUD")
            .id(egui::Id::new("oversampled_limiter_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mastering Brickwall True-Peak Limiter, 8x FIR Oversampling & Dither Shaping (Milestones 33 & 34)")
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
                self.oversampled_limiter_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_oversampled_limiter_modal = is_open;
        self.sync_oversampled_limiter_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_oversampled_limiter_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let ceil = self.oversampled_limiter_view.ceiling_dbtp;
        let thresh = self.oversampled_limiter_view.threshold_db;
        let rel = self.oversampled_limiter_view.release_ms;
        let auto_rel = if self.oversampled_limiter_view.auto_release {
            1.0
        } else {
            0.0
        };
        let dither_16 = if self.oversampled_limiter_view.is_16_bit_dither {
            1.0
        } else {
            0.0
        };
        let gr = self.oversampled_limiter_view.gain_reduction_db;
        let lufs = self.oversampled_limiter_view.integrated_lufs;

        self.device_rack_state
            .node_param_values
            .insert("ceiling_dbtp".to_string(), ceil);
        self.device_rack_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("release_ms".to_string(), rel);
        self.device_rack_state
            .node_param_values
            .insert("auto_release".to_string(), auto_rel);
        self.device_rack_state
            .node_param_values
            .insert("is_16_bit_dither".to_string(), dither_16);
        self.device_rack_state
            .node_param_values
            .insert("gain_reduction_db".to_string(), gr);
        self.device_rack_state
            .node_param_values
            .insert("integrated_lufs".to_string(), lufs);

        self.inspector_state
            .node_param_values
            .insert("ceiling_dbtp".to_string(), ceil);
        self.inspector_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("release_ms".to_string(), rel);
        self.inspector_state
            .node_param_values
            .insert("auto_release".to_string(), auto_rel);
        self.inspector_state
            .node_param_values
            .insert("is_16_bit_dither".to_string(), dither_16);
        self.inspector_state
            .node_param_values
            .insert("gain_reduction_db".to_string(), gr);
        self.inspector_state
            .node_param_values
            .insert("integrated_lufs".to_string(), lufs);

        if let Some(ref bus) = self.live_param_bus {
            let pid_ceil = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_thresh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_rel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_auto = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_dith = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );

            if bus.get(pid_ceil).is_some() {
                bus.set(pid_ceil, ceil);
            }
            if bus.get(pid_thresh).is_some() {
                bus.set(pid_thresh, thresh);
            }
            if bus.get(pid_rel).is_some() {
                bus.set(pid_rel, rel);
            }
            if bus.get(pid_auto).is_some() {
                bus.set(pid_auto, auto_rel);
            }
            if bus.get(pid_dith).is_some() {
                bus.set(pid_dith, dither_16);
            }
        }
    }

    pub fn open_vari_mu_master_hud(&mut self) {
        self.show_vari_mu_master_modal = true;
    }

    pub fn close_vari_mu_master_hud(&mut self) {
        self.show_vari_mu_master_modal = false;
    }

    pub fn is_vari_mu_master_hud_open(&self) -> bool {
        self.show_vari_mu_master_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_vari_mu_master_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_vari_mu_master_modal {
            return;
        }

        let mut is_open = self.show_vari_mu_master_modal;
        let mut close_modal = false;

        egui::Window::new("📻 Mastering Dual-Mono Variable-Mu Vacuum Tube Optical Compressor HUD")
            .id(egui::Id::new("vari_mu_master_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Variable-Mu Remote-Cutoff Triode Biasing, Dynamic Ratio & Tube Saturation (Milestones 33 & 34)")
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
                self.vari_mu_master_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_vari_mu_master_modal = is_open;
        self.sync_vari_mu_master_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_vari_mu_master_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let thresh = self.vari_mu_master_view.threshold_db;
        let drive = self.vari_mu_master_view.input_drive_db;
        let makeup = self.vari_mu_master_view.makeup_gain_db;
        let link = self.vari_mu_master_view.stereo_link_pct;
        let bias = self.vari_mu_master_view.tube_bias_v;
        let ratio = self.vari_mu_master_view.dynamic_ratio;
        let thd = self.vari_mu_master_view.thd_distortion_pct;

        self.device_rack_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("input_drive_db".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("makeup_gain_db".to_string(), makeup);
        self.device_rack_state
            .node_param_values
            .insert("stereo_link_pct".to_string(), link);
        self.device_rack_state
            .node_param_values
            .insert("tube_bias_v".to_string(), bias);
        self.device_rack_state
            .node_param_values
            .insert("dynamic_ratio".to_string(), ratio);
        self.device_rack_state
            .node_param_values
            .insert("thd_distortion_pct".to_string(), thd);

        self.inspector_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("input_drive_db".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("makeup_gain_db".to_string(), makeup);
        self.inspector_state
            .node_param_values
            .insert("stereo_link_pct".to_string(), link);
        self.inspector_state
            .node_param_values
            .insert("tube_bias_v".to_string(), bias);
        self.inspector_state
            .node_param_values
            .insert("dynamic_ratio".to_string(), ratio);
        self.inspector_state
            .node_param_values
            .insert("thd_distortion_pct".to_string(), thd);

        if let Some(ref bus) = self.live_param_bus {
            let pid_thresh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_drive = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_makeup = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_link = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_bias = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_ratio = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_thresh).is_some() {
                bus.set(pid_thresh, thresh);
            }
            if bus.get(pid_drive).is_some() {
                bus.set(pid_drive, drive);
            }
            if bus.get(pid_makeup).is_some() {
                bus.set(pid_makeup, makeup);
            }
            if bus.get(pid_link).is_some() {
                bus.set(pid_link, link);
            }
            if bus.get(pid_bias).is_some() {
                bus.set(pid_bias, bias);
            }
            if bus.get(pid_ratio).is_some() {
                bus.set(pid_ratio, ratio);
            }
        }
    }

    pub fn open_through_zero_flanger_hud(&mut self) {
        self.show_through_zero_flanger_modal = true;
    }

    pub fn close_through_zero_flanger_hud(&mut self) {
        self.show_through_zero_flanger_modal = false;
    }

    pub fn is_through_zero_flanger_hud_open(&self) -> bool {
        self.show_through_zero_flanger_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_through_zero_flanger_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_through_zero_flanger_modal {
            return;
        }

        let mut is_open = self.show_through_zero_flanger_modal;
        let mut close_modal = false;

        egui::Window::new("🌀 Analog Tape Flanger & Feedback Through-Zero Delay Modulator HUD")
            .id(egui::Id::new("through_zero_flanger_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Dual-Capstan Tape Flanging, True-Zero Phase Cancellation & Barber-Pole Modulation (Milestones 33 & 34)")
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
                self.through_zero_flanger_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_through_zero_flanger_modal = is_open;
        self.sync_through_zero_flanger_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_through_zero_flanger_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let delay = self.through_zero_flanger_view.manual_delay_ms;
        let rate = self.through_zero_flanger_view.lfo_rate_hz;
        let depth = self.through_zero_flanger_view.lfo_depth_ms;
        let fb = self.through_zero_flanger_view.feedback_pct;
        let sat = self.through_zero_flanger_view.tape_saturation_pct;
        let wow = self.through_zero_flanger_view.wow_flutter_pct;
        let wet = self.through_zero_flanger_view.dry_wet_pct;

        self.device_rack_state
            .node_param_values
            .insert("manual_delay_ms".to_string(), delay);
        self.device_rack_state
            .node_param_values
            .insert("lfo_rate_hz".to_string(), rate);
        self.device_rack_state
            .node_param_values
            .insert("lfo_depth_ms".to_string(), depth);
        self.device_rack_state
            .node_param_values
            .insert("feedback_pct".to_string(), fb);
        self.device_rack_state
            .node_param_values
            .insert("tape_saturation_pct".to_string(), sat);
        self.device_rack_state
            .node_param_values
            .insert("wow_flutter_pct".to_string(), wow);
        self.device_rack_state
            .node_param_values
            .insert("dry_wet_pct".to_string(), wet);

        self.inspector_state
            .node_param_values
            .insert("manual_delay_ms".to_string(), delay);
        self.inspector_state
            .node_param_values
            .insert("lfo_rate_hz".to_string(), rate);
        self.inspector_state
            .node_param_values
            .insert("lfo_depth_ms".to_string(), depth);
        self.inspector_state
            .node_param_values
            .insert("feedback_pct".to_string(), fb);
        self.inspector_state
            .node_param_values
            .insert("tape_saturation_pct".to_string(), sat);
        self.inspector_state
            .node_param_values
            .insert("wow_flutter_pct".to_string(), wow);
        self.inspector_state
            .node_param_values
            .insert("dry_wet_pct".to_string(), wet);

        if let Some(ref bus) = self.live_param_bus {
            let pid_delay = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_rate = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_depth = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_fb = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_sat = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_wow = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );
            let pid_wet = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 6,
            );

            if bus.get(pid_delay).is_some() {
                bus.set(pid_delay, delay);
            }
            if bus.get(pid_rate).is_some() {
                bus.set(pid_rate, rate);
            }
            if bus.get(pid_depth).is_some() {
                bus.set(pid_depth, depth);
            }
            if bus.get(pid_fb).is_some() {
                bus.set(pid_fb, fb);
            }
            if bus.get(pid_sat).is_some() {
                bus.set(pid_sat, sat);
            }
            if bus.get(pid_wow).is_some() {
                bus.set(pid_wow, wow);
            }
            if bus.get(pid_wet).is_some() {
                bus.set(pid_wet, wet);
            }
        }
    }

    pub fn open_multitap_delay_hud(&mut self) {
        self.show_multitap_delay_modal = true;
    }

    pub fn close_multitap_delay_hud(&mut self) {
        self.show_multitap_delay_modal = false;
    }

    pub fn is_multitap_delay_hud_open(&self) -> bool {
        self.show_multitap_delay_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_multitap_delay_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_multitap_delay_modal {
            return;
        }

        let mut is_open = self.show_multitap_delay_modal;
        let mut close_modal = false;

        egui::Window::new("🎛️ Multi-Tap Delay Matrix & Stereo Spatial Tap-Tempo Bounce Editor HUD")
            .id(egui::Id::new("multitap_delay_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("8-Tap Modulated Stereo Delay Network, Ping-Pong Width & Diffusion Matrix (Milestones 33 & 34)")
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
                self.multitap_delay_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_multitap_delay_modal = is_open;
        self.sync_multitap_delay_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_multitap_delay_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let bpm = self.multitap_delay_view.tempo_bpm;
        let sync = if self.multitap_delay_view.sync_to_bpm {
            1.0
        } else {
            0.0
        };
        let width = self.multitap_delay_view.ping_pong_width_pct;
        let diff = self.multitap_delay_view.diffusion_pct;
        let wet = self.multitap_delay_view.master_dry_wet_pct;
        let tap_count = self.multitap_delay_view.taps.len() as f32;

        self.device_rack_state
            .node_param_values
            .insert("tempo_bpm".to_string(), bpm);
        self.device_rack_state
            .node_param_values
            .insert("sync_to_bpm".to_string(), sync);
        self.device_rack_state
            .node_param_values
            .insert("ping_pong_width_pct".to_string(), width);
        self.device_rack_state
            .node_param_values
            .insert("diffusion_pct".to_string(), diff);
        self.device_rack_state
            .node_param_values
            .insert("master_dry_wet_pct".to_string(), wet);
        self.device_rack_state
            .node_param_values
            .insert("tap_count".to_string(), tap_count);

        self.inspector_state
            .node_param_values
            .insert("tempo_bpm".to_string(), bpm);
        self.inspector_state
            .node_param_values
            .insert("sync_to_bpm".to_string(), sync);
        self.inspector_state
            .node_param_values
            .insert("ping_pong_width_pct".to_string(), width);
        self.inspector_state
            .node_param_values
            .insert("diffusion_pct".to_string(), diff);
        self.inspector_state
            .node_param_values
            .insert("master_dry_wet_pct".to_string(), wet);
        self.inspector_state
            .node_param_values
            .insert("tap_count".to_string(), tap_count);

        if let Some(ref bus) = self.live_param_bus {
            let pid_wet = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_width = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_diff = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_bpm = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_sync = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );

            if bus.get(pid_wet).is_some() {
                bus.set(pid_wet, wet);
            }
            if bus.get(pid_width).is_some() {
                bus.set(pid_width, width);
            }
            if bus.get(pid_diff).is_some() {
                bus.set(pid_diff, diff);
            }
            if bus.get(pid_bpm).is_some() {
                bus.set(pid_bpm, bpm);
            }
            if bus.get(pid_sync).is_some() {
                bus.set(pid_sync, sync);
            }
        }
    }

    pub fn open_frequency_shifter_hud(&mut self) {
        self.show_frequency_shifter_modal = true;
    }

    pub fn close_frequency_shifter_hud(&mut self) {
        self.show_frequency_shifter_modal = false;
    }

    pub fn is_frequency_shifter_hud_open(&self) -> bool {
        self.show_frequency_shifter_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_frequency_shifter_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_frequency_shifter_modal {
            return;
        }

        let mut is_open = self.show_frequency_shifter_modal;
        let mut close_modal = false;

        egui::Window::new("🎛 Frequency Shifter & SSB Quadrature Modulator HUD")
            .id(egui::Id::new("frequency_shifter_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Single-Sideband Analytic Frequency Shifter & Ring Modulation Matrix (Milestones 33 & 34)")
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
                self.frequency_shifter_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_frequency_shifter_modal = is_open;
        self.sync_frequency_shifter_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_frequency_shifter_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let shift = self.frequency_shifter_view.shift_hz;
        let fine = self.frequency_shifter_view.fine_hz;
        let phase = self.frequency_shifter_view.quadrature_phase_deg;
        let fb = self.frequency_shifter_view.feedback_pct;
        let wet = self.frequency_shifter_view.dry_wet_pct;

        self.device_rack_state
            .node_param_values
            .insert("linear_frequency_shift_hz".to_string(), shift);
        self.device_rack_state
            .node_param_values
            .insert("shift_hz".to_string(), shift);
        self.device_rack_state
            .node_param_values
            .insert("fine_frequency_shift_hz".to_string(), fine);
        self.device_rack_state
            .node_param_values
            .insert("fine_shift_hz".to_string(), fine);
        self.device_rack_state
            .node_param_values
            .insert("quadrature_phase_deg".to_string(), phase);
        self.device_rack_state
            .node_param_values
            .insert("feedback_pct".to_string(), fb);
        self.device_rack_state
            .node_param_values
            .insert("dry_wet_pct".to_string(), wet);

        self.inspector_state
            .node_param_values
            .insert("linear_frequency_shift_hz".to_string(), shift);
        self.inspector_state
            .node_param_values
            .insert("shift_hz".to_string(), shift);
        self.inspector_state
            .node_param_values
            .insert("fine_frequency_shift_hz".to_string(), fine);
        self.inspector_state
            .node_param_values
            .insert("fine_shift_hz".to_string(), fine);
        self.inspector_state
            .node_param_values
            .insert("quadrature_phase_deg".to_string(), phase);
        self.inspector_state
            .node_param_values
            .insert("feedback_pct".to_string(), fb);
        self.inspector_state
            .node_param_values
            .insert("dry_wet_pct".to_string(), wet);

        if let Some(ref bus) = self.live_param_bus {
            let pid_shift = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_fine = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_phase = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_fb = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_wet = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );

            if bus.get(pid_shift).is_some() {
                bus.set(pid_shift, shift);
            }
            if bus.get(pid_fine).is_some() {
                bus.set(pid_fine, fine);
            }
            if bus.get(pid_phase).is_some() {
                bus.set(pid_phase, phase);
            }
            if bus.get(pid_fb).is_some() {
                bus.set(pid_fb, fb);
            }
            if bus.get(pid_wet).is_some() {
                bus.set(pid_wet, wet);
            }
        }
    }

    pub fn open_optical_compressor_hud(&mut self) {
        self.show_optical_compressor_modal = true;
    }

    pub fn close_optical_compressor_hud(&mut self) {
        self.show_optical_compressor_modal = false;
    }

    pub fn is_optical_compressor_hud_open(&self) -> bool {
        self.show_optical_compressor_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_optical_compressor_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_optical_compressor_modal {
            return;
        }

        let mut is_open = self.show_optical_compressor_modal;
        let mut close_modal = false;

        egui::Window::new("💡 Vintage Optical & VCA Compressor Knee & Gain Transfer Curve HUD")
            .id(egui::Id::new("optical_compressor_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Photocell CdS LDR Attenuation, Dual-Time-Constant Release & VCA Transfer Knee (Milestones 33 & 34)")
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
                self.optical_compressor_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_optical_compressor_modal = is_open;
        self.sync_optical_compressor_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_optical_compressor_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let thresh = self.optical_compressor_view.threshold_db;
        let ratio = self.optical_compressor_view.ratio;
        let knee = self.optical_compressor_view.knee_width_db;
        let attack = self.optical_compressor_view.attack_ms;
        let release = self.optical_compressor_view.release_ms;
        let makeup = self.optical_compressor_view.makeup_gain_db;
        let gr = self.optical_compressor_view.current_gain_reduction_db;

        self.device_rack_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("ratio".to_string(), ratio);
        self.device_rack_state
            .node_param_values
            .insert("knee_width_db".to_string(), knee);
        self.device_rack_state
            .node_param_values
            .insert("attack_ms".to_string(), attack);
        self.device_rack_state
            .node_param_values
            .insert("release_ms".to_string(), release);
        self.device_rack_state
            .node_param_values
            .insert("makeup_gain_db".to_string(), makeup);
        self.device_rack_state
            .node_param_values
            .insert("current_gain_reduction_db".to_string(), gr);

        self.inspector_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("ratio".to_string(), ratio);
        self.inspector_state
            .node_param_values
            .insert("knee_width_db".to_string(), knee);
        self.inspector_state
            .node_param_values
            .insert("attack_ms".to_string(), attack);
        self.inspector_state
            .node_param_values
            .insert("release_ms".to_string(), release);
        self.inspector_state
            .node_param_values
            .insert("makeup_gain_db".to_string(), makeup);
        self.inspector_state
            .node_param_values
            .insert("current_gain_reduction_db".to_string(), gr);

        if let Some(ref bus) = self.live_param_bus {
            let pid_thresh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_ratio = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_knee = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_makeup = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_att = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_rel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_thresh).is_some() {
                bus.set(pid_thresh, thresh);
            }
            if bus.get(pid_ratio).is_some() {
                bus.set(pid_ratio, ratio);
            }
            if bus.get(pid_knee).is_some() {
                bus.set(pid_knee, knee);
            }
            if bus.get(pid_makeup).is_some() {
                bus.set(pid_makeup, makeup);
            }
            if bus.get(pid_att).is_some() {
                bus.set(pid_att, attack);
            }
            if bus.get(pid_rel).is_some() {
                bus.set(pid_rel, release);
            }
        }
    }

    pub fn open_harmonic_exciter_hud(&mut self) {
        self.show_harmonic_exciter_modal = true;
    }

    pub fn close_harmonic_exciter_hud(&mut self) {
        self.show_harmonic_exciter_modal = false;
    }

    pub fn is_harmonic_exciter_hud_open(&self) -> bool {
        self.show_harmonic_exciter_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_harmonic_exciter_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_harmonic_exciter_modal {
            return;
        }

        let mut is_open = self.show_harmonic_exciter_modal;
        let mut close_modal = false;

        egui::Window::new("✨ Dynamic Harmonic Exciter & Psychoacoustic Brilliance HUD")
            .id(egui::Id::new("harmonic_exciter_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Aural Exciter Harmonics Generation, Psychoacoustic High Sheen & Tape/Tube Saturation (Milestones 33 & 34)")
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
                self.harmonic_exciter_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_harmonic_exciter_modal = is_open;
        self.sync_harmonic_exciter_hud_state();
    }
}
