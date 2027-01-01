// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Pure step-pattern presets and clip transform helpers (no egui dependency).

use crate::catalog;
use summoner_project::schema::TrackerStepConfig;

/// Quick one-click pattern generators available in the Sequencer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternPreset {
    FourOnFloor,
    Offbeat,
    Euclid5,
    ScaleArp,
}

impl PatternPreset {
    pub const ALL: &'static [PatternPreset] = &[
        PatternPreset::FourOnFloor,
        PatternPreset::Offbeat,
        PatternPreset::Euclid5,
        PatternPreset::ScaleArp,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PatternPreset::FourOnFloor => "4/4 Kick",
            PatternPreset::Offbeat => "Offbeat",
            PatternPreset::Euclid5 => "Euclid 5",
            PatternPreset::ScaleArp => "Scale Arp",
        }
    }
}

/// Replace step activations and musical pitches using a preset pattern.
pub fn apply_pattern_preset(
    steps: &mut [TrackerStepConfig],
    preset: PatternPreset,
    root_note: u8,
    scale_type: &str,
) {
    let len = steps.len();
    if len == 0 {
        return;
    }
    let root = (root_note % 12) as f64;
    let scale_pcs = catalog::scale_pitch_classes(root_note, scale_type);

    match preset {
        PatternPreset::FourOnFloor => {
            for (i, step) in steps.iter_mut().enumerate() {
                step.active = i % 4 == 0;
                step.note = (36.0 + root).clamp(0.0, 127.0);
                step.velocity = if step.active { 0.9 } else { 0.75 };
                step.gate = 0.6;
            }
        }
        PatternPreset::Offbeat => {
            for (i, step) in steps.iter_mut().enumerate() {
                step.active = i % 4 == 2;
                step.note = (67.0 + root).clamp(0.0, 127.0);
                step.velocity = if step.active { 0.72 } else { 0.65 };
                step.gate = 0.35;
            }
        }
        PatternPreset::Euclid5 => {
            let mut hit_idx = 0usize;
            for (i, step) in steps.iter_mut().enumerate() {
                let hit = (i * 5) % len < 5;
                step.active = hit;
                if hit {
                    let pc = scale_pcs[hit_idx % scale_pcs.len()] as f64;
                    let octave_base = 48.0 + if hit_idx % 2 == 1 { 12.0 } else { 0.0 };
                    step.note = (octave_base + pc).clamp(0.0, 127.0);
                    step.velocity = if hit_idx == 0 { 0.92 } else { 0.78 };
                    step.gate = 0.55;
                    hit_idx += 1;
                }
            }
        }
        PatternPreset::ScaleArp => {
            let stride = if len <= 8 { 1 } else { 2 };
            let mut degree = 0usize;
            for (i, step) in steps.iter_mut().enumerate() {
                let active = i % stride == 0;
                step.active = active;
                if active {
                    let cycle = scale_pcs.len().max(1);
                    let up_down_len = if cycle > 1 { cycle * 2 - 2 } else { 1 };
                    let pos = degree % up_down_len;
                    let idx = if pos < cycle { pos } else { up_down_len - pos };
                    let pc = scale_pcs[idx] as f64;
                    let base = 60.0
                        + if idx == 0 && degree >= cycle {
                            12.0
                        } else {
                            0.0
                        };
                    let candidate = base + pc;
                    let note = if pc < root {
                        candidate + 12.0
                    } else {
                        candidate
                    };
                    step.note = note.clamp(0.0, 127.0);
                    step.velocity = if i % 4 == 0 { 0.86 } else { 0.72 };
                    step.gate = 0.75;
                    degree += 1;
                }
            }
        }
    }
}

/// Rotate steps left (`delta < 0`) or right (`delta > 0`) wrapping around.
pub fn rotate_steps(steps: &mut [TrackerStepConfig], delta: isize) {
    let len = steps.len();
    if len <= 1 || delta == 0 {
        return;
    }
    let shift = delta.rem_euclid(len as isize) as usize;
    if shift > 0 {
        steps.rotate_right(shift);
    }
}

/// Transpose every step note (and stacked chord notes) by `semitones`, optionally snapping to the active scale.
pub fn transpose_steps(
    steps: &mut [TrackerStepConfig],
    semitones: i32,
    root_note: u8,
    scale_type: &str,
    scale_lock: bool,
) {
    let shift_one = |note: f64| -> f64 {
        let raw = (note + semitones as f64).clamp(0.0, 127.0);
        if scale_lock {
            catalog::snap_note_to_scale(raw, root_note, scale_type)
        } else {
            raw
        }
    };
    for step in steps.iter_mut() {
        step.note = shift_one(step.note);
        for cn in &mut step.chord_notes {
            *cn = shift_one(*cn);
        }
    }
}

