// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Visual modular patch-cable DAG editor (`TrackConfig::connections`) and `.summondevice`
//! package import/export controls for the Devices view.

use crate::command::{Command, DeviceTarget};
use crate::session::Session;
use crate::session_graph::{
    export_target_to_summondevice_bytes, import_summondevice_bytes, parse_endpoint,
};
use crate::theme;
use egui::{Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui};

fn pending_jack_id(track_id: u64) -> egui::Id {
    egui::Id::new(("node_graph_pending_src", track_id))
}

fn pkg_status_id() -> egui::Id {
    egui::Id::new("summondevice_pkg_status")
}

/// Render the `"Package v"` `.summondevice` import/export dropdown in the Devices toolbar.
pub fn show_package_menu(ui: &mut Ui, session: &mut Session, target: DeviceTarget) {
    ui.menu_button(RichText::new("Package v").small(), |ui| {
        if ui
            .button("Export .summondevice...")
            .on_hover_text(
                "Pack this rack & DAG cables into a BLAKE3-verified .summondevice bundle",
            )
            .clicked()
        {
            let default_slug = match target {
                DeviceTarget::Track(tid) => session
                    .project
                    .tracks
                    .iter()
                    .find(|t| t.id == tid)
                    .map(|t| t.name.clone())
                    .unwrap_or_else(|| "track_rack".to_string()),
                DeviceTarget::Master => "master_rack".to_string(),
            };
            let def_file = format!(
                "{}.summondevice",
                default_slug
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                    .collect::<String>()
            );
            if let Some(path) = crate::file_dialog::save_summondevice(&def_file) {
                match export_target_to_summondevice_bytes(
                    &session.project,
                    target,
                    &default_slug,
                    "Summoner User",
                )
                .and_then(|b| std::fs::write(&path, b).map_err(|e| e.to_string()))
                {
                    Ok(()) => ui.data_mut(|d| {
                        d.insert_temp(pkg_status_id(), format!("Exported {}", path.display()))
                    }),
                    Err(e) => ui
                        .data_mut(|d| d.insert_temp(pkg_status_id(), format!("Export error: {e}"))),
                }
            }
            ui.close_menu();
        }
        if ui
            .button("Import .summondevice...")
            .on_hover_text("Verify BLAKE3 checksum & sandbox, then append package to this chain")
            .clicked()
        {
            if let Some(path) = crate::file_dialog::open_summondevice() {
                match std::fs::read(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|b| import_summondevice_bytes(&b))
                {
                    Ok((name, nodes, conns)) => {
                        session.apply(Command::ImportDevicePackage {
                            target,
                            nodes,
                            connections: conns,
                        });
                        ui.data_mut(|d| {
                            d.insert_temp(pkg_status_id(), format!("Imported '{name}'"))
                        });
                    }
                    Err(e) => ui
                        .data_mut(|d| d.insert_temp(pkg_status_id(), format!("Import error: {e}"))),
                }
            }
            ui.close_menu();
        }
        if let Some(msg) = ui.data(|d| d.get_temp::<String>(pkg_status_id())) {
            ui.separator();
            ui.label(RichText::new(msg).small().weak());
        }
    });
}

