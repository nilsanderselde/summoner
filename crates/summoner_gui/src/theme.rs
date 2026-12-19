// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde

#[cfg(feature = "gui")]
use eframe::egui::{self, Color32, Rounding, Visuals};

#[cfg(feature = "gui")]
pub const COLOR_PRIMARY: Color32 = Color32::from_rgb(56, 189, 248); // #38bdf8 (electric neon cyan)
#[cfg(feature = "gui")]
pub const COLOR_ACCENT: Color32 = Color32::from_rgb(245, 158, 11); // #f59e0b (amber gold)
#[cfg(feature = "gui")]
pub const COLOR_BG: Color32 = Color32::from_rgb(10, 14, 24); // #0a0e18 (deep slate background)
#[cfg(feature = "gui")]
pub const COLOR_SURFACE: Color32 = Color32::from_rgb(18, 24, 36); // #121824 (panel surface)
#[cfg(feature = "gui")]
pub const COLOR_CARD: Color32 = Color32::from_rgb(24, 34, 52); // #182234 (device rack / track card)
#[cfg(feature = "gui")]
pub const COLOR_BORDER: Color32 = Color32::from_rgb(36, 50, 74); // #24324a (border divider)
#[cfg(feature = "gui")]
pub const COLOR_EMERALD: Color32 = Color32::from_rgb(16, 185, 129); // #10b981 (vibrant emerald green)
#[cfg(feature = "gui")]
pub const COLOR_MAGENTA: Color32 = Color32::from_rgb(236, 72, 153); // #ec4899 (neon pink)
#[cfg(feature = "gui")]
pub const COLOR_VIOLET: Color32 = Color32::from_rgb(139, 92, 246); // #8b5cf6 (neon purple)
#[cfg(feature = "gui")]
pub const COLOR_DANGER: Color32 = Color32::from_rgb(239, 68, 68); // #ef4444 (record arm red)

#[cfg(feature = "gui")]
pub const COLOR_TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249); // #f1f5f9
#[cfg(feature = "gui")]
pub const COLOR_TEXT_SECONDARY: Color32 = Color32::from_rgb(148, 163, 184); // #94a3b8
#[cfg(feature = "gui")]
pub const COLOR_TEXT_MUTED: Color32 = Color32::from_rgb(100, 116, 139); // #64748b

#[cfg(feature = "gui")]
pub const COLOR_HIGH_CONTRAST_BG: Color32 = Color32::from_rgb(0, 0, 0); // Pure black
#[cfg(feature = "gui")]
pub const COLOR_HIGH_CONTRAST_PANEL: Color32 = Color32::from_rgb(10, 10, 12);
#[cfg(feature = "gui")]
pub const COLOR_HIGH_CONTRAST_TEXT: Color32 = Color32::from_rgb(255, 255, 255); // Pure white
#[cfg(feature = "gui")]
pub const COLOR_HIGH_CONTRAST_FOCUS: Color32 = Color32::from_rgb(0, 255, 255); // Cyan focus ring

#[cfg(feature = "gui")]
pub fn relative_luminance(c: Color32) -> f64 {
    fn srgb_to_lin(val: u8) -> f64 {
        let v = val as f64 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }
    let r = srgb_to_lin(c.r());
    let g = srgb_to_lin(c.g());
    let b = srgb_to_lin(c.b());
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

#[cfg(feature = "gui")]
pub fn contrast_ratio(c1: Color32, c2: Color32) -> f64 {
    let l1 = relative_luminance(c1);
    let l2 = relative_luminance(c2);
    let (l_max, l_min) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (l_max + 0.05) / (l_min + 0.05)
}

#[cfg(feature = "gui")]
pub fn meets_wcag_aa(text_color: Color32, bg_color: Color32) -> bool {
    contrast_ratio(text_color, bg_color) >= 4.5
}

#[cfg(feature = "gui")]
pub fn update_font_styles(ctx: &egui::Context, font_size: f32) {
    let size = font_size.clamp(10.0, 24.0);
    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::proportional(size * 0.85),
    );
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::proportional(size));
    style
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::proportional(size));
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::proportional(size * 1.4),
    );
    style
        .text_styles
        .insert(egui::TextStyle::Monospace, egui::FontId::monospace(size));
    ctx.set_style(style);
}

