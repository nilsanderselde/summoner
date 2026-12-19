// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Floating Console Mixer editors for `modulation_links`, `macro_bindings`, and `master_nodes`.
//! All mutations write directly into `summoner_project::schema::ProjectConfig`.

#[cfg(feature = "gui")]
use eframe::egui;
use summoner_project::schema::{
    MacroBindingConfig, MacroTargetConfig, ModulationLinkConfig, ModulationLinkMode, NodeConfig,
    ProjectConfig,
};

#[cfg(feature = "gui")]
const COMMON_PARAMS: &[&str] = &[
    "cutoff",
    "freq",
    "resonance",
    "gain",
    "mix",
    "drive",
    "feedback",
    "damping",
];

#[cfg(feature = "gui")]
const MASTER_PRESET_NODES: &[&str] = &[
    "CompressorNode",
    "MultibandCompressor8Node",
    "TruePeakLimiter",
    "TapeSaturationNode",
    "TubeSaturationNode",
    "FilterLadder",
];

#[cfg(feature = "gui")]
pub fn show_modulation_links_window(
    ctx: &egui::Context,
    open: &mut bool,
    project: &mut ProjectConfig,
) {
    if !*open {
        return;
    }
    egui::Window::new("Cross-Track Modulation Links")
        .id(egui::Id::new("mixer_mod_links_window"))
        .open(open)
        .default_size([560.0, 260.0])
        .show(ctx, |ui| {
            let track_choices: Vec<(u64, String)> = project
                .tracks
                .iter()
                .map(|t| (t.id, t.name.clone()))
                .collect();
            if ui
                .button(egui::RichText::new("+ Add Link").color(crate::theme::primary_text(ui)))
                .on_hover_text(
                    "Route one track's envelope or audio signal continuously to another track's parameter",
                )
                .clicked()
                && !track_choices.is_empty()
            {
                let src_id = track_choices[0].0;
                let dst_id = track_choices.get(1).map(|(id, _)| *id).unwrap_or(src_id);
                project.modulation_links.push(ModulationLinkConfig {
                    source_track_id: src_id,
                    dest_track_id: dst_id,
                    dest_node_idx: None,
                    param_id: "cutoff".to_string(),
                    min: 200.0,
                    max: 4000.0,
                    attack_ms: 5.0,
                    release_ms: 80.0,
                    depth: 0.75,
                    inverted: false,
                    mode: ModulationLinkMode::EnvelopeFollower,
                    enabled: true,
                });
            }
            ui.separator();
            let mut remove_idx: Option<usize> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (idx, link) in project.modulation_links.iter_mut().enumerate() {
                    ui.push_id(("mod_link_row", idx), |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut link.enabled, "");
                            let src_name = track_choices
                                .iter()
                                .find(|(id, _)| *id == link.source_track_id)
                                .map(|(_, n)| n.as_str())
                                .unwrap_or("?");
                            egui::ComboBox::from_id_source(("mod_src", idx))
                                .width(90.0)
                                .selected_text(src_name)
                                .show_ui(ui, |ui| {
                                    for (tid, tname) in &track_choices {
                                        ui.selectable_value(&mut link.source_track_id, *tid, tname);
                                    }
                                });
                            ui.label("->");
                            let dst_name = track_choices
                                .iter()
                                .find(|(id, _)| *id == link.dest_track_id)
                                .map(|(_, n)| n.as_str())
                                .unwrap_or("?");
                            egui::ComboBox::from_id_source(("mod_dst", idx))
                                .width(90.0)
                                .selected_text(dst_name)
                                .show_ui(ui, |ui| {
                                    for (tid, tname) in &track_choices {
                                        ui.selectable_value(&mut link.dest_track_id, *tid, tname);
                                    }
                                });
                            egui::ComboBox::from_id_source(("mod_param", idx))
                                .width(74.0)
                                .selected_text(&link.param_id)
                                .show_ui(ui, |ui| {
                                    for p in COMMON_PARAMS {
                                        if ui.selectable_label(link.param_id == *p, *p).clicked() {
                                            link.param_id = (*p).to_string();
                                        }
                                    }
                                });
                            let mode_label = match link.mode {
                                ModulationLinkMode::EnvelopeFollower => "Env",
                                ModulationLinkMode::BipolarAudio => "Bip",
                                ModulationLinkMode::UnipolarPositive => "Uni",
                            };
                            egui::ComboBox::from_id_source(("mod_mode", idx))
                                .width(48.0)
                                .selected_text(mode_label)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut link.mode,
                                        ModulationLinkMode::EnvelopeFollower,
                                        "EnvelopeFollower",
                                    );
                                    ui.selectable_value(
                                        &mut link.mode,
                                        ModulationLinkMode::BipolarAudio,
                                        "BipolarAudio",
                                    );
                                    ui.selectable_value(
                                        &mut link.mode,
                                        ModulationLinkMode::UnipolarPositive,
                                        "UnipolarPositive",
                                    );
                                });
                            ui.add(
                                egui::DragValue::new(&mut link.depth)
                                    .speed(0.02)
                                    .range(0.0..=1.0)
                                    .prefix("D:"),
                            );
                            ui.add(egui::DragValue::new(&mut link.min).speed(1.0).prefix("min:"));
                            ui.add(egui::DragValue::new(&mut link.max).speed(1.0).prefix("max:"));
                            ui.checkbox(&mut link.inverted, "Inv");
                            if ui
                                .small_button("X")
                                .on_hover_text("Remove modulation link")
                                .clicked()
                            {
                                remove_idx = Some(idx);
                            }
                        });
                    });
                }
            });
            if let Some(rm) = remove_idx {
                project.modulation_links.remove(rm);
            }
        });
}

