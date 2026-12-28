// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Milestone 36+ session unit tests separated from `session_tests_ext.rs`.

use super::*;
use crate::catalog;
use crate::command::DeviceTarget;
use summoner_core::node::ProcessContext;
use summoner_engine::GraphRunner;

#[test]
fn master_chain_presets_and_duplicate_clip_to_next_bar() {
    let mut s = Session::new(starter_project(), None);
    let preset = &catalog::QUICK_MASTER_CHAINS[0];
    assert!(s.apply(Command::ApplyDeviceChain {
        target: DeviceTarget::Master,
        kinds: preset.kinds.iter().map(|k| (*k).to_string()).collect(),
    }));
    assert_eq!(s.project.master_nodes.len(), preset.kinds.len());
    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);

    assert!(s.apply(Command::ReplaceDeviceNodes {
        target: DeviceTarget::Master,
        nodes: Vec::new(),
    }));
    assert!(s.project.master_nodes.is_empty());

    // 4/4: 16-step * 0.25-beat clip at beat 0.0 -> copy placed at beat 4.0
    let tid = s.project.tracks[0].id;
    let src_len = s.project.tracks[0].clips[0].steps.len();
    assert!(s.apply(Command::DuplicateClipToNextBar {
        track_id: tid,
        clip_idx: 0,
    }));
    assert_eq!(s.project.tracks[0].clips.len(), 2);
    assert!((s.project.tracks[0].clips[1].start_beat - 4.0).abs() < 1e-6);
    assert_eq!(s.project.tracks[0].clips[1].steps.len(), src_len);

    // 3/4: 4-beat clip starting at 0.0 snaps end (4.0) up to next bar (6.0)
    assert!(s.apply(Command::SetTimeSignature("3/4".to_string())));
    assert!(s.apply(Command::DuplicateClipToNextBar {
        track_id: tid,
        clip_idx: 0,
    }));
    assert_eq!(s.project.tracks[0].clips.len(), 3);
    assert!((s.project.tracks[0].clips[1].start_beat - 6.0).abs() < 1e-6);

    assert!(s.undo());
    assert_eq!(s.project.tracks[0].clips.len(), 2);
    assert!(s.redo());
    assert_eq!(s.project.tracks[0].clips.len(), 3);
}

#[test]
fn audio_clip_elastic_warp_and_formant() {
    use summoner_project::audio_clip::ClipWarpMode;
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::ImportAudioClip {
        track_id: tid,
        name: "Loop".to_string(),
        file_path: "test_loop.wav".to_string(),
        start_beat: 0.0,
        duration_beats: 4.0,
    }));
    assert!(s.apply(Command::SetAudioClipWarp {
        track_id: tid,
        clip_idx: 0,
        warp_enabled: true,
        warp_mode: ClipWarpMode::SpectralIdm,
        formant_shift_semitones: 25.0, // clamped to 12.0
        warp_grain_ms: 400.0,          // clamped to 200.0
        warp_flux: 2.0,                // clamped to 1.0
    }));
    let ac = &s.project.tracks[0].audio_clips[0];
    assert!(ac.warp_enabled);
    assert_eq!(ac.warp_mode, ClipWarpMode::SpectralIdm);
    assert!((ac.formant_shift_semitones - 12.0).abs() < 1e-4);
    assert!((ac.warp_grain_ms - 200.0).abs() < 1e-4);
    assert!((ac.warp_flux - 1.0).abs() < 1e-4);

    // Coalesces consecutive drags on the same clip
    assert!(s.apply(Command::SetAudioClipWarp {
        track_id: tid,
        clip_idx: 0,
        warp_enabled: true,
        warp_mode: ClipWarpMode::Texture,
        formant_shift_semitones: -3.5,
        warp_grain_ms: 42.0,
        warp_flux: 0.4,
    }));
    assert!(s.undo());
    assert!(!s.project.tracks[0].audio_clips[0].warp_enabled);
    assert!(s.redo());
    let ac = &s.project.tracks[0].audio_clips[0];
    assert_eq!(ac.warp_mode, ClipWarpMode::Texture);
    assert!((ac.formant_shift_semitones + 3.5).abs() < 1e-4);

    let _runner = GraphRunner::new(&s.project);
}

