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

//! Deterministic voice-led harmonic progression generator (`V9.1`).

use serde::{Deserialize, Serialize};

/// Electronic, modal, and microtonal harmonic progression styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProgressionStyle {
    IdmModal,
    DarkTechno,
    NeoSoul,
    CinematicDorian,
    BohlenPierceAlien,
}

impl ProgressionStyle {
    /// Parse a CLI/UI style identifier into a [`ProgressionStyle`].
    pub fn from_str_id(id: &str) -> Option<Self> {
        match id.trim().to_ascii_lowercase().as_str() {
            "idm-modal" | "idm" => Some(Self::IdmModal),
            "dark-techno" | "techno" => Some(Self::DarkTechno),
            "neo-soul" | "neosoul" => Some(Self::NeoSoul),
            "cinematic-dorian" | "dorian" => Some(Self::CinematicDorian),
            "bohlen-pierce-alien" | "bohlen-pierce" => Some(Self::BohlenPierceAlien),
            _ => None,
        }
    }

    /// Canonical kebab-case identifier string.
    pub fn id(&self) -> &'static str {
        match self {
            Self::IdmModal => "idm-modal",
            Self::DarkTechno => "dark-techno",
            Self::NeoSoul => "neo-soul",
            Self::CinematicDorian => "cinematic-dorian",
            Self::BohlenPierceAlien => "bohlen-pierce-alien",
        }
    }

    /// Recommended master `KeyPointConfig.scale_type` name for this progression style.
    pub fn recommended_scale(&self) -> &'static str {
        match self {
            Self::IdmModal => "Minor",
            Self::DarkTechno => "Phrygian",
            Self::NeoSoul => "Dorian",
            Self::CinematicDorian => "Dorian",
            Self::BohlenPierceAlien => "WholeTone",
        }
    }
}

/// A single generated bar/chord step carrying symbolic harmony and smooth voice-led MIDI notes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeneratedChordStep {
    pub beat: f64,
    pub duration_beats: f64,
    pub root_note: u8,
    pub quality: String,
    pub voiced_midi: Vec<u8>,
}

/// Semitone interval offsets relative to chord root for canonical chord quality symbols.
pub fn quality_intervals(quality: &str) -> &'static [u8] {
    match quality.trim() {
        "Maj" | "maj" => &[0, 4, 7],
        "min" => &[0, 3, 7],
        "maj7" => &[0, 4, 7, 11],
        "min7" => &[0, 3, 7, 10],
        "dom7" => &[0, 4, 7, 10],
        "sus4" => &[0, 5, 7],
        "dim" => &[0, 3, 6],
        "min9" => &[0, 3, 7, 10, 14],
        _ => &[0, 4, 7],
    }
}

/// Place a chord with pitch classes `root_pc + intervals` using minimal movement from `prev_voicing`.
pub fn voice_lead_chord(
    prev_voicing: &[u8],
    root_pc: u8,
    intervals: &[u8],
    register_base: u8,
) -> Vec<u8> {
    let base = register_base.clamp(48, 60);
    let root = root_pc % 12;

    if prev_voicing.is_empty() {
        let mut initial: Vec<u8> = intervals
            .iter()
            .map(|&iv| (base + root + iv).clamp(36, 84))
            .collect();
        initial.sort_unstable();
        initial.dedup();
        return initial;
    }

    let centroid =
        prev_voicing.iter().map(|&n| n as i32).sum::<i32>() / prev_voicing.len().max(1) as i32;

    let mut voiced = Vec::with_capacity(intervals.len());
    for &iv in intervals {
        let pc = (root + iv) % 12;
        let mut best_midi = (base + pc).clamp(36, 84);
        let mut best_cost = i32::MAX;
        for oct in 3u8..=6u8 {
            let cand = oct * 12 + pc;
            if (36..=84).contains(&cand) {
                let centroid_dist = (cand as i32 - centroid).abs();
                let nearest_voice = prev_voicing
                    .iter()
                    .map(|&p| (cand as i32 - p as i32).abs())
                    .min()
                    .unwrap_or(centroid_dist);
                let cost = centroid_dist + nearest_voice * 2;
                if cost < best_cost {
                    best_cost = cost;
                    best_midi = cand;
                }
            }
        }
        voiced.push(best_midi);
    }
    voiced.sort_unstable();
    voiced.dedup();
    voiced
}

