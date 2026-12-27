// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Extended session unit tests separated from session_tests.rs.

use super::*;
use crate::catalog;
use crate::command::DeviceTarget;
use summoner_core::node::ProcessContext;
use summoner_engine::GraphRunner;

#[test]
fn mixer_utilities_and_sidechain_routing() {
    let mut s = Session::new(starter_project(), None);
    let src_id = s.project.tracks[0].id;
    let dst_id = s.project.tracks[1].id;

    // DC block and solo-safe toggles + undo/redo
    assert!(s.apply(Command::ToggleTrackDcBlock { track_id: src_id }));
    assert!(s.project.tracks[0].dc_block);
    assert!(s.undo());
    assert!(!s.project.tracks[0].dc_block);
    assert!(s.redo());
    assert!(s.project.tracks[0].dc_block);

    assert!(s.apply(Command::ToggleTrackSoloSafe { track_id: dst_id }));
    assert!(s.project.tracks[1].solo_safe);

    // Return send pre-fader toggle & preservation on subsequent level drag
    assert!(s.apply(Command::AddReturnTrack {
        name: "Rev".to_string(),
        effect_kind: "ReverbNode".to_string(),
    }));
    let ret_id = s.project.tracks.last().unwrap().id;
    assert!(s.apply(Command::SetTrackSend {
        source_track_id: src_id,
        target_return_id: ret_id,
        amount: 0.4,
    }));
    assert!(!s.project.tracks[0].sends[0].is_pre_fader);
    assert!(s.apply(Command::ToggleTrackSendPreFader {
        source_track_id: src_id,
        target_return_id: ret_id,
    }));
    assert!(s.project.tracks[0].sends[0].is_pre_fader);
    assert!(s.apply(Command::SetTrackSend {
        source_track_id: src_id,
        target_return_id: ret_id,
        amount: 0.75,
    }));
    assert!(s.project.tracks[0].sends[0].is_pre_fader);

    // Sidechain ducking route, GraphRunner build check, aux switch, and clear
    assert!(s.apply(Command::SetTrackSidechain {
        dest_track_id: dst_id,
        source_track_id: Some(src_id),
        threshold_db: -24.0,
        ratio: 6.0,
        release_ms: 180.0,
        route_to_aux_input: false,
    }));
    assert_eq!(s.project.sidechain_routes.len(), 1);
    assert_eq!(s.project.sidechain_routes[0].threshold_db, -24.0);

    let runner = summoner_engine::GraphRunner::new(&s.project);
    assert_eq!(runner.sidechain_routes.len(), 1);
    assert!(!runner.sidechain_routes[0].route_to_aux_input);

    assert!(s.apply(Command::SetTrackSidechain {
        dest_track_id: dst_id,
        source_track_id: Some(src_id),
        threshold_db: -24.0,
        ratio: 6.0,
        release_ms: 180.0,
        route_to_aux_input: true,
    }));
    assert!(s.project.sidechain_routes[0].route_to_aux_input);

    // Removing source track prunes dangling sidechain route and sends
    assert!(s.apply(Command::RemoveTrack { track_id: ret_id }));
    assert!(s.project.tracks[0].sends.is_empty());
    assert!(s.apply(Command::RemoveTrack { track_id: src_id }));
    assert!(s.project.sidechain_routes.is_empty());
}

