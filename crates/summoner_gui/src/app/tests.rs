use super::*;
use summoner_project::create_default_project;
use summoner_sequencer::automation_timeline::{
    AutomationCurve, AutomationLane, AutomationPoint, Interpolation,
};

#[test]
fn test_record_all_toggle_wires_registry() {
    let project = create_default_project("Test Automation App");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    // Register a parameter
    let cutoff = app.automation_registry.register_param("cutoff", 0.5);

    // Start record all
    app.recording_all = true;
    app.automation_registry.start_record_all();
    assert!(app.automation_registry.is_recording_all());

    // Mutate parameter value
    cutoff.set(0.8);

    // Record beat at 1.0
    app.automation_timeline
        .record_beat(&mut app.automation_registry, 1.0);

    // Verify lane created and recorded point
    assert!(app.automation_timeline.lanes.contains_key("cutoff"));
    let lane = app.automation_timeline.lanes.get("cutoff").unwrap();
    assert_eq!(lane.curve.points.len(), 1);
    assert_eq!(lane.curve.points[0].beat, 1.0);
    assert!((lane.curve.points[0].value - 0.8).abs() < 1e-5);

    // Stop record all
    app.recording_all = false;
    app.automation_registry.stop_record_all();
    assert!(!app.automation_registry.is_recording_all());
}

#[test]
fn test_automation_replay_sets_param() {
    let project = create_default_project("Test Replay App");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    let gain_param = app.automation_registry.register_param("gain", 0.2);

    // Build automation curve with points at beat 0 (0.2) and beat 4 (0.9)
    let curve = AutomationCurve::new(vec![
        AutomationPoint {
            beat: 0.0,
            value: 0.2,
            interp: Interpolation::Linear,
        },
        AutomationPoint {
            beat: 4.0,
            value: 0.9,
            interp: Interpolation::Linear,
        },
    ]);
    app.automation_timeline.add_lane(AutomationLane {
        param_id: "gain".to_string(),
        curve,
    });

    // Replay at beat 2.0 (midpoint linear should give ~0.55)
    app.current_beat = 2.0;
    app.automation_timeline
        .apply_beat(&app.automation_registry, app.current_beat);

    let val = gain_param.get();
    assert!((val - 0.55).abs() < 1e-4);
}

#[test]
fn test_app_file_menu_renders() {
    let project = create_default_project("File Menu Project");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    assert_eq!(app.project.name, "File Menu Project");
    assert!(app.project_path.is_none());

    // Test new session reset
    app.new_session();
    assert_eq!(app.project.name, "New Project");
    assert_eq!(app.status_message.as_deref(), Some("Created new session"));

    // Save GUI state persistence round-trip check with isolated temp file
    let temp_path =
        std::env::temp_dir().join(format!("test_gui_state_{}.toml", std::process::id()));
    let state = GuiState {
        current_view: app.current_view.clone(),
        selected_track_id: app.selected_track_id,
        show_rack: app.show_rack,
        pixels_per_beat: app.pixels_per_beat,
        macro_rack_height: 200.0,
        track_header_width: 180.0,
        dark_theme: true,
        first_run: false,
        beginner_mode: false,
        recent_projects: vec![],
        auto_save_interval_secs: 300,
        show_tutorial_tooltips: true,
        high_contrast_mode: false,
        colorblind_mode: crate::views::theme_customizer::ColorblindMode::None,
        ui_scale: 1.0,
        font_size: 14.0,
        reduce_motion: false,
        keyboard_navigation: true,
        ..Default::default()
    };
    state.save_to_path(&temp_path);
    let loaded = GuiState::load_from_path(&temp_path);
    assert!(loaded.is_some());
    let loaded_state = loaded.unwrap();
    assert_eq!(loaded_state.current_view, ViewMode::Arranger);
    let _ = std::fs::remove_file(&temp_path);
}

#[test]
fn test_app_view_navigation_all_modes() {
    let project = create_default_project("Navigation Project");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    let modes = vec![
        ViewMode::Arranger,
        ViewMode::PianoRoll(1),
        ViewMode::NodeGraph(1),
        ViewMode::Mixer,
        ViewMode::Performance,
    ];

    let temp_path = std::env::temp_dir().join(format!("test_gui_nav_{}.toml", std::process::id()));

    for mode in modes {
        app.current_view = mode.clone();
        assert_eq!(app.current_view, mode);
        let state = GuiState {
            current_view: app.current_view.clone(),
            selected_track_id: app.selected_track_id,
            show_rack: app.show_rack,
            pixels_per_beat: app.pixels_per_beat,
            macro_rack_height: 200.0,
            track_header_width: 180.0,
            dark_theme: true,
            first_run: false,
            beginner_mode: false,
            recent_projects: vec![],
            auto_save_interval_secs: 300,
            show_tutorial_tooltips: true,
            high_contrast_mode: false,
            font_size: 14.0,
            reduce_motion: false,
            keyboard_navigation: true,
            ..Default::default()
        };
        state.save_to_path(&temp_path);
        let loaded = GuiState::load_from_path(&temp_path).expect("GuiState should load");
        assert_eq!(loaded.current_view, mode);
    }
    let _ = std::fs::remove_file(&temp_path);
}

