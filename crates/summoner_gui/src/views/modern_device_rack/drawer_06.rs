#[cfg(feature = "gui")]
use super::drawer_flags::DrawerFlags;
#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn show_drawer_06(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    flags: &DrawerFlags,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) -> bool {
    if flags.is_auro3d {
        // Broadcast Mastering Immersive Auro-3D 13.1 Tri-Level Height Spatializer Mini Visualizer
        let (au_resp, au_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let au_rect = au_resp.rect;
        au_painter.rect_filled(au_rect, 2.0, Color32::from_rgb(18, 16, 26));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(35.0);
        let mut el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(28.0);
        let dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(2.8);
        let delay = state
            .node_param_values
            .get("height_layer_delay_ms")
            .copied()
            .unwrap_or(12.5);

        if au_resp.dragged() {
            if let Some(pos) = au_resp.interact_pointer_pos() {
                let nx = ((pos.x - au_rect.left()) / au_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - au_rect.top()) / au_rect.height())).clamp(0.0, 1.0);
                az = -180.0 + nx * 360.0;
                el = -30.0 + ny * 120.0;

                let bed = if el <= 0.0 {
                    1.0
                } else if el <= 30.0 {
                    (1.0 - el / 30.0).powi(2)
                } else {
                    0.0
                };
                let hgt = if el <= 0.0 {
                    0.0
                } else if el <= 30.0 {
                    (el / 30.0 * (2.0 - el / 30.0)).clamp(0.0, 1.0)
                } else {
                    (1.0 - (el - 30.0) / 60.0).powi(2)
                };
                let top = if el <= 30.0 {
                    0.0
                } else {
                    ((el - 30.0) / 60.0 * (2.0 - (el - 30.0) / 60.0)).clamp(0.0, 1.0)
                };

                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                state
                    .node_param_values
                    .insert("elevation_deg".to_string(), el);
                state
                    .node_param_values
                    .insert("lower_layer".to_string(), bed);
                state
                    .node_param_values
                    .insert("height_layer".to_string(), hgt);
                state.node_param_values.insert("top_voice".to_string(), top);

                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_el = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_az).is_some() {
                        bus.set(pid_az, az);
                    }
                    if bus.get(pid_el).is_some() {
                        bus.set(pid_el, el);
                    }
                }
            }
        }

        // Tri-Level Concentric Rings (Center on left half)
        let center = egui::pos2(au_rect.left() + 38.0, au_rect.center().y);
        // Layer 1: Lower Bed (outer ring)
        au_painter.circle_stroke(
            center,
            26.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(101, 84, 171, 70)),
        );
        // Layer 2: Height Layer (middle ring)
        au_painter.circle_stroke(
            center,
            17.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 171, 0, 90)),
        );
        // Layer 3: Top Voice of God (center dot / small ring)
        au_painter.circle_stroke(
            center,
            7.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 215, 0, 110)),
        );

        // Azimuth / Elevation Vector Puck
        let az_rad = az.to_radians();
        let r_proj = ((1.0 - (el + 30.0) / 120.0) * 24.0).clamp(3.0, 26.0);
        let puck_pos = egui::pos2(
            center.x + az_rad.sin() * r_proj,
            center.y - az_rad.cos() * r_proj * 0.75,
        );
        au_painter.line_segment(
            [center, puck_pos],
            Stroke::new(1.2_f32, Color32::from_rgb(255, 171, 0)),
        );
        au_painter.circle_filled(puck_pos, 3.8, Color32::from_rgb(255, 215, 0));

        // Readouts
        au_painter.text(
            egui::pos2(au_rect.right() - 6.0, au_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "AURO-3D 13.1\naz: {:.0}° el: {:.0}°\nd: {:.1}m | del: {:.1}ms",
                az, el, dist, delay
            ),
            FontId::proportional(8.0),
            Color32::from_rgb(255, 171, 0),
        );

        if au_resp.hovered() {
            let _ = au_resp.on_hover_text(format!(
                "Auro-3D 13.1 Tri-Level Spatializer HUD\nAzimuth: {:.1}° | Elevation: {:.1}° | Distance: {:.1}m\nHeight Delay: {:.1}ms\n[Drag: Azimuth (X) vs Elevation (Y)]",
                az, el, dist, delay
            ));
        }
    } else if flags.is_nhk222 {
        // Broadcast Mastering Immersive NHK 22.2 Hemispherical Loudspeaker Dome Mini Visualizer
        let (nhk_resp, nhk_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let nhk_rect = nhk_resp.rect;
        nhk_painter.rect_filled(nhk_rect, 2.0, Color32::from_rgb(10, 18, 28));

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
            .unwrap_or(3.5);
        let spread = state
            .node_param_values
            .get("spread_pct")
            .copied()
            .unwrap_or(35.0);

        if nhk_resp.dragged() {
            if let Some(pos) = nhk_resp.interact_pointer_pos() {
                let nx = ((pos.x - nhk_rect.left()) / nhk_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - nhk_rect.top()) / nhk_rect.height())).clamp(0.0, 1.0);
                az = -180.0 + nx * 360.0;
                el = -30.0 + ny * 120.0;

                let top = if el <= 0.0 {
                    0.0
                } else {
                    (el / 90.0).clamp(0.0, 1.0)
                };
                let mid = if el < 0.0 {
                    ((el + 30.0) / 30.0).clamp(0.0, 1.0)
                } else {
                    (1.0 - el / 60.0).clamp(0.0, 1.0)
                };
                let bot = if el < 0.0 {
                    (-el / 30.0).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let lfe = 0.20_f32;

                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                state
                    .node_param_values
                    .insert("elevation_deg".to_string(), el);
                state.node_param_values.insert("top_gain".to_string(), top);
                state.node_param_values.insert("mid_gain".to_string(), mid);
                state
                    .node_param_values
                    .insert("bottom_gain".to_string(), bot);
                state.node_param_values.insert("lfe_sub".to_string(), lfe);

                if let Some(bus) = param_bus {
                    let pid_az = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_el = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_az).is_some() {
                        bus.set(pid_az, az);
                    }
                    if bus.get(pid_el).is_some() {
                        bus.set(pid_el, el);
                    }
                }
            }
        }

        // NHK 22.2 Dome Concentric Rings (Center on left half)
        let center = egui::pos2(nhk_rect.left() + 38.0, nhk_rect.center().y);
        // Middle Layer (10ch, outer ear-level ring)
        nhk_painter.circle_stroke(
            center,
            26.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 70)),
        );
        // Top Layer (9ch, middle elevation ring)
        nhk_painter.circle_stroke(
            center,
            16.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(101, 84, 171, 90)),
        );
        // Top Voice of God center ceiling dot
        nhk_painter.circle_filled(
            center,
            2.0,
            Color32::from_rgba_unmultiplied(0, 255, 180, 140),
        );

        // 10 Middle-layer speaker dots around perimeter
        for spk_i in 0..10 {
            let spk_ang = spk_i as f32 * std::f32::consts::TAU / 10.0;
            let spk_pos = egui::pos2(
                center.x + spk_ang.sin() * 26.0,
                center.y - spk_ang.cos() * 26.0 * 0.75,
            );
            nhk_painter.circle_filled(spk_pos, 1.4, Color32::from_rgb(0, 229, 255));
        }

        // Azimuth / Elevation Vector Puck
        let az_rad = az.to_radians();
        let r_proj = ((1.0 - (el + 30.0) / 120.0) * 24.0).clamp(2.0, 26.0);
        let puck_pos = egui::pos2(
            center.x + az_rad.sin() * r_proj,
            center.y - az_rad.cos() * r_proj * 0.75,
        );
        nhk_painter.line_segment(
            [center, puck_pos],
            Stroke::new(1.2_f32, Color32::from_rgb(0, 229, 255)),
        );
        nhk_painter.circle_filled(puck_pos, 3.8, Color32::from_rgb(0, 255, 200));

        // Readouts
        nhk_painter.text(
            egui::pos2(nhk_rect.right() - 6.0, nhk_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "NHK 22.2 DOME\naz: {:.0}° el: {:.0}°\nd: {:.1}m | spr: {:.0}%",
                az, el, dist, spread
            ),
            FontId::proportional(8.0),
            Color32::from_rgb(0, 229, 255),
        );

        if nhk_resp.hovered() {
            let _ = nhk_resp.on_hover_text(format!(
                "NHK 22.2 Super Hi-Vision Hemispherical Spatializer HUD\nAzimuth: {:.1}° | Elevation: {:.1}° | Distance: {:.1}m\nSpread: {:.0}%\n[Drag: Azimuth (X) vs Elevation (Y)]",
                az, el, dist, spread
            ));
        }
    } else if flags.is_wfs_array {
        // Broadcast Mastering Wave Field Synthesis (WFS) Holographic Linear Acoustic Array Mini Visualizer
        let (wfs_resp, wfs_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let wfs_rect = wfs_resp.rect;
        wfs_painter.rect_filled(wfs_rect, 2.0, Color32::from_rgb(10, 22, 18));

        let mut sx = state
            .node_param_values
            .get("source_x_m")
            .copied()
            .unwrap_or(0.0);
        let mut sy = state
            .node_param_values
            .get("source_y_m")
            .copied()
            .unwrap_or(3.5);
        let ch_count = state
            .node_param_values
            .get("array_elements_count")
            .copied()
            .unwrap_or(64.0);
        let alias_hz = state
            .node_param_values
            .get("spatial_aliasing_cut")
            .copied()
            .unwrap_or(2200.0);

        if wfs_resp.dragged() {
            if let Some(pos) = wfs_resp.interact_pointer_pos() {
                let nx = ((pos.x - wfs_rect.left()) / wfs_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - wfs_rect.top()) / wfs_rect.height())).clamp(0.0, 1.0);
                sx = -8.0 + nx * 16.0;
                sy = -5.0 + ny * 15.0;

                state.node_param_values.insert("source_x_m".to_string(), sx);
                state.node_param_values.insert("source_y_m".to_string(), sy);
                state
                    .node_param_values
                    .insert("focused_source_depth_m".to_string(), sy);

                if let Some(bus) = param_bus {
                    let pid_x = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_y = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    if bus.get(pid_x).is_some() {
                        bus.set(pid_x, sx);
                    }
                    if bus.get(pid_y).is_some() {
                        bus.set(pid_y, sy);
                    }
                }
            }
        }

        // Linear Transducer Array Bar (drawn across left half)
        let array_y = wfs_rect.top() + 38.0;
        let array_x_min = wfs_rect.left() + 10.0;
        let array_x_max = wfs_rect.left() + 72.0;
        wfs_painter.line_segment(
            [
                egui::pos2(array_x_min, array_y),
                egui::pos2(array_x_max, array_y),
            ],
            Stroke::new(1.8_f32, Color32::from_rgb(0, 255, 180)),
        );

        // 8 Sampled Transducer Dots along array line
        for i in 0..8 {
            let frac = i as f32 / 7.0;
            let dot_x = array_x_min + frac * (array_x_max - array_x_min);
            wfs_painter.circle_filled(
                egui::pos2(dot_x, array_y),
                1.5,
                Color32::from_rgb(0, 255, 220),
            );
        }

        // Virtual Source Puck
        let p_norm_x = ((sx + 8.0) / 16.0).clamp(0.0, 1.0);
        let p_norm_y = ((sy + 5.0) / 15.0).clamp(0.0, 1.0);
        let puck_pos = egui::pos2(
            array_x_min + p_norm_x * (array_x_max - array_x_min),
            wfs_rect.top() + 8.0 + (1.0 - p_norm_y) * (wfs_rect.height() - 16.0),
        );

        // Wavefront Curved Propagation Arc
        let is_focused = sy < 0.0;
        let wave_col = if is_focused {
            Color32::from_rgba_unmultiplied(255, 171, 0, 70)
        } else {
            Color32::from_rgba_unmultiplied(0, 255, 180, 60)
        };
        wfs_painter.circle_stroke(puck_pos, 14.0, Stroke::new(1.0_f32, wave_col));
        wfs_painter.circle_stroke(puck_pos, 22.0, Stroke::new(0.8_f32, wave_col));

        // Virtual Source Indicator
        let puck_col = if is_focused {
            Color32::from_rgb(255, 171, 0)
        } else {
            Color32::from_rgb(0, 255, 180)
        };
        wfs_painter.circle_filled(puck_pos, 3.8, puck_col);

        // Readouts
        wfs_painter.text(
            egui::pos2(wfs_rect.right() - 6.0, wfs_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "WFS ARRAY ({:.0}-CH)\nx: {:.1}m y: {:.1}m\ncut: {:.0}Hz | {}",
                ch_count,
                sx,
                sy,
                alias_hz,
                if is_focused { "FOCUSED" } else { "SYNTH" }
            ),
            FontId::proportional(8.0),
            puck_col,
        );

        if wfs_resp.hovered() {
            let _ = wfs_resp.on_hover_text(format!(
                "Wave Field Synthesis (WFS) Acoustic Array HUD\nVirtual X: {:.2}m | Depth Y: {:.2}m\nChannels: {:.0} | Cutoff: {:.0}Hz\nFocus: {}\n[Drag: Virtual Source (X vs Depth Y)]",
                sx, sy, ch_count, alias_hz, if is_focused { "FOCUSED (In front)" } else { "BEHIND ARRAY" }
            ));
        }
    } else if flags.is_binaural_panner {
        // Spatial Binaural HRTF 3D Orbit Mini Visualizer
        let (bin_resp, bin_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let bin_rect = bin_resp.rect;
        bin_painter.rect_filled(bin_rect, 2.0, Color32::from_rgb(10, 16, 26));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(45.0);
        let mut dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(1.5);
        let el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(10.0);
        let crossfeed = state
            .node_param_values
            .get("crossfeed_pct")
            .copied()
            .unwrap_or(65.0);

        if bin_resp.dragged() {
            if let Some(pos) = bin_resp.interact_pointer_pos() {
                let nx = ((pos.x - bin_rect.left()) / bin_rect.width()).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - bin_rect.top()) / bin_rect.height())).clamp(0.0, 1.0);
                az = -180.0 + nx * 360.0;
                dist = 0.1 + ny * 9.9;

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
                    if bus.get(pid_az).is_some() {
                        bus.set(pid_az, az);
                    }
                    if bus.get(pid_dist).is_some() {
                        bus.set(pid_dist, dist);
                    }
                }
            }
        }

        // Head model in center of left region
        let center = egui::pos2(bin_rect.left() + 38.0, bin_rect.center().y);
        bin_painter.circle_filled(center, 9.0, Color32::from_rgb(28, 42, 65));
        bin_painter.circle_stroke(
            center,
            9.0,
            Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)),
        );
        // Left & Right ears
        bin_painter.circle_filled(
            egui::pos2(center.x - 10.5, center.y),
            2.2,
            Color32::from_rgb(0, 229, 255),
        );
        bin_painter.circle_filled(
            egui::pos2(center.x + 10.5, center.y),
            2.2,
            Color32::from_rgb(0, 229, 255),
        );
        // Distance orbit circle
        bin_painter.circle_stroke(
            center,
            24.0,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 60)),
        );

        // Sound source puck
        let az_rad = (az - 90.0).to_radians();
        let d_norm = ((dist - 0.1) / 9.9).clamp(0.0, 1.0);
        let r_px = 12.0 + d_norm * 14.0;
        let puck_pos = egui::pos2(
            center.x + az_rad.cos() * r_px,
            center.y + az_rad.sin() * r_px,
        );
        bin_painter.line_segment(
            [center, puck_pos],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 120)),
        );
        bin_painter.circle_filled(puck_pos, 3.5, Color32::from_rgb(0, 255, 200));

        // Calculate Woodworth ITD & ILD cues
        let (itd, ild) =
            crate::views::binaural_panner_view::BinauralPannerView::calculate_interaural_cues(
                az, el, dist,
            );

        // Readouts
        bin_painter.text(
            egui::pos2(bin_rect.right() - 6.0, bin_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("HRTF 3D ORBIT\naz: {:.0}° el: {:.0}°\nd: {:.1}m | crs: {:.0}%\nITD: {:.0}µs | ILD: {:.1}dB", az, el, dist, crossfeed, itd, ild),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if bin_resp.hovered() {
            let _ = bin_resp.on_hover_text(format!(
                "Spatial Binaural HRTF 3D Orbit Spatializer HUD\nAzimuth: {:.1}° | Elevation: {:.1}° | Distance: {:.2}m\nITD: {:.0} µs | ILD: {:.1} dB\nCrossfeed: {:.0}%\n[Drag: Azimuth (X) vs Distance (Y)]",
                az, el, dist, itd, ild, crossfeed
            ));
        }
    } else if flags.is_binaural_brir {
        // Multi-Source Binaural BRIR Impulse Reflectogram Mini Visualizer
        let (brir_resp, brir_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let brir_rect = brir_resp.rect;
        brir_painter.rect_filled(brir_rect, 2.0, Color32::from_rgb(10, 24, 20));

        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(0.0);
        let mut dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(2.5);
        let el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(0.0);
        let notch_hz = state
            .node_param_values
            .get("pinna_notch_hz")
            .copied()
            .unwrap_or(7200.0);

        if brir_resp.dragged() {
            if let Some(pos) = brir_resp.interact_pointer_pos() {
                let nx = ((pos.x - brir_rect.left()) / (brir_rect.width() * 0.5)).clamp(0.0, 1.0);
                let ny = (1.0 - ((pos.y - brir_rect.top()) / brir_rect.height())).clamp(0.0, 1.0);
                az = -180.0 + nx * 360.0;
                dist = 0.2 + ny * 9.8;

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
                    if bus.get(pid_az).is_some() {
                        bus.set(pid_az, az);
                    }
                    if bus.get(pid_dist).is_some() {
                        bus.set(pid_dist, dist);
                    }
                }
            }
        }

        // Left region: Polar Sound Source Radar
        let center = egui::pos2(brir_rect.left() + 28.0, brir_rect.center().y);
        brir_painter.circle_stroke(
            center,
            22.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 255, 180, 70)),
        );
        brir_painter.circle_filled(center, 2.5, Color32::from_rgb(0, 255, 200));

        let az_rad = (az - 90.0).to_radians();
        let d_norm = ((dist - 0.2) / 9.8).clamp(0.0, 1.0);
        let r_px = 6.0 + d_norm * 14.0;
        let puck_pos = egui::pos2(
            center.x + az_rad.cos() * r_px,
            center.y + az_rad.sin() * r_px,
        );
        brir_painter.circle_filled(puck_pos, 3.2, Color32::from_rgb(0, 255, 180));

        // Right region: 6 BRIR Impulse Reflection Stem Bars
        let bar_x_start = brir_rect.left() + 64.0;
        let bar_w = 4.0;
        let bar_gap = 4.5;
        let base_y = brir_rect.bottom() - 10.0;
        for i in 0..6 {
            let delay_factor = (i as f32 * 10.0 + 8.0) * (dist / 3.0);
            let amp = (-0.03 * delay_factor).exp() * (0.85 / ((i as f32 + 1.0).sqrt()));
            let bar_h = (amp * 40.0).clamp(3.0, 44.0);
            let bx = bar_x_start + i as f32 * (bar_w + bar_gap);
            let bar_rect =
                egui::Rect::from_min_size(egui::pos2(bx, base_y - bar_h), egui::vec2(bar_w, bar_h));
            brir_painter.rect_filled(
                bar_rect,
                1.0,
                Color32::from_rgba_unmultiplied(0, 255, 180, 180),
            );
        }

        // Readouts
        brir_painter.text(
            egui::pos2(brir_rect.right() - 4.0, brir_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!("BINAURAL BRIR\naz: {:.0}° el: {:.0}°\nd: {:.1}m | notch: {:.0}Hz\n6 Early Reflections", az, el, dist, notch_hz),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 255, 180),
        );

        if brir_resp.hovered() {
            let _ = brir_resp.on_hover_text(format!(
                "Multi-Source Binaural Room Impulse Response (BRIR) Spatializer HUD\nAzimuth: {:.1}° | Elevation: {:.1}° | Distance: {:.2}m\nPinna Notch: {:.0} Hz | Early Reflections: 6 Rays\n[Drag: Polar Azimuth (X) vs Distance (Y)]",
                az, el, dist, notch_hz
            ));
        }
    } else if flags.is_continuous_doppler {
        // Continuous 3D Doppler Kinematic Radar Mini Visualizer
        let (dop_resp, dop_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let dop_rect = dop_resp.rect;
        dop_painter.rect_filled(dop_rect, 2.0, Color32::from_rgb(6, 12, 22));

        let mut pos_x = state.node_param_values.get("pos_x").copied().unwrap_or(0.0);
        let mut pos_y = state.node_param_values.get("pos_y").copied().unwrap_or(3.5);
        let pos_z = state.node_param_values.get("pos_z").copied().unwrap_or(1.0);
        let speed_of_sound = state
            .node_param_values
            .get("speed_of_sound")
            .copied()
            .unwrap_or(343.0);

        if dop_resp.dragged() {
            if let Some(pos) = dop_resp.interact_pointer_pos() {
                let nx = ((pos.x - dop_rect.left() - 34.0) / 26.0).clamp(-1.0, 1.0);
                let ny = ((dop_rect.center().y - pos.y) / 26.0).clamp(-1.0, 1.0);
                pos_x = nx * 25.0;
                pos_y = ny * 25.0;
                state.node_param_values.insert("pos_x".to_string(), pos_x);
                state.node_param_values.insert("pos_y".to_string(), pos_y);
                if let Some(bus) = param_bus {
                    let pid_x = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_y = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_x, pos_x);
                    bus.set(pid_y, pos_y);
                }
            }
        }

        // Concentric range circles
        let dcx = dop_rect.left() + 34.0;
        let dcy = dop_rect.center().y;
        dop_painter.circle_stroke(
            egui::pos2(dcx, dcy),
            10.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(56, 189, 248, 50)),
        );
        dop_painter.circle_stroke(
            egui::pos2(dcx, dcy),
            22.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(56, 189, 248, 50)),
        );
        dop_painter.circle_filled(egui::pos2(dcx, dcy), 2.5, Color32::from_rgb(56, 189, 248));

        // Sound source position
        let px = dcx + (pos_x / 25.0).clamp(-1.0, 1.0) * 24.0;
        let py = dcy - (pos_y / 25.0).clamp(-1.0, 1.0) * 24.0;
        dop_painter.circle_filled(egui::pos2(px, py), 3.5, Color32::from_rgb(0, 255, 200));

        // Calculate Doppler kinematics
        let (v_rad, _ratio, cents) =
            crate::views::continuous_doppler_view::ContinuousDopplerView::calculate_doppler_ratio(
                pos_x,
                pos_y,
                pos_z,
                12.0,
                -8.0,
                0.0,
                speed_of_sound,
            );
        let dist = (pos_x * pos_x + pos_y * pos_y + pos_z * pos_z)
            .sqrt()
            .max(0.1);

        // Readout text
        dop_painter.text(
            egui::pos2(dop_rect.right() - 4.0, dop_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "DOPPLER 3D\nd: {:.1}m | c: {:.0}m/s\nVrad: {:+.1} m/s\nShift: {:+.1} cents",
                dist, speed_of_sound, v_rad, cents
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(56, 189, 248),
        );

        if dop_resp.hovered() {
            let _ = dop_resp.on_hover_text(format!(
                "Continuous 3D Kinematic Spatializer & Doppler Engine HUD\nPosition: ({:.1}, {:.1}, {:.1}) m | Distance: {:.2} m\nRadial Velocity: {:+.1} m/s | Doppler Shift: {:+.1} cents\n[Drag: Orbit Position X/Y]",
                pos_x, pos_y, pos_z, dist, v_rad, cents
            ));
        }
    } else if flags.is_spatial_room {
        // 3D Shoebox Room Acoustics & Image-Source Reverb Mini Visualizer
        let (rm_resp, rm_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let rm_rect = rm_resp.rect;
        rm_painter.rect_filled(rm_rect, 2.0, Color32::from_rgb(6, 12, 22));

        let room_w = state
            .node_param_values
            .get("room_width")
            .copied()
            .unwrap_or(8.0);
        let room_d = state
            .node_param_values
            .get("room_depth")
            .copied()
            .unwrap_or(12.0);
        let room_h = state
            .node_param_values
            .get("room_height")
            .copied()
            .unwrap_or(3.5);
        let mut src_x = state
            .node_param_values
            .get("source_x")
            .copied()
            .unwrap_or(3.0);
        let mut src_y = state
            .node_param_values
            .get("source_y")
            .copied()
            .unwrap_or(4.0);
        let absorption = state
            .node_param_values
            .get("wall_absorption")
            .copied()
            .unwrap_or(0.35);

        // Shoebox mini box
        let box_rect = egui::Rect::from_min_size(
            egui::pos2(rm_rect.left() + 6.0, rm_rect.top() + 6.0),
            egui::vec2(56.0, 56.0),
        );
        rm_painter.rect_filled(box_rect, 1.0, Color32::from_rgb(10, 18, 30));
        rm_painter.rect_stroke(
            box_rect,
            1.0,
            Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)),
        );

        if rm_resp.dragged() {
            if let Some(pos) = rm_resp.interact_pointer_pos() {
                let nx = ((pos.x - box_rect.left()) / box_rect.width()).clamp(0.05, 0.95);
                let ny = ((box_rect.bottom() - pos.y) / box_rect.height()).clamp(0.05, 0.95);
                src_x = nx * room_w;
                src_y = ny * room_d;
                state
                    .node_param_values
                    .insert("source_x".to_string(), src_x);
                state
                    .node_param_values
                    .insert("source_y".to_string(), src_y);
                if let Some(bus) = param_bus {
                    let pid_sx = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    let pid_sy = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 4,
                    );
                    bus.set(pid_sx, src_x);
                    bus.set(pid_sy, src_y);
                }
            }
        }

        // Source (S) and Listener (L)
        let spx = box_rect.left() + (src_x / room_w.max(1.0)).clamp(0.05, 0.95) * box_rect.width();
        let spy =
            box_rect.bottom() - (src_y / room_d.max(1.0)).clamp(0.05, 0.95) * box_rect.height();
        let lpx = box_rect.left() + 0.5 * box_rect.width();
        let lpy = box_rect.top() + 0.3 * box_rect.height();

        // Direct ray line
        rm_painter.line_segment(
            [egui::pos2(spx, spy), egui::pos2(lpx, lpy)],
            Stroke::new(1.0_f32, Color32::from_rgb(255, 255, 255)),
        );
        // Source point
        rm_painter.circle_filled(egui::pos2(spx, spy), 3.0, Color32::from_rgb(239, 68, 68));
        // Listener point
        rm_painter.circle_filled(egui::pos2(lpx, lpy), 3.0, Color32::from_rgb(56, 189, 248));

        let rt60 = crate::views::spatial_room_view::SpatialRoomView::calculate_sabine_rt60(
            room_w, room_d, room_h, absorption,
        );
        let dist = ((src_x - 4.0).powi(2) + (src_y - 8.0).powi(2))
            .sqrt()
            .max(0.1);

        // Readout
        rm_painter.text(
            egui::pos2(rm_rect.right() - 4.0, rm_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "SHOEBOX ROOM\n{}x{}x{}m\nRT60: {:.2}s\nSrc: ({:.1},{:.1})m",
                room_w as i32, room_d as i32, room_h as i32, rt60, src_x, src_y
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 255, 180),
        );

        if rm_resp.hovered() {
            let _ = rm_resp.on_hover_text(format!(
                "3D Shoebox Room Acoustics & 6-Wall Early Reflection Reverb HUD\nDimensions: {:.1}m x {:.1}m x {:.1}m | Sabine RT60: {:.2} s\nSource: ({:.1}, {:.1}) m | Direct Dist: {:.2} m\n[Drag: Room Floor Source X/Y]",
                room_w, room_d, room_h, rt60, src_x, src_y, dist
            ));
        }
    } else if flags.is_rotary_doppler {
        // Stereo Rotary Speaker Doppler & Mic Placement Mini Visualizer
        let (rot_resp, rot_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let rot_rect = rot_resp.rect;
        rot_painter.rect_filled(rot_rect, 2.0, Color32::from_rgb(8, 12, 22));

        let horn_spd = state
            .node_param_values
            .get("horn_speed_rpm")
            .copied()
            .unwrap_or(380.0);
        let drum_spd = state
            .node_param_values
            .get("drum_speed_rpm")
            .copied()
            .unwrap_or(340.0);
        let mut mic_ang = state
            .node_param_values
            .get("mic_angle_deg")
            .copied()
            .unwrap_or(90.0);
        let mut mic_dist = state
            .node_param_values
            .get("mic_distance_m")
            .copied()
            .unwrap_or(0.6);

        let rcx = rot_rect.left() + 34.0;
        let rcy = rot_rect.center().y;

        if rot_resp.dragged() {
            if let Some(pos) = rot_resp.interact_pointer_pos() {
                let dx = pos.x - rcx;
                let dy = rcy - pos.y;
                let ang = (dy.atan2(dx).to_degrees() * 2.0).clamp(0.0, 180.0);
                let dist = ((dx * dx + dy * dy).sqrt() / 24.0 * 1.9 + 0.1).clamp(0.1, 2.0);
                mic_ang = ang;
                mic_dist = dist;
                state
                    .node_param_values
                    .insert("mic_angle_deg".to_string(), mic_ang);
                state
                    .node_param_values
                    .insert("mic_distance_m".to_string(), mic_dist);
                if let Some(bus) = param_bus {
                    let pid_ang = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 2,
                    );
                    let pid_dist = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    bus.set(pid_ang, mic_ang);
                    bus.set(pid_dist, mic_dist);
                }
            }
        }

        // Horn orbit & drum orbit
        rot_painter.circle_stroke(
            egui::pos2(rcx, rcy),
            18.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 60)),
        );
        rot_painter.circle_stroke(
            egui::pos2(rcx, rcy),
            11.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 215, 0, 60)),
        );
        rot_painter.circle_filled(egui::pos2(rcx, rcy), 2.5, Color32::from_rgb(0, 229, 255));

        // Mic positions
        let mic_rad = (mic_ang * 0.5).to_radians();
        let mr = 18.0 + mic_dist * 6.0;
        let mlx = rcx - mic_rad.sin() * mr;
        let mly = rcy - mic_rad.cos() * mr;
        let mrx = rcx + mic_rad.sin() * mr;
        let mry = rcy - mic_rad.cos() * mr;
        rot_painter.circle_filled(egui::pos2(mlx, mly), 2.5, Color32::from_rgb(0, 255, 180));
        rot_painter.circle_filled(egui::pos2(mrx, mry), 2.5, Color32::from_rgb(0, 255, 180));

        // Doppler cues
        let speed_factor = horn_spd / 400.0;
        let dist_factor = (1.0 / mic_dist.max(0.1)).min(3.0);
        let dop_c = 25.0 * speed_factor * dist_factor;

        // Readout
        rot_painter.text(
            egui::pos2(rot_rect.right() - 4.0, rot_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "ROTARY DOPPLER\nHorn: {:.0} RPM\nDrum: {:.0} RPM\nShift: ±{:.1} c\nDist: {:.2}m",
                horn_spd, drum_spd, dop_c, mic_dist
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if rot_resp.hovered() {
            let _ = rot_resp.on_hover_text(format!(
                "Stereo Rotary Speaker Doppler Acceleration & Mic Placement HUD\nHorn: {:.0} RPM | Drum: {:.0} RPM\nMic Angle: {:.0}° | Mic Distance: {:.2}m | Shift: ±{:.1} cents\n[Drag: Mic Angle / Distance]",
                horn_spd, drum_spd, mic_ang, mic_dist, dop_c
            ));
        }
    } else if flags.is_raytraced_reverb {
        // Acoustic Early Reflections Raytracer Mini Visualizer
        let (ray_resp, ray_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let ray_rect = ray_resp.rect;
        ray_painter.rect_filled(ray_rect, 2.0, Color32::from_rgb(8, 12, 22));

        let r_len = state
            .node_param_values
            .get("room_length")
            .copied()
            .unwrap_or(12.0);
        let r_wid = state
            .node_param_values
            .get("room_width")
            .copied()
            .unwrap_or(8.0);
        let r_hgt = state
            .node_param_values
            .get("room_height")
            .copied()
            .unwrap_or(3.5);
        let mut s_x = state
            .node_param_values
            .get("source_x")
            .copied()
            .unwrap_or(0.3);
        let mut s_y = state
            .node_param_values
            .get("source_y")
            .copied()
            .unwrap_or(0.3);
        let l_x = state
            .node_param_values
            .get("listener_x")
            .copied()
            .unwrap_or(0.65);
        let l_y = state
            .node_param_values
            .get("listener_y")
            .copied()
            .unwrap_or(0.5);

        let box_r = egui::Rect::from_min_size(
            egui::pos2(ray_rect.left() + 6.0, ray_rect.top() + 6.0),
            egui::vec2(56.0, 56.0),
        );
        ray_painter.rect_filled(box_r, 1.0, Color32::from_rgb(12, 16, 26));
        ray_painter.rect_stroke(
            box_r,
            1.0,
            Stroke::new(1.0_f32, Color32::from_rgb(70, 95, 135)),
        );

        if ray_resp.dragged() {
            if let Some(pos) = ray_resp.interact_pointer_pos() {
                let nx = ((pos.x - box_r.left()) / box_r.width()).clamp(0.05, 0.95);
                let ny = ((box_r.bottom() - pos.y) / box_r.height()).clamp(0.05, 0.95);
                s_x = nx;
                s_y = ny;
                state.node_param_values.insert("source_x".to_string(), s_x);
                state.node_param_values.insert("source_y".to_string(), s_y);
                if let Some(bus) = param_bus {
                    let pid_sx = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 3,
                    );
                    let pid_sy = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 4,
                    );
                    bus.set(pid_sx, s_x);
                    bus.set(pid_sy, s_y);
                }
            }
        }

        let spx = box_r.left() + s_x.clamp(0.05, 0.95) * box_r.width();
        let spy = box_r.bottom() - s_y.clamp(0.05, 0.95) * box_r.height();
        let lpx = box_r.left() + l_x.clamp(0.05, 0.95) * box_r.width();
        let lpy = box_r.bottom() - l_y.clamp(0.05, 0.95) * box_r.height();

        // Direct path
        ray_painter.line_segment(
            [egui::pos2(spx, spy), egui::pos2(lpx, lpy)],
            Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)),
        );
        // Top bounce ray
        let top_y = box_r.top();
        let bounce_x = (spx + lpx) * 0.5;
        ray_painter.line_segment(
            [egui::pos2(spx, spy), egui::pos2(bounce_x, top_y)],
            Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)),
        );
        ray_painter.line_segment(
            [egui::pos2(bounce_x, top_y), egui::pos2(lpx, lpy)],
            Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)),
        );

        // Source (red) & Listener (cyan)
        ray_painter.circle_filled(egui::pos2(spx, spy), 3.0, Color32::from_rgb(239, 68, 68));
        ray_painter.circle_filled(egui::pos2(lpx, lpy), 3.0, Color32::from_rgb(56, 189, 248));

        let vol = r_len * r_wid * r_hgt;
        let s_area = 2.0 * (r_len * r_wid + r_len * r_hgt + r_wid * r_hgt);
        let rt60 = (0.161 * vol) / (s_area * 0.15).max(0.01);

        // Readout
        ray_painter.text(
            egui::pos2(ray_rect.right() - 4.0, ray_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "RAYTRACER\nRT60: {:.2} s\nDim: {:.0}x{:.0}m\nEarly Rays: 4\nSource: S/L",
                rt60, r_len, r_wid
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 215, 0),
        );

        if ray_resp.hovered() {
            let _ = ray_resp.on_hover_text(format!(
                "Acoustic Early Reflections Raytracer & Binaural Distance HUD\nRoom: {:.1}m x {:.1}m x {:.1}m | RT60: {:.2}s\nSource ({:.2}, {:.2}) | Listener ({:.2}, {:.2})\n[Drag: Source Position]",
                r_len, r_wid, r_hgt, rt60, s_x, s_y, l_x, l_y
            ));
        }
    } else if flags.is_atmos_surround {
        // 7.1.4 Dolby Atmos Immersive Bed & Object Radar Mini Visualizer
        let (atm_resp, atm_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let atm_rect = atm_resp.rect;
        atm_painter.rect_filled(atm_rect, 2.0, Color32::from_rgb(8, 12, 22));

        let mut obj_x = state
            .node_param_values
            .get("surround_azimuth")
            .map(|v| v / 180.0)
            .or_else(|| state.node_param_values.get("object_x").copied())
            .unwrap_or(0.35);
        let mut obj_y = state
            .node_param_values
            .get("surround_elevation")
            .map(|v| v / 90.0)
            .or_else(|| state.node_param_values.get("object_y").copied())
            .unwrap_or(0.55);
        let obj_z = state
            .node_param_values
            .get("height_elevation")
            .map(|v| v / 90.0)
            .or_else(|| state.node_param_values.get("object_z_height").copied())
            .unwrap_or(0.40);
        let spread = state
            .node_param_values
            .get("divergence_spread")
            .map(|v| v * 100.0)
            .or_else(|| state.node_param_values.get("object_size_spread").copied())
            .unwrap_or(25.0);
        let lfe_gain = state
            .node_param_values
            .get("lfe_send_level")
            .copied()
            .or_else(|| state.node_param_values.get("lfe_send_gain_db").copied())
            .unwrap_or(-12.0);

        let radar_cx = atm_rect.left() + 34.0;
        let radar_cy = atm_rect.center().y;
        let radar_r = 24.0_f32;

        if atm_resp.dragged() {
            if let Some(pos) = atm_resp.interact_pointer_pos() {
                let nx = ((pos.x - radar_cx) / radar_r).clamp(-1.0, 1.0);
                let ny = ((radar_cy - pos.y) / radar_r).clamp(-1.0, 1.0);
                obj_x = nx;
                obj_y = ny;
                state
                    .node_param_values
                    .insert("object_x".to_string(), obj_x);
                state
                    .node_param_values
                    .insert("object_y".to_string(), obj_y);
                state
                    .node_param_values
                    .insert("surround_azimuth".to_string(), obj_x * 180.0);
                state
                    .node_param_values
                    .insert("surround_elevation".to_string(), obj_y * 90.0);
                if let Some(bus) = param_bus {
                    let pid_x = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_y = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_x, obj_x);
                    bus.set(pid_y, obj_y);
                }
            }
        }

        // Boundary ring & listener center
        atm_painter.circle_stroke(
            egui::pos2(radar_cx, radar_cy),
            radar_r,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 60)),
        );
        atm_painter.circle_stroke(
            egui::pos2(radar_cx, radar_cy),
            radar_r * 0.5,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(0, 229, 255, 30)),
        );
        atm_painter.circle_filled(
            egui::pos2(radar_cx, radar_cy),
            2.5,
            Color32::from_rgb(0, 229, 255),
        );

        // 7.1.4 Speaker markers (L, C, R, Ls, Rs, Lr, Rr)
        let spk_angles = [-30.0_f32, 0.0, 30.0, -90.0, 90.0, -135.0, 135.0];
        for deg in spk_angles {
            let rad = (deg - 90.0).to_radians();
            let sx = radar_cx + rad.cos() * (radar_r + 2.0);
            let sy = radar_cy + rad.sin() * (radar_r + 2.0);
            atm_painter.circle_filled(egui::pos2(sx, sy), 1.5, Color32::from_rgb(56, 189, 248));
        }

        // Object puck and spread diffusion circle
        let opx = radar_cx + obj_x.clamp(-1.0, 1.0) * radar_r;
        let opy = radar_cy - obj_y.clamp(-1.0, 1.0) * radar_r;
        let spr_r = (spread * 0.01 * 8.0).max(2.0);
        atm_painter.circle_stroke(
            egui::pos2(opx, opy),
            spr_r,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 180, 0, 120)),
        );
        atm_painter.circle_filled(egui::pos2(opx, opy), 3.0, Color32::from_rgb(255, 180, 0));

        // Readout
        atm_painter.text(
            egui::pos2(atm_rect.right() - 4.0, atm_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "ATMOS 7.1.4\nX: {:.2} Y: {:.2}\nZ: {:.2} Spr: {:.0}%\nLFE: {:.1} dB",
                obj_x, obj_y, obj_z, spread, lfe_gain
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(0, 229, 255),
        );

        if atm_resp.hovered() {
            let _ = atm_resp.on_hover_text(format!(
                "7.1.4 Dolby Atmos Immersive Bed & Object Radar HUD\nPan X: {:.2} | Depth Y: {:.2} | Height Z: {:.2}\nSpread: {:.0}% | LFE: {:.1} dB\n[Drag: Pan / Depth Position]",
                obj_x, obj_y, obj_z, spread, lfe_gain
            ));
        }
    } else if flags.is_atmos_proximity {
        // 7.1.4 Dolby Atmos Spherical Proximity & Distance Mini Visualizer
        let (prx_resp, prx_painter) =
            ui.allocate_painter(Vec2::new(158.0, 68.0), egui::Sense::click_and_drag());
        let prx_rect = prx_resp.rect;
        prx_painter.rect_filled(prx_rect, 2.0, Color32::from_rgb(8, 12, 22));

        let mut dist = state
            .node_param_values
            .get("distance_m")
            .copied()
            .unwrap_or(2.5);
        let mut az = state
            .node_param_values
            .get("azimuth_deg")
            .copied()
            .unwrap_or(30.0);
        let el = state
            .node_param_values
            .get("elevation_deg")
            .copied()
            .unwrap_or(15.0);
        let bass = state
            .node_param_values
            .get("proximity_bass_boost_db")
            .copied()
            .unwrap_or(3.5);
        let air = state
            .node_param_values
            .get("air_absorption_loss_db")
            .copied()
            .unwrap_or(2.0);

        let pcx = prx_rect.left() + 34.0;
        let pcy = prx_rect.center().y;
        let max_r = 24.0_f32;

        if prx_resp.dragged() {
            if let Some(pos) = prx_resp.interact_pointer_pos() {
                let dx = pos.x - pcx;
                let dy = pcy - pos.y;
                let d = ((dx * dx + dy * dy).sqrt() / max_r * 49.9 + 0.1).clamp(0.1, 50.0);
                let a = (dx.atan2(dy).to_degrees()).clamp(-180.0, 180.0);
                dist = d;
                az = a;
                state
                    .node_param_values
                    .insert("distance_m".to_string(), dist);
                state
                    .node_param_values
                    .insert("azimuth_deg".to_string(), az);
                if let Some(bus) = param_bus {
                    let pid_d = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20,
                    );
                    let pid_a = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + 1,
                    );
                    bus.set(pid_d, dist);
                    bus.set(pid_a, az);
                }
            }
        }

        // Polar concentric distance rings
        for r_factor in [0.33_f32, 0.66, 1.0] {
            prx_painter.circle_stroke(
                egui::pos2(pcx, pcy),
                max_r * r_factor,
                Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 180, 0, 40)),
            );
        }
        // Listener head dot
        prx_painter.circle_filled(egui::pos2(pcx, pcy), 2.5, Color32::from_rgb(0, 229, 255));

        // Sound object position on polar grid
        let rad = az.to_radians();
        let d_norm = (dist / 50.0).clamp(0.1, 1.0);
        let spx = pcx + rad.sin() * d_norm * max_r;
        let spy = pcy - rad.cos() * d_norm * max_r;

        // Ray connecting listener to source
        prx_painter.line_segment(
            [egui::pos2(pcx, pcy), egui::pos2(spx, spy)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 180, 0, 100)),
        );
        prx_painter.circle_filled(egui::pos2(spx, spy), 3.0, Color32::from_rgb(255, 180, 0));

        // Readout
        prx_painter.text(
            egui::pos2(prx_rect.right() - 4.0, prx_rect.top() + 4.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "ATMOS PROX\nDist: {:.1}m\nAz: {:.0}° El: {:.0}°\nBass: +{:.1}dB\nAir: -{:.1}dB",
                dist, az, el, bass, air
            ),
            FontId::proportional(7.5),
            Color32::from_rgb(255, 180, 0),
        );

        if prx_resp.hovered() {
            let _ = prx_resp.on_hover_text(format!(
                "7.1.4 Dolby Atmos Spherical Proximity HUD\nDistance: {:.1}m | Azimuth: {:.0}° | Elevation: {:.0}°\nProximity Bass Boost: +{:.1} dB | Air Absorption: -{:.1} dB\n[Drag: Distance / Azimuth Position]",
                dist, az, el, bass, air
            ));
        }
    } else {
        return false;
    }
    true
}