#[cfg(feature = "gui")]
pub fn apply_summoner_theme(ctx: &egui::Context, font_size: f32) {
    let mut visuals = Visuals::dark();

    // Modern Award-Winning Dark Slate Palette
    visuals.panel_fill = COLOR_BG;
    visuals.window_fill = COLOR_SURFACE;
    visuals.extreme_bg_color = Color32::from_rgb(6, 9, 15);

    visuals.widgets.noninteractive.bg_fill = COLOR_SURFACE;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, COLOR_BORDER);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, COLOR_TEXT_PRIMARY);

    visuals.widgets.inactive.bg_fill = COLOR_CARD;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, COLOR_BORDER);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, COLOR_TEXT_PRIMARY);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(30, 48, 76);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.5_f32, COLOR_PRIMARY);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5_f32, Color32::WHITE);

    visuals.widgets.active.bg_fill = COLOR_PRIMARY;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(2.0_f32, Color32::WHITE);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0_f32, Color32::WHITE);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(56, 189, 248, 90);
    visuals.selection.stroke = egui::Stroke::new(2.0_f32, COLOR_PRIMARY);
    visuals.override_text_color = Some(COLOR_TEXT_PRIMARY);

    visuals.window_rounding = Rounding::same(8.0);

    ctx.set_visuals(visuals);
    update_font_styles(ctx, font_size);
}

#[cfg(feature = "gui")]
pub fn apply_light_theme(ctx: &egui::Context, font_size: f32) {
    let mut visuals = Visuals::light();
    visuals.panel_fill = Color32::from_rgb(240, 242, 245);
    visuals.window_fill = Color32::from_rgb(255, 255, 255);
    visuals.extreme_bg_color = Color32::from_rgb(225, 230, 238);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(180, 210, 255);
    visuals.widgets.active.bg_fill = COLOR_PRIMARY;
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(56, 189, 248, 120);

    visuals.selection.stroke = egui::Stroke::new(2.5_f32, Color32::from_rgb(0, 100, 220));
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.5_f32, Color32::from_rgb(0, 100, 220));
    visuals.widgets.active.bg_stroke = egui::Stroke::new(2.0_f32, Color32::BLACK);

    visuals.window_rounding = Rounding::same(8.0);
    ctx.set_visuals(visuals);
    update_font_styles(ctx, font_size);
}

#[cfg(feature = "gui")]
pub fn apply_high_contrast_theme(ctx: &egui::Context, font_size: f32) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = COLOR_HIGH_CONTRAST_BG;
    visuals.window_fill = COLOR_HIGH_CONTRAST_PANEL;
    visuals.extreme_bg_color = Color32::from_rgb(4, 4, 6);

    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.5_f32, COLOR_HIGH_CONTRAST_TEXT);
    visuals.widgets.inactive.fg_stroke =
        egui::Stroke::new(1.5_f32, Color32::from_rgb(230, 230, 230));
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(60, 60, 90);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(2.0_f32, Color32::WHITE);
    visuals.widgets.active.bg_fill = Color32::from_rgb(0, 180, 255);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0_f32, Color32::WHITE);
    visuals.selection.bg_fill = Color32::from_rgb(0, 150, 255);

    // High visibility focus ring (Step 522)
    visuals.selection.stroke = egui::Stroke::new(3.0_f32, COLOR_HIGH_CONTRAST_FOCUS);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(2.5_f32, COLOR_HIGH_CONTRAST_FOCUS);
    visuals.widgets.active.bg_stroke = egui::Stroke::new(3.0_f32, Color32::WHITE);

    visuals.window_rounding = Rounding::same(4.0);
    ctx.set_visuals(visuals);
    update_font_styles(ctx, font_size);
}

