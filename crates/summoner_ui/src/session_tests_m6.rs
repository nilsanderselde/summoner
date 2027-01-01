// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Milestone 6 session tests (Sprint 28+: Project Doctor, GitSessionDag, Git branching).

use super::{starter_project, Session};
use crate::command::Command;
use crate::session_doctor;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};
use summoner_project::git_dag::{
    git_checkout_branch, git_checkout_commit_project, git_commit_session, git_create_branch,
    git_redo_session, git_undo_session, inspect_git_repo, GitSessionDag,
};
use summoner_project::schema::{
    AssetConfig, ControllerMappingMode, MarkerConfig, MidiMappingConfig, NodeConfig, SequenceConfig,
};
use summoner_project::serialize_project_toml;

#[test]
fn sprint28_project_doctor_dag_and_git_branches_roundtrip() {
    // 1. Clean migrated starter project reports 0 warnings (default 1.0 flags legacy migration)
    let raw_starter = starter_project();
    assert_eq!(
        session_doctor::validate_project_warnings(&raw_starter, None),
        vec![
            "Legacy schema version 1.0 detected — run Migrate Schema to upgrade to 1.1.0"
                .to_string()
        ]
    );
    let mut clean = raw_starter;
    clean.version = "1.1.0".to_string();
    assert!(session_doctor::validate_project_warnings(&clean, None).is_empty());

    // 2. Dirty project triggers every expected warning category
    let mut dirty = clean.clone();
    dirty.version = "1.0".to_string();
    dirty.assets.push(AssetConfig {
        id: "missing-1".to_string(),
        hash: String::new(),
        path: "does_not_exist_sprint28.wav".to_string(),
        auto_slice: false,
        slice_threshold: 0.5,
    });
    let mut dirty_s = Session::new(dirty, None);
    let dirty_tid = dirty_s.project.tracks[0].id;
    dirty_s.apply(Command::ImportAudioClip {
        track_id: dirty_tid,
        file_path: "missing_clip_sprint28.wav".to_string(),
        name: "Missing Clip".to_string(),
        start_beat: 0.0,
        duration_beats: 4.0,
    });
    let mut dirty = dirty_s.project;
    dirty.tracks[0].nodes.push(NodeConfig {
        kind: "TotallyUnknownNodeXYZ".to_string(),
        params: std::collections::HashMap::new(),
        plugin_state: None,
    });
    dirty.master_nodes.push(NodeConfig {
        kind: "UnknownMasterNodeABC".to_string(),
        params: std::collections::HashMap::new(),
        plugin_state: None,
    });
    let warnings = session_doctor::validate_project_warnings(&dirty, None);
    assert!(warnings
        .iter()
        .any(|w| w.contains("Legacy schema version 1.0")));
    assert!(warnings
        .iter()
        .any(|w| w.contains("does_not_exist_sprint28.wav")));
    assert!(warnings
        .iter()
        .any(|w| w.contains("missing_clip_sprint28.wav")));
    assert!(warnings.iter().any(|w| w.contains("TotallyUnknownNodeXYZ")));
    assert!(warnings.iter().any(|w| w.contains("UnknownMasterNodeABC")));

    // 3. MigrateProjectSchema upgrades 1.0 -> 1.1.0 and is undoable
    let mut s = Session::new(dirty.clone(), None);
    assert!(s.apply(Command::MigrateProjectSchema));
    assert_eq!(s.project.version, "1.1.0");
    assert!(s.undo());
    assert_eq!(s.project.version, "1.0");

    // 4. NormalizeProjectOrder canonicalizes permuted collections identically and is undoable
    let mut p1 = starter_project();
    let mut p2 = starter_project();
    let m_a = MarkerConfig {
        name: "Intro".to_string(),
        beat: 0.0,
        end_beat: Some(8.0),
        ..Default::default()
    };
    let m_b = MarkerConfig {
        name: "Chorus".to_string(),
        beat: 16.0,
        end_beat: Some(32.0),
        ..Default::default()
    };
    let c_a = SequenceConfig {
        start_beat: 0.0,
        clip_name: Some("A".to_string()),
        name: "SeqA".to_string(),
        ..Default::default()
    };
    let c_b = SequenceConfig {
        start_beat: 8.0,
        clip_name: Some("B".to_string()),
        name: "SeqB".to_string(),
        ..Default::default()
    };
    let mm_a = MidiMappingConfig {
        channel: 1,
        cc: 10,
        param_id: "gain".to_string(),
        track_id: Some(1),
        mode: ControllerMappingMode::Absolute,
        min_val: 0.0,
        max_val: 1.0,
        soft_takeover: false,
        device_name: None,
    };
    let mm_b = MidiMappingConfig {
        channel: 1,
        cc: 74,
        param_id: "cutoff".to_string(),
        track_id: Some(2),
        mode: ControllerMappingMode::Absolute,
        min_val: 0.0,
        max_val: 1.0,
        soft_takeover: false,
        device_name: None,
    };
    p1.markers = vec![m_b.clone(), m_a.clone()];
    p1.tracks[0].clips = vec![c_b.clone(), c_a.clone()];
    p1.midi_mappings = vec![mm_b.clone(), mm_a.clone()];
    p1.tracks.reverse();

    p2.markers = vec![m_a, m_b];
    p2.tracks[0].clips = vec![c_a, c_b];
    p2.midi_mappings = vec![mm_a, mm_b];

    let mut s1 = Session::new(p1, None);
    let mut s2 = Session::new(p2, None);
    assert!(s1.apply(Command::NormalizeProjectOrder));
    let _ = s2.apply(Command::NormalizeProjectOrder);
    let t1_ids: Vec<u64> = s1.project.tracks.iter().map(|t| t.id).collect();
    let t2_ids: Vec<u64> = s2.project.tracks.iter().map(|t| t.id).collect();
    assert_eq!(t1_ids, t2_ids);
    assert_eq!(
        s1.project.tracks[0]
            .clips
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        s2.project.tracks[0]
            .clips
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        s1.project
            .markers
            .iter()
            .map(|m| m.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Intro", "Chorus"]
    );
    assert_eq!(
        s1.project
            .midi_mappings
            .iter()
            .map(|m| m.cc)
            .collect::<Vec<_>>(),
        vec![10, 74]
    );
    assert!(serialize_project_toml(&s1.project).is_ok());
    assert!(s1.undo());
    assert_eq!(s1.project.markers[0].name, "Chorus");

    // 5. GitSessionDag milestones & RestoreProjectSnapshot
    let mut dag = GitSessionDag::new(s.project.clone(), "producer");
    let mut edited = s.project.clone();
    edited.transport.bpm = 138.0;
    let snap = dag.create_friendly_milestone("Fast bridge", edited);
    let mut edited2 = s.project.clone();
    edited2.transport.bpm = 96.0;
    let _snap2 = dag.create_friendly_milestone("Half-time breakdown", edited2);
    let patch = dag.export_patch();
    assert!(patch.contains("Half-time breakdown"));
    let restored = dag
        .restore_friendly_milestone(&snap.snapshot_id)
        .expect("restore milestone")
        .clone();
    assert_eq!(restored.transport.bpm, 138.0);
    assert!(s.apply(Command::RestoreProjectSnapshot(Box::new(restored))));
    assert_eq!(s.project.transport.bpm, 138.0);
    assert!(s.undo());
    assert_ne!(s.project.transport.bpm, 138.0);

    // 6. Disk-backed git2 commits, branches, undo/redo, non-destructive commit read
    let temp_dir = std::env::temp_dir().join(format!(
        "summoner_sprint28_git_{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&temp_dir).expect("create temp dir");

    let mut base_proj = starter_project();
    base_proj.name = "Repo Base".to_string();
    let _c1 = git_commit_session(&temp_dir, &base_proj, "Initial commit").expect("commit 1");

    let status1 = inspect_git_repo(&temp_dir).expect("inspect repo");
    assert_eq!(status1.commits.len(), 1);
    let base_branch = status1.branch.clone();

    let mut v2 = base_proj.clone();
    v2.name = "Repo V2".to_string();
    v2.transport.bpm = 144.0;
    let c2 = git_commit_session(&temp_dir, &v2, "Bump BPM").expect("commit 2");

    let br_name = git_create_branch(&temp_dir, "patch/alt-tempo").expect("create branch");
    assert_eq!(br_name, "patch/alt-tempo");
    let mut v3 = v2.clone();
    v3.name = "Alt Branch".to_string();
    v3.transport.bpm = 160.0;
    let _c3 = git_commit_session(&temp_dir, &v3, "Alt tempo").expect("commit 3");

    let status2 = inspect_git_repo(&temp_dir).expect("inspect after branch");
    assert_eq!(status2.branch, "patch/alt-tempo");
    assert!(status2.branches.contains(&"patch/alt-tempo".to_string()));
    assert_eq!(status2.commits.len(), 3);

    // Non-destructive snapshot read of c2
    let snap_c2 = git_checkout_commit_project(&temp_dir, &c2).expect("read c2");
    assert_eq!(snap_c2.name, "Repo V2");
    assert_eq!(snap_c2.transport.bpm, 144.0);

    // Git undo & redo on branch
    let undone = git_undo_session(&temp_dir).expect("git undo");
    assert_eq!(undone.name, "Repo V2");
    let redone = git_redo_session(&temp_dir).expect("git redo");
    assert_eq!(redone.name, "Alt Branch");

    // Checkout original branch
    let back = git_checkout_branch(&temp_dir, &base_branch)
        .expect("checkout base")
        .expect("session exists");
    assert_eq!(back.name, "Repo V2");

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn sprint29_acoustic_articulation_gestures_and_audible_graph_runner() {
    use crate::session_articulation::{AcousticFamily, ArticulationGesturePreset};
    use summoner_core::node::ProcessContext;
    use summoner_engine::GraphRunner;
    use summoner_project::schema::ProjectConfig;

    let mut proj = ProjectConfig {
        name: "Acoustic Ensemble".to_string(),
        ..Default::default()
    };
    proj.transport.sample_rate = 48_000;
    proj.transport.bpm = 120.0;

    let mut s = Session::new(proj, None);
    let specs = [
        (
            "Violin",
            "Violin",
            69.0,
            AcousticFamily::BowedStrings,
            ArticulationGesturePreset::StringsPonticelloSweep,
            "bow_position",
        ),
        (
            "Clarinet",
            "Clarinet",
            62.0,
            AcousticFamily::Woodwinds,
            ArticulationGesturePreset::WoodwindDoubleTongue,
            "blowing_pressure",
        ),
        (
            "Piano",
            "ConcertGrandPiano",
            60.0,
            AcousticFamily::GrandPiano,
            ArticulationGesturePreset::PianoChopinNocturne,
            "sustain_pedal",
        ),
        (
            "Guitar",
            "AcousticGuitar",
            55.0,
            AcousticFamily::PluckedStrings,
            ArticulationGesturePreset::PluckPalmMute,
            "palm_mute",
        ),
        (
            "Organ",
            "PipeOrgan",
            48.0,
            AcousticFamily::PipeOrgan,
            ArticulationGesturePreset::OrganGothicCrescendo,
            "cutup_ratio",
        ),
    ];

    let mut track_ids = Vec::new();
    for (label, kind, note, family, preset, check_key) in specs {
        assert_eq!(AcousticFamily::detect(Some(kind)), Some(family));
        assert!(s.apply(Command::AddTrack {
            name: label.to_string(),
            instrument: kind.to_string(),
        }));
        let tid = s.project.tracks.last().unwrap().id;
        track_ids.push(tid);
        assert!(s.apply(Command::AddClip {
            track_id: tid,
            start_beat: 0.0,
            steps: 16,
            step_division: 0.25,
        }));
        for step_idx in [0, 4, 8, 12] {
            s.apply(Command::SetStepActive {
                track_id: tid,
                clip_idx: 0,
                step_idx,
                active: true,
            });
            s.apply(Command::SetStepNote {
                track_id: tid,
                clip_idx: 0,
                step_idx,
                note,
            });
        }
        assert!(s.apply(Command::ApplyArticulationGesture {
            track_id: tid,
            clip_idx: 0,
            preset,
        }));
        let clip = super::track_clip(s.project.tracks.last().unwrap(), 0).unwrap();
        let vals: Vec<f32> = clip
            .steps
            .iter()
            .map(|st| *st.param_locks.get(check_key).expect("param lock present"))
            .collect();
        assert_eq!(vals.len(), 16);
        assert!(
            vals.iter().all(|v| v.is_finite()),
            "{label} {check_key} non-finite"
        );
        let min_v = vals.iter().copied().fold(f32::INFINITY, f32::min);
        let max_v = vals.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        assert!(
            max_v > min_v || preset == ArticulationGesturePreset::OrganGothicCrescendo,
            "{label} {check_key} should vary across clip steps ({min_v}..={max_v})"
        );
    }

    // Preserve fx.* lock when clearing articulation locks, and verify undo restores them
    let violin_id = track_ids[0];
    s.apply(Command::SetStepParamLock {
        track_id: violin_id,
        clip_idx: 0,
        step_idx: 0,
        param: "fx.glide".to_string(),
        value: Some(0.5),
    });
    assert!(s.apply(Command::ClearClipArticulationLocks {
        track_id: violin_id,
        clip_idx: 0,
    }));
    let v_clip = super::track_clip(&s.project.tracks[0], 0).unwrap();
    assert!(!v_clip.steps[0].param_locks.contains_key("bow_position"));
    assert_eq!(v_clip.steps[0].param_locks.get("fx.glide"), Some(&0.5));
    assert!(s.undo());
    let v_clip_restored = super::track_clip(&s.project.tracks[0], 0).unwrap();
    assert!(v_clip_restored.steps[0]
        .param_locks
        .contains_key("bow_position"));

    // Verify audible finite output from all 5 physical-modeling instruments in GraphRunner
    let mut runner = GraphRunner::new(&s.project);
    let mut out_l = vec![0.0f32; 512];
    let mut out_r = vec![0.0f32; 512];
    let mut peak = 0.0f32;
    for blk in 0..24u64 {
        out_l.fill(0.0);
        out_r.fill(0.0);
        let ctx = ProcessContext::new(48_000, 120.0, blk * 512);
        runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
        for (&l, &r) in out_l.iter().zip(out_r.iter()) {
            assert!(l.is_finite() && r.is_finite(), "non-finite sample");
            peak = peak.max(l.abs().max(r.abs()));
        }
    }
    assert!(
        peak > 1e-4,
        "expected audible acoustic ensemble output, got peak={peak}"
    );
}

#[test]
fn sprint30_dirty_flag_tracks_loop_toggle_and_save_clears_it() {
    let mut s = Session::new(starter_project(), None);
    assert!(!s.dirty);
    let initial_loop = s.project.loop_enabled;
    assert!(s.apply(Command::SetLoopEnabled(!initial_loop)));
    assert!(s.dirty);

    let temp_toml = std::env::temp_dir().join(format!(
        "summoner_sprint30_dirty_{}.toml",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let saved_path = s.save(Some(temp_toml.clone())).expect("save session");
    assert_eq!(saved_path, temp_toml);
    assert!(!s.dirty);
    let _ = fs::remove_file(&temp_toml);
}

#[test]
fn sprint35_polyphonic_chords_voicings_voice_leading_and_lane_curves() {
    use crate::session_chords::{ChordVoicingPreset, LaneCurveShape, LaneTarget, VoiceLeadingOp};
    use summoner_core::node::ProcessContext;
    use summoner_engine::GraphRunner;
    use summoner_project::schema::ProjectConfig;

    let mut proj = ProjectConfig {
        name: "Poly Chord Test".to_string(),
        ..Default::default()
    };
    proj.transport.sample_rate = 48_000;
    proj.transport.bpm = 120.0;
    let mut s = Session::new(proj, None);
    assert!(s.apply(Command::AddTrack {
        name: "Grand Piano".to_string(),
        instrument: "ConcertGrandPiano".to_string(),
    }));
    let tid = s.project.tracks[0].id;
    assert!(s.apply(Command::AddClip {
        track_id: tid,
        start_beat: 0.0,
        steps: 8,
        step_division: 0.5,
    }));
    // Activate steps 0 (C4=60) and 4 (G4=67)
    s.apply(Command::SetStepActive {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        active: true,
    });
    s.apply(Command::SetStepNote {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        note: 60.0,
    });
    s.apply(Command::SetStepActive {
        track_id: tid,
        clip_idx: 0,
        step_idx: 4,
        active: true,
    });
    s.apply(Command::SetStepNote {
        track_id: tid,
        clip_idx: 0,
        step_idx: 4,
        note: 67.0,
    });

    // Toggle chord notes add/sort/remove + undo/redo
    assert!(s.apply(Command::ToggleStepChordNote {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        note: 67.0,
    }));
    assert!(s.apply(Command::ToggleStepChordNote {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        note: 64.0,
    }));
    {
        let st = &super::track_clip(&s.project.tracks[0], 0).unwrap().steps[0];
        assert_eq!(st.note, 60.0);
        assert_eq!(st.chord_notes, vec![64.0, 67.0]);
    }
    assert!(s.undo());
    {
        let st = &super::track_clip(&s.project.tracks[0], 0).unwrap().steps[0];
        assert_eq!(st.chord_notes, vec![67.0]);
    }
    assert!(s.redo());
    assert!(s.apply(Command::ToggleStepChordNote {
        track_id: tid,
        clip_idx: 0,
        step_idx: 0,
        note: 64.0,
    }));
    assert_eq!(
        super::track_clip(&s.project.tracks[0], 0).unwrap().steps[0].chord_notes,
        vec![67.0]
    );

    // Voicing presets
    for preset in [
        ChordVoicingPreset::Triad,
        ChordVoicingPreset::Seventh,
        ChordVoicingPreset::OpenSpread,
        ChordVoicingPreset::Drop2,
        ChordVoicingPreset::ClearChord,
    ] {
        assert!(s.apply(Command::ApplyClipChordVoicing {
            track_id: tid,
            clip_idx: 0,
            preset,
        }));
        let st0 = &super::track_clip(&s.project.tracks[0], 0).unwrap().steps[0];
        match preset {
            ChordVoicingPreset::Triad => assert_eq!(st0.chord_notes.len(), 2),
            ChordVoicingPreset::Seventh | ChordVoicingPreset::Drop2 => {
                assert_eq!(st0.chord_notes.len(), 3)
            }
            ChordVoicingPreset::OpenSpread => assert_eq!(st0.chord_notes.len(), 2),
            ChordVoicingPreset::ClearChord => assert!(st0.chord_notes.is_empty()),
            _ => {}
        }
    }

    // Re-stack Triad and test Voice Leading operators
    assert!(s.apply(Command::ApplyClipChordVoicing {
        track_id: tid,
        clip_idx: 0,
        preset: ChordVoicingPreset::Triad,
    }));
    let centroid = |st: &summoner_project::schema::TrackerStepConfig| -> f64 {
        let mut all = vec![st.note];
        all.extend_from_slice(&st.chord_notes);
        all.iter().sum::<f64>() / all.len() as f64
    };
    let dist_before = {
        let c = super::track_clip(&s.project.tracks[0], 0).unwrap();
        (centroid(&c.steps[4]) - centroid(&c.steps[0])).abs()
    };
    assert!(s.apply(Command::ApplyClipVoiceLeading {
        track_id: tid,
        clip_idx: 0,
        op: VoiceLeadingOp::SmoothVoiceLead,
    }));
    let dist_after = {
        let c = super::track_clip(&s.project.tracks[0], 0).unwrap();
        (centroid(&c.steps[4]) - centroid(&c.steps[0])).abs()
    };
    assert!(
        dist_after <= dist_before + 1e-6,
        "SmoothVoiceLead should not increase centroid jump ({dist_before} -> {dist_after})"
    );
    assert!(s.apply(Command::ApplyClipVoiceLeading {
        track_id: tid,
        clip_idx: 0,
        op: VoiceLeadingOp::InvertUp,
    }));
    assert!(s.apply(Command::ApplyClipVoiceLeading {
        track_id: tid,
        clip_idx: 0,
        op: VoiceLeadingOp::InvertDown,
    }));
    assert!(s.apply(Command::ApplyClipVoiceLeading {
        track_id: tid,
        clip_idx: 0,
        op: VoiceLeadingOp::DoubleOctaveBass,
    }));
    assert!(
        super::track_clip(&s.project.tracks[0], 0).unwrap().steps[0]
            .chord_notes
            .len()
            >= 3
    );

    // Transpose clip shifts both note and chord_notes
    let before_n = super::track_clip(&s.project.tracks[0], 0).unwrap().steps[0].note;
    let before_cn = super::track_clip(&s.project.tracks[0], 0).unwrap().steps[0]
        .chord_notes
        .clone();
    assert!(s.apply(Command::TransposeClip {
        track_id: tid,
        clip_idx: 0,
        semitones: 2,
    }));
    let st_t = &super::track_clip(&s.project.tracks[0], 0).unwrap().steps[0];
    assert!((st_t.note - (before_n + 2.0)).abs() < 1e-4);
    assert_eq!(st_t.chord_notes.len(), before_cn.len());
    for (a, b) in st_t.chord_notes.iter().zip(&before_cn) {
        assert!((*a - (*b + 2.0)).abs() < 1e-4);
    }

    // ApplyLaneCurve across all targets and shapes
    for (target, shape) in [
        (LaneTarget::Velocity, LaneCurveShape::Line),
        (LaneTarget::Gate, LaneCurveShape::ExpRamp),
        (LaneTarget::Probability, LaneCurveShape::SineArch),
        (
            LaneTarget::Expression("bow_force".to_string()),
            LaneCurveShape::Triangle,
        ),
        (LaneTarget::Velocity, LaneCurveShape::AccentBeats),
    ] {
        assert!(s.apply(Command::ApplyLaneCurve {
            track_id: tid,
            clip_idx: 0,
            target,
            start_step: 0,
            end_step: 7,
            start_val: 0.2,
            end_val: 0.95,
            shape,
        }));
    }
    let clip_c = super::track_clip(&s.project.tracks[0], 0).unwrap();
    assert!(clip_c.steps[0].velocity > clip_c.steps[1].velocity);
    assert!(clip_c.steps[7].gate > clip_c.steps[0].gate);
    assert!(clip_c.steps[0].param_locks.contains_key("bow_force"));

    // Verify GraphRunner renders polyphonic triad louder than single note
    let mut single_proj = s.project.clone();
    super::track_clip_mut(&mut single_proj.tracks[0], 0)
        .unwrap()
        .steps[0]
        .chord_notes
        .clear();
    let measure_rms = |p: &ProjectConfig| -> f64 {
        let mut runner = GraphRunner::new(p);
        let mut l = vec![0.0f32; 512];
        let mut r = vec![0.0f32; 512];
        let mut sum_sq = 0.0f64;
        for blk in 0..16u64 {
            l.fill(0.0);
            r.fill(0.0);
            let ctx = ProcessContext::new(48_000, 120.0, blk * 512);
            runner.process_block(512, &ctx, &mut [&mut l, &mut r]);
            for (&a, &b) in l.iter().zip(&r) {
                assert!(a.is_finite() && b.is_finite());
                let m = 0.5 * (a + b) as f64;
                sum_sq += m * m;
            }
        }
        (sum_sq / (16.0 * 512.0)).sqrt()
    };
    let rms_single = measure_rms(&single_proj);
    let rms_chord = measure_rms(&s.project);
    assert!(
        rms_single > 1e-3 && rms_chord > rms_single * 1.05,
        "expected polyphonic chord RMS ({rms_chord}) > single note RMS ({rms_single})"
    );
}

#[test]
fn sprint37_orchestral_templates_brass_articulations_and_keyswitches() {
    use crate::session_articulation::{
        default_keyswitches_for_family, AcousticFamily, ArticulationGesturePreset,
    };
    use crate::session_starter::SessionTemplate;
    use summoner_core::node::ProcessContext;
    use summoner_engine::GraphRunner;

    // 1. All 3 new orchestral templates build & render audible, finite, DC-bounded audio
    for tpl in [
        SessionTemplate::StringQuartet,
        SessionTemplate::ChamberPianoTrio,
        SessionTemplate::BrassAndWindsEnsemble,
    ] {
        let proj = tpl.build();
        assert_eq!(proj.k_system_scale.as_deref(), Some("K-20"));
        assert!(proj.tracks.iter().any(|t| t.is_return_track));
        assert!(proj.tracks.iter().any(|t| !t.keyswitches.is_empty()));
        if tpl == SessionTemplate::ChamberPianoTrio {
            assert!(proj.tracks[0].clips[0]
                .steps
                .iter()
                .any(|st| !st.chord_notes.is_empty()));
        }
        let mut runner = GraphRunner::new(&proj);
        let mut l = vec![0.0f32; 512];
        let mut r = vec![0.0f32; 512];
        let mut sum_sq = 0.0f64;
        let mut sum_dc = 0.0f64;
        let blocks = 24usize;
        for blk in 0..blocks {
            l.fill(0.0);
            r.fill(0.0);
            let ctx = ProcessContext::new(
                proj.transport.sample_rate,
                proj.transport.bpm,
                blk as u64 * 512,
            );
            runner.process_block(512, &ctx, &mut [&mut l, &mut r]);
            for (&a, &b) in l.iter().zip(&r) {
                assert!(
                    a.is_finite() && b.is_finite(),
                    "{} non-finite output",
                    tpl.label()
                );
                let m = 0.5 * (a + b) as f64;
                sum_sq += m * m;
                sum_dc += m;
            }
        }
        let n = (blocks * 512) as f64;
        let rms = (sum_sq / n).sqrt();
        let dc = (sum_dc / n).abs();
        assert!(
            rms > 1e-3,
            "{} should be audible, got rms={rms}",
            tpl.label()
        );
        assert!(dc < 0.01, "{} |DC| too high: {dc}", tpl.label());
    }

    // 2. AcousticFamily::Brass detection + all 5 Brass articulation presets + undoable keyswitches
    for kind in [
        "WaveguideBrass",
        "Trumpet",
        "FrenchHorn",
        "Trombone",
        "Tuba",
    ] {
        assert_eq!(
            AcousticFamily::detect(Some(kind)),
            Some(AcousticFamily::Brass)
        );
    }
    let mut s = Session::new(SessionTemplate::Empty.build(), None);
    assert!(s.apply(Command::AddTrack {
        name: "Solo Trumpet".to_string(),
        instrument: "Trumpet".to_string(),
    }));
    let tid = s.project.tracks.last().unwrap().id;
    assert!(s.apply(Command::AddClip {
        track_id: tid,
        start_beat: 0.0,
        steps: 8,
        step_division: 0.5,
    }));
    for &preset in ArticulationGesturePreset::presets_for(AcousticFamily::Brass) {
        assert!(s.apply(Command::ApplyArticulationGesture {
            track_id: tid,
            clip_idx: 0,
            preset,
        }));
        let st = &super::track_clip(s.project.tracks.last().unwrap(), 0)
            .unwrap()
            .steps[0];
        assert!(st.param_locks.contains_key("mute"));
        assert!(st.param_locks.contains_key("breath_pressure"));
    }
    let brass_ks = default_keyswitches_for_family(AcousticFamily::Brass);
    assert_eq!(brass_ks.len(), 5);
    assert!(s.apply(Command::SetTrackKeyswitches {
        track_id: tid,
        keyswitches: brass_ks.clone(),
    }));
    assert_eq!(s.project.tracks.last().unwrap().keyswitches.len(), 5);
    assert!(s.undo());
    assert!(s.project.tracks.last().unwrap().keyswitches.is_empty());
    assert!(s.redo());
    assert_eq!(s.project.tracks.last().unwrap().keyswitches.len(), 5);

    // 3. Keyswitch scheduling: silent MIDI 14 (Straight Mute) vs MIDI 12 (Open) changes Trumpet output
    let render_with_ks = |ks_midi: f64| -> Vec<f32> {
        let mut p = s.project.clone();
        // Remove empty Track 1 so only Solo Trumpet sounds
        p.tracks.retain(|t| t.id == tid);
        let clip = super::track_clip_mut(&mut p.tracks[0], 0).unwrap();
        for st in &mut clip.steps {
            st.active = false;
            st.param_locks.clear();
        }
        clip.steps[0].active = true;
        clip.steps[0].note = ks_midi;
        clip.steps[1].active = true;
        clip.steps[1].note = 67.0;
        clip.steps[1].velocity = 0.85;
        clip.steps[1].gate = 0.95;

        let mut runner = GraphRunner::new(&p);
        let mut l = vec![0.0f32; 512];
        let mut r = vec![0.0f32; 512];
        let mut mono = Vec::with_capacity(512 * 36);
        for blk in 0..36u64 {
            l.fill(0.0);
            r.fill(0.0);
            let ctx = ProcessContext::new(48_000, 120.0, blk * 512);
            runner.process_block(512, &ctx, &mut [&mut l, &mut r]);
            for (&a, &b) in l.iter().zip(&r) {
                mono.push(0.5 * (a + b));
            }
        }
        mono
    };
    let open_buf = render_with_ks(12.0);
    let mute_buf = render_with_ks(14.0);
    let rms_open = (open_buf
        .iter()
        .map(|&x| (x as f64) * (x as f64))
        .sum::<f64>()
        / open_buf.len() as f64)
        .sqrt();
    let rms_mute = (mute_buf
        .iter()
        .map(|&x| (x as f64) * (x as f64))
        .sum::<f64>()
        / mute_buf.len() as f64)
        .sqrt();
    let rms_diff = (open_buf
        .iter()
        .zip(&mute_buf)
        .map(|(&a, &b)| ((a - b) as f64).powi(2))
        .sum::<f64>()
        / open_buf.len() as f64)
        .sqrt();
    assert!(
        rms_open > 1e-3 && rms_mute > 1e-3,
        "open={rms_open}, mute={rms_mute}"
    );
    assert!(
        rms_diff > 1e-3,
        "keyswitch Straight Mute (14) must alter Trumpet output vs Open (12), diff={rms_diff}"
    );
}

#[test]
fn sprint41_record_take_passes_comping_switch_and_punch_workflow() {
    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;

    // Default loop_record_comp=false is omitted from TOML serialization
    let raw_default = serialize_project_toml(&s.project).expect("serialize default");
    assert!(!raw_default.contains("loop_record_comp"));

    // Enable punch range 4..8 and loop-record comp mode
    assert!(s.apply(Command::SetPunchRange {
        punch_in: Some(4.0),
        punch_out: Some(8.0),
    }));
    assert!(s.apply(Command::SetLoopRecordComp(true)));
    let raw_comp = serialize_project_toml(&s.project).expect("serialize comp");
    assert!(raw_comp.contains("loop_record_comp = true"));

    // Take 1 clamps to active punch window 4..8
    assert!(s.apply(Command::CreateRecordTakePass {
        track_id: tid,
        name: None,
        start_beat: 0.0,
        duration_beats: 16.0,
        file_path: None,
    }));
    assert_eq!(s.project.tracks[0].audio_clips.len(), 1);
    assert_eq!(s.project.tracks[0].arranger_lanes.len(), 1);
    assert!((s.project.tracks[0].audio_clips[0].start_beat - 4.0).abs() < 1e-6);
    assert!((s.project.tracks[0].audio_clips[0].duration_beats - 4.0).abs() < 1e-6);
    assert!(!s.project.tracks[0].arranger_lanes[0].muted);

    // Take 2 in comp mode auto-mutes Take 1 and leaves Take 2 active
    assert!(s.apply(Command::CreateRecordTakePass {
        track_id: tid,
        name: Some("Vocal Double".to_string()),
        start_beat: 0.0,
        duration_beats: 16.0,
        file_path: Some("takes/vocal_2.wav".to_string()),
    }));
    assert_eq!(s.project.tracks[0].audio_clips.len(), 2);
    assert_eq!(s.project.tracks[0].arranger_lanes.len(), 2);
    assert!(s.project.tracks[0].arranger_lanes[0].muted);
    assert!(!s.project.tracks[0].arranger_lanes[1].muted);

    // Switch active take back to lane 0 via ActivateOnlyArrangerLane
    assert!(s.apply(Command::ActivateOnlyArrangerLane {
        track_id: tid,
        lane_index: 0,
    }));
    assert!(!s.project.tracks[0].arranger_lanes[0].muted);
    assert!(s.project.tracks[0].arranger_lanes[1].muted);
    // Re-applying identical state is a no-op
    assert!(!s.apply(Command::ActivateOnlyArrangerLane {
        track_id: tid,
        lane_index: 0,
    }));

    // Undo restores Take 2 active, then removes Take 2, then restores default
    assert!(s.undo());
    assert!(s.project.tracks[0].arranger_lanes[0].muted);
    assert!(!s.project.tracks[0].arranger_lanes[1].muted);
    assert!(s.undo());
    assert_eq!(s.project.tracks[0].audio_clips.len(), 1);
    assert!(s.redo());
    assert_eq!(s.project.tracks[0].audio_clips.len(), 2);
}

#[test]
fn sprint42_automation_tension_transform_and_adaptive_thinning() {
    use summoner_project::schema::{interpolate_automation_segment, AutomationCurve};

    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    let param = "track.gain".to_string();

    // 1. Add diagonal linear ramp with redundant collinear midpoint + tension test
    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: tid,
        node_idx: None,
        param_id: param.clone(),
        beat: 0.0,
        value: 0.0,
        curve: AutomationCurve::Linear,
    }));
    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: tid,
        node_idx: None,
        param_id: param.clone(),
        beat: 2.0,
        value: 0.5,
        curve: AutomationCurve::Linear,
    }));
    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: tid,
        node_idx: None,
        param_id: param.clone(),
        beat: 4.0,
        value: 1.0,
        curve: AutomationCurve::Smooth,
    }));
    assert!(s.apply(Command::UpsertAutomationPoint {
        track_id: tid,
        node_idx: None,
        param_id: param.clone(),
        beat: 8.0,
        value: 0.2,
        curve: AutomationCurve::Smooth,
    }));

    // Adaptive collinear thinning drops beat 2.0 midpoint (on 0.0..4.0 ramp)
    assert!(s.apply(Command::ThinAutomationLane {
        track_id: tid,
        node_idx: None,
        param_id: param.clone(),
        tolerance: 1e-3,
    }));
    let lane = s
        .project
        .automation_lanes
        .iter()
        .find(|l| l.matches_target(tid, None, &param))
        .expect("lane exists");
    assert_eq!(lane.events.len(), 3);

    // 2. Bezier/tension bending alters mid-segment interpolated value
    let mid_before = interpolate_automation_segment(&lane.events[0], &lane.events[1], 0.5);
    assert!(s.apply(Command::SetAutomationPointTension {
        track_id: tid,
        node_idx: None,
        param_id: param.clone(),
        event_idx: 0,
        tension: 0.75,
    }));
    let lane = s
        .project
        .automation_lanes
        .iter()
        .find(|l| l.matches_target(tid, None, &param))
        .expect("lane exists");
    let mid_after = interpolate_automation_segment(&lane.events[0], &lane.events[1], 0.5);
    assert!(
        (mid_after - mid_before).abs() > 0.1,
        "tension must bend linear segment: before={mid_before} after={mid_after}"
    );
    // Smooth segment promotes cleanly to Bezier with control points
    assert!(s.apply(Command::SetAutomationPointTension {
        track_id: tid,
        node_idx: None,
        param_id: param.clone(),
        event_idx: 1,
        tension: -0.6,
    }));
    let lane = s
        .project
        .automation_lanes
        .iter()
        .find(|l| l.matches_target(tid, None, &param))
        .expect("lane exists");
    assert_eq!(lane.events[1].curve, AutomationCurve::Bezier);
    assert!(lane.events[1].bezier.is_some());

    // 3. Multi-point nudge, value scale, delete, and undo/redo
    assert!(s.apply(Command::TransformAutomationPoints {
        track_id: tid,
        node_idx: None,
        param_id: param.clone(),
        indices: vec![0, 1],
        beat_delta: 0.5,
        value_delta: 0.1,
        value_scale: 0.8,
        min: 0.0,
        max: 1.5,
        delete: false,
    }));
    let lane = s
        .project
        .automation_lanes
        .iter()
        .find(|l| l.matches_target(tid, None, &param))
        .expect("lane exists");
    assert!((lane.events[0].resolved_beat(48000, 120.0) - 0.5).abs() < 1e-6);

    assert!(s.apply(Command::TransformAutomationPoints {
        track_id: tid,
        node_idx: None,
        param_id: param.clone(),
        indices: vec![0],
        beat_delta: 0.0,
        value_delta: 0.0,
        value_scale: 1.0,
        min: 0.0,
        max: 1.5,
        delete: true,
    }));
    let lane = s
        .project
        .automation_lanes
        .iter()
        .find(|l| l.matches_target(tid, None, &param))
        .expect("lane exists");
    assert_eq!(lane.events.len(), 2);
    assert!(s.undo());
    let lane = s
        .project
        .automation_lanes
        .iter()
        .find(|l| l.matches_target(tid, None, &param))
        .expect("lane exists");
    assert_eq!(lane.events.len(), 3);
}