#[test]
fn sub_bus_routing_freeze_and_audio_clips() {
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;

    // Add sub-bus, route Track 0 -> Drum Bus, verify GraphRunner builds & processes
    assert!(s.apply(Command::AddBusTrack {
        name: "Drum Bus".to_string(),
    }));
    let bus_id = s.project.tracks.last().unwrap().id;
    assert!(s.project.tracks.last().unwrap().is_bus_track);
    assert!(s.apply(Command::SetTrackBusTarget {
        track_id: t0_id,
        bus_target: Some("Drum Bus".to_string()),
    }));
    assert!(!s.project.tracks[0].send_to_master);
    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 128], vec![0.0f32; 128]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(128, &ctx, &mut [&mut l[..], &mut r[..]]);

    // Renaming bus propagates to referencing tracks; removing restores send_to_master
    assert!(s.apply(Command::RenameTrack {
        track_id: bus_id,
        name: "Drums".to_string(),
    }));
    assert_eq!(s.project.tracks[0].bus_target.as_deref(), Some("Drums"));
    assert!(s.apply(Command::RemoveTrack { track_id: bus_id }));
    assert!(s.project.tracks[0].bus_target.is_none());
    assert!(s.project.tracks[0].send_to_master);

    // Freeze / unfreeze + verify save strips frozen_buffer to prevent TOML bloat
    assert!(s.apply(Command::ToggleTrackFreeze { track_id: t0_id }));
    assert!(s.project.tracks[0].is_frozen);
    assert!(s.project.tracks[0]
        .frozen_buffer
        .as_ref()
        .is_some_and(|b| !b.is_empty()));
    let tmp_path = std::env::temp_dir().join("summoner_ui_freeze_guard_test.toml");
    let saved = s.save(Some(tmp_path.clone())).unwrap();
    let toml_len = std::fs::metadata(&saved).unwrap().len();
    let _ = std::fs::remove_file(&saved);
    assert!(toml_len < 65_536, "TOML too large ({toml_len} bytes)");
    assert!(s.apply(Command::ToggleTrackFreeze { track_id: t0_id }));
    assert!(!s.project.tracks[0].is_frozen);
    assert!(s.project.tracks[0].frozen_buffer.is_none());

    // Audio clip import, props edit, remove & undo/redo
    assert!(s.apply(Command::ImportAudioClip {
        track_id: t0_id,
        file_path: "loops/kick.wav".to_string(),
        name: "Kick Loop".to_string(),
        start_beat: 0.0,
        duration_beats: 4.0,
    }));
    assert_eq!(s.project.tracks[0].audio_clips.len(), 1);
    assert!(s.apply(Command::SetAudioClipProps {
        track_id: t0_id,
        clip_idx: 0,
        gain: 1.25,
        pitch_shift_semitones: 3.0,
        harmonize_to_project_scale: true,
    }));
    let ac = &s.project.tracks[0].audio_clips[0];
    assert!((ac.gain - 1.25).abs() < 1e-5);
    assert!((ac.pitch_shift_semitones - 3.0).abs() < 1e-5);
    assert!(ac.harmonize_to_project_scale);
    assert!(s.apply(Command::RemoveAudioClip {
        track_id: t0_id,
        clip_idx: 0,
    }));
    assert!(s.project.tracks[0].audio_clips.is_empty());
    assert!(s.undo());
    assert_eq!(s.project.tracks[0].audio_clips.len(), 1);
}

#[test]
fn track_trim_pan_law_and_notes() {
    use summoner_core::panner::PanLaw;
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;

    assert!(s.apply(Command::SetTrackTrimDb {
        track_id: t0_id,
        input_gain_db: 3.5,
        output_gain_db: -2.0,
    }));
    assert!((s.project.tracks[0].input_gain_db - 3.5).abs() < 1e-4);
    assert!((s.project.tracks[0].output_gain_db - (-2.0)).abs() < 1e-4);

    assert!(s.apply(Command::SetTrackPanLaw {
        track_id: t0_id,
        pan_law: PanLaw::EqualPower3dB,
    }));
    assert_eq!(s.project.tracks[0].pan_law, PanLaw::EqualPower3dB);

    assert!(s.apply(Command::SetTrackComments {
        track_id: t0_id,
        comments: "Warm sub bass anchor".to_string(),
    }));
    assert_eq!(s.project.tracks[0].comments, "Warm sub bass anchor");

    // Verify GraphRunner builds cleanly with non-default trim & pan law
    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);

    assert!(s.undo());
    assert!(s.project.tracks[0].comments.is_empty());
}

#[test]
fn clip_transforms_micro_shift_and_param_locks() {
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;
    let orig_len = s.project.tracks[0].clips[0].steps.len();
    assert_eq!(orig_len, 16);

    // DoubleClip: 16 -> 32 -> 64 -> capped
    assert!(s.apply(Command::DoubleClip {
        track_id: t0_id,
        clip_idx: 0,
    }));
    assert_eq!(s.project.tracks[0].clips[0].steps.len(), 32);
    assert!(s.apply(Command::DoubleClip {
        track_id: t0_id,
        clip_idx: 0,
    }));
    assert_eq!(s.project.tracks[0].clips[0].steps.len(), 64);
    assert!(!s.apply(Command::DoubleClip {
        track_id: t0_id,
        clip_idx: 0,
    }));
    assert!(s.undo());
    assert_eq!(s.project.tracks[0].clips[0].steps.len(), 32);

    // ReverseClip
    let first_note = s.project.tracks[0].clips[0].steps[0].note;
    let last_note = s.project.tracks[0].clips[0].steps[31].note;
    assert!(s.apply(Command::ReverseClip {
        track_id: t0_id,
        clip_idx: 0,
    }));
    assert_eq!(s.project.tracks[0].clips[0].steps[0].note, last_note);
    assert_eq!(s.project.tracks[0].clips[0].steps[31].note, first_note);

    // HumanizeClip bounds
    assert!(s.apply(Command::HumanizeClip {
        track_id: t0_id,
        clip_idx: 0,
        seed: 7,
    }));
    for st in &s.project.tracks[0].clips[0].steps {
        if st.active {
            assert!((-8..=8).contains(&st.micro_shift));
            assert!((0.2..=1.0).contains(&st.velocity));
        }
    }

    // SetStepMicroShift clamping
    assert!(s.apply(Command::SetStepMicroShift {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 0,
        micro_shift: 99,
    }));
    assert_eq!(s.project.tracks[0].clips[0].steps[0].micro_shift, 50);

    // SetStepParamLock insert, update, clear
    assert!(s.apply(Command::SetStepParamLock {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 0,
        param: "fx.vol".to_string(),
        value: Some(0.5),
    }));
    assert_eq!(
        s.project.tracks[0].clips[0].steps[0]
            .param_locks
            .get("fx.vol")
            .copied(),
        Some(0.5)
    );
    let runner = GraphRunner::new(&s.project);
    let _ = runner;

    assert!(s.apply(Command::SetStepParamLock {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 0,
        param: "fx.vol".to_string(),
        value: None,
    }));
    assert!(!s.project.tracks[0].clips[0].steps[0]
        .param_locks
        .contains_key("fx.vol"));
}

