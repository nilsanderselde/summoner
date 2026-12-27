// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

use super::*;
use crate::command::DeviceTarget;
use std::sync::Arc;
use summoner_core::node::ProcessContext;
use summoner_core::param_bus::ParamBus;
use summoner_engine::{render_project_to_wav, GraphRunner};
use summoner_project::schema::VoiceMode;

#[test]
fn mixer_sequencer_devices_and_undo_redo() {
    let mut s = Session::new(starter_project(), None);
    assert!(!s.dirty);
    assert!(!s.can_undo());

    // Mixer edits
    assert!(s.apply(Command::SetTrackGain {
        track_id: 1,
        gain: 1.5
    }));
    assert!(s.dirty);
    assert!((s.project.tracks[0].gain - 1.5).abs() < 1e-5);
    assert!(s.apply(Command::ToggleTrackMute { track_id: 1 }));
    assert!(s.project.tracks[0].muted);
    assert!(s.apply(Command::ToggleTrackSolo { track_id: 2 }));
    assert!(s.project.tracks[1].soloed);

    // Harmony & scale lock snapping
    assert!(s.apply(Command::SetTrackHarmony {
        track_id: 1,
        root_note: 0,
        scale_type: "Major".to_string(),
        scale_lock: true,
    }));
    assert!(s.apply(Command::SetStepNote {
        track_id: 1,
        clip_idx: 0,
        step_idx: 0,
        note: 63.0, // D#4 snaps to D4 (62) or E4 (64) in C Major
    }));
    let snapped = s.project.tracks[0].clips[0].steps[0].note;
    assert!(snapped == 62.0 || snapped == 64.0, "got {snapped}");

    // Sequencer legacy `sequence` + `clips` indexing
    s.project.tracks[0].sequence = Some(empty_clip(0.0, 4, 0.5, "Legacy"));
    assert_eq!(track_clip_count(&s.project.tracks[0]), 2);
    assert!(s.apply(Command::ToggleStep {
        track_id: 1,
        clip_idx: 0,
        step_idx: 1,
    }));
    assert!(s.project.tracks[0].sequence.as_ref().unwrap().steps[1].active);

    // Devices: add, move, set param, remove param on track and master
    assert!(s.apply(Command::AddDevice {
        target: DeviceTarget::Master,
        kind: "LimiterNode".to_string(),
    }));
    assert_eq!(s.project.master_nodes.len(), 1);
    assert!(s.apply(Command::SetDeviceParam {
        target: DeviceTarget::Master,
        node_idx: 0,
        param: "threshold".to_string(),
        value: -2.5,
    }));
    assert_eq!(
        s.project.master_nodes[0].params.get("threshold"),
        Some(&-2.5)
    );
    assert!(s.apply(Command::MoveDevice {
        target: DeviceTarget::Track(1),
        from_idx: 0,
        to_idx: 1,
    }));
    assert_eq!(s.project.tracks[0].nodes[1].kind, "AetherSynth");
    assert!(s.apply(Command::RemoveDeviceParam {
        target: DeviceTarget::Master,
        node_idx: 0,
        param: "threshold".to_string(),
    }));
    assert!(!s.project.master_nodes[0].params.contains_key("threshold"));

    // Transport & voice mode
    assert!(s.apply(Command::SetBpm(140.0)));
    assert_eq!(s.project.transport.bpm, 140.0);
    assert!(s.apply(Command::SetTrackVoiceMode {
        track_id: 1,
        mode: VoiceMode::Legato,
    }));
    assert_eq!(s.project.tracks[0].voice_mode, VoiceMode::Legato);

    // Undo / Redo roundtrip
    assert!(s.undo());
    assert_eq!(s.project.tracks[0].voice_mode, VoiceMode::Poly);
    assert!(s.redo());
    assert_eq!(s.project.tracks[0].voice_mode, VoiceMode::Legato);
}

