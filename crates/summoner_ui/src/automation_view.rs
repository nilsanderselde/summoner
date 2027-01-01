// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Interactive automation curve editor (volume fades, pan, and device parameters).

use crate::catalog;
use crate::command::{AutomationShape, Command};
use crate::session::Session;
use crate::theme;
use egui::{Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui};
use summoner_project::schema::{
    interpolate_automation_segment, AutomationCurve, AutomationLaneConfig, NodeConfig,
};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum AutoTool {
    #[default]
    Draw,
    Select,
    Lfo,
}

/// Ephemeral UI state for the Automation editor.
pub struct AutoViewState<'a> {
    pub track_id: u64,
    pub track_color: Color32,
    pub target_key: &'a mut String,
    pub curve_shape: &'a mut AutomationCurve,
    pub current_beat: f64,
}

#[derive(Clone)]
struct AutoTarget {
    key: String,
    label: String,
    target_track_id: u64,
    node_idx: Option<usize>,
    param_id: String,
    min: f32,
    max: f32,
    default_val: f32,
}

const AUTO_SCALE_NAMES: &[&str] = &[
    "Major",
    "Minor",
    "Dorian",
    "Phrygian",
    "Lydian",
    "Mixolydian",
    "HarmonicMinor",
    "MelodicMinor",
    "PentatonicMajor",
    "PentatonicMinor",
    "WholeTone",
    "Chromatic",
];

fn format_auto_value(param_id: &str, value: f32) -> String {
    if param_id.eq_ignore_ascii_case("track.root_note") {
        let idx = (value.round() as i32).rem_euclid(12) as usize;
        catalog::NOTE_NAMES[idx].to_string()
    } else if param_id.eq_ignore_ascii_case("track.scale") {
        let idx = (value.round() as usize).min(AUTO_SCALE_NAMES.len() - 1);
        AUTO_SCALE_NAMES[idx].to_string()
    } else if param_id.eq_ignore_ascii_case("track.tuning_edo") {
        format!("{}-EDO", value.round() as u32)
    } else if param_id.eq_ignore_ascii_case("track.tuning_root_hz") {
        format!("{value:.1} Hz")
    } else {
        format!("{value:.3}")
    }
}

fn push_device_targets(
    out: &mut Vec<AutoTarget>,
    nodes: &[NodeConfig],
    target_track_id: u64,
    is_master: bool,
) {
    for (ni, node) in nodes.iter().enumerate() {
        let mut keys: Vec<String> = node.params.keys().cloned().collect();
        let fallback = keys
            .is_empty()
            .then(|| catalog::default_params_for_kind(&node.kind));
        if let Some(ref defaults) = fallback {
            keys = defaults.keys().cloned().collect();
        }
        keys.sort();
        for k in keys {
            let spec = catalog::param_spec(&k);
            let val = node
                .params
                .get(&k)
                .or_else(|| fallback.as_ref().and_then(|d| d.get(&k)))
                .copied()
                .unwrap_or(spec.min);
            let (key, label) = if is_master {
                (
                    format!("master.node.{ni}.{k}"),
                    format!("Master · {} · {k}", node.kind),
                )
            } else {
                (
                    format!("node.{ni}.{k}"),
                    format!("{} #{}: {k}", node.kind, ni + 1),
                )
            };
            out.push(AutoTarget {
                key,
                label,
                target_track_id,
                node_idx: Some(ni),
                param_id: k,
                min: spec.min.min(val),
                max: spec.max.max(val).max(spec.min + 0.01),
                default_val: val,
            });
        }
    }
}

fn parse_master_node_param(param_id: &str) -> Option<(usize, &str)> {
    let rest = if param_id.len() > 12 && param_id[..12].eq_ignore_ascii_case("master.node.") {
        &param_id[12..]
    } else if param_id.len() > 7 && param_id[..7].eq_ignore_ascii_case("master.") {
        &param_id[7..]
    } else {
        return None;
    };
    let (idx_str, param) = rest.split_once('.')?;
    if param.is_empty() {
        return None;
    }
    let idx = idx_str.parse::<usize>().ok()?;
    Some((idx, param))
}

fn resolve_lane_target(
    lanes: &[AutomationLaneConfig],
    target: &AutoTarget,
) -> (Option<usize>, String) {
    if target.target_track_id == 0 {
        if let Some(ni) = target.node_idx {
            let has_direct = lanes
                .iter()
                .any(|l| l.matches_target(target.target_track_id, Some(ni), &target.param_id));
            if !has_direct {
                if let Some(legacy) = lanes.iter().find(|l| {
                    l.track_id == 0
                        && l.node_idx.is_none()
                        && parse_master_node_param(&l.param_id).is_some_and(|(idx, param)| {
                            idx == ni && param.eq_ignore_ascii_case(&target.param_id)
                        })
                }) {
                    return (None, legacy.param_id.clone());
                }
            }
        }
    }
    (target.node_idx, target.param_id.clone())
}

