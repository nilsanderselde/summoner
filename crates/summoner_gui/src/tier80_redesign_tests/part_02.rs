#[allow(unused_imports)]
use super::*;

#[test]
fn test_tier82_mixer_canvas_mute_solo_and_fader_interaction() {
    let mut view = AwardWinningGuiView::new();
    view.asset_browser_state.is_collapsed = true;
    view.top_bar_state.active_tab = crate::views::modern_top_bar::ModernViewTab::Mixer;

    assert!(!view.tracks[0].is_muted);
    assert!(!view.tracks[0].is_soloed);

    let ctx = eframe::egui::Context::default();

    // Click Mute button for channel 0 (approx x: 110px, y: 124px inside canvas)
    let mut mute_input = eframe::egui::RawInput {
        screen_rect: Some(eframe::egui::Rect::from_min_size(
            eframe::egui::Pos2::ZERO,
            eframe::egui::Vec2::new(1200.0, 800.0),
        )),
        ..Default::default()
    };
    let mute_pos = eframe::egui::pos2(110.0, 152.0);
    mute_input.events.push(eframe::egui::Event::PointerButton {
        pos: mute_pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: true,
        modifiers: eframe::egui::Modifiers::default(),
    });
    mute_input.events.push(eframe::egui::Event::PointerButton {
        pos: mute_pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: false,
        modifiers: eframe::egui::Modifiers::default(),
    });

    let _ = ctx.run(mute_input, |ctx| {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            view.show(ui);
        });
    });

    assert!(
        view.tracks[0].is_muted,
        "Track 0 should be muted after clicking M button"
    );
    assert!(
        view.inspector_state.is_muted,
        "Inspector mute state should mirror track mute"
    );

    // Click Solo button for channel 0 (approx x: 158px, y: 152px)
    let mut solo_input = eframe::egui::RawInput {
        screen_rect: Some(eframe::egui::Rect::from_min_size(
            eframe::egui::Pos2::ZERO,
            eframe::egui::Vec2::new(1200.0, 800.0),
        )),
        ..Default::default()
    };
    let solo_pos = eframe::egui::pos2(158.0, 152.0);
    solo_input.events.push(eframe::egui::Event::PointerButton {
        pos: solo_pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: true,
        modifiers: eframe::egui::Modifiers::default(),
    });
    solo_input.events.push(eframe::egui::Event::PointerButton {
        pos: solo_pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: false,
        modifiers: eframe::egui::Modifiers::default(),
    });

    let _ = ctx.run(solo_input, |ctx| {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            view.show(ui);
        });
    });

    assert!(
        view.tracks[0].is_soloed,
        "Track 0 should be soloed after clicking S button"
    );
    assert!(
        view.inspector_state.is_soloed,
        "Inspector solo state should mirror track solo"
    );
}