#[test]
fn continuous_edits_coalesce_until_end_gesture() {
    let mut s = Session::new(starter_project(), None);
    let rev0 = s.revision();
    for g in [0.7, 0.65, 0.6, 0.55] {
        assert!(s.apply(Command::SetTrackGain {
            track_id: 1,
            gain: g
        }));
    }
    assert_eq!(s.undo_stack.len(), 1);
    assert!(s.revision() > rev0);

    s.end_gesture();
    assert!(s.apply(Command::SetTrackGain {
        track_id: 1,
        gain: 0.4
    }));
    assert_eq!(s.undo_stack.len(), 2);

    assert!(s.undo());
    assert!((s.project.tracks[0].gain - 0.55).abs() < 1e-5);
    assert!(s.undo());
    assert!((s.project.tracks[0].gain - 0.75).abs() < 1e-5);
}

#[test]
fn save_and_open_toml_roundtrip() {
    let mut s = Session::new(starter_project(), None);
    assert!(s.apply(Command::SetBpm(128.0)));
    assert!(s.apply(Command::AddTrack {
        name: "Pad".to_string(),
        instrument: "AtmosphericPadSynth".to_string(),
    }));
    let tmp =
        std::env::temp_dir().join(format!("summoner_ui_roundtrip_{}.toml", std::process::id()));
    let saved = s.save(Some(tmp.clone())).expect("save failed");
    assert_eq!(saved, tmp);
    assert!(!s.dirty);

    let reopened = Session::open(&tmp).expect("open failed");
    let _ = fs::remove_file(&tmp);
    assert_eq!(reopened.project.transport.bpm, 128.0);
    assert_eq!(reopened.project.tracks.len(), 3);
    assert_eq!(reopened.project.tracks[2].name, "Pad");
    assert!(!reopened.dirty);
}

#[test]
fn live_graph_matches_offline_wav_render() {
    let mut s = Session::new(starter_project(), None);
    s.apply(Command::SetTrackGain {
        track_id: 1,
        gain: 0.65,
    });
    s.apply(Command::ToggleStep {
        track_id: 1,
        clip_idx: 0,
        step_idx: 1,
    });
    s.apply(Command::AddDevice {
        target: DeviceTarget::Track(2),
        kind: "FilterSVF".to_string(),
    });

    let num_frames: usize = 24_000; // 0.5s at 48 kHz
    let block_size: usize = 64;
    let sr = s.project.transport.sample_rate;
    let bpm = s.project.transport.bpm;

    // Live path: GraphRunner::new(&project)
    let mut runner = GraphRunner::new(&s.project);
    let param_bus = Arc::new(ParamBus::new());
    let mut live_l = vec![0.0f32; num_frames];
    let mut live_r = vec![0.0f32; num_frames];
    let mut done = 0usize;
    while done < num_frames {
        let n = (num_frames - done).min(block_size);
        let mut ctx = ProcessContext::new(sr, bpm, done as u64);
        ctx.is_playing = true;
        ctx.param_bus = Some(Arc::clone(&param_bus));
        let mut slices = [&mut live_l[done..done + n], &mut live_r[done..done + n]];
        runner.process_block(n, &ctx, &mut slices);
        done += n;
    }

    let peak = live_l
        .iter()
        .chain(live_r.iter())
        .fold(0.0f32, |acc, &v| acc.max(v.abs()));
    assert!(peak > 0.01, "expected audible starter session, got {peak}");

    // Offline path: render_project_to_wav
    let tmp_wav =
        std::env::temp_dir().join(format!("summoner_ui_parity_{}.wav", std::process::id()));
    let written = render_project_to_wav(&s.project, &tmp_wav, Some(num_frames), None)
        .expect("offline render failed");
    assert_eq!(written, num_frames);

    let mut reader = hound::WavReader::open(&tmp_wav).expect("open wav failed");
    let samples: Vec<f32> = reader
        .samples::<i16>()
        .map(|res| res.expect("bad sample") as f32 / i16::MAX as f32)
        .collect();
    let _ = fs::remove_file(&tmp_wav);

    assert_eq!(samples.len(), num_frames * 2);
    let mut max_diff = 0.0f32;
    for i in 0..num_frames {
        max_diff = max_diff.max((live_l[i] - samples[i * 2]).abs());
        max_diff = max_diff.max((live_r[i] - samples[i * 2 + 1]).abs());
    }
    assert!(
        max_diff < 2e-4,
        "live and offline render diverged: max_diff={max_diff}"
    );
}

