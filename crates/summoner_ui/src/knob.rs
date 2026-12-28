// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Skeuomorphic rotary hardware knob widget with LED arc ring, pointer notch,
//! Shift-fine precision, scroll wheel support, and double-click reset.

use crate::theme;
use egui::{Color32, Pos2, RichText, Sense, Stroke, Ui, Vec2};
use std::f32::consts::PI;

/// Configuration for a skeuomorphic rotary knob.
pub struct KnobSpec<'a> {
    pub label: &'a str,
    pub unit: &'a str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub logarithmic: bool,
    pub bipolar: bool,
    pub accent: Color32,
    pub diameter: f32,
}

fn value_to_norm(val: f32, min: f32, max: f32, logarithmic: bool) -> f32 {
    if (max - min).abs() < 1e-9 {
        return 0.0;
    }
    let clamped = val.clamp(min, max);
    if logarithmic && min > 0.0 && max > min {
        ((clamped / min).ln() / (max / min).ln()).clamp(0.0, 1.0)
    } else {
        ((clamped - min) / (max - min)).clamp(0.0, 1.0)
    }
}

fn norm_to_value(norm: f32, min: f32, max: f32, logarithmic: bool) -> f32 {
    let t = norm.clamp(0.0, 1.0);
    if logarithmic && min > 0.0 && max > min {
        min * (max / min).powf(t)
    } else {
        min + t * (max - min)
    }
}

fn format_value(val: f32, unit: &str, bipolar: bool) -> String {
    if unit == "pan" {
        if val.abs() < 0.02 {
            return "C".to_string();
        }
        let pct = (val.abs() * 100.0).round() as i32;
        return if val < 0.0 {
            format!("L{pct}")
        } else {
            format!("R{pct}")
        };
    }
    if unit.trim() == "Hz" && val.abs() >= 1000.0 {
        return format!("{:.1}kHz", val / 1000.0);
    }
    let sign = if bipolar && val > 0.005 { "+" } else { "" };
    if val.abs() >= 100.0 {
        format!("{sign}{val:.0}{unit}")
    } else if val.abs() >= 10.0 {
        format!("{sign}{val:.1}{unit}")
    } else {
        format!("{sign}{val:.2}{unit}")
    }
}

fn arc_points(center: Pos2, radius: f32, a0: f32, a1: f32, steps: usize) -> Vec<Pos2> {
    let n = steps.max(2);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let a = a0 + (a1 - a0) * t;
            Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
        })
        .collect()
}

