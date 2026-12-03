use super::*;

impl AwardWinningGuiView {
    pub fn open_woodwind_jet_hud(&mut self) {
        self.show_woodwind_jet_modal = true;
    }

    pub fn close_woodwind_jet_hud(&mut self) {
        self.show_woodwind_jet_modal = false;
    }

    pub fn is_woodwind_jet_hud_open(&self) -> bool {
        self.show_woodwind_jet_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_tonehole_matrix_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_tonehole_matrix_modal {
            return;
        }

        let mut is_open = self.show_tonehole_matrix_modal;
        let mut close_modal = false;

        egui::Window::new("🕳 Woodwind 6-Tonehole Acoustic Radiation Matrix & Standing Wave HUD")
            .id(egui::Id::new("tonehole_matrix_hud_modal"))
            .open(&mut is_open)
            .default_size([880.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Woodwind 6-Tonehole Radiation Impedance Spectrum, 3-Port Scattering & Standing Wave HUD")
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
                self.tonehole_matrix_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_tonehole_matrix_modal = is_open;
        self.sync_tonehole_matrix_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_tonehole_matrix_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let bore_len = self.tonehole_matrix_view.bore_length_m;
        let cutoff = self.tonehole_matrix_view.lattice_cutoff_hz;
        let fund = self.tonehole_matrix_view.fundamental_hz;
        let power = self.tonehole_matrix_view.radiated_power_mw;

        self.device_rack_state
            .node_param_values
            .insert("bore_length_m".to_string(), bore_len);
        self.device_rack_state
            .node_param_values
            .insert("lattice_cutoff_hz".to_string(), cutoff);
        self.device_rack_state
            .node_param_values
            .insert("fundamental_hz".to_string(), fund);
        self.device_rack_state
            .node_param_values
            .insert("radiated_power_mw".to_string(), power);

        self.inspector_state
            .node_param_values
            .insert("bore_length_m".to_string(), bore_len);
        self.inspector_state
            .node_param_values
            .insert("lattice_cutoff_hz".to_string(), cutoff);
        self.inspector_state
            .node_param_values
            .insert("fundamental_hz".to_string(), fund);
        self.inspector_state
            .node_param_values
            .insert("radiated_power_mw".to_string(), power);

        if let Some(ref bus) = self.live_param_bus {
            let pid_l = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_c = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_f = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_p = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_l).is_some() {
                bus.set(pid_l, bore_len);
            }
            if bus.get(pid_c).is_some() {
                bus.set(pid_c, cutoff);
            }
            if bus.get(pid_f).is_some() {
                bus.set(pid_f, fund);
            }
            if bus.get(pid_p).is_some() {
                bus.set(pid_p, power);
            }
        }
    }

    pub fn open_tonehole_matrix_hud(&mut self) {
        self.show_tonehole_matrix_modal = true;
    }

    pub fn close_tonehole_matrix_hud(&mut self) {
        self.show_tonehole_matrix_modal = false;
    }

    pub fn is_tonehole_matrix_hud_open(&self) -> bool {
        self.show_tonehole_matrix_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_plate_dispersion_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_plate_dispersion_modal {
            return;
        }

        let mut is_open = self.show_plate_dispersion_modal;
        let mut close_modal = false;

        egui::Window::new("🛸 Mechanical Plate Dispersion & APDN Reverb HUD")
            .id(egui::Id::new("plate_dispersion_hud_modal"))
            .open(&mut is_open)
            .default_size([880.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mechanical Plate Flexural Wave Dispersion, APDN Phase Delay & Damper Absorption HUD")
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
                self.plate_dispersion_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_plate_dispersion_modal = is_open;
        self.sync_plate_dispersion_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_plate_dispersion_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let disp = self.plate_dispersion_view.dispersion_factor;
        let damper = self.plate_dispersion_view.damper_position;
        let t60 = self.plate_dispersion_view.decay_t60_sec;
        let high_damp = self.plate_dispersion_view.high_damping;

        self.device_rack_state
            .node_param_values
            .insert("dispersion_factor".to_string(), disp);
        self.device_rack_state
            .node_param_values
            .insert("damper_position".to_string(), damper);
        self.device_rack_state
            .node_param_values
            .insert("decay_t60_sec".to_string(), t60);
        self.device_rack_state
            .node_param_values
            .insert("high_damping".to_string(), high_damp);

        self.inspector_state
            .node_param_values
            .insert("dispersion_factor".to_string(), disp);
        self.inspector_state
            .node_param_values
            .insert("damper_position".to_string(), damper);
        self.inspector_state
            .node_param_values
            .insert("decay_t60_sec".to_string(), t60);
        self.inspector_state
            .node_param_values
            .insert("high_damping".to_string(), high_damp);

        if let Some(ref bus) = self.live_param_bus {
            let pid_d = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_p = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_t = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_h = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_d).is_some() {
                bus.set(pid_d, disp);
            }
            if bus.get(pid_p).is_some() {
                bus.set(pid_p, damper);
            }
            if bus.get(pid_t).is_some() {
                bus.set(pid_t, t60);
            }
            if bus.get(pid_h).is_some() {
                bus.set(pid_h, high_damp);
            }
        }
    }

    pub fn open_plate_dispersion_hud(&mut self) {
        self.show_plate_dispersion_modal = true;
    }

    pub fn close_plate_dispersion_hud(&mut self) {
        self.show_plate_dispersion_modal = false;
    }

    pub fn is_plate_dispersion_hud_open(&self) -> bool {
        self.show_plate_dispersion_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_membrane_cavity_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_membrane_cavity_modal {
            return;
        }

        let mut is_open = self.show_membrane_cavity_modal;
        let mut close_modal = false;

        egui::Window::new("🥁 Membrane Cavity Phase & Drum Displacement HUD")
            .id(egui::Id::new("membrane_cavity_hud_modal"))
            .open(&mut is_open)
            .default_size([880.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("2D Bessel Membrane Vibration Modes, Air Cavity Backpressure & Strike Radial Position HUD")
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
                self.membrane_cavity_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_membrane_cavity_modal = is_open;
        self.sync_membrane_cavity_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_membrane_cavity_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let strike_r = self.membrane_cavity_view.radial_strike_pos;
        let strike_v = self.membrane_cavity_view.strike_velocity;
        let air = self.membrane_cavity_view.air_cavity_depth;
        let rim = self.membrane_cavity_view.rimshot_damping;

        self.device_rack_state
            .node_param_values
            .insert("radial_strike_pos".to_string(), strike_r);
        self.device_rack_state
            .node_param_values
            .insert("strike_velocity".to_string(), strike_v);
        self.device_rack_state
            .node_param_values
            .insert("air_cavity_depth".to_string(), air);
        self.device_rack_state
            .node_param_values
            .insert("rimshot_damping".to_string(), rim);

        self.inspector_state
            .node_param_values
            .insert("radial_strike_pos".to_string(), strike_r);
        self.inspector_state
            .node_param_values
            .insert("strike_velocity".to_string(), strike_v);
        self.inspector_state
            .node_param_values
            .insert("air_cavity_depth".to_string(), air);
        self.inspector_state
            .node_param_values
            .insert("rimshot_damping".to_string(), rim);

        if let Some(ref bus) = self.live_param_bus {
            let pid_r = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_v = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_a = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_m = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_r).is_some() {
                bus.set(pid_r, strike_r);
            }
            if bus.get(pid_v).is_some() {
                bus.set(pid_v, strike_v);
            }
            if bus.get(pid_a).is_some() {
                bus.set(pid_a, air);
            }
            if bus.get(pid_m).is_some() {
                bus.set(pid_m, rim);
            }
        }
    }

    pub fn open_membrane_cavity_hud(&mut self) {
        self.show_membrane_cavity_modal = true;
    }

    pub fn close_membrane_cavity_hud(&mut self) {
        self.show_membrane_cavity_modal = false;
    }

    pub fn is_membrane_cavity_hud_open(&self) -> bool {
        self.show_membrane_cavity_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_embouchure_angle_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_embouchure_angle_modal {
            return;
        }

        let mut is_open = self.show_embouchure_angle_modal;
        let mut close_modal = false;

        egui::Window::new("🎋 Shakuhachi Embouchure & Meri/Kari Radiation HUD")
            .id(egui::Id::new("embouchure_angle_hud_modal"))
            .open(&mut is_open)
            .default_size([880.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Utaguchi Blowing Edge Angle, Bernoulli Jet Velocity, Meri/Kari Head Tilt & 8-Harmonic Radiation HUD")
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
                self.embouchure_angle_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_embouchure_angle_modal = is_open;
        self.sync_embouchure_angle_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_embouchure_angle_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let angle = self.embouchure_angle_view.embouchure_angle_deg;
        let press = self.embouchure_angle_view.blowing_pressure_pa;
        let jet_v = self.embouchure_angle_view.jet_velocity_mps;
        let meri = self.embouchure_angle_view.meri_kari_cents;

        self.device_rack_state
            .node_param_values
            .insert("embouchure_angle_deg".to_string(), angle);
        self.device_rack_state
            .node_param_values
            .insert("blowing_pressure_pa".to_string(), press);
        self.device_rack_state
            .node_param_values
            .insert("jet_velocity_mps".to_string(), jet_v);
        self.device_rack_state
            .node_param_values
            .insert("meri_kari_cents".to_string(), meri);

        self.inspector_state
            .node_param_values
            .insert("embouchure_angle_deg".to_string(), angle);
        self.inspector_state
            .node_param_values
            .insert("blowing_pressure_pa".to_string(), press);
        self.inspector_state
            .node_param_values
            .insert("jet_velocity_mps".to_string(), jet_v);
        self.inspector_state
            .node_param_values
            .insert("meri_kari_cents".to_string(), meri);

        if let Some(ref bus) = self.live_param_bus {
            let pid_ang = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_prs = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_vel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_mer = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_ang).is_some() {
                bus.set(pid_ang, angle);
            }
            if bus.get(pid_prs).is_some() {
                bus.set(pid_prs, press);
            }
            if bus.get(pid_vel).is_some() {
                bus.set(pid_vel, jet_v);
            }
            if bus.get(pid_mer).is_some() {
                bus.set(pid_mer, meri);
            }
        }
    }

    pub fn open_embouchure_angle_hud(&mut self) {
        self.show_embouchure_angle_modal = true;
    }

    pub fn close_embouchure_angle_hud(&mut self) {
        self.show_embouchure_angle_modal = false;
    }

    pub fn is_embouchure_angle_hud_open(&self) -> bool {
        self.show_embouchure_angle_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_friction_orbit_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_friction_orbit_modal {
            return;
        }

        let mut is_open = self.show_friction_orbit_modal;
        let mut close_modal = false;

        egui::Window::new("🎻 Bowed String Stick-Slip Friction & Orbit HUD")
            .id(egui::Id::new("friction_orbit_hud_modal"))
            .open(&mut is_open)
            .default_size([880.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Non-Linear Stick-Slip Friction Characteristic, Helmholtz Limit Cycle Orbit & Rosin Hysteresis HUD")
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
                self.friction_orbit_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_friction_orbit_modal = is_open;
        self.sync_friction_orbit_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_friction_orbit_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let bow_v = self.friction_orbit_view.bow_velocity_mps;
        let bow_f = self.friction_orbit_view.bow_force_n;
        let adhesion = self.friction_orbit_view.rosin_adhesion_pct;
        let score = self.friction_orbit_view.helmholtz_coherence_score;

        self.device_rack_state
            .node_param_values
            .insert("bow_velocity_mps".to_string(), bow_v);
        self.device_rack_state
            .node_param_values
            .insert("bow_force_n".to_string(), bow_f);
        self.device_rack_state
            .node_param_values
            .insert("rosin_adhesion_pct".to_string(), adhesion);
        self.device_rack_state
            .node_param_values
            .insert("helmholtz_coherence_score".to_string(), score);

        self.inspector_state
            .node_param_values
            .insert("bow_velocity_mps".to_string(), bow_v);
        self.inspector_state
            .node_param_values
            .insert("bow_force_n".to_string(), bow_f);
        self.inspector_state
            .node_param_values
            .insert("rosin_adhesion_pct".to_string(), adhesion);
        self.inspector_state
            .node_param_values
            .insert("helmholtz_coherence_score".to_string(), score);

        if let Some(ref bus) = self.live_param_bus {
            let pid_v = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_f = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_a = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_s = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_v).is_some() {
                bus.set(pid_v, bow_v);
            }
            if bus.get(pid_f).is_some() {
                bus.set(pid_f, bow_f);
            }
            if bus.get(pid_a).is_some() {
                bus.set(pid_a, adhesion);
            }
            if bus.get(pid_s).is_some() {
                bus.set(pid_s, score);
            }
        }
    }

    pub fn open_friction_orbit_hud(&mut self) {
        self.show_friction_orbit_modal = true;
    }

    pub fn close_friction_orbit_hud(&mut self) {
        self.show_friction_orbit_modal = false;
    }

    pub fn is_friction_orbit_hud_open(&self) -> bool {
        self.show_friction_orbit_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_rank_voicing_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_rank_voicing_modal {
            return;
        }

        let mut is_open = self.show_rank_voicing_modal;
        let mut close_modal = false;

        egui::Window::new("⛪ Physical Modeling Pipe Organ Rank Voicing & Flue Cutup HUD")
            .id(egui::Id::new("rank_voicing_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Pipe Organ Rank Voicing, Flue Mouth Cutup Ratio, Toe Hole Regulation & 8-Rank Acoustic Radiation HUD")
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
                self.rank_voicing_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_rank_voicing_modal = is_open;
        self.sync_rank_voicing_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_rank_voicing_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let cutup = self.rank_voicing_view.cutup_ratio;
        let toe = self.rank_voicing_view.toe_hole_aperture;
        let lang = self.rank_voicing_view.languid_height_mm;
        let press = self.rank_voicing_view.wind_pressure_mmh2o;

        self.device_rack_state
            .node_param_values
            .insert("cutup_ratio".to_string(), cutup);
        self.device_rack_state
            .node_param_values
            .insert("toe_hole_aperture".to_string(), toe);
        self.device_rack_state
            .node_param_values
            .insert("languid_height_mm".to_string(), lang);
        self.device_rack_state
            .node_param_values
            .insert("wind_pressure_mmh2o".to_string(), press);

        self.inspector_state
            .node_param_values
            .insert("cutup_ratio".to_string(), cutup);
        self.inspector_state
            .node_param_values
            .insert("toe_hole_aperture".to_string(), toe);
        self.inspector_state
            .node_param_values
            .insert("languid_height_mm".to_string(), lang);
        self.inspector_state
            .node_param_values
            .insert("wind_pressure_mmh2o".to_string(), press);

        if let Some(ref bus) = self.live_param_bus {
            let pid_cut = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_toe = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_lan = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_prs = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_cut).is_some() {
                bus.set(pid_cut, cutup);
            }
            if bus.get(pid_toe).is_some() {
                bus.set(pid_toe, toe);
            }
            if bus.get(pid_lan).is_some() {
                bus.set(pid_lan, lang);
            }
            if bus.get(pid_prs).is_some() {
                bus.set(pid_prs, press);
            }
        }
    }

    pub fn open_rank_voicing_hud(&mut self) {
        self.show_rank_voicing_modal = true;
    }

    pub fn close_rank_voicing_hud(&mut self) {
        self.show_rank_voicing_modal = false;
    }

    pub fn is_rank_voicing_hud_open(&self) -> bool {
        self.show_rank_voicing_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_tine_resonator_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_tine_resonator_modal {
            return;
        }

        let mut is_open = self.show_tine_resonator_modal;
        let mut close_modal = false;

        egui::Window::new("🎹 Electromechanical Tine Resonator & Stereo Tremolo Phase HUD")
            .id(egui::Id::new("tine_resonator_hud_modal"))
            .open(&mut is_open)
            .default_size([900.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Tine Cantilever Beam Deflection, Tonebar Energy Transfer & Stereo Optical Tremolo Lissajous Orbit HUD")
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
                self.tine_resonator_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_tine_resonator_modal = is_open;
        self.sync_tine_resonator_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_tine_resonator_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let coupling = self.tine_resonator_view.tonebar_coupling;
        let stiff = self.tine_resonator_view.beam_stiffness;
        let trem_rate = self.tine_resonator_view.tremolo_rate_hz;
        let trem_depth = self.tine_resonator_view.tremolo_depth;

        self.device_rack_state
            .node_param_values
            .insert("tonebar_coupling".to_string(), coupling);
        self.device_rack_state
            .node_param_values
            .insert("beam_stiffness".to_string(), stiff);
        self.device_rack_state
            .node_param_values
            .insert("tremolo_rate_hz".to_string(), trem_rate);
        self.device_rack_state
            .node_param_values
            .insert("tremolo_depth".to_string(), trem_depth);

        self.inspector_state
            .node_param_values
            .insert("tonebar_coupling".to_string(), coupling);
        self.inspector_state
            .node_param_values
            .insert("beam_stiffness".to_string(), stiff);
        self.inspector_state
            .node_param_values
            .insert("tremolo_rate_hz".to_string(), trem_rate);
        self.inspector_state
            .node_param_values
            .insert("tremolo_depth".to_string(), trem_depth);

        if let Some(ref bus) = self.live_param_bus {
            let pid_cpl = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_stf = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_rat = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_dpt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_cpl).is_some() {
                bus.set(pid_cpl, coupling);
            }
            if bus.get(pid_stf).is_some() {
                bus.set(pid_stf, stiff);
            }
            if bus.get(pid_rat).is_some() {
                bus.set(pid_rat, trem_rate);
            }
            if bus.get(pid_dpt).is_some() {
                bus.set(pid_dpt, trem_depth);
            }
        }
    }

    pub fn open_tine_resonator_hud(&mut self) {
        self.show_tine_resonator_modal = true;
    }

    pub fn close_tine_resonator_hud(&mut self) {
        self.show_tine_resonator_modal = false;
    }

    pub fn is_tine_resonator_hud_open(&self) -> bool {
        self.show_tine_resonator_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_spring_reverb_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_spring_reverb_modal {
            return;
        }

        let mut is_open = self.show_spring_reverb_modal;
        let mut close_modal = false;

        egui::Window::new("🌀 Physical Modeling Spring Reverb Tank & Dispersion HUD")
            .id(egui::Id::new("spring_reverb_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Electromechanical Helical Spring Coil Transmission Lines, Boing Chirp Dispersion & Pluck Excitation HUD")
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
                self.spring_reverb_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_spring_reverb_modal = is_open;
        self.sync_spring_reverb_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_spring_reverb_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let tension = self.spring_reverb_view.tension_pct;
        let chirp = self.spring_reverb_view.dispersion_chirp_pct;
        let decay = self.spring_reverb_view.decay_seconds;
        let drive = self.spring_reverb_view.drive_saturation_db;

        self.device_rack_state
            .node_param_values
            .insert("tension_pct".to_string(), tension);
        self.device_rack_state
            .node_param_values
            .insert("dispersion_chirp_pct".to_string(), chirp);
        self.device_rack_state
            .node_param_values
            .insert("decay_seconds".to_string(), decay);
        self.device_rack_state
            .node_param_values
            .insert("drive_saturation_db".to_string(), drive);

        self.inspector_state
            .node_param_values
            .insert("tension_pct".to_string(), tension);
        self.inspector_state
            .node_param_values
            .insert("dispersion_chirp_pct".to_string(), chirp);
        self.inspector_state
            .node_param_values
            .insert("decay_seconds".to_string(), decay);
        self.inspector_state
            .node_param_values
            .insert("drive_saturation_db".to_string(), drive);

        if let Some(ref bus) = self.live_param_bus {
            let pid_tns = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_chp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dcy = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_drv = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_tns).is_some() {
                bus.set(pid_tns, tension);
            }
            if bus.get(pid_chp).is_some() {
                bus.set(pid_chp, chirp);
            }
            if bus.get(pid_dcy).is_some() {
                bus.set(pid_dcy, decay);
            }
            if bus.get(pid_drv).is_some() {
                bus.set(pid_drv, drive);
            }
        }
    }

    pub fn open_spring_reverb_hud(&mut self) {
        self.show_spring_reverb_modal = true;
    }

    pub fn close_spring_reverb_hud(&mut self) {
        self.show_spring_reverb_modal = false;
    }

    pub fn is_spring_reverb_hud_open(&self) -> bool {
        self.show_spring_reverb_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_comb_resonator_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_comb_resonator_modal {
            return;
        }

        let mut is_open = self.show_comb_resonator_modal;
        let mut close_modal = false;

        egui::Window::new("🪮 Spectral Comb Resonator & Harmonic Matrix HUD")
            .id(egui::Id::new("comb_resonator_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Dynamic Spectral Resonant Feedback Comb Teeth Transfer Curve, Harmonic Matrix & Quadrature Spread HUD")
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
                self.comb_resonator_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_comb_resonator_modal = is_open;
        self.sync_comb_resonator_hud_state();
    }
}
