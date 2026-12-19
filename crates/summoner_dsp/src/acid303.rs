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

//! Authentic monophonic TB-303 style acid bassline synthesizer (`Acid303Synth`).
//!
//! Features:
//! - Zero-allocation PolyBLEP band-limited 303 Sawtooth and asymmetric ~48%-duty Square oscillator.
//! - Fixed ~60ms exponential legato pitch slide when overlapping `NoteOn` events arrive while gated.
//! - Per-step accent (`velocity >= 0.85`): simultaneous VCA boost, shortened VCF decay, and an
//!   RC-smoothed stacking "wow" sweep adding extra cutoff & resonance modulation.
//! - 18 dB/oct (half-pole + 3-stage) asymmetric diode-ladder resonant filter.

use crate::traits::SignalProcessor;
use std::f32::consts::PI;
use summoner_core::audio::Sample;
use summoner_core::node::{NodeEvent, ProcessContext};

/// PolyBLEP antialiasing correction residual for phase `t` and phase increment `dt`.
#[inline]
fn poly_blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let u = t / dt;
        u + u - u * u - 1.0
    } else if t > 1.0 - dt {
        let u = (t - 1.0) / dt;
        u * u + u + u + 1.0
    } else {
        0.0
    }
}

/// Soft asymmetric diode clipping junction (`(x + 0.08 x^2).tanh()`).
#[inline]
fn diode_clip(x: f32) -> f32 {
    let xc = x.clamp(-6.0, 6.0);
    (xc + 0.08 * xc * xc).tanh()
}

/// Authentic monophonic acid bass synthesizer (`SignalProcessor`).
#[derive(Debug, Clone)]
pub struct Acid303Synth {
    /// Base filter cutoff in Hz (`60.0..8000.0`).
    pub cutoff: f32,
    /// Filter resonance (`0.0..0.99`, high values push near self-oscillation).
    pub resonance: f32,
    /// Base VCF envelope modulation depth (`0.0..1.0`).
    pub env_mod: f32,
    /// Filter envelope decay time in seconds (`0.04..1.5`).
    pub decay: f32,
    /// Accent intensity (`0.0..1.0`).
    pub accent: f32,
    /// Waveform blend (`< 0.5` = 303 Saw, `>= 0.5` = 303 Square).
    pub waveform: f32,

    phase: f32,
    current_hz: f32,
    target_hz: f32,
    gate_count: u8,
    accented: bool,

    vca_env: f32,
    vcf_env: f32,
    accent_env: f32,
    accent_charge: f32,

    // 4-stage diode-ladder states (half-pole pre-stage + 3 main diode stages)
    s0: f32,
    s1: f32,
    s2: f32,
    s3: f32,
}

impl Default for Acid303Synth {
    fn default() -> Self {
        Self::new()
    }
}

impl Acid303Synth {
    /// Create a new `Acid303Synth` with classic warehouse acid defaults.
    pub fn new() -> Self {
        Self {
            cutoff: 420.0,
            resonance: 0.72,
            env_mod: 0.65,
            decay: 0.32,
            accent: 0.75,
            waveform: 0.0,
            phase: 0.0,
            current_hz: 110.0,
            target_hz: 110.0,
            gate_count: 0,
            accented: false,
            vca_env: 0.0,
            vcf_env: 0.0,
            accent_env: 0.0,
            accent_charge: 0.0,
            s0: 0.0,
            s1: 0.0,
            s2: 0.0,
            s3: 0.0,
        }
    }

