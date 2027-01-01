// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Studio theme palette (Dark & Light), spacing scale, and track color helpers.

use egui::{Color32, Context, Rounding, Stroke, Visuals};
use summoner_project::schema::TrackConfig;

/// Selectable workspace appearance mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(self, ThemeMode::Dark)
    }
}

/// Active color tokens derived from the current `egui::Context` theme mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub card: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub play_green: Color32,
    pub mute_amber: Color32,
    pub solo_cyan: Color32,
    pub meter_green: Color32,
    pub meter_yellow: Color32,
    pub meter_red: Color32,
}

impl Palette {
    pub const fn dark() -> Self {
        Self {
            bg: Color32::from_rgb(0x11, 0x13, 0x18),
            panel: Color32::from_rgb(0x18, 0x1b, 0x22),
            surface: Color32::from_rgb(0x20, 0x24, 0x2d),
            card: Color32::from_rgb(0x25, 0x2a, 0x35),
            border: Color32::from_rgb(0x34, 0x3b, 0x49),
            text: Color32::from_rgb(0xe8, 0xeb, 0xf2),
            text_muted: Color32::from_rgb(0x94, 0x9e, 0xb3),
            accent: Color32::from_rgb(0x4f, 0xb3, 0xff),
            on_accent: Color32::from_rgb(0x11, 0x13, 0x18),
            play_green: Color32::from_rgb(0x34, 0xd3, 0x99),
            mute_amber: Color32::from_rgb(0xf5, 0x9e, 0x0b),
            solo_cyan: Color32::from_rgb(0x38, 0xbd, 0xf8),
            meter_green: Color32::from_rgb(0x22, 0xc5, 0x5e),
            meter_yellow: Color32::from_rgb(0xea, 0xb3, 0x08),
            meter_red: Color32::from_rgb(0xef, 0x44, 0x44),
        }
    }

    pub const fn light() -> Self {
        Self {
            bg: Color32::from_rgb(0xee, 0xf2, 0xf6),
            panel: Color32::from_rgb(0xf8, 0xfa, 0xfc),
            surface: Color32::from_rgb(0xe2, 0xe8, 0xf0),
            card: Color32::from_rgb(0xff, 0xff, 0xff),
            border: Color32::from_rgb(0xcb, 0xd5, 0xe1),
            text: Color32::from_rgb(0x0f, 0x17, 0x2a),
            text_muted: Color32::from_rgb(0x47, 0x55, 0x69),
            accent: Color32::from_rgb(0x02, 0x84, 0xc7),
            on_accent: Color32::from_rgb(0xff, 0xff, 0xff),
            play_green: Color32::from_rgb(0x05, 0x96, 0x69),
            mute_amber: Color32::from_rgb(0xd9, 0x77, 0x06),
            solo_cyan: Color32::from_rgb(0x08, 0x91, 0xb2),
            meter_green: Color32::from_rgb(0x16, 0xa3, 0x4a),
            meter_yellow: Color32::from_rgb(0xca, 0x8a, 0x04),
            meter_red: Color32::from_rgb(0xdc, 0x26, 0x26),
        }
    }
}

/// Read the active color palette from `ctx`.
pub fn palette(ctx: &Context) -> Palette {
    if ctx.style().visuals.dark_mode {
        Palette::dark()
    } else {
        Palette::light()
    }
}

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

/// Apply the Summoner studio theme (`Dark` or `Light`) across `ctx`.
pub fn apply(ctx: &Context, mode: ThemeMode) {
    let (mut v, pal) = match mode {
        ThemeMode::Dark => (Visuals::dark(), Palette::dark()),
        ThemeMode::Light => (Visuals::light(), Palette::light()),
    };
    v.panel_fill = pal.panel;
    v.window_fill = pal.panel;
    v.faint_bg_color = pal.surface;
    v.extreme_bg_color = pal.bg;
    v.override_text_color = Some(pal.text);
    v.selection.bg_fill =
        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 0x55);
    v.selection.stroke = Stroke::new(1.0_f32, pal.accent);
    v.hyperlink_color = pal.accent;

    v.widgets.noninteractive.bg_fill = pal.panel;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    v.widgets.noninteractive.rounding = Rounding::same(6.0);

    v.widgets.inactive.bg_fill = pal.surface;
    v.widgets.inactive.weak_bg_fill = pal.surface;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    v.widgets.inactive.rounding = Rounding::same(6.0);

    v.widgets.hovered.bg_fill = pal.card;
    v.widgets.hovered.weak_bg_fill = pal.card;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pal.accent);
    v.widgets.hovered.rounding = Rounding::same(6.0);

    v.widgets.active.bg_fill = pal.accent;
    v.widgets.active.weak_bg_fill = pal.accent;
    v.widgets.active.fg_stroke = Stroke::new(1.5_f32, pal.on_accent);
    v.widgets.active.rounding = Rounding::same(6.0);

    v.window_rounding = Rounding::same(8.0);
    v.window_stroke = Stroke::new(1.0_f32, pal.border);
    ctx.set_visuals(v);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.slider_width = 120.0;
    style.spacing.interact_size = egui::vec2(36.0, 22.0);
    ctx.set_style(style);
}