#[test]
fn timeline_key_changes_and_tempo_map() {
    let mut s = Session::new(starter_project(), None);
    // Key points: unsorted insert + same-beat overwrite + sort order
    assert!(s.apply(Command::UpsertKeyPoint {
        beat: 8.0,
        root_note: 5,
        scale_type: "Lydian".to_string(),
    }));
    assert!(s.apply(Command::UpsertKeyPoint {
        beat: 0.0,
        root_note: 0,
        scale_type: "Minor".to_string(),
    }));
    assert_eq!(s.project.transport.key_points.len(), 2);
    assert_eq!(s.project.transport.key_points[0].beat, 0.0);
    assert!(s.apply(Command::UpsertKeyPoint {
        beat: 8.0,
        root_note: 7,
        scale_type: "Dorian".to_string(),
    }));
    assert_eq!(s.project.transport.key_points.len(), 2);
    assert_eq!(s.project.transport.key_points[1].root_note, 7);

    // Tempo points: clamping, jump & ramp, sort order
    assert!(s.apply(Command::UpsertTempoPoint {
        beat: 12.0,
        bpm: 999.0, // clamped to 300.0
        ramp_length_beats: 4.0,
    }));
    assert!(s.apply(Command::UpsertTempoPoint {
        beat: 4.0,
        bpm: 10.0, // clamped to 20.0
        ramp_length_beats: 0.0,
    }));
    assert_eq!(s.project.transport.tempo_points.len(), 2);
    assert_eq!(s.project.transport.tempo_points[0].curve, "jump");
    assert!((s.project.transport.tempo_points[0].bpm - 20.0).abs() < 1e-4);
    assert_eq!(s.project.transport.tempo_points[1].curve, "ramp");
    assert_eq!(s.project.transport.tempo_points[1].target_bpm, Some(300.0));
    assert!((s.project.transport.tempo_points[1].bpm - 120.0).abs() < 1e-4);

    // Live GraphRunner schedules with both key_points & tempo_points
    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);

    assert!(s.apply(Command::RemoveKeyPoint { index: 0 }));
    assert_eq!(s.project.transport.key_points.len(), 1);
    assert!(s.apply(Command::ClearKeyPoints));
    assert!(s.project.transport.key_points.is_empty());
    assert!(s.undo());
    assert_eq!(s.project.transport.key_points.len(), 1);

    assert!(s.apply(Command::RemoveTempoPoint { index: 0 }));
    assert_eq!(s.project.transport.tempo_points.len(), 1);
    assert!(s.apply(Command::ClearTempoPoints));
    assert!(s.project.transport.tempo_points.is_empty());
    assert!(s.undo());
    assert_eq!(s.project.transport.tempo_points.len(), 1);
}

#[test]
fn audio_clip_reverse_mute_pan_and_fades() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::ImportAudioClip {
        track_id: tid,
        name: "Vox".to_string(),
        file_path: "vox.wav".to_string(),
        start_beat: 0.0,
        duration_beats: 4.0,
    }));
    assert!(s.apply(Command::SetAudioClipPlayback {
        track_id: tid,
        clip_idx: 0,
        pan: 2.5,            // clamped to 1.0
        fade_in_beats: 9.0,  // clamped to 4.0
        fade_out_beats: -1., // clamped to 0.0
        is_reversed: true,
        muted: false,
    }));
    let ac = &s.project.tracks[0].audio_clips[0];
    assert!((ac.pan - 1.0).abs() < 1e-4);
    assert!((ac.fade_in_beats - 4.0).abs() < 1e-6);
    assert!(ac.fade_out_beats.abs() < 1e-6);
    assert!(ac.is_reversed);
    assert!(!ac.muted);

    // Coalesces consecutive edits on same clip
    assert!(s.apply(Command::SetAudioClipPlayback {
        track_id: tid,
        clip_idx: 0,
        pan: -0.5,
        fade_in_beats: 0.5,
        fade_out_beats: 0.25,
        is_reversed: true,
        muted: true,
    }));
    assert!(s.undo());
    assert!(!s.project.tracks[0].audio_clips[0].is_reversed);
    assert!(s.redo());
    assert!(s.project.tracks[0].audio_clips[0].muted);

    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);
}

