// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Mixer view: horizontal console of channel strips plus pinned master strip.

use crate::command::Command;
use crate::session::Session;
use crate::theme;
use egui::{Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui};

/// Navigation actions emitted by the Mixer view.
pub enum MixerAction {
    SelectTrack(u64),
    OpenTrackDevices(u64),
    OpenMasterDevices,
    AddTrack,
}

/// Render the Mixer console inside the central panel.
pub fn show(
    ui: &mut Ui,
    session: &mut Session,
    selected_track_id: &mut Option<u64>,
    meter_peak: f32,
) -> Option<MixerAction> {
    let mut action = None;
    let strip_h = (ui.available_height() - 16.0).max(280.0);

    ui.horizontal_top(|ui| {
        // Scrollable track channel strips
        let master_w = 148.0;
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
                            let tracks_snapshot = session.project.tracks.clone();
                            for (idx, track) in tracks_snapshot.iter().enumerate() {
                                let t_col = theme::track_color(track, idx);
                                let selected = *selected_track_id == Some(track.id);
                                if let Some(a) =
                                    draw_channel_strip(ui, session, track, t_col, selected, strip_h)
                                {
                                    action = Some(a);
                                }
                            }

                            // Trailing + Track button
                            let add_btn = egui::Button::new(
                                RichText::new("+ Track").strong().color(theme::TEXT_MUTED),
                            )
                            .fill(theme::SURFACE)
                            .min_size(egui::vec2(84.0, strip_h - 16.0));
                            if ui.add(add_btn).clicked() {
                                action = Some(MixerAction::AddTrack);
                            }
                        });
                    });
            },
        );

        // Pinned Master strip on the right
        if let Some(a) = draw_master_strip(ui, session, meter_peak, strip_h) {
            action = Some(a);
        }
    });

    action
}

fn draw_channel_strip(
    ui: &mut Ui,
    session: &mut Session,
    track: &summoner_project::schema::TrackConfig,
    color: Color32,
    selected: bool,
    height: f32,
) -> Option<MixerAction> {
    let mut action = None;
    egui::Frame::none()
        .fill(theme::PANEL)
        .stroke(Stroke::new(
            if selected { 1.5_f32 } else { 1.0_f32 },
            if selected { color } else { theme::BORDER },
        ))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::symmetric(8.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(104.0);
            ui.set_min_height(height - 24.0);

            ui.vertical_centered(|ui| {
                // Color header stripe
                let (bar_rect, _) = ui.allocate_exact_size(egui::vec2(96.0, 5.0), Sense::hover());
                ui.painter()
                    .rect_filled(bar_rect, Rounding::same(2.0), color);

                let name_btn = ui.add(
                    egui::Label::new(RichText::new(&track.name).strong().color(theme::TEXT))
                        .truncate()
                        .sense(Sense::click()),
                );
                if name_btn.double_clicked() {
                    action = Some(MixerAction::OpenTrackDevices(track.id));
                } else if name_btn.clicked() {
                    action = Some(MixerAction::SelectTrack(track.id));
                }

                // Devices pill button
                let fx_label = if track.nodes.is_empty() {
                    "No FX".to_string()
                } else {
                    format!("{} FX", track.nodes.len())
                };
                if ui
                    .add(
                        egui::Button::new(RichText::new(fx_label).small())
                            .min_size(egui::vec2(76.0, 20.0)),
                    )
                    .on_hover_text("Open Devices for this track")
                    .clicked()
                {
                    action = Some(MixerAction::OpenTrackDevices(track.id));
                }

                ui.add_space(6.0);

                // Pan slider
                let mut pan = track.pan;
                let pan_label = if pan.abs() < 0.02 {
                    "C".to_string()
                } else if pan < 0.0 {
                    format!("L{:.0}", -pan * 100.0)
                } else {
                    format!("R{:.0}", pan * 100.0)
                };
                ui.label(
                    RichText::new(format!("Pan {pan_label}"))
                        .small()
                        .color(theme::TEXT_MUTED),
                );
                let pan_resp = ui.add(
                    egui::Slider::new(&mut pan, -1.0..=1.0)
                        .show_value(false)
                        .smart_aim(false),
                );
                if pan_resp.double_clicked() {
                    session.apply(Command::SetTrackPan {
                        track_id: track.id,
                        pan: 0.0,
                    });
                } else if pan_resp.changed() {
                    session.apply(Command::SetTrackPan {
                        track_id: track.id,
                        pan,
                    });
                }

                ui.add_space(8.0);

                // Vertical Gain fader
                let mut gain = track.gain;
                let fader_h = (height - 210.0).clamp(110.0, 260.0);
                ui.spacing_mut().slider_width = fader_h;
                let gain_resp = ui.add(
                    egui::Slider::new(&mut gain, 0.0..=1.5)
                        .vertical()
                        .show_value(false),
                );
                if gain_resp.double_clicked() {
                    session.apply(Command::SetTrackGain {
                        track_id: track.id,
                        gain: 1.0,
                    });
                } else if gain_resp.changed() {
                    session.apply(Command::SetTrackGain {
                        track_id: track.id,
                        gain,
                    });
                }

                ui.label(
                    RichText::new(format_db(track.gain))
                        .monospace()
                        .small()
                        .color(theme::TEXT),
                );

                ui.add_space(6.0);

                // Mute & Solo buttons
                ui.horizontal(|ui| {
                    let mute_btn =
                        egui::Button::new(RichText::new("M").strong().color(if track.muted {
                            theme::BG
                        } else {
                            theme::TEXT
                        }))
                        .fill(if track.muted {
                            theme::MUTE_AMBER
                        } else {
                            theme::SURFACE
                        })
                        .min_size(egui::vec2(42.0, 26.0));
                    if ui.add(mute_btn).on_hover_text("Mute track").clicked() {
                        session.apply(Command::ToggleTrackMute { track_id: track.id });
                    }

                    let solo_btn =
                        egui::Button::new(RichText::new("S").strong().color(if track.soloed {
                            theme::BG
                        } else {
                            theme::TEXT
                        }))
                        .fill(if track.soloed {
                            theme::SOLO_CYAN
                        } else {
                            theme::SURFACE
                        })
                        .min_size(egui::vec2(42.0, 26.0));
                    if ui.add(solo_btn).on_hover_text("Solo track").clicked() {
                        session.apply(Command::ToggleTrackSolo { track_id: track.id });
                    }
                });
            });
        });

    action
}