#[test]
fn send_mute_and_mute_groups() {
    let mut s = Session::new(starter_project(), None);
    let src_id = s.project.tracks[0].id;
    assert!(s.apply(Command::AddReturnTrack {
        name: "Delay".to_string(),
        effect_kind: "DelayNode".to_string(),
    }));
    let ret_id = s.project.tracks.last().unwrap().id;
    assert!(s.apply(Command::SetTrackSend {
        source_track_id: src_id,
        target_return_id: ret_id,
        amount: 0.5,
    }));
    assert!(s.apply(Command::ToggleTrackSendPreFader {
        source_track_id: src_id,
        target_return_id: ret_id,
    }));
    assert!(s.apply(Command::ToggleTrackSendMute {
        source_track_id: src_id,
        target_return_id: ret_id,
    }));
    assert!(s.project.tracks[0].sends[0].muted);
    assert!(s.project.tracks[0].sends[0].is_pre_fader);

    // Adjusting send level preserves both pre-fader and muted flags
    assert!(s.apply(Command::SetTrackSend {
        source_track_id: src_id,
        target_return_id: ret_id,
        amount: 0.8,
    }));
    assert!(s.project.tracks[0].sends[0].muted);
    assert!(s.project.tracks[0].sends[0].is_pre_fader);

    // Mute group assignment & undo/redo + GraphRunner build check
    assert!(s.apply(Command::SetTrackMuteGroup {
        track_id: src_id,
        group: Some(1),
    }));
    assert_eq!(s.project.tracks[0].mute_group, Some(1));
    let _runner = GraphRunner::new(&s.project);
    assert!(s.undo());
    assert!(s.project.tracks[0].mute_group.is_none());
    assert!(s.redo());
    assert_eq!(s.project.tracks[0].mute_group, Some(1));
}

#[test]
fn midi_channel_filter_and_triplet_division() {
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;

    assert!(s.apply(Command::SetTrackMidiChannel {
        track_id: t0_id,
        channel: Some(1),
    }));
    assert_eq!(s.project.tracks[0].midi_channel_filter, Some(1));
    assert!(s.apply(Command::SetTrackMidiChannel {
        track_id: t0_id,
        channel: Some(99),
    }));
    assert_eq!(s.project.tracks[0].midi_channel_filter, Some(16));
    assert!(s.apply(Command::SetTrackMidiChannel {
        track_id: t0_id,
        channel: None,
    }));
    assert!(s.project.tracks[0].midi_channel_filter.is_none());
    assert!(s.undo());
    assert_eq!(s.project.tracks[0].midi_channel_filter, Some(16));

    // Triplet 1/16T division builds cleanly in GraphRunner
    assert!(s.apply(Command::SetClipTiming {
        track_id: t0_id,
        clip_idx: 0,
        start_beat: 0.0,
        step_division: 1.0 / 6.0,
    }));
    let _runner = GraphRunner::new(&s.project);
}

#[test]
fn replace_device_nodes_preserves_custom_params() {
    let mut s = Session::new(starter_project(), None);
    assert!(s.apply(Command::SetDeviceParam {
        target: DeviceTarget::Track(1),
        node_idx: 0,
        param: "custom_gain".to_string(),
        value: 0.42,
    }));
    let copied = s.project.tracks[0].nodes.clone();
    assert!(s.apply(Command::ReplaceDeviceNodes {
        target: DeviceTarget::Track(2),
        nodes: copied.clone(),
    }));
    assert_eq!(s.project.tracks[1].nodes, copied);
    assert_eq!(
        s.project.tracks[1].nodes[0]
            .params
            .get("custom_gain")
            .copied(),
        Some(0.42)
    );
    assert!(s.undo());
    assert_ne!(s.project.tracks[1].nodes, copied);
    assert!(s.redo());
    assert_eq!(s.project.tracks[1].nodes, copied);
}

