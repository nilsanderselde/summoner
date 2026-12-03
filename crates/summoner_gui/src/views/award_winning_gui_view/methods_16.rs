use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_comb_resonator_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let base_f = self.comb_resonator_view.base_frequency_hz;
        let fb = self.comb_resonator_view.feedback_pct;
        let damp = self.comb_resonator_view.dampening_hz;
        let spread = self.comb_resonator_view.stereo_spread_pct;

        self.device_rack_state
            .node_param_values
            .insert("base_frequency_hz".to_string(), base_f);
        self.device_rack_state
            .node_param_values
            .insert("feedback_pct".to_string(), fb);
        self.device_rack_state
            .node_param_values
            .insert("dampening_hz".to_string(), damp);
        self.device_rack_state
            .node_param_values
            .insert("stereo_spread_pct".to_string(), spread);

        self.inspector_state
            .node_param_values
            .insert("base_frequency_hz".to_string(), base_f);
        self.inspector_state
            .node_param_values
            .insert("feedback_pct".to_string(), fb);
        self.inspector_state
            .node_param_values
            .insert("dampening_hz".to_string(), damp);
        self.inspector_state
            .node_param_values
            .insert("stereo_spread_pct".to_string(), spread);

        if let Some(ref bus) = self.live_param_bus {
            let pid_f = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_fb = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dmp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_spd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_f).is_some() {
                bus.set(pid_f, base_f);
            }
            if bus.get(pid_fb).is_some() {
                bus.set(pid_fb, fb);
            }
            if bus.get(pid_dmp).is_some() {
                bus.set(pid_dmp, damp);
            }
            if bus.get(pid_spd).is_some() {
                bus.set(pid_spd, spread);
            }
        }
    }

    pub fn open_comb_resonator_hud(&mut self) {
        self.show_comb_resonator_modal = true;
    }

    pub fn close_comb_resonator_hud(&mut self) {
        self.show_comb_resonator_modal = false;
    }

    pub fn is_comb_resonator_hud_open(&self) -> bool {
        self.show_comb_resonator_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_wavefront_reflection_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_wavefront_reflection_modal {
            return;
        }

        let mut is_open = self.show_wavefront_reflection_modal;
        let mut close_modal = false;

        egui::Window::new("🌊 Neural Acoustic Wavefront Boundary Reflection Raytracing HUD")
            .id(egui::Id::new("wavefront_reflection_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Neural Acoustic Wavefront Boundary Reflection Raytracing & Early Reflection Impulse Decay HUD")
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
                self.wavefront_reflection_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_wavefront_reflection_modal = is_open;
        self.sync_wavefront_reflection_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_wavefront_reflection_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let scattering = self.wavefront_reflection_view.surface_scattering_coeff;
        let absorption = self.wavefront_reflection_view.boundary_absorption_alpha;
        let neural_depth = self.wavefront_reflection_view.neural_kernel_depth;
        let ray_count = self.wavefront_reflection_view.ray_count as f32;

        self.device_rack_state
            .node_param_values
            .insert("surface_scattering_coeff".to_string(), scattering);
        self.device_rack_state
            .node_param_values
            .insert("boundary_absorption_alpha".to_string(), absorption);
        self.device_rack_state
            .node_param_values
            .insert("neural_kernel_depth".to_string(), neural_depth);
        self.device_rack_state
            .node_param_values
            .insert("ray_count".to_string(), ray_count);

        self.inspector_state
            .node_param_values
            .insert("surface_scattering_coeff".to_string(), scattering);
        self.inspector_state
            .node_param_values
            .insert("boundary_absorption_alpha".to_string(), absorption);
        self.inspector_state
            .node_param_values
            .insert("neural_kernel_depth".to_string(), neural_depth);
        self.inspector_state
            .node_param_values
            .insert("ray_count".to_string(), ray_count);

        if let Some(ref bus) = self.live_param_bus {
            let pid_scat = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_abs = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_depth = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_rays = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_scat).is_some() {
                bus.set(pid_scat, scattering);
            }
            if bus.get(pid_abs).is_some() {
                bus.set(pid_abs, absorption);
            }
            if bus.get(pid_depth).is_some() {
                bus.set(pid_depth, neural_depth);
            }
            if bus.get(pid_rays).is_some() {
                bus.set(pid_rays, ray_count);
            }
        }
    }

    pub fn open_wavefront_reflection_hud(&mut self) {
        self.show_wavefront_reflection_modal = true;
    }

    pub fn close_wavefront_reflection_hud(&mut self) {
        self.show_wavefront_reflection_modal = false;
    }

    pub fn is_wavefront_reflection_hud_open(&self) -> bool {
        self.show_wavefront_reflection_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_diffractive_propagation_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_diffractive_propagation_modal {
            return;
        }

        let mut is_open = self.show_diffractive_propagation_modal;
        let mut close_modal = false;

        egui::Window::new("📐 Neural Acoustic Diffractive Spherical Wave Propagation HUD")
            .id(egui::Id::new("diffractive_propagation_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Neural Acoustic Continuous Latent Diffractive Spherical Wave Propagation & Shadow Zone Spectrum HUD")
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
                self.diffractive_propagation_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_diffractive_propagation_modal = is_open;
        self.sync_diffractive_propagation_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_diffractive_propagation_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let angle = self.diffractive_propagation_view.diffraction_angle_deg;
        let dist = self.diffractive_propagation_view.source_distance_m;
        let absorption = self.diffractive_propagation_view.boundary_absorption_alpha;
        let wedge = self.diffractive_propagation_view.edge_wedge_angle_deg;

        self.device_rack_state
            .node_param_values
            .insert("diffraction_angle_deg".to_string(), angle);
        self.device_rack_state
            .node_param_values
            .insert("source_distance_m".to_string(), dist);
        self.device_rack_state
            .node_param_values
            .insert("boundary_absorption_alpha".to_string(), absorption);
        self.device_rack_state
            .node_param_values
            .insert("edge_wedge_angle_deg".to_string(), wedge);

        self.inspector_state
            .node_param_values
            .insert("diffraction_angle_deg".to_string(), angle);
        self.inspector_state
            .node_param_values
            .insert("source_distance_m".to_string(), dist);
        self.inspector_state
            .node_param_values
            .insert("boundary_absorption_alpha".to_string(), absorption);
        self.inspector_state
            .node_param_values
            .insert("edge_wedge_angle_deg".to_string(), wedge);

        if let Some(ref bus) = self.live_param_bus {
            let pid_ang = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_dst = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_abs = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_wdg = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_ang).is_some() {
                bus.set(pid_ang, angle);
            }
            if bus.get(pid_dst).is_some() {
                bus.set(pid_dst, dist);
            }
            if bus.get(pid_abs).is_some() {
                bus.set(pid_abs, absorption);
            }
            if bus.get(pid_wdg).is_some() {
                bus.set(pid_wdg, wedge);
            }
        }
    }

    pub fn open_diffractive_propagation_hud(&mut self) {
        self.show_diffractive_propagation_modal = true;
    }

    pub fn close_diffractive_propagation_hud(&mut self) {
        self.show_diffractive_propagation_modal = false;
    }

    pub fn is_diffractive_propagation_hud_open(&self) -> bool {
        self.show_diffractive_propagation_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_membrane_resonator_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_membrane_resonator_modal {
            return;
        }

        let mut is_open = self.show_membrane_resonator_modal;
        let mut close_modal = false;

        egui::Window::new("🥁 Physical Modeling Acoustic Membrane Resonator HUD")
            .id(egui::Id::new("membrane_resonator_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Physical Modeling Acoustic Membrane Percussion & Strike Velocity Resonance HUD")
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
                self.membrane_resonator_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_membrane_resonator_modal = is_open;
        self.sync_membrane_resonator_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_membrane_resonator_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let strike_pos = (self.membrane_resonator_view.strike_pos_norm.0.powi(2)
            + self.membrane_resonator_view.strike_pos_norm.1.powi(2))
        .sqrt()
        .min(1.0);
        let tension = self.membrane_resonator_view.membrane_tension_nm;
        let vel = self.membrane_resonator_view.strike_velocity;
        let rim = self.membrane_resonator_view.rim_shot_coupling;

        self.device_rack_state
            .node_param_values
            .insert("radial_strike_pos".to_string(), strike_pos);
        self.device_rack_state
            .node_param_values
            .insert("membrane_tension_n".to_string(), tension);
        self.device_rack_state
            .node_param_values
            .insert("strike_velocity".to_string(), vel);
        self.device_rack_state
            .node_param_values
            .insert("rim_shot_mix".to_string(), rim);

        self.inspector_state
            .node_param_values
            .insert("radial_strike_pos".to_string(), strike_pos);
        self.inspector_state
            .node_param_values
            .insert("membrane_tension_n".to_string(), tension);
        self.inspector_state
            .node_param_values
            .insert("strike_velocity".to_string(), vel);
        self.inspector_state
            .node_param_values
            .insert("rim_shot_mix".to_string(), rim);

        if let Some(ref bus) = self.live_param_bus {
            let pid_pos = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_ten = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_vel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_rim = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_pos).is_some() {
                bus.set(pid_pos, strike_pos);
            }
            if bus.get(pid_ten).is_some() {
                bus.set(pid_ten, tension);
            }
            if bus.get(pid_vel).is_some() {
                bus.set(pid_vel, vel);
            }
            if bus.get(pid_rim).is_some() {
                bus.set(pid_rim, rim);
            }
        }
    }

    pub fn open_membrane_resonator_hud(&mut self) {
        self.show_membrane_resonator_modal = true;
    }

    pub fn close_membrane_resonator_hud(&mut self) {
        self.show_membrane_resonator_modal = false;
    }

    pub fn is_membrane_resonator_hud_open(&self) -> bool {
        self.show_membrane_resonator_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_membrane_plate_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_membrane_plate_modal {
            return;
        }

        let mut is_open = self.show_membrane_plate_modal;
        let mut close_modal = false;

        egui::Window::new("🍽 Physical Modeling Coupled Membrane & Plate Resonator HUD")
            .id(egui::Id::new("membrane_plate_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Physical Modeling Acoustic Membrane/Plate Percussion & Boundary Strike Impedance HUD")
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
                self.membrane_plate_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_membrane_plate_modal = is_open;
        self.sync_membrane_plate_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_membrane_plate_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let thick = self.membrane_plate_view.thickness_mm;
        let tension = self.membrane_plate_view.tension_nm;
        let hardness = self.membrane_plate_view.mallet_hardness;
        let aspect = self.membrane_plate_view.aspect_ratio;

        self.device_rack_state
            .node_param_values
            .insert("thickness_mm".to_string(), thick);
        self.device_rack_state
            .node_param_values
            .insert("tension_nm".to_string(), tension);
        self.device_rack_state
            .node_param_values
            .insert("mallet_hardness".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("aspect_ratio".to_string(), aspect);

        self.inspector_state
            .node_param_values
            .insert("thickness_mm".to_string(), thick);
        self.inspector_state
            .node_param_values
            .insert("tension_nm".to_string(), tension);
        self.inspector_state
            .node_param_values
            .insert("mallet_hardness".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("aspect_ratio".to_string(), aspect);

        if let Some(ref bus) = self.live_param_bus {
            let pid_thk = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_ten = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_hrd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_asp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_thk).is_some() {
                bus.set(pid_thk, thick);
            }
            if bus.get(pid_ten).is_some() {
                bus.set(pid_ten, tension);
            }
            if bus.get(pid_hrd).is_some() {
                bus.set(pid_hrd, hardness);
            }
            if bus.get(pid_asp).is_some() {
                bus.set(pid_asp, aspect);
            }
        }
    }

    pub fn open_membrane_plate_hud(&mut self) {
        self.show_membrane_plate_modal = true;
    }

    pub fn close_membrane_plate_hud(&mut self) {
        self.show_membrane_plate_modal = false;
    }

    pub fn is_membrane_plate_hud_open(&self) -> bool {
        self.show_membrane_plate_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_idiophone_spectrum_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_idiophone_spectrum_modal {
            return;
        }

        let mut is_open = self.show_idiophone_spectrum_modal;
        let mut close_modal = false;

        egui::Window::new("🎵 Physical Modeling Idiophone Resonator Bank & Spectrum HUD")
            .id(egui::Id::new("idiophone_spectrum_hud_modal"))
            .open(&mut is_open)
            .default_size([880.0, 560.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Physical Modeling Struck Idiophone Resonator Bank & Mallet Dynamics HUD")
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
                self.idiophone_spectrum_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_idiophone_spectrum_modal = is_open;
        self.sync_idiophone_spectrum_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_idiophone_spectrum_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let hardness = self.idiophone_spectrum_view.mallet_hardness;
        let velocity = self.idiophone_spectrum_view.strike_velocity;
        let position = self.idiophone_spectrum_view.strike_position;
        let tube_mix = self.idiophone_spectrum_view.resonator_tube_mix;

        self.device_rack_state
            .node_param_values
            .insert("mallet_hardness".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("strike_velocity".to_string(), velocity);
        self.device_rack_state
            .node_param_values
            .insert("strike_position".to_string(), position);
        self.device_rack_state
            .node_param_values
            .insert("resonator_tube_mix".to_string(), tube_mix);

        self.inspector_state
            .node_param_values
            .insert("mallet_hardness".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("strike_velocity".to_string(), velocity);
        self.inspector_state
            .node_param_values
            .insert("strike_position".to_string(), position);
        self.inspector_state
            .node_param_values
            .insert("resonator_tube_mix".to_string(), tube_mix);

        if let Some(ref bus) = self.live_param_bus {
            let pid_hrd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_vel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_pos = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_tub = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_hrd).is_some() {
                bus.set(pid_hrd, hardness);
            }
            if bus.get(pid_vel).is_some() {
                bus.set(pid_vel, velocity);
            }
            if bus.get(pid_pos).is_some() {
                bus.set(pid_pos, position);
            }
            if bus.get(pid_tub).is_some() {
                bus.set(pid_tub, tube_mix);
            }
        }
    }

    pub fn open_idiophone_spectrum_hud(&mut self) {
        self.show_idiophone_spectrum_modal = true;
    }

    pub fn close_idiophone_spectrum_hud(&mut self) {
        self.show_idiophone_spectrum_modal = false;
    }

    pub fn is_idiophone_spectrum_hud_open(&self) -> bool {
        self.show_idiophone_spectrum_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_sonar_hydrophone_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_sonar_hydrophone_modal {
            return;
        }

        let mut is_open = self.show_sonar_hydrophone_modal;
        let mut close_modal = false;

        egui::Window::new("🌊 Physical Modeling Underwater Sonar & Hydrophone Cavitation HUD")
            .id(egui::Id::new("sonar_hydrophone_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Physical Modeling Underwater Acoustic Sonar & Ocean Hydrophone Cavitation HUD")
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
                self.sonar_hydrophone_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_sonar_hydrophone_modal = is_open;
        self.sync_sonar_hydrophone_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_sonar_hydrophone_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let depth = self.sonar_hydrophone_view.depth_m;
        let temp = self.sonar_hydrophone_view.water_temp_c;
        let salinity = self.sonar_hydrophone_view.salinity_ppt;
        let cavitation = self.sonar_hydrophone_view.cavitation_index;

        self.device_rack_state
            .node_param_values
            .insert("depth_m".to_string(), depth);
        self.device_rack_state
            .node_param_values
            .insert("water_temp_c".to_string(), temp);
        self.device_rack_state
            .node_param_values
            .insert("salinity_ppt".to_string(), salinity);
        self.device_rack_state
            .node_param_values
            .insert("cavitation_index".to_string(), cavitation);

        self.inspector_state
            .node_param_values
            .insert("depth_m".to_string(), depth);
        self.inspector_state
            .node_param_values
            .insert("water_temp_c".to_string(), temp);
        self.inspector_state
            .node_param_values
            .insert("salinity_ppt".to_string(), salinity);
        self.inspector_state
            .node_param_values
            .insert("cavitation_index".to_string(), cavitation);

        if let Some(ref bus) = self.live_param_bus {
            let pid_dep = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_tmp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_sal = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_cav = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_dep).is_some() {
                bus.set(pid_dep, depth);
            }
            if bus.get(pid_tmp).is_some() {
                bus.set(pid_tmp, temp);
            }
            if bus.get(pid_sal).is_some() {
                bus.set(pid_sal, salinity);
            }
            if bus.get(pid_cav).is_some() {
                bus.set(pid_cav, cavitation);
            }
        }
    }

    pub fn open_sonar_hydrophone_hud(&mut self) {
        self.show_sonar_hydrophone_modal = true;
    }

    pub fn close_sonar_hydrophone_hud(&mut self) {
        self.show_sonar_hydrophone_modal = false;
    }

    pub fn is_sonar_hydrophone_hud_open(&self) -> bool {
        self.show_sonar_hydrophone_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_hoa5_binaural_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_hoa5_binaural_modal {
            return;
        }

        let mut is_open = self.show_hoa5_binaural_modal;
        let mut close_modal = false;

        egui::Window::new("🌐 Broadcast Mastering 5th-Order Ambisonics HOA5 Binaural HUD")
            .id(egui::Id::new("hoa5_binaural_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Broadcast Mastering Immersive 5th-Order (36-Channel) Higher-Order Ambisonics Spherical Virtualizer HUD")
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
                self.hoa5_binaural_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_hoa5_binaural_modal = is_open;
        self.sync_hoa5_binaural_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_hoa5_binaural_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let az = self.hoa5_binaural_view.azimuth_deg;
        let el = self.hoa5_binaural_view.elevation_deg;
        let dist = self.hoa5_binaural_view.distance_m;
        let focus = self.hoa5_binaural_view.energy_focus;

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
            .insert("energy_focus".to_string(), focus);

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
            .insert("energy_focus".to_string(), focus);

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
        }
    }

    pub fn open_hoa5_binaural_hud(&mut self) {
        self.show_hoa5_binaural_modal = true;
    }

    pub fn close_hoa5_binaural_hud(&mut self) {
        self.show_hoa5_binaural_modal = false;
    }

    pub fn is_hoa5_binaural_hud_open(&self) -> bool {
        self.show_hoa5_binaural_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_mpegh_3d_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_mpegh_3d_modal {
            return;
        }

        let mut is_open = self.show_mpegh_3d_modal;
        let mut close_modal = false;

        egui::Window::new("🎧 Broadcast Mastering Immersive MPEG-H 3D Spatializer HUD")
            .id(egui::Id::new("mpegh_3d_hud_modal"))
            .open(&mut is_open)
            .default_size([920.0, 600.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Broadcast Mastering Immersive MPEG-H 3D Audio Object Metadata Spatializer HUD")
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
                self.mpegh_3d_spatializer_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_mpegh_3d_modal = is_open;
        self.sync_mpegh_3d_hud_state();
    }
}
