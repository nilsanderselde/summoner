// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Spring-Mass Deformation Phase Canvas & Lattice Displacement HUD (Milestone 20).
//!
//! Provides an interactive 2D/3D spring-mass lattice displacement wireframe visualizer ($6 \times 6$ grid),
//! Duffing cubic non-linear restoring force phase portrait, boundary reflection metrics,
//! and continuous drive force vs non-linearity puck controls on an 8pt grid with
//! $\ge 44\times 44\text{pt}$ hit targets and WCAG AAA contrast.

use crate::layout_math::Rect;
use crate::touch_controls::ContrastColorPalette;

#[cfg(feature = "gui")]
use eframe::egui::{self, Color32, Stroke};

pub const SPRING_PUCK_HIT_RADIUS: f32 = 22.0; // 44x44pt touch bounding box
pub const MIN_DRIVE_FORCE: f32 = 0.05;
pub const MAX_DRIVE_FORCE: f32 = 1.00;
pub const MIN_NONLINEARITY: f32 = 0.0;
pub const MAX_NONLINEARITY: f32 = 1.0;
pub const LATTICE_VIEW_GRID_DIM: usize = 6;

/// Preset mechanical spring-mass lattice view profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpringLatticeViewProfile {
    #[default]
    VintageAccutronicsSpring,
    StudioPlateSuspension,
    DualHelicalSpringTank,
    ResonantHelicalCoil,
    NonlinearShakerTable,
    MultiAxisSpringLattice,
}

impl SpringLatticeViewProfile {
    pub fn name(&self) -> &'static str {
        match self {
            Self::VintageAccutronicsSpring => "ACCUTRONICS SPRING TANK",
            Self::StudioPlateSuspension => "STUDIO SUSPENSION PLATE",
            Self::DualHelicalSpringTank => "DUAL HELICAL SPRING TANK",
            Self::ResonantHelicalCoil => "RESONANT HELICAL COIL",
            Self::NonlinearShakerTable => "NONLINEAR SHAKER TABLE",
            Self::MultiAxisSpringLattice => "MULTI-AXIS SPRING LATTICE",
        }
    }

    pub fn nominal_physics(&self) -> (f32, f32, f32, f32) {
        // (linear_stiffness, duffing_beta, ground_damping, boundary_tension)
        match self {
            Self::VintageAccutronicsSpring => (2800.0, 0.45, 0.008, 0.80),
            Self::StudioPlateSuspension => (5500.0, 0.05, 0.003, 0.95),
            Self::DualHelicalSpringTank => (3200.0, 0.35, 0.006, 0.85),
            Self::ResonantHelicalCoil => (4200.0, 0.65, 0.002, 0.90),
            Self::NonlinearShakerTable => (1800.0, 0.85, 0.015, 0.60),
            Self::MultiAxisSpringLattice => (3800.0, 0.25, 0.005, 0.75),
        }
    }
}

/// Spring-Mass Deformation Phase Canvas & Lattice HUD.
#[derive(Debug, Clone)]
pub struct SpringLatticeView {
    pub profile: SpringLatticeViewProfile,
    pub drive_force: f32,         // [0.05 ..= 1.00]
    pub spring_nonlinearity: f32, // [0.0 ..= 1.0] (Duffing beta)
    pub boundary_tension: f32,    // [0.0 ..= 1.0]
    pub linear_stiffness: f32,    // N/m
    pub fundamental_hz: f32,
    pub puck_pos: (f32, f32), // Normalized (X: spring_nonlinearity, Y: drive_force)
    pub is_dragging_puck: bool,
    pub peak_displacement_mm: f32,
    pub color_palette: ContrastColorPalette,
}

impl Default for SpringLatticeView {
    fn default() -> Self {
        Self::new()
    }
}

impl SpringLatticeView {
    pub fn new() -> Self {
        let mut view = Self {
            profile: SpringLatticeViewProfile::VintageAccutronicsSpring,
            drive_force: 0.80,
            spring_nonlinearity: 0.45,
            boundary_tension: 0.80,
            linear_stiffness: 2800.0,
            fundamental_hz: 98.0,
            puck_pos: (0.0, 0.0),
            is_dragging_puck: false,
            peak_displacement_mm: 3.4,
            color_palette: ContrastColorPalette::default(),
        };
        view.puck_pos = (
            Self::nonlinearity_to_normalized(view.spring_nonlinearity),
            Self::drive_to_normalized(view.drive_force),
        );
        view.update_physics();
        view
    }

