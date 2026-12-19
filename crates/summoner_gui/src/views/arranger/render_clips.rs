use super::*;

pub(super) struct TrackClipCtx<'a> {
    pub ppb: f32,
    pub grid_division: f64,
    pub playhead_beat: f64,
    pub loop_start_beat: f64,
    pub loop_end_beat: f64,
    pub bpm: f64,
    pub is_selected: bool,
    pub is_dimmed: bool,
    pub selected_track_id: &'a mut Option<u64>,
    pub navigation_target: &'a mut Option<ViewMode>,
    pub duplicate_clip_target: &'a mut Option<(u64, SequenceConfig)>,
    pub split_clip_target: &'a mut Option<(u64, SequenceConfig)>,
    pub clips_to_delete: &'a mut Vec<(u64, usize)>,
}

pub(super) fn render_track_clips(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    lane_rect: egui::Rect,
    track: &mut TrackConfig,
    state: &mut ArrangerState,
    ctx: &mut TrackClipCtx<'_>,
) {
    // Render Clip Blocks for all sequences on track
    let ctrl_d = ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::D));
    let track_id = track.id;
    let track_t_color = track_color(track);
    let track_is_collapsed = track.collapsed;
    let all_seqs = track.all_sequences_mut();

    for (seq_idx, seq) in all_seqs.into_iter().enumerate() {
        let start_x = lane_rect.left() + (seq.start_beat as f32 * ctx.ppb);
        let clip_beats = (seq.steps.len() as f64 * seq.step_division * seq.time_stretch).max(0.5);
        let clip_width = (clip_beats as f32 * ctx.ppb).max(30.0);

        let clip_rect = egui::Rect::from_min_size(
            egui::pos2(start_x, lane_rect.top() + 3.0),
            egui::vec2(clip_width, lane_rect.height() - 6.0),
        );

        let clip_id = ui.id().with(("clip", track_id, seq_idx));
        let clip_resp = ui.interact(clip_rect, clip_id, egui::Sense::click_and_drag());
        let is_clip_selected = state.selected_clips.contains(&(track_id, seq_idx));

        if clip_resp.dragged() {
            let delta_x = clip_resp.drag_delta().x;
            let delta_beats = (delta_x / ctx.ppb) as f64;
            seq.start_beat = (seq.start_beat + delta_beats).max(0.0);
        }
        if clip_resp.drag_stopped() {
            let div = ctx.grid_division.max(0.01);
            seq.start_beat = (seq.start_beat / div).round() * div;
        }

        if clip_resp.clicked() {
            *ctx.selected_track_id = Some(track_id);
            if !ui.input(|i| i.modifiers.shift) {
                state.selected_clips.clear();
            }
            state.selected_clips.insert((track_id, seq_idx));

            // Clip Split on Ctrl+Click (Step 429)
            if ui.input(|i| i.modifiers.ctrl) {
                if let Some(pos) = clip_resp.interact_pointer_pos() {
                    let split_beat = ((pos.x - clip_rect.left()) / ctx.ppb) as f64;
                    if let Some(new_seq) = split_clip_at(seq, split_beat) {
                        *ctx.split_clip_target = Some((track_id, new_seq));
                    }
                }
            }
        }

        let playhead_rel = ctx.playhead_beat - seq.start_beat;
        // S key shortcut to split selected clip at playhead
        let s_pressed = ui.input(|i| i.key_pressed(egui::Key::S) && !i.modifiers.ctrl);
        if is_clip_selected && s_pressed && playhead_rel > 0.0 && playhead_rel < clip_beats {
            if let Some(new_seq) = split_clip_at(seq, playhead_rel) {
                *ctx.split_clip_target = Some((track_id, new_seq));
            }
        }

        if ctx.is_selected && ctrl_d {
            let cloned = seq.duplicate();
            *ctx.duplicate_clip_target = Some((track_id, cloned));
        }

        if clip_resp.double_clicked() {
            *ctx.selected_track_id = Some(track_id);
            *ctx.navigation_target = Some(ViewMode::PianoRoll(track_id));
        }

        let mut dup_clip = false;
        let mut del_clip = false;

        clip_resp.context_menu(|ui| {
            if playhead_rel > 0.0
                && playhead_rel < clip_beats
                && ui.button("✂ Split at Playhead (S)").clicked()
            {
                if let Some(new_seq) = split_clip_at(seq, playhead_rel) {
                    *ctx.split_clip_target = Some((track_id, new_seq));
                }
                ui.close_menu();
            }
            if ui.button("🎹 Edit in Piano Roll").clicked() {
                *ctx.navigation_target = Some(ViewMode::PianoRoll(track_id));
                ui.close_menu();
            }
            if ui.button("📋 Duplicate Clip (Ctrl+D)").clicked() {
                dup_clip = true;
                ui.close_menu();
            }
            if ui.button("⏩ Duplicate to Next Bar").clicked() {
                // Step 441
                let mut dup = seq.duplicate();
                let end_beat = seq.start_beat + clip_beats;
                dup.start_beat = (end_beat / 4.0).ceil() * 4.0;
                *ctx.duplicate_clip_target = Some((track_id, dup));
                ui.close_menu();
            }
            if ui.button("🔁 Fill Loop Region").clicked() {
                // Step 442
                fill_loop_region(seq, ctx.loop_start_beat, ctx.loop_end_beat);
                ui.close_menu();
            }
            if ui.button("↩ Restore Clip (Reset Trim & Fades)").clicked() {
                // Step 588
                seq.restore();
                ui.close_menu();
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Gain:");
                ui.add(
                    egui::DragValue::new(&mut seq.gain)
                        .speed(0.05)
                        .range(0.0..=4.0),
                ); // Step 584
            });
            ui.horizontal(|ui| {
                ui.label("Pitch (st):");
                ui.add(
                    egui::DragValue::new(&mut seq.pitch_offset)
                        .speed(1.0)
                        .range(-24.0..=24.0),
                ); // Step 585
            });
            ui.horizontal(|ui| {
                ui.label("Trim Start:");
                ui.add(
                    egui::DragValue::new(&mut seq.trim_start)
                        .speed(0.1)
                        .range(0.0..=64.0),
                ); // Step 586
            });
            ui.horizontal(|ui| {
                ui.label("Trim End:");
                ui.add(
                    egui::DragValue::new(&mut seq.trim_end)
                        .speed(0.1)
                        .range(0.0..=64.0),
                ); // Step 586
            });
            ui.separator();
            if ui.button("🔄 Reverse Clip").clicked() {
                // Step 431
                seq.is_reversed = !seq.is_reversed;
                seq.steps.reverse();
                ui.close_menu();
            }
            if ui.button("🔊 Normalize Clip Peak").clicked() {
                // Step 433
                normalize_clip(seq);
                ui.close_menu();
            }
            if ui.button("✂ Trim Silence").clicked() {
                // Step 434
                trim_silence(seq);
                ui.close_menu();
            }
            if ui.button("✨ Make Unique").clicked() {
                seq.make_unique();
                ui.close_menu();
            }
            if ui.button("🎨 Electric Blue Color").clicked() {
                seq.clip_color = Some([26, 140, 255]);
                ui.close_menu();
            }
            if ui.button("🎨 Orange Color").clicked() {
                seq.clip_color = Some([255, 107, 43]);
                ui.close_menu();
            }
            if ui.button("🎨 Emerald Color").clicked() {
                seq.clip_color = Some([46, 204, 113]);
                ui.close_menu();
            }
            if ui.button("🗑 Delete Clip").clicked() {
                del_clip = true;
                ui.close_menu();
            }
        });

        if dup_clip {
            *ctx.duplicate_clip_target = Some((track_id, seq.duplicate()));
        }
        if del_clip {
            ctx.clips_to_delete.push((track_id, seq_idx));
        }

        // Render Clip Block Background & Envelope (Steps 426, 427, 428)
        let fill_color = if let Some(rgb) = seq.clip_color {
            egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2])
        } else if is_clip_selected {
            egui::Color32::from_rgb(40, 110, 200)
        } else if ctx.is_dimmed {
            egui::Color32::from_rgb(30, 40, 50)
        } else if ctx.is_selected {
            egui::Color32::from_rgb(40, 90, 160)
        } else {
            egui::Color32::from_rgb(35, 65, 110)
        };

        painter.rect_filled(clip_rect, 4.0, fill_color);
        let border_stroke = if is_clip_selected {
            egui::Stroke::new(2.0f32, egui::Color32::from_rgb(255, 230, 100))
        } else if seq.is_unique {
            egui::Stroke::new(2.0f32, egui::Color32::from_rgb(255, 200, 50))
        } else {
            egui::Stroke::new(1.5f32, track_t_color)
        };
        painter.rect_stroke(clip_rect, 4.0, border_stroke);

        // Trim shading (Step 587)
        if seq.trim_start > 0.0 {
            let trim_w = (seq.trim_start as f32 * ctx.ppb).min(clip_rect.width() * 0.5);
            let trim_rect =
                egui::Rect::from_min_size(clip_rect.min, egui::vec2(trim_w, clip_rect.height()));
            painter.rect_filled(trim_rect, 0.0, egui::Color32::from_black_alpha(160));
        }
        if seq.trim_end > 0.0 {
            let trim_w = (seq.trim_end as f32 * ctx.ppb).min(clip_rect.width() * 0.5);
            let trim_rect = egui::Rect::from_min_size(
                egui::pos2(clip_rect.right() - trim_w, clip_rect.top()),
                egui::vec2(trim_w, clip_rect.height()),
            );
            painter.rect_filled(trim_rect, 0.0, egui::Color32::from_black_alpha(160));
        }

        // Fade handles & Polygon gradient fill (Step 582)
        if seq.fade_in > 0.0 {
            let fade_w = (seq.fade_in as f32 * ctx.ppb).min(clip_rect.width() * 0.5);
            let pts = vec![
                clip_rect.left_bottom(),
                clip_rect.left_top(),
                egui::pos2(clip_rect.left() + fade_w, clip_rect.top()),
            ];
            painter.add(egui::Shape::convex_polygon(
                pts,
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 35),
                egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
            ));
        }
        if seq.fade_out > 0.0 {
            let fade_w = (seq.fade_out as f32 * ctx.ppb).min(clip_rect.width() * 0.5);
            let pts = vec![
                egui::pos2(clip_rect.right() - fade_w, clip_rect.top()),
                clip_rect.right_top(),
                clip_rect.right_bottom(),
            ];
            painter.add(egui::Shape::convex_polygon(
                pts,
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 35),
                egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
            ));
        }

        // Interactive fade drag handles (Step 582)
        if !track_is_collapsed {
            let fade_in_handle_rect = egui::Rect::from_center_size(
                egui::pos2(
                    clip_rect.left() + (seq.fade_in as f32 * ctx.ppb).min(clip_rect.width() * 0.5),
                    clip_rect.top() + 4.0,
                ),
                egui::vec2(10.0, 10.0),
            );
            let fade_in_resp = ui.interact(
                fade_in_handle_rect,
                clip_id.with("fade_in_h"),
                egui::Sense::drag(),
            );
            if fade_in_resp.dragged() {
                let delta_beats = (fade_in_resp.drag_delta().x / ctx.ppb) as f64;
                seq.fade_in = (seq.fade_in + delta_beats).clamp(0.0, clip_beats * 0.5);
            }
            if fade_in_resp.hovered() || seq.fade_in > 0.0 {
                painter.circle_filled(fade_in_handle_rect.center(), 3.5, egui::Color32::WHITE);
                painter.circle_stroke(
                    fade_in_handle_rect.center(),
                    4.5,
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(56, 189, 248)),
                );
            }

            let fade_out_handle_rect = egui::Rect::from_center_size(
                egui::pos2(
                    clip_rect.right()
                        - (seq.fade_out as f32 * ctx.ppb).min(clip_rect.width() * 0.5),
                    clip_rect.top() + 4.0,
                ),
                egui::vec2(10.0, 10.0),
            );
            let fade_out_resp = ui.interact(
                fade_out_handle_rect,
                clip_id.with("fade_out_h"),
                egui::Sense::drag(),
            );
            if fade_out_resp.dragged() {
                let delta_beats = (-fade_out_resp.drag_delta().x / ctx.ppb) as f64;
                seq.fade_out = (seq.fade_out + delta_beats).clamp(0.0, clip_beats * 0.5);
            }
            if fade_out_resp.hovered() || seq.fade_out > 0.0 {
                painter.circle_filled(fade_out_handle_rect.center(), 3.5, egui::Color32::WHITE);
                painter.circle_stroke(
                    fade_out_handle_rect.center(),
                    4.5,
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(56, 189, 248)),
                );
            }
        }

        // Clip Name, Gain/Pitch & Step Count Label (Steps 584, 585)
        let clip_label = seq.clip_name.as_deref().unwrap_or("Pattern");
        let rev_flag = if seq.is_reversed { " 🔄" } else { "" };
        let gain_str = if (seq.gain - 1.0).abs() > 0.01 {
            format!(" G:{:.1}x", seq.gain)
        } else {
            String::new()
        };
        let pitch_str = if seq.pitch_offset.abs() > 0.01 {
            format!(" P:{:+.0}st", seq.pitch_offset)
        } else {
            String::new()
        };
        if !track_is_collapsed {
            painter.text(
                egui::pos2(clip_rect.left() + 6.0, clip_rect.top() + 3.0),
                egui::Align2::LEFT_TOP,
                format!(
                    "{}{}{}{}{}",
                    clip_label,
                    rev_flag,
                    gain_str,
                    pitch_str,
                    if seq.is_unique { " ★" } else { "" }
                ),
                egui::FontId::proportional(11.0),
                egui::Color32::WHITE,
            );
        }
    }

    // Crossfade indicator between overlapping clips on the same track (Step 583)
    let clip_info_list: Vec<(f32, f32)> = track
        .all_sequences()
        .iter()
        .map(|s| {
            let start = lane_rect.left() + (s.start_beat as f32 * ctx.ppb);
            let duration_beats =
                (s.steps.len() as f64 * s.step_division * s.time_stretch).max(0.5) as f32;
            let width = (duration_beats * ctx.ppb).max(30.0);
            (start, start + width)
        })
        .collect();

    for i in 0..clip_info_list.len() {
        for j in (i + 1)..clip_info_list.len() {
            let (s1, e1) = clip_info_list[i];
            let (s2, e2) = clip_info_list[j];
            let overlap_start = s1.max(s2);
            let overlap_end = e1.min(e2);
            if overlap_end > overlap_start {
                let xf_rect = egui::Rect::from_min_max(
                    egui::pos2(overlap_start, lane_rect.top() + 3.0),
                    egui::pos2(overlap_end, lane_rect.bottom() - 3.0),
                );
                painter.rect_filled(
                    xf_rect,
                    2.0,
                    egui::Color32::from_rgba_unmultiplied(46, 204, 113, 60),
                );
                painter.line_segment(
                    [xf_rect.left_top(), xf_rect.right_bottom()],
                    egui::Stroke::new(1.5_f32, egui::Color32::WHITE),
                );
                painter.line_segment(
                    [xf_rect.left_bottom(), xf_rect.right_top()],
                    egui::Stroke::new(1.5_f32, egui::Color32::WHITE),
                );
                let xf_width = overlap_end - overlap_start;
                let xf_beats = xf_width / ctx.ppb;
                if xf_width > 24.0 {
                    painter.text(
                        xf_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        format!("XFade {:.1}b", xf_beats),
                        egui::FontId::proportional(9.0),
                        egui::Color32::from_rgb(220, 255, 230),
                    );
                }
            }
        }
    }

    // Render Audio Clips (Task D3 & C1)
    let mut audio_clips_to_del: Vec<String> = Vec::new();
    let mut audio_clips_to_dup: Vec<AudioClipConfig> = Vec::new();

    for audio_clip in &mut track.audio_clips {
        let start_x = lane_rect.left() + (audio_clip.start_beat as f32 * ctx.ppb);
        let clip_width = (audio_clip.duration_beats as f32 * ctx.ppb).max(20.0);
        let clip_rect = egui::Rect::from_min_size(
            egui::pos2(start_x, lane_rect.top() + 3.0),
            egui::vec2(clip_width, lane_rect.height() - 6.0),
        );

        let clip_id = ui.id().with(("audio_clip", track_id, &audio_clip.id));
        let clip_resp = ui.interact(clip_rect, clip_id, egui::Sense::click_and_drag());
        let is_clip_selected = state.selected_audio_clips.contains(&audio_clip.id);

        if clip_resp.dragged() {
            let delta_x = clip_resp.drag_delta().x;
            let delta_beats = (delta_x / ctx.ppb) as f64;
            audio_clip.start_beat = (audio_clip.start_beat + delta_beats).max(0.0);
        }
        if clip_resp.drag_stopped() {
            let div = ctx.grid_division.max(0.01);
            audio_clip.start_beat = (audio_clip.start_beat / div).round() * div;
        }

        if clip_resp.clicked() {
            *ctx.selected_track_id = Some(track_id);
            if !ui.input(|i| i.modifiers.shift) {
                state.selected_audio_clips.clear();
                state.selected_clips.clear();
            }
            state.selected_audio_clips.insert(audio_clip.id.clone());
        }

        clip_resp.context_menu(|ui| {
            if ui.button("✂ Split at Playhead").clicked() {
                let playhead_rel = ctx.playhead_beat;
                if audio_clip.contains_beat(playhead_rel) {
                    if let Ok((_, p2)) = audio_clip.split_at_beat(playhead_rel, 44100, ctx.bpm) {
                        audio_clips_to_dup.push(p2);
                    }
                }
                ui.close_menu();
            }
            if ui.button("📋 Duplicate Audio Clip").clicked() {
                audio_clips_to_dup.push(duplicate_audio_clip(audio_clip));
                ui.close_menu();
            }
            if ui.button("↔ Slip +0.25 Beat").clicked() {
                slip_audio_clip(audio_clip, 0.25, 44100, ctx.bpm);
                ui.close_menu();
            }
            if ui.button("↔ Slip -0.25 Beat").clicked() {
                slip_audio_clip(audio_clip, -0.25, 44100, ctx.bpm);
                ui.close_menu();
            }
            if ui.button("🔄 Reverse Audio").clicked() {
                audio_clip.is_reversed = !audio_clip.is_reversed;
                ui.close_menu();
            }
            if ui.button("🗑 Delete Audio Clip").clicked() {
                audio_clips_to_del.push(audio_clip.id.clone());
                ui.close_menu();
            }
        });

        // Draw Audio Clip Block Fill (distinct cyan/teal theme for audio)
        let fill_col = if is_clip_selected {
            egui::Color32::from_rgb(14, 116, 144) // Vibrant Cyan
        } else if let Some(rgb) = audio_clip.color {
            egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2])
        } else {
            egui::Color32::from_rgb(21, 67, 85) // Deep Teal
        };
        painter.rect_filled(clip_rect, 4.0, fill_col);
        let stroke_col = if is_clip_selected {
            egui::Color32::from_rgb(56, 189, 248)
        } else {
            egui::Color32::from_rgb(45, 212, 191)
        };
        painter.rect_stroke(clip_rect, 4.0, egui::Stroke::new(1.5_f32, stroke_col));

        // Waveform line representation down center
        let center_y = clip_rect.center().y;
        let num_peaks = ((clip_rect.width() / 4.0) as usize).clamp(4, 200);
        let mut points = Vec::with_capacity(num_peaks);
        for p in 0..num_peaks {
            let px = clip_rect.left() + (p as f32 * 4.0);
            let norm = (p as f32 * 0.4).sin() * 0.45;
            let py = center_y + norm * (clip_rect.height() * 0.35);
            points.push(egui::pos2(px, py));
        }
        if points.len() >= 2 {
            painter.add(egui::Shape::line(
                points,
                egui::Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgba_unmultiplied(204, 251, 241, 140),
                ),
            ));
        }

        // Clip Name Header
        if !track_is_collapsed {
            let rev_tag = if audio_clip.is_reversed { " 🔄" } else { "" };
            painter.text(
                egui::pos2(clip_rect.left() + 6.0, clip_rect.top() + 3.0),
                egui::Align2::LEFT_TOP,
                format!("🎵 {}{}", audio_clip.name, rev_tag),
                egui::FontId::proportional(11.0),
                egui::Color32::WHITE,
            );
        }
    }

    track.audio_clips.extend(audio_clips_to_dup);
    track
        .audio_clips
        .retain(|c| !audio_clips_to_del.contains(&c.id));
}
