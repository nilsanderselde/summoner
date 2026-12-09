use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub(super) fn show_nhk222_immersion_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_nhk222_immersion_modal {
            return;
        }

        let mut is_open = self.show_nhk222_immersion_modal;
        let mut close_modal = false;

        egui::Window::new("🌐 NHK 22.2 3-Layer Spherical Immersion HUD")
            .id(egui::Id::new("nhk222_immersion_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Broadcast Mastering Immersive 22.2 Multichannel Audio (NHK 22.2) 3-Layer Spherical Listener Immersion HUD")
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
                self.nhk222_immersion_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_nhk222_immersion_modal = is_open;
        self.sync_nhk222_immersion_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_nhk222_immersion_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az = self.nhk222_immersion_view.azimuth_deg;
        let el = self.nhk222_immersion_view.elevation_deg;
        let dist = self.nhk222_immersion_view.distance_m;
        let top = self.nhk222_immersion_view.top_layer_energy;
        let mid = self.nhk222_immersion_view.middle_layer_energy;
        let bot = self.nhk222_immersion_view.bottom_layer_energy;
        let lfe = self.nhk222_immersion_view.lfe_energy;

        self.device_rack_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.device_rack_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.device_rack_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.device_rack_state
            .node_param_values
            .insert("top_layer_energy".to_string(), top);
        self.device_rack_state
            .node_param_values
            .insert("middle_layer_energy".to_string(), mid);
        self.device_rack_state
            .node_param_values
            .insert("bottom_layer_energy".to_string(), bot);
        self.device_rack_state
            .node_param_values
            .insert("lfe_energy".to_string(), lfe);

        self.inspector_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.inspector_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.inspector_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.inspector_state
            .node_param_values
            .insert("top_layer_energy".to_string(), top);
        self.inspector_state
            .node_param_values
            .insert("middle_layer_energy".to_string(), mid);
        self.inspector_state
            .node_param_values
            .insert("bottom_layer_energy".to_string(), bot);
        self.inspector_state
            .node_param_values
            .insert("lfe_energy".to_string(), lfe);

        if let Some(ref bus) = self.live_param_bus {
            let pid_az = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_el = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dist = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_top = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_mid = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_bot = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );
            let pid_lfe = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 6,
            );

            if bus.get(pid_az).is_some() {
                bus.set(pid_az, az);
            }
            if bus.get(pid_el).is_some() {
                bus.set(pid_el, el);
            }
            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, dist);
            }
            if bus.get(pid_top).is_some() {
                bus.set(pid_top, top);
            }
            if bus.get(pid_mid).is_some() {
                bus.set(pid_mid, mid);
            }
            if bus.get(pid_bot).is_some() {
                bus.set(pid_bot, bot);
            }
            if bus.get(pid_lfe).is_some() {
                bus.set(pid_lfe, lfe);
            }
        }
    }

    pub fn open_nhk222_immersion_hud(&mut self) {
        self.show_nhk222_immersion_modal = true;
    }

    pub fn close_nhk222_immersion_hud(&mut self) {
        self.show_nhk222_immersion_modal = false;
    }

    pub fn is_nhk222_immersion_hud_open(&self) -> bool {
        self.show_nhk222_immersion_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_hoa4_spatializer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_hoa4_spatializer_modal {
            return;
        }

        let mut is_open = self.show_hoa4_spatializer_modal;
        let mut close_modal = false;

        egui::Window::new("🌐 HOA 4th-Order (25-ch) 3D Energy Density HUD")
            .id(egui::Id::new("hoa4_spatializer_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Broadcast Mastering Immersive Higher-Order Ambisonics 4th-Order (25-ch) 3D Energy Density HUD")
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
                self.hoa4_spatializer_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_hoa4_spatializer_modal = is_open;
        self.sync_hoa4_spatializer_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_hoa4_spatializer_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az = self.hoa4_spatializer_view.azimuth_deg;
        let el = self.hoa4_spatializer_view.elevation_deg;
        let dist = self.hoa4_spatializer_view.distance_m;
        let focus = self.hoa4_spatializer_view.energy_focus_order;
        let oct0 = self.hoa4_spatializer_view.octant_energy[0];
        let oct1 = self.hoa4_spatializer_view.octant_energy[1];

        self.device_rack_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.device_rack_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.device_rack_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.device_rack_state
            .node_param_values
            .insert("energy_focus_order".to_string(), focus);
        self.device_rack_state
            .node_param_values
            .insert("octant_energy_0".to_string(), oct0);
        self.device_rack_state
            .node_param_values
            .insert("octant_energy_1".to_string(), oct1);

        self.inspector_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.inspector_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.inspector_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.inspector_state
            .node_param_values
            .insert("energy_focus_order".to_string(), focus);
        self.inspector_state
            .node_param_values
            .insert("octant_energy_0".to_string(), oct0);
        self.inspector_state
            .node_param_values
            .insert("octant_energy_1".to_string(), oct1);

        if let Some(ref bus) = self.live_param_bus {
            let pid_az = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_el = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dist = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_foc = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_oct0 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_oct1 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_az).is_some() {
                bus.set(pid_az, az);
            }
            if bus.get(pid_el).is_some() {
                bus.set(pid_el, el);
            }
            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, dist);
            }
            if bus.get(pid_foc).is_some() {
                bus.set(pid_foc, focus);
            }
            if bus.get(pid_oct0).is_some() {
                bus.set(pid_oct0, oct0);
            }
            if bus.get(pid_oct1).is_some() {
                bus.set(pid_oct1, oct1);
            }
        }
    }

    pub fn open_hoa4_spatializer_hud(&mut self) {
        self.show_hoa4_spatializer_modal = true;
    }

    pub fn close_hoa4_spatializer_hud(&mut self) {
        self.show_hoa4_spatializer_modal = false;
    }

    pub fn is_hoa4_spatializer_hud_open(&self) -> bool {
        self.show_hoa4_spatializer_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_mpegh_spatializer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_mpegh_spatializer_modal {
            return;
        }

        let mut is_open = self.show_mpegh_spatializer_modal;
        let mut close_modal = false;

        egui::Window::new("📡 MPEG-H 3D Spatial Audio & HRTF Profile HUD")
            .id(egui::Id::new("mpegh_spatializer_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Broadcast Mastering Immersive MPEG-H 3D Spatial Audio & Personalized HRTF Profile HUD")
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
                self.mpegh_spatializer_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_mpegh_spatializer_modal = is_open;
        self.sync_mpegh_spatializer_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_mpegh_spatializer_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az = self.mpegh_spatializer_view.azimuth_deg;
        let el = self.mpegh_spatializer_view.elevation_deg;
        let dist = self.mpegh_spatializer_view.distance_m;
        let itd = self.mpegh_spatializer_view.itd_microseconds;
        let ild = self.mpegh_spatializer_view.ild_db;
        let lufs = self.mpegh_spatializer_view.integrated_lufs;

        self.device_rack_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.device_rack_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.device_rack_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.device_rack_state
            .node_param_values
            .insert("itd_microseconds".to_string(), itd);
        self.device_rack_state
            .node_param_values
            .insert("ild_db".to_string(), ild);
        self.device_rack_state
            .node_param_values
            .insert("integrated_lufs".to_string(), lufs);

        self.inspector_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.inspector_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.inspector_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.inspector_state
            .node_param_values
            .insert("itd_microseconds".to_string(), itd);
        self.inspector_state
            .node_param_values
            .insert("ild_db".to_string(), ild);
        self.inspector_state
            .node_param_values
            .insert("integrated_lufs".to_string(), lufs);

        if let Some(ref bus) = self.live_param_bus {
            let pid_az = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_el = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dist = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_itd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_ild = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_lufs = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_az).is_some() {
                bus.set(pid_az, az);
            }
            if bus.get(pid_el).is_some() {
                bus.set(pid_el, el);
            }
            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, dist);
            }
            if bus.get(pid_itd).is_some() {
                bus.set(pid_itd, itd);
            }
            if bus.get(pid_ild).is_some() {
                bus.set(pid_ild, ild);
            }
            if bus.get(pid_lufs).is_some() {
                bus.set(pid_lufs, lufs);
            }
        }
    }

    pub fn open_mpegh_spatializer_hud(&mut self) {
        self.show_mpegh_spatializer_modal = true;
    }

    pub fn close_mpegh_spatializer_hud(&mut self) {
        self.show_mpegh_spatializer_modal = false;
    }

    pub fn is_mpegh_spatializer_hud_open(&self) -> bool {
        self.show_mpegh_spatializer_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_spatial_trajectory_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_spatial_trajectory_modal {
            return;
        }

        let mut is_open = self.show_spatial_trajectory_modal;
        let mut close_modal = false;

        egui::Window::new("🚀 3D Spatial Trajectory Polar Canvas & Granular Cloud Density HUD")
            .id(egui::Id::new("spatial_trajectory_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("3D Spatial Orbit Polar Canvas & Granular Grain Cloud Density Visualizer (Milestones 12, 33 & 35)")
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
                self.spatial_trajectory_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_spatial_trajectory_modal = is_open;
        self.sync_spatial_trajectory_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_spatial_trajectory_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az_deg = self.spatial_trajectory_view.source_azimuth_rad.to_degrees();
        let el_deg = self
            .spatial_trajectory_view
            .source_elevation_rad
            .to_degrees();
        let dist = self.spatial_trajectory_view.source_distance_m;
        let spread = self.spatial_trajectory_view.spread;
        let density = self.spatial_trajectory_view.grain_density;
        let duration = self.spatial_trajectory_view.grain_duration_ms;
        let spray = self.spatial_trajectory_view.grain_spray;

        self.device_rack_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az_deg);
        self.device_rack_state
            .node_param_values
            .insert("elevation_deg".to_string(), el_deg);
        self.device_rack_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.device_rack_state
            .node_param_values
            .insert("spread".to_string(), spread);
        self.device_rack_state
            .node_param_values
            .insert("grain_density".to_string(), density);
        self.device_rack_state
            .node_param_values
            .insert("grain_duration_ms".to_string(), duration);
        self.device_rack_state
            .node_param_values
            .insert("grain_spray".to_string(), spray);

        self.inspector_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az_deg);
        self.inspector_state
            .node_param_values
            .insert("elevation_deg".to_string(), el_deg);
        self.inspector_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.inspector_state
            .node_param_values
            .insert("spread".to_string(), spread);
        self.inspector_state
            .node_param_values
            .insert("grain_density".to_string(), density);
        self.inspector_state
            .node_param_values
            .insert("grain_duration_ms".to_string(), duration);
        self.inspector_state
            .node_param_values
            .insert("grain_spray".to_string(), spray);

        if let Some(ref bus) = self.live_param_bus {
            let pid_az = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_el = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dist = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_sprd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_dens = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_dur = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );
            let pid_spry = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 6,
            );

            if bus.get(pid_az).is_some() {
                bus.set(pid_az, az_deg);
            }
            if bus.get(pid_el).is_some() {
                bus.set(pid_el, el_deg);
            }
            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, dist);
            }
            if bus.get(pid_sprd).is_some() {
                bus.set(pid_sprd, spread);
            }
            if bus.get(pid_dens).is_some() {
                bus.set(pid_dens, density);
            }
            if bus.get(pid_dur).is_some() {
                bus.set(pid_dur, duration);
            }
            if bus.get(pid_spry).is_some() {
                bus.set(pid_spry, spray);
            }
        }
    }

    pub fn open_spatial_trajectory_hud(&mut self) {
        self.show_spatial_trajectory_modal = true;
    }

    pub fn close_spatial_trajectory_hud(&mut self) {
        self.show_spatial_trajectory_modal = false;
    }

    pub fn is_spatial_trajectory_hud_open(&self) -> bool {
        self.show_spatial_trajectory_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_ambisonic_radar_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_ambisonic_radar_modal {
            return;
        }

        let mut is_open = self.show_ambisonic_radar_modal;
        let mut close_modal = false;

        egui::Window::new("📡 3D Ambisonic Trajectory Radar & Multi-Channel Surround Panner HUD")
            .id(egui::Id::new("ambisonic_radar_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 580.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Multi-Channel Surround Panner (1st/2nd/3rd HOA, 5.1, Atmos 7.1.4, 9.1.6) with 3D Sound Object Radar (Milestones 33 & 35)")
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
                self.ambisonic_radar_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_ambisonic_radar_modal = is_open;
        self.sync_ambisonic_radar_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_ambisonic_radar_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let (az, el, dist, sprd, gain) = if let Some(src) = self
            .ambisonic_radar_view
            .selected_source_idx
            .and_then(|idx| self.ambisonic_radar_view.sources.get(idx))
        {
            (
                src.azimuth_deg,
                src.elevation_deg,
                src.distance_m,
                src.spread_pct,
                src.gain_db,
            )
        } else {
            (0.0, 0.0, 3.0, 20.0, 0.0)
        };
        let elev_off = self.ambisonic_radar_view.master_elevation_offset_deg;

        self.device_rack_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.device_rack_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.device_rack_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.device_rack_state
            .node_param_values
            .insert("spread_pct".to_string(), sprd);
        self.device_rack_state
            .node_param_values
            .insert("gain_db".to_string(), gain);
        self.device_rack_state
            .node_param_values
            .insert("master_elevation_offset_deg".to_string(), elev_off);

        self.inspector_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.inspector_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.inspector_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.inspector_state
            .node_param_values
            .insert("spread_pct".to_string(), sprd);
        self.inspector_state
            .node_param_values
            .insert("gain_db".to_string(), gain);
        self.inspector_state
            .node_param_values
            .insert("master_elevation_offset_deg".to_string(), elev_off);

        if let Some(ref bus) = self.live_param_bus {
            let pid_az = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_el = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dist = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_sprd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_gain = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_elev = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_az).is_some() {
                bus.set(pid_az, az);
            }
            if bus.get(pid_el).is_some() {
                bus.set(pid_el, el);
            }
            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, dist);
            }
            if bus.get(pid_sprd).is_some() {
                bus.set(pid_sprd, sprd);
            }
            if bus.get(pid_gain).is_some() {
                bus.set(pid_gain, gain);
            }
            if bus.get(pid_elev).is_some() {
                bus.set(pid_elev, elev_off);
            }
        }
    }

    pub fn open_ambisonic_radar_hud(&mut self) {
        self.show_ambisonic_radar_modal = true;
    }

    pub fn close_ambisonic_radar_hud(&mut self) {
        self.show_ambisonic_radar_modal = false;
    }

    pub fn is_ambisonic_radar_hud_open(&self) -> bool {
        self.show_ambisonic_radar_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_hoa_spatializer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_hoa_spatializer_modal {
            return;
        }

        let mut is_open = self.show_hoa_spatializer_modal;
        let mut close_modal = false;

        egui::Window::new("🌐 Dolby Atmos HOA 7.1.4 3D Spatializer & Head-Tracking HUD")
            .id(egui::Id::new("hoa_spatializer_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Broadcast Mastering Immersive Dolby Atmos & Ambisonics HOA 7.1.4 3D Spatializer with Binaural Head-Tracking (Milestones 33 & 35)")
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
                self.hoa_spatializer_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_hoa_spatializer_modal = is_open;
        self.sync_hoa_spatializer_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_hoa_spatializer_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az = self.hoa_spatializer_view.azimuth_deg;
        let el = self.hoa_spatializer_view.elevation_deg;
        let dist = self.hoa_spatializer_view.distance_m;
        let yaw = self.hoa_spatializer_view.head_yaw_deg;
        let pitch = self.hoa_spatializer_view.head_pitch_deg;

        self.device_rack_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.device_rack_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.device_rack_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.device_rack_state
            .node_param_values
            .insert("head_yaw_deg".to_string(), yaw);
        self.device_rack_state
            .node_param_values
            .insert("head_pitch_deg".to_string(), pitch);

        self.inspector_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.inspector_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.inspector_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.inspector_state
            .node_param_values
            .insert("head_yaw_deg".to_string(), yaw);
        self.inspector_state
            .node_param_values
            .insert("head_pitch_deg".to_string(), pitch);

        if let Some(ref bus) = self.live_param_bus {
            let pid_az = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_el = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dist = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_yaw = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_pitch = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );

            if bus.get(pid_az).is_some() {
                bus.set(pid_az, az);
            }
            if bus.get(pid_el).is_some() {
                bus.set(pid_el, el);
            }
            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, dist);
            }
            if bus.get(pid_yaw).is_some() {
                bus.set(pid_yaw, yaw);
            }
            if bus.get(pid_pitch).is_some() {
                bus.set(pid_pitch, pitch);
            }
        }
    }

    pub fn open_hoa_spatializer_hud(&mut self) {
        self.show_hoa_spatializer_modal = true;
    }

    pub fn close_hoa_spatializer_hud(&mut self) {
        self.show_hoa_spatializer_modal = false;
    }

    pub fn is_hoa_spatializer_hud_open(&self) -> bool {
        self.show_hoa_spatializer_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_timbre_morph_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_timbre_morph_modal {
            return;
        }

        let mut is_open = self.show_neural_timbre_morph_modal;
        let mut close_modal = false;

        egui::Window::new("🧬 Neural Timbre Morphing Diffusion Vocoder & Resynthesizer HUD")
            .id(egui::Id::new("neural_timbre_morph_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Neural Timbre Morphing Diffusion Vocoder & Real-Time Pitch-Tracking Resynthesizer HUD (Milestones 33 & 36)")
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
                self.neural_timbre_morph_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_timbre_morph_modal = is_open;
        self.sync_neural_timbre_morph_hud_state();
    }
}
