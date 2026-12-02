use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub(super) fn show_fm_matrix_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_fm_matrix_modal {
            return;
        }

        let mut is_open = self.show_fm_matrix_modal;
        let mut close_modal = false;

        egui::Window::new("🎛 6-Operator Frequency Modulation (FM) Matrix Synthesizer HUD")
            .id(egui::Id::new("fm_matrix_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Interactive 6-Operator FM Topologies & Phase Modulation Feedback (Milestones 33 & 34)")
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
                self.fm_matrix_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_fm_matrix_modal = is_open;
        self.sync_fm_matrix_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_fm_matrix_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let algo_idx = match self.fm_matrix_view.algorithm {
            crate::views::fm_matrix_view::FmAlgorithm::Algo1LinearCascade => 0.0,
            crate::views::fm_matrix_view::FmAlgorithm::Algo5DualCascade => 1.0,
            crate::views::fm_matrix_view::FmAlgorithm::Algo16BranchModulator => 2.0,
            crate::views::fm_matrix_view::FmAlgorithm::Algo22ParallelCarrier => 3.0,
            crate::views::fm_matrix_view::FmAlgorithm::Algo32PureAdditive => 4.0,
        };
        let feedback = self.fm_matrix_view.operators[5].output_level * 10.0;
        let richness = self.fm_matrix_view.matrix_puck_pos.0 * 100.0;
        let op1_ratio = self.fm_matrix_view.operators[0].ratio;

        self.device_rack_state
            .node_param_values
            .insert("algorithm_idx".to_string(), algo_idx);
        self.device_rack_state
            .node_param_values
            .insert("algorithm".to_string(), algo_idx);
        self.device_rack_state
            .node_param_values
            .insert("feedback_amount".to_string(), feedback);
        self.device_rack_state
            .node_param_values
            .insert("feedback".to_string(), feedback);
        self.device_rack_state
            .node_param_values
            .insert("harmonic_richness".to_string(), richness);
        self.device_rack_state
            .node_param_values
            .insert("op1_ratio".to_string(), op1_ratio);

        self.inspector_state
            .node_param_values
            .insert("algorithm_idx".to_string(), algo_idx);
        self.inspector_state
            .node_param_values
            .insert("algorithm".to_string(), algo_idx);
        self.inspector_state
            .node_param_values
            .insert("feedback_amount".to_string(), feedback);
        self.inspector_state
            .node_param_values
            .insert("feedback".to_string(), feedback);
        self.inspector_state
            .node_param_values
            .insert("harmonic_richness".to_string(), richness);
        self.inspector_state
            .node_param_values
            .insert("op1_ratio".to_string(), op1_ratio);

        if let Some(ref bus) = self.live_param_bus {
            let pid_algo = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_fb = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_rich = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_ratio = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_algo).is_some() {
                bus.set(pid_algo, algo_idx);
            }
            if bus.get(pid_fb).is_some() {
                bus.set(pid_fb, feedback);
            }
            if bus.get(pid_rich).is_some() {
                bus.set(pid_rich, richness);
            }
            if bus.get(pid_ratio).is_some() {
                bus.set(pid_ratio, op1_ratio);
            }
        }
    }

    pub fn open_spectral_deesser_hud(&mut self) {
        self.show_spectral_deesser_modal = true;
    }

    pub fn close_spectral_deesser_hud(&mut self) {
        self.show_spectral_deesser_modal = false;
    }

    pub fn is_spectral_deesser_hud_open(&self) -> bool {
        self.show_spectral_deesser_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_spectral_deesser_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_spectral_deesser_modal {
            return;
        }

        let mut is_open = self.show_spectral_deesser_modal;
        let mut close_modal = false;

        egui::Window::new("🎙 Dynamic Spectral De-Esser & Sibilance Reduction HUD")
            .id(egui::Id::new("spectral_deesser_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Precision Dynamic Spectral Sibilance Taming & Gain Reduction Radar (Milestones 33 & 34)")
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
                self.spectral_deesser_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_spectral_deesser_modal = is_open;
        self.sync_spectral_deesser_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_spectral_deesser_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let freq = self.spectral_deesser_view.frequency_hz;
        let thresh = self.spectral_deesser_view.threshold_db;
        let red = self.spectral_deesser_view.reduction_range_db;
        let q = self.spectral_deesser_view.bandwidth_q;

        self.device_rack_state
            .node_param_values
            .insert("frequency_hz".to_string(), freq);
        self.device_rack_state
            .node_param_values
            .insert("frequency".to_string(), freq);
        self.device_rack_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("threshold".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("reduction_range_db".to_string(), red);
        self.device_rack_state
            .node_param_values
            .insert("reduction".to_string(), red);
        self.device_rack_state
            .node_param_values
            .insert("bandwidth_q".to_string(), q);
        self.device_rack_state
            .node_param_values
            .insert("bandwidth".to_string(), q);

        self.inspector_state
            .node_param_values
            .insert("frequency_hz".to_string(), freq);
        self.inspector_state
            .node_param_values
            .insert("frequency".to_string(), freq);
        self.inspector_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("threshold".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("reduction_range_db".to_string(), red);
        self.inspector_state
            .node_param_values
            .insert("reduction".to_string(), red);
        self.inspector_state
            .node_param_values
            .insert("bandwidth_q".to_string(), q);
        self.inspector_state
            .node_param_values
            .insert("bandwidth".to_string(), q);

        if let Some(ref bus) = self.live_param_bus {
            let pid_freq = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_thresh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_red = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_q = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_freq).is_some() {
                bus.set(pid_freq, freq);
            }
            if bus.get(pid_thresh).is_some() {
                bus.set(pid_thresh, thresh);
            }
            if bus.get(pid_red).is_some() {
                bus.set(pid_red, red);
            }
            if bus.get(pid_q).is_some() {
                bus.set(pid_q, q);
            }
        }
    }

    pub fn open_spectral_matching_eq_hud(&mut self) {
        self.show_spectral_matching_eq_modal = true;
    }

    pub fn close_spectral_matching_eq_hud(&mut self) {
        self.show_spectral_matching_eq_modal = false;
    }

    pub fn is_spectral_matching_eq_hud_open(&self) -> bool {
        self.show_spectral_matching_eq_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_spectral_matching_eq_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_spectral_matching_eq_modal {
            return;
        }

        let mut is_open = self.show_spectral_matching_eq_modal;
        let mut close_modal = false;

        egui::Window::new("📊 64-Band Dynamic Linear-Phase Spectral Matching EQ HUD")
            .id(egui::Id::new("spectral_matching_eq_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("64-Band Dynamic Target Matching, Reference Track Comparison & Linear-Phase Equalization (Milestones 33 & 34)")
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
                self.spectral_matching_eq_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_spectral_matching_eq_modal = is_open;
        self.sync_spectral_matching_eq_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_spectral_matching_eq_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let amount = self.spectral_matching_eq_view.match_amount_percent;
        let smooth = self.spectral_matching_eq_view.smoothing_semitones;
        let limit = self.spectral_matching_eq_view.gain_limit_db;
        let phase = if self.spectral_matching_eq_view.linear_phase {
            1.0
        } else {
            0.0
        };

        self.device_rack_state
            .node_param_values
            .insert("match_amount_percent".to_string(), amount);
        self.device_rack_state
            .node_param_values
            .insert("match_amount".to_string(), amount);
        self.device_rack_state
            .node_param_values
            .insert("amount".to_string(), amount);
        self.device_rack_state
            .node_param_values
            .insert("smoothing_semitones".to_string(), smooth);
        self.device_rack_state
            .node_param_values
            .insert("smoothing".to_string(), smooth);
        self.device_rack_state
            .node_param_values
            .insert("gain_limit_db".to_string(), limit);
        self.device_rack_state
            .node_param_values
            .insert("limit".to_string(), limit);
        self.device_rack_state
            .node_param_values
            .insert("linear_phase".to_string(), phase);

        self.inspector_state
            .node_param_values
            .insert("match_amount_percent".to_string(), amount);
        self.inspector_state
            .node_param_values
            .insert("match_amount".to_string(), amount);
        self.inspector_state
            .node_param_values
            .insert("amount".to_string(), amount);
        self.inspector_state
            .node_param_values
            .insert("smoothing_semitones".to_string(), smooth);
        self.inspector_state
            .node_param_values
            .insert("smoothing".to_string(), smooth);
        self.inspector_state
            .node_param_values
            .insert("gain_limit_db".to_string(), limit);
        self.inspector_state
            .node_param_values
            .insert("limit".to_string(), limit);
        self.inspector_state
            .node_param_values
            .insert("linear_phase".to_string(), phase);

        if let Some(ref bus) = self.live_param_bus {
            let pid_amt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_smooth = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_limit = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_phase = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_amt).is_some() {
                bus.set(pid_amt, amount);
            }
            if bus.get(pid_smooth).is_some() {
                bus.set(pid_smooth, smooth);
            }
            if bus.get(pid_limit).is_some() {
                bus.set(pid_limit, limit);
            }
            if bus.get(pid_phase).is_some() {
                bus.set(pid_phase, phase);
            }
        }
    }

    pub fn open_multiband_saturator_hud(&mut self) {
        self.show_multiband_saturator_modal = true;
    }

    pub fn close_multiband_saturator_hud(&mut self) {
        self.show_multiband_saturator_modal = false;
    }

    pub fn is_multiband_saturator_hud_open(&self) -> bool {
        self.show_multiband_saturator_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_multiband_saturator_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_multiband_saturator_modal {
            return;
        }

        let mut is_open = self.show_multiband_saturator_modal;
        let mut close_modal = false;

        egui::Window::new("🔥 Master Bus Dynamic Multiband Saturator & Harmonic Warmth HUD")
            .id(egui::Id::new("multiband_saturator_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("4-Band Linear-Phase Saturation, Tape/Tube Distortion Curves & Real-time THD (Milestones 33 & 34)")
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
                self.multiband_saturator_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_multiband_saturator_modal = is_open;
        self.sync_multiband_saturator_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_multiband_saturator_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let cur_band =
            &self.multiband_saturator_view.bands[self.multiband_saturator_view.selected_band_idx];
        let drive = cur_band.drive_gain_db;
        let bias = cur_band.bias_even_harmonics;
        let mix = cur_band.mix_percent;
        let xover_low = self.multiband_saturator_view.crossover_low_mid_hz;
        let xover_mid = self.multiband_saturator_view.crossover_mid_high_hz;
        let xover_air = self.multiband_saturator_view.crossover_air_hz;

        self.device_rack_state
            .node_param_values
            .insert("drive_gain_db".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("bias_even_harmonics".to_string(), bias);
        self.device_rack_state
            .node_param_values
            .insert("bias".to_string(), bias);
        self.device_rack_state
            .node_param_values
            .insert("mix_percent".to_string(), mix);
        self.device_rack_state
            .node_param_values
            .insert("mix".to_string(), mix);
        self.device_rack_state
            .node_param_values
            .insert("crossover_low_mid_hz".to_string(), xover_low);
        self.device_rack_state
            .node_param_values
            .insert("crossover_mid_high_hz".to_string(), xover_mid);
        self.device_rack_state
            .node_param_values
            .insert("crossover_air_hz".to_string(), xover_air);

        self.inspector_state
            .node_param_values
            .insert("drive_gain_db".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("bias_even_harmonics".to_string(), bias);
        self.inspector_state
            .node_param_values
            .insert("bias".to_string(), bias);
        self.inspector_state
            .node_param_values
            .insert("mix_percent".to_string(), mix);
        self.inspector_state
            .node_param_values
            .insert("mix".to_string(), mix);
        self.inspector_state
            .node_param_values
            .insert("crossover_low_mid_hz".to_string(), xover_low);
        self.inspector_state
            .node_param_values
            .insert("crossover_mid_high_hz".to_string(), xover_mid);
        self.inspector_state
            .node_param_values
            .insert("crossover_air_hz".to_string(), xover_air);

        if let Some(ref bus) = self.live_param_bus {
            let pid_dr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_bi = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_mix = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_xlow = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_dr).is_some() {
                bus.set(pid_dr, drive);
            }
            if bus.get(pid_bi).is_some() {
                bus.set(pid_bi, bias);
            }
            if bus.get(pid_mix).is_some() {
                bus.set(pid_mix, mix);
            }
            if bus.get(pid_xlow).is_some() {
                bus.set(pid_xlow, xover_low);
            }
        }
    }

    pub fn open_multiband_imager_hud(&mut self) {
        self.show_multiband_imager_modal = true;
    }

    pub fn close_multiband_imager_hud(&mut self) {
        self.show_multiband_imager_modal = false;
    }

    pub fn is_multiband_imager_hud_open(&self) -> bool {
        self.show_multiband_imager_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_multiband_imager_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_multiband_imager_modal {
            return;
        }

        let mut is_open = self.show_multiband_imager_modal;
        let mut close_modal = false;

        egui::Window::new("🌐 Multiband Stereo Imager & Correlation Matrix HUD")
            .id(egui::Id::new("multiband_imager_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("4-Band Stereo Spread Wedges, Spectral Correlation Matrix & Crossover Dividers (Milestones 33 & 34)")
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
                self.multiband_imager_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_multiband_imager_modal = is_open;
        self.sync_multiband_imager_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_multiband_imager_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let active_band =
            &self.multiband_imager_view.bands[self.multiband_imager_view.active_band_idx];
        let width = active_band.width_pct;
        let pan = active_band.pan_pct;
        let dry_wet = self.multiband_imager_view.dry_wet_pct;
        let avg_width = self.multiband_imager_view.average_width_pct();

        self.device_rack_state
            .node_param_values
            .insert("width_pct".to_string(), width);
        self.device_rack_state
            .node_param_values
            .insert("width".to_string(), width);
        self.device_rack_state
            .node_param_values
            .insert("pan_pct".to_string(), pan);
        self.device_rack_state
            .node_param_values
            .insert("pan".to_string(), pan);
        self.device_rack_state
            .node_param_values
            .insert("dry_wet_pct".to_string(), dry_wet);
        self.device_rack_state
            .node_param_values
            .insert("mix".to_string(), dry_wet);
        self.device_rack_state
            .node_param_values
            .insert("average_width".to_string(), avg_width);

        self.inspector_state
            .node_param_values
            .insert("width_pct".to_string(), width);
        self.inspector_state
            .node_param_values
            .insert("width".to_string(), width);
        self.inspector_state
            .node_param_values
            .insert("pan_pct".to_string(), pan);
        self.inspector_state
            .node_param_values
            .insert("pan".to_string(), pan);
        self.inspector_state
            .node_param_values
            .insert("dry_wet_pct".to_string(), dry_wet);
        self.inspector_state
            .node_param_values
            .insert("mix".to_string(), dry_wet);
        self.inspector_state
            .node_param_values
            .insert("average_width".to_string(), avg_width);

        if let Some(ref bus) = self.live_param_bus {
            let pid_width = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_pan = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_mix = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_avg = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_width).is_some() {
                bus.set(pid_width, width);
            }
            if bus.get(pid_pan).is_some() {
                bus.set(pid_pan, pan);
            }
            if bus.get(pid_mix).is_some() {
                bus.set(pid_mix, dry_wet);
            }
            if bus.get(pid_avg).is_some() {
                bus.set(pid_avg, avg_width);
            }
        }
    }

    pub fn open_multiband_clipper_hud(&mut self) {
        self.show_multiband_clipper_modal = true;
    }

    pub fn close_multiband_clipper_hud(&mut self) {
        self.show_multiband_clipper_modal = false;
    }

    pub fn is_multiband_clipper_hud_open(&self) -> bool {
        self.show_multiband_clipper_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_multiband_clipper_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_multiband_clipper_modal {
            return;
        }

        let mut is_open = self.show_multiband_clipper_modal;
        let mut close_modal = false;

        egui::Window::new("✂ Mastering Linear-Phase Dynamic Multiband Clipper HUD")
            .id(egui::Id::new("multiband_clipper_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("4-Band Linear-Phase Peak Clipping, Soft-Knee Transfer Curves & True-Peak Metering (Milestones 33 & 34)")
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
                self.multiband_clipper_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_multiband_clipper_modal = is_open;
        self.sync_multiband_clipper_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_multiband_clipper_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let cur_band =
            &self.multiband_clipper_view.bands[self.multiband_clipper_view.active_band_idx];
        let thresh = cur_band.threshold_db;
        let ceiling = cur_band.ceiling_db;
        let drive = cur_band.drive_db;
        let knee = self.multiband_clipper_view.knee_width_db;

        self.device_rack_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("threshold".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("ceiling_db".to_string(), ceiling);
        self.device_rack_state
            .node_param_values
            .insert("ceiling".to_string(), ceiling);
        self.device_rack_state
            .node_param_values
            .insert("drive_db".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("knee_width_db".to_string(), knee);
        self.device_rack_state
            .node_param_values
            .insert("knee".to_string(), knee);

        self.inspector_state
            .node_param_values
            .insert("threshold_db".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("threshold".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("ceiling_db".to_string(), ceiling);
        self.inspector_state
            .node_param_values
            .insert("ceiling".to_string(), ceiling);
        self.inspector_state
            .node_param_values
            .insert("drive_db".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("knee_width_db".to_string(), knee);
        self.inspector_state
            .node_param_values
            .insert("knee".to_string(), knee);

        if let Some(ref bus) = self.live_param_bus {
            let pid_th = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_cl = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_kn = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_th).is_some() {
                bus.set(pid_th, thresh);
            }
            if bus.get(pid_cl).is_some() {
                bus.set(pid_cl, ceiling);
            }
            if bus.get(pid_dr).is_some() {
                bus.set(pid_dr, drive);
            }
            if bus.get(pid_kn).is_some() {
                bus.set(pid_kn, knee);
            }
        }
    }

    pub fn open_multiband_expander_hud(&mut self) {
        self.show_multiband_expander_modal = true;
    }

    pub fn close_multiband_expander_hud(&mut self) {
        self.show_multiband_expander_modal = false;
    }

    pub fn is_multiband_expander_hud_open(&self) -> bool {
        self.show_multiband_expander_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_multiband_expander_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_multiband_expander_modal {
            return;
        }

        let mut is_open = self.show_multiband_expander_modal;
        let mut close_modal = false;

        egui::Window::new("📈 4-Band Dynamic Expander & Noise Gate HUD")
            .id(egui::Id::new("multiband_expander_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("4-Band Upward/Downward Expansion, Crossover Dividers & Dynamic Ducking (Milestones 33 & 34)")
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
                self.multiband_expander_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_multiband_expander_modal = is_open;
        self.sync_multiband_expander_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_multiband_expander_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let cur_band =
            &self.multiband_expander_view.bands[self.multiband_expander_view.active_band_idx];
        let thresh = cur_band.threshold_db;
        let ratio = cur_band.ratio;
        let knee = cur_band.knee_db;
        let lookahead = self.multiband_expander_view.lookahead_ms;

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
            .insert("knee_db".to_string(), knee);
        self.device_rack_state
            .node_param_values
            .insert("knee".to_string(), knee);
        self.device_rack_state
            .node_param_values
            .insert("lookahead_ms".to_string(), lookahead);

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
            .insert("knee_db".to_string(), knee);
        self.inspector_state
            .node_param_values
            .insert("knee".to_string(), knee);
        self.inspector_state
            .node_param_values
            .insert("lookahead_ms".to_string(), lookahead);

        if let Some(ref bus) = self.live_param_bus {
            let pid_th = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_rt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_kn = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_la = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_th).is_some() {
                bus.set(pid_th, thresh);
            }
            if bus.get(pid_rt).is_some() {
                bus.set(pid_rt, ratio);
            }
            if bus.get(pid_kn).is_some() {
                bus.set(pid_kn, knee);
            }
            if bus.get(pid_la).is_some() {
                bus.set(pid_la, lookahead);
            }
        }
    }

    pub fn open_multiband_decompressor_hud(&mut self) {
        self.show_multiband_decompressor_modal = true;
    }

    pub fn close_multiband_decompressor_hud(&mut self) {
        self.show_multiband_decompressor_modal = false;
    }

    pub fn is_multiband_decompressor_hud_open(&self) -> bool {
        self.show_multiband_decompressor_modal
    }
}
