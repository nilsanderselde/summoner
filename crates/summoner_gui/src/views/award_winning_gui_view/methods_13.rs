use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub(super) fn show_tonewheel_organ_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_tonewheel_organ_modal {
            return;
        }

        let mut is_open = self.show_tonewheel_organ_modal;
        let mut close_modal = false;

        egui::Window::new("🎹 9-Drawbar Harmonic Register & Tonewheel Organ Console HUD")
            .id(egui::Id::new("tonewheel_organ_hud_modal"))
            .open(&mut is_open)
            .default_size([820.0, 560.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Electromechanical 91-Wheel Magnetic Induction, Scanner Vibrato/Chorus & Harmonic Percussion HUD")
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
                self.tonewheel_organ_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_tonewheel_organ_modal = is_open;
        self.sync_tonewheel_organ_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_tonewheel_organ_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let d0 = self.tonewheel_organ_view.drawbars[0];
        let d1 = self.tonewheel_organ_view.drawbars[1];
        let d2 = self.tonewheel_organ_view.drawbars[2];
        let d3 = self.tonewheel_organ_view.drawbars[3];
        let d4 = self.tonewheel_organ_view.drawbars[4];
        let d5 = self.tonewheel_organ_view.drawbars[5];
        let d6 = self.tonewheel_organ_view.drawbars[6];
        let d7 = self.tonewheel_organ_view.drawbars[7];
        let d8 = self.tonewheel_organ_view.drawbars[8];
        let click = self.tonewheel_organ_view.key_click_amount;
        let crosstalk = self.tonewheel_organ_view.crosstalk_amount;

        self.device_rack_state
            .node_param_values
            .insert("drawbar_16".to_string(), d0);
        self.device_rack_state
            .node_param_values
            .insert("drawbar_5_1_3".to_string(), d1);
        self.device_rack_state
            .node_param_values
            .insert("drawbar_8".to_string(), d2);
        self.device_rack_state
            .node_param_values
            .insert("drawbar_4".to_string(), d3);
        self.device_rack_state
            .node_param_values
            .insert("drawbar_2_2_3".to_string(), d4);
        self.device_rack_state
            .node_param_values
            .insert("drawbar_2".to_string(), d5);
        self.device_rack_state
            .node_param_values
            .insert("drawbar_1_3_5".to_string(), d6);
        self.device_rack_state
            .node_param_values
            .insert("drawbar_1_1_3".to_string(), d7);
        self.device_rack_state
            .node_param_values
            .insert("drawbar_1".to_string(), d8);
        self.device_rack_state
            .node_param_values
            .insert("key_click".to_string(), click);
        self.device_rack_state
            .node_param_values
            .insert("crosstalk".to_string(), crosstalk);

        self.inspector_state
            .node_param_values
            .insert("drawbar_16".to_string(), d0);
        self.inspector_state
            .node_param_values
            .insert("drawbar_5_1_3".to_string(), d1);
        self.inspector_state
            .node_param_values
            .insert("drawbar_8".to_string(), d2);
        self.inspector_state
            .node_param_values
            .insert("drawbar_4".to_string(), d3);
        self.inspector_state
            .node_param_values
            .insert("drawbar_2_2_3".to_string(), d4);
        self.inspector_state
            .node_param_values
            .insert("drawbar_2".to_string(), d5);
        self.inspector_state
            .node_param_values
            .insert("drawbar_1_3_5".to_string(), d6);
        self.inspector_state
            .node_param_values
            .insert("drawbar_1_1_3".to_string(), d7);
        self.inspector_state
            .node_param_values
            .insert("drawbar_1".to_string(), d8);
        self.inspector_state
            .node_param_values
            .insert("key_click".to_string(), click);
        self.inspector_state
            .node_param_values
            .insert("crosstalk".to_string(), crosstalk);

        if let Some(ref bus) = self.live_param_bus {
            let pid_d0 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_d2 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_d3 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_d8 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_click = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_cross = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_d0).is_some() {
                bus.set(pid_d0, d0);
            }
            if bus.get(pid_d2).is_some() {
                bus.set(pid_d2, d2);
            }
            if bus.get(pid_d3).is_some() {
                bus.set(pid_d3, d3);
            }
            if bus.get(pid_d8).is_some() {
                bus.set(pid_d8, d8);
            }
            if bus.get(pid_click).is_some() {
                bus.set(pid_click, click);
            }
            if bus.get(pid_cross).is_some() {
                bus.set(pid_cross, crosstalk);
            }
        }
    }

    pub fn open_tonewheel_organ_hud(&mut self) {
        self.show_tonewheel_organ_modal = true;
    }

    pub fn close_tonewheel_organ_hud(&mut self) {
        self.show_tonewheel_organ_modal = false;
    }

    pub fn is_tonewheel_organ_hud_open(&self) -> bool {
        self.show_tonewheel_organ_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_waveguide_brass_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_waveguide_brass_modal {
            return;
        }

        let mut is_open = self.show_waveguide_brass_modal;
        let mut close_modal = false;

        egui::Window::new("🎺 Physical Modeling Waveguide Brass Acoustic Lip-Reed & Bell HUD")
            .id(egui::Id::new("waveguide_brass_hud_modal"))
            .open(&mut is_open)
            .default_size([800.0, 560.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Acoustic Lip-Reed Bernoulli Embouchure Space, 3-Valve Acoustic Bore & Bell Radiation Impedance")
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
                self.waveguide_brass_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_waveguide_brass_modal = is_open;
        self.sync_waveguide_brass_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_waveguide_brass_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let tension = self.waveguide_brass_view.lip_tension_hz;
        let pressure = self.waveguide_brass_view.blowing_pressure_kpa;
        let length = self.waveguide_brass_view.bore_length_m;
        let cutoff = self.waveguide_brass_view.bell_cutoff_hz;
        let aperture = self.waveguide_brass_view.lip_aperture_mm;
        let impedance = self.waveguide_brass_view.acoustic_impedance_score;

        self.device_rack_state
            .node_param_values
            .insert("lip_tension_hz".to_string(), tension);
        self.device_rack_state
            .node_param_values
            .insert("blowing_pressure_kpa".to_string(), pressure);
        self.device_rack_state
            .node_param_values
            .insert("bore_length_m".to_string(), length);
        self.device_rack_state
            .node_param_values
            .insert("bell_cutoff_hz".to_string(), cutoff);
        self.device_rack_state
            .node_param_values
            .insert("lip_aperture_mm".to_string(), aperture);
        self.device_rack_state
            .node_param_values
            .insert("acoustic_impedance_score".to_string(), impedance);

        self.device_rack_state
            .node_param_values
            .insert("lip_tension".to_string(), tension);
        self.device_rack_state
            .node_param_values
            .insert("blowing_pressure".to_string(), pressure);
        self.device_rack_state
            .node_param_values
            .insert("bore_length".to_string(), length);
        self.device_rack_state
            .node_param_values
            .insert("bell_cutoff".to_string(), cutoff);

        self.inspector_state
            .node_param_values
            .insert("lip_tension_hz".to_string(), tension);
        self.inspector_state
            .node_param_values
            .insert("blowing_pressure_kpa".to_string(), pressure);
        self.inspector_state
            .node_param_values
            .insert("bore_length_m".to_string(), length);
        self.inspector_state
            .node_param_values
            .insert("bell_cutoff_hz".to_string(), cutoff);
        self.inspector_state
            .node_param_values
            .insert("lip_aperture_mm".to_string(), aperture);
        self.inspector_state
            .node_param_values
            .insert("acoustic_impedance_score".to_string(), impedance);

        self.inspector_state
            .node_param_values
            .insert("lip_tension".to_string(), tension);
        self.inspector_state
            .node_param_values
            .insert("blowing_pressure".to_string(), pressure);
        self.inspector_state
            .node_param_values
            .insert("bore_length".to_string(), length);
        self.inspector_state
            .node_param_values
            .insert("bell_cutoff".to_string(), cutoff);

        if let Some(ref bus) = self.live_param_bus {
            let pid_ten = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_press = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_len = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_cut = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_apert = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_imp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_ten).is_some() {
                bus.set(pid_ten, tension);
            }
            if bus.get(pid_press).is_some() {
                bus.set(pid_press, pressure);
            }
            if bus.get(pid_len).is_some() {
                bus.set(pid_len, length);
            }
            if bus.get(pid_cut).is_some() {
                bus.set(pid_cut, cutoff);
            }
            if bus.get(pid_apert).is_some() {
                bus.set(pid_apert, aperture);
            }
            if bus.get(pid_imp).is_some() {
                bus.set(pid_imp, impedance);
            }
        }
    }

    pub fn open_waveguide_brass_hud(&mut self) {
        self.show_waveguide_brass_modal = true;
    }

    pub fn close_waveguide_brass_hud(&mut self) {
        self.show_waveguide_brass_modal = false;
    }

    pub fn is_waveguide_brass_hud_open(&self) -> bool {
        self.show_waveguide_brass_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_vocal_tract_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_vocal_tract_modal {
            return;
        }

        let mut is_open = self.show_vocal_tract_modal;
        let mut close_modal = false;

        egui::Window::new("🗣 Physical Modeling Vocal Tract 44-Cylinder Area Function HUD")
            .id(egui::Id::new("vocal_tract_hud_modal"))
            .open(&mut is_open)
            .default_size([800.0, 560.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("1D FDTD 44-Cylinder Vocal Tract Acoustic Profile, 9 Vowel Presets & Articulatory Tongue Space")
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
                self.vocal_tract_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_vocal_tract_modal = is_open;
        self.sync_vocal_tract_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_vocal_tract_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let tongue_pos = self.vocal_tract_view.tongue_position;
        let tongue_h = self.vocal_tract_view.tongue_height;
        let lip_op = self.vocal_tract_view.lip_opening;
        let velum = self.vocal_tract_view.velum_opening;
        let f0 = self.vocal_tract_view.glottal_f0_hz;
        let aspir = self.vocal_tract_view.aspiration_level;

        self.device_rack_state
            .node_param_values
            .insert("tongue_position".to_string(), tongue_pos);
        self.device_rack_state
            .node_param_values
            .insert("tongue_height".to_string(), tongue_h);
        self.device_rack_state
            .node_param_values
            .insert("lip_opening".to_string(), lip_op);
        self.device_rack_state
            .node_param_values
            .insert("velum_opening".to_string(), velum);
        self.device_rack_state
            .node_param_values
            .insert("glottal_f0_hz".to_string(), f0);
        self.device_rack_state
            .node_param_values
            .insert("aspiration_level".to_string(), aspir);

        self.device_rack_state
            .node_param_values
            .insert("tongue_pos".to_string(), tongue_pos);
        self.device_rack_state
            .node_param_values
            .insert("tongue_ht".to_string(), tongue_h);
        self.device_rack_state
            .node_param_values
            .insert("glottal_f0".to_string(), f0);

        self.inspector_state
            .node_param_values
            .insert("tongue_position".to_string(), tongue_pos);
        self.inspector_state
            .node_param_values
            .insert("tongue_height".to_string(), tongue_h);
        self.inspector_state
            .node_param_values
            .insert("lip_opening".to_string(), lip_op);
        self.inspector_state
            .node_param_values
            .insert("velum_opening".to_string(), velum);
        self.inspector_state
            .node_param_values
            .insert("glottal_f0_hz".to_string(), f0);
        self.inspector_state
            .node_param_values
            .insert("aspiration_level".to_string(), aspir);

        self.inspector_state
            .node_param_values
            .insert("tongue_pos".to_string(), tongue_pos);
        self.inspector_state
            .node_param_values
            .insert("tongue_ht".to_string(), tongue_h);
        self.inspector_state
            .node_param_values
            .insert("glottal_f0".to_string(), f0);

        if let Some(ref bus) = self.live_param_bus {
            let pid_pos = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_h = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_lip = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_velum = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_f0 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_aspir = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_pos).is_some() {
                bus.set(pid_pos, tongue_pos);
            }
            if bus.get(pid_h).is_some() {
                bus.set(pid_h, tongue_h);
            }
            if bus.get(pid_lip).is_some() {
                bus.set(pid_lip, lip_op);
            }
            if bus.get(pid_velum).is_some() {
                bus.set(pid_velum, velum);
            }
            if bus.get(pid_f0).is_some() {
                bus.set(pid_f0, f0);
            }
            if bus.get(pid_aspir).is_some() {
                bus.set(pid_aspir, aspir);
            }
        }
    }

    pub fn open_vocal_tract_hud(&mut self) {
        self.show_vocal_tract_modal = true;
    }

    pub fn close_vocal_tract_hud(&mut self) {
        self.show_vocal_tract_modal = false;
    }

    pub fn is_vocal_tract_hud_open(&self) -> bool {
        self.show_vocal_tract_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_rotary_speaker_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_rotary_speaker_modal {
            return;
        }

        let mut is_open = self.show_rotary_speaker_modal;
        let mut close_modal = false;

        egui::Window::new("🌪 Vintage Rotary Speaker Cabinet & Doppler Acceleration HUD")
            .id(egui::Id::new("rotary_speaker_hud_modal"))
            .open(&mut is_open)
            .default_size([820.0, 560.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Dual-Rotor Leslie Doppler Horn & Wooden Baffle Physics with Dual-Speed Motor Control & Stereo Mic Spread")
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
                self.rotary_speaker_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_rotary_speaker_modal = is_open;
        self.sync_rotary_speaker_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_rotary_speaker_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let speed_val = match self.rotary_speaker_view.speed_state {
            crate::views::rotary_speaker_view::RotarySpeedState::Stop => 0.0,
            crate::views::rotary_speaker_view::RotarySpeedState::Chorale => 1.0,
            crate::views::rotary_speaker_view::RotarySpeedState::Tremolo => 2.0,
            crate::views::rotary_speaker_view::RotarySpeedState::Brake => 3.0,
        };
        let horn_rpm = self.rotary_speaker_view.horn_rpm;
        let drum_rpm = self.rotary_speaker_view.drum_rpm;
        let mic_spread = self.rotary_speaker_view.mic_spread_deg;
        let mic_dist = self.rotary_speaker_view.mic_distance_m;
        let drive = self.rotary_speaker_view.drive_saturation_db;

        self.device_rack_state
            .node_param_values
            .insert("rotary_speed".to_string(), speed_val);
        self.device_rack_state
            .node_param_values
            .insert("speed_state".to_string(), speed_val);
        self.device_rack_state
            .node_param_values
            .insert("horn_rpm".to_string(), horn_rpm);
        self.device_rack_state
            .node_param_values
            .insert("drum_rpm".to_string(), drum_rpm);
        self.device_rack_state
            .node_param_values
            .insert("mic_spread_deg".to_string(), mic_spread);
        self.device_rack_state
            .node_param_values
            .insert("mic_distance_m".to_string(), mic_dist);
        self.device_rack_state
            .node_param_values
            .insert("drive_saturation_db".to_string(), drive);

        self.inspector_state
            .node_param_values
            .insert("rotary_speed".to_string(), speed_val);
        self.inspector_state
            .node_param_values
            .insert("speed_state".to_string(), speed_val);
        self.inspector_state
            .node_param_values
            .insert("horn_rpm".to_string(), horn_rpm);
        self.inspector_state
            .node_param_values
            .insert("drum_rpm".to_string(), drum_rpm);
        self.inspector_state
            .node_param_values
            .insert("mic_spread_deg".to_string(), mic_spread);
        self.inspector_state
            .node_param_values
            .insert("mic_distance_m".to_string(), mic_dist);
        self.inspector_state
            .node_param_values
            .insert("drive_saturation_db".to_string(), drive);

        if let Some(ref bus) = self.live_param_bus {
            let pid_spd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_hrpm = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_drpm = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_sprd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_dist = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_drive = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_spd).is_some() {
                bus.set(pid_spd, speed_val);
            }
            if bus.get(pid_hrpm).is_some() {
                bus.set(pid_hrpm, horn_rpm);
            }
            if bus.get(pid_drpm).is_some() {
                bus.set(pid_drpm, drum_rpm);
            }
            if bus.get(pid_sprd).is_some() {
                bus.set(pid_sprd, mic_spread);
            }
            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, mic_dist);
            }
            if bus.get(pid_drive).is_some() {
                bus.set(pid_drive, drive);
            }
        }
    }

    pub fn open_rotary_speaker_hud(&mut self) {
        self.show_rotary_speaker_modal = true;
    }

    pub fn close_rotary_speaker_hud(&mut self) {
        self.show_rotary_speaker_modal = false;
    }

    pub fn is_rotary_speaker_hud_open(&self) -> bool {
        self.show_rotary_speaker_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_free_reed_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_free_reed_modal {
            return;
        }

        let mut is_open = self.show_free_reed_modal;
        let mut close_modal = false;

        egui::Window::new("🪗 Aeroelastic Free-Reed Phase Portrait & Musette Spectrum HUD")
            .id(egui::Id::new("free_reed_hud_modal"))
            .open(&mut is_open)
            .default_size([820.0, 560.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Non-Linear Aeroelastic Limit Cycle Trajectory, Cassotto Tone Chamber & 5-Rank Musette Detuning")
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
                self.free_reed_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_free_reed_modal = is_open;
        self.sync_free_reed_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_free_reed_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let stiffness = self.free_reed_view.reed_stiffness;
        let aperture = self.free_reed_view.cassotto_aperture;
        let detune = self.free_reed_view.musette_detune_cents;
        let r16 = self.free_reed_view.rank_energies[0];
        let r8 = self.free_reed_view.rank_energies[1];
        let r8p = self.free_reed_view.rank_energies[2];

        self.device_rack_state
            .node_param_values
            .insert("reed_stiffness".to_string(), stiffness);
        self.device_rack_state
            .node_param_values
            .insert("cassotto_aperture".to_string(), aperture);
        self.device_rack_state
            .node_param_values
            .insert("musette_detune_cents".to_string(), detune);
        self.device_rack_state
            .node_param_values
            .insert("rank_16".to_string(), r16);
        self.device_rack_state
            .node_param_values
            .insert("rank_8".to_string(), r8);
        self.device_rack_state
            .node_param_values
            .insert("rank_8_plus".to_string(), r8p);

        self.inspector_state
            .node_param_values
            .insert("reed_stiffness".to_string(), stiffness);
        self.inspector_state
            .node_param_values
            .insert("cassotto_aperture".to_string(), aperture);
        self.inspector_state
            .node_param_values
            .insert("musette_detune_cents".to_string(), detune);
        self.inspector_state
            .node_param_values
            .insert("rank_16".to_string(), r16);
        self.inspector_state
            .node_param_values
            .insert("rank_8".to_string(), r8);
        self.inspector_state
            .node_param_values
            .insert("rank_8_plus".to_string(), r8p);

        if let Some(ref bus) = self.live_param_bus {
            let pid_stiff = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_apert = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_detune = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_r16 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_r8 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_r8p = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_stiff).is_some() {
                bus.set(pid_stiff, stiffness);
            }
            if bus.get(pid_apert).is_some() {
                bus.set(pid_apert, aperture);
            }
            if bus.get(pid_detune).is_some() {
                bus.set(pid_detune, detune);
            }
            if bus.get(pid_r16).is_some() {
                bus.set(pid_r16, r16);
            }
            if bus.get(pid_r8).is_some() {
                bus.set(pid_r8, r8);
            }
            if bus.get(pid_r8p).is_some() {
                bus.set(pid_r8p, r8p);
            }
        }
    }

    pub fn open_free_reed_hud(&mut self) {
        self.show_free_reed_modal = true;
    }

    pub fn close_free_reed_hud(&mut self) {
        self.show_free_reed_modal = false;
    }

    pub fn is_free_reed_hud_open(&self) -> bool {
        self.show_free_reed_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_granular_cloud_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_granular_cloud_modal {
            return;
        }

        let mut is_open = self.show_granular_cloud_modal;
        let mut close_modal = false;

        egui::Window::new("☁ Granular Synthesis Cloud Grain Dispersion HUD")
            .id(egui::Id::new("granular_cloud_hud_modal"))
            .open(&mut is_open)
            .default_size([840.0, 580.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Real-Time Grain Dispersion, Emitter Position & Pitch Transposition Matrix")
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
                self.granular_cloud_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_granular_cloud_modal = is_open;
        self.sync_granular_cloud_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_granular_cloud_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let pos = self.granular_cloud_view.emitter_pos_norm;
        let pitch = self.granular_cloud_view.emitter_pitch_semitones;
        let spray_w = self.granular_cloud_view.spray_width_norm;
        let spray_h = self.granular_cloud_view.spray_height_semitones;
        let rate = self.granular_cloud_view.grain_rate_hz;
        let size = self.granular_cloud_view.grain_size_ms;
        let density = self.granular_cloud_view.density as f32;

        self.device_rack_state
            .node_param_values
            .insert("emitter_pos".to_string(), pos);
        self.device_rack_state
            .node_param_values
            .insert("emitter_pitch".to_string(), pitch);
        self.device_rack_state
            .node_param_values
            .insert("spray_width".to_string(), spray_w);
        self.device_rack_state
            .node_param_values
            .insert("spray_height".to_string(), spray_h);
        self.device_rack_state
            .node_param_values
            .insert("grain_rate".to_string(), rate);
        self.device_rack_state
            .node_param_values
            .insert("grain_size".to_string(), size);
        self.device_rack_state
            .node_param_values
            .insert("density".to_string(), density);

        self.inspector_state
            .node_param_values
            .insert("emitter_pos".to_string(), pos);
        self.inspector_state
            .node_param_values
            .insert("emitter_pitch".to_string(), pitch);
        self.inspector_state
            .node_param_values
            .insert("spray_width".to_string(), spray_w);
        self.inspector_state
            .node_param_values
            .insert("spray_height".to_string(), spray_h);
        self.inspector_state
            .node_param_values
            .insert("grain_rate".to_string(), rate);
        self.inspector_state
            .node_param_values
            .insert("grain_size".to_string(), size);
        self.inspector_state
            .node_param_values
            .insert("density".to_string(), density);

        if let Some(ref bus) = self.live_param_bus {
            let pid_pos = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_pch = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_sw = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_sh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_rt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_sz = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );
            let pid_dn = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 6,
            );

            if bus.get(pid_pos).is_some() {
                bus.set(pid_pos, pos);
            }
            if bus.get(pid_pch).is_some() {
                bus.set(pid_pch, pitch);
            }
            if bus.get(pid_sw).is_some() {
                bus.set(pid_sw, spray_w);
            }
            if bus.get(pid_sh).is_some() {
                bus.set(pid_sh, spray_h);
            }
            if bus.get(pid_rt).is_some() {
                bus.set(pid_rt, rate);
            }
            if bus.get(pid_sz).is_some() {
                bus.set(pid_sz, size);
            }
            if bus.get(pid_dn).is_some() {
                bus.set(pid_dn, density);
            }
        }
    }

    pub fn open_granular_cloud_hud(&mut self) {
        self.show_granular_cloud_modal = true;
    }

    pub fn close_granular_cloud_hud(&mut self) {
        self.show_granular_cloud_modal = false;
    }

    pub fn is_granular_cloud_hud_open(&self) -> bool {
        self.show_granular_cloud_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_spring_lattice_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_spring_lattice_modal {
            return;
        }

        let mut is_open = self.show_spring_lattice_modal;
        let mut close_modal = false;

        egui::Window::new("🌀 Spring-Mass Lattice Deformation & Dispersion HUD")
            .id(egui::Id::new("spring_lattice_hud_modal"))
            .open(&mut is_open)
            .default_size([820.0, 560.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Interactive 6x6 Wireframe Spring-Mass Grid, Duffing Non-Linear Restoring Force & Dispersion")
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
                self.spring_lattice_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_spring_lattice_modal = is_open;
        self.sync_spring_lattice_hud_state();
    }
}
