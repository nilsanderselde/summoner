use super::*;

impl AwardWinningGuiView {
    pub fn sync_console_emulation_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let drv = self.console_emulation_view.drive_db;
        let sat = self.console_emulation_view.transformer_saturation;
        let thd = self.console_emulation_view.thd_coloration;
        let trim = self.console_emulation_view.output_trim_db;
        let fc = self.console_emulation_view.transformer_center_hz;
        let bump = self.console_emulation_view.transformer_bump_db;

        self.device_rack_state
            .node_param_values
            .insert("drive_db".to_string(), drv);
        self.device_rack_state
            .node_param_values
            .insert("transformer_saturation".to_string(), sat);
        self.device_rack_state
            .node_param_values
            .insert("thd_coloration".to_string(), thd);
        self.device_rack_state
            .node_param_values
            .insert("output_trim_db".to_string(), trim);
        self.device_rack_state
            .node_param_values
            .insert("transformer_center_hz".to_string(), fc);
        self.device_rack_state
            .node_param_values
            .insert("transformer_bump_db".to_string(), bump);

        self.inspector_state
            .node_param_values
            .insert("drive_db".to_string(), drv);
        self.inspector_state
            .node_param_values
            .insert("transformer_saturation".to_string(), sat);
        self.inspector_state
            .node_param_values
            .insert("thd_coloration".to_string(), thd);
        self.inspector_state
            .node_param_values
            .insert("output_trim_db".to_string(), trim);
        self.inspector_state
            .node_param_values
            .insert("transformer_center_hz".to_string(), fc);
        self.inspector_state
            .node_param_values
            .insert("transformer_bump_db".to_string(), bump);

