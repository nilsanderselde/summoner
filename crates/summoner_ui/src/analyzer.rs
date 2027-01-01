// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Real-time FFT spectrum analyzer, EBU R128 loudness history strip, and stereo phase correlation bar.

use crate::scope::{ScopeBuffer, FFT_BINS, LUFS_HISTORY_LEN};
use crate::theme;
use egui::{Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui};
use summoner_engine::MasterTelemetrySnapshot;

fn lufs_str(v: f32) -> String {
    if !v.is_finite() || v <= -69.5 {
        "-inf".to_string()
    } else {
        format!("{v:.1}")
    }
}

/// Draw a compact stereo phase-correlation meter (`-1 .. 0 .. +1`).
pub fn draw_phase_correlation_bar(ui: &mut Ui, corr: f32, width: f32) {
    let pal = theme::palette(ui.ctx());
    let clamped = if corr.is_finite() {
        corr.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width.max(48.0), 14.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(2.5), Color32::from_rgb(8, 12, 16));
    p.rect_stroke(rect, Rounding::same(2.5), Stroke::new(0.8_f32, pal.border));

    let mid_x = rect.center().x;
    p.line_segment(
        [
            Pos2::new(mid_x, rect.top() + 1.0),
            Pos2::new(mid_x, rect.bottom() - 1.0),
        ],
        Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 65)),
    );

    let bar_col = if clamped >= 0.2 {
        pal.play_green
    } else if clamped >= -0.1 {
        pal.mute_amber
    } else {
        pal.meter_red
    };
    let half_w = (rect.width() * 0.5 - 2.0).max(1.0);
    let end_x = mid_x + clamped * half_w;
    let fill_rect = Rect::from_min_max(
        Pos2::new(mid_x.min(end_x), rect.top() + 2.5),
        Pos2::new(mid_x.max(end_x), rect.bottom() - 2.5),
    );
    p.rect_filled(fill_rect, Rounding::same(1.5), bar_col);
    p.text(
        Pos2::new(rect.left() + 3.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "-1",
        egui::FontId::monospace(7.5),
        pal.text_muted,
    );
    p.text(
        Pos2::new(mid_x, rect.center().y),
        egui::Align2::CENTER_CENTER,
        "0",
        egui::FontId::monospace(7.5),
        pal.text_muted,
    );
    p.text(
        Pos2::new(rect.right() - 3.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        "+1",
        egui::FontId::monospace(7.5),
        pal.text_muted,
    );
    resp.on_hover_text(format!(
        "Stereo Phase Correlation: {clamped:+.2} (+1 mono-compatible, 0 wide, -1 out-of-phase)"
    ));
}

/// Draw the full-width bottom analyzer dock (FFT spectrum, loudness history, and EBU R128 readouts).
pub fn draw_analyzer_dock(
    ui: &mut Ui,
    scope: &ScopeBuffer,
    telemetry: &MasterTelemetrySnapshot,
    k_system_scale: Option<&str>,
) {
    let pal = theme::palette(ui.ctx());
    let total_h = 114.0;
    egui::Frame::none()
        .fill(pal.card)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(8.0, 6.0))
        .show(ui, |ui| {
            ui.set_min_height(total_h - 12.0);
            let avail_w = ui.available_width().max(320.0);
            let fft_w = (avail_w * 0.54).max(160.0);
            let hist_w = (avail_w * 0.30).max(110.0);
            let panel_h = 98.0;

            ui.horizontal_top(|ui| {
                // 1. Real-Time Log-Frequency FFT Spectrum Analyzer
                draw_fft_spectrum(ui, scope, egui::vec2(fft_w, panel_h));

                // 2. Rolling EBU R128 Loudness History Strip
                draw_loudness_history(ui, scope, k_system_scale, egui::vec2(hist_w, panel_h));

                // 3. Compact Master EBU R128 & Phase Correlation Readout
                ui.vertical(|ui| {
                    ui.label(RichText::new("EBU R128").small().strong().color(pal.accent));
                    ui.label(
                        RichText::new(format!("M  {} LUFS", lufs_str(telemetry.momentary_lufs)))
                            .monospace()
                            .small()
                            .color(pal.play_green),
                    );
                    ui.label(
                        RichText::new(format!("S  {} LUFS", lufs_str(telemetry.short_term_lufs)))
                            .monospace()
                            .small()
                            .color(pal.accent),
                    );
                    ui.label(
                        RichText::new(format!("I  {} LUFS", lufs_str(telemetry.integrated_lufs)))
                            .monospace()
                            .small()
                            .color(pal.text),
                    );
                    let tp_txt = if !telemetry.true_peak_db.is_finite()
                        || telemetry.true_peak_db <= -119.0
                    {
                        "TP -inf dBTP".to_string()
                    } else {
                        format!("TP {:+.1} dBTP", telemetry.true_peak_db)
                    };
                    let tp_col = if telemetry.true_peak_db >= -0.1 {
                        pal.meter_red
                    } else if telemetry.true_peak_db >= -1.0 {
                        pal.mute_amber
                    } else {
                        pal.solo_cyan
                    };
                    ui.label(RichText::new(tp_txt).monospace().small().color(tp_col));
                    if let Some(ks) = crate::catalog::parse_k_system_scale(k_system_scale) {
                        let lbl = k_system_scale.unwrap_or("K");
                        let hr = crate::catalog::k_system_headroom(telemetry.momentary_lufs, ks);
                        let txt = if telemetry.momentary_lufs <= -69.5 {
                            format!("{lbl} -inf")
                        } else {
                            format!("{lbl} {hr:+.1} dBr")
                        };
                        ui.label(RichText::new(txt).monospace().small().color(pal.mute_amber));
                    }
                    ui.add_space(2.0);
                    let corr_w = ui.available_width().clamp(84.0, 160.0);
                    draw_phase_correlation_bar(ui, telemetry.phase_correlation, corr_w);
                });
            });
        });
}