#[test]
fn sprint44_chord_identification_and_roman_numerals() {
    use crate::session_chords::{identify_chord, identify_step_chord};
    use summoner_project::schema::TrackerStepConfig;

    // Dm9 in C Major -> ii9, diatonic
    let dm9 = identify_chord(&[50, 53, 57, 60, 64], 0, "Major").expect("Dm9");
    assert_eq!(dm9.symbol, "Dm9");
    assert_eq!(dm9.roman, "ii9");
    assert_eq!(dm9.out_of_scale_count, 0);

    // G13 in C Major -> V13, diatonic (G B D F A E)
    let g13 = identify_chord(&[55, 59, 62, 65, 69, 76], 0, "Major").expect("G13");
    assert_eq!(g13.symbol, "G13");
    assert_eq!(g13.roman, "V13");
    assert_eq!(g13.out_of_scale_count, 0);

    // Bbmaj7 in C Major -> bVIImaj7 with borrowed Bb
    let bbmaj7 = identify_chord(&[58, 62, 65, 69], 0, "Major").expect("Bbmaj7");
    assert_eq!(bbmaj7.symbol, "Bbmaj7");
    assert_eq!(bbmaj7.roman, "bVIImaj7");
    assert!(bbmaj7.out_of_scale_count >= 1);

    // Half-diminished Dm7b5 in C Minor -> iiø7
    let dm7b5 = identify_chord(&[50, 53, 56, 60], 0, "Minor").expect("Dm7b5");
    assert_eq!(dm7b5.symbol, "Dm7b5");
    assert_eq!(dm7b5.roman, "iiø7");

    // Slash inversion C/E
    let c_over_e = identify_chord(&[52, 55, 60], 0, "Major").expect("C/E");
    assert_eq!(c_over_e.symbol, "C/E");
    assert_eq!(c_over_e.roman, "I");

    // Power 5th dyad C5
    let c5 = identify_chord(&[48, 55], 0, "Major").expect("C5");
    assert_eq!(c5.symbol, "C5");
    assert_eq!(c5.roman, "I5");

    // Step wrapper returns None when muted or single-note
    let mut step = TrackerStepConfig {
        note: 50.0,
        chord_notes: vec![53.0, 57.0, 60.0, 64.0],
        active: true,
        muted: false,
        ..Default::default()
    };
    assert_eq!(
        identify_step_chord(&step, 0, "Major").map(|c| c.symbol),
        Some("Dm9".to_string())
    );
    step.muted = true;
    assert!(identify_step_chord(&step, 0, "Major").is_none());
}

