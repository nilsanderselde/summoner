use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn show_bci_eeg_decoder_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_bci_eeg_decoder_modal {
            return;
        }

        let mut is_open = self.show_bci_eeg_decoder_modal;
        let mut close_modal = false;

        egui::Window::new("🧠 10-20 BCI EEG Brainwave Decoder & Neuro-Feedback HUD")
            .id(egui::Id::new("bci_eeg_decoder_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(660.0, 520.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("10-20 Scalp Electrodes, 5-Band Spectral Energy & Neuro-Affective State CV (Milestones 33 & 34)")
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
                self.bci_eeg_decoder_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_bci_eeg_decoder_modal = is_open;
        self.sync_bci_eeg_decoder_hud_state();
    }

    pub fn sync_bci_eeg_decoder_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let alpha = self.bci_eeg_decoder_view.alpha_power;
        let beta = self.bci_eeg_decoder_view.beta_power;
        let theta = self.bci_eeg_decoder_view.theta_power;
        let focus = self.bci_eeg_decoder_view.focus_index;
        let cv = self.bci_eeg_decoder_view.cv_modulation_out;

        self.device_rack_state
            .node_param_values
            .insert("alpha_power".to_string(), alpha);
        self.device_rack_state
            .node_param_values
            .insert("beta_power".to_string(), beta);
        self.device_rack_state
            .node_param_values
            .insert("theta_power".to_string(), theta);
        self.device_rack_state
            .node_param_values
            .insert("focus_index".to_string(), focus);
        self.device_rack_state
            .node_param_values
            .insert("cv_modulation_out".to_string(), cv);

        self.inspector_state
            .node_param_values
            .insert("alpha_power".to_string(), alpha);
        self.inspector_state
            .node_param_values
            .insert("beta_power".to_string(), beta);
        self.inspector_state
            .node_param_values
            .insert("theta_power".to_string(), theta);
        self.inspector_state
            .node_param_values
            .insert("focus_index".to_string(), focus);
        self.inspector_state
            .node_param_values
            .insert("cv_modulation_out".to_string(), cv);

        if let Some(ref bus) = self.live_param_bus {
            let pid_alpha = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_beta = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_theta = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_cv = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_alpha).is_some() {
                bus.set(pid_alpha, alpha);
            }
            if bus.get(pid_beta).is_some() {
                bus.set(pid_beta, beta);
            }
            if bus.get(pid_theta).is_some() {
                bus.set(pid_theta, theta);
            }
            if bus.get(pid_cv).is_some() {
                bus.set(pid_cv, cv);
            }
        }
    }

    pub fn open_ring_mod_hud(&mut self) {
        self.show_ring_mod_modal = true;
    }

    pub fn close_ring_mod_hud(&mut self) {
        self.show_ring_mod_modal = false;
    }

    pub fn is_ring_mod_hud_open(&self) -> bool {
        self.show_ring_mod_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_ring_mod_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_ring_mod_modal {
            return;
        }

        let mut is_open = self.show_ring_mod_modal;
        let mut close_modal = false;

        egui::Window::new("🔔 Analog Diode-Ring Modulator & Quadrature HUD")
            .id(egui::Id::new("ring_mod_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 480.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Bipolar Carrier Synthesis, Diode Ring Asymmetry & Sideband Harmonics (Milestones 33 & 34)")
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
                self.ring_mod_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_ring_mod_modal = is_open;
        self.sync_ring_mod_hud_state();
    }

    pub fn sync_ring_mod_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let freq = self.ring_mod_view.carrier_freq_hz;
        let depth = self.ring_mod_view.mod_depth;
        let asym = self.ring_mod_view.diode_asymmetry;
        let phase = self.ring_mod_view.phase_deg;

        self.device_rack_state
            .node_param_values
            .insert("carrier_freq_hz".to_string(), freq);
        self.device_rack_state
            .node_param_values
            .insert("carrier_freq".to_string(), freq);
        self.device_rack_state
            .node_param_values
            .insert("mod_depth".to_string(), depth);
        self.device_rack_state
            .node_param_values
            .insert("ring_depth".to_string(), depth);
        self.device_rack_state
            .node_param_values
            .insert("diode_asymmetry".to_string(), asym);
        self.device_rack_state
            .node_param_values
            .insert("phase_deg".to_string(), phase);

        self.inspector_state
            .node_param_values
            .insert("carrier_freq_hz".to_string(), freq);
        self.inspector_state
            .node_param_values
            .insert("carrier_freq".to_string(), freq);
        self.inspector_state
            .node_param_values
            .insert("mod_depth".to_string(), depth);
        self.inspector_state
            .node_param_values
            .insert("ring_depth".to_string(), depth);
        self.inspector_state
            .node_param_values
            .insert("diode_asymmetry".to_string(), asym);
        self.inspector_state
            .node_param_values
            .insert("phase_deg".to_string(), phase);

        if let Some(ref bus) = self.live_param_bus {
            let pid_freq = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_depth = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_asym = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_phase = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_freq).is_some() {
                bus.set(pid_freq, freq);
            }
            if bus.get(pid_depth).is_some() {
                bus.set(pid_depth, depth);
            }
            if bus.get(pid_asym).is_some() {
                bus.set(pid_asym, asym);
            }
            if bus.get(pid_phase).is_some() {
                bus.set(pid_phase, phase);
            }
        }
    }

    pub fn open_dither_quantizer_hud(&mut self) {
        self.show_dither_quantizer_modal = true;
    }

    pub fn close_dither_quantizer_hud(&mut self) {
        self.show_dither_quantizer_modal = false;
    }

    pub fn is_dither_quantizer_hud_open(&self) -> bool {
        self.show_dither_quantizer_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_dither_quantizer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_dither_quantizer_modal {
            return;
        }

        let mut is_open = self.show_dither_quantizer_modal;
        let mut close_modal = false;

        egui::Window::new("🎚 Psychoacoustic Shaped Noise Dither & Quantization HUD")
            .id(egui::Id::new("dither_quantizer_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 480.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("TPDF Triangular PDF, Psychoacoustic High-Pass Noise Shaping & Dynamic SNR (Milestones 33 & 34)")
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
                self.dither_quantizer_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_dither_quantizer_modal = is_open;
        self.sync_dither_quantizer_hud_state();
    }

    pub fn sync_dither_quantizer_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let bits = self.dither_quantizer_view.bit_depth as f32;
        let shaping = self.dither_quantizer_view.shaping_intensity;
        let snr = self.dither_quantizer_view.theoretical_snr_db();
        let floor = self.dither_quantizer_view.effective_noise_floor_dbfs();

        self.device_rack_state
            .node_param_values
            .insert("bit_depth".to_string(), bits);
        self.device_rack_state
            .node_param_values
            .insert("dither_bits".to_string(), bits);
        self.device_rack_state
            .node_param_values
            .insert("shaping_intensity".to_string(), shaping);
        self.device_rack_state
            .node_param_values
            .insert("dither_shaping".to_string(), shaping);
        self.device_rack_state
            .node_param_values
            .insert("snr_db".to_string(), snr);
        self.device_rack_state
            .node_param_values
            .insert("noise_floor_dbfs".to_string(), floor);

        self.inspector_state
            .node_param_values
            .insert("bit_depth".to_string(), bits);
        self.inspector_state
            .node_param_values
            .insert("dither_bits".to_string(), bits);
        self.inspector_state
            .node_param_values
            .insert("shaping_intensity".to_string(), shaping);
        self.inspector_state
            .node_param_values
            .insert("dither_shaping".to_string(), shaping);
        self.inspector_state
            .node_param_values
            .insert("snr_db".to_string(), snr);
        self.inspector_state
            .node_param_values
            .insert("noise_floor_dbfs".to_string(), floor);

        if let Some(ref bus) = self.live_param_bus {
            let pid_bits = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_shaping = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_snr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_floor = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_bits).is_some() {
                bus.set(pid_bits, bits);
            }
            if bus.get(pid_shaping).is_some() {
                bus.set(pid_shaping, shaping);
            }
            if bus.get(pid_snr).is_some() {
                bus.set(pid_snr, snr);
            }
            if bus.get(pid_floor).is_some() {
                bus.set(pid_floor, floor);
            }
        }
    }

    pub fn open_air_reed_hud(&mut self) {
        self.show_air_reed_modal = true;
    }

    pub fn close_air_reed_hud(&mut self) {
        self.show_air_reed_modal = false;
    }

    pub fn is_air_reed_hud_open(&self) -> bool {
        self.show_air_reed_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_air_reed_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_air_reed_modal {
            return;
        }

        let mut is_open = self.show_air_reed_modal;
        let mut close_modal = false;

        egui::Window::new("🎋 Air-Jet Reed & Utaguchi Flue Vortex Aerodynamics HUD")
            .id(egui::Id::new("air_reed_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 490.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Bernoulli Jet Velocity, Meri/Kari Pitch Bending & Utaguchi Edge Splitting (Milestones 25, 33 & 34)")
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
                self.air_reed_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_air_reed_modal = is_open;
        self.sync_air_reed_hud_state();
    }

    pub fn sync_air_reed_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let pressure = self.air_reed_view.blowing_pressure_pa;
        let cents = self.air_reed_view.meri_kari_cents;
        let dist = self.air_reed_view.jet_distance_mm;
        let sharp = self.air_reed_view.edge_sharpness;
        let murai = self.air_reed_view.murai_iki_intensity;

        self.device_rack_state
            .node_param_values
            .insert("blowing_pressure_pa".to_string(), pressure);
        self.device_rack_state
            .node_param_values
            .insert("meri_kari_cents".to_string(), cents);
        self.device_rack_state
            .node_param_values
            .insert("jet_distance_mm".to_string(), dist);
        self.device_rack_state
            .node_param_values
            .insert("edge_sharpness".to_string(), sharp);
        self.device_rack_state
            .node_param_values
            .insert("murai_iki_intensity".to_string(), murai);

        self.inspector_state
            .node_param_values
            .insert("blowing_pressure_pa".to_string(), pressure);
        self.inspector_state
            .node_param_values
            .insert("meri_kari_cents".to_string(), cents);
        self.inspector_state
            .node_param_values
            .insert("jet_distance_mm".to_string(), dist);
        self.inspector_state
            .node_param_values
            .insert("edge_sharpness".to_string(), sharp);
        self.inspector_state
            .node_param_values
            .insert("murai_iki_intensity".to_string(), murai);

        if let Some(ref bus) = self.live_param_bus {
            let pid_pressure = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_cents = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dist = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_sharp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_pressure).is_some() {
                bus.set(pid_pressure, pressure);
            }
            if bus.get(pid_cents).is_some() {
                bus.set(pid_cents, cents);
            }
            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, dist);
            }
            if bus.get(pid_sharp).is_some() {
                bus.set(pid_sharp, sharp);
            }
        }
    }

    pub fn open_stem_separator_hud(&mut self) {
        self.show_stem_separator_modal = true;
    }

    pub fn close_stem_separator_hud(&mut self) {
        self.show_stem_separator_modal = false;
    }

    pub fn is_stem_separator_hud_open(&self) -> bool {
        self.show_stem_separator_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_stem_separator_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_stem_separator_modal {
            return;
        }

        let mut is_open = self.show_stem_separator_modal;
        let mut close_modal = false;

        egui::Window::new("🧬 Neural ONNX 4-Stem Spectral Separator & Router HUD")
            .id(egui::Id::new("stem_separator_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 490.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("ONNX Spectral Sub-Band Decomposition (Drums, Bass, Melody, Other) & Multi-Track Routing (Milestones 33 & 34)")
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
                self.stem_separator_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_stem_separator_modal = is_open;
        self.sync_stem_separator_hud_state();
    }

    pub fn sync_stem_separator_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let tilt = self.stem_separator_view.spectral_tilt;
        let sharp = self.stem_separator_view.mask_sharpness;
        let drums_db = self.stem_separator_view.stems[0].gain_db;
        let bass_db = self.stem_separator_view.stems[1].gain_db;
        let melody_db = self.stem_separator_view.stems[2].gain_db;
        let other_db = self.stem_separator_view.stems[3].gain_db;

        self.device_rack_state
            .node_param_values
            .insert("spectral_tilt".to_string(), tilt);
        self.device_rack_state
            .node_param_values
            .insert("mask_sharpness".to_string(), sharp);
        self.device_rack_state
            .node_param_values
            .insert("drums_gain_db".to_string(), drums_db);
        self.device_rack_state
            .node_param_values
            .insert("bass_gain_db".to_string(), bass_db);
        self.device_rack_state
            .node_param_values
            .insert("melody_gain_db".to_string(), melody_db);
        self.device_rack_state
            .node_param_values
            .insert("other_gain_db".to_string(), other_db);

        self.inspector_state
            .node_param_values
            .insert("spectral_tilt".to_string(), tilt);
        self.inspector_state
            .node_param_values
            .insert("mask_sharpness".to_string(), sharp);
        self.inspector_state
            .node_param_values
            .insert("drums_gain_db".to_string(), drums_db);
        self.inspector_state
            .node_param_values
            .insert("bass_gain_db".to_string(), bass_db);
        self.inspector_state
            .node_param_values
            .insert("melody_gain_db".to_string(), melody_db);
        self.inspector_state
            .node_param_values
            .insert("other_gain_db".to_string(), other_db);

        if let Some(ref bus) = self.live_param_bus {
            let pid_tilt = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_sharp = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_drums = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_bass = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_tilt).is_some() {
                bus.set(pid_tilt, tilt);
            }
            if bus.get(pid_sharp).is_some() {
                bus.set(pid_sharp, sharp);
            }
            if bus.get(pid_drums).is_some() {
                bus.set(pid_drums, drums_db);
            }
            if bus.get(pid_bass).is_some() {
                bus.set(pid_bass, bass_db);
            }
        }
    }

    pub fn open_chromatic_tuner_hud(&mut self) {
        self.show_chromatic_tuner_modal = true;
    }

    pub fn close_chromatic_tuner_hud(&mut self) {
        self.show_chromatic_tuner_modal = false;
    }

    pub fn is_chromatic_tuner_hud_open(&self) -> bool {
        self.show_chromatic_tuner_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_chromatic_tuner_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_chromatic_tuner_modal {
            return;
        }

        let mut is_open = self.show_chromatic_tuner_modal;
        let mut close_modal = false;

        egui::Window::new("🎯 Chromatic Autocorrelation Pitch Tuner & Strobe HUD")
            .id(egui::Id::new("chromatic_tuner_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 480.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Time-Domain Autocorrelation Pitch Tracking, Strobe Phase Needle & Concert Reference (Milestones 33 & 34)")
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
                self.chromatic_tuner_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_chromatic_tuner_modal = is_open;
        self.sync_chromatic_tuner_hud_state();
    }

    pub fn sync_chromatic_tuner_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let ref_a4 = self.chromatic_tuner_view.reference_a4_hz;
        let cents = self.chromatic_tuner_view.cents_deviation;
        let tol = self.chromatic_tuner_view.cents_tolerance;
        let thresh = self.chromatic_tuner_view.autocorr_threshold;

        self.device_rack_state
            .node_param_values
            .insert("reference_a4_hz".to_string(), ref_a4);
        self.device_rack_state
            .node_param_values
            .insert("cents_deviation".to_string(), cents);
        self.device_rack_state
            .node_param_values
            .insert("cents_tolerance".to_string(), tol);
        self.device_rack_state
            .node_param_values
            .insert("autocorr_threshold".to_string(), thresh);

        self.inspector_state
            .node_param_values
            .insert("reference_a4_hz".to_string(), ref_a4);
        self.inspector_state
            .node_param_values
            .insert("cents_deviation".to_string(), cents);
        self.inspector_state
            .node_param_values
            .insert("cents_tolerance".to_string(), tol);
        self.inspector_state
            .node_param_values
            .insert("autocorr_threshold".to_string(), thresh);

        if let Some(ref bus) = self.live_param_bus {
            let pid_a4 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_cents = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_tol = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_thresh = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_a4).is_some() {
                bus.set(pid_a4, ref_a4);
            }
            if bus.get(pid_cents).is_some() {
                bus.set(pid_cents, cents);
            }
            if bus.get(pid_tol).is_some() {
                bus.set(pid_tol, tol);
            }
            if bus.get(pid_thresh).is_some() {
                bus.set(pid_thresh, thresh);
            }
        }
    }

    pub fn open_drum_machine_hud(&mut self) {
        self.show_drum_machine_modal = true;
    }

    pub fn close_drum_machine_hud(&mut self) {
        self.show_drum_machine_modal = false;
    }

    pub fn is_drum_machine_hud_open(&self) -> bool {
        self.show_drum_machine_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_drum_machine_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_drum_machine_modal {
            return;
        }

        let mut is_open = self.show_drum_machine_modal;
        let mut close_modal = false;

        egui::Window::new("🥁 GM Multi-Pad Drum Machine & Per-Pad ADSR/VCA HUD")
            .id(egui::Id::new("drum_machine_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 500.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("MultiSamplerNode + EnvADSR + VCA Composite GM Drum Pad Matrix (Milestones 33 & 34)")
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
                self.drum_machine_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_drum_machine_modal = is_open;
        self.sync_drum_machine_hud_state();
    }

    pub fn sync_drum_machine_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let master = self.drum_machine_view.master_gain;
        let decay = self.drum_machine_view.decay_scale;
        let pitch = self.drum_machine_view.pitch_semitones;
        let attack = self.drum_machine_view.punch_attack_ms;

        self.device_rack_state
            .node_param_values
            .insert("master_gain".to_string(), master);
        self.device_rack_state
            .node_param_values
            .insert("decay_scale".to_string(), decay);
        self.device_rack_state
            .node_param_values
            .insert("pitch_semitones".to_string(), pitch);
        self.device_rack_state
            .node_param_values
            .insert("punch_attack_ms".to_string(), attack);

        self.inspector_state
            .node_param_values
            .insert("master_gain".to_string(), master);
        self.inspector_state
            .node_param_values
            .insert("decay_scale".to_string(), decay);
        self.inspector_state
            .node_param_values
            .insert("pitch_semitones".to_string(), pitch);
        self.inspector_state
            .node_param_values
            .insert("punch_attack_ms".to_string(), attack);

        if let Some(ref bus) = self.live_param_bus {
            let pid_master = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_decay = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_pitch = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_attack = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_master).is_some() {
                bus.set(pid_master, master);
            }
            if bus.get(pid_decay).is_some() {
                bus.set(pid_decay, decay);
            }
            if bus.get(pid_pitch).is_some() {
                bus.set(pid_pitch, pitch);
            }
            if bus.get(pid_attack).is_some() {
                bus.set(pid_attack, attack);
            }
        }
    }

    pub fn open_live_session_recorder_hud(&mut self) {
        self.show_live_session_recorder_modal = true;
    }

    pub fn close_live_session_recorder_hud(&mut self) {
        self.show_live_session_recorder_modal = false;
    }

    pub fn is_live_session_recorder_hud_open(&self) -> bool {
        self.show_live_session_recorder_modal
    }

    #[cfg(feature = "gui")]
    pub fn show_live_session_recorder_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_live_session_recorder_modal {
            return;
        }

        let mut is_open = self.show_live_session_recorder_modal;
        let mut close_modal = false;

        egui::Window::new("⏺ Real-Time Master Bus Live Session Recorder & Disk Capture HUD")
            .id(egui::Id::new("live_session_recorder_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(640.0, 500.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Real-Time Stereo WAV/FLAC Disk Capture, Input Trim & Safety Ceiling Brickwall Guard (Milestones 33 & 34)")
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
                self.live_session_recorder_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_live_session_recorder_modal = is_open;
        self.sync_live_session_recorder_hud_state();
    }

    pub fn sync_live_session_recorder_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let trim = self.live_session_recorder_view.input_trim_db;
        let ceiling = self.live_session_recorder_view.safety_ceiling_db;
        let tail = self.live_session_recorder_view.auto_tail_sec;
        let sr = self.live_session_recorder_view.sample_rate as f32;

        self.device_rack_state
            .node_param_values
            .insert("input_trim_db".to_string(), trim);
        self.device_rack_state
            .node_param_values
            .insert("safety_ceiling_db".to_string(), ceiling);
        self.device_rack_state
            .node_param_values
            .insert("auto_tail_sec".to_string(), tail);
        self.device_rack_state
            .node_param_values
            .insert("sample_rate".to_string(), sr);

        self.inspector_state
            .node_param_values
            .insert("input_trim_db".to_string(), trim);
        self.inspector_state
            .node_param_values
            .insert("safety_ceiling_db".to_string(), ceiling);
        self.inspector_state
            .node_param_values
            .insert("auto_tail_sec".to_string(), tail);
        self.inspector_state
            .node_param_values
            .insert("sample_rate".to_string(), sr);

        if let Some(ref bus) = self.live_param_bus {
            let pid_trim = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_ceil = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_tail = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_sr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_trim).is_some() {
                bus.set(pid_trim, trim);
            }
            if bus.get(pid_ceil).is_some() {
                bus.set(pid_ceil, ceiling);
            }
            if bus.get(pid_tail).is_some() {
                bus.set(pid_tail, tail);
            }
            if bus.get(pid_sr).is_some() {
                bus.set(pid_sr, sr);
            }
        }
    }

    pub fn open_plugin_host_hud(&mut self) {
        self.show_plugin_host_modal = true;
    }

    pub fn close_plugin_host_hud(&mut self) {
        self.show_plugin_host_modal = false;
    }

    pub fn is_plugin_host_hud_open(&self) -> bool {
        self.show_plugin_host_modal
    }
}