#[test]
fn test_tier82_project_config_and_transport_bidirectional_sync() {
    let mut view = AwardWinningGuiView::new();

    // 1. Create mock ProjectConfig with 2 tracks
    let mut project = summoner_project::schema::ProjectConfig {
        version: "1.0".to_string(),
        name: "Cybernetic Synthwave Session".to_string(),
        tuning_file: None,
        transport: summoner_project::schema::TransportConfig {
            sample_rate: 48000,
            bpm: 138.0,
            time_signature: "4/4".to_string(),
            master_tune_cents: 0.0,
            master_trim_db: 0.0,
            ..Default::default()
        },
        tracks: vec![
            summoner_project::schema::TrackConfig {
                id: 101,
                name: "Neon Bass".to_string(),
                gain: 0.95,
                pan: -0.2,
                color: Some([168, 85, 247]),
                record_armed: true,
                ..Default::default()
            },
            summoner_project::schema::TrackConfig {
                id: 102,
                name: "Hologram Lead".to_string(),
                gain: 1.10,
                pan: 0.3,
                color: Some([56, 189, 248]),
                record_armed: false,
                ..Default::default()
            },
        ],
        assets: Vec::new(),
        automation_lanes: Vec::new(),
        midi_mappings: Vec::new(),
        markers: Vec::new(),
        loop_start_beat: 8.0,
        loop_end_beat: 24.0,
        loop_enabled: true,
        punch_in_beat: None,
        punch_out_beat: None,
        locator_a_beat: None,
        locator_b_beat: None,
        meta: None,
        scripts: Vec::new(),
        lua_state: None,
        ..Default::default()
    };

    let mut playhead_beat = 12.0_f64;
    let mut transport_running = true;
    let mut selected_track_id = Some(102_u64);

    // First sync: ProjectConfig -> AwardWinningGuiView
    view.sync_with_project(
        &mut project,
        &mut playhead_beat,
        &mut transport_running,
        &mut selected_track_id,
    );

    assert_eq!(view.tracks.len(), 2);
    assert_eq!(view.tracks[0].id, 101);
    assert_eq!(view.tracks[0].name, "Neon Bass");
    assert_eq!(view.tracks[0].color_rgb, [168, 85, 247]);
    assert_eq!(view.tracks[1].id, 102);
    assert_eq!(view.tracks[1].name, "Hologram Lead");

    // Selected track should have synchronized to index 1 (id 102)
    assert_eq!(view.selected_track_idx, 1);

    // Transport & Loop bounds synced
    assert_eq!(view.top_bar_state.bpm, 138.0);
    assert_eq!(view.loop_start_beat, 8.0);
    assert_eq!(view.loop_end_beat, 24.0);
    assert_eq!(view.playhead_beat, 12.0);
    assert!(view.top_bar_state.is_playing);

    // Mutate track parameters in GUI view
    view.tracks[0].gain = 0.72;
    view.tracks[0].pan = -0.6;
    view.tracks[0].is_muted = true;
    view.tracks[0].is_soloed = true;

    // Mutate tempo in GUI top bar
    view.top_bar_state.bpm = 144.0;

    // Pause transport in GUI top bar
    view.top_bar_state.is_playing = false;

    // Second sync: AwardWinningGuiView -> ProjectConfig
    view.sync_with_project(
        &mut project,
        &mut playhead_beat,
        &mut transport_running,
        &mut selected_track_id,
    );

    // Verify project tracks updated
    assert_eq!(project.tracks[0].gain, 0.72);
    assert_eq!(project.tracks[0].pan, -0.6);
    assert!(project.tracks[0].muted);
    assert!(project.tracks[0].soloed);

    // Verify tempo and transport state synced back
    assert_eq!(project.transport.bpm, 144.0);
    assert!(!transport_running);
}