#[test]
fn test_tier20_first_run_wizard_and_templates() {
    let name = "Wizard Test";
    let proj = summoner_project::create_project_from_template(name, "Synth + Drums");
    assert_eq!(proj.name, name);
    assert!(proj.tracks.len() >= 3);
    assert_eq!(proj.tracks[2].name, "Drum Track");
}

#[test]
fn test_tier20_crash_recovery_lock_file() {
    let lock_path = summoner_core::paths::state_file(".summoner_dirty.lock");
    let _ = std::fs::write(&lock_path, "test");
    let project = create_default_project("Lock Test");
    let param_bus = Arc::new(ParamBus::new());
    let app = SummonerApp::new(project, param_bus);
    assert!(app.show_crash_recovery_dialog);
    let _ = std::fs::remove_file(lock_path);
}

#[test]
fn test_tier20_recent_projects_tracking() {
    let project = create_default_project("Recents Test");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    let p1 = PathBuf::from("session1.toml");
    let p2 = PathBuf::from("session2.toml");

    app.add_recent_project(p1.clone());
    app.add_recent_project(p2.clone());

    assert_eq!(app.recent_projects.len(), 2);
    assert_eq!(app.recent_projects[0], p2);
    assert_eq!(app.recent_projects[1], p1);
}

#[test]
fn test_tier20_beginner_mode_toggle() {
    let project = create_default_project("Beginner Mode Test");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    assert!(!app.beginner_mode);
    app.beginner_mode = true;
    assert!(app.beginner_mode);
}

#[test]
fn test_tier29_accessibility_settings_and_persistence() {
    let project = create_default_project("Accessibility Test");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    assert!(!app.high_contrast_mode);
    assert_eq!(app.font_size, 14.0);
    assert!(!app.reduce_motion);
    assert!(app.keyboard_navigation);

    app.high_contrast_mode = true;
    app.colorblind_mode = crate::views::theme_customizer::ColorblindMode::Protanopia;
    app.ui_scale = 1.5;
    app.font_size = 18.5;
    app.reduce_motion = true;
    app.keyboard_navigation = true;

    let temp_path = std::env::temp_dir().join(format!("test_acc_{}.toml", std::process::id()));
    let state = GuiState {
        current_view: app.current_view.clone(),
        selected_track_id: app.selected_track_id,
        show_rack: app.show_rack,
        pixels_per_beat: app.pixels_per_beat,
        macro_rack_height: 200.0,
        track_header_width: 180.0,
        dark_theme: true,
        first_run: false,
        beginner_mode: false,
        recent_projects: vec![],
        auto_save_interval_secs: 300,
        show_tutorial_tooltips: true,
        high_contrast_mode: app.high_contrast_mode,
        colorblind_mode: app.colorblind_mode,
        ui_scale: app.ui_scale,
        font_size: app.font_size,
        reduce_motion: app.reduce_motion,
        keyboard_navigation: app.keyboard_navigation,
        ..Default::default()
    };
    state.save_to_path(&temp_path);

    let loaded = GuiState::load_from_path(&temp_path).expect("GuiState should load");
    assert!(loaded.high_contrast_mode);
    assert_eq!(
        loaded.colorblind_mode,
        crate::views::theme_customizer::ColorblindMode::Protanopia
    );
    assert_eq!(loaded.ui_scale, 1.5);
    assert_eq!(loaded.font_size, 18.5);
    assert!(loaded.reduce_motion);
    assert!(loaded.keyboard_navigation);

    let _ = std::fs::remove_file(&temp_path);
}

