use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_continuous_doppler_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let px = self.continuous_doppler_view.pos_x;
        let py = self.continuous_doppler_view.pos_y;
        let pz = self.continuous_doppler_view.pos_z;
        let speed = self.continuous_doppler_view.speed_of_sound_mps;
        let air = self.continuous_doppler_view.air_absorption_coeff;

        self.device_rack_state
            .node_param_values
            .insert("pos_x".to_string(), px);
        self.device_rack_state
            .node_param_values
            .insert("pos_y".to_string(), py);
        self.device_rack_state
            .node_param_values
            .insert("pos_z".to_string(), pz);
        self.device_rack_state
            .node_param_values
            .insert("speed_of_sound".to_string(), speed);
        self.device_rack_state
            .node_param_values
            .insert("air_absorption".to_string(), air);

        self.inspector_state
            .node_param_values
            .insert("pos_x".to_string(), px);
        self.inspector_state
            .node_param_values
            .insert("pos_y".to_string(), py);
        self.inspector_state
            .node_param_values
            .insert("pos_z".to_string(), pz);
        self.inspector_state
            .node_param_values
            .insert("speed_of_sound".to_string(), speed);
        self.inspector_state
            .node_param_values
            .insert("air_absorption".to_string(), air);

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
            let pid_c = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_air = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );

            if bus.get(pid_x).is_some() {
                bus.set(pid_x, px);
            }
            if bus.get(pid_y).is_some() {
                bus.set(pid_y, py);
            }
            if bus.get(pid_z).is_some() {
                bus.set(pid_z, pz);
            }
            if bus.get(pid_c).is_some() {
                bus.set(pid_c, speed);
            }
            if bus.get(pid_air).is_some() {
                bus.set(pid_air, air);
            }
        }
    }

    pub fn open_continuous_doppler_hud(&mut self) {
        self.show_continuous_doppler_modal = true;
    }

    pub fn close_continuous_doppler_hud(&mut self) {
        self.show_continuous_doppler_modal = false;
    }

    pub fn is_continuous_doppler_hud_open(&self) -> bool {
        self.show_continuous_doppler_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_spatial_room_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_spatial_room_modal {
            return;
        }

        let mut is_open = self.show_spatial_room_modal;
        let mut close_modal = false;

        egui::Window::new("🏛️ 3D Shoebox Room Acoustics & Image-Source Reverb HUD")
            .id(egui::Id::new("spatial_room_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("3D Shoebox Acoustic Boundary Reflections & 4-Channel FDN Diffuse Reverb HUD")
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
                self.spatial_room_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_spatial_room_modal = is_open;
        self.sync_spatial_room_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_spatial_room_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let rw = self.spatial_room_view.room_width_m;
        let rd = self.spatial_room_view.room_depth_m;
        let rh = self.spatial_room_view.room_height_m;
        let sx = self.spatial_room_view.source_pos.0;
        let sy = self.spatial_room_view.source_pos.1;
        let sz = self.spatial_room_view.source_pos.2;
        let abs = self.spatial_room_view.active_absorption();

        self.device_rack_state
            .node_param_values
            .insert("room_width".to_string(), rw);
        self.device_rack_state
            .node_param_values
            .insert("room_depth".to_string(), rd);
        self.device_rack_state
            .node_param_values
            .insert("room_height".to_string(), rh);
        self.device_rack_state
            .node_param_values
            .insert("source_x".to_string(), sx);
        self.device_rack_state
            .node_param_values
            .insert("source_y".to_string(), sy);
        self.device_rack_state
            .node_param_values
            .insert("source_z".to_string(), sz);
        self.device_rack_state
            .node_param_values
            .insert("wall_absorption".to_string(), abs);

        self.inspector_state
            .node_param_values
            .insert("room_width".to_string(), rw);
        self.inspector_state
            .node_param_values
            .insert("room_depth".to_string(), rd);
        self.inspector_state
            .node_param_values
            .insert("room_height".to_string(), rh);
        self.inspector_state
            .node_param_values
            .insert("source_x".to_string(), sx);
        self.inspector_state
            .node_param_values
            .insert("source_y".to_string(), sy);
        self.inspector_state
            .node_param_values
            .insert("source_z".to_string(), sz);
        self.inspector_state
            .node_param_values
            .insert("wall_absorption".to_string(), abs);

        if let Some(ref bus) = self.live_param_bus {
            let pid_rw = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_rd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_rh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_sx = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_sy = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_sz = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );
            let pid_abs = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 6,
            );

            if bus.get(pid_rw).is_some() {
                bus.set(pid_rw, rw);
            }
            if bus.get(pid_rd).is_some() {
                bus.set(pid_rd, rd);
            }
            if bus.get(pid_rh).is_some() {
                bus.set(pid_rh, rh);
            }
            if bus.get(pid_sx).is_some() {
                bus.set(pid_sx, sx);
            }
            if bus.get(pid_sy).is_some() {
                bus.set(pid_sy, sy);
            }
            if bus.get(pid_sz).is_some() {
                bus.set(pid_sz, sz);
            }
            if bus.get(pid_abs).is_some() {
                bus.set(pid_abs, abs);
            }
        }
    }

    pub fn open_spatial_room_hud(&mut self) {
        self.show_spatial_room_modal = true;
    }

    pub fn close_spatial_room_hud(&mut self) {
        self.show_spatial_room_modal = false;
    }

    pub fn is_spatial_room_hud_open(&self) -> bool {
        self.show_spatial_room_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_rotary_doppler_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_rotary_doppler_modal {
            return;
        }

        let mut is_open = self.show_rotary_doppler_modal;
        let mut close_modal = false;

        egui::Window::new("🌪️ Stereo Rotary Doppler & Acoustic Cabinet HUD")
            .id(egui::Id::new("rotary_doppler_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Stereo Rotary Speaker Dual-Rotor Horn/Drum Doppler Acceleration & Dual-Mic Distance HUD")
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
                self.rotary_doppler_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_rotary_doppler_modal = is_open;
        self.sync_rotary_doppler_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_rotary_doppler_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let horn_spd = self.rotary_doppler_view.horn_speed_rpm;
        let drum_spd = self.rotary_doppler_view.drum_speed_rpm;
        let mic_ang = self.rotary_doppler_view.mic_angle_deg;
        let mic_dist = self.rotary_doppler_view.mic_distance_m;
        let bal = self.rotary_doppler_view.horn_drum_balance;
        let drive = self.rotary_doppler_view.tube_drive_percent;

        self.device_rack_state
            .node_param_values
            .insert("horn_speed_rpm".to_string(), horn_spd);
        self.device_rack_state
            .node_param_values
            .insert("drum_speed_rpm".to_string(), drum_spd);
        self.device_rack_state
            .node_param_values
            .insert("mic_angle_deg".to_string(), mic_ang);
        self.device_rack_state
            .node_param_values
            .insert("mic_distance_m".to_string(), mic_dist);
        self.device_rack_state
            .node_param_values
            .insert("horn_drum_balance".to_string(), bal);
        self.device_rack_state
            .node_param_values
            .insert("tube_drive_percent".to_string(), drive);

        self.inspector_state
            .node_param_values
            .insert("horn_speed_rpm".to_string(), horn_spd);
        self.inspector_state
            .node_param_values
            .insert("drum_speed_rpm".to_string(), drum_spd);
        self.inspector_state
            .node_param_values
            .insert("mic_angle_deg".to_string(), mic_ang);
        self.inspector_state
            .node_param_values
            .insert("mic_distance_m".to_string(), mic_dist);
        self.inspector_state
            .node_param_values
            .insert("horn_drum_balance".to_string(), bal);
        self.inspector_state
            .node_param_values
            .insert("tube_drive_percent".to_string(), drive);

        if let Some(ref bus) = self.live_param_bus {
            let pid_horn = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_drum = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_ang = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_dist = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_bal = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_drv = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_horn).is_some() {
                bus.set(pid_horn, horn_spd);
            }
            if bus.get(pid_drum).is_some() {
                bus.set(pid_drum, drum_spd);
            }
            if bus.get(pid_ang).is_some() {
                bus.set(pid_ang, mic_ang);
            }
            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, mic_dist);
            }
            if bus.get(pid_bal).is_some() {
                bus.set(pid_bal, bal);
            }
            if bus.get(pid_drv).is_some() {
                bus.set(pid_drv, drive);
            }
        }
    }

    pub fn open_rotary_doppler_hud(&mut self) {
        self.show_rotary_doppler_modal = true;
    }

    pub fn close_rotary_doppler_hud(&mut self) {
        self.show_rotary_doppler_modal = false;
    }

    pub fn is_rotary_doppler_hud_open(&self) -> bool {
        self.show_rotary_doppler_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_raytraced_reverb_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_raytraced_reverb_modal {
            return;
        }

        let mut is_open = self.show_raytraced_reverb_modal;
        let mut close_modal = false;

        egui::Window::new("⚡ Acoustic Early Reflections Raytracer & Binaural HUD")
            .id(egui::Id::new("raytraced_reverb_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Acoustic Early Reflections Stochastic Raytracer & Binaural Distance Attenuation HUD")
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
                self.raytraced_reverb_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_raytraced_reverb_modal = is_open;
        self.sync_raytraced_reverb_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_raytraced_reverb_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let r_len = self.raytraced_reverb_view.room_dimensions_m.0;
        let r_wid = self.raytraced_reverb_view.room_dimensions_m.1;
        let r_hgt = self.raytraced_reverb_view.room_dimensions_m.2;
        let s_x = self.raytraced_reverb_view.source_pos.0;
        let s_y = self.raytraced_reverb_view.source_pos.1;
        let l_x = self.raytraced_reverb_view.listener_pos.0;
        let l_y = self.raytraced_reverb_view.listener_pos.1;
        let air = self.raytraced_reverb_view.air_damping_absorption;

        self.device_rack_state
            .node_param_values
            .insert("room_length".to_string(), r_len);
        self.device_rack_state
            .node_param_values
            .insert("room_width".to_string(), r_wid);
        self.device_rack_state
            .node_param_values
            .insert("room_height".to_string(), r_hgt);
        self.device_rack_state
            .node_param_values
            .insert("source_x".to_string(), s_x);
        self.device_rack_state
            .node_param_values
            .insert("source_y".to_string(), s_y);
        self.device_rack_state
            .node_param_values
            .insert("listener_x".to_string(), l_x);
        self.device_rack_state
            .node_param_values
            .insert("listener_y".to_string(), l_y);
        self.device_rack_state
            .node_param_values
            .insert("air_damping".to_string(), air);

        self.inspector_state
            .node_param_values
            .insert("room_length".to_string(), r_len);
        self.inspector_state
            .node_param_values
            .insert("room_width".to_string(), r_wid);
        self.inspector_state
            .node_param_values
            .insert("room_height".to_string(), r_hgt);
        self.inspector_state
            .node_param_values
            .insert("source_x".to_string(), s_x);
        self.inspector_state
            .node_param_values
            .insert("source_y".to_string(), s_y);
        self.inspector_state
            .node_param_values
            .insert("listener_x".to_string(), l_x);
        self.inspector_state
            .node_param_values
            .insert("listener_y".to_string(), l_y);
        self.inspector_state
            .node_param_values
            .insert("air_damping".to_string(), air);

        if let Some(ref bus) = self.live_param_bus {
            let pid_len = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_wid = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_hgt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_sx = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_sy = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_lx = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );
            let pid_ly = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 6,
            );
            let pid_air = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 7,
            );

            if bus.get(pid_len).is_some() {
                bus.set(pid_len, r_len);
            }
            if bus.get(pid_wid).is_some() {
                bus.set(pid_wid, r_wid);
            }
            if bus.get(pid_hgt).is_some() {
                bus.set(pid_hgt, r_hgt);
            }
            if bus.get(pid_sx).is_some() {
                bus.set(pid_sx, s_x);
            }
            if bus.get(pid_sy).is_some() {
                bus.set(pid_sy, s_y);
            }
            if bus.get(pid_lx).is_some() {
                bus.set(pid_lx, l_x);
            }
            if bus.get(pid_ly).is_some() {
                bus.set(pid_ly, l_y);
            }
            if bus.get(pid_air).is_some() {
                bus.set(pid_air, air);
            }
        }
    }

    pub fn open_raytraced_reverb_hud(&mut self) {
        self.show_raytraced_reverb_modal = true;
    }

    pub fn close_raytraced_reverb_hud(&mut self) {
        self.show_raytraced_reverb_modal = false;
    }

    pub fn is_raytraced_reverb_hud_open(&self) -> bool {
        self.show_raytraced_reverb_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_atmos_surround_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_atmos_surround_modal {
            return;
        }

        let mut is_open = self.show_atmos_surround_modal;
        let mut close_modal = false;

        egui::Window::new("🌌 7.1.4 Dolby Atmos 3D Immersive Bed & Object Radar HUD")
            .id(egui::Id::new("atmos_surround_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Master Broadcast 7.1.4 Dolby Atmos 3D Immersive Bed & Object Panning Radar HUD")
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
                self.atmos_surround_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_atmos_surround_modal = is_open;
        self.sync_atmos_surround_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_atmos_surround_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let obj_x = self.atmos_surround_view.object_x;
        let obj_y = self.atmos_surround_view.object_y;
        let obj_z = self.atmos_surround_view.object_z_height;
        let spread = self.atmos_surround_view.object_size_spread;
        let lfe_gain = self.atmos_surround_view.lfe_send_gain_db;

        self.device_rack_state
            .node_param_values
            .insert("object_x".to_string(), obj_x);
        self.device_rack_state
            .node_param_values
            .insert("object_y".to_string(), obj_y);
        self.device_rack_state
            .node_param_values
            .insert("object_z_height".to_string(), obj_z);
        self.device_rack_state
            .node_param_values
            .insert("object_size_spread".to_string(), spread);
        self.device_rack_state
            .node_param_values
            .insert("lfe_send_gain_db".to_string(), lfe_gain);
        self.device_rack_state
            .node_param_values
            .insert("surround_azimuth".to_string(), obj_x * 180.0);
        self.device_rack_state
            .node_param_values
            .insert("height_elevation".to_string(), obj_z * 90.0);
        self.device_rack_state
            .node_param_values
            .insert("divergence_spread".to_string(), spread * 0.01);
        self.device_rack_state
            .node_param_values
            .insert("lfe_send_level".to_string(), lfe_gain);

        self.inspector_state
            .node_param_values
            .insert("object_x".to_string(), obj_x);
        self.inspector_state
            .node_param_values
            .insert("object_y".to_string(), obj_y);
        self.inspector_state
            .node_param_values
            .insert("object_z_height".to_string(), obj_z);
        self.inspector_state
            .node_param_values
            .insert("object_size_spread".to_string(), spread);
        self.inspector_state
            .node_param_values
            .insert("lfe_send_gain_db".to_string(), lfe_gain);
        self.inspector_state
            .node_param_values
            .insert("surround_azimuth".to_string(), obj_x * 180.0);
        self.inspector_state
            .node_param_values
            .insert("height_elevation".to_string(), obj_z * 90.0);
        self.inspector_state
            .node_param_values
            .insert("divergence_spread".to_string(), spread * 0.01);
        self.inspector_state
            .node_param_values
            .insert("lfe_send_level".to_string(), lfe_gain);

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
            let pid_spr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_lfe = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );

            if bus.get(pid_x).is_some() {
                bus.set(pid_x, obj_x);
            }
            if bus.get(pid_y).is_some() {
                bus.set(pid_y, obj_y);
            }
            if bus.get(pid_z).is_some() {
                bus.set(pid_z, obj_z);
            }
            if bus.get(pid_spr).is_some() {
                bus.set(pid_spr, spread);
            }
            if bus.get(pid_lfe).is_some() {
                bus.set(pid_lfe, lfe_gain);
            }
        }
    }

    pub fn open_atmos_surround_hud(&mut self) {
        self.show_atmos_surround_modal = true;
    }

    pub fn close_atmos_surround_hud(&mut self) {
        self.show_atmos_surround_modal = false;
    }

    pub fn is_atmos_surround_hud_open(&self) -> bool {
        self.show_atmos_surround_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_atmos_proximity_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_atmos_proximity_modal {
            return;
        }

        let mut is_open = self.show_atmos_proximity_modal;
        let mut close_modal = false;

        egui::Window::new("📡 3D 7.1.4 Dolby Atmos Spherical Proximity HUD")
            .id(egui::Id::new("atmos_proximity_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Broadcast Mastering Immersive 3D 7.1.4 Dolby Atmos Binaural Distance Compensation HUD")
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
                self.atmos_proximity_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_atmos_proximity_modal = is_open;
        self.sync_atmos_proximity_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_atmos_proximity_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let dist = self.atmos_proximity_view.distance_m;
        let az = self.atmos_proximity_view.azimuth_deg;
        let el = self.atmos_proximity_view.elevation_deg;
        let bass = self.atmos_proximity_view.proximity_bass_boost_db;
        let air = self.atmos_proximity_view.air_absorption_loss_db;
        let itd = self.atmos_proximity_view.itd_us;

        self.device_rack_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.device_rack_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.device_rack_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.device_rack_state
            .node_param_values
            .insert("proximity_bass_boost_db".to_string(), bass);
        self.device_rack_state
            .node_param_values
            .insert("air_absorption_loss_db".to_string(), air);
        self.device_rack_state
            .node_param_values
            .insert("air_absorption_hf_loss_db".to_string(), air);
        self.device_rack_state
            .node_param_values
            .insert("itd_spread".to_string(), (itd / 700.0).clamp(0.0, 1.0));

        self.inspector_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.inspector_state
            .node_param_values
            .insert("azimuth_deg".to_string(), az);
        self.inspector_state
            .node_param_values
            .insert("elevation_deg".to_string(), el);
        self.inspector_state
            .node_param_values
            .insert("proximity_bass_boost_db".to_string(), bass);
        self.inspector_state
            .node_param_values
            .insert("air_absorption_loss_db".to_string(), air);
        self.inspector_state
            .node_param_values
            .insert("air_absorption_hf_loss_db".to_string(), air);
        self.inspector_state
            .node_param_values
            .insert("itd_spread".to_string(), (itd / 700.0).clamp(0.0, 1.0));

        if let Some(ref bus) = self.live_param_bus {
            let pid_dist = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_az = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_el = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_bass = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_air = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_itd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, dist);
            }
            if bus.get(pid_az).is_some() {
                bus.set(pid_az, az);
            }
            if bus.get(pid_el).is_some() {
                bus.set(pid_el, el);
            }
            if bus.get(pid_bass).is_some() {
                bus.set(pid_bass, bass);
            }
            if bus.get(pid_air).is_some() {
                bus.set(pid_air, air);
            }
            if bus.get(pid_itd).is_some() {
                bus.set(pid_itd, itd);
            }
        }
    }

    pub fn open_atmos_proximity_hud(&mut self) {
        self.show_atmos_proximity_modal = true;
    }

    pub fn close_atmos_proximity_hud(&mut self) {
        self.show_atmos_proximity_modal = false;
    }

    pub fn is_atmos_proximity_hud_open(&self) -> bool {
        self.show_atmos_proximity_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_mpegh_trajectory_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_mpegh_trajectory_modal {
            return;
        }

        let mut is_open = self.show_mpegh_trajectory_modal;
        let mut close_modal = false;

        egui::Window::new("💫 MPEG-H 3D Dynamic Object Trajectory HUD")
            .id(egui::Id::new("mpegh_trajectory_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Broadcast Mastering Immersive MPEG-H 3D Dynamic Object-Based Audio Trajectory Panner HUD")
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
                self.mpegh_trajectory_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_mpegh_trajectory_modal = is_open;
        self.sync_mpegh_trajectory_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_mpegh_trajectory_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az = self.mpegh_trajectory_view.azimuth_deg;
        let el = self.mpegh_trajectory_view.elevation_deg;
        let dist = self.mpegh_trajectory_view.distance_m;
        let spd = self.mpegh_trajectory_view.trajectory_speed_hz;
        let spr = self.mpegh_trajectory_view.object_spread;
        let foc = self.mpegh_trajectory_view.vbap_energy_focus;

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
            .insert("trajectory_speed_hz".to_string(), spd);
        self.device_rack_state
            .node_param_values
            .insert("object_spread".to_string(), spr);
        self.device_rack_state
            .node_param_values
            .insert("vbap_energy_focus".to_string(), foc);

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
            .insert("trajectory_speed_hz".to_string(), spd);
        self.inspector_state
            .node_param_values
            .insert("object_spread".to_string(), spr);
        self.inspector_state
            .node_param_values
            .insert("vbap_energy_focus".to_string(), foc);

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
            let pid_spd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_spr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_foc = summoner_core::param_bus::ParamId(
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
            if bus.get(pid_spd).is_some() {
                bus.set(pid_spd, spd);
            }
            if bus.get(pid_spr).is_some() {
                bus.set(pid_spr, spr);
            }
            if bus.get(pid_foc).is_some() {
                bus.set(pid_foc, foc);
            }
        }
    }

    pub fn open_mpegh_trajectory_hud(&mut self) {
        self.show_mpegh_trajectory_modal = true;
    }

    pub fn close_mpegh_trajectory_hud(&mut self) {
        self.show_mpegh_trajectory_modal = false;
    }

    pub fn is_mpegh_trajectory_hud_open(&self) -> bool {
        self.show_mpegh_trajectory_modal
    }
}