#[test]
fn sprint45_section_markers_move_rename_and_tempo_meter_editing() {
    let mut s = Session::new(starter_project(), None);
    assert!(s.apply(Command::AddMarker {
        name: "Intro".to_string(),
        beat: 0.0,
    }));
    assert!(s.apply(Command::AddMarker {
        name: "Verse".to_string(),
        beat: 8.0,
    }));
    assert!(s.apply(Command::AddMarker {
        name: "Chorus".to_string(),
        beat: 16.0,
    }));
    assert!(s.apply(Command::RenameMarker {
        index: 2,
        name: "Bridge".to_string(),
    }));
    assert_eq!(s.project.markers[2].name, "Bridge");

    // Moving Verse past Bridge re-sorts markers cleanly
    assert!(s.apply(Command::MoveMarker {
        index: 1,
        beat: 24.0,
    }));
    assert_eq!(s.project.markers[1].name, "Bridge");
    assert_eq!(s.project.markers[2].name, "Verse");
    assert!((s.project.markers[2].beat - 24.0).abs() < 1e-6);

    // Undo restores order & name
    assert!(s.undo());
    assert_eq!(s.project.markers[1].name, "Verse");
    assert!((s.project.markers[1].beat - 8.0).abs() < 1e-6);

    // Tempo ramp and meter change roundtrip
    assert!(s.apply(Command::UpsertTempoPoint {
        beat: 8.0,
        bpm: 140.0,
        ramp_length_beats: 4.0,
    }));
    assert!(s.apply(Command::UpsertMeterPoint {
        beat: 16.0,
        numerator: 7,
        denominator: 8,
    }));
    assert_eq!(s.project.transport.tempo_points.len(), 1);
    assert!(s.project.transport.tempo_points[0]
        .curve
        .eq_ignore_ascii_case("ramp"));
    assert_eq!(s.project.transport.meter_points.len(), 1);
    assert_eq!(s.project.transport.meter_points[0].numerator, 7);
}