#[test]
fn chord_progressions_and_step_pitch_offset() {
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;
    let chords: Vec<(u8, String)> = catalog::QUICK_CHORD_PROGRESSIONS[0]
        .chords
        .iter()
        .map(|(off, q)| (*off, (*q).to_string()))
        .collect();
    assert!(s.apply(Command::ApplyChordProgression {
        root_note: 2, // D
        chords,
        bar_beats: 4.0,
    }));
    assert_eq!(s.project.transport.chord_track.len(), 4);
    assert_eq!(s.project.transport.chord_track[0].root_note, 2);
    assert_eq!(s.project.transport.chord_track[1].root_note, 10);
    assert_eq!(s.project.transport.chord_track[1].beat, 4.0);
    assert!(s.apply(Command::ClearChordTrack));
    assert!(s.project.transport.chord_track.is_empty());
    assert!(s.undo());
    assert_eq!(s.project.transport.chord_track.len(), 4);

    // Quarter-tone microtonal step pitch offset + clamping
    assert!(s.apply(Command::SetStepPitchOffset {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 0,
        pitch_offset: 0.5,
    }));
    assert!((s.project.tracks[0].clips[0].steps[0].pitch_offset - 0.5).abs() < 1e-4);
    assert!(s.apply(Command::SetStepPitchOffset {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 0,
        pitch_offset: 99.0,
    }));
    assert!((s.project.tracks[0].clips[0].steps[0].pitch_offset - 12.0).abs() < 1e-4);
    let _runner = GraphRunner::new(&s.project);
}

#[test]
fn audio_clip_timing_and_loop_bounds() {
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;
    assert!(s.apply(Command::ImportAudioClip {
        track_id: t0_id,
        file_path: "loops/pad.wav".to_string(),
        name: "Pad".to_string(),
        start_beat: 0.0,
        duration_beats: 4.0,
    }));
    assert!(s.apply(Command::SetAudioClipTiming {
        track_id: t0_id,
        clip_idx: 0,
        start_beat: 2.0,
        duration_beats: 8.0,
    }));
    assert!((s.project.tracks[0].audio_clips[0].start_beat - 2.0).abs() < 1e-6);
    assert!((s.project.tracks[0].audio_clips[0].duration_beats - 8.0).abs() < 1e-6);
    assert!(s.undo());
    assert!((s.project.tracks[0].audio_clips[0].start_beat - 0.0).abs() < 1e-6);

    assert!(s.apply(Command::SetLoopRange {
        start: 4.0,
        end: 12.0,
    }));
    assert!((s.project.loop_start_beat - 4.0).abs() < 1e-6);
    assert!((s.project.loop_end_beat - 12.0).abs() < 1e-6);
}

#[test]
fn velocity_shapes_and_reference_ab() {
    use crate::patterns::VelocityShape;
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;
    let t1_id = s.project.tracks[1].id;
    // Ensure multiple active steps exist
    for si in 0..4 {
        let _ = s.apply(Command::SetStepActive {
            track_id: t0_id,
            clip_idx: 0,
            step_idx: si,
            active: true,
        });
    }
    assert!(s.apply(Command::ApplyVelocityShape {
        track_id: t0_id,
        clip_idx: 0,
        shape: VelocityShape::RampUp,
    }));
    let v0 = s.project.tracks[0].clips[0].steps[0].velocity;
    let v3 = s.project.tracks[0].clips[0].steps[3].velocity;
    assert!(v3 > v0);
    assert!(s.apply(Command::ApplyVelocityShape {
        track_id: t0_id,
        clip_idx: 0,
        shape: VelocityShape::RampDown,
    }));
    assert!(
        s.project.tracks[0].clips[0].steps[0].velocity
            > s.project.tracks[0].clips[0].steps[3].velocity
    );
    assert!(s.apply(Command::ApplyVelocityShape {
        track_id: t0_id,
        clip_idx: 0,
        shape: VelocityShape::AccentDownbeats,
    }));
    assert!((s.project.tracks[0].clips[0].steps[0].velocity - 0.95).abs() < 1e-4);
    assert!(s.apply(Command::ApplyVelocityShape {
        track_id: t0_id,
        clip_idx: 0,
        shape: VelocityShape::Flat80,
    }));
    assert!((s.project.tracks[0].clips[0].steps[0].velocity - 0.80).abs() < 1e-4);

    // Reference Track A/B + GraphRunner check + RemoveTrack cleanup
    assert!(s.apply(Command::SetReferenceTrack(Some(t1_id))));
    assert!(s.apply(Command::ToggleReferenceAb));
    let runner = GraphRunner::new(&s.project);
    assert!(runner.reference_ab_active);
    assert!(s.apply(Command::RemoveTrack { track_id: t1_id }));
    assert!(s.project.reference_track_id.is_none());
    assert!(!s.project.reference_ab_active);
}