#[test]
fn input_monitoring_and_clip_time_stretch() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::ToggleTrackInputMonitoring { track_id: tid }));
    assert!(s.project.tracks[0].input_monitoring);
    assert!(s.undo());
    assert!(!s.project.tracks[0].input_monitoring);
    assert!(s.redo());
    assert!(s.project.tracks[0].input_monitoring);

    // Rejected on non-audio structural tracks
    assert!(s.apply(Command::AddBusTrack {
        name: "Bus".to_string(),
    }));
    let bus_id = s.project.tracks.last().unwrap().id;
    assert!(!s.apply(Command::ToggleTrackInputMonitoring { track_id: bus_id }));

    // Clip time stretch clamping, coalescing & undo/redo
    assert!(s.apply(Command::SetClipTimeStretch {
        track_id: tid,
        clip_idx: 0,
        time_stretch: 9.0, // clamped to 4.0
    }));
    assert!((s.project.tracks[0].clips[0].time_stretch - 4.0).abs() < 1e-4);
    assert!(s.apply(Command::SetClipTimeStretch {
        track_id: tid,
        clip_idx: 0,
        time_stretch: 0.5,
    }));
    assert!((s.project.tracks[0].clips[0].time_stretch - 0.5).abs() < 1e-4);
    assert!(s.undo());
    assert!((s.project.tracks[0].clips[0].time_stretch - 1.0).abs() < 1e-4);
    assert!(s.redo());
    assert!((s.project.tracks[0].clips[0].time_stretch - 0.5).abs() < 1e-4);

    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);
}

#[test]
fn harmony_tuning_automation_and_mpe_pitch_curves() {
    use summoner_project::harmony_lane::MpePitchPoint;
    use summoner_project::schema::AutomationCurve;
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    for (param_id, val) in [
        ("track.root_note", 7.0),
        ("track.scale", 2.0),
        ("track.tuning_edo", 19.0),
        ("track.tuning_root_hz", 432.0),
    ] {
        assert!(s.apply(Command::UpsertAutomationPoint {
            track_id: tid,
            node_idx: None,
            param_id: param_id.to_string(),
            beat: 0.0,
            value: val,
            curve: AutomationCurve::Linear,
        }));
    }
    // Unsorted + out-of-range MPE points are clamped & sorted
    assert!(s.apply(Command::SetStepMpeCurve {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        points: vec![
            MpePitchPoint {
                time_norm: 1.5,
                semitones: 36.0,
            },
            MpePitchPoint {
                time_norm: -0.2,
                semitones: -30.0,
            },
        ],
    }));
    let curve = &s.project.tracks[0].clips[0].steps[0].mpe_pitch_curve;
    assert_eq!(curve.len(), 2);
    assert!((curve[0].time_norm - 0.0).abs() < 1e-5);
    assert!((curve[0].semitones + 24.0).abs() < 1e-4);
    assert!((curve[1].time_norm - 1.0).abs() < 1e-5);
    assert!((curve[1].semitones - 24.0).abs() < 1e-4);

    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);

    assert!(s.undo());
    assert!(s.project.tracks[0].clips[0].steps[0]
        .mpe_pitch_curve
        .is_empty());
    assert!(s.redo());
    assert_eq!(
        s.project.tracks[0].clips[0].steps[0].mpe_pitch_curve.len(),
        2
    );
}

#[test]
fn audio_clip_loop_and_fade_curves() {
    use summoner_project::audio_clip::FadeCurve;
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::ImportAudioClip {
        track_id: tid,
        name: "Break".to_string(),
        file_path: "break.wav".to_string(),
        start_beat: 0.0,
        duration_beats: 4.0,
    }));
    assert!(s.apply(Command::SetAudioClipLoopAndCurves {
        track_id: tid,
        clip_idx: 0,
        loop_enabled: true,
        loop_length_beats: 500.0, // clamped to 256.0
        fade_in_curve: FadeCurve::SCurve,
        fade_out_curve: FadeCurve::Exponential,
    }));
    let ac = &s.project.tracks[0].audio_clips[0];
    assert!(ac.loop_enabled);
    assert!((ac.loop_length_beats - 256.0).abs() < 1e-6);
    assert_eq!(ac.fade_in_curve, FadeCurve::SCurve);
    assert_eq!(ac.fade_out_curve, FadeCurve::Exponential);

    assert!(s.apply(Command::SetAudioClipLoopAndCurves {
        track_id: tid,
        clip_idx: 0,
        loop_enabled: true,
        loop_length_beats: 2.0,
        fade_in_curve: FadeCurve::Logarithmic,
        fade_out_curve: FadeCurve::Logarithmic,
    }));
    assert!(s.undo());
    assert!(!s.project.tracks[0].audio_clips[0].loop_enabled);
    assert!(s.redo());
    assert_eq!(
        s.project.tracks[0].audio_clips[0].fade_in_curve,
        FadeCurve::Logarithmic
    );
    let _runner = GraphRunner::new(&s.project);
}

