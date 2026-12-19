use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub(super) fn show_arranger_toolbar(&mut self, ui: &mut egui::Ui) {
        let cur_track_id = self
            .tracks
            .get(self.selected_track_idx)
            .map(|t| t.id)
            .unwrap_or(1);
        let cur_track_name = self
            .tracks
            .get(self.selected_track_idx)
            .map(|t| t.name.clone())
            .unwrap_or_else(|| "Track 1".to_string());

        // 0. Arranger Pro Top Toolbar (Two-Tier: Novice vs Pro)
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Arranger")
                    .font(FontId::proportional(12.0))
                    .strong()
                    .color(ui.visuals().strong_text_color()),
            );
            ui.add_space(6.0);

            // Track Selector ComboBox
            let mut track_to_select = None;
            egui::ComboBox::from_id_source("arranger_track_selector")
                .selected_text(
                    RichText::new(cur_track_name)
                        .font(FontId::proportional(10.5))
                        .color(crate::theme::primary_text(ui)),
                )
                .show_ui(ui, |ui| {
                    for (t_idx, tr) in self.tracks.iter().enumerate() {
                        let is_sel = t_idx == self.selected_track_idx;
                        if ui
                            .selectable_label(is_sel, format!("{}: {}", tr.id, tr.name))
                            .clicked()
                        {
                            track_to_select = Some(t_idx);
                        }
                    }
                });
            if let Some(t_idx) = track_to_select {
                self.select_track_for_arranger(t_idx);
            }

            ui.add_space(4.0);

            // 1-Click Pro View Switchers
            if ui
                .button(
                    RichText::new("♪ Piano Roll")
                        .font(FontId::proportional(10.0))
                        .color(ui.visuals().text_color()),
                )
                .clicked()
            {
                self.top_bar_state.active_tab =
                    crate::views::modern_top_bar::ModernViewTab::PianoRoll;
            }
            if ui
                .button(
                    RichText::new("Modular")
                        .font(FontId::proportional(10.0))
                        .color(ui.visuals().text_color()),
                )
                .clicked()
            {
                self.top_bar_state.active_tab =
                    crate::views::modern_top_bar::ModernViewTab::Modular;
            }
            if ui
                .button(
                    RichText::new("Mixer")
                        .font(FontId::proportional(10.0))
                        .color(ui.visuals().text_color()),
                )
                .clicked()
            {
                self.top_bar_state.active_tab = crate::views::modern_top_bar::ModernViewTab::Mixer;
            }
            if ui
                .button(
                    RichText::new("♦ Stage")
                        .font(FontId::proportional(10.0))
                        .color(ui.visuals().text_color()),
                )
                .clicked()
            {
                self.top_bar_state.active_tab =
                    crate::views::modern_top_bar::ModernViewTab::Performance;
            }
            if ui
                .button(RichText::new("SFZ").font(FontId::proportional(10.0)).color(
                    crate::theme::readable_accent(ui, Color32::from_rgb(192, 132, 252)),
                ))
                .on_hover_text("Open SFZ Keyzone & Velocity Mapper HUD")
                .clicked()
            {
                self.open_sfz_sampler_hud();
            }
            if ui
                .button(
                    RichText::new("Slicer")
                        .font(FontId::proportional(10.0))
                        .color(crate::theme::primary_text(ui)),
                )
                .on_hover_text("Open Audio Loop Slicer & Beat Repeat HUD")
                .clicked()
            {
                self.open_loop_slicer_hud();
            }
            if ui
                .button(
                    RichText::new("Vocoder")
                        .font(FontId::proportional(10.0))
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(16, 185, 129),
                        )),
                )
                .on_hover_text("Open 64-Band Harmonic Vocoder Matrix HUD")
                .clicked()
            {
                self.open_vocoder_matrix_hud();
            }

            ui.add_space(4.0);

            // 1-Click Live Parameter Automation Launcher
            let mut auto_param_req: Option<String> = None;
            egui::ComboBox::from_id_source("arranger_auto_selector")
                .selected_text(
                    RichText::new("Auto v")
                        .font(FontId::proportional(10.0))
                        .color(crate::theme::accent_text(ui)),
                )
                .show_ui(ui, |ui| {
                    if ui.selectable_label(false, "📈 Gain (Volume)").clicked() {
                        auto_param_req = Some("gain".to_string());
                    }
                    if ui.selectable_label(false, "📈 Stereo Pan").clicked() {
                        auto_param_req = Some("pan".to_string());
                    }
                    if ui.selectable_label(false, "📈 Mute Gate").clicked() {
                        auto_param_req = Some("mute".to_string());
                    }
                    if ui.selectable_label(false, "📈 Solo Audition").clicked() {
                        auto_param_req = Some("solo".to_string());
                    }
                    if ui.selectable_label(false, "📈 Phase Invert (Ø)").clicked() {
                        auto_param_req = Some("phase".to_string());
                    }
                    if ui.selectable_label(false, "📈 Input Trim (dB)").clicked() {
                        auto_param_req = Some("trim".to_string());
                    }
                    if ui.selectable_label(false, "📈 Filter Cutoff").clicked() {
                        auto_param_req = Some("cutoff".to_string());
                    }
                    if ui.selectable_label(false, "📈 Resonance").clicked() {
                        auto_param_req = Some("resonance".to_string());
                    }
                    if ui.selectable_label(false, "📈 Decay Time").clicked() {
                        auto_param_req = Some("decay".to_string());
                    }
                    if ui
                        .selectable_label(false, "📈 Drive / Saturation")
                        .clicked()
                    {
                        auto_param_req = Some("drive".to_string());
                    }
                    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
                    if !self.device_rack_state.chain_devices.is_empty() {
                        for (slot_idx, dev) in
                            self.device_rack_state.chain_devices.iter().enumerate()
                        {
                            if let Some(desc) = registry.get(&dev.kind) {
                                if !desc.params.is_empty() {
                                    ui.separator();
                                    ui.label(
                                        RichText::new(format!(
                                            "{} {}. {}",
                                            desc.category.icon(),
                                            slot_idx + 1,
                                            dev.display_name
                                        ))
                                        .font(FontId::proportional(9.0))
                                        .color(Color32::from_rgb(56, 189, 248)),
                                    );
                                    for p in &desc.params {
                                        if ui
                                            .selectable_label(false, format!("📈 {}", p.name))
                                            .clicked()
                                        {
                                            auto_param_req =
                                                Some(format!("node_{}_{}", slot_idx, p.id));
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        let cur_kind = self
                            .device_rack_state
                            .selected_node_kind
                            .as_deref()
                            .or(self.inspector_state.selected_node_kind.as_deref())
                            .unwrap_or("AetherSynth");
                        if let Some(desc) = registry.get(cur_kind) {
                            if !desc.params.is_empty() {
                                ui.separator();
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}",
                                        desc.category.icon(),
                                        desc.display_name
                                    ))
                                    .font(FontId::proportional(9.0))
                                    .color(Color32::from_rgb(56, 189, 248)),
                                );
                                for p in &desc.params {
                                    if ui
                                        .selectable_label(false, format!("📈 {}", p.name))
                                        .clicked()
                                    {
                                        auto_param_req = Some(p.id.clone());
                                    }
                                }
                            }
                        }
                    }

                    // Master Bus Automation Options
                    ui.separator();
                    ui.label(
                        RichText::new("👑 Master Bus")
                            .font(FontId::proportional(9.0))
                            .color(Color32::from_rgb(245, 158, 11)),
                    );
                    if ui
                        .selectable_label(false, "👑 Master Volume Gain")
                        .clicked()
                    {
                        auto_param_req = Some("master_gain".to_string());
                    }
                    if ui.selectable_label(false, "👑 Master Trim (dB)").clicked() {
                        auto_param_req = Some("master_trim".to_string());
                    }
                    if ui
                        .selectable_label(false, "👑 Master Mono Audition")
                        .clicked()
                    {
                        auto_param_req = Some("master_mono".to_string());
                    }
                    if ui.selectable_label(false, "👑 Master Mute").clicked() {
                        auto_param_req = Some("master_mute".to_string());
                    }
                    if !self.master_chain_devices.is_empty() {
                        for (m_slot, dev) in self.master_chain_devices.iter().enumerate() {
                            if let Some(desc) = registry.get(&dev.kind) {
                                if !desc.params.is_empty() {
                                    ui.label(
                                        RichText::new(format!(
                                            "👑 {}. {}",
                                            m_slot + 1,
                                            dev.display_name
                                        ))
                                        .font(FontId::proportional(8.5))
                                        .color(Color32::from_rgb(251, 191, 36)),
                                    );
                                    for p in &desc.params {
                                        if ui
                                            .selectable_label(false, format!("📈 {}", p.name))
                                            .clicked()
                                        {
                                            auto_param_req =
                                                Some(format!("master_node_{}_{}", m_slot, p.id));
                                        }
                                    }
                                }
                            }
                        }
                    }
                });
            if let Some(param) = auto_param_req {
                self.open_track_automation_editor(cur_track_id, &param);
            }

            ui.add_space(4.0);

            // Snap Grid Selector
            egui::ComboBox::from_id_source("arranger_snap_grid_selector")
                .selected_text(
                    RichText::new(self.arranger_snap_grid.name())
                        .font(FontId::proportional(10.0))
                        .color(Color32::from_rgb(168, 85, 247)),
                )
                .show_ui(ui, |ui| {
                    for res in [
                        ArrangerSnapResolution::Bar1,
                        ArrangerSnapResolution::BeatQuarter,
                        ArrangerSnapResolution::BeatEighth,
                        ArrangerSnapResolution::BeatSixteenth,
                        ArrangerSnapResolution::Free,
                    ] {
                        if ui
                            .selectable_label(self.arranger_snap_grid == res, res.name())
                            .clicked()
                        {
                            self.arranger_snap_grid = res;
                        }
                    }
                });

            ui.add_space(4.0);

            // Clip Operations Toolbar
            let has_clip = self.selected_clip.is_some();
            let clip_op_col = if has_clip {
                ui.visuals().strong_text_color()
            } else {
                ui.visuals().weak_text_color()
            };

            if ui
                .add_enabled(
                    has_clip,
                    egui::Button::new(
                        RichText::new("Quantize")
                            .font(FontId::proportional(9.5))
                            .color(clip_op_col),
                    ),
                )
                .on_hover_text("Quantize selected clip to active snap grid (Q)")
                .clicked()
            {
                self.quantize_selected_clip();
            }

            if ui
                .add_enabled(
                    has_clip,
                    egui::Button::new(
                        RichText::new("Duplicate")
                            .font(FontId::proportional(9.5))
                            .color(clip_op_col),
                    ),
                )
                .on_hover_text("Duplicate selected clip (Ctrl+D)")
                .clicked()
            {
                self.duplicate_selected_clip();
            }

            if ui
                .add_enabled(
                    has_clip,
                    egui::Button::new(
                        RichText::new("Split")
                            .font(FontId::proportional(9.5))
                            .color(clip_op_col),
                    ),
                )
                .on_hover_text("Split selected clip at playhead (S)")
                .clicked()
            {
                self.split_selected_clip_at_playhead();
            }

            if ui
                .add_enabled(
                    has_clip,
                    egui::Button::new(
                        RichText::new("⟳ Loop")
                            .font(FontId::proportional(9.5))
                            .color(clip_op_col),
                    ),
                )
                .on_hover_text("Set loop bracket to selected clip bounds (L)")
                .clicked()
            {
                self.set_loop_to_selected_clip();
            }

            if ui
                .add_enabled(
                    has_clip,
                    egui::Button::new(RichText::new("Del").font(FontId::proportional(9.5)).color(
                        if has_clip {
                            Color32::from_rgb(239, 68, 68)
                        } else {
                            Color32::from_rgb(100, 116, 139)
                        },
                    )),
                )
                .on_hover_text("Delete selected clip (Del)")
                .clicked()
            {
                self.delete_selected_clip();
            }
        });
        ui.add_space(4.0);
    }
}
