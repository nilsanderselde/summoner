// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Continuation of session unit tests split from `session_tests_m3.rs`.

use super::*;

#[test]
fn live_note_overdub_recording_wraps_and_respects_scale_lock() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::SetTrackHarmony {
        track_id: tid,
        root_note: 0,
        scale_type: "Major".to_string(),
        scale_lock: true,
    }));
    // 16 steps * 0.25 beats = 4.0 beat clip; beat 4.5 wraps to step 2 (0.5 / 0.25 = 2).
    // C#4 (61) snaps to C4 (60) or D4 (62) in C Major.
    assert!(crate::session_clips::record_live_note_into_clip(
        &mut s, tid, 0, 4.5, 61, 0.9,
    ));
    let step = &s.project.tracks[0].clips[0].steps[2];
    assert!(step.active);
    assert!(step.note == 60.0 || step.note == 62.0);
    assert!((step.velocity - 0.9).abs() < 1e-4);
}

#[test]
fn project_sample_rate_selector() {
    let mut s = Session::new(starter_project(), None);
    let initial = s.project.transport.sample_rate;
    assert!(!s.apply(Command::SetSampleRate(12_345)));
    assert_eq!(s.project.transport.sample_rate, initial);
    let target = if initial == 48_000 { 44_100 } else { 48_000 };
    assert!(s.apply(Command::SetSampleRate(target)));
    assert_eq!(s.project.transport.sample_rate, target);
    assert!(s.apply(Command::SetSampleRate(96_000)));
    assert_eq!(s.project.transport.sample_rate, 96_000);
    assert!(s.undo());
    assert_eq!(s.project.transport.sample_rate, target);
    let _runner = GraphRunner::new(&s.project);
}

#[test]
fn device_patch_mutator_stays_ear_safe_and_deterministic() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    let node_idx = 0;
    assert!(s.apply(Command::SetDeviceParam {
        target: DeviceTarget::Track(tid),
        node_idx,
        param: "gain".to_string(),
        value: 0.85,
    }));
    let before = s.project.tracks[0].nodes[node_idx].params.clone();
    assert!(s.apply(Command::RandomizeDeviceParams {
        target: DeviceTarget::Track(tid),
        node_idx,
        amount: 0.5,
        seed: 7,
    }));
    let after = &s.project.tracks[0].nodes[node_idx].params;
    assert_ne!(&before, after);
    for (k, &v) in after {
        let lower = k.to_ascii_lowercase();
        if lower.contains("gain") || lower.contains("level") || lower.contains("volume") {
            assert!(v <= 0.95 + 1e-4, "ear-safe cap violated for {k}: {v}");
        }
    }
    assert!(s.undo());
    assert_eq!(s.project.tracks[0].nodes[node_idx].params, before);
}

#[test]
fn apply_harmony_to_all_and_invert_clip_pitch() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::AddVcaTrack {
        name: "VCA 1".to_string(),
        group: 1,
    }));
    let vca_id = s.project.tracks.last().unwrap().id;
    assert!(s.apply(Command::ApplyHarmonyToAllTracks {
        root_note: 2,
        scale_type: "Dorian".to_string(),
        scale_lock: true,
    }));
    assert_eq!(s.project.tracks[0].root_note, 2);
    assert_eq!(s.project.tracks[0].scale_type, "Dorian");
    assert!(s.project.tracks[0].scale_lock);
    let vca = s.project.tracks.iter().find(|t| t.id == vca_id).unwrap();
    assert_ne!(vca.scale_type, "Dorian");

    // Pitch inversion around mean pivot with scale_lock off
    assert!(s.apply(Command::SetTrackHarmony {
        track_id: tid,
        root_note: 0,
        scale_type: "Major".to_string(),
        scale_lock: false,
    }));
    for step in &mut s.project.tracks[0].clips[0].steps {
        step.active = false;
    }
    assert!(s.apply(Command::SetStepActive {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        active: true,
    }));
    let _ = s.apply(Command::SetStepNote {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        note: 60.0,
    });
    assert!(s.apply(Command::SetStepActive {
        track_id: tid,
        clip_idx: 0,
        step_idx: 1,
        active: true,
    }));
    let _ = s.apply(Command::SetStepNote {
        track_id: tid,
        clip_idx: 0,
        step_idx: 1,
        note: 64.0,
    });
    assert!(s.apply(Command::InvertClipPitch {
        track_id: tid,
        clip_idx: 0,
    }));
    // Pivot = 62 -> 60 becomes 64, 64 becomes 60
    assert!((s.project.tracks[0].clips[0].steps[0].note - 64.0).abs() < 1e-4);
    assert!((s.project.tracks[0].clips[0].steps[1].note - 60.0).abs() < 1e-4);

    // Polymetric 7-step resize renders cleanly
    assert!(s.apply(Command::ResizeClipSteps {
        track_id: tid,
        clip_idx: 0,
        num_steps: 7,
    }));
    assert_eq!(s.project.tracks[0].clips[0].steps.len(), 7);
    let _runner = GraphRunner::new(&s.project);
}