#[test]
fn meter_points_and_clip_gain_pitch() {
    let mut s = Session::new(starter_project(), None);
    // Out-of-order insert + invalid denominator fallback + overwrite
    assert!(s.apply(Command::UpsertMeterPoint {
        beat: 8.0,
        numerator: 7,
        denominator: 8,
    }));
    assert!(s.apply(Command::UpsertMeterPoint {
        beat: 0.0,
        numerator: 20,  // clamped to 16
        denominator: 5, // normalized to 4
    }));
    let mps = &s.project.transport.meter_points;
    assert_eq!(mps.len(), 2);
    assert_eq!(mps[0].beat, 0.0);
    assert_eq!(mps[0].numerator, 16);
    assert_eq!(mps[0].denominator, 4);
    assert_eq!(mps[1].beat, 8.0);
    assert_eq!(mps[1].numerator, 7);
    assert_eq!(mps[1].denominator, 8);

    // Non-destructive clip gain & pitch offset clamping + coalescing
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::SetClipGainAndPitch {
        track_id: tid,
        clip_idx: 0,
        gain: 5.0,          // clamped to 2.0
        pitch_offset: -40., // clamped to -24.0
    }));
    let clip = &s.project.tracks[0].clips[0];
    assert!((clip.gain - 2.0).abs() < 1e-4);
    assert!((clip.pitch_offset + 24.0).abs() < 1e-4);
    assert!(s.apply(Command::SetClipGainAndPitch {
        track_id: tid,
        clip_idx: 0,
        gain: 0.65,
        pitch_offset: 7.0,
    }));
    assert!(s.undo());
    assert!((s.project.tracks[0].clips[0].gain - 1.0).abs() < 1e-4);
    assert!(s.redo());
    assert!((s.project.tracks[0].clips[0].pitch_offset - 7.0).abs() < 1e-4);

    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);

    assert!(s.apply(Command::RemoveMeterPoint { index: 0 }));
    assert_eq!(s.project.transport.meter_points.len(), 1);
    assert!(s.apply(Command::ClearMeterPoints));
    assert!(s.project.transport.meter_points.is_empty());
    assert!(s.undo());
    assert_eq!(s.project.transport.meter_points.len(), 1);
}