const fn style_palette(style: ProgressionStyle) -> &'static [(u8, &'static str)] {
    match style {
        ProgressionStyle::IdmModal => &[
            (0, "min7"),
            (8, "maj7"),
            (5, "sus4"),
            (3, "maj7"),
            (10, "dom7"),
            (7, "min"),
        ],
        ProgressionStyle::DarkTechno => {
            &[(0, "min"), (1, "Maj"), (0, "sus4"), (10, "min"), (6, "dim")]
        }
        ProgressionStyle::NeoSoul => &[
            (2, "min9"),
            (7, "dom7"),
            (0, "maj7"),
            (9, "min7"),
            (5, "maj7"),
        ],
        ProgressionStyle::CinematicDorian => &[
            (0, "min"),
            (5, "Maj"),
            (10, "Maj"),
            (3, "maj7"),
            (7, "min7"),
        ],
        ProgressionStyle::BohlenPierceAlien => {
            &[(0, "sus4"), (3, "dim"), (6, "Maj"), (9, "sus4"), (4, "dim")]
        }
    }
}

/// Generate a deterministic, smoothly voice-led 4-beat-per-bar chord progression.
pub fn generate_voice_led_progression(
    style: ProgressionStyle,
    tonic_pc: u8,
    bars: usize,
    seed: u64,
) -> Vec<GeneratedChordStep> {
    let count = bars.clamp(1, 64);
    let tonic = tonic_pc % 12;
    let palette = style_palette(style);
    let mut rng = seed ^ 0x9E37_79B9_7F4A_7C15;
    let mut prev_voicing: Vec<u8> = Vec::new();
    let mut out = Vec::with_capacity(count);

    for bar in 0..count {
        rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let idx = if bar == 0 {
            0
        } else {
            ((bar + ((rng >> 32) as usize % palette.len().saturating_sub(1).max(1)))
                % palette.len())
            .min(palette.len() - 1)
        };
        let (deg_offset, quality) = palette[idx];
        let root_note = (tonic + deg_offset) % 12;
        let intervals = quality_intervals(quality);
        let voiced_midi = voice_lead_chord(&prev_voicing, root_note, intervals, 52);
        prev_voicing = voiced_midi.clone();

        out.push(GeneratedChordStep {
            beat: (bar as f64) * 4.0,
            duration_beats: 4.0,
            root_note,
            quality: quality.to_string(),
            voiced_midi,
        });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_progression_determinism_and_styles() {
        for style_id in [
            "idm-modal",
            "dark-techno",
            "neo-soul",
            "cinematic-dorian",
            "bohlen-pierce-alien",
        ] {
            let style = ProgressionStyle::from_str_id(style_id).expect("style must parse");
            assert_eq!(style.id(), style_id);
            let a = generate_voice_led_progression(style, 5, 8, 777);
            let b = generate_voice_led_progression(style, 5, 8, 777);
            assert_eq!(a, b);
            assert_eq!(a.len(), 8);
            for step in &a {
                assert!(!step.voiced_midi.is_empty());
                assert!(step.voiced_midi.iter().all(|&n| (36..=84).contains(&n)));
            }
        }
        assert!(ProgressionStyle::from_str_id("unknown-style").is_none());
    }

    #[test]
    fn test_voice_leading_smoothness_threshold() {
        let prog = generate_voice_led_progression(ProgressionStyle::NeoSoul, 2, 12, 42);
        for pair in prog.windows(2) {
            let prev = &pair[0].voiced_midi;
            let next = &pair[1].voiced_midi;
            let total_dist: i32 = next
                .iter()
                .map(|&n| {
                    prev.iter()
                        .map(|&p| (n as i32 - p as i32).abs())
                        .min()
                        .unwrap_or(0)
                })
                .sum();
            let avg_step = total_dist as f32 / next.len().max(1) as f32;
            assert!(
                avg_step <= 5.0,
                "Average voice-leading step exceeded 5.0 st: {avg_step}"
            );
        }
    }
}