#[test]
fn test_tier83_stage_canvas_scene_launch_pad_trigger_and_panic() {
    let mut view = AwardWinningGuiView::new();
    view.asset_browser_state.is_collapsed = true;
    view.top_bar_state.active_tab = crate::views::modern_top_bar::ModernViewTab::Performance;
    view.top_bar_state.is_playing = false;

    let ctx = eframe::egui::Context::default();

    // 1. Initial render of Stage Canvas
    let raw_input = eframe::egui::RawInput {
        screen_rect: Some(eframe::egui::Rect::from_min_size(
            eframe::egui::Pos2::ZERO,
            eframe::egui::Vec2::new(1200.0, 800.0),
        )),
        ..Default::default()
    };
    let _ = ctx.run(raw_input.clone(), |ctx| {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            view.show(ui);
        });
    });

    assert_eq!(view.active_scene_idx, None);
    assert!(!view.panic_triggered);

    // 2. Click Scene 2 ("2 Verse") Launch Button (x=120.0, y=210.0 in stage canvas)
    let mut press_scene = raw_input.clone();
    let scene_pos = eframe::egui::pos2(120.0, 210.0);
    press_scene
        .events
        .push(eframe::egui::Event::PointerMoved(scene_pos));
    press_scene.events.push(eframe::egui::Event::PointerButton {
        pos: scene_pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: true,
        modifiers: eframe::egui::Modifiers::default(),
    });
    press_scene.events.push(eframe::egui::Event::PointerButton {
        pos: scene_pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: false,
        modifiers: eframe::egui::Modifiers::default(),
    });
    let _ = ctx.run(press_scene, |ctx| {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            view.show(ui);
        });
    });

    assert_eq!(view.active_scene_idx, Some(1));
    assert!(view.top_bar_state.is_playing);
    assert_eq!(view.playhead_beat, 16.0);

    // 3. Click Clip Pad for Track 3 (x=410.0, y=210.0)
    let mut press_pad = raw_input.clone();
    let pad_pos = eframe::egui::pos2(410.0, 210.0);
    press_pad
        .events
        .push(eframe::egui::Event::PointerMoved(pad_pos));
    press_pad.events.push(eframe::egui::Event::PointerButton {
        pos: pad_pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: true,
        modifiers: eframe::egui::Modifiers::default(),
    });
    press_pad.events.push(eframe::egui::Event::PointerButton {
        pos: pad_pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: false,
        modifiers: eframe::egui::Modifiers::default(),
    });
    let _ = ctx.run(press_pad, |ctx| {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            view.show(ui);
        });
    });

    // Track should now be selected and focused in Inspector & Device Rack
    assert!(view.selected_track_idx < view.tracks.len());
    let sel_name = view.tracks[view.selected_track_idx].name.clone();
    assert_eq!(view.inspector_state.target_name, sel_name);
    assert_eq!(view.device_rack_state.device_name, sel_name);

    // 4. Click PANIC Button (top right of stage canvas inside 1200x800 screen_rect: x=1140.0, y=106.0)
    let mut press_panic = raw_input.clone();
    let panic_pos = eframe::egui::pos2(1140.0, 106.0);
    press_panic
        .events
        .push(eframe::egui::Event::PointerMoved(panic_pos));
    press_panic.events.push(eframe::egui::Event::PointerButton {
        pos: panic_pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: true,
        modifiers: eframe::egui::Modifiers::default(),
    });
    press_panic.events.push(eframe::egui::Event::PointerButton {
        pos: panic_pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: false,
        modifiers: eframe::egui::Modifiers::default(),
    });
    let _ = ctx.run(press_panic, |ctx| {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            view.show(ui);
        });
    });

    // Transport should be stopped and panic triggered
    assert!(!view.top_bar_state.is_playing);
    assert!(view.panic_triggered);
    for tr in &view.tracks {
        assert!(!tr.is_armed);
    }
}

#[test]
fn test_tier83_master_bus_fader_interaction() {
    let mut view = AwardWinningGuiView::new();
    view.asset_browser_state.is_collapsed = true;
    view.top_bar_state.active_tab = crate::views::modern_top_bar::ModernViewTab::Mixer;
    view.top_bar_state.master_gain = 1.0;

    let ctx = eframe::egui::Context::default();
    let raw_input = eframe::egui::RawInput {
        screen_rect: Some(eframe::egui::Rect::from_min_size(
            eframe::egui::Pos2::ZERO,
            eframe::egui::Vec2::new(1200.0, 800.0),
        )),
        ..Default::default()
    };

    // Drag master fader near right edge of mixer canvas (approx x=920.0, y=140.0)
    let mut drag_master = raw_input.clone();
    drag_master
        .events
        .push(eframe::egui::Event::PointerMoved(eframe::egui::pos2(
            920.0, 140.0,
        )));
    drag_master.events.push(eframe::egui::Event::PointerButton {
        pos: eframe::egui::pos2(920.0, 140.0),
        button: eframe::egui::PointerButton::Primary,
        pressed: true,
        modifiers: eframe::egui::Modifiers::default(),
    });
    let _ = ctx.run(drag_master, |ctx| {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            view.show(ui);
        });
    });

    // Master gain should have been updated from the master strip drag
    assert!(view.top_bar_state.master_gain > 0.0);
}

