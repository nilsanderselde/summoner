use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_tape_flux_master_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let drive = self.tape_flux_master_view.flux_drive_db;
        let bias = self.tape_flux_master_view.bias_trim_db;
        let speed = self.tape_flux_master_view.tape_speed_ips;
        let thd = self.tape_flux_master_view.thd_distortion_pct;
        let hf_comp = self.tape_flux_master_view.hf_compression_pct;

        self.device_rack_state
            .node_param_values
            .insert("flux_drive_db".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("tape_flux_nanoweber".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("bias_trim_db".to_string(), bias);
        self.device_rack_state
            .node_param_values
            .insert("bias_hf_saturation".to_string(), bias);
        self.device_rack_state
            .node_param_values
            .insert("tape_speed_ips".to_string(), speed);
        self.device_rack_state
            .node_param_values
            .insert("thd_distortion_pct".to_string(), thd);
        self.device_rack_state
            .node_param_values
            .insert("hf_compression_pct".to_string(), hf_comp);

        self.inspector_state
            .node_param_values
            .insert("flux_drive_db".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("tape_flux_nanoweber".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("bias_trim_db".to_string(), bias);
        self.inspector_state
            .node_param_values
            .insert("bias_hf_saturation".to_string(), bias);
        self.inspector_state
            .node_param_values
            .insert("tape_speed_ips".to_string(), speed);
        self.inspector_state
            .node_param_values
            .insert("thd_distortion_pct".to_string(), thd);
        self.inspector_state
            .node_param_values
            .insert("hf_compression_pct".to_string(), hf_comp);

        if let Some(ref bus) = self.live_param_bus {
            let pid_fl = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_bi = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_sp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );

            if bus.get(pid_fl).is_some() {
                bus.set(pid_fl, drive);
            }
            if bus.get(pid_bi).is_some() {
                bus.set(pid_bi, bias);
            }
            if bus.get(pid_sp).is_some() {
                bus.set(pid_sp, speed);
            }
        }
    }

    pub fn open_transient_declicker_hud(&mut self) {
        self.show_transient_declicker_modal = true;
    }

    pub fn close_transient_declicker_hud(&mut self) {
        self.show_transient_declicker_modal = false;
    }

    pub fn is_transient_declicker_hud_open(&self) -> bool {
        self.show_transient_declicker_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_transient_declicker_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_transient_declicker_modal {
            return;
        }

        let mut is_open = self.show_transient_declicker_modal;
        let mut close_modal = false;

        egui::Window::new("🧹 Linear-Phase Dynamic Transient De-Clicker & Vinyl Restoration HUD")
            .id(egui::Id::new("transient_declicker_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Sub-Millisecond Transient Detection Plane, Hermite Spline Repair & SNR Enhancement (Milestones 33 & 34)")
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
                self.transient_declicker_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_transient_declicker_modal = is_open;
        self.sync_transient_declicker_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_transient_declicker_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let thresh = self.transient_declicker_view.threshold_db;
        let width = self.transient_declicker_view.click_width_ms;
        let crackle = self.transient_declicker_view.crackle_density_pct;
        let snr = self.transient_declicker_view.snr_improvement_db;
        let repair_rate = self.transient_declicker_view.repair_rate_per_sec;

        self.device_rack_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("detection_threshold_db".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("click_width_ms".to_string(), width);
        self.device_rack_state
            .node_param_values
            .insert("repair_window_ms".to_string(), width);
        self.device_rack_state
            .node_param_values
            .insert("crackle_density_pct".to_string(), crackle);
        self.device_rack_state
            .node_param_values
            .insert("snr_improvement_db".to_string(), snr);
        self.device_rack_state
            .node_param_values
            .insert("repair_rate_per_sec".to_string(), repair_rate);

        self.inspector_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("detection_threshold_db".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("click_width_ms".to_string(), width);
        self.inspector_state
            .node_param_values
            .insert("repair_window_ms".to_string(), width);
        self.inspector_state
            .node_param_values
            .insert("crackle_density_pct".to_string(), crackle);
        self.inspector_state
            .node_param_values
            .insert("snr_improvement_db".to_string(), snr);
        self.inspector_state
            .node_param_values
            .insert("repair_rate_per_sec".to_string(), repair_rate);

        if let Some(ref bus) = self.live_param_bus {
            let pid_th = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_wd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_cr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );

            if bus.get(pid_th).is_some() {
                bus.set(pid_th, thresh);
            }
            if bus.get(pid_wd).is_some() {
                bus.set(pid_wd, width);
            }
            if bus.get(pid_cr).is_some() {
                bus.set(pid_cr, crackle);
            }
        }
    }

    pub fn open_transient_gate_hud(&mut self) {
        self.show_transient_gate_modal = true;
    }

    pub fn close_transient_gate_hud(&mut self) {
        self.show_transient_gate_modal = false;
    }

    pub fn is_transient_gate_hud_open(&self) -> bool {
        self.show_transient_gate_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_transient_gate_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_transient_gate_modal {
            return;
        }

        let mut is_open = self.show_transient_gate_modal;
        let mut close_modal = false;

        egui::Window::new("⚡ Dynamic Transient Sidechain Expander/Gate & Hysteresis HUD")
            .id(egui::Id::new("transient_gate_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Dual-Threshold Hysteresis Transfer Curves, Sub-Millisecond Attack & Sidechain Detector (Milestones 33 & 34)")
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
                self.transient_gate_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_transient_gate_modal = is_open;
        self.sync_transient_gate_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_transient_gate_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let open_th = self.transient_gate_view.open_threshold_db;
        let hyst = self.transient_gate_view.hysteresis_db;
        let att = self.transient_gate_view.attack_ms;
        let rel = self.transient_gate_view.release_ms;
        let floor = self.transient_gate_view.range_floor_db;
        let hpf = self.transient_gate_view.sidechain_hpf_hz;

        self.device_rack_state
            .node_param_values
            .insert("open_threshold_db".to_string(), open_th);
        self.device_rack_state
            .node_param_values
            .insert("threshold_db".to_string(), open_th);
        self.device_rack_state
            .node_param_values
            .insert("hysteresis_db".to_string(), hyst);
        self.device_rack_state
            .node_param_values
            .insert("attack_ms".to_string(), att);
        self.device_rack_state
            .node_param_values
            .insert("release_ms".to_string(), rel);
        self.device_rack_state
            .node_param_values
            .insert("range_floor_db".to_string(), floor);
        self.device_rack_state
            .node_param_values
            .insert("sidechain_hpf_hz".to_string(), hpf);

        self.inspector_state
            .node_param_values
            .insert("open_threshold_db".to_string(), open_th);
        self.inspector_state
            .node_param_values
            .insert("threshold_db".to_string(), open_th);
        self.inspector_state
            .node_param_values
            .insert("hysteresis_db".to_string(), hyst);
        self.inspector_state
            .node_param_values
            .insert("attack_ms".to_string(), att);
        self.inspector_state
            .node_param_values
            .insert("release_ms".to_string(), rel);
        self.inspector_state
            .node_param_values
            .insert("range_floor_db".to_string(), floor);
        self.inspector_state
            .node_param_values
            .insert("sidechain_hpf_hz".to_string(), hpf);

        if let Some(ref bus) = self.live_param_bus {
            let pid_th = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_hy = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_at = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_re = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_th).is_some() {
                bus.set(pid_th, open_th);
            }
            if bus.get(pid_hy).is_some() {
                bus.set(pid_hy, hyst);
            }
            if bus.get(pid_at).is_some() {
                bus.set(pid_at, att);
            }
            if bus.get(pid_re).is_some() {
                bus.set(pid_re, rel);
            }
        }
    }

    pub fn open_dialog_gating_hud(&mut self) {
        self.show_dialog_gating_modal = true;
    }

    pub fn close_dialog_gating_hud(&mut self) {
        self.show_dialog_gating_modal = false;
    }

    pub fn is_dialog_gating_hud_open(&self) -> bool {
        self.show_dialog_gating_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_dialog_gating_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_dialog_gating_modal {
            return;
        }

        let mut is_open = self.show_dialog_gating_modal;
        let mut close_modal = false;

        egui::Window::new("🎙 Broadcast Mastering ITU-R BS.1770-4 Dialog Gating HUD")
            .id(egui::Id::new("dialog_gating_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("ITU-R BS.1770-4 Dual-Stage Loudness Gating, Speech Normalization & K-Weighting Pre-Filter (Milestones 33 & 34)")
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
                self.dialog_gating_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_dialog_gating_modal = is_open;
        self.sync_dialog_gating_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_dialog_gating_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let gated_lufs = self.dialog_gating_view.gated_integrated_lkfs;
        let vad_pct = self.dialog_gating_view.vad_speech_activity_pct;
        let anchored_lufs = self.dialog_gating_view.dialog_anchored_lkfs;
        let delta_lu = self.dialog_gating_view.gating_delta_lu;
        let tp_max = self.dialog_gating_view.true_peak_max_dbtp;

        self.device_rack_state
            .node_param_values
            .insert("gated_integrated_lkfs".to_string(), gated_lufs);
        self.device_rack_state
            .node_param_values
            .insert("target_lufs".to_string(), gated_lufs);
        self.device_rack_state
            .node_param_values
            .insert("vad_speech_activity_pct".to_string(), vad_pct);
        self.device_rack_state
            .node_param_values
            .insert("dialog_anchored_lkfs".to_string(), anchored_lufs);
        self.device_rack_state
            .node_param_values
            .insert("gating_delta_lu".to_string(), delta_lu);
        self.device_rack_state
            .node_param_values
            .insert("true_peak_max_dbtp".to_string(), tp_max);

        self.inspector_state
            .node_param_values
            .insert("gated_integrated_lkfs".to_string(), gated_lufs);
        self.inspector_state
            .node_param_values
            .insert("target_lufs".to_string(), gated_lufs);
        self.inspector_state
            .node_param_values
            .insert("vad_speech_activity_pct".to_string(), vad_pct);
        self.inspector_state
            .node_param_values
            .insert("dialog_anchored_lkfs".to_string(), anchored_lufs);
        self.inspector_state
            .node_param_values
            .insert("gating_delta_lu".to_string(), delta_lu);
        self.inspector_state
            .node_param_values
            .insert("true_peak_max_dbtp".to_string(), tp_max);

        if let Some(ref bus) = self.live_param_bus {
            let pid_lu = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_vad = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_anc = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );

            if bus.get(pid_lu).is_some() {
                bus.set(pid_lu, gated_lufs);
            }
            if bus.get(pid_vad).is_some() {
                bus.set(pid_vad, vad_pct);
            }
            if bus.get(pid_anc).is_some() {
                bus.set(pid_anc, anchored_lufs);
            }
        }
    }

    pub fn open_transient_reconstructor_hud(&mut self) {
        self.show_transient_reconstructor_modal = true;
    }

    pub fn close_transient_reconstructor_hud(&mut self) {
        self.show_transient_reconstructor_modal = false;
    }

    pub fn is_transient_reconstructor_hud_open(&self) -> bool {
        self.show_transient_reconstructor_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_transient_reconstructor_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_transient_reconstructor_modal {
            return;
        }

        let mut is_open = self.show_transient_reconstructor_modal;
        let mut close_modal = false;

        egui::Window::new("💥 Multiband Linear-Phase Transient Reconstructor & Crest Expander HUD")
            .id(egui::Id::new("transient_reconstructor_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mastering Multiband Lookahead Linear-Phase Transient Reconstruction & Crest Factor Expansion (Milestones 33 & 34)")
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
                self.transient_reconstructor_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_transient_reconstructor_modal = is_open;
        self.sync_transient_reconstructor_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_transient_reconstructor_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let lookahead = self.transient_reconstructor_view.lookahead_ms;
        let crest = self.transient_reconstructor_view.crest_factor_boost_db;
        let sens = self.transient_reconstructor_view.transient_sensitivity;
        let taps = self.transient_reconstructor_view.fir_taps as f32;
        let hold = self.transient_reconstructor_view.envelope_hold_ms;

        self.device_rack_state
            .node_param_values
            .insert("lookahead_ms".to_string(), lookahead);
        self.device_rack_state
            .node_param_values
            .insert("crest_factor_boost_db".to_string(), crest);
        self.device_rack_state
            .node_param_values
            .insert("transient_sensitivity".to_string(), sens);
        self.device_rack_state
            .node_param_values
            .insert("fir_taps".to_string(), taps);
        self.device_rack_state
            .node_param_values
            .insert("envelope_hold_ms".to_string(), hold);

        self.inspector_state
            .node_param_values
            .insert("lookahead_ms".to_string(), lookahead);
        self.inspector_state
            .node_param_values
            .insert("crest_factor_boost_db".to_string(), crest);
        self.inspector_state
            .node_param_values
            .insert("transient_sensitivity".to_string(), sens);
        self.inspector_state
            .node_param_values
            .insert("fir_taps".to_string(), taps);
        self.inspector_state
            .node_param_values
            .insert("envelope_hold_ms".to_string(), hold);

        if let Some(ref bus) = self.live_param_bus {
            let pid_la = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_cr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_se = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_hd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_la).is_some() {
                bus.set(pid_la, lookahead);
            }
            if bus.get(pid_cr).is_some() {
                bus.set(pid_cr, crest);
            }
            if bus.get(pid_se).is_some() {
                bus.set(pid_se, sens);
            }
            if bus.get(pid_hd).is_some() {
                bus.set(pid_hd, hold);
            }
        }
    }

    pub fn open_transient_unwrapper_hud(&mut self) {
        self.show_transient_unwrapper_modal = true;
    }

    pub fn close_transient_unwrapper_hud(&mut self) {
        self.show_transient_unwrapper_modal = false;
    }

    pub fn is_transient_unwrapper_hud_open(&self) -> bool {
        self.show_transient_unwrapper_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_transient_unwrapper_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_transient_unwrapper_modal {
            return;
        }

        let mut is_open = self.show_transient_unwrapper_modal;
        let mut close_modal = false;

        egui::Window::new("🌐 Psychoacoustic Stereo Transient Unwrapper & Spatial Depth HUD")
            .id(egui::Id::new("transient_unwrapper_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Dynamic Side-Transient Unwrapping, Spatial Depth Decorrelation & Sub-Bass Monomaker (Milestones 33 & 34)")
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
                self.transient_unwrapper_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_transient_unwrapper_modal = is_open;
        self.sync_transient_unwrapper_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_transient_unwrapper_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let width = self.transient_unwrapper_view.spatial_width_pct;
        let delay = self.transient_unwrapper_view.decorrelation_delay_ms;
        let angle = self.transient_unwrapper_view.unwrap_angle_deg;
        let crossover = self.transient_unwrapper_view.mono_crossover_hz;
        let sens = self.transient_unwrapper_view.transient_sensitivity;
        let iacc = self.transient_unwrapper_view.iacc_correlation;
        let side_gain = self.transient_unwrapper_view.side_channel_gain_db;

        self.device_rack_state
            .node_param_values
            .insert("spatial_width_pct".to_string(), width);
        self.device_rack_state.node_param_values.insert(
            "crest_expansion_ratio".to_string(),
            (width / 100.0).clamp(1.0, 3.5),
        );
        self.device_rack_state
            .node_param_values
            .insert("decorrelation_delay_ms".to_string(), delay);
        self.device_rack_state
            .node_param_values
            .insert("unwrap_angle_deg".to_string(), angle);
        self.device_rack_state
            .node_param_values
            .insert("mono_crossover_hz".to_string(), crossover);
        self.device_rack_state
            .node_param_values
            .insert("transient_sensitivity".to_string(), sens);
        self.device_rack_state
            .node_param_values
            .insert("iacc_correlation".to_string(), iacc);
        self.device_rack_state
            .node_param_values
            .insert("side_channel_gain_db".to_string(), side_gain);

        self.inspector_state
            .node_param_values
            .insert("spatial_width_pct".to_string(), width);
        self.inspector_state.node_param_values.insert(
            "crest_expansion_ratio".to_string(),
            (width / 100.0).clamp(1.0, 3.5),
        );
        self.inspector_state
            .node_param_values
            .insert("decorrelation_delay_ms".to_string(), delay);
        self.inspector_state
            .node_param_values
            .insert("unwrap_angle_deg".to_string(), angle);
        self.inspector_state
            .node_param_values
            .insert("mono_crossover_hz".to_string(), crossover);
        self.inspector_state
            .node_param_values
            .insert("transient_sensitivity".to_string(), sens);
        self.inspector_state
            .node_param_values
            .insert("iacc_correlation".to_string(), iacc);
        self.inspector_state
            .node_param_values
            .insert("side_channel_gain_db".to_string(), side_gain);

        if let Some(ref bus) = self.live_param_bus {
            let pid_w = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_d = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_a = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_c = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_w).is_some() {
                bus.set(pid_w, width);
            }
            if bus.get(pid_d).is_some() {
                bus.set(pid_d, delay);
            }
            if bus.get(pid_a).is_some() {
                bus.set(pid_a, angle);
            }
            if bus.get(pid_c).is_some() {
                bus.set(pid_c, crossover);
            }
        }
    }

    pub fn open_spectral_unmasker_hud(&mut self) {
        self.show_spectral_unmasker_modal = true;
    }

    pub fn close_spectral_unmasker_hud(&mut self) {
        self.show_spectral_unmasker_modal = false;
    }

    pub fn is_spectral_unmasker_hud_open(&self) -> bool {
        self.show_spectral_unmasker_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_spectral_unmasker_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_spectral_unmasker_modal {
            return;
        }

        let mut is_open = self.show_spectral_unmasker_modal;
        let mut close_modal = false;

        egui::Window::new("🌊 Master Bus Multi-Point Spectral Dynamics Unmasker HUD")
            .id(egui::Id::new("spectral_unmasker_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Intelligent Sidechain Spectral Masking Suppression & Collision Heatmap (Milestones 33 & 34)")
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
                self.spectral_unmasker_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_spectral_unmasker_modal = is_open;
        self.sync_spectral_unmasker_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_spectral_unmasker_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let freq = self.spectral_unmasker_view.collision_freq_hz;
        let depth = self.spectral_unmasker_view.reduction_depth_db;
        let sens = self.spectral_unmasker_view.sensitivity_pct;
        let clarity = self.spectral_unmasker_view.clarity_gain_pct;
        let att = self.spectral_unmasker_view.attack_ms;
        let rel = self.spectral_unmasker_view.release_ms;

        self.device_rack_state
            .node_param_values
            .insert("collision_freq_hz".to_string(), freq);
        self.device_rack_state
            .node_param_values
            .insert("reduction_depth_db".to_string(), depth);
        self.device_rack_state
            .node_param_values
            .insert("unmasking_depth_db".to_string(), depth);
        self.device_rack_state
            .node_param_values
            .insert("sensitivity_pct".to_string(), sens);
        self.device_rack_state
            .node_param_values
            .insert("clarity_gain_pct".to_string(), clarity);
        self.device_rack_state
            .node_param_values
            .insert("attack_ms".to_string(), att);
        self.device_rack_state
            .node_param_values
            .insert("adaptation_speed_ms".to_string(), att);
        self.device_rack_state
            .node_param_values
            .insert("release_ms".to_string(), rel);

        self.inspector_state
            .node_param_values
            .insert("collision_freq_hz".to_string(), freq);
        self.inspector_state
            .node_param_values
            .insert("reduction_depth_db".to_string(), depth);
        self.inspector_state
            .node_param_values
            .insert("unmasking_depth_db".to_string(), depth);
        self.inspector_state
            .node_param_values
            .insert("sensitivity_pct".to_string(), sens);
        self.inspector_state
            .node_param_values
            .insert("clarity_gain_pct".to_string(), clarity);
        self.inspector_state
            .node_param_values
            .insert("attack_ms".to_string(), att);
        self.inspector_state
            .node_param_values
            .insert("adaptation_speed_ms".to_string(), att);
        self.inspector_state
            .node_param_values
            .insert("release_ms".to_string(), rel);

        if let Some(ref bus) = self.live_param_bus {
            let pid_fr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_dp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_se = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_at = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_fr).is_some() {
                bus.set(pid_fr, freq);
            }
            if bus.get(pid_dp).is_some() {
                bus.set(pid_dp, depth);
            }
            if bus.get(pid_se).is_some() {
                bus.set(pid_se, sens);
            }
            if bus.get(pid_at).is_some() {
                bus.set(pid_at, att);
            }
        }
    }

    pub fn open_spectral_debleed_hud(&mut self) {
        self.show_spectral_debleed_modal = true;
    }

    pub fn close_spectral_debleed_hud(&mut self) {
        self.show_spectral_debleed_modal = false;
    }

    pub fn is_spectral_debleed_hud_open(&self) -> bool {
        self.show_spectral_debleed_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_spectral_debleed_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_spectral_debleed_modal {
            return;
        }

        let mut is_open = self.show_spectral_debleed_modal;
        let mut close_modal = false;

        egui::Window::new("🧹 Psychoacoustic Multi-Band Spectral Transient De-Bleed HUD")
            .id(egui::Id::new("spectral_debleed_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Acoustic Spill Isolation & Wiener Masking Envelope Matrix (Milestones 33 & 34)")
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
                self.spectral_debleed_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_spectral_debleed_modal = is_open;
        self.sync_spectral_debleed_hud_state();
    }
}
