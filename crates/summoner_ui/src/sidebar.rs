// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Shared left track list sidebar with live mini peak bars, reorder, and templates.

use crate::catalog;
use crate::command::Command;
use crate::session::Session;
use crate::theme;
use egui::{Color32, RichText, Rounding, Sense, Stroke, Ui};

/// Actions emitted by the track sidebar footer menu.
pub enum SidebarAction {
    AddTrackTemplate { name: String, instrument: String },
    AddReturnTrack { name: String, effect_kind: String },
    AddFolderTrack(String),
    ToggleFolderCollapse(u64),
    OpenMasterDevices,
    EnsureSelection,
}

/// Ephemeral UI state borrowed by the track sidebar.
pub struct SidebarState<'a> {
    pub selected_track_id: &'a mut Option<u64>,
    pub selected_clip_idx: &'a mut usize,
    pub device_target_master: &'a mut bool,
    pub renaming_track_id: &'a mut Option<u64>,
    pub rename_buf: &'a mut String,
    pub track_filter: &'a mut String,
    pub track_peaks: &'a [(f32, f32)],
    pub collapsed_folders: &'a std::collections::HashSet<u64>,
}

/// Render the left track sidebar.
pub fn show(ui: &mut Ui, session: &mut Session, state: SidebarState<'_>) -> Option<SidebarAction> {
    let pal = theme::palette(ui.ctx());
    let mut action = None;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("TRACKS")
                .small()
                .strong()
                .color(pal.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let m_btn = egui::Button::new(RichText::new("Master").small().color(
                if *state.device_target_master {
                    pal.on_accent
                } else {
                    pal.text_muted
                },
            ))
            .fill(if *state.device_target_master {
                pal.accent
            } else {
                pal.surface
            });
            if ui
                .add(m_btn)
                .on_hover_text("Open Master Chain in Devices")
                .clicked()
            {
                action = Some(SidebarAction::OpenMasterDevices);
            }
        });
    });
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(state.track_filter)
                .hint_text("Filter tracks...")
                .desired_width(ui.available_width() - 22.0),
        );
        if !state.track_filter.is_empty() && ui.small_button("×").clicked() {
            state.track_filter.clear();
        }
    });
    ui.add_space(4.0);

    let filter_q = state.track_filter.trim().to_ascii_lowercase();
    let tracks = session.project.tracks.clone();
    let total = tracks.len();
    egui::ScrollArea::vertical()
        .id_source("sidebar_tracks")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (idx, track) in tracks.iter().enumerate() {
                if !filter_q.is_empty() && !track.name.to_ascii_lowercase().contains(&filter_q) {
                    continue;
                }
                if filter_q.is_empty()
                    && track
                        .parent_folder_id
                        .is_some_and(|fid| state.collapsed_folders.contains(&fid))
                {
                    continue;
                }
                let selected =
                    !*state.device_target_master && *state.selected_track_id == Some(track.id);
                let t_col = theme::track_color(track, idx);
                let frame_fill = if selected { pal.card } else { pal.panel };
                let frame_stroke = Stroke::new(
                    if selected { 1.5_f32 } else { 1.0_f32 },
                    if selected { t_col } else { pal.border },
                );
                let indent = if track.parent_folder_id.is_some() {
                    12.0
                } else {
                    0.0
                };
                ui.horizontal(|ui| {
                    if indent > 0.0 {
                        ui.add_space(indent);
                    }
                    egui::Frame::none()
                        .fill(frame_fill)
                        .stroke(frame_stroke)
                        .rounding(Rounding::same(6.0))
                        .inner_margin(egui::Margin::symmetric(6.0, 5.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if track.is_folder_track {
                                    let arrow = if state.collapsed_folders.contains(&track.id) {
                                        ">"
                                    } else {
                                        "v"
                                    };
                                    if ui
                                        .small_button(arrow)
                                        .on_hover_text("Collapse or expand folder children")
                                        .clicked()
                                    {
                                        action =
                                            Some(SidebarAction::ToggleFolderCollapse(track.id));
                                    }
                                }
                                let (sw, sw_resp) =
                                    ui.allocate_exact_size(egui::vec2(8.0, 20.0), Sense::click());
                                ui.painter().rect_filled(sw, Rounding::same(2.0), t_col);
                                if sw_resp
                                    .on_hover_text("Click to cycle track color")
                                    .clicked()
                                {
                                    session.apply(Command::CycleTrackColor { track_id: track.id });
                                }

                                if *state.renaming_track_id == Some(track.id) {
                                    let resp = ui.add(
                                        egui::TextEdit::singleline(state.rename_buf)
                                            .desired_width(96.0),
                                    );
                                    if resp.lost_focus() {
                                        let trimmed = state.rename_buf.trim().to_string();
                                        if !trimmed.is_empty() {
                                            session.apply(Command::RenameTrack {
                                                track_id: track.id,
                                                name: trimmed,
                                            });
                                        }
                                        *state.renaming_track_id = None;
                                    }
                                } else {
                                    let display_name = if track.is_frozen {
                                        format!("[F] {}", track.name)
                                    } else if track.is_folder_track {
                                        format!("{} [FLD]", track.name)
                                    } else if track.is_vca {
                                        format!(
                                            "{} [VCA{}]",
                                            track.name,
                                            track.vca_group.unwrap_or(1)
                                        )
                                    } else if track.is_bus_track {
                                        format!("{} [BUS]", track.name)
                                    } else if track.is_return_track {
                                        format!("{} [RET]", track.name)
                                    } else {
                                        track.name.clone()
                                    };
                                    let lbl = ui.add(
                                        egui::Label::new(
                                            RichText::new(display_name).strong().color(pal.text),
                                        )
                                        .truncate()
                                        .sense(Sense::click()),
                                    );
                                    let lbl = if !track.comments.trim().is_empty() {
                                        lbl.on_hover_text(&track.comments)
                                    } else {
                                        lbl
                                    };
                                    if lbl.double_clicked() {
                                        *state.renaming_track_id = Some(track.id);
                                        *state.rename_buf = track.name.clone();
                                    } else if lbl.clicked() {
                                        *state.selected_track_id = Some(track.id);
                                        *state.selected_clip_idx = 0;
                                        *state.device_target_master = false;
                                    }
                                }

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let s_btn = egui::Button::new(
                                            RichText::new("S").small().color(if track.soloed {
                                                pal.on_accent
                                            } else {
                                                pal.text_muted
                                            }),
                                        )
                                        .fill(if track.soloed {
                                            pal.solo_cyan
                                        } else {
                                            Color32::TRANSPARENT
                                        })
                                        .min_size(egui::vec2(20.0, 18.0));
                                        if ui.add(s_btn).clicked() {
                                            session.apply(Command::ToggleTrackSolo {
                                                track_id: track.id,
                                            });
                                        }

                                        let m_btn = egui::Button::new(
                                            RichText::new("M").small().color(if track.muted {
                                                pal.on_accent
                                            } else {
                                                pal.text_muted
                                            }),
                                        )
                                        .fill(if track.muted {
                                            pal.mute_amber
                                        } else {
                                            Color32::TRANSPARENT
                                        })
                                        .min_size(egui::vec2(20.0, 18.0));
                                        if ui.add(m_btn).clicked() {
                                            session.apply(Command::ToggleTrackMute {
                                                track_id: track.id,
                                            });
                                        }
                                    },
                                );
                            });

                            let peak = state
                                .track_peaks
                                .get(idx)
                                .map(|(l, r)| l.max(*r))
                                .unwrap_or(0.0)
                                .clamp(0.0, 1.0);
                            let (bar_rect, _) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width().max(40.0), 4.0),
                                Sense::hover(),
                            );
                            let p = ui.painter();
                            p.rect_filled(
                                bar_rect,
                                Rounding::same(2.0),
                                egui::Color32::from_rgb(8, 11, 15),
                            );
                            if peak > 0.005 {
                                let fill = egui::Rect::from_min_size(
                                    bar_rect.min,
                                    egui::vec2(bar_rect.width() * peak, bar_rect.height()),
                                );
                                let led_col = if peak > 0.90 {
                                    pal.meter_red
                                } else if peak > 0.70 {
                                    pal.meter_yellow
                                } else {
                                    t_col
                                };
                                p.rect_filled(
                                    fill.expand(0.6),
                                    Rounding::same(2.0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        led_col.r(),
                                        led_col.g(),
                                        led_col.b(),
                                        55,
                                    ),
                                );
                                p.rect_filled(fill, Rounding::same(2.0), led_col);
                            }
                        });
                });
                ui.add_space(4.0);
            }
        });

    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.menu_button("+ Track v", |ui| {
            for tpl in catalog::QUICK_TRACK_TEMPLATES {
                if ui.button(tpl.label).clicked() {
                    action = Some(SidebarAction::AddTrackTemplate {
                        name: tpl.default_name.to_string(),
                        instrument: tpl.instrument.to_string(),
                    });
                    ui.close_menu();
                }
            }
            ui.separator();
            for tpl in catalog::QUICK_RETURN_TEMPLATES {
                if ui.button(tpl.label).clicked() {
                    action = Some(SidebarAction::AddReturnTrack {
                        name: tpl.default_name.to_string(),
                        effect_kind: tpl.instrument.to_string(),
                    });
                    ui.close_menu();
                }
            }
            ui.separator();
            if ui.button("Folder Track").clicked() {
                action = Some(SidebarAction::AddFolderTrack("Folder".to_string()));
                ui.close_menu();
            }
        });
        if let Some(tid) = *state.selected_track_id {
            if let Some(idx) = session.project.tracks.iter().position(|t| t.id == tid) {
                if ui
                    .add_enabled(idx > 0, egui::Button::new("↑").small())
                    .on_hover_text("Move track up")
                    .clicked()
                {
                    session.apply(Command::MoveTrack {
                        from_idx: idx,
                        to_idx: idx - 1,
                    });
                }
                if ui
                    .add_enabled(idx + 1 < total, egui::Button::new("↓").small())
                    .on_hover_text("Move track down")
                    .clicked()
                {
                    session.apply(Command::MoveTrack {
                        from_idx: idx,
                        to_idx: idx + 1,
                    });
                }
            }
            if ui
                .button("Dup")
                .on_hover_text("Duplicate selected track")
                .clicked()
            {
                session.apply(Command::DuplicateTrack { track_id: tid });
            }
            if ui
                .add_enabled(total > 1, egui::Button::new("Del"))
                .clicked()
            {
                session.apply(Command::RemoveTrack { track_id: tid });
                action = Some(SidebarAction::EnsureSelection);
            }
        }
    });

    action
}
