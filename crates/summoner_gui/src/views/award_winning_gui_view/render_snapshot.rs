use super::snapshot_canvas::{save_png_file, SnapshotCanvas};
use super::*;

impl AwardWinningGuiView {
    /// Render deterministic high-fidelity PNG snapshot visualizer of the complete award-winning GUI.
    pub fn render_snapshot_png(
        &self,
        path: &str,
        width: usize,
        height: usize,
    ) -> Result<(), String> {
        let mut canvas = SnapshotCanvas::new(width, height);

        // 1. Overall Dark Workspace Background (#0B0F17)
        canvas.fill_rect(0, 0, width, height, [0x0B, 0x0F, 0x17]);

        // Proportions
        let top_h = (height as f32 * 0.065).clamp(44.0, 52.0) as usize;
        let dock_w = (width as f32 * 0.032).clamp(34.0, 42.0) as usize;
        let browser_w = (width as f32 * 0.165).clamp(160.0, 220.0) as usize;
        let insp_w = (width as f32 * 0.165).clamp(165.0, 225.0) as usize;
        let bottom_dock_h = (height as f32 * 0.325).clamp(180.0, 255.0) as usize;
        let bottom_dock_top = height.saturating_sub(bottom_dock_h);

        // ==========================================
        // 2. Top Global Navigation / Transport Bar
        // ==========================================
        canvas.fill_rect(0, 0, width, top_h, [0x0F, 0x14, 0x22]);
        canvas.draw_line(0, top_h - 1, width, top_h - 1, [0x1E, 0x28, 0x3E], 1);

        // Left Brand Stylized "K" Icon Badge + Menu Button
        let logo_box_x = 10;
        let logo_box_y = top_h / 2 - 14;
        canvas.fill_rounded_rect(logo_box_x, logo_box_y, 28, 28, 6, [0x14, 0x1C, 0x2C]);
        canvas.stroke_rounded_rect(logo_box_x, logo_box_y, 28, 28, 6, [0x26, 0x36, 0x50], 1);
        canvas.draw_stylized_k_logo(logo_box_x + 6, logo_box_y + 6, [0x00, 0xE5, 0xFF]);

        let menu_x = 44;
        let menu_w = 48;
        canvas.fill_rounded_rect(menu_x, top_h / 2 - 12, menu_w, 24, 4, [0x15, 0x1D, 0x2C]);
        canvas.stroke_rounded_rect(menu_x, top_h / 2 - 12, menu_w, 24, 4, [0x26, 0x36, 0x50], 1);
        // Menu burger lines icon
        canvas.draw_line(
            menu_x + 8,
            top_h / 2 - 4,
            menu_x + 16,
            top_h / 2 - 4,
            [0x94, 0xA3, 0xB8],
            1,
        );
        canvas.draw_line(
            menu_x + 8,
            top_h / 2,
            menu_x + 16,
            top_h / 2,
            [0x94, 0xA3, 0xB8],
            1,
        );
        canvas.draw_line(
            menu_x + 8,
            top_h / 2 + 4,
            menu_x + 16,
            top_h / 2 + 4,
            [0x94, 0xA3, 0xB8],
            1,
        );
        canvas.draw_text_smooth(menu_x + 20, top_h / 2 - 4, "Menu", [0xD0, 0xE0, 0xF0]);

        // Transport Stats Pill Group: BPM, KEY, SIG, CPU
        let stats_x = menu_x + menu_w + 12;
        let stats_w = 172;
        canvas.fill_rounded_rect(stats_x, top_h / 2 - 15, stats_w, 30, 4, [0x12, 0x18, 0x26]);
        canvas.stroke_rounded_rect(
            stats_x,
            top_h / 2 - 15,
            stats_w,
            30,
            4,
            [0x22, 0x30, 0x48],
            1,
        );

        // BPM
        canvas.draw_text_smooth(stats_x + 6, top_h / 2 - 12, "BPM", [0x64, 0x74, 0x8B]);
        canvas.draw_text_smooth(
            stats_x + 6,
            top_h / 2,
            &format!("{:.2}", self.top_bar_state.bpm),
            [0x00, 0xE5, 0xFF],
        );
        canvas.draw_line(
            stats_x + 48,
            top_h / 2 - 11,
            stats_x + 48,
            top_h / 2 + 11,
            [0x1C, 0x28, 0x3E],
            1,
        );

        // KEY
        canvas.draw_text_smooth(stats_x + 54, top_h / 2 - 12, "KEY", [0x64, 0x74, 0x8B]);
        canvas.draw_text_smooth(
            stats_x + 54,
            top_h / 2,
            &self.top_bar_state.key_signature,
            [0x00, 0xE5, 0xFF],
        );
        canvas.draw_line(
            stats_x + 84,
            top_h / 2 - 11,
            stats_x + 84,
            top_h / 2 + 11,
            [0x1C, 0x28, 0x3E],
            1,
        );

        // SIG
        canvas.draw_text_smooth(stats_x + 90, top_h / 2 - 12, "SIG", [0x64, 0x74, 0x8B]);
        canvas.draw_text_smooth(
            stats_x + 90,
            top_h / 2,
            &self.top_bar_state.time_signature,
            [0x00, 0xE5, 0xFF],
        );
        canvas.draw_line(
            stats_x + 120,
            top_h / 2 - 11,
            stats_x + 120,
            top_h / 2 + 11,
            [0x1C, 0x28, 0x3E],
            1,
        );

        // CPU
        canvas.draw_text_smooth(stats_x + 126, top_h / 2 - 12, "CPU", [0x64, 0x74, 0x8B]);
        canvas.draw_text_smooth(
            stats_x + 126,
            top_h / 2,
            &format!("{:.0}%", self.top_bar_state.cpu_percent),
            [0x00, 0xE5, 0xFF],
        );
        // CPU Mini meter bar
        canvas.fill_rect(stats_x + 152, top_h / 2 + 3, 14, 4, [0x08, 0x0E, 0x18]);
        canvas.fill_rect(stats_x + 152, top_h / 2 + 3, 4, 4, [0x00, 0xE5, 0xFF]);

        // Transport Controls Container
        let t_btn_x = stats_x + stats_w + 12;
        let btn_size = 28;
        let btn_y = top_h / 2 - btn_size / 2;

        // Group container
        canvas.fill_rounded_rect(t_btn_x, btn_y, 148, btn_size, 4, [0x12, 0x18, 0x26]);
        canvas.stroke_rounded_rect(t_btn_x, btn_y, 148, btn_size, 4, [0x22, 0x30, 0x48], 1);

        // Play (Solid Cyan Button)
        canvas.fill_rounded_rect(t_btn_x + 2, btn_y + 2, 26, 24, 3, [0x00, 0xE5, 0xFF]);
        canvas.draw_play_icon(t_btn_x + 11, btn_y + 8, 10, [0x00, 0x00, 0x00]);

        // Pause
        canvas.draw_pause_icon(t_btn_x + 38, btn_y + 8, 10, [0x94, 0xA3, 0xB8]);

        // Record (Red Dot)
        canvas.draw_circle_filled(t_btn_x + 68, btn_y + 14, 5, [0xEF, 0x44, 0x44]);

        // Stop
        canvas.fill_rect(t_btn_x + 94, btn_y + 9, 9, 9, [0x94, 0xA3, 0xB8]);

        // Loop Toggle
        canvas.draw_loop_icon(t_btn_x + 120, btn_y + 8, [0x00, 0xE5, 0xFF]);

        // View Mode Switcher Tabs (Right side of Top Bar)
        let tab_w = (width as f32 * 0.058).clamp(58.0, 76.0) as usize;
        let tabs = [
            ("MIXER", false),
            ("MODULAR", false),
            ("PIANO ROLL", false),
            ("ARRANGER", true),
        ];
        let mut min_tab_x = width - 16;
        for (i, (t_name, is_active)) in tabs.iter().enumerate() {
            let tx = width - 16 - (i + 1) * (tab_w + 6);
            if tx < min_tab_x {
                min_tab_x = tx;
            }
            if *is_active {
                canvas.fill_rounded_rect(tx, top_h / 2 - 13, tab_w, 26, 4, [0x10, 0x2A, 0x42]);
                canvas.stroke_rounded_rect(tx, top_h / 2 - 13, tab_w, 26, 4, [0x00, 0xE5, 0xFF], 1);
                let text_offset = (tab_w.saturating_sub(t_name.len() * 6)) / 2;
                canvas.draw_text_smooth(
                    tx + text_offset,
                    top_h / 2 - 4,
                    t_name,
                    [0x00, 0xE5, 0xFF],
                );
            } else {
                canvas.fill_rounded_rect(tx, top_h / 2 - 13, tab_w, 26, 4, [0x14, 0x1C, 0x2C]);
                canvas.stroke_rounded_rect(tx, top_h / 2 - 13, tab_w, 26, 4, [0x26, 0x36, 0x4C], 1);
                let text_offset = (tab_w.saturating_sub(t_name.len() * 6)) / 2;
                canvas.draw_text_smooth(
                    tx + text_offset,
                    top_h / 2 - 4,
                    t_name,
                    [0x94, 0xA3, 0xB8],
                );
            }
        }

        // Master Volume VU Meter (Adaptive placement between transport buttons and mode tabs)
        let vu_x = t_btn_x + 160;
        if min_tab_x > vu_x + 70 {
            let avail_vu_w = (min_tab_x - vu_x - 18).min(160);
            canvas.draw_text_smooth(
                vu_x,
                top_h / 2 - 12,
                "Master Vol VU Meters",
                [0x94, 0xA3, 0xB8],
            );
            if vu_x + 120 < min_tab_x {
                canvas.draw_text_smooth(vu_x + 116, top_h / 2 - 12, "+1.2dB", [0x00, 0xE5, 0xFF]);
            }

            // Dual stereo gradient meter
            let g1 = (avail_vu_w as f32 * 0.55) as usize;
            let g2 = (avail_vu_w as f32 * 0.20) as usize;
            let g3 = (avail_vu_w as f32 * 0.15) as usize;
            let g4 = avail_vu_w.saturating_sub(g1 + g2 + g3);

            for m_y in [top_h / 2, top_h / 2 + 6] {
                canvas.fill_rounded_rect(vu_x, m_y, avail_vu_w, 4, 2, [0x08, 0x0E, 0x18]);
                // Green (0..55%)
                canvas.fill_rect(vu_x, m_y, g1, 4, [0x10, 0xB9, 0x81]);
                // Yellow (55..75%)
                canvas.fill_rect(vu_x + g1, m_y, g2, 4, [0xEA, 0xB3, 0x08]);
                // Orange (75..90%)
                canvas.fill_rect(vu_x + g1 + g2, m_y, g3, 4, [0xF9, 0x73, 0x16]);
                // Pink / Red (90..100%)
                canvas.fill_rect(vu_x + g1 + g2 + g3, m_y, g4, 4, [0xEC, 0x48, 0x99]);
            }
        }

        // ==========================================
        // 3. Far Left Activity Bar (Icon Strip)
        // ==========================================
        canvas.fill_rect(0, top_h, dock_w, height - top_h, [0x0A, 0x0E, 0x17]);
        canvas.draw_line(dock_w - 1, top_h, dock_w - 1, height, [0x1C, 0x26, 0x3A], 1);

        // Top activity icons: 0: Browser, 1: Faders/Mixer, 2: Modular, 3: Wave, 4: Play clip
        let top_icons_y = [top_h + 10, top_h + 44, top_h + 78, top_h + 112, top_h + 146];
        for (i, &iy) in top_icons_y.iter().enumerate() {
            if iy + 26 < bottom_dock_top {
                let ix = dock_w / 2;
                if i == 0 {
                    // Active Browser Icon with glowing cyan frame
                    canvas.fill_rounded_rect(dock_w / 2 - 13, iy, 26, 26, 4, [0x10, 0x2A, 0x40]);
                    canvas.stroke_rounded_rect(
                        dock_w / 2 - 13,
                        iy,
                        26,
                        26,
                        4,
                        [0x00, 0xE5, 0xFF],
                        1,
                    );
                    canvas.draw_activity_icon(0, ix, iy + 13, [0x00, 0xE5, 0xFF]);
                } else {
                    canvas.draw_activity_icon(i, ix, iy + 13, [0x64, 0x74, 0x8B]);
                }
            }
        }
        // Bottom activity icons: Routing, Lightbulb, Settings, Trash
        let bot_icons_y = [
            height.saturating_sub(110),
            height.saturating_sub(82),
            height.saturating_sub(54),
            height.saturating_sub(26),
        ];
        for (i, &iy) in bot_icons_y.iter().enumerate() {
            if iy < height - 6 {
                let ix = dock_w / 2;
                canvas.draw_activity_icon(5 + i, ix, iy + 10, [0x64, 0x74, 0x8B]);
            }
        }

        // ==========================================
        // 4. Left Collapsible Asset Browser
        // ==========================================
        let browser_x = dock_w;
        canvas.fill_rect(
            browser_x,
            top_h,
            browser_w,
            height - top_h,
            [0x0E, 0x13, 0x20],
        );
        canvas.draw_line(
            browser_x + browser_w - 1,
            top_h,
            browser_x + browser_w - 1,
            height,
            [0x1C, 0x26, 0x3A],
            1,
        );

        // Header
        canvas.draw_text_smooth(
            browser_x + 12,
            top_h + 12,
            "Asset Browser",
            [0xF1, 0xF5, 0xF9],
        );
        canvas.draw_text_smooth(
            browser_x + browser_w - 18,
            top_h + 12,
            "v",
            [0x94, 0xA3, 0xB8],
        );

        // Categories
        let categories = [
            ("Instruments", false, 0),
            ("Audio FX", false, 1),
            ("MIDI FX", false, 2),
            ("Samples", true, 3),
        ];
        let mut cat_y = top_h + 36;
        for (name, is_sel, icon_type) in categories {
            if is_sel {
                // Highlighted Samples category with rich warm amber container
                canvas.fill_rounded_rect(
                    browser_x + 6,
                    cat_y,
                    browser_w - 12,
                    24,
                    4,
                    [0x3D, 0x26, 0x08],
                );
                canvas.stroke_rounded_rect(
                    browser_x + 6,
                    cat_y,
                    browser_w - 12,
                    24,
                    4,
                    [0xF5, 0x9E, 0x0B],
                    1,
                );
                canvas.draw_category_icon(
                    icon_type,
                    browser_x + 14,
                    cat_y + 12,
                    [0xF5, 0x9E, 0x0B],
                );
                canvas.draw_text_smooth(browser_x + 28, cat_y + 5, name, [0xF5, 0x9E, 0x0B]);
            } else {
                canvas.draw_category_icon(
                    icon_type,
                    browser_x + 14,
                    cat_y + 12,
                    [0x94, 0xA3, 0xB8],
                );
                canvas.draw_text_smooth(browser_x + 28, cat_y + 5, name, [0x94, 0xA3, 0xB8]);
            }
            cat_y += 28;
        }

        // Subtree Folders & Files
        cat_y += 4;
        let tree_items = [
            (">  Drums", true, [0xF5, 0x9E, 0x0B]),
            (">  Synths", true, [0xF5, 0x9E, 0x0B]),
            (">  Bass", true, [0xF5, 0x9E, 0x0B]),
            ("    TR-808 Kit...", false, [0xC8, 0xD7, 0xEB]),
            ("    Audit.midi", false, [0xC8, 0xD7, 0xEB]),
            ("    Sample..midi", false, [0xC8, 0xD7, 0xEB]),
            ("    Banan-feorturo...", false, [0x64, 0x74, 0x8B]),
            ("    Pads kiinods.o...", false, [0x64, 0x74, 0x8B]),
            ("    Synths Holsch...", false, [0x64, 0x74, 0x8B]),
            ("    Sample.Phops...", false, [0x64, 0x74, 0x8B]),
        ];
        for (item_name, is_folder, item_col) in tree_items {
            if cat_y + 14 < height - 10 {
                if is_folder {
                    canvas.draw_folder_icon(browser_x + 12, cat_y + 6, [0xF5, 0x9E, 0x0B]);
                    canvas.draw_text_smooth(browser_x + 24, cat_y, item_name, item_col);
                } else {
                    canvas.draw_doc_icon(browser_x + 14, cat_y + 6, [0x64, 0x74, 0x8B]);
                    canvas.draw_text_smooth(browser_x + 24, cat_y, item_name, item_col);
                }
                cat_y += 18;
            }
        }

        // ==========================================
        // 5. Right Collapsible Inspector Sidebar
        // ==========================================
        let insp_x = width - insp_w;
        canvas.fill_rect(insp_x, top_h, insp_w, height - top_h, [0x0E, 0x13, 0x20]);
        canvas.draw_line(insp_x, top_h, insp_x, height, [0x1C, 0x26, 0x3A], 1);

        // Header
        canvas.draw_text_smooth(insp_x + 12, top_h + 12, "Inspector", [0xF1, 0xF5, 0xF9]);

        // Target Box
        canvas.fill_rounded_rect(
            insp_x + 10,
            top_h + 34,
            insp_w - 20,
            24,
            4,
            [0x14, 0x1C, 0x2C],
        );
        canvas.stroke_rounded_rect(
            insp_x + 10,
            top_h + 34,
            insp_w - 20,
            24,
            4,
            [0x26, 0x36, 0x50],
            1,
        );
        canvas.draw_text_smooth(
            insp_x + 18,
            top_h + 40,
            &self.inspector_state.target_name,
            [0x00, 0xE5, 0xFF],
        );

        // Properties Section
        let prop_y = top_h + 68;
        canvas.draw_text_smooth(insp_x + 12, prop_y, "Properties", [0xC8, 0xD7, 0xEB]);
        canvas.draw_text_smooth(insp_x + insp_w - 20, prop_y, "^", [0x64, 0x74, 0x8B]);

        // Gain Fader
        let gain_y = prop_y + 18;
        canvas.draw_text_smooth(insp_x + 12, gain_y, "Gain Fader", [0x94, 0xA3, 0xB8]);
        canvas.draw_text_smooth(
            insp_x + insp_w - 48,
            gain_y,
            &format!("{:.1}dB", self.inspector_state.gain_db),
            [0x00, 0xE5, 0xFF],
        );

        // Gain Slider track & thumb
        canvas.fill_rounded_rect(
            insp_x + 12,
            gain_y + 14,
            insp_w - 24,
            4,
            2,
            [0x08, 0x0E, 0x18],
        );
        let gain_norm = ((self.inspector_state.gain_db + 36.0) / 48.0).clamp(0.0, 1.0);
        let g_thumb_x = insp_x + 12 + (gain_norm * (insp_w - 32) as f32) as usize;
        canvas.draw_circle_filled(g_thumb_x + 4, gain_y + 16, 5, [0x00, 0xE5, 0xFF]);

        // Pan Fader
        let pan_y = gain_y + 28;
        canvas.draw_text_smooth(insp_x + 12, pan_y, "Pan", [0x94, 0xA3, 0xB8]);
        canvas.draw_text_smooth(insp_x + insp_w - 24, pan_y, "C", [0x00, 0xE5, 0xFF]);

        canvas.fill_rounded_rect(
            insp_x + 12,
            pan_y + 14,
            insp_w - 24,
            4,
            2,
            [0x08, 0x0E, 0x18],
        );
        let p_thumb_x = insp_x
            + 12
            + ((self.inspector_state.pan_val + 1.0) * 0.5 * (insp_w - 32) as f32) as usize;
        canvas.draw_circle_filled(p_thumb_x + 4, pan_y + 16, 5, [0xC8, 0xD7, 0xEB]);

        // Mute / Solo / Arm Quick Buttons
        let btn_row_y = pan_y + 28;
        let b_w = ((insp_w - 36) / 3).max(36);
        // Mute
        canvas.fill_rounded_rect(insp_x + 12, btn_row_y, b_w, 22, 4, [0x16, 0x20, 0x32]);
        canvas.stroke_rounded_rect(insp_x + 12, btn_row_y, b_w, 22, 4, [0x26, 0x36, 0x50], 1);
        canvas.draw_text_smooth(
            insp_x + 12 + b_w / 2 - 10,
            btn_row_y + 5,
            "Mute",
            [0x94, 0xA3, 0xB8],
        );

        // Solo
        canvas.fill_rounded_rect(
            insp_x + 12 + b_w + 6,
            btn_row_y,
            b_w,
            22,
            4,
            [0x16, 0x20, 0x32],
        );
        canvas.stroke_rounded_rect(
            insp_x + 12 + b_w + 6,
            btn_row_y,
            b_w,
            22,
            4,
            [0x26, 0x36, 0x50],
            1,
        );
        canvas.draw_text_smooth(
            insp_x + 12 + b_w + 6 + b_w / 2 - 10,
            btn_row_y + 5,
            "Solo",
            [0x94, 0xA3, 0xB8],
        );

        // Arm (Active Red)
        canvas.fill_rounded_rect(
            insp_x + 12 + (b_w + 6) * 2,
            btn_row_y,
            b_w,
            22,
            4,
            [0x4A, 0x16, 0x1E],
        );
        canvas.stroke_rounded_rect(
            insp_x + 12 + (b_w + 6) * 2,
            btn_row_y,
            b_w,
            22,
            4,
            [0xEF, 0x44, 0x44],
            1,
        );
        canvas.draw_text_smooth(
            insp_x + 12 + (b_w + 6) * 2 + b_w / 2 - 8,
            btn_row_y + 5,
            "Arm",
            [0xEF, 0x44, 0x44],
        );

        // Microtonal Tuning Section
        let micro_y = btn_row_y + 32;
        canvas.draw_line(
            insp_x + 8,
            micro_y,
            insp_x + insp_w - 8,
            micro_y,
            [0x1C, 0x26, 0x3A],
            1,
        );
        canvas.draw_text_smooth(
            insp_x + 12,
            micro_y + 8,
            "Microtonal Tuning",
            [0xC8, 0xD7, 0xEB],
        );
        canvas.draw_text_smooth(insp_x + insp_w - 20, micro_y + 8, "v", [0x64, 0x74, 0x8B]);

        // Scale dropdown pill
        let scale_y = micro_y + 24;
        canvas.draw_text_smooth(insp_x + 12, scale_y, "Scale", [0x94, 0xA3, 0xB8]);
        canvas.fill_rounded_rect(
            insp_x + 46,
            scale_y - 3,
            insp_w - 58,
            20,
            3,
            [0x14, 0x1C, 0x2C],
        );
        canvas.stroke_rounded_rect(
            insp_x + 46,
            scale_y - 3,
            insp_w - 58,
            20,
            3,
            [0x26, 0x36, 0x50],
            1,
        );
        canvas.draw_text_smooth(
            insp_x + 50,
            scale_y + 2,
            "A Minor Pentatonic",
            [0x00, 0xE5, 0xFF],
        );

        // Ratio Grid Boxes
        let ratio_y = scale_y + 24;
        let r_box_w = ((insp_w - 36) / 3).max(36);
        let r_boxes = [("Ratio", "1:1"), ("Ratio", "1"), ("Octave", "-1")];
        for (i, (title, val)) in r_boxes.iter().enumerate() {
            let rx = insp_x + 12 + i * (r_box_w + 6);
            canvas.draw_text_smooth(rx + 4, ratio_y, title, [0x64, 0x74, 0x8B]);
            canvas.fill_rounded_rect(rx, ratio_y + 12, r_box_w, 20, 3, [0x14, 0x1C, 0x2C]);
            canvas.draw_text_smooth(rx + r_box_w / 2 - 8, ratio_y + 16, val, [0xF1, 0xF5, 0xF9]);
        }

        self.render_snapshot_canvas_and_rack(
            &mut canvas,
            height,
            top_h,
            browser_x,
            browser_w,
            insp_x,
            bottom_dock_top,
        );

        save_png_file(path, width, height, &canvas.pixels)
    }
}