#[test]
fn sprint2_generative_harmonize_and_thin_automation() {
    use crate::command::GenerativeAlgo;
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;

    // Markov2 deterministic mutation + undo/redo
    let orig_steps = s.project.tracks[0].clips[0].steps.clone();
    assert!(s.apply(Command::GenerateClipPattern {
        track_id: tid,
        clip_idx: 0,
        algo: GenerativeAlgo::Markov2,
        seed: 123,
    }));
    let markov_steps = s.project.tracks[0].clips[0].steps.clone();
    assert!(s.undo());
    assert_eq!(s.project.tracks[0].clips[0].steps, orig_steps);
    assert!(s.redo());
    assert_eq!(s.project.tracks[0].clips[0].steps, markov_steps);

    // Cellular Automata Rule 30 preserves step count and mutates rhythm
    assert!(s.apply(Command::GenerateClipPattern {
        track_id: tid,
        clip_idx: 0,
        algo: GenerativeAlgo::CellularAutomata {
            rule: 30,
            generations: 4,
        },
        seed: 1,
    }));
    assert_eq!(s.project.tracks[0].clips[0].steps.len(), markov_steps.len());

    // Voice-led harmonize updates chord_track and key_points + undo/redo
    assert!(s.apply(Command::HarmonizeTimeline {
        style: "idm-modal".to_string(),
        tonic: 2,
        bars: 4,
        seed: 42,
    }));
    assert!(!s.project.transport.chord_track.is_empty());
    assert_eq!(s.project.transport.key_points.len(), 1);
    assert_eq!(s.project.transport.key_points[0].root_note, 2);
    assert!(s.undo());
    assert!(s.project.transport.chord_track.is_empty());
    assert!(s.redo());
    assert!(!s.project.transport.chord_track.is_empty());

    // ThinAutomationLane removes collinear plain-linear points
    s.end_gesture();
    for beat in [0.0, 1.0, 2.0, 3.0, 4.0] {
        let val = if beat < 4.0 { 0.5 } else { 1.0 };
        s.apply(Command::UpsertAutomationPoint {
            track_id: tid,
            node_idx: None,
            param_id: "track.gain".to_string(),
            beat,
            value: val,
            curve: summoner_project::schema::AutomationCurve::Linear,
        });
        s.end_gesture();
    }
    let before = s.project.automation_lanes[0].events.len();
    assert_eq!(before, 5);
    assert!(s.apply(Command::ThinAutomationLane {
        track_id: tid,
        node_idx: None,
        param_id: "track.gain".to_string(),
        tolerance: 1e-4,
    }));
    assert_eq!(s.project.automation_lanes[0].events.len(), 3);
}

