// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Track automation lane presets, named scale/root step labels, and per-beat evaluation
//! synchronized with `summoner_engine::graph::schedule` (`U3.1`, `U3.2`).

use summoner_project::schema::{
    evaluate_automation_lane_at_frame_with_transport, AutomationEventConfig, AutomationLaneConfig,
    AutomationMode, ProjectConfig, TrackConfig, TransportConfig,
};

pub const TRACK_SCALE_AUTOMATION_PARAM: &str = "track.scale";
pub const TRACK_ROOT_NOTE_AUTOMATION_PARAM: &str = "track.root_note";

pub const AUTOMATION_SCALE_STEP_LABELS: [&str; 12] = [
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

pub const AUTOMATION_ROOT_NOTE_LABELS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// Map an automated `"track.scale"` numeric step (`0..=11`) to its named scale label.
pub fn scale_step_label_for_value(val: f32) -> &'static str {
    let idx = val.round() as i32;
    if (0..12).contains(&idx) {
        AUTOMATION_SCALE_STEP_LABELS[idx as usize]
    } else {
        "Chromatic"
    }
}

/// Map an automated `"track.root_note"` numeric step (`0..=11`) to its pitch-class name.
pub fn root_note_label_for_value(val: f32) -> &'static str {
    let idx = (val.round() as i32).rem_euclid(12) as usize;
    AUTOMATION_ROOT_NOTE_LABELS[idx]
}

/// Format an automation lane value for display in timeline tooltips and curve editors.
pub fn format_automation_value_label(param_id: &str, value: f32) -> String {
    let lower = param_id.to_ascii_lowercase();
    if lower == TRACK_SCALE_AUTOMATION_PARAM || lower.ends_with(".scale") {
        scale_step_label_for_value(value).to_string()
    } else if lower == TRACK_ROOT_NOTE_AUTOMATION_PARAM || lower.ends_with(".root_note") {
        root_note_label_for_value(value).to_string()
    } else {
        format!("{:.1}%", value * 100.0)
    }
}

/// Canonical preset lanes offered in the timeline track automation lane dropdown.
pub fn track_automation_lane_presets() -> &'static [(&'static str, &'static str)] {
    &[
        ("track.gain", "Track Gain"),
        ("track.pan", "Track Pan"),
        ("track.send", "Track Send"),
        (TRACK_SCALE_AUTOMATION_PARAM, "Track Scale (Harmonic)"),
        (TRACK_ROOT_NOTE_AUTOMATION_PARAM, "Track Root Note"),
    ]
}

/// Ensure an `AutomationLaneConfig` exists for `(track_id, param_id)` without creating duplicates.
pub fn ensure_track_automation_lane<'a>(
    project: &'a mut ProjectConfig,
    track_id: u64,
    param_id: &str,
) -> &'a mut AutomationLaneConfig {
    let (parsed_node, clean_param) = AutomationLaneConfig::parse_node_param_prefix(param_id);
    ensure_node_automation_lane(project, track_id, parsed_node, clean_param)
}

/// Ensure an `AutomationLaneConfig` exists for `(track_id, node_idx, param_id)` without duplicates.
pub fn ensure_node_automation_lane<'a>(
    project: &'a mut ProjectConfig,
    track_id: u64,
    node_idx: Option<usize>,
    param_id: &str,
) -> &'a mut AutomationLaneConfig {
    let (parsed_node, clean_param) = AutomationLaneConfig::parse_node_param_prefix(param_id);
    let effective_node = node_idx.or(parsed_node);
    if let Some(pos) = project
        .automation_lanes
        .iter()
        .position(|l| l.matches_target(track_id, effective_node, clean_param))
    {
        return &mut project.automation_lanes[pos];
    }

    let default_val = if clean_param.eq_ignore_ascii_case("track.gain") {
        1.0
    } else if clean_param.eq_ignore_ascii_case("track.pan") {
        0.5
    } else {
        0.0
    };
    project.automation_lanes.push(AutomationLaneConfig {
        param_id: clean_param.to_string(),
        track_id,
        node_idx: effective_node,
        events: vec![AutomationEventConfig::at_beat(0.0, default_val)],
    });
    let idx = project.automation_lanes.len() - 1;
    &mut project.automation_lanes[idx]
}

