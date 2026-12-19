// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// AGPLv3 License

use crate::app::ViewMode;
use eframe::egui;
use std::collections::HashSet;
use summoner_project::audio_clip::AudioClipConfig;
use summoner_project::clip_editing::{duplicate_audio_clip, slip_audio_clip};
use summoner_project::schema::{
    MarkerConfig, ProjectConfig, SequenceConfig, TrackConfig, TrackerStepConfig,
};

pub(super) fn track_color(track: &TrackConfig) -> egui::Color32 {
    if let Some(rgb) = track.color {
        return egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
    }
    let colors = [
        egui::Color32::from_rgb(26, 140, 255), // Electric Blue
        egui::Color32::from_rgb(255, 107, 43), // Orange
        egui::Color32::from_rgb(46, 204, 113), // Emerald Green
        egui::Color32::from_rgb(155, 89, 182), // Purple
        egui::Color32::from_rgb(241, 196, 15), // Yellow/Amber
        egui::Color32::from_rgb(231, 76, 60),  // Red/Rose
        egui::Color32::from_rgb(52, 152, 219), // Cyan
        egui::Color32::from_rgb(230, 126, 34), // Amber
    ];
    colors[(track.id as usize) % colors.len()]
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum AutomationToolMode {
    Pointer,
    Draw,
    Line,
    Curve,
}

/// Time ruler display mode.
#[derive(PartialEq, Clone, Copy, Debug, Default)]
pub enum RulerTimeFormat {
    #[default]
    BarsBeats,
    MinutesSeconds,
    SMPTE,
}

/// Format beat into Bars:Beats string (e.g. "1.1.00").
pub fn format_bars_beats(beat: f64) -> String {
    let bar = (beat / 4.0).floor() as i64 + 1;
    let rem_beat = (beat % 4.0).floor() as i64 + 1;
    let ticks = ((beat.fract()) * 100.0).round() as i64;
    format!("{}.{}.{:02}", bar, rem_beat, ticks)
}

/// Format beat into Minutes:Seconds:Millis string based on BPM.
pub fn format_minutes_seconds(beat: f64, bpm: f64) -> String {
    let total_secs = beat * (60.0 / bpm.max(1.0));
    let mins = (total_secs / 60.0).floor() as u64;
    let secs = (total_secs % 60.0).floor() as u64;
    let millis = ((total_secs.fract()) * 1000.0).round() as u64;
    format!("{:02}:{:02}.{:03}", mins, secs, millis)
}

/// Format beat into SMPTE timecode string (HH:MM:SS:FF) at 24 fps based on BPM.
pub fn format_smpte(beat: f64, bpm: f64, fps: f64) -> String {
    let total_secs = beat * (60.0 / bpm.max(1.0));
    let hours = (total_secs / 3600.0).floor() as u64;
    let rem_secs = total_secs % 3600.0;
    let mins = (rem_secs / 60.0).floor() as u64;
    let secs = (rem_secs % 60.0).floor() as u64;
    let frames = ((rem_secs.fract()) * fps).floor() as u64;
    format!("{:02}:{:02}:{:02}:{:02}", hours, mins, secs, frames)
}

/// Persistent UI state for Arranger View (stored in egui memory).
#[derive(Clone)]
pub struct ArrangerState {
    pub follow_playhead: bool,
    pub selected_clips: HashSet<(u64, usize)>, // (track_id, sequence_index)
    pub selected_audio_clips: HashSet<String>, // audio clip id
    pub punch_in_active: bool,
    pub global_bpm_nodes: Vec<(f64, f64)>, // (beat, bpm)
    pub time_signature_markers: Vec<(f64, String)>, // (beat, time_sig)
    pub clipboard_clip: Option<SequenceConfig>,
    pub clipboard_audio_clip: Option<summoner_project::audio_clip::AudioClipConfig>,
    pub automation_tool: AutomationToolMode,
    pub snap_automation: bool,
    pub ruler_format: RulerTimeFormat,
    pub default_track_height: f32,
    pub marquee_start: Option<egui::Pos2>,
    pub marquee_current: Option<egui::Pos2>,
}

impl Default for ArrangerState {
    fn default() -> Self {
        Self {
            follow_playhead: false,
            selected_clips: HashSet::new(),
            selected_audio_clips: HashSet::new(),
            punch_in_active: false,
            global_bpm_nodes: vec![(0.0, 120.0), (16.0, 124.0)],
            time_signature_markers: vec![(0.0, "4/4".to_string()), (16.0, "3/4".to_string())],
            clipboard_clip: None,
            clipboard_audio_clip: None,
            automation_tool: AutomationToolMode::Pointer,
            snap_automation: true,
            ruler_format: RulerTimeFormat::BarsBeats,
            default_track_height: 56.0,
            marquee_start: None,
            marquee_current: None,
        }
    }
}

#[allow(clippy::too_many_arguments)]
mod render;
mod render_clips;
pub use render::show_arranger;

/// Helper function to auto-color all tracks from vibrant palette (Step 445).
pub fn auto_color_tracks(tracks: &mut [TrackConfig]) {
    let palette = [
        [26, 140, 255], // Electric Blue
        [255, 107, 43], // Orange
        [46, 204, 113], // Emerald Green
        [155, 89, 182], // Purple
        [241, 196, 15], // Amber
        [231, 76, 60],  // Red
        [52, 152, 219], // Cyan
    ];
    for (i, t) in tracks.iter_mut().enumerate() {
        t.color = Some(palette[i % palette.len()]);
    }
}

/// Helper to normalize active steps in a sequence to max 1.0 velocity (Step 433).
pub fn normalize_clip(seq: &mut SequenceConfig) {
    let max_vel = seq
        .steps
        .iter()
        .filter(|s| s.active)
        .map(|s| s.velocity)
        .fold(0.0f32, f32::max);
    if max_vel > 0.0 {
        let factor = 1.0 / max_vel;
        for s in &mut seq.steps {
            if s.active {
                s.velocity = (s.velocity * factor).clamp(0.0, 1.0);
            }
        }
    }
}

/// Helper to trim leading/trailing inactive steps from sequence (Step 434).
pub fn trim_silence(seq: &mut SequenceConfig) {
    if let Some(first_active) = seq.steps.iter().position(|s| s.active) {
        if let Some(last_active) = seq.steps.iter().rposition(|s| s.active) {
            seq.start_beat += first_active as f64 * seq.step_division;
            seq.steps = seq.steps[first_active..=last_active].to_vec();
        }
    }
}

/// Helper to split a sequence clip at a given beat offset (Step 429).
pub fn split_clip_at(seq: &mut SequenceConfig, split_beat: f64) -> Option<SequenceConfig> {
    if split_beat <= 0.0 {
        return None;
    }
    let step_idx = (split_beat / seq.step_division).round() as usize;
    if step_idx > 0 && step_idx < seq.steps.len() {
        let remaining_steps = seq.steps.split_off(step_idx);
        let mut new_seq = seq.clone();
        new_seq.steps = remaining_steps;
        new_seq.start_beat = seq.start_beat + (step_idx as f64 * seq.step_division);
        new_seq.fade_in = 0.0;
        if let Some(ref name) = seq.clip_name {
            new_seq.clip_name = Some(format!("{} (Part 2)", name));
        }
        Some(new_seq)
    } else {
        None
    }
}

/// Helper to tile clip across loop region (Step 442).
pub fn fill_loop_region(seq: &mut SequenceConfig, loop_start: f64, loop_end: f64) {
    let span = loop_end - loop_start;
    if span <= 0.0 {
        return;
    }
    let clip_dur = seq.steps.len() as f64 * seq.step_division;
    if clip_dur > 0.0 {
        let count = (span / clip_dur).ceil() as usize;
        let mut new_steps = Vec::new();
        for _ in 0..count {
            new_steps.extend(seq.steps.clone());
        }
        seq.steps = new_steps;
        seq.start_beat = loop_start;
    }
}

pub fn show_automation_lane(
    ui: &mut egui::Ui,
    lane: &summoner_sequencer::automation_timeline::AutomationLane,
    pixels_per_beat: f32,
    total_beats: f32,
) {
    ui.horizontal(|ui| {
        ui.allocate_ui(egui::vec2(180.0, 24.0), |ui| {
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                let first_interp = lane.curve.points.first().map(|p| p.interp);
                let shape_icon = match first_interp {
                    Some(summoner_sequencer::automation_timeline::Interpolation::Linear) | None => {
                        "📈"
                    }
                    Some(summoner_sequencer::automation_timeline::Interpolation::Exponential) => {
                        "📈²"
                    }
                    Some(summoner_sequencer::automation_timeline::Interpolation::Logarithmic) => {
                        "📉"
                    }
                    Some(summoner_sequencer::automation_timeline::Interpolation::Step) => "⎍",
                    Some(summoner_sequencer::automation_timeline::Interpolation::Smooth) => "🌊",
                    Some(summoner_sequencer::automation_timeline::Interpolation::Bezier(_, _)) => {
                        "➰"
                    }
                };
                let auto_amber =
                    crate::theme::readable_accent(ui, egui::Color32::from_rgb(217, 159, 6));
                let head = ui.label(
                    egui::RichText::new(format!("{} {}", shape_icon, lane.param_id))
                        .font(egui::FontId::proportional(11.0))
                        .color(auto_amber),
                );

                head.context_menu(|ui| {
                    ui.label(format!("Automation: {}", lane.param_id));
                    ui.separator();
                    ui.label("Tools:");
                    if ui.button("📋 Copy Lane").clicked() {
                        ui.close_menu();
                    }
                    if ui.button("✖ Scale Automation (0.5x)").clicked() {
                        ui.close_menu();
                    }
                    if ui.button("🔄 Invert Curve").clicked() {
                        ui.close_menu();
                    }
                    if ui.button("🌊 Smooth Points").clicked() {
                        ui.close_menu();
                    }
                });
            });
        });

        ui.separator();

        let (lane_resp, painter) = ui.allocate_painter(
            egui::vec2(total_beats * pixels_per_beat, 24.0),
            egui::Sense::hover(),
        );
        let lane_rect = lane_resp.rect;

        let lane_bg = if ui.visuals().dark_mode {
            egui::Color32::from_rgb(14, 14, 18)
        } else {
            egui::Color32::from_rgb(238, 242, 247)
        };
        painter.rect_filled(lane_rect, 1.0, lane_bg);

        let points = &lane.curve.points;
        if !points.is_empty() {
            let stroke = egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(241, 196, 15));
            let mut prev_pos: Option<egui::Pos2> = None;

            for pt in points {
                let x = lane_rect.left() + (pt.beat as f32 * pixels_per_beat);
                let norm_val = pt.value.clamp(0.0, 1.0);
                let y = lane_rect.bottom() - (norm_val * (lane_rect.height() - 4.0) + 2.0);
                let curr_pos = egui::pos2(x, y);

                if let Some(prev) = prev_pos {
                    match pt.interp {
                        summoner_sequencer::automation_timeline::Interpolation::Step => {
                            let step_mid = egui::pos2(curr_pos.x, prev.y);
                            painter.line_segment([prev, step_mid], stroke);
                            painter.line_segment([step_mid, curr_pos], stroke);
                        }
                        _ => {
                            painter.line_segment([prev, curr_pos], stroke);
                        }
                    }
                }
                painter.circle_filled(curr_pos, 2.5, egui::Color32::from_rgb(255, 230, 120));

                // Draw curve shape icon on segment (Step 599)
                let icon = match pt.interp {
                    summoner_sequencer::automation_timeline::Interpolation::Linear => "📈",
                    summoner_sequencer::automation_timeline::Interpolation::Exponential => "📈²",
                    summoner_sequencer::automation_timeline::Interpolation::Logarithmic => "📉",
                    summoner_sequencer::automation_timeline::Interpolation::Step => "⎍",
                    summoner_sequencer::automation_timeline::Interpolation::Smooth => "🌊",
                    summoner_sequencer::automation_timeline::Interpolation::Bezier(_, _) => "➰",
                };
                let label_text = if lane.param_id.eq_ignore_ascii_case("track.scale")
                    || lane.param_id.eq_ignore_ascii_case("track.root_note")
                    || lane.param_id.ends_with(".scale")
                    || lane.param_id.ends_with(".root_note")
                {
                    format!(
                        "{icon} {}",
                        crate::views::automation_lanes::format_automation_value_label(
                            &lane.param_id,
                            pt.value,
                        )
                    )
                } else {
                    icon.to_string()
                };
                painter.text(
                    egui::pos2(curr_pos.x + 3.0, curr_pos.y - 10.0),
                    egui::Align2::LEFT_BOTTOM,
                    label_text,
                    egui::FontId::proportional(9.0),
                    egui::Color32::from_rgb(241, 196, 15),
                );

                prev_pos = Some(curr_pos);
            }
        }
    });
    ui.add_space(2.0);
}

#[cfg(test)]
mod tests;
