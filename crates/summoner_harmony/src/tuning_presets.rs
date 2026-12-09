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

//! Built-in microtonal Scala (`.scl`) and EDO preset bank plus tuning diagnostics (`V7.3`).

use serde::Serialize;

use crate::edo::EdoTuning;
use crate::scl::SclTuning;

/// Metadata and raw `.scl` source for a built-in microtonal tuning system preset.
#[derive(Debug, Clone, Serialize)]
pub struct TuningPresetInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub period_cents: f64,
    pub notes_per_period: usize,
    pub scl_source: &'static str,
}

/// Built-in curated Scala (`.scl`) tuning presets covering standard, meantone, JI, and non-octave scales.
pub const TUNING_PRESETS: &[TuningPresetInfo] = &[
    TuningPresetInfo {
        id: "12-tet",
        name: "12-TET Standard",
        description: "Standard 12-tone equal temperament (100 cents per semitone)",
        period_cents: 1200.0,
        notes_per_period: 12,
        scl_source: "12-TET Standard\n12\n!\n100.0\n200.0\n300.0\n400.0\n500.0\n600.0\n700.0\n800.0\n900.0\n1000.0\n1100.0\n1200.0\n",
    },
    TuningPresetInfo {
        id: "19-edo",
        name: "19-EDO Meantone",
        description: "19 equal divisions of the octave with sweet meantone thirds and sevenths",
        period_cents: 1200.0,
        notes_per_period: 19,
        scl_source: "19-EDO Meantone\n19\n!\n63.157895\n126.315789\n189.473684\n252.631579\n315.789474\n378.947368\n442.105263\n505.263158\n568.421053\n631.578947\n694.736842\n757.894737\n821.052632\n884.210526\n947.368421\n1010.526316\n1073.684211\n1136.842105\n1200.0\n",
    },
    TuningPresetInfo {
        id: "31-edo",
        name: "31-EDO Quarter-Comma Meantone",
        description: "31 equal divisions of the octave matching classical quarter-comma meantone",
        period_cents: 1200.0,
        notes_per_period: 31,
        scl_source: "31-EDO Quarter-Comma Meantone\n31\n!\n38.709677\n77.419355\n116.129032\n154.838710\n193.548387\n232.258065\n270.967742\n309.677419\n348.387097\n387.096774\n425.806452\n464.516129\n503.225806\n541.935484\n580.645161\n619.354839\n658.064516\n696.774194\n735.483871\n774.193548\n812.903226\n851.612903\n890.322581\n929.032258\n967.741935\n1006.451613\n1045.161290\n1083.870968\n1122.580645\n1161.290323\n1200.0\n",
    },
    TuningPresetInfo {
        id: "bohlen-pierce",
        name: "Bohlen-Pierce 13-Step Tritave",
        description: "Non-octave 13 equal divisions of the 3/1 tritave (~146.3 cents per step)",
        period_cents: 1901.955,
        notes_per_period: 13,
        scl_source: "Bohlen-Pierce 13-Step Tritave\n13\n!\n146.304231\n292.608462\n438.912692\n585.216923\n731.521154\n877.825385\n1024.129616\n1170.433847\n1316.738077\n1463.042308\n1609.346539\n1755.650770\n3/1\n",
    },
    TuningPresetInfo {
        id: "ji-5limit",
        name: "5-Limit Just Intonation",
        description: "Chromatic 12-note scale tuned to pure small-integer 5-limit harmonic ratios",
        period_cents: 1200.0,
        notes_per_period: 12,
        scl_source: "5-Limit Just Intonation\n12\n!\n16/15\n9/8\n6/5\n5/4\n4/3\n45/32\n3/2\n8/5\n5/3\n9/5\n15/8\n2/1\n",
    },
    TuningPresetInfo {
        id: "carlos-alpha",
        name: "Wendy Carlos Alpha",
        description: "Non-octave 9-step scale of ~78.0 cents repeating at a pure 3/2 fifth period",
        period_cents: 702.0,
        notes_per_period: 9,
        scl_source: "Wendy Carlos Alpha\n9\n!\n78.0\n156.0\n234.0\n312.0\n390.0\n468.0\n546.0\n624.0\n702.0\n",
    },
];

/// Return all built-in microtonal tuning presets.
pub fn list_tuning_presets() -> &'static [TuningPresetInfo] {
    TUNING_PRESETS
}

/// Find a built-in tuning preset by `id` or `name` (case-insensitive).
pub fn find_tuning_preset(query: &str) -> Option<&'static TuningPresetInfo> {
    let q = query.trim().to_ascii_lowercase();
    TUNING_PRESETS
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(&q) || p.name.eq_ignore_ascii_case(&q))
}

/// Evaluate frequency in Hz for `note` using a parsed Scala [`SclTuning`] with modulo-period wrap.
#[inline]
pub fn note_to_freq_scl(scl: &SclTuning, note: i32, ref_note: i32, ref_hz: f64) -> f64 {
    let n = scl.cents_or_ratios.len();
    if n == 0 {
        return ref_hz;
    }
    let offset = note - ref_note;
    let periods = offset.div_euclid(n as i32);
    let deg = offset.rem_euclid(n as i32) as usize;
    let period_cents = scl.cents_or_ratios[n - 1];
    let step_cents = if deg == 0 {
        0.0
    } else {
        scl.cents_or_ratios[deg - 1]
    };
    let total_cents = (periods as f64) * period_cents + step_cents;
    ref_hz * 2.0_f64.powf(total_cents / 1200.0)
}