#[test]
fn patterns_paint_coalesce_and_device_chains() {
    use crate::patterns::PatternPreset;

    let mut s = Session::new(starter_project(), None);
    // Clear clip and drag-paint multiple steps => 1 undo snapshot for paint gesture
    assert!(s.apply(Command::ClearClipSteps {
        track_id: 1,
        clip_idx: 0
    }));
    assert!(s.project.tracks[0].clips[0]
        .steps
        .iter()
        .all(|st| !st.active));
    let before_paint = s.undo_stack.len();
    for idx in [0, 2, 4, 6] {
        assert!(s.apply(Command::SetStepActive {
            track_id: 1,
            clip_idx: 0,
            step_idx: idx,
            active: true,
        }));
    }
    assert_eq!(s.undo_stack.len(), before_paint + 1);
    s.end_gesture();

    // Generate pattern, rotate, transpose with scale lock, rename clip
    assert!(s.apply(Command::GeneratePattern {
        track_id: 1,
        clip_idx: 0,
        preset: PatternPreset::FourOnFloor,
    }));
    assert!(s.project.tracks[0].clips[0].steps[0].active);
    assert!(!s.project.tracks[0].clips[0].steps[1].active);
    assert!(s.apply(Command::RotateClipSteps {
        track_id: 1,
        clip_idx: 0,
        delta: 1,
    }));
    assert!(!s.project.tracks[0].clips[0].steps[0].active);
    assert!(s.project.tracks[0].clips[0].steps[1].active);
    assert!(s.apply(Command::SetTrackHarmony {
        track_id: 1,
        root_note: 0,
        scale_type: "Major".to_string(),
        scale_lock: true,
    }));
    assert!(s.apply(Command::TransposeClip {
        track_id: 1,
        clip_idx: 0,
        semitones: 1,
    }));
    let transposed = s.project.tracks[0].clips[0].steps[1].note as i32;
    assert!(catalog::is_note_in_scale(transposed, 0, "Major"));
    assert!(s.apply(Command::RenameClip {
        track_id: 1,
        clip_idx: 0,
        name: "Kick Hook".to_string(),
    }));
    assert_eq!(
        s.project.tracks[0].clips[0].clip_name.as_deref(),
        Some("Kick Hook")
    );

    // Apply device chain preset and undo
    assert!(s.apply(Command::ApplyDeviceChain {
        target: DeviceTarget::Master,
        kinds: vec!["CompressorNode".to_string(), "LimiterNode".to_string()],
    }));
    assert_eq!(s.project.master_nodes.len(), 2);
    assert!(s.undo());
    assert!(s.project.master_nodes.is_empty());
}

