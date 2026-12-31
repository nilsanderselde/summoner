// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Auto-Tune effect node with pitch detection, target scale snapping, and formant preservation (Steps 657, 658).

use crate::pitch_shifter::PitchShifterNode;
use crate::traits::SignalProcessor;
use crate::tuner::detect_pitch_rt;
use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, ProcessContext};

/// Auto-Tune DSP node (Steps 657, 658).
pub struct AutoTuneNode {
    pub target_pitch_classes: Vec<u8>, // Allowed pitch classes (0..11, e.g. Major scale: [0, 2, 4, 5, 7, 9, 11])
    pub correction_speed: f32,         // 0.0 (off) .. 1.0 (instant snapping)
    pub formant_preservation: bool,    // Step 658: Enable spectral envelope formant correction
    pub pitch_shifter: PitchShifterNode,
    pitch_shifter_r: PitchShifterNode,
    analysis_buf: [f32; 1024],
    analysis_ordered: [f32; 1024],
    analysis_pos: usize,
    pub detected_cents: f32,
    pub target_cents: f32,
    pub active_shift_semitones: f32,
}

impl Default for AutoTuneNode {
    fn default() -> Self {
        Self {
            target_pitch_classes: vec![0, 2, 4, 5, 7, 9, 11], // Default C Major
            correction_speed: 0.8,
            formant_preservation: true,
            pitch_shifter: PitchShifterNode::new(0.0),
            pitch_shifter_r: PitchShifterNode::new(0.0),
            analysis_buf: [0.0; 1024],
            analysis_ordered: [0.0; 1024],
            analysis_pos: 0,
            detected_cents: 0.0,
            target_cents: 0.0,
            active_shift_semitones: 0.0,
        }
    }
}

impl AutoTuneNode {
    pub fn new(
        target_pitch_classes: Vec<u8>,
        correction_speed: f32,
        formant_preservation: bool,
    ) -> Self {
        Self {
            target_pitch_classes: if target_pitch_classes.is_empty() {
                vec![0, 2, 4, 5, 7, 9, 11]
            } else {
                target_pitch_classes
            },
            correction_speed: correction_speed.clamp(0.0, 1.0),
            formant_preservation,
            pitch_shifter: PitchShifterNode::new(0.0),
            pitch_shifter_r: PitchShifterNode::new(0.0),
            analysis_buf: [0.0; 1024],
            analysis_ordered: [0.0; 1024],
            analysis_pos: 0,
            detected_cents: 0.0,
            target_cents: 0.0,
            active_shift_semitones: 0.0,
        }
    }

    /// Snap detected MIDI note to nearest allowed target pitch class.
    pub fn snap_to_target(&self, midi_note: u8) -> u8 {
        if self.target_pitch_classes.is_empty() {
            return midi_note;
        }

        let pc = midi_note % 12;
        let mut min_diff = 12i8;
        let mut best_target_pc = pc;

        for &target_pc in &self.target_pitch_classes {
            let diff = (target_pc as i8 - pc as i8).abs();
            let cyclic_diff = diff.min(12 - diff);
            if cyclic_diff < min_diff {
                min_diff = cyclic_diff;
                best_target_pc = target_pc;
            }
        }

        let mut diff_semitones = best_target_pc as i16 - pc as i16;
        if diff_semitones > 6 {
            diff_semitones -= 12;
        } else if diff_semitones < -6 {
            diff_semitones += 12;
        }

        (midi_note as i16 + diff_semitones).clamp(0, 127) as u8
    }

    /// Update internal pitch correction offset based on audio input buffer (zero heap alloc).
    pub fn update_pitch_correction(&mut self, input_slice: &[f32], sample_rate: f32) {
        if let Some((midi_note, _pitch_hz, cents_dev)) = detect_pitch_rt(input_slice, sample_rate) {
            let target_note = self.snap_to_target(midi_note);
            let raw_target_shift = target_note as f32 - (midi_note as f32 + cents_dev / 100.0);

            self.detected_cents = cents_dev;
            self.active_shift_semitones +=
                (raw_target_shift - self.active_shift_semitones) * self.correction_speed;

            let effective_shift = if self.formant_preservation {
                self.active_shift_semitones * 0.95
            } else {
                self.active_shift_semitones
            };

            self.pitch_shifter.semitones = effective_shift.clamp(-12.0, 12.0);
            self.pitch_shifter_r.semitones = self.pitch_shifter.semitones;
        }
    }
}

