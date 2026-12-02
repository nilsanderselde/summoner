use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_spectral_debleed_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let thresh = self.spectral_debleed_view.separation_thresh_db;
        let sharpness = self.spectral_debleed_view.mask_sharpness_gamma;
        let preserve = self.spectral_debleed_view.transient_preserve_pct;
        let coherence = self.spectral_debleed_view.phase_coherence_pct;

        self.device_rack_state
            .node_param_values
            .insert("separation_thresh_db".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("spectral_gate_threshold".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("mask_sharpness_gamma".to_string(), sharpness);
        self.device_rack_state.node_param_values.insert(
            "bleed_suppression_db".to_string(),
            (sharpness * 6.0).clamp(0.0, 30.0),
        );
        self.device_rack_state.node_param_values.insert(
            "crosstalk_estimate_ms".to_string(),
            (sharpness * 3.5).clamp(0.1, 50.0),
        );
        self.device_rack_state
            .node_param_values
            .insert("transient_preserve_pct".to_string(), preserve);
        self.device_rack_state
            .node_param_values
            .insert("phase_coherence_pct".to_string(), coherence);

        self.inspector_state
            .node_param_values
            .insert("separation_thresh_db".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("spectral_gate_threshold".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("mask_sharpness_gamma".to_string(), sharpness);
        self.inspector_state.node_param_values.insert(
            "bleed_suppression_db".to_string(),
            (sharpness * 6.0).clamp(0.0, 30.0),
        );
        self.inspector_state.node_param_values.insert(
            "crosstalk_estimate_ms".to_string(),
            (sharpness * 3.5).clamp(0.1, 50.0),
        );
        self.inspector_state
            .node_param_values
            .insert("transient_preserve_pct".to_string(), preserve);
        self.inspector_state
            .node_param_values
            .insert("phase_coherence_pct".to_string(), coherence);

        if let Some(ref bus) = self.live_param_bus {
            let pid_b = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_t = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_c = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_p = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_b).is_some() {
                bus.set(pid_b, (sharpness * 6.0).clamp(0.0, 30.0));
            }
            if bus.get(pid_t).is_some() {
                bus.set(pid_t, thresh);
            }
            if bus.get(pid_c).is_some() {
                bus.set(pid_c, (sharpness * 3.5).clamp(0.1, 50.0));
            }
            if bus.get(pid_p).is_some() {
                bus.set(pid_p, preserve);
            }
        }
    }

    pub fn open_spectral_reshaper_hud(&mut self) {
        self.show_spectral_reshaper_modal = true;
    }

    pub fn close_spectral_reshaper_hud(&mut self) {
        self.show_spectral_reshaper_modal = false;
    }

    pub fn is_spectral_reshaper_hud_open(&self) -> bool {
        self.show_spectral_reshaper_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_spectral_reshaper_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_spectral_reshaper_modal {
            return;
        }

        let mut is_open = self.show_spectral_reshaper_modal;
        let mut close_modal = false;

        egui::Window::new("🎛 Multi-Band Transient Spectral Reshaper & Formant Envelope HUD")
            .id(egui::Id::new("spectral_reshaper_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Dynamic Spectral Envelope Reshaping & Formant Shift Contour (Milestones 33 & 34)")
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
                self.spectral_reshaper_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_spectral_reshaper_modal = is_open;
        self.sync_spectral_reshaper_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_spectral_reshaper_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;
        let b = self.spectral_reshaper_view.selected_band.clamp(0, 3);

        let attack = self.spectral_reshaper_view.attack_db[b];
        let sustain = self.spectral_reshaper_view.sustain_db[b];
        let thresh = self.spectral_reshaper_view.debleed_thresh_db[b];
        let iso = self.spectral_reshaper_view.debleed_isolation_score;
        let crest = self.spectral_reshaper_view.transient_crest_factor_db;

        self.device_rack_state
            .node_param_values
            .insert("attack_gain_db".to_string(), attack);
        self.device_rack_state
            .node_param_values
            .insert("spectral_envelope_gain".to_string(), attack);
        self.device_rack_state
            .node_param_values
            .insert("sustain_gain_db".to_string(), sustain);
        self.device_rack_state
            .node_param_values
            .insert("formant_shift_semitones".to_string(), sustain * 2.0);
        self.device_rack_state
            .node_param_values
            .insert("debleed_thresh_db".to_string(), thresh);
        self.device_rack_state
            .node_param_values
            .insert("debleed_isolation_score".to_string(), iso);
        self.device_rack_state
            .node_param_values
            .insert("smoothing_factor".to_string(), (iso * 4.0).clamp(0.1, 5.0));
        self.device_rack_state
            .node_param_values
            .insert("transient_crest_factor_db".to_string(), crest);

        self.inspector_state
            .node_param_values
            .insert("attack_gain_db".to_string(), attack);
        self.inspector_state
            .node_param_values
            .insert("spectral_envelope_gain".to_string(), attack);
        self.inspector_state
            .node_param_values
            .insert("sustain_gain_db".to_string(), sustain);
        self.inspector_state
            .node_param_values
            .insert("formant_shift_semitones".to_string(), sustain * 2.0);
        self.inspector_state
            .node_param_values
            .insert("debleed_thresh_db".to_string(), thresh);
        self.inspector_state
            .node_param_values
            .insert("debleed_isolation_score".to_string(), iso);
        self.inspector_state
            .node_param_values
            .insert("smoothing_factor".to_string(), (iso * 4.0).clamp(0.1, 5.0));
        self.inspector_state
            .node_param_values
            .insert("transient_crest_factor_db".to_string(), crest);

        if let Some(ref bus) = self.live_param_bus {
            let pid_fmt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_env = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_sm = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_dt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_fmt).is_some() {
                bus.set(pid_fmt, sustain * 2.0);
            }
            if bus.get(pid_env).is_some() {
                bus.set(pid_env, attack);
            }
            if bus.get(pid_sm).is_some() {
                bus.set(pid_sm, (iso * 4.0).clamp(0.1, 5.0));
            }
            if bus.get(pid_dt).is_some() {
                bus.set(pid_dt, 1.0);
            }
        }
    }

    pub fn open_cassotto_chamber_hud(&mut self) {
        self.show_cassotto_chamber_modal = true;
    }

    pub fn close_cassotto_chamber_hud(&mut self) {
        self.show_cassotto_chamber_modal = false;
    }

    pub fn is_cassotto_chamber_hud_open(&self) -> bool {
        self.show_cassotto_chamber_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_cassotto_chamber_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_cassotto_chamber_modal {
            return;
        }

        let mut is_open = self.show_cassotto_chamber_modal;
        let mut close_modal = false;

        egui::Window::new("🪗 Physical Modeling Wooden Cassotto Tone Chamber HUD")
            .id(egui::Id::new("cassotto_chamber_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Acoustic Cavity Resonator & Soundbox Aperture Matrix (Milestones 28, 33 & 34)")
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
                self.cassotto_chamber_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_cassotto_chamber_modal = is_open;
        self.sync_cassotto_chamber_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_cassotto_chamber_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let aperture = self.cassotto_chamber_view.aperture;
        let warmth = self.cassotto_chamber_view.wood_warmth;
        let cutoff = self.cassotto_chamber_view.lowpass_cutoff_hz;
        let q = self.cassotto_chamber_view.cavity_q;
        let f1 = self.cassotto_chamber_view.mode1_freq_hz;
        let f2 = self.cassotto_chamber_view.mode2_freq_hz;
        let mix = self.cassotto_chamber_view.chamber_mix;

        self.device_rack_state
            .node_param_values
            .insert("aperture".to_string(), aperture);
        self.device_rack_state
            .node_param_values
            .insert("aperture_shutter_fraction".to_string(), aperture);
        self.device_rack_state
            .node_param_values
            .insert("wood_warmth".to_string(), warmth);
        self.device_rack_state
            .node_param_values
            .insert("wooden_warmth_resonance".to_string(), warmth);
        self.device_rack_state
            .node_param_values
            .insert("lowpass_cutoff_hz".to_string(), cutoff);
        self.device_rack_state
            .node_param_values
            .insert("cavity_q".to_string(), q);
        self.device_rack_state
            .node_param_values
            .insert("mode1_freq_hz".to_string(), f1);
        self.device_rack_state
            .node_param_values
            .insert("mode2_freq_hz".to_string(), f2);
        self.device_rack_state
            .node_param_values
            .insert("chamber_mix".to_string(), mix);

        self.inspector_state
            .node_param_values
            .insert("aperture".to_string(), aperture);
        self.inspector_state
            .node_param_values
            .insert("aperture_shutter_fraction".to_string(), aperture);
        self.inspector_state
            .node_param_values
            .insert("wood_warmth".to_string(), warmth);
        self.inspector_state
            .node_param_values
            .insert("wooden_warmth_resonance".to_string(), warmth);
        self.inspector_state
            .node_param_values
            .insert("lowpass_cutoff_hz".to_string(), cutoff);
        self.inspector_state
            .node_param_values
            .insert("cavity_q".to_string(), q);
        self.inspector_state
            .node_param_values
            .insert("mode1_freq_hz".to_string(), f1);
        self.inspector_state
            .node_param_values
            .insert("mode2_freq_hz".to_string(), f2);
        self.inspector_state
            .node_param_values
            .insert("chamber_mix".to_string(), mix);

        if let Some(ref bus) = self.live_param_bus {
            let pid_ap = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_ww = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_fc = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_q = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_ap).is_some() {
                bus.set(pid_ap, aperture);
            }
            if bus.get(pid_ww).is_some() {
                bus.set(pid_ww, warmth);
            }
            if bus.get(pid_fc).is_some() {
                bus.set(pid_fc, cutoff);
            }
            if bus.get(pid_q).is_some() {
                bus.set(pid_q, q);
            }
        }
    }

    pub fn open_zero_gravity_fluid_hud(&mut self) {
        self.show_zero_gravity_fluid_modal = true;
    }

    pub fn close_zero_gravity_fluid_hud(&mut self) {
        self.show_zero_gravity_fluid_modal = false;
    }

    pub fn is_zero_gravity_fluid_hud_open(&self) -> bool {
        self.show_zero_gravity_fluid_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_zero_gravity_fluid_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_zero_gravity_fluid_modal {
            return;
        }

        let mut is_open = self.show_zero_gravity_fluid_modal;
        let mut close_modal = false;

        egui::Window::new("🌊 Zero-Gravity Navier-Stokes Acoustic Fluid Dynamics HUD")
            .id(egui::Id::new("zero_gravity_fluid_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("3D Fluid Grid Pressure Solver & Molecular Resonator (Milestones 33 & 34)")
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
                self.zero_gravity_fluid_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_zero_gravity_fluid_modal = is_open;
        self.sync_zero_gravity_fluid_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_zero_gravity_fluid_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let visc = self.zero_gravity_fluid_view.viscosity_cst;
        let c = self.zero_gravity_fluid_view.sound_speed_mps;
        let tension = self.zero_gravity_fluid_view.surface_tension_mnm;
        let damp = self.zero_gravity_fluid_view.pressure_damping;
        let f_cap = self.zero_gravity_fluid_view.capillary_freq_hz;

        self.device_rack_state
            .node_param_values
            .insert("viscosity_cst".to_string(), visc);
        self.device_rack_state
            .node_param_values
            .insert("fluid_viscosity_cst".to_string(), visc);
        self.device_rack_state
            .node_param_values
            .insert("fluid_viscosity_coefficient".to_string(), visc * 0.05);
        self.device_rack_state
            .node_param_values
            .insert("sound_speed_mps".to_string(), c);
        self.device_rack_state
            .node_param_values
            .insert("fluid_sound_speed_mps".to_string(), c);
        self.device_rack_state
            .node_param_values
            .insert("surface_tension_mnm".to_string(), tension);
        self.device_rack_state
            .node_param_values
            .insert("surface_tension_nm".to_string(), tension);
        self.device_rack_state
            .node_param_values
            .insert("pressure_damping".to_string(), damp);
        self.device_rack_state
            .node_param_values
            .insert("damping_fluid_resistance".to_string(), (1.0 - damp) * 100.0);
        self.device_rack_state
            .node_param_values
            .insert("capillary_freq_hz".to_string(), f_cap);

        self.inspector_state
            .node_param_values
            .insert("viscosity_cst".to_string(), visc);
        self.inspector_state
            .node_param_values
            .insert("fluid_viscosity_cst".to_string(), visc);
        self.inspector_state
            .node_param_values
            .insert("fluid_viscosity_coefficient".to_string(), visc * 0.05);
        self.inspector_state
            .node_param_values
            .insert("sound_speed_mps".to_string(), c);
        self.inspector_state
            .node_param_values
            .insert("fluid_sound_speed_mps".to_string(), c);
        self.inspector_state
            .node_param_values
            .insert("surface_tension_mnm".to_string(), tension);
        self.inspector_state
            .node_param_values
            .insert("surface_tension_nm".to_string(), tension);
        self.inspector_state
            .node_param_values
            .insert("pressure_damping".to_string(), damp);
        self.inspector_state
            .node_param_values
            .insert("damping_fluid_resistance".to_string(), (1.0 - damp) * 100.0);
        self.inspector_state
            .node_param_values
            .insert("capillary_freq_hz".to_string(), f_cap);

        if let Some(ref bus) = self.live_param_bus {
            let pid_v = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_c = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_t = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_d = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_v).is_some() {
                bus.set(pid_v, visc);
            }
            if bus.get(pid_c).is_some() {
                bus.set(pid_c, c);
            }
            if bus.get(pid_t).is_some() {
                bus.set(pid_t, tension);
            }
            if bus.get(pid_d).is_some() {
                bus.set(pid_d, damp);
            }
        }
    }

    pub fn open_horn_reflection_hud(&mut self) {
        self.show_horn_reflection_modal = true;
    }

    pub fn close_horn_reflection_hud(&mut self) {
        self.show_horn_reflection_modal = false;
    }

    pub fn is_horn_reflection_hud_open(&self) -> bool {
        self.show_horn_reflection_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_horn_reflection_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_horn_reflection_modal {
            return;
        }

        let mut is_open = self.show_horn_reflection_modal;
        let mut close_modal = false;

        egui::Window::new("🎺 Acoustic Horn Bell Flare Convolver & Radiation Reflection HUD")
            .id(egui::Id::new("horn_reflection_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Acoustic Horn Bell Impedance Matcher & Flared Radiator (Milestones 14, 33 & 34)")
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
                self.horn_reflection_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_horn_reflection_modal = is_open;
        self.sync_horn_reflection_hud_state();
    }

    pub fn sync_horn_reflection_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let fc = self.horn_reflection_view.cutoff_hz;
        let gamma = self.horn_reflection_view.flare_coefficient;
        let damp = self.horn_reflection_view.reflection_damping;
        let r_bell = self.horn_reflection_view.bell_radius_m;
        let z_th = self.horn_reflection_view.throat_impedance_score;
        let rad = self.horn_reflection_view.radiation_efficiency;

        self.device_rack_state
            .node_param_values
            .insert("cutoff_hz".to_string(), fc);
        self.device_rack_state
            .node_param_values
            .insert("horn_cutoff_hz".to_string(), fc);
        self.device_rack_state
            .node_param_values
            .insert("flare_coefficient".to_string(), gamma);
        self.device_rack_state
            .node_param_values
            .insert("reflection_damping".to_string(), damp);
        self.device_rack_state
            .node_param_values
            .insert("bell_radius_m".to_string(), r_bell);
        self.device_rack_state
            .node_param_values
            .insert("throat_impedance_score".to_string(), z_th);
        self.device_rack_state
            .node_param_values
            .insert("radiation_efficiency".to_string(), rad);

        self.inspector_state
            .node_param_values
            .insert("cutoff_hz".to_string(), fc);
        self.inspector_state
            .node_param_values
            .insert("horn_cutoff_hz".to_string(), fc);
        self.inspector_state
            .node_param_values
            .insert("flare_coefficient".to_string(), gamma);
        self.inspector_state
            .node_param_values
            .insert("reflection_damping".to_string(), damp);
        self.inspector_state
            .node_param_values
            .insert("bell_radius_m".to_string(), r_bell);
        self.inspector_state
            .node_param_values
            .insert("throat_impedance_score".to_string(), z_th);
        self.inspector_state
            .node_param_values
            .insert("radiation_efficiency".to_string(), rad);

        if let Some(ref bus) = self.live_param_bus {
            let pid_fc = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_fl = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_rd = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_fc).is_some() {
                bus.set(pid_fc, fc);
            }
            if bus.get(pid_fl).is_some() {
                bus.set(pid_fl, gamma);
            }
            if bus.get(pid_dp).is_some() {
                bus.set(pid_dp, damp);
            }
            if bus.get(pid_rd).is_some() {
                bus.set(pid_rd, r_bell);
            }
        }
    }

    pub fn open_glottal_pulse_hud(&mut self) {
        self.show_glottal_pulse_modal = true;
    }

    pub fn close_glottal_pulse_hud(&mut self) {
        self.show_glottal_pulse_modal = false;
    }

    pub fn is_glottal_pulse_hud_open(&self) -> bool {
        self.show_glottal_pulse_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_glottal_pulse_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_glottal_pulse_modal {
            return;
        }

        let mut is_open = self.show_glottal_pulse_modal;
        let mut close_modal = false;

        egui::Window::new("🗣 Rosenberg Glottal Flow Waveguide Pulse Oscillator HUD")
            .id(egui::Id::new("glottal_pulse_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Liljencrants-Fant (LF) Glottal Flow Vocal Source & Dynamics (Milestones 15, 33 & 34)")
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
                self.glottal_pulse_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_glottal_pulse_modal = is_open;
        self.sync_glottal_pulse_hud_state();
    }

    pub fn sync_glottal_pulse_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let f0 = self.glottal_pulse_view.frequency_hz;
        let amp = self.glottal_pulse_view.voicing_amplitude;
        let oq = self.glottal_pulse_view.open_quotient;
        let sq = self.glottal_pulse_view.speed_quotient;
        let asp = self.glottal_pulse_view.aspiration_level;
        let jit = self.glottal_pulse_view.jitter;
        let shim = self.glottal_pulse_view.shimmer;
        let ee = self.glottal_pulse_view.closure_energy_score;

        self.device_rack_state
            .node_param_values
            .insert("frequency_hz".to_string(), f0);
        self.device_rack_state
            .node_param_values
            .insert("glottal_f0_hz".to_string(), f0);
        self.device_rack_state
            .node_param_values
            .insert("voicing_amplitude".to_string(), amp);
        self.device_rack_state
            .node_param_values
            .insert("open_quotient".to_string(), oq);
        self.device_rack_state
            .node_param_values
            .insert("speed_quotient".to_string(), sq);
        self.device_rack_state
            .node_param_values
            .insert("aspiration_level".to_string(), asp);
        self.device_rack_state
            .node_param_values
            .insert("jitter".to_string(), jit);
        self.device_rack_state
            .node_param_values
            .insert("shimmer".to_string(), shim);
        self.device_rack_state
            .node_param_values
            .insert("closure_energy_score".to_string(), ee);

        self.inspector_state
            .node_param_values
            .insert("frequency_hz".to_string(), f0);
        self.inspector_state
            .node_param_values
            .insert("glottal_f0_hz".to_string(), f0);
        self.inspector_state
            .node_param_values
            .insert("voicing_amplitude".to_string(), amp);
        self.inspector_state
            .node_param_values
            .insert("open_quotient".to_string(), oq);
        self.inspector_state
            .node_param_values
            .insert("speed_quotient".to_string(), sq);
        self.inspector_state
            .node_param_values
            .insert("aspiration_level".to_string(), asp);
        self.inspector_state
            .node_param_values
            .insert("jitter".to_string(), jit);
        self.inspector_state
            .node_param_values
            .insert("shimmer".to_string(), shim);
        self.inspector_state
            .node_param_values
            .insert("closure_energy_score".to_string(), ee);

        if let Some(ref bus) = self.live_param_bus {
            let pid_f0 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_oq = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_sq = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_as = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_f0).is_some() {
                bus.set(pid_f0, f0);
            }
            if bus.get(pid_oq).is_some() {
                bus.set(pid_oq, oq);
            }
            if bus.get(pid_sq).is_some() {
                bus.set(pid_sq, sq);
            }
            if bus.get(pid_as).is_some() {
                bus.set(pid_as, asp);
            }
        }
    }

    pub fn open_hammer_strike_hud(&mut self) {
        self.show_hammer_strike_modal = true;
    }

    pub fn close_hammer_strike_hud(&mut self) {
        self.show_hammer_strike_modal = false;
    }

    pub fn is_hammer_strike_hud_open(&self) -> bool {
        self.show_hammer_strike_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_hammer_strike_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_hammer_strike_modal {
            return;
        }

        let mut is_open = self.show_hammer_strike_modal;
        let mut close_modal = false;

        egui::Window::new("🎹 Physical Modeling Felt Hammer & Plectrum Contact Dynamics HUD")
            .id(egui::Id::new("hammer_strike_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Non-Linear Felt Hammer Dynamics & Sympathetic Resonance Matrix (Milestones 18, 33 & 34)")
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
                self.hammer_strike_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_hammer_strike_modal = is_open;
        self.sync_hammer_strike_hud_state();
    }

    pub fn sync_hammer_strike_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let beta = self.hammer_strike_view.strike_position;
        let vel = self.hammer_strike_view.strike_velocity;
        let coupling = self.hammer_strike_view.sympathetic_coupling;
        let kh = self.hammer_strike_view.stiffness_k;
        let p_exp = self.hammer_strike_view.exponent_p;
        let f_peak = self.hammer_strike_view.peak_force_n;

        self.device_rack_state
            .node_param_values
            .insert("strike_position".to_string(), beta);
        self.device_rack_state
            .node_param_values
            .insert("strike_velocity".to_string(), vel);
        self.device_rack_state
            .node_param_values
            .insert("sympathetic_coupling".to_string(), coupling);
        self.device_rack_state
            .node_param_values
            .insert("stiffness_k".to_string(), kh);
        self.device_rack_state
            .node_param_values
            .insert("exponent_p".to_string(), p_exp);
        self.device_rack_state
            .node_param_values
            .insert("peak_force_n".to_string(), f_peak);

        self.inspector_state
            .node_param_values
            .insert("strike_position".to_string(), beta);
        self.inspector_state
            .node_param_values
            .insert("strike_velocity".to_string(), vel);
        self.inspector_state
            .node_param_values
            .insert("sympathetic_coupling".to_string(), coupling);
        self.inspector_state
            .node_param_values
            .insert("stiffness_k".to_string(), kh);
        self.inspector_state
            .node_param_values
            .insert("exponent_p".to_string(), p_exp);
        self.inspector_state
            .node_param_values
            .insert("peak_force_n".to_string(), f_peak);

        if let Some(ref bus) = self.live_param_bus {
            let pid_pos = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_vel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_cpl = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_kh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_pos).is_some() {
                bus.set(pid_pos, beta);
            }
            if bus.get(pid_vel).is_some() {
                bus.set(pid_vel, vel);
            }
            if bus.get(pid_cpl).is_some() {
                bus.set(pid_cpl, coupling);
            }
            if bus.get(pid_kh).is_some() {
                bus.set(pid_kh, kh);
            }
        }
    }

    pub fn open_console_emulation_hud(&mut self) {
        self.show_console_emulation_modal = true;
    }

    pub fn close_console_emulation_hud(&mut self) {
        self.show_console_emulation_modal = false;
    }

    pub fn is_console_emulation_hud_open(&self) -> bool {
        self.show_console_emulation_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_console_emulation_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_console_emulation_modal {
            return;
        }

        let mut is_open = self.show_console_emulation_modal;
        let mut close_modal = false;

        egui::Window::new("🎚 Analog Mixing Console Desk & Transformer Character HUD")
            .id(egui::Id::new("console_emulation_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(860.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("British Class-A, VCA & Discrete Console Preamp Character (Milestones 11, 33 & 34)")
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
                self.console_emulation_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_console_emulation_modal = is_open;
        self.sync_console_emulation_hud_state();
    }
}