/// Single MIDI note frequency sample in a tuning diagnostic report.
#[derive(Debug, Clone, Serialize)]
pub struct TuningNoteEntry {
    pub midi_note: i32,
    pub freq_hz: f64,
}

/// Diagnostic summary for a Scala preset or custom N-EDO division across MIDI notes 60..=72.
#[derive(Debug, Clone, Serialize)]
pub struct TuningDiagnosticReport {
    pub name: String,
    pub notes_per_period: usize,
    pub period_cents: f64,
    pub ref_hz: f64,
    pub sample_notes: Vec<TuningNoteEntry>,
}

/// Build a [`TuningDiagnosticReport`] for a custom `edo` division or named Scala preset.
pub fn build_tuning_diagnostic(
    preset: Option<&str>,
    edo: Option<u16>,
    ref_hz: f64,
) -> Result<TuningDiagnosticReport, String> {
    let safe_ref_hz = if ref_hz.is_finite() && ref_hz > 1.0 {
        ref_hz
    } else {
        440.0
    };

    if let Some(div) = edo {
        let divisions = div.max(1);
        let tuning = EdoTuning::new(divisions, safe_ref_hz, 69.0);
        let sample_notes = (60..=72)
            .map(|n| TuningNoteEntry {
                midi_note: n,
                freq_hz: tuning.note_to_freq(n as f64),
            })
            .collect();
        return Ok(TuningDiagnosticReport {
            name: format!("{}-EDO", divisions),
            notes_per_period: divisions as usize,
            period_cents: 1200.0,
            ref_hz: safe_ref_hz,
            sample_notes,
        });
    }

    let query = preset.unwrap_or("19-edo");
    let info = find_tuning_preset(query)
        .ok_or_else(|| format!("Unknown tuning preset '{}'. Try --list.", query))?;
    let parsed = SclTuning::parse(info.scl_source)
        .map_err(|e| format!("Failed to parse preset '{}': {}", info.id, e))?;
    let period_cents = parsed.cents_or_ratios.last().copied().unwrap_or(1200.0);
    let sample_notes = (60..=72)
        .map(|n| TuningNoteEntry {
            midi_note: n,
            freq_hz: note_to_freq_scl(&parsed, n, 69, safe_ref_hz),
        })
        .collect();

    Ok(TuningDiagnosticReport {
        name: info.name.to_string(),
        notes_per_period: parsed.num_notes,
        period_cents,
        ref_hz: safe_ref_hz,
        sample_notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_builtin_tuning_presets_parse_cleanly() {
        let presets = list_tuning_presets();
        assert_eq!(presets.len(), 6);
        for p in presets {
            let parsed = SclTuning::parse(p.scl_source).expect("preset .scl must parse");
            assert_eq!(parsed.num_notes, p.notes_per_period);
            assert_eq!(parsed.cents_or_ratios.len(), p.notes_per_period);
            assert!(find_tuning_preset(p.id).is_some());
            assert!(find_tuning_preset(p.name).is_some());
        }
    }

    #[test]
    fn test_scl_period_and_interval_accuracy() {
        let tet = SclTuning::parse(find_tuning_preset("12-tet").unwrap().scl_source).unwrap();
        assert!((note_to_freq_scl(&tet, 69, 69, 440.0) - 440.0).abs() < 1e-6);
        assert!((note_to_freq_scl(&tet, 81, 69, 440.0) - 880.0).abs() < 1e-6);

        let edo19 = SclTuning::parse(find_tuning_preset("19-edo").unwrap().scl_source).unwrap();
        assert!((note_to_freq_scl(&edo19, 69 + 19, 69, 440.0) - 880.0).abs() < 1e-4);

        let bp = SclTuning::parse(find_tuning_preset("bohlen-pierce").unwrap().scl_source).unwrap();
        assert!((note_to_freq_scl(&bp, 69 + 13, 69, 440.0) - 1320.0).abs() < 1e-6);

        let ji = SclTuning::parse(find_tuning_preset("ji-5limit").unwrap().scl_source).unwrap();
        let fifth_ratio =
            note_to_freq_scl(&ji, 69 + 7, 69, 440.0) / note_to_freq_scl(&ji, 69, 69, 440.0);
        assert!((fifth_ratio - 1.5).abs() < 1e-6);
    }

    #[test]
    fn test_build_tuning_diagnostic_preset_and_edo() {
        let bp = build_tuning_diagnostic(Some("bohlen-pierce"), None, 440.0).unwrap();
        assert_eq!(bp.notes_per_period, 13);
        assert_eq!(bp.sample_notes.len(), 13);
        assert!(build_tuning_diagnostic(Some("nonexistent"), None, 440.0).is_err());

        let edo31 = build_tuning_diagnostic(None, Some(31), 432.0).unwrap();
        assert_eq!(edo31.name, "31-EDO");
        assert_eq!(edo31.notes_per_period, 31);
        assert_eq!(edo31.ref_hz, 432.0);
    }
}