#[test]
fn drag_commands_coalesce_into_single_undo_step() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    let orig_loop = (s.project.loop_start_beat, s.project.loop_end_beat);
    let orig_tuning = (
        s.project.tracks[0].tuning_edo,
        s.project.tracks[0].tuning_root_hz,
    );
    let orig_transpose = s.project.tracks[0].midi_transpose;
    let orig_timing = (
        s.project.tracks[0].clips[0].start_beat,
        s.project.tracks[0].clips[0].step_division,
    );
    let orig_fx = (
        s.project.tracks[0].clips[0].fade_in,
        s.project.tracks[0].clips[0].fade_out,
        s.project.tracks[0].clips[0].is_reversed,
    );

    for (start, end) in [(1.0, 5.0), (2.0, 6.0), (3.0, 7.0)] {
        assert!(s.apply(Command::SetLoopRange { start, end }));
    }
    assert_eq!(s.undo_count(), 1);

    for (edo, root_hz) in [
        (Some(19), Some(432.0)),
        (Some(24), Some(436.0)),
        (Some(31), Some(442.0)),
    ] {
        assert!(s.apply(Command::SetTrackTuning {
            track_id: tid,
            edo,
            root_hz,
        }));
    }
    assert_eq!(s.undo_count(), 2);

    for semitones in [2, 5, -3] {
        assert!(s.apply(Command::SetTrackTranspose {
            track_id: tid,
            semitones,
        }));
    }
    assert_eq!(s.undo_count(), 3);

    for (start_beat, step_division) in [(1.0, 0.5), (2.0, 0.5), (4.0, 0.125)] {
        assert!(s.apply(Command::SetClipTiming {
            track_id: tid,
            clip_idx: 0,
            start_beat,
            step_division,
        }));
    }
    assert_eq!(s.undo_count(), 4);

    for (fade_in, fade_out, is_reversed) in
        [(0.5, 0.25, false), (1.0, 0.5, false), (1.5, 0.75, true)]
    {
        assert!(s.apply(Command::SetClipFx {
            track_id: tid,
            clip_idx: 0,
            fade_in,
            fade_out,
            is_reversed,
        }));
    }
    assert_eq!(s.undo_count(), 5);

    assert!(s.undo());
    assert!((s.project.tracks[0].clips[0].fade_in - orig_fx.0).abs() < 1e-6);
    assert!((s.project.tracks[0].clips[0].fade_out - orig_fx.1).abs() < 1e-6);
    assert_eq!(s.project.tracks[0].clips[0].is_reversed, orig_fx.2);

    assert!(s.undo());
    assert!((s.project.tracks[0].clips[0].start_beat - orig_timing.0).abs() < 1e-6);
    assert!((s.project.tracks[0].clips[0].step_division - orig_timing.1).abs() < 1e-6);

    assert!(s.undo());
    assert_eq!(s.project.tracks[0].midi_transpose, orig_transpose);

    assert!(s.undo());
    assert_eq!(s.project.tracks[0].tuning_edo, orig_tuning.0);
    assert_eq!(s.project.tracks[0].tuning_root_hz, orig_tuning.1);

    assert!(s.undo());
    assert!((s.project.loop_start_beat - orig_loop.0).abs() < 1e-6);
    assert!((s.project.loop_end_beat - orig_loop.1).abs() < 1e-6);
    assert!(!s.can_undo());
}