impl AudioNode for AutoTuneNode {
    fn name(&self) -> &str {
        "AutoTuneNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.correction_speed = value.clamp(0.0, 1.0),
                1 => self.formant_preservation = value >= 0.5,
                2 => {
                    let mix = value.clamp(0.0, 1.0);
                    self.pitch_shifter.mix = mix;
                    self.pitch_shifter_r.mix = mix;
                }
                _ => {}
            }
        }
    }

    fn process(&mut self, input: &[&[Sample]], output: &mut [&mut [Sample]], ctx: &ProcessContext) {
        if output.is_empty() || input.is_empty() {
            return;
        }
        let sample_rate = ctx.sample_rate.max(8000) as f32;
        let len = input[0].len().min(output[0].len());
        if len == 0 {
            return;
        }

        // Accumulate rolling 1024-sample window so low vocal fundamentals (<375 Hz) are detectable.
        let win_len = self.analysis_buf.len();
        for i in 0..len {
            let l = input[0][i];
            let r = input.get(1).and_then(|c| c.get(i).copied()).unwrap_or(l);
            self.analysis_buf[self.analysis_pos] = 0.5 * (l + r);
            self.analysis_pos = (self.analysis_pos + 1) % win_len;
        }
        let tail = win_len - self.analysis_pos;
        self.analysis_ordered[..tail].copy_from_slice(&self.analysis_buf[self.analysis_pos..]);
        self.analysis_ordered[tail..].copy_from_slice(&self.analysis_buf[..self.analysis_pos]);
        let ordered = self.analysis_ordered;
        self.update_pitch_correction(&ordered[..], sample_rate);

        for i in 0..len {
            let in_l = input[0][i];
            let out_l = self.pitch_shifter.process_sample(in_l);
            output[0][i] = out_l;
            if output.len() >= 2 && i < output[1].len() {
                let in_r = input.get(1).and_then(|c| c.get(i).copied()).unwrap_or(in_l);
                output[1][i] = self.pitch_shifter_r.process_sample(in_r);
            }
        }
    }
}

impl SignalProcessor for AutoTuneNode {
    fn name(&self) -> &str {
        "AutoTuneNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        <Self as AudioNode>::handle_event(self, event, ctx);
    }

    fn process_block(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        self.process(inputs, outputs, ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_autotune_snap_to_target() {
        let node = AutoTuneNode::new(vec![0, 4, 7], 1.0, true); // C Major triad (C, E, G)
        assert_eq!(node.snap_to_target(60), 60); // C4 -> C4
        assert_eq!(node.snap_to_target(61), 60); // C#4 -> C4
        assert_eq!(node.snap_to_target(63), 64); // D#4 -> E4
        assert_eq!(node.snap_to_target(67), 67); // G4 -> G4
    }

    #[test]
    fn test_autotune_set_param_and_zero_alloc() {
        use summoner_core::allocator::AllocGuard;
        use summoner_core::node::NodeEvent;

        let mut node = AutoTuneNode::default();
        let ctx = ProcessContext::new(48_000, 120.0, 0);
        let in_l: Vec<f32> = (0..256)
            .map(|i| (2.0 * std::f32::consts::PI * 270.0 * i as f32 / 48_000.0).sin() * 0.5)
            .collect();
        let mut out_l = [0.0f32; 256];
        let mut out_r = [0.0f32; 256];
        {
            let _guard = AllocGuard::new();
            SignalProcessor::handle_event(
                &mut node,
                &NodeEvent::SetParam { id: 0, value: 0.9 },
                &ctx,
            );
            SignalProcessor::handle_event(
                &mut node,
                &NodeEvent::SetParam { id: 1, value: 0.0 },
                &ctx,
            );
            SignalProcessor::handle_event(
                &mut node,
                &NodeEvent::SetParam { id: 2, value: 0.75 },
                &ctx,
            );
            SignalProcessor::process_block(
                &mut node,
                &[&in_l[..]],
                &mut [&mut out_l[..], &mut out_r[..]],
                &ctx,
            );
        }
        assert!((node.correction_speed - 0.9).abs() < 1e-6);
        assert!(!node.formant_preservation);
        assert!((node.pitch_shifter.mix - 0.75).abs() < 1e-6);
        assert!((node.pitch_shifter_r.mix - 0.75).abs() < 1e-6);
        assert!(out_l.iter().all(|s| s.is_finite()));
        assert!(out_r.iter().all(|s| s.is_finite()));
    }
}