fn draw_fft_spectrum(ui: &mut Ui, scope: &ScopeBuffer, size: egui::Vec2) {
    let pal = theme::palette(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(8, 12, 18));
    p.rect_stroke(rect, Rounding::same(4.0), Stroke::new(1.0_f32, pal.border));

    let f_min = 30.0_f32;
    let f_max = 20_000.0_f32;
    let log_span = (f_max / f_min).ln();
    let plot = rect.shrink2(egui::vec2(22.0, 12.0));
    let db_to_y = |db: f32| -> f32 {
        let norm = ((db + 90.0) / 90.0).clamp(0.0, 1.0);
        plot.bottom() - norm * plot.height()
    };
    let freq_to_x = |hz: f32| -> f32 {
        let norm = ((hz.clamp(f_min, f_max) / f_min).ln() / log_span).clamp(0.0, 1.0);
        plot.left() + norm * plot.width()
    };

    // dB gridlines
    for db in [-12.0_f32, -24.0, -48.0, -72.0] {
        let y = db_to_y(db);
        p.line_segment(
            [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(120, 150, 180, 35)),
        );
        p.text(
            Pos2::new(rect.left() + 2.0, y),
            egui::Align2::LEFT_CENTER,
            format!("{db:.0}"),
            egui::FontId::monospace(7.5),
            pal.text_muted,
        );
    }

    // Frequency gridlines
    for (hz, lbl) in [
        (60.0_f32, "60"),
        (125.0, "125"),
        (250.0, "250"),
        (500.0, "500"),
        (1000.0, "1k"),
        (2000.0, "2k"),
        (4000.0, "4k"),
        (8000.0, "8k"),
        (16000.0, "16k"),
    ] {
        let x = freq_to_x(hz);
        p.line_segment(
            [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(120, 150, 180, 35)),
        );
        p.text(
            Pos2::new(x, rect.bottom() - 2.0),
            egui::Align2::CENTER_BOTTOM,
            lbl,
            egui::FontId::monospace(7.5),
            pal.text_muted,
        );
    }

    let sr = scope.sample_rate().max(8_000) as f32;
    let hz_per_bin = sr / (FFT_BINS as f32 * 2.0);
    let bins = scope.fft_bins_db();
    let peaks = scope.fft_peaks_db();

    let mut line_pts = Vec::with_capacity(FFT_BINS);
    let mut peak_pts = Vec::with_capacity(FFT_BINS);
    let fill_col = Color32::from_rgba_unmultiplied(
        pal.solo_cyan.r(),
        pal.solo_cyan.g(),
        pal.solo_cyan.b(),
        42,
    );
    let mut prev_x = plot.left();
    for k in 1..FFT_BINS {
        let hz = k as f32 * hz_per_bin;
        if hz < f_min {
            continue;
        }
        let x = freq_to_x(hz);
        let y = db_to_y(bins[k]);
        let py = db_to_y(peaks[k]);
        if x - prev_x >= 1.0 {
            p.line_segment(
                [Pos2::new(x, y), Pos2::new(x, plot.bottom())],
                Stroke::new(1.5_f32, fill_col),
            );
            prev_x = x;
        }
        line_pts.push(Pos2::new(x, y));
        peak_pts.push(Pos2::new(x, py));
        if hz >= f_max {
            break;
        }
    }
    if peak_pts.len() >= 2 {
        let pk_col =
            Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 135);
        p.add(egui::Shape::line(peak_pts, Stroke::new(1.0_f32, pk_col)));
    }
    if line_pts.len() >= 2 {
        p.add(egui::Shape::line(
            line_pts,
            Stroke::new(1.5_f32, pal.solo_cyan),
        ));
    }
    p.text(
        Pos2::new(plot.left() + 3.0, rect.top() + 2.0),
        egui::Align2::LEFT_TOP,
        "FFT SPECTRUM",
        egui::FontId::monospace(7.5),
        pal.text_muted,
    );
}