    pub fn nonlinearity_to_normalized(n: f32) -> f32 {
        n.clamp(0.0, 1.0)
    }

    pub fn normalized_to_nonlinearity(norm: f32) -> f32 {
        norm.clamp(0.0, 1.0)
    }

    pub fn drive_to_normalized(d: f32) -> f32 {
        ((d.clamp(MIN_DRIVE_FORCE, MAX_DRIVE_FORCE) - MIN_DRIVE_FORCE)
            / (MAX_DRIVE_FORCE - MIN_DRIVE_FORCE))
            .clamp(0.0, 1.0)
    }

    pub fn normalized_to_drive(norm: f32) -> f32 {
        MIN_DRIVE_FORCE + norm.clamp(0.0, 1.0) * (MAX_DRIVE_FORCE - MIN_DRIVE_FORCE)
    }

    pub fn update_physics(&mut self) {
        let (k, _beta, _gamma, tension) = self.profile.nominal_physics();
        self.linear_stiffness = k;
        self.boundary_tension = tension;
        self.peak_displacement_mm =
            (1.5 + self.drive_force * 3.8 * (1.0 - 0.4 * self.spring_nonlinearity)).max(0.1);
    }

    /// Evaluates 2D spring-mass lattice displacement $z(x, y)$ at grid coordinates $(x, y) \in [0..5] \times [0..5]$.
    pub fn evaluate_node_displacement(&self, gx: usize, gy: usize) -> f32 {
        let x = gx as f32 / (LATTICE_VIEW_GRID_DIM as f32 - 1.0);
        let y = gy as f32 / (LATTICE_VIEW_GRID_DIM as f32 - 1.0);

        let dx = x - 0.35;
        let dy = y - 0.35;
        let dist = (dx * dx + dy * dy).sqrt();

        // Standing wave Bessel/Fourier shape
        let mode1 = (std::f32::consts::PI * x).sin() * (std::f32::consts::PI * y).sin();
        let mode2 = (2.0 * std::f32::consts::PI * x).sin() * (std::f32::consts::PI * y).sin() * 0.5;
        let ripple = (1.0 - dist * 1.8).max(0.0) * (dist * 12.0).cos() * 0.4;

        let total =
            (mode1 + mode2 + ripple) * self.drive_force * (1.0 + 0.3 * self.spring_nonlinearity);
        total.clamp(-1.5, 1.5)
    }

    /// Hit tests interaction on the 2D drive force vs non-linearity puck.
    pub fn hit_test_spring_puck(&self, pos: (f32, f32), canvas_rect: Rect) -> bool {
        let px = canvas_rect.x + self.puck_pos.0 * canvas_rect.width;
        let py = canvas_rect.y + (1.0 - self.puck_pos.1) * canvas_rect.height;
        let dx = pos.0 - px;
        let dy = pos.1 - py;
        (dx * dx + dy * dy).sqrt() <= SPRING_PUCK_HIT_RADIUS
    }

    #[cfg(feature = "gui")]
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let available = ui.available_size();
        let width = available.x.max(320.0);
        let height = 340.0;

        let (rect, response) = ui.allocate_exact_size(
            egui::Vec2::new(width, height),
            egui::Sense::click_and_drag(),
        );

        let painter = ui.painter_at(rect);
        let canvas_rect = Rect::new(rect.min.x, rect.min.y, rect.width(), rect.height());

        // Background
        painter.rect_filled(
            rect,
            4.0,
            Color32::from_rgb(
                self.color_palette.bg_rgb.0,
                self.color_palette.bg_rgb.1,
                self.color_palette.bg_rgb.2,
            ),
        );

        // Header
        let header_text = format!(
            "SPRING LATTICE HUD // {} // STIFFNESS: {:.0} N/m // FUND: {:.1} Hz",
            self.profile.name(),
            self.linear_stiffness,
            self.fundamental_hz
        );
        painter.text(
            egui::pos2(rect.min.x + 12.0, rect.min.y + 12.0),
            egui::Align2::LEFT_TOP,
            header_text,
            egui::FontId::monospace(12.0),
            Color32::from_rgb(240, 245, 255),
        );