/// Render the interactive modular patch-cable DAG editor for `track_id`.
pub fn show_patch_graph(ui: &mut Ui, session: &mut Session, track_id: u64, pal: &theme::Palette) {
    let Some((nodes, connections)) = session
        .project
        .tracks
        .iter()
        .find(|t| t.id == track_id)
        .map(|t| (t.nodes.clone(), t.connections.clone()))
    else {
        return;
    };
    if nodes.is_empty() {
        return;
    }

    let is_dag = !connections.is_empty();
    let mut pending_src: Option<(usize, usize)> =
        ui.data(|d| d.get_temp(pending_jack_id(track_id)));
    let mut add_conn: Option<(usize, usize, usize, usize)> = None;
    let mut rm_conn: Option<usize> = None;

    egui::Frame::none()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let mode_lbl = if is_dag {
                    format!(
                        "DAG Modular ({} cable{})",
                        connections.len(),
                        if connections.len() == 1 { "" } else { "s" }
                    )
                } else {
                    "Auto-Serial".to_string()
                };
                ui.label(RichText::new(mode_lbl).small().strong().color(if is_dag {
                    pal.solo_cyan
                } else {
                    pal.text_muted
                }));
                if ui
                    .small_button("Serial")
                    .on_hover_text("Create explicit serial cables n0 -> n1 -> ...")
                    .clicked()
                {
                    session.apply(Command::ApplyTrackGraphPreset {
                        track_id,
                        parallel: false,
                    });
                }
                if ui
                    .small_button("Parallel Split")
                    .on_hover_text(
                        "Split n0 output in parallel to n1 & n2 (merging into n3 if present)",
                    )
                    .clicked()
                {
                    session.apply(Command::ApplyTrackGraphPreset {
                        track_id,
                        parallel: true,
                    });
                }
                if is_dag
                    && ui
                        .small_button("Clear (Auto-Serial)")
                        .on_hover_text("Clear explicit DAG cables and revert to linear rack order")
                        .clicked()
                {
                    session.apply(Command::SetTrackConnections {
                        track_id,
                        connections: Vec::new(),
                    });
                    pending_src = None;
                }
                let hint = match pending_src {
                    Some((fn_idx, fp)) => format!(
                        "Patching from n{fn_idx}:{fp} — click an IN jack (left side) or Esc"
                    ),
                    None => "Click OUT jack (right) then IN jack (left) to patch".to_string(),
                };
                ui.label(RichText::new(hint).small().color(pal.text_muted));
            });

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                pending_src = None;
            }

            ui.add_space(4.0);
            let node_w = 136.0_f32;
            let node_h = 54.0_f32;
            let col_gap = 46.0_f32;
            let row_gap = 18.0_f32;

            // Simple parallel layout: if DAG fans out across n1 and n2, stagger them vertically.
            let parallel_fan = connections
                .iter()
                .filter(|c| c.from.starts_with("n0:"))
                .count()
                >= 2;
            let mut positions: Vec<(usize, usize)> = Vec::with_capacity(nodes.len());
            for i in 0..nodes.len() {
                if parallel_fan && i == 1 {
                    positions.push((1, 0));
                } else if parallel_fan && i == 2 {
                    positions.push((1, 1));
                } else if parallel_fan && i >= 3 {
                    positions.push((i - 1, 0));
                } else {
                    positions.push((i, 0));
                }
            }
            let max_col = positions.iter().map(|&(c, _)| c).max().unwrap_or(0);
            let max_row = positions.iter().map(|&(_, r)| r).max().unwrap_or(0);
            let canvas_w =
                ((max_col + 1) as f32 * (node_w + col_gap) + 24.0).max(ui.available_width());
            let canvas_h = (max_row + 1) as f32 * (node_h + row_gap) + 20.0;

            egui::ScrollArea::horizontal()
                .id_source(("patch_graph_scroll", track_id))
                .show(ui, |ui| {
                    let (canvas_rect, _) =
                        ui.allocate_exact_size(egui::vec2(canvas_w, canvas_h), Sense::hover());
                    let painter = ui.painter_at(canvas_rect);

                    // Subtle dot grid backdrop
                    let grid_col = Color32::from_rgba_unmultiplied(
                        pal.text_muted.r(),
                        pal.text_muted.g(),
                        pal.text_muted.b(),
                        32,
                    );
                    let mut gx = canvas_rect.left() + 16.0;
                    while gx < canvas_rect.right() {
                        let mut gy = canvas_rect.top() + 12.0;
                        while gy < canvas_rect.bottom() {
                            painter.circle_filled(Pos2::new(gx, gy), 1.0, grid_col);
                            gy += 20.0;
                        }
                        gx += 20.0;
                    }

                    let mut node_rects: Vec<Rect> = Vec::with_capacity(nodes.len());
                    for &(col, row) in &positions {
                        let x = canvas_rect.left() + 14.0 + col as f32 * (node_w + col_gap);
                        let y = canvas_rect.top() + 10.0 + row as f32 * (node_h + row_gap);
                        node_rects.push(Rect::from_min_size(
                            Pos2::new(x, y),
                            egui::vec2(node_w, node_h),
                        ));
                    }

                    let in_jack_pos = |ni: usize, port: usize| -> Pos2 {
                        let r = node_rects[ni];
                        let y = r.top() + 20.0 + port as f32 * 18.0;
                        Pos2::new(r.left(), y)
                    };
                    let out_jack_pos = |ni: usize, port: usize| -> Pos2 {
                        let r = node_rects[ni];
                        let y = r.top() + 20.0 + port as f32 * 18.0;
                        Pos2::new(r.right(), y)
                    };

                    // Draw cables (explicit DAG or implicit auto-serial guides)
                    if is_dag {
                        for conn in &connections {
                            if let (Some((fn_idx, fp)), Some((tn_idx, tp))) =
                                (parse_endpoint(&conn.from), parse_endpoint(&conn.to))
                            {
                                if fn_idx < node_rects.len() && tn_idx < node_rects.len() {
                                    let p0 = out_jack_pos(fn_idx, fp.min(1));
                                    let p3 = in_jack_pos(tn_idx, tp.min(1));
                                    let dx = ((p3.x - p0.x).abs() * 0.45).max(32.0);
                                    let curve = egui::epaint::CubicBezierShape::from_points_stroke(
                                        [
                                            p0,
                                            Pos2::new(p0.x + dx, p0.y),
                                            Pos2::new(p3.x - dx, p3.y),
                                            p3,
                                        ],
                                        false,
                                        Color32::TRANSPARENT,
                                        Stroke::new(2.2_f32, pal.solo_cyan),
                                    );
                                    painter.add(curve);
                                }
                            }
                        }
                    } else {
                        for i in 0..nodes.len().saturating_sub(1) {
                            let p0 = out_jack_pos(i, 0);
                            let p3 = in_jack_pos(i + 1, 0);
                            painter.line_segment([p0, p3], Stroke::new(1.5_f32, pal.border));
                        }
                    }

                    // Draw node boxes and interactive jacks
                    for (ni, node) in nodes.iter().enumerate() {
                        let r = node_rects[ni];
                        painter.rect_filled(r, Rounding::same(5.0), pal.card);
                        painter.rect_stroke(
                            r,
                            Rounding::same(5.0),
                            Stroke::new(1.0_f32, pal.border),
                        );
                        painter.text(
                            Pos2::new(r.left() + 10.0, r.top() + 9.0),
                            egui::Align2::LEFT_TOP,
                            format!("n{ni}"),
                            egui::FontId::monospace(9.5),
                            pal.text_muted,
                        );
                        let short_name: String = if node.kind.chars().count() > 16 {
                            format!("{}…", node.kind.chars().take(15).collect::<String>())
                        } else {
                            node.kind.clone()
                        };
                        painter.text(
                            r.center() + egui::vec2(0.0, 5.0),
                            egui::Align2::CENTER_CENTER,
                            short_name,
                            egui::FontId::proportional(11.0),
                            pal.text,
                        );

                        for port in 0..2usize {
                            // Input jack (left)
                            let ip = in_jack_pos(ni, port);
                            let i_rect = Rect::from_center_size(ip, egui::vec2(14.0, 14.0));
                            let i_resp = ui
                                .interact(
                                    i_rect,
                                    ui.id().with(("pg_in", track_id, ni, port)),
                                    Sense::click(),
                                )
                                .on_hover_text(format!("IN n{ni}:{port}"));
                            let i_col = if pending_src.is_some() {
                                pal.play_green
                            } else {
                                pal.border
                            };
                            painter.circle_filled(ip, 4.5, i_col);
                            if i_resp.clicked() {
                                if let Some((fn_idx, fp)) = pending_src.take() {
                                    add_conn = Some((fn_idx, fp, ni, port));
                                }
                            }

                            // Output jack (right)
                            let op = out_jack_pos(ni, port);
                            let o_rect = Rect::from_center_size(op, egui::vec2(14.0, 14.0));
                            let o_resp = ui
                                .interact(
                                    o_rect,
                                    ui.id().with(("pg_out", track_id, ni, port)),
                                    Sense::click(),
                                )
                                .on_hover_text(format!("OUT n{ni}:{port}"));
                            let is_active = pending_src == Some((ni, port));
                            painter.circle_filled(
                                op,
                                if is_active { 5.5 } else { 4.5 },
                                if is_active {
                                    pal.mute_amber
                                } else {
                                    pal.accent
                                },
                            );
                            if o_resp.clicked() {
                                pending_src = if is_active { None } else { Some((ni, port)) };
                            }
                        }
                    }
                });

            if !connections.is_empty() {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Cables:").small().color(pal.text_muted));
                    for (ci, conn) in connections.iter().enumerate() {
                        if ui
                            .small_button(format!("{} -> {} ×", conn.from, conn.to))
                            .on_hover_text("Remove patch cable")
                            .clicked()
                        {
                            rm_conn = Some(ci);
                        }
                    }
                });
            }
        });

    ui.data_mut(|d| {
        if let Some(src) = pending_src {
            d.insert_temp(pending_jack_id(track_id), src);
        } else {
            d.remove::<(usize, usize)>(pending_jack_id(track_id));
        }
    });

    if let Some((fn_idx, fp, tn_idx, tp)) = add_conn {
        session.apply(Command::AddTrackConnection {
            track_id,
            from_node: fn_idx,
            from_port: fp,
            to_node: tn_idx,
            to_port: tp,
        });
    }
    if let Some(ci) = rm_conn {
        session.apply(Command::RemoveTrackConnection {
            track_id,
            conn_idx: ci,
        });
    }
}
