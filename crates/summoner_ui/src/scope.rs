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

/// Draw a compact dark oscilloscope panel displaying `scope`.
pub fn draw(ui: &mut Ui, scope: &ScopeBuffer, size: Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(4.0), theme::BG);
    p.rect_stroke(
        rect,
        Rounding::same(4.0),
        Stroke::new(1.0_f32, theme::BORDER),
    );

    let mid_y = rect.center().y;
    p.line_segment(
        [
            Pos2::new(rect.left() + 2.0, mid_y),
            Pos2::new(rect.right() - 2.0, mid_y),
        ],
        Stroke::new(1.0_f32, theme::SURFACE),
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
    p.add(egui::Shape::line(
        points,
        Stroke::new(1.5_f32, theme::ACCENT),
    ));
}
