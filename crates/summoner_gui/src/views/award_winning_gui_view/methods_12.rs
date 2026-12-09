use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_gamelan_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let hardness = self.gamelan_view.mallet_hardness;
        let ombak = self.gamelan_view.ombak_rate_hz;
        let bar_count = self.gamelan_view.bar_count as f32;
        let thickness = self.gamelan_view.bronze_thickness_mm;
        let damping = self.gamelan_view.damping_factor;
        let res_q = self.gamelan_view.resonator_coupling_q;

        self.device_rack_state
            .node_param_values
            .insert("mallet_hardness".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("ombak_rate_hz".to_string(), ombak);
        self.device_rack_state
            .node_param_values
            .insert("bar_count".to_string(), bar_count);
        self.device_rack_state
            .node_param_values
            .insert("bronze_thickness_mm".to_string(), thickness);
        self.device_rack_state
            .node_param_values
            .insert("damping_factor".to_string(), damping);
        self.device_rack_state
            .node_param_values
            .insert("resonator_coupling_q".to_string(), res_q);

        self.device_rack_state
            .node_param_values
            .insert("mallet_hard".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("ombak_rate".to_string(), ombak);
        self.device_rack_state
            .node_param_values
            .insert("thickness_mm".to_string(), thickness);
        self.device_rack_state
            .node_param_values
            .insert("resonator_q".to_string(), res_q);

        self.inspector_state
            .node_param_values
            .insert("mallet_hardness".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("ombak_rate_hz".to_string(), ombak);
        self.inspector_state
            .node_param_values
            .insert("bar_count".to_string(), bar_count);
        self.inspector_state
            .node_param_values
            .insert("bronze_thickness_mm".to_string(), thickness);
        self.inspector_state
            .node_param_values
            .insert("damping_factor".to_string(), damping);
        self.inspector_state
            .node_param_values
            .insert("resonator_coupling_q".to_string(), res_q);

        self.inspector_state
            .node_param_values
            .insert("mallet_hard".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("ombak_rate".to_string(), ombak);
        self.inspector_state
            .node_param_values
            .insert("thickness_mm".to_string(), thickness);
        self.inspector_state
            .node_param_values
            .insert("resonator_q".to_string(), res_q);

        if let Some(ref bus) = self.live_param_bus {
            let pid_hard = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_ombak = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_count = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_thick = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_damp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_res_q = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_hard).is_some() {
                bus.set(pid_hard, hardness);
            }
            if bus.get(pid_ombak).is_some() {
                bus.set(pid_ombak, ombak);
            }
            if bus.get(pid_count).is_some() {
                bus.set(pid_count, bar_count);
            }
            if bus.get(pid_thick).is_some() {
                bus.set(pid_thick, thickness);
            }
            if bus.get(pid_damp).is_some() {
                bus.set(pid_damp, damping);
            }
            if bus.get(pid_res_q).is_some() {
                bus.set(pid_res_q, res_q);
            }
        }
    }

    pub fn open_gamelan_hud(&mut self) {
        self.show_gamelan_modal = true;
    }

    pub fn close_gamelan_hud(&mut self) {
        self.show_gamelan_modal = false;
    }

    pub fn is_gamelan_hud_open(&self) -> bool {
        self.show_gamelan_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_dulcimer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_dulcimer_modal {
            return;
        }

        let mut is_open = self.show_dulcimer_modal;
        let mut close_modal = false;

        egui::Window::new("🎼 Physical Modeling Hammered Dulcimer & Cimbalom String Dispersion HUD")
            .id(egui::Id::new("dulcimer_hud_modal"))
            .open(&mut is_open)
            .default_size([780.0, 540.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Trapezoidal Multi-Course Soundboard, Dual Treble/Bass Bridges & Hammer Strike HUD")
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
                self.dulcimer_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_dulcimer_modal = is_open;
        self.sync_dulcimer_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_dulcimer_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let strike_pos = self.dulcimer_view.strike_pos_ratio;
        let hardness = self.dulcimer_view.hammer_hardness;
        let inharm = self.dulcimer_view.inharmonicity_coeff;
        let decay = self.dulcimer_view.decay_s;
        let coupling = self.dulcimer_view.bridge_coupling;
        let damper = if self.dulcimer_view.damper_pedal {
            1.0
        } else {
            0.0
        };

        self.device_rack_state
            .node_param_values
            .insert("strike_pos_ratio".to_string(), strike_pos);
        self.device_rack_state
            .node_param_values
            .insert("hammer_hardness".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("inharmonicity_coeff".to_string(), inharm);
        self.device_rack_state
            .node_param_values
            .insert("decay_s".to_string(), decay);
        self.device_rack_state
            .node_param_values
            .insert("bridge_coupling".to_string(), coupling);
        self.device_rack_state
            .node_param_values
            .insert("damper_pedal".to_string(), damper);

        self.device_rack_state
            .node_param_values
            .insert("strike_pos".to_string(), strike_pos);
        self.device_rack_state
            .node_param_values
            .insert("hammer_hard".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("inharm".to_string(), inharm);
        self.device_rack_state
            .node_param_values
            .insert("decay".to_string(), decay);

        self.inspector_state
            .node_param_values
            .insert("strike_pos_ratio".to_string(), strike_pos);
        self.inspector_state
            .node_param_values
            .insert("hammer_hardness".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("inharmonicity_coeff".to_string(), inharm);
        self.inspector_state
            .node_param_values
            .insert("decay_s".to_string(), decay);
        self.inspector_state
            .node_param_values
            .insert("bridge_coupling".to_string(), coupling);
        self.inspector_state
            .node_param_values
            .insert("damper_pedal".to_string(), damper);

        self.inspector_state
            .node_param_values
            .insert("strike_pos".to_string(), strike_pos);
        self.inspector_state
            .node_param_values
            .insert("hammer_hard".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("inharm".to_string(), inharm);
        self.inspector_state
            .node_param_values
            .insert("decay".to_string(), decay);

        if let Some(ref bus) = self.live_param_bus {
            let pid_strike = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_hard = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_inharm = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_decay = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_coup = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_damp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_strike).is_some() {
                bus.set(pid_strike, strike_pos);
            }
            if bus.get(pid_hard).is_some() {
                bus.set(pid_hard, hardness);
            }
            if bus.get(pid_inharm).is_some() {
                bus.set(pid_inharm, inharm);
            }
            if bus.get(pid_decay).is_some() {
                bus.set(pid_decay, decay);
            }
            if bus.get(pid_coup).is_some() {
                bus.set(pid_coup, coupling);
            }
            if bus.get(pid_damp).is_some() {
                bus.set(pid_damp, damper);
            }
        }
    }

    pub fn open_dulcimer_hud(&mut self) {
        self.show_dulcimer_modal = true;
    }

    pub fn close_dulcimer_hud(&mut self) {
        self.show_dulcimer_modal = false;
    }

    pub fn is_dulcimer_hud_open(&self) -> bool {
        self.show_dulcimer_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_clavinet_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_clavinet_modal {
            return;
        }

        let mut is_open = self.show_clavinet_modal;
        let mut close_modal = false;

        egui::Window::new("⚡ Electromechanical Clavinet D6 String-Anvil Collision HUD")
            .id(egui::Id::new("clavinet_hud_modal"))
            .open(&mut is_open)
            .default_size([780.0, 540.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Rubber Anvil Impact Force, Dual Pickup Cancellation & 4-Way Rocker Tone Switch Bank HUD")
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
                self.clavinet_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_clavinet_modal = is_open;
        self.sync_clavinet_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_clavinet_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let hardness = self.clavinet_view.anvil_hardness;
        let damping = self.clavinet_view.yarn_damping;
        let blend = self.clavinet_view.pickup_blend;
        let phase = self.clavinet_view.pickup_phase_deg;
        let auto_wah = self.clavinet_view.auto_wah_mix;
        let level = self.clavinet_view.master_level;

        self.device_rack_state
            .node_param_values
            .insert("anvil_hardness".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("yarn_damping".to_string(), damping);
        self.device_rack_state
            .node_param_values
            .insert("pickup_blend".to_string(), blend);
        self.device_rack_state
            .node_param_values
            .insert("pickup_phase_deg".to_string(), phase);
        self.device_rack_state
            .node_param_values
            .insert("auto_wah_mix".to_string(), auto_wah);
        self.device_rack_state
            .node_param_values
            .insert("master_level".to_string(), level);

        self.device_rack_state
            .node_param_values
            .insert("anvil_hard".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("damping".to_string(), damping);
        self.device_rack_state
            .node_param_values
            .insert("blend".to_string(), blend);
        self.device_rack_state
            .node_param_values
            .insert("phase_deg".to_string(), phase);

        self.inspector_state
            .node_param_values
            .insert("anvil_hardness".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("yarn_damping".to_string(), damping);
        self.inspector_state
            .node_param_values
            .insert("pickup_blend".to_string(), blend);
        self.inspector_state
            .node_param_values
            .insert("pickup_phase_deg".to_string(), phase);
        self.inspector_state
            .node_param_values
            .insert("auto_wah_mix".to_string(), auto_wah);
        self.inspector_state
            .node_param_values
            .insert("master_level".to_string(), level);

        self.inspector_state
            .node_param_values
            .insert("anvil_hard".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("damping".to_string(), damping);
        self.inspector_state
            .node_param_values
            .insert("blend".to_string(), blend);
        self.inspector_state
            .node_param_values
            .insert("phase_deg".to_string(), phase);

        if let Some(ref bus) = self.live_param_bus {
            let pid_anvil = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_damp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_blend = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_phase = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_wah = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_level = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_anvil).is_some() {
                bus.set(pid_anvil, hardness);
            }
            if bus.get(pid_damp).is_some() {
                bus.set(pid_damp, damping);
            }
            if bus.get(pid_blend).is_some() {
                bus.set(pid_blend, blend);
            }
            if bus.get(pid_phase).is_some() {
                bus.set(pid_phase, phase);
            }
            if bus.get(pid_wah).is_some() {
                bus.set(pid_wah, auto_wah);
            }
            if bus.get(pid_level).is_some() {
                bus.set(pid_level, level);
            }
        }
    }

    pub fn open_clavinet_hud(&mut self) {
        self.show_clavinet_modal = true;
    }

    pub fn close_clavinet_hud(&mut self) {
        self.show_clavinet_modal = false;
    }

    pub fn is_clavinet_hud_open(&self) -> bool {
        self.show_clavinet_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_grand_piano_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_grand_piano_modal {
            return;
        }

        let mut is_open = self.show_grand_piano_modal;
        let mut close_modal = false;

        egui::Window::new(
            "🎹 Physical Modeling Concert Grand Piano HUD & 3-String Unison Phase Portrait",
        )
        .id(egui::Id::new("grand_piano_hud_modal"))
        .open(&mut is_open)
        .default_size([780.0, 540.0])
        .collapsible(false)
        .resizable(true)
        .show(ui.ctx(), |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(
                        "3-String Unison Prompt/Aftersound Dual Decay, Felt Hardness & 3-Pedal HUD",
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
            self.grand_piano_view.ui(ui);
        });

        if close_modal {
            is_open = false;
        }
        self.show_grand_piano_modal = is_open;
        self.sync_grand_piano_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_grand_piano_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let strike_vel = self.grand_piano_view.strike_velocity;
        let hardness = self.grand_piano_view.hammer_hardness;
        let damper = self.grand_piano_view.damper_lift_pos;
        let una_corda = self.grand_piano_view.una_corda_shift;
        let sostenuto = if self.grand_piano_view.sostenuto_engaged {
            1.0
        } else {
            0.0
        };
        let detune = self.grand_piano_view.unison_detune_cents;

        self.device_rack_state
            .node_param_values
            .insert("strike_velocity".to_string(), strike_vel);
        self.device_rack_state
            .node_param_values
            .insert("hammer_hardness".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("damper_lift_pos".to_string(), damper);
        self.device_rack_state
            .node_param_values
            .insert("una_corda_shift".to_string(), una_corda);
        self.device_rack_state
            .node_param_values
            .insert("sostenuto_engaged".to_string(), sostenuto);
        self.device_rack_state
            .node_param_values
            .insert("unison_detune_cents".to_string(), detune);

        self.device_rack_state
            .node_param_values
            .insert("velocity".to_string(), strike_vel);
        self.device_rack_state
            .node_param_values
            .insert("hardness".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("sustain".to_string(), damper);
        self.device_rack_state
            .node_param_values
            .insert("detune".to_string(), detune);

        self.inspector_state
            .node_param_values
            .insert("strike_velocity".to_string(), strike_vel);
        self.inspector_state
            .node_param_values
            .insert("hammer_hardness".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("damper_lift_pos".to_string(), damper);
        self.inspector_state
            .node_param_values
            .insert("una_corda_shift".to_string(), una_corda);
        self.inspector_state
            .node_param_values
            .insert("sostenuto_engaged".to_string(), sostenuto);
        self.inspector_state
            .node_param_values
            .insert("unison_detune_cents".to_string(), detune);

        self.inspector_state
            .node_param_values
            .insert("velocity".to_string(), strike_vel);
        self.inspector_state
            .node_param_values
            .insert("hardness".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("sustain".to_string(), damper);
        self.inspector_state
            .node_param_values
            .insert("detune".to_string(), detune);

        if let Some(ref bus) = self.live_param_bus {
            let pid_vel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_hard = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_damper = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_una = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_sost = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_detune = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_vel).is_some() {
                bus.set(pid_vel, strike_vel);
            }
            if bus.get(pid_hard).is_some() {
                bus.set(pid_hard, hardness);
            }
            if bus.get(pid_damper).is_some() {
                bus.set(pid_damper, damper);
            }
            if bus.get(pid_una).is_some() {
                bus.set(pid_una, una_corda);
            }
            if bus.get(pid_sost).is_some() {
                bus.set(pid_sost, sostenuto);
            }
            if bus.get(pid_detune).is_some() {
                bus.set(pid_detune, detune);
            }
        }
    }

    pub fn open_grand_piano_hud(&mut self) {
        self.show_grand_piano_modal = true;
    }

    pub fn close_grand_piano_hud(&mut self) {
        self.show_grand_piano_modal = false;
    }

    pub fn is_grand_piano_hud_open(&self) -> bool {
        self.show_grand_piano_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_pipe_organ_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_pipe_organ_modal {
            return;
        }

        let mut is_open = self.show_pipe_organ_modal;
        let mut close_modal = false;

        egui::Window::new("⛪ Physical Modeling Pipe Organ Windchest & Flue Acoustic Turbulence HUD")
            .id(egui::Id::new("pipe_organ_hud_modal"))
            .open(&mut is_open)
            .default_size([800.0, 560.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Pipe Organ Windchest Fluid Jet Dynamics, Cutup Ratio, Chiff Transient & 8-Harmonic Spectrum HUD")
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
                self.pipe_organ_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_pipe_organ_modal = is_open;
        self.sync_pipe_organ_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_pipe_organ_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let pressure = self.pipe_organ_view.wind_pressure_mmh2o;
        let cutup = self.pipe_organ_view.cutup_ratio;
        let length = self.pipe_organ_view.pipe_length_ft;
        let chiff = self.pipe_organ_view.chiff_duration_ms;
        let turb = self.pipe_organ_view.turbulence_noise_level;
        let velocity = self.pipe_organ_view.flue_air_velocity_mps;

        self.device_rack_state
            .node_param_values
            .insert("wind_pressure_mmh2o".to_string(), pressure);
        self.device_rack_state
            .node_param_values
            .insert("cutup_ratio".to_string(), cutup);
        self.device_rack_state
            .node_param_values
            .insert("pipe_length_ft".to_string(), length);
        self.device_rack_state
            .node_param_values
            .insert("chiff_duration_ms".to_string(), chiff);
        self.device_rack_state
            .node_param_values
            .insert("turbulence_noise_level".to_string(), turb);
        self.device_rack_state
            .node_param_values
            .insert("flue_air_velocity_mps".to_string(), velocity);

        self.device_rack_state
            .node_param_values
            .insert("wind_pressure".to_string(), pressure);
        self.device_rack_state
            .node_param_values
            .insert("cutup".to_string(), cutup);
        self.device_rack_state
            .node_param_values
            .insert("pipe_length".to_string(), length);
        self.device_rack_state
            .node_param_values
            .insert("chiff".to_string(), chiff);

        self.inspector_state
            .node_param_values
            .insert("wind_pressure_mmh2o".to_string(), pressure);
        self.inspector_state
            .node_param_values
            .insert("cutup_ratio".to_string(), cutup);
        self.inspector_state
            .node_param_values
            .insert("pipe_length_ft".to_string(), length);
        self.inspector_state
            .node_param_values
            .insert("chiff_duration_ms".to_string(), chiff);
        self.inspector_state
            .node_param_values
            .insert("turbulence_noise_level".to_string(), turb);
        self.inspector_state
            .node_param_values
            .insert("flue_air_velocity_mps".to_string(), velocity);

        self.inspector_state
            .node_param_values
            .insert("wind_pressure".to_string(), pressure);
        self.inspector_state
            .node_param_values
            .insert("cutup".to_string(), cutup);
        self.inspector_state
            .node_param_values
            .insert("pipe_length".to_string(), length);
        self.inspector_state
            .node_param_values
            .insert("chiff".to_string(), chiff);

        if let Some(ref bus) = self.live_param_bus {
            let pid_press = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_cut = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_len = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_chiff = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_turb = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_vel = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_press).is_some() {
                bus.set(pid_press, pressure);
            }
            if bus.get(pid_cut).is_some() {
                bus.set(pid_cut, cutup);
            }
            if bus.get(pid_len).is_some() {
                bus.set(pid_len, length);
            }
            if bus.get(pid_chiff).is_some() {
                bus.set(pid_chiff, chiff);
            }
            if bus.get(pid_turb).is_some() {
                bus.set(pid_turb, turb);
            }
            if bus.get(pid_vel).is_some() {
                bus.set(pid_vel, velocity);
            }
        }
    }

    pub fn open_pipe_organ_hud(&mut self) {
        self.show_pipe_organ_modal = true;
    }

    pub fn close_pipe_organ_hud(&mut self) {
        self.show_pipe_organ_modal = false;
    }

    pub fn is_pipe_organ_hud_open(&self) -> bool {
        self.show_pipe_organ_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_electric_piano_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_electric_piano_modal {
            return;
        }

        let mut is_open = self.show_electric_piano_modal;
        let mut close_modal = false;

        egui::Window::new("⚡ Physical Modeling Electromechanical Tine & Reed Electric Piano HUD")
            .id(egui::Id::new("electric_piano_hud_modal"))
            .open(&mut is_open)
            .default_size([780.0, 540.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Tine Tip Alignment, Inductive Pickup Air-Gap & Barking Non-Linear Transfer HUD")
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
                self.electric_piano_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_electric_piano_modal = is_open;
        self.sync_electric_piano_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_electric_piano_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let air_gap = self.electric_piano_view.air_gap_mm;
        let offset = self.electric_piano_view.alignment_offset_mm;
        let hardness = self.electric_piano_view.hammer_hardness;
        let bark = self.electric_piano_view.bark_drive;
        let tonebar = self.electric_piano_view.tonebar_coupling;
        let clunk = self.electric_piano_view.damper_clunk_volume;
        let trem_rate = self.electric_piano_view.tremolo_rate_hz;
        let trem_depth = self.electric_piano_view.tremolo_depth;
        let drive = self.electric_piano_view.tube_drive_db;

        self.device_rack_state
            .node_param_values
            .insert("air_gap_mm".to_string(), air_gap);
        self.device_rack_state
            .node_param_values
            .insert("alignment_offset_mm".to_string(), offset);
        self.device_rack_state
            .node_param_values
            .insert("hammer_hardness".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("bark_drive".to_string(), bark);
        self.device_rack_state
            .node_param_values
            .insert("tonebar_coupling".to_string(), tonebar);
        self.device_rack_state
            .node_param_values
            .insert("damper_clunk_volume".to_string(), clunk);
        self.device_rack_state
            .node_param_values
            .insert("tremolo_rate_hz".to_string(), trem_rate);
        self.device_rack_state
            .node_param_values
            .insert("tremolo_depth".to_string(), trem_depth);
        self.device_rack_state
            .node_param_values
            .insert("tube_drive_db".to_string(), drive);

        self.device_rack_state
            .node_param_values
            .insert("air_gap".to_string(), air_gap);
        self.device_rack_state
            .node_param_values
            .insert("offset".to_string(), offset);
        self.device_rack_state
            .node_param_values
            .insert("hardness".to_string(), hardness);
        self.device_rack_state
            .node_param_values
            .insert("bark".to_string(), bark);
        self.device_rack_state
            .node_param_values
            .insert("drive".to_string(), drive);

        self.inspector_state
            .node_param_values
            .insert("air_gap_mm".to_string(), air_gap);
        self.inspector_state
            .node_param_values
            .insert("alignment_offset_mm".to_string(), offset);
        self.inspector_state
            .node_param_values
            .insert("hammer_hardness".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("bark_drive".to_string(), bark);
        self.inspector_state
            .node_param_values
            .insert("tonebar_coupling".to_string(), tonebar);
        self.inspector_state
            .node_param_values
            .insert("damper_clunk_volume".to_string(), clunk);
        self.inspector_state
            .node_param_values
            .insert("tremolo_rate_hz".to_string(), trem_rate);
        self.inspector_state
            .node_param_values
            .insert("tremolo_depth".to_string(), trem_depth);
        self.inspector_state
            .node_param_values
            .insert("tube_drive_db".to_string(), drive);

        self.inspector_state
            .node_param_values
            .insert("air_gap".to_string(), air_gap);
        self.inspector_state
            .node_param_values
            .insert("offset".to_string(), offset);
        self.inspector_state
            .node_param_values
            .insert("hardness".to_string(), hardness);
        self.inspector_state
            .node_param_values
            .insert("bark".to_string(), bark);
        self.inspector_state
            .node_param_values
            .insert("drive".to_string(), drive);

        if let Some(ref bus) = self.live_param_bus {
            let pid_gap = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_off = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_hard = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_bark = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_tone = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_clunk = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_gap).is_some() {
                bus.set(pid_gap, air_gap);
            }
            if bus.get(pid_off).is_some() {
                bus.set(pid_off, offset);
            }
            if bus.get(pid_hard).is_some() {
                bus.set(pid_hard, hardness);
            }
            if bus.get(pid_bark).is_some() {
                bus.set(pid_bark, bark);
            }
            if bus.get(pid_tone).is_some() {
                bus.set(pid_tone, tonebar);
            }
            if bus.get(pid_clunk).is_some() {
                bus.set(pid_clunk, clunk);
            }
        }
    }

    pub fn open_electric_piano_hud(&mut self) {
        self.show_electric_piano_modal = true;
    }

    pub fn close_electric_piano_hud(&mut self) {
        self.show_electric_piano_modal = false;
    }

    pub fn is_electric_piano_hud_open(&self) -> bool {
        self.show_electric_piano_modal
    }
}
