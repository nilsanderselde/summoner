// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Interactive Mixer Routing Matrix & Send/Sidechain Visual Patchbay drawer.

use crate::command::Command;
use crate::mixer::MixerAction;
use crate::session::Session;
use crate::session_graph;
use crate::theme;
use egui::{RichText, Rounding, Stroke, Ui};
use summoner_project::schema::{ProjectConfig, TrackConfig};

/// Count active bus assignments, aux sends, and sidechain/aux routes for the toolbar badge.
pub fn active_route_count(project: &ProjectConfig) -> usize {
    let bus_count = project
        .tracks
        .iter()
        .filter(|t| t.bus_target.is_some())
        .count();
    let send_count: usize = project
        .tracks
        .iter()
        .flat_map(|t| t.sends.iter())
        .filter(|s| s.amount > 0.001)
        .count();
    bus_count + send_count + project.sidechain_routes.len()
}

/// Render the toggleable interactive Bus, Send, and Sidechain/Aux Routing Matrix drawer.
pub fn draw_routing_matrix_drawer(
    ui: &mut Ui,
    session: &mut Session,
    selected_track_id: &mut Option<u64>,
    track_peaks: &[(f32, f32)],
) -> Option<MixerAction> {
    let pal = theme::palette(ui.ctx());
    let mut action = None;

    let tab_id = egui::Id::new("mixer_routing_tab");
    let mut tab = ui.data_mut(|d| d.get_temp::<u8>(tab_id)).unwrap_or(0);
    let prev_tab = tab;

    egui::Frame::none()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            // Header bar with tab selector, quick bus/return creation, and legend
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("ROUTING MATRIX & PATCHBAY")
                        .small()
                        .strong()
                        .color(pal.text_muted),
                );
                ui.separator();
                for (idx, label) in [(0u8, "All"), (1, "Bus & Sends"), (2, "Sidechain / Aux")] {
                    if ui.selectable_label(tab == idx, label).clicked() {
                        tab = idx;
                    }
                }
                ui.separator();
                if ui
                    .small_button("+ Sub-Bus")
                    .on_hover_text("Create a new sub-bus track")
                    .clicked()
                {
                    action = Some(MixerAction::AddBusTrack("Sub-Bus".to_string()));
                }
                if ui
                    .small_button("+ FX Return")
                    .on_hover_text("Create a new stereo FX return track (Reverb)")
                    .clicked()
                {
                    action = Some(MixerAction::AddReturnTrack {
                        name: "FX Return".to_string(),
                        effect_kind: "ReverbNode".to_string(),
                    });
                }
                ui.separator();
                ui.label(
                    RichText::new("● Bus  •  Pre/Post  •  SC GR  •  Aux  •  ⊘ Cycle blocked")
                        .small()
                        .color(pal.text_muted),
                );
            });

            if tab != prev_tab {
                ui.data_mut(|d| d.insert_temp(tab_id, tab));
            }

            ui.add_space(4.0);

            let routable: Vec<(usize, TrackConfig)> = session
                .project
                .tracks
                .iter()
                .enumerate()
                .filter(|(_, t)| !t.is_vca && !t.is_folder_track)
                .map(|(i, t)| (i, t.clone()))
                .collect();
            let buses: Vec<TrackConfig> = session
                .project
                .tracks
                .iter()
                .filter(|t| t.is_bus_track)
                .cloned()
                .collect();
            let returns: Vec<TrackConfig> = session
                .project
                .tracks
                .iter()
                .filter(|t| t.is_return_track)
                .cloned()
                .collect();

            egui::ScrollArea::both()
                .id_source("mixer_routing_matrix_scroll")
                .max_height(182.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    if tab == 0 || tab == 1 {
                        if let Some(a) = draw_bus_and_send_grid(
                            ui,
                            session,
                            selected_track_id,
                            &routable,
                            &buses,
                            &returns,
                            &pal,
                        ) {
                            action = Some(a);
                        }
                    }

                    if tab == 0 {
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(4.0);
                    }

                    if tab == 0 || tab == 2 {
                        draw_sidechain_patchbay(ui, session, &routable, track_peaks, &pal);
                    }
                });
        });

    action
}

fn short_name(name: &str, max_chars: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= max_chars {
        name.to_string()
    } else {
        let mut s: String = chars
            .into_iter()
            .take(max_chars.saturating_sub(1))
            .collect();
        s.push('…');
        s
    }
}

