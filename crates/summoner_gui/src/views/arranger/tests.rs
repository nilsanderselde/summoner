use super::*;
use summoner_project::create_default_project;

#[test]
fn test_tier21_arranger_renders_without_panic() {
    let mut project = create_default_project("Tier 21 Arranger Test");
    let mut selected_id = Some(1);
    let mut playhead = 0.0;
    let mut ppb = 40.0;
    let mut grid_division = 0.25;
    let mut track_header_width = 180.0;
    let mut waveform_cache = crate::waveform_cache::WaveformCache::new();

    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            show_arranger(
                ui,
                &mut project,
                &mut selected_id,
                &mut playhead,
                false,
                &mut ppb,
                None,
                &mut grid_division,
                &mut track_header_width,
                &mut waveform_cache,
                None,
            );
        });
    });
}

#[test]
fn test_tier21_auto_color_tracks() {
    let mut project = create_default_project("Auto Color");
    auto_color_tracks(&mut project.tracks);
    for track in &project.tracks {
        assert!(track.color.is_some());
    }
}

#[test]
fn test_tier21_normalize_clip() {
    let mut seq = SequenceConfig {
        start_beat: 0.0,
        step_division: 0.25,
        clip_color: None,
        clip_name: None,
        name: "Clip".to_string(),
        is_unique: true,
        steps: vec![
            TrackerStepConfig {
                note: 60.0,
                velocity: 0.5,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
            TrackerStepConfig {
                note: 62.0,
                velocity: 0.25,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
        ],
        fade_in: 0.0,
        fade_out: 0.0,
        is_reversed: false,
        time_stretch: 1.0,
        ..Default::default()
    };
    normalize_clip(&mut seq);
    assert!((seq.steps[0].velocity - 1.0).abs() < 1e-5);
    assert!((seq.steps[1].velocity - 0.5).abs() < 1e-5);
}

#[test]
fn test_tier21_trim_silence() {
    let mut seq = SequenceConfig {
        start_beat: 0.0,
        step_division: 0.25,
        clip_color: None,
        clip_name: None,
        name: "Clip".to_string(),
        is_unique: true,
        steps: vec![
            TrackerStepConfig {
                note: 60.0,
                velocity: 0.0,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: false,
                muted: false,
            },
            TrackerStepConfig {
                note: 62.0,
                velocity: 0.8,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
            TrackerStepConfig {
                note: 64.0,
                velocity: 0.0,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: false,
                muted: false,
            },
        ],
        fade_in: 0.0,
        fade_out: 0.0,
        is_reversed: false,
        time_stretch: 1.0,
        ..Default::default()
    };
    trim_silence(&mut seq);
    assert_eq!(seq.start_beat, 0.25);
    assert_eq!(seq.steps.len(), 1);
    assert_eq!(seq.steps[0].note, 62.0);
}

#[test]
fn test_tier21_split_clip_at() {
    let mut seq = SequenceConfig {
        start_beat: 0.0,
        step_division: 0.25,
        clip_color: None,
        clip_name: None,
        name: "Clip".to_string(),
        is_unique: true,
        steps: vec![
            TrackerStepConfig {
                note: 60.0,
                velocity: 0.8,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
            TrackerStepConfig {
                note: 62.0,
                velocity: 0.8,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
            TrackerStepConfig {
                note: 64.0,
                velocity: 0.8,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
            TrackerStepConfig {
                note: 65.0,
                velocity: 0.8,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
        ],
        fade_in: 0.0,
        fade_out: 0.0,
        is_reversed: false,
        time_stretch: 1.0,
        ..Default::default()
    };
    split_clip_at(&mut seq, 0.5); // split after 2 steps
    assert_eq!(seq.steps.len(), 2);
}

#[test]
fn test_tier32_fill_loop_region() {
    let mut seq = SequenceConfig {
        start_beat: 0.0,
        step_division: 0.25,
        clip_color: None,
        clip_name: None,
        name: "Clip".to_string(),
        is_unique: true,
        steps: vec![
            TrackerStepConfig {
                note: 60.0,
                velocity: 0.8,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
            TrackerStepConfig {
                note: 62.0,
                velocity: 0.8,
                gate: 0.5,
                probability: 1.0,
                ratchet: 1,
                micro_shift: 0,
                swing: 0.0,
                pan: 0.0,
                pitch_offset: 0.0,
                mpe_pitch_curve: Vec::new(),
                param_locks: std::collections::BTreeMap::new(),
                active: true,
                muted: false,
            },
        ],
        fade_in: 0.0,
        fade_out: 0.0,
        is_reversed: false,
        time_stretch: 1.0,
        ..Default::default()
    };
    fill_loop_region(&mut seq, 0.0, 2.0); // 2 beats loop = 8 steps at 0.25 div (4 copies of 2 steps)
    assert_eq!(seq.steps.len(), 8);
    assert_eq!(seq.start_beat, 0.0);
}

#[test]
fn test_tier32_arranger_state_clipboard() {
    let mut state = ArrangerState::default();
    assert!(state.clipboard_clip.is_none());
    let seq = SequenceConfig::default();
    state.clipboard_clip = Some(seq);
    assert!(state.clipboard_clip.is_some());
}

#[test]
fn test_ruler_time_formatting() {
    // At 120 BPM, 4 beats = 2.0s
    assert_eq!(format_bars_beats(0.0), "1.1.00");
    assert_eq!(format_bars_beats(4.0), "2.1.00");
    assert_eq!(format_bars_beats(5.5), "2.2.50");

    assert_eq!(format_minutes_seconds(0.0, 120.0), "00:00.000");
    assert_eq!(format_minutes_seconds(4.0, 120.0), "00:02.000");

    assert_eq!(format_smpte(0.0, 120.0, 24.0), "00:00:00:00");
    assert_eq!(format_smpte(4.0, 120.0, 24.0), "00:00:02:00");
}

#[test]
fn test_arranger_audio_clip_and_state_defaults() {
    let mut state = ArrangerState::default();
    assert_eq!(state.ruler_format, RulerTimeFormat::BarsBeats);
    assert_eq!(state.default_track_height, 56.0);
    assert!(state.selected_audio_clips.is_empty());

    state
        .selected_audio_clips
        .insert("clip_audio_1".to_string());
    assert!(state.selected_audio_clips.contains("clip_audio_1"));
}
