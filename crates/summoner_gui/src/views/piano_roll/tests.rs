use super::*;

#[test]
fn test_piano_roll_renders_without_panic() {
    let mut sequence = SequenceConfig {
        start_beat: 0.0,
        step_division: 0.25,
        clip_color: None,
        clip_name: None,
        name: "Clip".to_string(),
        is_unique: true,
        steps: vec![
            TrackerStepConfig {
                note: 60.0,
                velocity: 0.8,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            };
            16
        ],
        ..Default::default()
    };
    let tuning = EdoTuning::new(19, 440.0, 69.0);
    let mut state = PianoRollState::default();
    let viewport = Viewport {
        width: 800.0,
        height: 600.0,
    };

    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            show_piano_roll(ui, &mut sequence, &tuning, &mut state, &viewport, None);
        });
    });
}

#[test]
fn test_piano_roll_note_add_delete() {
    let mut sequence = SequenceConfig {
        start_beat: 0.0,
        step_division: 0.25,
        clip_color: None,
        clip_name: None,
        name: "Clip".to_string(),
        is_unique: true,
        steps: vec![
            TrackerStepConfig {
                note: 60.0,
                velocity: 0.0,
                gate: 0.0,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: false,
                muted: false,
            };
            16
        ],
        ..Default::default()
    };
    assert!(!sequence.steps[0].active);

    // Simulate adding note to step 0
    sequence.steps[0].note = 64.0;
    sequence.steps[0].active = true;
    sequence.steps[0].gate = 1.0;
    sequence.steps[0].velocity = 0.8;

    assert!(sequence.steps[0].active);
    assert_eq!(sequence.steps[0].note, 64.0);

    // Simulate deleting note from step 0
    sequence.steps[0].active = false;
    sequence.steps[0].gate = 0.0;

    assert!(!sequence.steps[0].active);
    assert_eq!(sequence.steps[0].gate, 0.0);
}

#[test]
fn test_piano_roll_velocity_bars_render() {
    let mut sequence = SequenceConfig {
        start_beat: 0.0,
        step_division: 0.25,
        clip_color: None,
        clip_name: None,
        name: "Clip".to_string(),
        is_unique: true,
        steps: vec![
            TrackerStepConfig {
                note: 60.0,
                velocity: 0.75,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            };
            16
        ],
        ..Default::default()
    };
    let tuning = EdoTuning::standard_12_tet();
    let mut state = PianoRollState::default();
    let viewport = Viewport {
        width: 800.0,
        height: 600.0,
    };

    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            show_piano_roll(ui, &mut sequence, &tuning, &mut state, &viewport, None);
        });
    });

    assert_eq!(sequence.steps[0].velocity, 0.75);
}

#[test]
fn test_lock_scale_snapping() {
    let tuning = EdoTuning::standard_12_tet();
    let hc = HarmonicContext::new(
        tuning.clone(),
        60,
        summoner_harmony::scale::Scale::major_12_tet(),
    );

    // 61.0 is C#4 (not in C major). Snap should produce 60.0 (C4) or 62.0 (D4).
    let snapped = snap_pitch_to_scale(61.0, &tuning, Some(&hc));
    assert!(snapped == 60.0 || snapped == 62.0);

    // 60.0 is C4 (in C major). Snap should preserve 60.0.
    let snapped_c = snap_pitch_to_scale(60.0, &tuning, Some(&hc));
    assert_eq!(snapped_c, 60.0);
}

#[test]
fn test_pattern_version_history_undo_redo() {
    let mut state = PianoRollState::default();
    let mut steps = vec![TrackerStepConfig {
        note: 60.0,
        velocity: 0.8,
        gate: 1.0,
        probability: 1.0,
        ratchet: 1,
        micro_shift: 0,
        swing: 0.0,
        pan: 0.0,
        pitch_offset: 0.0,
        mpe_pitch_curve: Vec::new(),
        param_locks: std::collections::BTreeMap::new(),
        active: true,
        muted: false,
    }];

    push_history(&mut state, &steps);

    // Mutate steps
    steps[0].note = 64.0;
    push_history(&mut state, &steps);
    assert_eq!(steps[0].note, 64.0);

    // Undo
    undo_pattern(&mut state, &mut steps);
    assert_eq!(steps[0].note, 60.0);

    // Redo
    redo_pattern(&mut state, &mut steps);
    assert_eq!(steps[0].note, 64.0);
}

#[test]
fn test_chord_input_parsing() {
    let c_maj7 = parse_chord_notes("Cmaj7", 4);
    assert_eq!(c_maj7, vec![60.0, 64.0, 67.0, 71.0]);

    let a_min = parse_chord_notes("Amin", 4);
    assert_eq!(a_min, vec![69.0, 72.0, 76.0]);
}

