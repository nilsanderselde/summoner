// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Interactive Preset Browser drawer (searchable multi-tag filtering, persistent favorite
//! stars, instant audition) and A/B device-chain comparison buttons for `devices.rs`.

use crate::command::{Command, DeviceTarget};
use crate::devices::DeviceAction;
use crate::preset_catalog::{
    build_preset_index, filter_presets, AbSlot, ChainAbCompare, PresetEntry, PresetFavoritesStore,
    PresetFilterQuery, BROWSER_FILTER_TAGS,
};
use crate::session::Session;
use crate::theme;
use egui::{RichText, Rounding, Stroke, Ui};
use summoner_project::schema::NodeConfig;

fn target_key(target: DeviceTarget) -> (bool, u64) {
    match target {
        DeviceTarget::Track(tid) => (false, tid),
        DeviceTarget::Master => (true, 0),
    }
}

fn load_favorites(ui: &Ui) -> PresetFavoritesStore {
    let fav_id = egui::Id::new("dev_preset_favorites_store");
    if let Some(store) = ui.data(|d| d.get_temp::<PresetFavoritesStore>(fav_id)) {
        store
    } else {
        let store = PresetFavoritesStore::load_from_path(&PresetFavoritesStore::default_path());
        ui.data_mut(|d| d.insert_temp(fav_id, store.clone()));
        store
    }
}

fn save_favorites(ui: &Ui, store: &PresetFavoritesStore) {
    let fav_id = egui::Id::new("dev_preset_favorites_store");
    ui.data_mut(|d| d.insert_temp(fav_id, store.clone()));
    let _ = store.save_to_path(&PresetFavoritesStore::default_path());
}

/// Render `A/B`, `A→B`/`B→A`, and `Presets` toggle controls in the Devices header bar.
/// Returns `true` when the Preset Browser drawer is open.
pub fn draw_ab_and_browser_buttons(
    ui: &mut Ui,
    session: &mut Session,
    target: DeviceTarget,
    current_nodes: &[NodeConfig],
) -> bool {
    let pal = theme::palette(ui.ctx());
    let ab_id = egui::Id::new(("dev_ab_compare", target_key(target)));
    let mut ab = ui
        .data(|d| d.get_temp::<ChainAbCompare>(ab_id))
        .unwrap_or_default();

    let (slot_label, slot_fill, copy_label) = match ab.active {
        AbSlot::A => ("A/B: A", pal.accent, "A→B"),
        AbSlot::B => ("A/B: B", pal.solo_cyan, "B→A"),
    };
    let ab_btn = egui::Button::new(
        RichText::new(slot_label)
            .small()
            .strong()
            .color(pal.on_accent),
    )
    .fill(slot_fill);
    if ui
        .add(ab_btn)
        .on_hover_text("Instantly toggle between chain snapshot A and B for comparison")
        .clicked()
    {
        if let Some(nodes) = ab.toggle(current_nodes) {
            if nodes != current_nodes {
                session.apply(Command::ReplaceDeviceNodes { target, nodes });
            }
        }
        ui.data_mut(|d| d.insert_temp(ab_id, ab.clone()));
    }
    if ui
        .small_button(copy_label)
        .on_hover_text("Copy active chain snapshot into the opposite A/B slot")
        .clicked()
    {
        ab.copy_active_to_other(current_nodes);
        ui.data_mut(|d| d.insert_temp(ab_id, ab));
    }

    let browser_id = egui::Id::new("dev_show_preset_browser");
    let mut show_browser = ui.data(|d| d.get_temp::<bool>(browser_id)).unwrap_or(false);
    let p_btn = egui::Button::new(RichText::new("Presets").small().color(if show_browser {
        pal.on_accent
    } else {
        pal.text
    }))
    .fill(if show_browser {
        pal.accent
    } else {
        pal.surface
    });
    if ui
        .add(p_btn)
        .on_hover_text("Toggle searchable Preset Browser with tags, favorites & instant audition")
        .clicked()
    {
        show_browser = !show_browser;
        ui.data_mut(|d| d.insert_temp(browser_id, show_browser));
    }
    show_browser
}

fn apply_preset(
    ui: &Ui,
    session: &mut Session,
    target: DeviceTarget,
    current_nodes: &[NodeConfig],
    preset: &PresetEntry,
) {
    // Capture slot A before overwriting so user can flip straight back to compare
    let ab_id = egui::Id::new(("dev_ab_compare", target_key(target)));
    let mut ab = ui
        .data(|d| d.get_temp::<ChainAbCompare>(ab_id))
        .unwrap_or_default();
    ab.ensure_a_captured(current_nodes);
    ui.data_mut(|d| d.insert_temp(ab_id, ab));

    if let Some(ref uri) = preset.pack_uri {
        if let DeviceTarget::Track(tid) = target {
            session.apply(Command::SetTrackInstrumentPreset {
                track_id: tid,
                preset_uri: Some(uri.clone()),
            });
        }
        return;
    }

    let node = NodeConfig {
        kind: preset.device_kind.clone(),
        params: preset.params.clone(),
        plugin_state: None,
    };
    session.apply(Command::ReplaceDeviceNodes {
        target,
        nodes: vec![node],
    });
    if let (DeviceTarget::Track(tid), Some(edo)) = (target, preset.tuning_edo) {
        let root_hz = session
            .project
            .tracks
            .iter()
            .find(|t| t.id == tid)
            .and_then(|t| t.tuning_root_hz);
        session.apply(Command::SetTrackTuningPreset {
            track_id: tid,
            edo: Some(edo),
            scl_path: None,
            root_hz,
        });
    }
}