#[test]
fn device_reorder_duplicate_remove_remaps_all_bindings() {
    use summoner_project::schema::{
        AutomationCurve, AutomationEventConfig, AutomationLaneConfig, ModulationLinkMode,
    };

    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    let other_tid = s.project.tracks[1].id;

    assert!(s.apply(Command::ApplyDeviceChain {
        target: DeviceTarget::Track(tid),
        kinds: vec![
            "GainNode".to_string(),
            "BitcrusherNode".to_string(),
            "WavefolderNode".to_string(),
        ],
    }));
    assert!(s.apply(Command::ApplyDeviceChain {
        target: DeviceTarget::Track(other_tid),
        kinds: vec!["GainNode".to_string()],
    }));

    // Automation lanes covering: explicit node_idx, node.<idx>., n<idx>., both, track-level, other track
    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: tid,
        node_idx: Some(0),
        param_id: "gain".to_string(),
        beat: 0.0,
        value: 0.8,
        curve: AutomationCurve::Linear,
    }));
    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: tid,
        node_idx: None,
        param_id: "node.1.bit_depth".to_string(),
        beat: 0.0,
        value: 8.0,
        curve: AutomationCurve::Linear,
    }));
    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: tid,
        node_idx: None,
        param_id: "n2.drive".to_string(),
        beat: 0.0,
        value: 2.0,
        curve: AutomationCurve::Linear,
    }));
    s.project.automation_lanes.push(AutomationLaneConfig {
        param_id: "node.2.folds".to_string(),
        track_id: tid,
        node_idx: Some(2),
        events: vec![AutomationEventConfig::at_beat(0.0, 4.0)],
    });
    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: tid,
        node_idx: None,
        param_id: "track.gain".to_string(),
        beat: 0.0,
        value: 0.75,
        curve: AutomationCurve::Linear,
    }));
    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: other_tid,
        node_idx: Some(0),
        param_id: "gain".to_string(),
        beat: 0.0,
        value: 0.9,
        curve: AutomationCurve::Linear,
    }));

    // Modulation links on target track and other track
    assert!(s.apply(Command::SetParamModulation {
        dest_track_id: tid,
        dest_node_idx: 0,
        param_id: "gain".to_string(),
        source_track_id: Some(other_tid),
        min: 0.2,
        max: 1.0,
        depth: 0.5,
        inverted: false,
        mode: ModulationLinkMode::EnvelopeFollower,
    }));
    assert!(s.apply(Command::SetParamModulation {
        dest_track_id: tid,
        dest_node_idx: 2,
        param_id: "drive".to_string(),
        source_track_id: Some(other_tid),
        min: 1.0,
        max: 4.0,
        depth: 0.6,
        inverted: false,
        mode: ModulationLinkMode::EnvelopeFollower,
    }));
    assert!(s.apply(Command::SetParamModulation {
        dest_track_id: other_tid,
        dest_node_idx: 0,
        param_id: "gain".to_string(),
        source_track_id: Some(tid),
        min: 0.1,
        max: 1.0,
        depth: 0.4,
        inverted: false,
        mode: ModulationLinkMode::EnvelopeFollower,
    }));

    // Macro bindings on target track and other track
    assert!(s.apply(Command::AddMacro {
        name: "Shape".to_string(),
    }));
    assert!(s.apply(Command::BindMacroTarget {
        macro_idx: 0,
        track_id: tid,
        node_idx: 1,
        param_id: "bit_depth".to_string(),
        min: 2.0,
        max: 16.0,
        inverted: false,
    }));
    assert!(s.apply(Command::BindMacroTarget {
        macro_idx: 0,
        track_id: tid,
        node_idx: 2,
        param_id: "mix".to_string(),
        min: 0.0,
        max: 1.0,
        inverted: false,
    }));
    assert!(s.apply(Command::BindMacroTarget {
        macro_idx: 0,
        track_id: other_tid,
        node_idx: 0,
        param_id: "gain".to_string(),
        min: 0.0,
        max: 1.0,
        inverted: false,
    }));

    // MIDI mappings covering n<idx>.param, node.<idx>.param, track.gain, and other track
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 10,
        track_id: Some(tid),
        param_id: "n0.gain".to_string(),
        min_val: 0.0,
        max_val: 1.0,
    }));
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 11,
        track_id: Some(tid),
        param_id: "node.2.drive".to_string(),
        min_val: 1.0,
        max_val: 5.0,
    }));
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 12,
        track_id: Some(tid),
        param_id: "track.gain".to_string(),
        min_val: 0.0,
        max_val: 1.0,
    }));
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 13,
        track_id: Some(other_tid),
        param_id: "n0.gain".to_string(),
        min_val: 0.0,
        max_val: 1.0,
    }));

    // 1. Move WavefolderNode from 2 -> 0: [Wavefolder(0), Gain(1), Bitcrusher(2)]
    assert!(s.apply(Command::MoveDevice {
        target: DeviceTarget::Track(tid),
        from_idx: 2,
        to_idx: 0,
    }));
    assert_eq!(s.project.automation_lanes[0].node_idx, Some(1));
    assert_eq!(s.project.automation_lanes[1].param_id, "node.2.bit_depth");
    assert_eq!(s.project.automation_lanes[2].param_id, "n0.drive");
    assert_eq!(s.project.automation_lanes[3].node_idx, Some(0));
    assert_eq!(s.project.automation_lanes[3].param_id, "node.0.folds");
    assert_eq!(s.project.automation_lanes[4].param_id, "track.gain");
    assert_eq!(s.project.automation_lanes[5].node_idx, Some(0));
    assert_eq!(s.project.modulation_links[0].dest_node_idx, Some(1));
    assert_eq!(s.project.modulation_links[1].dest_node_idx, Some(0));
    assert_eq!(s.project.modulation_links[2].dest_node_idx, Some(0));
    assert_eq!(s.project.macro_bindings[0].targets[0].node_idx, Some(2));
    assert_eq!(s.project.macro_bindings[0].targets[1].node_idx, Some(0));
    assert_eq!(s.project.macro_bindings[0].targets[2].node_idx, Some(0));
    assert_eq!(s.project.midi_mappings[0].param_id, "n1.gain");
    assert_eq!(s.project.midi_mappings[1].param_id, "node.0.drive");
    assert_eq!(s.project.midi_mappings[2].param_id, "track.gain");
    assert_eq!(s.project.midi_mappings[3].param_id, "n0.gain");

    // 2. Move WavefolderNode from 0 -> 1: [Gain(0), Wavefolder(1), Bitcrusher(2)]
    assert!(s.apply(Command::MoveDevice {
        target: DeviceTarget::Track(tid),
        from_idx: 0,
        to_idx: 1,
    }));
    assert_eq!(s.project.automation_lanes[0].node_idx, Some(0));
    assert_eq!(s.project.automation_lanes[1].param_id, "node.2.bit_depth");
    assert_eq!(s.project.automation_lanes[2].param_id, "n1.drive");
    assert_eq!(s.project.automation_lanes[3].node_idx, Some(1));
    assert_eq!(s.project.automation_lanes[3].param_id, "node.1.folds");
    assert_eq!(s.project.modulation_links[0].dest_node_idx, Some(0));
    assert_eq!(s.project.modulation_links[1].dest_node_idx, Some(1));
    assert_eq!(s.project.macro_bindings[0].targets[0].node_idx, Some(2));
    assert_eq!(s.project.macro_bindings[0].targets[1].node_idx, Some(1));
    assert_eq!(s.project.midi_mappings[0].param_id, "n0.gain");
    assert_eq!(s.project.midi_mappings[1].param_id, "node.1.drive");

    // 3. Duplicate GainNode at 0: [Gain(0), Gain(1), Wavefolder(2), Bitcrusher(3)]
    assert!(s.apply(Command::DuplicateDevice {
        target: DeviceTarget::Track(tid),
        node_idx: 0,
    }));
    assert_eq!(s.project.automation_lanes[0].node_idx, Some(0));
    assert_eq!(s.project.automation_lanes[1].param_id, "node.3.bit_depth");
    assert_eq!(s.project.automation_lanes[2].param_id, "n2.drive");
    assert_eq!(s.project.automation_lanes[3].node_idx, Some(2));
    assert_eq!(s.project.automation_lanes[3].param_id, "node.2.folds");
    assert_eq!(s.project.modulation_links[0].dest_node_idx, Some(0));
    assert_eq!(s.project.modulation_links[1].dest_node_idx, Some(2));
    assert_eq!(s.project.macro_bindings[0].targets[0].node_idx, Some(3));
    assert_eq!(s.project.macro_bindings[0].targets[1].node_idx, Some(2));
    assert_eq!(s.project.midi_mappings[0].param_id, "n0.gain");
    assert_eq!(s.project.midi_mappings[1].param_id, "node.2.drive");

    // 4. Remove WavefolderNode at 2: [Gain(0), Gain(1), Bitcrusher(2)]
    assert!(s.apply(Command::RemoveDevice {
        target: DeviceTarget::Track(tid),
        node_idx: 2,
    }));
    assert_eq!(s.project.automation_lanes.len(), 4);
    assert_eq!(s.project.automation_lanes[0].node_idx, Some(0));
    assert_eq!(s.project.automation_lanes[1].param_id, "node.2.bit_depth");
    assert_eq!(s.project.automation_lanes[2].param_id, "track.gain");
    assert_eq!(s.project.automation_lanes[3].track_id, other_tid);
    assert_eq!(s.project.automation_lanes[3].node_idx, Some(0));

    assert_eq!(s.project.modulation_links.len(), 2);
    assert_eq!(s.project.modulation_links[0].dest_track_id, tid);
    assert_eq!(s.project.modulation_links[0].dest_node_idx, Some(0));
    assert_eq!(s.project.modulation_links[1].dest_track_id, other_tid);

    assert_eq!(s.project.macro_bindings[0].targets.len(), 2);
    assert_eq!(s.project.macro_bindings[0].targets[0].track_id, tid);
    assert_eq!(s.project.macro_bindings[0].targets[0].node_idx, Some(2));
    assert_eq!(s.project.macro_bindings[0].targets[1].track_id, other_tid);

    assert_eq!(s.project.midi_mappings.len(), 3);
    assert_eq!(s.project.midi_mappings[0].param_id, "n0.gain");
    assert_eq!(s.project.midi_mappings[1].param_id, "track.gain");
    assert_eq!(s.project.midi_mappings[2].track_id, Some(other_tid));
    assert_eq!(s.project.midi_mappings[2].param_id, "n0.gain");
}

