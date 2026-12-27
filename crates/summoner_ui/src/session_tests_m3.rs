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
