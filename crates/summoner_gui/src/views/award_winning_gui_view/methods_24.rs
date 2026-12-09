use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_harmonic_exciter_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let fc = self.harmonic_exciter_view.crossover_freq_hz;
        let drive = self.harmonic_exciter_view.drive_percent;
        let brill = self.harmonic_exciter_view.brilliance_db;
        let warmth = self.harmonic_exciter_view.warmth_blend;
        let tw = self.harmonic_exciter_view.transient_weight;

        self.device_rack_state
            .node_param_values
            .insert("crossover_freq_hz".to_string(), fc);
        self.device_rack_state
            .node_param_values
            .insert("frequency".to_string(), fc);
        self.device_rack_state
            .node_param_values
            .insert("drive_percent".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("brilliance_db".to_string(), brill);
        self.device_rack_state
            .node_param_values
            .insert("brilliance".to_string(), brill);
        self.device_rack_state
            .node_param_values
            .insert("warmth_blend".to_string(), warmth);
        self.device_rack_state
            .node_param_values
            .insert("transient_weight".to_string(), tw);

        self.inspector_state
            .node_param_values
            .insert("crossover_freq_hz".to_string(), fc);
        self.inspector_state
            .node_param_values
            .insert("frequency".to_string(), fc);
        self.inspector_state
            .node_param_values
            .insert("drive_percent".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("brilliance_db".to_string(), brill);
        self.inspector_state
            .node_param_values
            .insert("brilliance".to_string(), brill);
        self.inspector_state
            .node_param_values
            .insert("warmth_blend".to_string(), warmth);
        self.inspector_state
            .node_param_values
            .insert("transient_weight".to_string(), tw);

        if let Some(ref bus) = self.live_param_bus {
            let pid_drive = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_freq = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_brill = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_warmth = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_drive).is_some() {
                bus.set(pid_drive, drive);
            }
            if bus.get(pid_freq).is_some() {
                bus.set(pid_freq, fc);
            }
            if bus.get(pid_brill).is_some() {
                bus.set(pid_brill, brill);
            }
            if bus.get(pid_warmth).is_some() {
                bus.set(pid_warmth, warmth);
            }
        }
    }

    pub fn open_stereo_widener_hud(&mut self) {
        self.show_stereo_widener_modal = true;
    }

    pub fn close_stereo_widener_hud(&mut self) {
        self.show_stereo_widener_modal = false;
    }

    pub fn is_stereo_widener_hud_open(&self) -> bool {
        self.show_stereo_widener_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_stereo_widener_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_stereo_widener_modal {
            return;
        }

        let mut is_open = self.show_stereo_widener_modal;
        let mut close_modal = false;

        egui::Window::new("↔ Psychoacoustic Stereo Widener & Vector Scope HUD")
            .id(egui::Id::new("stereo_widener_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("3-Band Frequency Width, Haas Micro-Delay & Real-Time Lissajous Vector Scope (Milestones 33 & 34)")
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
                self.stereo_widener_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_stereo_widener_modal = is_open;
        self.sync_stereo_widener_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_stereo_widener_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let mid_w = self.stereo_widener_view.mid_band_width_pct;
        let low_w = self.stereo_widener_view.low_band_width_pct;
        let high_w = self.stereo_widener_view.high_band_width_pct;
        let haas = self.stereo_widener_view.haas_delay_ms;
        let xlow = self.stereo_widener_view.crossover_low_hz;
        let xhigh = self.stereo_widener_view.crossover_high_hz;
        let bal = self.stereo_widener_view.balance_lr;

        self.device_rack_state
            .node_param_values
            .insert("mid_band_width_pct".to_string(), mid_w);
        self.device_rack_state
            .node_param_values
            .insert("width".to_string(), mid_w);
        self.device_rack_state
            .node_param_values
            .insert("mid_side_ratio".to_string(), mid_w / 100.0 * 1.25);
        self.device_rack_state
            .node_param_values
            .insert("low_band_width_pct".to_string(), low_w);
        self.device_rack_state
            .node_param_values
            .insert("high_band_width_pct".to_string(), high_w);
        self.device_rack_state
            .node_param_values
            .insert("haas_delay_ms".to_string(), haas);
        self.device_rack_state
            .node_param_values
            .insert("crossover_low_hz".to_string(), xlow);
        self.device_rack_state
            .node_param_values
            .insert("crossover_high_hz".to_string(), xhigh);
        self.device_rack_state
            .node_param_values
            .insert("balance_lr".to_string(), bal);

        self.inspector_state
            .node_param_values
            .insert("mid_band_width_pct".to_string(), mid_w);
        self.inspector_state
            .node_param_values
            .insert("width".to_string(), mid_w);
        self.inspector_state
            .node_param_values
            .insert("mid_side_ratio".to_string(), mid_w / 100.0 * 1.25);
        self.inspector_state
            .node_param_values
            .insert("low_band_width_pct".to_string(), low_w);
        self.inspector_state
            .node_param_values
            .insert("high_band_width_pct".to_string(), high_w);
        self.inspector_state
            .node_param_values
            .insert("haas_delay_ms".to_string(), haas);
        self.inspector_state
            .node_param_values
            .insert("crossover_low_hz".to_string(), xlow);
        self.inspector_state
            .node_param_values
            .insert("crossover_high_hz".to_string(), xhigh);
        self.inspector_state
            .node_param_values
            .insert("balance_lr".to_string(), bal);

        if let Some(ref bus) = self.live_param_bus {
            let pid_haas = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_width = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_xlow = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_xhigh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_bal = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );

            if bus.get(pid_haas).is_some() {
                bus.set(pid_haas, haas);
            }
            if bus.get(pid_width).is_some() {
                bus.set(pid_width, mid_w);
            }
            if bus.get(pid_xlow).is_some() {
                bus.set(pid_xlow, xlow);
            }
            if bus.get(pid_xhigh).is_some() {
                bus.set(pid_xhigh, xhigh);
            }
            if bus.get(pid_bal).is_some() {
                bus.set(pid_bal, bal);
            }
        }
    }

    pub fn open_subharmonic_synth_hud(&mut self) {
        self.show_subharmonic_synth_modal = true;
    }

    pub fn close_subharmonic_synth_hud(&mut self) {
        self.show_subharmonic_synth_modal = false;
    }

    pub fn is_subharmonic_synth_hud_open(&self) -> bool {
        self.show_subharmonic_synth_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_subharmonic_synth_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_subharmonic_synth_modal {
            return;
        }

        let mut is_open = self.show_subharmonic_synth_modal;
        let mut close_modal = false;

        egui::Window::new("🔊 Psychoacoustic Subharmonic Synth & Phase Alignment HUD")
            .id(egui::Id::new("subharmonic_synth_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Multi-Band Subharmonic Bass Generation, Phase Correlation & Harmonic Saturation (Milestones 33 & 34)")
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
                self.subharmonic_synth_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_subharmonic_synth_modal = is_open;
        self.sync_subharmonic_synth_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_subharmonic_synth_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let fc = self.subharmonic_synth_view.crossover_freq_hz;
        let drive = self.subharmonic_synth_view.sub_drive_db;
        let phase = self.subharmonic_synth_view.phase_alignment_deg;
        let mix = self.subharmonic_synth_view.dry_wet_mix_pct;

        self.device_rack_state
            .node_param_values
            .insert("crossover_freq_hz".to_string(), fc);
        self.device_rack_state
            .node_param_values
            .insert("frequency".to_string(), fc);
        self.device_rack_state
            .node_param_values
            .insert("sub_drive_db".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("phase_alignment_deg".to_string(), phase);
        self.device_rack_state
            .node_param_values
            .insert("phase".to_string(), phase);
        self.device_rack_state
            .node_param_values
            .insert("dry_wet_mix_pct".to_string(), mix);
        self.device_rack_state
            .node_param_values
            .insert("mix".to_string(), mix);

        self.inspector_state
            .node_param_values
            .insert("crossover_freq_hz".to_string(), fc);
        self.inspector_state
            .node_param_values
            .insert("frequency".to_string(), fc);
        self.inspector_state
            .node_param_values
            .insert("sub_drive_db".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("phase_alignment_deg".to_string(), phase);
        self.inspector_state
            .node_param_values
            .insert("phase".to_string(), phase);
        self.inspector_state
            .node_param_values
            .insert("dry_wet_mix_pct".to_string(), mix);
        self.inspector_state
            .node_param_values
            .insert("mix".to_string(), mix);

        if let Some(ref bus) = self.live_param_bus {
            let pid_drive = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_freq = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_phase = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_mix = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_drive).is_some() {
                bus.set(pid_drive, drive);
            }
            if bus.get(pid_freq).is_some() {
                bus.set(pid_freq, fc);
            }
            if bus.get(pid_phase).is_some() {
                bus.set(pid_phase, phase);
            }
            if bus.get(pid_mix).is_some() {
                bus.set(pid_mix, mix);
            }
        }
    }

    pub fn open_tape_flutter_hud(&mut self) {
        self.show_tape_flutter_modal = true;
    }

    pub fn close_tape_flutter_hud(&mut self) {
        self.show_tape_flutter_modal = false;
    }

    pub fn is_tape_flutter_hud_open(&self) -> bool {
        self.show_tape_flutter_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_tape_flutter_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_tape_flutter_modal {
            return;
        }

        let mut is_open = self.show_tape_flutter_modal;
        let mut close_modal = false;

        egui::Window::new("📼 Analog Tape Wow/Flutter & Hysteresis Saturation HUD")
            .id(egui::Id::new("tape_flutter_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Reel-to-Reel Capstan Eccentricity, Scrape Flutter & Magnetic Oxide Hysteresis (Milestones 33 & 34)")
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
                self.tape_flutter_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_tape_flutter_modal = is_open;
        self.sync_tape_flutter_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_tape_flutter_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let drive = self.tape_flutter_view.saturation_drive_db;
        let wow = self.tape_flutter_view.wow_depth_percent;
        let wow_rate = self.tape_flutter_view.wow_rate_hz;
        let flutter = self.tape_flutter_view.flutter_depth_percent;
        let flutter_rate = self.tape_flutter_view.flutter_rate_hz;
        let bias = self.tape_flutter_view.bias_calibration_db;
        let azimuth = self.tape_flutter_view.azimuth_skew_deg;

        self.device_rack_state
            .node_param_values
            .insert("saturation_drive_db".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("wow_depth_percent".to_string(), wow);
        self.device_rack_state
            .node_param_values
            .insert("wow_depth".to_string(), wow);
        self.device_rack_state
            .node_param_values
            .insert("wow_rate_hz".to_string(), wow_rate);
        self.device_rack_state
            .node_param_values
            .insert("wow_rate".to_string(), wow_rate);
        self.device_rack_state
            .node_param_values
            .insert("flutter_depth_percent".to_string(), flutter);
        self.device_rack_state
            .node_param_values
            .insert("flutter_depth".to_string(), flutter);
        self.device_rack_state
            .node_param_values
            .insert("flutter_rate_hz".to_string(), flutter_rate);
        self.device_rack_state
            .node_param_values
            .insert("flutter_rate".to_string(), flutter_rate);
        self.device_rack_state
            .node_param_values
            .insert("bias_calibration_db".to_string(), bias);
        self.device_rack_state
            .node_param_values
            .insert("bias".to_string(), bias);
        self.device_rack_state
            .node_param_values
            .insert("azimuth_skew_deg".to_string(), azimuth);
        self.device_rack_state
            .node_param_values
            .insert("azimuth".to_string(), azimuth);

        self.inspector_state
            .node_param_values
            .insert("saturation_drive_db".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("wow_depth_percent".to_string(), wow);
        self.inspector_state
            .node_param_values
            .insert("wow_depth".to_string(), wow);
        self.inspector_state
            .node_param_values
            .insert("wow_rate_hz".to_string(), wow_rate);
        self.inspector_state
            .node_param_values
            .insert("wow_rate".to_string(), wow_rate);
        self.inspector_state
            .node_param_values
            .insert("flutter_depth_percent".to_string(), flutter);
        self.inspector_state
            .node_param_values
            .insert("flutter_depth".to_string(), flutter);
        self.inspector_state
            .node_param_values
            .insert("flutter_rate_hz".to_string(), flutter_rate);
        self.inspector_state
            .node_param_values
            .insert("flutter_rate".to_string(), flutter_rate);
        self.inspector_state
            .node_param_values
            .insert("bias_calibration_db".to_string(), bias);
        self.inspector_state
            .node_param_values
            .insert("bias".to_string(), bias);
        self.inspector_state
            .node_param_values
            .insert("azimuth_skew_deg".to_string(), azimuth);
        self.inspector_state
            .node_param_values
            .insert("azimuth".to_string(), azimuth);

        if let Some(ref bus) = self.live_param_bus {
            let pid_drive = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_wow = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_flutter = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_bias = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_drive).is_some() {
                bus.set(pid_drive, drive);
            }
            if bus.get(pid_wow).is_some() {
                bus.set(pid_wow, wow);
            }
            if bus.get(pid_flutter).is_some() {
                bus.set(pid_flutter, flutter);
            }
            if bus.get(pid_bias).is_some() {
                bus.set(pid_bias, bias);
            }
        }
    }

    pub fn open_transient_designer_hud(&mut self) {
        self.show_transient_designer_modal = true;
    }

    pub fn close_transient_designer_hud(&mut self) {
        self.show_transient_designer_modal = false;
    }

    pub fn is_transient_designer_hud_open(&self) -> bool {
        self.show_transient_designer_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_transient_designer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_transient_designer_modal {
            return;
        }

        let mut is_open = self.show_transient_designer_modal;
        let mut close_modal = false;

        egui::Window::new("💥 Tactile Transient Designer & Harmonic Punch HUD")
            .id(egui::Id::new("transient_designer_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Tactile Transient Attack/Sustain Reshaping, Punch Resonance & Analog Soft Clipper (Milestones 33 & 34)")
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
                self.transient_designer_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_transient_designer_modal = is_open;
        self.sync_transient_designer_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_transient_designer_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let atk_g = self.transient_designer_view.attack_gain_db;
        let sus_g = self.transient_designer_view.sustain_gain_db;
        let punch = self.transient_designer_view.punch_freq_hz;
        let out_g = self.transient_designer_view.output_gain_db;

        self.device_rack_state
            .node_param_values
            .insert("attack_gain_db".to_string(), atk_g);
        self.device_rack_state
            .node_param_values
            .insert("attack".to_string(), atk_g);
        self.device_rack_state
            .node_param_values
            .insert("sustain_gain_db".to_string(), sus_g);
        self.device_rack_state
            .node_param_values
            .insert("sustain".to_string(), sus_g);
        self.device_rack_state
            .node_param_values
            .insert("punch_freq_hz".to_string(), punch);
        self.device_rack_state
            .node_param_values
            .insert("punch".to_string(), punch);
        self.device_rack_state
            .node_param_values
            .insert("output_gain_db".to_string(), out_g);
        self.device_rack_state
            .node_param_values
            .insert("gain".to_string(), out_g);

        self.inspector_state
            .node_param_values
            .insert("attack_gain_db".to_string(), atk_g);
        self.inspector_state
            .node_param_values
            .insert("attack".to_string(), atk_g);
        self.inspector_state
            .node_param_values
            .insert("sustain_gain_db".to_string(), sus_g);
        self.inspector_state
            .node_param_values
            .insert("sustain".to_string(), sus_g);
        self.inspector_state
            .node_param_values
            .insert("punch_freq_hz".to_string(), punch);
        self.inspector_state
            .node_param_values
            .insert("punch".to_string(), punch);
        self.inspector_state
            .node_param_values
            .insert("output_gain_db".to_string(), out_g);
        self.inspector_state
            .node_param_values
            .insert("gain".to_string(), out_g);

        if let Some(ref bus) = self.live_param_bus {
            let pid_atk = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_sus = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_punch = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_out = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_atk).is_some() {
                bus.set(pid_atk, atk_g);
            }
            if bus.get(pid_sus).is_some() {
                bus.set(pid_sus, sus_g);
            }
            if bus.get(pid_punch).is_some() {
                bus.set(pid_punch, punch);
            }
            if bus.get(pid_out).is_some() {
                bus.set(pid_out, out_g);
            }
        }
    }

    pub fn open_upward_compressor_hud(&mut self) {
        self.show_upward_compressor_modal = true;
    }

    pub fn close_upward_compressor_hud(&mut self) {
        self.show_upward_compressor_modal = false;
    }

    pub fn is_upward_compressor_hud_open(&self) -> bool {
        self.show_upward_compressor_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_upward_compressor_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_upward_compressor_modal {
            return;
        }

        let mut is_open = self.show_upward_compressor_modal;
        let mut close_modal = false;

        egui::Window::new("⬆ Mastering Multiband Upward Compressor (OTT) HUD")
            .id(egui::Id::new("upward_compressor_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Low-Level Detail Extraction, Multiband Upward Dynamics & Linear-Phase Lift (Milestones 33 & 34)")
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
                self.upward_compressor_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_upward_compressor_modal = is_open;
        self.sync_upward_compressor_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_upward_compressor_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;
        let sel_idx = self.upward_compressor_view.selected_band_idx.min(3);
        let band = &self.upward_compressor_view.bands[sel_idx];

        let thresh = band.threshold_dbfs;
        let boost = band.max_boost_db;
        let ratio = band.ratio;
        let active_lift = band.active_gain_boost_db;

        self.device_rack_state
            .node_param_values
            .insert("threshold_dbfs".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("threshold".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("max_boost_db".to_string(), boost);
        self.device_rack_state
            .node_param_values
            .insert("boost".to_string(), boost);
        self.device_rack_state
            .node_param_values
            .insert("ratio".to_string(), ratio);
        self.device_rack_state
            .node_param_values
            .insert("active_gain_boost_db".to_string(), active_lift);
        self.device_rack_state
            .node_param_values
            .insert("lift".to_string(), active_lift);

        self.inspector_state
            .node_param_values
            .insert("threshold_dbfs".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("threshold".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("max_boost_db".to_string(), boost);
        self.inspector_state
            .node_param_values
            .insert("boost".to_string(), boost);
        self.inspector_state
            .node_param_values
            .insert("ratio".to_string(), ratio);
        self.inspector_state
            .node_param_values
            .insert("active_gain_boost_db".to_string(), active_lift);
        self.inspector_state
            .node_param_values
            .insert("lift".to_string(), active_lift);

        if let Some(ref bus) = self.live_param_bus {
            let pid_thresh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_boost = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_ratio = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_lift = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_thresh).is_some() {
                bus.set(pid_thresh, thresh);
            }
            if bus.get(pid_boost).is_some() {
                bus.set(pid_boost, boost);
            }
            if bus.get(pid_ratio).is_some() {
                bus.set(pid_ratio, ratio);
            }
            if bus.get(pid_lift).is_some() {
                bus.set(pid_lift, active_lift);
            }
        }
    }

    pub fn open_resonance_suppressor_hud(&mut self) {
        self.show_resonance_suppressor_modal = true;
    }

    pub fn close_resonance_suppressor_hud(&mut self) {
        self.show_resonance_suppressor_modal = false;
    }

    pub fn is_resonance_suppressor_hud_open(&self) -> bool {
        self.show_resonance_suppressor_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_resonance_suppressor_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_resonance_suppressor_modal {
            return;
        }

        let mut is_open = self.show_resonance_suppressor_modal;
        let mut close_modal = false;

        egui::Window::new("🎯 Multi-Band Dynamic Resonance Suppressor & Notch HUD")
            .id(egui::Id::new("resonance_suppressor_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Surgical Dynamic Resonance Suppression & Tracking Notches (Milestones 33 & 34)")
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
                self.resonance_suppressor_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_resonance_suppressor_modal = is_open;
        self.sync_resonance_suppressor_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_resonance_suppressor_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let sens = self.resonance_suppressor_view.global_sensitivity;
        let (depth, q) = if let Some(node) = self
            .resonance_suppressor_view
            .nodes
            .get(self.resonance_suppressor_view.selected_node_idx)
        {
            (node.depth_db, node.q)
        } else {
            (12.0, 4.0)
        };
        let attack = self.resonance_suppressor_view.attack_ms;

        self.device_rack_state
            .node_param_values
            .insert("global_sensitivity".to_string(), sens);
        self.device_rack_state
            .node_param_values
            .insert("sensitivity".to_string(), sens);
        self.device_rack_state
            .node_param_values
            .insert("depth_db".to_string(), depth);
        self.device_rack_state
            .node_param_values
            .insert("depth".to_string(), depth);
        self.device_rack_state
            .node_param_values
            .insert("bandwidth_q".to_string(), q);
        self.device_rack_state
            .node_param_values
            .insert("q".to_string(), q);
        self.device_rack_state
            .node_param_values
            .insert("attack_ms".to_string(), attack);
        self.device_rack_state
            .node_param_values
            .insert("attack".to_string(), attack);

        self.inspector_state
            .node_param_values
            .insert("global_sensitivity".to_string(), sens);
        self.inspector_state
            .node_param_values
            .insert("sensitivity".to_string(), sens);
        self.inspector_state
            .node_param_values
            .insert("depth_db".to_string(), depth);
        self.inspector_state
            .node_param_values
            .insert("depth".to_string(), depth);
        self.inspector_state
            .node_param_values
            .insert("bandwidth_q".to_string(), q);
        self.inspector_state
            .node_param_values
            .insert("q".to_string(), q);
        self.inspector_state
            .node_param_values
            .insert("attack_ms".to_string(), attack);
        self.inspector_state
            .node_param_values
            .insert("attack".to_string(), attack);

        if let Some(ref bus) = self.live_param_bus {
            let pid_sens = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_depth = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_q = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_atk = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_sens).is_some() {
                bus.set(pid_sens, sens);
            }
            if bus.get(pid_depth).is_some() {
                bus.set(pid_depth, depth);
            }
            if bus.get(pid_q).is_some() {
                bus.set(pid_q, q);
            }
            if bus.get(pid_atk).is_some() {
                bus.set(pid_atk, attack);
            }
        }
    }

    pub fn open_fm_matrix_hud(&mut self) {
        self.show_fm_matrix_modal = true;
    }

    pub fn close_fm_matrix_hud(&mut self) {
        self.show_fm_matrix_modal = false;
    }

    pub fn is_fm_matrix_hud_open(&self) -> bool {
        self.show_fm_matrix_modal
    }
}