#[cfg(feature = "gui")]
pub fn show_macro_bindings_window(
    ctx: &egui::Context,
    open: &mut bool,
    project: &mut ProjectConfig,
) {
    if !*open {
        return;
    }
    egui::Window::new("Multi-Target Macro Bindings")
        .id(egui::Id::new("mixer_macro_bindings_window"))
        .open(open)
        .default_size([560.0, 300.0])
        .show(ctx, |ui| {
            let track_choices: Vec<(u64, String)> = project
                .tracks
                .iter()
                .map(|t| (t.id, t.name.clone()))
                .collect();
            if ui
                .button(egui::RichText::new("+ Add Macro").color(crate::theme::primary_text(ui)))
                .on_hover_text("Create a macro knob fanning out to multiple tracks and parameters")
                .clicked()
            {
                let idx = project.macro_bindings.len() + 1;
                project.macro_bindings.push(MacroBindingConfig {
                    name: format!("macro_{idx}"),
                    value: 0.5,
                    targets: Vec::new(),
                });
            }
            ui.separator();
            let mut remove_macro: Option<usize> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (m_idx, binding) in project.macro_bindings.iter_mut().enumerate() {
                    ui.push_id(("macro_binding", m_idx), |ui| {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut binding.name)
                                        .desired_width(110.0),
                                );
                                ui.add(
                                    egui::Slider::new(&mut binding.value, 0.0..=1.0).text("val"),
                                );
                                if ui.small_button("+ Target").clicked()
                                    && !track_choices.is_empty()
                                {
                                    binding.targets.push(MacroTargetConfig {
                                        track_id: track_choices[0].0,
                                        node_idx: None,
                                        param_id: "cutoff".to_string(),
                                        min: 200.0,
                                        max: 4000.0,
                                        inverted: false,
                                    });
                                }
                                if ui.small_button("X").on_hover_text("Delete macro").clicked() {
                                    remove_macro = Some(m_idx);
                                }
                            });
                            let mut remove_tgt: Option<usize> = None;
                            for (t_idx, tgt) in binding.targets.iter_mut().enumerate() {
                                ui.push_id(("macro_tgt", m_idx, t_idx), |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        let tr_name = track_choices
                                            .iter()
                                            .find(|(id, _)| *id == tgt.track_id)
                                            .map(|(_, n)| n.as_str())
                                            .unwrap_or("?");
                                        egui::ComboBox::from_id_source(("mt_tr", m_idx, t_idx))
                                            .width(90.0)
                                            .selected_text(tr_name)
                                            .show_ui(ui, |ui| {
                                                for (tid, tname) in &track_choices {
                                                    ui.selectable_value(
                                                        &mut tgt.track_id,
                                                        *tid,
                                                        tname,
                                                    );
                                                }
                                            });
                                        egui::ComboBox::from_id_source(("mt_p", m_idx, t_idx))
                                            .width(74.0)
                                            .selected_text(&tgt.param_id)
                                            .show_ui(ui, |ui| {
                                                for p in COMMON_PARAMS {
                                                    if ui
                                                        .selectable_label(tgt.param_id == *p, *p)
                                                        .clicked()
                                                    {
                                                        tgt.param_id = (*p).to_string();
                                                    }
                                                }
                                            });
                                        ui.add(
                                            egui::DragValue::new(&mut tgt.min)
                                                .speed(1.0)
                                                .prefix("min:"),
                                        );
                                        ui.add(
                                            egui::DragValue::new(&mut tgt.max)
                                                .speed(1.0)
                                                .prefix("max:"),
                                        );
                                        ui.checkbox(&mut tgt.inverted, "Inv");
                                        if ui.small_button("X").clicked() {
                                            remove_tgt = Some(t_idx);
                                        }
                                    });
                                });
                            }
                            if let Some(rt) = remove_tgt {
                                binding.targets.remove(rt);
                            }
                        });
                    });
                }
            });
            if let Some(rm) = remove_macro {
                project.macro_bindings.remove(rm);
            }
        });
}

#[cfg(feature = "gui")]
pub fn show_master_inserts_window(
    ctx: &egui::Context,
    open: &mut bool,
    project: &mut ProjectConfig,
) {
    if !*open {
        return;
    }
    egui::Window::new("Master Bus Insert Chain")
        .id(egui::Id::new("mixer_master_inserts_window"))
        .open(open)
        .default_size([360.0, 240.0])
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for &kind in MASTER_PRESET_NODES {
                    if ui.button(format!("+ {kind}")).clicked() {
                        project.master_nodes.push(NodeConfig {
                            kind: kind.to_string(),
                            params: Default::default(),
                            plugin_state: None,
                        });
                    }
                }
            });
            ui.separator();
            if project.master_nodes.is_empty() {
                ui.label(
                    egui::RichText::new("No master insert effects yet.")
                        .color(ui.visuals().weak_text_color()),
                );
                return;
            }
            let mut remove_idx: Option<usize> = None;
            let mut swap_pair: Option<(usize, usize)> = None;
            let len = project.master_nodes.len();
            for (idx, node) in project.master_nodes.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{}. {}", idx + 1, node.kind));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("X").clicked() {
                            remove_idx = Some(idx);
                        }
                        if idx + 1 < len && ui.small_button("v").clicked() {
                            swap_pair = Some((idx, idx + 1));
                        }
                        if idx > 0 && ui.small_button("^").clicked() {
                            swap_pair = Some((idx - 1, idx));
                        }
                    });
                });
            }
            if let Some((a, b)) = swap_pair {
                project.master_nodes.swap(a, b);
            }
            if let Some(rm) = remove_idx {
                project.master_nodes.remove(rm);
            }
        });
}