fn draw_loudness_history(
    ui: &mut Ui,
    scope: &ScopeBuffer,
    k_system_scale: Option<&str>,
    size: egui::Vec2,
) {
    let pal = theme::palette(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(8, 12, 18));
    p.rect_stroke(rect, Rounding::same(4.0), Stroke::new(1.0_f32, pal.border));

    let plot = rect.shrink2(egui::vec2(6.0, 12.0));
    let lufs_to_y = |lufs: f32| -> f32 {
        let norm = ((lufs + 60.0) / 60.0).clamp(0.0, 1.0);
        plot.bottom() - norm * plot.height()
    };

    let target_lufs = match k_system_scale {
        Some("K-12") => -12.0_f32,
        Some("K-20") => -20.0_f32,
        _ => -14.0_f32,
    };
    let target_y = lufs_to_y(target_lufs);
    let dash_col = Color32::from_rgba_unmultiplied(
        pal.mute_amber.r(),
        pal.mute_amber.g(),
        pal.mute_amber.b(),
        140,
    );
    let mut dx = plot.left();
    while dx < plot.right() {
        p.line_segment(
            [
                Pos2::new(dx, target_y),
                Pos2::new((dx + 5.0).min(plot.right()), target_y),
            ],
            Stroke::new(0.9_f32, dash_col),
        );
        dx += 9.0;
    }

    let (hm, hs, pos) = scope.loudness_history();
    let mut m_pts = Vec::with_capacity(LUFS_HISTORY_LEN);
    let mut s_pts = Vec::with_capacity(LUFS_HISTORY_LEN);
    for i in 0..LUFS_HISTORY_LEN {
        let idx = (pos + i) % LUFS_HISTORY_LEN;
        let x = plot.left() + (i as f32 / (LUFS_HISTORY_LEN - 1) as f32) * plot.width();
        m_pts.push(Pos2::new(x, lufs_to_y(hm[idx])));
        s_pts.push(Pos2::new(x, lufs_to_y(hs[idx])));
    }
    p.add(egui::Shape::line(s_pts, Stroke::new(1.5_f32, pal.accent)));
    p.add(egui::Shape::line(
        m_pts,
        Stroke::new(1.1_f32, pal.play_green),
    ));
    p.text(
        Pos2::new(plot.left(), rect.top() + 2.0),
        egui::Align2::LEFT_TOP,
        format!("LUFS HISTORY (ref {target_lufs:.0})"),
        egui::FontId::monospace(7.5),
        pal.text_muted,
    );
}
