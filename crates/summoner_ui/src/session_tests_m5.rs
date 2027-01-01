// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Sprint 21 parity tests: harmony-suggest, ONNX melody gen, auto-slice, stem-split,
//! and multi-format audio/stem export.

use super::{starter_project, Session};
use crate::command::{Command, GenerativeAlgo};
use std::fs;
use std::path::Path;
use summoner_engine::{
    bounce_project_stems_with_format, render_project_to_file_with_format, AudioSliceMode,
    StemBounceOptions, WavRenderOptions,
};
use summoner_project::export::StemExportFormat;

fn write_test_stereo_wav(path: &Path, sample_rate: u32, frames_lr: &[(f32, f32)]) {
    let channels: u16 = 2;
    let bits_per_sample: u16 = 16;
    let byte_rate = sample_rate * channels as u32 * (bits_per_sample as u32 / 8);
    let block_align = channels * (bits_per_sample / 8);
    let data_bytes = (frames_lr.len() * channels as usize * 2) as u32;

    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&channels.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&block_align.to_le_bytes());
    buf.extend_from_slice(&bits_per_sample.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &(l, r) in frames_lr {
        let li = (l.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
        let ri = (r.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
        buf.extend_from_slice(&li.to_le_bytes());
        buf.extend_from_slice(&ri.to_le_bytes());
    }
    fs::write(path, buf).expect("write test WAV");
}

#[test]
fn harmony_suggest_command_advances_cadence_and_undoes() {
    let mut s = Session::new(starter_project(), None);
    s.project.transport.chord_track.clear();
    s.project.transport.key_points.clear();
    s.apply(Command::UpsertKeyPoint {
        beat: 0.0,
        root_note: 0,
        scale_type: "Major".to_string(),
    });
    // Start on C Major (I)
    assert!(s.apply(Command::AddChordEvent {
        beat: 0.0,
        duration_beats: 4.0,
        root_note: 0,
        quality: "Maj".to_string(),
    }));
    // I -> V (G Maj)
    let (lbl1, root1, qual1) = crate::session_timeline::suggest_next_harmony_chord(&s.project, 0);
    assert!(lbl1.contains("Major"), "unexpected label: {lbl1}");
    assert_eq!((root1, qual1.as_str()), (7, "Maj"));
    assert!(s.apply(Command::SuggestNextChord {
        fallback_root: 0,
        duration_beats: 4.0,
    }));
    assert_eq!(s.project.transport.chord_track.len(), 2);
    assert_eq!(s.project.transport.chord_track[1].root_note, 7);

    // V -> I (C Maj)
    let (lbl2, root2, qual2) = crate::session_timeline::suggest_next_harmony_chord(&s.project, 0);
    assert!(lbl2.contains("Major (V)"), "unexpected label: {lbl2}");
    assert_eq!((root2, qual2.as_str()), (0, "Maj"));
    assert!(s.apply(Command::SuggestNextChord {
        fallback_root: 0,
        duration_beats: 4.0,
    }));
    assert_eq!(s.project.transport.chord_track.len(), 3);
    assert_eq!(s.project.transport.chord_track[2].root_note, 0);

    // Undo / redo round-trip
    s.undo();
    assert_eq!(s.project.transport.chord_track.len(), 2);
    s.redo();
    assert_eq!(s.project.transport.chord_track.len(), 3);
}

#[test]
fn generate_melody_onnx_populates_in_scale_notes_and_undoes() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::SetTrackHarmony {
        track_id: tid,
        root_note: 0,
        scale_type: "Major".to_string(),
        scale_lock: true,
    }));
    assert!(s.apply(Command::ClearClipSteps {
        track_id: tid,
        clip_idx: 0,
    }));
    assert!(s.apply(Command::GenerateClipPattern {
        track_id: tid,
        clip_idx: 0,
        algo: GenerativeAlgo::OnnxMelody,
        seed: 7,
    }));

    let clip = super::track_clip(&s.project.tracks[0], 0).expect("clip 0 exists");
    let expected = summoner_sequencer::generate_melody_onnx(&[60, 62, 64], clip.steps.len());
    assert_eq!(clip.steps.len(), expected.len());
    for (step, &exp) in clip.steps.iter().zip(expected.iter()) {
        assert!(step.active, "ONNX melody step should be active");
        let snapped = crate::catalog::snap_note_to_scale(exp as f64, 0, "Major");
        assert!((step.note - snapped).abs() < 1e-4);
    }

    s.undo();
    let undone = super::track_clip(&s.project.tracks[0], 0).expect("clip 0 exists");
    assert!(undone.steps.iter().all(|st| !st.active));
    s.redo();
    let redone = super::track_clip(&s.project.tracks[0], 0).expect("clip 0 exists");
    assert!(redone.steps.iter().all(|st| st.active));
}

