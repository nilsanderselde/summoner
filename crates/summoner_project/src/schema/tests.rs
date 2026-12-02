use super::*;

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

