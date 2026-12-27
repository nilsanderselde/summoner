// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Dark studio theme, spacing scale, and track color helpers.

use egui::{Color32, Context, Rounding, Stroke, Visuals};
use summoner_project::schema::TrackConfig;

pub const BG: Color32 = Color32::from_rgb(0x11, 0x13, 0x18);
pub const PANEL: Color32 = Color32::from_rgb(0x18, 0x1b, 0x22);
pub const SURFACE: Color32 = Color32::from_rgb(0x20, 0x24, 0x2d);
pub const CARD: Color32 = Color32::from_rgb(0x25, 0x2a, 0x35);
pub const BORDER: Color32 = Color32::from_rgb(0x34, 0x3b, 0x49);
pub const TEXT: Color32 = Color32::from_rgb(0xe8, 0xeb, 0xf2);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x94, 0x9e, 0xb3);

pub const ACCENT: Color32 = Color32::from_rgb(0x4f, 0xb3, 0xff);
pub const PLAY_GREEN: Color32 = Color32::from_rgb(0x34, 0xd3, 0x99);
pub const MUTE_AMBER: Color32 = Color32::from_rgb(0xf5, 0x9e, 0x0b);
pub const SOLO_CYAN: Color32 = Color32::from_rgb(0x38, 0xbd, 0xf8);

pub const METER_GREEN: Color32 = Color32::from_rgb(0x22, 0xc5, 0x5e);
pub const METER_YELLOW: Color32 = Color32::from_rgb(0xea, 0xb3, 0x08);
pub const METER_RED: Color32 = Color32::from_rgb(0xef, 0x44, 0x44);

const FALLBACK_TRACK_COLORS: [Color32; 8] = [
    Color32::from_rgb(0x4f, 0xb3, 0xff),
    Color32::from_rgb(0x34, 0xd3, 0x99),
    Color32::from_rgb(0xa7, 0x8b, 0xfa),
    Color32::from_rgb(0xfb, 0x92, 0x3c),
    Color32::from_rgb(0xf4, 0x72, 0xb6),
    Color32::from_rgb(0x38, 0xbd, 0xf8),
    Color32::from_rgb(0xfa, 0xcc, 0x15),
    Color32::from_rgb(0xf8, 0x71, 0x71),
];

/// Return a track's configured RGB color, or a deterministic palette color.
pub fn track_color(track: &TrackConfig, index: usize) -> Color32 {
    if let Some([r, g, b]) = track.color {
        Color32::from_rgb(r, g, b)
    } else {
        FALLBACK_TRACK_COLORS[index % FALLBACK_TRACK_COLORS.len()]
    }
}

/// Apply the single Summoner dark studio theme across `ctx`.
pub fn apply(ctx: &Context) {
    let mut v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.faint_bg_color = SURFACE;
    v.extreme_bg_color = BG;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0x4f, 0xb3, 0xff, 0x55);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.hyperlink_color = ACCENT;

    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.rounding = Rounding::same(6.0);

    v.widgets.inactive.bg_fill = SURFACE;
    v.widgets.inactive.weak_bg_fill = SURFACE;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.rounding = Rounding::same(6.0);

    v.widgets.hovered.bg_fill = CARD;
    v.widgets.hovered.weak_bg_fill = CARD;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.hovered.rounding = Rounding::same(6.0);

    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.weak_bg_fill = ACCENT;
    v.widgets.active.fg_stroke = Stroke::new(1.5_f32, BG);
    v.widgets.active.rounding = Rounding::same(6.0);

    v.window_rounding = Rounding::same(8.0);
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    ctx.set_visuals(v);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.slider_width = 120.0;
    style.spacing.interact_size = egui::vec2(36.0, 22.0);
    ctx.set_style(style);
}