fn draw_master_strip(
    ui: &mut Ui,
    session: &mut Session,
    meter_peak: f32,
    height: f32,
) -> Option<MixerAction> {
    let mut action = None;
    egui::Frame::none()
        .fill(theme::CARD)
        .stroke(Stroke::new(1.5_f32, theme::ACCENT))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(120.0);
            ui.set_min_height(height - 24.0);

            ui.vertical_centered(|ui| {
                ui.label(RichText::new("MASTER").strong().color(theme::ACCENT));

                let mfx_label = if session.project.master_nodes.is_empty() {
                    "No Master FX".to_string()
                } else {
                    format!("{} Master FX", session.project.master_nodes.len())
                };
                if ui
                    .add(
                        egui::Button::new(RichText::new(mfx_label).small())
                            .min_size(egui::vec2(96.0, 20.0)),
                    )
                    .clicked()
                {
                    action = Some(MixerAction::OpenMasterDevices);
                }

                ui.add_space(10.0);

                let fader_h = (height - 190.0).clamp(110.0, 260.0);
                ui.horizontal(|ui| {
                    ui.add_space(18.0);
                    draw_vertical_meter(ui, meter_peak, 20.0, fader_h);
                    ui.add_space(12.0);
                    let mut trim = session.project.transport.master_trim_db;
                    ui.spacing_mut().slider_width = fader_h;
                    let resp = ui.add(
                        egui::Slider::new(&mut trim, -24.0..=6.0)
                            .vertical()
                            .show_value(false),
                    );
                    if resp.double_clicked() {
                        session.apply(Command::SetMasterTrimDb(0.0));
                    } else if resp.changed() {
                        session.apply(Command::SetMasterTrimDb(trim));
                    }
                });

                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "Trim {:+.1} dB",
                        session.project.transport.master_trim_db
                    ))
                    .monospace()
                    .small()
                    .color(theme::TEXT),
                );
                ui.label(
                    RichText::new(format!("Peak {}", format_db(meter_peak)))
                        .monospace()
                        .small()
                        .color(theme::TEXT_MUTED),
                );

                ui.add_space(6.0);
                let mut tune = session.project.transport.master_tune_cents;
                if ui
                    .add(
                        egui::DragValue::new(&mut tune)
                            .range(-50.0..=50.0)
                            .speed(0.5)
                            .prefix("Tune ")
                            .suffix(" c")
                            .fixed_decimals(1),
                    )
                    .changed()
                {
                    session.apply(Command::SetMasterTuneCents(tune));
                }
            });
        });
    action
}

fn draw_vertical_meter(ui: &mut Ui, peak: f32, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(3.0), theme::BG);
    p.rect_stroke(
        rect,
        Rounding::same(3.0),
        Stroke::new(1.0_f32, theme::BORDER),
    );

    let clamped = peak.clamp(0.0, 1.0);
    let segments = 24usize;
    let gap = 2.0;
    let seg_h = (rect.height() - 4.0 - gap * (segments as f32 - 1.0)) / segments as f32;
    let active_count = (clamped * segments as f32).ceil() as usize;

    for i in 0..segments {
        let y_bot = rect.bottom() - 2.0 - i as f32 * (seg_h + gap);
        let seg_rect = Rect::from_min_max(
            Pos2::new(rect.left() + 3.0, y_bot - seg_h),
            Pos2::new(rect.right() - 3.0, y_bot),
        );
        let col = if i < active_count {
            let frac = (i + 1) as f32 / segments as f32;
            if frac > 0.88 {
                theme::METER_RED
            } else if frac > 0.68 {
                theme::METER_YELLOW
            } else {
                theme::METER_GREEN
            }
        } else {
            theme::SURFACE
        };
        p.rect_filled(seg_rect, Rounding::same(1.0), col);
    }
}

fn format_db(linear: f32) -> String {
    if linear <= 0.0001 {
        "-inf dB".to_string()
    } else {
        format!("{:+.1} dB", 20.0 * linear.log10())
    }
}