#[test]
fn cross_track_modulation_links_and_pruning() {
    use summoner_project::schema::ModulationLinkMode;
    let mut s = Session::new(starter_project(), None);
    let src_id = s.project.tracks[0].id;
    let dst_id = s.project.tracks[1].id;

    // Insert a dummy device at index 0 on dst so we can verify RemoveDevice shifts dest_node_idx
    assert!(s.apply(Command::AddDevice {
        target: DeviceTarget::Track(dst_id),
        kind: "GainNode".to_string(),
    }));
    let target_idx = s.project.tracks[1].nodes.len() - 1;
    assert!(target_idx >= 1);

    assert!(s.apply(Command::SetParamModulation {
        dest_track_id: dst_id,
        dest_node_idx: target_idx,
        param_id: "gain".to_string(),
        source_track_id: Some(src_id),
        min: 0.2,
        max: 1.0,
        depth: 0.8,
        inverted: false,
        mode: ModulationLinkMode::EnvelopeFollower,
    }));
    assert_eq!(s.project.modulation_links.len(), 1);

    let mut runner = GraphRunner::new(&s.project);
    assert_eq!(runner.modulation_links.len(), 1);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);

    // Removing an earlier device shifts dest_node_idx down by 1
    assert!(s.apply(Command::RemoveDevice {
        target: DeviceTarget::Track(dst_id),
        node_idx: 0,
    }));
    assert_eq!(
        s.project.modulation_links[0].dest_node_idx,
        Some(target_idx - 1)
    );

    // Removing source track prunes the modulation link cleanly
    assert!(s.apply(Command::RemoveTrack { track_id: src_id }));
    assert!(s.project.modulation_links.is_empty());
}

#[test]
fn macro_knobs_binding_automation_and_pruning() {
    let mut s = Session::new(starter_project(), None);
    let dst_id = s.project.tracks[1].id;
    assert!(s.apply(Command::AddDevice {
        target: DeviceTarget::Track(dst_id),
        kind: "GainNode".to_string(),
    }));
    let target_idx = s.project.tracks[1].nodes.len() - 1;

    assert!(s.apply(Command::AddMacro {
        name: "Energy".to_string(),
    }));
    assert_eq!(s.project.macro_bindings.len(), 1);
    assert!(s.apply(Command::SetMacroValue {
        macro_idx: 0,
        value: 0.75,
    }));
    assert!(s.apply(Command::BindMacroTarget {
        macro_idx: 0,
        track_id: dst_id,
        node_idx: target_idx,
        param_id: "gain".to_string(),
        min: 0.1,
        max: 1.0,
        inverted: false,
    }));
    assert_eq!(s.project.macro_bindings[0].targets.len(), 1);

    // Build GraphRunner with static macro value and then with a macro.<name> automation lane
    let _r1 = GraphRunner::new(&s.project);
    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: 0,
        node_idx: None,
        param_id: "macro.Energy".to_string(),
        beat: 0.0,
        value: 0.0,
        curve: summoner_project::schema::AutomationCurve::Linear,
    }));
    let mut r2 = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    r2.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);

    // RemoveDevice shifts macro target node_idx down by 1
    assert!(s.apply(Command::RemoveDevice {
        target: DeviceTarget::Track(dst_id),
        node_idx: 0,
    }));
    assert_eq!(
        s.project.macro_bindings[0].targets[0].node_idx,
        Some(target_idx - 1)
    );
    assert!(s.apply(Command::UnbindMacroTarget {
        macro_idx: 0,
        track_id: dst_id,
        node_idx: target_idx - 1,
        param_id: "gain".to_string(),
    }));
    assert!(s.project.macro_bindings[0].targets.is_empty());
    assert!(s.apply(Command::RemoveMacro { macro_idx: 0 }));
    assert!(s.project.macro_bindings.is_empty());
}

