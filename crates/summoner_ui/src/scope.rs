// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Compact real-time waveform oscilloscope widget for the Master strip.

use crate::theme;
use egui::{Pos2, Rounding, Sense, Stroke, Ui, Vec2};

const SCOPE_LEN: usize = 256;

/// Fixed-size ring buffer storing recent output samples for visual display.
pub struct ScopeBuffer {
    samples: [f32; SCOPE_LEN],
    write_pos: usize,
}

impl Default for ScopeBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl ScopeBuffer {
    pub fn new() -> Self {
        Self {
            samples: [0.0; SCOPE_LEN],
            write_pos: 0,
        }
    }

    /// Downsample and push incoming audio samples into the ring buffer.
    pub fn push_slice(&mut self, incoming: &[f32]) {
        if incoming.is_empty() {
            return;
        }
        let stride = (incoming.len() / 64).max(1);
        for &s in incoming.iter().step_by(stride) {
            self.samples[self.write_pos] = s.clamp(-1.5, 1.5);
            self.write_pos = (self.write_pos + 1) % SCOPE_LEN;
        }
    }

    /// Gently decay the waveform toward zero when audio stops.
    pub fn decay(&mut self) {
        for s in &mut self.samples {
            *s *= 0.85;
            if s.abs() < 0.001 {
                *s = 0.0;
            }
        }
    }
}

/// Draw a recessed CRT/OLED hardware oscilloscope panel displaying `scope`.
pub fn draw(ui: &mut Ui, scope: &ScopeBuffer, size: Vec2) {
    let pal = theme::palette(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();

    // Recessed phosphor glass screen + bezel
    p.rect_filled(
        rect,
        Rounding::same(5.0),
        egui::Color32::from_rgb(8, 13, 18),
    );
    p.rect_stroke(rect, Rounding::same(5.0), Stroke::new(1.0_f32, pal.border));
    // Subtle top glass reflection
    p.line_segment(
        [
            Pos2::new(rect.left() + 4.0, rect.top() + 1.5),
            Pos2::new(rect.right() - 4.0, rect.top() + 1.5),
        ],
        Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 22),
        ),
    );

    // Graticule grid (vertical quarter divisions + horizontal center axis)
    let grid_stroke = Stroke::new(
        0.6_f32,
        egui::Color32::from_rgba_unmultiplied(80, 140, 120, 35),
    );
    for frac in [0.25_f32, 0.5, 0.75] {
        let gx = rect.left() + rect.width() * frac;
        p.line_segment(
            [
                Pos2::new(gx, rect.top() + 2.0),
                Pos2::new(gx, rect.bottom() - 2.0),
            ],
            grid_stroke,
        );
    }
    let mid_y = rect.center().y;
    p.line_segment(
        [
            Pos2::new(rect.left() + 2.0, mid_y),
            Pos2::new(rect.right() - 2.0, mid_y),
        ],
        Stroke::new(
            0.8_f32,
            egui::Color32::from_rgba_unmultiplied(80, 180, 140, 60),
        ),
    );

    let usable_w = (rect.width() - 4.0).max(1.0);
    let half_h = (rect.height() * 0.42).max(1.0);
    let mut points = Vec::with_capacity(SCOPE_LEN);
    for i in 0..SCOPE_LEN {
        let idx = (scope.write_pos + i) % SCOPE_LEN;
        let x = rect.left() + 2.0 + (i as f32 / (SCOPE_LEN - 1) as f32) * usable_w;
        let y = mid_y - scope.samples[idx].clamp(-1.0, 1.0) * half_h;
        points.push(Pos2::new(x, y));
    }
    let trace_col = pal.play_green;
    let glow_col =
        egui::Color32::from_rgba_unmultiplied(trace_col.r(), trace_col.g(), trace_col.b(), 55);
    p.add(egui::Shape::line(
        points.clone(),
        Stroke::new(3.2_f32, glow_col),
    ));
    p.add(egui::Shape::line(points, Stroke::new(1.4_f32, trace_col)));
}