#[test]
fn midi_cc_mappings_apply_and_pruning() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::AddMacro {
        name: "Wobble".to_string(),
    }));
    // Add a second device so we can test index shifting on remove
    assert!(s.apply(Command::AddDevice {
        target: DeviceTarget::Track(tid),
        kind: "FilterNode".to_string(),
    }));
    let target_node_idx = s.project.tracks[0].nodes.len() - 1;

    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 74,
        track_id: Some(tid),
        param_id: format!("n{target_node_idx}.cutoff"),
        min_val: 100.0,
        max_val: 2100.0,
    }));
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 0, // Omni
        cc: 7,
        track_id: Some(tid),
        param_id: "track.gain".to_string(),
        min_val: 0.0,
        max_val: 1.0,
    }));
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 1,
        cc: 1,
        track_id: None,
        param_id: "macro.Wobble".to_string(),
        min_val: 0.0,
        max_val: 1.0,
    }));

    // Wrong channel does not trigger channel-specific mapping
    assert!(!crate::session_routing::apply_midi_cc(&mut s, 1, 74, 127));
    // Matching channel 0 (1-based ch 1) sets param to midpoint (~1100.0)
    assert!(crate::session_routing::apply_midi_cc(&mut s, 0, 74, 64));
    let cutoff = s.project.tracks[0].nodes[target_node_idx]
        .params
        .get("cutoff")
        .copied()
        .unwrap_or(0.0);
    assert!((cutoff - 1107.874).abs() < 2.0);
    // Omni CC 7 drives track.gain
    assert!(crate::session_routing::apply_midi_cc(&mut s, 5, 7, 127));
    assert!((s.project.tracks[0].gain - 1.0).abs() < 1e-4);
    // Macro CC 1 drives Wobble macro
    assert!(crate::session_routing::apply_midi_cc(&mut s, 0, 1, 127));
    assert!((s.project.macro_bindings[0].value - 1.0).abs() < 1e-4);

    // Removing device 0 shifts n<idx>.cutoff index down by 1
    if target_node_idx > 0 {
        assert!(s.apply(Command::RemoveDevice {
            target: DeviceTarget::Track(tid),
            node_idx: 0,
        }));
        let expected_param = format!("n{}.cutoff", target_node_idx - 1);
        assert!(s
            .project
            .midi_mappings
            .iter()
            .any(|m| m.param_id == expected_param));
    }

    // Removing track prunes its track-scoped MIDI mappings while keeping master/macro ones
    assert!(s.apply(Command::RemoveTrack { track_id: tid }));
    assert!(s
        .project
        .midi_mappings
        .iter()
        .all(|m| m.track_id != Some(tid)));
    assert!(s
        .project
        .midi_mappings
        .iter()
        .any(|m| m.param_id == "macro.Wobble"));
}

#[test]
fn audio_clip_stretch_and_offset() {
    let mut s = Session::new(starter_project(), None);
    s.project.transport.sample_rate = 44_100;
    s.project.transport.bpm = 120.0;
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::ImportAudioClip {
        track_id: tid,
        name: "Pad".to_string(),
        file_path: "pad.wav".to_string(),
        start_beat: 0.0,
        duration_beats: 4.0,
    }));
    // 1 beat @ 120 BPM, 44.1 kHz = 22,050 frames
    assert!(s.apply(Command::SetAudioClipStretchAndOffset {
        track_id: tid,
        clip_idx: 0,
        time_stretch_ratio: 9.0, // clamped to 4.0
        offset_beats: 1.0,
    }));
    let ac = &s.project.tracks[0].audio_clips[0];
    assert!((ac.time_stretch_ratio - 4.0).abs() < 1e-4);
    assert_eq!(ac.offset_frames, 22_050);

    // Coalesces consecutive edits on the same clip
    assert!(s.apply(Command::SetAudioClipStretchAndOffset {
        track_id: tid,
        clip_idx: 0,
        time_stretch_ratio: 0.5,
        offset_beats: 2.0,
    }));
    assert!(s.undo());
    assert!((s.project.tracks[0].audio_clips[0].time_stretch_ratio - 1.0).abs() < 1e-4);
    assert_eq!(s.project.tracks[0].audio_clips[0].offset_frames, 0);
    assert!(s.redo());
    assert_eq!(s.project.tracks[0].audio_clips[0].offset_frames, 44_100);
    let _runner = GraphRunner::new(&s.project);
}

#[test]
fn piano_roll_gate_and_step_mute_parity() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    let initial_gate = s.project.tracks[0].clips[0].steps[0].gate;
    assert!(s.apply(Command::SetStepGate {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        gate: 3.0, // clamped to 1.0
    }));
    assert!((s.project.tracks[0].clips[0].steps[0].gate - 1.0).abs() < 1e-4);
    assert!(s.apply(Command::SetStepGate {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        gate: 0.25,
    }));
    assert!(s.undo());
    assert!((s.project.tracks[0].clips[0].steps[0].gate - initial_gate).abs() < 1e-4);
    assert!(s.redo());
    assert!((s.project.tracks[0].clips[0].steps[0].gate - 0.25).abs() < 1e-4);

    assert!(s.apply(Command::ToggleStepMute {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
    }));
    assert!(s.project.tracks[0].clips[0].steps[0].muted);
    assert!(s.undo());
    assert!(!s.project.tracks[0].clips[0].steps[0].muted);
}

