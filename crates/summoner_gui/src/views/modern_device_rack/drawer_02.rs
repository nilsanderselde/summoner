#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_02(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_mbira {
        // Lamellophone Mbira & Kalimba Tine Dispersion Mini Visualizer
        let (mbi_resp, mbi_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let mbi_rect = mbi_resp.rect;
        mbi_painter.rect_filled(mbi_rect, 2.0, Color32::from_rgb(22, 14, 10));

        let mut pluck_force = state
            .node_param_values
            .get("pluck_force_n")
            .copied()
            .unwrap_or(2.4);
        let mut buzz_intensity = state
            .node_param_values
            .get("buzz_intensity_pct")
            .copied()
            .unwrap_or(0.85);

        if mbi_resp.dragged() {
            if let Some(pos) = mbi_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - mbi_rect.left()) / mbi_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - mbi_rect.top()) / mbi_rect.height())).clamp(0.0, 1.0);
                pluck_force = 0.1 + norm_x * 4.9;
                buzz_intensity = norm_y;
                state
                    .node_param_values
                    .insert("pluck_force_n".to_string(), pluck_force);
                state
                    .node_param_values
                    .insert("buzz_intensity_pct".to_string(), buzz_intensity);
                state.node_param_values.insert(
                    "pluck_velocity".to_string(),
                    (pluck_force / 5.0).clamp(0.1, 1.0),
                );
                state
                    .node_param_values
                    .insert("bottlecap_buzz".to_string(), buzz_intensity);
                if let Some(bus) = param_bus {
                    let pid_force = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_force).is_some() {
                        bus.set(pid_force, pluck_force);
                    }
                    let pid_buzz = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_buzz).is_some() {
                        bus.set(pid_buzz, buzz_intensity);
                    }
                }
            }
        }

        // Wooden soundboard bridge bar
        let bridge_y = mbi_rect.top() + 24.0;
        mbi_painter.line_segment(
            [
                egui::pos2(mbi_rect.left() + 6.0, bridge_y),
                egui::pos2(mbi_rect.right() - 6.0, bridge_y),
            ],
            Stroke::new(3.0_f32, Color32::from_rgb(146, 64, 14)),
        );

        // 11 staggered steel tines descending in V-formation
        let tine_count: i32 = 11;
        let tine_step = (mbi_rect.width() - 20.0) / (tine_count - 1) as f32;
        let center_tine = tine_count / 2;
        for t_idx in 0..tine_count {
            let dist_from_center = (t_idx - center_tine).abs() as f32;
            let tine_len = 36.0 - dist_from_center * 3.0;
            let tx = mbi_rect.left() + 10.0 + t_idx as f32 * tine_step;
            let tine_bot = bridge_y + tine_len;
            let tine_col = if t_idx == center_tine {
                Color32::from_rgb(245, 158, 11)
            } else {
                Color32::from_rgb(217, 119, 6)
            };
            mbi_painter.line_segment(
                [egui::pos2(tx, bridge_y), egui::pos2(tx, tine_bot)],
                Stroke::new(1.8_f32, tine_col),
            );

            // Buzz jingler rings / bottlecap beads rattling at the bridge
            if buzz_intensity > 0.05 && t_idx % 2 == 0 {
                let bead_y = bridge_y - 4.0 - (buzz_intensity * 3.0);
                mbi_painter.circle_stroke(
                    egui::pos2(tx, bead_y),
                    2.0 + buzz_intensity * 1.5,
                    Stroke::new(0.8_f32, Color32::from_rgb(255, 107, 43)),
                );
            }
        }

        // Touch puck indicating pluck force and buzz intensity
        let norm_fx = ((pluck_force - 0.1) / 4.9).clamp(0.0, 1.0);
        let norm_by = buzz_intensity.clamp(0.0, 1.0);
        let puck_x = mbi_rect.left() + norm_fx * mbi_rect.width();
        let puck_y = mbi_rect.bottom() - norm_by * mbi_rect.height();
        mbi_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(255, 107, 43),
        );
        mbi_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 215, 170)),
        );

        // Readout
        mbi_painter.text(
            egui::pos2(mbi_rect.left() + 4.0, mbi_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Force: {:.1} N", pluck_force),
            FontId::proportional(8.5),
            Color32::from_rgb(245, 158, 11),
        );
        mbi_painter.text(
            egui::pos2(mbi_rect.right() - 4.0, mbi_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Buzz: {:.0}%", buzz_intensity * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 107, 43),
        );

        if mbi_resp.hovered() {
            let _ = mbi_resp.on_hover_text("Lamellophone Mbira & Kalimba Tines\n[Drag horizontally: Thumb pluck force [0.1..5.0 N] | Drag vertically: Bottlecap buzz intensity [0..100%]]");
        }
    } else if flags.is_koto {
        // Japanese 13-String Koto Paulownia Zither & Oshi-Ite Tension Mini Visualizer
        let (koto_resp, koto_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let koto_rect = koto_resp.rect;
        koto_painter.rect_filled(koto_rect, 2.0, Color32::from_rgb(18, 12, 8));

        let mut oshi_ite_force = state
            .node_param_values
            .get("oshi_ite_force_n")
            .copied()
            .unwrap_or(2.0);
        let mut tsume_vel = state
            .node_param_values
            .get("tsume_velocity")
            .copied()
            .unwrap_or(0.75);

        if koto_resp.dragged() {
            if let Some(pos) = koto_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - koto_rect.left()) / koto_rect.width()).clamp(0.0, 1.0);
                let norm_y =
                    (1.0 - ((pos.y - koto_rect.top()) / koto_rect.height())).clamp(0.0, 1.0);
                oshi_ite_force = norm_x * 30.0;
                tsume_vel = 0.05 + norm_y * 0.95;
                state
                    .node_param_values
                    .insert("oshi_ite_force_n".to_string(), oshi_ite_force);
                state
                    .node_param_values
                    .insert("tsume_velocity".to_string(), tsume_vel);
                state
                    .node_param_values
                    .insert("string_tension".to_string(), oshi_ite_force);
                state
                    .node_param_values
                    .insert("pluck_vel".to_string(), tsume_vel);
                if let Some(bus) = param_bus {
                    let pid_tsume = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_tsume).is_some() {
                        bus.set(pid_tsume, tsume_vel);
                    }
                    let pid_force = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_force).is_some() {
                        bus.set(pid_force, oshi_ite_force);
                    }
                }
            }
        }

        // Paulownia wooden body arch
        let body_top = koto_rect.top() + 6.0;
        let body_bot = koto_rect.bottom() - 6.0;
        koto_painter.rect_stroke(
            egui::Rect::from_min_max(
                egui::pos2(koto_rect.left() + 4.0, body_top),
                egui::pos2(koto_rect.right() - 4.0, body_bot),
            ),
            4.0,
            Stroke::new(1.0_f32, Color32::from_rgb(120, 53, 15)),
        );

        // 13 horizontal strings with movable Ji bridge triangular wedges
        let num_strings = 7; // simplified for compact mini preview
        let string_step = (body_bot - body_top - 8.0) / (num_strings - 1) as f32;
        for s_idx in 0..num_strings {
            let sy = body_top + 4.0 + s_idx as f32 * string_step;
            koto_painter.line_segment(
                [
                    egui::pos2(koto_rect.left() + 8.0, sy),
                    egui::pos2(koto_rect.right() - 8.0, sy),
                ],
                Stroke::new(0.8_f32, Color32::from_rgb(217, 119, 6)),
            );

            // Movable Ji bridge marker (triangular ivory bridge)
            let bridge_x =
                koto_rect.left() + 24.0 + (s_idx as f32 * 14.0) % (koto_rect.width() - 50.0);
            koto_painter.line_segment(
                [
                    egui::pos2(bridge_x - 2.5, sy + 3.0),
                    egui::pos2(bridge_x, sy - 3.0),
                ],
                Stroke::new(1.2_f32, Color32::from_rgb(254, 243, 199)),
            );
            koto_painter.line_segment(
                [
                    egui::pos2(bridge_x, sy - 3.0),
                    egui::pos2(bridge_x + 2.5, sy + 3.0),
                ],
                Stroke::new(1.2_f32, Color32::from_rgb(254, 243, 199)),
            );
        }

        // Touch puck indicating Oshi-Ite press force & Tsume strike velocity
        let norm_fx = (oshi_ite_force / 30.0).clamp(0.0, 1.0);
        let norm_vy = ((tsume_vel - 0.05) / 0.95).clamp(0.0, 1.0);
        let puck_x = koto_rect.left() + norm_fx * koto_rect.width();
        let puck_y = koto_rect.bottom() - norm_vy * koto_rect.height();
        koto_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(245, 158, 11),
        );
        koto_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 240, 138)),
        );

        // Readout
        let cents_bend = (oshi_ite_force / 30.0) * 400.0;
        koto_painter.text(
            egui::pos2(koto_rect.left() + 4.0, koto_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("+{:3.0}¢", cents_bend),
            FontId::proportional(8.5),
            Color32::from_rgb(245, 158, 11),
        );
        koto_painter.text(
            egui::pos2(koto_rect.right() - 4.0, koto_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Tsume: {:.0}%", tsume_vel * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(217, 119, 6),
        );

        if koto_resp.hovered() {
            let _ = koto_resp.on_hover_text("Japanese 13-String Koto Paulownia Zither\n[Drag horizontally: Oshi-Ite string press force [0..30 N] | Drag vertically: Tsume pluck velocity [5..100%]]");
        }
    } else if flags.is_gamelan {
        // Balinese Gamelan Gender Bronze Bar & Bamboo Resonator Mini Visualizer
        let (gam_resp, gam_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let gam_rect = gam_resp.rect;
        gam_painter.rect_filled(gam_rect, 2.0, Color32::from_rgb(8, 18, 14));

        let mut hardness = state
            .node_param_values
            .get("mallet_hardness")
            .copied()
            .unwrap_or(0.45);
        let mut ombak = state
            .node_param_values
            .get("ombak_rate_hz")
            .copied()
            .unwrap_or(7.2);

        if gam_resp.dragged() {
            if let Some(pos) = gam_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - gam_rect.left()) / gam_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - gam_rect.top()) / gam_rect.height())).clamp(0.0, 1.0);
                hardness = 0.05 + norm_x * 0.95;
                ombak = 2.0 + norm_y * 10.0;
                state
                    .node_param_values
                    .insert("mallet_hardness".to_string(), hardness);
                state
                    .node_param_values
                    .insert("ombak_rate_hz".to_string(), ombak);
                state
                    .node_param_values
                    .insert("mallet_hard".to_string(), hardness);
                state
                    .node_param_values
                    .insert("ombak_rate".to_string(), ombak);
                if let Some(bus) = param_bus {
                    let pid_hard = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_hard).is_some() {
                        bus.set(pid_hard, hardness);
                    }
                    let pid_ombak = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_ombak).is_some() {
                        bus.set(pid_ombak, ombak);
                    }
                }
            }
        }

        // Suspended bronze metallophone keys
        let num_keys: i32 = 8;
        let key_w = (gam_rect.width() - 24.0) / num_keys as f32;
        let bar_top = gam_rect.top() + 18.0;
        for k_idx in 0..num_keys {
            let kx = gam_rect.left() + 12.0 + k_idx as f32 * key_w;
            let key_h = 16.0 + (num_keys - 1 - k_idx) as f32 * 2.2;
            // Tuned bamboo resonator cylinder underneath
            let tube_bot = gam_rect.bottom() - 6.0;
            gam_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(kx + 2.0, bar_top + key_h),
                    egui::pos2(kx + key_w - 2.0, tube_bot),
                ),
                1.0,
                Color32::from_rgb(20, 83, 45),
            );
            // Bronze bar key
            gam_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(kx + 1.0, bar_top),
                    egui::pos2(kx + key_w - 1.0, bar_top + key_h),
                ),
                2.0,
                Color32::from_rgb(217, 119, 6),
            );
            gam_painter.rect_stroke(
                egui::Rect::from_min_max(
                    egui::pos2(kx + 1.0, bar_top),
                    egui::pos2(kx + key_w - 1.0, bar_top + key_h),
                ),
                2.0,
                Stroke::new(0.8_f32, Color32::from_rgb(254, 240, 138)),
            );
        }

        // Touch puck indicating Mallet Hardness vs Ombak Rate
        let norm_hx = ((hardness - 0.05) / 0.95).clamp(0.0, 1.0);
        let norm_oy = ((ombak - 2.0) / 10.0).clamp(0.0, 1.0);
        let puck_x = gam_rect.left() + norm_hx * gam_rect.width();
        let puck_y = gam_rect.bottom() - norm_oy * gam_rect.height();
        gam_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(52, 211, 153),
        );
        gam_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(167, 243, 208)),
        );

        // Readout
        gam_painter.text(
            egui::pos2(gam_rect.left() + 4.0, gam_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Hard: {:.2}", hardness),
            FontId::proportional(8.5),
            Color32::from_rgb(52, 211, 153),
        );
        gam_painter.text(
            egui::pos2(gam_rect.right() - 4.0, gam_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Ombak: {:.1} Hz", ombak),
            FontId::proportional(8.5),
            Color32::from_rgb(16, 185, 129),
        );

        if gam_resp.hovered() {
            let _ = gam_resp.on_hover_text("Balinese Gamelan Metallophone & Gender\n[Drag horizontally: Mallet hardness [soft..hard] | Drag vertically: Ombak acoustic beating rate [2..12 Hz]]");
        }
    } else if flags.is_dulcimer {
        // Hammered Dulcimer / Cimbalom Multi-Bridge & Course Strike Mini Visualizer
        let (dulc_resp, dulc_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let dulc_rect = dulc_resp.rect;
        dulc_painter.rect_filled(dulc_rect, 2.0, Color32::from_rgb(18, 12, 8));

        let mut strike_pos = state
            .node_param_values
            .get("strike_pos_ratio")
            .copied()
            .unwrap_or(0.14);
        let mut hardness = state
            .node_param_values
            .get("hammer_hardness")
            .copied()
            .unwrap_or(0.65);

        if dulc_resp.dragged() {
            if let Some(pos) = dulc_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - dulc_rect.left()) / dulc_rect.width()).clamp(0.0, 1.0);
                let norm_y =
                    (1.0 - ((pos.y - dulc_rect.top()) / dulc_rect.height())).clamp(0.0, 1.0);
                strike_pos = 0.05 + norm_x * 0.45;
                hardness = 0.10 + norm_y * 0.90;
                state
                    .node_param_values
                    .insert("strike_pos_ratio".to_string(), strike_pos);
                state
                    .node_param_values
                    .insert("hammer_hardness".to_string(), hardness);
                state
                    .node_param_values
                    .insert("strike_pos".to_string(), strike_pos);
                state
                    .node_param_values
                    .insert("hammer_hard".to_string(), hardness);
                if let Some(bus) = param_bus {
                    let pid_pos = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_pos).is_some() {
                        bus.set(pid_pos, strike_pos);
                    }
                    let pid_hard = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_hard).is_some() {
                        bus.set(pid_hard, hardness);
                    }
                }
            }
        }

        // Trapezoidal Dulcimer Soundboard outline
        let top_w = dulc_rect.width() * 0.60;
        let bot_w = dulc_rect.width() * 0.92;
        let top_x0 = dulc_rect.center().x - top_w * 0.5;
        let top_x1 = dulc_rect.center().x + top_w * 0.5;
        let bot_x0 = dulc_rect.center().x - bot_w * 0.5;
        let bot_x1 = dulc_rect.center().x + bot_w * 0.5;
        let t_y = dulc_rect.top() + 6.0;
        let b_y = dulc_rect.bottom() - 6.0;

        dulc_painter.line_segment(
            [egui::pos2(top_x0, t_y), egui::pos2(top_x1, t_y)],
            Stroke::new(1.0_f32, Color32::from_rgb(180, 83, 9)),
        );
        dulc_painter.line_segment(
            [egui::pos2(top_x1, t_y), egui::pos2(bot_x1, b_y)],
            Stroke::new(1.0_f32, Color32::from_rgb(180, 83, 9)),
        );
        dulc_painter.line_segment(
            [egui::pos2(bot_x1, b_y), egui::pos2(bot_x0, b_y)],
            Stroke::new(1.0_f32, Color32::from_rgb(180, 83, 9)),
        );
        dulc_painter.line_segment(
            [egui::pos2(bot_x0, b_y), egui::pos2(top_x0, t_y)],
            Stroke::new(1.0_f32, Color32::from_rgb(180, 83, 9)),
        );

        // Dual bridge vertical lines (Treble & Bass)
        let bridge_t_x = dulc_rect.left() + dulc_rect.width() * 0.40;
        let bridge_b_x = dulc_rect.left() + dulc_rect.width() * 0.65;
        dulc_painter.line_segment(
            [
                egui::pos2(bridge_t_x, t_y + 2.0),
                egui::pos2(bridge_t_x, b_y - 2.0),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(255, 107, 43)),
        );
        dulc_painter.line_segment(
            [
                egui::pos2(bridge_b_x, t_y + 2.0),
                egui::pos2(bridge_b_x, b_y - 2.0),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(255, 215, 0)),
        );

        // String courses
        for c_idx in 0..5 {
            let cy = t_y + 8.0 + c_idx as f32 * 8.5;
            dulc_painter.line_segment(
                [egui::pos2(bot_x0 + 4.0, cy), egui::pos2(bot_x1 - 4.0, cy)],
                Stroke::new(0.6_f32, Color32::from_rgb(254, 243, 199)),
            );
        }

        // Draggable Puck indicating Strike Pos vs Hammer Hardness
        let norm_px = ((strike_pos - 0.05) / 0.45).clamp(0.0, 1.0);
        let norm_hy = ((hardness - 0.10) / 0.90).clamp(0.0, 1.0);
        let puck_x = dulc_rect.left() + norm_px * dulc_rect.width();
        let puck_y = dulc_rect.bottom() - norm_hy * dulc_rect.height();
        dulc_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(255, 107, 43),
        );
        dulc_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(255, 237, 213)),
        );

        // Readout
        dulc_painter.text(
            egui::pos2(dulc_rect.left() + 4.0, dulc_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Pos: {:.2}L", strike_pos),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 107, 43),
        );
        dulc_painter.text(
            egui::pos2(dulc_rect.right() - 4.0, dulc_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Hard: {:.0}%", hardness * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 215, 0),
        );

        if dulc_resp.hovered() {
            let _ = dulc_resp.on_hover_text("Hammered Dulcimer & Cimbalom String Dispersion\n[Drag horizontally: Strike node position [0.05..0.50 L] | Drag vertically: Mallet hammer hardness [10..100%]]");
        }
    } else if flags.is_clavinet {
        // Electromechanical Clavinet D6 String-Anvil Collision Mini Visualizer
        let (clav_resp, clav_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let clav_rect = clav_resp.rect;
        clav_painter.rect_filled(clav_rect, 2.0, Color32::from_rgb(18, 14, 8));

        let mut anvil_hard = state
            .node_param_values
            .get("anvil_hardness")
            .copied()
            .unwrap_or(0.85);
        let mut phase_deg = state
            .node_param_values
            .get("pickup_phase_deg")
            .copied()
            .unwrap_or(0.0);

        if clav_resp.dragged() {
            if let Some(pos) = clav_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - clav_rect.left()) / clav_rect.width()).clamp(0.0, 1.0);
                let norm_y =
                    (1.0 - ((pos.y - clav_rect.top()) / clav_rect.height())).clamp(0.0, 1.0);
                anvil_hard = norm_x;
                phase_deg = norm_y * 180.0;
                state
                    .node_param_values
                    .insert("anvil_hardness".to_string(), anvil_hard);
                state
                    .node_param_values
                    .insert("pickup_phase_deg".to_string(), phase_deg);
                state
                    .node_param_values
                    .insert("anvil_hard".to_string(), anvil_hard);
                state
                    .node_param_values
                    .insert("phase_deg".to_string(), phase_deg);
                if let Some(bus) = param_bus {
                    let pid_anvil = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_anvil).is_some() {
                        bus.set(pid_anvil, anvil_hard);
                    }
                    let pid_phase = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_phase).is_some() {
                        bus.set(pid_phase, phase_deg);
                    }
                }
            }
        }

        // Clavinet string line
        let str_y = clav_rect.center().y;
        clav_painter.line_segment(
            [
                egui::pos2(clav_rect.left() + 6.0, str_y),
                egui::pos2(clav_rect.right() - 6.0, str_y),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(254, 240, 138)),
        );

        // Rubber anvil tangent contact block
        let anvil_x = clav_rect.left() + 45.0;
        let anvil_rect = egui::Rect::from_min_max(
            egui::pos2(anvil_x - 8.0, str_y - 12.0),
            egui::pos2(anvil_x + 8.0, str_y),
        );
        clav_painter.rect_filled(anvil_rect, 2.0, Color32::from_rgb(249, 115, 22));
        clav_painter.rect_stroke(
            anvil_rect,
            2.0,
            Stroke::new(0.8_f32, Color32::from_rgb(254, 215, 170)),
        );

        // Dual magnetic pickups (Neck & Bridge)
        let neck_x = clav_rect.left() + 85.0;
        let bridge_x = clav_rect.left() + 125.0;
        let p_h = 10.0;
        clav_painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(neck_x - 6.0, str_y + 2.0),
                egui::pos2(neck_x + 6.0, str_y + 2.0 + p_h),
            ),
            1.5,
            Color32::from_rgb(30, 41, 59),
        );
        clav_painter.rect_stroke(
            egui::Rect::from_min_max(
                egui::pos2(neck_x - 6.0, str_y + 2.0),
                egui::pos2(neck_x + 6.0, str_y + 2.0 + p_h),
            ),
            1.5,
            Stroke::new(0.8_f32, Color32::from_rgb(148, 163, 184)),
        );

        clav_painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(bridge_x - 6.0, str_y + 2.0),
                egui::pos2(bridge_x + 6.0, str_y + 2.0 + p_h),
            ),
            1.5,
            Color32::from_rgb(30, 41, 59),
        );
        clav_painter.rect_stroke(
            egui::Rect::from_min_max(
                egui::pos2(bridge_x - 6.0, str_y + 2.0),
                egui::pos2(bridge_x + 6.0, str_y + 2.0 + p_h),
            ),
            1.5,
            Stroke::new(0.8_f32, Color32::from_rgb(148, 163, 184)),
        );

        // Draggable Puck indicating Anvil Hardness vs Pickup Phase
        let norm_ax = anvil_hard.clamp(0.0, 1.0);
        let norm_py = (phase_deg / 180.0).clamp(0.0, 1.0);
        let puck_x = clav_rect.left() + norm_ax * clav_rect.width();
        let puck_y = clav_rect.bottom() - norm_py * clav_rect.height();
        clav_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(249, 115, 22),
        );
        clav_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 215, 170)),
        );

        // Readout
        clav_painter.text(
            egui::pos2(clav_rect.left() + 4.0, clav_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Anvil: {:.0}%", anvil_hard * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(249, 115, 22),
        );
        clav_painter.text(
            egui::pos2(clav_rect.right() - 4.0, clav_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Phase: {:.0}°", phase_deg),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 209, 102),
        );

        if clav_resp.hovered() {
            let _ = clav_resp.on_hover_text("Electromechanical Clavinet D6 String-Anvil Collision\n[Drag horizontally: Anvil strike hardness [0..100%] | Drag vertically: Pickup phase angle [0..180°]]");
        }
    } else if flags.is_electric_piano {
        // Electromechanical Tine & Reed Electric Piano Mini Visualizer
        let (ep_resp, ep_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ep_rect = ep_resp.rect;
        ep_painter.rect_filled(ep_rect, 2.0, Color32::from_rgb(10, 14, 24));

        let mut air_gap = state
            .node_param_values
            .get("air_gap_mm")
            .copied()
            .unwrap_or(1.8);
        let mut offset = state
            .node_param_values
            .get("alignment_offset_mm")
            .copied()
            .unwrap_or(0.45);

        if ep_resp.dragged() {
            if let Some(pos) = ep_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - ep_rect.left()) / ep_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - ep_rect.top()) / ep_rect.height())).clamp(0.0, 1.0);
                air_gap = 0.5 + norm_x * 4.5;
                offset = -2.0 + norm_y * 4.0;
                state
                    .node_param_values
                    .insert("air_gap_mm".to_string(), air_gap);
                state
                    .node_param_values
                    .insert("alignment_offset_mm".to_string(), offset);
                state
                    .node_param_values
                    .insert("air_gap".to_string(), air_gap);
                state.node_param_values.insert("offset".to_string(), offset);
                if let Some(bus) = param_bus {
                    let pid_gap = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_gap).is_some() {
                        bus.set(pid_gap, air_gap);
                    }
                    let pid_off = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_off).is_some() {
                        bus.set(pid_off, offset);
                    }
                }
            }
        }

        // Draw Tine bar and pickup coil schematic
        let tine_y = ep_rect.center().y;
        ep_painter.line_segment(
            [
                egui::pos2(ep_rect.left() + 6.0, tine_y),
                egui::pos2(ep_rect.right() - 24.0, tine_y),
            ],
            Stroke::new(2.0_f32, Color32::from_rgb(148, 163, 184)),
        );
        // Pickup coil pole piece on right
        ep_painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(ep_rect.right() - 20.0, tine_y - 8.0),
                Vec2::new(12.0, 16.0),
            ),
            2.0,
            Color32::from_rgb(251, 191, 36),
        );

        // Draw non-linear pickup waveform
        let steps = 24;
        let mut prev_pt = None;
        for i in 0..steps {
            let t = (i as f32 / (steps - 1) as f32) * std::f32::consts::TAU;
            let px =
                ep_rect.left() + 8.0 + (i as f32 / (steps - 1) as f32) * (ep_rect.width() - 36.0);
            let v = t.sin();
            let sat = (v * (1.0 + (5.0 - air_gap) * 0.4)).tanh();
            let py = tine_y - sat * (ep_rect.height() * 0.32);
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                ep_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.4_f32, Color32::from_rgb(0, 229, 255)),
                );
            }
            prev_pt = Some(pt);
        }

        // Draggable Puck: Air-Gap vs Offset
        let norm_x = ((air_gap - 0.5) / 4.5).clamp(0.0, 1.0);
        let norm_y = ((offset + 2.0) / 4.0).clamp(0.0, 1.0);
        let puck_x = ep_rect.left() + norm_x * ep_rect.width();
        let puck_y = ep_rect.bottom() - norm_y * ep_rect.height();
        ep_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(251, 191, 36),
        );
        ep_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 240, 138)),
        );

        // Readout
        ep_painter.text(
            egui::pos2(ep_rect.left() + 4.0, ep_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Gap: {:.2}mm", air_gap),
            FontId::proportional(8.5),
            Color32::from_rgb(251, 191, 36),
        );
        ep_painter.text(
            egui::pos2(ep_rect.right() - 4.0, ep_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Off: {:+.2}mm", offset),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );

        if ep_resp.hovered() {
            let _ = ep_resp.on_hover_text("Electromechanical Tine & Reed Electric Piano\n[Drag horizontally: Pickup air-gap [0.5..5.0 mm] | Drag vertically: Vertical alignment offset [-2.0..2.0 mm]]");
        }
    } else if flags.is_tonewheel_organ {
        // 9-Drawbar Tonewheel Organ Registration Mini Visualizer
        let (organ_resp, organ_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let o_rect = organ_resp.rect;
        organ_painter.rect_filled(o_rect, 2.0, Color32::from_rgb(12, 16, 26));

        let col_step = (o_rect.width() - 8.0) / 9.0;
        let bar_top = o_rect.top() + 18.0;
        let bar_h = o_rect.height() - 24.0;

        if organ_resp.dragged() || organ_resp.clicked() {
            if let Some(pos) = organ_resp.interact_pointer_pos() {
                let col_idx = (((pos.x - o_rect.left() - 4.0) / col_step).floor() as usize).min(8);
                let norm_y = ((pos.y - bar_top) / bar_h).clamp(0.0, 1.0);
                let val = norm_y * 8.0;
                let param_keys = [
                    "drawbar_16",
                    "drawbar_5_1_3",
                    "drawbar_8",
                    "drawbar_4",
                    "drawbar_2_2_3",
                    "drawbar_2",
                    "drawbar_1_3_5",
                    "drawbar_1_1_3",
                    "drawbar_1",
                ];
                state
                    .node_param_values
                    .insert(param_keys[col_idx].to_string(), val);
                if let Some(bus) = param_bus {
                    let pid = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000
                            + state.selected_chain_idx as u32 * 20
                            + col_idx as u32,
                    );
                    if bus.get(pid).is_some() {
                        bus.set(pid, val);
                    }
                }
            }
        }

        let drawbar_colors = [
            Color32::from_rgb(145, 65, 30),   // 16' Brown
            Color32::from_rgb(145, 65, 30),   // 5 1/3' Brown
            Color32::from_rgb(235, 240, 250), // 8' White
            Color32::from_rgb(235, 240, 250), // 4' White
            Color32::from_rgb(50, 60, 80),    // 2 2/3' Black
            Color32::from_rgb(235, 240, 250), // 2' White
            Color32::from_rgb(50, 60, 80),    // 1 3/5' Black
            Color32::from_rgb(50, 60, 80),    // 1 1/3' Black
            Color32::from_rgb(235, 240, 250), // 1' White
        ];

        let param_keys = [
            "drawbar_16",
            "drawbar_5_1_3",
            "drawbar_8",
            "drawbar_4",
            "drawbar_2_2_3",
            "drawbar_2",
            "drawbar_1_3_5",
            "drawbar_1_1_3",
            "drawbar_1",
        ];
        for d in 0..9 {
            let cx = o_rect.left() + 4.0 + (d as f32 + 0.5) * col_step;
            let val = state
                .node_param_values
                .get(param_keys[d])
                .copied()
                .unwrap_or(if d < 3 || d == 8 { 8.0 } else { 0.0 });
            let norm = (val / 8.0).clamp(0.0, 1.0);
            let hy = bar_top + norm * bar_h;

            // Shaft
            organ_painter.line_segment(
                [egui::pos2(cx, bar_top), egui::pos2(cx, bar_top + bar_h)],
                Stroke::new(1.5_f32, Color32::from_rgb(30, 42, 60)),
            );
            // Handle
            organ_painter.rect_filled(
                egui::Rect::from_center_size(egui::pos2(cx, hy), Vec2::new(col_step - 2.0, 7.0)),
                1.5,
                drawbar_colors[d],
            );
        }

        // Readout
        organ_painter.text(
            egui::pos2(o_rect.left() + 4.0, o_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            "9-Drawbar Registration",
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );

        if organ_resp.hovered() {
            let _ = organ_resp.on_hover_text("9-Drawbar Tonewheel Organ Registration\n[Click/Drag: Adjust drawbar pull level [0..8] | Authentic B3 Brown/White/Black color grouping]");
        }
    } else if flags.is_piano {
        // Concert Grand Piano 3-String Unison & Hammer Dynamics Mini Visualizer
        let (piano_resp, piano_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let p_rect = piano_resp.rect;
        piano_painter.rect_filled(p_rect, 2.0, Color32::from_rgb(10, 14, 24));

        let mut strike_vel = state
            .node_param_values
            .get("strike_velocity")
            .copied()
            .unwrap_or(0.75);
        let mut hardness = state
            .node_param_values
            .get("hammer_hardness")
            .copied()
            .unwrap_or(0.65);

        if piano_resp.dragged() {
            if let Some(pos) = piano_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - p_rect.left()) / p_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - p_rect.top()) / p_rect.height())).clamp(0.0, 1.0);
                hardness = 0.10 + norm_x * 0.90;
                strike_vel = 0.05 + norm_y * 0.95;
                state
                    .node_param_values
                    .insert("hammer_hardness".to_string(), hardness);
                state
                    .node_param_values
                    .insert("strike_velocity".to_string(), strike_vel);
                state
                    .node_param_values
                    .insert("hardness".to_string(), hardness);
                state
                    .node_param_values
                    .insert("velocity".to_string(), strike_vel);
                if let Some(bus) = param_bus {
                    let pid_vel = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_vel).is_some() {
                        bus.set(pid_vel, strike_vel);
                    }
                    let pid_hard = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_hard).is_some() {
                        bus.set(pid_hard, hardness);
                    }
                }
            }
        }

        // Draw 3 unison strings
        for s_idx in 0..3 {
            let sy = p_rect.top() + 18.0 + s_idx as f32 * 6.0;
            piano_painter.line_segment(
                [
                    egui::pos2(p_rect.left() + 6.0, sy),
                    egui::pos2(p_rect.right() - 6.0, sy),
                ],
                Stroke::new(1.0_f32, Color32::from_rgb(148, 163, 184)),
            );
        }

        // Draw prompt/aftersound decay envelope
        let steps = 24;
        let mut prev_pt = None;
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let px = p_rect.left() + 8.0 + t * (p_rect.width() - 16.0);
            let env = (-t * 4.0).exp() * 0.7
                + 0.3 * (-t * 0.8).exp() * (1.0 + 0.3 * (t * 8.0 * std::f32::consts::PI).cos());
            let py = p_rect.bottom() - 6.0 - env.clamp(0.0, 1.0) * (p_rect.height() - 28.0);
            let pt = egui::pos2(px, py);
            if let Some(prev) = prev_pt {
                piano_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.5_f32, Color32::from_rgb(68, 217, 232)),
                );
            }
            prev_pt = Some(pt);
        }

        // Draggable Puck: Hardness vs Velocity
        let norm_x = ((hardness - 0.10) / 0.90).clamp(0.0, 1.0);
        let norm_y = ((strike_vel - 0.05) / 0.95).clamp(0.0, 1.0);
        let puck_x = p_rect.left() + norm_x * p_rect.width();
        let puck_y = p_rect.bottom() - norm_y * p_rect.height();
        piano_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(229, 169, 60),
        );
        piano_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 240, 138)),
        );

        // Readout
        piano_painter.text(
            egui::pos2(p_rect.left() + 4.0, p_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Vel: {:.2}", strike_vel),
            FontId::proportional(8.5),
            Color32::from_rgb(229, 169, 60),
        );
        piano_painter.text(
            egui::pos2(p_rect.right() - 4.0, p_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Hard: {:.2}", hardness),
            FontId::proportional(8.5),
            Color32::from_rgb(68, 217, 232),
        );

        if piano_resp.hovered() {
            let _ = piano_resp.on_hover_text("Concert Grand Piano 3-String Unison & Felt Dynamics\n[Drag horizontally: Felt hardness [0.1..1.0] | Drag vertically: Strike velocity [0.05..1.0]]");
        }
    } else if flags.is_pipe_organ {
        // Pipe Organ Windchest Fluid Dynamics & Flue Turbulence Mini Visualizer
        let (organ_resp, organ_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let o_rect = organ_resp.rect;
        organ_painter.rect_filled(o_rect, 2.0, Color32::from_rgb(12, 16, 26));

        let mut pressure = state
            .node_param_values
            .get("wind_pressure_mmh2o")
            .copied()
            .unwrap_or(75.0);
        let mut cutup = state
            .node_param_values
            .get("cutup_ratio")
            .copied()
            .unwrap_or(0.25);

        if organ_resp.dragged() {
            if let Some(pos) = organ_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - o_rect.left()) / o_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - o_rect.top()) / o_rect.height())).clamp(0.0, 1.0);
                pressure = 40.0 + norm_x * 120.0;
                cutup = 0.15 + norm_y * 0.35;
                state
                    .node_param_values
                    .insert("wind_pressure_mmh2o".to_string(), pressure);
                state
                    .node_param_values
                    .insert("cutup_ratio".to_string(), cutup);
                state
                    .node_param_values
                    .insert("wind_pressure".to_string(), pressure);
                state.node_param_values.insert("cutup".to_string(), cutup);
                if let Some(bus) = param_bus {
                    let pid_press = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_press).is_some() {
                        bus.set(pid_press, pressure);
                    }
                    let pid_cut = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_cut).is_some() {
                        bus.set(pid_cut, cutup);
                    }
                }
            }
        }

        // Air jet stream vector
        let jet_w = (pressure / 160.0) * (o_rect.width() * 0.45);
        let flue_y = o_rect.center().y;
        organ_painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(o_rect.left() + 8.0, flue_y - 3.0),
                Vec2::new(12.0, 6.0),
            ),
            1.0,
            Color32::from_rgb(255, 180, 50),
        );
        organ_painter.line_segment(
            [
                egui::pos2(o_rect.left() + 20.0, flue_y),
                egui::pos2(o_rect.left() + 20.0 + jet_w, flue_y),
            ],
            Stroke::new(2.0_f32, Color32::from_rgb(0, 229, 255)),
        );

        // 8 Harmonic Overtones Spectrum Bars
        let bar_w = (o_rect.width() * 0.45) / 8.0;
        let bar_x_start = o_rect.center().x + 8.0;
        for h in 0..8 {
            let bx = bar_x_start + h as f32 * bar_w;
            let harm_h = ((1.0 / (h + 1) as f32).powf(0.85)) * (o_rect.height() - 24.0);
            let col = if h == 0 {
                Color32::from_rgb(255, 180, 50)
            } else {
                Color32::from_rgb(0, 229, 255)
            };
            organ_painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(bx, o_rect.bottom() - 6.0 - harm_h),
                    Vec2::new(bar_w - 2.0, harm_h),
                ),
                1.0,
                col,
            );
        }

        // Draggable Puck: Pressure vs Cutup
        let norm_x = ((pressure - 40.0) / 120.0).clamp(0.0, 1.0);
        let norm_y = ((cutup - 0.15) / 0.35).clamp(0.0, 1.0);
        let puck_x = o_rect.left() + norm_x * o_rect.width();
        let puck_y = o_rect.bottom() - norm_y * o_rect.height();
        organ_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(255, 180, 50),
        );
        organ_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 240, 138)),
        );

        // Readout
        organ_painter.text(
            egui::pos2(o_rect.left() + 4.0, o_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("P: {:.0}mm", pressure),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 180, 50),
        );
        organ_painter.text(
            egui::pos2(o_rect.right() - 4.0, o_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Cut: {:.2}", cutup),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );

        if organ_resp.hovered() {
            let _ = organ_resp.on_hover_text("Pipe Organ Windchest Fluid Jet Dynamics\n[Drag horizontally: Wind pressure [40..160 mmH2O] | Drag vertically: Mouth cutup ratio [0.15..0.50]]");
        }
    } else if flags.is_waveguide_brass {
        // Waveguide Brass Acoustic Lip-Reed & Bell Impedance Mini Visualizer
        let (brass_resp, brass_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let b_rect = brass_resp.rect;
        brass_painter.rect_filled(b_rect, 2.0, Color32::from_rgb(14, 18, 28));

        let mut tension = state
            .node_param_values
            .get("lip_tension_hz")
            .copied()
            .unwrap_or(233.08);
        let mut pressure = state
            .node_param_values
            .get("blowing_pressure_kpa")
            .copied()
            .unwrap_or(3.85);

        if brass_resp.dragged() {
            if let Some(pos) = brass_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - b_rect.left()) / b_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - b_rect.top()) / b_rect.height())).clamp(0.0, 1.0);
                tension = 50.0 + norm_x * 1150.0;
                pressure = 0.20 + norm_y * 7.80;
                state
                    .node_param_values
                    .insert("lip_tension_hz".to_string(), tension);
                state
                    .node_param_values
                    .insert("blowing_pressure_kpa".to_string(), pressure);
                state
                    .node_param_values
                    .insert("lip_tension".to_string(), tension);
                state
                    .node_param_values
                    .insert("blowing_pressure".to_string(), pressure);
                if let Some(bus) = param_bus {
                    let pid_ten = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_ten).is_some() {
                        bus.set(pid_ten, tension);
                    }
                    let pid_press = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_press).is_some() {
                        bus.set(pid_press, pressure);
                    }
                }
            }
        }

        // Background harmonic guide lines
        for h in 1..=4 {
            let hx = b_rect.left() + (h as f32 / 4.5) * b_rect.width();
            brass_painter.line_segment(
                [
                    egui::pos2(hx, b_rect.top() + 4.0),
                    egui::pos2(hx, b_rect.bottom() - 4.0),
                ],
                Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(255, 215, 0, 40)),
            );
        }

        // Horn flare contour on right side
        let flare_start_x = b_rect.left() + b_rect.width() * 0.45;
        let cy = b_rect.center().y;
        let steps = 16;
        let mut prev_t = None;
        let mut prev_b = None;
        for s in 0..=steps {
            let frac = s as f32 / steps as f32;
            let px = flare_start_x + frac * (b_rect.right() - flare_start_x - 6.0);
            let r_flare = 3.0 + frac.powf(2.0) * 20.0;
            let pt_t = egui::pos2(px, cy - r_flare);
            let pt_b = egui::pos2(px, cy + r_flare);
            if let (Some(pt0), Some(pb0)) = (prev_t, prev_b) {
                brass_painter.line_segment(
                    [pt0, pt_t],
                    Stroke::new(1.2_f32, Color32::from_rgb(255, 215, 0)),
                );
                brass_painter.line_segment(
                    [pb0, pt_b],
                    Stroke::new(1.2_f32, Color32::from_rgb(255, 215, 0)),
                );
            }
            prev_t = Some(pt_t);
            prev_b = Some(pt_b);
        }

        // Draggable Embouchure Puck: Tension vs Pressure
        let norm_x = ((tension - 50.0) / 1150.0).clamp(0.0, 1.0);
        let norm_y = ((pressure - 0.20) / 7.80).clamp(0.0, 1.0);
        let puck_x = b_rect.left() + norm_x * b_rect.width();
        let puck_y = b_rect.bottom() - norm_y * b_rect.height();
        brass_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(255, 215, 0),
        );
        brass_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 240, 138)),
        );

        // Readout
        brass_painter.text(
            egui::pos2(b_rect.left() + 4.0, b_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Lip: {:.0}Hz", tension),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 215, 0),
        );
        brass_painter.text(
            egui::pos2(b_rect.right() - 4.0, b_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("P: {:.1}kPa", pressure),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 107, 43),
        );

        if brass_resp.hovered() {
            let _ = brass_resp.on_hover_text("Waveguide Brass Acoustic Lip-Reed HUD\n[Drag horizontally: Lip tension [50..1200 Hz] | Drag vertically: Blowing pressure [0.20..8.00 kPa]]");
        }
    } else {
        return false;
    }
    true
}