#[test]
fn auto_slice_and_stem_split_audio_clip_commands_and_undo() {
    let temp_dir =
        std::env::temp_dir().join(format!("summoner_s21_audio_ops_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).expect("create temp dir");
    let wav_path = temp_dir.join("two_hits.wav");
    let stem_dir = temp_dir.join("stems_out");

    // Create 2 distinct bursts separated by silence (clearly detected by EnergyDerivative @ 0.15).
    let sr = 44_100u32;
    let mut frames = vec![(0.0f32, 0.0f32); 16_384];
    for (i, frame) in frames.iter_mut().enumerate().take(2_560).skip(1_024) {
        let env = 0.8 * (1.0 - (i - 1_024) as f32 / 1_536.0);
        let s = (i as f32 * 0.12).sin() * env;
        *frame = (s, s);
    }
    for (i, frame) in frames.iter_mut().enumerate().take(9_728).skip(8_192) {
        let env = 0.8 * (1.0 - (i - 8_192) as f32 / 1_536.0);
        let s = (i as f32 * 0.07).sin() * env;
        *frame = (s, s);
    }
    write_test_stereo_wav(&wav_path, sr, &frames);

    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    let initial_tracks = s.project.tracks.len();
    assert!(s.apply(Command::ImportAudioClip {
        track_id: tid,
        file_path: wav_path.to_string_lossy().into_owned(),
        name: "Two Hits".to_string(),
        start_beat: 0.0,
        duration_beats: 4.0,
    }));
    assert_eq!(s.project.tracks[0].audio_clips.len(), 1);

    // 1. Auto-Slice into >= 2 contiguous non-destructive regions
    assert!(s.apply(Command::AutoSliceAudioClip {
        track_id: tid,
        clip_idx: 0,
        threshold: 0.15,
        mode: AudioSliceMode::EnergyDerivative,
    }));
    let sliced = &s.project.tracks[0].audio_clips;
    assert!(
        sliced.len() >= 2,
        "expected >= 2 slices, got {}",
        sliced.len()
    );
    for c in sliced {
        assert!(c.duration_frames.unwrap_or(0) > 0);
        assert!(!c.warp_markers.is_empty());
    }

    // Undo restores single original audio clip
    s.undo();
    assert_eq!(s.project.tracks[0].audio_clips.len(), 1);

    // 2. Stem-Split creates 4 stem tracks, writes 4 WAVs, and mutes original clip
    assert!(s.apply(Command::StemSplitAudioClip {
        track_id: tid,
        clip_idx: 0,
        output_dir: Some(stem_dir.clone()),
    }));
    assert!(s.project.tracks[0].audio_clips[0].muted);
    assert_eq!(s.project.tracks.len(), initial_tracks + 4);
    for stem_name in ["drums", "bass", "melody", "other"] {
        let p = stem_dir.join(format!("two_hits_{stem_name}.wav"));
        assert!(p.is_file(), "missing stem file {}", p.display());
        assert!(fs::metadata(&p).unwrap().len() > 44);
    }

    // Undo removes the 4 stem tracks and unmutes source clip
    s.undo();
    assert_eq!(s.project.tracks.len(), initial_tracks);
    assert!(!s.project.tracks[0].audio_clips[0].muted);

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn multi_format_audio_and_stem_export_roundtrip() {
    let temp_dir = std::env::temp_dir().join(format!("summoner_s21_export_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).expect("create temp dir");

    let proj = starter_project();
    let wopts = WavRenderOptions {
        sample_rate: Some(44_100),
        bit_depth: 16,
        explicit_frames: Some(2_048),
        target_lufs: None,
        dither_mode: summoner_project::export::DitherMode::None,
        param_bus: None,
    };

    for fmt in [
        StemExportFormat::Wav,
        StemExportFormat::Flac,
        StemExportFormat::Mp3,
        StemExportFormat::Ogg,
        StemExportFormat::Aiff,
    ] {
        let out_path = temp_dir.join(format!("mix.{}", fmt.extension()));
        let frames = render_project_to_file_with_format(&proj, &out_path, fmt, &wopts)
            .unwrap_or_else(|e| panic!("export {:?} failed: {e}", fmt));
        assert_eq!(frames, 2_048);
        assert!(out_path.is_file());
        assert!(
            fs::metadata(&out_path).unwrap().len() > 0,
            "empty export file for {:?}",
            fmt
        );
    }

    let stems_dir = temp_dir.join("flac_stems");
    let sopts = StemBounceOptions {
        sample_rate: 44_100,
        bit_depth: 16,
        explicit_frames: Some(1_024),
        include_master: true,
        ..StemBounceOptions::default()
    };
    let report =
        bounce_project_stems_with_format(&proj, &stems_dir, &sopts, StemExportFormat::Flac)
            .expect("FLAC stem bounce should succeed");
    assert_eq!(report.stem_files.len(), proj.tracks.len());
    for p in &report.stem_files {
        assert_eq!(p.extension().and_then(|e| e.to_str()), Some("flac"));
        assert!(p.is_file() && fs::metadata(p).unwrap().len() > 0);
    }
    let mp = report.master_file.expect("master stem expected");
    assert_eq!(mp.extension().and_then(|e| e.to_str()), Some("flac"));
    assert!(mp.is_file() && fs::metadata(&mp).unwrap().len() > 0);

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn plugin_node_discovery_insertion_state_and_rt_set_param() {
    use crate::command::DeviceTarget;
    let temp_dir =
        std::env::temp_dir().join(format!("summoner_s22_plugins_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(temp_dir.join("TestVerb.vst3")).expect("create vst3 dir");
    fs::write(temp_dir.join("TestSynth.clap"), b"mock-clap").expect("create clap file");

    let discovered = summoner_engine::scan_plugins_in_dir(&temp_dir);
    assert_eq!(
        discovered.len(),
        2,
        "expected 2 plugins, got {discovered:?}"
    );
    let node_cfg = summoner_engine::node_config_for_plugin(&discovered[0]);
    assert_eq!(node_cfg.kind, "PluginNode");
    assert!(node_cfg.plugin_state.is_some());

    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    let orig_len = s.project.tracks[0].nodes.len();
    assert!(s.apply(Command::InsertDeviceNode {
        target: DeviceTarget::Track(tid),
        node: node_cfg,
    }));
    let idx = orig_len;
    assert_eq!(s.project.tracks[0].nodes.len(), orig_len + 1);

    let mut ps = s.project.tracks[0].nodes[idx]
        .plugin_state
        .clone()
        .expect("plugin state present");
    ps.is_bypassed = true;
    assert!(s.apply(Command::SetDevicePluginState {
        target: DeviceTarget::Track(tid),
        node_idx: idx,
        plugin_state: Some(ps),
    }));
    assert_eq!(
        s.project.tracks[0].nodes[idx].params.get("bypass"),
        Some(&1.0)
    );

    // Verify GraphRunner builds cleanly with PluginNode & processes zero-alloc.
    let mut runner = summoner_engine::GraphRunner::new(&s.project);
    let mut out_l = [0.0f32; 64];
    let mut out_r = [0.0f32; 64];
    let ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut out_l[..], &mut out_r[..]]);
    assert!(out_l.iter().all(|v| v.is_finite()));

    // Undo / redo round-trip
    s.undo();
    assert_eq!(s.project.tracks[0].nodes.len(), orig_len + 1);
    assert_eq!(
        s.project.tracks[0].nodes[idx].params.get("bypass"),
        Some(&0.0)
    );
    s.undo();
    assert_eq!(s.project.tracks[0].nodes.len(), orig_len);
    s.redo();
    assert_eq!(s.project.tracks[0].nodes.len(), orig_len + 1);

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn lua_project_scripts_crud_eval_sandbox_and_test_runner() {
    let mut s = Session::new(starter_project(), None);
    assert!(s.apply(Command::SetBpm(132.0)));
    assert!(s.apply(Command::AddLuaScript {
        name: "Double BPM".to_string(),
        script: "bpm * 2".to_string(),
    }));
    assert_eq!(s.project.scripts.len(), 1);

    // Coalescing update
    assert!(s.apply(Command::UpdateLuaScript {
        index: 0,
        name: "Double BPM".to_string(),
        script: "bpm * 2".to_string(),
        bound_cc: Some(74),
        bound_lane: Some("cutoff".to_string()),
        sandbox_fs: false,
    }));
    let res = crate::session_scripts::eval_project_lua_script(&s.project, "bpm * 2", false, None)
        .expect("eval bpm * 2");
    assert!(res.contains("264"), "expected 264 in '{res}'");

    // Sandbox rejects os.execute when allow_fs is false
    assert!(crate::session_scripts::eval_project_lua_script(
        &s.project,
        "os.execute('whoami')",
        false,
        None
    )
    .is_err());

    // Store lua_state and round-trip TOML
    assert!(s.apply(Command::SetProjectLuaState(Some(res.clone()))));
    let toml_text = summoner_project::serialize_project_toml(&s.project).expect("serialize");
    let reparsed = summoner_project::parse_project_toml(&toml_text).expect("parse");
    assert_eq!(reparsed.scripts.len(), 1);
    assert_eq!(reparsed.scripts[0].bound_cc, Some(74));
    assert_eq!(reparsed.lua_state.as_deref(), Some(res.as_str()));

    // Test runner passes valid script and fails error script
    let pass_res = crate::session_scripts::run_all_project_lua_tests(&s.project);
    assert_eq!(pass_res.len(), 1);
    assert!(pass_res[0].passed);

    assert!(s.apply(Command::AddLuaScript {
        name: "Broken".to_string(),
        script: "error('boom')".to_string(),
    }));
    let mixed = crate::session_scripts::run_all_project_lua_tests(&s.project);
    assert_eq!(mixed.len(), 2);
    assert!(mixed[0].passed);
    assert!(!mixed[1].passed);

    assert!(s.apply(Command::RemoveLuaScript { index: 1 }));
    assert_eq!(s.project.scripts.len(), 1);
    s.undo();
    assert_eq!(s.project.scripts.len(), 2);
    s.redo();
    assert_eq!(s.project.scripts.len(), 1);
}

#[test]
fn sprint23_warp_markers_gain_envelope_crossfade_and_comping_lanes() {
    use summoner_project::audio_clip::{ClipWarpMarker, FadeCurve, GainEnvelopePoint};

    let temp_dir =
        std::env::temp_dir().join(format!("summoner_s23_audio_lane_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).expect("create temp dir");
    let wav_path = temp_dir.join("tone.wav");

    let sr = 44_100u32;
    let frames: Vec<(f32, f32)> = (0..sr as usize)
        .map(|i| {
            let s = (i as f32 * 440.0 * std::f32::consts::TAU / sr as f32).sin() * 0.5;
            (s, s)
        })
        .collect();
    write_test_stereo_wav(&wav_path, sr, &frames);

    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    // Clear MIDI notes so we measure pure audio-clip output energy.
    s.project.tracks[0].sequence = None;
    s.project.tracks[0].clips.clear();
    s.project.tracks.truncate(1);

    assert!(s.apply(Command::ImportAudioClip {
        track_id: tid,
        file_path: wav_path.to_string_lossy().into_owned(),
        name: "Take A".to_string(),
        start_beat: 0.0,
        duration_beats: 2.0,
    }));
    assert!(s.apply(Command::ImportAudioClip {
        track_id: tid,
        file_path: wav_path.to_string_lossy().into_owned(),
        name: "Take B".to_string(),
        start_beat: 1.5,
        duration_beats: 2.0,
    }));

    // 1. Warp markers add -> quantize -> slice -> undo
    assert!(s.apply(Command::SetAudioClipWarpMarkers {
        track_id: tid,
        clip_idx: 0,
        warp_markers: vec![ClipWarpMarker {
            source_frame: 11_025,
            target_beat: 1.07,
            transient_strength: 1.0,
            locked: false,
        }],
    }));
    assert!(s.project.tracks[0].audio_clips[0].warp_enabled);
    assert!(s.apply(Command::QuantizeAudioClipWarpMarkers {
        track_id: tid,
        clip_idx: 0,
        grid_beats: 0.25,
        strength: 1.0,
    }));
    assert!((s.project.tracks[0].audio_clips[0].warp_markers[0].target_beat - 1.0).abs() < 1e-6);

    assert!(s.apply(Command::SliceAudioClipAtWarpMarkers {
        track_id: tid,
        clip_idx: 0,
    }));
    assert_eq!(s.project.tracks[0].audio_clips.len(), 3);
    s.undo();
    assert_eq!(s.project.tracks[0].audio_clips.len(), 2);

    // 2. Crossfade clip 0 <-> clip 1
    assert!(s.apply(Command::CrossfadeAudioClips {
        track_id: tid,
        clip_a_idx: 0,
        clip_b_idx: 1,
        crossfade_beats: 0.5,
    }));
    let c0_id = s.project.tracks[0].audio_clips[0].id.clone();
    let c1_id = s.project.tracks[0].audio_clips[1].id.clone();
    assert_eq!(
        s.project.tracks[0].audio_clips[0]
            .crossfade_with_clip_id
            .as_deref(),
        Some(c1_id.as_str())
    );
    assert_eq!(
        s.project.tracks[0].audio_clips[1]
            .crossfade_with_clip_id
            .as_deref(),
        Some(c0_id.as_str())
    );
    assert_eq!(
        s.project.tracks[0].audio_clips[0].fade_out_curve,
        FadeCurve::SCurve
    );

    // 3. Gain envelope interpolation
    assert!(s.apply(Command::SetAudioClipGainEnvelope {
        track_id: tid,
        clip_idx: 0,
        points: vec![
            GainEnvelopePoint {
                beat_offset: 0.0,
                gain: 0.0,
            },
            GainEnvelopePoint {
                beat_offset: 1.0,
                gain: 1.0,
            },
        ],
    }));
    assert!((s.project.tracks[0].audio_clips[0].gain_at_beat(0.5) - 0.5).abs() < 1e-4);

    // 4. Comping lanes: assign clip 0 to Lane 2 (idx 1), mute both lanes -> GraphRunner silent!
    assert!(s.apply(Command::SetAudioClipLane {
        track_id: tid,
        clip_idx: 0,
        lane_index: 1,
    }));
    assert!(s.project.tracks[0].arranger_lanes.len() >= 2);
    assert!(s.apply(Command::UpsertTrackArrangerLane {
        track_id: tid,
        lane_index: 0,
        name: "Lane 1".to_string(),
        muted: true,
        soloed: false,
    }));
    assert!(s.apply(Command::UpsertTrackArrangerLane {
        track_id: tid,
        lane_index: 1,
        name: "Lane 2".to_string(),
        muted: true,
        soloed: false,
    }));

    let render_peak = |proj: &summoner_project::schema::ProjectConfig| -> f32 {
        let mut runner = summoner_engine::GraphRunner::new(proj);
        let mut transport = summoner_core::transport::Transport::new(
            proj.transport.sample_rate,
            proj.transport.bpm,
        );
        transport.play();
        let mut out_l = [0.0f32; 64];
        let mut out_r = [0.0f32; 64];
        let mut peak = 0.0f32;
        for _ in 0..16 {
            out_l.fill(0.0);
            out_r.fill(0.0);
            let ctx = summoner_core::node::ProcessContext::from_transport(&transport);
            runner.process_block(64, &ctx, &mut [&mut out_l[..], &mut out_r[..]]);
            for &v in &out_l {
                peak = peak.max(v.abs());
            }
            transport.advance_frames(64);
        }
        peak
    };

    assert!(
        render_peak(&s.project) < 1e-6,
        "muted comping lanes must render silence"
    );

    // Remove Lane 2 moves clip 0 back to Lane 1; unmuting Lane 1 makes audio audible again.
    assert!(s.apply(Command::RemoveTrackArrangerLane {
        track_id: tid,
        lane_index: 1,
    }));
    assert_eq!(s.project.tracks[0].audio_clips[0].lane_index, 0);
    assert!(s.apply(Command::UpsertTrackArrangerLane {
        track_id: tid,
        lane_index: 0,
        name: "Lane 1".to_string(),
        muted: false,
        soloed: false,
    }));
    s.project.tracks[0].audio_clips[0].gain_envelope.clear();
    assert!(
        render_peak(&s.project) > 0.01,
        "unmuted comping lane must render audible audio"
    );

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn sprint24_modular_dag_connections_cycle_guard_and_graph_runner() {
    use crate::command::DeviceTarget;
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::ApplyDeviceChain {
        target: DeviceTarget::Track(tid),
        kinds: vec![
            "OscSine".to_string(),
            "FilterSVF".to_string(),
            "GainNode".to_string(),
        ],
    }));

    // Parallel split preset: n0:0 -> n1:0 and n0:0 -> n2:0
    assert!(s.apply(Command::ApplyTrackGraphPreset {
        track_id: tid,
        parallel: true,
    }));
    assert_eq!(s.project.tracks[0].connections.len(), 2);

    // Self-loop and cycle must be rejected
    assert!(!s.apply(Command::AddTrackConnection {
        track_id: tid,
        from_node: 1,
        from_port: 0,
        to_node: 1,
        to_port: 0,
    }));
    assert!(!s.apply(Command::AddTrackConnection {
        track_id: tid,
        from_node: 1,
        from_port: 0,
        to_node: 0,
        to_port: 0,
    }));

    // Valid acyclic edge n1:0 -> n2:0 accepted
    assert!(s.apply(Command::AddTrackConnection {
        track_id: tid,
        from_node: 1,
        from_port: 0,
        to_node: 2,
        to_port: 0,
    }));
    assert_eq!(s.project.tracks[0].connections.len(), 3);

    // GraphRunner compiles & processes modular DAG cleanly with zero NaN/Inf
    let mut runner = summoner_engine::GraphRunner::new(&s.project);
    let mut out_l = [0.0f32; 64];
    let mut out_r = [0.0f32; 64];
    let ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut out_l[..], &mut out_r[..]]);
    assert!(out_l.iter().all(|v| v.is_finite()));
    assert!(out_r.iter().all(|v| v.is_finite()));

    // Removing middle node prunes dangling cables & shifts indices
    assert!(s.apply(Command::RemoveDevice {
        target: DeviceTarget::Track(tid),
        node_idx: 1,
    }));
    assert_eq!(s.project.tracks[0].nodes.len(), 2);
    assert_eq!(s.project.tracks[0].connections.len(), 1);
    assert_eq!(s.project.tracks[0].connections[0].from, "n0:0");
    assert_eq!(s.project.tracks[0].connections[0].to, "n1:0");

    // Moving node remaps cable endpoints & undo restores previous graph
    assert!(s.apply(Command::MoveDevice {
        target: DeviceTarget::Track(tid),
        from_idx: 0,
        to_idx: 1,
    }));
    assert_eq!(s.project.tracks[0].connections[0].from, "n1:0");
    assert_eq!(s.project.tracks[0].connections[0].to, "n0:0");

    s.undo();
    assert_eq!(s.project.tracks[0].connections[0].from, "n0:0");
    s.undo();
    assert_eq!(s.project.tracks[0].nodes.len(), 3);
    assert_eq!(s.project.tracks[0].connections.len(), 3);
}

#[test]
fn sprint24_summondevice_package_export_import_and_tamper_rejection() {
    use crate::command::DeviceTarget;
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::ApplyDeviceChain {
        target: DeviceTarget::Track(tid),
        kinds: vec![
            "OscSine".to_string(),
            "FilterSVF".to_string(),
            "GainNode".to_string(),
        ],
    }));
    assert!(s.apply(Command::ApplyTrackGraphPreset {
        track_id: tid,
        parallel: true,
    }));

    let bytes = crate::session_graph::export_target_to_summondevice_bytes(
        &s.project,
        DeviceTarget::Track(tid),
        "Parallel Osc Rack",
        "Tester",
    )
    .expect("export .summondevice");
    assert!(!bytes.is_empty());

    let (name, nodes, conns) =
        crate::session_graph::import_summondevice_bytes(&bytes).expect("import .summondevice");
    assert_eq!(name, "Parallel Osc Rack");
    assert_eq!(nodes.len(), 3);
    assert_eq!(conns.len(), 2);

    // Tampered package (modified payload without updating BLAKE3 checksum) must be rejected
    let mut tampered = summoner_project::device_package::DevicePackage::import_from_bytes(
        &bytes,
        Some(&summoner_project::device_package::DeviceSandbox::default()),
    )
    .expect("valid package decodes");
    tampered.dsp_code.push_str("// injected");
    let tampered_bytes = tampered.export_to_bytes().expect("export tampered zip");
    assert!(
        crate::session_graph::import_summondevice_bytes(&tampered_bytes).is_err(),
        "BLAKE3 checksum check must reject tampered dsp_code"
    );

    // Importing into master appends nodes with full undo/redo support
    let orig_master = s.project.master_nodes.len();
    assert!(s.apply(Command::ImportDevicePackage {
        target: DeviceTarget::Master,
        nodes,
        connections: conns,
    }));
    assert_eq!(s.project.master_nodes.len(), orig_master + 3);
    s.undo();
    assert_eq!(s.project.master_nodes.len(), orig_master);
    s.redo();
    assert_eq!(s.project.master_nodes.len(), orig_master + 3);
}

#[test]
fn sprint25_assets_blake3_verify_relink_spack_mount_and_instrument_preset() {
    use crate::session_assets::{
        list_project_pack_summaries, verify_project_assets, AssetCheckStatus,
    };
    use summoner_project::library::{write_spack_archive, PackManifest};

    let temp_dir = std::env::temp_dir().join(format!("summoner_s25_assets_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).expect("create temp dir");
    let wav_path = temp_dir.join("kick.wav");
    let spack_path = temp_dir.join("test_s25_pack.spack");

    let sr = 44_100u32;
    let frames: Vec<(f32, f32)> = (0..1_024)
        .map(|i| {
            let s = (i as f32 * 0.1).sin() * 0.5;
            (s, s)
        })
        .collect();
    write_test_stereo_wav(&wav_path, sr, &frames);
    let wav_bytes = fs::read(&wav_path).expect("read kick.wav");

    let kit_toml = r#"
[meta]
name = "S25 Test Kit"
version = "1.0"
instrument_type = "DrumMachineDevice"
pad_count = 1

[[pads]]
name = "Kick"
midi_note = 36
gain = 1.0
sample_path = "pack://test_s25_pack/samples/kick.wav"
"#;
    let manifest = PackManifest {
        id: "test_s25_pack".to_string(),
        name: "S25 Test Pack".to_string(),
        version: "1.0.0".to_string(),
        license_spdx: "CC0-1.0".to_string(),
        ..Default::default()
    };
    write_spack_archive(
        &spack_path,
        &manifest,
        "CC0 1.0 Universal",
        "Test attribution",
        &[
            ("samples/kick.wav", &wav_bytes),
            ("presets/kit.preset.toml", kit_toml.as_bytes()),
        ],
    )
    .expect("write .spack archive");

    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;

    // 1. Add asset & verify BLAKE3 OK
    assert!(s.apply(Command::AddProjectAsset {
        path: wav_path.to_string_lossy().into_owned(),
        auto_slice: false,
        slice_threshold: 0.15,
    }));
    let rep1 = verify_project_assets(&s.project);
    assert_eq!(rep1.len(), 1);
    assert!(matches!(rep1[0].2, AssetCheckStatus::Ok { .. }));

    // 2. Modify bytes -> HashMismatch, then Relink -> Ok
    let mut mod_frames = frames.clone();
    mod_frames[10] = (0.99, -0.99);
    write_test_stereo_wav(&wav_path, sr, &mod_frames);
    let rep2 = verify_project_assets(&s.project);
    assert!(matches!(rep2[0].2, AssetCheckStatus::HashMismatch { .. }));

    assert!(s.apply(Command::RelinkProjectAsset {
        index: 0,
        new_path: wav_path.to_string_lossy().into_owned(),
    }));
    let rep3 = verify_project_assets(&s.project);
    assert!(matches!(rep3[0].2, AssetCheckStatus::Ok { .. }));

    // 3. Mount .spack & inspect summary
    assert!(s.apply(Command::AddLibraryMount {
        name: "s25_pack".to_string(),
        path: spack_path.to_string_lossy().into_owned(),
        read_only: true,
    }));
    let packs = list_project_pack_summaries(&s.project);
    let found = packs
        .iter()
        .find(|p| p.id == "test_s25_pack")
        .expect("mounted pack discovered");
    assert_eq!(found.preset_uris.len(), 1);
    assert_eq!(found.sample_uris.len(), 1);

    // 4. Assign instrument_preset & verify GraphRunner + TOML roundtrip + undo/redo
    let preset_uri = found.preset_uris[0].clone();
    assert!(s.apply(Command::SetTrackInstrumentPreset {
        track_id: tid,
        preset_uri: Some(preset_uri.clone()),
    }));
    let mut runner = summoner_engine::GraphRunner::new(&s.project);
    let mut out_l = [0.0f32; 64];
    let mut out_r = [0.0f32; 64];
    let ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
    runner.process_block(64, &ctx, &mut [&mut out_l[..], &mut out_r[..]]);
    assert!(out_l.iter().all(|v| v.is_finite()));

    let toml_text = summoner_project::serialize_project_toml(&s.project).expect("serialize");
    let reparsed = summoner_project::parse_project_toml(&toml_text).expect("parse");
    assert_eq!(
        reparsed.tracks[0].instrument_preset.as_deref(),
        Some(preset_uri.as_str())
    );
    assert_eq!(reparsed.library_mounts.len(), 1);
    assert_eq!(reparsed.assets.len(), 1);

    s.undo();
    assert!(s.project.tracks[0].instrument_preset.is_none());
    s.redo();
    assert_eq!(
        s.project.tracks[0].instrument_preset.as_deref(),
        Some(preset_uri.as_str())
    );

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn sprint26_hardware_io_input_echo_and_latency_probe_matrix() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    s.project.tracks[0].sequence = None;
    s.project.tracks[0].clips.clear();
    s.project.tracks[0].nodes.clear();
    s.project.tracks.truncate(1);

    assert!(s.apply(Command::ToggleTrackInputEcho { track_id: tid }));
    assert!(s.project.tracks[0].input_echo);
    assert!(s.apply(Command::SetTrackHardwareIo {
        track_id: tid,
        input_channels: Some((2, 3)),
        output_channels: Some((0, 1)),
    }));
    assert_eq!(s.project.tracks[0].hardware_input_channels, Some((2, 3)));
    assert_eq!(s.project.tracks[0].hardware_output_channels, Some((0, 1)));

    // TOML roundtrip preserves hardware I/O & input_echo
    let toml_text = summoner_project::serialize_project_toml(&s.project).expect("serialize");
    let reparsed = summoner_project::parse_project_toml(&toml_text).expect("parse");
    assert!(reparsed.tracks[0].input_echo);
    assert_eq!(reparsed.tracks[0].hardware_input_channels, Some((2, 3)));

    // GraphRunner routes live hardware input channels (2, 3) when input_echo = true
    let mut runner = summoner_engine::GraphRunner::new(&s.project);
    let ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
    let ch0 = [0.0f32; 64];
    let ch1 = [0.0f32; 64];
    let ch2 = [0.5f32; 64];
    let ch3 = [0.5f32; 64];
    let mut out_l = [0.0f32; 64];
    let mut out_r = [0.0f32; 64];
    runner.process_block_with_input(
        64,
        &ctx,
        Some(&[&ch0[..], &ch1[..], &ch2[..], &ch3[..]]),
        &mut [&mut out_l[..], &mut out_r[..]],
    );
    assert!(
        out_l.iter().any(|v| v.abs() > 0.01),
        "input_echo must route hardware channels (2,3) to track output"
    );

    // Undo / redo roundtrip
    s.undo();
    assert!(s.project.tracks[0].hardware_input_channels.is_none());
    s.redo();
    assert_eq!(s.project.tracks[0].hardware_input_channels, Some((2, 3)));

    // Hardware loopback matrix diagnostic (parity with summon latency-probe)
    let report = summoner_engine::run_loopback_matrix_diagnostic(48_000, 128, 12.0);
    assert!(report.passed, "latency probe failed: {report:?}");
    assert_eq!(report.midi2_ump_events_verified, 256);
    assert_eq!(report.ble_midi_events_verified, 64);
    assert!(report.detection_confidence >= 0.90);
}

#[test]
fn sprint27_musicxml_aaf_adm_bwf_png_and_pdf_exports() {
    use crate::session_interop::*;

    let temp_dir =
        std::env::temp_dir().join(format!("summoner_s27_interop_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).expect("create temp dir");

    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    s.apply(Command::ImportAudioClip {
        track_id: tid,
        file_path: "dummy.wav".to_string(),
        name: "Lead Stem".to_string(),
        start_beat: 0.0,
        duration_beats: 4.0,
    });

    // 1. MusicXML round-trip
    let mxml_path = temp_dir.join("score.musicxml");
    export_project_musicxml_file(&s.project, &mxml_path).expect("export musicxml");
    let mxml_txt = fs::read_to_string(&mxml_path).expect("read musicxml");
    assert!(mxml_txt.contains("<score-partwise"));
    let re_mxml = import_project_musicxml_file(&mxml_path).expect("import musicxml");
    assert!(!re_mxml.tracks.is_empty());

    // 2. AAF XML round-trip
    let aaf_path = temp_dir.join("session.aaf.xml");
    export_project_aaf_file(&s.project, &aaf_path).expect("export aaf");
    let aaf_txt = fs::read_to_string(&aaf_path).expect("read aaf");
    assert!(aaf_txt.starts_with("<?xml") || aaf_txt.contains('<'));
    let re_aaf = import_project_aaf_file(&aaf_path).expect("import aaf");
    assert!(!re_aaf.tracks.is_empty());

    // 3. Dolby Atmos ADM-BWF WAV
    let adm_path = temp_dir.join("spatial.adm.wav");
    export_project_adm_bwf_file(&s.project, &adm_path).expect("export adm-bwf");
    let adm_bytes = fs::read(&adm_path).expect("read adm-bwf");
    assert!(adm_bytes.starts_with(b"RIFF"));
    assert!(adm_bytes.windows(4).any(|w| w == b"WAVE"));
    assert!(adm_bytes.windows(4).any(|w| w == b"axml"));

    // 4. Waveform / Spectrogram / Piano Roll PNGs
    let png_sig: &[u8] = b"\x89PNG\r\n\x1a\n";
    let wave_path = temp_dir.join("wave.png");
    export_project_waveform_png_file(&s.project, &wave_path, Some(1_024)).expect("wave png");
    assert!(fs::read(&wave_path).unwrap().starts_with(png_sig));

    let spec_path = temp_dir.join("spec.png");
    export_project_spectrogram_png_file(&s.project, &spec_path, Some(1_024)).expect("spec png");
    assert!(fs::read(&spec_path).unwrap().starts_with(png_sig));

    let roll_path = temp_dir.join("roll.png");
    export_project_piano_roll_png_file(&s.project, &roll_path).expect("roll png");
    assert!(fs::read(&roll_path).unwrap().starts_with(png_sig));

    // 5. Project Layout PDF
    let pdf_path = temp_dir.join("layout.pdf");
    export_project_layout_pdf_file(&s.project, &pdf_path).expect("layout pdf");
    let pdf_bytes = fs::read(&pdf_path).unwrap();
    assert!(pdf_bytes.starts_with(b"%PDF-1.4"));
    assert!(pdf_bytes.windows(5).any(|w| w == b"%%EOF"));

    let _ = fs::remove_dir_all(&temp_dir);
}