        // Interaction Handling
        if response.drag_started() {
            if let Some(mouse_pos) = response.interact_pointer_pos() {
                if self.hit_test_spring_puck((mouse_pos.x, mouse_pos.y), canvas_rect) {
                    self.is_dragging_puck = true;
                }
            }
        }
        if response.drag_stopped() {
            self.is_dragging_puck = false;
        }
        if self.is_dragging_puck {
            if let Some(mouse_pos) = response.interact_pointer_pos() {
                let norm_x = ((mouse_pos.x - rect.min.x) / rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - (mouse_pos.y - rect.min.y) / rect.height()).clamp(0.0, 1.0);
                self.puck_pos = (norm_x, norm_y);
                self.spring_nonlinearity = Self::normalized_to_nonlinearity(norm_x);
                self.drive_force = Self::normalized_to_drive(norm_y);
                self.update_physics();
            }
        }

        // Draw 2D Wireframe Spring-Mass Grid (Left Center)
        let grid_orig_x = rect.min.x + 24.0;
        let grid_orig_y = rect.min.y + 65.0;
        let grid_size = (rect.height() - 95.0).min(rect.width() * 0.44);
        let cell_step = grid_size / (LATTICE_VIEW_GRID_DIM as f32 - 1.0);

        // Draw grid spring interconnects
        for gy in 0..LATTICE_VIEW_GRID_DIM {
            for gx in 0..LATTICE_VIEW_GRID_DIM {
                let z = self.evaluate_node_displacement(gx, gy);
                let px = grid_orig_x + gx as f32 * cell_step;
                let py = grid_orig_y + gy as f32 * cell_step - z * 8.0;

                // Horizontal spring wire
                if gx + 1 < LATTICE_VIEW_GRID_DIM {
                    let z_r = self.evaluate_node_displacement(gx + 1, gy);
                    let px_r = grid_orig_x + (gx + 1) as f32 * cell_step;
                    let py_r = grid_orig_y + gy as f32 * cell_step - z_r * 8.0;
                    painter.line_segment(
                        [egui::pos2(px, py), egui::pos2(px_r, py_r)],
                        Stroke::new(1.5_f32, Color32::from_rgb(255, 170, 0)),
                    );
                }

                // Vertical spring wire
                if gy + 1 < LATTICE_VIEW_GRID_DIM {
                    let z_b = self.evaluate_node_displacement(gx, gy + 1);
                    let px_b = grid_orig_x + gx as f32 * cell_step;
                    let py_b = grid_orig_y + (gy + 1) as f32 * cell_step - z_b * 8.0;
                    painter.line_segment(
                        [egui::pos2(px, py), egui::pos2(px_b, py_b)],
                        Stroke::new(1.5_f32, Color32::from_rgb(255, 170, 0)),
                    );
                }

                // Node mass point
                let node_col = if gx == 1 && gy == 1 {
                    Color32::from_rgb(0, 229, 255) // Driver node
                } else if (gx == 4 && gy == 4) || (gx == 4 && gy == 1) {
                    Color32::from_rgb(255, 230, 80) // Pickup node
                } else {
                    Color32::from_rgb(170, 190, 215)
                };
                painter.circle_filled(egui::pos2(px, py), 3.5, node_col);
            }
        }

        // 2D Drive vs Non-Linearity Pad (Center Right)
        let pad_x = rect.min.x + rect.width() * 0.55;
        let pad_y = rect.min.y + 60.0;
        let pad_w = rect.width() * 0.40;
        let pad_h = rect.height() - 90.0;

        let pad_rect =
            egui::Rect::from_min_size(egui::pos2(pad_x, pad_y), egui::vec2(pad_w, pad_h));

        painter.rect_stroke(
            pad_rect,
            4.0_f32,
            Stroke::new(1.5_f32, Color32::from_rgb(60, 75, 100)),
        );

        let puck_px = pad_x + self.puck_pos.0 * pad_w;
        let puck_py = pad_y + (1.0 - self.puck_pos.1) * pad_h;

        // 44x44pt Touch Target Area
        painter.circle_filled(
            egui::pos2(puck_px, puck_py),
            SPRING_PUCK_HIT_RADIUS,
            Color32::from_rgba_unmultiplied(0, 229, 255, 45),
        );