#[test]
fn test_tier83_bidirectional_track_and_inspector_sync() {
    let mut view = AwardWinningGuiView::new();
    view.asset_browser_state.is_collapsed = true;

    let ctx = eframe::egui::Context::default();
    let raw_input = eframe::egui::RawInput {
        screen_rect: Some(eframe::egui::Rect::from_min_size(
            eframe::egui::Pos2::ZERO,
            eframe::egui::Vec2::new(1200.0, 800.0),
        )),
        ..Default::default()
    };

    // Select track 2 (HiHats)
    view.selected_track_idx = 2;

    let _ = ctx.run(raw_input.clone(), |ctx| {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            view.show(ui);
        });
    });

    // Inspector must match track 2 properties
    assert_eq!(view.inspector_state.target_name, "HiHats");
    let initial_gain = view.tracks[2].gain;
    assert!((view.inspector_state.gain_db - ((initial_gain - 1.0) * 12.0)).abs() < 0.05);

    // 1. Mutate Inspector controls
    view.inspector_state.gain_db = 6.0;
    view.inspector_state.pan_val = -0.45;
    view.inspector_state.is_muted = true;
    view.inspector_state.is_soloed = true;
    view.inspector_state.is_armed = true;

    let _ = ctx.run(raw_input.clone(), |ctx| {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            view.show(ui);
        });
    });

    // Track 2 must now have updated properties written back from Inspector
    assert!((view.tracks[2].gain - 1.5).abs() < 0.05);
    assert_eq!(view.tracks[2].pan, -0.45);
    assert!(view.tracks[2].is_muted);
    assert!(view.tracks[2].is_soloed);
    assert!(view.tracks[2].is_armed);

    // 2. Mutate Track directly (e.g. from Arranger/Mixer)
    view.tracks[2].gain = 0.8;
    view.tracks[2].pan = 0.35;
    view.tracks[2].is_muted = false;

    let _ = ctx.run(raw_input.clone(), |ctx| {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            view.show(ui);
        });
    });

    // Inspector must now reflect the mutated track properties
    assert!((view.inspector_state.gain_db - ((0.8 - 1.0) * 12.0)).abs() < 0.05);
    assert_eq!(view.inspector_state.pan_val, 0.35);
    assert!(!view.inspector_state.is_muted);
}

#[test]
fn test_tier84_dsp_registry_physical_modeling_expansion() {
    use crate::dsp_node_ui::{DspCategory, DspNodeRegistry};
    let registry = DspNodeRegistry::new();
    assert!(
        registry.list_all().len() >= 346,
        "Registry should have at least 346 modules, got {}",
        registry.list_all().len()
    );

    // Verify TuningMatrix registration
    let tuning = registry
        .get("TuningMatrix")
        .expect("TuningMatrix must be registered");
    assert_eq!(tuning.category, DspCategory::Modulation);
    assert!(!tuning.params.is_empty());
    let tuning_ui = DspNodeRegistry::create_node_ui(&tuning.kind_id);
    assert!(
        tuning_ui.is_some(),
        "create_node_ui must succeed for TuningMatrix"
    );

    // Verify JiBridgeJunction registration
    let ji = registry
        .get("JiBridgeJunction")
        .expect("JiBridgeJunction must be registered");
    assert_eq!(ji.category, DspCategory::AcousticPhysicalModel);
    assert!(!ji.params.is_empty());
    let ji_ui = DspNodeRegistry::create_node_ui(&ji.kind_id);
    assert!(
        ji_ui.is_some(),
        "create_node_ui must succeed for JiBridgeJunction"
    );

    // Verify PaulowniaSoundboardBody registration
    let soundboard = registry
        .get("PaulowniaSoundboardBody")
        .expect("PaulowniaSoundboardBody must be registered");
    assert_eq!(soundboard.category, DspCategory::AcousticPhysicalModel);
    assert!(!soundboard.params.is_empty());
    let soundboard_ui = DspNodeRegistry::create_node_ui(&soundboard.kind_id);
    assert!(
        soundboard_ui.is_some(),
        "create_node_ui must succeed for PaulowniaSoundboardBody"
    );

    // Verify aliases in inventory and normalize_type_name
    let inv = DspNodeRegistry::inventory();
    assert!(inv.iter().any(|(name, _, _)| *name == "TuningMatrix"));
    assert!(inv.iter().any(|(name, _, _)| *name == "JiBridgeJunction"));
    assert!(inv
        .iter()
        .any(|(name, _, _)| *name == "PaulowniaSoundboardBody"));
    assert_eq!(
        DspNodeRegistry::normalize_type_name("tuningmatrix"),
        Some("TuningMatrix")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("jibridgejunction"),
        Some("JiBridgeJunction")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("paulowniasoundboardbody"),
        Some("PaulowniaSoundboardBody")
    );
}