    /// Render a single mono sample at `sample_rate` (zero allocations).
    #[inline]
    pub fn process_sample(&mut self, sample_rate: u32) -> f32 {
        let sr = sample_rate.max(8000) as f32;
        if self.gate_count == 0 && self.vca_env < 1e-5 && self.accent_env < 1e-5 {
            self.vca_env = 0.0;
            return 0.0;
        }

        // Fixed ~60ms exponential pitch slide when gliding between overlapping gates.
        let slide_coeff = 1.0 - (-1.0 / (sr * 0.060)).exp();
        self.current_hz += slide_coeff * (self.target_hz - self.current_hz);

        // VCA envelope: crisp ~2.5ms attack when gated, ~18ms release on NoteOff.
        if self.gate_count > 0 {
            let vca_att = 1.0 - (-1.0 / (sr * 0.0025)).exp();
            self.vca_env += vca_att * (1.0 - self.vca_env);
        } else {
            let vca_rel = (-1.0 / (sr * 0.018)).exp();
            self.vca_env *= vca_rel;
        }

        // VCF exponential decay; accented notes snap faster for signature 303 bite.
        let eff_decay = if self.accented {
            (self.decay * (1.0 - 0.52 * self.accent)).max(0.035)
        } else {
            self.decay.max(0.04)
        };
        self.vcf_env *= (-1.0 / (sr * eff_decay)).exp();

        // RC-smoothed accent "wow" sweep envelope (~15ms charge, ~180ms discharge).
        let acc_att = 1.0 - (-1.0 / (sr * 0.015)).exp();
        let acc_rel = (-1.0 / (sr * 0.180)).exp();
        self.accent_charge *= acc_rel;
        self.accent_env += acc_att * (self.accent_charge - self.accent_env);

        // PolyBLEP sawtooth / asymmetric ~48% pulse oscillator.
        let dt = (self.current_hz / sr).clamp(1e-5, 0.45);
        self.phase = (self.phase + dt).rem_euclid(1.0);
        let saw = 2.0 * self.phase - 1.0 - poly_blep(self.phase, dt);
        let osc = if self.waveform < 0.5 {
            saw
        } else {
            let pw = 0.48;
            let mut sq = if self.phase < pw { 1.0 } else { -1.0 };
            sq += poly_blep(self.phase, dt);
            let shifted = (self.phase + (1.0 - pw)).rem_euclid(1.0);
            sq -= poly_blep(shifted, dt);
            sq * 0.90
        };

        // Dynamic cutoff & stacked resonance from VCF envelope + RC accent sweep.
        let env_octaves = self.vcf_env * (self.env_mod * 4.2) + self.accent_env * 2.8;
        let mod_cutoff = (self.cutoff * 2.0f32.powf(env_octaves)).clamp(50.0, sr * 0.42);
        let eff_res = (self.resonance + self.accent_env * 0.14).clamp(0.0, 0.99);

        // 18 dB/oct diode-ladder filter with 2x oversampled integration for high-res stability.
        let fc = mod_cutoff / (sr * 2.0);
        let g = (PI * fc).tan().clamp(1e-4, 0.95);
        let k = eff_res * 3.75;

        for _ in 0..2 {
            let inp = osc - k * self.s3;
            let d0 = diode_clip(inp * 0.85);
            // Half-pole pre-stage (signature 18 dB slope behavior with 3 full stages).
            let g_half = (g * 0.65).clamp(1e-4, 0.95);
            self.s0 += g_half * (d0 - self.s0);
            self.s1 += g * (diode_clip(self.s0) - self.s1);
            self.s2 += g * (diode_clip(self.s1) - self.s2);
            self.s3 += g * (diode_clip(self.s2) - self.s3);
        }

        // Flush denormals and bound state on extreme modulation transitions.
        for st in [&mut self.s0, &mut self.s1, &mut self.s2, &mut self.s3] {
            if !st.is_finite() || st.abs() < 1e-18 {
                *st = 0.0;
            } else {
                *st = st.clamp(-4.0, 4.0);
            }
        }

        let acc_vca = if self.accented {
            1.0 + 0.55 * self.accent
        } else {
            1.0
        };
        let mut out = self.s3 * self.vca_env * acc_vca * 0.85;
        if !out.is_finite() {
            out = 0.0;
        }
        out.clamp(-1.5, 1.5)
    }
}

impl SignalProcessor for Acid303Synth {
    fn name(&self) -> &str {
        "Acid303Synth"
    }

