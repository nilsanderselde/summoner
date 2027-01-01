use super::*;
use crate::audio_clip::AudioClipConfig;

#[test]
fn test_track_audio_clips_management() {
    let mut track = TrackConfig::default();
    assert!(track.audio_clips.is_empty());

    let clip1 = AudioClipConfig::new("c1", "Take 1", "asset1", 0.0, 4.0);
    let clip2 = AudioClipConfig::new("c2", "Take 2", "asset2", 4.0, 4.0);

    track.add_audio_clip(clip1);
    track.add_audio_clip(clip2);
    assert_eq!(track.audio_clips.len(), 2);

    let active = track.audio_clips_at_beat(2.0);
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].id, "c1");

    let in_range = track.audio_clips_in_range(2.0, 6.0);
    assert_eq!(in_range.len(), 2);

    let removed = track.remove_audio_clip("c1");
    assert!(removed.is_some());
    assert_eq!(track.audio_clips.len(), 1);
}

#[test]
fn test_project_schema_migration_v1_0_to_v1_1() {
    let legacy_toml = r#"
name = "Legacy Project"
version = "1.0"

[transport]
sample_rate = 48000
bpm = 128.0
time_signature = "4/4"

[[tracks]]
id = 1
name = "Audio 1"
"#;
    let migrated = ProjectConfig::migrate_schema(legacy_toml).expect("Migration should succeed");
    assert_eq!(migrated.version, "1.1.0");
    assert_eq!(migrated.tracks.len(), 1);
    assert!(migrated.tracks[0].audio_clips.is_empty());
    assert!(migrated.tracks[0].arranger_lanes.is_empty());
}

#[test]
fn test_transport_config_to_tempo_map() {
    let mut transport = TransportConfig {
        sample_rate: 48000,
        bpm: 130.0,
        time_signature: "7/8".to_string(),
        ..Default::default()
    };
    transport.tempo_points.push(TempoPointConfig {
        beat: 16.0,
        bpm: 150.0,
        curve: "Jump".to_string(),
        target_bpm: None,
        ramp_length_beats: 0.0,
    });
    transport.meter_points.push(MeterPointConfig {
        beat: 16.0,
        numerator: 4,
        denominator: 4,
    });

    let map = transport.to_tempo_map();
    assert_eq!(map.sample_rate, 48000);
    assert_eq!(map.tempo_at_beat(0.0), 130.0);
    assert_eq!(map.meter_at_beat(0.0), (7, 8));
    assert_eq!(map.tempo_at_beat(16.0), 150.0);
    assert_eq!(map.meter_at_beat(16.0), (4, 4));
}

#[test]
fn test_key_and_chord_track_resolution() {
    let mut transport = TransportConfig::default();
    assert_eq!(transport.active_key_at_beat(0.0), (0, "Major"));
    assert_eq!(transport.active_chord_offset_at_beat(2.0), 0);

    transport.key_points.push(KeyPointConfig {
        beat: 0.0,
        root_note: 0, // C
        scale_type: "Major".to_string(),
    });
    transport.key_points.push(KeyPointConfig {
        beat: 8.0,
        root_note: 9, // A
        scale_type: "Minor".to_string(),
    });
    transport.chord_track.push(ChordEventConfig {
        beat: 4.0,
        duration_beats: 4.0,
        root_note: 5, // F (+5 from C)
        quality: "Maj".to_string(),
        bass_note: None,
    });
    transport.chord_track.push(ChordEventConfig {
        beat: 8.0,
        duration_beats: 4.0,
        root_note: 4, // E (-5 from A)
        quality: "min".to_string(),
        bass_note: None,
    });

    assert_eq!(transport.active_key_at_beat(4.0), (0, "Major"));
    assert_eq!(transport.active_chord_offset_at_beat(5.0), 5);
    assert_eq!(transport.active_key_at_beat(9.0), (9, "Minor"));
    assert_eq!(transport.active_chord_offset_at_beat(9.0), -5);
    assert_eq!(transport.active_chord_offset_at_beat(12.0), 0);
}