#[cfg(test)]
pub(crate) fn collect_target_infos(
    session: &Session,
    track_id: u64,
) -> Vec<(String, String, u64, Option<usize>, String)> {
    collect_targets(session, track_id)
        .into_iter()
        .map(|t| (t.key, t.label, t.target_track_id, t.node_idx, t.param_id))
        .collect()
}

fn collect_targets(session: &Session, track_id: u64) -> Vec<AutoTarget> {
    let mut out = vec![
        AutoTarget {
            key: "track.gain".to_string(),
            label: "Volume (track.gain)".to_string(),
            target_track_id: track_id,
            node_idx: None,
            param_id: "track.gain".to_string(),
            min: 0.0,
            max: 1.5,
            default_val: 0.8,
        },
        AutoTarget {
            key: "track.pan".to_string(),
            label: "Pan (track.pan)".to_string(),
            target_track_id: track_id,
            node_idx: None,
            param_id: "track.pan".to_string(),
            min: -1.0,
            max: 1.0,
            default_val: 0.0,
        },
        AutoTarget {
            key: "master.gain".to_string(),
            label: "Master Volume (master.gain)".to_string(),
            target_track_id: 0,
            node_idx: None,
            param_id: "master.gain".to_string(),
            min: 0.0,
            max: 1.5,
            default_val: 1.0,
        },
    ];
    if let Some(track) = session.project.tracks.iter().find(|t| t.id == track_id) {
        let scale_idx = AUTO_SCALE_NAMES
            .iter()
            .position(|&s| s.eq_ignore_ascii_case(&track.scale_type))
            .unwrap_or(0) as f32;
        out.push(AutoTarget {
            key: "track.root_note".to_string(),
            label: "Harmony: Root Note".to_string(),
            target_track_id: track_id,
            node_idx: None,
            param_id: "track.root_note".to_string(),
            min: 0.0,
            max: 11.0,
            default_val: (track.root_note % 12) as f32,
        });
        out.push(AutoTarget {
            key: "track.scale".to_string(),
            label: "Harmony: Scale".to_string(),
            target_track_id: track_id,
            node_idx: None,
            param_id: "track.scale".to_string(),
            min: 0.0,
            max: 11.0,
            default_val: scale_idx,
        });
        out.push(AutoTarget {
            key: "track.tuning_edo".to_string(),
            label: "Tuning: EDO Divisions".to_string(),
            target_track_id: track_id,
            node_idx: None,
            param_id: "track.tuning_edo".to_string(),
            min: 5.0,
            max: 31.0,
            default_val: track.tuning_edo.unwrap_or(12).clamp(5, 31) as f32,
        });
        out.push(AutoTarget {
            key: "track.tuning_root_hz".to_string(),
            label: "Tuning: Root Hz".to_string(),
            target_track_id: track_id,
            node_idx: None,
            param_id: "track.tuning_root_hz".to_string(),
            min: 220.0,
            max: 880.0,
            default_val: track.tuning_root_hz.unwrap_or(440.0).clamp(220.0, 880.0),
        });
    }
    for mb in &session.project.macro_bindings {
        let param_id = format!("macro.{}", mb.name);
        out.push(AutoTarget {
            key: param_id.clone(),
            label: format!("Macro: {}", mb.name),
            target_track_id: 0,
            node_idx: None,
            param_id,
            min: 0.0,
            max: 1.0,
            default_val: mb.value,
        });
    }
    if let Some(track) = session.project.tracks.iter().find(|t| t.id == track_id) {
        push_device_targets(&mut out, &track.nodes, track_id, false);
    }
    push_device_targets(&mut out, &session.project.master_nodes, 0, true);
    out
}