fn draw_bus_and_send_grid(
    ui: &mut Ui,
    session: &mut Session,
    selected_track_id: &mut Option<u64>,
    routable: &[(usize, TrackConfig)],
    buses: &[TrackConfig],
    returns: &[TrackConfig],
    pal: &theme::Palette,
) -> Option<MixerAction> {
    let mut action = None;
    ui.label(
        RichText::new("BUS OUTPUTS & AUX SENDS")
            .small()
            .strong()
            .color(pal.text_muted),
    );
    egui::Grid::new("mixer_bus_send_matrix")
        .striped(true)
        .spacing([6.0, 3.0])
        .show(ui, |ui| {
            ui.label(
                RichText::new("Source")
                    .small()
                    .strong()
                    .color(pal.text_muted),
            );
            ui.label(RichText::new("Master").small().strong().color(pal.accent));
            for bus in buses {
                ui.label(
                    RichText::new(short_name(&bus.name, 10))
                        .small()
                        .strong()
                        .color(pal.play_green),
                )
                .on_hover_text(format!("Sub-Bus: {}", bus.name));
            }
            for ret in returns {
                ui.label(
                    RichText::new(short_name(&ret.name, 10))
                        .small()
                        .strong()
                        .color(pal.solo_cyan),
                )
                .on_hover_text(format!("FX Return: {}", ret.name));
            }
            ui.end_row();

            for (row_idx, track) in routable {
                let col = theme::track_color(track, *row_idx);
                let is_sel = *selected_track_id == Some(track.id);
                let name_resp = ui
                    .selectable_label(
                        is_sel,
                        RichText::new(short_name(&track.name, 14))
                            .small()
                            .color(if is_sel { pal.text } else { col }),
                    )
                    .on_hover_text(format!("Select track: {}", track.name));
                if name_resp.clicked() {
                    *selected_track_id = Some(track.id);
                    action = Some(MixerAction::SelectTrack(track.id));
                }

                // Master & sub-bus target cells
                if track.is_bus_track || track.is_return_track {
                    ui.label(RichText::new("● M").small().color(pal.accent));
                    for _ in buses {
                        ui.label(RichText::new("—").small().color(pal.text_muted));
                    }
                } else {
                    let to_master = track.bus_target.is_none();
                    let m_btn = egui::Button::new(
                        RichText::new(if to_master { "●" } else { "○" })
                            .small()
                            .color(if to_master {
                                pal.on_accent
                            } else {
                                pal.text_muted
                            }),
                    )
                    .fill(if to_master { pal.accent } else { pal.card })
                    .min_size(egui::vec2(28.0, 18.0));
                    if ui
                        .add(m_btn)
                        .on_hover_text(format!("Route {} directly to Master", track.name))
                        .clicked()
                    {
                        session.apply(Command::SetTrackBusTarget {
                            track_id: track.id,
                            bus_target: None,
                        });
                    }

                    for bus in buses {
                        let active = track.bus_target.as_deref() == Some(bus.name.as_str());
                        if active {
                            let btn = egui::Button::new(
                                RichText::new("● BUS").small().strong().color(pal.on_accent),
                            )
                            .fill(pal.play_green)
                            .min_size(egui::vec2(48.0, 18.0));
                            if ui
                                .add(btn)
                                .on_hover_text(format!(
                                    "{} -> {} (click to return to Master)",
                                    track.name, bus.name
                                ))
                                .clicked()
                            {
                                session.apply(Command::SetTrackBusTarget {
                                    track_id: track.id,
                                    bus_target: None,
                                });
                            }
                        } else if session_graph::would_create_track_routing_cycle(
                            &session.project,
                            track.id,
                            bus.id,
                        ) {
                            let btn =
                                egui::Button::new(RichText::new("⊘").small().color(pal.text_muted))
                                    .fill(pal.panel)
                                    .min_size(egui::vec2(32.0, 18.0));
                            ui.add_enabled(false, btn)
                                .on_disabled_hover_text("Blocked: would create a routing cycle");
                        } else {
                            let btn =
                                egui::Button::new(RichText::new("○").small().color(pal.text_muted))
                                    .fill(pal.card)
                                    .min_size(egui::vec2(32.0, 18.0));
                            if ui
                                .add(btn)
                                .on_hover_text(format!("Route {} -> {}", track.name, bus.name))
                                .clicked()
                            {
                                session.apply(Command::SetTrackBusTarget {
                                    track_id: track.id,
                                    bus_target: Some(bus.name.clone()),
                                });
                            }
                        }
                    }
                }

                // Aux send cells to return tracks
                for ret in returns {
                    if track.is_return_track || track.id == ret.id {
                        ui.label(RichText::new("—").small().color(pal.text_muted));
                        continue;
                    }
                    let existing = track
                        .sends
                        .iter()
                        .find(|s| s.target_track_id == ret.id && s.amount > 0.001);
                    if let Some(send) = existing {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            let mut pct = send.amount * 100.0;
                            let drag = ui
                                .add(
                                    egui::DragValue::new(&mut pct)
                                        .range(0.0..=100.0)
                                        .speed(1.0)
                                        .suffix("%")
                                        .max_decimals(0),
                                )
                                .on_hover_text(format!(
                                    "Send level {} -> {} (right-click clears)",
                                    track.name, ret.name
                                ));
                            if drag.secondary_clicked() {
                                session.apply(Command::SetTrackSend {
                                    source_track_id: track.id,
                                    target_return_id: ret.id,
                                    amount: 0.0,
                                });
                            } else if drag.changed() {
                                session.apply(Command::SetTrackSend {
                                    source_track_id: track.id,
                                    target_return_id: ret.id,
                                    amount: pct / 100.0,
                                });
                            }
                            let pre_btn = egui::Button::new(
                                RichText::new(if send.is_pre_fader { "Pre" } else { "Post" })
                                    .small()
                                    .color(if send.is_pre_fader {
                                        pal.on_accent
                                    } else {
                                        pal.text_muted
                                    }),
                            )
                            .fill(if send.is_pre_fader {
                                pal.accent
                            } else {
                                pal.card
                            })
                            .min_size(egui::vec2(28.0, 16.0));
                            if ui
                                .add(pre_btn)
                                .on_hover_text("Toggle Pre/Post-fader send tap")
                                .clicked()
                            {
                                session.apply(Command::ToggleTrackSendPreFader {
                                    source_track_id: track.id,
                                    target_return_id: ret.id,
                                });
                            }
                            let mute_btn = egui::Button::new(RichText::new("M").small().color(
                                if send.muted {
                                    pal.on_accent
                                } else {
                                    pal.text_muted
                                },
                            ))
                            .fill(if send.muted { pal.mute_amber } else { pal.card })
                            .min_size(egui::vec2(18.0, 16.0));
                            if ui
                                .add(mute_btn)
                                .on_hover_text("Mute/unmute this aux send")
                                .clicked()
                            {
                                session.apply(Command::ToggleTrackSendMute {
                                    source_track_id: track.id,
                                    target_return_id: ret.id,
                                });
                            }
                        });
                    } else if session_graph::would_create_track_routing_cycle(
                        &session.project,
                        track.id,
                        ret.id,
                    ) {
                        let btn =
                            egui::Button::new(RichText::new("⊘").small().color(pal.text_muted))
                                .fill(pal.panel)
                                .min_size(egui::vec2(32.0, 18.0));
                        ui.add_enabled(false, btn)
                            .on_disabled_hover_text("Blocked: would create a routing cycle");
                    } else {
                        let btn =
                            egui::Button::new(RichText::new("·").small().color(pal.text_muted))
                                .fill(pal.card)
                                .min_size(egui::vec2(32.0, 18.0));
                        if ui
                            .add(btn)
                            .on_hover_text(format!(
                                "Add 35% aux send {} -> {}",
                                track.name, ret.name
                            ))
                            .clicked()
                        {
                            session.apply(Command::SetTrackSend {
                                source_track_id: track.id,
                                target_return_id: ret.id,
                                amount: 0.35,
                            });
                        }
                    }
                }
                ui.end_row();
            }
        });
    action
}