#[test]
fn automation_fade_in_attenuates_audio_and_step_expr() {
    use summoner_project::schema::AutomationCurve;

    let mut s = Session::new(starter_project(), None);
    // Keep only Track 1 and apply a 4-beat volume fade-in from 0.0 to 1.0
    s.project.tracks.truncate(1);
    assert!(s.apply(Command::SetStepProbability {
        track_id: 1,
        clip_idx: 0,
        step_idx: 0,
        probability: 0.75,
    }));
    assert!(s.apply(Command::SetStepRatchet {
        track_id: 1,
        clip_idx: 0,
        step_idx: 0,
        ratchet: 3,
    }));
    assert_eq!(s.project.tracks[0].clips[0].steps[0].ratchet, 3);

    assert!(s.apply(Command::ApplyAutomationFade {
        track_id: 1,
        node_idx: None,
        param_id: "track.gain".to_string(),
        start_beat: 0.0,
        end_beat: 4.0,
        from_value: 0.0,
        to_value: 1.0,
        curve: AutomationCurve::Linear,
    }));
    assert_eq!(s.project.automation_lanes.len(), 1);
    assert_eq!(s.project.automation_lanes[0].events.len(), 2);

    // Render 4 beats at 120 BPM, 48kHz = 96,000 frames; start should be much quieter than end
    let total_frames = 96_000usize;
    let mut runner = GraphRunner::new(&s.project);
    let mut out_l = vec![0.0f32; total_frames];
    let mut out_r = vec![0.0f32; total_frames];
    let mut done = 0usize;
    while done < total_frames {
        let n = (total_frames - done).min(64);
        let ctx = ProcessContext::new(48_000, 120.0, done as u64);
        let mut slices = [&mut out_l[done..done + n], &mut out_r[done..done + n]];
        runner.process_block(n, &ctx, &mut slices);
        done += n;
    }
    let start_rms: f32 = (out_l[..12_000].iter().map(|v| v * v).sum::<f32>() / 12_000.0).sqrt();
    let end_rms: f32 = (out_l[72_000..96_000].iter().map(|v| v * v).sum::<f32>() / 24_000.0).sqrt();
    assert!(
        end_rms > start_rms * 2.0,
        "fade-in should raise level: start_rms={start_rms}, end_rms={end_rms}"
    );
}

#[test]
fn stereo_width_phase_chords_and_master_fade() {
    use summoner_project::schema::AutomationCurve;

    let mut s = Session::new(starter_project(), None);
    assert!(s.apply(Command::SetTrackStereoWidth {
        track_id: 1,
        width: 1.6,
    }));
    assert!(s.apply(Command::SetTrackStereoWidth {
        track_id: 1,
        width: 2.5, // clamps to 2.0 and coalesces
    }));
    assert!((s.project.tracks[0].stereo_width - 2.0).abs() < 1e-5);
    assert!(s.undo());
    assert!((s.project.tracks[0].stereo_width - 1.0).abs() < 1e-5);

    assert!(s.apply(Command::ToggleTrackPhaseFlip { track_id: 1 }));
    assert!(s.project.tracks[0].phase_flip);

    assert!(s.apply(Command::AddChordEvent {
        beat: 4.0,
        duration_beats: 4.0,
        root_note: 5,
        quality: "min".to_string(),
    }));
    assert!(s.apply(Command::AddChordEvent {
        beat: 0.0,
        duration_beats: 4.0,
        root_note: 0,
        quality: "Maj".to_string(),
    }));
    assert_eq!(s.project.transport.chord_track.len(), 2);
    assert_eq!(s.project.transport.chord_track[0].root_note, 0);
    assert!(s.apply(Command::RemoveChordEvent { index: 0 }));
    assert_eq!(s.project.transport.chord_track.len(), 1);
    assert_eq!(s.project.transport.chord_track[0].root_note, 5);

    // Master fade-out via Command::ApplyAutomationFade
    assert!(s.apply(Command::ApplyAutomationFade {
        track_id: 0,
        node_idx: None,
        param_id: "master.gain".to_string(),
        start_beat: 0.0,
        end_beat: 4.0,
        from_value: 1.0,
        to_value: 0.0,
        curve: AutomationCurve::Linear,
    }));
    let total_frames = 96_000usize;
    let mut runner = GraphRunner::new(&s.project);
    let mut out_l = vec![0.0f32; total_frames];
    let mut out_r = vec![0.0f32; total_frames];
    let mut done = 0usize;
    while done < total_frames {
        let n = (total_frames - done).min(64);
        let ctx = ProcessContext::new(48_000, 120.0, done as u64);
        let mut slices = [&mut out_l[done..done + n], &mut out_r[done..done + n]];
        runner.process_block(n, &ctx, &mut slices);
        done += n;
    }
    let start_rms: f32 = (out_l[..16_000].iter().map(|v| v * v).sum::<f32>() / 16_000.0).sqrt();
    let end_rms: f32 = (out_l[80_000..].iter().map(|v| v * v).sum::<f32>() / 16_000.0).sqrt();
    assert!(
        start_rms > end_rms * 3.0,
        "master fade-out should attenuate end: start={start_rms}, end={end_rms}"
    );
}

