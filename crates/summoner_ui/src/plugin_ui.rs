// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Third-party VST3 / CLAP / LV2 / AudioUnit plugin scanner menu and card controls for Devices.

use crate::command::{Command, DeviceTarget};
use crate::session::Session;
use crate::theme;
use egui::{RichText, Ui};
use summoner_engine::{
    inspect_plugin_file, node_config_for_plugin, scan_plugins_in_dir, scan_system_plugins,
    DiscoveredPlugin,
};
use summoner_project::schema::NodeConfig;

fn cache_id() -> egui::Id {
    egui::Id::new("summoner_discovered_plugins_cache")
}

/// Render the `"Plugins v"` scanner & loader dropdown in the Devices toolbar.
pub fn show_header_plugin_menu(ui: &mut Ui, session: &mut Session, target: DeviceTarget) {
    ui.menu_button(RichText::new("Plugins v").small(), |ui| {
        if ui
            .button("Load Plugin File (.clap / .vst3)...")
            .on_hover_text("Inspect and insert a plugin via isolated sandbox scanner (matches summon scan-plugin)")
            .clicked()
        {
            if let Some(path) = crate::file_dialog::open_plugin_file() {
                if let Ok(disc) = inspect_plugin_file(&path) {
                    session.apply(Command::InsertDeviceNode {
                        target,
                        node: node_config_for_plugin(&disc),
                    });
                }
            }
            ui.close_menu();
        }
        if ui
            .button("Scan Plugin Folder...")
            .on_hover_text("Recursively scan a folder for VST3 / CLAP / LV2 / AU plugins")
            .clicked()
        {
            if let Some(dir) = crate::file_dialog::pick_plugin_scan_dir() {
                let found = scan_plugins_in_dir(&dir);
                ui.data_mut(|d| d.insert_temp(cache_id(), found));
            }
        }
        if ui
            .button("Scan System VST3 / CLAP / LV2 / AU")
            .on_hover_text("Scan OS-standard plugin folders")
            .clicked()
        {
            let found = scan_system_plugins(&[]);
            ui.data_mut(|d| d.insert_temp(cache_id(), found));
        }

        ui.separator();
        let cached: Vec<DiscoveredPlugin> = ui
            .data(|d| d.get_temp::<Vec<DiscoveredPlugin>>(cache_id()))
            .unwrap_or_default();
        if cached.is_empty() {
            ui.label(
                RichText::new("No scanned plugins cached yet.")
                    .small()
                    .weak(),
            );
        } else {
            ui.label(
                RichText::new(format!("{} plugin(s) found:", cached.len()))
                    .small()
                    .strong(),
            );
            egui::ScrollArea::vertical()
                .max_height(220.0)
                .show(ui, |ui| {
                    for p in &cached {
                        let lbl = format!("[{}] {} ({})", p.format, p.name, p.vendor);
                        if ui
                            .button(lbl)
                            .on_hover_text(p.path.display().to_string())
                            .clicked()
                        {
                            session.apply(Command::InsertDeviceNode {
                                target,
                                node: node_config_for_plugin(p),
                            });
                            ui.close_menu();
                        }
                    }
                });
        }
    });
}

/// Return `true` if `kind` represents a hosted third-party plugin node.
pub fn is_plugin_node(kind: &str) -> bool {
    matches!(kind, "PluginNode" | "VstPluginNode" | "ClapPluginNode")
}

/// Render the inline plugin badge, bypass toggle, and file picker on a `PluginNode` card.
pub fn show_plugin_card_row(
    ui: &mut Ui,
    session: &mut Session,
    target: DeviceTarget,
    node_idx: usize,
    node: &NodeConfig,
    pal: &theme::Palette,
) {
    if !is_plugin_node(&node.kind) {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (badge, is_bypassed) = match node.plugin_state.as_ref() {
            Some(ps) => {
                let fmt = if ps.format.trim().is_empty() {
                    "PLG"
                } else {
                    ps.format.as_str()
                };
                let name = if ps.plugin_name.trim().is_empty() {
                    "Unnamed"
                } else {
                    ps.plugin_name.as_str()
                };
                (format!("[{fmt}] {name}"), ps.is_bypassed)
            }
            None => (
                "Unassigned Plugin".to_string(),
                node.params.get("bypass").copied().unwrap_or(0.0) >= 0.5,
            ),
        };
        ui.label(RichText::new(badge).small().color(pal.solo_cyan));

        let byp_btn = egui::Button::new(
            RichText::new(if is_bypassed { "Bypassed" } else { "Bypass" })
                .small()
                .color(if is_bypassed {
                    pal.on_accent
                } else {
                    pal.text_muted
                }),
        )
        .fill(if is_bypassed {
            pal.mute_amber
        } else {
            pal.surface
        });
        if ui
            .add(byp_btn)
            .on_hover_text("Toggle third-party plugin bypass")
            .clicked()
        {
            let mut next_state = node.plugin_state.clone().unwrap_or_default();
            next_state.is_bypassed = !is_bypassed;
            session.apply(Command::SetDevicePluginState {
                target,
                node_idx,
                plugin_state: Some(next_state),
            });
        }

        if ui
            .small_button("Load...")
            .on_hover_text("Load .clap / .vst3 / .lv2 / .component plugin file")
            .clicked()
        {
            if let Some(path) = crate::file_dialog::open_plugin_file() {
                if let Ok(disc) = inspect_plugin_file(&path) {
                    let cfg = node_config_for_plugin(&disc);
                    session.apply(Command::SetDevicePluginState {
                        target,
                        node_idx,
                        plugin_state: cfg.plugin_state,
                    });
                }
            }
        }
        if node.plugin_state.is_some()
            && ui
                .small_button("x")
                .on_hover_text("Clear hosted plugin assignment")
                .clicked()
        {
            session.apply(Command::SetDevicePluginState {
                target,
                node_idx,
                plugin_state: None,
            });
        }
    });
}
