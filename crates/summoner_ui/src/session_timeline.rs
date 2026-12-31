// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Timeline markers, chord track, key changes, tempo map, and meter mutations.

use summoner_project::schema::{
    ChordEventConfig, KeyPointConfig, MarkerConfig, MeterPointConfig, ProjectConfig,
    TempoPointConfig,
};

pub fn apply_chord_progression(
    project: &mut ProjectConfig,
    root_note: u8,
    chords: Vec<(u8, String)>,
    bar_beats: f64,
) -> bool {
    if chords.is_empty() || !bar_beats.is_finite() {
        return false;
    }
    let dur = bar_beats.clamp(1.0, 16.0);
    project.transport.chord_track = chords
        .into_iter()
        .enumerate()
        .map(|(i, (offset, quality))| ChordEventConfig {
            beat: i as f64 * dur,
            duration_beats: dur,
            root_note: (root_note % 12 + offset) % 12,
            quality,
            bass_note: None,
        })
        .collect();
    true
}

pub fn clear_chord_track(project: &mut ProjectConfig) -> bool {
    if project.transport.chord_track.is_empty() {
        return false;
    }
    project.transport.chord_track.clear();
    true
}

pub fn add_chord_event(
    project: &mut ProjectConfig,
    beat: f64,
    duration_beats: f64,
    root_note: u8,
    quality: String,
) -> bool {
    if !beat.is_finite() || !duration_beats.is_finite() || quality.trim().is_empty() {
        return false;
    }
    project.transport.chord_track.push(ChordEventConfig {
        beat: beat.max(0.0),
        duration_beats: duration_beats.max(0.5),
        root_note: root_note % 12,
        quality: quality.trim().to_string(),
        bass_note: None,
    });
    project
        .transport
        .chord_track
        .sort_by(|a, b| a.beat.total_cmp(&b.beat));
    true
}

pub fn remove_chord_event(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.transport.chord_track.len() {
        return false;
    }
    project.transport.chord_track.remove(index);
    true
}

pub fn add_marker(project: &mut ProjectConfig, name: String, beat: f64) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() || !beat.is_finite() {
        return false;
    }
    project.markers.push(MarkerConfig {
        name: trimmed.to_string(),
        beat: beat.max(0.0),
        ..Default::default()
    });
    project.markers.sort_by(|a, b| a.beat.total_cmp(&b.beat));
    true
}

pub fn remove_marker(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.markers.len() {
        return false;
    }
    project.markers.remove(index);
    true
}

pub fn clear_markers(project: &mut ProjectConfig) -> bool {
    if project.markers.is_empty() {
        return false;
    }
    project.markers.clear();
    true
}

pub fn upsert_key_point(
    project: &mut ProjectConfig,
    beat: f64,
    root_note: u8,
    scale_type: String,
) -> bool {
    if !beat.is_finite() {
        return false;
    }
    let scale = scale_type.trim();
    if scale.is_empty() {
        return false;
    }
    let b = beat.max(0.0);
    let r = root_note % 12;
    let kp = KeyPointConfig {
        beat: b,
        root_note: r,
        scale_type: scale.to_string(),
    };
    if let Some(existing) = project
        .transport
        .key_points
        .iter_mut()
        .find(|p| (p.beat - b).abs() < 1e-4)
    {
        if *existing == kp {
            return false;
        }
        *existing = kp;
    } else {
        project.transport.key_points.push(kp);
    }
    project
        .transport
        .key_points
        .sort_by(|a, b| a.beat.total_cmp(&b.beat));
    true
}

pub fn remove_key_point(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.transport.key_points.len() {
        return false;
    }
    project.transport.key_points.remove(index);
    true
}

pub fn clear_key_points(project: &mut ProjectConfig) -> bool {
    if project.transport.key_points.is_empty() {
        return false;
    }
    project.transport.key_points.clear();
    true
}

pub fn upsert_tempo_point(
    project: &mut ProjectConfig,
    beat: f64,
    bpm: f64,
    ramp_length_beats: f64,
) -> bool {
    if !beat.is_finite() || !bpm.is_finite() || !ramp_length_beats.is_finite() {
        return false;
    }
    let b = beat.max(0.0);
    let next_bpm = bpm.clamp(20.0, 300.0);
    let ramp = ramp_length_beats.clamp(0.0, 64.0);
    let tp = if ramp > 0.0 {
        let start_bpm = project
            .transport
            .tempo_points
            .iter()
            .filter(|p| p.beat < b - 1e-4)
            .max_by(|x, y| x.beat.total_cmp(&y.beat))
            .map(|p| p.target_bpm.unwrap_or(p.bpm))
            .unwrap_or(project.transport.bpm);
        TempoPointConfig {
            beat: b,
            bpm: start_bpm.clamp(20.0, 300.0),
            curve: "ramp".to_string(),
            target_bpm: Some(next_bpm),
            ramp_length_beats: ramp,
        }
    } else {
        TempoPointConfig {
            beat: b,
            bpm: next_bpm,
            curve: "jump".to_string(),
            target_bpm: None,
            ramp_length_beats: 0.0,
        }
    };
    if let Some(existing) = project
        .transport
        .tempo_points
        .iter_mut()
        .find(|p| (p.beat - b).abs() < 1e-4)
    {
        if *existing == tp {
            return false;
        }
        *existing = tp;
    } else {
        project.transport.tempo_points.push(tp);
    }
    project
        .transport
        .tempo_points
        .sort_by(|a, b| a.beat.total_cmp(&b.beat));
    true
}