#[test]
fn sprint47_piano_roll_selection_transform_velocity_ramp_and_micro_timing() {
    use crate::session_chords::{LaneCurveShape, LaneTarget};

    let mut s = Session::new(starter_project(), None);
    let tid = s.project.tracks[0].id;
    let t0 = &mut s.project.tracks[0];
    let clip = t0.clips.first_mut().or(t0.sequence.as_mut()).expect("clip");
    clip.steps[0].active = true;
    clip.steps[0].note = 60.0;
    clip.steps[0].chord_notes = vec![64.0, 67.0];
    clip.steps[0].gate = 0.8;
    clip.steps[2].active = true;
    clip.steps[2].note = 62.0;
    clip.steps[2].gate = 0.8;

    // 1. Transpose + Staccato gate scale + micro-timing nudge + crescendo ramp
    assert!(s.apply(Command::TransformSelectedSteps {
        track_id: tid,
        clip_idx: 0,
        step_indices: vec![0, 2],
        semitone_delta: 2,
        step_shift: 0,
        copy: false,
        gate_scale: 0.6,
        micro_delta: -5,
        velocity_ramp: Some((0.35, 0.95)),
        delete: false,
    }));
    let clip = s.project.tracks[0]
        .clips
        .first()
        .or(s.project.tracks[0].sequence.as_ref())
        .unwrap();
    assert!((clip.steps[0].note - 62.0).abs() < 1e-6);
    assert_eq!(clip.steps[0].chord_notes, vec![66.0, 69.0]);
    assert!((clip.steps[0].gate - 0.48).abs() < 1e-4);
    assert_eq!(clip.steps[0].micro_shift, -5);
    assert!((clip.steps[0].velocity - 0.35).abs() < 1e-4);
    assert!((clip.steps[2].velocity - 0.95).abs() < 1e-4);

    // 2. Move right by 1 step, then copy-duplicate right by 1
    assert!(s.apply(Command::TransformSelectedSteps {
        track_id: tid,
        clip_idx: 0,
        step_indices: vec![0, 2],
        semitone_delta: 0,
        step_shift: 1,
        copy: false,
        gate_scale: 1.0,
        micro_delta: 0,
        velocity_ramp: None,
        delete: false,
    }));
    let clip = s.project.tracks[0]
        .clips
        .first()
        .or(s.project.tracks[0].sequence.as_ref())
        .unwrap();
    assert!(!clip.steps[0].active && clip.steps[1].active && clip.steps[3].active);
    assert!(s.undo());
    let clip = s.project.tracks[0]
        .clips
        .first()
        .or(s.project.tracks[0].sequence.as_ref())
        .unwrap();
    assert!(clip.steps[0].active && clip.steps[2].active);

    // 3. ApplyLaneCurve on MicroTiming maps 0..1 -> -50..+50
    assert!(s.apply(Command::ApplyLaneCurve {
        track_id: tid,
        clip_idx: 0,
        target: LaneTarget::MicroTiming,
        start_step: 0,
        end_step: 4,
        start_val: 0.2,
        end_val: 0.8,
        shape: LaneCurveShape::Line,
    }));
    let clip = s.project.tracks[0]
        .clips
        .first()
        .or(s.project.tracks[0].sequence.as_ref())
        .unwrap();
    assert_eq!(clip.steps[0].micro_shift, -30);
    assert_eq!(clip.steps[4].micro_shift, 30);
}