        // Visual Puck Center
        painter.circle_filled(
            egui::pos2(puck_px, puck_py),
            12.0,
            Color32::from_rgb(0, 229, 255),
        );
    }

    /// Renders an ASCII visualization for terminal/headless audits.
    pub fn render_ascii(&self, width: usize, height: usize) -> Vec<String> {
        let mut lines = Vec::with_capacity(height);
        let border = format!("+{}+", "-".repeat(width.saturating_sub(2)));
        lines.push(border.clone());

        let title = format!(
            "| SPRING LATTICE [{}] Drive={:.2} Beta={:.2} Peak={:.1}mm",
            self.profile.name(),
            self.drive_force,
            self.spring_nonlinearity,
            self.peak_displacement_mm
        );
        let title_padded = format!("{:<width$}|", title, width = width - 1);
        lines.push(title_padded);

        for row in 2..height - 1 {
            let mut row_str = String::with_capacity(width);
            row_str.push('|');
            let norm_y = 1.0 - (row as f32 / height as f32);

            for col in 1..width - 1 {
                let col_frac = col as f32 / width as f32;
                if col_frac < 0.50 {
                    let gx = ((col_frac / 0.50) * (LATTICE_VIEW_GRID_DIM - 1) as f32) as usize;
                    let gy = ((1.0 - norm_y) * (LATTICE_VIEW_GRID_DIM - 1) as f32) as usize;
                    let z = self.evaluate_node_displacement(gx.min(5), gy.min(5));
                    if z.abs() > 0.4 {
                        row_str.push('#'); // High displacement
                    } else if z.abs() > 0.15 {
                        row_str.push('+');
                    } else {
                        row_str.push('.');
                    }
                } else if ((col_frac - (0.55 + 0.35 * self.spring_nonlinearity)).abs() < 0.03)
                    && ((norm_y - self.drive_force).abs() < 0.08)
                {
                    row_str.push('@'); // Puck
                } else {
                    row_str.push(' ');
                }
            }
            row_str.push('|');
            lines.push(row_str);
        }

        lines.push(border);
        lines
    }

    /// Return snapshot lines as Vec<String> for headless testing.
    pub fn render_ascii_snapshot(&self, width: usize, height: usize) -> Vec<String> {
        self.render_ascii(width, height)
    }

    /// Return snapshot as String.
    pub fn render_ascii_snapshot_str(&self) -> String {
        self.render_ascii(80, 24).join("\n")
    }

    /// Renders snapshot PNG to `path`.
    pub fn render_snapshot_png(&self, path: &str, width: u32, height: u32) -> Result<(), String> {
        let mut pixels = vec![0u8; (width * height * 4) as usize];

        let bg = [10, 14, 24, 255]; // Deep slate
        let spring_col = [255, 170, 0, 255]; // Amber
        let puck_col = [0, 220, 255, 255]; // Cyan
        let node_col = [170, 190, 215, 255]; // Muted Slate

        for chunk in pixels.as_chunks_mut::<4>().0 {
            chunk.copy_from_slice(&bg);
        }

        let grid_orig_x = 40.0;
        let grid_orig_y = 70.0;
        let grid_size = (height as f32 - 110.0).min(width as f32 * 0.45);
        let cell_step = grid_size / (LATTICE_VIEW_GRID_DIM as f32 - 1.0);

        for gy in 0..LATTICE_VIEW_GRID_DIM {
            for gx in 0..LATTICE_VIEW_GRID_DIM {
                let z = self.evaluate_node_displacement(gx, gy);
                let px = grid_orig_x + gx as f32 * cell_step;
                let py = grid_orig_y + gy as f32 * cell_step - z * 10.0;

                // Horizontal line
                if gx + 1 < LATTICE_VIEW_GRID_DIM {
                    let z_r = self.evaluate_node_displacement(gx + 1, gy);
                    let px_r = grid_orig_x + (gx + 1) as f32 * cell_step;
                    let py_r = grid_orig_y + gy as f32 * cell_step - z_r * 10.0;
                    draw_line_segment_sp(
                        &mut pixels,
                        width,
                        height,
                        px,
                        py,
                        px_r,
                        py_r,
                        spring_col,
                    );
                }

                // Vertical line
                if gy + 1 < LATTICE_VIEW_GRID_DIM {
                    let z_b = self.evaluate_node_displacement(gx, gy + 1);
                    let px_b = grid_orig_x + gx as f32 * cell_step;
                    let py_b = grid_orig_y + (gy + 1) as f32 * cell_step - z_b * 10.0;
                    draw_line_segment_sp(
                        &mut pixels,
                        width,
                        height,
                        px,
                        py,
                        px_b,
                        py_b,
                        spring_col,
                    );
                }

                draw_circle_filled_sp(&mut pixels, width, height, px, py, 4.0, node_col);
            }
        }

        // Draw 2D puck
        let px = width as f32 * (0.55 + 0.38 * self.spring_nonlinearity);
        let py = height as f32 * (0.80 - 0.60 * self.drive_force);
        draw_circle_filled_sp(&mut pixels, width, height, px, py, 14.0, puck_col);

        encode_minimal_png_sp(path, &pixels, width, height)
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_line_segment_sp(
    buf: &mut [u8],
    w: u32,
    h: u32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    col: [u8; 4],
) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let steps = (dx.abs().max(dy.abs()) as usize).max(1);

    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let x = (x0 + dx * t) as i32;
        let y = (y0 + dy * t) as i32;

        if x >= 0 && x < w as i32 && y >= 0 && y < h as i32 {
            let idx = ((y as u32 * w + x as u32) * 4) as usize;
            buf[idx..idx + 4].copy_from_slice(&col);
        }
    }
}