#[test]
fn master_device_ops_remap_automation_lanes() {
    use summoner_project::schema::{AutomationEventConfig, AutomationLaneConfig};

    let mut s = Session::new(starter_project(), None);
    assert!(s.apply(Command::ApplyDeviceChain {
        target: DeviceTarget::Master,
        kinds: vec![
            "GainNode".to_string(),
            "BitcrusherNode".to_string(),
            "WavefolderNode".to_string(),
        ],
    }));
    // Structured node_idx, legacy master.node.<idx>.<param>, short master.<idx>.<param>,
    // combined node_idx + prefix, and master.gain (untouched)
    s.project.automation_lanes = vec![
        AutomationLaneConfig {
            track_id: 0,
            node_idx: Some(0),
            param_id: "gain".to_string(),
            events: vec![AutomationEventConfig::at_beat(0.0, 0.8)],
        },
        AutomationLaneConfig {
            track_id: 0,
            node_idx: None,
            param_id: "master.node.1.gain".to_string(),
            events: vec![AutomationEventConfig::at_beat(0.0, 0.5)],
        },
        AutomationLaneConfig {
            track_id: 0,
            node_idx: None,
            param_id: "master.2.drive".to_string(),
            events: vec![AutomationEventConfig::at_beat(0.0, 2.0)],
        },
        AutomationLaneConfig {
            track_id: 0,
            node_idx: Some(2),
            param_id: "master.node.2.folds".to_string(),
            events: vec![AutomationEventConfig::at_beat(0.0, 3.0)],
        },
        AutomationLaneConfig {
            track_id: 0,
            node_idx: None,
            param_id: "master.gain".to_string(),
            events: vec![AutomationEventConfig::at_beat(0.0, 1.0)],
        },
    ];

    // Move 2 -> 0: [Wavefolder(0), Gain(1), Bitcrusher(2)]
    assert!(s.apply(Command::MoveDevice {
        target: DeviceTarget::Master,
        from_idx: 2,
        to_idx: 0,
    }));
    assert_eq!(s.project.automation_lanes[0].node_idx, Some(1));
    assert_eq!(s.project.automation_lanes[1].param_id, "master.node.2.gain");
    assert_eq!(s.project.automation_lanes[2].param_id, "master.0.drive");
    assert_eq!(s.project.automation_lanes[3].node_idx, Some(0));
    assert_eq!(
        s.project.automation_lanes[3].param_id,
        "master.node.0.folds"
    );
    assert_eq!(s.project.automation_lanes[4].param_id, "master.gain");

    // Duplicate 0: [Wavefolder(0), Wavefolder(1), Gain(2), Bitcrusher(3)]
    assert!(s.apply(Command::DuplicateDevice {
        target: DeviceTarget::Master,
        node_idx: 0,
    }));
    assert_eq!(s.project.automation_lanes[0].node_idx, Some(2));
    assert_eq!(s.project.automation_lanes[1].param_id, "master.node.3.gain");
    assert_eq!(s.project.automation_lanes[2].param_id, "master.0.drive");
    assert_eq!(s.project.automation_lanes[3].node_idx, Some(0));
    assert_eq!(
        s.project.automation_lanes[3].param_id,
        "master.node.0.folds"
    );
    assert_eq!(s.project.automation_lanes[4].param_id, "master.gain");

    // Remove 3 (Bitcrusher) -> drops legacy master.node.3.gain
    assert!(s.apply(Command::RemoveDevice {
        target: DeviceTarget::Master,
        node_idx: 3,
    }));
    assert_eq!(s.project.automation_lanes.len(), 4);
    assert!(s
        .project
        .automation_lanes
        .iter()
        .all(|l| !l.param_id.contains("master.node.3")));

    // Remove 0 (Wavefolder) -> drops structured node_idx=0 and master.0.drive; shifts Gain 2 -> 1
    assert!(s.apply(Command::RemoveDevice {
        target: DeviceTarget::Master,
        node_idx: 0,
    }));
    assert_eq!(s.project.automation_lanes.len(), 2);
    assert_eq!(s.project.automation_lanes[0].node_idx, Some(1));
    assert_eq!(s.project.automation_lanes[0].param_id, "gain");
    assert_eq!(s.project.automation_lanes[1].param_id, "master.gain");
}