/// Render the toggleable Preset Browser drawer inside `devices.rs`.
pub fn draw_preset_browser_drawer(
    ui: &mut Ui,
    session: &mut Session,
    target: DeviceTarget,
    current_nodes: &[NodeConfig],
) -> Option<DeviceAction> {
    let pal = theme::palette(ui.ctx());
    let mut action = None;

    let query_id = egui::Id::new("dev_preset_browser_query");
    let mut query = ui
        .data(|d| d.get_temp::<PresetFilterQuery>(query_id))
        .unwrap_or_default();
    let mut favs = load_favorites(ui);
    let mut favs_dirty = false;

    let entries = build_preset_index(&session.project);
    let filtered = filter_presets(&entries, &query, &favs.favorite_ids);

    egui::Frame::none()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            // Search & favorites bar
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("PRESET BROWSER")
                        .small()
                        .strong()
                        .color(pal.text_muted),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut query.search)
                        .hint_text("Search presets, devices, tags...")
                        .desired_width(210.0),
                );
                let fav_btn = egui::Button::new(RichText::new("★ Favs").small().color(
                    if query.favorites_only {
                        pal.on_accent
                    } else {
                        pal.mute_amber
                    },
                ))
                .fill(if query.favorites_only {
                    pal.mute_amber
                } else {
                    pal.card
                });
                if ui
                    .add(fav_btn)
                    .on_hover_text("Show only favorited presets")
                    .clicked()
                {
                    query.favorites_only = !query.favorites_only;
                }
                if query.is_active() && ui.small_button("Clear").clicked() {
                    query.clear();
                }
                ui.label(
                    RichText::new(format!(
                        "Showing {} / {} presets",
                        filtered.len(),
                        entries.len()
                    ))
                    .small()
                    .color(pal.text_muted),
                );
            });

            // Multi-tag chip bar (AND-combined)
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for &tag in BROWSER_FILTER_TAGS {
                    let active = query.has_tag(tag);
                    let chip = egui::Button::new(RichText::new(tag).small().color(if active {
                        pal.on_accent
                    } else {
                        pal.text_muted
                    }))
                    .fill(if active { pal.accent } else { pal.card })
                    .min_size(egui::vec2(0.0, 18.0));
                    if ui.add(chip).clicked() {
                        query.toggle_tag(tag);
                    }
                }
            });

            ui.add_space(4.0);

            egui::ScrollArea::vertical()
                .id_source("dev_preset_browser_scroll")
                .max_height(190.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    if filtered.is_empty() {
                        ui.label(
                            RichText::new("No presets match the current filters.")
                                .small()
                                .color(pal.text_muted),
                        );
                        return;
                    }
                    for preset in &filtered {
                        let is_fav = favs.is_favorite(&preset.id);
                        ui.horizontal_wrapped(|ui| {
                            let star = if is_fav { "★" } else { "☆" };
                            let star_col = if is_fav {
                                pal.mute_amber
                            } else {
                                pal.text_muted
                            };
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(star).color(star_col))
                                        .frame(false),
                                )
                                .on_hover_text("Toggle persistent favorite")
                                .clicked()
                            {
                                favs.toggle(&preset.id);
                                favs_dirty = true;
                            }
                            ui.label(RichText::new(&preset.name).small().strong().color(pal.text));
                            ui.label(
                                RichText::new(format!("[{}]", preset.device_kind))
                                    .small()
                                    .color(pal.accent),
                            );
                            if let Some(edo) = preset.tuning_edo {
                                ui.label(
                                    RichText::new(format!("{edo}-EDO"))
                                        .small()
                                        .color(pal.solo_cyan),
                                );
                            }
                            if !preset.tags.is_empty() {
                                ui.label(
                                    RichText::new(preset.tags.join(" · "))
                                        .small()
                                        .color(pal.text_muted),
                                );
                            }
                            if ui
                                .small_button("Load")
                                .on_hover_text("Load preset (snapshots previous chain into slot A)")
                                .clicked()
                            {
                                apply_preset(ui, session, target, current_nodes, preset);
                            }
                            if let DeviceTarget::Track(tid) = target {
                                if ui
                                    .small_button("▶")
                                    .on_hover_text("Load preset and audition a test note")
                                    .clicked()
                                {
                                    apply_preset(ui, session, target, current_nodes, preset);
                                    action = Some(DeviceAction::AuditionTrack(tid));
                                }
                            }
                        });
                    }
                });
        });

    ui.data_mut(|d| d.insert_temp(query_id, query));
    if favs_dirty {
        save_favorites(ui, &favs);
    }

    action
}
