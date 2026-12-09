#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_03(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_vocal_tract {
        // Vocal Tract 44-Cylinder Area Function Mini Visualizer
        let (vocal_resp, vocal_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let v_rect = vocal_resp.rect;
        vocal_painter.rect_filled(v_rect, 2.0, Color32::from_rgb(10, 18, 24));

        let mut tongue_pos = state
            .node_param_values
            .get("tongue_position")
            .copied()
            .unwrap_or(0.75);
        let mut tongue_h = state
            .node_param_values
            .get("tongue_height")
            .copied()
            .unwrap_or(0.85);

        if vocal_resp.dragged() {
            if let Some(pos) = vocal_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - v_rect.left()) / v_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - v_rect.top()) / v_rect.height())).clamp(0.0, 1.0);
                tongue_pos = norm_x;
                tongue_h = norm_y;
                state
                    .node_param_values
                    .insert("tongue_position".to_string(), tongue_pos);
                state
                    .node_param_values
                    .insert("tongue_height".to_string(), tongue_h);
                state
                    .node_param_values
                    .insert("tongue_pos".to_string(), tongue_pos);
                state
                    .node_param_values
                    .insert("tongue_ht".to_string(), tongue_h);
                if let Some(bus) = param_bus {
                    let pid_pos = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_pos).is_some() {
                        bus.set(pid_pos, tongue_pos);
                    }
                    let pid_h = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_h).is_some() {
                        bus.set(pid_h, tongue_h);
                    }
                }
            }
        }

        // Background grid
        for g in 1..4 {
            let gx = v_rect.left() + (g as f32 / 4.0) * v_rect.width();
            vocal_painter.line_segment(
                [
                    egui::pos2(gx, v_rect.top() + 4.0),
                    egui::pos2(gx, v_rect.bottom() - 4.0),
                ],
                Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(52, 211, 153, 40)),
            );
        }

        // 44-Cylinder acoustic tube area profile contour
        let center_idx = 12.0 + tongue_pos * 24.0;
        let cy = v_rect.center().y;
        let cyl_steps = 22;
        for i in 0..cyl_steps {
            let frac = i as f32 / (cyl_steps - 1) as f32;
            let px = v_rect.left() + 6.0 + frac * (v_rect.width() - 12.0);
            let dist = (i as f32 * 2.0 - center_idx).abs();
            let constriction = if dist < 7.0 {
                (1.0 - dist / 7.0).powi(2)
            } else {
                0.0
            };
            let half_h = 4.0 + (1.0 - constriction * tongue_h * 0.75) * 16.0;
            vocal_painter.line_segment(
                [egui::pos2(px, cy - half_h), egui::pos2(px, cy + half_h)],
                Stroke::new(1.5_f32, Color32::from_rgb(52, 211, 153)),
            );
        }

        // Draggable Tongue Puck
        let puck_x = v_rect.left() + tongue_pos.clamp(0.0, 1.0) * v_rect.width();
        let puck_y = v_rect.bottom() - tongue_h.clamp(0.0, 1.0) * v_rect.height();
        vocal_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.5,
            Color32::from_rgb(52, 211, 153),
        );
        vocal_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.5,
            Stroke::new(1.0_f32, Color32::from_rgb(167, 243, 208)),
        );

        // Readout
        vocal_painter.text(
            egui::pos2(v_rect.left() + 4.0, v_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Pos: {:.2}", tongue_pos),
            FontId::proportional(8.5),
            Color32::from_rgb(52, 211, 153),
        );
        vocal_painter.text(
            egui::pos2(v_rect.right() - 4.0, v_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Ht: {:.2}", tongue_h),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );

        if vocal_resp.hovered() {
            let _ = vocal_resp.on_hover_text("Vocal Tract 44-Cylinder Area Function HUD\n[Drag horizontally: Tongue position [0..1] | Drag vertically: Tongue constriction height [0..1]]");
        }
    } else if flags.is_rotary_speaker {
        // Rotary Speaker Dual-Rotor Leslie Cabinet & Doppler Mini Visualizer
        let (rot_resp, rot_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let r_rect = rot_resp.rect;
        rot_painter.rect_filled(r_rect, 2.0, Color32::from_rgb(10, 14, 22));

        let mut speed_mode = state
            .node_param_values
            .get("rotary_speed")
            .copied()
            .unwrap_or(2.0); // 0=Stop, 1=Chorale, 2=Tremolo, 3=Brake
        let mut horn_rpm = state
            .node_param_values
            .get("horn_rpm")
            .copied()
            .unwrap_or(395.0);

        if rot_resp.clicked() {
            speed_mode = (speed_mode + 1.0) % 4.0;
            horn_rpm = match speed_mode as i32 {
                1 => 40.0,
                2 => 400.0,
                _ => 0.0,
            };
            state
                .node_param_values
                .insert("rotary_speed".to_string(), speed_mode);
            state
                .node_param_values
                .insert("speed_state".to_string(), speed_mode);
            state
                .node_param_values
                .insert("horn_rpm".to_string(), horn_rpm);
            if let Some(bus) = param_bus {
                let pid_spd = summoner_core::param_bus::ParamId(
                    track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                );
                if bus.get(pid_spd).is_some() {
                    bus.set(pid_spd, speed_mode);
                }
                let pid_rpm = summoner_core::param_bus::ParamId(
                    track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                );
                if bus.get(pid_rpm).is_some() {
                    bus.set(pid_rpm, horn_rpm);
                }
            }
        }

        let cx = r_rect.center().x;
        let cy = r_rect.center().y;

        // Outer cabinet circle
        rot_painter.circle_stroke(
            egui::pos2(cx, cy),
            24.0,
            Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 85)),
        );

        // Rotating drum rotor (Blue-cyan)
        let drum_angle = horn_rpm * 0.02;
        let d_p1 = egui::pos2(cx + drum_angle.cos() * 20.0, cy + drum_angle.sin() * 20.0);
        let d_p2 = egui::pos2(cx - drum_angle.cos() * 20.0, cy - drum_angle.sin() * 20.0);
        rot_painter.line_segment(
            [d_p1, d_p2],
            Stroke::new(4.0_f32, Color32::from_rgba_unmultiplied(0, 150, 255, 140)),
        );

        // Rotating treble horn rotor (Orange)
        let horn_angle = -horn_rpm * 0.035;
        let h_tip = egui::pos2(cx + horn_angle.cos() * 16.0, cy + horn_angle.sin() * 16.0);
        let h_tail = egui::pos2(cx - horn_angle.cos() * 16.0, cy - horn_angle.sin() * 16.0);
        rot_painter.line_segment(
            [h_tip, h_tail],
            Stroke::new(2.5_f32, Color32::from_rgb(255, 107, 43)),
        );
        rot_painter.circle_filled(h_tip, 3.5, Color32::from_rgb(255, 107, 43));
        rot_painter.circle_filled(egui::pos2(cx, cy), 2.5, Color32::from_rgb(255, 255, 255));

        // Readout
        let (speed_lbl, speed_col) = match speed_mode as i32 {
            0 => ("STOP", Color32::from_rgb(255, 75, 75)),
            1 => ("CHORALE", Color32::from_rgb(0, 229, 255)),
            2 => ("TREMOLO", Color32::from_rgb(0, 255, 180)),
            _ => ("BRAKE", Color32::from_rgb(255, 215, 0)),
        };
        rot_painter.text(
            egui::pos2(r_rect.left() + 4.0, r_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Leslie: {}", speed_lbl),
            FontId::proportional(8.5),
            speed_col,
        );
        rot_painter.text(
            egui::pos2(r_rect.right() - 4.0, r_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("{:.0}RPM", horn_rpm),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 107, 43),
        );

        if rot_resp.hovered() {
            let _ = rot_resp.on_hover_text("Vintage Rotary Speaker Dual-Rotor Leslie Cabinet HUD\n[Click to cycle motor speed: STOP -> CHORALE -> TREMOLO -> BRAKE]");
        }
    } else if flags.is_free_reed {
        // Free-Reed Aeroelastic Phase Portrait & Musette Spectrum Mini Visualizer
        let (reed_resp, reed_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let r_rect = reed_resp.rect;
        reed_painter.rect_filled(r_rect, 2.0, Color32::from_rgb(11, 17, 32));

        let mut stiffness = state
            .node_param_values
            .get("reed_stiffness")
            .copied()
            .unwrap_or(1.25);
        let mut aperture = state
            .node_param_values
            .get("cassotto_aperture")
            .copied()
            .unwrap_or(0.70);

        if reed_resp.dragged() {
            if let Some(pos) = reed_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - r_rect.left()) / r_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - r_rect.top()) / r_rect.height())).clamp(0.0, 1.0);
                aperture = norm_x;
                stiffness = 0.5 + norm_y * 1.5;
                state
                    .node_param_values
                    .insert("cassotto_aperture".to_string(), aperture);
                state
                    .node_param_values
                    .insert("reed_stiffness".to_string(), stiffness);
                if let Some(bus) = param_bus {
                    let pid_stiff = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    if bus.get(pid_stiff).is_some() {
                        bus.set(pid_stiff, stiffness);
                    }
                    let pid_apert = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_apert).is_some() {
                        bus.set(pid_apert, aperture);
                    }
                }
            }
        }

        // Aeroelastic limit cycle orbit on the left
        let orbit_cx = r_rect.left() + 38.0;
        let orbit_cy = r_rect.center().y + 4.0;
        let rx = 24.0_f32;
        let ry = 16.0_f32;
        for step in 0..16 {
            let th1 = (step as f32 / 16.0) * std::f32::consts::TAU;
            let th2 = ((step + 1) as f32 / 16.0) * std::f32::consts::TAU;
            let p1 = egui::pos2(orbit_cx + th1.cos() * rx, orbit_cy + th1.sin() * ry);
            let p2 = egui::pos2(orbit_cx + th2.cos() * rx, orbit_cy + th2.sin() * ry);
            reed_painter.line_segment(
                [p1, p2],
                Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)),
            );
        }

        // 5-rank musette bars on the right
        let bar_base_x = r_rect.left() + 82.0;
        let bar_w = 9.0;
        let bar_gap = 4.0;
        let bottom_y = r_rect.bottom() - 8.0;
        let energies = [0.85, 0.90, 0.65, 0.40, 0.70];
        let bar_cols = [
            Color32::from_rgb(59, 130, 246), // 16'
            Color32::from_rgb(16, 185, 129), // 8'
            Color32::from_rgb(245, 158, 11), // 8'+
            Color32::from_rgb(236, 72, 153), // 8'-
            Color32::from_rgb(139, 92, 246), // 4'
        ];
        for (idx, &eng) in energies.iter().enumerate() {
            let bx = bar_base_x + idx as f32 * (bar_w + bar_gap);
            let bh = eng * 28.0;
            let b_rect = egui::Rect::from_min_max(
                egui::pos2(bx, bottom_y - bh),
                egui::pos2(bx + bar_w, bottom_y),
            );
            reed_painter.rect_filled(b_rect, 1.0, bar_cols[idx]);
        }

        // Interactive drag puck
        let norm_stiff = ((stiffness - 0.5) / 1.5).clamp(0.0, 1.0);
        let puck_x = r_rect.left() + aperture.clamp(0.0, 1.0) * r_rect.width();
        let puck_y = r_rect.bottom() - norm_stiff * r_rect.height();
        reed_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(16, 185, 129),
        );
        reed_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.0,
            Stroke::new(1.0_f32, Color32::from_rgb(110, 231, 183)),
        );

        // Readout
        reed_painter.text(
            egui::pos2(r_rect.left() + 4.0, r_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Reed k: {:.2}", stiffness),
            FontId::proportional(8.5),
            Color32::from_rgb(16, 185, 129),
        );
        reed_painter.text(
            egui::pos2(r_rect.right() - 4.0, r_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Cassotto: {:.2}", aperture),
            FontId::proportional(8.5),
            Color32::from_rgb(56, 189, 248),
        );

        if reed_resp.hovered() {
            let _ = reed_resp.on_hover_text("Free-Reed Aeroelastic Phase Portrait & Musette Spectrum HUD\n[Drag horizontally: Cassotto aperture [0..1] | Drag vertically: Reed stiffness [0.5..2.0]]");
        }
    } else if flags.is_granular {
        // Granular Cloud Synthesis Dispersion Mini Visualizer
        let (gran_resp, gran_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let g_rect = gran_resp.rect;
        gran_painter.rect_filled(g_rect, 2.0, Color32::from_rgb(8, 14, 24));

        let mut pos_norm = state
            .node_param_values
            .get("emitter_pos")
            .copied()
            .unwrap_or(0.45);
        let mut pitch_st = state
            .node_param_values
            .get("emitter_pitch")
            .copied()
            .unwrap_or(0.0);

        if gran_resp.dragged() {
            if let Some(mouse_pos) = gran_resp.interact_pointer_pos() {
                pos_norm = ((mouse_pos.x - g_rect.left()) / g_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - (mouse_pos.y - g_rect.top()) / g_rect.height()).clamp(0.0, 1.0);
                pitch_st = -24.0 + norm_y * 48.0;

                state
                    .node_param_values
                    .insert("emitter_pos".to_string(), pos_norm);
                state
                    .node_param_values
                    .insert("emitter_pitch".to_string(), pitch_st);

                if let Some(bus) = param_bus {
                    let pid_pos = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_pch = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_pos).is_some() {
                        bus.set(pid_pos, pos_norm);
                    }
                    if bus.get(pid_pch).is_some() {
                        bus.set(pid_pch, pitch_st);
                    }
                }
            }
        }

        // Spray ellipse
        let cx = g_rect.left() + pos_norm * g_rect.width();
        let cy = g_rect.bottom() - ((pitch_st + 24.0) / 48.0).clamp(0.0, 1.0) * g_rect.height();
        gran_painter.rect_filled(
            egui::Rect::from_center_size(egui::pos2(cx, cy), Vec2::new(36.0, 18.0)),
            6.0,
            Color32::from_rgba_unmultiplied(0, 229, 255, 30),
        );

        // Simulated grain particles
        for i in 0..6 {
            let gx = cx + ((i as f32 * 1.7).sin() * 14.0).clamp(-16.0, 16.0);
            let gy = cy + ((i as f32 * 2.3).cos() * 7.0).clamp(-8.0, 8.0);
            let col = if i % 2 == 0 {
                Color32::from_rgb(0, 255, 180)
            } else {
                Color32::from_rgb(255, 170, 40)
            };
            gran_painter.circle_filled(egui::pos2(gx, gy), 2.0, col);
        }

        // Emitter puck
        gran_painter.circle_filled(egui::pos2(cx, cy), 4.5, Color32::from_rgb(255, 255, 255));
        gran_painter.circle_stroke(
            egui::pos2(cx, cy),
            6.5,
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );

        // Readout
        gran_painter.text(
            egui::pos2(g_rect.left() + 4.0, g_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Pos: {:.0}%", pos_norm * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );
        gran_painter.text(
            egui::pos2(g_rect.right() - 4.0, g_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("{:+.1}st", pitch_st),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 170, 40),
        );

        if gran_resp.hovered() {
            let _ = gran_resp.on_hover_text("Granular Cloud Synthesis HUD\n[Drag horizontally: Emitter position [0..1] | Drag vertically: Pitch [-24..+24 st]]");
        }
    } else if flags.is_spring_lattice {
        // Spring-Mass Lattice Deformation & Dispersion Mini Visualizer
        let (spring_resp, spring_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let s_rect = spring_resp.rect;
        spring_painter.rect_filled(s_rect, 2.0, Color32::from_rgb(12, 10, 20));

        let mut nonlin = state
            .node_param_values
            .get("spring_nonlinearity")
            .copied()
            .unwrap_or(0.45);
        let mut drive = state
            .node_param_values
            .get("drive_force")
            .copied()
            .unwrap_or(0.80);

        if spring_resp.dragged() {
            if let Some(mouse_pos) = spring_resp.interact_pointer_pos() {
                nonlin = ((mouse_pos.x - s_rect.left()) / s_rect.width()).clamp(0.0, 1.0);
                drive = (1.0 - (mouse_pos.y - s_rect.top()) / s_rect.height()).clamp(0.05, 1.0);

                state
                    .node_param_values
                    .insert("spring_nonlinearity".to_string(), nonlin);
                state
                    .node_param_values
                    .insert("drive_force".to_string(), drive);

                if let Some(bus) = param_bus {
                    let pid_nl = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_dr = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_nl).is_some() {
                        bus.set(pid_nl, nonlin);
                    }
                    if bus.get(pid_dr).is_some() {
                        bus.set(pid_dr, drive);
                    }
                }
            }
        }

        // Wireframe spring grid lines (Left half)
        let grid_x = s_rect.left() + 6.0;
        let grid_y = s_rect.top() + 16.0;
        let grid_w = 64.0;
        let grid_h = 44.0;
        let cols = 4;
        let rows = 4;
        for r in 0..rows {
            let y0 = grid_y + (r as f32 / (rows - 1) as f32) * grid_h;
            spring_painter.line_segment(
                [egui::pos2(grid_x, y0), egui::pos2(grid_x + grid_w, y0)],
                Stroke::new(1.0_f32, Color32::from_rgb(255, 170, 0)),
            );
        }
        for c in 0..cols {
            let x0 = grid_x + (c as f32 / (cols - 1) as f32) * grid_w;
            spring_painter.line_segment(
                [egui::pos2(x0, grid_y), egui::pos2(x0, grid_y + grid_h)],
                Stroke::new(1.0_f32, Color32::from_rgb(255, 170, 0)),
            );
        }
        // Driver and pickup nodes
        spring_painter.circle_filled(
            egui::pos2(grid_x + grid_w * 0.33, grid_y + grid_h * 0.33),
            3.0,
            Color32::from_rgb(0, 229, 255),
        );
        spring_painter.circle_filled(
            egui::pos2(grid_x + grid_w * 0.66, grid_y + grid_h * 0.66),
            3.0,
            Color32::from_rgb(255, 230, 80),
        );

        // Duffing non-linear puck (Right half)
        let puck_x = s_rect.left() + 85.0 + nonlin * 60.0;
        let puck_y = s_rect.bottom() - drive * 50.0;
        spring_painter.circle_filled(
            egui::pos2(puck_x, puck_y),
            4.0,
            Color32::from_rgb(255, 170, 0),
        );
        spring_painter.circle_stroke(
            egui::pos2(puck_x, puck_y),
            6.0,
            Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 80)),
        );

        // Readout
        spring_painter.text(
            egui::pos2(s_rect.left() + 4.0, s_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("Drive: {:.2}", drive),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 170, 0),
        );
        spring_painter.text(
            egui::pos2(s_rect.right() - 4.0, s_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Duffing: {:.2}", nonlin),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );

        if spring_resp.hovered() {
            let _ = spring_resp.on_hover_text("Spring-Mass Lattice Deformation HUD\n[Drag horizontally: Duffing non-linearity [0..1] | Drag vertically: Drive force [0.05..1.0]]");
        }
    } else if flags.is_waveguide_mesh {
        // 2D Physical Waveguide Resonator Mesh Mini Visualizer
        let (mesh_resp, mesh_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let m_rect = mesh_resp.rect;
        mesh_painter.rect_filled(m_rect, 2.0, Color32::from_rgb(10, 14, 24));

        let mut strike_x = state
            .node_param_values
            .get("strike_pos_x")
            .copied()
            .unwrap_or(0.50);
        let mut strike_y = state
            .node_param_values
            .get("strike_pos_y")
            .copied()
            .unwrap_or(0.50);

        if mesh_resp.dragged() {
            if let Some(pos) = mesh_resp.interact_pointer_pos() {
                strike_x = ((pos.x - m_rect.left()) / m_rect.width()).clamp(0.05, 0.95);
                strike_y = ((pos.y - m_rect.top()) / m_rect.height()).clamp(0.05, 0.95);

                state
                    .node_param_values
                    .insert("strike_pos_x".to_string(), strike_x);
                state
                    .node_param_values
                    .insert("strike_pos_y".to_string(), strike_y);

                if let Some(bus) = param_bus {
                    let pid_x = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_y = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_x).is_some() {
                        bus.set(pid_x, strike_x);
                    }
                    if bus.get(pid_y).is_some() {
                        bus.set(pid_y, strike_y);
                    }
                }
            }
        }

        // Mini 4x4 Wireframe Mesh Projection
        let mw = 72.0;
        let mh = 42.0;
        let mx0 = m_rect.left() + 8.0;
        let my0 = m_rect.top() + 18.0;
        let dim = 4;
        for r in 0..dim {
            let y = my0 + (r as f32 / (dim - 1) as f32) * mh;
            mesh_painter.line_segment(
                [egui::pos2(mx0, y), egui::pos2(mx0 + mw, y)],
                Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)),
            );
        }
        for c in 0..dim {
            let x = mx0 + (c as f32 / (dim - 1) as f32) * mw;
            mesh_painter.line_segment(
                [egui::pos2(x, my0), egui::pos2(x, my0 + mh)],
                Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)),
            );
        }

        // Strike puck on mini mesh (Right half)
        let px = m_rect.left() + 90.0 + strike_x * 55.0;
        let py = m_rect.top() + 14.0 + strike_y * 42.0;
        mesh_painter.circle_stroke(
            egui::pos2(px, py),
            6.5,
            Stroke::new(1.2_f32, Color32::from_rgb(255, 215, 0)),
        );
        mesh_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(255, 215, 0));

        // Readout
        mesh_painter.text(
            egui::pos2(m_rect.left() + 4.0, m_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("X: {:.2}", strike_x),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );
        mesh_painter.text(
            egui::pos2(m_rect.right() - 4.0, m_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Y: {:.2}", strike_y),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 255, 180),
        );

        if mesh_resp.hovered() {
            let _ = mesh_resp.on_hover_text("2D Physical Waveguide Resonator Mesh HUD\n[Drag: Surface strike coordinates (X/Y) | Modulates 2D wave propagation & boundary reflection]");
        }
    } else if flags.is_plucked_string {
        // Karplus-Strong Plucked & Struck String Mini Visualizer
        let (pluck_resp, pluck_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let p_rect = pluck_resp.rect;
        pluck_painter.rect_filled(p_rect, 2.0, Color32::from_rgb(14, 18, 28));

        let mut beta = state
            .node_param_values
            .get("pluck_position_beta")
            .copied()
            .unwrap_or(0.15);
        let mut vel = state
            .node_param_values
            .get("strike_velocity")
            .copied()
            .unwrap_or(0.80);

        if pluck_resp.dragged() {
            if let Some(pos) = pluck_resp.interact_pointer_pos() {
                beta = 0.05 + ((pos.x - p_rect.left()) / p_rect.width()).clamp(0.0, 1.0) * 0.90;
                vel = 0.05
                    + (1.0 - ((pos.y - p_rect.top()) / p_rect.height())).clamp(0.0, 1.0) * 0.95;

                state
                    .node_param_values
                    .insert("pluck_position_beta".to_string(), beta);
                state
                    .node_param_values
                    .insert("strike_velocity".to_string(), vel);

                if let Some(bus) = param_bus {
                    let pid_beta = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_vel = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_beta).is_some() {
                        bus.set(pid_beta, beta);
                    }
                    if bus.get(pid_vel).is_some() {
                        bus.set(pid_vel, vel);
                    }
                }
            }
        }

        // Triangular string pluck deflection line (Left half)
        let s_y0 = p_rect.top() + 38.0;
        let s_x0 = p_rect.left() + 8.0;
        let s_x1 = p_rect.left() + 76.0;
        let peak_x = s_x0 + beta * (s_x1 - s_x0);
        let peak_y = s_y0 - vel * 18.0;

        pluck_painter.line_segment(
            [egui::pos2(s_x0, s_y0), egui::pos2(peak_x, peak_y)],
            Stroke::new(1.5_f32, Color32::from_rgb(255, 215, 0)),
        );
        pluck_painter.line_segment(
            [egui::pos2(peak_x, peak_y), egui::pos2(s_x1, s_y0)],
            Stroke::new(1.5_f32, Color32::from_rgb(255, 215, 0)),
        );
        pluck_painter.circle_filled(
            egui::pos2(peak_x, peak_y),
            3.5,
            Color32::from_rgb(255, 215, 0),
        );

        // Dual-polarization vibration ellipse (Right half)
        let ec = egui::pos2(p_rect.left() + 118.0, p_rect.top() + 38.0);
        let rx = 18.0 * (vel * 0.8 + 0.2);
        let ry = 10.0 * (vel * 0.6 + 0.2);
        pluck_painter.circle_stroke(
            ec,
            rx.max(ry),
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 100)),
        );
        pluck_painter.line_segment(
            [egui::pos2(ec.x - rx, ec.y), egui::pos2(ec.x + rx, ec.y)],
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );
        pluck_painter.line_segment(
            [egui::pos2(ec.x, ec.y - ry), egui::pos2(ec.x, ec.y + ry)],
            Stroke::new(1.2_f32, Color32::from_rgb(255, 170, 40)),
        );

        // Readout
        pluck_painter.text(
            egui::pos2(p_rect.left() + 4.0, p_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("β: {:.2}", beta),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 215, 0),
        );
        pluck_painter.text(
            egui::pos2(p_rect.right() - 4.0, p_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Vel: {:.2}", vel),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );

        if pluck_resp.hovered() {
            let _ = pluck_resp.on_hover_text("Plucked String Karplus-Strong Waveguide HUD\n[Drag horizontally: Pluck position β [0.05..0.95] | Drag vertically: Strike velocity [0.05..1.0]]");
        }
    } else if flags.is_bellows {
        // Pneumatic Bellows Pressure & Pallet Valve Velocity Mini Visualizer
        let (b_resp, b_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let b_rect = b_resp.rect;
        b_painter.rect_filled(b_rect, 2.0, Color32::from_rgb(12, 18, 28));

        let mut pres = state
            .node_param_values
            .get("bellows_pressure_pa")
            .copied()
            .unwrap_or(420.0);
        let mut vel = state
            .node_param_values
            .get("valve_velocity")
            .copied()
            .unwrap_or(0.80);

        if b_resp.dragged() {
            if let Some(pos) = b_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - b_rect.left()) / b_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - b_rect.top()) / b_rect.height())).clamp(0.0, 1.0);
                pres = -1200.0 + norm_x * 2400.0;
                vel = 0.05 + norm_y * 0.95;

                state
                    .node_param_values
                    .insert("bellows_pressure_pa".to_string(), pres);
                state
                    .node_param_values
                    .insert("valve_velocity".to_string(), vel);

                if let Some(bus) = param_bus {
                    let pid_p = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_v = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_p).is_some() {
                        bus.set(pid_p, pres);
                    }
                    if bus.get(pid_v).is_some() {
                        bus.set(pid_v, vel);
                    }
                }
            }
        }

        // Zero-pressure dividing line
        let mid_x = b_rect.center().x;
        b_painter.line_segment(
            [
                egui::pos2(mid_x, b_rect.top() + 14.0),
                egui::pos2(mid_x, b_rect.bottom() - 6.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(51, 65, 85)),
        );

        // Pressure bar indicator
        let is_push = pres >= 0.0;
        let bar_color = if is_push {
            Color32::from_rgb(217, 119, 6)
        } else {
            Color32::from_rgb(56, 189, 248)
        };
        let norm_p = (pres / 1200.0).clamp(-1.0, 1.0);
        let bar_w = (norm_p.abs() * (b_rect.width() * 0.45)).max(2.0);
        let bar_rect = if is_push {
            egui::Rect::from_min_size(
                egui::pos2(mid_x, b_rect.top() + 24.0),
                Vec2::new(bar_w, 14.0),
            )
        } else {
            egui::Rect::from_min_size(
                egui::pos2(mid_x - bar_w, b_rect.top() + 24.0),
                Vec2::new(bar_w, 14.0),
            )
        };
        b_painter.rect_filled(bar_rect, 2.0, bar_color);

        // Valve velocity vertical needle on right side
        let vy = b_rect.bottom() - 8.0 - (vel / 1.0).clamp(0.0, 1.0) * 36.0;
        let vx = b_rect.right() - 14.0;
        b_painter.circle_filled(egui::pos2(vx, vy), 3.0, Color32::from_rgb(250, 204, 21));

        // Readout
        b_painter.text(
            egui::pos2(b_rect.left() + 4.0, b_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("P: {:+.0} Pa", pres),
            FontId::proportional(8.5),
            bar_color,
        );
        b_painter.text(
            egui::pos2(b_rect.right() - 4.0, b_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Vel: {:.2}", vel),
            FontId::proportional(8.5),
            Color32::from_rgb(250, 204, 21),
        );

        if b_resp.hovered() {
            let _ = b_resp.on_hover_text("Pneumatic Bellows Compression Dynamics HUD\n[Drag horizontally: Bellows pressure [-1200..+1200 Pa] | Drag vertically: Valve velocity [0.05..1.0]]");
        }
    } else if flags.is_jawari_bridge {
        // Sitar Curved Jawari Buzz Bridge & 13-String Tarab Mini Visualizer
        let (j_resp, j_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let j_rect = j_resp.rect;
        j_painter.rect_filled(j_rect, 2.0, Color32::from_rgb(18, 16, 26));

        let mut gap = state
            .node_param_values
            .get("clearance_gap_mm")
            .copied()
            .unwrap_or(0.18);
        let mut jiva = state
            .node_param_values
            .get("jiva_thread_pos")
            .copied()
            .unwrap_or(0.45);

        if j_resp.dragged() {
            if let Some(pos) = j_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - j_rect.left()) / j_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - j_rect.top()) / j_rect.height())).clamp(0.0, 1.0);
                jiva = norm_x;
                gap = 0.01 + norm_y * 1.49;

                state
                    .node_param_values
                    .insert("clearance_gap_mm".to_string(), gap);
                state
                    .node_param_values
                    .insert("jiva_thread_pos".to_string(), jiva);

                if let Some(bus) = param_bus {
                    let pid_g = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_j = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_g).is_some() {
                        bus.set(pid_g, gap);
                    }
                    if bus.get(pid_j).is_some() {
                        bus.set(pid_j, jiva);
                    }
                }
            }
        }

        // Curved Jawari Bridge Profile (Left 65% area)
        let bw = j_rect.width() * 0.65;
        let bx0 = j_rect.left() + 4.0;
        let mut prev_pt: Option<egui::Pos2> = None;
        for i in 0..=16 {
            let t = i as f32 / 16.0;
            let x = bx0 + t * bw;
            let offset = (t - 0.5) * (t - 0.5) * 4.0;
            let y = j_rect.bottom() - 10.0 - (1.0 - offset * 0.35) * 24.0;
            let pt = egui::pos2(x, y);
            if let Some(prev) = prev_pt {
                j_painter.line_segment(
                    [prev, pt],
                    Stroke::new(1.5_f32, Color32::from_rgb(180, 130, 70)),
                );
            }
            prev_pt = Some(pt);
        }

        // Jiva thread line
        let jx = bx0 + jiva * bw;
        j_painter.line_segment(
            [
                egui::pos2(jx, j_rect.top() + 16.0),
                egui::pos2(jx, j_rect.bottom() - 8.0),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(250, 250, 240)),
        );

        // Clearance gap puck
        let gy = j_rect.bottom() - 10.0 - (gap / 1.5).clamp(0.0, 1.0) * 36.0;
        j_painter.circle_stroke(
            egui::pos2(jx, gy),
            5.0,
            Stroke::new(1.2_f32, Color32::from_rgb(245, 158, 11)),
        );
        j_painter.circle_filled(egui::pos2(jx, gy), 2.5, Color32::from_rgb(255, 215, 0));

        // Mini 13 Tarab bars (Right 30% area)
        let tx0 = j_rect.left() + bw + 8.0;
        let tw = j_rect.right() - tx0 - 4.0;
        for ti in 0..13 {
            let tx = tx0 + (ti as f32 / 12.0) * tw;
            let th = 6.0 + (ti as f32 * 1.7).sin().abs() * 22.0;
            j_painter.line_segment(
                [
                    egui::pos2(tx, j_rect.bottom() - 8.0),
                    egui::pos2(tx, j_rect.bottom() - 8.0 - th),
                ],
                Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)),
            );
        }

        // Readout
        j_painter.text(
            egui::pos2(j_rect.left() + 4.0, j_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("h₀: {:.2}mm", gap),
            FontId::proportional(8.5),
            Color32::from_rgb(245, 158, 11),
        );
        j_painter.text(
            egui::pos2(j_rect.right() - 4.0, j_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("Jiva: {:.2}", jiva),
            FontId::proportional(8.5),
            Color32::from_rgb(250, 250, 240),
        );

        if j_resp.hovered() {
            let _ = j_resp.on_hover_text("Sitar Curved Jawari Bridge & Tarab HUD\n[Drag horizontally: Jiva position [0..1] | Drag vertically: Clearance gap h₀ [0.01..1.5 mm]]");
        }
    } else if flags.is_soundboard {
        // Spruce Soundboard & Bridge Mini Visualizer
        let (sb_resp, sb_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sb_rect = sb_resp.rect;
        sb_painter.rect_filled(sb_rect, 2.0, Color32::from_rgb(12, 22, 18));

        let mut bleed = state
            .node_param_values
            .get("bridge_bleed")
            .copied()
            .unwrap_or(0.35);
        let mut decay = state
            .node_param_values
            .get("soundboard_decay_scale")
            .copied()
            .unwrap_or(1.0);

        if sb_resp.dragged() {
            if let Some(pos) = sb_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - sb_rect.left()) / sb_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sb_rect.top()) / sb_rect.height())).clamp(0.0, 1.0);
                bleed = 0.05 + norm_x * 0.90;
                decay = 0.2 + norm_y * 2.8;

                state
                    .node_param_values
                    .insert("bridge_bleed".to_string(), bleed);
                state
                    .node_param_values
                    .insert("soundboard_decay_scale".to_string(), decay);

                if let Some(bus) = param_bus {
                    let pid_b = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_d = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_b).is_some() {
                        bus.set(pid_b, bleed);
                    }
                    if bus.get(pid_d).is_some() {
                        bus.set(pid_d, decay);
                    }
                }
            }
        }

        // 2D Spruce plate standing wave simulation cells
        let grid_cols = 8;
        let grid_rows = 4;
        let cell_w = (sb_rect.width() - 8.0) / grid_cols as f32;
        let cell_h = (sb_rect.height() - 8.0) / grid_rows as f32;
        for gy in 0..grid_rows {
            let ny = (gy as f32 + 0.5) / grid_rows as f32;
            for gx in 0..grid_cols {
                let nx = (gx as f32 + 0.5) / grid_cols as f32;
                let m11 = (nx * std::f32::consts::PI).sin() * (ny * std::f32::consts::PI).sin();
                let m12 =
                    (nx * std::f32::consts::PI).sin() * (2.0 * ny * std::f32::consts::PI).sin();
                let disp = (m11 * 0.6 + m12 * 0.4).abs() * (decay / 1.5).clamp(0.4, 2.0);
                let alpha = (disp * 180.0 * (bleed / 0.5)).clamp(15.0, 220.0) as u8;
                let col = Color32::from_rgba_premultiplied(16, 185, 129, alpha);
                let c_rect = egui::Rect::from_min_size(
                    egui::pos2(
                        sb_rect.left() + 4.0 + gx as f32 * cell_w,
                        sb_rect.top() + 4.0 + gy as f32 * cell_h,
                    ),
                    Vec2::new(cell_w - 1.0, cell_h - 1.0),
                );
                sb_painter.rect_filled(c_rect, 1.0, col);
            }
        }

        // Maple bridge line
        let by = sb_rect.top() + 4.0 + (1.0 - (bleed - 0.05) / 0.90) * (sb_rect.height() - 8.0);
        sb_painter.line_segment(
            [
                egui::pos2(sb_rect.left() + 4.0, by),
                egui::pos2(sb_rect.right() - 4.0, by),
            ],
            Stroke::new(1.5_f32, Color32::from_rgb(245, 158, 11)),
        );

        // Draggable puck
        let px = sb_rect.left()
            + 4.0
            + ((bleed - 0.05) / 0.90).clamp(0.0, 1.0) * (sb_rect.width() - 8.0);
        let py = sb_rect.top()
            + 4.0
            + (1.0 - ((decay - 0.2) / 2.8).clamp(0.0, 1.0)) * (sb_rect.height() - 8.0);
        sb_painter.circle_stroke(
            egui::pos2(px, py),
            5.0,
            Stroke::new(1.2_f32, Color32::from_rgb(16, 185, 129)),
        );
        sb_painter.circle_filled(egui::pos2(px, py), 2.5, Color32::from_rgb(255, 255, 255));

        // Readout
        sb_painter.text(
            egui::pos2(sb_rect.left() + 4.0, sb_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("{:.0}% Bleed", bleed * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(16, 185, 129),
        );
        sb_painter.text(
            egui::pos2(sb_rect.right() - 4.0, sb_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("{:.2}x T60", decay),
            FontId::proportional(8.5),
            Color32::from_rgb(245, 158, 11),
        );

        if sb_resp.hovered() {
            let _ = sb_resp.on_hover_text(format!("Spruce Soundboard & Bridge HUD\nBridge Bleed: {:.1}% | Decay Scale: {:.2}x\n[Drag horizontally: Bleed | Drag vertically: Decay scale]", bleed * 100.0, decay));
        }
    } else if flags.is_sympathetic {
        // Sympathetic String Matrix Energy Coupling Mini Visualizer
        let (sym_resp, sym_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let sym_rect = sym_resp.rect;
        sym_painter.rect_filled(sym_rect, 2.0, Color32::from_rgb(14, 20, 32));

        let mut coupling = state
            .node_param_values
            .get("coupling_strength")
            .copied()
            .unwrap_or(0.15);
        let mut loss = state
            .node_param_values
            .get("bridge_loss")
            .copied()
            .unwrap_or(0.995);

        if sym_resp.dragged() {
            if let Some(pos) = sym_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - sym_rect.left()) / sym_rect.width()).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - sym_rect.top()) / sym_rect.height())).clamp(0.0, 1.0);
                coupling = norm_x * 0.50;
                loss = 0.90 + norm_y * 0.099;

                state
                    .node_param_values
                    .insert("coupling_strength".to_string(), coupling);
                state
                    .node_param_values
                    .insert("bridge_loss".to_string(), loss);

                if let Some(bus) = param_bus {
                    let pid_c = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_l = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_c).is_some() {
                        bus.set(pid_c, coupling);
                    }
                    if bus.get(pid_l).is_some() {
                        bus.set(pid_l, loss);
                    }
                }
            }
        }

        // 6-String sympathetic energy bars
        let num_bars = 6;
        let bar_h = (sym_rect.height() - 8.0) / num_bars as f32;
        for i in 0..num_bars {
            let by = sym_rect.top() + 4.0 + i as f32 * bar_h;
            let frac = if i == 0 {
                0.85
            } else {
                (0.85 * coupling * 2.0 / (1.0 + i as f32 * 0.6)).clamp(0.05, 0.95)
            };
            let bar_w = (sym_rect.width() * 0.55 * frac).clamp(2.0, sym_rect.width() * 0.55);
            let b_color = if i == 0 {
                Color32::from_rgb(0, 229, 255)
            } else {
                Color32::from_rgb(255, 215, 0)
            };
            sym_painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(sym_rect.left() + 4.0, by + 1.0),
                    Vec2::new(bar_w, bar_h - 2.0),
                ),
                1.0,
                b_color,
            );
        }

        // Right side: coupling matrix puck
        let matrix_x0 = sym_rect.left() + sym_rect.width() * 0.62;
        let matrix_w = sym_rect.width() * 0.34;
        let px = matrix_x0 + (coupling / 0.50).clamp(0.0, 1.0) * matrix_w;
        let py = sym_rect.bottom()
            - 6.0
            - ((loss - 0.90) / 0.099).clamp(0.0, 1.0) * (sym_rect.height() - 12.0);

        sym_painter.rect_stroke(
            egui::Rect::from_min_size(
                egui::pos2(matrix_x0, sym_rect.top() + 4.0),
                Vec2::new(matrix_w, sym_rect.height() - 8.0),
            ),
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(40, 55, 80)),
        );
        sym_painter.circle_stroke(
            egui::pos2(px, py),
            5.0,
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );
        sym_painter.circle_filled(egui::pos2(px, py), 2.5, Color32::from_rgb(255, 255, 255));

        // Readout
        sym_painter.text(
            egui::pos2(sym_rect.left() + 4.0, sym_rect.top() + 4.0),
            egui::Align2::LEFT_TOP,
            format!("C: {:.1}%", coupling * 100.0),
            FontId::proportional(8.5),
            Color32::from_rgb(0, 229, 255),
        );
        sym_painter.text(
            egui::pos2(sym_rect.right() - 4.0, sym_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("L: {:.3}", loss),
            FontId::proportional(8.5),
            Color32::from_rgb(255, 215, 0),
        );

        if sym_resp.hovered() {
            let _ = sym_resp.on_hover_text(format!("Sympathetic Resonance Coupling HUD\nCoupling Bleed: {:.1}% | Bridge Loss: {:.4}\n[Drag horizontally: Coupling bleed | Drag vertically: Loss factor]", coupling * 100.0, loss));
        }
    } else {
        return false;
    }
    true
}