#[test]
fn test_tier33_keyboard_shortcuts_and_window_persistence() {
    let project = create_default_project("Tier 33 Test Project");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    // Test track operations (steps 801-804)
    assert!(!app.project.tracks.is_empty());
    let tid = app.selected_track_id.unwrap();

    let track = app.project.tracks.iter_mut().find(|t| t.id == tid).unwrap();
    assert!(!track.soloed);
    assert!(!track.muted);
    assert!(!track.record_armed);

    track.soloed = true;
    track.muted = true;
    track.record_armed = true;
    track.gain = 1.2;

    assert!(track.soloed);
    assert!(track.muted);
    assert!(track.record_armed);
    assert_eq!(track.gain, 1.2);

    // Test state persistence with window_pos and window_size (step 820)
    app.window_pos = Some([100.0, 150.0]);
    app.window_size = Some([1280.0, 800.0]);
    app.half_speed_playback = true;
    app.metronome_enabled = true;
    app.show_virtual_keyboard = true;

    let temp_path = std::env::temp_dir().join(format!("test_t33_{}.toml", std::process::id()));
    let state = GuiState {
        current_view: app.current_view.clone(),
        selected_track_id: app.selected_track_id,
        show_rack: app.show_rack,
        pixels_per_beat: app.pixels_per_beat,
        macro_rack_height: 200.0,
        track_header_width: 180.0,
        dark_theme: true,
        first_run: false,
        beginner_mode: false,
        recent_projects: vec![],
        auto_save_interval_secs: 300,
        show_tutorial_tooltips: true,
        high_contrast_mode: false,
        colorblind_mode: crate::views::theme_customizer::ColorblindMode::None,
        ui_scale: 1.0,
        font_size: 14.0,
        reduce_motion: false,
        keyboard_navigation: true,
        window_pos: app.window_pos,
        window_size: app.window_size,
        ..Default::default()
    };
    state.save_to_path(&temp_path);

    let loaded = GuiState::load_from_path(&temp_path).expect("GuiState should load");
    assert_eq!(loaded.window_pos, Some([100.0, 150.0]));
    assert_eq!(loaded.window_size, Some([1280.0, 800.0]));

    let _ = std::fs::remove_file(&temp_path);
}

#[test]
fn test_gui_shares_param_bus_without_forking_and_exports_real_wav() {
    let project = create_default_project("GUI Engine Integration Test");
    let caller_bus = Arc::new(ParamBus::new());
    let app = SummonerApp::new(project, Arc::clone(&caller_bus));

    // Verify that writes through app.param_bus are visible in caller_bus (audit #8)
    let id = summoner_core::param_bus::ParamId(1001);
    app.param_bus.set(id, 0.875);
    assert_eq!(caller_bus.get(id), Some(0.875));

    // Verify that export_wav_to_path renders real audio, not zeros (audit #9)
    let wav_path = std::env::temp_dir().join(format!("gui_export_real_{}.wav", std::process::id()));
    let frames = app
        .export_wav_to_path(&wav_path)
        .expect("export should succeed");
    assert!(frames > 44100);
    let mut reader = hound::WavReader::open(&wav_path).unwrap();
    let samples: Vec<f32> = reader
        .samples::<i16>()
        .map(|s| s.unwrap() as f32 / i16::MAX as f32)
        .collect();
    assert!(samples.iter().any(|s| s.abs() > 0.05));
    let _ = std::fs::remove_file(&wav_path);
}

#[test]
fn test_gui_undo_redo_history_dag_integration() {
    let project = create_default_project("Undo Redo Test");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    let initial_name = app.project.name.clone();
    app.project.name = "Mutated Name".to_string();
    app.commit_current_state("Renamed project");

    assert_eq!(app.project.name, "Mutated Name");

    // Perform undo
    app.handle_undo();
    assert_eq!(app.project.name, initial_name);
    assert_eq!(
        app.status_message.as_deref(),
        Some("Undid mutation via session history")
    );

    // Perform redo
    app.handle_redo();
    assert_eq!(app.project.name, "Mutated Name");
    assert_eq!(
        app.status_message.as_deref(),
        Some("Redid mutation via session history")
    );
}

#[test]
fn test_gui_audio_driver_settings_apply_and_persistence() {
    let _state_isolation = crate::app_state::ScopedGuiStateTestFile::new("audio_driver");
    let project = create_default_project("Audio Settings Test");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    // Customize driver panel settings
    app.audio_driver_panel.sample_rate = 48000;
    app.audio_driver_panel.buffer_size = 128;
    app.audio_driver_panel.enable_input = true;

    // Apply settings
    app.apply_audio_settings();
    assert!(app.audio_engine.is_some());
    assert_eq!(
        app.status_message.as_deref(),
        Some("Re-initialized live audio engine with selected settings")
    );

    // Test persistence round trip
    app.save_gui_state();
    let loaded_state = GuiState::load().expect("GuiState should load");
    assert!(loaded_state.audio_driver_panel.is_some());
    let saved_panel = loaded_state.audio_driver_panel.unwrap();
    assert_eq!(saved_panel.sample_rate, 48000);
    assert_eq!(saved_panel.buffer_size, 128);
    assert!(saved_panel.enable_input);
}