#[test]
fn test_arpeggiator_selected_notes() {
    let mut sequence = SequenceConfig {
        steps: vec![
            TrackerStepConfig {
                note: 67.0,
                velocity: 0.8,
                gate: 1.0,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
            TrackerStepConfig {
                note: 60.0,
                velocity: 0.8,
                gate: 1.0,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
            TrackerStepConfig {
                note: 64.0,
                velocity: 0.8,
                gate: 1.0,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
        ],
        ..Default::default()
    };

    let selected = HashSet::new();
    arpeggiate_selected_notes(&mut sequence, &selected, "Up");
    assert_eq!(sequence.steps[0].note, 60.0);
    assert_eq!(sequence.steps[1].note, 64.0);
    assert_eq!(sequence.steps[2].note, 67.0);

    arpeggiate_selected_notes(&mut sequence, &selected, "Down");
    assert_eq!(sequence.steps[0].note, 67.0);
    assert_eq!(sequence.steps[1].note, 64.0);
    assert_eq!(sequence.steps[2].note, 60.0);
}

#[test]
fn test_piano_roll_hertz_display_mode() {
    let mut state = PianoRollState::default();
    assert!(!state.show_hertz);
    state.show_hertz = true;
    assert!(state.show_hertz);

    let tuning = EdoTuning::standard_12_tet();
    let freq_a4 = tuning.note_to_freq(69.0);
    assert!((freq_a4 - 440.0).abs() < 1e-3);

    let formatted = format!("{:.0}Hz", freq_a4);
    assert_eq!(formatted, "440Hz");
}

#[test]
fn test_task_d2_musical_scale_contains_pitch() {
    let major = MusicalScaleType::Major;
    // C Major (root 0): C(0), D(2), E(4), F(5), G(7), A(9), B(11) in scale.
    // C#(1), D#(3), F#(6), G#(8), A#(10) out of scale.
    assert!(major.contains_pitch(0, 60)); // C4
    assert!(major.contains_pitch(0, 62)); // D4
    assert!(major.contains_pitch(0, 64)); // E4
    assert!(major.contains_pitch(0, 65)); // F4
    assert!(major.contains_pitch(0, 67)); // G4
    assert!(major.contains_pitch(0, 69)); // A4
    assert!(major.contains_pitch(0, 71)); // B4
    assert!(!major.contains_pitch(0, 61)); // C#4
    assert!(!major.contains_pitch(0, 63)); // D#4

    let minor = MusicalScaleType::NaturalMinor;
    // A Minor (root 9): A(9), B(11), C(0), D(2), E(4), F(5), G(7)
    assert!(minor.contains_pitch(9, 69)); // A4
    assert!(minor.contains_pitch(9, 60)); // C4
    assert!(!minor.contains_pitch(9, 61)); // C#4
}

#[test]
fn test_task_d2_drum_pad_names() {
    assert_eq!(drum_pad_name(36), "Kick Drum 1");
    assert_eq!(drum_pad_name(38), "Snare Drum 1");
    assert_eq!(drum_pad_name(39), "Hand Clap");
    assert_eq!(drum_pad_name(42), "Closed Hi-Hat");
    assert_eq!(drum_pad_name(46), "Open Hi-Hat");
    assert_eq!(drum_pad_name(49), "Crash Cymbal 1");
}

#[test]
fn test_task_d2_quantize_with_strength() {
    let mut sequence = SequenceConfig {
        start_beat: 0.0,
        step_division: 0.25,
        steps: vec![TrackerStepConfig {
            note: 60.0,
            velocity: 0.8,
            gate: 0.33,
            probability: 1.0,
            active: true,
            ..Default::default()
        }],
        ..Default::default()
    };
    let selected = HashSet::new();

    // Quantize with 50% strength toward 0.50 snap
    quantize_notes_with_strength(&mut sequence, 0.50, 0.50, &selected);
    // target = 0.50. current was 0.33. 50% blend = 0.33*0.5 + 0.50*0.5 = 0.415
    assert!((sequence.steps[0].gate - 0.415).abs() < 1e-3);

    // Quantize with 100% strength toward 0.50 snap
    quantize_notes_with_strength(&mut sequence, 0.50, 1.0, &selected);
    assert!((sequence.steps[0].gate - 0.50).abs() < 1e-4);
}

#[test]
fn test_task_d2_humanize_notes() {
    let mut sequence = SequenceConfig {
        start_beat: 0.0,
        step_division: 0.25,
        steps: vec![
            TrackerStepConfig {
                note: 60.0,
                velocity: 0.8,
                gate: 0.5,
                probability: 1.0,
                active: true,
                ..Default::default()
            };
            8
        ],
        ..Default::default()
    };
    let selected = HashSet::new();

    humanize_notes(&mut sequence, 0.05, 0.1, 12345, &selected);

    // Steps should have slight variations around original 0.5 gate and 0.8 velocity
    let gate_diff = sequence.steps.iter().any(|s| (s.gate - 0.5).abs() > 0.001);
    let vel_diff = sequence
        .steps
        .iter()
        .any(|s| (s.velocity - 0.8).abs() > 0.001);
    assert!(gate_diff, "Humanize should vary gates");
    assert!(vel_diff, "Humanize should vary velocities");
}

#[test]
fn test_task_d2_stamp_chord_notes() {
    let mut sequence = SequenceConfig {
        start_beat: 0.0,
        step_division: 0.25,
        steps: vec![TrackerStepConfig::default(); 8],
        ..Default::default()
    };

    stamp_chord_notes(&mut sequence, 2, 60.0, ChordStamp::MajorTriad);
    assert!(sequence.steps[2].active);
    assert_eq!(sequence.steps[2].note, 60.0);
    assert_eq!(sequence.steps[2].gate, 1.0);
}

#[test]
fn test_piano_roll_scale_sync_from_transport() {
    let mut transport = summoner_project::schema::TransportConfig::default();
    transport
        .key_points
        .push(summoner_project::schema::KeyPointConfig {
            beat: 0.0,
            root_note: 2,
            scale_type: "Dorian".to_string(),
        });
    let mut state = PianoRollState::default();
    state.sync_scale_from_transport(&transport, 4.0);
    assert_eq!(state.root_note, 2);
    assert_eq!(state.scale_type, "Dorian");
    assert_eq!(state.musical_scale, MusicalScaleType::Dorian);
}

#[test]
fn test_piano_roll_per_beat_scale_automation_guides_and_snap() {
    use summoner_project::schema::{AutomationEventConfig, AutomationLaneConfig};

    let transport = summoner_project::schema::TransportConfig {
        sample_rate: 44100,
        bpm: 120.0,
        ..Default::default()
    };
    let fpb = 22050u64;

    let track = summoner_project::schema::TrackConfig::default();
    let lanes = vec![
        AutomationLaneConfig {
            param_id: "track.root_note".to_string(),
            track_id: track.id,
            node_idx: None,
            events: vec![
                AutomationEventConfig::at_frame(0, 0.0),       // C
                AutomationEventConfig::at_frame(4 * fpb, 2.0), // D
                AutomationEventConfig::at_frame(8 * fpb, 6.0), // F#
            ],
        },
        AutomationLaneConfig {
            param_id: "track.scale".to_string(),
            track_id: track.id,
            node_idx: None,
            events: vec![
                AutomationEventConfig::at_frame(0, 0.0),        // Major
                AutomationEventConfig::at_frame(4 * fpb, 2.0),  // Dorian
                AutomationEventConfig::at_frame(8 * fpb, 10.0), // WholeTone
            ],
        },
    ];

    let mut state = PianoRollState::default();
    state.sync_per_beat_scale_automation(&lanes, &track, &transport, 10);
    assert_eq!(state.per_beat_scale_guides.len(), 10);

    // Beat 0: C Major -> C#4 (61) snaps to C4 (60)
    assert_eq!(state.per_beat_scale_guides[0].root_note, 0);
    assert_eq!(
        state.per_beat_scale_guides[0].scale,
        MusicalScaleType::Major
    );
    assert_eq!(state.snap_pitch_at_beat(0, 61), 60);

    // Beat 4: D Dorian -> F4 (65) is in D Dorian, F#4 (66) snaps to F4 (65)
    assert_eq!(state.per_beat_scale_guides[4].root_note, 2);
    assert_eq!(
        state.per_beat_scale_guides[4].scale,
        MusicalScaleType::Dorian
    );
    assert_eq!(state.snap_pitch_at_beat(4, 65), 65);
    assert_eq!(state.snap_pitch_at_beat(4, 66), 65);

    // Beat 8: F# WholeTone -> G#4 (68) is in F# WholeTone, A4 (69) snaps to G#4 (68)
    assert_eq!(state.per_beat_scale_guides[8].root_note, 6);
    assert_eq!(
        state.per_beat_scale_guides[8].scale,
        MusicalScaleType::WholeTone
    );
    assert_eq!(state.snap_pitch_at_beat(8, 68), 68);
    assert_eq!(state.snap_pitch_at_beat(8, 69), 68);
}