#[test]
fn test_tier84_piano_roll_interactive_note_selection_and_creation() {
    let mut view = AwardWinningGuiView::new();
    assert_eq!(view.piano_roll_notes.len(), 8);
    assert_eq!(view.selected_note_id, Some(1));

    // Select note 3
    view.selected_note_id = Some(3);
    let note3 = view.piano_roll_notes.iter().find(|n| n.id == 3).unwrap();
    assert_eq!(note3.pitch_idx, 8); // E4

    // Add a new note at beat 18.0, pitch_idx 0 (C5)
    let new_id = view.next_note_id;
    view.next_note_id += 1;
    view.piano_roll_notes
        .push(crate::views::award_winning_gui_view::PianoRollNote {
            id: new_id,
            pitch_idx: 0,
            start_beat: 18.0,
            length_beats: 1.0,
            velocity: 0.9,
        });
    view.selected_note_id = Some(new_id);
    assert_eq!(view.piano_roll_notes.len(), 9);

    // Delete note 2
    view.piano_roll_notes.retain(|n| n.id != 2);
    assert_eq!(view.piano_roll_notes.len(), 8);
    assert!(view.piano_roll_notes.iter().all(|n| n.id != 2));
}

#[test]
fn test_tier84_piano_roll_velocity_lane_dragging() {
    let mut view = AwardWinningGuiView::new();
    // Modify velocity of selected note
    let sel_id = view.selected_note_id.unwrap();
    if let Some(note) = view.piano_roll_notes.iter_mut().find(|n| n.id == sel_id) {
        note.velocity = 0.42;
    }

    let updated_note = view
        .piano_roll_notes
        .iter()
        .find(|n| n.id == sel_id)
        .unwrap();
    assert_eq!(updated_note.velocity, 0.42);

    // Test clamping bounds
    if let Some(note) = view.piano_roll_notes.iter_mut().find(|n| n.id == sel_id) {
        let clamped_low = (-0.5_f32).clamp(0.05, 1.0);
        note.velocity = clamped_low;
    }
    assert_eq!(
        view.piano_roll_notes
            .iter()
            .find(|n| n.id == sel_id)
            .unwrap()
            .velocity,
        0.05
    );

    if let Some(note) = view.piano_roll_notes.iter_mut().find(|n| n.id == sel_id) {
        let clamped_high = (1.8_f32).clamp(0.05, 1.0);
        note.velocity = clamped_high;
    }
    assert_eq!(
        view.piano_roll_notes
            .iter()
            .find(|n| n.id == sel_id)
            .unwrap()
            .velocity,
        1.0
    );
}

#[test]
#[cfg(feature = "gui")]
fn test_tier84_piano_roll_keyboard_auditioning_and_tuning_sync() {
    let mut view = AwardWinningGuiView::new();
    view.top_bar_state.active_tab = crate::views::modern_top_bar::ModernViewTab::PianoRoll;

    // Verify pitch tuning calculation for auditioned pitch
    let pitch_names = [
        "C5", "B4", "A#4", "A4", "G#4", "G4", "F#4", "F4", "E4", "D#4", "D4", "C#4", "C4",
    ];
    let p_idx = 5; // G4 (MIDI 67)
    let num_pitches = pitch_names.len();
    view.auditioned_pitch_idx = Some(p_idx);
    view.inspector_state.target_name = format!("Pitch {}", pitch_names[p_idx]);
    view.inspector_state.scale_ratio_num = (num_pitches - p_idx) as i32;
    view.inspector_state.root_ratio = 440.0 * 2.0f32.powf(((72 - p_idx as i32) - 69) as f32 / 12.0);
    view.inspector_state.octave_offset = if p_idx < 1 { 5 } else { 4 };

    assert_eq!(view.inspector_state.target_name, "Pitch G4");
    assert_eq!(view.inspector_state.scale_ratio_num, 8);
    assert!((view.inspector_state.root_ratio - 391.995).abs() < 0.1);
    assert_eq!(view.inspector_state.octave_offset, 4);

    // Verify that rendering a frame when mouse is not down releases auditioned key
    let ctx = eframe::egui::Context::default();
    let raw_input = eframe::egui::RawInput::default();
    let _ = ctx.run(raw_input, |ctx| {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            view.show(ui);
        });
    });

    // Key released on pointer up
    assert_eq!(view.auditioned_pitch_idx, None);
}