/// Evaluate active `(root_note, scale_name, has_track_scale_automation)` at `beat`, matching
/// `summoner_engine::graph::schedule::build_schedule_with_transport`.
pub fn evaluate_track_scale_at_beat(
    lanes: &[AutomationLaneConfig],
    track: &TrackConfig,
    transport: &TransportConfig,
    beat: f64,
) -> (u8, String, bool) {
    let frames_per_beat = transport.sample_rate as f64 * 60.0 / transport.bpm.max(1.0);
    let frame = (beat.max(0.0) * frames_per_beat).round() as u64;

    let (mut root_note, mut scale_name) = if !transport.key_points.is_empty() {
        let (r, s) = transport.active_key_at_beat(beat);
        (r % 12, s.to_string())
    } else {
        (track.root_note % 12, track.scale_type.clone())
    };

    if track.automation_mode == AutomationMode::Off {
        return (root_note, scale_name, false);
    }

    let mut has_scale_auto = false;
    for lane in lanes.iter().filter(|l| l.track_id == track.id) {
        let (target_node, clean_param) = lane.resolved_target();
        if target_node.is_some() || lane.events.is_empty() {
            continue;
        }
        if clean_param.eq_ignore_ascii_case(TRACK_ROOT_NOTE_AUTOMATION_PARAM) {
            if let Some(val) = evaluate_automation_lane_at_frame_with_transport(
                lane,
                frame,
                transport.sample_rate,
                transport.bpm,
            ) {
                root_note = (val.round() as i32).rem_euclid(12) as u8;
                has_scale_auto = true;
            }
        } else if clean_param.eq_ignore_ascii_case(TRACK_SCALE_AUTOMATION_PARAM) {
            if let Some(val) = evaluate_automation_lane_at_frame_with_transport(
                lane,
                frame,
                transport.sample_rate,
                transport.bpm,
            ) {
                scale_name = scale_step_label_for_value(val).to_string();
                has_scale_auto = true;
            }
        }
    }

    (root_note, scale_name, has_scale_auto)
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_project::create_default_project;

    #[test]
    fn test_scale_and_root_step_labels_cover_all_12_values() {
        for i in 0..12 {
            assert_eq!(
                scale_step_label_for_value(i as f32),
                AUTOMATION_SCALE_STEP_LABELS[i]
            );
            assert_eq!(
                root_note_label_for_value(i as f32),
                AUTOMATION_ROOT_NOTE_LABELS[i]
            );
        }
        assert_eq!(scale_step_label_for_value(99.0), "Chromatic");
        assert_eq!(format_automation_value_label("track.scale", 2.0), "Dorian");
        assert_eq!(format_automation_value_label("track.root_note", 7.0), "G");
    }

    #[test]
    fn test_ensure_track_automation_lane_no_duplicates_and_eval() {
        let mut project = create_default_project("Scale Auto Lane Test");
        let track_id = project.tracks[0].id;
        assert!(track_automation_lane_presets()
            .iter()
            .any(|(id, _)| *id == TRACK_SCALE_AUTOMATION_PARAM));
        assert!(track_automation_lane_presets()
            .iter()
            .any(|(id, _)| *id == TRACK_ROOT_NOTE_AUTOMATION_PARAM));

        ensure_track_automation_lane(&mut project, track_id, TRACK_SCALE_AUTOMATION_PARAM);
        ensure_track_automation_lane(&mut project, track_id, TRACK_SCALE_AUTOMATION_PARAM);
        ensure_track_automation_lane(&mut project, track_id, TRACK_ROOT_NOTE_AUTOMATION_PARAM);
        assert_eq!(
            project
                .automation_lanes
                .iter()
                .filter(|l| l.param_id == TRACK_SCALE_AUTOMATION_PARAM)
                .count(),
            1
        );

        // Set beat 0 -> C Major (0, 0), beat 4 -> D Dorian (2, 2)
        project.transport.sample_rate = 44100;
        project.transport.bpm = 120.0;
        let frames_per_beat = 22050u64;
        if let Some(scale_lane) = project
            .automation_lanes
            .iter_mut()
            .find(|l| l.param_id == TRACK_SCALE_AUTOMATION_PARAM)
        {
            scale_lane.events = vec![
                AutomationEventConfig::at_frame(0, 0.0),
                AutomationEventConfig::at_frame(4 * frames_per_beat, 2.0),
            ];
        }
        if let Some(root_lane) = project
            .automation_lanes
            .iter_mut()
            .find(|l| l.param_id == TRACK_ROOT_NOTE_AUTOMATION_PARAM)
        {
            root_lane.events = vec![
                AutomationEventConfig::at_frame(0, 0.0),
                AutomationEventConfig::at_frame(4 * frames_per_beat, 2.0),
            ];
        }

        let (r0, s0, a0) = evaluate_track_scale_at_beat(
            &project.automation_lanes,
            &project.tracks[0],
            &project.transport,
            0.0,
        );
        assert!(a0);
        assert_eq!((r0, s0.as_str()), (0, "Major"));

        let (r4, s4, a4) = evaluate_track_scale_at_beat(
            &project.automation_lanes,
            &project.tracks[0],
            &project.transport,
            4.0,
        );
        assert!(a4);
        assert_eq!((r4, s4.as_str()), (2, "Dorian"));
    }

    #[test]
    fn test_node_automation_lanes_and_bezier_editor_toml_roundtrip() {
        use crate::views::bezier_automation_editor::{
            AutomationCurveType, BezierAutomationEditorView,
        };
        use summoner_project::schema::AutomationCurve;

        let mut project = create_default_project("Node Lanes + Bezier Roundtrip");
        let track_id = project.tracks[0].id;
        ensure_node_automation_lane(&mut project, track_id, Some(1), "cutoff");
        ensure_node_automation_lane(&mut project, track_id, Some(2), "cutoff");
        ensure_track_automation_lane(&mut project, track_id, "node.1.cutoff");
        assert_eq!(project.automation_lanes.len(), 2);

        // Beat-stamped Hold scale lane stays Major through beat 3.5, snaps to Dorian at beat 4.0
        let scale_lane =
            ensure_track_automation_lane(&mut project, track_id, TRACK_SCALE_AUTOMATION_PARAM);
        scale_lane.events = vec![
            AutomationEventConfig::at_beat(0.0, 0.0).with_curve(AutomationCurve::Hold),
            AutomationEventConfig::at_beat(4.0, 2.0),
        ];
        let (_, s_mid, _) = evaluate_track_scale_at_beat(
            &project.automation_lanes,
            &project.tracks[0],
            &project.transport,
            3.5,
        );
        assert_eq!(s_mid, "Major");

        // BezierAutomationEditorView -> AutomationLaneConfig -> TOML -> load_from_lane_config
        let editor = BezierAutomationEditorView::default();
        let lane_cfg = editor.to_lane_config(track_id, Some(1), "cutoff", &project.transport);
        assert_eq!(lane_cfg.node_idx, Some(1));
        assert_eq!(lane_cfg.events.len(), editor.nodes.len());

        let toml_str = toml::to_string_pretty(&lane_cfg).expect("serialize lane");
        let parsed: AutomationLaneConfig = toml::from_str(&toml_str).expect("parse lane");
        let mut restored = BezierAutomationEditorView::default();
        restored.load_from_lane_config(&parsed, &project.transport);
        assert_eq!(restored.nodes.len(), editor.nodes.len());
        assert_eq!(
            restored.nodes[0].curve,
            AutomationCurveType::Exponential { tension: 0.5 }
        );
        assert_eq!(
            restored.nodes[1].curve,
            AutomationCurveType::Bezier {
                handle_out_y: 0.95,
                handle_in_y: 0.65,
            }
        );
        assert_eq!(restored.nodes[4].curve, AutomationCurveType::Hold);
    }
}