fn draw_circle_filled_sp(buf: &mut [u8], w: u32, h: u32, cx: f32, cy: f32, r: f32, col: [u8; 4]) {
    let min_x = (cx - r).max(0.0) as u32;
    let max_x = (cx + r).min(w as f32 - 1.0) as u32;
    let min_y = (cy - r).max(0.0) as u32;
    let max_y = (cy + r).min(h as f32 - 1.0) as u32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            if dx * dx + dy * dy <= r * r {
                let idx = ((y * w + x) * 4) as usize;
                buf[idx..idx + 4].copy_from_slice(&col);
            }
        }
    }
}

fn encode_minimal_png_sp(
    path: &str,
    rgba_pixels: &[u8],
    width: u32,
    height: u32,
) -> Result<(), String> {
    let mut out = Vec::with_capacity((width * height * 4 + 1024) as usize);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8);
    ihdr.push(6);
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    write_png_chunk_sp(&mut out, b"IHDR", &ihdr);

    let mut raw_data = Vec::with_capacity((height * (width * 4 + 1)) as usize);
    for y in 0..height {
        raw_data.push(0);
        let row_start = (y * width * 4) as usize;
        let row_end = row_start + (width * 4) as usize;
        raw_data.extend_from_slice(&rgba_pixels[row_start..row_end]);
    }

    let mut zlib_data = Vec::with_capacity(raw_data.len() + 128);
    zlib_data.push(0x78);
    zlib_data.push(0x01);

    let mut offset = 0;
    while offset < raw_data.len() {
        let chunk_len = (raw_data.len() - offset).min(65535);
        let is_last = (offset + chunk_len) >= raw_data.len();
        let bfinal_btype = if is_last { 0x01 } else { 0x00 };
        zlib_data.push(bfinal_btype);

        let len_u16 = chunk_len as u16;
        let nlen_u16 = !len_u16;
        zlib_data.extend_from_slice(&len_u16.to_le_bytes());
        zlib_data.extend_from_slice(&nlen_u16.to_le_bytes());
        zlib_data.extend_from_slice(&raw_data[offset..offset + chunk_len]);
        offset += chunk_len;
    }

    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for &b in &raw_data {
        s1 = (s1 + b as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    let adler = (s2 << 16) | s1;
    zlib_data.extend_from_slice(&adler.to_be_bytes());

    write_png_chunk_sp(&mut out, b"IDAT", &zlib_data);
    write_png_chunk_sp(&mut out, b"IEND", &[]);

    if let Some(parent) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(path, out).map_err(|e| e.to_string())
}

fn write_png_chunk_sp(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let type_start = out.len();
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let crc = crc32_compute_sp(&out[type_start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32_compute_sp(buf: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in buf {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = if (crc & 1) != 0 { 0xEDB8_8320 } else { 0 };
            crc = (crc >> 1) ^ mask;
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::touch_controls::MIN_HIT_TARGET_PT;

    #[test]
    fn test_spring_lattice_view_ascii_render() {
        let view = SpringLatticeView::new();
        let ascii = view.render_ascii(80, 16);
        assert!(!ascii.is_empty());
        assert_eq!(ascii.len(), 16);
    }

    #[test]
    fn test_spring_lattice_view_hit_target_dimensions() {
        const {
            assert!(
                SPRING_PUCK_HIT_RADIUS * 2.0 >= MIN_HIT_TARGET_PT,
                "Spring puck hit target bounding box must be >= 44pt"
            );
        }
    }

    #[test]
    fn test_spring_lattice_view_snapshot_render() {
        let view = SpringLatticeView::new();
        let res = view.render_snapshot_png("scratch/renders/spring_lattice_view.png", 800, 520);
        assert!(res.is_ok());
    }
}