#[test]
fn step_mute_and_custom_euclidean() {
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;
    let orig_note = s.project.tracks[0].clips[0].steps[0].note;
    assert!(s.apply(Command::ToggleStepMute {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 0,
    }));
    assert!(s.project.tracks[0].clips[0].steps[0].muted);
    assert_eq!(s.project.tracks[0].clips[0].steps[0].note, orig_note);

    // 5-in-16 Euclidean rhythm produces exactly 5 active steps
    assert!(s.apply(Command::GenerateEuclidean {
        track_id: t0_id,
        clip_idx: 0,
        pulses: 5,
        rotation: 0,
    }));
    let active_0: Vec<usize> = s.project.tracks[0].clips[0]
        .steps
        .iter()
        .enumerate()
        .filter(|(_, st)| st.active)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(active_0.len(), 5);

    assert!(s.apply(Command::GenerateEuclidean {
        track_id: t0_id,
        clip_idx: 0,
        pulses: 5,
        rotation: 2,
    }));
    let active_r: Vec<usize> = s.project.tracks[0].clips[0]
        .steps
        .iter()
        .enumerate()
        .filter(|(_, st)| st.active)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(active_r.len(), 5);
    assert_ne!(active_0, active_r);
    assert!(s.undo());
}

#[test]
fn factory_demos_clip_split_and_macro_rename() {
    use crate::session_starter::FactoryDemo;
    for &demo in FactoryDemo::ALL {
        let proj = demo.build();
        assert!(!proj.tracks.is_empty(), "demo {} empty", demo.label());
        let mut runner = GraphRunner::new(&proj);
        let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
        let ctx = ProcessContext::new(proj.transport.sample_rate.max(8_000), proj.transport.bpm, 0);
        runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);
    }

    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;
    let before_clips = s.project.tracks[0].clips.len();
    assert!(s.apply(Command::SplitClip {
        track_id: t0_id,
        clip_idx: 0,
    }));
    assert_eq!(s.project.tracks[0].clips.len(), before_clips + 1);
    assert_eq!(s.project.tracks[0].clips[0].steps.len(), 8);
    assert_eq!(s.project.tracks[0].clips[1].steps.len(), 8);
    assert!((s.project.tracks[0].clips[1].start_beat - 2.0).abs() < 1e-6);
    assert!(s.undo());
    assert_eq!(s.project.tracks[0].clips.len(), before_clips);
    assert_eq!(s.project.tracks[0].clips[0].steps.len(), 16);

    // Rename macro rewrites matching automation lane
    assert!(s.apply(Command::AddMacro {
        name: "Energy".to_string(),
    }));
    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: 0,
        node_idx: None,
        param_id: "macro.Energy".to_string(),
        beat: 0.0,
        value: 0.25,
        curve: summoner_project::schema::AutomationCurve::Linear,
    }));
    assert!(s.apply(Command::RenameMacro {
        macro_idx: 0,
        name: "Space".to_string(),
    }));
    assert_eq!(s.project.macro_bindings[0].name, "Space");
    assert_eq!(s.project.automation_lanes[0].param_id, "macro.Space");
}

#[test]
fn unmute_all_steps_and_invert_automation_lane() {
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;
    assert!(s.apply(Command::ToggleStepMute {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 0,
    }));
    assert!(s.apply(Command::ToggleStepMute {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 2,
    }));
    assert!(s.apply(Command::UnmuteAllClipSteps {
        track_id: t0_id,
        clip_idx: 0,
    }));
    assert!(s.project.tracks[0].clips[0]
        .steps
        .iter()
        .all(|st| !st.muted));

    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: t0_id,
        node_idx: None,
        param_id: "track.gain".to_string(),
        beat: 0.0,
        value: 0.2,
        curve: summoner_project::schema::AutomationCurve::Linear,
    }));
    assert!(s.apply(Command::InvertAutomationLane {
        track_id: t0_id,
        node_idx: None,
        param_id: "track.gain".to_string(),
        min: 0.0,
        max: 1.0,
    }));
    assert!((s.project.automation_lanes[0].events[0].value - 0.8).abs() < 1e-4);
    assert!(s.undo());
    assert!((s.project.automation_lanes[0].events[0].value - 0.2).abs() < 1e-4);
}

#[test]
fn smf_midi_roundtrip_and_device_preset_roundtrip() {
    let base = starter_project();
    let mid_bytes = crate::session_routing::export_smf_bytes(&base);
    assert!(!mid_bytes.is_empty());
    let imported = crate::session_routing::import_smf_bytes(&mid_bytes, "SMF Test").unwrap();
    assert!(!imported.tracks.is_empty());
    assert!(imported.tracks.iter().all(|t| !t.nodes.is_empty()));
    let _runner = GraphRunner::new(&imported);

    // Device preset save/load + InsertDeviceNode roundtrip
    let tmp = std::env::temp_dir().join("summoner_ui_device_preset_test.toml");
    let mut preset = summoner_project::preset::DevicePreset::new("Warm Gain", "GainNode");
    preset.params.insert("gain".to_string(), 0.37);
    preset.save_preset(&tmp).unwrap();
    let loaded = summoner_project::preset::DevicePreset::load_preset(&tmp).unwrap();
    let _ = std::fs::remove_file(&tmp);

    let mut s = Session::new(base, None);
    let before = s.project.tracks[0].nodes.len();
    assert!(s.apply(Command::InsertDeviceNode {
        target: DeviceTarget::Track(1),
        node: summoner_project::schema::NodeConfig {
            kind: loaded.device_kind,
            params: loaded.params,
            plugin_state: None,
        },
    }));
    assert_eq!(s.project.tracks[0].nodes.len(), before + 1);
    assert_eq!(
        s.project.tracks[0].nodes[before]
            .params
            .get("gain")
            .copied(),
        Some(0.37)
    );
    assert!(s.undo());
    assert_eq!(s.project.tracks[0].nodes.len(), before);
}

