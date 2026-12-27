// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Top transport bar with File menu, Undo/Redo, 3-view switcher, metronome, and stereo meters.

use crate::catalog;
use crate::command::Command;
use crate::session::Session;
use crate::session_starter::SessionTemplate;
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
    MetronomeToggle,
    TapTempo,
    ToggleKeys,
    AudioSettings,
    Shortcuts,
    Open,
    Save,
    SaveAs,
    ExportWav,
    ExportStems,
    NewSession,
    NewTemplate(SessionTemplate),
    Undo,
    Redo,
}

/// Telemetry & transport flags passed into the top bar each frame.
pub struct TransportState<'a> {
    pub is_playing: bool,
    pub metronome_enabled: bool,
    pub current_beat: f64,
    pub meter_l: f32,
    pub meter_r: f32,
    pub master_lufs: f32,
    pub cpu_load_pct: f32,
    pub midi_active: bool,
    pub keys_mode: bool,
    pub renaming_project: &'a mut bool,
    pub project_name_buf: &'a mut String,
}

/// Render the top transport bar. Returns any triggered action.
pub fn show(
    ui: &mut Ui,
    session: &mut Session,
    view: &mut MainView,
    state: TransportState<'_>,
) -> Option<TransportAction> {
    let mut action = None;

    ui.horizontal(|ui| {
        // Left: File menu + Undo/Redo + Project name
        ui.menu_button(RichText::new("File").strong(), |ui| {
            if ui.button("New Session").clicked() {
                action = Some(TransportAction::NewSession);
                ui.close_menu();
            }
            ui.menu_button("New Template ▸", |ui| {
                for &tpl in SessionTemplate::ALL {
                    if ui.button(tpl.label()).clicked() {
                        action = Some(TransportAction::NewTemplate(tpl));
                        ui.close_menu();
                    }
                }
            });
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
            if ui.button("Export Stems...").clicked() {
                action = Some(TransportAction::ExportStems);
                ui.close_menu();
            }
        });

        let undo_btn = ui.add_enabled(session.can_undo(), egui::Button::new("↶"));
        let undo_tip = if session.can_undo() {
            format!("Undo (Ctrl+Z) — {} step(s)", session.undo_count())
        } else {
            "Undo (Ctrl+Z)".to_string()
        };
        if undo_btn.on_hover_text(undo_tip).clicked() {
            action = Some(TransportAction::Undo);
        }
        let redo_btn = ui.add_enabled(session.can_redo(), egui::Button::new("↷"));
        let redo_tip = if session.can_redo() {
            format!("Redo (Ctrl+Y) — {} step(s)", session.redo_count())
        } else {
            "Redo (Ctrl+Y)".to_string()
        };
        if redo_btn.on_hover_text(redo_tip).clicked() {
            action = Some(TransportAction::Redo);
        }

        ui.separator();
        if *state.renaming_project {
            let resp = ui.add(
                egui::TextEdit::singleline(state.project_name_buf)
                    .desired_width(130.0)
                    .hint_text("Project name"),
            );
            if resp.lost_focus() {
                let name = state.project_name_buf.trim().to_string();
                if !name.is_empty() {
                    session.apply(Command::RenameProject(name));
                }
                *state.renaming_project = false;
            }
        } else {
            let title = if session.dirty {
                format!("{} *", session.project.name)
            } else {
                session.project.name.clone()
            };
            let title_resp = ui
                .add(
                    egui::Label::new(RichText::new(title).strong().color(theme::TEXT))
                        .sense(Sense::click()),
                )
                .on_hover_text("Double-click to rename project");
            if title_resp.double_clicked() {
                *state.renaming_project = true;
                *state.project_name_buf = session.project.name.clone();
            }
        }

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

        // Right: Shortcuts, Audio settings, Stereo meter, Bar:Beat, BPM, Loop, Click, Play, Rewind
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(egui::Button::new("?").min_size(egui::vec2(24.0, 26.0)))
                .on_hover_text("Shortcuts & tips (F1)")
                .clicked()
            {
                action = Some(TransportAction::Shortcuts);
            }
            if ui
                .add(egui::Button::new("⚙").min_size(egui::vec2(26.0, 26.0)))
                .on_hover_text("Audio device & buffer settings")
                .clicked()
            {
                action = Some(TransportAction::AudioSettings);
            }
            let peak_max = state.meter_l.max(state.meter_r);
            let peak_db = if peak_max <= 0.0001 {
                "-inf".to_string()
            } else {
                format!("{:+.1}", 20.0 * peak_max.log10())
            };
            let lufs_str = if state.master_lufs <= -69.5 {
                "-inf".to_string()
            } else {
                format!("{:.1}", state.master_lufs)
            };
            let meter_resp = draw_stereo_meter(ui, state.meter_l, state.meter_r, 84.0, 16.0);
            meter_resp.on_hover_text(format!(
                "Peak: {peak_db} dB  |  {lufs_str} LUFS  |  CPU: {:.1}%",
                state.cpu_load_pct
            ));
            if state.midi_active {
                ui.label(
                    RichText::new("MIDI")
                        .small()
                        .strong()
                        .color(theme::PLAY_GREEN),
                )
                .on_hover_text("Hardware MIDI input active");
            }
            let keys_btn =
                egui::Button::new(RichText::new("Keys").small().color(if state.keys_mode {
                    theme::BG
                } else {
                    theme::TEXT
                }))
                .fill(if state.keys_mode {
                    theme::ACCENT
                } else {
                    theme::SURFACE
                })
                .min_size(egui::vec2(40.0, 26.0));
            if ui
                .add(keys_btn)
                .on_hover_text("Computer keyboard piano (A–K, Z/X octave)")
                .clicked()
            {
                action = Some(TransportAction::ToggleKeys);
            }

            let bpb = catalog::beats_per_bar(&session.project.transport.time_signature).max(0.5);
            let bar = (state.current_beat.max(0.0) / bpb).floor() as i64 + 1;
            let beat_in_bar = (state.current_beat.max(0.0) % bpb) + 1.0;
            ui.label(
                RichText::new(format!("{bar:02}:{beat_in_bar:03.1}"))
                    .monospace()
                    .strong()
                    .color(theme::TEXT),
            );

            let sig_now = session.project.transport.time_signature.clone();
            egui::ComboBox::from_id_source("transport_time_sig")
                .selected_text(&sig_now)
                .width(44.0)
                .show_ui(ui, |ui| {
                    for &sig in catalog::TIME_SIGNATURES {
                        if ui.selectable_label(sig_now == sig, sig).clicked() {
                            session.apply(Command::SetTimeSignature(sig.to_string()));
                        }
                    }
                });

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
            if ui
                .small_button("Tap")
                .on_hover_text("Tap tempo (click repeatedly)")
                .clicked()
            {
                action = Some(TransportAction::TapTempo);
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

            let click_btn =
                egui::Button::new(RichText::new("Click").color(if state.metronome_enabled {
                    theme::BG
                } else {
                    theme::TEXT
                }))
                .fill(if state.metronome_enabled {
                    theme::ACCENT
                } else {
                    theme::SURFACE
                });
            if ui
                .add(click_btn)
                .on_hover_text("Toggle metronome click")
                .clicked()
            {
                action = Some(TransportAction::MetronomeToggle);
            }

            let play_label = if state.is_playing {
                "■ Stop"
            } else {
                "▶ Play"
            };
            let play_fill = if state.is_playing {
                theme::PLAY_GREEN
            } else {
                theme::CARD
            };
            let play_text = if state.is_playing {
                theme::BG
            } else {
                theme::TEXT
            };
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

fn draw_stereo_meter(
    ui: &mut Ui,
    peak_l: f32,
    peak_r: f32,
    width: f32,
    height: f32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(3.0), theme::BG);
    p.rect_stroke(
        rect,
        Rounding::same(3.0),
        egui::Stroke::new(1.0_f32, theme::BORDER),
    );

    let bar_h = ((rect.height() - 5.0) * 0.5).max(3.0);
    for (i, peak) in [peak_l, peak_r].into_iter().enumerate() {
        let clamped = peak.clamp(0.0, 1.0);
        if clamped <= 0.001 {
            continue;
        }
        let y = rect.top() + 2.0 + i as f32 * (bar_h + 1.0);
        let fill_w = (rect.width() - 4.0) * clamped;
        let fill_rect =
            egui::Rect::from_min_size(egui::pos2(rect.left() + 2.0, y), egui::vec2(fill_w, bar_h));
        let col = if clamped > 0.92 {
            theme::METER_RED
        } else if clamped > 0.72 {
            theme::METER_YELLOW
        } else {
            theme::METER_GREEN
        };
        p.rect_filled(fill_rect, Rounding::same(1.5), col);

        if peak >= 0.99 {
            let clip_rect = egui::Rect::from_min_max(
                egui::pos2(rect.right() - 5.0, y),
                egui::pos2(rect.right() - 2.0, y + bar_h),
            );
            p.rect_filled(clip_rect, Rounding::same(1.0), Color32::WHITE);
        }
    }
    resp
}