    fn handle_event(&mut self, event: &NodeEvent, ctx: &ProcessContext) {
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, velocity } => {
                let hz = ctx.note_to_hz(note as i32);
                let was_gated = self.gate_count > 0;
                self.gate_count = self.gate_count.saturating_add(1);
                self.target_hz = hz;
                if was_gated {
                    // Overlapping step gate -> legato slide without retriggering envelopes.
                    return;
                }
                self.current_hz = hz;
                self.vcf_env = 1.0;
                let is_acc = velocity >= 0.85;
                self.accented = is_acc;
                if is_acc {
                    // Stack onto RC accent charge capacitor for multi-accent buildup.
                    self.accent_charge = (self.accent_charge + self.accent).min(1.6);
                }
            }
            NodeEvent::NoteOff { .. } => {
                self.gate_count = self.gate_count.saturating_sub(1);
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.cutoff = value.clamp(60.0, 8000.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.resonance = value.clamp(0.0, 0.99);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.env_mod = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { id: 3, value } => {
                self.decay = value.clamp(0.04, 1.5);
            }
            NodeEvent::SetParam { id: 4, value } => {
                self.accent = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { id: 5, value } => {
                self.waveform = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process_block(
        &mut self,
        _inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if outputs.is_empty() {
            return;
        }
        let n = outputs[0].len();
        let sr = ctx.sample_rate.max(8000);
        for i in 0..n {
            let s = self.process_sample(sr);
            for ch in outputs.iter_mut() {
                if i < ch.len() {
                    ch[i] = s;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_acid303_saw_and_square_audible() {
        for waveform in [0.0f32, 1.0] {
            let mut synth = Acid303Synth::new();
            synth.waveform = waveform;
            synth.cutoff = 1200.0;
            let ctx = ProcessContext::new(48000, 136.0, 0);
            synth.handle_event(
                &NodeEvent::NoteOn {
                    note: 45,
                    velocity: 0.7,
                },
                &ctx,
            );
            let mut l = vec![0.0f32; 2048];
            let mut r = vec![0.0f32; 2048];
            let mut outs = [l.as_mut_slice(), r.as_mut_slice()];
            synth.process_block(&[], &mut outs, &ctx);
            let peak = l.iter().fold(0.0f32, |m, &x| m.max(x.abs()));
            assert!(
                peak > 0.05 && peak < 1.5,
                "waveform {} must render audible audio, peak={}",
                waveform,
                peak
            );
        }
    }

    #[test]
    fn test_acid303_overlapping_gate_triggers_60ms_slide() {
        let mut synth = Acid303Synth::new();
        let ctx = ProcessContext::new(48000, 136.0, 0);

        synth.handle_event(
            &NodeEvent::NoteOn {
                note: 36,
                velocity: 0.7,
            },
            &ctx,
        );
        let f_start = synth.current_hz;

        // Overlapping note an octave higher (note 48) before NoteOff -> must slide smoothly.
        synth.handle_event(
            &NodeEvent::NoteOn {
                note: 48,
                velocity: 0.7,
            },
            &ctx,
        );
        assert_eq!(synth.gate_count, 2);
        // Right at NoteOn, frequency starts at previous note rather than snapping.
        assert!((synth.current_hz - f_start).abs() < 1e-3);

        // Release first step; gate_count stays 1.
        synth.handle_event(&NodeEvent::NoteOff { note: 36 }, &ctx);
        assert_eq!(synth.gate_count, 1);

        // Process 60ms (~2880 samples): exponential slide reaches ~63.2% toward target_hz.
        let mut l = vec![0.0f32; 2880];
        let mut outs = [l.as_mut_slice()];
        synth.process_block(&[], &mut outs, &ctx);
        let progress = (synth.current_hz - f_start) / (synth.target_hz - f_start);
        assert!(
            progress > 0.55 && progress < 0.75,
            "60ms exponential slide should be ~63% complete, got {:.3}",
            progress
        );
    }

    #[test]
    fn test_acid303_accent_boosts_gain_shortens_decay_and_sweeps() {
        let ctx = ProcessContext::new(48000, 136.0, 0);

        let mut normal = Acid303Synth::new();
        normal.handle_event(
            &NodeEvent::NoteOn {
                note: 45,
                velocity: 0.60,
            },
            &ctx,
        );
        let mut n_buf = vec![0.0f32; 4096];
        let mut n_out = [n_buf.as_mut_slice()];
        normal.process_block(&[], &mut n_out, &ctx);
        let n_peak = n_buf.iter().fold(0.0f32, |m, &x| m.max(x.abs()));

        let mut accented = Acid303Synth::new();
        accented.handle_event(
            &NodeEvent::NoteOn {
                note: 45,
                velocity: 0.96,
            },
            &ctx,
        );
        let mut a_buf = vec![0.0f32; 4096];
        let mut a_out = [a_buf.as_mut_slice()];
        accented.process_block(&[], &mut a_out, &ctx);
        let a_peak = a_buf.iter().fold(0.0f32, |m, &x| m.max(x.abs()));

        assert!(
            a_peak > n_peak * 1.15,
            "accent peak ({}) should exceed non-accent peak ({})",
            a_peak,
            n_peak
        );
        assert!(accented.accent_env > 0.01);
        // Fast accented decay drops vcf_env noticeably lower after 85ms than unaccented.
        assert!(accented.vcf_env < normal.vcf_env);
    }

    #[test]
    fn test_acid303_param_automation_bounded_at_high_resonance() {
        let mut synth = Acid303Synth::new();
        let ctx = ProcessContext::new(48000, 136.0, 0);
        synth.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: 2600.0,
            },
            &ctx,
        );
        synth.handle_event(&NodeEvent::SetParam { id: 1, value: 0.98 }, &ctx);
        synth.handle_event(&NodeEvent::SetParam { id: 2, value: 0.95 }, &ctx);
        synth.handle_event(&NodeEvent::SetParam { id: 3, value: 0.14 }, &ctx);
        synth.handle_event(&NodeEvent::SetParam { id: 4, value: 0.90 }, &ctx);
        synth.handle_event(
            &NodeEvent::NoteOn {
                note: 48,
                velocity: 1.0,
            },
            &ctx,
        );

        let mut l = vec![0.0f32; 8192];
        let mut outs = [l.as_mut_slice()];
        synth.process_block(&[], &mut outs, &ctx);
        assert!(l.iter().all(|s| s.is_finite() && s.abs() <= 1.5));
        let rms = (l.iter().map(|s| s * s).sum::<f32>() / l.len() as f32).sqrt();
        assert!(rms > 0.02);
    }

    #[test]
    fn test_acid303_respects_microtonal_tuning() {
        let mut synth = Acid303Synth::new();
        let mut ctx_19 = ProcessContext::new(48000, 120.0, 0);
        ctx_19.tuning_edo_divisions = 19;
        synth.handle_event(
            &NodeEvent::NoteOn {
                note: 60,
                velocity: 0.9,
            },
            &ctx_19,
        );
        let expected_hz = ctx_19.note_to_hz(60);
        assert!(
            (synth.target_hz - expected_hz).abs() < 1e-3,
            "Acid303 must obey 19-EDO tuning: expected {expected_hz}, got {}",
            synth.target_hz
        );
    }
}