/// Render the interactive Automation Lane editor inside the Sequencer bottom panel.
pub fn show(ui: &mut Ui, session: &mut Session, state: AutoViewState<'_>) {
    let pal = theme::palette(ui.ctx());
    let targets = collect_targets(session, state.track_id);
    if !targets.iter().any(|t| t.key == *state.target_key) {
        *state.target_key = targets[0].key.clone();
    }
    let active = targets
        .iter()
        .find(|t| t.key == *state.target_key)
        .cloned()
        .unwrap_or_else(|| targets[0].clone());
    let (lane_node_idx, lane_param_id) =
        resolve_lane_target(&session.project.automation_lanes, &active);

    let total_beats = session.total_beats().max(4.0);
    let fade_end = if session.project.loop_enabled {
        session.project.loop_end_beat.max(1.0)
    } else {
        total_beats.min(16.0)
    };

    ui.horizontal_wrapped(|ui| {
        if active.target_track_id != 0 {
            let auto_off = session
                .project
                .tracks
                .iter()
                .find(|t| t.id == active.target_track_id)
                .is_some_and(|t| {
                    t.automation_mode == summoner_project::schema::AutomationMode::Off
                });
            let lbl = if auto_off { "Auto: Off" } else { "Auto: Read" };
            let btn = egui::Button::new(RichText::new(lbl).small().color(if auto_off {
                pal.on_accent
            } else {
                pal.text
            }))
            .fill(if auto_off {
                pal.mute_amber
            } else {
                pal.surface
            });
            if ui
                .add(btn)
                .on_hover_text("Toggle track automation playback (Read / Off)")
                .clicked()
            {
                session.apply(Command::ToggleTrackAutomationEnabled {
                    track_id: active.target_track_id,
                });
            }
        }
        ui.label(RichText::new("Target").small().color(pal.text_muted));
        egui::ComboBox::from_id_source("auto_target_combo")
            .selected_text(&active.label)
            .width(190.0)
            .show_ui(ui, |ui| {
                for t in &targets {
                    ui.selectable_value(state.target_key, t.key.clone(), &t.label);
                }
            });

        ui.label(RichText::new("Curve").small().color(pal.text_muted));
        let curve_name = match *state.curve_shape {
            AutomationCurve::Linear => "Linear",
            AutomationCurve::Smooth => "Smooth",
            AutomationCurve::Hold => "Hold",
            AutomationCurve::Exponential => "Exp",
            AutomationCurve::Logarithmic => "Log",
            AutomationCurve::Bezier => "Bezier",
        };
        egui::ComboBox::from_id_source("auto_curve_combo")
            .selected_text(curve_name)
            .width(76.0)
            .show_ui(ui, |ui| {
                for (c, label) in [
                    (AutomationCurve::Linear, "Linear"),
                    (AutomationCurve::Smooth, "Smooth"),
                    (AutomationCurve::Hold, "Hold"),
                    (AutomationCurve::Exponential, "Exp"),
                    (AutomationCurve::Logarithmic, "Log"),
                    (AutomationCurve::Bezier, "Bezier"),
                ] {
                    ui.selectable_value(state.curve_shape, c, label);
                }
            });

        let tool_id = egui::Id::new("auto_tool_mode");
        let mut tool = ui
            .data_mut(|d| d.get_temp::<AutoTool>(tool_id))
            .unwrap_or_default();
        ui.separator();
        for (t, lbl, tip) in [
            (
                AutoTool::Draw,
                "Draw",
                "Click/drag to add or move points; drag segment diamonds to bend tension",
            ),
            (
                AutoTool::Select,
                "Select",
                "Drag a marquee box to select and nudge/scale/delete multiple points",
            ),
            (
                AutoTool::Lfo,
                "LFO",
                "Drag across a beat range to draw an LFO shape",
            ),
        ] {
            if ui
                .selectable_label(tool == t, RichText::new(lbl).small())
                .on_hover_text(tip)
                .clicked()
            {
                tool = t;
            }
        }
        ui.data_mut(|d| d.insert_temp(tool_id, tool));

        let lfo_shape_id = egui::Id::new("auto_lfo_draw_shape");
        let mut lfo_shape = ui
            .data_mut(|d| d.get_temp::<AutomationShape>(lfo_shape_id))
            .unwrap_or(AutomationShape::Sine1Bar);
        if tool == AutoTool::Lfo {
            let lfo_lbl = match lfo_shape {
                AutomationShape::Sine1Bar => "Sine",
                AutomationShape::Triangle1Bar => "Tri",
                AutomationShape::SawRise => "Saw",
                AutomationShape::SquareGate => "Square",
                AutomationShape::Random16th => "S&H",
                _ => "Sine",
            };
            egui::ComboBox::from_id_source("auto_lfo_draw_combo")
                .selected_text(lfo_lbl)
                .width(68.0)
                .show_ui(ui, |ui| {
                    for (sh, lbl) in [
                        (AutomationShape::Sine1Bar, "Sine"),
                        (AutomationShape::Triangle1Bar, "Tri"),
                        (AutomationShape::SawRise, "Saw"),
                        (AutomationShape::SquareGate, "Square"),
                        (AutomationShape::Random16th, "S&H"),
                    ] {
                        ui.selectable_value(&mut lfo_shape, sh, lbl);
                    }
                });
            ui.data_mut(|d| d.insert_temp(lfo_shape_id, lfo_shape));
        }

        ui.separator();
        if ui
            .small_button("Fade In")
            .on_hover_text("Create ramp from min to current/unity")
            .clicked()
        {
            session.apply(Command::ApplyAutomationFade {
                track_id: active.target_track_id,
                node_idx: lane_node_idx,
                param_id: lane_param_id.clone(),
                start_beat: 0.0,
                end_beat: fade_end,
                from_value: active.min,
                to_value: active.default_val.clamp(active.min, active.max),
                curve: *state.curve_shape,
            });
        }
        if ui
            .small_button("Fade Out")
            .on_hover_text("Create ramp from current/unity to min")
            .clicked()
        {
            session.apply(Command::ApplyAutomationFade {
                track_id: active.target_track_id,
                node_idx: lane_node_idx,
                param_id: lane_param_id.clone(),
                start_beat: 0.0,
                end_beat: fade_end,
                from_value: active.default_val.clamp(active.min, active.max),
                to_value: active.min,
                curve: *state.curve_shape,
            });
        }
        let has_points = session.project.automation_lanes.iter().any(|l| {
            l.matches_target(active.target_track_id, lane_node_idx, &lane_param_id)
                && !l.events.is_empty()
        });
        if ui
            .add_enabled(has_points, egui::Button::new("Invert").small())
            .on_hover_text("Flip automation curve vertically within min..max")
            .clicked()
        {
            session.apply(Command::InvertAutomationLane {
                track_id: active.target_track_id,
                node_idx: lane_node_idx,
                param_id: lane_param_id.clone(),
                min: active.min,
                max: active.max,
            });
        }
        ui.menu_button("Shapes v", |ui| {
            use crate::command::AutomationShape;
            let seed_id = egui::Id::new("auto_shape_seed");
            let mut seed = ui.data_mut(|d| d.get_temp::<u64>(seed_id)).unwrap_or(1_u64);
            for (shape, label) in [
                (AutomationShape::Sine1Bar, "Sine LFO (1 bar)"),
                (AutomationShape::Sine4Bar, "Sine LFO (4 bars)"),
                (AutomationShape::Triangle1Bar, "Triangle (1 bar)"),
                (AutomationShape::SawRise, "Saw Rise"),
                (AutomationShape::SawDrop, "Saw Drop"),
                (AutomationShape::SquareGate, "Square Gate (1/8)"),
                (AutomationShape::Random16th, "Random Steps (1/16)"),
            ] {
                if ui.button(label).clicked() {
                    seed = seed.wrapping_add(1);
                    ui.data_mut(|d| d.insert_temp(seed_id, seed));
                    session.apply(Command::ApplyAutomationShape {
                        track_id: active.target_track_id,
                        node_idx: lane_node_idx,
                        param_id: lane_param_id.clone(),
                        start_beat: 0.0,
                        end_beat: fade_end,
                        min: active.min,
                        max: active.max,
                        shape,
                        seed,
                    });
                    ui.close_menu();
                }
            }
        });
        let thin_tol_id = egui::Id::new("auto_thin_tol");
        let mut thin_tol = ui
            .data_mut(|d| d.get_temp::<f32>(thin_tol_id))
            .unwrap_or(1e-2_f32);
        let tol_lbl = if thin_tol <= 2e-3 {
            "Fine"
        } else if thin_tol <= 2e-2 {
            "Med"
        } else {
            "Coarse"
        };
        egui::ComboBox::from_id_source("auto_thin_tol_combo")
            .selected_text(tol_lbl)
            .width(60.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut thin_tol, 1e-3_f32, "Fine");
                ui.selectable_value(&mut thin_tol, 1e-2_f32, "Med");
                ui.selectable_value(&mut thin_tol, 5e-2_f32, "Coarse");
            });
        ui.data_mut(|d| d.insert_temp(thin_tol_id, thin_tol));
        if ui
            .small_button("Thin")
            .on_hover_text(
                "Remove redundant collinear linear breakpoints within selected tolerance",
            )
            .clicked()
        {
            session.apply(Command::ThinAutomationLane {
                track_id: active.target_track_id,
                node_idx: lane_node_idx,
                param_id: lane_param_id.clone(),
                tolerance: thin_tol,
            });
        }
        if ui
            .small_button("Clear")
            .on_hover_text("Remove all breakpoints on this lane")
            .clicked()
        {
            session.apply(Command::ClearAutomationLane {
                track_id: active.target_track_id,
                node_idx: lane_node_idx,
                param_id: lane_param_id.clone(),
            });
        }
        ui.label(
            RichText::new("Click: add/drag • Diamond: tension • Right-click: delete")
                .small()
                .color(pal.text_muted),
        );
    });

    let lane_key = (active.target_track_id, lane_node_idx, lane_param_id.clone());
    let sel_id = egui::Id::new("auto_selected_points").with(&lane_key);
    let mut selected_pts: Vec<usize> = ui
        .data_mut(|d| d.get_temp::<Vec<usize>>(sel_id))
        .unwrap_or_default();
    let marquee_id = egui::Id::new("auto_marquee_start");
    let lfo_drag_id = egui::Id::new("auto_lfo_drag_start");
    let tool = ui
        .data_mut(|d| d.get_temp::<AutoTool>(egui::Id::new("auto_tool_mode")))
        .unwrap_or_default();
    let lfo_shape = ui
        .data_mut(|d| d.get_temp::<AutomationShape>(egui::Id::new("auto_lfo_draw_shape")))
        .unwrap_or(AutomationShape::Sine1Bar);

    if !selected_pts.is_empty() {
        let mut transform: Option<(f64, f32, f32, bool)> = None;
        let mut clear_sel = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("Sel: {} pts", selected_pts.len()))
                    .small()
                    .strong()
                    .color(pal.accent),
            );
            if ui.small_button("< -0.25b").clicked() {
                transform = Some((-0.25, 0.0, 1.0, false));
            }
            if ui.small_button("> +0.25b").clicked() {
                transform = Some((0.25, 0.0, 1.0, false));
            }
            if ui.small_button("Scale 0.8x").clicked() {
                transform = Some((0.0, 0.0, 0.8, false));
            }
            if ui.small_button("Scale 1.25x").clicked() {
                transform = Some((0.0, 0.0, 1.25, false));
            }
            let step_v = (active.max - active.min).max(1e-4) * 0.08;
            if ui.small_button("-Val").clicked() {
                transform = Some((0.0, -step_v, 1.0, false));
            }
            if ui.small_button("+Val").clicked() {
                transform = Some((0.0, step_v, 1.0, false));
            }
            if ui.small_button("Del Sel").clicked() {
                transform = Some((0.0, 0.0, 1.0, true));
                clear_sel = true;
            }
            if ui.small_button("Clear Sel").clicked() {
                clear_sel = true;
            }
        });
        if let Some((bd, vd, vs, del)) = transform {
            session.apply(Command::TransformAutomationPoints {
                track_id: active.target_track_id,
                node_idx: lane_node_idx,
                param_id: lane_param_id.clone(),
                indices: selected_pts.clone(),
                beat_delta: bd,
                value_delta: vd,
                value_scale: vs,
                min: active.min,
                max: active.max,
                delete: del,
            });
        }
        if clear_sel {
            selected_pts.clear();
            ui.data_mut(|d| d.insert_temp(sel_id, selected_pts.clone()));
        }
    }

    let sr = session.project.transport.sample_rate;
    let bpm = session.project.transport.bpm;
    let events = session
        .project
        .automation_lanes
        .iter()
        .find(|l| l.matches_target(active.target_track_id, lane_node_idx, &lane_param_id))
        .map(|l| l.events.clone())
        .unwrap_or_default();

    let canvas_h = ui.available_height().clamp(110.0, 260.0);
    let canvas_w = ui.available_width().max(240.0);
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(canvas_w, canvas_h), Sense::click_and_drag());
    let p = ui.painter();
    // Recessed dark OLED envelope canvas
    p.rect_filled(rect, Rounding::same(6.0), Color32::from_rgb(10, 14, 18));
    p.rect_stroke(rect, Rounding::same(6.0), Stroke::new(1.0_f32, pal.border));
    // Horizontal 25% / 50% / 75% reference graticule lines
    for frac in [0.25_f32, 0.5, 0.75] {
        let gy = rect.top() + 8.0 + frac * (rect.height() - 16.0);
        p.line_segment(
            [
                Pos2::new(rect.left() + 2.0, gy),
                Pos2::new(rect.right() - 2.0, gy),
            ],
            Stroke::new(
                0.7_f32,
                Color32::from_rgba_unmultiplied(
                    0x47,
                    0x55,
                    0x69,
                    if (frac - 0.5).abs() < 0.01 { 75 } else { 40 },
                ),
            ),
        );
    }

    let span = (active.max - active.min).max(1e-4);
    let to_screen = |beat: f64, val: f32| -> Pos2 {
        let nx = (beat / total_beats).clamp(0.0, 1.0) as f32;
        let ny = ((val - active.min) / span).clamp(0.0, 1.0);
        Pos2::new(
            rect.left() + 8.0 + nx * (rect.width() - 16.0),
            rect.bottom() - 8.0 - ny * (rect.height() - 16.0),
        )
    };
    let from_screen = |pos: Pos2| -> (f64, f32) {
        let nx = ((pos.x - (rect.left() + 8.0)) / (rect.width() - 16.0).max(1.0)).clamp(0.0, 1.0);
        let ny = ((rect.bottom() - 8.0 - pos.y) / (rect.height() - 16.0).max(1.0)).clamp(0.0, 1.0);
        let beat = ((nx as f64 * total_beats) * 4.0).round() / 4.0;
        let val = active.min + ny * span;
        (beat, val)
    };

    // Bar grid lines
    let bars = (total_beats / 4.0).ceil() as usize;
    for bar in 0..=bars {
        let x = to_screen((bar * 4) as f64, active.min).x;
        p.line_segment(
            [
                Pos2::new(x, rect.top() + 2.0),
                Pos2::new(x, rect.bottom() - 2.0),
            ],
            Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(0x34, 0x3b, 0x49, 0x80),
            ),
        );
        if bar < bars {
            p.text(
                Pos2::new(x + 3.0, rect.top() + 3.0),
                egui::Align2::LEFT_TOP,
                format!("{}", bar + 1),
                egui::FontId::monospace(10.0),
                pal.text_muted,
            );
        }
    }

    // Playhead line
    let ph_x = to_screen(state.current_beat, active.min).x;
    p.line_segment(
        [Pos2::new(ph_x, rect.top()), Pos2::new(ph_x, rect.bottom())],
        Stroke::new(1.5_f32, pal.play_green),
    );

    // Draw automation curve polyline
    if !events.is_empty() {
        let mut pts = Vec::new();
        let first_b = events[0].resolved_beat(sr, bpm);
        if first_b > 0.0 {
            pts.push(to_screen(0.0, events[0].value));
        }
        for i in 0..events.len() {
            let a = &events[i];
            let ab = a.resolved_beat(sr, bpm);
            pts.push(to_screen(ab, a.value));
            if let Some(b) = events.get(i + 1) {
                let bb = b.resolved_beat(sr, bpm);
                let steps = 16usize;
                for s in 1..steps {
                    let t = s as f32 / steps as f32;
                    let beat = ab + (bb - ab) * t as f64;
                    let val = interpolate_automation_segment(a, b, t);
                    pts.push(to_screen(beat, val));
                }
            }
        }
        let last = events.last().unwrap();
        let last_b = last.resolved_beat(sr, bpm);
        if last_b < total_beats {
            pts.push(to_screen(total_beats, last.value));
        }
        // Subtle shaded envelope fill under the curve
        let fill_col = Color32::from_rgba_unmultiplied(
            state.track_color.r(),
            state.track_color.g(),
            state.track_color.b(),
            28,
        );
        let base_y = rect.bottom() - 8.0;
        for w in pts.windows(2) {
            let poly = vec![
                w[0],
                w[1],
                Pos2::new(w[1].x, base_y),
                Pos2::new(w[0].x, base_y),
            ];
            p.add(egui::Shape::convex_polygon(poly, fill_col, Stroke::NONE));
        }
        // Glowing outer halo + crisp foreground curve
        p.add(egui::Shape::line(
            pts.clone(),
            Stroke::new(
                4.5_f32,
                Color32::from_rgba_unmultiplied(
                    state.track_color.r(),
                    state.track_color.g(),
                    state.track_color.b(),
                    55,
                ),
            ),
        ));
        p.add(egui::Shape::line(
            pts,
            Stroke::new(2.0_f32, state.track_color),
        ));

        for (ei, ev) in events.iter().enumerate() {
            let pos = to_screen(ev.resolved_beat(sr, bpm), ev.value);
            let is_sel = selected_pts.contains(&ei);
            p.circle_filled(
                pos,
                if is_sel { 9.5 } else { 8.0 },
                Color32::from_rgba_unmultiplied(
                    if is_sel {
                        pal.accent.r()
                    } else {
                        state.track_color.r()
                    },
                    if is_sel {
                        pal.accent.g()
                    } else {
                        state.track_color.g()
                    },
                    if is_sel {
                        pal.accent.b()
                    } else {
                        state.track_color.b()
                    },
                    if is_sel { 95 } else { 50 },
                ),
            );
            p.circle_filled(
                pos,
                if is_sel { 5.8 } else { 5.2 },
                if is_sel {
                    pal.accent
                } else {
                    state.track_color
                },
            );
            p.circle_stroke(
                pos,
                if is_sel { 5.8 } else { 5.2 },
                Stroke::new(1.5_f32, Color32::from_rgb(10, 14, 18)),
            );
        }

        // Midpoint Bezier / tension diamond handles
        let mut pending_tension: Option<(usize, f32)> = None;
        for ei in 0..events.len().saturating_sub(1) {
            let a = &events[ei];
            let b = &events[ei + 1];
            if matches!(a.curve, AutomationCurve::Hold) {
                continue;
            }
            let ab = a.resolved_beat(sr, bpm);
            let bb = b.resolved_beat(sr, bpm);
            if (bb - ab).abs() < 1e-4 {
                continue;
            }
            let mid_b = 0.5 * (ab + bb);
            let mid_v = interpolate_automation_segment(a, b, 0.5);
            let mp = to_screen(mid_b, mid_v);
            let r = 4.5_f32;
            let diamond = vec![
                Pos2::new(mp.x, mp.y - r),
                Pos2::new(mp.x + r, mp.y),
                Pos2::new(mp.x, mp.y + r),
                Pos2::new(mp.x - r, mp.y),
            ];
            let h_rect = Rect::from_center_size(mp, egui::vec2(14.0, 14.0));
            let h_resp = ui
                .interact(
                    h_rect,
                    egui::Id::new(("auto_tension_handle", active.target_track_id, ei)),
                    Sense::drag(),
                )
                .on_hover_text("Drag vertically to adjust Bezier / curve tension");
            let fill = if h_resp.hovered() || h_resp.dragged() {
                pal.accent
            } else {
                pal.on_accent
            };
            ui.painter().add(egui::Shape::convex_polygon(
                diamond,
                fill,
                Stroke::new(1.2_f32, state.track_color),
            ));
            if h_resp.dragged() {
                let dy = h_resp.drag_delta().y;
                let base_t = if matches!(a.curve, AutomationCurve::Bezier) {
                    if let Some([c1, _]) = a.bezier {
                        let mid_lin = 0.5 * (a.value + b.value);
                        let hs = (b.value - a.value).abs().max(0.1) * 0.65;
                        ((c1 - mid_lin) / hs).clamp(-1.0, 1.0)
                    } else {
                        0.0
                    }
                } else {
                    a.tension.unwrap_or(0.0)
                };
                let next_t = (base_t - dy * 0.018).clamp(-1.0, 1.0);
                pending_tension = Some((ei, next_t));
            }
        }
        if let Some((ei, next_t)) = pending_tension {
            session.apply(Command::SetAutomationPointTension {
                track_id: active.target_track_id,
                node_idx: lane_node_idx,
                param_id: lane_param_id.clone(),
                event_idx: ei,
                tension: next_t,
            });
            return;
        }
    } else {
        let mid = Rect::from_min_max(rect.min, rect.max).center();
        p.text(
            mid,
            egui::Align2::CENTER_CENTER,
            "No automation yet — click to add a point or use Fade In / Fade Out",
            egui::FontId::proportional(12.0),
            pal.text_muted,
        );
    }

    // Visual preview for active marquee box or LFO drag range
    if tool == AutoTool::Select {
        if let (Some(start), Some(cur)) = (
            ui.data_mut(|d| d.get_temp::<Pos2>(marquee_id)),
            ui.input(|i| i.pointer.hover_pos()),
        ) {
            let mrect = Rect::from_two_pos(start, cur).intersect(rect);
            ui.painter().rect_filled(
                mrect,
                Rounding::same(2.0),
                Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 36),
            );
            ui.painter()
                .rect_stroke(mrect, Rounding::same(2.0), Stroke::new(1.0_f32, pal.accent));
        }
    } else if tool == AutoTool::Lfo {
        if let (Some(start_b), Some(cur)) = (
            ui.data_mut(|d| d.get_temp::<f64>(lfo_drag_id)),
            ui.input(|i| i.pointer.hover_pos()),
        ) {
            let cur_b = from_screen(cur).0;
            let x0 = to_screen(start_b.min(cur_b), active.min).x;
            let x1 = to_screen(start_b.max(cur_b), active.min).x;
            let lrect = Rect::from_min_max(
                Pos2::new(x0, rect.top() + 2.0),
                Pos2::new(x1, rect.bottom() - 2.0),
            );
            ui.painter().rect_filled(
                lrect,
                Rounding::same(2.0),
                Color32::from_rgba_unmultiplied(
                    pal.play_green.r(),
                    pal.play_green.g(),
                    pal.play_green.b(),
                    32,
                ),
            );
            ui.painter().rect_stroke(
                lrect,
                Rounding::same(2.0),
                Stroke::new(1.0_f32, pal.play_green),
            );
        }
    }

    // Hover tooltip showing exact musical beat and value at cursor
    if let Some(pos) = resp.hover_pos() {
        let (beat, value) = from_screen(pos);
        let bpb = catalog::beats_per_bar(&session.project.transport.time_signature).max(0.5);
        let bar = (beat / bpb).floor() as i64 + 1;
        let beat_in_bar = (beat % bpb) + 1.0;
        let val_str = format_auto_value(&active.param_id, value);
        let tip = format!("{bar:02}:{beat_in_bar:03.2}  |  {val_str}");
        resp.clone().on_hover_text(tip);
    }

    // Handle right-click delete
    if resp.secondary_clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            if let Some((idx, _)) = events.iter().enumerate().min_by(|(_, a), (_, b)| {
                let da = to_screen(a.resolved_beat(sr, bpm), a.value).distance(pos);
                let db = to_screen(b.resolved_beat(sr, bpm), b.value).distance(pos);
                da.total_cmp(&db)
            }) {
                let ev_pos = to_screen(events[idx].resolved_beat(sr, bpm), events[idx].value);
                if ev_pos.distance(pos) <= 14.0 {
                    session.apply(Command::RemoveAutomationPoint {
                        track_id: active.target_track_id,
                        node_idx: lane_node_idx,
                        param_id: lane_param_id.clone(),
                        event_idx: idx,
                    });
                    selected_pts.retain(|&i| i != idx);
                    ui.data_mut(|d| d.insert_temp(sel_id, selected_pts));
                    return;
                }
            }
        }
    }

    match tool {
        AutoTool::Draw => {
            if resp.clicked() || resp.dragged() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let (beat, value) = from_screen(pos);
                    session.apply(Command::UpsertAutomationPoint {
                        track_id: active.target_track_id,
                        node_idx: lane_node_idx,
                        param_id: lane_param_id,
                        beat,
                        value,
                        curve: *state.curve_shape,
                    });
                }
            }
        }
        AutoTool::Select => {
            if resp.drag_started() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    ui.data_mut(|d| d.insert_temp(marquee_id, pos));
                }
            }
            if resp.drag_stopped() {
                if let (Some(start), Some(end)) = (
                    ui.data_mut(|d| d.get_temp::<Pos2>(marquee_id)),
                    resp.interact_pointer_pos(),
                ) {
                    let mrect = Rect::from_two_pos(start, end);
                    let picked: Vec<usize> = events
                        .iter()
                        .enumerate()
                        .filter(|(_, ev)| {
                            mrect.contains(to_screen(ev.resolved_beat(sr, bpm), ev.value))
                        })
                        .map(|(i, _)| i)
                        .collect();
                    ui.data_mut(|d| {
                        d.insert_temp(sel_id, picked);
                        d.remove::<Pos2>(marquee_id);
                    });
                }
            }
        }
        AutoTool::Lfo => {
            if resp.drag_started() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    ui.data_mut(|d| d.insert_temp(lfo_drag_id, from_screen(pos).0));
                }
            }
            if resp.drag_stopped() {
                if let (Some(sb), Some(end_pos)) = (
                    ui.data_mut(|d| d.get_temp::<f64>(lfo_drag_id)),
                    resp.interact_pointer_pos(),
                ) {
                    let eb = from_screen(end_pos).0;
                    let start_beat = sb.min(eb);
                    let end_beat = sb.max(eb).max(start_beat + 0.5);
                    let seed_id = egui::Id::new("auto_shape_seed");
                    let seed = ui
                        .data_mut(|d| d.get_temp::<u64>(seed_id))
                        .unwrap_or(1_u64)
                        .wrapping_add(1);
                    ui.data_mut(|d| {
                        d.insert_temp(seed_id, seed);
                        d.remove::<f64>(lfo_drag_id);
                    });
                    session.apply(Command::ApplyAutomationShape {
                        track_id: active.target_track_id,
                        node_idx: lane_node_idx,
                        param_id: lane_param_id,
                        start_beat,
                        end_beat,
                        min: active.min,
                        max: active.max,
                        shape: lfo_shape,
                        seed,
                    });
                }
            }
        }
    }
}