#[test]
fn test_automation_mode_record_and_thin() {
    let mut project = ProjectConfig::default();
    project.tracks.push(TrackConfig {
        id: 1,
        automation_mode: AutomationMode::Read,
        ..Default::default()
    });

    assert!(!project.record_automation_point(1, "track.gain", 0, 0.5));
    project.tracks[0].automation_mode = AutomationMode::Write;
    assert!(project.record_automation_point(1, "track.gain", 0, 0.0));
    assert!(project.record_automation_point(1, "track.gain", 100, 0.5));
    assert!(project.record_automation_point(1, "track.gain", 200, 1.0));
    assert!(project.record_automation_point(1, "track.gain", 300, 1.0));
    assert!(project.record_automation_point(1, "track.gain", 400, 0.2));

    project.tracks[0].automation_mode = AutomationMode::Trim;
    assert!(project.record_automation_point(1, "track.gain", 300, -0.25));
    let lane = &project.automation_lanes[0];
    let pt_300 = lane.events.iter().find(|e| e.frame == 300).unwrap();
    assert!((pt_300.value - 0.75).abs() < 1e-6);

    // Linear point at frame 100 (exact 0.5 on 0->200 segment) should be thinned cleanly
    project.tracks[0].automation_mode = AutomationMode::Write;
    assert!(project.record_automation_point(1, "track.gain", 300, 1.0));
    let removed = project.thin_automation_lane(1, "track.gain", 0.01);
    assert_eq!(removed, 1);
    assert_eq!(project.automation_lanes[0].events.len(), 4);
}

#[test]
fn test_bus_return_folder_sidechain_and_filter_helpers() {
    let mut project = ProjectConfig::default();
    project.tracks.push(TrackConfig {
        id: 1,
        name: "Kick".to_string(),
        comments: "Punchy 909".to_string(),
        ..Default::default()
    });
    project.tracks.push(TrackConfig {
        id: 2,
        name: "Bass".to_string(),
        ..Default::default()
    });

    let bus_id = project.create_bus_track("Drum Bus");
    let ret_id = project.create_return_track("Reverb");
    let folder_id = project.create_folder_stack("Low End", &[1, 2]);
    let vca_id = project.create_vca_track("All Drums", &[1]);

    assert!(
        project
            .tracks
            .iter()
            .find(|t| t.id == bus_id)
            .unwrap()
            .is_bus_track
    );
    assert!(
        project
            .tracks
            .iter()
            .find(|t| t.id == ret_id)
            .unwrap()
            .is_return_track
    );
    assert!(
        project
            .tracks
            .iter()
            .find(|t| t.id == vca_id)
            .unwrap()
            .is_vca
    );
    assert_eq!(
        project
            .tracks
            .iter()
            .find(|t| t.id == 1)
            .unwrap()
            .parent_folder_id,
        Some(folder_id)
    );

    assert!(project.add_track_send(1, ret_id, 0.4, true));
    assert!(!project.add_track_send(999, ret_id, 0.4, false));

    project.upsert_sidechain_route(SidechainRouteConfig {
        source_track_id: 1,
        dest_track_id: 2,
        threshold_db: -24.0,
        ..Default::default()
    });
    assert_eq!(project.sidechain_routes.len(), 1);
    project.upsert_sidechain_route(SidechainRouteConfig {
        source_track_id: 1,
        dest_track_id: 2,
        threshold_db: -12.0,
        ..Default::default()
    });
    assert_eq!(project.sidechain_routes.len(), 1);
    assert_eq!(project.sidechain_routes[0].threshold_db, -12.0);

    // Collapse folder and verify filter_tracks hides children on empty query
    project
        .tracks
        .iter_mut()
        .find(|t| t.id == folder_id)
        .unwrap()
        .collapsed = true;
    let visible = project.filter_tracks("");
    assert!(!visible.contains(&1));
    assert!(!visible.contains(&2));
    assert!(visible.contains(&folder_id));

    // Searching by comment finds Track 1 even when collapsed
    assert_eq!(project.filter_tracks("909"), vec![1]);
}

