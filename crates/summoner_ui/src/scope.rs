// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Real-time waveform oscilloscope, 512-pt radix-2 FFT spectrum, and EBU R128 loudness history.

use crate::theme;
use egui::{Pos2, Rounding, Sense, Stroke, Ui, Vec2};

const SCOPE_LEN: usize = 256;
pub const FFT_SIZE: usize = 512;
pub const FFT_BINS: usize = FFT_SIZE / 2;
pub const LUFS_HISTORY_LEN: usize = 120;

/// Fixed-size zero-allocation ring buffer storing recent output samples, FFT spectrum, and loudness history.
pub struct ScopeBuffer {
    samples: [f32; SCOPE_LEN],
    write_pos: usize,
    fft_ring: [f32; FFT_SIZE],
    fft_write_pos: usize,
    fft_smooth_db: [f32; FFT_BINS],
    fft_peak_db: [f32; FFT_BINS],
    lufs_hist_m: [f32; LUFS_HISTORY_LEN],
    lufs_hist_s: [f32; LUFS_HISTORY_LEN],
    lufs_hist_pos: usize,
    sample_rate: u32,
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
            fft_ring: [0.0; FFT_SIZE],
            fft_write_pos: 0,
            fft_smooth_db: [-90.0; FFT_BINS],
            fft_peak_db: [-90.0; FFT_BINS],
            lufs_hist_m: [-70.0; LUFS_HISTORY_LEN],
            lufs_hist_s: [-70.0; LUFS_HISTORY_LEN],
            lufs_hist_pos: 0,
            sample_rate: 48_000,
        }
    }

    pub fn set_sample_rate(&mut self, sr: u32) {
        if sr >= 8_000 {
            self.sample_rate = sr;
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn fft_bins_db(&self) -> &[f32; FFT_BINS] {
        &self.fft_smooth_db
    }

    pub fn fft_peaks_db(&self) -> &[f32; FFT_BINS] {
        &self.fft_peak_db
    }

    pub fn push_loudness(&mut self, momentary_lufs: f32, short_term_lufs: f32) {
        let m = if momentary_lufs.is_finite() {
            momentary_lufs.clamp(-70.0, 6.0)
        } else {
            -70.0
        };
        let s = if short_term_lufs.is_finite() {
            short_term_lufs.clamp(-70.0, 6.0)
        } else {
            -70.0
        };
        self.lufs_hist_m[self.lufs_hist_pos] = m;
        self.lufs_hist_s[self.lufs_hist_pos] = s;
        self.lufs_hist_pos = (self.lufs_hist_pos + 1) % LUFS_HISTORY_LEN;
    }

    /// Return raw loudness history ring buffers and the oldest-element write cursor.
    pub fn loudness_history(&self) -> ([f32; LUFS_HISTORY_LEN], [f32; LUFS_HISTORY_LEN], usize) {
        (self.lufs_hist_m, self.lufs_hist_s, self.lufs_hist_pos)
    }

    /// Downsample and push incoming audio samples into the waveform & FFT ring buffers.
    pub fn push_slice(&mut self, incoming: &[f32]) {
        if incoming.is_empty() {
            return;
        }
        let stride = (incoming.len() / 64).max(1);
        for &s in incoming.iter().step_by(stride) {
            let v = if s.is_finite() {
                s.clamp(-1.5, 1.5)
            } else {
                0.0
            };
            self.samples[self.write_pos] = v;
            self.write_pos = (self.write_pos + 1) % SCOPE_LEN;
        }
        for &s in incoming {
            let v = if s.is_finite() {
                s.clamp(-2.0, 2.0)
            } else {
                0.0
            };
            self.fft_ring[self.fft_write_pos] = v;
            self.fft_write_pos = (self.fft_write_pos + 1) % FFT_SIZE;
        }
        self.recompute_fft();
    }

    /// Zero-allocation in-place iterative radix-2 Cooley-Tukey 512-point FFT with Hann window.
    fn recompute_fft(&mut self) {
        let mut re = [0.0f32; FFT_SIZE];
        let mut im = [0.0f32; FFT_SIZE];
        let inv_n1 = 1.0 / (FFT_SIZE as f32 - 1.0);
        for (i, dst) in re.iter_mut().enumerate() {
            let src_idx = (self.fft_write_pos + i) % FFT_SIZE;
            let w = 0.5 * (1.0 - (std::f32::consts::TAU * i as f32 * inv_n1).cos());
            *dst = self.fft_ring[src_idx] * w;
        }

        // Bit-reversal permutation
        let mut j = 0usize;
        for i in 1..FFT_SIZE {
            let mut bit = FFT_SIZE >> 1;
            while (j & bit) != 0 {
                j ^= bit;
                bit >>= 1;
            }
            j |= bit;
            if i < j {
                re.swap(i, j);
            }
        }

        // Iterative butterflies
        let mut len = 2usize;
        while len <= FFT_SIZE {
            let half = len >> 1;
            let ang = -std::f32::consts::TAU / len as f32;
            let wlen_r = ang.cos();
            let wlen_i = ang.sin();
            let mut start = 0usize;
            while start < FFT_SIZE {
                let mut wr = 1.0f32;
                let mut wi = 0.0f32;
                for k in 0..half {
                    let u_idx = start + k;
                    let v_idx = u_idx + half;
                    let ur = re[u_idx];
                    let ui = im[u_idx];
                    let vr = re[v_idx] * wr - im[v_idx] * wi;
                    let vi = re[v_idx] * wi + im[v_idx] * wr;
                    re[u_idx] = ur + vr;
                    im[u_idx] = ui + vi;
                    re[v_idx] = ur - vr;
                    im[v_idx] = ui - vi;
                    let next_wr = wr * wlen_r - wi * wlen_i;
                    wi = wr * wlen_i + wi * wlen_r;
                    wr = next_wr;
                }
                start += len;
            }
            len <<= 1;
        }

        for k in 0..FFT_BINS {
            let mag = (re[k] * re[k] + im[k] * im[k]).sqrt() / (FFT_SIZE as f32 * 0.25);
            let db = (20.0 * mag.max(1e-5).log10()).clamp(-90.0, 0.0);
            let prev = self.fft_smooth_db[k];
            let coeff = if db > prev { 0.55 } else { 0.20 };
            self.fft_smooth_db[k] = prev + (db - prev) * coeff;
            self.fft_peak_db[k] = db.max(self.fft_peak_db[k] - 0.35).clamp(-90.0, 0.0);
        }
    }

    /// Gently decay the waveform and spectrum toward silence when audio stops.
    pub fn decay(&mut self) {
        for s in &mut self.samples {
            *s *= 0.85;
            if s.abs() < 0.001 {
                *s = 0.0;
            }
        }
        for (s, p) in self
            .fft_smooth_db
            .iter_mut()
            .zip(self.fft_peak_db.iter_mut())
        {
            *s = (*s - 1.8).max(-90.0);
            *p = (*p - 0.8).max(-90.0);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_detects_1khz_sine_peak() {
        let mut scope = ScopeBuffer::new();
        scope.set_sample_rate(48_000);
        let samples: Vec<f32> = (0..1536)
            .map(|i| (std::f32::consts::TAU * 1000.0 * i as f32 / 48_000.0).sin() * 0.8)
            .collect();
        for chunk in samples.chunks(256) {
            scope.push_slice(chunk);
        }
        let bins = scope.fft_bins_db();
        let (peak_bin, &peak_db) = bins
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap();
        assert!(
            (10..=12).contains(&peak_bin),
            "expected 1kHz peak near bin 11, got bin {peak_bin} ({peak_db:.1} dB)"
        );
        assert!(
            peak_db >= -12.0,
            "expected 1kHz peak >= -12 dB, got {peak_db:.1}"
        );
        assert!(
            peak_db - bins[80] > 25.0,
            "expected >25 dB SNR over bin 80, got peak={peak_db:.1} bin80={:.1}",
            bins[80]
        );
    }

    #[test]
    fn loudness_history_and_decay_stay_finite() {
        let mut scope = ScopeBuffer::new();
        for i in 0..140 {
            let m = -24.0 + (i as f32 * 0.1).sin() * 6.0;
            scope.push_loudness(m, m - 1.5);
        }
        scope.push_loudness(f32::NAN, f32::INFINITY);
        scope.decay();
        let (hm, hs, pos) = scope.loudness_history();
        assert!(pos < LUFS_HISTORY_LEN);
        assert!(hm
            .iter()
            .all(|v| v.is_finite() && (-70.0..=6.0).contains(v)));
        assert!(hs
            .iter()
            .all(|v| v.is_finite() && (-70.0..=6.0).contains(v)));
        assert!(scope
            .fft_bins_db()
            .iter()
            .all(|v| v.is_finite() && (-90.0..=0.0).contains(v)));
    }
}