#[test]
fn duplicate_track_follow_chords_transpose_and_markers() {
    let mut s = Session::new(starter_project(), None);
    assert!(s.apply(Command::DuplicateTrack { track_id: 1 }));
    assert_eq!(s.project.tracks.len(), 3);
    assert_eq!(s.project.tracks[1].name, "Lead (Copy)");
    assert_ne!(s.project.tracks[0].id, s.project.tracks[1].id);
    assert_eq!(s.project.tracks[1].nodes.len(), 2);

    assert!(s.apply(Command::SetTrackFollowChords {
        track_id: 1,
        follow: true,
    }));
    assert!(s.project.tracks[0].follow_chord_track);
    assert!(s.apply(Command::SetTrackTranspose {
        track_id: 1,
        semitones: 30, // clamps to 24
    }));
    assert_eq!(s.project.tracks[0].midi_transpose, 24);

    assert!(s.apply(Command::AddMarker {
        name: "Drop".to_string(),
        beat: 16.0,
    }));
    assert!(s.apply(Command::AddMarker {
        name: "Intro".to_string(),
        beat: 0.0,
    }));
    assert_eq!(s.project.markers.len(), 2);
    assert_eq!(s.project.markers[0].name, "Intro");
    assert!(s.apply(Command::RemoveMarker { index: 0 }));
    assert_eq!(s.project.markers[0].name, "Drop");
}

#[test]
fn track_filters_color_cycle_and_clip_fx() {
    let mut s = Session::new(starter_project(), None);
    let initial_col = s.project.tracks[0].color;
    assert!(s.apply(Command::CycleTrackColor { track_id: 1 }));
    assert_ne!(s.project.tracks[0].color, initial_col);

    assert!(s.apply(Command::SetTrackFilters {
        track_id: 1,
        low_cut_hz: Some(120.0),
        high_cut_hz: Some(8500.0),
    }));
    assert_eq!(s.project.tracks[0].low_cut_hz, Some(120.0));
    assert_eq!(s.project.tracks[0].high_cut_hz, Some(8500.0));
    assert!(s.apply(Command::SetTrackFilters {
        track_id: 1,
        low_cut_hz: None,
        high_cut_hz: None,
    }));
    assert!(s.project.tracks[0].low_cut_hz.is_none());

    assert!(s.apply(Command::SetClipFx {
        track_id: 1,
        clip_idx: 0,
        fade_in: 0.5,
        fade_out: 1.0,
        is_reversed: true,
    }));
    let clip = &s.project.tracks[0].clips[0];
    assert!((clip.fade_in - 0.5).abs() < 1e-5);
    assert!((clip.fade_out - 1.0).abs() < 1e-5);
    assert!(clip.is_reversed);
    assert!(!catalog::known_params_for_kind("EffectReverb").is_empty());

    assert!(s.apply(Command::SetClipSwing {
        track_id: 1,
        clip_idx: 0,
        swing: 0.35,
    }));
    assert!((s.project.tracks[0].clips[0].steps[1].swing - 0.35).abs() < 1e-5);
    assert!(catalog::DeviceBrowserFilter::Space.matches("EffectReverb"));
    assert!(catalog::DeviceBrowserFilter::Filters.matches("FilterLadder"));
    assert!(catalog::DeviceBrowserFilter::Drive.matches("TubeSaturationNode"));
}

