use super::snapshot_canvas::SnapshotCanvas;
use super::*;

impl AwardWinningGuiView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_snapshot_canvas_and_rack(
        &self,
        canvas: &mut SnapshotCanvas,
        height: usize,
        top_h: usize,
        browser_x: usize,
        browser_w: usize,
        insp_x: usize,
        bottom_dock_top: usize,
    ) {
        // ==========================================
        // 6. Main Center Arranger Canvas
        // ==========================================
        let canvas_left = browser_x + browser_w;
        let canvas_right = insp_x;
        let canvas_w = canvas_right - canvas_left;
        let ruler_h = 32;

        // Toolbar Above Ruler: '+' Track button, Snap, Tools
        canvas.fill_rect(canvas_left, top_h, canvas_w, ruler_h, [0x10, 0x16, 0x24]);
        canvas.draw_line(
            canvas_left,
            top_h + ruler_h - 1,
            canvas_right,
            top_h + ruler_h - 1,
            [0x1E, 0x28, 0x3E],
            1,
        );

        // '+' Button
        canvas.fill_rounded_rect(canvas_left + 8, top_h + 5, 22, 22, 3, [0x18, 0x22, 0x36]);
        canvas.stroke_rounded_rect(canvas_left + 8, top_h + 5, 22, 22, 3, [0x28, 0x38, 0x54], 1);
        canvas.draw_text_smooth(canvas_left + 15, top_h + 9, "+", [0x00, 0xE5, 0xFF]);

        // Snap and Split tool icons
        canvas.draw_text_smooth(canvas_left + 38, top_h + 9, "#", [0x94, 0xA3, 0xB8]);
        canvas.draw_text_smooth(canvas_left + 54, top_h + 9, "[ ]", [0x94, 0xA3, 0xB8]);

        // Ruler Numbers & Timeline
        let track_head_w = (canvas_w as f32 * 0.22).clamp(95.0, 135.0) as usize;
        let timeline_x = canvas_left + track_head_w;
        let timeline_w = (canvas_right - timeline_x) as f32;
        let ppb = timeline_w / 18.0;

        // Loop Bracket on Ruler (Bars 1..9)
        let l_x1 = timeline_x + (self.loop_start_beat * ppb) as usize;
        let l_x2 = timeline_x + (self.loop_end_beat * ppb) as usize;
        let l_x2_clamped = l_x2.min(canvas_right - 4);
        if l_x2_clamped > l_x1 {
            canvas.fill_rounded_rect(
                l_x1,
                top_h + 4,
                l_x2_clamped - l_x1,
                ruler_h - 8,
                2,
                [0x0E, 0x30, 0x4C],
            );
            canvas.draw_line(
                l_x1,
                top_h + 4,
                l_x1,
                top_h + ruler_h - 4,
                [0x00, 0xE5, 0xFF],
                2,
            );
            canvas.draw_line(
                l_x2_clamped,
                top_h + 4,
                l_x2_clamped,
                top_h + ruler_h - 4,
                [0x00, 0xE5, 0xFF],
                2,
            );
        }

        // Major Ruler Markers (1, 5, 7, 9, 11, 13, 15, 17) & Sub-ticks
        for bar in 1..=17 {
            let bx = timeline_x + ((bar - 1) as f32 * ppb) as usize;
            if bx < canvas_right - 10 {
                let is_major = bar == 1
                    || bar == 5
                    || bar == 7
                    || bar == 9
                    || bar == 11
                    || bar == 13
                    || bar == 15
                    || bar == 17;
                canvas.draw_line(
                    bx,
                    top_h + 16,
                    bx,
                    top_h + ruler_h - 1,
                    [0x26, 0x36, 0x50],
                    1,
                );
                if is_major {
                    canvas.draw_text_smooth(
                        bx + 4,
                        top_h + 4,
                        &format!("{}", bar),
                        [0x00, 0xE5, 0xFF],
                    );
                }
                canvas.draw_text_smooth(
                    bx + 4,
                    top_h + 16,
                    &format!("{}", bar),
                    [0x64, 0x74, 0x8B],
                );
            }
        }

        // Arranger Track Lanes
        let num_tracks = self.tracks.len();
        let avail_track_h = bottom_dock_top - (top_h + ruler_h);
        let track_row_h = avail_track_h / num_tracks.max(1);

        for (t_idx, track) in self.tracks.iter().enumerate() {
            let ty = top_h + ruler_h + t_idx * track_row_h;
            let ty_end = ty + track_row_h;
            let is_sel = t_idx == self.selected_track_idx;

            // Track Header Box
            let h_bg = if is_sel {
                [0x16, 0x22, 0x38]
            } else {
                [0x0E, 0x14, 0x22]
            };
            canvas.fill_rect(canvas_left, ty, track_head_w, track_row_h, h_bg);
            canvas.draw_line(
                canvas_left,
                ty_end - 1,
                canvas_left + track_head_w,
                ty_end - 1,
                [0x1C, 0x26, 0x3A],
                1,
            );
            canvas.draw_line(
                canvas_left + track_head_w - 1,
                ty,
                canvas_left + track_head_w - 1,
                ty_end,
                [0x1C, 0x26, 0x3A],
                1,
            );

            // Left track color stripe
            canvas.fill_rect(canvas_left, ty, 3, track_row_h, track.color_rgb);

            // Track Index & Name
            canvas.draw_text_smooth(
                canvas_left + 6,
                ty + 7,
                &format!("{}", t_idx + 1),
                [0x64, 0x74, 0x8B],
            );
            canvas.draw_text_smooth(canvas_left + 18, ty + 7, &track.name, [0xF1, 0xF5, 0xF9]);

            // Mini Colored Gain Meter Gradient Pill & Status Icons
            if track_head_w > 85 {
                let pill_w = 28;
                let px = canvas_left + track_head_w - pill_w - 22;
                canvas.fill_rounded_rect(px, ty + 8, pill_w, 6, 2, [0x08, 0x0E, 0x16]);
                let fill_len = ((track.gain / 1.5).clamp(0.0, 1.0) * pill_w as f32) as usize;
                canvas.fill_rounded_rect(px, ty + 8, fill_len, 6, 2, track.color_rgb);

                // Mini channel routing/meter glyph icons
                canvas.draw_line(
                    canvas_left + track_head_w - 16,
                    ty + 7,
                    canvas_left + track_head_w - 16,
                    ty + 13,
                    [0x64, 0x74, 0x8B],
                    1,
                );
                canvas.draw_line(
                    canvas_left + track_head_w - 14,
                    ty + 8,
                    canvas_left + track_head_w - 10,
                    ty + 8,
                    [0x64, 0x74, 0x8B],
                    1,
                );
                canvas.draw_line(
                    canvas_left + track_head_w - 14,
                    ty + 10,
                    canvas_left + track_head_w - 10,
                    ty + 10,
                    [0x64, 0x74, 0x8B],
                    1,
                );
                canvas.draw_line(
                    canvas_left + track_head_w - 14,
                    ty + 12,
                    canvas_left + track_head_w - 10,
                    ty + 12,
                    [0x64, 0x74, 0x8B],
                    1,
                );
            }

            // Track Timeline Lane Background
            let lane_bg = if is_sel {
                [0x12, 0x1C, 0x2E]
            } else {
                [0x0A, 0x0E, 0x17]
            };
            canvas.fill_rect(
                timeline_x,
                ty,
                canvas_right - timeline_x,
                track_row_h,
                lane_bg,
            );
            canvas.draw_line(
                timeline_x,
                ty_end - 1,
                canvas_right,
                ty_end - 1,
                [0x16, 0x20, 0x32],
                1,
            );

            if is_sel {
                // Highlight border around selected track lane (Synth 1)
                canvas.stroke_rounded_rect(
                    timeline_x,
                    ty,
                    canvas_right - timeline_x,
                    track_row_h,
                    2,
                    [0x00, 0xE5, 0xFF],
                    1,
                );
            }

            // Bar grid lines across lane
            for bar in 1..=17 {
                let bx = timeline_x + ((bar - 1) as f32 * ppb) as usize;
                if bx < canvas_right {
                    canvas.draw_line(bx, ty, bx, ty_end - 1, [0x14, 0x1C, 0x2E], 1);
                }
            }

            // Clip Block
            let cx_start = timeline_x + (track.clip_start_beat * ppb) as usize;
            let cx_len = (track.clip_length_beats * ppb) as usize;
            let cx_end = (cx_start + cx_len).min(canvas_right - 4);

            if cx_end > cx_start + 8 {
                let clip_h = track_row_h.saturating_sub(4);
                let clip_y = ty + 2;

                // Soft glowing fill
                let mut soft_fill = track.color_rgb;
                soft_fill[0] = (soft_fill[0] as f32 * 0.18) as u8;
                soft_fill[1] = (soft_fill[1] as f32 * 0.18) as u8;
                soft_fill[2] = (soft_fill[2] as f32 * 0.18) as u8;
                canvas.fill_rounded_rect(cx_start, clip_y, cx_end - cx_start, clip_h, 4, soft_fill);
                canvas.stroke_rounded_rect(
                    cx_start,
                    clip_y,
                    cx_end - cx_start,
                    clip_h,
                    4,
                    track.color_rgb,
                    1,
                );

                // High-Fidelity DAW Clip Waveform / MIDI Rendering
                if track.is_audio {
                    let clip_w_px = cx_end - cx_start;
                    let mid_y = clip_y + clip_h / 2;
                    let max_amp = (clip_h / 2).saturating_sub(2);

                    if track.name == "Kick" {
                        // Dense audio waveform with sharp transients and decaying sub-bass body
                        for px in 0..clip_w_px {
                            let norm_beat = (px as f32 / (ppb.max(1.0) * 0.5)) % 1.0;
                            let transient = (-norm_beat * 6.0).exp() * 0.90;
                            let sub_tail = (norm_beat * 12.0 * std::f32::consts::PI).sin().abs()
                                * 0.35
                                * (1.0 - norm_beat);
                            let h = (max_amp as f32 * (transient + sub_tail).min(0.95)) as usize;
                            let cur_x = cx_start + px;
                            if cur_x < cx_end && h > 0 {
                                canvas.draw_line(
                                    cur_x,
                                    mid_y.saturating_sub(h),
                                    cur_x,
                                    mid_y + h,
                                    track.color_rgb,
                                    1,
                                );
                            }
                        }
                    } else if track.name == "Snare" {
                        // Continuous stereo snare audio recording with sharp transients on 2 and 4
                        for px in 0..clip_w_px {
                            let norm_beat = (px as f32 / (ppb.max(1.0) * 0.5)) % 1.0;
                            let hit_idx = (px as f32 / (ppb.max(1.0) * 0.5)) as usize;
                            let is_snare_hit = hit_idx % 2 == 1; // 2nd & 4th beats
                            let env = if is_snare_hit {
                                (-norm_beat * 3.8).exp() * 0.90 + (((px * 13) % 7) as f32 * 0.02)
                            } else {
                                0.12 * (norm_beat * 16.0 * std::f32::consts::PI).sin().abs()
                                    + (((px * 7) % 5) as f32 * 0.02)
                            };
                            let h = (max_amp as f32 * env.min(0.95)) as usize;
                            let cur_x = cx_start + px;
                            if cur_x < cx_end && h > 0 {
                                canvas.draw_line(
                                    cur_x,
                                    mid_y.saturating_sub(h),
                                    cur_x,
                                    mid_y + h,
                                    track.color_rgb,
                                    1,
                                );
                            }
                        }
                    } else if track.name == "HiHats" {
                        // 16th-note hat bursts with crisp transients
                        for px in 0..clip_w_px {
                            let norm_16th = (px as f32 / (ppb.max(1.0) * 0.25)) % 1.0;
                            let tick_idx = (px as f32 / (ppb.max(1.0) * 0.25)) as usize;
                            let vel = if tick_idx.is_multiple_of(4) {
                                0.85
                            } else if tick_idx.is_multiple_of(2) {
                                0.60
                            } else {
                                0.40
                            };
                            let env =
                                (-norm_16th * 4.2).exp() * vel + (((px * 11) % 5) as f32 * 0.015);
                            let h = (max_amp as f32 * env.min(0.95)) as usize;
                            let cur_x = cx_start + px;
                            if cur_x < cx_end && h > 0 {
                                canvas.draw_line(
                                    cur_x,
                                    mid_y.saturating_sub(h),
                                    cur_x,
                                    mid_y + h,
                                    track.color_rgb,
                                    1,
                                );
                            }
                        }
                    } else {
                        // Pads: Lush continuous swelling audio waveform with rich modulation
                        for px in 0..clip_w_px {
                            let norm = px as f32 / clip_w_px.max(1) as f32;
                            let swell =
                                (norm * 3.0 * std::f32::consts::PI).sin().abs() * 0.55 + 0.30;
                            let texture = (norm * 36.0 * std::f32::consts::PI).sin().abs() * 0.22;
                            let h = (max_amp as f32 * (swell + texture).min(0.95)) as usize;
                            let cur_x = cx_start + px;
                            if cur_x < cx_end && h > 0 {
                                canvas.draw_line(
                                    cur_x,
                                    mid_y.saturating_sub(h),
                                    cur_x,
                                    mid_y + h,
                                    track.color_rgb,
                                    1,
                                );
                            }
                        }
                    }
                } else {
                    // MIDI note blocks with rounded pill styling
                    let clip_w_px = cx_end - cx_start;
                    if track.name == "Bassline" {
                        // Bassline groove note blocks
                        let bass_notes = [
                            (0.0, 1.2, 2),
                            (1.5, 0.8, 4),
                            (2.5, 1.0, 1),
                            (4.0, 1.2, 2),
                            (5.5, 0.8, 5),
                            (6.5, 1.0, 1),
                            (8.0, 1.2, 2),
                            (9.5, 0.8, 4),
                            (10.5, 1.0, 1),
                            (12.0, 1.2, 2),
                            (13.5, 0.8, 5),
                        ];
                        for (st_b, len_b, pitch) in bass_notes {
                            let nx = cx_start + (st_b * clip_w_px as f32 / 16.0) as usize;
                            let nw = ((len_b * clip_w_px as f32 / 16.0) as usize).max(8);
                            let ny = clip_y + 4 + pitch * 3;
                            if nx + nw <= cx_end && ny + 4 <= clip_y + clip_h {
                                canvas.fill_rounded_rect(nx, ny, nw, 4, 2, track.color_rgb);
                            }
                        }
                    } else if track.name == "Synth 1" {
                        // Lead melody note blocks
                        let lead_notes = [
                            (0.0, 2.0, 2),
                            (2.5, 1.5, 4),
                            (4.5, 2.5, 1),
                            (7.5, 1.5, 3),
                            (9.5, 2.0, 5),
                            (12.0, 3.0, 2),
                        ];
                        for (st_b, len_b, pitch) in lead_notes {
                            let nx = cx_start + (st_b * clip_w_px as f32 / 16.0) as usize;
                            let nw = ((len_b * clip_w_px as f32 / 16.0) as usize).max(10);
                            let ny = clip_y + 4 + pitch * 3;
                            if nx + nw <= cx_end && ny + 4 <= clip_y + clip_h {
                                canvas.fill_rounded_rect(nx, ny, nw, 4, 2, [0x00, 0xE5, 0xFF]);
                            }
                        }
                    } else if track.name == "Arp" {
                        // Ascending 16th-note arpeggiator staircases
                        let num_steps = 24;
                        for s in 0..num_steps {
                            let nx = cx_start
                                + (s as f32 * clip_w_px as f32 / num_steps as f32) as usize;
                            let nw = (clip_w_px / num_steps).max(4);
                            let pitch = 6 - (s % 6);
                            let ny = clip_y + 3 + pitch * 3;
                            if nx + nw <= cx_end && ny + 3 <= clip_y + clip_h {
                                canvas.fill_rounded_rect(
                                    nx,
                                    ny,
                                    nw.saturating_sub(1),
                                    3,
                                    1,
                                    track.color_rgb,
                                );
                            }
                        }
                    } else {
                        // Vocals / Other MIDI
                        let vocal_notes = [
                            (0.0, 1.0, 3),
                            (1.2, 1.0, 2),
                            (2.4, 1.5, 4),
                            (4.2, 0.8, 3),
                            (5.2, 1.8, 1),
                            (7.5, 1.2, 3),
                        ];
                        for (st_b, len_b, pitch) in vocal_notes {
                            let nx = cx_start + (st_b * clip_w_px as f32 / 10.0) as usize;
                            let nw = ((len_b * clip_w_px as f32 / 10.0) as usize).max(8);
                            let ny = clip_y + 4 + pitch * 3;
                            if nx + nw <= cx_end && ny + 3 <= clip_y + clip_h {
                                canvas.fill_rounded_rect(nx, ny, nw, 3, 1, track.color_rgb);
                            }
                        }
                    }
                }
            }
        }

        // Glowing Cyan Playhead Line (Spans entire height of Arranger)
        let playhead_x = timeline_x + (self.playhead_beat * ppb) as usize;
        if playhead_x < canvas_right {
            // Glow halo
            canvas.draw_line(
                playhead_x - 1,
                top_h,
                playhead_x - 1,
                bottom_dock_top,
                [0x0C, 0x48, 0x64],
                1,
            );
            canvas.draw_line(
                playhead_x + 1,
                top_h,
                playhead_x + 1,
                bottom_dock_top,
                [0x0C, 0x48, 0x64],
                1,
            );
            // Core bright line
            canvas.draw_line(
                playhead_x,
                top_h,
                playhead_x,
                bottom_dock_top,
                [0x00, 0xE5, 0xFF],
                2,
            );
            // Top Diamond handle
            canvas.fill_rounded_rect(playhead_x - 4, top_h + 2, 9, 14, 2, [0x00, 0xE5, 0xFF]);
        }

        // ==========================================
        // 7. Bottom Dock: Reusable Device Rack (5 Complete Modules)
        // ==========================================
        canvas.fill_rect(
            canvas_left,
            bottom_dock_top,
            canvas_w,
            height - bottom_dock_top,
            [0x0E, 0x14, 0x22],
        );
        canvas.draw_line(
            canvas_left,
            bottom_dock_top,
            canvas_right,
            bottom_dock_top,
            [0x1E, 0x28, 0x3E],
            1,
        );

        // Device Rack Header Bar
        let r_head_h = 28;
        canvas.draw_text_smooth(
            canvas_left + 10,
            bottom_dock_top + 8,
            "Device Rack",
            [0xF1, 0xF5, 0xF9],
        );

        // Power toggle & Device name
        canvas.draw_circle_filled(
            canvas_left + 88,
            bottom_dock_top + 13,
            4,
            [0x00, 0xE5, 0xFF],
        );
        canvas.draw_text_smooth(
            canvas_left + 98,
            bottom_dock_top + 8,
            &self.device_rack_state.device_name,
            [0x00, 0xE5, 0xFF],
        );

        // Reusable Pill badge
        canvas.fill_rounded_rect(
            canvas_right - 80,
            bottom_dock_top + 5,
            54,
            18,
            3,
            [0x16, 0x20, 0x32],
        );
        canvas.draw_text_smooth(
            canvas_right - 74,
            bottom_dock_top + 8,
            "Reusable",
            [0x94, 0xA3, 0xB8],
        );
        canvas.draw_text_smooth(
            canvas_right - 18,
            bottom_dock_top + 8,
            "v",
            [0x94, 0xA3, 0xB8],
        );

        // Device Body Modules Layout (5 Modules Proportional Distribution)
        let body_top = bottom_dock_top + r_head_h + 4;
        let body_h = height.saturating_sub(body_top + 8);
        let avail_body_w = canvas_w.saturating_sub(40);

        let m1_w = ((avail_body_w as f32 * 0.25).clamp(110.0, 200.0)) as usize;
        let m2_w = ((avail_body_w as f32 * 0.15).clamp(70.0, 120.0)) as usize;
        let m3_w = ((avail_body_w as f32 * 0.24).clamp(110.0, 180.0)) as usize;
        let m4_w = ((avail_body_w as f32 * 0.22).clamp(100.0, 170.0)) as usize;
        let m5_w = avail_body_w
            .saturating_sub(m1_w + m2_w + m3_w + m4_w + 32)
            .max(60);

        let mut mod_cx = canvas_left + 8;

        // Module 1: Rotary Knobs Box (2 rows x 3 cols)
        let mod1_x = mod_cx;
        canvas.fill_rounded_rect(mod1_x, body_top, m1_w, body_h, 4, [0x12, 0x18, 0x28]);
        canvas.stroke_rounded_rect(mod1_x, body_top, m1_w, body_h, 4, [0x22, 0x30, 0x48], 1);

        let knob_col_w = m1_w / 3;
        let knob_row_h = body_h / 2;
        let knobs = [
            (
                "Cutoff",
                "Cutoff",
                self.device_rack_state.cutoff,
                [0x00, 0xE5, 0xFF],
                0,
                0,
            ),
            (
                "Reso",
                "Reso",
                self.device_rack_state.resonance,
                [0xF5, 0x9E, 0x0B],
                1,
                0,
            ),
            (
                "Decay",
                "Decay",
                self.device_rack_state.decay,
                [0xF5, 0x9E, 0x0B],
                2,
                0,
            ),
            (
                "Decay",
                "Amt",
                self.device_rack_state.env_decay,
                [0x00, 0xE5, 0xFF],
                0,
                1,
            ),
            (
                "Amt",
                "Amt",
                self.device_rack_state.mod_amt,
                [0xF5, 0x9E, 0x0B],
                1,
                1,
            ),
            (
                "Drive",
                "Drive",
                self.device_rack_state.drive,
                [0xF5, 0x9E, 0x0B],
                2,
                1,
            ),
        ];
        let knob_rad = ((knob_col_w.min(knob_row_h) as f32 * 0.28).clamp(8.0, 13.0)) as usize;
        for (top_label, bot_label, val, ring_col, cx_idx, cy_idx) in knobs {
            let k_cx = mod1_x + cx_idx * knob_col_w + knob_col_w / 2;
            let k_cy = body_top + cy_idx * knob_row_h + knob_row_h / 2;
            canvas.draw_rotary_knob_dual(k_cx, k_cy, knob_rad, val, top_label, bot_label, ring_col);
        }
        mod_cx += m1_w + 8;

        // Module 2: Vertical Sliders (Osc Mix, Shape, Vol)
        let mod2_x = mod_cx;
        canvas.fill_rounded_rect(mod2_x, body_top, m2_w, body_h, 4, [0x12, 0x18, 0x28]);
        canvas.stroke_rounded_rect(mod2_x, body_top, m2_w, body_h, 4, [0x22, 0x30, 0x48], 1);

        let faders = [
            ("Osc Mix", self.device_rack_state.osc_mix, 0, "5.0ix"),
            ("Shape", self.device_rack_state.shape, 1, "Sol"),
            ("Vol", self.device_rack_state.volume, 2, "Vol"),
        ];
        let f_col_w = m2_w / 3;
        for (label, val, f_idx, bottom_readout) in faders {
            let fx = mod2_x + f_idx * f_col_w + f_col_w / 2;
            canvas.draw_vertical_fader(
                fx,
                body_top + 16,
                body_top + body_h - 22,
                val,
                label,
                bottom_readout,
            );
        }
        mod_cx += m2_w + 8;

        // Module 3: Real-Time CRT Oscilloscope Display with Multi-Harmonic Synth Glow
        let mod3_x = mod_cx;
        canvas.fill_rounded_rect(mod3_x, body_top, m3_w, body_h, 4, [0x08, 0x0E, 0x18]);
        canvas.stroke_rounded_rect(mod3_x, body_top, m3_w, body_h, 4, [0x22, 0x30, 0x48], 1);

        canvas.draw_text_smooth(mod3_x + 8, body_top + 8, "Oscilloscope", [0x94, 0xA3, 0xB8]);
        canvas.draw_text_smooth(mod3_x + m3_w - 18, body_top + 8, "~", [0x10, 0xB9, 0x81]);

        // CRT Screen Area
        let osc_y = body_top + 22;
        let osc_h = body_h.saturating_sub(28);
        canvas.fill_rect(
            mod3_x + 6,
            osc_y,
            m3_w.saturating_sub(12),
            osc_h,
            [0x04, 0x07, 0x0E],
        );

        // CRT Grid lines
        for gy in 1..4 {
            let y_line = osc_y + (gy * osc_h) / 4;
            canvas.draw_line(
                mod3_x + 6,
                y_line,
                mod3_x + m3_w.saturating_sub(6),
                y_line,
                [0x0E, 0x18, 0x26],
                1,
            );
        }

        // Phosphor Neon Multi-Harmonic Waveform with Bloom Glow
        let wave_pts = m3_w.saturating_sub(16);
        let mut osc_pts = Vec::with_capacity(wave_pts);
        for i in 0..wave_pts {
            let t = i as f32 / wave_pts.max(1) as f32;
            let sample = (t * 6.0 * std::f32::consts::PI).sin() * 0.45
                + (t * 18.0 * std::f32::consts::PI).sin() * 0.28
                + (t * 36.0 * std::f32::consts::PI).sin() * 0.16
                + (((i * 13) % 7) as f32 * 0.02 - 0.01);
            let px = mod3_x + 8 + i;
            let py = osc_y + osc_h / 2 - (sample * (osc_h as f32 * 0.42)) as usize;
            osc_pts.push((px, py));
        }

        // Layer 1: Ambient Green Glow Bloom
        for w in osc_pts.windows(2) {
            let (p1, p2) = (w[0], w[1]);
            canvas.draw_line(
                p1.0,
                p1.1.saturating_sub(1),
                p2.0,
                p2.1.saturating_sub(1),
                [0x06, 0x4E, 0x3B],
                3,
            );
            canvas.draw_line(p1.0, p1.1 + 1, p2.0, p2.1 + 1, [0x06, 0x4E, 0x3B], 3);
        }
        // Layer 2: Mid Neon Line
        for w in osc_pts.windows(2) {
            let (p1, p2) = (w[0], w[1]);
            canvas.draw_line(p1.0, p1.1, p2.0, p2.1, [0x10, 0xB9, 0x81], 2);
        }
        // Layer 3: High-Intensity Core
        for w in osc_pts.windows(2) {
            let (p1, p2) = (w[0], w[1]);
            canvas.draw_line(p1.0, p1.1, p2.0, p2.1, [0x86, 0xEF, 0xAC], 1);
        }

        mod_cx += m3_w + 8;

        // Module 4: Filter Frequency Response Curve with Cyan Area Fill
        let mod4_x = mod_cx;
        canvas.fill_rounded_rect(mod4_x, body_top, m4_w, body_h, 4, [0x12, 0x18, 0x28]);
        canvas.stroke_rounded_rect(mod4_x, body_top, m4_w, body_h, 4, [0x22, 0x30, 0x48], 1);
        canvas.draw_text_smooth(
            mod4_x + 8,
            body_top + 8,
            "Filter Frequency",
            [0x94, 0xA3, 0xB8],
        );

        let filt_y = body_top + 22;
        let filt_h = body_h.saturating_sub(28);
        canvas.fill_rect(
            mod4_x + 6,
            filt_y,
            m4_w.saturating_sub(12),
            filt_h,
            [0x06, 0x0C, 0x18],
        );

        // Filter response area
        let f_pts = m4_w.saturating_sub(16);
        let mut curve_pts = Vec::with_capacity(f_pts);
        for i in 0..f_pts {
            let t = i as f32 / f_pts.max(1) as f32;
            let gain = if t < 0.52 {
                0.72
            } else {
                0.72 * (-(t - 0.52) * 5.2).exp()
            };
            let px = mod4_x + 8 + i;
            let top_curve_y = filt_y + filt_h - (gain * filt_h as f32 * 0.85) as usize;
            curve_pts.push((px, top_curve_y));

            // Vertical gradient fill under curve
            let start_y = top_curve_y;
            let end_y = filt_y + filt_h - 2;
            let span = (end_y.saturating_sub(start_y)).max(1);
            for y_step in start_y..=end_y {
                let norm_depth = (y_step - start_y) as f32 / span as f32;
                let c_r = ((1.0 - norm_depth) * 0.0 + norm_depth * 6.0) as u8;
                let c_g = ((1.0 - norm_depth) * 110.0 + norm_depth * 18.0) as u8;
                let c_b = ((1.0 - norm_depth) * 160.0 + norm_depth * 32.0) as u8;
                canvas.set_pixel(px, y_step, [c_r, c_g, c_b]);
            }
        }

        // Draw filter response bright cyan top line
        for w in curve_pts.windows(2) {
            canvas.draw_line(w[0].0, w[0].1, w[1].0, w[1].1, [0x00, 0xE5, 0xFF], 2);
        }

        // Draggable Control Puck Nodes on Filter Curve
        let filter_pucks = [
            (0.18, 0.72),
            (0.38, 0.72),
            (0.52, 0.70),
            (0.68, 0.42),
            (0.88, 0.12),
        ];
        for &(nx, ny) in &filter_pucks {
            let px = mod4_x + 8 + (nx * (f_pts as f32)) as usize;
            let py = filt_y + filt_h - (ny * (filt_h as f32 * 0.85)) as usize;
            canvas.draw_circle_filled(px, py, 4, [0x00, 0xE5, 0xFF]);
            canvas.draw_circle_stroke(px, py, 4, [0xFF, 0xFF, 0xFF], 1);
        }
        mod_cx += m4_w + 8;

        // Module 5: LFO & Modulators
        let mod5_x = mod_cx;
        let final_m5_w = (canvas_right - mod5_x).min(m5_w).max(50);
        if mod5_x + final_m5_w <= canvas_right {
            canvas.fill_rounded_rect(mod5_x, body_top, final_m5_w, body_h, 4, [0x12, 0x18, 0x28]);
            canvas.stroke_rounded_rect(
                mod5_x,
                body_top,
                final_m5_w,
                body_h,
                4,
                [0x22, 0x30, 0x48],
                1,
            );

            canvas.draw_text_smooth(mod5_x + 8, body_top + 8, "LFO", [0x94, 0xA3, 0xB8]);
            canvas.draw_text_smooth(
                mod5_x + final_m5_w - 18,
                body_top + 8,
                "~",
                [0x00, 0xE5, 0xFF],
            );

            let lfo_knob_rad = ((final_m5_w as f32 * 0.16).clamp(7.0, 11.0)) as usize;
            let col1_x = mod5_x + final_m5_w / 4 + 2;
            let col2_x = mod5_x + (final_m5_w * 3) / 4 - 2;
            let row1_y = body_top + body_h / 4 + 4;
            let row2_y = body_top + (body_h * 3) / 4 - 2;

            canvas.draw_rotary_knob(
                col1_x,
                row1_y,
                lfo_knob_rad,
                self.device_rack_state.lfo_speed,
                "Min",
                [0x00, 0xE5, 0xFF],
            );
            canvas.draw_rotary_knob(
                col2_x,
                row1_y,
                lfo_knob_rad,
                0.35,
                "Wait",
                [0x94, 0xA3, 0xB8],
            );
            canvas.draw_rotary_knob(
                col1_x,
                row2_y,
                lfo_knob_rad,
                self.device_rack_state.lfo_depth,
                "Coom",
                [0x00, 0xE5, 0xFF],
            );
            canvas.draw_rotary_knob(
                col2_x,
                row2_y,
                lfo_knob_rad,
                0.50,
                "LFO",
                [0x94, 0xA3, 0xB8],
            );
        }
    }
}