/// Applies Okabe-Ito colorblind-safe theme for Protanopia (red-blindness).
#[cfg(feature = "gui")]
pub fn apply_protanopia_theme(ctx: &egui::Context, font_size: f32) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(12, 16, 26);
    visuals.window_fill = Color32::from_rgb(20, 26, 40);
    visuals.extreme_bg_color = Color32::from_rgb(6, 8, 14);

    // Replace red/green accents with high-contrast Sky Blue and Amber Orange
    let sky_blue = Color32::from_rgb(86, 180, 233);
    let amber_orange = Color32::from_rgb(230, 159, 0);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(32, 50, 80);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.5_f32, sky_blue);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5_f32, Color32::WHITE);

    visuals.widgets.active.bg_fill = sky_blue;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(2.0_f32, amber_orange);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0_f32, Color32::WHITE);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(86, 180, 233, 100);
    visuals.selection.stroke = egui::Stroke::new(2.0_f32, sky_blue);

    visuals.window_rounding = Rounding::same(6.0);
    ctx.set_visuals(visuals);
    update_font_styles(ctx, font_size);
}

/// Applies Okabe-Ito colorblind-safe theme for Deuteranopia (green-blindness).
#[cfg(feature = "gui")]
pub fn apply_deuteranopia_theme(ctx: &egui::Context, font_size: f32) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(10, 15, 24);
    visuals.window_fill = Color32::from_rgb(18, 25, 38);
    visuals.extreme_bg_color = Color32::from_rgb(5, 8, 13);

    // Okabe-Ito Deep Blue and Yellow
    let deep_blue = Color32::from_rgb(0, 114, 178);
    let yellow = Color32::from_rgb(240, 228, 66);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(28, 45, 75);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.5_f32, yellow);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5_f32, Color32::WHITE);

    visuals.widgets.active.bg_fill = deep_blue;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(2.0_f32, yellow);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0_f32, Color32::WHITE);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0, 114, 178, 120);
    visuals.selection.stroke = egui::Stroke::new(2.0_f32, yellow);

    visuals.window_rounding = Rounding::same(6.0);
    ctx.set_visuals(visuals);
    update_font_styles(ctx, font_size);
}

/// Applies Okabe-Ito colorblind-safe theme for Tritanopia (blue-blindness).
#[cfg(feature = "gui")]
pub fn apply_tritanopia_theme(ctx: &egui::Context, font_size: f32) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(14, 14, 18);
    visuals.window_fill = Color32::from_rgb(24, 22, 28);
    visuals.extreme_bg_color = Color32::from_rgb(8, 8, 10);

    // Okabe-Ito Bluish Green and Reddish Purple
    let bluish_green = Color32::from_rgb(0, 158, 115);
    let reddish_purple = Color32::from_rgb(204, 121, 167);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(45, 30, 48);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.5_f32, bluish_green);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5_f32, Color32::WHITE);

    visuals.widgets.active.bg_fill = reddish_purple;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(2.0_f32, bluish_green);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0_f32, Color32::WHITE);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(204, 121, 167, 110);
    visuals.selection.stroke = egui::Stroke::new(2.0_f32, bluish_green);

    visuals.window_rounding = Rounding::same(6.0);
    ctx.set_visuals(visuals);
    update_font_styles(ctx, font_size);
}

/// Blend `accent` softly into the active panel fill so tinted badges and HUD buttons
/// remain legible across Dark, Light, and High-Contrast themes.
#[cfg(feature = "gui")]
pub fn tinted_surface(ui: &egui::Ui, accent: Color32) -> Color32 {
    let base = ui.visuals().panel_fill;
    let alpha = if ui.visuals().dark_mode { 0.16 } else { 0.12 };
    let inv = 1.0 - alpha;
    Color32::from_rgb(
        (base.r() as f32 * inv + accent.r() as f32 * alpha).round() as u8,
        (base.g() as f32 * inv + accent.g() as f32 * alpha).round() as u8,
        (base.b() as f32 * inv + accent.b() as f32 * alpha).round() as u8,
    )
}