#[test]
fn tuning_presets_time_sig_templates_and_return_sends() {
    use crate::session_starter::SessionTemplate;

    let mut s = Session::new(starter_project(), None);
    assert!(s.apply(Command::RenameProject("My Track".to_string())));
    assert_eq!(s.project.name, "My Track");
    assert!(s.apply(Command::SetTimeSignature("6/8".to_string())));
    assert!((catalog::beats_per_bar("6/8") - 3.0).abs() < 1e-6);
    assert!((catalog::beats_per_bar("5/4") - 5.0).abs() < 1e-6);

    assert!(s.apply(Command::SetTrackTuningPreset {
        track_id: 1,
        edo: Some(13),
        scl_path: Some("preset:bohlen-pierce".to_string()),
        root_hz: Some(432.0),
    }));
    assert_eq!(
        catalog::active_tuning_label(
            s.project.tracks[0].tuning_edo,
            s.project.tracks[0].tuning_scl_path.as_deref()
        ),
        "Bohlen-Pierce"
    );

    // Every session template builds a valid GraphRunner
    for &tpl in SessionTemplate::ALL {
        let proj = tpl.build();
        assert!(!proj.tracks.is_empty());
        let mut runner = GraphRunner::new(&proj);
        let mut l = [0.0f32; 64];
        let mut r = [0.0f32; 64];
        let ctx = ProcessContext::new(proj.transport.sample_rate, proj.transport.bpm, 0);
        runner.process_block(64, &ctx, &mut [&mut l, &mut r]);
    }

    // Add return track and send audio from track 1
    assert!(s.apply(Command::AddReturnTrack {
        name: "Reverb Ret".to_string(),
        effect_kind: "EffectReverb".to_string(),
    }));
    let ret_id = s.project.tracks.last().unwrap().id;
    assert!(s.apply(Command::SetTrackSend {
        source_track_id: 1,
        target_return_id: ret_id,
        amount: 0.6,
    }));
    assert_eq!(s.project.tracks[0].sends.len(), 1);
    assert!(s.apply(Command::SetTrackSend {
        source_track_id: 1,
        target_return_id: ret_id,
        amount: 0.0,
    }));
    assert!(s.project.tracks[0].sends.is_empty());
}

#[test]
fn randomize_clear_mutes_solos_and_duplicate_device() {
    let mut s = Session::new(starter_project(), None);
    assert!(s.apply(Command::ToggleTrackMute { track_id: 1 }));
    assert!(s.apply(Command::ToggleTrackSolo { track_id: 2 }));
    assert!(s.apply(Command::ClearAllMutes));
    assert!(s.apply(Command::ClearAllSolos));
    assert!(!s.project.tracks[0].muted);
    assert!(!s.project.tracks[1].soloed);

    assert!(s.apply(Command::RandomizeClip {
        track_id: 1,
        clip_idx: 0,
        seed: 42,
    }));
    // Every randomized note should be inside Track 1's Minor scale (root 0)
    for st in &s.project.tracks[0].clips[0].steps {
        assert!(catalog::is_note_in_scale(st.note as i32, 0, "Minor"));
    }

    let before_devs = s.project.tracks[0].nodes.len();
    assert!(s.apply(Command::DuplicateDevice {
        target: DeviceTarget::Track(1),
        node_idx: 0,
    }));
    assert_eq!(s.project.tracks[0].nodes.len(), before_devs + 1);
    assert_eq!(
        s.project.tracks[0].nodes[0].kind,
        s.project.tracks[0].nodes[1].kind
    );

    // Copy/Paste clip steps from track 1 to track 2
    let copied = s.project.tracks[0].clips[0].steps.clone();
    assert!(s.apply(Command::PasteClipSteps {
        track_id: 2,
        clip_idx: 0,
        steps: copied.clone(),
    }));
    assert_eq!(s.project.tracks[1].clips[0].steps, copied);

    // Track reorder and reset device params
    let id0 = s.project.tracks[0].id;
    let id1 = s.project.tracks[1].id;
    assert!(s.apply(Command::MoveTrack {
        from_idx: 0,
        to_idx: 1,
    }));
    assert_eq!(s.project.tracks[0].id, id1);
    assert_eq!(s.project.tracks[1].id, id0);

    assert!(s.apply(Command::SetDeviceParam {
        target: DeviceTarget::Track(1),
        node_idx: 0,
        param: "custom_x".to_string(),
        value: 9.0,
    }));
    assert!(s.apply(Command::ResetDeviceParams {
        target: DeviceTarget::Track(1),
        node_idx: 0,
    }));
    let lead = s.project.tracks.iter().find(|t| t.id == 1).unwrap();
    assert!(!lead.nodes[0].params.contains_key("custom_x"));
}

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
