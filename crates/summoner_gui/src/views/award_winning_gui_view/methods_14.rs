use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_spring_lattice_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let drive = self.spring_lattice_view.drive_force;
        let nonlin = self.spring_lattice_view.spring_nonlinearity;
        let tension = self.spring_lattice_view.boundary_tension;
        let stiffness = self.spring_lattice_view.linear_stiffness;
        let fund = self.spring_lattice_view.fundamental_hz;
        let peak = self.spring_lattice_view.peak_displacement_mm;

        self.device_rack_state
            .node_param_values
            .insert("drive_force".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("spring_nonlinearity".to_string(), nonlin);
        self.device_rack_state
            .node_param_values
            .insert("boundary_tension".to_string(), tension);
        self.device_rack_state
            .node_param_values
            .insert("linear_stiffness".to_string(), stiffness);
        self.device_rack_state
            .node_param_values
            .insert("fundamental_hz".to_string(), fund);
        self.device_rack_state
            .node_param_values
            .insert("peak_displacement_mm".to_string(), peak);

        self.inspector_state
            .node_param_values
            .insert("drive_force".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("spring_nonlinearity".to_string(), nonlin);
        self.inspector_state
            .node_param_values
            .insert("boundary_tension".to_string(), tension);
        self.inspector_state
            .node_param_values
            .insert("linear_stiffness".to_string(), stiffness);
        self.inspector_state
            .node_param_values
            .insert("fundamental_hz".to_string(), fund);
        self.inspector_state
            .node_param_values
            .insert("peak_displacement_mm".to_string(), peak);

        if let Some(ref bus) = self.live_param_bus {
            let pid_dr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_nl = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_tn = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_st = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_fn = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_pk = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_dr).is_some() {
                bus.set(pid_dr, drive);
            }
            if bus.get(pid_nl).is_some() {
                bus.set(pid_nl, nonlin);
            }
            if bus.get(pid_tn).is_some() {
                bus.set(pid_tn, tension);
            }
            if bus.get(pid_st).is_some() {
                bus.set(pid_st, stiffness);
            }
            if bus.get(pid_fn).is_some() {
                bus.set(pid_fn, fund);
            }
            if bus.get(pid_pk).is_some() {
                bus.set(pid_pk, peak);
            }
        }
    }

    pub fn open_spring_lattice_hud(&mut self) {
        self.show_spring_lattice_modal = true;
    }

    pub fn close_spring_lattice_hud(&mut self) {
        self.show_spring_lattice_modal = false;
    }

    pub fn is_spring_lattice_hud_open(&self) -> bool {
        self.show_spring_lattice_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_waveguide_mesh_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_waveguide_mesh_modal {
            return;
        }

        let mut is_open = self.show_waveguide_mesh_modal;
        let mut close_modal = false;

        egui::Window::new("🌐 2D Physical Waveguide Resonator Mesh HUD")
            .id(egui::Id::new("waveguide_mesh_hud_modal"))
            .open(&mut is_open)
            .default_size([840.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("2D Triangular/Rectilinear Digital Waveguide Mesh Scattering Lattice & Boundary HUD")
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
                self.waveguide_mesh_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_waveguide_mesh_modal = is_open;
        self.sync_waveguide_mesh_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_waveguide_mesh_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let strike_x = self.waveguide_mesh_view.strike_puck_pos.0;
        let strike_y = self.waveguide_mesh_view.strike_puck_pos.1;
        let elevation = self.waveguide_mesh_view.view_elevation_deg;
        let azimuth = self.waveguide_mesh_view.view_azimuth_deg;
        let density = self.waveguide_mesh_view.wireframe_density as f32;
        let energy = self.waveguide_mesh_view.mesh.calculate_total_energy();

        self.device_rack_state
            .node_param_values
            .insert("strike_pos_x".to_string(), strike_x);
        self.device_rack_state
            .node_param_values
            .insert("strike_pos_y".to_string(), strike_y);
        self.device_rack_state
            .node_param_values
            .insert("view_elevation".to_string(), elevation);
        self.device_rack_state
            .node_param_values
            .insert("view_azimuth".to_string(), azimuth);
        self.device_rack_state
            .node_param_values
            .insert("wireframe_density".to_string(), density);
        self.device_rack_state
            .node_param_values
            .insert("total_energy".to_string(), energy);

        self.inspector_state
            .node_param_values
            .insert("strike_pos_x".to_string(), strike_x);
        self.inspector_state
            .node_param_values
            .insert("strike_pos_y".to_string(), strike_y);
        self.inspector_state
            .node_param_values
            .insert("view_elevation".to_string(), elevation);
        self.inspector_state
            .node_param_values
            .insert("view_azimuth".to_string(), azimuth);
        self.inspector_state
            .node_param_values
            .insert("wireframe_density".to_string(), density);
        self.inspector_state
            .node_param_values
            .insert("total_energy".to_string(), energy);

        if let Some(ref bus) = self.live_param_bus {
            let pid_x = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_y = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_el = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_az = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_dn = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_en = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_x).is_some() {
                bus.set(pid_x, strike_x);
            }
            if bus.get(pid_y).is_some() {
                bus.set(pid_y, strike_y);
            }
            if bus.get(pid_el).is_some() {
                bus.set(pid_el, elevation);
            }
            if bus.get(pid_az).is_some() {
                bus.set(pid_az, azimuth);
            }
            if bus.get(pid_dn).is_some() {
                bus.set(pid_dn, density);
            }
            if bus.get(pid_en).is_some() {
                bus.set(pid_en, energy);
            }
        }
    }

    pub fn open_waveguide_mesh_hud(&mut self) {
        self.show_waveguide_mesh_modal = true;
    }

    pub fn close_waveguide_mesh_hud(&mut self) {
        self.show_waveguide_mesh_modal = false;
    }

    pub fn is_waveguide_mesh_hud_open(&self) -> bool {
        self.show_waveguide_mesh_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_plucked_string_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_plucked_string_modal {
            return;
        }

        let mut is_open = self.show_plucked_string_modal;
        let mut close_modal = false;

        egui::Window::new("🎸 Karplus-Strong Plucked & Struck Waveguide String HUD")
            .id(egui::Id::new("plucked_string_hud_modal"))
            .open(&mut is_open)
            .default_size([860.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Hammer/Plectrum Non-Linear Contact Force, Triangular String Deflection & Dual Polarization HUD")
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
                self.plucked_string_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_plucked_string_modal = is_open;
        self.sync_plucked_string_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_plucked_string_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let beta = self.plucked_string_view.pluck_position_beta;
        let vel = self.plucked_string_view.strike_velocity;
        let stiff = self.plucked_string_view.string_stiffness;
        let hardness = self.plucked_string_view.hammer_hardness;
        let palm = self.plucked_string_view.palm_mute_damping;
        let coupling = self.plucked_string_view.polarization_coupling;
        let force = self.plucked_string_view.peak_contact_force_n;
        let dur = self.plucked_string_view.contact_duration_ms;

        self.device_rack_state
            .node_param_values
            .insert("pluck_position_beta".to_string(), beta);
        self.device_rack_state
            .node_param_values
            .insert("strike_velocity".to_string(), vel);
        self.device_rack_state
            .node_param_values
            .insert("string_stiffness".to_string(), stiff);
        self.device_rack_state
            .node_param_values
            .insert("hammer_hardness".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("palm_mute_damping".to_string(), palm);
        self.device_rack_state
            .node_param_values
            .insert("polarization_coupling".to_string(), coupling);
        self.device_rack_state
            .node_param_values
            .insert("peak_contact_force_n".to_string(), force);
        self.device_rack_state
            .node_param_values
            .insert("contact_duration_ms".to_string(), dur);

        self.inspector_state
            .node_param_values
            .insert("pluck_position_beta".to_string(), beta);
        self.inspector_state
            .node_param_values
            .insert("strike_velocity".to_string(), vel);
        self.inspector_state
            .node_param_values
            .insert("string_stiffness".to_string(), stiff);
        self.inspector_state
            .node_param_values
            .insert("hammer_hardness".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("palm_mute_damping".to_string(), palm);
        self.inspector_state
            .node_param_values
            .insert("polarization_coupling".to_string(), coupling);
        self.inspector_state
            .node_param_values
            .insert("peak_contact_force_n".to_string(), force);
        self.inspector_state
            .node_param_values
            .insert("contact_duration_ms".to_string(), dur);

        if let Some(ref bus) = self.live_param_bus {
            let pid_beta = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_vel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_st = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_hd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_pl = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_cp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );
            let pid_fc = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 6,
            );
            let pid_dr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 7,
            );

            if bus.get(pid_beta).is_some() {
                bus.set(pid_beta, beta);
            }
            if bus.get(pid_vel).is_some() {
                bus.set(pid_vel, vel);
            }
            if bus.get(pid_st).is_some() {
                bus.set(pid_st, stiff);
            }
            if bus.get(pid_hd).is_some() {
                bus.set(pid_hd, hardness);
            }
            if bus.get(pid_pl).is_some() {
                bus.set(pid_pl, palm);
            }
            if bus.get(pid_cp).is_some() {
                bus.set(pid_cp, coupling);
            }
            if bus.get(pid_fc).is_some() {
                bus.set(pid_fc, force);
            }
            if bus.get(pid_dr).is_some() {
                bus.set(pid_dr, dur);
            }
        }
    }

    pub fn open_plucked_string_hud(&mut self) {
        self.show_plucked_string_modal = true;
    }

    pub fn close_plucked_string_hud(&mut self) {
        self.show_plucked_string_modal = false;
    }

    pub fn is_plucked_string_hud_open(&self) -> bool {
        self.show_plucked_string_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_bellows_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_bellows_modal {
            return;
        }

        let mut is_open = self.show_bellows_modal;
        let mut close_modal = false;

        egui::Window::new("🪗 Pneumatic Bellows Dynamics & Free-Reed Articulation HUD")
            .id(egui::Id::new("bellows_hud_modal"))
            .open(&mut is_open)
            .default_size([860.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Bellows Compression Dynamics [-1200..+1200 Pa], Airflow Push/Pull & Pallet Valve Velocity HUD")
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
                self.bellows_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_bellows_modal = is_open;
        self.sync_bellows_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_bellows_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let pres = self.bellows_view.bellows_pressure_pa;
        let vel = self.bellows_view.valve_velocity;
        let cass = self.bellows_view.cassotto_aperture;
        let mus = self.bellows_view.musette_detune_cents;
        let stiff = self.bellows_view.reed_stiffness;

        self.device_rack_state
            .node_param_values
            .insert("bellows_pressure_pa".to_string(), pres);
        self.device_rack_state
            .node_param_values
            .insert("valve_velocity".to_string(), vel);
        self.device_rack_state
            .node_param_values
            .insert("cassotto_aperture".to_string(), cass);
        self.device_rack_state
            .node_param_values
            .insert("musette_detune_cents".to_string(), mus);
        self.device_rack_state
            .node_param_values
            .insert("reed_stiffness".to_string(), stiff);

        self.inspector_state
            .node_param_values
            .insert("bellows_pressure_pa".to_string(), pres);
        self.inspector_state
            .node_param_values
            .insert("valve_velocity".to_string(), vel);
        self.inspector_state
            .node_param_values
            .insert("cassotto_aperture".to_string(), cass);
        self.inspector_state
            .node_param_values
            .insert("musette_detune_cents".to_string(), mus);
        self.inspector_state
            .node_param_values
            .insert("reed_stiffness".to_string(), stiff);

        if let Some(ref bus) = self.live_param_bus {
            let pid_pres = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_vel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_cass = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_mus = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_st = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );

            if bus.get(pid_pres).is_some() {
                bus.set(pid_pres, pres);
            }
            if bus.get(pid_vel).is_some() {
                bus.set(pid_vel, vel);
            }
            if bus.get(pid_cass).is_some() {
                bus.set(pid_cass, cass);
            }
            if bus.get(pid_mus).is_some() {
                bus.set(pid_mus, mus);
            }
            if bus.get(pid_st).is_some() {
                bus.set(pid_st, stiff);
            }
        }
    }

    pub fn open_bellows_hud(&mut self) {
        self.show_bellows_modal = true;
    }

    pub fn close_bellows_hud(&mut self) {
        self.show_bellows_modal = false;
    }

    pub fn is_bellows_hud_open(&self) -> bool {
        self.show_bellows_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_jawari_bridge_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_jawari_bridge_modal {
            return;
        }

        let mut is_open = self.show_jawari_bridge_modal;
        let mut close_modal = false;

        egui::Window::new("🪕 Sitar Curved Jawari Bridge & Tarab Sympathetic Resonator HUD")
            .id(egui::Id::new("jawari_bridge_hud_modal"))
            .open(&mut is_open)
            .default_size([860.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Curved Jawari Obstacle Boundary, Jiva Cotton Thread Grazing & 13-String Tarab Spectrum HUD")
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
                self.jawari_bridge_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_jawari_bridge_modal = is_open;
        self.sync_jawari_bridge_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_jawari_bridge_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let gap = self.jawari_bridge_view.clearance_gap_mm;
        let jiva = self.jawari_bridge_view.jiva_thread_pos;
        let curv = self.jawari_bridge_view.curvature_c;
        let bleed = self.jawari_bridge_view.tarab_bleed;

        self.device_rack_state
            .node_param_values
            .insert("clearance_gap_mm".to_string(), gap);
        self.device_rack_state
            .node_param_values
            .insert("jiva_thread_pos".to_string(), jiva);
        self.device_rack_state
            .node_param_values
            .insert("curvature_c".to_string(), curv);
        self.device_rack_state
            .node_param_values
            .insert("tarab_bleed".to_string(), bleed);

        self.inspector_state
            .node_param_values
            .insert("clearance_gap_mm".to_string(), gap);
        self.inspector_state
            .node_param_values
            .insert("jiva_thread_pos".to_string(), jiva);
        self.inspector_state
            .node_param_values
            .insert("curvature_c".to_string(), curv);
        self.inspector_state
            .node_param_values
            .insert("tarab_bleed".to_string(), bleed);

        if let Some(ref bus) = self.live_param_bus {
            let pid_gap = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_jiva = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_curv = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_bleed = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_gap).is_some() {
                bus.set(pid_gap, gap);
            }
            if bus.get(pid_jiva).is_some() {
                bus.set(pid_jiva, jiva);
            }
            if bus.get(pid_curv).is_some() {
                bus.set(pid_curv, curv);
            }
            if bus.get(pid_bleed).is_some() {
                bus.set(pid_bleed, bleed);
            }
        }
    }

    pub fn open_jawari_bridge_hud(&mut self) {
        self.show_jawari_bridge_modal = true;
    }

    pub fn close_jawari_bridge_hud(&mut self) {
        self.show_jawari_bridge_modal = false;
    }

    pub fn is_jawari_bridge_hud_open(&self) -> bool {
        self.show_jawari_bridge_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_soundboard_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_soundboard_modal {
            return;
        }

        let mut is_open = self.show_soundboard_modal;
        let mut close_modal = false;

        egui::Window::new("🪵 Spruce Soundboard & Bridge Wave Scattering HUD")
            .id(egui::Id::new("soundboard_bridge_hud_modal"))
            .open(&mut is_open)
            .default_size([880.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Spruce Soundboard Modal Vibration Heatmap, Maple Bridge Impedance & Decay Scaling HUD")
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
                self.soundboard_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_soundboard_modal = is_open;
        self.sync_soundboard_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_soundboard_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let bleed = self.soundboard_view.bridge_bleed;
        let decay = self.soundboard_view.soundboard_decay_scale;
        let imp = self.soundboard_view.bridge_impedance;
        let b = self.soundboard_view.inharmonicity_b;

        self.device_rack_state
            .node_param_values
            .insert("bridge_bleed".to_string(), bleed);
        self.device_rack_state
            .node_param_values
            .insert("soundboard_decay_scale".to_string(), decay);
        self.device_rack_state
            .node_param_values
            .insert("bridge_impedance".to_string(), imp);
        self.device_rack_state
            .node_param_values
            .insert("inharmonicity_b".to_string(), b);

        self.inspector_state
            .node_param_values
            .insert("bridge_bleed".to_string(), bleed);
        self.inspector_state
            .node_param_values
            .insert("soundboard_decay_scale".to_string(), decay);
        self.inspector_state
            .node_param_values
            .insert("bridge_impedance".to_string(), imp);
        self.inspector_state
            .node_param_values
            .insert("inharmonicity_b".to_string(), b);

        if let Some(ref bus) = self.live_param_bus {
            let pid_bleed = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_decay = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_imp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_b = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_bleed).is_some() {
                bus.set(pid_bleed, bleed);
            }
            if bus.get(pid_decay).is_some() {
                bus.set(pid_decay, decay);
            }
            if bus.get(pid_imp).is_some() {
                bus.set(pid_imp, imp);
            }
            if bus.get(pid_b).is_some() {
                bus.set(pid_b, b);
            }
        }
    }

    pub fn open_soundboard_hud(&mut self) {
        self.show_soundboard_modal = true;
    }

    pub fn close_soundboard_hud(&mut self) {
        self.show_soundboard_modal = false;
    }

    pub fn is_soundboard_hud_open(&self) -> bool {
        self.show_soundboard_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_sympathetic_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_sympathetic_modal {
            return;
        }

        let mut is_open = self.show_sympathetic_modal;
        let mut close_modal = false;

        egui::Window::new("✨ Plucked String Sympathetic Resonance Coupling HUD")
            .id(egui::Id::new("sympathetic_coupling_hud_modal"))
            .open(&mut is_open)
            .default_size([880.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Multi-String Sympathetic Energy Transfer Matrix (Cij) & Acoustic Excitation HUD")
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
                self.sympathetic_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_sympathetic_modal = is_open;
        self.sync_sympathetic_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_sympathetic_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let strength = self.sympathetic_view.coupling_strength;
        let loss = self.sympathetic_view.bridge_loss;
        let z = self.sympathetic_view.bridge_impedance_z;
        let rad = self.sympathetic_view.total_radiated_energy;

        self.device_rack_state
            .node_param_values
            .insert("coupling_strength".to_string(), strength);
        self.device_rack_state
            .node_param_values
            .insert("bridge_loss".to_string(), loss);
        self.device_rack_state
            .node_param_values
            .insert("bridge_impedance_z".to_string(), z);
        self.device_rack_state
            .node_param_values
            .insert("total_radiated_energy".to_string(), rad);

        self.inspector_state
            .node_param_values
            .insert("coupling_strength".to_string(), strength);
        self.inspector_state
            .node_param_values
            .insert("bridge_loss".to_string(), loss);
        self.inspector_state
            .node_param_values
            .insert("bridge_impedance_z".to_string(), z);
        self.inspector_state
            .node_param_values
            .insert("total_radiated_energy".to_string(), rad);

        if let Some(ref bus) = self.live_param_bus {
            let pid_str = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_loss = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_z = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_rad = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_str).is_some() {
                bus.set(pid_str, strength);
            }
            if bus.get(pid_loss).is_some() {
                bus.set(pid_loss, loss);
            }
            if bus.get(pid_z).is_some() {
                bus.set(pid_z, z);
            }
            if bus.get(pid_rad).is_some() {
                bus.set(pid_rad, rad);
            }
        }
    }

    pub fn open_sympathetic_hud(&mut self) {
        self.show_sympathetic_modal = true;
    }

    pub fn close_sympathetic_hud(&mut self) {
        self.show_sympathetic_modal = false;
    }

    pub fn is_sympathetic_hud_open(&self) -> bool {
        self.show_sympathetic_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_woodwind_jet_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_woodwind_jet_modal {
            return;
        }

        let mut is_open = self.show_woodwind_jet_modal;
        let mut close_modal = false;

        egui::Window::new("🌬 Physical Modeling Woodwind Air-Jet Embouchure HUD")
            .id(egui::Id::new("woodwind_jet_hud_modal"))
            .open(&mut is_open)
            .default_size([880.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Woodwind Air-Jet Embouchure Dynamics, Phase Space & Tonehole Radiation Impedance HUD")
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
                self.woodwind_jet_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_woodwind_jet_modal = is_open;
        self.sync_woodwind_jet_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_woodwind_jet_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let pressure = self.woodwind_jet_view.jet_pressure_kpa;
        let offset = self.woodwind_jet_view.jet_offset_mm;
        let vel = self.woodwind_jet_view.jet_velocity_ms;
        let score = self.woodwind_jet_view.acoustic_coupling_score;

        self.device_rack_state
            .node_param_values
            .insert("jet_pressure_kpa".to_string(), pressure);
        self.device_rack_state
            .node_param_values
            .insert("jet_offset_mm".to_string(), offset);
        self.device_rack_state
            .node_param_values
            .insert("jet_velocity_ms".to_string(), vel);
        self.device_rack_state
            .node_param_values
            .insert("acoustic_coupling_score".to_string(), score);

        self.inspector_state
            .node_param_values
            .insert("jet_pressure_kpa".to_string(), pressure);
        self.inspector_state
            .node_param_values
            .insert("jet_offset_mm".to_string(), offset);
        self.inspector_state
            .node_param_values
            .insert("jet_velocity_ms".to_string(), vel);
        self.inspector_state
            .node_param_values
            .insert("acoustic_coupling_score".to_string(), score);

        if let Some(ref bus) = self.live_param_bus {
            let pid_p = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_o = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_v = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_s = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_p).is_some() {
                bus.set(pid_p, pressure);
            }
            if bus.get(pid_o).is_some() {
                bus.set(pid_o, offset);
            }
            if bus.get(pid_v).is_some() {
                bus.set(pid_v, vel);
            }
            if bus.get(pid_s).is_some() {
                bus.set(pid_s, score);
            }
        }
    }
}
