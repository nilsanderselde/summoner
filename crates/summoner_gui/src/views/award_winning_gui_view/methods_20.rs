use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn sync_neural_timbre_morph_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let z1 = self.neural_timbre_morph_view.latent_z1;
        let z2 = self.neural_timbre_morph_view.latent_z2;
        let f0 = self.neural_timbre_morph_view.tracked_f0_hz;
        let morph = self.neural_timbre_morph_view.morph_weight_pct;
        let steps = self.neural_timbre_morph_view.denoising_steps as f32;
        let conf = self.neural_timbre_morph_view.confidence_score;

        self.device_rack_state
            .node_param_values
            .insert("latent_z1".to_string(), z1);
        self.device_rack_state
            .node_param_values
            .insert("latent_z2".to_string(), z2);
        self.device_rack_state
            .node_param_values
            .insert("tracked_f0_hz".to_string(), f0);
        self.device_rack_state
            .node_param_values
            .insert("morph_weight_pct".to_string(), morph);
        self.device_rack_state
            .node_param_values
            .insert("denoising_steps".to_string(), steps);
        self.device_rack_state
            .node_param_values
            .insert("confidence_score".to_string(), conf);

        self.inspector_state
            .node_param_values
            .insert("latent_z1".to_string(), z1);
        self.inspector_state
            .node_param_values
            .insert("latent_z2".to_string(), z2);
        self.inspector_state
            .node_param_values
            .insert("tracked_f0_hz".to_string(), f0);
        self.inspector_state
            .node_param_values
            .insert("morph_weight_pct".to_string(), morph);
        self.inspector_state
            .node_param_values
            .insert("denoising_steps".to_string(), steps);
        self.inspector_state
            .node_param_values
            .insert("confidence_score".to_string(), conf);

        if let Some(ref bus) = self.live_param_bus {
            let pid_z1 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_z2 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_f0 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_morph = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_steps = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_conf = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_z1).is_some() {
                bus.set(pid_z1, z1);
            }
            if bus.get(pid_z2).is_some() {
                bus.set(pid_z2, z2);
            }
            if bus.get(pid_f0).is_some() {
                bus.set(pid_f0, f0);
            }
            if bus.get(pid_morph).is_some() {
                bus.set(pid_morph, morph);
            }
            if bus.get(pid_steps).is_some() {
                bus.set(pid_steps, steps);
            }
            if bus.get(pid_conf).is_some() {
                bus.set(pid_conf, conf);
            }
        }
    }

    pub fn open_neural_timbre_morph_hud(&mut self) {
        self.show_neural_timbre_morph_modal = true;
    }

    pub fn close_neural_timbre_morph_hud(&mut self) {
        self.show_neural_timbre_morph_modal = false;
    }

    pub fn is_neural_timbre_morph_hud_open(&self) -> bool {
        self.show_neural_timbre_morph_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_radiance_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_radiance_modal {
            return;
        }

        let mut is_open = self.show_neural_radiance_modal;
        let mut close_modal = false;

        egui::Window::new("🌐 Continuous Spatial Neural Radiance Field & HRTF/BRIR HUD")
            .id(egui::Id::new("neural_radiance_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Neural Acoustic Room Transfer Function Continuous Spatial Radiance Field HUD (Milestones 33 & 35)")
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
                self.neural_radiance_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_radiance_modal = is_open;
        self.sync_neural_radiance_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_neural_radiance_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let head = self.neural_radiance_view.heading_deg;
        let dist = self.neural_radiance_view.distance_m;
        let l_dim = self.neural_radiance_view.latent_dim as f32;
        let alpha = self.neural_radiance_view.absorption_alpha;
        let clar = self.neural_radiance_view.directivity_clarity_db;
        let lat = self.neural_radiance_view.rendering_latency_ms;

        self.device_rack_state
            .node_param_values
            .insert("heading_deg".to_string(), head);
        self.device_rack_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.device_rack_state
            .node_param_values
            .insert("latent_dim".to_string(), l_dim);
        self.device_rack_state
            .node_param_values
            .insert("absorption_alpha".to_string(), alpha);
        self.device_rack_state
            .node_param_values
            .insert("directivity_clarity_db".to_string(), clar);
        self.device_rack_state
            .node_param_values
            .insert("rendering_latency_ms".to_string(), lat);

        self.inspector_state
            .node_param_values
            .insert("heading_deg".to_string(), head);
        self.inspector_state
            .node_param_values
            .insert("distance_m".to_string(), dist);
        self.inspector_state
            .node_param_values
            .insert("latent_dim".to_string(), l_dim);
        self.inspector_state
            .node_param_values
            .insert("absorption_alpha".to_string(), alpha);
        self.inspector_state
            .node_param_values
            .insert("directivity_clarity_db".to_string(), clar);
        self.inspector_state
            .node_param_values
            .insert("rendering_latency_ms".to_string(), lat);

        if let Some(ref bus) = self.live_param_bus {
            let pid_head = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_dist = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_ldim = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_alpha = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_clar = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_lat = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_head).is_some() {
                bus.set(pid_head, head);
            }
            if bus.get(pid_dist).is_some() {
                bus.set(pid_dist, dist);
            }
            if bus.get(pid_ldim).is_some() {
                bus.set(pid_ldim, l_dim);
            }
            if bus.get(pid_alpha).is_some() {
                bus.set(pid_alpha, alpha);
            }
            if bus.get(pid_clar).is_some() {
                bus.set(pid_clar, clar);
            }
            if bus.get(pid_lat).is_some() {
                bus.set(pid_lat, lat);
            }
        }
    }

    pub fn open_neural_radiance_hud(&mut self) {
        self.show_neural_radiance_modal = true;
    }

    pub fn close_neural_radiance_hud(&mut self) {
        self.show_neural_radiance_modal = false;
    }

    pub fn is_neural_radiance_hud_open(&self) -> bool {
        self.show_neural_radiance_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_vocal_stylizer_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_vocal_stylizer_modal {
            return;
        }

        let mut is_open = self.show_neural_vocal_stylizer_modal;
        let mut close_modal = false;

        egui::Window::new("🎤 Neural Polyphonic Vocal Stylizer & Microtonal Ornament HUD")
            .id(egui::Id::new("neural_vocal_stylizer_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Neural Polyphonic Vocal Expression Stylizer & Microtonal Ornament Resynthesizer HUD (Milestones 33 & 36)")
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
                self.neural_vocal_stylizer_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_vocal_stylizer_modal = is_open;
        self.sync_neural_vocal_stylizer_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_neural_vocal_stylizer_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let blend = self.neural_vocal_stylizer_view.style_blend_pct;
        let ornm = self.neural_vocal_stylizer_view.ornament_depth_pct;
        let v_rate = self.neural_vocal_stylizer_view.vibrato_rate_hz;
        let v_depth = self.neural_vocal_stylizer_view.vibrato_depth_cents;
        let snap = self.neural_vocal_stylizer_view.microtonal_snap_cents;
        let melisma = self.neural_vocal_stylizer_view.melisma_rate_hz;

        self.device_rack_state
            .node_param_values
            .insert("style_blend_pct".to_string(), blend);
        self.device_rack_state
            .node_param_values
            .insert("ornament_depth_pct".to_string(), ornm);
        self.device_rack_state
            .node_param_values
            .insert("vibrato_rate_hz".to_string(), v_rate);
        self.device_rack_state
            .node_param_values
            .insert("vibrato_depth_cents".to_string(), v_depth);
        self.device_rack_state
            .node_param_values
            .insert("microtonal_snap_cents".to_string(), snap);
        self.device_rack_state
            .node_param_values
            .insert("melisma_rate_hz".to_string(), melisma);

        self.inspector_state
            .node_param_values
            .insert("style_blend_pct".to_string(), blend);
        self.inspector_state
            .node_param_values
            .insert("ornament_depth_pct".to_string(), ornm);
        self.inspector_state
            .node_param_values
            .insert("vibrato_rate_hz".to_string(), v_rate);
        self.inspector_state
            .node_param_values
            .insert("vibrato_depth_cents".to_string(), v_depth);
        self.inspector_state
            .node_param_values
            .insert("microtonal_snap_cents".to_string(), snap);
        self.inspector_state
            .node_param_values
            .insert("melisma_rate_hz".to_string(), melisma);

        if let Some(ref bus) = self.live_param_bus {
            let pid_blend = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_ornm = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_vrate = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_vdepth = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_snap = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_melisma = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_blend).is_some() {
                bus.set(pid_blend, blend);
            }
            if bus.get(pid_ornm).is_some() {
                bus.set(pid_ornm, ornm);
            }
            if bus.get(pid_vrate).is_some() {
                bus.set(pid_vrate, v_rate);
            }
            if bus.get(pid_vdepth).is_some() {
                bus.set(pid_vdepth, v_depth);
            }
            if bus.get(pid_snap).is_some() {
                bus.set(pid_snap, snap);
            }
            if bus.get(pid_melisma).is_some() {
                bus.set(pid_melisma, melisma);
            }
        }
    }

    pub fn open_neural_vocal_stylizer_hud(&mut self) {
        self.show_neural_vocal_stylizer_modal = true;
    }

    pub fn close_neural_vocal_stylizer_hud(&mut self) {
        self.show_neural_vocal_stylizer_modal = false;
    }

    pub fn is_neural_vocal_stylizer_hud_open(&self) -> bool {
        self.show_neural_vocal_stylizer_modal
    }

    pub fn open_neural_speech_to_singing_hud(&mut self) {
        self.show_neural_speech_to_singing_modal = true;
    }

    pub fn close_neural_speech_to_singing_hud(&mut self) {
        self.show_neural_speech_to_singing_modal = false;
    }

    pub fn is_neural_speech_to_singing_hud_open(&self) -> bool {
        self.show_neural_speech_to_singing_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_speech_to_singing_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_speech_to_singing_modal {
            return;
        }

        let mut is_open = self.show_neural_speech_to_singing_modal;
        let mut close_modal = false;

        egui::Window::new("🎙 Neural Speech-to-Singing Synthesis & Pitch Retuning HUD")
            .id(egui::Id::new("neural_speech_to_singing_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Speech-to-Singing AI Prosody, Formant Tracking & Microtonal Retuner (Milestones 33 & 36)")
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
                self.neural_speech_to_singing_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_speech_to_singing_modal = is_open;
        self.sync_neural_speech_to_singing_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_neural_speech_to_singing_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let pitch = self.neural_speech_to_singing_view.target_pitch_hz;
        let vib = self.neural_speech_to_singing_view.vibrato_depth_cents;
        let vrate = self.neural_speech_to_singing_view.vibrato_rate_hz;
        let fshift = self.neural_speech_to_singing_view.formant_shift_semitones;
        let conf = self.neural_speech_to_singing_view.f0_confidence;

        self.device_rack_state
            .node_param_values
            .insert("target_pitch_hz".to_string(), pitch);
        self.device_rack_state
            .node_param_values
            .insert("vibrato_depth_cents".to_string(), vib);
        self.device_rack_state
            .node_param_values
            .insert("vibrato_rate_hz".to_string(), vrate);
        self.device_rack_state
            .node_param_values
            .insert("formant_shift_semitones".to_string(), fshift);
        self.device_rack_state
            .node_param_values
            .insert("f0_confidence".to_string(), conf);

        self.inspector_state
            .node_param_values
            .insert("target_pitch_hz".to_string(), pitch);
        self.inspector_state
            .node_param_values
            .insert("vibrato_depth_cents".to_string(), vib);
        self.inspector_state
            .node_param_values
            .insert("vibrato_rate_hz".to_string(), vrate);
        self.inspector_state
            .node_param_values
            .insert("formant_shift_semitones".to_string(), fshift);
        self.inspector_state
            .node_param_values
            .insert("f0_confidence".to_string(), conf);

        if let Some(ref bus) = self.live_param_bus {
            let pid_pitch = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_vib = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_vrate = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_fshift = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_conf = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );

            if bus.get(pid_pitch).is_some() {
                bus.set(pid_pitch, pitch);
            }
            if bus.get(pid_vib).is_some() {
                bus.set(pid_vib, vib);
            }
            if bus.get(pid_vrate).is_some() {
                bus.set(pid_vrate, vrate);
            }
            if bus.get(pid_fshift).is_some() {
                bus.set(pid_fshift, fshift);
            }
            if bus.get(pid_conf).is_some() {
                bus.set(pid_conf, conf);
            }
        }
    }

    pub fn open_neural_choir_formant_hud(&mut self) {
        self.show_neural_choir_formant_modal = true;
    }

    pub fn close_neural_choir_formant_hud(&mut self) {
        self.show_neural_choir_formant_modal = false;
    }

    pub fn is_neural_choir_formant_hud_open(&self) -> bool {
        self.show_neural_choir_formant_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_choir_formant_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_choir_formant_modal {
            return;
        }

        let mut is_open = self.show_neural_choir_formant_modal;
        let mut close_modal = false;

        egui::Window::new("👥 Neural Polyphonic Choir Formant Morpher HUD")
            .id(egui::Id::new("neural_choir_formant_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Multi-Voice Neural Formant Choir & Vowel Morph Engine (Milestones 33 & 36)")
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
                self.neural_choir_formant_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_choir_formant_modal = is_open;
        self.sync_neural_choir_formant_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_neural_choir_formant_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let f1 = self.neural_choir_formant_view.formant_f1_hz;
        let f2 = self.neural_choir_formant_view.formant_f2_hz;
        let f3 = self.neural_choir_formant_view.formant_f3_hz;
        let v_count = self.neural_choir_formant_view.voice_count as f32;
        let blend = self.neural_choir_formant_view.neural_morph_blend;
        let tract = self.neural_choir_formant_view.tract_scale;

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
            .insert("voice_count".to_string(), v_count);
        self.device_rack_state
            .node_param_values
            .insert("neural_morph_blend".to_string(), blend);
        self.device_rack_state
            .node_param_values
            .insert("tract_scale".to_string(), tract);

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
            .insert("voice_count".to_string(), v_count);
        self.inspector_state
            .node_param_values
            .insert("neural_morph_blend".to_string(), blend);
        self.inspector_state
            .node_param_values
            .insert("tract_scale".to_string(), tract);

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
            let pid_vcount = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_blend = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_tract = summoner_core::param_bus::ParamId(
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
            if bus.get(pid_vcount).is_some() {
                bus.set(pid_vcount, v_count);
            }
            if bus.get(pid_blend).is_some() {
                bus.set(pid_blend, blend);
            }
            if bus.get(pid_tract).is_some() {
                bus.set(pid_tract, tract);
            }
        }
    }

    pub fn open_neural_vocoder_morph_hud(&mut self) {
        self.show_neural_vocoder_morph_modal = true;
    }

    pub fn close_neural_vocoder_morph_hud(&mut self) {
        self.show_neural_vocoder_morph_modal = false;
    }

    pub fn is_neural_vocoder_morph_hud_open(&self) -> bool {
        self.show_neural_vocoder_morph_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_vocoder_morph_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_vocoder_morph_modal {
            return;
        }

        let mut is_open = self.show_neural_vocoder_morph_modal;
        let mut close_modal = false;

        egui::Window::new("🎙 Multi-Stage Neural Vocoder Formant Morpher HUD")
            .id(egui::Id::new("neural_vocoder_morph_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Neural LPC-16, Phonetic Vowel & Carrier Articulation Morpher (Milestones 33 & 36)")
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
                self.neural_vocoder_morph_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_vocoder_morph_modal = is_open;
        self.sync_neural_vocoder_morph_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_neural_vocoder_morph_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let f1 =
            crate::views::neural_vocoder_morph_view::NeuralVocoderMorphView::normalized_to_f1_freq(
                self.neural_vocoder_morph_view.formant_puck_pos.0,
            );
        let f2 =
            crate::views::neural_vocoder_morph_view::NeuralVocoderMorphView::normalized_to_f2_freq(
                self.neural_vocoder_morph_view.formant_puck_pos.1,
            );
        let artic = self.neural_vocoder_morph_view.articulation_depth_pct;
        let carrier = self.neural_vocoder_morph_view.carrier_harmonics_mix;
        let voicing = self.neural_vocoder_morph_view.voicing_probability_pct;
        let shift = self.neural_vocoder_morph_view.formant_shift_semitones;

        self.device_rack_state
            .node_param_values
            .insert("f1_freq_hz".to_string(), f1);
        self.device_rack_state
            .node_param_values
            .insert("f2_freq_hz".to_string(), f2);
        self.device_rack_state
            .node_param_values
            .insert("articulation_depth_pct".to_string(), artic);
        self.device_rack_state
            .node_param_values
            .insert("carrier_harmonics_mix".to_string(), carrier);
        self.device_rack_state
            .node_param_values
            .insert("voicing_probability_pct".to_string(), voicing);
        self.device_rack_state
            .node_param_values
            .insert("formant_shift_semitones".to_string(), shift);

        self.inspector_state
            .node_param_values
            .insert("f1_freq_hz".to_string(), f1);
        self.inspector_state
            .node_param_values
            .insert("f2_freq_hz".to_string(), f2);
        self.inspector_state
            .node_param_values
            .insert("articulation_depth_pct".to_string(), artic);
        self.inspector_state
            .node_param_values
            .insert("carrier_harmonics_mix".to_string(), carrier);
        self.inspector_state
            .node_param_values
            .insert("voicing_probability_pct".to_string(), voicing);
        self.inspector_state
            .node_param_values
            .insert("formant_shift_semitones".to_string(), shift);

        if let Some(ref bus) = self.live_param_bus {
            let pid_f1 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_f2 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_artic = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_carrier = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_voicing = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_shift = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_f1).is_some() {
                bus.set(pid_f1, f1);
            }
            if bus.get(pid_f2).is_some() {
                bus.set(pid_f2, f2);
            }
            if bus.get(pid_artic).is_some() {
                bus.set(pid_artic, artic);
            }
            if bus.get(pid_carrier).is_some() {
                bus.set(pid_carrier, carrier);
            }
            if bus.get(pid_voicing).is_some() {
                bus.set(pid_voicing, voicing);
            }
            if bus.get(pid_shift).is_some() {
                bus.set(pid_shift, shift);
            }
        }
    }

    pub fn open_neural_wavetable_hud(&mut self) {
        self.show_neural_wavetable_modal = true;
    }

    pub fn close_neural_wavetable_hud(&mut self) {
        self.show_neural_wavetable_modal = false;
    }

    pub fn is_neural_wavetable_hud_open(&self) -> bool {
        self.show_neural_wavetable_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_wavetable_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_wavetable_modal {
            return;
        }

        let mut is_open = self.show_neural_wavetable_modal;
        let mut close_modal = false;

        egui::Window::new("🌊 Neural Wavetable Morphing Synthesizer HUD")
            .id(egui::Id::new("neural_wavetable_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("3D Latent Trajectory Orbit & Differentiable Wavetable Resynthesizer (Milestones 33 & 36)")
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
                self.neural_wavetable_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_wavetable_modal = is_open;
        self.sync_neural_wavetable_hud_state();
    }

    #[cfg(feature = "gui")]
    pub fn sync_neural_wavetable_hud_state(&mut self) {
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let cur_slot = self.device_rack_state.selected_chain_idx;

        let z1 = self.neural_wavetable_view.latent_z.0;
        let z2 = self.neural_wavetable_view.latent_z.1;
        let z3 = self.neural_wavetable_view.latent_z.2;
        let speed = self.neural_wavetable_view.morph_speed_hz;
        let radius = self.neural_wavetable_view.orbit_radius;
        let entropy = self.neural_wavetable_view.spectral_entropy_bits;

        self.device_rack_state
            .node_param_values
            .insert("latent_z1".to_string(), z1);
        self.device_rack_state
            .node_param_values
            .insert("latent_z2".to_string(), z2);
        self.device_rack_state
            .node_param_values
            .insert("latent_z3".to_string(), z3);
        self.device_rack_state
            .node_param_values
            .insert("morph_speed_hz".to_string(), speed);
        self.device_rack_state
            .node_param_values
            .insert("orbit_radius".to_string(), radius);
        self.device_rack_state
            .node_param_values
            .insert("spectral_entropy_bits".to_string(), entropy);

        self.inspector_state
            .node_param_values
            .insert("latent_z1".to_string(), z1);
        self.inspector_state
            .node_param_values
            .insert("latent_z2".to_string(), z2);
        self.inspector_state
            .node_param_values
            .insert("latent_z3".to_string(), z3);
        self.inspector_state
            .node_param_values
            .insert("morph_speed_hz".to_string(), speed);
        self.inspector_state
            .node_param_values
            .insert("orbit_radius".to_string(), radius);
        self.inspector_state
            .node_param_values
            .insert("spectral_entropy_bits".to_string(), entropy);

        if let Some(ref bus) = self.live_param_bus {
            let pid_z1 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20,
            );
            let pid_z2 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 1,
            );
            let pid_z3 = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 2,
            );
            let pid_speed = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 3,
            );
            let pid_radius = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 4,
            );
            let pid_entropy = summoner_core::param_bus::ParamId(
                cur_track_id as u32 * 1000 + cur_slot as u32 * 20 + 5,
            );

            if bus.get(pid_z1).is_some() {
                bus.set(pid_z1, z1);
            }
            if bus.get(pid_z2).is_some() {
                bus.set(pid_z2, z2);
            }
            if bus.get(pid_z3).is_some() {
                bus.set(pid_z3, z3);
            }
            if bus.get(pid_speed).is_some() {
                bus.set(pid_speed, speed);
            }
            if bus.get(pid_radius).is_some() {
                bus.set(pid_radius, radius);
            }
            if bus.get(pid_entropy).is_some() {
                bus.set(pid_entropy, entropy);
            }
        }
    }

    pub fn open_neural_phoneme_hud(&mut self) {
        self.show_neural_phoneme_modal = true;
    }

    pub fn close_neural_phoneme_hud(&mut self) {
        self.show_neural_phoneme_modal = false;
    }

    pub fn is_neural_phoneme_hud_open(&self) -> bool {
        self.show_neural_phoneme_modal
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_neural_phoneme_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_neural_phoneme_modal {
            return;
        }

        let mut is_open = self.show_neural_phoneme_modal;
        let mut close_modal = false;

        egui::Window::new("🗣 Neural Audio Latent Style Transfer & Phoneme Morphing Vocoder HUD")
            .id(egui::Id::new("neural_phoneme_hud_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(820.0, 560.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Continuous 2D Formant Synthesis & 8-D Latent Style Transfer (Milestones 33 & 36)")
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
                self.neural_phoneme_view.show(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_neural_phoneme_modal = is_open;
        self.sync_neural_phoneme_hud_state();
    }
}
