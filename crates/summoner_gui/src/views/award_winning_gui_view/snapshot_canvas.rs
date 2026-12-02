// ==========================================================
// High-Fidelity 2D Snapshot Canvas Rasterizer
// ==========================================================
pub(super) struct SnapshotCanvas {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

impl SnapshotCanvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0u8; width * height * 4],
        }
    }

    #[inline]
    pub fn set_pixel(&mut self, x: usize, y: usize, color: [u8; 3]) {
        if x < self.width && y < self.height {
            let idx = (y * self.width + x) * 4;
            self.pixels[idx] = color[0];
            self.pixels[idx + 1] = color[1];
            self.pixels[idx + 2] = color[2];
            self.pixels[idx + 3] = 0xFF;
        }
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: [u8; 3]) {
        let x_end = (x + w).min(self.width);
        let y_end = (y + h).min(self.height);
        for py in y..y_end {
            let row_start = (py * self.width + x) * 4;
            let row_end = (py * self.width + x_end) * 4;
            for idx in (row_start..row_end).step_by(4) {
                self.pixels[idx] = color[0];
                self.pixels[idx + 1] = color[1];
                self.pixels[idx + 2] = color[2];
                self.pixels[idx + 3] = 0xFF;
            }
        }
    }

    pub fn draw_line(
        &mut self,
        x1: usize,
        y1: usize,
        x2: usize,
        y2: usize,
        color: [u8; 3],
        thickness: usize,
    ) {
        let dx = (x2 as isize - x1 as isize).abs();
        let dy = (y2 as isize - y1 as isize).abs();
        let sx = if x1 < x2 { 1_isize } else { -1_isize };
        let sy = if y1 < y2 { 1_isize } else { -1_isize };
        let mut err = dx - dy;

        let mut cx = x1 as isize;
        let mut cy = y1 as isize;

        loop {
            for tx in 0..thickness {
                for ty in 0..thickness {
                    let px = (cx + tx as isize) as usize;
                    let py = (cy + ty as isize) as usize;
                    self.set_pixel(px, py, color);
                }
            }

            if cx == x2 as isize && cy == y2 as isize {
                break;
            }
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                cx += sx;
            }
            if e2 < dx {
                err += dx;
                cy += sy;
            }
        }
    }

    pub fn fill_rounded_rect(
        &mut self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        r: usize,
        color: [u8; 3],
    ) {
        let x_end = (x + w).min(self.width);
        let y_end = (y + h).min(self.height);
        let r_f = r as f32;

        for py in y..y_end {
            for px in x..x_end {
                let mut inside = true;
                // Top-Left corner
                if px < x + r && py < y + r {
                    let dx = (x + r - px) as f32;
                    let dy = (y + r - py) as f32;
                    if dx * dx + dy * dy > r_f * r_f {
                        inside = false;
                    }
                }
                // Top-Right corner
                if px >= x + w - r && py < y + r {
                    let dx = (px - (x + w - r - 1)) as f32;
                    let dy = (y + r - py) as f32;
                    if dx * dx + dy * dy > r_f * r_f {
                        inside = false;
                    }
                }
                // Bottom-Left corner
                if px < x + r && py >= y + h - r {
                    let dx = (x + r - px) as f32;
                    let dy = (py - (y + h - r - 1)) as f32;
                    if dx * dx + dy * dy > r_f * r_f {
                        inside = false;
                    }
                }
                // Bottom-Right corner
                if px >= x + w - r && py >= y + h - r {
                    let dx = (px - (x + w - r - 1)) as f32;
                    let dy = (py - (y + h - r - 1)) as f32;
                    if dx * dx + dy * dy > r_f * r_f {
                        inside = false;
                    }
                }

                if inside {
                    self.set_pixel(px, py, color);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn stroke_rounded_rect(
        &mut self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        r: usize,
        color: [u8; 3],
        stroke_w: usize,
    ) {
        if w < stroke_w * 2 || h < stroke_w * 2 {
            return;
        }
        // Top edge
        self.fill_rect(x + r, y, w.saturating_sub(r * 2), stroke_w, color);
        // Bottom edge
        self.fill_rect(
            x + r,
            y + h - stroke_w,
            w.saturating_sub(r * 2),
            stroke_w,
            color,
        );
        // Left edge
        self.fill_rect(x, y + r, stroke_w, h.saturating_sub(r * 2), color);
        // Right edge
        self.fill_rect(
            x + w - stroke_w,
            y + r,
            stroke_w,
            h.saturating_sub(r * 2),
            color,
        );
    }

    pub fn draw_circle_filled(&mut self, cx: usize, cy: usize, radius: usize, color: [u8; 3]) {
        let r_f = radius as f32;
        let x_start = cx.saturating_sub(radius);
        let x_end = (cx + radius).min(self.width);
        let y_start = cy.saturating_sub(radius);
        let y_end = (cy + radius).min(self.height);

        for py in y_start..=y_end {
            for px in x_start..=x_end {
                let dx = (px as isize - cx as isize) as f32;
                let dy = (py as isize - cy as isize) as f32;
                if dx * dx + dy * dy <= r_f * r_f {
                    self.set_pixel(px, py, color);
                }
            }
        }
    }

    pub fn draw_circle_stroke(
        &mut self,
        cx: usize,
        cy: usize,
        radius: usize,
        color: [u8; 3],
        stroke_w: usize,
    ) {
        let r_outer = radius as f32;
        let r_inner = radius.saturating_sub(stroke_w) as f32;
        let x_start = cx.saturating_sub(radius);
        let x_end = (cx + radius).min(self.width);
        let y_start = cy.saturating_sub(radius);
        let y_end = (cy + radius).min(self.height);

        for py in y_start..=y_end {
            for px in x_start..=x_end {
                let dx = (px as isize - cx as isize) as f32;
                let dy = (py as isize - cy as isize) as f32;
                let dist_sq = dx * dx + dy * dy;
                if dist_sq <= r_outer * r_outer && dist_sq >= r_inner * r_inner {
                    self.set_pixel(px, py, color);
                }
            }
        }
    }

    pub fn draw_rotary_knob(
        &mut self,
        cx: usize,
        cy: usize,
        radius: usize,
        value: f32,
        label: &str,
        ring_col: [u8; 3],
    ) {
        // Outer dark chassis
        self.draw_circle_filled(cx, cy, radius, [0x0A, 0x10, 0x1E]);
        self.draw_circle_stroke(cx, cy, radius, [0x1E, 0x2C, 0x44], 1);

        // Active Arc (270 degrees total span)
        let start_ang = -std::f32::consts::PI * 0.75;
        let end_ang = start_ang + (value.clamp(0.0, 1.0) * std::f32::consts::PI * 1.5);
        let steps = 18;
        for i in 0..steps {
            let a = start_ang + (i as f32 / steps as f32) * (end_ang - start_ang);
            let px = (cx as f32 + a.cos() * (radius as f32 - 2.0)) as usize;
            let py = (cy as f32 + a.sin() * (radius as f32 - 2.0)) as usize;
            self.draw_circle_filled(px, py, 1, ring_col);
        }

        // Pointer notch
        let notch_x = (cx as f32 + end_ang.cos() * (radius as f32 - 4.0)) as usize;
        let notch_y = (cy as f32 + end_ang.sin() * (radius as f32 - 4.0)) as usize;
        self.draw_line(cx, cy, notch_x, notch_y, [0xFF, 0xFF, 0xFF], 1);

        // Label below knob
        let text_w = label.len() * 6;
        let tx = cx.saturating_sub(text_w / 2);
        self.draw_text_smooth(tx, cy + radius + 3, label, [0x94, 0xA3, 0xB8]);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_rotary_knob_dual(
        &mut self,
        cx: usize,
        cy: usize,
        radius: usize,
        value: f32,
        top_label: &str,
        bot_label: &str,
        ring_col: [u8; 3],
    ) {
        // Upper label above knob
        let top_w = top_label.len() * 6;
        let top_tx = cx.saturating_sub(top_w / 2);
        self.draw_text_smooth(
            top_tx,
            cy.saturating_sub(radius + 10),
            top_label,
            [0x94, 0xA3, 0xB8],
        );

        // Outer dark chassis
        self.draw_circle_filled(cx, cy, radius, [0x0A, 0x10, 0x1E]);
        self.draw_circle_stroke(cx, cy, radius, [0x1E, 0x2C, 0x44], 1);

        // Active Arc (270 degrees total span)
        let start_ang = -std::f32::consts::PI * 0.75;
        let end_ang = start_ang + (value.clamp(0.0, 1.0) * std::f32::consts::PI * 1.5);
        let steps = 20;
        for i in 0..steps {
            let a = start_ang + (i as f32 / steps as f32) * (end_ang - start_ang);
            let px = (cx as f32 + a.cos() * (radius as f32 - 2.0)) as usize;
            let py = (cy as f32 + a.sin() * (radius as f32 - 2.0)) as usize;
            self.draw_circle_filled(px, py, 1, ring_col);
        }

        // Pointer notch
        let notch_x = (cx as f32 + end_ang.cos() * (radius as f32 - 3.5)) as usize;
        let notch_y = (cy as f32 + end_ang.sin() * (radius as f32 - 3.5)) as usize;
        self.draw_line(cx, cy, notch_x, notch_y, [0xFF, 0xFF, 0xFF], 1);

        // Label below knob
        let bot_w = bot_label.len() * 6;
        let bot_tx = cx.saturating_sub(bot_w / 2);
        self.draw_text_smooth(bot_tx, cy + radius + 3, bot_label, [0x94, 0xA3, 0xB8]);
    }

    pub fn draw_vertical_fader(
        &mut self,
        cx: usize,
        top_y: usize,
        bottom_y: usize,
        value: f32,
        label: &str,
        readout: &str,
    ) {
        // Fader track slot
        self.fill_rounded_rect(cx - 2, top_y, 4, bottom_y - top_y, 2, [0x06, 0x0A, 0x14]);

        // Thumb handle (Amber)
        let fader_travel = (bottom_y - top_y) as f32;
        let thumb_y = bottom_y - (value.clamp(0.0, 1.0) * fader_travel) as usize;
        self.fill_rounded_rect(
            cx - 8,
            thumb_y.saturating_sub(4),
            16,
            8,
            2,
            [0xF5, 0x9E, 0x0B],
        );
        self.stroke_rounded_rect(
            cx - 8,
            thumb_y.saturating_sub(4),
            16,
            8,
            2,
            [0xFF, 0xFF, 0xFF],
            1,
        );

        // Label above fader
        let text_w = label.len() * 6;
        let tx = cx.saturating_sub(text_w / 2);
        self.draw_text_smooth(tx, top_y.saturating_sub(12), label, [0x94, 0xA3, 0xB8]);

        // Readout below fader
        let r_w = readout.len() * 6;
        let rx = cx.saturating_sub(r_w / 2);
        self.draw_text_smooth(rx, bottom_y + 4, readout, [0x94, 0xA3, 0xB8]);
    }

    pub fn draw_stylized_k_logo(&mut self, x: usize, y: usize, col: [u8; 3]) {
        // Geometric stylized K logo
        self.fill_rect(x, y, 4, 16, col);
        // Diagonal top
        for i in 0..8 {
            self.fill_rect(x + 4 + i, y + 8 - i, 2, 2, col);
        }
        // Diagonal bottom
        for i in 0..8 {
            self.fill_rect(x + 4 + i, y + 8 + i, 2, 2, col);
        }
    }

    pub fn draw_play_icon(&mut self, x: usize, y: usize, size: usize, col: [u8; 3]) {
        for row in 0..size {
            let max_col = (row * size / (size / 2 + 1)).min(size - row);
            for c in 0..max_col {
                self.set_pixel(x + c, y + row, col);
            }
        }
    }

    pub fn draw_pause_icon(&mut self, x: usize, y: usize, size: usize, col: [u8; 3]) {
        self.fill_rect(x, y, 3, size, col);
        self.fill_rect(x + 6, y, 3, size, col);
    }

    pub fn draw_loop_icon(&mut self, x: usize, y: usize, col: [u8; 3]) {
        // Circular arrows
        self.draw_circle_stroke(x + 6, y + 6, 6, col, 1);
        self.fill_rect(x + 6, y - 1, 4, 3, [0x12, 0x18, 0x26]); // Break gap
        self.fill_rect(x + 7, y - 2, 3, 3, col); // Arrowhead
    }

    pub fn draw_activity_icon(&mut self, icon_type: usize, cx: usize, cy: usize, col: [u8; 3]) {
        match icon_type {
            0 => {
                // 4-box Grid (Browser)
                self.fill_rect(cx - 5, cy - 5, 4, 4, col);
                self.fill_rect(cx + 1, cy - 5, 4, 4, col);
                self.fill_rect(cx - 5, cy + 1, 4, 4, col);
                self.fill_rect(cx + 1, cy + 1, 4, 4, col);
            }
            1 => {
                // Mixer Faders
                self.draw_line(cx - 4, cy - 6, cx - 4, cy + 6, col, 1);
                self.draw_line(cx, cy - 6, cx, cy + 6, col, 1);
                self.draw_line(cx + 4, cy - 6, cx + 4, cy + 6, col, 1);
                self.fill_rect(cx - 6, cy - 2, 4, 2, col);
                self.fill_rect(cx - 2, cy + 2, 4, 2, col);
                self.fill_rect(cx + 2, cy - 4, 4, 2, col);
            }
            2 => {
                // Modular / Knob
                self.draw_circle_stroke(cx, cy, 5, col, 1);
                self.draw_line(cx, cy, cx + 3, cy - 3, col, 1);
            }
            3 => {
                // Audio Waveform
                self.draw_line(cx - 5, cy - 2, cx - 5, cy + 2, col, 1);
                self.draw_line(cx - 2, cy - 5, cx - 2, cy + 5, col, 1);
                self.draw_line(cx + 1, cy - 3, cx + 1, cy + 3, col, 1);
                self.draw_line(cx + 4, cy - 6, cx + 4, cy + 6, col, 1);
            }
            4 => {
                // Play Clip
                self.draw_play_icon(cx - 3, cy - 4, 8, col);
            }
            5 => {
                // Cable routing
                self.draw_circle_stroke(cx - 3, cy - 3, 2, col, 1);
                self.draw_circle_stroke(cx + 3, cy + 3, 2, col, 1);
                self.draw_line(cx - 1, cy - 2, cx + 2, cy + 2, col, 1);
            }
            6 => {
                // Lightbulb
                self.draw_circle_stroke(cx, cy - 2, 4, col, 1);
                self.fill_rect(cx - 2, cy + 3, 4, 2, col);
            }
            7 => {
                // Gear settings
                self.draw_circle_stroke(cx, cy, 4, col, 1);
                self.fill_rect(cx - 5, cy - 1, 10, 2, col);
                self.fill_rect(cx - 1, cy - 5, 2, 10, col);
            }
            _ => {
                // Trash / List
                self.fill_rect(cx - 4, cy - 4, 8, 8, col);
            }
        }
    }

    pub fn draw_category_icon(&mut self, icon_type: usize, cx: usize, cy: usize, col: [u8; 3]) {
        match icon_type {
            0 => {
                // Keyboard / Instruments
                self.fill_rect(cx - 5, cy - 4, 10, 8, col);
                self.fill_rect(cx - 3, cy - 2, 2, 4, [0x0E, 0x13, 0x20]);
                self.fill_rect(cx + 1, cy - 2, 2, 4, [0x0E, 0x13, 0x20]);
            }
            1 => {
                // Audio FX
                self.draw_circle_stroke(cx, cy, 4, col, 1);
                self.draw_line(cx - 4, cy, cx + 4, cy, col, 1);
            }
            2 => {
                // MIDI FX Globe
                self.draw_circle_stroke(cx, cy, 4, col, 1);
                self.draw_line(cx - 4, cy, cx + 4, cy, col, 1);
                self.draw_line(cx, cy - 4, cx, cy + 4, col, 1);
            }
            _ => {
                // Samples Folder
                self.fill_rect(cx - 5, cy - 4, 4, 2, col);
                self.fill_rect(cx - 5, cy - 2, 10, 6, col);
            }
        }
    }

    pub fn draw_folder_icon(&mut self, x: usize, y: usize, col: [u8; 3]) {
        self.fill_rect(x, y, 4, 2, col);
        self.fill_rect(x, y + 2, 9, 6, col);
    }

    pub fn draw_doc_icon(&mut self, x: usize, y: usize, col: [u8; 3]) {
        self.stroke_rounded_rect(x, y, 7, 9, 1, col, 1);
        self.draw_line(x + 2, y + 3, x + 5, y + 3, col, 1);
        self.draw_line(x + 2, y + 5, x + 5, y + 5, col, 1);
    }

    pub fn draw_text_smooth(&mut self, x: usize, y: usize, text: &str, color: [u8; 3]) {
        let mut cur_x = x;
        for c in text.chars() {
            let (glyph, w) = get_proportional_glyph(c);
            for (col_idx, &col_byte) in glyph[..w].iter().enumerate() {
                for row_idx in 0..8 {
                    if (col_byte & (1 << row_idx)) != 0 {
                        self.set_pixel(cur_x + col_idx, y + row_idx, color);
                    }
                }
            }
            cur_x += w + 1;
        }
    }

    #[allow(dead_code)]
    pub fn draw_bezier_cable(
        &mut self,
        p0: (usize, usize),
        p3: (usize, usize),
        sag: isize,
        col: [u8; 3],
        thickness: usize,
    ) {
        let (x0, y0) = (p0.0 as f32, p0.1 as f32);
        let (x3, y3) = (p3.0 as f32, p3.1 as f32);
        let x1 = x0 + (x3 - x0) * 0.33;
        let y1 = y0 + sag as f32;
        let x2 = x0 + (x3 - x0) * 0.67;
        let y2 = y3 + sag as f32;

        let steps = 40;
        let mut prev = None;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let u = 1.0 - t;
            let px = (u * u * u * x0 + 3.0 * u * u * t * x1 + 3.0 * u * t * t * x2 + t * t * t * x3)
                as usize;
            let py = (u * u * u * y0 + 3.0 * u * u * t * y1 + 3.0 * u * t * t * y2 + t * t * t * y3)
                as usize;
            if let Some((lx, ly)) = prev {
                self.draw_line(lx, ly, px, py, col, thickness);
            }
            prev = Some((px, py));
        }
    }

    #[allow(dead_code)]
    pub fn draw_jack_socket(&mut self, cx: usize, cy: usize, label: &str, col: [u8; 3]) {
        self.draw_circle_filled(cx, cy, 6, [0x08, 0x0E, 0x18]);
        self.draw_circle_stroke(cx, cy, 6, [0x36, 0x48, 0x64], 1);
        self.draw_circle_stroke(cx, cy, 4, col, 1);
        self.draw_circle_filled(cx, cy, 2, [0x00, 0x00, 0x00]);
        let text_w = label.len() * 6;
        let tx = cx.saturating_sub(text_w / 2);
        self.draw_text_smooth(tx, cy + 8, label, [0x94, 0xA3, 0xB8]);
    }

    #[allow(dead_code)]
    pub fn draw_meter_ladder(&mut self, x: usize, y: usize, w: usize, h: usize, level: f32) {
        let num_segs = 16;
        let seg_h = (h / num_segs).max(2);
        let filled_segs = ((level.clamp(0.0, 1.2) / 1.2) * num_segs as f32).round() as usize;

        for s in 0..num_segs {
            let seg_y = y + h - (s + 1) * seg_h;
            let is_lit = s < filled_segs;
            let color = if s >= 14 {
                if is_lit {
                    [0xEF, 0x44, 0x44]
                } else {
                    [0x3A, 0x10, 0x14]
                } // Red clip
            } else if s >= 11 {
                if is_lit {
                    [0xF5, 0x9E, 0x0B]
                } else {
                    [0x3A, 0x26, 0x08]
                } // Amber warning
            } else if s >= 7 {
                if is_lit {
                    [0xEA, 0xB3, 0x08]
                } else {
                    [0x32, 0x28, 0x08]
                } // Yellow mid
            } else {
                if is_lit {
                    [0x10, 0xB9, 0x81]
                } else {
                    [0x08, 0x2A, 0x1E]
                } // Green safe
            };
            self.fill_rect(x, seg_y, w, seg_h.saturating_sub(1), color);
        }
    }
}

/// Proportional bitmap glyph generator supporting uppercase, lowercase, numbers, and symbols.
pub(super) fn get_proportional_glyph(c: char) -> ([u8; 6], usize) {
    match c {
        'A' => ([0x7E, 0x09, 0x09, 0x09, 0x7E, 0], 5),
        'B' => ([0x7F, 0x49, 0x49, 0x49, 0x36, 0], 5),
        'C' => ([0x3E, 0x41, 0x41, 0x41, 0x22, 0], 5),
        'D' => ([0x7F, 0x41, 0x41, 0x22, 0x1C, 0], 5),
        'E' => ([0x7F, 0x49, 0x49, 0x49, 0x41, 0], 5),
        'F' => ([0x7F, 0x09, 0x09, 0x09, 0x01, 0], 5),
        'G' => ([0x3E, 0x41, 0x49, 0x49, 0x7A, 0], 5),
        'H' => ([0x7F, 0x08, 0x08, 0x08, 0x7F, 0], 5),
        'I' => ([0x00, 0x41, 0x7F, 0x41, 0x00, 0], 3),
        'J' => ([0x20, 0x40, 0x41, 0x3F, 0x01, 0], 5),
        'K' => ([0x7F, 0x08, 0x14, 0x22, 0x41, 0], 5),
        'L' => ([0x7F, 0x40, 0x40, 0x40, 0x40, 0], 5),
        'M' => ([0x7F, 0x02, 0x0C, 0x02, 0x7F, 0], 5),
        'N' => ([0x7F, 0x04, 0x08, 0x10, 0x7F, 0], 5),
        'O' => ([0x3E, 0x41, 0x41, 0x41, 0x3E, 0], 5),
        'P' => ([0x7F, 0x09, 0x09, 0x09, 0x06, 0], 5),
        'Q' => ([0x3E, 0x41, 0x51, 0x21, 0x5E, 0], 5),
        'R' => ([0x7F, 0x09, 0x19, 0x29, 0x46, 0], 5),
        'S' => ([0x46, 0x49, 0x49, 0x49, 0x31, 0], 5),
        'T' => ([0x01, 0x01, 0x7F, 0x01, 0x01, 0], 5),
        'U' => ([0x3F, 0x40, 0x40, 0x40, 0x3F, 0], 5),
        'V' => ([0x1F, 0x20, 0x40, 0x20, 0x1F, 0], 5),
        'W' => ([0x7F, 0x20, 0x18, 0x20, 0x7F, 0], 5),
        'X' => ([0x63, 0x14, 0x08, 0x14, 0x63, 0], 5),
        'Y' => ([0x07, 0x08, 0x70, 0x08, 0x07, 0], 5),
        'Z' => ([0x61, 0x51, 0x49, 0x45, 0x43, 0], 5),

        'a' => ([0x20, 0x54, 0x54, 0x78, 0x40, 0], 5),
        'b' => ([0x7F, 0x48, 0x44, 0x44, 0x38, 0], 5),
        'c' => ([0x38, 0x44, 0x44, 0x44, 0x20, 0], 5),
        'd' => ([0x38, 0x44, 0x44, 0x48, 0x7F, 0], 5),
        'e' => ([0x38, 0x54, 0x54, 0x54, 0x18, 0], 5),
        'f' => ([0x08, 0x7E, 0x09, 0x01, 0x02, 0], 4),
        'g' => ([0x08, 0x14, 0x54, 0x54, 0x3C, 0], 5),
        'h' => ([0x7F, 0x08, 0x04, 0x04, 0x78, 0], 5),
        'i' => ([0x00, 0x44, 0x7D, 0x40, 0x00, 0], 3),
        'j' => ([0x20, 0x40, 0x44, 0x3D, 0x00, 0], 4),
        'k' => ([0x7F, 0x10, 0x28, 0x44, 0x00, 0], 4),
        'l' => ([0x00, 0x41, 0x7F, 0x40, 0x00, 0], 3),
        'm' => ([0x7C, 0x04, 0x18, 0x04, 0x78, 0], 5),
        'n' => ([0x7C, 0x08, 0x04, 0x04, 0x78, 0], 5),
        'o' => ([0x38, 0x44, 0x44, 0x44, 0x38, 0], 5),
        'p' => ([0x7C, 0x14, 0x14, 0x14, 0x08, 0], 5),
        'q' => ([0x08, 0x14, 0x14, 0x18, 0x7C, 0], 5),
        'r' => ([0x7C, 0x08, 0x04, 0x04, 0x08, 0], 5),
        's' => ([0x48, 0x54, 0x54, 0x54, 0x20, 0], 5),
        't' => ([0x04, 0x3F, 0x44, 0x40, 0x20, 0], 4),
        'u' => ([0x3C, 0x40, 0x40, 0x20, 0x7C, 0], 5),
        'v' => ([0x1C, 0x20, 0x40, 0x20, 0x1C, 0], 5),
        'w' => ([0x3C, 0x40, 0x30, 0x40, 0x3C, 0], 5),
        'x' => ([0x44, 0x28, 0x10, 0x28, 0x44, 0], 5),
        'y' => ([0x0C, 0x50, 0x50, 0x50, 0x3C, 0], 5),
        'z' => ([0x44, 0x64, 0x54, 0x4C, 0x44, 0], 5),

        '0' => ([0x3E, 0x51, 0x49, 0x45, 0x3E, 0], 5),
        '1' => ([0x00, 0x42, 0x7F, 0x40, 0x00, 0], 3),
        '2' => ([0x42, 0x61, 0x51, 0x49, 0x46, 0], 5),
        '3' => ([0x21, 0x41, 0x45, 0x4B, 0x31, 0], 5),
        '4' => ([0x18, 0x14, 0x12, 0x7F, 0x10, 0], 5),
        '5' => ([0x27, 0x45, 0x45, 0x45, 0x39, 0], 5),
        '6' => ([0x3C, 0x4A, 0x49, 0x49, 0x30, 0], 5),
        '7' => ([0x01, 0x71, 0x09, 0x05, 0x03, 0], 5),
        '8' => ([0x36, 0x49, 0x49, 0x49, 0x36, 0], 5),
        '9' => ([0x06, 0x49, 0x49, 0x29, 0x1E, 0], 5),

        '.' => ([0x60, 0x60, 0, 0, 0, 0], 2),
        ':' => ([0x36, 0x36, 0, 0, 0, 0], 2),
        '+' => ([0x08, 0x08, 0x3E, 0x08, 0x08, 0], 5),
        '-' => ([0x08, 0x08, 0x08, 0x08, 0, 0], 4),
        '%' => ([0x23, 0x13, 0x08, 0x64, 0x62, 0], 5),
        '/' => ([0x20, 0x10, 0x08, 0x04, 0x02, 0], 5),
        '(' => ([0x1C, 0x22, 0x41, 0, 0, 0], 3),
        ')' => ([0x41, 0x22, 0x1C, 0, 0, 0], 3),
        '<' => ([0x08, 0x14, 0x22, 0x41, 0, 0], 4),
        '>' => ([0x41, 0x22, 0x14, 0x08, 0, 0], 4),
        '[' => ([0x7F, 0x41, 0x41, 0, 0, 0], 3),
        ']' => ([0x41, 0x41, 0x7F, 0, 0, 0], 3),
        '|' => ([0x7F, 0, 0, 0, 0, 0], 1),
        '~' => ([0x08, 0x04, 0x08, 0x10, 0x08, 0], 5),
        '^' => ([0x04, 0x02, 0x01, 0x02, 0x04, 0], 5),
        '=' => ([0x14, 0x14, 0x14, 0x14, 0, 0], 4),
        '*' => ([0x14, 0x08, 0x3E, 0x08, 0x14, 0], 5),
        '#' => ([0x14, 0x7F, 0x14, 0x7F, 0x14, 0], 5),
        '!' => ([0x5F, 0, 0, 0, 0, 0], 1),
        '?' => ([0x02, 0x01, 0x51, 0x09, 0x06, 0], 5),
        ' ' => ([0, 0, 0, 0, 0, 0], 3),
        _ => ([0x3E, 0x22, 0x22, 0x3E, 0, 0], 4),
    }
}

pub(super) fn save_png_file(
    path: &str,
    width: usize,
    height: usize,
    rgba_pixels: &[u8],
) -> Result<(), String> {
    let mut out = Vec::with_capacity(width * height * 4 + 1024);
    out.extend_from_slice(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(height as u32).to_be_bytes());
    ihdr.push(8);
    ihdr.push(6);
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    write_png_chunk_to(&mut out, b"IHDR", &ihdr);

    let stride = width * 4;
    let mut raw_data = Vec::with_capacity((stride + 1) * height);
    for y in 0..height {
        raw_data.push(0x00);
        let row_start = y * stride;
        let row_end = row_start + stride;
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

    write_png_chunk_to(&mut out, b"IDAT", &zlib_data);
    write_png_chunk_to(&mut out, b"IEND", &[]);

    if let Some(parent) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let res = std::fs::write(path, &out).map_err(|e| e.to_string());

    // Also mirror to workspace root scratch/renders if run from crate dir
    let ws_path = format!("../../{}", path);
    if let Some(parent) = std::path::Path::new(&ws_path).parent() {
        if parent.exists() || std::path::Path::new("../../crates").exists() {
            let _ = std::fs::create_dir_all(parent);
            let _ = std::fs::write(&ws_path, &out);
        }
    }
    // And mirror to crate scratch/renders if run from workspace root
    let crate_path = format!("crates/summoner_gui/{}", path);
    if let Some(parent) = std::path::Path::new(&crate_path).parent() {
        if parent.exists() || std::path::Path::new("crates/summoner_gui").exists() {
            let _ = std::fs::create_dir_all(parent);
            let _ = std::fs::write(&crate_path, &out);
        }
    }

    res
}

pub(super) fn write_png_chunk_to(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let type_start = out.len();
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let crc = crc32_compute_to(&out[type_start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

pub(super) fn crc32_compute_to(buf: &[u8]) -> u32 {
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