#[test]
fn vca_groups_solo_mode_and_diatonic_transpose() {
    use summoner_project::schema::SoloMode;
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;
    assert!(s.apply(Command::AddVcaTrack {
        name: "VCA 1".to_string(),
        group: 1,
    }));
    assert!(s.project.tracks.last().unwrap().is_vca);
    assert!(s.apply(Command::SetTrackVcaGroup {
        track_id: t0_id,
        group: Some(1),
    }));
    assert!(s.apply(Command::SetTrackSoloMode {
        track_id: t0_id,
        mode: SoloMode::Pfl,
    }));
    assert_eq!(s.project.tracks[0].vca_group, Some(1));
    assert_eq!(s.project.tracks[0].solo_mode, SoloMode::Pfl);
    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);

    // Diatonic transpose in C Minor: C4 (60) -> D4 (62) -> C4 (60)
    assert!(s.apply(Command::SetTrackHarmony {
        track_id: t0_id,
        root_note: 0,
        scale_type: "Minor".to_string(),
        scale_lock: true,
    }));
    let _ = s.apply(Command::SetStepNote {
        track_id: t0_id,
        clip_idx: 0,
        step_idx: 0,
        note: 60.0,
    });
    assert_eq!(s.project.tracks[0].clips[0].steps[0].note, 60.0);
    assert!(s.apply(Command::TransposeClipDiatonic {
        track_id: t0_id,
        clip_idx: 0,
        degrees: 1,
    }));
    assert_eq!(s.project.tracks[0].clips[0].steps[0].note, 62.0);
    assert!(s.apply(Command::TransposeClipDiatonic {
        track_id: t0_id,
        clip_idx: 0,
        degrees: -1,
    }));
    assert_eq!(s.project.tracks[0].clips[0].steps[0].note, 60.0);
}

#[test]
fn mixer_snapshots_recall_and_morph() {
    use summoner_project::mixer_snapshots::MixerSnapshot;
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;
    assert!(s.apply(Command::SetTrackGain {
        track_id: t0_id,
        gain: 0.4,
    }));
    assert!(s.apply(Command::SetTrackPan {
        track_id: t0_id,
        pan: -0.5,
    }));
    let snap_a = MixerSnapshot::capture(1, "A", &s.project);

    assert!(s.apply(Command::SetTrackGain {
        track_id: t0_id,
        gain: 1.0,
    }));
    assert!(s.apply(Command::SetTrackPan {
        track_id: t0_id,
        pan: 0.5,
    }));
    let snap_b = MixerSnapshot::capture(2, "B", &s.project);

    assert!(s.apply(Command::ApplyMixerSnapshot(Box::new(snap_a.clone()))));
    assert!((s.project.tracks[0].gain - 0.4).abs() < 1e-4);
    assert!((s.project.tracks[0].pan - (-0.5)).abs() < 1e-4);
    assert!(s.undo());
    assert!((s.project.tracks[0].gain - 1.0).abs() < 1e-4);

    assert!(s.apply(Command::MorphMixerSnapshots {
        a: Box::new(snap_a),
        b: Box::new(snap_b),
        t: 0.5,
    }));
    assert!((s.project.tracks[0].gain - 0.7).abs() < 1e-4);
    assert!(s.project.tracks[0].pan.abs() < 1e-4);
    let _runner = GraphRunner::new(&s.project);
}

#[test]
fn clear_markers_and_reload_roundtrip() {
    let mut s = Session::new(starter_project(), None);
    assert!(s.apply(Command::AddMarker {
        name: "Intro".to_string(),
        beat: 0.0,
    }));
    assert!(s.apply(Command::AddMarker {
        name: "Drop".to_string(),
        beat: 8.0,
    }));
    assert_eq!(s.project.markers.len(), 2);
    assert!(s.apply(Command::ClearMarkers));
    assert!(s.project.markers.is_empty());
    assert!(s.undo());
    assert_eq!(s.project.markers.len(), 2);
    assert!(s.redo());
    assert!(s.project.markers.is_empty());
}

