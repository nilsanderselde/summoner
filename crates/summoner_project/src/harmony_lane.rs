// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

//! Interactive Chord-Track Lane & Per-Note MPE Pitch-Curve Automation (`V6.4`).

use serde::{Deserialize, Serialize};

use crate::schema::{ChordEventConfig, TransportConfig};

/// Canonical chord qualities cycled by interactive chord pills in the DAW UI.
const CHORD_QUALITY_CYCLE: [&str; 7] = ["Maj", "min", "maj7", "min7", "dom7", "sus4", "dim"];

const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// A single normalized-time MPE per-note pitch bend waypoint.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct MpePitchPoint {
    /// Normalized position within the note's gate duration (`0.0..=1.0`).
    pub time_norm: f32,
    /// Pitch offset in semitones relative to the step's nominal pitch (`-24.0..=24.0`).
    pub semitones: f32,
}

/// Deterministic zero-allocation linear interpolation of a step's MPE pitch curve at `t_norm`.
#[inline]
pub fn evaluate_mpe_pitch_curve(points: &[MpePitchPoint], t_norm: f32) -> f32 {
    if points.is_empty() {
        return 0.0;
    }
    let t = t_norm.clamp(0.0, 1.0);
    if points.len() == 1 || t <= points[0].time_norm {
        return points[0].semitones.clamp(-24.0, 24.0);
    }
    let last = points[points.len() - 1];
    if t >= last.time_norm {
        return last.semitones.clamp(-24.0, 24.0);
    }
    for pair in points.windows(2) {
        let a = pair[0];
        let b = pair[1];
        if t >= a.time_norm && t <= b.time_norm {
            let span = (b.time_norm - a.time_norm).max(1e-6);
            let frac = ((t - a.time_norm) / span).clamp(0.0, 1.0);
            return (a.semitones + frac * (b.semitones - a.semitones)).clamp(-24.0, 24.0);
        }
    }
    last.semitones.clamp(-24.0, 24.0)
}

/// Insert or replace an MPE pitch bend point within `0.04` normalized time and keep points sorted.
pub fn upsert_mpe_pitch_point(points: &mut Vec<MpePitchPoint>, time_norm: f32, semitones: f32) {
    let t = time_norm.clamp(0.0, 1.0);
    let st = semitones.clamp(-24.0, 24.0);
    if let Some(existing) = points.iter_mut().find(|p| (p.time_norm - t).abs() <= 0.04) {
        existing.time_norm = t;
        existing.semitones = st;
    } else {
        points.push(MpePitchPoint {
            time_norm: t,
            semitones: st,
        });
    }
    points.sort_by(|a, b| a.time_norm.total_cmp(&b.time_norm));
}

/// Insert or update a master chord event within `0.25` beats on `transport.chord_track`.
pub fn upsert_chord_event(
    transport: &mut TransportConfig,
    beat: f64,
    duration_beats: f64,
    root_note: u8,
    quality: &str,
) {
    let clamped_beat = beat.max(0.0);
    let clamped_dur = duration_beats.max(0.25);
    let root = root_note % 12;
    let q = if quality.trim().is_empty() {
        "Maj"
    } else {
        quality.trim()
    };

    if let Some(existing) = transport
        .chord_track
        .iter_mut()
        .find(|c| (c.beat - clamped_beat).abs() <= 0.25)
    {
        existing.beat = clamped_beat;
        existing.duration_beats = clamped_dur;
        existing.root_note = root;
        existing.quality = q.to_string();
    } else {
        transport.chord_track.push(ChordEventConfig {
            beat: clamped_beat,
            duration_beats: clamped_dur,
            root_note: root,
            quality: q.to_string(),
            bass_note: None,
        });
    }
    transport
        .chord_track
        .sort_by(|a, b| a.beat.total_cmp(&b.beat));
}

/// Remove any chord event within `0.25` beats of `beat`, returning true if one was removed.
pub fn remove_chord_event_at_beat(transport: &mut TransportConfig, beat: f64) -> bool {
    let before = transport.chord_track.len();
    transport
        .chord_track
        .retain(|c| (c.beat - beat).abs() > 0.25);
    transport.chord_track.len() < before
}

/// Cycle chord quality symbol deterministically: `Maj -> min -> maj7 -> min7 -> dom7 -> sus4 -> dim -> Maj`.
pub fn cycle_chord_quality(current: &str) -> &'static str {
    let idx = CHORD_QUALITY_CYCLE
        .iter()
        .position(|&q| q.eq_ignore_ascii_case(current.trim()));
    match idx {
        Some(i) => CHORD_QUALITY_CYCLE[(i + 1) % CHORD_QUALITY_CYCLE.len()],
        None => CHORD_QUALITY_CYCLE[0],
    }
}

/// Format a chord event pill label such as `"C Maj"` or `"F# min7"`.
pub fn format_chord_label(root_note: u8, quality: &str) -> String {
    let name = NOTE_NAMES[(root_note % 12) as usize];
    let q = if quality.trim().is_empty() {
        "Maj"
    } else {
        quality.trim()
    };
    format!("{} {}", name, q)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mpe_pitch_curve_upsert_and_evaluate() {
        let mut curve = Vec::new();
        assert_eq!(evaluate_mpe_pitch_curve(&curve, 0.5), 0.0);

        upsert_mpe_pitch_point(&mut curve, 0.0, 0.0);
        upsert_mpe_pitch_point(&mut curve, 1.0, 12.0);
        // Upsert near 0.5 and verify interpolation & replacement within 0.04
        upsert_mpe_pitch_point(&mut curve, 0.50, 3.0);
        upsert_mpe_pitch_point(&mut curve, 0.52, 6.0);
        assert_eq!(curve.len(), 3);
        assert!((evaluate_mpe_pitch_curve(&curve, 0.26) - 3.0).abs() < 1e-4);
        assert!((evaluate_mpe_pitch_curve(&curve, 0.52) - 6.0).abs() < 1e-4);
        assert!((evaluate_mpe_pitch_curve(&curve, 1.5) - 12.0).abs() < 1e-4);
    }

    #[test]
    fn test_chord_track_upsert_remove_cycle_and_format() {
        let mut transport = TransportConfig::default();
        upsert_chord_event(&mut transport, 4.0, 4.0, 7, "min");
        upsert_chord_event(&mut transport, 0.0, 4.0, 5, "Maj");
        assert_eq!(transport.chord_track.len(), 2);
        assert_eq!(transport.chord_track[0].beat, 0.0);
        assert_eq!(format_chord_label(6, "min7"), "F# min7");

        // Update within 0.25 beats replaces rather than duplicates
        upsert_chord_event(&mut transport, 0.1, 4.0, 5, "min7");
        assert_eq!(transport.chord_track.len(), 2);
        assert_eq!(transport.chord_track[0].quality, "min7");

        assert!(remove_chord_event_at_beat(&mut transport, 4.0));
        assert_eq!(transport.chord_track.len(), 1);
        assert!(!remove_chord_event_at_beat(&mut transport, 99.0));

        assert_eq!(cycle_chord_quality("Maj"), "min");
        assert_eq!(cycle_chord_quality("dim"), "Maj");
        assert_eq!(cycle_chord_quality("unknown"), "Maj");
    }
}