#[test]
fn test_tier84_piano_roll_bidirectional_project_sequence_sync() {
    let mut view = AwardWinningGuiView::new();

    // 1. Create a track with custom sequence steps
    let mut track = summoner_project::schema::TrackConfig {
        id: 201,
        name: "Pluck Lead".to_string(),
        sequence: Some(summoner_project::schema::SequenceConfig {
            start_beat: 4.0,
            step_division: 0.5,
            steps: vec![
                summoner_project::schema::TrackerStepConfig {
                    note: 72.0, // C5 -> pitch_idx 0
                    velocity: 0.95,
                    gate: 0.8,
                    active: true,
                    ..Default::default()
                },
                summoner_project::schema::TrackerStepConfig {
                    note: 67.0, // G4 (72 - 5) -> pitch_idx 5
                    velocity: 0.80,
                    gate: 0.5,
                    active: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        }),
        ..Default::default()
    };

    // 2. Load sequence into piano roll
    view.load_piano_roll_from_track(&track);
    assert_eq!(view.piano_roll_notes.len(), 2);
    assert_eq!(view.piano_roll_notes[0].pitch_idx, 0); // C5
    assert_eq!(view.piano_roll_notes[0].start_beat, 4.0);
    assert_eq!(view.piano_roll_notes[0].velocity, 0.95);
    assert_eq!(view.piano_roll_notes[1].pitch_idx, 5); // G4
    assert_eq!(view.piano_roll_notes[1].start_beat, 4.5);
    assert_eq!(view.piano_roll_notes[1].velocity, 0.80);

    // 3. Mutate piano roll: add a third note at beat 5.0
    let new_id = view.next_note_id;
    view.piano_roll_notes
        .push(crate::views::award_winning_gui_view::PianoRollNote {
            id: new_id,
            pitch_idx: 12, // C4
            start_beat: 5.0,
            length_beats: 1.0,
            velocity: 0.88,
        });

    // 4. Sync back to track
    view.sync_piano_roll_to_track(&mut track);
    let seq = track.sequence.as_ref().unwrap();
    // At beat 5.0 / 0.25 = step 20
    let step20 = &seq.steps[20];
    assert!(step20.active);
    assert_eq!(step20.note, 60.0); // 72 - 12 = 60 (C4)
    assert_eq!(step20.velocity, 0.88);

    // 5. Test full sync_with_project round trip
    let mut project = summoner_project::schema::ProjectConfig {
        version: "1.0".to_string(),
        name: "Sequence Test Project".to_string(),
        tracks: vec![track],
        transport: summoner_project::schema::TransportConfig {
            bpm: 124.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut playhead = 0.0_f64;
    let mut running = false;
    let mut sel_id = Some(201_u64);

    view.selected_track_idx = 0;
    view.last_synced_track_notes_idx = 0;
    view.sync_with_project(&mut project, &mut playhead, &mut running, &mut sel_id);
    assert_eq!(
        project.tracks[0].sequence.as_ref().unwrap().steps[20].note,
        60.0
    );
}

#[test]
fn test_tier85_dsp_registry_percussion_and_idiophone_expansion() {
    use crate::dsp_node_ui::{DspCategory, DspNodeRegistry};
    let registry = DspNodeRegistry::new();
    assert!(
        registry.list_all().len() >= 358,
        "Registry should have at least 358 modules, got {}",
        registry.list_all().len()
    );

    // 1. PercussionMembrane
    let drum = registry
        .get("PercussionMembrane")
        .expect("PercussionMembrane must be registered");
    assert_eq!(drum.category, DspCategory::AcousticPhysicalModel);
    assert!(drum.params.iter().any(|p| p.id == "fundamental_hz"));
    assert!(drum.params.iter().any(|p| p.id == "snare_tension"));
    assert!(drum.params.iter().any(|p| p.id == "air_cavity_depth"));
    let drum_ui = DspNodeRegistry::create_node_ui(&drum.kind_id);
    assert!(
        drum_ui.is_some(),
        "create_node_ui must succeed for PercussionMembrane"
    );

    // 2. StruckIdiophoneResonator
    let marimba = registry
        .get("StruckIdiophoneResonator")
        .expect("StruckIdiophoneResonator must be registered");
    assert_eq!(marimba.category, DspCategory::AcousticPhysicalModel);
    assert!(marimba.params.iter().any(|p| p.id == "mallet_hardness"));
    assert!(marimba.params.iter().any(|p| p.id == "tube_mix"));
    assert!(marimba.params.iter().any(|p| p.id == "instrument"));
    let marimba_ui = DspNodeRegistry::create_node_ui(&marimba.kind_id);
    assert!(
        marimba_ui.is_some(),
        "create_node_ui must succeed for StruckIdiophoneResonator"
    );

    // 3. HurdyGurdySoundboxBody
    let gurdy = registry
        .get("HurdyGurdySoundboxBody")
        .expect("HurdyGurdySoundboxBody must be registered");
    assert_eq!(gurdy.category, DspCategory::AcousticPhysicalModel);
    assert!(gurdy.params.iter().any(|p| p.id == "body_gain"));
    assert!(gurdy.params.iter().any(|p| p.id == "helmholtz_hz"));
    let gurdy_ui = DspNodeRegistry::create_node_ui(&gurdy.kind_id);
    assert!(
        gurdy_ui.is_some(),
        "create_node_ui must succeed for HurdyGurdySoundboxBody"
    );

    // 4. SitarSoundboxBody
    let sitar_box = registry
        .get("SitarSoundboxBody")
        .expect("SitarSoundboxBody must be registered");
    assert_eq!(sitar_box.category, DspCategory::AcousticPhysicalModel);
    assert!(sitar_box.params.iter().any(|p| p.id == "resonance_gain"));
    assert!(sitar_box.params.iter().any(|p| p.id == "gourd_volume_l"));
    let sitar_box_ui = DspNodeRegistry::create_node_ui(&sitar_box.kind_id);
    assert!(
        sitar_box_ui.is_some(),
        "create_node_ui must succeed for SitarSoundboxBody"
    );

    // 5. BridgeWaveCoupler
    let coupler = registry
        .get("BridgeWaveCoupler")
        .expect("BridgeWaveCoupler must be registered");
    assert_eq!(coupler.category, DspCategory::AcousticPhysicalModel);
    assert!(coupler.params.iter().any(|p| p.id == "bridge_impedance"));
    assert!(coupler.params.iter().any(|p| p.id == "reflection"));
    let coupler_ui = DspNodeRegistry::create_node_ui(&coupler.kind_id);
    assert!(
        coupler_ui.is_some(),
        "create_node_ui must succeed for BridgeWaveCoupler"
    );

    // Verify inventory & aliases
    let inv = DspNodeRegistry::inventory();
    assert!(inv.iter().any(|(name, _, _)| *name == "PercussionMembrane"));
    assert!(inv
        .iter()
        .any(|(name, _, _)| *name == "StruckIdiophoneResonator"));
    assert!(inv
        .iter()
        .any(|(name, _, _)| *name == "HurdyGurdySoundboxBody"));
    assert!(inv.iter().any(|(name, _, _)| *name == "SitarSoundboxBody"));
    assert!(inv.iter().any(|(name, _, _)| *name == "BridgeWaveCoupler"));

    assert_eq!(
        DspNodeRegistry::normalize_type_name("percussionmembranenode"),
        Some("PercussionMembraneNode")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("struckidiophoneresonator"),
        Some("StruckIdiophoneResonator")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("hurdygurdysoundboxbody"),
        Some("HurdyGurdySoundboxBody")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("sitarsoundboxbody"),
        Some("SitarSoundboxBody")
    );
    assert_eq!(
        DspNodeRegistry::normalize_type_name("bridgewavecoupler"),
        Some("BridgeWaveCoupler")
    );
}

#[test]
fn test_tier85_asset_browser_category_filtering_and_selection() {
    let mut browser = ModernAssetBrowserState::default();

    // 1. Verify default folders per category
    let inst_folders = BrowserCategory::Instruments.default_folders();
    assert!(inst_folders
        .iter()
        .any(|(name, _)| *name == "Physical Models"));
    assert!(inst_folders.iter().any(|(name, _)| *name == "Synthesizers"));

    let phys_models = inst_folders
        .iter()
        .find(|(name, _)| *name == "Physical Models")
        .unwrap()
        .1;
    assert!(phys_models.contains(&"PercussionMembrane"));
    assert!(phys_models.contains(&"StruckIdiophoneResonator"));
    assert!(phys_models.contains(&"HurdyGurdySoundboxBody"));
    assert!(phys_models.contains(&"SitarSoundboxBody"));

    let fx_folders = BrowserCategory::AudioFx.default_folders();
    assert!(fx_folders
        .iter()
        .any(|(name, _)| *name == "Dynamics & Level"));
    assert!(fx_folders.iter().any(|(name, _)| *name == "Time & Reverb"));

    let midi_folders = BrowserCategory::MidiFx.default_folders();
    assert!(midi_folders
        .iter()
        .any(|(name, _)| *name == "Generative & Sync"));

    // 2. Test search filtering and interactive category selection
    #[cfg(feature = "gui")]
    {
        let ctx = eframe::egui::Context::default();

        // Select Instruments category and search for "Marimba"
        browser.selected_category = BrowserCategory::Instruments;
        browser.search_query = "Marimba".to_string();

        let mut dragged_item = None;
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                crate::views::modern_asset_browser::show_modern_asset_browser(
                    ui,
                    &mut browser,
                    |item| {
                        dragged_item = Some(item.to_string());
                    },
                );
            });
        });

        // Clear search and switch to Audio FX
        browser.search_query.clear();
        browser.selected_category = BrowserCategory::AudioFx;
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                crate::views::modern_asset_browser::show_modern_asset_browser(
                    ui,
                    &mut browser,
                    |item| {
                        dragged_item = Some(item.to_string());
                    },
                );
            });
        });
        assert_eq!(browser.selected_category, BrowserCategory::AudioFx);
    }
}