fn draw_sidechain_patchbay(
    ui: &mut Ui,
    session: &mut Session,
    routable: &[(usize, TrackConfig)],
    track_peaks: &[(f32, f32)],
    pal: &theme::Palette,
) {
    ui.label(
        RichText::new("SIDECHAIN & AUX PATCHBAY (SOURCE → DESTINATION)")
            .small()
            .strong()
            .color(pal.text_muted),
    );
    let routes = session.project.sidechain_routes.clone();
    egui::Grid::new("mixer_sidechain_matrix")
        .striped(true)
        .spacing([4.0, 3.0])
        .show(ui, |ui| {
            ui.label(RichText::new("Src \\ Dst").small().color(pal.text_muted));
            for (di, dst) in routable {
                let dcol = theme::track_color(dst, *di);
                ui.label(RichText::new(short_name(&dst.name, 8)).small().color(dcol))
                    .on_hover_text(format!("Destination: {}", dst.name));
            }
            ui.end_row();

            for (src_idx, src) in routable {
                let scol = theme::track_color(src, *src_idx);
                ui.label(RichText::new(short_name(&src.name, 12)).small().color(scol))
                    .on_hover_text(format!("Key source: {}", src.name));
                let peak = track_peaks
                    .get(*src_idx)
                    .map(|(l, r)| l.max(*r))
                    .unwrap_or(0.0);

                for (_, dst) in routable {
                    if src.id == dst.id {
                        ui.label(RichText::new("—").small().color(pal.text_muted));
                        continue;
                    }
                    if let Some(route) = routes
                        .iter()
                        .find(|r| r.source_track_id == src.id && r.dest_track_id == dst.id)
                    {
                        let gr_db = session_graph::estimate_sidechain_gr_db(
                            peak,
                            route.threshold_db,
                            route.ratio,
                        );
                        let label = if route.route_to_aux_input {
                            "AUX".to_string()
                        } else if gr_db < -0.2 {
                            format!("{gr_db:.0}dB")
                        } else {
                            "SC".to_string()
                        };
                        let fill = if route.route_to_aux_input {
                            pal.solo_cyan
                        } else if gr_db < -1.0 {
                            pal.mute_amber
                        } else {
                            pal.accent
                        };
                        let btn = egui::Button::new(
                            RichText::new(label).small().strong().color(pal.on_accent),
                        )
                        .fill(fill)
                        .min_size(egui::vec2(42.0, 18.0));
                        let resp = ui.add(btn).on_hover_text(format!(
                            "{} → {} (est GR {:.1} dB) • click to disconnect",
                            src.name, dst.name, gr_db
                        ));
                        // Miniature live GR fill bar along the bottom edge of the active cell
                        if !route.route_to_aux_input {
                            let frac = (-gr_db / 24.0).clamp(0.0, 1.0);
                            if frac > 0.01 {
                                let rect = resp.rect;
                                let bar = egui::Rect::from_min_max(
                                    egui::pos2(rect.left() + 2.0, rect.bottom() - 3.0),
                                    egui::pos2(
                                        rect.left() + 2.0 + (rect.width() - 4.0) * frac,
                                        rect.bottom() - 1.0,
                                    ),
                                );
                                ui.painter().rect_filled(bar, 1.0, pal.meter_red);
                            }
                        }
                        if resp.clicked() {
                            session.apply(Command::SetTrackSidechain {
                                dest_track_id: dst.id,
                                source_track_id: None,
                                threshold_db: route.threshold_db,
                                ratio: route.ratio,
                                release_ms: route.release_ms,
                                route_to_aux_input: route.route_to_aux_input,
                            });
                        }
                    } else if session_graph::would_create_track_routing_cycle(
                        &session.project,
                        src.id,
                        dst.id,
                    ) {
                        let btn =
                            egui::Button::new(RichText::new("⊘").small().color(pal.text_muted))
                                .fill(pal.panel)
                                .min_size(egui::vec2(42.0, 18.0));
                        ui.add_enabled(false, btn)
                            .on_disabled_hover_text("Blocked: would create a feedback cycle");
                    } else {
                        let btn =
                            egui::Button::new(RichText::new("·").small().color(pal.text_muted))
                                .fill(pal.card)
                                .min_size(egui::vec2(42.0, 18.0));
                        if ui
                            .add(btn)
                            .on_hover_text(format!(
                                "Patch sidechain key {} → {}",
                                src.name, dst.name
                            ))
                            .clicked()
                        {
                            session.apply(Command::SetTrackSidechain {
                                dest_track_id: dst.id,
                                source_track_id: Some(src.id),
                                threshold_db: -18.0,
                                ratio: 4.0,
                                release_ms: 120.0,
                                route_to_aux_input: false,
                            });
                        }
                    }
                }
                ui.end_row();
            }
        });

    if !routes.is_empty() {
        ui.add_space(4.0);
        for route in &routes {
            let src_pair = session
                .project
                .tracks
                .iter()
                .enumerate()
                .find(|(_, t)| t.id == route.source_track_id)
                .map(|(i, t)| (i, t.name.clone()));
            let dst_pair = session
                .project
                .tracks
                .iter()
                .find(|t| t.id == route.dest_track_id)
                .map(|t| (t.name.clone(), t.sidechain_audition));
            let (Some((src_idx, src_name)), Some((dst_name, auditioning))) = (src_pair, dst_pair)
            else {
                continue;
            };
            let peak = track_peaks
                .get(src_idx)
                .map(|(l, r)| l.max(*r))
                .unwrap_or(0.0);
            let gr_db =
                session_graph::estimate_sidechain_gr_db(peak, route.threshold_db, route.ratio);

            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} → {}",
                        short_name(&src_name, 12),
                        short_name(&dst_name, 12)
                    ))
                    .small()
                    .strong()
                    .color(pal.text),
                );
                // Live estimated GR meter bar
                let (bar_rect, _) =
                    ui.allocate_exact_size(egui::vec2(48.0, 8.0), egui::Sense::hover());
                ui.painter().rect_filled(bar_rect, 2.0, pal.panel);
                let frac = (-gr_db / 24.0).clamp(0.0, 1.0);
                if frac > 0.01 {
                    let fill_rect = egui::Rect::from_min_max(
                        bar_rect.min,
                        egui::pos2(bar_rect.left() + bar_rect.width() * frac, bar_rect.bottom()),
                    );
                    let bar_col = if gr_db < -6.0 {
                        pal.meter_red
                    } else {
                        pal.mute_amber
                    };
                    ui.painter().rect_filled(fill_rect, 2.0, bar_col);
                }
                ui.label(
                    RichText::new(format!("{gr_db:+.1} dB"))
                        .small()
                        .monospace()
                        .color(if gr_db < -0.5 {
                            pal.mute_amber
                        } else {
                            pal.text_muted
                        }),
                );

                let mut thr = route.threshold_db;
                if ui
                    .add(
                        egui::DragValue::new(&mut thr)
                            .range(-60.0..=0.0)
                            .speed(0.5)
                            .prefix("Thr ")
                            .suffix(" dB")
                            .max_decimals(1),
                    )
                    .changed()
                {
                    session.apply(Command::SetTrackSidechain {
                        dest_track_id: route.dest_track_id,
                        source_track_id: Some(route.source_track_id),
                        threshold_db: thr,
                        ratio: route.ratio,
                        release_ms: route.release_ms,
                        route_to_aux_input: route.route_to_aux_input,
                    });
                }

                let mut ratio = route.ratio;
                if ui
                    .add(
                        egui::DragValue::new(&mut ratio)
                            .range(1.0..=20.0)
                            .speed(0.2)
                            .suffix(":1")
                            .max_decimals(1),
                    )
                    .changed()
                {
                    session.apply(Command::SetTrackSidechain {
                        dest_track_id: route.dest_track_id,
                        source_track_id: Some(route.source_track_id),
                        threshold_db: route.threshold_db,
                        ratio,
                        release_ms: route.release_ms,
                        route_to_aux_input: route.route_to_aux_input,
                    });
                }

                let mut rel = route.release_ms;
                if ui
                    .add(
                        egui::DragValue::new(&mut rel)
                            .range(10.0..=1000.0)
                            .speed(2.0)
                            .prefix("Rel ")
                            .suffix(" ms")
                            .max_decimals(0),
                    )
                    .changed()
                {
                    session.apply(Command::SetTrackSidechain {
                        dest_track_id: route.dest_track_id,
                        source_track_id: Some(route.source_track_id),
                        threshold_db: route.threshold_db,
                        ratio: route.ratio,
                        release_ms: rel,
                        route_to_aux_input: route.route_to_aux_input,
                    });
                }

                let mut aux = route.route_to_aux_input;
                if ui
                    .toggle_value(&mut aux, "Aux")
                    .on_hover_text("Route key directly to Aux input (e.g. Vocoder carrier)")
                    .changed()
                {
                    session.apply(Command::SetTrackSidechain {
                        dest_track_id: route.dest_track_id,
                        source_track_id: Some(route.source_track_id),
                        threshold_db: route.threshold_db,
                        ratio: route.ratio,
                        release_ms: route.release_ms,
                        route_to_aux_input: aux,
                    });
                }

                let mut aud = auditioning;
                if ui
                    .toggle_value(&mut aud, "Aud")
                    .on_hover_text("Audition the sidechain key signal")
                    .changed()
                {
                    session.apply(Command::ToggleTrackSidechainAudition {
                        track_id: route.dest_track_id,
                    });
                }

                if ui
                    .small_button("×")
                    .on_hover_text("Disconnect sidechain route")
                    .clicked()
                {
                    session.apply(Command::SetTrackSidechain {
                        dest_track_id: route.dest_track_id,
                        source_track_id: None,
                        threshold_db: route.threshold_db,
                        ratio: route.ratio,
                        release_ms: route.release_ms,
                        route_to_aux_input: route.route_to_aux_input,
                    });
                }
            });
        }
    }
}
