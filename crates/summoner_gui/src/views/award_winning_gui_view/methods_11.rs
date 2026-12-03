use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_shakuhachi_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let jet_vel = self.shakuhachi_view.jet_velocity_mps;
        let utaguchi = self.shakuhachi_view.utaguchi_angle_deg;
        let meri_kari = self.shakuhachi_view.meri_kari_cents;
        let chiff = self.shakuhachi_view.chiff_noise_level;
        let bore_q = self.shakuhachi_view.acoustic_bore_q;
        let fl_len = self.shakuhachi_view.length_type.nominal_length_cm();

        self.device_rack_state
            .node_param_values
            .insert("jet_velocity_mps".to_string(), jet_vel);
        self.device_rack_state
            .node_param_values
            .insert("utaguchi_angle_deg".to_string(), utaguchi);
        self.device_rack_state
            .node_param_values
            .insert("meri_kari_cents".to_string(), meri_kari);
        self.device_rack_state
            .node_param_values
            .insert("chiff_noise_level".to_string(), chiff);
        self.device_rack_state
            .node_param_values
            .insert("bore_resonance_q".to_string(), bore_q);
        self.device_rack_state
            .node_param_values
            .insert("flute_length_cm".to_string(), fl_len);

        self.inspector_state
            .node_param_values
            .insert("jet_velocity_mps".to_string(), jet_vel);
        self.inspector_state
            .node_param_values
            .insert("utaguchi_angle_deg".to_string(), utaguchi);
        self.inspector_state
            .node_param_values
            .insert("meri_kari_cents".to_string(), meri_kari);
        self.inspector_state
            .node_param_values
            .insert("chiff_noise_level".to_string(), chiff);
        self.inspector_state
            .node_param_values
            .insert("bore_resonance_q".to_string(), bore_q);
        self.inspector_state
            .node_param_values
            .insert("flute_length_cm".to_string(), fl_len);

        if let Some(ref bus) = self.live_param_bus {
            let pid_jet = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_uta = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_meri = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_chiff = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_bore = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_flen = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_jet).is_some() {
                bus.set(pid_jet, jet_vel);
            }
            if bus.get(pid_uta).is_some() {
                bus.set(pid_uta, utaguchi);
            }
            if bus.get(pid_meri).is_some() {
                bus.set(pid_meri, meri_kari);
            }
            if bus.get(pid_chiff).is_some() {
                bus.set(pid_chiff, chiff);
            }
            if bus.get(pid_bore).is_some() {
                bus.set(pid_bore, bore_q);
            }
            if bus.get(pid_flen).is_some() {
                bus.set(pid_flen, fl_len);
            }
        }
    }

    pub fn open_shakuhachi_hud(&mut self) {
        self.show_shakuhachi_modal = true;
    }

    pub fn close_shakuhachi_hud(&mut self) {
        self.show_shakuhachi_modal = false;
    }

    pub fn is_shakuhachi_hud_open(&self) -> bool {
        self.show_shakuhachi_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_sitar_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_sitar_modal {
            return;
        }

        let mut is_open = self.show_sitar_modal;
        let mut close_modal = false;

        egui::Window::new("🪕 Physical Modeling Sitar Curved Jawari Bridge HUD")
            .id(egui::Id::new("sitar_hud_modal"))
            .open(&mut is_open)
            .default_size([760.0, 560.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Curved Jawari Buzz Bridge, Sympathetic Tarab Resonators & Meend Deflection")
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
                self.sitar_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_sitar_modal = is_open;
        self.sync_sitar_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_sitar_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let strike_vel = self.sitar_view.strike_velocity;
        let meend = self.sitar_view.meend_pull_semitones;
        let jawari_gap = self.sitar_view.jawari_gap_mm;
        let jiva_pos = self.sitar_view.jiva_thread_pos;
        let tarab = self.sitar_view.tarab_bleed;
        let chikari = if self.sitar_view.chikari_active {
            1.0
        } else {
            0.0
        };

        self.device_rack_state
            .node_param_values
            .insert("strike_velocity".to_string(), strike_vel);
        self.device_rack_state
            .node_param_values
            .insert("meend_pull_semitones".to_string(), meend);
        self.device_rack_state
            .node_param_values
            .insert("jawari_gap_mm".to_string(), jawari_gap);
        self.device_rack_state
            .node_param_values
            .insert("jiva_thread_pos".to_string(), jiva_pos);
        self.device_rack_state
            .node_param_values
            .insert("tarab_bleed".to_string(), tarab);
        self.device_rack_state
            .node_param_values
            .insert("chikari_active".to_string(), chikari);

        self.inspector_state
            .node_param_values
            .insert("strike_velocity".to_string(), strike_vel);
        self.inspector_state
            .node_param_values
            .insert("meend_pull_semitones".to_string(), meend);
        self.inspector_state
            .node_param_values
            .insert("jawari_gap_mm".to_string(), jawari_gap);
        self.inspector_state
            .node_param_values
            .insert("jiva_thread_pos".to_string(), jiva_pos);
        self.inspector_state
            .node_param_values
            .insert("tarab_bleed".to_string(), tarab);
        self.inspector_state
            .node_param_values
            .insert("chikari_active".to_string(), chikari);

        if let Some(ref bus) = self.live_param_bus {
            let pid_vel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_meend = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_gap = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_jiva = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_tarab = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_chikari = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_vel).is_some() {
                bus.set(pid_vel, strike_vel);
            }
            if bus.get(pid_meend).is_some() {
                bus.set(pid_meend, meend);
            }
            if bus.get(pid_gap).is_some() {
                bus.set(pid_gap, jawari_gap);
            }
            if bus.get(pid_jiva).is_some() {
                bus.set(pid_jiva, jiva_pos);
            }
            if bus.get(pid_tarab).is_some() {
                bus.set(pid_tarab, tarab);
            }
            if bus.get(pid_chikari).is_some() {
                bus.set(pid_chikari, chikari);
            }
        }
    }

    pub fn open_sitar_hud(&mut self) {
        self.show_sitar_modal = true;
    }

    pub fn close_sitar_hud(&mut self) {
        self.show_sitar_modal = false;
    }

    pub fn is_sitar_hud_open(&self) -> bool {
        self.show_sitar_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_turkish_ney_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_turkish_ney_modal {
            return;
        }

        let mut is_open = self.show_turkish_ney_modal;
        let mut close_modal = false;

        egui::Window::new("🪈 Physical Modeling Turkish Ney Reed Flute HUD")
            .id(egui::Id::new("turkish_ney_hud_modal"))
            .open(&mut is_open)
            .default_size([780.0, 540.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Baspare Horn Lip Jet Vortex, Acoustic Bore Circulation & Octave Overblowing")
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
                self.turkish_ney_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_turkish_ney_modal = is_open;
        self.sync_turkish_ney_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_turkish_ney_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let jet_vel = self.turkish_ney_view.jet_velocity_mps;
        let angle = self.turkish_ney_view.embouchure_angle_deg;
        let bore_len = self.turkish_ney_view.bore_length_cm;
        let turb = self.turkish_ney_view.airjet_turbulence_noise;
        let loss = self.turkish_ney_view.bore_loss_factor;
        let q = self.turkish_ney_view.acoustic_q;

        self.device_rack_state
            .node_param_values
            .insert("jet_velocity_mps".to_string(), jet_vel);
        self.device_rack_state
            .node_param_values
            .insert("embouchure_angle_deg".to_string(), angle);
        self.device_rack_state
            .node_param_values
            .insert("bore_length_cm".to_string(), bore_len);
        self.device_rack_state
            .node_param_values
            .insert("airjet_turbulence_noise".to_string(), turb);
        self.device_rack_state
            .node_param_values
            .insert("bore_loss_factor".to_string(), loss);
        self.device_rack_state
            .node_param_values
            .insert("acoustic_q".to_string(), q);

        self.inspector_state
            .node_param_values
            .insert("jet_velocity_mps".to_string(), jet_vel);
        self.inspector_state
            .node_param_values
            .insert("embouchure_angle_deg".to_string(), angle);
        self.inspector_state
            .node_param_values
            .insert("bore_length_cm".to_string(), bore_len);
        self.inspector_state
            .node_param_values
            .insert("airjet_turbulence_noise".to_string(), turb);
        self.inspector_state
            .node_param_values
            .insert("bore_loss_factor".to_string(), loss);
        self.inspector_state
            .node_param_values
            .insert("acoustic_q".to_string(), q);

        if let Some(ref bus) = self.live_param_bus {
            let pid_jet = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_ang = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_len = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_turb = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_loss = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_q = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_jet).is_some() {
                bus.set(pid_jet, jet_vel);
            }
            if bus.get(pid_ang).is_some() {
                bus.set(pid_ang, angle);
            }
            if bus.get(pid_len).is_some() {
                bus.set(pid_len, bore_len);
            }
            if bus.get(pid_turb).is_some() {
                bus.set(pid_turb, turb);
            }
            if bus.get(pid_loss).is_some() {
                bus.set(pid_loss, loss);
            }
            if bus.get(pid_q).is_some() {
                bus.set(pid_q, q);
            }
        }
    }

    pub fn open_turkish_ney_hud(&mut self) {
        self.show_turkish_ney_modal = true;
    }

    pub fn close_turkish_ney_hud(&mut self) {
        self.show_turkish_ney_modal = false;
    }

    pub fn is_turkish_ney_hud_open(&self) -> bool {
        self.show_turkish_ney_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_steelpan_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_steelpan_modal {
            return;
        }

        let mut is_open = self.show_steelpan_modal;
        let mut close_modal = false;

        egui::Window::new("🛢 Physical Modeling Caribbean Steelpan Annular Resonance HUD")
            .id(egui::Id::new("steelpan_hud_modal"))
            .open(&mut is_open)
            .default_size([780.0, 540.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Concave Stamped Oil Drum Bowl, Annular Ring Coupling & Modal Mallet Strike Dynamics")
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
                self.steelpan_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_steelpan_modal = is_open;
        self.sync_steelpan_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_steelpan_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let strike_rad = self.steelpan_view.strike_radial_pos;
        let strike_vel = self.steelpan_view.strike_velocity;
        let gauge = self.steelpan_view.steel_gauge_mm;
        let damp = self.steelpan_view.damping_s;
        let coupling = self.steelpan_view.coupling_resonance;
        let rings = self.steelpan_view.annular_ring_count as f32;

        self.device_rack_state
            .node_param_values
            .insert("strike_radial_pos".to_string(), strike_rad);
        self.device_rack_state
            .node_param_values
            .insert("strike_velocity".to_string(), strike_vel);
        self.device_rack_state
            .node_param_values
            .insert("steel_gauge_mm".to_string(), gauge);
        self.device_rack_state
            .node_param_values
            .insert("damping_s".to_string(), damp);
        self.device_rack_state
            .node_param_values
            .insert("coupling_resonance".to_string(), coupling);
        self.device_rack_state
            .node_param_values
            .insert("annular_ring_count".to_string(), rings);

        self.device_rack_state
            .node_param_values
            .insert("strike_vel".to_string(), strike_vel);
        self.device_rack_state
            .node_param_values
            .insert("shell_depth".to_string(), gauge * 15.0);
        self.device_rack_state
            .node_param_values
            .insert("ring_res".to_string(), coupling);
        self.device_rack_state
            .node_param_values
            .insert("damping".to_string(), (damp / 5.0).clamp(0.0, 1.0));

        self.inspector_state
            .node_param_values
            .insert("strike_radial_pos".to_string(), strike_rad);
        self.inspector_state
            .node_param_values
            .insert("strike_velocity".to_string(), strike_vel);
        self.inspector_state
            .node_param_values
            .insert("steel_gauge_mm".to_string(), gauge);
        self.inspector_state
            .node_param_values
            .insert("damping_s".to_string(), damp);
        self.inspector_state
            .node_param_values
            .insert("coupling_resonance".to_string(), coupling);
        self.inspector_state
            .node_param_values
            .insert("annular_ring_count".to_string(), rings);

        self.inspector_state
            .node_param_values
            .insert("strike_vel".to_string(), strike_vel);
        self.inspector_state
            .node_param_values
            .insert("shell_depth".to_string(), gauge * 15.0);
        self.inspector_state
            .node_param_values
            .insert("ring_res".to_string(), coupling);
        self.inspector_state
            .node_param_values
            .insert("damping".to_string(), (damp / 5.0).clamp(0.0, 1.0));

        if let Some(ref bus) = self.live_param_bus {
            let pid_rad = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_vel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_gauge = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_damp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_ring = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_rings = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_rad).is_some() {
                bus.set(pid_rad, strike_rad);
            }
            if bus.get(pid_vel).is_some() {
                bus.set(pid_vel, strike_vel);
            }
            if bus.get(pid_gauge).is_some() {
                bus.set(pid_gauge, gauge);
            }
            if bus.get(pid_damp).is_some() {
                bus.set(pid_damp, damp);
            }
            if bus.get(pid_ring).is_some() {
                bus.set(pid_ring, coupling);
            }
            if bus.get(pid_rings).is_some() {
                bus.set(pid_rings, rings);
            }
        }
    }

    pub fn open_steelpan_hud(&mut self) {
        self.show_steelpan_modal = true;
    }

    pub fn close_steelpan_hud(&mut self) {
        self.show_steelpan_modal = false;
    }

    pub fn is_steelpan_hud_open(&self) -> bool {
        self.show_steelpan_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_mbira_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_mbira_modal {
            return;
        }

        let mut is_open = self.show_mbira_modal;
        let mut close_modal = false;

        egui::Window::new("🎵 Physical Modeling Lamellophone Mbira & Kalimba Tine HUD")
            .id(egui::Id::new("mbira_hud_modal"))
            .open(&mut is_open)
            .default_size([780.0, 540.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Forged Spring Steel Tine Dispersion, Calabash Gourd Resonator & Jingler Bottlecap Buzz")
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
                self.mbira_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_mbira_modal = is_open;
        self.sync_mbira_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_mbira_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let force = self.mbira_view.pluck_force_n;
        let buzz = self.mbira_view.buzz_intensity_pct;
        let disp = self.mbira_view.modal_dispersion_coeff;
        let decay = self.mbira_view.tine_decay_s;
        let q = self.mbira_view.cavity_q_factor;
        let tines = self.mbira_view.tine_count as f32;

        self.device_rack_state
            .node_param_values
            .insert("pluck_force_n".to_string(), force);
        self.device_rack_state
            .node_param_values
            .insert("buzz_intensity_pct".to_string(), buzz);
        self.device_rack_state
            .node_param_values
            .insert("modal_dispersion_coeff".to_string(), disp);
        self.device_rack_state
            .node_param_values
            .insert("tine_decay_s".to_string(), decay);
        self.device_rack_state
            .node_param_values
            .insert("cavity_q_factor".to_string(), q);
        self.device_rack_state
            .node_param_values
            .insert("tine_count".to_string(), tines);

        self.device_rack_state
            .node_param_values
            .insert("pluck_velocity".to_string(), (force / 5.0).clamp(0.1, 1.0));
        self.device_rack_state
            .node_param_values
            .insert("bottlecap_buzz".to_string(), buzz);
        self.device_rack_state
            .node_param_values
            .insert("gourd_resonator_q".to_string(), q);
        self.device_rack_state
            .node_param_values
            .insert("tongue_length_mm".to_string(), (1.0 - disp) * 90.0 + 30.0);

        self.inspector_state
            .node_param_values
            .insert("pluck_force_n".to_string(), force);
        self.inspector_state
            .node_param_values
            .insert("buzz_intensity_pct".to_string(), buzz);
        self.inspector_state
            .node_param_values
            .insert("modal_dispersion_coeff".to_string(), disp);
        self.inspector_state
            .node_param_values
            .insert("tine_decay_s".to_string(), decay);
        self.inspector_state
            .node_param_values
            .insert("cavity_q_factor".to_string(), q);
        self.inspector_state
            .node_param_values
            .insert("tine_count".to_string(), tines);

        self.inspector_state
            .node_param_values
            .insert("pluck_velocity".to_string(), (force / 5.0).clamp(0.1, 1.0));
        self.inspector_state
            .node_param_values
            .insert("bottlecap_buzz".to_string(), buzz);
        self.inspector_state
            .node_param_values
            .insert("gourd_resonator_q".to_string(), q);
        self.inspector_state
            .node_param_values
            .insert("tongue_length_mm".to_string(), (1.0 - disp) * 90.0 + 30.0);

        if let Some(ref bus) = self.live_param_bus {
            let pid_force = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_buzz = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_disp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_decay = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_q = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_tines = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_force).is_some() {
                bus.set(pid_force, force);
            }
            if bus.get(pid_buzz).is_some() {
                bus.set(pid_buzz, buzz);
            }
            if bus.get(pid_disp).is_some() {
                bus.set(pid_disp, disp);
            }
            if bus.get(pid_decay).is_some() {
                bus.set(pid_decay, decay);
            }
            if bus.get(pid_q).is_some() {
                bus.set(pid_q, q);
            }
            if bus.get(pid_tines).is_some() {
                bus.set(pid_tines, tines);
            }
        }
    }

    pub fn open_mbira_hud(&mut self) {
        self.show_mbira_modal = true;
    }

    pub fn close_mbira_hud(&mut self) {
        self.show_mbira_modal = false;
    }

    pub fn is_mbira_hud_open(&self) -> bool {
        self.show_mbira_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_koto_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_koto_modal {
            return;
        }

        let mut is_open = self.show_koto_modal;
        let mut close_modal = false;

        egui::Window::new("箏 Physical Modeling Japanese 13-String Koto Zither HUD")
            .id(egui::Id::new("koto_hud_modal"))
            .open(&mut is_open)
            .default_size([780.0, 540.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("13-String Paulownia Zither Body, Movable Ji Bridges & Oshi-Ite String Tension HUD")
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
                self.koto_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_koto_modal = is_open;
        self.sync_koto_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_koto_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let tsume = self.koto_view.tsume_velocity;
        let oshi_ite = self.koto_view.oshi_ite_force_n;
        let release = self.koto_view.hiki_iro_release;
        let bridge = self.koto_view.ji_bridge_offset;
        let bleed = self.koto_view.behind_bridge_bleed;
        let wood = self.koto_view.body_wood_resonance;

        self.device_rack_state
            .node_param_values
            .insert("tsume_velocity".to_string(), tsume);
        self.device_rack_state
            .node_param_values
            .insert("oshi_ite_force_n".to_string(), oshi_ite);
        self.device_rack_state
            .node_param_values
            .insert("hiki_iro_release".to_string(), release);
        self.device_rack_state
            .node_param_values
            .insert("ji_bridge_offset".to_string(), bridge);
        self.device_rack_state
            .node_param_values
            .insert("behind_bridge_bleed".to_string(), bleed);
        self.device_rack_state
            .node_param_values
            .insert("body_wood_resonance".to_string(), wood);

        self.device_rack_state
            .node_param_values
            .insert("pluck_vel".to_string(), tsume);
        self.device_rack_state
            .node_param_values
            .insert("string_tension".to_string(), oshi_ite);
        self.device_rack_state
            .node_param_values
            .insert("bridge_offset".to_string(), bridge);
        self.device_rack_state
            .node_param_values
            .insert("body_res".to_string(), wood);

        self.inspector_state
            .node_param_values
            .insert("tsume_velocity".to_string(), tsume);
        self.inspector_state
            .node_param_values
            .insert("oshi_ite_force_n".to_string(), oshi_ite);
        self.inspector_state
            .node_param_values
            .insert("hiki_iro_release".to_string(), release);
        self.inspector_state
            .node_param_values
            .insert("ji_bridge_offset".to_string(), bridge);
        self.inspector_state
            .node_param_values
            .insert("behind_bridge_bleed".to_string(), bleed);
        self.inspector_state
            .node_param_values
            .insert("body_wood_resonance".to_string(), wood);

        self.inspector_state
            .node_param_values
            .insert("pluck_vel".to_string(), tsume);
        self.inspector_state
            .node_param_values
            .insert("string_tension".to_string(), oshi_ite);
        self.inspector_state
            .node_param_values
            .insert("bridge_offset".to_string(), bridge);
        self.inspector_state
            .node_param_values
            .insert("body_res".to_string(), wood);

        if let Some(ref bus) = self.live_param_bus {
            let pid_tsume = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_oshi_ite = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_release = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_bridge = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_bleed = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_wood = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_tsume).is_some() {
                bus.set(pid_tsume, tsume);
            }
            if bus.get(pid_oshi_ite).is_some() {
                bus.set(pid_oshi_ite, oshi_ite);
            }
            if bus.get(pid_release).is_some() {
                bus.set(pid_release, release);
            }
            if bus.get(pid_bridge).is_some() {
                bus.set(pid_bridge, bridge);
            }
            if bus.get(pid_bleed).is_some() {
                bus.set(pid_bleed, bleed);
            }
            if bus.get(pid_wood).is_some() {
                bus.set(pid_wood, wood);
            }
        }
    }

    pub fn open_koto_hud(&mut self) {
        self.show_koto_modal = true;
    }

    pub fn close_koto_hud(&mut self) {
        self.show_koto_modal = false;
    }

    pub fn is_koto_hud_open(&self) -> bool {
        self.show_koto_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_gamelan_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_gamelan_modal {
            return;
        }

        let mut is_open = self.show_gamelan_modal;
        let mut close_modal = false;

        egui::Window::new("🔔 Physical Modeling Balinese Gamelan Gender Metallophone HUD")
            .id(egui::Id::new("gamelan_hud_modal"))
            .open(&mut is_open)
            .default_size([780.0, 540.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Suspended Bronze Bar Inharmonicity, Tuned Bamboo Resonator Cavity & Ombak Beating HUD")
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
                self.gamelan_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_gamelan_modal = is_open;
        self.sync_gamelan_hud_state();
    }
}