/// Draw a skeuomorphic rotary knob and mutate `value` in place.
/// Returns `(changed, double_clicked)`.
pub fn rotary_knob(
    ui: &mut Ui,
    id: egui::Id,
    value: &mut f32,
    spec: &KnobSpec<'_>,
) -> (bool, bool) {
    let pal = theme::palette(ui.ctx());
    let mut changed = false;
    let mut reset = false;

    ui.vertical_centered(|ui| {
        if !spec.label.is_empty() {
            ui.add(
                egui::Label::new(RichText::new(spec.label).small().color(pal.text_muted))
                    .truncate(),
            );
        }

        let dial_size = Vec2::splat(spec.diameter);
        let (rect, _) = ui.allocate_exact_size(dial_size, Sense::click_and_drag());
        let resp = ui.interact(rect, id, Sense::click_and_drag());

        let mut norm = value_to_norm(*value, spec.min, spec.max, spec.logarithmic);
        if resp.double_clicked() {
            *value = spec.default.clamp(spec.min, spec.max);
            norm = value_to_norm(*value, spec.min, spec.max, spec.logarithmic);
            reset = true;
            changed = true;
        } else if resp.dragged() {
            let fine = ui.input(|i| i.modifiers.shift);
            let sens = if fine { 0.0015 } else { 0.006 };
            let delta = -resp.drag_delta().y * sens;
            if delta.abs() > 1e-6 {
                norm = (norm + delta).clamp(0.0, 1.0);
                *value = norm_to_value(norm, spec.min, spec.max, spec.logarithmic);
                changed = true;
            }
        } else if resp.hovered() {
            let scroll_y = ui.input(|i| i.raw_scroll_delta.y);
            if scroll_y.abs() > 0.1 {
                let fine = ui.input(|i| i.modifiers.shift);
                let step = if fine { 0.005 } else { 0.02 };
                norm = (norm + scroll_y.signum() * step).clamp(0.0, 1.0);
                *value = norm_to_value(norm, spec.min, spec.max, spec.logarithmic);
                changed = true;
            }
        }

        let center = rect.center();
        let outer_r = (spec.diameter * 0.5) - 2.0;
        let arc_r = outer_r;
        let body_r = (outer_r - 4.5).max(8.0);
        let p = ui.painter();

        // Sweep from 7:30 (-225 deg / 135 deg in screen Y-down) to 4:30 (+45 deg)
        // In screen coordinates (Y down): 12 o'clock = -PI/2.
        let start_ang = -PI * 1.25; // 7:30
        let sweep = PI * 1.5; // 270 deg clockwise
        let end_ang = start_ang + sweep;
        let cur_ang = start_ang + norm * sweep;

        // Recessed background track arc
        let bg_pts = arc_points(center, arc_r, start_ang, end_ang, 24);
        p.add(egui::Shape::line(bg_pts, Stroke::new(2.8_f32, pal.border)));

        // Illuminated LED value arc
        let (led_a0, led_a1) = if spec.bipolar {
            let mid_ang = start_ang + sweep * 0.5;
            if cur_ang >= mid_ang {
                (mid_ang, cur_ang)
            } else {
                (cur_ang, mid_ang)
            }
        } else {
            (start_ang, cur_ang)
        };
        if (led_a1 - led_a0).abs() > 0.02 {
            let led_pts = arc_points(center, arc_r, led_a0, led_a1, 20);
            p.add(egui::Shape::line(
                led_pts,
                Stroke::new(3.0_f32, spec.accent),
            ));
        }

        // Drop shadow under metallic cap
        p.circle_filled(
            Pos2::new(center.x, center.y + 1.5),
            body_r,
            Color32::from_rgba_unmultiplied(0, 0, 0, 75),
        );

        // Anodized knob body + metallic bevel rim
        let body_fill = if resp.dragged() || resp.hovered() {
            pal.card
        } else {
            pal.surface
        };
        p.circle_filled(center, body_r, body_fill);
        p.circle_stroke(
            center,
            body_r,
            Stroke::new(
                1.2_f32,
                if resp.dragged() {
                    spec.accent
                } else {
                    pal.border
                },
            ),
        );
        // Inner machined groove ring
        p.circle_stroke(
            center,
            (body_r - 3.0).max(4.0),
            Stroke::new(0.75_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 22)),
        );

        // Crisp radial pointer notch + glowing tip dot
        let inner_pt = Pos2::new(
            center.x + (body_r * 0.25) * cur_ang.cos(),
            center.y + (body_r * 0.25) * cur_ang.sin(),
        );
        let tip_pt = Pos2::new(
            center.x + (body_r - 2.5) * cur_ang.cos(),
            center.y + (body_r - 2.5) * cur_ang.sin(),
        );
        p.line_segment([inner_pt, tip_pt], Stroke::new(2.0_f32, pal.text));
        p.circle_filled(tip_pt, 1.8, spec.accent);

        let val_str = format_value(*value, spec.unit, spec.bipolar);
        ui.label(
            RichText::new(&val_str)
                .small()
                .monospace()
                .color(if resp.dragged() {
                    spec.accent
                } else {
                    pal.text
                }),
        );

        resp.on_hover_text(format!(
            "{}: {val_str}\nDrag vertically (Shift = fine) • Double-click resets",
            spec.label
        ));
    });

    (changed, reset)
}