#[test]
fn tracker_fx_plocks_and_project_metadata() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::SetStepParamLock {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        param: "fx.glide".to_string(),
        value: Some(80.0),
    }));
    assert!(s.apply(Command::SetStepParamLock {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        param: "fx.arp".to_string(),
        value: Some(55.0),
    }));
    assert!(s.apply(Command::SetStepParamLock {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        param: "fx.offset".to_string(),
        value: Some(0.25),
    }));
    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);

    assert!(s.apply(Command::ClearClipParamLocks {
        track_id: tid,
        clip_idx: 0,
        param: Some("fx.arp".to_string()),
    }));
    let locks = &s.project.tracks[0].clips[0].steps[0].param_locks;
    assert!(!locks.contains_key("fx.arp"));
    assert!(locks.contains_key("fx.glide"));
    assert!(s.apply(Command::ClearClipParamLocks {
        track_id: tid,
        clip_idx: 0,
        param: None,
    }));
    assert!(s.project.tracks[0].clips[0].steps[0].param_locks.is_empty());
    assert!(s.undo());
    assert!(s.project.tracks[0].clips[0].steps[0]
        .param_locks
        .contains_key("fx.glide"));

    // Project metadata roundtrip & clearing
    assert!(s.apply(Command::SetProjectMetadata {
        genre: Some("IDM".to_string()),
        key: Some("C Minor".to_string()),
        tags: vec![
            "breakbeat".to_string(),
            "acid".to_string(),
            "IDM".to_string()
        ],
        notes: Some("Late night sketch".to_string()),
    }));
    let tmp = std::env::temp_dir().join("summoner_ui_m34_meta_test.toml");
    let _ = s.save(Some(tmp.clone())).expect("save project with meta");
    let reopened = Session::open(&tmp).expect("open project with meta");
    let _ = std::fs::remove_file(&tmp);
    let parsed = reopened.project;
    assert_eq!(
        parsed.meta.as_ref().and_then(|m| m.genre.as_deref()),
        Some("IDM")
    );
    assert_eq!(
        parsed.meta.as_ref().and_then(|m| m.key.as_deref()),
        Some("C Minor")
    );
    assert_eq!(parsed.meta.as_ref().map(|m| m.tags.len()), Some(3));
    s.end_gesture();
    assert!(s.apply(Command::SetProjectMetadata {
        genre: Some("  ".to_string()),
        key: None,
        tags: Vec::new(),
        notes: None,
    }));
    assert!(s.project.meta.is_none());
    assert!(s.undo());
    assert!(s.project.meta.is_some());
}

#[test]
fn folder_tracks_cycle_rejection_and_remove_cleanup() {
    let mut s = Session::new(starter_project(), None);
    let child_id = s.project.tracks[0].id;
    assert!(s.apply(Command::AddFolderTrack {
        name: "Drums".to_string(),
    }));
    let f1_id = s.project.tracks.last().unwrap().id;
    assert!(s.project.tracks.last().unwrap().is_folder_track);

    assert!(s.apply(Command::AddFolderTrack {
        name: "Inner".to_string(),
    }));
    let f2_id = s.project.tracks.last().unwrap().id;

    // Self-parenting & non-folder parenting are rejected
    assert!(!s.apply(Command::SetTrackParentFolder {
        track_id: f1_id,
        parent_folder_id: Some(f1_id),
    }));
    assert!(!s.apply(Command::SetTrackParentFolder {
        track_id: f1_id,
        parent_folder_id: Some(child_id),
    }));

    // Valid nesting: f2 inside f1, child inside f2
    assert!(s.apply(Command::SetTrackParentFolder {
        track_id: f2_id,
        parent_folder_id: Some(f1_id),
    }));
    assert!(s.apply(Command::SetTrackParentFolder {
        track_id: child_id,
        parent_folder_id: Some(f2_id),
    }));

    // Cycle rejected: f1 cannot be placed inside f2
    assert!(!s.apply(Command::SetTrackParentFolder {
        track_id: f1_id,
        parent_folder_id: Some(f2_id),
    }));

    // GraphRunner accepts nested folders and processes blocks cleanly
    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);

    // Removing folder clears child's parent_folder_id
    assert!(s.apply(Command::RemoveTrack { track_id: f2_id }));
    let child = s.project.tracks.iter().find(|t| t.id == child_id).unwrap();
    assert_eq!(child.parent_folder_id, None);
    assert!(s.undo());
    let child_restored = s.project.tracks.iter().find(|t| t.id == child_id).unwrap();
    assert_eq!(child_restored.parent_folder_id, Some(f2_id));
}
