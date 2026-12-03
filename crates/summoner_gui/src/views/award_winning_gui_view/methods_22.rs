use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_neural_timbre_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let z1 = self.neural_timbre_view.latent_coord.0;
        let z2 = self.neural_timbre_view.latent_coord.1;
        let flow = self.neural_timbre_view.flow_rate_hz;
        let blend = self.neural_timbre_view.residual_blend;
        let full_mode = if self.neural_timbre_view.is_full_neural_mode {
            1.0
        } else {
            0.0
        };
        let conv = self.neural_timbre_view.timbre_convergence_pct;

        self.device_rack_state
            .node_param_values
            .insert("latent_z1".to_string(), z1);
        self.device_rack_state
            .node_param_values
            .insert("latent_z2".to_string(), z2);
        self.device_rack_state
            .node_param_values
            .insert("flow_rate_hz".to_string(), flow);
        self.device_rack_state
            .node_param_values
            .insert("residual_blend".to_string(), blend);
        self.device_rack_state
            .node_param_values
            .insert("is_full_neural_mode".to_string(), full_mode);
        self.device_rack_state
            .node_param_values
            .insert("timbre_convergence_pct".to_string(), conv);

        self.inspector_state
            .node_param_values
            .insert("latent_z1".to_string(), z1);
        self.inspector_state
            .node_param_values
            .insert("latent_z2".to_string(), z2);
        self.inspector_state
            .node_param_values
            .insert("flow_rate_hz".to_string(), flow);
        self.inspector_state
            .node_param_values
            .insert("residual_blend".to_string(), blend);
        self.inspector_state
            .node_param_values
            .insert("is_full_neural_mode".to_string(), full_mode);
        self.inspector_state
            .node_param_values
            .insert("timbre_convergence_pct".to_string(), conv);

        if let Some(ref bus) = self.live_param_bus {
            let pid_z1 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_z2 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_flow = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_blend = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_mode = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_conv = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_z1).is_some() {
                bus.set(pid_z1, z1);
            }
            if bus.get(pid_z2).is_some() {
                bus.set(pid_z2, z2);
            }
            if bus.get(pid_flow).is_some() {
                bus.set(pid_flow, flow);
            }
            if bus.get(pid_blend).is_some() {
                bus.set(pid_blend, blend);
            }
            if bus.get(pid_mode).is_some() {
                bus.set(pid_mode, full_mode);
            }
            if bus.get(pid_conv).is_some() {
                bus.set(pid_conv, conv);
            }
        }
    }

    pub fn open_tube_bias_hud(&mut self) {
        self.show_tube_bias_modal = true;
    }

    pub fn close_tube_bias_hud(&mut self) {
        self.show_tube_bias_modal = false;
    }

    pub fn is_tube_bias_hud_open(&self) -> bool {
        self.show_tube_bias_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_tube_bias_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_tube_bias_modal {
            return;
        }

        let mut is_open = self.show_tube_bias_modal;
        let mut close_modal = false;

        egui::Window::new("⚡ Physical Vacuum Tube Triode Bias & Harmonic Distortion HUD")
            .id(egui::Id::new("tube_bias_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(840.0, 580.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Dynamic Load-Line Q-Point, 3/2 Power Law Saturation & Even/Odd Harmonics (Milestones 33 & 34)")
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
                self.tube_bias_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_tube_bias_modal = is_open;
        self.sync_tube_bias_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_tube_bias_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let bias = self.tube_bias_view.bias_voltage_v;
        let plate = self.tube_bias_view.plate_voltage_v;
        let drive = self.tube_bias_view.drive_warmth_db;
        let sag = self.tube_bias_view.sag_compression_pct;
        let asym = self.tube_bias_view.asymmetry_balance_pct;
        let mix = self.tube_bias_view.dry_wet_pct;

        self.device_rack_state
            .node_param_values
            .insert("bias_voltage_v".to_string(), bias);
        self.device_rack_state
            .node_param_values
            .insert("plate_voltage_v".to_string(), plate);
        self.device_rack_state
            .node_param_values
            .insert("drive_warmth_db".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("sag_compression_pct".to_string(), sag);
        self.device_rack_state
            .node_param_values
            .insert("asymmetry_balance_pct".to_string(), asym);
        self.device_rack_state
            .node_param_values
            .insert("dry_wet_pct".to_string(), mix);

        self.inspector_state
            .node_param_values
            .insert("bias_voltage_v".to_string(), bias);
        self.inspector_state
            .node_param_values
            .insert("plate_voltage_v".to_string(), plate);
        self.inspector_state
            .node_param_values
            .insert("drive_warmth_db".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("sag_compression_pct".to_string(), sag);
        self.inspector_state
            .node_param_values
            .insert("asymmetry_balance_pct".to_string(), asym);
        self.inspector_state
            .node_param_values
            .insert("dry_wet_pct".to_string(), mix);

        if let Some(ref bus) = self.live_param_bus {
            let pid_bias = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_plate = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_drive = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_sag = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_asym = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_mix = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_bias).is_some() {
                bus.set(pid_bias, bias);
            }
            if bus.get(pid_plate).is_some() {
                bus.set(pid_plate, plate);
            }
            if bus.get(pid_drive).is_some() {
                bus.set(pid_drive, drive);
            }
            if bus.get(pid_sag).is_some() {
                bus.set(pid_sag, sag);
            }
            if bus.get(pid_asym).is_some() {
                bus.set(pid_asym, asym);
            }
            if bus.get(pid_mix).is_some() {
                bus.set(pid_mix, mix);
            }
        }
    }

    pub fn open_tape_saturation_hud(&mut self) {
        self.show_tape_saturation_modal = true;
    }

    pub fn close_tape_saturation_hud(&mut self) {
        self.show_tape_saturation_modal = false;
    }

    pub fn is_tape_saturation_hud_open(&self) -> bool {
        self.show_tape_saturation_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_tape_saturation_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_tape_saturation_modal {
            return;
        }

        let mut is_open = self.show_tape_saturation_modal;
        let mut close_modal = false;

        egui::Window::new("📼 Analog Reel-to-Reel Tape Saturation & Magnetic Hysteresis HUD")
            .id(egui::Id::new("tape_saturation_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Magnetic Hysteresis B-H Curve, Multi-Speed Head Bump & Tape Dynamics (Milestones 33 & 34)")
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
                self.tape_saturation_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_tape_saturation_modal = is_open;
        self.sync_tape_saturation_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_tape_saturation_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let drive = self.tape_saturation_view.drive;
        let sat = self.tape_saturation_view.saturation;
        let bias = self.tape_saturation_view.bias;
        let bump = self.tape_saturation_view.head_bump;
        let wow = self.tape_saturation_view.wow_flutter;
        let hyst = self.tape_saturation_view.hysteresis;
        let tone = self.tape_saturation_view.tone;
        let mix = self.tape_saturation_view.dry_wet;

        self.device_rack_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("saturation".to_string(), sat);
        self.device_rack_state
            .node_param_values
            .insert("bias".to_string(), bias);
        self.device_rack_state
            .node_param_values
            .insert("head_bump".to_string(), bump);
        self.device_rack_state
            .node_param_values
            .insert("wow_flutter".to_string(), wow);
        self.device_rack_state
            .node_param_values
            .insert("hysteresis".to_string(), hyst);
        self.device_rack_state
            .node_param_values
            .insert("tone".to_string(), tone);
        self.device_rack_state
            .node_param_values
            .insert("dry_wet".to_string(), mix);

        self.inspector_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("saturation".to_string(), sat);
        self.inspector_state
            .node_param_values
            .insert("bias".to_string(), bias);
        self.inspector_state
            .node_param_values
            .insert("head_bump".to_string(), bump);
        self.inspector_state
            .node_param_values
            .insert("wow_flutter".to_string(), wow);
        self.inspector_state
            .node_param_values
            .insert("hysteresis".to_string(), hyst);
        self.inspector_state
            .node_param_values
            .insert("tone".to_string(), tone);
        self.inspector_state
            .node_param_values
            .insert("dry_wet".to_string(), mix);

        if let Some(ref bus) = self.live_param_bus {
            let pid_drive = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_sat = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_bias = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_bump = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_wow = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_hyst = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );
            let pid_tone = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 6,
            );
            let pid_mix = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 7,
            );

            if bus.get(pid_drive).is_some() {
                bus.set(pid_drive, drive);
            }
            if bus.get(pid_sat).is_some() {
                bus.set(pid_sat, sat);
            }
            if bus.get(pid_bias).is_some() {
                bus.set(pid_bias, bias);
            }
            if bus.get(pid_bump).is_some() {
                bus.set(pid_bump, bump);
            }
            if bus.get(pid_wow).is_some() {
                bus.set(pid_wow, wow);
            }
            if bus.get(pid_hyst).is_some() {
                bus.set(pid_hyst, hyst);
            }
            if bus.get(pid_tone).is_some() {
                bus.set(pid_tone, tone);
            }
            if bus.get(pid_mix).is_some() {
                bus.set(pid_mix, mix);
            }
        }
    }

    pub fn open_ladder_filter_hud(&mut self) {
        self.show_ladder_filter_modal = true;
    }

    pub fn close_ladder_filter_hud(&mut self) {
        self.show_ladder_filter_modal = false;
    }

    pub fn is_ladder_filter_hud_open(&self) -> bool {
        self.show_ladder_filter_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_ladder_filter_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_ladder_filter_modal {
            return;
        }

        let mut is_open = self.show_ladder_filter_modal;
        let mut close_modal = false;

        egui::Window::new("🎛 Analog Ladder 24dB/oct Filter & Self-Oscillation HUD")
            .id(egui::Id::new("ladder_filter_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(840.0, 580.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Moog, TB-303, SEM, MS-20 Filter Topologies & Non-Linear Resonance Saturation (Milestones 33 & 34)")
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
                self.ladder_filter_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_ladder_filter_modal = is_open;
        self.sync_ladder_filter_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_ladder_filter_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let cutoff = self.ladder_filter_view.cutoff_freq_hz;
        let res = self.ladder_filter_view.resonance_q;
        let drive = self.ladder_filter_view.drive_saturation;
        let key_track = self.ladder_filter_view.key_tracking_percent;
        let env_depth = self.ladder_filter_view.envelope_depth;

        self.device_rack_state
            .node_param_values
            .insert("cutoff_freq_hz".to_string(), cutoff);
        self.device_rack_state
            .node_param_values
            .insert("resonance_q".to_string(), res);
        self.device_rack_state
            .node_param_values
            .insert("drive_saturation".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("key_tracking_percent".to_string(), key_track);
        self.device_rack_state
            .node_param_values
            .insert("envelope_depth".to_string(), env_depth);

        self.inspector_state
            .node_param_values
            .insert("cutoff_freq_hz".to_string(), cutoff);
        self.inspector_state
            .node_param_values
            .insert("resonance_q".to_string(), res);
        self.inspector_state
            .node_param_values
            .insert("drive_saturation".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("key_tracking_percent".to_string(), key_track);
        self.inspector_state
            .node_param_values
            .insert("envelope_depth".to_string(), env_depth);

        if let Some(ref bus) = self.live_param_bus {
            let pid_cut = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_res = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_drv = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_key = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_env = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );

            if bus.get(pid_cut).is_some() {
                bus.set(pid_cut, cutoff);
            }
            if bus.get(pid_res).is_some() {
                bus.set(pid_res, res);
            }
            if bus.get(pid_drv).is_some() {
                bus.set(pid_drv, drive);
            }
            if bus.get(pid_key).is_some() {
                bus.set(pid_key, key_track);
            }
            if bus.get(pid_env).is_some() {
                bus.set(pid_env, env_depth);
            }
        }
    }

    pub fn open_granular_freeze_hud(&mut self) {
        self.show_granular_freeze_modal = true;
    }

    pub fn close_granular_freeze_hud(&mut self) {
        self.show_granular_freeze_modal = false;
    }

    pub fn is_granular_freeze_hud_open(&self) -> bool {
        self.show_granular_freeze_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_granular_freeze_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_granular_freeze_modal {
            return;
        }

        let mut is_open = self.show_granular_freeze_modal;
        let mut close_modal = false;

        egui::Window::new("❄ Granular Spectral Cloud Freeze & Grain Trajectory HUD")
            .id(egui::Id::new("granular_freeze_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(840.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Spectral Cloud Freeze, Window Envelopes & Polyphonic Grain Trajectory Particle Physics (Milestones 33 & 34)")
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
                self.granular_freeze_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_granular_freeze_modal = is_open;
        self.sync_granular_freeze_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_granular_freeze_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let size = self.granular_freeze_view.grain_size_ms;
        let density = self.granular_freeze_view.grain_density_hz;
        let spray = self.granular_freeze_view.pitch_spray_st;
        let jitter = self.granular_freeze_view.position_jitter_pct;
        let spread = self.granular_freeze_view.stereo_spread_pct;
        let frozen = if self.granular_freeze_view.is_frozen {
            1.0
        } else {
            0.0
        };

        self.device_rack_state
            .node_param_values
            .insert("grain_size_ms".to_string(), size);
        self.device_rack_state
            .node_param_values
            .insert("grain_density_hz".to_string(), density);
        self.device_rack_state
            .node_param_values
            .insert("pitch_spray_st".to_string(), spray);
        self.device_rack_state
            .node_param_values
            .insert("position_jitter_pct".to_string(), jitter);
        self.device_rack_state
            .node_param_values
            .insert("stereo_spread_pct".to_string(), spread);
        self.device_rack_state
            .node_param_values
            .insert("is_frozen".to_string(), frozen);

        self.inspector_state
            .node_param_values
            .insert("grain_size_ms".to_string(), size);
        self.inspector_state
            .node_param_values
            .insert("grain_density_hz".to_string(), density);
        self.inspector_state
            .node_param_values
            .insert("pitch_spray_st".to_string(), spray);
        self.inspector_state
            .node_param_values
            .insert("position_jitter_pct".to_string(), jitter);
        self.inspector_state
            .node_param_values
            .insert("stereo_spread_pct".to_string(), spread);
        self.inspector_state
            .node_param_values
            .insert("is_frozen".to_string(), frozen);

        if let Some(ref bus) = self.live_param_bus {
            let pid_size = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_dens = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_spray = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_jit = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_spread = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_froz = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_size).is_some() {
                bus.set(pid_size, size);
            }
            if bus.get(pid_dens).is_some() {
                bus.set(pid_dens, density);
            }
            if bus.get(pid_spray).is_some() {
                bus.set(pid_spray, spray);
            }
            if bus.get(pid_jit).is_some() {
                bus.set(pid_jit, jitter);
            }
            if bus.get(pid_spread).is_some() {
                bus.set(pid_spread, spread);
            }
            if bus.get(pid_froz).is_some() {
                bus.set(pid_froz, frozen);
            }
        }
    }

    pub fn open_auto_wah_hud(&mut self) {
        self.show_auto_wah_modal = true;
    }

    pub fn close_auto_wah_hud(&mut self) {
        self.show_auto_wah_modal = false;
    }

    pub fn is_auto_wah_hud_open(&self) -> bool {
        self.show_auto_wah_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_auto_wah_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_auto_wah_modal {
            return;
        }

        let mut is_open = self.show_auto_wah_modal;
        let mut close_modal = false;

        egui::Window::new("🎛 Dynamic Resonant Auto-Wah Filter HUD")
            .id(egui::Id::new("auto_wah_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 520.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Dynamic Resonant Envelope Wah Filter & SVF Ballistics (Milestones 33 & 34)")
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
                self.auto_wah_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_auto_wah_modal = is_open;
        self.sync_auto_wah_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_auto_wah_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let sens = self.auto_wah_view.sensitivity;
        let base_freq = self.auto_wah_view.base_freq_hz;
        let sweep_range = self.auto_wah_view.sweep_range_octaves;
        let res = self.auto_wah_view.resonance_q;
        let attack = self.auto_wah_view.attack_ms;
        let release = self.auto_wah_view.release_ms;
        let mix = self.auto_wah_view.mix;

        self.device_rack_state
            .node_param_values
            .insert("sensitivity".to_string(), sens);
        self.device_rack_state
            .node_param_values
            .insert("base_freq_hz".to_string(), base_freq);
        self.device_rack_state
            .node_param_values
            .insert("sweep_range_octaves".to_string(), sweep_range);
        self.device_rack_state
            .node_param_values
            .insert("resonance_q".to_string(), res);
        self.device_rack_state
            .node_param_values
            .insert("attack_ms".to_string(), attack);
        self.device_rack_state
            .node_param_values
            .insert("release_ms".to_string(), release);
        self.device_rack_state
            .node_param_values
            .insert("mix".to_string(), mix);

        self.inspector_state
            .node_param_values
            .insert("sensitivity".to_string(), sens);
        self.inspector_state
            .node_param_values
            .insert("base_freq_hz".to_string(), base_freq);
        self.inspector_state
            .node_param_values
            .insert("sweep_range_octaves".to_string(), sweep_range);
        self.inspector_state
            .node_param_values
            .insert("resonance_q".to_string(), res);
        self.inspector_state
            .node_param_values
            .insert("attack_ms".to_string(), attack);
        self.inspector_state
            .node_param_values
            .insert("release_ms".to_string(), release);
        self.inspector_state
            .node_param_values
            .insert("mix".to_string(), mix);

        if let Some(ref bus) = self.live_param_bus {
            let pid_sens = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_base = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_range = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_res = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_att = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_rel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );
            let pid_mix = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 6,
            );

            if bus.get(pid_sens).is_some() {
                bus.set(pid_sens, sens);
            }
            if bus.get(pid_base).is_some() {
                bus.set(pid_base, base_freq);
            }
            if bus.get(pid_range).is_some() {
                bus.set(pid_range, sweep_range);
            }
            if bus.get(pid_res).is_some() {
                bus.set(pid_res, res);
            }
            if bus.get(pid_att).is_some() {
                bus.set(pid_att, attack);
            }
            if bus.get(pid_rel).is_some() {
                bus.set(pid_rel, release);
            }
            if bus.get(pid_mix).is_some() {
                bus.set(pid_mix, mix);
            }
        }
    }

    pub fn open_formant_filter_hud(&mut self) {
        self.show_formant_filter_modal = true;
    }

    pub fn close_formant_filter_hud(&mut self) {
        self.show_formant_filter_modal = false;
    }

    pub fn is_formant_filter_hud_open(&self) -> bool {
        self.show_formant_filter_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_formant_filter_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_formant_filter_modal {
            return;
        }

        let mut is_open = self.show_formant_filter_modal;
        let mut close_modal = false;

        egui::Window::new("🗣 5-Vowel Phonetic Formant Filter Resonator HUD")
            .id(egui::Id::new("formant_filter_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("5-Vowel Formant Resonators, F1/F2 Trajectory Physics & Vocal Tract Scaling (Milestones 33 & 34)")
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
                self.formant_filter_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_formant_filter_modal = is_open;
        self.sync_formant_filter_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_formant_filter_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let res = self.formant_filter_view.resonance_q;
        let boost = self.formant_filter_view.peak_boost_db;
        let tract = self.formant_filter_view.vocal_tract_scale;
        let warmth = self.formant_filter_view.drive_warmth_db;
        let dry_wet = self.formant_filter_view.dry_wet_pct;
        let morph_x = self.formant_filter_view.morph_pos.0;
        let morph_y = self.formant_filter_view.morph_pos.1;

        self.device_rack_state
            .node_param_values
            .insert("resonance_q".to_string(), res);
        self.device_rack_state
            .node_param_values
            .insert("peak_boost_db".to_string(), boost);
        self.device_rack_state
            .node_param_values
            .insert("vocal_tract_scale".to_string(), tract);
        self.device_rack_state
            .node_param_values
            .insert("drive_warmth_db".to_string(), warmth);
        self.device_rack_state
            .node_param_values
            .insert("dry_wet_pct".to_string(), dry_wet);
        self.device_rack_state
            .node_param_values
            .insert("morph_pos_x".to_string(), morph_x);
        self.device_rack_state
            .node_param_values
            .insert("morph_pos_y".to_string(), morph_y);

        self.inspector_state
            .node_param_values
            .insert("resonance_q".to_string(), res);
        self.inspector_state
            .node_param_values
            .insert("peak_boost_db".to_string(), boost);
        self.inspector_state
            .node_param_values
            .insert("vocal_tract_scale".to_string(), tract);
        self.inspector_state
            .node_param_values
            .insert("drive_warmth_db".to_string(), warmth);
        self.inspector_state
            .node_param_values
            .insert("dry_wet_pct".to_string(), dry_wet);
        self.inspector_state
            .node_param_values
            .insert("morph_pos_x".to_string(), morph_x);
        self.inspector_state
            .node_param_values
            .insert("morph_pos_y".to_string(), morph_y);

        if let Some(ref bus) = self.live_param_bus {
            let pid_res = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_boost = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_tract = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_warmth = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_dw = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_mx = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );
            let pid_my = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 6,
            );

            if bus.get(pid_res).is_some() {
                bus.set(pid_res, res);
            }
            if bus.get(pid_boost).is_some() {
                bus.set(pid_boost, boost);
            }
            if bus.get(pid_tract).is_some() {
                bus.set(pid_tract, tract);
            }
            if bus.get(pid_warmth).is_some() {
                bus.set(pid_warmth, warmth);
            }
            if bus.get(pid_dw).is_some() {
                bus.set(pid_dw, dry_wet);
            }
            if bus.get(pid_mx).is_some() {
                bus.set(pid_mx, morph_x);
            }
            if bus.get(pid_my).is_some() {
                bus.set(pid_my, morph_y);
            }
        }
    }

    pub fn open_oversampled_limiter_hud(&mut self) {
        self.show_oversampled_limiter_modal = true;
    }

    pub fn close_oversampled_limiter_hud(&mut self) {
        self.show_oversampled_limiter_modal = false;
    }
}