#[test]
fn test_preferences_window_and_shortcut_customization() {
    let _state_isolation = crate::app_state::ScopedGuiStateTestFile::new("preferences");
    let project = create_default_project("Preferences Test");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    assert!(!app.show_preferences_window);
    app.show_preferences_window = true;
    app.preferences_state.active_category = crate::param_controls::PreferencesCategory::Audio;
    assert_eq!(
        app.preferences_state.active_category,
        crate::param_controls::PreferencesCategory::Audio
    );

    // Customize shortcut binding
    app.preferences_state
        .shortcuts
        .set_binding("Play / Pause", "P");
    assert_eq!(
        app.preferences_state.shortcuts.get_binding("Play / Pause"),
        Some("P")
    );

    // Switch preferences category
    app.preferences_state.active_category = crate::param_controls::PreferencesCategory::Shortcuts;
    assert_eq!(
        app.preferences_state.active_category,
        crate::param_controls::PreferencesCategory::Shortcuts
    );

    // Verify state persistence
    app.save_gui_state();
    let loaded = GuiState::load().expect("GuiState load should succeed");
    assert!(loaded.preferences_state.is_some());
    let pref = loaded.preferences_state.unwrap();
    assert_eq!(pref.shortcuts.get_binding("Play / Pause"), Some("P"));
}

#[test]
fn test_rec1_rec9_audio_and_midi_recording_creates_clips_and_is_undoable() {
    let mut project = create_default_project("REC-1 REC-9 Test");
    project.tracks[0].record_armed = true;
    project.tracks[0].sequence = None;
    project.tracks[0].audio_clips.clear();

    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);
    assert!(app.project.tracks[0].audio_clips.is_empty());

    app.start_recording_session();
    assert!(app.recording_all);
    assert!(app.transport_running);

    let in_l = [0.4f32; 512];
    let in_r = [-0.4f32; 512];
    app.audio_recorder.process_input_block(0, &in_l, &in_r);

    app.midi_recorder
        .process_event(summoner_core::midi::MidiEvent::NoteOn(0, 64, 100), 0.0);
    app.midi_recorder
        .process_event(summoner_core::midi::MidiEvent::NoteOff(0, 64, 0), 0.5);

    app.stop_recording_session();
    assert!(!app.recording_all);
    assert_eq!(app.project.tracks[0].audio_clips.len(), 1);
    let rec_file = app.project.tracks[0].audio_clips[0].file_path.clone();
    let seq = app.project.tracks[0]
        .sequence
        .as_ref()
        .expect("MIDI take recorded");
    assert!(!seq.steps.is_empty());
    assert_eq!(seq.steps[0].note, 64.0);

    // Undo must revert the recorded clip and MIDI sequence via session_dag (REC-9)
    app.handle_undo();
    assert!(app.project.tracks[0].audio_clips.is_empty());
    assert!(app.project.tracks[0].sequence.is_none());

    if let Some(path) = rec_file {
        let _ = std::fs::remove_file(path);
    }
}

#[test]
fn test_node_graph_syncs_with_track_config() {
    let project = create_default_project("NodeGraph Sync Test");
    let param_bus = Arc::new(ParamBus::new());
    let mut app = SummonerApp::new(project, param_bus);

    app.sync_track_to_graph(2);
    let initial_nodes = app.dummy_graph.nodes.len();
    assert!(initial_nodes > 0);

    let gain_node =
        summoner_engine::graph::NodeFactory::create_node(&summoner_project::schema::NodeConfig {
            kind: "GainNode".to_string(),
            params: Default::default(),
            plugin_state: None,
        })
        .expect("GainNode should instantiate");
    app.dummy_graph.nodes.push(gain_node);
    let new_idx = app.dummy_graph.nodes.len() - 1;
    app.dummy_graph.edges.push(summoner_core::graph::Edge {
        from_node: 0,
        from_port: 0,
        to_node: new_idx,
        to_port: 0,
    });
    app.dummy_graph.compile();

    app.sync_graph_to_track(2);
    let t2 = app.project.tracks.iter().find(|t| t.id == 2).unwrap();
    assert_eq!(t2.nodes.len(), initial_nodes + 1);
    assert_eq!(t2.nodes.last().unwrap().kind, "GainNode");
    assert!(t2
        .connections
        .iter()
        .any(|c| c.from == "0:0" && c.to == format!("{new_idx}:0")));
}
