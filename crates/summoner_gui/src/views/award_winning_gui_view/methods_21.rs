use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_neural_phoneme_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let f1 = self.neural_phoneme_view.formant_f1_hz;
        let f2 = self.neural_phoneme_view.formant_f2_hz;
        let f3 = self.neural_phoneme_view.formant_f3_hz;
        let tract = self.neural_phoneme_view.vocal_tract_cm;
        let style = self.neural_phoneme_view.latent_style_weight;
        let glottal = self.neural_phoneme_view.glottal_open_quotient;

        self.device_rack_state
            .node_param_values
            .insert("formant_f1_hz".to_string(), f1);
        self.device_rack_state
            .node_param_values
            .insert("formant_f2_hz".to_string(), f2);
        self.device_rack_state
            .node_param_values
            .insert("formant_f3_hz".to_string(), f3);
        self.device_rack_state
            .node_param_values
            .insert("vocal_tract_cm".to_string(), tract);
        self.device_rack_state
            .node_param_values
            .insert("latent_style_weight".to_string(), style);
        self.device_rack_state
            .node_param_values
            .insert("glottal_open_quotient".to_string(), glottal);

        self.inspector_state
            .node_param_values
            .insert("formant_f1_hz".to_string(), f1);
        self.inspector_state
            .node_param_values
            .insert("formant_f2_hz".to_string(), f2);
        self.inspector_state
            .node_param_values
            .insert("formant_f3_hz".to_string(), f3);
        self.inspector_state
            .node_param_values
            .insert("vocal_tract_cm".to_string(), tract);
        self.inspector_state
            .node_param_values
            .insert("latent_style_weight".to_string(), style);
        self.inspector_state
            .node_param_values
            .insert("glottal_open_quotient".to_string(), glottal);

        if let Some(ref bus) = self.live_param_bus {
            let pid_f1 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_f2 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_f3 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_tract = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_style = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_glottal = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_f1).is_some() {
                bus.set(pid_f1, f1);
            }
            if bus.get(pid_f2).is_some() {
                bus.set(pid_f2, f2);
            }
            if bus.get(pid_f3).is_some() {
                bus.set(pid_f3, f3);
            }
            if bus.get(pid_tract).is_some() {
                bus.set(pid_tract, tract);
            }
            if bus.get(pid_style).is_some() {
                bus.set(pid_style, style);
            }
            if bus.get(pid_glottal).is_some() {
                bus.set(pid_glottal, glottal);
            }
        }
    }

    pub fn open_neural_dereverb_hud(&mut self) {
        self.show_neural_dereverb_modal = true;
    }

    pub fn close_neural_dereverb_hud(&mut self) {
        self.show_neural_dereverb_modal = false;
    }

    pub fn is_neural_dereverb_hud_open(&self) -> bool {
        self.show_neural_dereverb_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_dereverb_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_dereverb_modal {
            return;
        }

        let mut is_open = self.show_neural_dereverb_modal;
        let mut close_modal = false;

        egui::Window::new("🏛 Neural Acoustic Blind Dereverberation & Deconvolution HUD")
            .id(egui::Id::new("neural_dereverb_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Acoustic Room Impulse Response Deconvolution & Spectral Direct-to-Reverberant Ratio (Milestones 33 & 36)")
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
                self.neural_dereverb_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_dereverb_modal = is_open;
        self.sync_neural_dereverb_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_neural_dereverb_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let depth = self.neural_dereverb_view.suppression_depth_db;
        let drr = self.neural_dereverb_view.direct_to_reverberant_ratio_db;
        let early = self.neural_dereverb_view.early_reflection_cancel;
        let late = self.neural_dereverb_view.late_tail_suppression;
        let rt60 = self.neural_dereverb_view.room_rt60_s;
        let blend = self.neural_dereverb_view.neural_blend_pct;

        self.device_rack_state
            .node_param_values
            .insert("suppression_depth_db".to_string(), depth);
        self.device_rack_state
            .node_param_values
            .insert("direct_to_reverberant_ratio_db".to_string(), drr);
        self.device_rack_state
            .node_param_values
            .insert("early_reflection_cancel".to_string(), early);
        self.device_rack_state
            .node_param_values
            .insert("late_tail_suppression".to_string(), late);
        self.device_rack_state
            .node_param_values
            .insert("room_rt60_s".to_string(), rt60);
        self.device_rack_state
            .node_param_values
            .insert("neural_blend_pct".to_string(), blend);

        self.inspector_state
            .node_param_values
            .insert("suppression_depth_db".to_string(), depth);
        self.inspector_state
            .node_param_values
            .insert("direct_to_reverberant_ratio_db".to_string(), drr);
        self.inspector_state
            .node_param_values
            .insert("early_reflection_cancel".to_string(), early);
        self.inspector_state
            .node_param_values
            .insert("late_tail_suppression".to_string(), late);
        self.inspector_state
            .node_param_values
            .insert("room_rt60_s".to_string(), rt60);
        self.inspector_state
            .node_param_values
            .insert("neural_blend_pct".to_string(), blend);

        if let Some(ref bus) = self.live_param_bus {
            let pid_depth = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_drr = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_early = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_late = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_rt60 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_blend = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_depth).is_some() {
                bus.set(pid_depth, depth);
            }
            if bus.get(pid_drr).is_some() {
                bus.set(pid_drr, drr);
            }
            if bus.get(pid_early).is_some() {
                bus.set(pid_early, early);
            }
            if bus.get(pid_late).is_some() {
                bus.set(pid_late, late);
            }
            if bus.get(pid_rt60).is_some() {
                bus.set(pid_rt60, rt60);
            }
            if bus.get(pid_blend).is_some() {
                bus.set(pid_blend, blend);
            }
        }
    }

    pub fn open_neural_super_resolution_hud(&mut self) {
        self.show_neural_super_resolution_modal = true;
    }

    pub fn close_neural_super_resolution_hud(&mut self) {
        self.show_neural_super_resolution_modal = false;
    }

    pub fn is_neural_super_resolution_hud_open(&self) -> bool {
        self.show_neural_super_resolution_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_super_resolution_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_super_resolution_modal {
            return;
        }

        let mut is_open = self.show_neural_super_resolution_modal;
        let mut close_modal = false;

        egui::Window::new("✨ Neural Audio Super-Resolution & Bandwidth Extension HUD")
            .id(egui::Id::new("neural_super_resolution_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("AI High-Frequency Ultrasonic Reconstruction & Bandwidth Extension (Milestones 33 & 36)")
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
                self.neural_super_resolution_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_super_resolution_modal = is_open;
        self.sync_neural_super_resolution_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_neural_super_resolution_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let boost = self.neural_super_resolution_view.hf_boost_db;
        let cont = self.neural_super_resolution_view.spectral_continuity;
        let density = self.neural_super_resolution_view.harmonic_density;
        let cutoff = self.neural_super_resolution_view.cutoff_frequency_hz;
        let air = self.neural_super_resolution_view.ultrasonic_air_db;
        let qual = self.neural_super_resolution_view.reconstruction_quality_pct;

        self.device_rack_state
            .node_param_values
            .insert("hf_boost_db".to_string(), boost);
        self.device_rack_state
            .node_param_values
            .insert("spectral_continuity".to_string(), cont);
        self.device_rack_state
            .node_param_values
            .insert("harmonic_density".to_string(), density);
        self.device_rack_state
            .node_param_values
            .insert("cutoff_frequency_hz".to_string(), cutoff);
        self.device_rack_state
            .node_param_values
            .insert("ultrasonic_air_db".to_string(), air);
        self.device_rack_state
            .node_param_values
            .insert("reconstruction_quality_pct".to_string(), qual);

        self.inspector_state
            .node_param_values
            .insert("hf_boost_db".to_string(), boost);
        self.inspector_state
            .node_param_values
            .insert("spectral_continuity".to_string(), cont);
        self.inspector_state
            .node_param_values
            .insert("harmonic_density".to_string(), density);
        self.inspector_state
            .node_param_values
            .insert("cutoff_frequency_hz".to_string(), cutoff);
        self.inspector_state
            .node_param_values
            .insert("ultrasonic_air_db".to_string(), air);
        self.inspector_state
            .node_param_values
            .insert("reconstruction_quality_pct".to_string(), qual);

        if let Some(ref bus) = self.live_param_bus {
            let pid_boost = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_cont = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_density = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_cutoff = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_air = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_qual = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_boost).is_some() {
                bus.set(pid_boost, boost);
            }
            if bus.get(pid_cont).is_some() {
                bus.set(pid_cont, cont);
            }
            if bus.get(pid_density).is_some() {
                bus.set(pid_density, density);
            }
            if bus.get(pid_cutoff).is_some() {
                bus.set(pid_cutoff, cutoff);
            }
            if bus.get(pid_air).is_some() {
                bus.set(pid_air, air);
            }
            if bus.get(pid_qual).is_some() {
                bus.set(pid_qual, qual);
            }
        }
    }

    pub fn open_nam_amp_hud(&mut self) {
        self.show_nam_amp_modal = true;
    }

    pub fn close_nam_amp_hud(&mut self) {
        self.show_nam_amp_modal = false;
    }

    pub fn is_nam_amp_hud_open(&self) -> bool {
        self.show_nam_amp_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_nam_amp_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_nam_amp_modal {
            return;
        }

        let mut is_open = self.show_nam_amp_modal;
        let mut close_modal = false;

        egui::Window::new("🎸 Neural Amp Modeler (NAM) WaveNet Guitar & Bass Amplifier HUD")
            .id(egui::Id::new("nam_amp_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("WaveNet Dilated Convolutional Guitar/Bass Tube Amplifier & Cabinet Emulation (Milestones 33 & 36)")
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
                self.nam_amp_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_nam_amp_modal = is_open;
        self.sync_nam_amp_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_nam_amp_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let drive = self.nam_amp_view.drive;
        let gain = self.nam_amp_view.output_gain;
        let gate = self.nam_amp_view.gate_threshold_db;
        let air = self.nam_amp_view.cabinet_air;
        let sag = self.nam_amp_view.tube_sag;
        let pres = self.nam_amp_view.presence_boost_db;

        self.device_rack_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("output_gain".to_string(), gain);
        self.device_rack_state
            .node_param_values
            .insert("gate_threshold_db".to_string(), gate);
        self.device_rack_state
            .node_param_values
            .insert("cabinet_air".to_string(), air);
        self.device_rack_state
            .node_param_values
            .insert("tube_sag".to_string(), sag);
        self.device_rack_state
            .node_param_values
            .insert("presence_boost_db".to_string(), pres);

        self.inspector_state
            .node_param_values
            .insert("drive".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("output_gain".to_string(), gain);
        self.inspector_state
            .node_param_values
            .insert("gate_threshold_db".to_string(), gate);
        self.inspector_state
            .node_param_values
            .insert("cabinet_air".to_string(), air);
        self.inspector_state
            .node_param_values
            .insert("tube_sag".to_string(), sag);
        self.inspector_state
            .node_param_values
            .insert("presence_boost_db".to_string(), pres);

        if let Some(ref bus) = self.live_param_bus {
            let pid_drive = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_gain = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_gate = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_air = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_sag = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_pres = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_drive).is_some() {
                bus.set(pid_drive, drive);
            }
            if bus.get(pid_gain).is_some() {
                bus.set(pid_gain, gain);
            }
            if bus.get(pid_gate).is_some() {
                bus.set(pid_gate, gate);
            }
            if bus.get(pid_air).is_some() {
                bus.set(pid_air, air);
            }
            if bus.get(pid_sag).is_some() {
                bus.set(pid_sag, sag);
            }
            if bus.get(pid_pres).is_some() {
                bus.set(pid_pres, pres);
            }
        }
    }

    pub fn open_bitcrusher_morph_hud(&mut self) {
        self.show_bitcrusher_morph_modal = true;
    }

    pub fn close_bitcrusher_morph_hud(&mut self) {
        self.show_bitcrusher_morph_modal = false;
    }

    pub fn is_bitcrusher_morph_hud_open(&self) -> bool {
        self.show_bitcrusher_morph_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_bitcrusher_morph_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_bitcrusher_morph_modal {
            return;
        }

        let mut is_open = self.show_bitcrusher_morph_modal;
        let mut close_modal = false;

        egui::Window::new("🎛 Tactile Bitcrusher & Quantization Morphology HUD")
            .id(egui::Id::new("bitcrusher_morph_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(800.0, 540.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Variable Bit Depth Quantizer, Downsampler & Non-Linear Transfer Curve (Milestones 33 & 34)")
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
                self.bitcrusher_morph_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_bitcrusher_morph_modal = is_open;
        self.sync_bitcrusher_morph_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_bitcrusher_morph_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let bits = self.bitcrusher_morph_view.bit_depth;
        let downsample = self.bitcrusher_morph_view.downsample_ratio;
        let jitter = self.bitcrusher_morph_view.jitter_pct;
        let filter = self.bitcrusher_morph_view.anti_alias_cutoff_hz;
        let drive = self.bitcrusher_morph_view.pre_drive_db;
        let mix = self.bitcrusher_morph_view.mix_pct;

        self.device_rack_state
            .node_param_values
            .insert("bit_depth".to_string(), bits);
        self.device_rack_state
            .node_param_values
            .insert("downsample_ratio".to_string(), downsample);
        self.device_rack_state
            .node_param_values
            .insert("jitter_pct".to_string(), jitter);
        self.device_rack_state
            .node_param_values
            .insert("anti_alias_cutoff_hz".to_string(), filter);
        self.device_rack_state
            .node_param_values
            .insert("pre_drive_db".to_string(), drive);
        self.device_rack_state
            .node_param_values
            .insert("mix_pct".to_string(), mix);

        self.inspector_state
            .node_param_values
            .insert("bit_depth".to_string(), bits);
        self.inspector_state
            .node_param_values
            .insert("downsample_ratio".to_string(), downsample);
        self.inspector_state
            .node_param_values
            .insert("jitter_pct".to_string(), jitter);
        self.inspector_state
            .node_param_values
            .insert("anti_alias_cutoff_hz".to_string(), filter);
        self.inspector_state
            .node_param_values
            .insert("pre_drive_db".to_string(), drive);
        self.inspector_state
            .node_param_values
            .insert("mix_pct".to_string(), mix);

        if let Some(ref bus) = self.live_param_bus {
            let pid_bits = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_downsample = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_jitter = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_filter = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_drive = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_mix = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_bits).is_some() {
                bus.set(pid_bits, bits);
            }
            if bus.get(pid_downsample).is_some() {
                bus.set(pid_downsample, downsample);
            }
            if bus.get(pid_jitter).is_some() {
                bus.set(pid_jitter, jitter);
            }
            if bus.get(pid_filter).is_some() {
                bus.set(pid_filter, filter);
            }
            if bus.get(pid_drive).is_some() {
                bus.set(pid_drive, drive);
            }
            if bus.get(pid_mix).is_some() {
                bus.set(pid_mix, mix);
            }
        }
    }

    pub fn open_bbd_chorus_hud(&mut self) {
        self.show_bbd_chorus_modal = true;
    }

    pub fn close_bbd_chorus_hud(&mut self) {
        self.show_bbd_chorus_modal = false;
    }

    pub fn is_bbd_chorus_hud_open(&self) -> bool {
        self.show_bbd_chorus_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_bbd_chorus_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_bbd_chorus_modal {
            return;
        }

        let mut is_open = self.show_bbd_chorus_modal;
        let mut close_modal = false;

        egui::Window::new("📻 Multi-Voice Analog Bucket-Brigade (BBD) Chorus Matrix HUD")
            .id(egui::Id::new("bbd_chorus_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Multi-Tap BBD Delay Lines, Lissajous Stereo Field & Analog Clock Bleed (Milestones 33 & 34)")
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
                self.bbd_chorus_view.show_ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_bbd_chorus_modal = is_open;
        self.sync_bbd_chorus_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_bbd_chorus_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let spread = self.bbd_chorus_view.stereo_spread_percent;
        let feedback = self.bbd_chorus_view.feedback_percent;
        let mix = self.bbd_chorus_view.mix_percent;
        let clock = self.bbd_chorus_view.bbd_clock_rate_khz;

        self.device_rack_state
            .node_param_values
            .insert("stereo_spread_percent".to_string(), spread);
        self.device_rack_state
            .node_param_values
            .insert("feedback_percent".to_string(), feedback);
        self.device_rack_state
            .node_param_values
            .insert("mix_percent".to_string(), mix);
        self.device_rack_state
            .node_param_values
            .insert("bbd_clock_rate_khz".to_string(), clock);

        self.inspector_state
            .node_param_values
            .insert("stereo_spread_percent".to_string(), spread);
        self.inspector_state
            .node_param_values
            .insert("feedback_percent".to_string(), feedback);
        self.inspector_state
            .node_param_values
            .insert("mix_percent".to_string(), mix);
        self.inspector_state
            .node_param_values
            .insert("bbd_clock_rate_khz".to_string(), clock);

        if let Some(ref bus) = self.live_param_bus {
            let pid_spread = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_feedback = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_mix = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_clock = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );

            if bus.get(pid_spread).is_some() {
                bus.set(pid_spread, spread);
            }
            if bus.get(pid_feedback).is_some() {
                bus.set(pid_feedback, feedback);
            }
            if bus.get(pid_mix).is_some() {
                bus.set(pid_mix, mix);
            }
            if bus.get(pid_clock).is_some() {
                bus.set(pid_clock, clock);
            }
        }
    }

    pub fn open_neural_inpaint_hud(&mut self) {
        self.show_neural_inpaint_modal = true;
    }

    pub fn close_neural_inpaint_hud(&mut self) {
        self.show_neural_inpaint_modal = false;
    }

    pub fn is_neural_inpaint_hud_open(&self) -> bool {
        self.show_neural_inpaint_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_inpaint_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_inpaint_modal {
            return;
        }

        let mut is_open = self.show_neural_inpaint_modal;
        let mut close_modal = false;

        egui::Window::new("🩹 Neural Diffusion Audio Inpainter & Generative Spectral Repair HUD")
            .id(egui::Id::new("neural_inpaint_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Generative Diffusion Audio Inpainter, Transient De-Clicking & Spectral De-Bleeding (Milestones 33 & 36)")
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
                self.neural_inpaint_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_inpaint_modal = is_open;
        self.sync_neural_inpaint_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_neural_inpaint_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let time_ms = self.neural_inpaint_view.mask_center_time_ms;
        let freq_hz = self.neural_inpaint_view.mask_center_freq_hz;
        let duration_ms = self.neural_inpaint_view.mask_duration_ms;
        let bandwidth_oct = self.neural_inpaint_view.mask_bandwidth_oct;
        let steps = self.neural_inpaint_view.diffusion_steps as f32;
        let guidance = self.neural_inpaint_view.guidance_scale;

        self.device_rack_state
            .node_param_values
            .insert("mask_center_time_ms".to_string(), time_ms);
        self.device_rack_state
            .node_param_values
            .insert("mask_center_freq_hz".to_string(), freq_hz);
        self.device_rack_state
            .node_param_values
            .insert("mask_duration_ms".to_string(), duration_ms);
        self.device_rack_state
            .node_param_values
            .insert("mask_bandwidth_oct".to_string(), bandwidth_oct);
        self.device_rack_state
            .node_param_values
            .insert("diffusion_steps".to_string(), steps);
        self.device_rack_state
            .node_param_values
            .insert("guidance_scale".to_string(), guidance);

        self.inspector_state
            .node_param_values
            .insert("mask_center_time_ms".to_string(), time_ms);
        self.inspector_state
            .node_param_values
            .insert("mask_center_freq_hz".to_string(), freq_hz);
        self.inspector_state
            .node_param_values
            .insert("mask_duration_ms".to_string(), duration_ms);
        self.inspector_state
            .node_param_values
            .insert("mask_bandwidth_oct".to_string(), bandwidth_oct);
        self.inspector_state
            .node_param_values
            .insert("diffusion_steps".to_string(), steps);
        self.inspector_state
            .node_param_values
            .insert("guidance_scale".to_string(), guidance);

        if let Some(ref bus) = self.live_param_bus {
            let pid_time = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_freq = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_dur = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_bw = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_steps = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_guidance = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_time).is_some() {
                bus.set(pid_time, time_ms);
            }
            if bus.get(pid_freq).is_some() {
                bus.set(pid_freq, freq_hz);
            }
            if bus.get(pid_dur).is_some() {
                bus.set(pid_dur, duration_ms);
            }
            if bus.get(pid_bw).is_some() {
                bus.set(pid_bw, bandwidth_oct);
            }
            if bus.get(pid_steps).is_some() {
                bus.set(pid_steps, steps);
            }
            if bus.get(pid_guidance).is_some() {
                bus.set(pid_guidance, guidance);
            }
        }
    }

    pub fn open_neural_timbre_hud(&mut self) {
        self.show_neural_timbre_modal = true;
    }

    pub fn close_neural_timbre_hud(&mut self) {
        self.show_neural_timbre_modal = false;
    }

    pub fn is_neural_timbre_hud_open(&self) -> bool {
        self.show_neural_timbre_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_timbre_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_timbre_modal {
            return;
        }

        let mut is_open = self.show_neural_timbre_modal;
        let mut close_modal = false;

        egui::Window::new("🧬 Neural Timbre Transfer Morphing Resynthesizer & Continuous Latent Flow HUD")
            .id(egui::Id::new("neural_timbre_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Continuous ODE Latent Timbre Flow, Neural Formant Resynthesis & Harmonic Residual Transfer (Milestones 33 & 36)")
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
                self.neural_timbre_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_timbre_modal = is_open;
        self.sync_neural_timbre_hud_state();
    }
}