#[test]
fn track_device_ops_remap_sidechain_routes() {
    use summoner_project::schema::SidechainRouteConfig;

    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    let src_tid = s.project.tracks[1].id;
    assert!(s.apply(Command::ApplyDeviceChain {
        target: DeviceTarget::Track(tid),
        kinds: vec![
            "GainNode".to_string(),
            "CompressorNode".to_string(),
            "FilterSVF".to_string(),
        ],
    }));
    s.project.sidechain_routes = vec![
        SidechainRouteConfig {
            source_track_id: src_tid,
            dest_track_id: tid,
            dest_node_idx: Some(1),
            ..Default::default()
        },
        SidechainRouteConfig {
            source_track_id: src_tid,
            dest_track_id: tid,
            dest_node_idx: Some(2),
            ..Default::default()
        },
        SidechainRouteConfig {
            source_track_id: src_tid,
            dest_track_id: tid,
            dest_node_idx: None,
            ..Default::default()
        },
        SidechainRouteConfig {
            source_track_id: tid,
            dest_track_id: src_tid,
            dest_node_idx: Some(1),
            ..Default::default()
        },
    ];

    // Move 2 -> 0: [FilterSVF(0), Gain(1), Compressor(2)]
    assert!(s.apply(Command::MoveDevice {
        target: DeviceTarget::Track(tid),
        from_idx: 2,
        to_idx: 0,
    }));
    assert_eq!(s.project.sidechain_routes[0].dest_node_idx, Some(2));
    assert_eq!(s.project.sidechain_routes[1].dest_node_idx, Some(0));
    assert_eq!(s.project.sidechain_routes[2].dest_node_idx, None);
    assert_eq!(s.project.sidechain_routes[3].dest_node_idx, Some(1));

    // Remove 0 (FilterSVF): drops route targeting 0, shifts Compressor 2 -> 1
    assert!(s.apply(Command::RemoveDevice {
        target: DeviceTarget::Track(tid),
        node_idx: 0,
    }));
    assert_eq!(s.project.sidechain_routes.len(), 3);
    assert_eq!(s.project.sidechain_routes[0].dest_track_id, tid);
    assert_eq!(s.project.sidechain_routes[0].dest_node_idx, Some(1));
    assert_eq!(s.project.sidechain_routes[1].dest_track_id, tid);
    assert_eq!(s.project.sidechain_routes[1].dest_node_idx, None);
    assert_eq!(s.project.sidechain_routes[2].dest_track_id, src_tid);
    assert_eq!(s.project.sidechain_routes[2].dest_node_idx, Some(1));
}