#[test]
fn macro_rename_remove_updates_midi_mappings() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::AddMacro {
        name: "Filter".to_string(),
    }));
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 0,
        cc: 16,
        track_id: None,
        param_id: "macro.Filter".to_string(),
        min_val: 0.0,
        max_val: 1.0,
    }));
    assert!(s.apply(Command::RenameMacro {
        macro_idx: 0,
        name: "Tone".to_string(),
    }));
    assert!(s
        .project
        .midi_mappings
        .iter()
        .any(|m| m.param_id == "macro.Tone"));
    assert!(s
        .project
        .midi_mappings
        .iter()
        .all(|m| m.param_id != "macro.Filter"));

    // Pan MIDI CC mapping drives track.pan
    assert!(s.apply(Command::UpsertMidiMapping {
        channel: 0,
        cc: 10,
        track_id: Some(tid),
        param_id: "track.pan".to_string(),
        min_val: -1.0,
        max_val: 1.0,
    }));
    assert!(crate::session_routing::apply_midi_cc(&mut s, 0, 10, 0));
    assert!((s.project.tracks[0].pan + 1.0).abs() < 1e-4);

    // Removing macro prunes its MIDI CC mapping
    assert!(s.apply(Command::RemoveMacro { macro_idx: 0 }));
    assert!(s
        .project
        .midi_mappings
        .iter()
        .all(|m| m.param_id != "macro.Tone"));
}

#[test]
fn automation_lfo_and_rhythm_shapes() {
    use crate::command::AutomationShape;
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    for shape in [
        AutomationShape::Sine1Bar,
        AutomationShape::SquareGate,
        AutomationShape::Random16th,
    ] {
        assert!(s.apply(Command::ApplyAutomationShape {
            track_id: tid,
            node_idx: None,
            param_id: "track.gain".to_string(),
            start_beat: 0.0,
            end_beat: 4.0,
            min: 0.2,
            max: 0.9,
            shape,
            seed: 42,
        }));
        let lane = &s.project.automation_lanes[0];
        assert!(lane.events.len() >= 8);
        assert!(lane
            .events
            .iter()
            .all(|ev| ev.value >= 0.2 - 1e-4 && ev.value <= 0.9 + 1e-4));
    }
    assert!(s.undo());
    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);
}

#[test]
fn automation_bypass_and_clip_trim_window() {
    use summoner_project::schema::AutomationMode;
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert_eq!(s.project.tracks[0].automation_mode, AutomationMode::Read);
    assert!(s.apply(Command::ToggleTrackAutomationEnabled { track_id: tid }));
    assert_eq!(s.project.tracks[0].automation_mode, AutomationMode::Off);
    assert!(s.undo());
    assert_eq!(s.project.tracks[0].automation_mode, AutomationMode::Read);
    assert!(s.redo());
    assert_eq!(s.project.tracks[0].automation_mode, AutomationMode::Off);

    // Rejected on VCA tracks
    assert!(s.apply(Command::AddVcaTrack {
        name: "VCA".to_string(),
        group: 1,
    }));
    let vca_id = s.project.tracks.last().unwrap().id;
    assert!(!s.apply(Command::ToggleTrackAutomationEnabled { track_id: vca_id }));

    // Clip trim clamping & coalescing
    assert!(s.apply(Command::SetClipTrim {
        track_id: tid,
        clip_idx: 0,
        trim_start: 2.0,
        trim_end: 1.0, // clamped up to trim_start (2.0)
    }));
    assert!((s.project.tracks[0].clips[0].trim_start - 2.0).abs() < 1e-6);
    assert!((s.project.tracks[0].clips[0].trim_end - 2.0).abs() < 1e-6);
    assert!(s.apply(Command::SetClipTrim {
        track_id: tid,
        clip_idx: 0,
        trim_start: 0.5,
        trim_end: 3.0,
    }));
    assert!(s.undo());
    assert!(s.project.tracks[0].clips[0].trim_start.abs() < 1e-6);
    assert!(s.redo());
    assert!((s.project.tracks[0].clips[0].trim_end - 3.0).abs() < 1e-6);

    let mut runner = GraphRunner::new(&s.project);
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let ctx = ProcessContext::new(44_100, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut l[..], &mut r[..]]);
}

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
