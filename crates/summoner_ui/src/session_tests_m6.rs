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
