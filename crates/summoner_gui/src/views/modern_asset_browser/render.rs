use super::*;

#[cfg(feature = "gui")]
fn is_internal_browser_entry(name: &str) -> bool {
    const SUFFIXES: &[&str] = &[
        "Guard",
        "Config",
        "Result",
        "Event",
        "Bus",
        "GestureEngine",
        "FingeringEngine",
        "Coupler",
        "Token",
        "Writer",
        "Error",
    ];
    SUFFIXES.iter().any(|s| name.ends_with(s))
}

#[cfg(feature = "gui")]
pub fn show_modern_asset_browser(
    ui: &mut egui::Ui,
    state: &mut ModernAssetBrowserState,
    on_drag_preset: impl FnMut(&str),
) {
    let mut _on_drag = on_drag_preset;
    let total_height = ui.available_height().max(240.0);

    ui.horizontal_top(|ui| {
        // Far Left Icon Dock Strip (Width: ~34px)
        let dock_w = 34.0;
        egui::Frame::none()
            .fill(ui.visuals().panel_fill)
            .stroke(Stroke::new(
                1.0_f32,
                ui.visuals().widgets.noninteractive.bg_stroke.color,
            ))
            .show(ui, |ui| {
                ui.set_width(dock_w);
                ui.set_height(total_height);
                ui.vertical_centered(|ui| {
                    ui.add_space(8.0);
                    let icons = ["♪", "★", "♦", "•", "▶", "⚙"];
                    for (i, icon) in icons.iter().enumerate() {
                        let is_active = i == 0;
                        let text_col = if is_active {
                            Color32::from_rgb(56, 189, 248)
                        } else {
                            Color32::from_rgb(100, 116, 139)
                        };
                        let fill = if is_active {
                            Color32::from_rgba_unmultiplied(56, 189, 248, 25)
                        } else {
                            Color32::TRANSPARENT
                        };
                        let _btn = ui.add(
                            egui::Button::new(
                                RichText::new(*icon)
                                    .font(FontId::proportional(14.0))
                                    .color(text_col),
                            )
                            .fill(fill)
                            .rounding(Rounding::same(4.0))
                            .min_size(Vec2::new(28.0, 28.0)),
                        );
                        ui.add_space(4.0);
                    }
                });
            });

        // Main Collapsible Asset Browser Panel (Width: ~190px)
        if !state.is_collapsed {
            let panel_w = 186.0;
            egui::Frame::none()
                .fill(ui.visuals().panel_fill)
                .stroke(Stroke::new(
                    1.0_f32,
                    ui.visuals().widgets.noninteractive.bg_stroke.color,
                ))
                .rounding(Rounding::same(6.0))
                .inner_margin(egui::Margin::symmetric(8.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(panel_w);
                    ui.set_max_width(panel_w);
                    ui.set_min_height((total_height - 18.0).max(200.0));
                    ui.vertical(|ui| {
                        ui.set_width(panel_w);
                        ui.set_max_width(panel_w);

                        // Header
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Asset Browser")
                                    .font(FontId::proportional(12.0))
                                    .strong()
                                    .color(Color32::from_rgb(241, 245, 249)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("◀").clicked() {
                                        state.is_collapsed = true;
                                    }
                                },
                            );
                        });

                        ui.add_space(6.0);

                        // Search Box
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut state.search_query)
                                    .hint_text("Search assets...")
                                    .desired_width(panel_w - 24.0),
                            );
                            if !state.search_query.is_empty() && ui.small_button("×").clicked() {
                                state.search_query.clear();
                            }
                        });

                        ui.add_space(6.0);

                        // Categories List
                        let categories = [
                            BrowserCategory::Instruments,
                            BrowserCategory::AudioFx,
                            BrowserCategory::MidiFx,
                            BrowserCategory::Samples,
                            BrowserCategory::Soundbanks,
                        ];

                        for cat in categories {
                            let is_sel = state.selected_category == cat;
                            let (bg_fill, border_stroke, text_color) = if is_sel {
                                (
                                    Color32::from_rgb(45, 35, 15),
                                    Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)),
                                    Color32::from_rgb(245, 158, 11),
                                )
                            } else {
                                (
                                    Color32::TRANSPARENT,
                                    Stroke::NONE,
                                    Color32::from_rgb(148, 163, 184),
                                )
                            };

                            let item_frame = egui::Frame::none()
                                .fill(bg_fill)
                                .stroke(border_stroke)
                                .rounding(Rounding::same(4.0))
                                .inner_margin(egui::Margin::symmetric(6.0, 4.0));

                            item_frame.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let resp = ui.selectable_label(
                                        is_sel,
                                        RichText::new(format!("• {}", cat.name()))
                                            .font(FontId::proportional(11.0))
                                            .color(text_color),
                                    );
                                    if resp.clicked() {
                                        state.selected_category = cat;
                                    }
                                });
                            });
                            ui.add_space(2.0);
                        }

                        ui.add_space(6.0);
                        if matches!(
                            state.selected_category,
                            BrowserCategory::Instruments
                                | BrowserCategory::AudioFx
                                | BrowserCategory::MidiFx
                        ) {
                            ui.checkbox(
                                &mut state.show_internal_entries,
                                RichText::new("Show engine internals")
                                    .font(FontId::proportional(9.5))
                                    .color(crate::theme::COLOR_TEXT_MUTED),
                            );
                        }
                        ui.separator();
                        ui.add_space(4.0);

                        // Folder & Item Tree (fill full available sidebar height)
                        egui::ScrollArea::vertical()
                            .id_source("modern_asset_browser_tree_scroll")
                            .auto_shrink([false, false])
                            .max_height((total_height - 190.0).max(160.0))
                            .show(ui, |ui| {
                                ui.set_max_width(panel_w - 8.0);
                                let folders = state.selected_category.default_folders();
                                let query = state.search_query.trim().to_lowercase();

                                for (folder_name, files) in folders {
                                    let folder_matches = !query.is_empty()
                                        && folder_name.to_lowercase().contains(&query);
                                    let matching_files: Vec<&'static str> = files
                                        .iter()
                                        .copied()
                                        .filter(|file| {
                                            if !state.show_internal_entries
                                                && is_internal_browser_entry(file)
                                            {
                                                return false;
                                            }
                                            query.is_empty()
                                                || folder_matches
                                                || file.to_lowercase().contains(&query)
                                        })
                                        .collect();

                                    if (!query.is_empty() || !state.show_internal_entries)
                                        && matching_files.is_empty()
                                    {
                                        continue;
                                    }

                                    let is_exp = !query.is_empty()
                                        || state
                                            .expanded_folders
                                            .contains(&folder_name.to_string());
                                    let arrow = if is_exp { "v" } else { ">" };

                                    ui.horizontal(|ui| {
                                        if ui.small_button(arrow).clicked() {
                                            if state
                                                .expanded_folders
                                                .contains(&folder_name.to_string())
                                            {
                                                state
                                                    .expanded_folders
                                                    .retain(|f| f != *folder_name);
                                            } else {
                                                state
                                                    .expanded_folders
                                                    .push(folder_name.to_string());
                                            }
                                        }
                                        ui.label(
                                            RichText::new(*folder_name)
                                                .font(FontId::proportional(11.0))
                                                .strong()
                                                .color(Color32::from_rgb(245, 158, 11)),
                                        );
                                    });

                                    if is_exp {
                                        for file in matching_files {
                                            ui.horizontal(|ui| {
                                                ui.add_space(14.0);
                                                let is_sel =
                                                    state.selected_item.as_deref() == Some(file);
                                                let file_col = if is_sel {
                                                    Color32::from_rgb(56, 189, 248)
                                                } else {
                                                    Color32::from_rgb(200, 215, 235)
                                                };
                                                let display_label = if let Some(rest) =
                                                    file.strip_prefix("pack://")
                                                {
                                                    let pack =
                                                        rest.split('/').next().unwrap_or(rest);
                                                    let stem = rest
                                                        .rsplit('/')
                                                        .next()
                                                        .unwrap_or("")
                                                        .trim_end_matches(".preset.toml");
                                                    if pack == "oramics-drum-machines"
                                                        && !stem.is_empty()
                                                    {
                                                        format!("oramics ({stem})")
                                                    } else {
                                                        pack.to_string()
                                                    }
                                                } else {
                                                    file.to_string()
                                                };
                                                let btn = ui
                                                    .add(egui::SelectableLabel::new(
                                                        is_sel,
                                                        RichText::new(format!(
                                                            "♪ {}",
                                                            display_label
                                                        ))
                                                        .font(FontId::proportional(10.0))
                                                        .color(file_col),
                                                    ))
                                                    .on_hover_text(file);
                                                if btn.clicked() {
                                                    state.selected_item = Some(file.to_string());
                                                    _on_drag(file);
                                                }
                                            });
                                        }
                                    }
                                    ui.add_space(2.0);
                                }
                            });
                    });
                });
        } else {
            // Expand button when collapsed
            if ui.button("▶").clicked() {
                state.is_collapsed = false;
            }
        }
    });
}
