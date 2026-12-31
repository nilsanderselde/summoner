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
