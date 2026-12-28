// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Interactive 2-octave skeuomorphic ivory/ebony mini-keyboard strip shown when `Keys` mode is active.

use crate::catalog;
use crate::theme;
use egui::{Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui};

fn is_black_pc(pc: i32) -> bool {
    matches!(pc.rem_euclid(12), 1 | 3 | 6 | 8 | 10)
}

/// Render the 2-octave interactive mini-keyboard. Returns a clicked MIDI note (0..=127) if any.
pub fn show(
    ui: &mut Ui,
    keys_octave: &mut i32,
    held_notes: &[u8],
    root_note: u8,
    scale_type: &str,
    scale_lock: bool,
) -> Option<u8> {
    let pal = theme::palette(ui.ctx());
    let mut clicked_note: Option<u8> = None;

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(format!("Oct C{}", *keys_octave - 1))
                    .small()
                    .strong()
                    .monospace()
                    .color(pal.text),
            );
            ui.horizontal(|ui| {
                if ui
                    .small_button("−")
                    .on_hover_text("Octave down (Z)")
                    .clicked()
                {
                    *keys_octave = (*keys_octave - 1).clamp(1, 7);
                }
                if ui
                    .small_button("+")
                    .on_hover_text("Octave up (X)")
                    .clicked()
                {
                    *keys_octave = (*keys_octave + 1).clamp(1, 7);
                }
            });
            if scale_lock {
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        catalog::NOTE_NAMES[(root_note % 12) as usize],
                        scale_type
                    ))
                    .small()
                    .color(pal.accent),
                );
            }
        });

        let base_midi = (*keys_octave * 12).clamp(12, 96);
        let white_notes: Vec<i32> = (base_midi..base_midi + 24)
            .filter(|&m| !is_black_pc(m))
            .collect();
        let num_white = white_notes.len();
        let avail_w = ui.available_width().max(280.0);
        let kb_h = 56.0_f32;
        let white_w = (avail_w / num_white as f32).clamp(18.0, 36.0);
        let total_w = white_w * num_white as f32;

        let (kb_rect, _) = ui.allocate_exact_size(egui::vec2(total_w, kb_h), Sense::hover());
        let p = ui.painter();

        // Draw white (ivory) keys first
        for (wi, &midi) in white_notes.iter().enumerate() {
            let x = kb_rect.left() + wi as f32 * white_w;
            let r =
                Rect::from_min_size(Pos2::new(x, kb_rect.top()), egui::vec2(white_w - 1.0, kb_h));
            let held = held_notes.contains(&(midi as u8));
            let in_scale = catalog::is_note_in_scale(midi, root_note, scale_type);
            let is_root = midi.rem_euclid(12) == (root_note % 12) as i32;

            let fill = if held {
                pal.accent
            } else {
                Color32::from_rgb(232, 236, 242)
            };
            p.rect_filled(r, Rounding::same(2.0), fill);
            p.rect_stroke(
                r,
                Rounding::same(2.0),
                Stroke::new(0.8_f32, Color32::from_rgb(30, 35, 44)),
            );
            if is_root {
                p.circle_filled(
                    Pos2::new(r.center().x, r.bottom() - 8.0),
                    3.0,
                    if held { pal.on_accent } else { pal.accent },
                );
            } else if in_scale {
                p.circle_filled(
                    Pos2::new(r.center().x, r.bottom() - 8.0),
                    1.8,
                    Color32::from_rgba_unmultiplied(
                        pal.accent.r(),
                        pal.accent.g(),
                        pal.accent.b(),
                        140,
                    ),
                );
            }
            if midi.rem_euclid(12) == 0 {
                p.text(
                    Pos2::new(r.center().x, r.bottom() - 18.0),
                    egui::Align2::CENTER_CENTER,
                    catalog::midi_note_name(midi as f64),
                    egui::FontId::monospace(8.5),
                    Color32::from_rgb(55, 62, 74),
                );
            }

            let resp = ui.interact(r, egui::Id::new(("mini_kb_w", midi)), Sense::click());
            if resp.clicked() {
                clicked_note = Some(midi as u8);
            }
        }

        // Draw black (ebony) keys on top
        let black_w = white_w * 0.62;
        let black_h = kb_h * 0.60;
        for (wi, &midi) in white_notes.iter().enumerate() {
            let next_midi = midi + 1;
            if next_midi >= base_midi + 24 || !is_black_pc(next_midi) {
                continue;
            }
            let x = kb_rect.left() + (wi + 1) as f32 * white_w - black_w * 0.5 - 0.5;
            let r = Rect::from_min_size(Pos2::new(x, kb_rect.top()), egui::vec2(black_w, black_h));
            let held = held_notes.contains(&(next_midi as u8));
            let is_root = next_midi.rem_euclid(12) == (root_note % 12) as i32;

            let fill = if held {
                pal.accent
            } else {
                Color32::from_rgb(24, 28, 36)
            };
            p.rect_filled(r, Rounding::same(2.0), fill);
            p.line_segment(
                [
                    Pos2::new(r.left() + 1.5, r.top() + 1.5),
                    Pos2::new(r.right() - 1.5, r.top() + 1.5),
                ],
                Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 45)),
            );
            p.rect_stroke(
                r,
                Rounding::same(2.0),
                Stroke::new(0.8_f32, Color32::from_rgb(10, 12, 16)),
            );
            if is_root {
                p.circle_filled(
                    Pos2::new(r.center().x, r.bottom() - 6.0),
                    2.5,
                    if held { pal.on_accent } else { pal.accent },
                );
            }

            let resp = ui.interact(r, egui::Id::new(("mini_kb_b", next_midi)), Sense::click());
            if resp.clicked() {
                clicked_note = Some(next_midi as u8);
            }
        }
    });

    clicked_note
}
