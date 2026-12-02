use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_mpegh_3d_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az = self.mpegh_3d_spatializer_view.azimuth_deg;
        let el = self.mpegh_3d_spatializer_view.elevation_deg;
        let dist = self.mpegh_3d_spatializer_view.distance_m;
        let spread = self.mpegh_3d_spatializer_view.spread_divergence_pct;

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
            .insert("spread_divergence_pct".to_string(), spread);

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
            .insert("spread_divergence_pct".to_string(), spread);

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
            let pid_spr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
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
            if bus.get(pid_spr).is_some() {
                bus.set(pid_spr, spread);
            }
        }
    }

    pub fn open_mpegh_3d_hud(&mut self) {
        self.show_mpegh_3d_modal = true;
    }

    pub fn close_mpegh_3d_hud(&mut self) {
        self.show_mpegh_3d_modal = false;
    }

    pub fn is_mpegh_3d_hud_open(&self) -> bool {
        self.show_mpegh_3d_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_atmos_916_spatializer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_atmos_916_spatializer_modal {
            return;
        }

        let mut is_open = self.show_atmos_916_spatializer_modal;
        let mut close_modal = false;

        egui::Window::new("🎬 Broadcast Mastering Dolby Atmos 9.1.6 3D Room Raytracer HUD")
            .id(egui::Id::new("atmos_916_spatializer_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Broadcast Mastering Immersive Dolby Atmos 9.1.6 3D Acoustic Room Raytracing HUD")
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
                self.atmos_916_spatializer_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_atmos_916_spatializer_modal = is_open;
        self.sync_atmos_916_spatializer_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_atmos_916_spatializer_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let x = self.atmos_916_spatializer_view.source_x_m;
        let y = self.atmos_916_spatializer_view.source_y_m;
        let z = self.atmos_916_spatializer_view.source_z_m;
        let rt60 = self.atmos_916_spatializer_view.rt60_decay_s;
        let dist = (x * x + y * y + z * z).sqrt().max(0.01);
        let az = x.atan2(y).to_degrees();
        let el = (z / dist).clamp(-1.0, 1.0).asin().to_degrees();

        self.device_rack_state
            .node_param_values
            .insert("source_x_m".to_string(), x);
        self.device_rack_state
            .node_param_values
            .insert("source_y_m".to_string(), y);
        self.device_rack_state
            .node_param_values
            .insert("source_z_m".to_string(), z);
        self.device_rack_state
            .node_param_values
            .insert("rt60_decay_s".to_string(), rt60);
        self.device_rack_state
            .node_param_values
            .insert("azimuth".to_string(), az);
        self.device_rack_state
            .node_param_values
            .insert("elevation".to_string(), el);
        self.device_rack_state
            .node_param_values
            .insert("distance".to_string(), dist);

        self.inspector_state
            .node_param_values
            .insert("source_x_m".to_string(), x);
        self.inspector_state
            .node_param_values
            .insert("source_y_m".to_string(), y);
        self.inspector_state
            .node_param_values
            .insert("source_z_m".to_string(), z);
        self.inspector_state
            .node_param_values
            .insert("rt60_decay_s".to_string(), rt60);
        self.inspector_state
            .node_param_values
            .insert("azimuth".to_string(), az);
        self.inspector_state
            .node_param_values
            .insert("elevation".to_string(), el);
        self.inspector_state
            .node_param_values
            .insert("distance".to_string(), dist);

        if let Some(ref bus) = self.live_param_bus {
            let pid_x = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_y = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_z = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_rt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_x).is_some() {
                bus.set(pid_x, x);
            }
            if bus.get(pid_y).is_some() {
                bus.set(pid_y, y);
            }
            if bus.get(pid_z).is_some() {
                bus.set(pid_z, z);
            }
            if bus.get(pid_rt).is_some() {
                bus.set(pid_rt, rt60);
            }
        }
    }

    pub fn open_atmos_916_spatializer_hud(&mut self) {
        self.show_atmos_916_spatializer_modal = true;
    }

    pub fn close_atmos_916_spatializer_hud(&mut self) {
        self.show_atmos_916_spatializer_modal = false;
    }

    pub fn is_atmos_916_spatializer_hud_open(&self) -> bool {
        self.show_atmos_916_spatializer_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_auro3d_spatializer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_auro3d_spatializer_modal {
            return;
        }

        let mut is_open = self.show_auro3d_spatializer_modal;
        let mut close_modal = false;

        egui::Window::new("🏔 Broadcast Mastering Auro-3D 13.1 Tri-Level Spatializer HUD")
            .id(egui::Id::new("auro3d_spatializer_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Broadcast Mastering Immersive Auro-3D 13.1 Spatializer & Tri-Level Height Elevation HUD")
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
                self.auro3d_spatializer_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_auro3d_spatializer_modal = is_open;
        self.sync_auro3d_spatializer_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_auro3d_spatializer_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az = self.auro3d_spatializer_view.azimuth_deg;
        let el = self.auro3d_spatializer_view.elevation_deg;
        let dist = self.auro3d_spatializer_view.distance_m;
        let delay = self.auro3d_spatializer_view.height_layer_delay_ms;
        let bed = self.auro3d_spatializer_view.bed_layer_energy;
        let hgt = self.auro3d_spatializer_view.height_layer_energy;
        let top = self.auro3d_spatializer_view.top_layer_energy;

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
            .insert("height_layer_delay_ms".to_string(), delay);
        self.device_rack_state
            .node_param_values
            .insert("lower_layer".to_string(), bed);
        self.device_rack_state
            .node_param_values
            .insert("height_layer".to_string(), hgt);
        self.device_rack_state
            .node_param_values
            .insert("top_voice".to_string(), top);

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
            .insert("height_layer_delay_ms".to_string(), delay);
        self.inspector_state
            .node_param_values
            .insert("lower_layer".to_string(), bed);
        self.inspector_state
            .node_param_values
            .insert("height_layer".to_string(), hgt);
        self.inspector_state
            .node_param_values
            .insert("top_voice".to_string(), top);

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
            let pid_del = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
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
            if bus.get(pid_del).is_some() {
                bus.set(pid_del, delay);
            }
        }
    }

    pub fn open_auro3d_spatializer_hud(&mut self) {
        self.show_auro3d_spatializer_modal = true;
    }

    pub fn close_auro3d_spatializer_hud(&mut self) {
        self.show_auro3d_spatializer_modal = false;
    }

    pub fn is_auro3d_spatializer_hud_open(&self) -> bool {
        self.show_auro3d_spatializer_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_nhk222_spatializer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_nhk222_spatializer_modal {
            return;
        }

        let mut is_open = self.show_nhk222_spatializer_modal;
        let mut close_modal = false;

        egui::Window::new(
            "🛰 Broadcast Mastering NHK 22.2 Super Hi-Vision Hemispherical Spatializer HUD",
        )
        .id(egui::Id::new("nhk222_spatializer_hud_modal"))
        .open(&mut is_open)
        .default_size([920.0, 600.0])
        .collapsible(false)
        .resizable(true)
        .show(ui.ctx(), |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(
                        "Broadcast Mastering Immersive 22.2 NHK Hemispherical Loudspeaker Dome HUD",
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
            self.nhk222_spatializer_view.show(ui);
        });

        if close_modal {
            is_open = false;
        }
        self.show_nhk222_spatializer_modal = is_open;
        self.sync_nhk222_spatializer_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_nhk222_spatializer_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az = self.nhk222_spatializer_view.azimuth_deg;
        let el = self.nhk222_spatializer_view.elevation_deg;
        let dist = self.nhk222_spatializer_view.distance_m;
        let spread = self.nhk222_spatializer_view.divergence_spread_pct;
        let top = self.nhk222_spatializer_view.top_layer_energy;
        let mid = self.nhk222_spatializer_view.middle_layer_energy;
        let bot = self.nhk222_spatializer_view.bottom_layer_energy;
        let lfe = self.nhk222_spatializer_view.lfe_energy;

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
            .insert("spread_pct".to_string(), spread);
        self.device_rack_state
            .node_param_values
            .insert("top_gain".to_string(), top);
        self.device_rack_state
            .node_param_values
            .insert("mid_gain".to_string(), mid);
        self.device_rack_state
            .node_param_values
            .insert("bottom_gain".to_string(), bot);
        self.device_rack_state
            .node_param_values
            .insert("lfe_sub".to_string(), lfe);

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
            .insert("spread_pct".to_string(), spread);
        self.inspector_state
            .node_param_values
            .insert("top_gain".to_string(), top);
        self.inspector_state
            .node_param_values
            .insert("mid_gain".to_string(), mid);
        self.inspector_state
            .node_param_values
            .insert("bottom_gain".to_string(), bot);
        self.inspector_state
            .node_param_values
            .insert("lfe_sub".to_string(), lfe);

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
            let pid_spread = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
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
            if bus.get(pid_spread).is_some() {
                bus.set(pid_spread, spread);
            }
        }
    }

    pub fn open_nhk222_spatializer_hud(&mut self) {
        self.show_nhk222_spatializer_modal = true;
    }

    pub fn close_nhk222_spatializer_hud(&mut self) {
        self.show_nhk222_spatializer_modal = false;
    }

    pub fn is_nhk222_spatializer_hud_open(&self) -> bool {
        self.show_nhk222_spatializer_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_wfs_array_spatializer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_wfs_array_spatializer_modal {
            return;
        }

        let mut is_open = self.show_wfs_array_spatializer_modal;
        let mut close_modal = false;

        egui::Window::new("🌊 Broadcast Mastering Wave Field Synthesis (WFS) Holographic Linear Array HUD")
            .id(egui::Id::new("wfs_array_spatializer_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Broadcast Mastering Immersive Wave Field Synthesis Holographic Loudspeaker Array HUD")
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
                self.wfs_array_spatializer_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_wfs_array_spatializer_modal = is_open;
        self.sync_wfs_array_spatializer_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_wfs_array_spatializer_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let sx = self.wfs_array_spatializer_view.source_x_m;
        let sy = self.wfs_array_spatializer_view.source_y_m;
        let ch_count = self.wfs_array_spatializer_view.channel_count as f32;
        let alias_hz = self.wfs_array_spatializer_view.spatial_aliasing_cutoff_hz;

        self.device_rack_state
            .node_param_values
            .insert("source_x_m".to_string(), sx);
        self.device_rack_state
            .node_param_values
            .insert("source_y_m".to_string(), sy);
        self.device_rack_state
            .node_param_values
            .insert("array_elements_count".to_string(), ch_count);
        self.device_rack_state
            .node_param_values
            .insert("focused_source_depth_m".to_string(), sy);
        self.device_rack_state
            .node_param_values
            .insert("spatial_aliasing_cut".to_string(), alias_hz);

        self.inspector_state
            .node_param_values
            .insert("source_x_m".to_string(), sx);
        self.inspector_state
            .node_param_values
            .insert("source_y_m".to_string(), sy);
        self.inspector_state
            .node_param_values
            .insert("array_elements_count".to_string(), ch_count);
        self.inspector_state
            .node_param_values
            .insert("focused_source_depth_m".to_string(), sy);
        self.inspector_state
            .node_param_values
            .insert("spatial_aliasing_cut".to_string(), alias_hz);

        if let Some(ref bus) = self.live_param_bus {
            let pid_x = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_y = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_ch = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_al = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_x).is_some() {
                bus.set(pid_x, sx);
            }
            if bus.get(pid_y).is_some() {
                bus.set(pid_y, sy);
            }
            if bus.get(pid_ch).is_some() {
                bus.set(pid_ch, ch_count);
            }
            if bus.get(pid_al).is_some() {
                bus.set(pid_al, alias_hz);
            }
        }
    }

    pub fn open_wfs_array_spatializer_hud(&mut self) {
        self.show_wfs_array_spatializer_modal = true;
    }

    pub fn close_wfs_array_spatializer_hud(&mut self) {
        self.show_wfs_array_spatializer_modal = false;
    }

    pub fn is_wfs_array_spatializer_hud_open(&self) -> bool {
        self.show_wfs_array_spatializer_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_binaural_panner_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_binaural_panner_modal {
            return;
        }

        let mut is_open = self.show_binaural_panner_modal;
        let mut close_modal = false;

        egui::Window::new("🎧 Spatial Binaural HRTF 3D Orbit Spatializer HUD")
            .id(egui::Id::new("binaural_panner_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Head-Related Transfer Function (HRTF) 3D Orbital Sound Panning & Binaural Cues HUD")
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
                self.binaural_panner_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_binaural_panner_modal = is_open;
        self.sync_binaural_panner_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_binaural_panner_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az = self.binaural_panner_view.azimuth_deg;
        let el = self.binaural_panner_view.elevation_deg;
        let dist = self.binaural_panner_view.distance_m;
        let crossfeed = self.binaural_panner_view.crossfeed_percent;
        let itd = self.binaural_panner_view.itd_microseconds;
        let ild = self.binaural_panner_view.ild_db;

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
            .insert("crossfeed_pct".to_string(), crossfeed);
        self.device_rack_state
            .node_param_values
            .insert("itd_us".to_string(), itd);
        self.device_rack_state
            .node_param_values
            .insert("ild_db".to_string(), ild);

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
            .insert("crossfeed_pct".to_string(), crossfeed);
        self.inspector_state
            .node_param_values
            .insert("itd_us".to_string(), itd);
        self.inspector_state
            .node_param_values
            .insert("ild_db".to_string(), ild);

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
            let pid_cross = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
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
            if bus.get(pid_cross).is_some() {
                bus.set(pid_cross, crossfeed);
            }
        }
    }

    pub fn open_binaural_panner_hud(&mut self) {
        self.show_binaural_panner_modal = true;
    }

    pub fn close_binaural_panner_hud(&mut self) {
        self.show_binaural_panner_modal = false;
    }

    pub fn is_binaural_panner_hud_open(&self) -> bool {
        self.show_binaural_panner_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_binaural_brir_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_binaural_brir_modal {
            return;
        }

        let mut is_open = self.show_binaural_brir_modal;
        let mut close_modal = false;

        egui::Window::new("🏛 Multi-Source Binaural Room Impulse Response (BRIR) Acoustic Spatializer HUD")
            .id(egui::Id::new("binaural_brir_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Binaural Room Impulse Response Acoustic Convolution & Early Reflection Reflectogram HUD")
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
                self.binaural_brir_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_binaural_brir_modal = is_open;
        self.sync_binaural_brir_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_binaural_brir_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az = self.binaural_brir_view.azimuth_deg;
        let el = self.binaural_brir_view.elevation_deg;
        let dist = self.binaural_brir_view.distance_m;
        let notch_hz = self.binaural_brir_view.hrtf_pinna_notch_hz;
        let rt60 = self.binaural_brir_view.room_profile.rt60_seconds();
        let direct_ratio = self
            .binaural_brir_view
            .room_profile
            .direct_to_reverberant_ratio_db();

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
            .insert("pinna_notch_hz".to_string(), notch_hz);
        self.device_rack_state
            .node_param_values
            .insert("room_rt60_s".to_string(), rt60);
        self.device_rack_state
            .node_param_values
            .insert("direct_reverb_ratio_db".to_string(), direct_ratio);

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
            .insert("pinna_notch_hz".to_string(), notch_hz);
        self.inspector_state
            .node_param_values
            .insert("room_rt60_s".to_string(), rt60);
        self.inspector_state
            .node_param_values
            .insert("direct_reverb_ratio_db".to_string(), direct_ratio);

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
            let pid_notch = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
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
            if bus.get(pid_notch).is_some() {
                bus.set(pid_notch, notch_hz);
            }
        }
    }

    pub fn open_binaural_brir_hud(&mut self) {
        self.show_binaural_brir_modal = true;
    }

    pub fn close_binaural_brir_hud(&mut self) {
        self.show_binaural_brir_modal = false;
    }

    pub fn is_binaural_brir_hud_open(&self) -> bool {
        self.show_binaural_brir_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_continuous_doppler_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_continuous_doppler_modal {
            return;
        }

        let mut is_open = self.show_continuous_doppler_modal;
        let mut close_modal = false;

        egui::Window::new("🚀 Continuous 3D Kinematic Spatializer & Doppler Shift Engine HUD")
            .id(egui::Id::new("continuous_doppler_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Continuous 3D Dynamic Spatializer & Fractional Delay Doppler Modulation HUD")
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
                self.continuous_doppler_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_continuous_doppler_modal = is_open;
        self.sync_continuous_doppler_hud_state();
    }
}