#[test]
fn apply_midi_cc_master_nodes_master_gain_and_track_send_level() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;

    // Add a master GainNode and a return track for send testing.
    assert!(s.apply(Command::AddDevice {
        target: DeviceTarget::Master,
        kind: "GainNode".to_string(),
    }));
    assert_eq!(s.project.master_nodes.len(), 1);
    assert!(s.apply(Command::AddReturnTrack {
        name: "Reverb Ret".to_string(),
        effect_kind: "EffectReverb".to_string(),
    }));
    let ret_id = s.project.tracks.last().unwrap().id;

    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 20,
        track_id: None,
        param_id: "master.node.0.gain".to_string(),
        min_val: 0.0,
        max_val: 1.0,
    }));
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 21,
        track_id: None,
        param_id: "master.0.gain".to_string(),
        min_val: 0.0,
        max_val: 1.0,
    }));
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 22,
        track_id: None,
        param_id: "master.gain".to_string(),
        min_val: -24.0,
        max_val: 12.0,
    }));
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 23,
        track_id: Some(tid),
        param_id: "track.send_level".to_string(),
        min_val: 0.0,
        max_val: 1.0,
    }));
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 24,
        track_id: None,
        param_id: "master.node.abc.gain".to_string(),
        min_val: 0.0,
        max_val: 1.0,
    }));

    // master.node.0.<param>
    assert!(crate::session_routing::apply_midi_cc(&mut s, 0, 20, 64));
    let g1 = s.project.master_nodes[0]
        .params
        .get("gain")
        .copied()
        .unwrap_or(0.0);
    assert!((g1 - (64.0 / 127.0)).abs() < 1e-3);

    // master.0.<param>
    assert!(crate::session_routing::apply_midi_cc(&mut s, 0, 21, 127));
    let g2 = s.project.master_nodes[0]
        .params
        .get("gain")
        .copied()
        .unwrap_or(0.0);
    assert!((g2 - 1.0).abs() < 1e-4);

    // master.gain with dB range (-24..=12)
    assert!(crate::session_routing::apply_midi_cc(&mut s, 0, 22, 127));
    assert!((s.project.transport.master_trim_db - 12.0).abs() < 1e-4);
    assert!(crate::session_routing::apply_midi_cc(&mut s, 0, 22, 0));
    assert!((s.project.transport.master_trim_db - (-24.0)).abs() < 1e-4);

    // master.gain with linear range (0.0..=1.5) matching automation_view
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 22,
        track_id: None,
        param_id: "master.gain".to_string(),
        min_val: 0.0,
        max_val: 1.5,
    }));
    assert!(crate::session_routing::apply_midi_cc(&mut s, 0, 22, 127));
    assert!((s.project.transport.master_trim_db - 20.0 * 1.5f32.log10()).abs() < 1e-3);
    assert!(crate::session_routing::apply_midi_cc(&mut s, 0, 22, 0));
    assert!((s.project.transport.master_trim_db - (-36.0)).abs() < 1e-3);

    // track.send_level routes to first return track via Command::SetTrackSend
    assert!(crate::session_routing::apply_midi_cc(&mut s, 0, 23, 127));
    let send = s.project.tracks[0]
        .sends
        .iter()
        .find(|se| se.target_track_id == ret_id)
        .expect("send created on track 0");
    assert!((send.amount - 1.0).abs() < 1e-4);
    assert!(crate::session_routing::apply_midi_cc(&mut s, 0, 23, 0));
    assert!(s.project.tracks[0].sends.is_empty());

    // Malformed master node index is ignored safely
    assert!(!crate::session_routing::apply_midi_cc(&mut s, 0, 24, 127));
}