#[test]
fn sprint49_mixer_routing_cycle_prevention_and_sidechain_gr_estimator() {
    let mut s = Session::new(starter_project(), None);
    let t0_id = s.project.tracks[0].id;
    let t1_id = s.project.tracks[1].id;
    assert!(s.apply(Command::AddBusTrack {
        name: "Drum Bus".to_string(),
    }));
    let bus_id = s.project.tracks.last().unwrap().id;
    assert!(s.apply(Command::AddReturnTrack {
        name: "Verb".to_string(),
        effect_kind: "ReverbNode".to_string(),
    }));
    let ret_id = s.project.tracks.last().unwrap().id;

    // 1. Track 0 -> Drum Bus succeeds; reverse sidechain Bus -> Track 0 blocked (cycle)
    assert!(s.apply(Command::SetTrackBusTarget {
        track_id: t0_id,
        bus_target: Some("Drum Bus".to_string()),
    }));
    assert!(crate::session_graph::would_create_track_routing_cycle(
        &s.project, bus_id, t0_id
    ));
    assert!(!s.apply(Command::SetTrackSidechain {
        dest_track_id: t0_id,
        source_track_id: Some(bus_id),
        threshold_db: -18.0,
        ratio: 4.0,
        release_ms: 120.0,
        route_to_aux_input: false,
    }));

    // 2. Track 0 -> Track 1 sidechain succeeds; reverse Track 1 -> Track 0 blocked (cycle)
    assert!(s.apply(Command::SetTrackSidechain {
        dest_track_id: t1_id,
        source_track_id: Some(t0_id),
        threshold_db: -18.0,
        ratio: 4.0,
        release_ms: 120.0,
        route_to_aux_input: false,
    }));
    assert!(!s.apply(Command::SetTrackSidechain {
        dest_track_id: t0_id,
        source_track_id: Some(t1_id),
        threshold_db: -18.0,
        ratio: 4.0,
        release_ms: 120.0,
        route_to_aux_input: false,
    }));

    // 3. Updating parameters on an existing sidechain route still succeeds + audition toggle
    assert!(s.apply(Command::SetTrackSidechain {
        dest_track_id: t1_id,
        source_track_id: Some(t0_id),
        threshold_db: -24.0,
        ratio: 6.0,
        release_ms: 80.0,
        route_to_aux_input: true,
    }));
    assert!(s.apply(Command::ToggleTrackSidechainAudition { track_id: t1_id }));

    // 4. Send Track 0 -> Return Verb succeeds + Pre/Mute toggles; reverse sidechain blocked
    assert!(s.apply(Command::SetTrackSend {
        source_track_id: t0_id,
        target_return_id: ret_id,
        amount: 0.35,
    }));
    assert!(s.apply(Command::ToggleTrackSendPreFader {
        source_track_id: t0_id,
        target_return_id: ret_id,
    }));
    assert!(s.apply(Command::ToggleTrackSendMute {
        source_track_id: t0_id,
        target_return_id: ret_id,
    }));
    assert!(!s.apply(Command::SetTrackSidechain {
        dest_track_id: t0_id,
        source_track_id: Some(ret_id),
        threshold_db: -18.0,
        ratio: 4.0,
        release_ms: 120.0,
        route_to_aux_input: false,
    }));

    // 5. Gain-reduction estimator sanity checks
    assert_eq!(
        crate::session_graph::estimate_sidechain_gr_db(0.0, -18.0, 4.0),
        0.0
    );
    assert_eq!(
        crate::session_graph::estimate_sidechain_gr_db(0.05, -18.0, 4.0),
        0.0
    );
    let gr = crate::session_graph::estimate_sidechain_gr_db(1.0, -18.0, 4.0);
    assert!((gr - (-13.5)).abs() < 1e-3, "expected -13.5 dB, got {gr}");
}