/// Theme-adaptive primary accent text color (WCAG AA on both Dark and Light themes).
#[cfg(feature = "gui")]
pub fn primary_text(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        COLOR_PRIMARY
    } else {
        Color32::from_rgb(3, 105, 161) // #0369a1 (sky-700)
    }
}

/// Theme-adaptive secondary/amber accent text color (WCAG AA on both Dark and Light themes).
#[cfg(feature = "gui")]
pub fn accent_text(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        COLOR_ACCENT
    } else {
        Color32::from_rgb(180, 83, 9) // #b45309 (amber-700)
    }
}

/// Adapt an accent color for readable foreground text against the active `panel_fill`.
/// Returns `color` unchanged in Dark mode, and darkens it proportionally in Light mode
/// until it satisfies WCAG AA contrast (4.5:1) while preserving its hue.
#[cfg(feature = "gui")]
pub fn readable_accent(ui: &egui::Ui, color: Color32) -> Color32 {
    if ui.visuals().dark_mode {
        return color;
    }
    let bg = ui.visuals().panel_fill;
    let mut scale = 1.0_f32;
    for _ in 0..10 {
        let candidate = Color32::from_rgb(
            (color.r() as f32 * scale).round() as u8,
            (color.g() as f32 * scale).round() as u8,
            (color.b() as f32 * scale).round() as u8,
        );
        if contrast_ratio(candidate, bg) >= 4.5 {
            return candidate;
        }
        scale *= 0.78;
    }
    Color32::from_rgb(
        (color.r() as f32 * scale).round() as u8,
        (color.g() as f32 * scale).round() as u8,
        (color.b() as f32 * scale).round() as u8,
    )
}

/// Sets application UI scaling factor (pixels per point).
#[cfg(feature = "gui")]
pub fn set_ui_scale(ctx: &egui::Context, scale_factor: f32) {
    let clamped = scale_factor.clamp(0.5, 3.0);
    ctx.set_pixels_per_point(clamped);
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "gui")]
    use super::*;

    #[test]
    #[cfg(feature = "gui")]
    fn test_theme_applies_without_panic() {
        let ctx = egui::Context::default();
        apply_summoner_theme(&ctx, 14.0);
        assert_eq!(COLOR_PRIMARY, Color32::from_rgb(56, 189, 248));
        assert_eq!(COLOR_ACCENT, Color32::from_rgb(245, 158, 11));
        assert_eq!(COLOR_BG, Color32::from_rgb(10, 14, 24));

        apply_light_theme(&ctx, 14.0);
        apply_high_contrast_theme(&ctx, 16.0);
        apply_protanopia_theme(&ctx, 14.0);
        apply_deuteranopia_theme(&ctx, 14.0);
        apply_tritanopia_theme(&ctx, 14.0);
        set_ui_scale(&ctx, 1.25);
    }

    #[test]
    #[cfg(feature = "gui")]
    fn test_accessibility_theme_and_wcag_contrast() {
        let ctx = egui::Context::default();
        apply_summoner_theme(&ctx, 14.0);
        assert!(meets_wcag_aa(Color32::WHITE, COLOR_BG));
        assert!(meets_wcag_aa(Color32::WHITE, COLOR_HIGH_CONTRAST_BG));

        apply_high_contrast_theme(&ctx, 18.0);
        assert_eq!(COLOR_HIGH_CONTRAST_BG, Color32::from_rgb(0, 0, 0));
        assert!(contrast_ratio(COLOR_HIGH_CONTRAST_TEXT, COLOR_HIGH_CONTRAST_BG) >= 15.0);

        apply_light_theme(&ctx, 12.0);
        assert!(meets_wcag_aa(Color32::BLACK, Color32::WHITE));
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let light_tint = tinted_surface(ui, COLOR_PRIMARY);
                assert!(
                    relative_luminance(light_tint) > 0.5,
                    "Light theme tinted surface should remain bright"
                );
                let readable_cyan = readable_accent(ui, COLOR_PRIMARY);
                assert!(
                    meets_wcag_aa(readable_cyan, ui.visuals().panel_fill),
                    "readable_accent must meet WCAG AA contrast in Light mode"
                );
            });
        });
    }
}
