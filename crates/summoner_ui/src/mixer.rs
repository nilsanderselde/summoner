// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Mixer view: channel strips with stereo meters, `+ Track` templates, and Master scope/LUFS.

use crate::catalog;
use crate::command::Command;
use crate::mixer_strip;
use crate::scope::ScopeBuffer;
use crate::session::Session;
use crate::theme;
use egui::{RichText, Rounding, Stroke, Ui};

/// Navigation & creation actions emitted by the Mixer view.
pub enum MixerAction {
    SelectTrack(u64),
    OpenTrackDevices(u64),
    OpenMasterDevices,
    AutomateTrackVolume(u64),
    AutomateMasterVolume,
    AddTrackTemplate { name: String, instrument: String },
    AddReturnTrack { name: String, effect_kind: String },
    AddBusTrack(String),
    AddFolderTrack(String),
    ToggleFolderCollapse(u64),
    AddVcaTrack { name: String, group: u32 },
}

/// Live telemetry & scene snapshots passed into the Mixer console each frame.
pub struct MixerMeters<'a> {
    pub track_peaks: &'a [(f32, f32)],
    pub master_peaks: (f32, f32),
    pub master_lufs: f32,
    pub telemetry: summoner_engine::MasterTelemetrySnapshot,
    pub scope: &'a ScopeBuffer,
    pub snapshots: &'a mut [Option<summoner_project::mixer_snapshots::MixerSnapshot>; 4],
    pub morph_t: &'a mut f32,
    pub collapsed_folders: &'a std::collections::HashSet<u64>,
    pub midi_learn_target: &'a mut Option<crate::device_mod::MidiLearnTarget>,
}