/// Transpose every step (and stacked chord notes) by `degrees` steps inside the track's active scale (diatonic shift).
pub fn transpose_steps_diatonic(
    steps: &mut [TrackerStepConfig],
    degrees: i32,
    root_note: u8,
    scale_type: &str,
) {
    if degrees == 0 {
        return;
    }
    let scale_notes: Vec<i32> = (0..=127)
        .filter(|&m| catalog::is_note_in_scale(m, root_note, scale_type))
        .collect();
    if scale_notes.is_empty() {
        return;
    }
    let max_idx = (scale_notes.len() - 1) as isize;
    let shift_one = |note: f64| -> f64 {
        let cur = note.round() as i32;
        let (mut best_i, mut best_d) = (0usize, i32::MAX);
        for (i, &m) in scale_notes.iter().enumerate() {
            let d = (m - cur).abs();
            if d < best_d {
                best_d = d;
                best_i = i;
            }
        }
        let target_i = (best_i as isize + degrees as isize).clamp(0, max_idx) as usize;
        scale_notes[target_i] as f64
    };
    for step in steps.iter_mut() {
        step.note = shift_one(step.note);
        for cn in &mut step.chord_notes {
            *cn = shift_one(*cn);
        }
    }
}

/// Deterministically generate an in-scale rhythmic/melodic variation from `seed`.
pub fn randomize_steps(
    steps: &mut [TrackerStepConfig],
    seed: u64,
    root_note: u8,
    scale_type: &str,
) {
    if steps.is_empty() {
        return;
    }
    let scale_pcs = catalog::scale_pitch_classes(root_note, scale_type);
    let mut state = seed.max(0x9e37_79b9_7f4a_7c15);
    let mut next_u64 = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for (i, step) in steps.iter_mut().enumerate() {
        let r = next_u64();
        // Slightly favor downbeats for groovier results
        let threshold = if i % 4 == 0 { 68 } else { 44 };
        let active = (r % 100) < threshold;
        step.active = active;
        let pc = scale_pcs[(next_u64() as usize) % scale_pcs.len()] as f64;
        let oct = match next_u64() % 4 {
            0 => 48.0,
            1 | 2 => 60.0,
            _ => 72.0,
        };
        step.note = (oct + pc).clamp(0.0, 127.0);
        step.velocity = 0.55 + ((next_u64() % 40) as f32) * 0.01;
        step.gate = 0.35 + ((next_u64() % 55) as f32) * 0.01;
    }
}

/// Deterministically apply subtle groove humanization (velocity & micro-timing) to active steps.
pub fn humanize_steps(steps: &mut [TrackerStepConfig], seed: u64) {
    let mut state = seed.max(0x517c_c1b7_2722_0a95);
    let mut next_u64 = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for step in steps.iter_mut() {
        if !step.active {
            continue;
        }
        let vel_delta = ((next_u64() % 17) as f32 - 8.0) * 0.01;
        step.velocity = (step.velocity + vel_delta).clamp(0.2, 1.0);
        let micro_delta = (next_u64() % 17) as i32 - 8;
        step.micro_shift = micro_delta.clamp(-8, 8);
    }
}

/// Velocity curve presets applied to active steps inside the Piano Roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VelocityShape {
    RampUp,
    RampDown,
    AccentDownbeats,
    Flat80,
}

/// Apply a deterministic velocity curve to all active steps in `steps`.
pub fn apply_velocity_shape(steps: &mut [TrackerStepConfig], shape: VelocityShape) {
    let active_count = steps.iter().filter(|s| s.active).count();
    if active_count == 0 {
        return;
    }
    let denom = (active_count.saturating_sub(1)).max(1) as f32;
    let mut seen = 0usize;
    for (i, step) in steps.iter_mut().enumerate() {
        if !step.active {
            continue;
        }
        let t = seen as f32 / denom;
        step.velocity = match shape {
            VelocityShape::RampUp => 0.30 + 0.65 * t,
            VelocityShape::RampDown => 0.95 - 0.65 * t,
            VelocityShape::AccentDownbeats => {
                if i % 4 == 0 {
                    0.95
                } else if i % 2 == 0 {
                    0.72
                } else {
                    0.55
                }
            }
            VelocityShape::Flat80 => 0.80,
        };
        seen += 1;
    }
}

/// Distribute `pulses` evenly across `steps.len()` using Bresenham/Euclidean spacing and `rotation`.
pub fn apply_euclidean_steps(
    steps: &mut [TrackerStepConfig],
    pulses: usize,
    rotation: isize,
    root_note: u8,
    scale_type: &str,
) {
    let n = steps.len();
    if n == 0 {
        return;
    }
    let k = pulses.min(n);
    let scale_pcs = catalog::scale_pitch_classes(root_note, scale_type);
    for (i, step) in steps.iter_mut().enumerate() {
        let idx = ((i as isize - rotation).rem_euclid(n as isize)) as usize;
        // Bresenham Euclidean pulse test: pulse whenever floor((idx+1)*k/n) > floor(idx*k/n)
        let active = k > 0 && ((idx + 1) * k) / n > (idx * k) / n;
        step.active = active;
        step.muted = false;
        if active {
            let pc = scale_pcs[idx % scale_pcs.len()] as f64;
            step.note = (60.0 + pc).clamp(0.0, 127.0);
        }
    }
}