#[test]
fn set_device_sample_path_undo_redo_and_graph_runner() {
    let mut s = Session::new(crate::session_starter::starter_project(), None);
    let tid = s.project.tracks[0].id;
    s.apply(Command::AddDevice {
        target: DeviceTarget::Track(tid),
        kind: "MultiSamplerNode".to_string(),
    });
    let node_idx = s.project.tracks[0].nodes.len() - 1;
    assert!(s.project.tracks[0].nodes[node_idx].plugin_state.is_none());

    s.apply(Command::SetDeviceSamplePath {
        target: DeviceTarget::Track(tid),
        node_idx,
        path: Some("samples/piano.sfz".to_string()),
    });
    let ps = s.project.tracks[0].nodes[node_idx]
        .plugin_state
        .as_ref()
        .expect("plugin_state should be set");
    assert_eq!(ps.plugin_name, "piano.sfz");
    assert_eq!(ps.format, "sample_bank");
    assert_eq!(ps.plugin_path, "samples/piano.sfz");

    let _runner = summoner_engine::GraphRunner::new(&s.project);

    s.undo();
    assert!(s.project.tracks[0].nodes[node_idx].plugin_state.is_none());
    s.redo();
    assert!(s.project.tracks[0].nodes[node_idx].plugin_state.is_some());

    s.apply(Command::SetDeviceSamplePath {
        target: DeviceTarget::Track(tid),
        node_idx,
        path: None,
    });
    assert!(s.project.tracks[0].nodes[node_idx].plugin_state.is_none());
}

#[test]
fn sprint20_fine_tune_k_system_locators_punch_scl_split_layers_and_sc_audition() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    let tid2 = s.project.tracks[1].id;

    // 1. fine_tune_cents
    assert!(s.apply(Command::SetTrackFineTuneCents {
        track_id: tid,
        cents: 27.5,
    }));
    assert!((s.project.tracks[0].fine_tune_cents - 27.5).abs() < 1e-4);

    // 2. k_system_scale
    assert!(s.apply(Command::SetKSystemScale(Some("k-14".to_string()))));
    assert_eq!(s.project.k_system_scale.as_deref(), Some("K-14"));
    assert_eq!(
        crate::catalog::parse_k_system_scale(s.project.k_system_scale.as_deref()),
        Some(crate::catalog::KSystemScale::K14)
    );

    // 3. locators A/B & punch in/out recording gate
    assert!(s.apply(Command::SetLocators {
        locator_a: Some(2.0),
        locator_b: Some(6.0),
    }));
    assert_eq!(s.project.locator_a_beat, Some(2.0));
    assert_eq!(s.project.locator_b_beat, Some(6.0));
    assert!(s.apply(Command::SetPunchRange {
        punch_in: Some(1.0),
        punch_out: Some(3.0),
    }));
    assert!(!crate::session_clips::record_live_note_into_clip(
        &mut s, tid, 0, 0.5, 60, 0.8
    ));
    assert!(!crate::session_clips::record_live_note_into_clip(
        &mut s, tid, 0, 3.0, 60, 0.8
    ));
    assert!(crate::session_clips::record_live_note_into_clip(
        &mut s, tid, 0, 1.5, 64, 0.9
    ));

    // 4. project.tuning_file
    assert!(s.apply(Command::SetProjectTuningFile(Some(
        "scales/19-edo.scl".to_string()
    ))));
    assert_eq!(
        crate::catalog::active_track_tuning_label(None, None, s.project.tuning_file.as_deref()),
        "Proj: 19-edo.scl"
    );

    // 5. split_key & layer_target_ids + undo/redo + remove pruning
    assert!(s.apply(Command::SetTrackSplitAndLayers {
        track_id: tid,
        split_key: Some(60),
        layer_target_ids: vec![tid, tid2, tid2, 999999],
    }));
    assert_eq!(s.project.tracks[0].split_key, Some(60));
    assert_eq!(s.project.tracks[0].layer_target_ids, vec![tid2]);
    let _runner = summoner_engine::GraphRunner::new(&s.project);
    s.undo();
    assert!(s.project.tracks[0].split_key.is_none());
    s.redo();
    assert_eq!(s.project.tracks[0].layer_target_ids, vec![tid2]);

    // 6. sidechain_audition syncs with sidechain_routes
    assert!(s.apply(Command::SetTrackSidechain {
        dest_track_id: tid,
        source_track_id: Some(tid2),
        threshold_db: -18.0,
        ratio: 4.0,
        release_ms: 100.0,
        route_to_aux_input: false,
    }));
    assert_eq!(s.project.tracks[0].sidechain_source_track_id, Some(tid2));
    assert!(s.apply(Command::ToggleTrackSidechainAudition { track_id: tid }));
    assert!(s.project.tracks[0].sidechain_audition);

    // Removing tid2 prunes layer_target_ids and resets sidechain_audition
    assert!(s.apply(Command::RemoveTrack { track_id: tid2 }));
    let src_after = s.project.tracks.iter().find(|t| t.id == tid).unwrap();
    assert!(src_after.layer_target_ids.is_empty());
    assert!(src_after.sidechain_source_track_id.is_none());
    assert!(!src_after.sidechain_audition);
}
