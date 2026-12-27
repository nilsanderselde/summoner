// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Top transport bar with File menu, Undo/Redo, 3-view switcher, and live meters.

use crate::command::Command;
use crate::session::Session;
use crate::theme;
use egui::{Color32, RichText, Rounding, Sense, Ui};

/// Top-level workspace view selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainView {
    Sequencer,
    Mixer,
    Devices,
}

/// Discrete actions returned by the transport bar for `App` to execute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportAction {
    PlayToggle,
    StopAndRewind,
    Open,
    Save,
    SaveAs,
    ExportWav,
    NewSession,
    Undo,
    Redo,
}

/// Render the top transport bar. Returns any triggered action.
pub fn show(
    ui: &mut Ui,
    session: &mut Session,
    view: &mut MainView,
    is_playing: bool,
    current_beat: f64,
    meter_peak: f32,
) -> Option<TransportAction> {
    let mut action = None;

    ui.horizontal(|ui| {
        // Left: File menu + Undo/Redo + Project name
        ui.menu_button(RichText::new("File").strong(), |ui| {
            if ui.button("New Session").clicked() {
                action = Some(TransportAction::NewSession);
                ui.close_menu();
            }
            if ui.button("Open...  (Ctrl+O)").clicked() {
                action = Some(TransportAction::Open);
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Save  (Ctrl+S)").clicked() {
                action = Some(TransportAction::Save);
                ui.close_menu();
            }
            if ui.button("Save As...").clicked() {
                action = Some(TransportAction::SaveAs);
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Export WAV...").clicked() {
                action = Some(TransportAction::ExportWav);
                ui.close_menu();
            }
        });

        let undo_btn = ui.add_enabled(session.can_undo(), egui::Button::new("↶"));
        if undo_btn.on_hover_text("Undo (Ctrl+Z)").clicked() {
            action = Some(TransportAction::Undo);
        }
        let redo_btn = ui.add_enabled(session.can_redo(), egui::Button::new("↷"));
        if redo_btn.on_hover_text("Redo (Ctrl+Y)").clicked() {
            action = Some(TransportAction::Redo);
        }

        ui.separator();
        let title = if session.dirty {
            format!("{} *", session.project.name)
        } else {
            session.project.name.clone()
        };
        ui.label(RichText::new(title).strong().color(theme::TEXT));

        ui.separator();

        // Center: Prominent 3-tab view switcher
        for (target, label, key_hint) in [
            (MainView::Sequencer, "Sequencer", "1"),
            (MainView::Mixer, "Mixer", "2"),
            (MainView::Devices, "Devices", "3"),
        ] {
            let active = *view == target;
            let fill = if active {
                theme::ACCENT
            } else {
                theme::SURFACE
            };
            let text_col = if active { theme::BG } else { theme::TEXT };
            let btn = egui::Button::new(RichText::new(label).strong().color(text_col))
                .fill(fill)
                .min_size(egui::vec2(88.0, 26.0));
            if ui
                .add(btn)
                .on_hover_text(format!("{label} view ({key_hint})"))
                .clicked()
            {
                *view = target;
            }
        }

        // Right: Transport controls, BPM, Bar:Beat, Peak meter
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            draw_horizontal_meter(ui, meter_peak, 84.0, 14.0);

            let bar = (current_beat.floor() as i64 / 4) + 1;
            let beat_in_bar = (current_beat.max(0.0) % 4.0) + 1.0;
            ui.label(
                RichText::new(format!("{bar:02}:{beat_in_bar:03.1}"))
                    .monospace()
                    .strong()
                    .color(theme::TEXT),
            );

            let mut bpm = session.project.transport.bpm;
            let resp = ui.add(
                egui::DragValue::new(&mut bpm)
                    .range(20.0..=300.0)
                    .speed(0.5)
                    .suffix(" BPM")
                    .fixed_decimals(1),
            );
            if resp.changed() {
                session.apply(Command::SetBpm(bpm));
            }

            let loop_on = session.project.loop_enabled;
            let loop_btn = egui::Button::new(RichText::new("Loop").color(if loop_on {
                theme::BG
            } else {
                theme::TEXT
            }))
            .fill(if loop_on {
                theme::ACCENT
            } else {
                theme::SURFACE
            });
            if ui.add(loop_btn).clicked() {
                session.apply(Command::SetLoopEnabled(!loop_on));
            }

            let play_label = if is_playing { "■ Stop" } else { "▶ Play" };
            let play_fill = if is_playing {
                theme::PLAY_GREEN
            } else {
                theme::CARD
            };
            let play_text = if is_playing { theme::BG } else { theme::TEXT };
            let play_btn = egui::Button::new(RichText::new(play_label).strong().color(play_text))
                .fill(play_fill)
                .min_size(egui::vec2(72.0, 26.0));
            if ui
                .add(play_btn)
                .on_hover_text("Play / Stop (Space)")
                .clicked()
            {
                action = Some(TransportAction::PlayToggle);
            }

            if ui
                .add(egui::Button::new("|<").min_size(egui::vec2(28.0, 26.0)))
                .on_hover_text("Stop and rewind")
                .clicked()
            {
                action = Some(TransportAction::StopAndRewind);
            }
        });
    });

    action
}

fn draw_horizontal_meter(ui: &mut Ui, peak: f32, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(3.0), theme::BG);
    p.rect_stroke(
        rect,
        Rounding::same(3.0),
        egui::Stroke::new(1.0_f32, theme::BORDER),
    );

    let clamped = peak.clamp(0.0, 1.0);
    if clamped > 0.001 {
        let fill_w = (rect.width() - 2.0) * clamped;
        let fill_rect = egui::Rect::from_min_size(
            rect.min + egui::vec2(1.0, 1.0),
            egui::vec2(fill_w, rect.height() - 2.0),
        );
        let col = if clamped > 0.92 {
            theme::METER_RED
        } else if clamped > 0.72 {
            theme::METER_YELLOW
        } else {
            theme::METER_GREEN
        };
        p.rect_filled(fill_rect, Rounding::same(2.0), col);
    }

    if peak >= 0.99 {
        let clip_rect = egui::Rect::from_min_max(
            egui::pos2(rect.right() - 5.0, rect.top() + 1.0),
            egui::pos2(rect.right() - 1.0, rect.bottom() - 1.0),
        );
        p.rect_filled(clip_rect, Rounding::same(1.0), Color32::WHITE);
    }
}
