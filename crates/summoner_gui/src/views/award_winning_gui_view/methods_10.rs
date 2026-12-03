use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_crystal_resonator_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let root_freq = self.crystal_resonator_view.root_freq_hz;
        let water_fill = self.crystal_resonator_view.water_fill_pct;
        let q_scale = self.crystal_resonator_view.q_scale;
        let friction = self.crystal_resonator_view.friction_speed_mps;

        self.device_rack_state
            .node_param_values
            .insert("root_freq_hz".to_string(), root_freq);
        self.device_rack_state
            .node_param_values
            .insert("water_fill_level".to_string(), water_fill);
        self.device_rack_state
            .node_param_values
            .insert("q_scale".to_string(), q_scale);
        self.device_rack_state
            .node_param_values
            .insert("friction_velocity".to_string(), friction);

        self.inspector_state
            .node_param_values
            .insert("root_freq_hz".to_string(), root_freq);
        self.inspector_state
            .node_param_values
            .insert("water_fill_level".to_string(), water_fill);
        self.inspector_state
            .node_param_values
            .insert("q_scale".to_string(), q_scale);
        self.inspector_state
            .node_param_values
            .insert("friction_velocity".to_string(), friction);

        if let Some(ref bus) = self.live_param_bus {
            let pid_root = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_water = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_q = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_fric = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_root).is_some() {
                bus.set(pid_root, root_freq);
            }
            if bus.get(pid_water).is_some() {
                bus.set(pid_water, water_fill);
            }
            if bus.get(pid_q).is_some() {
                bus.set(pid_q, q_scale);
            }
            if bus.get(pid_fric).is_some() {
                bus.set(pid_fric, friction);
            }
        }
    }

    pub fn open_crystal_resonator_hud(&mut self) {
        self.show_crystal_resonator_modal = true;
    }

    pub fn close_crystal_resonator_hud(&mut self) {
        self.show_crystal_resonator_modal = false;
    }

    pub fn is_crystal_resonator_hud_open(&self) -> bool {
        self.show_crystal_resonator_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_glass_armonica_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_glass_armonica_modal {
            return;
        }

        let mut is_open = self.show_glass_armonica_modal;
        let mut close_modal = false;

        egui::Window::new("🍷 Physical Modeling Glass Armonica & Spindle Resonance HUD")
            .id(egui::Id::new("glass_armonica_hud_modal"))
            .open(&mut is_open)
            .default_size([720.0, 520.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("🍷 Physical Modeling Franklin Glass Armonica Resonance HUD")
                            .font(FontId::proportional(12.0))
                            .strong()
                            .color(Color32::from_rgb(245, 158, 11)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.glass_armonica_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_glass_armonica_modal = is_open;
        self.sync_glass_armonica_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_glass_armonica_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let speed = self.glass_armonica_view.rotation_speed_rad_s;
        let force = self.glass_armonica_view.normal_force_n;
        let water = self.glass_armonica_view.water_level_pct;
        let fund = self.glass_armonica_view.modal_fundamental_hz;

        self.device_rack_state
            .node_param_values
            .insert("rotation_speed_rad_s".to_string(), speed);
        self.device_rack_state
            .node_param_values
            .insert("normal_force_n".to_string(), force);
        self.device_rack_state
            .node_param_values
            .insert("water_level_pct".to_string(), water);
        self.device_rack_state
            .node_param_values
            .insert("modal_fundamental_hz".to_string(), fund);

        self.inspector_state
            .node_param_values
            .insert("rotation_speed_rad_s".to_string(), speed);
        self.inspector_state
            .node_param_values
            .insert("normal_force_n".to_string(), force);
        self.inspector_state
            .node_param_values
            .insert("water_level_pct".to_string(), water);
        self.inspector_state
            .node_param_values
            .insert("modal_fundamental_hz".to_string(), fund);

        if let Some(ref bus) = self.live_param_bus {
            let pid_speed = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_force = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_water = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_fund = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_speed).is_some() {
                bus.set(pid_speed, speed);
            }
            if bus.get(pid_force).is_some() {
                bus.set(pid_force, force);
            }
            if bus.get(pid_water).is_some() {
                bus.set(pid_water, water);
            }
            if bus.get(pid_fund).is_some() {
                bus.set(pid_fund, fund);
            }
        }
    }

    pub fn open_glass_armonica_hud(&mut self) {
        self.show_glass_armonica_modal = true;
    }

    pub fn close_glass_armonica_hud(&mut self) {
        self.show_glass_armonica_modal = false;
    }

    pub fn is_glass_armonica_hud_open(&self) -> bool {
        self.show_glass_armonica_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_hurdy_gurdy_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_hurdy_gurdy_modal {
            return;
        }

        let mut is_open = self.show_hurdy_gurdy_modal;
        let mut close_modal = false;

        egui::Window::new("🎻 Physical Modeling Hurdy-Gurdy (Vielle à roue) Performance HUD")
            .id(egui::Id::new("hurdy_gurdy_hud_modal"))
            .open(&mut is_open)
            .default_size([720.0, 520.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("🎻 Physical Modeling Hurdy-Gurdy (Vielle à roue)")
                            .font(FontId::proportional(12.0))
                            .strong()
                            .color(Color32::from_rgb(16, 185, 129)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.hurdy_gurdy_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_hurdy_gurdy_modal = is_open;
        self.sync_hurdy_gurdy_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_hurdy_gurdy_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let crank_speed = self.hurdy_gurdy_view.crank_speed_rad_s;
        let wrist_accel = self.hurdy_gurdy_view.wrist_acceleration_pulse;
        let wheel_press = self.hurdy_gurdy_view.wheel_pressure;
        let chien_clear = self.hurdy_gurdy_view.chien_clearance_mm;
        let drone_mix = self.hurdy_gurdy_view.drone_melody_mix;
        let trompette_buzz = self.hurdy_gurdy_view.trompette_buzz_level;

        self.device_rack_state
            .node_param_values
            .insert("crank_speed_rad_s".to_string(), crank_speed);
        self.device_rack_state
            .node_param_values
            .insert("wrist_acceleration_pulse".to_string(), wrist_accel);
        self.device_rack_state
            .node_param_values
            .insert("wheel_pressure".to_string(), wheel_press);
        self.device_rack_state
            .node_param_values
            .insert("chien_gap_clearance_mm".to_string(), chien_clear);
        self.device_rack_state
            .node_param_values
            .insert("drone_melody_mix".to_string(), drone_mix);
        self.device_rack_state
            .node_param_values
            .insert("trompette_buzz_harmonic_gain".to_string(), trompette_buzz);

        self.inspector_state
            .node_param_values
            .insert("crank_speed_rad_s".to_string(), crank_speed);
        self.inspector_state
            .node_param_values
            .insert("wrist_acceleration_pulse".to_string(), wrist_accel);
        self.inspector_state
            .node_param_values
            .insert("wheel_pressure".to_string(), wheel_press);
        self.inspector_state
            .node_param_values
            .insert("chien_gap_clearance_mm".to_string(), chien_clear);
        self.inspector_state
            .node_param_values
            .insert("drone_melody_mix".to_string(), drone_mix);
        self.inspector_state
            .node_param_values
            .insert("trompette_buzz_harmonic_gain".to_string(), trompette_buzz);

        if let Some(ref bus) = self.live_param_bus {
            let pid_speed = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_accel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_press = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_clear = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_drone = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_buzz = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_speed).is_some() {
                bus.set(pid_speed, crank_speed);
            }
            if bus.get(pid_accel).is_some() {
                bus.set(pid_accel, wrist_accel);
            }
            if bus.get(pid_press).is_some() {
                bus.set(pid_press, wheel_press);
            }
            if bus.get(pid_clear).is_some() {
                bus.set(pid_clear, chien_clear);
            }
            if bus.get(pid_drone).is_some() {
                bus.set(pid_drone, drone_mix);
            }
            if bus.get(pid_buzz).is_some() {
                bus.set(pid_buzz, trompette_buzz);
            }
        }
    }

    pub fn open_hurdy_gurdy_hud(&mut self) {
        self.show_hurdy_gurdy_modal = true;
    }

    pub fn close_hurdy_gurdy_hud(&mut self) {
        self.show_hurdy_gurdy_modal = false;
    }

    pub fn is_hurdy_gurdy_hud_open(&self) -> bool {
        self.show_hurdy_gurdy_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_trompette_bridge_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_trompette_bridge_modal {
            return;
        }

        let mut is_open = self.show_trompette_bridge_modal;
        let mut close_modal = false;

        egui::Window::new("🐕 Trompette Chien (Buzzing Dog Bridge) Collision HUD")
            .id(egui::Id::new("trompette_bridge_hud_modal"))
            .open(&mut is_open)
            .default_size([700.0, 500.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(
                            "🐕 Trompette Chien (Buzzing Dog Bridge) Obstacle Collision Canvas",
                        )
                        .font(FontId::proportional(12.0))
                        .strong()
                        .color(Color32::from_rgb(239, 68, 68)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.trompette_bridge_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_trompette_bridge_modal = is_open;
        self.sync_trompette_bridge_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_trompette_bridge_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let clearance = self.trompette_bridge_view.clearance_gap_mm;
        let strike_force = self.trompette_bridge_view.strike_force;
        let buzz_gain = self.trompette_bridge_view.soundbox_modal_energy[0];

        self.device_rack_state
            .node_param_values
            .insert("chien_gap_clearance_mm".to_string(), clearance);
        self.device_rack_state
            .node_param_values
            .insert("strike_force".to_string(), strike_force);
        self.device_rack_state
            .node_param_values
            .insert("trompette_buzz_dog_level".to_string(), buzz_gain);

        self.inspector_state
            .node_param_values
            .insert("chien_gap_clearance_mm".to_string(), clearance);
        self.inspector_state
            .node_param_values
            .insert("strike_force".to_string(), strike_force);
        self.inspector_state
            .node_param_values
            .insert("trompette_buzz_dog_level".to_string(), buzz_gain);

        if let Some(ref bus) = self.live_param_bus {
            let pid_gap = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_force = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_buzz = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );

            if bus.get(pid_gap).is_some() {
                bus.set(pid_gap, clearance);
            }
            if bus.get(pid_force).is_some() {
                bus.set(pid_force, strike_force);
            }
            if bus.get(pid_buzz).is_some() {
                bus.set(pid_buzz, buzz_gain);
            }
        }
    }

    pub fn open_trompette_hud(&mut self) {
        self.show_trompette_bridge_modal = true;
    }

    pub fn close_trompette_hud(&mut self) {
        self.show_trompette_bridge_modal = false;
    }

    pub fn is_trompette_hud_open(&self) -> bool {
        self.show_trompette_bridge_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_hoa5_radar_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_hoa5_radar_modal {
            return;
        }

        let mut is_open = self.show_hoa5_radar_modal;
        let mut close_modal = false;

        egui::Window::new("🌐 5th-Order Ambisonics (HOA5) 3D Radar HUD")
            .id(egui::Id::new("hoa5_radar_hud_modal"))
            .open(&mut is_open)
            .default_size([720.0, 520.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    if ui.button("✕ Close HUD").clicked() {
                        close_modal = true;
                    }
                    ui.label(
                        RichText::new(
                            "Milestone 35 — 36-Channel Spherical Harmonic Holographic Projection",
                        )
                        .font(FontId::proportional(11.0))
                        .color(Color32::from_rgb(100, 116, 139)),
                    );
                });
                ui.separator();
                self.hoa5_radar_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_hoa5_radar_modal = is_open;
        self.sync_hoa5_radar_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_hoa5_radar_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        // Dispatches to local parameter maps
        self.device_rack_state
            .node_param_values
            .insert("azimuth_deg".to_string(), self.hoa5_radar_view.azimuth_deg);
        self.device_rack_state.node_param_values.insert(
            "elevation_deg".to_string(),
            self.hoa5_radar_view.elevation_deg,
        );
        self.device_rack_state
            .node_param_values
            .insert("distance_m".to_string(), self.hoa5_radar_view.distance_m);
        self.device_rack_state.node_param_values.insert(
            "energy_focus".to_string(),
            self.hoa5_radar_view.energy_focus,
        );
        self.device_rack_state.node_param_values.insert(
            "spatial_spread_deg".to_string(),
            self.hoa5_radar_view.spatial_spread_deg,
        );
        self.device_rack_state.node_param_values.insert(
            "ambisonic_order".to_string(),
            self.hoa5_radar_view.ambisonic_order as f32,
        );

        self.inspector_state
            .node_param_values
            .insert("azimuth_deg".to_string(), self.hoa5_radar_view.azimuth_deg);
        self.inspector_state.node_param_values.insert(
            "elevation_deg".to_string(),
            self.hoa5_radar_view.elevation_deg,
        );
        self.inspector_state
            .node_param_values
            .insert("distance_m".to_string(), self.hoa5_radar_view.distance_m);
        self.inspector_state.node_param_values.insert(
            "energy_focus".to_string(),
            self.hoa5_radar_view.energy_focus,
        );
        self.inspector_state.node_param_values.insert(
            "spatial_spread_deg".to_string(),
            self.hoa5_radar_view.spatial_spread_deg,
        );
        self.inspector_state.node_param_values.insert(
            "ambisonic_order".to_string(),
            self.hoa5_radar_view.ambisonic_order as f32,
        );

        // Atomic live dispatch to ParamBus without audio thread allocations
        if let Some(bus) = self.live_param_bus.as_deref() {
            let pid_base = if self.inspecting_master {
                9000 + cur_slot as u32 * 20
            } else {
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20
            };
            let pid_az = summoner_core::param_bus::ParamId(pid_base);
            if bus.get(pid_az).is_some() {
                bus.set(pid_az, self.hoa5_radar_view.azimuth_deg);
            }
            let pid_el = summoner_core::param_bus::ParamId(pid_base + 1);
            if bus.get(pid_el).is_some() {
                bus.set(pid_el, self.hoa5_radar_view.elevation_deg);
            }
            let pid_dist = summoner_core::param_bus::ParamId(pid_base + 2);
            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, self.hoa5_radar_view.distance_m);
            }
            let pid_ord = summoner_core::param_bus::ParamId(pid_base + 3);
            if bus.get(pid_ord).is_some() {
                bus.set(pid_ord, self.hoa5_radar_view.ambisonic_order as f32);
            }
            let pid_foc = summoner_core::param_bus::ParamId(pid_base + 4);
            if bus.get(pid_foc).is_some() {
                bus.set(pid_foc, self.hoa5_radar_view.energy_focus);
            }
        }
    }

    pub fn open_hoa5_radar_hud(&mut self) {
        self.show_hoa5_radar_modal = true;
    }

    pub fn close_hoa5_radar_hud(&mut self) {
        self.show_hoa5_radar_modal = false;
    }

    pub fn is_hoa5_radar_hud_open(&self) -> bool {
        self.show_hoa5_radar_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_morph_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_morph_modal {
            return;
        }

        let mut is_open = self.show_neural_morph_modal;
        let mut close_modal = false;

        egui::Window::new("🧬 2D Latent Timbre Morphing Orb & Spectral Trajectory HUD")
            .id(egui::Id::new("neural_morph_hud_modal"))
            .open(&mut is_open)
            .default_size([720.0, 520.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    if ui.button("✕ Close HUD").clicked() {
                        close_modal = true;
                    }
                    ui.label(
                        RichText::new("Milestone 36 — Real-Time Latent Space Navigation & RBF Timbre Resynthesis")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(100, 116, 139)),
                    );
                });
                ui.separator();
                self.neural_morph_orb_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_morph_modal = is_open;
        self.sync_neural_morph_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_neural_morph_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        // Dispatches to local parameter maps
        self.device_rack_state
            .node_param_values
            .insert("morph_x".to_string(), self.neural_morph_orb_view.morph_x);
        self.device_rack_state
            .node_param_values
            .insert("morph_y".to_string(), self.neural_morph_orb_view.morph_y);
        self.device_rack_state.node_param_values.insert(
            "spectral_tilt".to_string(),
            self.neural_morph_orb_view.spectral_tilt_db,
        );
        self.device_rack_state.node_param_values.insert(
            "spectral_centroid".to_string(),
            self.neural_morph_orb_view.spectral_centroid_hz,
        );
        self.device_rack_state.node_param_values.insert(
            "harmonic_warmth".to_string(),
            self.neural_morph_orb_view.harmonic_warmth,
        );
        self.device_rack_state.node_param_values.insert(
            "flux_entropy".to_string(),
            self.neural_morph_orb_view.flux_entropy,
        );

        self.inspector_state
            .node_param_values
            .insert("morph_x".to_string(), self.neural_morph_orb_view.morph_x);
        self.inspector_state
            .node_param_values
            .insert("morph_y".to_string(), self.neural_morph_orb_view.morph_y);
        self.inspector_state.node_param_values.insert(
            "spectral_tilt".to_string(),
            self.neural_morph_orb_view.spectral_tilt_db,
        );
        self.inspector_state.node_param_values.insert(
            "spectral_centroid".to_string(),
            self.neural_morph_orb_view.spectral_centroid_hz,
        );
        self.inspector_state.node_param_values.insert(
            "harmonic_warmth".to_string(),
            self.neural_morph_orb_view.harmonic_warmth,
        );
        self.inspector_state.node_param_values.insert(
            "flux_entropy".to_string(),
            self.neural_morph_orb_view.flux_entropy,
        );

        // Atomic live dispatch to ParamBus without audio thread allocations
        if let Some(bus) = self.live_param_bus.as_deref() {
            let pid_base = if self.inspecting_master {
                9000 + cur_slot as u32 * 20
            } else {
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20
            };
            let pid_x = summoner_core::param_bus::ParamId(pid_base);
            if bus.get(pid_x).is_some() {
                bus.set(pid_x, self.neural_morph_orb_view.morph_x);
            }
            let pid_y = summoner_core::param_bus::ParamId(pid_base + 1);
            if bus.get(pid_y).is_some() {
                bus.set(pid_y, self.neural_morph_orb_view.morph_y);
            }
            let pid_tilt = summoner_core::param_bus::ParamId(pid_base + 2);
            if bus.get(pid_tilt).is_some() {
                bus.set(pid_tilt, self.neural_morph_orb_view.spectral_tilt_db);
            }
            let pid_cent = summoner_core::param_bus::ParamId(pid_base + 3);
            if bus.get(pid_cent).is_some() {
                bus.set(pid_cent, self.neural_morph_orb_view.spectral_centroid_hz);
            }
            let pid_warmth = summoner_core::param_bus::ParamId(pid_base + 4);
            if bus.get(pid_warmth).is_some() {
                bus.set(pid_warmth, self.neural_morph_orb_view.harmonic_warmth);
            }
            let pid_flux = summoner_core::param_bus::ParamId(pid_base + 5);
            if bus.get(pid_flux).is_some() {
                bus.set(pid_flux, self.neural_morph_orb_view.flux_entropy);
            }
        }
    }

    pub fn open_neural_morph_hud(&mut self) {
        self.show_neural_morph_modal = true;
    }

    pub fn close_neural_morph_hud(&mut self) {
        self.show_neural_morph_modal = false;
    }

    pub fn is_neural_morph_hud_open(&self) -> bool {
        self.show_neural_morph_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_stems_export_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_stems_export_modal {
            return;
        }

        let mut is_open = self.show_stems_export_modal;
        let mut close_modal = false;

        egui::Window::new("📦 Advanced Multi-Track Stems Batch Exporter & Loudness Inspector")
            .id(egui::Id::new("stems_export_modal_window"))
            .open(&mut is_open)
            .default_size([760.0, 560.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    if ui.button("✕ Close Modal").clicked() {
                        close_modal = true;
                    }
                    ui.label(
                        RichText::new("Milestone 37 — Deterministic Multi-Track Offline Render & Loudness Compliance")
                            .font(FontId::proportional(11.0))
                            .color(Color32::from_rgb(100, 116, 139)),
                    );
                });
                ui.separator();
                self.stems_export_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_stems_export_modal = is_open;
    }

    pub fn open_stems_export_modal(&mut self) {
        self.show_stems_export_modal = true;
    }

    pub fn close_stems_export_modal(&mut self) {
        self.show_stems_export_modal = false;
    }

    pub fn is_stems_export_modal_open(&self) -> bool {
        self.show_stems_export_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_bowed_string_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_bowed_string_modal {
            return;
        }

        let mut is_open = self.show_bowed_string_modal;
        let mut close_modal = false;

        egui::Window::new("🎻 Physical Modeling Bowed String Acoustic Friction HUD")
            .id(egui::Id::new("bowed_string_hud_modal"))
            .open(&mut is_open)
            .default_size([740.0, 540.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Helmholtz Stick-Slip Friction & Schelleng Limit Modeler")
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
                self.bowed_string_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_bowed_string_modal = is_open;
        self.sync_bowed_string_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_bowed_string_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let bow_speed = self.bowed_string_view.bow_speed_mps;
        let bow_force = self.bowed_string_view.bow_force_n;
        let bridge_prox = self.bowed_string_view.bridge_proximity_beta;
        let rosin_adh = self.bowed_string_view.rosin_adhesion_pct;
        let helmholtz = self.bowed_string_view.helmholtz_stability_score;
        let str_len = self.bowed_string_view.string_length_m;

        self.device_rack_state
            .node_param_values
            .insert("bow_speed_mps".to_string(), bow_speed);
        self.device_rack_state
            .node_param_values
            .insert("bow_force_n".to_string(), bow_force);
        self.device_rack_state
            .node_param_values
            .insert("bridge_proximity_beta".to_string(), bridge_prox);
        self.device_rack_state
            .node_param_values
            .insert("rosin_adhesion_pct".to_string(), rosin_adh);
        self.device_rack_state
            .node_param_values
            .insert("helmholtz_stability".to_string(), helmholtz);
        self.device_rack_state
            .node_param_values
            .insert("string_length_m".to_string(), str_len);

        self.inspector_state
            .node_param_values
            .insert("bow_speed_mps".to_string(), bow_speed);
        self.inspector_state
            .node_param_values
            .insert("bow_force_n".to_string(), bow_force);
        self.inspector_state
            .node_param_values
            .insert("bridge_proximity_beta".to_string(), bridge_prox);
        self.inspector_state
            .node_param_values
            .insert("rosin_adhesion_pct".to_string(), rosin_adh);
        self.inspector_state
            .node_param_values
            .insert("helmholtz_stability".to_string(), helmholtz);
        self.inspector_state
            .node_param_values
            .insert("string_length_m".to_string(), str_len);

        if let Some(ref bus) = self.live_param_bus {
            let pid_speed = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_force = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_prox = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_rosin = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_helm = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_len = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_speed).is_some() {
                bus.set(pid_speed, bow_speed);
            }
            if bus.get(pid_force).is_some() {
                bus.set(pid_force, bow_force);
            }
            if bus.get(pid_prox).is_some() {
                bus.set(pid_prox, bridge_prox);
            }
            if bus.get(pid_rosin).is_some() {
                bus.set(pid_rosin, rosin_adh);
            }
            if bus.get(pid_helm).is_some() {
                bus.set(pid_helm, helmholtz);
            }
            if bus.get(pid_len).is_some() {
                bus.set(pid_len, str_len);
            }
        }
    }

    pub fn open_bowed_string_hud(&mut self) {
        self.show_bowed_string_modal = true;
    }

    pub fn close_bowed_string_hud(&mut self) {
        self.show_bowed_string_modal = false;
    }

    pub fn is_bowed_string_hud_open(&self) -> bool {
        self.show_bowed_string_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_shakuhachi_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_shakuhachi_modal {
            return;
        }

        let mut is_open = self.show_shakuhachi_modal;
        let mut close_modal = false;

        egui::Window::new("🎍 Physical Modeling Shakuhachi Bamboo Flute HUD")
            .id(egui::Id::new("shakuhachi_hud_modal"))
            .open(&mut is_open)
            .default_size([720.0, 520.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(
                            "Utaguchi Blowing Edge, Air Jet Vortex & Meri/Kari Microtone HUD",
                        )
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
                self.shakuhachi_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_shakuhachi_modal = is_open;
        self.sync_shakuhachi_hud_state();
    }
}
