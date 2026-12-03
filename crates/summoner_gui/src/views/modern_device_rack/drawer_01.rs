#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_01(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_crystal {
        // Crystal Resonator 2D Acoustic Rim & Hydro-Acoustic Water Level Visualizer
        let (c_resp, c_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let c_rect = c_resp.rect;
        c_painter.rect_filled(c_rect, 2.0, Color32::from_rgb(6, 12, 22));

        let mut water_fill = state
            .node_param_values
            .get("water_fill_level")
            .copied()
            .unwrap_or(0.25);
        let mut friction = state
            .node_param_values
            .get("friction_velocity")
            .copied()
            .unwrap_or(0.50);

        if c_resp.dragged() {
            if let Some(pos) = c_resp.interact_pointer_pos() {
                friction = ((pos.x - c_rect.left()) / c_rect.width()).clamp(0.0, 1.0);
                water_fill = (1.0 - ((pos.y - c_rect.top()) / c_rect.height())).clamp(0.0, 1.0);
                state
                    .node_param_values
                    .insert("water_fill_level".to_string(), water_fill);
                state
                    .node_param_values
                    .insert("friction_velocity".to_string(), friction);
                if let Some(bus) = param_bus {
                    let pid_water = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_water).is_some() {
                        bus.set(pid_water, water_fill);
                    }
                    let pid_fric = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    if bus.get(pid_fric).is_some() {
                        bus.set(pid_fric, friction);
                    }
                }
            }
        }

        // Draw singing bowl outer rim & inner cavity
        let center = c_rect.center();
        let radius = 26.0_f32;
        c_painter.circle_stroke(
            center,
            radius,
            Stroke::new(1.5_f32, Color32::from_rgb(56, 189, 248)),
        );
        c_painter.circle_filled(center, radius * 0.88, Color32::from_rgb(10, 20, 36));

        // Hydro-acoustic water fill meniscus line
        let water_y = center.y + (1.0 - 2.0 * water_fill) * radius * 0.75;
        let half_w = (radius * radius - (water_y - center.y).powi(2))
            .max(0.0)
            .sqrt()
            * 0.85;
        c_painter.line_segment(
            [
                egui::pos2(center.x - half_w, water_y),
                egui::pos2(center.x + half_w, water_y),
            ],
            Stroke::new(1.5_f32, Color32::from_rgb(34, 211, 238)),
        );

        // Rotating wand friction puck on rim
        let angle = friction * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let puck_pos = egui::pos2(
            center.x + angle.cos() * radius,
            center.y + angle.sin() * radius,
        );
        c_painter.circle_filled(puck_pos, 3.5, Color32::from_rgb(245, 158, 11));

        // Text labels: Water fill & Friction
        c_painter.text(
            egui::pos2(c_rect.left() + 4.0, c_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("💧 {:.0}%", water_fill * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(34, 211, 238),
        );
        c_painter.text(
            egui::pos2(c_rect.right() - 4.0, c_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("⚡ {:.0}%", friction * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(245, 158, 11),
        );

        if c_resp.hovered() {
            let _ = c_resp.on_hover_text("Crystal Singing Bowl Rim & Hydro-Acoustic Loading\n[Drag horizontally: Stick-slip friction | Drag vertically: Water fill level]");
        }
    } else if flags.is_armonica {
        // Glass Armonica Spindle Axis & Concentric Bowl Visualizer
        let (a_resp, a_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let a_rect = a_resp.rect;
        a_painter.rect_filled(a_rect, 2.0, Color32::from_rgb(18, 12, 8));

        let mut speed = state
            .node_param_values
            .get("rotation_speed_rad_s")
            .copied()
            .unwrap_or(2.5);
        let mut force = state
            .node_param_values
            .get("normal_force_n")
            .copied()
            .unwrap_or(0.45);

        if a_resp.dragged() {
            if let Some(pos) = a_resp.interact_pointer_pos() {
                speed = 0.1 + ((pos.x - a_rect.left()) / a_rect.width()).clamp(0.0, 1.0) * 9.9;
                force = 0.05
                    + (1.0 - ((pos.y - a_rect.top()) / a_rect.height())).clamp(0.0, 1.0) * 0.95;
                state
                    .node_param_values
                    .insert("rotation_speed_rad_s".to_string(), speed);
                state
                    .node_param_values
                    .insert("normal_force_n".to_string(), force);
                if let Some(bus) = param_bus {
                    let pid_spd = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_spd).is_some() {
                        bus.set(pid_spd, speed);
                    }
                    let pid_frc = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_frc).is_some() {
                        bus.set(pid_frc, force);
                    }
                }
            }
        }

        // Central horizontal spindle axis
        let cy = a_rect.center().y;
        a_painter.line_segment(
            [
                egui::pos2(a_rect.left() + 10.0, cy),
                egui::pos2(a_rect.right() - 10.0, cy),
            ],
            Stroke::new(2.0_f32, Color32::from_rgb(148, 163, 184)),
        );

        // 5 Nested concentric glass cup profiles
        for (i, cup_r) in [12.0_f32, 16.0, 20.0, 24.0, 28.0].iter().enumerate() {
            let cx = a_rect.left() + 25.0 + i as f32 * 26.0;
            a_painter.line_segment(
                [egui::pos2(cx, cy - cup_r), egui::pos2(cx, cy + cup_r)],
                Stroke::new(1.5_f32, Color32::from_rgb(245, 158, 11)),
            );
        }

        // Wet finger contact indicator
        let contact_x = a_rect.left() + 25.0 + 3.0 * 26.0;
        a_painter.circle_filled(
            egui::pos2(contact_x, cy - 24.0),
            3.5,
            Color32::from_rgb(56, 189, 248),
        );

        // Readout
        a_painter.text(
            egui::pos2(a_rect.left() + 4.0, a_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("ω: {:.1} rad/s", speed),
            FontId::proportional(8.5),
            Color32::from_rgb(245, 158, 11),
        );
        a_painter.text(
            egui::pos2(a_rect.right() - 4.0, a_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("F: {:.2} N", force),
            FontId::proportional(8.5),
            Color32::from_rgb(56, 189, 248),
        );

        if a_resp.hovered() {
            let _ = a_resp.on_hover_text("Glass Armonica Spindle & Wet Friction Contact\n[Drag horizontally: Spindle angular velocity | Drag vertically: Normal force]");
        }
    } else if flags.is_hurdy {
        // Hurdy-Gurdy 2D Rosined Crank Wheel & Coup de Poignet Acceleration Visualizer
        let (h_resp, h_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let h_rect = h_resp.rect;
        h_painter.rect_filled(h_rect, 2.0, Color32::from_rgb(14, 18, 26));

        let mut crank_speed = state
            .node_param_values
            .get("crank_speed_rad_s")
            .copied()
            .unwrap_or(2.0 * std::f32::consts::PI);
        let mut wrist_accel = state
            .node_param_values
            .get("wrist_acceleration_pulse")
            .copied()
            .unwrap_or(1.2);

        if h_resp.dragged() {
            if let Some(pos) = h_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - h_rect.left()) / h_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - h_rect.top()) / h_rect.height())).clamp(0.0, 1.0);
                wrist_accel = norm_x * 5.0;
                crank_speed = norm_y * 4.0 * std::f32::consts::PI;
                state
                    .node_param_values
                    .insert("crank_speed_rad_s".to_string(), crank_speed);
                state
                    .node_param_values
                    .insert("wrist_acceleration_pulse".to_string(), wrist_accel);
                if let Some(bus) = param_bus {
                    let pid_speed = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_speed).is_some() {
                        bus.set(pid_speed, crank_speed);
                    }
                    let pid_accel = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_accel).is_some() {
                        bus.set(pid_accel, wrist_accel);
                    }
                }
            }
        }

        // Background grid
        for gx in 1..4 {
            let px = h_rect.left() + h_rect.width() * (gx as f32 / 4.0);
            h_painter.line_segment(
                [
                    egui::pos2(px, h_rect.top()),
                    egui::pos2(px, h_rect.bottom()),
                ],
                Stroke::new(0.5_f32, Color32::from_rgb(26, 36, 48)),
            );
        }

        // Wooden Rosined Wheel Circle Arc
        let wheel_center = egui::pos2(h_rect.left() + 45.0, h_rect.center().y);
        let wheel_r = 24.0;
        h_painter.circle_stroke(
            wheel_center,
            wheel_r,
            Stroke::new(2.5_f32, Color32::from_rgb(180, 83, 9)),
        );
        h_painter.circle_stroke(
            wheel_center,
            wheel_r - 3.0,
            Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)),
        );

        // Rotating crank indicator angle based on crank_speed
        let crank_angle = (crank_speed * 1.5) % (2.0 * std::f32::consts::PI);
        let crank_handle = egui::pos2(
            wheel_center.x + crank_angle.cos() * (wheel_r - 6.0),
            wheel_center.y + crank_angle.sin() * (wheel_r - 6.0),
        );
        h_painter.line_segment(
            [wheel_center, crank_handle],
            Stroke::new(2.0_f32, Color32::from_rgb(251, 191, 36)),
        );
        h_painter.circle_filled(crank_handle, 3.5, Color32::from_rgb(234, 88, 12));

        // Strings across wheel: Chanterelles & Bourdon Drone
        let str_y1 = h_rect.center().y - 10.0;
        let str_y2 = h_rect.center().y;
        let str_y3 = h_rect.center().y + 10.0;
        h_painter.line_segment(
            [
                egui::pos2(h_rect.left() + 10.0, str_y1),
                egui::pos2(h_rect.right() - 10.0, str_y1),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(56, 189, 248)),
        );
        h_painter.line_segment(
            [
                egui::pos2(h_rect.left() + 10.0, str_y2),
                egui::pos2(h_rect.right() - 10.0, str_y2),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(56, 189, 248)),
        );
        h_painter.line_segment(
            [
                egui::pos2(h_rect.left() + 10.0, str_y3),
                egui::pos2(h_rect.right() - 10.0, str_y3),
            ],
            Stroke::new(1.5_f32, Color32::from_rgb(16, 185, 129)),
        );

        // Coup de Poignet Wrist Impulse Puck
        let puck_x = h_rect.left() + (wrist_accel / 5.0).clamp(0.0, 1.0) * h_rect.width();
        let puck_y = h_rect.bottom()
            - (crank_speed / (4.0 * std::f32::consts::PI)).clamp(0.0, 1.0) * h_rect.height();
        h_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            5.0,
            Color32::from_rgb(239, 68, 68),
        );
        h_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 202, 202)),
        );

        // Readout
        h_painter.text(
            egui::pos2(h_rect.left() + 4.0, h_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("ω: {:.1} rad/s", crank_speed),
            FontId::proportional(8.5),
            Color32::from_rgb(251, 191, 36),
        );
        h_painter.text(
            egui::pos2(h_rect.right() - 4.0, h_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Coup: {:.1}", wrist_accel),
            FontId::proportional(8.5),
            Color32::from_rgb(239, 68, 68),
        );

        if h_resp.hovered() {
            let _ = h_resp.on_hover_text("Hurdy-Gurdy Rosined Crank Wheel & Coup de Poignet\n[Drag horizontally: Wrist impulse | Drag vertically: Crank speed]");
        }
    } else if flags.is_trompette {
        // Trompette Chien Buzzing Bridge 2D Collision Gap Visualizer
        let (t_resp, t_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let t_rect = t_resp.rect;
        t_painter.rect_filled(t_rect, 2.0, Color32::from_rgb(24, 12, 14));

        let mut clearance_gap = state
            .node_param_values
            .get("chien_gap_clearance_mm")
            .copied()
            .unwrap_or(0.35);
        let mut strike_force = state
            .node_param_values
            .get("strike_force")
            .copied()
            .unwrap_or(4.0);

        if t_resp.dragged() {
            if let Some(pos) = t_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - t_rect.left()) / t_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - t_rect.top()) / t_rect.height())).clamp(0.0, 1.0);
                clearance_gap = 0.05 + norm_x * (1.20 - 0.05);
                strike_force = norm_y * 10.0;
                state
                    .node_param_values
                    .insert("chien_gap_clearance_mm".to_string(), clearance_gap);
                state
                    .node_param_values
                    .insert("strike_force".to_string(), strike_force);
                if let Some(bus) = param_bus {
                    let pid_gap = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_gap).is_some() {
                        bus.set(pid_gap, clearance_gap);
                    }
                    let pid_force = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_force).is_some() {
                        bus.set(pid_force, strike_force);
                    }
                }
            }
        }

        // Soundboard Bone Striking Plate (rigid obstacle barrier)
        let plate_y = t_rect.bottom() - 14.0;
        t_painter.line_segment(
            [
                egui::pos2(t_rect.left() + 8.0, plate_y),
                egui::pos2(t_rect.right() - 8.0, plate_y),
            ],
            Stroke::new(3.0_f32, Color32::from_rgb(226, 232, 240)),
        );

        // Resting Dog Foot Footprint with clearance gap
        let gap_px = (clearance_gap / 1.20) * 16.0;
        let dog_foot_y = plate_y - gap_px - 2.0;

        // Rocking Chien (dog bridge) contour (asymmetric triangular bridge)
        let pivot_pt = egui::pos2(t_rect.left() + 30.0, plate_y - 2.0);
        let dog_foot_pt = egui::pos2(t_rect.right() - 40.0, dog_foot_y);
        let string_notch_pt = egui::pos2(t_rect.right() - 48.0, dog_foot_y - 22.0);

        t_painter.line_segment(
            [pivot_pt, dog_foot_pt],
            Stroke::new(2.5_f32, Color32::from_rgb(239, 68, 68)),
        );
        t_painter.line_segment(
            [dog_foot_pt, string_notch_pt],
            Stroke::new(2.5_f32, Color32::from_rgb(245, 158, 11)),
        );
        t_painter.line_segment(
            [string_notch_pt, pivot_pt],
            Stroke::new(2.0_f32, Color32::from_rgb(239, 68, 68)),
        );

        // Trompette vibrating buzzing string passing over notch
        t_painter.line_segment(
            [
                egui::pos2(t_rect.left() + 5.0, string_notch_pt.y - 2.0),
                egui::pos2(t_rect.right() - 5.0, string_notch_pt.y + 4.0),
            ],
            Stroke::new(1.8_f32, Color32::from_rgb(251, 191, 36)),
        );

        // Collision Impact Sparkles if striking force is high
        if strike_force > 2.0 {
            t_painter.circle_filled(
                egui::pos2(dog_foot_pt.x, plate_y),
                2.5,
                Color32::from_rgb(254, 240, 138),
            );
        }

        // Readout
        t_painter.text(
            egui::pos2(t_rect.left() + 4.0, t_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Gap: {:.2} mm", clearance_gap),
            FontId::proportional(8.5),
            Color32::from_rgb(239, 68, 68),
        );
        t_painter.text(
            egui::pos2(t_rect.right() - 4.0, t_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Force: {:.1} N", strike_force),
            FontId::proportional(8.5),
            Color32::from_rgb(245, 158, 11),
        );

        if t_resp.hovered() {
            let _ = t_resp.on_hover_text("Trompette Chien Buzzing Bridge Collision Gap\n[Drag horizontally: Clearance gap | Drag vertically: Coup strike force]");
        }
    } else if flags.is_hoa {
        // 5th-Order Ambisonics 2D Polar Radar Disk Visualizer
        let (h_resp, h_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let h_rect = h_resp.rect;
        h_painter.rect_filled(h_rect, 2.0, Color32::from_rgb(6, 10, 18));

        let mut azimuth = state
            .node_param_values
            .get("azimuth_deg")
            .or_else(|| state.node_param_values.get("yaw"))
            .or_else(|| state.node_param_values.get("spherical_yaw"))
            .copied()
            .unwrap_or(45.0);
        let mut elevation = state
            .node_param_values
            .get("elevation_deg")
            .or_else(|| state.node_param_values.get("pitch"))
            .or_else(|| state.node_param_values.get("spherical_pitch"))
            .copied()
            .unwrap_or(20.0);

        if h_resp.dragged() {
            if let Some(pos) = h_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - h_rect.left()) / h_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - h_rect.top()) / h_rect.height())).clamp(0.0, 1.0);
                azimuth = -180.0 + norm_x * 360.0;
                elevation = -90.0 + norm_y * 180.0;
                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), azimuth);
                state
                    .node_param_values
                    .insert("elevation_deg".to_string(), elevation);
                state.node_param_values.insert("yaw".to_string(), azimuth);
                state
                    .node_param_values
                    .insert("pitch".to_string(), elevation);
                state
                    .node_param_values
                    .insert("spherical_yaw".to_string(), azimuth);
                state
                    .node_param_values
                    .insert("spherical_pitch".to_string(), elevation);
                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_az).is_some() {
                        bus.set(pid_az, azimuth);
                    }
                    let pid_el = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_el).is_some() {
                        bus.set(pid_el, elevation);
                    }
                }
            }
        }

        // Draw Radar Circle & Concentric Rings
        let center = h_rect.center();
        let radius = 28.0_f32;
        h_painter.circle_filled(center, radius, Color32::from_rgb(8, 14, 26));
        h_painter.circle_stroke(
            center,
            radius,
            Stroke::new(1.0_f32, Color32::from_rgb(14, 165, 233)),
        );
        h_painter.circle_stroke(
            center,
            radius * 0.6,
            Stroke::new(0.5_f32, Color32::from_rgb(30, 48, 75)),
        );

        // Compass crosshairs
        h_painter.line_segment(
            [
                egui::pos2(center.x - radius, center.y),
                egui::pos2(center.x + radius, center.y),
            ],
            Stroke::new(0.5_f32, Color32::from_rgb(30, 48, 75)),
        );
        h_painter.line_segment(
            [
                egui::pos2(center.x, center.y - radius),
                egui::pos2(center.x, center.y + radius),
            ],
            Stroke::new(0.5_f32, Color32::from_rgb(30, 48, 75)),
        );

        // Puck position on radar disk
        let az_rad = azimuth.to_radians();
        let el_rad = elevation.to_radians();
        let r_norm = (el_rad.cos() * 0.85).clamp(0.1, 1.0);
        let puck_pos = egui::pos2(
            center.x + az_rad.sin() * radius * r_norm,
            center.y - az_rad.cos() * radius * r_norm,
        );

        // Wavefront ripple ring
        h_painter.circle_stroke(
            puck_pos,
            7.0,
            Stroke::new(1.0_f32, Color32::from_rgb(34, 211, 238)),
        );
        h_painter.circle_filled(puck_pos, 3.5, Color32::from_rgb(244, 63, 94));

        // Readout
        h_painter.text(
            egui::pos2(h_rect.left() + 4.0, h_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Az: {:+.0}°", azimuth),
            FontId::proportional(8.5),
            Color32::from_rgb(56, 189, 248),
        );
        h_painter.text(
            egui::pos2(h_rect.right() - 4.0, h_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("El: {:+.0}°", elevation),
            FontId::proportional(8.5),
            Color32::from_rgb(34, 211, 238),
        );

        if h_resp.hovered() {
            let _ = h_resp.on_hover_text("5th-Order Ambisonics (HOA5) 3D Radar Disk\n[Drag horizontally: Azimuth [-180°..+180°] | Drag vertically: Elevation [-90°..+90°]]");
        }
    } else if flags.is_neural {
        // 2D Neural Timbre Morphing Orb Mini Visualizer
        let (n_resp, n_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let n_rect = n_resp.rect;
        n_painter.rect_filled(n_rect, 2.0, Color32::from_rgb(8, 12, 22));

        let mut morph_x = state
            .node_param_values
            .get("morph_x")
            .or_else(|| state.node_param_values.get("timbre_x"))
            .copied()
            .unwrap_or(-0.35);
        let mut morph_y = state
            .node_param_values
            .get("morph_y")
            .or_else(|| state.node_param_values.get("timbre_y"))
            .copied()
            .unwrap_or(0.70);

        if n_resp.dragged() {
            if let Some(pos) = n_resp.interact_pointer_pos() {
                let nx = ((pos.x - n_rect.left()) / n_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - n_rect.top()) / n_rect.height())).clamp(0.0, 1.0);
                morph_x = -1.0 + nx * 2.0;
                morph_y = -1.0 + ny * 2.0;
                state
                    .node_param_values
                    .insert("morph_x".to_string(), morph_x);
                state
                    .node_param_values
                    .insert("morph_y".to_string(), morph_y);
                state
                    .node_param_values
                    .insert("timbre_x".to_string(), morph_x);
                state
                    .node_param_values
                    .insert("timbre_y".to_string(), morph_y);
                if let Some(bus) = param_bus {
                    let pid_x = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_x).is_some() {
                        bus.set(pid_x, morph_x);
                    }
                    let pid_y = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_y).is_some() {
                        bus.set(pid_y, morph_y);
                    }
                }
            }
        }

        // Background Crosshairs
        let center = n_rect.center();
        n_painter.line_segment(
            [
                egui::pos2(n_rect.left() + 10.0, center.y),
                egui::pos2(n_rect.right() - 10.0, center.y),
            ],
            Stroke::new(0.5_f32, Color32::from_rgb(30, 48, 75)),
        );
        n_painter.line_segment(
            [
                egui::pos2(center.x, n_rect.top() + 6.0),
                egui::pos2(center.x, n_rect.bottom() - 6.0),
            ],
            Stroke::new(0.5_f32, Color32::from_rgb(30, 48, 75)),
        );

        // Corner Anchors
        let anchors = [
            (
                n_rect.left() + 18.0,
                n_rect.top() + 14.0,
                Color32::from_rgb(245, 158, 11),
            ), // Acoustic (Amber)
            (
                n_rect.right() - 18.0,
                n_rect.top() + 14.0,
                Color32::from_rgb(34, 211, 238),
            ), // Metallic (Cyan)
            (
                n_rect.right() - 18.0,
                n_rect.bottom() - 14.0,
                Color32::from_rgb(244, 63, 94),
            ), // Cyber (Rose)
            (
                n_rect.left() + 18.0,
                n_rect.bottom() - 14.0,
                Color32::from_rgb(168, 85, 247),
            ), // Sub (Purple)
        ];
        for (ax, ay, col) in anchors {
            n_painter.circle_filled(egui::pos2(ax, ay), 3.0, col);
        }

        // Puck Position
        let half_w = n_rect.width() * 0.42;
        let half_h = n_rect.height() * 0.38;
        let puck_pos = egui::pos2(center.x + morph_x * half_w, center.y - morph_y * half_h);

        // Lines from center to puck
        n_painter.line_segment(
            [center, puck_pos],
            Stroke::new(1.0_f32, Color32::from_rgb(244, 63, 94).gamma_multiply(0.5)),
        );
        n_painter.circle_stroke(
            puck_pos,
            6.0,
            Stroke::new(1.0_f32, Color32::from_rgb(244, 63, 94).gamma_multiply(0.6)),
        );
        n_painter.circle_filled(puck_pos, 3.5, Color32::from_rgb(244, 63, 94));
        n_painter.circle_filled(puck_pos, 1.5, Color32::WHITE);

        // Readout
        n_painter.text(
            egui::pos2(n_rect.left() + 4.0, n_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("X: {:+.2}", morph_x),
            FontId::proportional(8.5),
            Color32::from_rgb(244, 63, 94),
        );
        n_painter.text(
            egui::pos2(n_rect.right() - 4.0, n_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Y: {:+.2}", morph_y),
            FontId::proportional(8.5),
            Color32::from_rgb(168, 85, 247),
        );

        if n_resp.hovered() {
            let _ = n_resp.on_hover_text("2D Neural Timbre Morphing Orb\n[Drag horizontally: Latent X [-1.0..+1.0] | Drag vertically: Latent Y [-1.0..+1.0]]");
        }
    } else if flags.is_bowed {
        // Bowed String Acoustic Friction & Helmholtz Displacement Mini Visualizer
        let (b_resp, b_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let b_rect = b_resp.rect;
        b_painter.rect_filled(b_rect, 2.0, Color32::from_rgb(12, 16, 26));

        let mut speed = state
            .node_param_values
            .get("bow_speed_mps")
            .copied()
            .unwrap_or(0.45);
        let mut force = state
            .node_param_values
            .get("bow_force_n")
            .copied()
            .unwrap_or(1.25);

        if b_resp.dragged() {
            if let Some(pos) = b_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - b_rect.left()) / b_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - b_rect.top()) / b_rect.height())).clamp(0.0, 1.0);
                speed = 0.01 + norm_x * (2.00 - 0.01);
                force = 0.05 + norm_y * (5.00 - 0.05);
                state
                    .node_param_values
                    .insert("bow_speed_mps".to_string(), speed);
                state
                    .node_param_values
                    .insert("bow_force_n".to_string(), force);
                if let Some(bus) = param_bus {
                    let pid_spd = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_spd).is_some() {
                        bus.set(pid_spd, speed);
                    }
                    let pid_frc = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_frc).is_some() {
                        bus.set(pid_frc, force);
                    }
                }
            }
        }

        // Background Schelleng limit boundary shade
        b_painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(b_rect.left() + 20.0, b_rect.top() + 10.0),
                egui::pos2(b_rect.right() - 20.0, b_rect.bottom() - 10.0),
            ),
            2.0,
            Color32::from_rgb(18, 26, 42),
        );

        // Bridge obstacle marker line
        let bridge_x = b_rect.right() - 16.0;
        b_painter.line_segment(
            [
                egui::pos2(bridge_x, b_rect.top() + 6.0),
                egui::pos2(bridge_x, b_rect.bottom() - 6.0),
            ],
            Stroke::new(2.5_f32, Color32::from_rgb(245, 158, 11)),
        );

        // Vibrating Helmholtz string contour
        let center_y = b_rect.center().y;
        let steps = 24;
        let mut prev_str_pt = None;
        for i in 0..steps {
            let nx = i as f32 / (steps - 1) as f32;
            let sx = b_rect.left() + 10.0 + nx * (bridge_x - b_rect.left() - 10.0);
            let disp = (nx * std::f32::consts::PI).sin() * 8.0 * (force / 3.0).clamp(0.2, 1.5);
            let sy = center_y - disp;
            let pt = egui::pos2(sx, sy);
            if let Some(last) = prev_str_pt {
                b_painter.line_segment(
                    [last, pt],
                    Stroke::new(1.8_f32, Color32::from_rgb(56, 189, 248)),
                );
            }
            prev_str_pt = Some(pt);
        }

        // Bow contact puck
        let norm_spd = ((speed - 0.01) / 1.99).clamp(0.0, 1.0);
        let norm_frc = ((force - 0.05) / 4.95).clamp(0.0, 1.0);
        let puck_x = b_rect.left() + norm_spd * b_rect.width();
        let puck_y = b_rect.bottom() - norm_frc * b_rect.height();
        b_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(239, 68, 68),
        );
        b_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 202, 202)),
        );

        // Readout
        b_painter.text(
            egui::pos2(b_rect.left() + 4.0, b_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("v: {:.2} m/s", speed),
            FontId::proportional(8.5),
            Color32::from_rgb(56, 189, 248),
        );
        b_painter.text(
            egui::pos2(b_rect.right() - 4.0, b_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Fn: {:.2} N", force),
            FontId::proportional(8.5),
            Color32::from_rgb(239, 68, 68),
        );

        if b_resp.hovered() {
            let _ = b_resp.on_hover_text("Bowed String Acoustic Friction & Helmholtz Waveguide\n[Drag horizontally: Bow speed [0.01..2.00 m/s] | Drag vertically: Normal bow force [0.05..5.00 N]]");
        }
    } else if flags.is_shakuhachi {
        // Shakuhachi Bamboo Flute Utaguchi Blowing Edge Mini Visualizer
        let (s_resp, s_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let s_rect = s_resp.rect;
        s_painter.rect_filled(s_rect, 2.0, Color32::from_rgb(8, 20, 16));

        let mut jet_vel = state
            .node_param_values
            .get("jet_velocity_mps")
            .copied()
            .unwrap_or(19.0);
        let mut utaguchi_ang = state
            .node_param_values
            .get("utaguchi_angle_deg")
            .copied()
            .unwrap_or(38.0);

        if s_resp.dragged() {
            if let Some(pos) = s_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - s_rect.left()) / s_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - s_rect.top()) / s_rect.height())).clamp(0.0, 1.0);
                jet_vel = 4.0 + norm_x * (42.0 - 4.0);
                utaguchi_ang = 10.0 + norm_y * (60.0 - 10.0);
                state
                    .node_param_values
                    .insert("jet_velocity_mps".to_string(), jet_vel);
                state
                    .node_param_values
                    .insert("utaguchi_angle_deg".to_string(), utaguchi_ang);
                if let Some(bus) = param_bus {
                    let pid_jet = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_jet).is_some() {
                        bus.set(pid_jet, jet_vel);
                    }
                    let pid_ang = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_ang).is_some() {
                        bus.set(pid_ang, utaguchi_ang);
                    }
                }
            }
        }

        // Cylindrical Bamboo Flute Bore
        let bore_top = s_rect.top() + 16.0;
        let bore_bot = s_rect.bottom() - 16.0;
        s_painter.line_segment(
            [
                egui::pos2(s_rect.left() + 35.0, bore_top),
                egui::pos2(s_rect.right() - 8.0, bore_top),
            ],
            Stroke::new(2.0_f32, Color32::from_rgb(180, 83, 9)),
        );
        s_painter.line_segment(
            [
                egui::pos2(s_rect.left() + 35.0, bore_bot),
                egui::pos2(s_rect.right() - 8.0, bore_bot),
            ],
            Stroke::new(2.0_f32, Color32::from_rgb(180, 83, 9)),
        );

        // Sharp Utaguchi Blowing Wedge Edge
        let wedge_tip = egui::pos2(s_rect.left() + 35.0, bore_top + 4.0);
        let wedge_back = egui::pos2(s_rect.left() + 48.0, bore_top - 6.0);
        s_painter.line_segment(
            [wedge_tip, wedge_back],
            Stroke::new(2.5_f32, Color32::from_rgb(52, 211, 153)),
        );

        // Air jet stream vortex
        let jet_rad = utaguchi_ang.to_radians();
        let jet_origin = egui::pos2(s_rect.left() + 12.0, bore_top - 8.0);
        let jet_end = egui::pos2(
            jet_origin.x + jet_rad.cos() * 26.0,
            jet_origin.y + jet_rad.sin() * 26.0,
        );
        s_painter.line_segment(
            [jet_origin, jet_end],
            Stroke::new(2.0_f32, Color32::from_rgb(56, 189, 248)),
        );

        // Touch puck
        let norm_v = ((jet_vel - 4.0) / 38.0).clamp(0.0, 1.0);
        let norm_a = ((utaguchi_ang - 10.0) / 50.0).clamp(0.0, 1.0);
        let puck_x = s_rect.left() + norm_v * s_rect.width();
        let puck_y = s_rect.bottom() - norm_a * s_rect.height();
        s_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(52, 211, 153),
        );
        s_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(167, 243, 208)),
        );

        // Readout
        s_painter.text(
            egui::pos2(s_rect.left() + 4.0, s_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Jet: {:.1} m/s", jet_vel),
            FontId::proportional(8.5),
            Color32::from_rgb(56, 189, 248),
        );
        s_painter.text(
            egui::pos2(s_rect.right() - 4.0, s_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Angle: {:.0}°", utaguchi_ang),
            FontId::proportional(8.5),
            Color32::from_rgb(52, 211, 153),
        );

        if s_resp.hovered() {
            let _ = s_resp.on_hover_text("Shakuhachi Bamboo Flute Utaguchi Chiff\n[Drag horizontally: Air jet velocity [4..42 m/s] | Drag vertically: Blowing angle [10..60°]]");
        }
    } else if flags.is_sitar {
        // Sitar Curved Jawari Bridge & Meend Deflection Mini Visualizer
        let (sit_resp, sit_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sit_rect = sit_resp.rect;
        sit_painter.rect_filled(sit_rect, 2.0, Color32::from_rgb(20, 16, 12));

        let mut meend = state
            .node_param_values
            .get("meend_pull_semitones")
            .copied()
            .unwrap_or(1.5);
        let mut strike_vel = state
            .node_param_values
            .get("strike_velocity")
            .copied()
            .unwrap_or(0.75);
        let jawari_gap = state
            .node_param_values
            .get("jawari_gap_mm")
            .copied()
            .unwrap_or(0.18);

        if sit_resp.dragged() {
            if let Some(pos) = sit_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - sit_rect.left()) / sit_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sit_rect.top()) / sit_rect.height())).clamp(0.0, 1.0);
                meend = norm_x * 5.0;
                strike_vel = 0.05 + norm_y * 0.95;
                state
                    .node_param_values
                    .insert("meend_pull_semitones".to_string(), meend);
                state
                    .node_param_values
                    .insert("strike_velocity".to_string(), strike_vel);
                if let Some(bus) = param_bus {
                    let pid_vel = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_vel).is_some() {
                        bus.set(pid_vel, strike_vel);
                    }
                    let pid_meend = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_meend).is_some() {
                        bus.set(pid_meend, meend);
                    }
                }
            }
        }

        // Parabolic Jawari bridge boundary line
        let obstacle_bound = -0.3 + (jawari_gap - 0.18) * 0.5;
        let obst_y = sit_rect.bottom() - (obstacle_bound + 1.0) * 0.5 * sit_rect.height();
        sit_painter.line_segment(
            [
                egui::pos2(sit_rect.left() + 4.0, obst_y),
                egui::pos2(sit_rect.right() - 4.0, obst_y),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(239, 68, 68)),
        );

        // Vibrating clipped string waveform
        let steps = 24;
        let mut prev_pt = None;
        for i in 0..=steps {
            let col_t = i as f32 / steps as f32;
            let fundamental = (col_t * 6.0 * std::f32::consts::PI * (1.0 + meend * 0.15)).sin();
            let harmonic2 = 0.5 * (col_t * 12.0 * std::f32::consts::PI).sin();
            let raw_wave = (fundamental * 0.7 + harmonic2 * 0.3) * strike_vel;
            let clipped_wave = raw_wave.max(obstacle_bound);
            let norm_wave = (clipped_wave + 1.0) * 0.5;

            let px = sit_rect.left() + 4.0 + col_t * (sit_rect.width() - 8.0);
            let py = sit_rect.bottom() - 4.0 - norm_wave * (sit_rect.height() - 14.0);
            let pt = egui::pos2(px, py);
            if let Some(last) = prev_pt {
                sit_painter.line_segment(
                    [last, pt],
                    Stroke::new(1.8_f32, Color32::from_rgb(6, 182, 212)),
                );
            }
            prev_pt = Some(pt);
        }

        // Touch puck
        let norm_m = (meend / 5.0).clamp(0.0, 1.0);
        let norm_v = ((strike_vel - 0.05) / 0.95).clamp(0.0, 1.0);
        let puck_x = sit_rect.left() + norm_m * sit_rect.width();
        let puck_y = sit_rect.bottom() - norm_v * sit_rect.height();
        sit_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(245, 158, 11),
        );
        sit_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 240, 138)),
        );

        // Readout
        sit_painter.text(
            egui::pos2(sit_rect.left() + 4.0, sit_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Meend: +{:.1}st", meend),
            FontId::proportional(8.5),
            Color32::from_rgb(6, 182, 212),
        );
        sit_painter.text(
            egui::pos2(sit_rect.right() - 4.0, sit_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Vel: {:.2}", strike_vel),
            FontId::proportional(8.5),
            Color32::from_rgb(245, 158, 11),
        );

        if sit_resp.hovered() {
            let _ = sit_resp.on_hover_text("Sitar Curved Jawari Bridge & Meend Deflection\n[Drag horizontally: Meend bend [0..5 st] | Drag vertically: Mizrab strike [0.05..1.00]]");
        }
    } else if flags.is_turkish_ney {
        // Turkish Ney Reed Flute & Baspare Horn Mini Visualizer
        let (ney_resp, ney_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ney_rect = ney_resp.rect;
        ney_painter.rect_filled(ney_rect, 2.0, Color32::from_rgb(10, 22, 24));

        let mut jet_vel = state
            .node_param_values
            .get("jet_velocity_mps")
            .copied()
            .unwrap_or(18.5);
        let mut embouchure_ang = state
            .node_param_values
            .get("embouchure_angle_deg")
            .copied()
            .unwrap_or(42.0);

        if ney_resp.dragged() {
            if let Some(pos) = ney_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - ney_rect.left()) / ney_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - ney_rect.top()) / ney_rect.height())).clamp(0.0, 1.0);
                embouchure_ang = 15.0 + norm_x * 50.0;
                jet_vel = 5.0 + norm_y * 40.0;
                state
                    .node_param_values
                    .insert("embouchure_angle_deg".to_string(), embouchure_ang);
                state
                    .node_param_values
                    .insert("jet_velocity_mps".to_string(), jet_vel);
                if let Some(bus) = param_bus {
                    let pid_jet = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_jet).is_some() {
                        bus.set(pid_jet, jet_vel);
                    }
                    let pid_ang = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_ang).is_some() {
                        bus.set(pid_ang, embouchure_ang);
                    }
                }
            }
        }

        // Cylindrical Bamboo Flute Bore
        let bore_top = ney_rect.top() + 16.0;
        let bore_bot = ney_rect.bottom() - 16.0;
        ney_painter.line_segment(
            [
                egui::pos2(ney_rect.left() + 32.0, bore_top),
                egui::pos2(ney_rect.right() - 8.0, bore_top),
            ],
            Stroke::new(1.8_f32, Color32::from_rgb(20, 184, 166)),
        );
        ney_painter.line_segment(
            [
                egui::pos2(ney_rect.left() + 32.0, bore_bot),
                egui::pos2(ney_rect.right() - 8.0, bore_bot),
            ],
            Stroke::new(1.8_f32, Color32::from_rgb(20, 184, 166)),
        );

        // Baspare Horn Mouthpiece Head
        let horn_top = egui::pos2(ney_rect.left() + 32.0, bore_top - 4.0);
        let horn_bot = egui::pos2(ney_rect.left() + 32.0, bore_bot + 4.0);
        let horn_rim = egui::pos2(ney_rect.left() + 16.0, ney_rect.center().y);
        ney_painter.line_segment(
            [horn_top, horn_rim],
            Stroke::new(2.2_f32, Color32::from_rgb(251, 191, 36)),
        );
        ney_painter.line_segment(
            [horn_bot, horn_rim],
            Stroke::new(2.2_f32, Color32::from_rgb(251, 191, 36)),
        );

        // Air jet stream vortex
        let jet_rad = embouchure_ang.to_radians();
        let jet_origin = egui::pos2(ney_rect.left() + 12.0, bore_top - 6.0);
        let jet_end = egui::pos2(
            jet_origin.x + jet_rad.cos() * 24.0,
            jet_origin.y + jet_rad.sin() * 24.0,
        );
        ney_painter.line_segment(
            [jet_origin, jet_end],
            Stroke::new(2.0_f32, Color32::from_rgb(45, 212, 191)),
        );

        // Touch puck
        let norm_a = ((embouchure_ang - 15.0) / 50.0).clamp(0.0, 1.0);
        let norm_v = ((jet_vel - 5.0) / 40.0).clamp(0.0, 1.0);
        let puck_x = ney_rect.left() + norm_a * ney_rect.width();
        let puck_y = ney_rect.bottom() - norm_v * ney_rect.height();
        ney_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(45, 212, 191),
        );
        ney_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(153, 246, 228)),
        );

        // Readout
        ney_painter.text(
            egui::pos2(ney_rect.left() + 4.0, ney_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Jet: {:.1} m/s", jet_vel),
            FontId::proportional(8.5),
            Color32::from_rgb(45, 212, 191),
        );
        ney_painter.text(
            egui::pos2(ney_rect.right() - 4.0, ney_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Angle: {:.0}°", embouchure_ang),
            FontId::proportional(8.5),
            Color32::from_rgb(251, 191, 36),
        );

        if ney_resp.hovered() {
            let _ = ney_resp.on_hover_text("Turkish Ney Reed Flute & Baspare Horn Embouchure\n[Drag horizontally: Embouchure angle [15..65°] | Drag vertically: Airjet velocity [5..45 m/s]]");
        }
    } else if flags.is_steelpan {
        // Caribbean Steelpan Annular Ring Resonance & Modal Strike Mini Visualizer
        let (pan_resp, pan_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let pan_rect = pan_resp.rect;
        pan_painter.rect_filled(pan_rect, 2.0, Color32::from_rgb(12, 18, 28));

        let mut strike_rad = state
            .node_param_values
            .get("strike_radial_pos")
            .copied()
            .unwrap_or(0.45);
        let mut strike_vel = state
            .node_param_values
            .get("strike_velocity")
            .copied()
            .unwrap_or(0.75);

        if pan_resp.dragged() {
            if let Some(pos) = pan_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - pan_rect.left()) / pan_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - pan_rect.top()) / pan_rect.height())).clamp(0.0, 1.0);
                strike_rad = 0.05 + norm_x * 0.90;
                strike_vel = 0.10 + norm_y * 0.90;
                state
                    .node_param_values
                    .insert("strike_radial_pos".to_string(), strike_rad);
                state
                    .node_param_values
                    .insert("strike_velocity".to_string(), strike_vel);
                state
                    .node_param_values
                    .insert("strike_vel".to_string(), strike_vel);
                if let Some(bus) = param_bus {
                    let pid_rad = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_rad).is_some() {
                        bus.set(pid_rad, strike_rad);
                    }
                    let pid_vel = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_vel).is_some() {
                        bus.set(pid_vel, strike_vel);
                    }
                }
            }
        }

        // Left 45%: Concave Oil Barrel Bowl & Concentric Annular Rings
        let bowl_center = egui::pos2(pan_rect.left() + 36.0, pan_rect.center().y);
        let bowl_radius = 26.0;
        pan_painter.circle_filled(bowl_center, bowl_radius, Color32::from_rgb(18, 26, 40));
        pan_painter.circle_stroke(
            bowl_center,
            bowl_radius,
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );

        // Annular concentric rings
        for r_idx in 1..=3 {
            let ring_r = bowl_radius * (r_idx as f32 / 3.5);
            pan_painter.circle_stroke(
                bowl_center,
                ring_r,
                Stroke::new(0.8_f32, Color32::from_rgb(38, 56, 82)),
            );
        }

        // Strike puck on the annular bowl
        let puck_dist = (strike_rad / 0.95).clamp(0.0, 1.0) * (bowl_radius - 4.0);
        let puck_pos = egui::pos2(
            bowl_center.x + puck_dist * 0.707,
            bowl_center.y - puck_dist * 0.707,
        );
        pan_painter.circle_filled(puck_pos, 4.0, Color32::from_rgb(255, 107, 43));
        pan_painter.circle_stroke(
            puck_pos,
            6.0,
            Stroke::new(1.0_f32, Color32::from_rgb(254, 215, 170)),
        );

        // Right 55%: Modal Harmonic Resonance Spectrum Bars
        let bars_start_x = pan_rect.left() + 76.0;
        let bars_w = pan_rect.right() - bars_start_x - 8.0;
        let num_bars = 6;
        let bar_slot = bars_w / num_bars as f32;
        let fund_w = (1.0 - strike_rad * 0.7).clamp(0.2, 1.0);
        let oct_w = (std::f32::consts::PI * strike_rad)
            .sin()
            .abs()
            .clamp(0.1, 1.0);
        let harm_weights = [
            fund_w * 0.9,
            oct_w * strike_vel,
            strike_rad * strike_vel * 0.8,
            (1.0 - strike_rad * 0.5) * 0.6,
            strike_rad * 0.7,
            strike_vel * 0.5,
        ];

        for (b_i, &w) in harm_weights.iter().enumerate() {
            let bx = bars_start_x + b_i as f32 * bar_slot + 2.0;
            let bar_h = (w.clamp(0.05, 1.0) * (pan_rect.height() - 24.0)).max(2.0);
            let bar_rect = egui::Rect::from_min_size(
                egui::pos2(bx, pan_rect.bottom() - 6.0 - bar_h),
                egui::vec2(bar_slot - 4.0, bar_h),
            );
            let col = if b_i == 0 {
                Color32::from_rgb(0, 229, 255)
            } else if b_i == 1 {
                Color32::from_rgb(56, 189, 248)
            } else {
                Color32::from_rgb(14, 165, 233)
            };
            pan_painter.rect_filled(bar_rect, 1.0, col);
        }

        // Readout
        pan_painter.text(
            egui::pos2(pan_rect.left() + 4.0, pan_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Rad: {:.2}R", strike_rad),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );
        pan_painter.text(
            egui::pos2(pan_rect.right() - 4.0, pan_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Vel: {:.0}%", strike_vel * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 107, 43),
        );

        if pan_resp.hovered() {
            let _ = pan_resp.on_hover_text("Caribbean Steelpan Annular Ring Resonance\n[Drag horizontally: Radial strike position [0.05..0.95 R] | Drag vertically: Mallet velocity [10..100%]]");
        }
    } else {
        return false;
    }
    true
}