        if let Some(ref bus) = self.live_param_bus {
            let pid_drv = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_sat = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_thd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_trm = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_drv).is_some() {
                bus.set(pid_drv, drv);
            }
            if bus.get(pid_sat).is_some() {
                bus.set(pid_sat, sat);
            }
            if bus.get(pid_thd).is_some() {
                bus.set(pid_thd, thd);
            }
            if bus.get(pid_trm).is_some() {
                bus.set(pid_trm, trim);
            }
        }
    }

    pub fn open_biwa_sawari_hud(&mut self) {
        self.show_biwa_sawari_modal = true;
    }

    pub fn close_biwa_sawari_hud(&mut self) {
        self.show_biwa_sawari_modal = false;
    }

    pub fn is_biwa_sawari_hud_open(&self) -> bool {
        self.show_biwa_sawari_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_biwa_sawari_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_biwa_sawari_modal {
            return;
        }

        let mut is_open = self.show_biwa_sawari_modal;
        let mut close_modal = false;

        egui::Window::new("🪕 Japanese Satsuma Biwa Silk String & Sawari Buzzing Bridge HUD")
            .id(egui::Id::new("biwa_sawari_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Acoustic Physical Modeling Satsuma Biwa Silk String & Sawari Resonance (Milestones 18, 33 & 34)")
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
                self.biwa_sawari_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_biwa_sawari_modal = is_open;
        self.sync_biwa_sawari_hud_state();
    }

    pub fn sync_biwa_sawari_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let vel = self.biwa_sawari_view.bachi_plectrum_velocity;
        let gap = self.biwa_sawari_view.sawari_buzz_clearance;
        let bend = self.biwa_sawari_view.silk_string_tension_bend;
        let mul = self.biwa_sawari_view.mulberry_casing_resonance;
        let damp = self.biwa_sawari_view.fret_contact_damping;
        let slap = self.biwa_sawari_view.slap_soundboard_transient;

        self.device_rack_state
            .node_param_values
            .insert("bachi_plectrum_velocity".to_string(), vel);
        self.device_rack_state
            .node_param_values
            .insert("sawari_buzz_clearance".to_string(), gap);
        self.device_rack_state
            .node_param_values
            .insert("silk_string_tension_bend".to_string(), bend);
        self.device_rack_state
            .node_param_values
            .insert("mulberry_casing_resonance".to_string(), mul);
        self.device_rack_state
            .node_param_values
            .insert("fret_contact_damping".to_string(), damp);
        self.device_rack_state
            .node_param_values
            .insert("slap_soundboard_transient".to_string(), slap);

        self.inspector_state
            .node_param_values
            .insert("bachi_plectrum_velocity".to_string(), vel);
        self.inspector_state
            .node_param_values
            .insert("sawari_buzz_clearance".to_string(), gap);
        self.inspector_state
            .node_param_values
            .insert("silk_string_tension_bend".to_string(), bend);
        self.inspector_state
            .node_param_values
            .insert("mulberry_casing_resonance".to_string(), mul);
        self.inspector_state
            .node_param_values
            .insert("fret_contact_damping".to_string(), damp);
        self.inspector_state
            .node_param_values
            .insert("slap_soundboard_transient".to_string(), slap);

        if let Some(ref bus) = self.live_param_bus {
            let pid_vel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_gap = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_bnd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_mul = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_vel).is_some() {
                bus.set(pid_vel, vel);
            }
            if bus.get(pid_gap).is_some() {
                bus.set(pid_gap, gap);
            }
            if bus.get(pid_bnd).is_some() {
                bus.set(pid_bnd, bend);
            }
            if bus.get(pid_mul).is_some() {
                bus.set(pid_mul, mul);
            }
        }
    }

    pub fn open_schottky_wavefolder_hud(&mut self) {
        self.show_schottky_wavefolder_modal = true;
    }

    pub fn close_schottky_wavefolder_hud(&mut self) {
        self.show_schottky_wavefolder_modal = false;
    }

    pub fn is_schottky_wavefolder_hud_open(&self) -> bool {
        self.show_schottky_wavefolder_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_schottky_wavefolder_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_schottky_wavefolder_modal {
            return;
        }

        let mut is_open = self.show_schottky_wavefolder_modal;
        let mut close_modal = false;

        egui::Window::new("⚡ Discrete Schottky Diode Multi-Stage Wavefolder & Overdrive HUD")
            .id(egui::Id::new("schottky_wavefolder_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Analog Diode Conduction Thresholds, Asymmetry Bias & Multi-Stage Folding (Milestones 11, 33 & 34)")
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
                self.schottky_wavefolder_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_schottky_wavefolder_modal = is_open;
        self.sync_schottky_wavefolder_hud_state();
    }

    pub fn sync_schottky_wavefolder_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let drv = self.schottky_wavefolder_view.input_drive_gain;
        let bias = self.schottky_wavefolder_view.fold_symmetry_bias;
        let stg = self.schottky_wavefolder_view.folding_stages_count;
        let cap = self.schottky_wavefolder_view.miller_junction_capacitance;
        let knee = self.schottky_wavefolder_view.diode_saturation_softness;
        let trim = self.schottky_wavefolder_view.output_trim_makeup;

        self.device_rack_state
            .node_param_values
            .insert("input_drive_gain".to_string(), drv);
        self.device_rack_state
            .node_param_values
            .insert("fold_symmetry_bias".to_string(), bias);
        self.device_rack_state
            .node_param_values
            .insert("folding_stages_count".to_string(), stg);
        self.device_rack_state
            .node_param_values
            .insert("miller_junction_capacitance".to_string(), cap);
        self.device_rack_state
            .node_param_values
            .insert("diode_saturation_softness".to_string(), knee);
        self.device_rack_state
            .node_param_values
            .insert("output_trim_makeup".to_string(), trim);

        self.inspector_state
            .node_param_values
            .insert("input_drive_gain".to_string(), drv);
        self.inspector_state
            .node_param_values
            .insert("fold_symmetry_bias".to_string(), bias);
        self.inspector_state
            .node_param_values
            .insert("folding_stages_count".to_string(), stg);
        self.inspector_state
            .node_param_values
            .insert("miller_junction_capacitance".to_string(), cap);
        self.inspector_state
            .node_param_values
            .insert("diode_saturation_softness".to_string(), knee);
        self.inspector_state
            .node_param_values
            .insert("output_trim_makeup".to_string(), trim);

        if let Some(ref bus) = self.live_param_bus {
            let pid_drv = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_bias = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_stg = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_trm = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_drv).is_some() {
                bus.set(pid_drv, drv);
            }
            if bus.get(pid_bias).is_some() {
                bus.set(pid_bias, bias);
            }
            if bus.get(pid_stg).is_some() {
                bus.set(pid_stg, stg);
            }
            if bus.get(pid_trm).is_some() {
                bus.set(pid_trm, trim);
            }
        }
    }

    pub fn open_windchest_reservoir_hud(&mut self) {
        self.show_windchest_reservoir_modal = true;
    }

    pub fn close_windchest_reservoir_hud(&mut self) {
        self.show_windchest_reservoir_modal = false;
    }

    pub fn is_windchest_reservoir_hud_open(&self) -> bool {
        self.show_windchest_reservoir_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_windchest_reservoir_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_windchest_reservoir_modal {
            return;
        }

        let mut is_open = self.show_windchest_reservoir_modal;
        let mut close_modal = false;

        egui::Window::new("💨 Pipe Organ Windchest Aerodynamics & Dynamic Reservoir HUD")
            .id(egui::Id::new("windchest_reservoir_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Physical Modeling Windchest Aerodynamics, Bellows Compliance Sag & Pneumatic Tremulant (Milestones 24, 33 & 34)")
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
                self.windchest_reservoir_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_windchest_reservoir_modal = is_open;
        self.sync_windchest_reservoir_hud_state();
    }

    pub fn sync_windchest_reservoir_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let pres = self.windchest_reservoir_view.nominal_pressure_mmh2o;
        let sag = self.windchest_reservoir_view.sag_coefficient;
        let rec = self.windchest_reservoir_view.recovery_time_sec;
        let rate = self.windchest_reservoir_view.tremulant_rate_hz;
        let dpth = self.windchest_reservoir_view.tremulant_depth;
        let draw = self.windchest_reservoir_view.pipe_consumption_rate;

        self.device_rack_state
            .node_param_values
            .insert("nominal_pressure_mmh2o".to_string(), pres);
        self.device_rack_state
            .node_param_values
            .insert("sag_coefficient".to_string(), sag);
        self.device_rack_state
            .node_param_values
            .insert("recovery_time_sec".to_string(), rec);
        self.device_rack_state
            .node_param_values
            .insert("tremulant_rate_hz".to_string(), rate);
        self.device_rack_state
            .node_param_values
            .insert("tremulant_depth".to_string(), dpth);
        self.device_rack_state
            .node_param_values
            .insert("pipe_consumption_rate".to_string(), draw);

        self.inspector_state
            .node_param_values
            .insert("nominal_pressure_mmh2o".to_string(), pres);
        self.inspector_state
            .node_param_values
            .insert("sag_coefficient".to_string(), sag);
        self.inspector_state
            .node_param_values
            .insert("recovery_time_sec".to_string(), rec);
        self.inspector_state
            .node_param_values
            .insert("tremulant_rate_hz".to_string(), rate);
        self.inspector_state
            .node_param_values
            .insert("tremulant_depth".to_string(), dpth);
        self.inspector_state
            .node_param_values
            .insert("pipe_consumption_rate".to_string(), draw);

        if let Some(ref bus) = self.live_param_bus {
            let pid_pres = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_sag = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_rec = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_dpth = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_pres).is_some() {
                bus.set(pid_pres, pres);
            }
            if bus.get(pid_sag).is_some() {
                bus.set(pid_sag, sag);
            }
            if bus.get(pid_rec).is_some() {
                bus.set(pid_rec, rec);
            }
            if bus.get(pid_dpth).is_some() {
                bus.set(pid_dpth, dpth);
            }
        }
    }

    pub fn open_tape_stop_glitch_hud(&mut self) {
        self.show_tape_stop_glitch_modal = true;
    }

    pub fn close_tape_stop_glitch_hud(&mut self) {
        self.show_tape_stop_glitch_modal = false;
    }

    pub fn is_tape_stop_glitch_hud_open(&self) -> bool {
        self.show_tape_stop_glitch_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_tape_stop_glitch_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_tape_stop_glitch_modal {
            return;
        }

        let mut is_open = self.show_tape_stop_glitch_modal;
        let mut close_modal = false;

        egui::Window::new("🎛 Vinyl Turntable Inertial Motor Brake Tape Stop & Stutter HUD")
            .id(egui::Id::new("tape_stop_glitch_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Turntable Inertia Spin-Down, Stutter Chopper & Pitch Dive (Milestones 14, 33 & 34)")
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
                self.tape_stop_glitch_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_tape_stop_glitch_modal = is_open;
        self.sync_tape_stop_glitch_hud_state();
    }

    pub fn sync_tape_stop_glitch_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let brk = self.tape_stop_glitch_view.brake_duration_ms;
        let strt = self.tape_stop_glitch_view.start_duration_ms;
        let div = self.tape_stop_glitch_view.stutter_division;
        let pw = self.tape_stop_glitch_view.stutter_pulse_width;
        let crv = self.tape_stop_glitch_view.deceleration_curvature;
        let spd = self.tape_stop_glitch_view.current_speed_ratio;

        self.device_rack_state
            .node_param_values
            .insert("brake_duration_ms".to_string(), brk);
        self.device_rack_state
            .node_param_values
            .insert("start_duration_ms".to_string(), strt);
        self.device_rack_state
            .node_param_values
            .insert("stutter_division".to_string(), div);
        self.device_rack_state
            .node_param_values
            .insert("stutter_pulse_width".to_string(), pw);
        self.device_rack_state
            .node_param_values
            .insert("deceleration_curvature".to_string(), crv);
        self.device_rack_state
            .node_param_values
            .insert("current_speed_ratio".to_string(), spd);

        self.inspector_state
            .node_param_values
            .insert("brake_duration_ms".to_string(), brk);
        self.inspector_state
            .node_param_values
            .insert("start_duration_ms".to_string(), strt);
        self.inspector_state
            .node_param_values
            .insert("stutter_division".to_string(), div);
        self.inspector_state
            .node_param_values
            .insert("stutter_pulse_width".to_string(), pw);
        self.inspector_state
            .node_param_values
            .insert("deceleration_curvature".to_string(), crv);
        self.inspector_state
            .node_param_values
            .insert("current_speed_ratio".to_string(), spd);

        if let Some(ref bus) = self.live_param_bus {
            let pid_brk = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_strt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_div = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_spd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_brk).is_some() {
                bus.set(pid_brk, brk);
            }
            if bus.get(pid_strt).is_some() {
                bus.set(pid_strt, strt);
            }
            if bus.get(pid_div).is_some() {
                bus.set(pid_div, div);
            }
            if bus.get(pid_spd).is_some() {
                bus.set(pid_spd, spd);
            }
        }
    }

    pub fn open_quantum_bloch_sphere_hud(&mut self) {
        self.show_quantum_bloch_sphere_modal = true;
    }

    pub fn close_quantum_bloch_sphere_hud(&mut self) {
        self.show_quantum_bloch_sphere_modal = false;
    }

    pub fn is_quantum_bloch_sphere_hud_open(&self) -> bool {
        self.show_quantum_bloch_sphere_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_quantum_bloch_sphere_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_quantum_bloch_sphere_modal {
            return;
        }

        let mut is_open = self.show_quantum_bloch_sphere_modal;
        let mut close_modal = false;

        egui::Window::new("⚛ Quantum Bloch Sphere & State Tomography HUD")
            .id(egui::Id::new("quantum_bloch_sphere_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(660.0, 520.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Qubit Superposition Wavefunction, Density Matrix Tomography & Quantum Logic Gates (Milestones 33 & 34)")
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
                self.quantum_bloch_sphere_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_quantum_bloch_sphere_modal = is_open;
        self.sync_quantum_bloch_sphere_hud_state();
    }

    pub fn sync_quantum_bloch_sphere_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let alpha = self.quantum_bloch_sphere_view.alpha_prob;
        let phase = self.quantum_bloch_sphere_view.relative_phase_rad;
        let freq = self.quantum_bloch_sphere_view.frequency_hz;
        let decoh = self.quantum_bloch_sphere_view.decoherence_rate;
        let purity = self.quantum_bloch_sphere_view.state_purity;

        self.device_rack_state
            .node_param_values
            .insert("alpha_prob".to_string(), alpha);
        self.device_rack_state
            .node_param_values
            .insert("relative_phase_rad".to_string(), phase);
        self.device_rack_state
            .node_param_values
            .insert("frequency_hz".to_string(), freq);
        self.device_rack_state
            .node_param_values
            .insert("decoherence_rate".to_string(), decoh);
        self.device_rack_state
            .node_param_values
            .insert("state_purity".to_string(), purity);

        self.inspector_state
            .node_param_values
            .insert("alpha_prob".to_string(), alpha);
        self.inspector_state
            .node_param_values
            .insert("relative_phase_rad".to_string(), phase);
        self.inspector_state
            .node_param_values
            .insert("frequency_hz".to_string(), freq);
        self.inspector_state
            .node_param_values
            .insert("decoherence_rate".to_string(), decoh);
        self.inspector_state
            .node_param_values
            .insert("state_purity".to_string(), purity);

        if let Some(ref bus) = self.live_param_bus {
            let pid_alpha = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_phase = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_freq = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_decoh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_alpha).is_some() {
                bus.set(pid_alpha, alpha);
            }
            if bus.get(pid_phase).is_some() {
                bus.set(pid_phase, phase);
            }
            if bus.get(pid_freq).is_some() {
                bus.set(pid_freq, freq);
            }
            if bus.get(pid_decoh).is_some() {
                bus.set(pid_decoh, decoh);
            }
        }
    }

    pub fn open_chaotic_attractor_hud(&mut self) {
        self.show_chaotic_attractor_modal = true;
    }

    pub fn close_chaotic_attractor_hud(&mut self) {
        self.show_chaotic_attractor_modal = false;
    }

    pub fn is_chaotic_attractor_hud_open(&self) -> bool {
        self.show_chaotic_attractor_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_chaotic_attractor_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_chaotic_attractor_modal {
            return;
        }

        let mut is_open = self.show_chaotic_attractor_modal;
        let mut close_modal = false;

        egui::Window::new("🦋 Chaotic Fractal Attractor & Dynamic Systems Modulation HUD")
            .id(egui::Id::new("chaotic_attractor_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(660.0, 520.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Lorenz Atmospheric Butterfly, Rössler Spiral Band & Lyapunov Dynamics (Milestones 33 & 34)")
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
                self.chaotic_attractor_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_chaotic_attractor_modal = is_open;
        self.sync_chaotic_attractor_hud_state();
    }

    pub fn sync_chaotic_attractor_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let rho = self.chaotic_attractor_view.rayleigh_rho;
        let sigma = self.chaotic_attractor_view.prandtl_sigma;
        let beta = self.chaotic_attractor_view.geometric_beta;
        let dt = self.chaotic_attractor_view.time_step_dt;
        let lyap = self.chaotic_attractor_view.lyapunov_exponent;

        self.device_rack_state
            .node_param_values
            .insert("rayleigh_rho".to_string(), rho);
        self.device_rack_state
            .node_param_values
            .insert("prandtl_sigma".to_string(), sigma);
        self.device_rack_state
            .node_param_values
            .insert("geometric_beta".to_string(), beta);
        self.device_rack_state
            .node_param_values
            .insert("time_step_dt".to_string(), dt);
        self.device_rack_state
            .node_param_values
            .insert("lyapunov_exponent".to_string(), lyap);

        self.inspector_state
            .node_param_values
            .insert("rayleigh_rho".to_string(), rho);
        self.inspector_state
            .node_param_values
            .insert("prandtl_sigma".to_string(), sigma);
        self.inspector_state
            .node_param_values
            .insert("geometric_beta".to_string(), beta);
        self.inspector_state
            .node_param_values
            .insert("time_step_dt".to_string(), dt);
        self.inspector_state
            .node_param_values
            .insert("lyapunov_exponent".to_string(), lyap);

        if let Some(ref bus) = self.live_param_bus {
            let pid_rho = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_sigma = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_beta = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_dt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_rho).is_some() {
                bus.set(pid_rho, rho);
            }
            if bus.get(pid_sigma).is_some() {
                bus.set(pid_sigma, sigma);
            }
            if bus.get(pid_beta).is_some() {
                bus.set(pid_beta, beta);
            }
            if bus.get(pid_dt).is_some() {
                bus.set(pid_dt, dt);
            }
        }
    }

    pub fn open_spectrogram_art_hud(&mut self) {
        self.show_spectrogram_art_modal = true;
    }

    pub fn close_spectrogram_art_hud(&mut self) {
        self.show_spectrogram_art_modal = false;
    }

    pub fn is_spectrogram_art_hud_open(&self) -> bool {
        self.show_spectrogram_art_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_spectrogram_art_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_spectrogram_art_modal {
            return;
        }

        let mut is_open = self.show_spectrogram_art_modal;
        let mut close_modal = false;

        egui::Window::new("🎨 Visual Spectrogram Art & Sonification Engine HUD")
            .id(egui::Id::new("spectrogram_art_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(660.0, 520.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Visual Spectrogram Bitmap Sonification, Logarithmic Octaves & Additive Banks (Milestones 33 & 34)")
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
                self.spectrogram_art_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_spectrogram_art_modal = is_open;
        self.sync_spectrogram_art_hud_state();
    }

    pub fn sync_spectrogram_art_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let playhead = self.spectrogram_art_view.playhead_pos;
        let density = self.spectrogram_art_view.spectral_density as f32;
        let f_min = self.spectrogram_art_view.min_freq_hz;
        let f_max = self.spectrogram_art_view.max_freq_hz;
        let gain = self.spectrogram_art_view.gain_db;

        self.device_rack_state
            .node_param_values
            .insert("playhead_pos".to_string(), playhead);
        self.device_rack_state
            .node_param_values
            .insert("spectral_density".to_string(), density);
        self.device_rack_state
            .node_param_values
            .insert("min_freq_hz".to_string(), f_min);
        self.device_rack_state
            .node_param_values
            .insert("max_freq_hz".to_string(), f_max);
        self.device_rack_state
            .node_param_values
            .insert("gain_db".to_string(), gain);

        self.inspector_state
            .node_param_values
            .insert("playhead_pos".to_string(), playhead);
        self.inspector_state
            .node_param_values
            .insert("spectral_density".to_string(), density);
        self.inspector_state
            .node_param_values
            .insert("min_freq_hz".to_string(), f_min);
        self.inspector_state
            .node_param_values
            .insert("max_freq_hz".to_string(), f_max);
        self.inspector_state
            .node_param_values
            .insert("gain_db".to_string(), gain);

        if let Some(ref bus) = self.live_param_bus {
            let pid_playhead = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_density = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_fmin = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_fmax = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_playhead).is_some() {
                bus.set(pid_playhead, playhead);
            }
            if bus.get(pid_density).is_some() {
                bus.set(pid_density, density);
            }
            if bus.get(pid_fmin).is_some() {
                bus.set(pid_fmin, f_min);
            }
            if bus.get(pid_fmax).is_some() {
                bus.set(pid_fmax, f_max);
            }
        }
    }

    pub fn open_bci_eeg_decoder_hud(&mut self) {
        self.show_bci_eeg_decoder_modal = true;
    }

    pub fn close_bci_eeg_decoder_hud(&mut self) {
        self.show_bci_eeg_decoder_modal = false;
    }

    pub fn is_bci_eeg_decoder_hud_open(&self) -> bool {
        self.show_bci_eeg_decoder_modal
    }
}