/// Render the Mixer console inside the central panel.
pub fn show(
    ui: &mut Ui,
    session: &mut Session,
    selected_track_id: &mut Option<u64>,
    meters: MixerMeters<'_>,
) -> Option<MixerAction> {
    let pal = theme::palette(ui.ctx());
    let mut action = None;
    let solo_count = session.project.tracks.iter().filter(|t| t.soloed).count();
    let mute_count = session.project.tracks.iter().filter(|t| t.muted).count();
    let any_solo = solo_count > 0;
    let any_mute = mute_count > 0;

    let analyzer_id = egui::Id::new("mixer_show_analyzer");
    let mut show_analyzer = ui
        .data_mut(|d| d.get_temp::<bool>(analyzer_id))
        .unwrap_or(true);
    let routing_id = egui::Id::new("mixer_show_routing_matrix");
    let mut show_routing = ui
        .data_mut(|d| d.get_temp::<bool>(routing_id))
        .unwrap_or(false);
    let route_count = crate::mixer_routing::active_route_count(&session.project);
    let (toggled_analyzer, toggled_routing) = ui
        .horizontal_wrapped(|ui| {
            let mut tog_a = false;
            let mut tog_r = false;
            ui.label(
                RichText::new("MIXER")
                    .small()
                    .strong()
                    .color(pal.text_muted),
            );
            ui.separator();
            ui.label(RichText::new("Scenes:").small().color(pal.text_muted));
            for (i, label) in ["A", "B", "C", "D"].iter().enumerate() {
                let filled = meters.snapshots[i].is_some();
                let btn =
                    egui::Button::new(RichText::new(*label).small().strong().color(if filled {
                        pal.on_accent
                    } else {
                        pal.text_muted
                    }))
                    .fill(if filled { pal.accent } else { pal.surface })
                    .min_size(egui::vec2(24.0, 20.0));
                let tip = if filled {
                    format!("Click: recall Scene {label} • Right-click: overwrite")
                } else {
                    format!("Click to capture Scene {label}")
                };
                let resp = ui.add(btn).on_hover_text(tip);
                if resp.secondary_clicked() || (resp.clicked() && !filled) {
                    meters.snapshots[i] =
                        Some(summoner_project::mixer_snapshots::MixerSnapshot::capture(
                            i as u32 + 1,
                            label,
                            &session.project,
                        ));
                } else if resp.clicked() {
                    if let Some(ref snap) = meters.snapshots[i] {
                        session.apply(Command::ApplyMixerSnapshot(Box::new(snap.clone())));
                    }
                }
            }
            if let (Some(sa), Some(sb)) = (meters.snapshots[0].clone(), meters.snapshots[1].clone())
            {
                ui.label(RichText::new("A↔B").small().color(pal.text_muted));
                let morph_resp = ui
                    .add(
                        egui::Slider::new(meters.morph_t, 0.0..=1.0)
                            .show_value(false)
                            .smart_aim(false),
                    )
                    .on_hover_text("Morph live mix & device params between Scene A and Scene B");
                if morph_resp.changed() {
                    session.apply(Command::MorphMixerSnapshots {
                        a: Box::new(sa),
                        b: Box::new(sb),
                        t: *meters.morph_t,
                    });
                }
            }
            if any_mute
                && ui
                    .small_button(format!("Unmute All ({mute_count})"))
                    .on_hover_text("Clear mute on all tracks")
                    .clicked()
            {
                session.apply(Command::ClearAllMutes);
            }
            if any_solo
                && ui
                    .small_button(format!("Clear Solos ({solo_count})"))
                    .on_hover_text("Clear solo on all tracks")
                    .clicked()
            {
                session.apply(Command::ClearAllSolos);
            }
            ui.separator();
            let routing_label = if route_count > 0 {
                format!("Routing ({route_count})")
            } else {
                "Routing".to_string()
            };
            if ui
                .toggle_value(&mut show_routing, routing_label)
                .on_hover_text("Toggle interactive Bus, Send & Sidechain Routing Matrix")
                .changed()
            {
                tog_r = true;
            }
            if ui
                .toggle_value(&mut show_analyzer, "Analyzer")
                .on_hover_text("Toggle real-time FFT spectrum & EBU R128 loudness history dock")
                .changed()
            {
                tog_a = true;
            }
            (tog_a, tog_r)
        })
        .inner;
    if toggled_analyzer {
        ui.data_mut(|d| d.insert_temp(analyzer_id, show_analyzer));
    }
    if toggled_routing {
        ui.data_mut(|d| d.insert_temp(routing_id, show_routing));
    }

    let strip_h = (ui.available_height()
        - if show_analyzer { 128.0 } else { 16.0 }
        - if show_routing { 220.0 } else { 0.0 })
    .max(200.0);

    ui.horizontal_top(|ui| {
        let master_w = 160.0;
        let tracks_w = (ui.available_width() - master_w - 12.0).max(200.0);
        ui.allocate_ui_with_layout(
            egui::vec2(tracks_w, strip_h),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                egui::ScrollArea::horizontal()
                    .id_source("mixer_tracks_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            let return_tracks: Vec<(u64, String)> = session
                                .project
                                .tracks
                                .iter()
                                .filter(|t| t.is_return_track)
                                .map(|t| (t.id, t.name.clone()))
                                .collect();
                            let bus_names: Vec<String> = session
                                .project
                                .tracks
                                .iter()
                                .filter(|t| t.is_bus_track)
                                .map(|t| t.name.clone())
                                .collect();
                            let folders: Vec<(u64, String)> = session
                                .project
                                .tracks
                                .iter()
                                .filter(|t| t.is_folder_track)
                                .map(|t| (t.id, t.name.clone()))
                                .collect();
                            let tracks_snapshot = session.project.tracks.clone();
                            for (idx, track) in tracks_snapshot.iter().enumerate() {
                                if track
                                    .parent_folder_id
                                    .is_some_and(|fid| meters.collapsed_folders.contains(&fid))
                                {
                                    continue;
                                }
                                let t_col = theme::track_color(track, idx);
                                let selected = *selected_track_id == Some(track.id);
                                let peaks =
                                    meters.track_peaks.get(idx).copied().unwrap_or((0.0, 0.0));
                                let silenced = track.muted || (any_solo && !track.soloed);
                                let folder_collapsed = track
                                    .is_folder_track
                                    .then(|| meters.collapsed_folders.contains(&track.id));
                                let child_count = if track.is_folder_track {
                                    tracks_snapshot
                                        .iter()
                                        .filter(|c| c.parent_folder_id == Some(track.id))
                                        .count()
                                } else {
                                    0
                                };
                                if let Some(a) = mixer_strip::draw_channel_strip(
                                    ui,
                                    session,
                                    track,
                                    mixer_strip::ChannelStripCtx {
                                        return_tracks: &return_tracks,
                                        bus_names: &bus_names,
                                        folders: &folders,
                                        folder_collapsed,
                                        child_count,
                                        color: t_col,
                                        selected,
                                        silenced,
                                        peaks,
                                        height: strip_h,
                                        midi_learn_target: meters.midi_learn_target,
                                    },
                                ) {
                                    action = Some(a);
                                }
                            }

                            // Trailing + Track template menu
                            egui::Frame::none()
                                .fill(pal.surface)
                                .stroke(Stroke::new(1.0_f32, pal.border))
                                .rounding(Rounding::same(8.0))
                                .inner_margin(egui::Margin::symmetric(8.0, 12.0))
                                .show(ui, |ui| {
                                    ui.set_width(96.0);
                                    ui.set_min_height(strip_h - 32.0);
                                    ui.vertical_centered(|ui| {
                                        ui.add_space((strip_h * 0.35).max(16.0));
                                        ui.menu_button(RichText::new("+ Track v").strong(), |ui| {
                                            for tpl in catalog::QUICK_TRACK_TEMPLATES {
                                                if ui.button(tpl.label).clicked() {
                                                    action = Some(MixerAction::AddTrackTemplate {
                                                        name: tpl.default_name.to_string(),
                                                        instrument: tpl.instrument.to_string(),
                                                    });
                                                    ui.close_menu();
                                                }
                                            }
                                            ui.separator();
                                            ui.label(
                                                RichText::new("FX Returns")
                                                    .small()
                                                    .color(pal.text_muted),
                                            );
                                            for tpl in catalog::QUICK_RETURN_TEMPLATES {
                                                if ui.button(tpl.label).clicked() {
                                                    action = Some(MixerAction::AddReturnTrack {
                                                        name: tpl.default_name.to_string(),
                                                        effect_kind: tpl.instrument.to_string(),
                                                    });
                                                    ui.close_menu();
                                                }
                                            }
                                            ui.separator();
                                            ui.label(
                                                RichText::new("Sub-Buses")
                                                    .small()
                                                    .color(pal.text_muted),
                                            );
                                            for bus_name in ["Drum Bus", "Synth Bus", "Sub-Bus"] {
                                                if ui.button(bus_name).clicked() {
                                                    action = Some(MixerAction::AddBusTrack(
                                                        bus_name.to_string(),
                                                    ));
                                                    ui.close_menu();
                                                }
                                            }
                                            if ui.button("Folder Track").clicked() {
                                                action = Some(MixerAction::AddFolderTrack(
                                                    "Folder".to_string(),
                                                ));
                                                ui.close_menu();
                                            }
                                            ui.separator();
                                            ui.label(
                                                RichText::new("VCA Masters")
                                                    .small()
                                                    .color(pal.text_muted),
                                            );
                                            for g in 1u32..=2 {
                                                let vname = format!("VCA {g}");
                                                if ui.button(&vname).clicked() {
                                                    action = Some(MixerAction::AddVcaTrack {
                                                        name: vname,
                                                        group: g,
                                                    });
                                                    ui.close_menu();
                                                }
                                            }
                                        });
                                    });
                                });
                        });
                    });
            },
        );

        // Pinned Master strip on the right
        if let Some(a) = crate::mixer_master::draw_master_strip(
            ui,
            session,
            meters.master_peaks,
            meters.master_lufs,
            &meters.telemetry,
            meters.scope,
            strip_h,
        ) {
            action = Some(a);
        }
    });

    if show_routing {
        ui.add_space(4.0);
        if let Some(a) = crate::mixer_routing::draw_routing_matrix_drawer(
            ui,
            session,
            selected_track_id,
            meters.track_peaks,
        ) {
            action = Some(a);
        }
    }

    if show_analyzer {
        ui.add_space(4.0);
        crate::analyzer::draw_analyzer_dock(
            ui,
            meters.scope,
            &meters.telemetry,
            session.project.k_system_scale.as_deref(),
        );
    }

    action
}