pub fn remove_tempo_point(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.transport.tempo_points.len() {
        return false;
    }
    project.transport.tempo_points.remove(index);
    true
}

pub fn clear_tempo_points(project: &mut ProjectConfig) -> bool {
    if project.transport.tempo_points.is_empty() {
        return false;
    }
    project.transport.tempo_points.clear();
    true
}

pub fn upsert_meter_point(
    project: &mut ProjectConfig,
    beat: f64,
    numerator: u8,
    denominator: u8,
) -> bool {
    if !beat.is_finite() {
        return false;
    }
    let b = beat.max(0.0);
    let num = numerator.clamp(1, 16);
    let den = match denominator {
        2 | 4 | 8 | 16 => denominator,
        _ => 4,
    };
    let mp = MeterPointConfig {
        beat: b,
        numerator: num,
        denominator: den,
    };
    if let Some(existing) = project
        .transport
        .meter_points
        .iter_mut()
        .find(|p| (p.beat - b).abs() < 1e-4)
    {
        if *existing == mp {
            return false;
        }
        *existing = mp;
    } else {
        project.transport.meter_points.push(mp);
    }
    project
        .transport
        .meter_points
        .sort_by(|a, b| a.beat.total_cmp(&b.beat));
    true
}

pub fn remove_meter_point(project: &mut ProjectConfig, index: usize) -> bool {
    if index >= project.transport.meter_points.len() {
        return false;
    }
    project.transport.meter_points.remove(index);
    true
}

pub fn clear_meter_points(project: &mut ProjectConfig) -> bool {
    if project.transport.meter_points.is_empty() {
        return false;
    }
    project.transport.meter_points.clear();
    true
}

/// Generate a voice-led chord progression & matching root key point using `summoner_harmony`.
pub fn harmonize_timeline(
    project: &mut ProjectConfig,
    style_id: &str,
    tonic: u8,
    bars: usize,
    seed: u64,
) -> bool {
    let Some(style) = summoner_harmony::ProgressionStyle::from_str_id(style_id) else {
        return false;
    };
    let steps = summoner_harmony::generate_voice_led_progression(
        style,
        tonic % 12,
        bars.clamp(1, 32),
        seed,
    );
    let next_chords: Vec<ChordEventConfig> = steps
        .iter()
        .map(|s| ChordEventConfig {
            beat: s.beat,
            duration_beats: s.duration_beats,
            root_note: s.root_note,
            quality: s.quality.clone(),
            bass_note: None,
        })
        .collect();
    let next_keys = vec![KeyPointConfig {
        beat: 0.0,
        root_note: tonic % 12,
        scale_type: style.recommended_scale().to_string(),
    }];
    if project.transport.chord_track == next_chords && project.transport.key_points == next_keys {
        return false;
    }
    project.transport.chord_track = next_chords;
    project.transport.key_points = next_keys;
    true
}

pub fn set_locators(
    project: &mut ProjectConfig,
    locator_a: Option<f64>,
    locator_b: Option<f64>,
) -> bool {
    let a = locator_a.filter(|v| v.is_finite()).map(|v| v.max(0.0));
    let b = locator_b.filter(|v| v.is_finite()).map(|v| v.max(0.0));
    if project.locator_a_beat == a && project.locator_b_beat == b {
        return false;
    }
    project.locator_a_beat = a;
    project.locator_b_beat = b;
    true
}

pub fn set_punch_range(
    project: &mut ProjectConfig,
    punch_in: Option<f64>,
    punch_out: Option<f64>,
) -> bool {
    let pi = punch_in.filter(|v| v.is_finite()).map(|v| v.max(0.0));
    let po = punch_out.filter(|v| v.is_finite()).map(|v| v.max(0.0));
    let (pi, po) = match (pi, po) {
        (Some(a), Some(b)) if b <= a => (Some(a), Some(a + 0.5)),
        other => other,
    };
    if project.punch_in_beat == pi && project.punch_out_beat == po {
        return false;
    }
    project.punch_in_beat = pi;
    project.punch_out_beat = po;
    true
}