#[test]
fn sprint51_preset_browser_tags_favorites_persistence_and_ab_compare() {
    use crate::preset_catalog::{
        builtin_presets, filter_presets, AbSlot, ChainAbCompare, PresetFavoritesStore,
        PresetFilterQuery,
    };
    use summoner_project::schema::NodeConfig;

    let presets = builtin_presets();
    assert!(presets.len() >= 18);

    let mut q = PresetFilterQuery::default();
    q.toggle_tag("acoustic");
    q.toggle_tag("keys");
    let empty_favs = std::collections::BTreeSet::new();
    let ak = filter_presets(&presets, &q, &empty_favs);
    assert!(!ak.is_empty());
    assert!(ak
        .iter()
        .all(|e| e.tags.iter().any(|t| t == "acoustic") && e.tags.iter().any(|t| t == "keys")));

    q.clear();
    q.toggle_tag("microtonal");
    let micro = filter_presets(&presets, &q, &empty_favs);
    assert!(micro.len() >= 2);

    q.clear();
    q.search = "steinway".to_string();
    let hit = filter_presets(&presets, &q, &empty_favs);
    assert_eq!(hit.len(), 1);
    assert_eq!(hit[0].id, "builtin:grand_steinway_d");

    // Favorites TOML roundtrip in temp dir (never touches real user home!)
    let tmp_path = std::env::temp_dir().join(format!(
        "summoner_sprint51_favs_{}.toml",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut store = PresetFavoritesStore::default();
    assert!(store.toggle("builtin:grand_steinway_d"));
    assert!(store.is_favorite("builtin:grand_steinway_d"));
    store.save_to_path(&tmp_path).expect("save favorites");
    let reloaded = PresetFavoritesStore::load_from_path(&tmp_path);
    assert_eq!(reloaded, store);
    let _ = std::fs::remove_file(&tmp_path);

    let mut fav_q = PresetFilterQuery {
        favorites_only: true,
        ..Default::default()
    };
    let fav_only = filter_presets(&presets, &fav_q, &reloaded.favorite_ids);
    assert_eq!(fav_only.len(), 1);
    assert_eq!(fav_only[0].id, "builtin:grand_steinway_d");
    fav_q.clear();
    assert!(!fav_q.is_active());

    // ChainAbCompare toggle & copy
    let a_nodes = vec![NodeConfig {
        kind: "ConcertGrandPiano".to_string(),
        params: Default::default(),
        plugin_state: None,
    }];
    let b_nodes = vec![NodeConfig {
        kind: "Violin".to_string(),
        params: Default::default(),
        plugin_state: None,
    }];
    let mut ab = ChainAbCompare::default();
    assert_eq!(ab.active, AbSlot::A);
    ab.ensure_a_captured(&a_nodes);
    let switched_to_b = ab.toggle(&a_nodes).expect("toggle to B");
    assert_eq!(ab.active, AbSlot::B);
    assert_eq!(switched_to_b, a_nodes);
    let back_to_a = ab.toggle(&b_nodes).expect("toggle back to A");
    assert_eq!(ab.active, AbSlot::A);
    assert_eq!(back_to_a, a_nodes);
    let to_b_again = ab.toggle(&a_nodes).expect("toggle to B again");
    assert_eq!(to_b_again, b_nodes);
    ab.copy_active_to_other(&b_nodes);
    assert_eq!(ab.slot_a.as_deref(), Some(b_nodes.as_slice()));
    assert_eq!(ab.slot_b.as_deref(), Some(b_nodes.as_slice()));
}
