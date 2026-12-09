#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_07(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_mpegh_trajectory {
        // MPEG-H 3D Dynamic Object Trajectory Mini Visualizer
        let (traj_resp, traj_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let traj_rect = traj_resp.rect;
        traj_painter.rect_filled(traj_rect, 2.0, Color32::from_rgb(8, 14, 24));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(45.0);
        let mut el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(35.0);
        let dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(4.5);
        let spd = state
            .node_param_values
            .get("trajectory_speed_hz")
            .copied()
            .unwrap_or(0.25);
        let spread = state
            .node_param_values
            .get("object_spread")
            .copied()
            .unwrap_or(0.30);

        let tcx = traj_rect.left() + 34.0;
        let tcy = traj_rect.center().y;
        let max_r = 24.0_f32;

        if traj_resp.dragged() {
            if let Some(pos) = traj_resp.interact_pointer_pos() {
                let dx = pos.x - tcx;
                let dy = tcy - pos.y;
                let a = (dx.atan2(dy).to_degrees()).clamp(-180.0, 180.0);
                let e = (((dx * dx + dy * dy).sqrt() / max_r).clamp(0.0, 1.0) * 180.0 - 90.0)
                    .clamp(-90.0, 90.0);
                az = a;
                el = e;
                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                state
                    .node_param_values
                    .insert("elevation_deg".to_string(), el);
                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_el = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_az, az);
                    bus.set(pid_el, el);
                }
            }
        }

        // Orbit bounding rings & crosshair
        traj_painter.circle_stroke(
            egui::pos2(tcx, tcy),
            max_r,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 50)),
        );
        traj_painter.circle_stroke(
            egui::pos2(tcx, tcy),
            max_r * 0.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 25)),
        );
        traj_painter.circle_filled(egui::pos2(tcx, tcy), 2.5, Color32::from_rgb(0, 229, 255));

        // 8 speaker dots
        for i in 0..8 {
            let spk_ang = (-180.0 + i as f32 * 45.0).to_radians();
            let sx = tcx + spk_ang.sin() * (max_r + 2.0);
            let sy = tcy - spk_ang.cos() * (max_r + 2.0);
            traj_painter.circle_filled(egui::pos2(sx, sy), 1.5, Color32::from_rgb(56, 189, 248));
        }

        // Sound object puck position
        let az_rad = az.to_radians();
        let el_norm = ((el + 90.0) / 180.0).clamp(0.1, 1.0);
        let opx = tcx + az_rad.sin() * el_norm * max_r;
        let opy = tcy - az_rad.cos() * el_norm * max_r;
        let spr_r = (spread * 6.0).max(2.0);
        traj_painter.circle_stroke(
            egui::pos2(opx, opy),
            spr_r,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 180, 0, 100)),
        );
        traj_painter.circle_filled(egui::pos2(opx, opy), 3.0, Color32::from_rgb(255, 180, 0));

        // Readout
        traj_painter.text(
            egui::pos2(traj_rect.right() - 4.0, traj_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "MPEG-H 3D\nAz: {:.0}° El: {:.0}°\nDist: {:.1}m Spr: {:.0}%\nSpd: {:.2} Hz",
                az,
                el,
                dist,
                spread * 100.0,
                spd
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if traj_resp.hovered() {
            let _ = traj_resp.on_hover_text(format!(
                "MPEG-H 3D Dynamic Object Trajectory HUD\nAzimuth: {:.0}° | Elevation: {:.0}° | Distance: {:.1}m\nSpread: {:.0}% | Trajectory Speed: {:.2} Hz\n[Drag: Azimuth / Elevation Trajectory]",
                az, el, dist, spread * 100.0, spd
            ));
        }
    } else if flags.is_nhk222_immersion {
        // NHK 22.2 3-Layer Spherical Immersion Mini Visualizer
        let (nhk_resp, nhk_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let nhk_rect = nhk_resp.rect;
        nhk_painter.rect_filled(nhk_rect, 2.0, Color32::from_rgb(8, 20, 18));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(0.0);
        let mut el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(35.0);
        let dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(8.0);
        let top = state
            .node_param_values
            .get("top_layer_energy")
            .copied()
            .unwrap_or(0.85);
        let mid = state
            .node_param_values
            .get("middle_layer_energy")
            .copied()
            .unwrap_or(0.90);
        let bot = state
            .node_param_values
            .get("bottom_layer_energy")
            .copied()
            .unwrap_or(0.40);
        let lfe = state
            .node_param_values
            .get("lfe_energy")
            .copied()
            .unwrap_or(0.60);

        let ncx = nhk_rect.left() + 34.0;
        let ncy = nhk_rect.center().y;
        let max_r = 24.0_f32;

        if nhk_resp.dragged() {
            if let Some(pos) = nhk_resp.interact_pointer_pos() {
                let dx = pos.x - ncx;
                let dy = ncy - pos.y;
                let a = (dx.atan2(dy).to_degrees()).clamp(-180.0, 180.0);
                let e = (((dx * dx + dy * dy).sqrt() / max_r).clamp(0.0, 1.0) * 180.0 - 90.0)
                    .clamp(-90.0, 90.0);
                az = a;
                el = e;
                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                state
                    .node_param_values
                    .insert("elevation_deg".to_string(), el);
                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_el = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_az, az);
                    bus.set(pid_el, el);
                }
            }
        }

        // 3 Concentric Hemisphere layer arcs (Top, Mid, Bottom)
        nhk_painter.circle_stroke(
            egui::pos2(ncx, ncy),
            max_r,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 60)),
        );
        nhk_painter.circle_stroke(
            egui::pos2(ncx, ncy),
            max_r * 0.66,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 35)),
        );
        nhk_painter.circle_stroke(
            egui::pos2(ncx, ncy),
            max_r * 0.33,
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 20)),
        );
        nhk_painter.circle_filled(egui::pos2(ncx, ncy), 2.5, Color32::from_rgb(0, 255, 180));

        // 22.2 speaker dots around perimeter
        for i in 0..12 {
            let spk_ang = (-180.0 + i as f32 * 30.0).to_radians();
            let sx = ncx + spk_ang.sin() * (max_r + 2.0);
            let sy = ncy - spk_ang.cos() * (max_r + 2.0);
            nhk_painter.circle_filled(egui::pos2(sx, sy), 1.2, Color32::from_rgb(52, 211, 153));
        }

        // Listener / Object puck position
        let az_rad = az.to_radians();
        let el_norm = ((el + 90.0) / 180.0).clamp(0.1, 1.0);
        let npx = ncx + az_rad.sin() * el_norm * max_r;
        let npy = ncy - az_rad.cos() * el_norm * max_r;
        nhk_painter.circle_filled(egui::pos2(npx, npy), 3.0, Color32::from_rgb(255, 180, 0));

        // Readout
        nhk_painter.text(
            egui::pos2(nhk_rect.right() - 4.0, nhk_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "NHK 22.2\nTop: {:.0}% Mid: {:.0}%\nBot: {:.0}% LFE: {:.0}%\nDist: {:.1}m",
                top * 100.0,
                mid * 100.0,
                bot * 100.0,
                lfe * 100.0,
                dist
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 255, 180),
        );

        if nhk_resp.hovered() {
            let _ = nhk_resp.on_hover_text(format!(
                "NHK 22.2 3-Layer Spherical Immersion HUD\nAzimuth: {:.0}° | Elevation: {:.0}° | Distance: {:.1}m\nTop Energy: {:.0}% | Mid Energy: {:.0}% | Bot: {:.0}% | LFE: {:.0}%\n[Drag: Azimuth / Elevation Immersion]",
                az, el, dist, top * 100.0, mid * 100.0, bot * 100.0, lfe * 100.0
            ));
        }
    } else if flags.is_hoa4_spatializer {
        // HOA 4th-Order (25-ch) 3D Ambisonic Energy Density Mini Visualizer
        let (hoa_resp, hoa_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let hoa_rect = hoa_resp.rect;
        hoa_painter.rect_filled(hoa_rect, 2.0, Color32::from_rgb(8, 16, 26));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(45.0);
        let mut el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(25.0);
        let dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(3.0);
        let order = state
            .node_param_values
            .get("energy_focus_order")
            .copied()
            .unwrap_or(4.0);
        let oct0 = state
            .node_param_values
            .get("octant_energy_0")
            .copied()
            .unwrap_or(0.85);
        let oct1 = state
            .node_param_values
            .get("octant_energy_1")
            .copied()
            .unwrap_or(0.65);

        let hcx = hoa_rect.left() + 34.0;
        let hcy = hoa_rect.center().y;
        let max_r = 24.0_f32;

        if hoa_resp.dragged() {
            if let Some(pos) = hoa_resp.interact_pointer_pos() {
                let dx = pos.x - hcx;
                let dy = hcy - pos.y;
                let a = (dx.atan2(dy).to_degrees()).clamp(-180.0, 180.0);
                let e = (((dx * dx + dy * dy).sqrt() / max_r).clamp(0.0, 1.0) * 180.0 - 90.0)
                    .clamp(-90.0, 90.0);
                az = a;
                el = e;
                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                state
                    .node_param_values
                    .insert("elevation_deg".to_string(), el);
                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_el = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_az, az);
                    bus.set(pid_el, el);
                }
            }
        }

        // 4 Concentric Ambisonic order spheres (N=1, 2, 3, 4)
        for n in 1..=4 {
            let r_frac = n as f32 / 4.0;
            hoa_painter.circle_stroke(
                egui::pos2(hcx, hcy),
                max_r * r_frac,
                Stroke::new(
                    0.8_f32,
                    Color32::from_rgba_unmultiplied(0, 229, 255, (25 + n * 20) as u8),
                ),
            );
        }
        hoa_painter.circle_filled(egui::pos2(hcx, hcy), 2.5, Color32::from_rgb(0, 229, 255));

        // 25 spherical harmonic representation dots around perimeter
        for i in 0..16 {
            let ang = (i as f32 * 22.5).to_radians();
            let sx = hcx + ang.sin() * (max_r + 1.5);
            let sy = hcy - ang.cos() * (max_r + 1.5);
            hoa_painter.circle_filled(egui::pos2(sx, sy), 1.0, Color32::from_rgb(56, 189, 248));
        }

        // Ambisonic 4th-Order Energy Puck position
        let az_rad = az.to_radians();
        let el_norm = ((el + 90.0) / 180.0).clamp(0.1, 1.0);
        let hpx = hcx + az_rad.sin() * el_norm * max_r;
        let hpy = hcy - az_rad.cos() * el_norm * max_r;
        hoa_painter.circle_filled(egui::pos2(hpx, hpy), 3.2, Color32::from_rgb(255, 200, 50));

        // Readout
        hoa_painter.text(
            egui::pos2(hoa_rect.right() - 4.0, hoa_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("HOA4 25-CH\nOrder: {:.1} | Dist: {:.1}m\nOct0: {:.0}% Oct1: {:.0}%\nAz: {:.0}° El: {:.0}°", order, dist, oct0 * 100.0, oct1 * 100.0, az, el),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if hoa_resp.hovered() {
            let _ = hoa_resp.on_hover_text(format!(
                "HOA 4th-Order (25-ch) 3D Ambisonic Energy Density HUD\nAzimuth: {:.0}° | Elevation: {:.0}° | Distance: {:.1}m\nEnergy Focus Order: {:.1} | Octant0: {:.0}% | Octant1: {:.0}%\n[Drag: Azimuth / Elevation Ambisonic Energy]",
                az, el, dist, order, oct0 * 100.0, oct1 * 100.0
            ));
        }
    } else if flags.is_mpegh_spatializer {
        // MPEG-H 3D Spatial Audio & Personalized HRTF Profile Mini Visualizer
        let (mpg_resp, mpg_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let mpg_rect = mpg_resp.rect;
        mpg_painter.rect_filled(mpg_rect, 2.0, Color32::from_rgb(8, 22, 20));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(0.0);
        let mut el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(0.0);
        let dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(1.5);
        let itd = state
            .node_param_values
            .get("itd_microseconds")
            .copied()
            .unwrap_or(0.0);
        let ild = state
            .node_param_values
            .get("ild_db")
            .copied()
            .unwrap_or(0.0);
        let lufs = state
            .node_param_values
            .get("integrated_lufs")
            .copied()
            .unwrap_or(-24.0);

        let mcx = mpg_rect.left() + 34.0;
        let mcy = mpg_rect.center().y;
        let max_r = 24.0_f32;

        if mpg_resp.dragged() {
            if let Some(pos) = mpg_resp.interact_pointer_pos() {
                let dx = pos.x - mcx;
                let dy = mcy - pos.y;
                let a = (dx.atan2(dy).to_degrees()).clamp(-180.0, 180.0);
                let e = (((dx * dx + dy * dy).sqrt() / max_r).clamp(0.0, 1.0) * 180.0 - 90.0)
                    .clamp(-90.0, 90.0);
                az = a;
                el = e;
                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                state
                    .node_param_values
                    .insert("elevation_deg".to_string(), el);
                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_el = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_az, az);
                    bus.set(pid_el, el);
                }
            }
        }

        // Spatial Stage Perimeter & Listener Ears
        mpg_painter.circle_stroke(
            egui::pos2(mcx, mcy),
            max_r,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 50)),
        );
        mpg_painter.circle_stroke(
            egui::pos2(mcx, mcy),
            max_r * 0.5,
            Stroke::new(0.7_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 30)),
        );
        // Listener head & ears
        mpg_painter.circle_filled(egui::pos2(mcx, mcy), 3.0, Color32::from_rgb(0, 255, 180));
        mpg_painter.circle_filled(
            egui::pos2(mcx - 4.5, mcy),
            1.5,
            Color32::from_rgb(52, 211, 153),
        ); // L ear
        mpg_painter.circle_filled(
            egui::pos2(mcx + 4.5, mcy),
            1.5,
            Color32::from_rgb(52, 211, 153),
        ); // R ear

        // Speaker bed perimeter dots (7.1.4 layout positions)
        for spk_a in [-30.0, 30.0, 0.0, -90.0, 90.0, -135.0, 135.0_f32] {
            let spk_rad = spk_a.to_radians();
            let sx = mcx + spk_rad.sin() * max_r;
            let sy = mcy - spk_rad.cos() * max_r;
            mpg_painter.circle_filled(egui::pos2(sx, sy), 1.3, Color32::from_rgb(52, 211, 153));
        }

        // Object puck
        let az_rad = az.to_radians();
        let dist_norm = (dist / 10.0).clamp(0.15, 1.0);
        let opx = mcx + az_rad.sin() * dist_norm * max_r;
        let opy = mcy - az_rad.cos() * dist_norm * max_r;
        mpg_painter.circle_filled(egui::pos2(opx, opy), 3.0, Color32::from_rgb(255, 180, 0));

        // Readout
        mpg_painter.text(
            egui::pos2(mpg_rect.right() - 4.0, mpg_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("MPEG-H 3D\nITD: {:.0}μs | ILD: {:.1}dB\nLUFS: {:.1} | Dist: {:.1}m\nAz: {:.0}° El: {:.0}°", itd, ild, lufs, dist, az, el),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 255, 180),
        );

        if mpg_resp.hovered() {
            let _ = mpg_resp.on_hover_text(format!(
                "MPEG-H 3D Spatial Audio & Personalized HRTF Profile HUD\nAzimuth: {:.0}° | Elevation: {:.0}° | Distance: {:.1}m\nITD: {:.0} μs | ILD: {:.1} dB | Loudness: {:.1} LUFS\n[Drag: Azimuth / Distance Object Spatialization]",
                az, el, dist, itd, ild, lufs
            ));
        }
    } else if flags.is_spatial_trajectory {
        // 3D Spatial Trajectory & Granular Cloud Density Mini Visualizer
        let (spat_resp, spat_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let spat_rect = spat_resp.rect;
        spat_painter.rect_filled(spat_rect, 2.0, Color32::from_rgb(8, 16, 26));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(0.0);
        let el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(0.0);
        let mut dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(4.0);
        let spread = state
            .node_param_values
            .get("spread")
            .copied()
            .unwrap_or(0.25);
        let density = state
            .node_param_values
            .get("grain_density")
            .copied()
            .unwrap_or(45.0);
        let duration = state
            .node_param_values
            .get("grain_duration_ms")
            .copied()
            .unwrap_or(60.0);

        let scx = spat_rect.left() + 34.0;
        let scy = spat_rect.center().y;
        let max_r = 24.0_f32;

        if spat_resp.dragged() {
            if let Some(pos) = spat_resp.interact_pointer_pos() {
                let dx = pos.x - scx;
                let dy = scy - pos.y;
                let a = (dx.atan2(dy).to_degrees()).clamp(-180.0, 180.0);
                let d = (((dx * dx + dy * dy).sqrt() / max_r).clamp(0.0, 1.0) * 10.0).max(0.5);
                az = a;
                dist = d;
                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                state
                    .node_param_values
                    .insert("distance_m".to_string(), dist);
                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_dist = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    bus.set(pid_az, az);
                    bus.set(pid_dist, dist);
                }
            }
        }

        // Polar rings
        for r_step in [0.33, 0.66, 1.0] {
            spat_painter.circle_stroke(
                egui::pos2(scx, scy),
                max_r * r_step,
                Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(40, 55, 80, 140)),
            );
        }
        // Center listener
        spat_painter.circle_filled(egui::pos2(scx, scy), 2.5, Color32::from_rgb(0, 229, 255));

        // Trajectory orbit preview ribbon
        for step in 0..12 {
            let ang = (step as f32 / 12.0) * std::f32::consts::TAU;
            let rx = scx + ang.sin() * max_r * 0.7;
            let ry = scy - ang.cos() * max_r * 0.7;
            spat_painter.circle_filled(egui::pos2(rx, ry), 0.8, Color32::from_rgb(0, 229, 255));
        }

        // Simulated granular particle dots around puck
        for i in 0..8 {
            let t = i as f32 / 8.0;
            let jx = (t * 19.3).sin() * 5.0;
            let jy = (t * 31.7).cos() * 5.0;
            let norm_r = (dist / 10.0).clamp(0.05, 1.0) * max_r;
            let px = scx + az.to_radians().sin() * norm_r + jx;
            let py = scy - az.to_radians().cos() * norm_r + jy;
            spat_painter.circle_filled(
                egui::pos2(px, py),
                1.2,
                Color32::from_rgba_unmultiplied(0, 255, 180, 180),
            );
        }

        // Source Puck
        let norm_r = (dist / 10.0).clamp(0.05, 1.0) * max_r;
        let spx = scx + az.to_radians().sin() * norm_r;
        let spy = scy - az.to_radians().cos() * norm_r;
        spat_painter.circle_filled(egui::pos2(spx, spy), 3.5, Color32::from_rgb(255, 215, 0));

        // Readout
        spat_painter.text(
            egui::pos2(spat_rect.right() - 4.0, spat_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("TRAJECTORY 3D\nDist: {:.1}m | Az: {:.0}°\nEl: {:.0}° | Sprd: {:.0}%\nGrains: {:.0} | Dur: {:.0}ms", dist, az, el, spread * 100.0, density, duration),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if spat_resp.hovered() {
            let _ = spat_resp.on_hover_text(format!(
                "3D Spatial Trajectory & Granular Cloud HUD\nAzimuth: {:.0}° | Elevation: {:.0}° | Distance: {:.1}m\nSpread: {:.0}% | Grain Density: {:.0} | Duration: {:.0}ms\n[Drag: Azimuth / Distance Position Puck]",
                az, el, dist, spread * 100.0, density, duration
            ));
        }
    } else if flags.is_ambisonic_radar {
        // 3D Ambisonic Trajectory Radar Mini Visualizer
        let (rad_resp, rad_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let rad_rect = rad_resp.rect;
        rad_painter.rect_filled(rad_rect, 2.0, Color32::from_rgb(8, 24, 20));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(-30.0);
        let el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(15.0);
        let mut dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(2.5);
        let sprd = state
            .node_param_values
            .get("spread_pct")
            .copied()
            .unwrap_or(20.0);
        let gain = state
            .node_param_values
            .get("gain_db")
            .copied()
            .unwrap_or(0.0);
        let elev_off = state
            .node_param_values
            .get("master_elevation_offset_deg")
            .copied()
            .unwrap_or(0.0);

        let rcx = rad_rect.left() + 34.0;
        let rcy = rad_rect.center().y;
        let max_r = 24.0_f32;

        if rad_resp.dragged() {
            if let Some(pos) = rad_resp.interact_pointer_pos() {
                let dx = pos.x - rcx;
                let dy = rcy - pos.y;
                let a = (dx.atan2(dy).to_degrees()).clamp(-180.0, 180.0);
                let d = (((dx * dx + dy * dy).sqrt() / max_r).clamp(0.0, 1.0) * 5.0).max(0.1);
                az = a;
                dist = d;
                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                state
                    .node_param_values
                    .insert("distance_m".to_string(), dist);
                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_dist = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    bus.set(pid_az, az);
                    bus.set(pid_dist, dist);
                }
            }
        }

        // Radar outer ring & crosshairs
        rad_painter.circle_stroke(
            egui::pos2(rcx, rcy),
            max_r,
            Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)),
        );
        rad_painter.circle_stroke(
            egui::pos2(rcx, rcy),
            max_r * 0.5,
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 100)),
        );
        rad_painter.line_segment(
            [egui::pos2(rcx - max_r, rcy), egui::pos2(rcx + max_r, rcy)],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 70)),
        );
        rad_painter.line_segment(
            [egui::pos2(rcx, rcy - max_r), egui::pos2(rcx, rcy + max_r)],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 70)),
        );

        // Speaker perimeter markers (8 speakers around radar)
        for spk in 0..8 {
            let spk_ang = (spk as f32 * 45.0).to_radians();
            let sx = rcx + spk_ang.sin() * max_r;
            let sy = rcy - spk_ang.cos() * max_r;
            rad_painter.circle_filled(egui::pos2(sx, sy), 1.2, Color32::from_rgb(140, 165, 195));
        }

        // Center listener
        rad_painter.circle_filled(egui::pos2(rcx, rcy), 2.5, Color32::from_rgb(0, 255, 180));

        // Sound Object Puck
        let norm_r = (dist / 5.0).clamp(0.05, 1.0) * max_r;
        let rpx = rcx + az.to_radians().sin() * norm_r;
        let rpy = rcy - az.to_radians().cos() * norm_r;
        rad_painter.circle_filled(egui::pos2(rpx, rpy), 3.2, Color32::from_rgb(255, 215, 0));
        rad_painter.circle_stroke(
            egui::pos2(rpx, rpy),
            5.0,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 215, 0, 120)),
        );

        // Readout
        rad_painter.text(
            egui::pos2(rad_rect.right() - 4.0, rad_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("AMBISONIC RADAR\nDist: {:.1}m | Az: {:.0}°\nEl: {:.0}° | Sprd: {:.0}%\nGain: {:+.1}dB | Off: {:+.0}°", dist, az, el, sprd, gain, elev_off),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 255, 180),
        );

        if rad_resp.hovered() {
            let _ = rad_resp.on_hover_text(format!(
                "3D Ambisonic Trajectory Radar HUD\nAzimuth: {:.0}° | Elevation: {:.0}° | Distance: {:.1}m\nSpread: {:.0}% | Gain: {:+.1}dB | Master Offset: {:+.0}°\n[Drag: Azimuth / Distance Object Puck]",
                az, el, dist, sprd, gain, elev_off
            ));
        }
    } else if flags.is_hoa_spatializer {
        // Dolby Atmos HOA 7.1.4 3D Spatializer Mini Visualizer
        let (hoa_resp, hoa_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let hoa_rect = hoa_resp.rect;
        hoa_painter.rect_filled(hoa_rect, 2.0, Color32::from_rgb(10, 16, 26));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(45.0);
        let el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(18.5);
        let mut dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(2.4);
        let yaw = state
            .node_param_values
            .get("head_yaw_deg")
            .copied()
            .unwrap_or(-12.4);

        let hcx = hoa_rect.left() + 34.0;
        let hcy = hoa_rect.center().y;
        let max_r = 24.0_f32;

        if hoa_resp.dragged() {
            if let Some(pos) = hoa_resp.interact_pointer_pos() {
                let dx = pos.x - hcx;
                let dy = hcy - pos.y;
                let a = (dx.atan2(dy).to_degrees()).clamp(-180.0, 180.0);
                let d = (((dx * dx + dy * dy).sqrt() / max_r).clamp(0.0, 1.0) * 10.0).max(0.1);
                az = a;
                dist = d;
                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                state
                    .node_param_values
                    .insert("distance_m".to_string(), dist);
                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_dist = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    bus.set(pid_az, az);
                    bus.set(pid_dist, dist);
                }
            }
        }

        // Concentric rings & crosshairs
        for r_step in [0.33, 0.66, 1.0] {
            hoa_painter.circle_stroke(
                egui::pos2(hcx, hcy),
                max_r * r_step,
                Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 60)),
            );
        }
        hoa_painter.line_segment(
            [egui::pos2(hcx - max_r, hcy), egui::pos2(hcx + max_r, hcy)],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 50)),
        );
        hoa_painter.line_segment(
            [egui::pos2(hcx, hcy - max_r), egui::pos2(hcx, hcy + max_r)],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 50)),
        );

        // Atmos 7.1.4 Speakers
        for spk_ang_deg in [-30.0_f32, 0.0, 30.0, -90.0, 90.0, -140.0, 140.0] {
            let spk_ang = spk_ang_deg.to_radians();
            let sx = hcx + spk_ang.sin() * max_r;
            let sy = hcy - spk_ang.cos() * max_r;
            hoa_painter.circle_filled(egui::pos2(sx, sy), 1.2, Color32::from_rgb(160, 185, 215));
        }

        // Center listener puck
        hoa_painter.circle_filled(egui::pos2(hcx, hcy), 2.5, Color32::from_rgb(0, 229, 255));

        // Spatial Sound Puck
        let norm_r = (dist / 10.0).clamp(0.05, 1.0) * max_r;
        let spx = hcx + az.to_radians().sin() * norm_r;
        let spy = hcy - az.to_radians().cos() * norm_r;
        hoa_painter.circle_filled(egui::pos2(spx, spy), 3.2, Color32::from_rgb(255, 215, 0));

        // Harmonic bars preview on right side
        let bar_x_start = hoa_rect.left() + 72.0;
        let bar_bottom = hoa_rect.bottom() - 10.0;
        for b in 0..8 {
            let h_norm =
                ((b as f32 * 1.7 + az.abs() * 0.1).sin().abs() * 0.8 + 0.2).clamp(0.1, 1.0);
            let bh = h_norm * 24.0;
            let bx = bar_x_start + b as f32 * 4.0;
            let b_col = if b < 2 {
                Color32::from_rgb(0, 255, 180)
            } else if b < 5 {
                Color32::from_rgb(255, 215, 0)
            } else {
                Color32::from_rgb(0, 229, 255)
            };
            hoa_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(bx, bar_bottom - bh),
                    egui::pos2(bx + 2.5, bar_bottom),
                ),
                0.5,
                b_col,
            );
        }

        // Readout
        hoa_painter.text(
            egui::pos2(hoa_rect.right() - 4.0, hoa_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "HOA 7.1.4\nAz: {:+.0}° | El: {:+.0}°\nDist: {:.1}m\nYaw: {:+.0}°",
                az, el, dist, yaw
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if hoa_resp.hovered() {
            let _ = hoa_resp.on_hover_text(format!(
                "Dolby Atmos HOA 7.1.4 3D Spatializer HUD\nAzimuth: {:+.1}° | Elevation: {:+.1}° | Distance: {:.2}m | Head Yaw: {:+.1}°\n[Drag: Azimuth / Distance Position Puck]",
                az, el, dist, yaw
            ));
        }
    } else if flags.is_neural_timbre_morph {
        // Neural Timbre Morphing Diffusion Vocoder Mini Visualizer
        let (timb_resp, timb_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let timb_rect = timb_resp.rect;
        timb_painter.rect_filled(timb_rect, 2.0, Color32::from_rgb(18, 12, 28));

        let mut z1 = state
            .node_param_values
            .get("latent_z1")
            .copied()
            .unwrap_or(0.45);
        let mut z2 = state
            .node_param_values
            .get("latent_z2")
            .copied()
            .unwrap_or(-0.60);
        let f0 = state
            .node_param_values
            .get("tracked_f0_hz")
            .copied()
            .unwrap_or(220.0);
        let morph = state
            .node_param_values
            .get("morph_weight_pct")
            .copied()
            .unwrap_or(65.0);

        let tcx = timb_rect.left() + 34.0;
        let tcy = timb_rect.center().y;
        let max_box = 24.0_f32;

        if timb_resp.dragged() {
            if let Some(pos) = timb_resp.interact_pointer_pos() {
                let norm_x = ((pos.x - (tcx - max_box)) / (max_box * 2.0)).clamp(0.0, 1.0);
                let norm_y = (1.0 - ((pos.y - (tcy - max_box)) / (max_box * 2.0))).clamp(0.0, 1.0);
                z1 = -2.0 + norm_x * 4.0;
                z2 = -2.0 + norm_y * 4.0;
                state.node_param_values.insert("latent_z1".to_string(), z1);
                state.node_param_values.insert("latent_z2".to_string(), z2);
                if let Some(bus) = param_bus {
                    let pid_z1 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_z2 = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_z1, z1);
                    bus.set(pid_z2, z2);
                }
            }
        }

        // Latent grid boundary & axes
        let latent_rect = egui::Rect::from_center_size(
            egui::pos2(tcx, tcy),
            egui::vec2(max_box * 2.0, max_box * 2.0),
        );
        timb_painter.rect_stroke(
            latent_rect,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(180, 90, 255)),
        );
        timb_painter.line_segment(
            [
                egui::pos2(latent_rect.left(), tcy),
                egui::pos2(latent_rect.right(), tcy),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(180, 90, 255, 80)),
        );
        timb_painter.line_segment(
            [
                egui::pos2(tcx, latent_rect.top()),
                egui::pos2(tcx, latent_rect.bottom()),
            ],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(180, 90, 255, 80)),
        );

        // Timbre Puck
        let px = tcx + (z1 / 2.0).clamp(-1.0, 1.0) * max_box;
        let py = tcy - (z2 / 2.0).clamp(-1.0, 1.0) * max_box;
        timb_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(255, 105, 180));
        timb_painter.circle_stroke(
            egui::pos2(px, py),
            5.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 105, 180, 140)),
        );

        // 6-bar spectral envelope preview
        let bar_x_start = timb_rect.left() + 74.0;
        let bar_bottom = timb_rect.bottom() - 10.0;
        let env_heights = [0.90_f32, 0.75, 0.60, 0.45, 0.65, 0.25];
        for (b, base_h) in env_heights.iter().enumerate() {
            let bh = (*base_h * (morph / 100.0).clamp(0.2, 1.0)) * 26.0;
            let bx = bar_x_start + b as f32 * 4.5;
            let col = Color32::from_rgb(180, 90, 255);
            timb_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(bx, bar_bottom - bh),
                    egui::pos2(bx + 3.0, bar_bottom),
                ),
                0.5,
                col,
            );
        }

        // Readout
        timb_painter.text(
            egui::pos2(timb_rect.right() - 4.0, timb_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "NEURAL TIMBRE\nZ1: {:+.2} | Z2: {:+.2}\nF0: {:.1} Hz\nMorph: {:.0}%",
                z1, z2, f0, morph
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(180, 90, 255),
        );

        if timb_resp.hovered() {
            let _ = timb_resp.on_hover_text(format!(
                "Neural Timbre Morphing Diffusion Vocoder HUD\nLatent Z1: {:+.2} | Z2: {:+.2} | Tracked F0: {:.1} Hz | Morph: {:.0}%\n[Drag: Latent Timbre Vector Puck]",
                z1, z2, f0, morph
            ));
        }
    } else if flags.is_neural_radiance {
        // Neural Continuous Spatial Radiance Field Mini Visualizer
        let (rad_resp, rad_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let rad_rect = rad_resp.rect;
        rad_painter.rect_filled(rad_rect, 2.0, Color32::from_rgb(10, 14, 24));

        let mut head = state
            .node_param_values
            .get("heading_deg")
            .copied()
            .unwrap_or(30.0);
        let mut dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(3.5);
        let latent = state
            .node_param_values
            .get("latent_dim")
            .copied()
            .unwrap_or(256.0) as usize;
        let clarity = state
            .node_param_values
            .get("directivity_clarity_db")
            .copied()
            .unwrap_or(14.5);

        let rcx = rad_rect.left() + 34.0;
        let rcy = rad_rect.center().y;
        let max_r = 24.0_f32;

        if rad_resp.dragged() {
            if let Some(pos) = rad_resp.interact_pointer_pos() {
                let dx = pos.x - rcx;
                let dy = rcy - pos.y;
                let h = (dx.atan2(dy).to_degrees()).clamp(-180.0, 180.0);
                let d = (((dx * dx + dy * dy).sqrt() / max_r).clamp(0.0, 1.0) * 11.5 + 0.5)
                    .clamp(0.5, 12.0);
                head = h;
                dist = d;
                state
                    .node_param_values
                    .insert("heading_deg".to_string(), head);
                state
                    .node_param_values
                    .insert("distance_m".to_string(), dist);
                if let Some(bus) = param_bus {
                    let pid_head = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_dist = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_head, head);
                    bus.set(pid_dist, dist);
                }
            }
        }

        // Concentric field rings & crosshairs
        for r_step in [0.4, 0.7, 1.0] {
            rad_painter.circle_stroke(
                egui::pos2(rcx, rcy),
                max_r * r_step,
                Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(157, 78, 221, 60)),
            );
        }
        rad_painter.line_segment(
            [egui::pos2(rcx - max_r, rcy), egui::pos2(rcx + max_r, rcy)],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(157, 78, 221, 50)),
        );
        rad_painter.line_segment(
            [egui::pos2(rcx, rcy - max_r), egui::pos2(rcx, rcy + max_r)],
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(157, 78, 221, 50)),
        );

        // 8-direction acoustic radiance rays preview
        let h_rad = head.to_radians();
        for i in 0..8 {
            let ray_angle = i as f32 * (std::f32::consts::TAU / 8.0);
            let angle_diff = (ray_angle - h_rad).cos();
            let len_norm = ((1.0 + angle_diff) * 0.5).powf(1.5).clamp(0.15, 1.0);
            let rx = rcx + ray_angle.sin() * (max_r * len_norm);
            let ry = rcy - ray_angle.cos() * (max_r * len_norm);
            rad_painter.line_segment(
                [egui::pos2(rcx, rcy), egui::pos2(rx, ry)],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(157, 78, 221, 120)),
            );
        }

        // Center origin listener
        rad_painter.circle_filled(egui::pos2(rcx, rcy), 2.5, Color32::from_rgb(0, 229, 255));

        // Draggable Radiance Puck
        let norm_r = ((dist - 0.5) / 11.5).clamp(0.05, 1.0) * max_r;
        let rpx = rcx + head.to_radians().sin() * norm_r;
        let rpy = rcy - head.to_radians().cos() * norm_r;
        rad_painter.circle_filled(egui::pos2(rpx, rpy), 3.5, Color32::from_rgb(157, 78, 221));
        rad_painter.circle_stroke(
            egui::pos2(rpx, rpy),
            5.5,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 180)),
        );

        // Readout
        rad_painter.text(
            egui::pos2(rad_rect.right() - 4.0, rad_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "NEURAL RADIANCE\nHead: {:+.0}° | Dist: {:.1}m\nLatent: {} | Clar: {:.1}dB",
                head, dist, latent, clarity
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(157, 78, 221),
        );

        if rad_resp.hovered() {
            let _ = rad_resp.on_hover_text(format!(
                "Neural Acoustic Continuous Spatial Radiance Field HUD\nHeading: {:+.1}° | Distance: {:.2}m | Latent Dim: {}\nDirectivity Clarity: {:.1} dB\n[Drag: Heading / Distance Radiance Puck]",
                head, dist, latent, clarity
            ));
        }
    } else {
        return false;
    }
    true
}