#[test]
fn test_automation_toml_roundtrip_node_idx_beats_and_curves() {
    let raw_toml = r#"
version = "1.1.0"
name = "Automation Curves Test"

[transport]
sample_rate = 48000
bpm = 120.0
time_signature = "4/4"

[[automation_lanes]]
track_id = 1
param_id = "track.gain"
events = [
  { frame = 0, value = 0.0 },
  { frame = 48000, value = 1.0 },
]

[[automation_lanes]]
track_id = 1
node_idx = 1
param_id = "cutoff"
events = [
  { beat = 0.0, value = 200.0, curve = "exponential" },
  { beat = 2.0, value = 800.0, curve = "bezier", bezier = [1200.0, 400.0] },
  { beat = 4.0, value = 600.0, curve = "hold" },
  { beat = 6.0, value = 1600.0, curve = "smooth" },
  { beat = 8.0, value = 400.0, curve = "logarithmic", tension = 0.5 },
]

[[automation_lanes]]
track_id = 1
param_id = "node.2.cutoff"
events = [
  { beat = 0.0, value = 4000.0, curve = "step" },
  { beat = 4.0, value = 500.0 },
]
"#;

    let proj: ProjectConfig = toml::from_str(raw_toml).expect("parse automation TOML");
    assert_eq!(proj.automation_lanes.len(), 3);

    // Lane 0: legacy frame-based linear
    assert_eq!(
        proj.automation_lanes[0].resolved_target(),
        (None, "track.gain")
    );
    assert_eq!(proj.automation_lanes[0].events[1].frame, 48000);
    assert_eq!(proj.automation_lanes[0].events[1].beat, None);
    assert_eq!(
        proj.automation_lanes[0].events[1].curve,
        AutomationCurve::Linear
    );

    // Lane 1: explicit node_idx = Some(1) + beats + all curves
    let lane1 = &proj.automation_lanes[1];
    assert_eq!(lane1.resolved_target(), (Some(1), "cutoff"));
    assert_eq!(lane1.events[0].beat, Some(0.0));
    assert_eq!(lane1.events[0].curve, AutomationCurve::Exponential);
    assert_eq!(lane1.events[1].curve, AutomationCurve::Bezier);
    assert_eq!(lane1.events[1].bezier, Some([1200.0, 400.0]));
    assert_eq!(lane1.events[2].curve, AutomationCurve::Hold);
    assert_eq!(lane1.events[3].curve, AutomationCurve::Smooth);
    assert_eq!(lane1.events[4].curve, AutomationCurve::Logarithmic);
    assert_eq!(lane1.events[4].tension, Some(0.5));

    // Beat resolution at 48 kHz, 120 BPM => 24,000 frames/beat
    assert_eq!(lane1.events[1].resolved_frame(48000, 120.0), 48_000);
    // Exponential midpoint (beat 1.0 = frame 24,000) between 200 and 800 Hz => 400 Hz (geometric mean)
    let exp_mid = evaluate_automation_lane_at_frame_with_transport(lane1, 24_000, 48000, 120.0)
        .expect("exp mid");
    assert!((exp_mid - 400.0).abs() < 1e-3, "got {exp_mid}");

    // Bezier midpoint (beat 3.0 = frame 72,000) between 800 and 600 with c1=1200, c2=400:
    // 0.125*800 + 0.375*1200 + 0.375*400 + 0.125*600 = 100 + 450 + 150 + 75 = 775.0
    let bez_mid = evaluate_automation_lane_at_frame_with_transport(lane1, 72_000, 48000, 120.0)
        .expect("bezier mid");
    assert!((bez_mid - 775.0).abs() < 1e-3, "got {bez_mid}");

    // Hold segment (beat 5.0 = frame 120,000) between beat 4 (600) and beat 6 (1600) stays at 600
    let hold_mid = evaluate_automation_lane_at_frame_with_transport(lane1, 120_000, 48000, 120.0)
        .expect("hold mid");
    assert!((hold_mid - 600.0).abs() < 1e-3, "got {hold_mid}");

    // Smoothstep midpoint (beat 7.0 = frame 168,000) between 1600 and 400 => 1000.0
    let smooth_mid = evaluate_automation_lane_at_frame_with_transport(lane1, 168_000, 48000, 120.0)
        .expect("smooth mid");
    assert!((smooth_mid - 1000.0).abs() < 1e-3, "got {smooth_mid}");

    // Lane 2: "node.2.cutoff" prefix + "step" alias for Hold
    let lane2 = &proj.automation_lanes[2];
    assert_eq!(lane2.resolved_target(), (Some(2), "cutoff"));
    assert_eq!(lane2.events[0].curve, AutomationCurve::Hold);

    // Serialize back to TOML and parse again -> exact equality!
    let serialized = toml::to_string_pretty(&proj).expect("serialize project TOML");
    let reparsed: ProjectConfig = toml::from_str(&serialized).expect("reparse project TOML");
    assert_eq!(reparsed.automation_lanes, proj.automation_lanes);
}

#[test]
fn test_thin_automation_lane_preserves_nonlinear_curves() {
    let mut project = ProjectConfig::default();
    project.automation_lanes.push(AutomationLaneConfig {
        track_id: 1,
        node_idx: Some(1),
        param_id: "cutoff".to_string(),
        events: vec![
            AutomationEventConfig::at_frame(0, 200.0).with_curve(AutomationCurve::Exponential),
            AutomationEventConfig::at_frame(100, 500.0).with_curve(AutomationCurve::Hold),
            AutomationEventConfig::at_frame(200, 800.0),
        ],
    });
    // Even though (100, 500) is collinear linearly between (0, 200) and (200, 800),
    // its curve shapes are non-linear so thinning must preserve it.
    let removed = project.thin_automation_lane(1, "node.1.cutoff", 0.01);
    assert_eq!(removed, 0);
    assert_eq!(project.automation_lanes[0].events.len(), 3);
}