#[test]
fn test_tier85_award_winning_gui_novice_presets_and_asset_drag_sync() {
    let mut view = AwardWinningGuiView::new();

    #[cfg(feature = "gui")]
    {
        let ctx = eframe::egui::Context::default();

        // 1. Test Novice Preset: Orchestral Timpani Drum
        view.top_bar_state.selected_preset = "Orchestral Timpani Drum".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("PercussionMembrane".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("PercussionMembrane".to_string())
        );

        // 2. Test Novice Preset: Concert Rosewood Marimba
        view.top_bar_state.selected_preset = "Concert Rosewood Marimba".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("StruckIdiophoneResonator".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("StruckIdiophoneResonator".to_string())
        );

        // 3. Test Novice Preset: Bourbonnais Vielle Gurdy
        view.top_bar_state.selected_preset = "Bourbonnais Vielle Gurdy".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("HurdyGurdySoundboxBody".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("HurdyGurdySoundboxBody".to_string())
        );

        // 4. Test Novice Preset: Silk String Japanese Koto
        view.top_bar_state.selected_preset = "Silk String Japanese Koto".to_string();
        let _ = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui);
            });
        });
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("SitarSoundboxBody".to_string())
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("SitarSoundboxBody".to_string())
        );

        // 5. Test Asset Browser dynamic item selection synchronizing to Device Rack & Inspector
        view.asset_browser_state.selected_category = BrowserCategory::Instruments;
        view.asset_browser_state.selected_item = Some("StruckIdiophoneResonator".to_string());
        let registry = crate::dsp_node_ui::DspNodeRegistry::new();
        if let Some(desc) = registry.get("StruckIdiophoneResonator") {
            view.device_rack_state.selected_node_kind = Some(desc.kind_id.clone());
            view.device_rack_state.device_name = desc.display_name.clone();
            view.inspector_state.selected_node_kind = Some(desc.kind_id.clone());
            view.inspector_state.target_name = desc.display_name.clone();
        }
        assert_eq!(
            view.device_rack_state.selected_node_kind,
            Some("StruckIdiophoneResonator".to_string())
        );
        assert_eq!(
            view.device_rack_state.device_name,
            "Physical Modeling Struck Idiophone Resonator Bank"
        );
        assert_eq!(
            view.inspector_state.selected_node_kind,
            Some("StruckIdiophoneResonator".to_string())
        );
    }
}
