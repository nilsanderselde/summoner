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

//! Procedural 16-pad General MIDI drum kit synthesis (`TR-808`, `TR-909`, `IDM/Glitch`, `Gabber`).

use crate::drum_machine::{DrumMachineDevice, DrumPad};
use crate::sampler::{LoopMode, SampleBuffer};
use std::f32::consts::TAU;
use std::sync::Arc;

/// Selectable factory procedural drum kit characters for `DrumMachineDevice`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrumKitPreset {
    #[default]
    Tr808,
    Tr909,
    IdmGlitch,
    GabberOverdrive,
    AcousticStudio,
}

impl DrumKitPreset {
    /// Parse a numeric `kit` parameter (`0=808, 1=909, 2=IDM, 3=Gabber, 4=Acoustic`).
    pub fn from_f32(v: f32) -> Self {
        match v.round() as i32 {
            1 => Self::Tr909,
            2 => Self::IdmGlitch,
            3 => Self::GabberOverdrive,
            4 => Self::AcousticStudio,
            _ => Self::Tr808,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Tr808 => "TR-808 Analog Kit",
            Self::Tr909 => "TR-909 Punch Kit",
            Self::IdmGlitch => "IDM Micro-Glitch Kit",
            Self::GabberOverdrive => "Gabber Overdrive Kit",
            Self::AcousticStudio => "Acoustic Studio Kit",
        }
    }
}

struct LcgNoise(u64);

impl LcgNoise {
    fn next_bipolar(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32 / 16_777_215.0) * 2.0 - 1.0
    }
}

fn normalize_headroom(buf: &mut [f32], target_peak: f32) {
    let peak = buf.iter().fold(0.0f32, |m, &x| m.max(x.abs()));
    if peak > 1e-6 {
        let g = target_peak / peak;
        for s in buf.iter_mut() {
            *s *= g;
        }
    }
}

fn remove_dc_1pole(buf: &mut [f32], sr: u32) {
    let r = (1.0 - TAU * 18.0 / (sr.max(8_000) as f32)).clamp(0.990, 0.9995);
    let mut x1 = 0.0f32;
    let mut y1 = 0.0f32;
    for s in buf.iter_mut() {
        let x = *s;
        let y = x - x1 + r * y1;
        x1 = x;
        y1 = y;
        *s = y;
    }
}

fn synth_kick(
    sr: u32,
    start_hz: f32,
    end_hz: f32,
    decay_s: f32,
    drive: f32,
    click: f32,
) -> Vec<f32> {
    let len = ((sr as f32) * (decay_s * 1.4).max(0.25)) as usize;
    let mut out = Vec::with_capacity(len);
    let mut phase = 0.0f32;
    let mut rng = LcgNoise(0x1111_2222_3333_4444);
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let pitch_env = (-t / 0.032).exp();
        let freq = end_hz + (start_hz - end_hz) * pitch_env;
        phase += TAU * freq / sr as f32;
        let amp = (-t / decay_s).exp();
        let punch_click = if t < 0.004 {
            // Bipolar beater transient prevents positive DC pulse shift
            (1.0 - t / 0.004) * click * rng.next_bipolar()
        } else {
            0.0
        };
        let raw = phase.sin() * amp + punch_click;
        out.push((raw * drive).tanh());
    }
    remove_dc_1pole(&mut out, sr);
    normalize_headroom(&mut out, 0.96);
    out
}

fn synth_snare(sr: u32, tone_hz: f32, decay_s: f32, snap: f32, hp_coeff: f32) -> Vec<f32> {
    let len = ((sr as f32) * (decay_s * 1.8).max(0.22)) as usize;
    let mut out = Vec::with_capacity(len);
    let mut p1 = 0.0f32;
    let mut p2 = 0.0f32;
    let mut prev_n = 0.0f32;
    let mut hp_n = 0.0f32;
    let mut rng = LcgNoise(0x9E37_79B9_7F4A_7C15);
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let body_env = (-t / (decay_s * 0.55)).exp();
        let wire_env = (-t / decay_s).exp();
        p1 += TAU * (tone_hz * (1.0 + 0.5 * (-t / 0.015).exp())) / sr as f32;
        p2 += TAU * (tone_hz * 1.68) / sr as f32;
        let white = rng.next_bipolar();
        hp_n = hp_coeff * (hp_n + white - prev_n);
        prev_n = white;
        let body = (p1.sin() * 0.65 + p2.sin() * 0.35) * body_env;
        let wires = hp_n * wire_env * snap;
        out.push(((body + wires) * 1.35).tanh());
    }
    normalize_headroom(&mut out, 0.92);
    out
}

fn synth_clap(sr: u32, tail_decay: f32, spread_ms: f32) -> Vec<f32> {
    let len = ((sr as f32) * (tail_decay * 2.2).max(0.28)) as usize;
    let mut out = Vec::with_capacity(len);
    let mut prev_n = 0.0f32;
    let mut hp_n = 0.0f32;
    let mut bp_lp = 0.0f32;
    let mut rng = LcgNoise(0xCAFE_BABE_1337_55AA);
    let step_s = (spread_ms * 0.001).max(0.006);
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let white = rng.next_bipolar();
        hp_n = 0.86 * (hp_n + white - prev_n);
        prev_n = white;
        bp_lp += 0.32 * (hp_n - bp_lp);
        let mut burst = 0.0f32;
        for b in 0..4 {
            let dt = t - (b as f32) * step_s;
            if (0.0..0.014).contains(&dt) {
                burst += (-dt / 0.0045).exp() * 0.85;
            }
        }
        let tail_start = step_s * 3.0;
        let tail = if t >= tail_start {
            (-(t - tail_start) / tail_decay).exp() * 0.65
        } else {
            0.0
        };
        out.push((bp_lp * (burst + tail) * 1.6).tanh());
    }
    normalize_headroom(&mut out, 0.90);
    out
}

fn synth_metallic_hat(sr: u32, decay_s: f32, pitch_mult: f32, brightness: f32) -> Vec<f32> {
    let len = ((sr as f32) * (decay_s * 3.2).clamp(0.08, 0.85)) as usize;
    let mut out = Vec::with_capacity(len);
    const FREQS: [f32; 6] = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0];
    let mut phases = [0.0f32; 6];
    let mut prev_x = 0.0f32;
    let mut hp_y = 0.0f32;
    let mut rng = LcgNoise(0x7777_8888_9999_AAAA);
    let hp_c = (0.86 + brightness * 0.08).clamp(0.75, 0.97);
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let mut sq_sum = 0.0f32;
        for (k, &f) in FREQS.iter().enumerate() {
            phases[k] = (phases[k] + (f * pitch_mult) / sr as f32).fract();
            sq_sum += if phases[k] < 0.5 { 1.0 } else { -1.0 };
        }
        let raw = (sq_sum / 6.0) * 0.72 + rng.next_bipolar() * 0.28;
        hp_y = hp_c * (hp_y + raw - prev_x);
        prev_x = raw;
        let env = (-t / decay_s).exp();
        out.push(hp_y * env);
    }
    normalize_headroom(&mut out, 0.84);
    out
}

fn synth_tom(sr: u32, start_hz: f32, end_hz: f32, decay_s: f32) -> Vec<f32> {
    let len = ((sr as f32) * (decay_s * 2.0).max(0.20)) as usize;
    let mut out = Vec::with_capacity(len);
    let mut phase = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let f = end_hz + (start_hz - end_hz) * (-t / 0.045).exp();
        phase += TAU * f / sr as f32;
        out.push((phase.sin() * (-t / decay_s).exp() * 1.2).tanh());
    }
    normalize_headroom(&mut out, 0.88);
    out
}

fn synth_fm_perc(sr: u32, carrier_hz: f32, ratio: f32, index: f32, decay_s: f32) -> Vec<f32> {
    let len = ((sr as f32) * (decay_s * 2.5).max(0.16)) as usize;
    let mut out = Vec::with_capacity(len);
    let mut cp = 0.0f32;
    let mut mp = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let mod_env = (-t / (decay_s * 0.65)).exp();
        let amp_env = (-t / decay_s).exp();
        mp += TAU * (carrier_hz * ratio) / sr as f32;
        cp += TAU * carrier_hz / sr as f32;
        let sig = (cp + mp.sin() * index * mod_env).sin() * amp_env;
        out.push(sig);
    }
    normalize_headroom(&mut out, 0.86);
    out
}

type PadSpec = (&'static str, u8, f32, f32, f32, Option<u8>, Vec<f32>);

fn build_pad(sr: u32, spec: PadSpec) -> DrumPad {
    let (name, midi_note, pan, gain, decay_s, choke, samples) = spec;
    let mut pad = DrumPad::new(name, midi_note, 0.0005, decay_s, 0.0, 0.02, gain)
        .with_one_shot(true)
        .with_pan(pan);
    if let Some(cg) = choke {
        pad = pad.with_choke_group(cg);
    }
    pad.add_sample(
        midi_note,
        midi_note,
        midi_note,
        name,
        Some(Arc::new(SampleBuffer::new(samples, sr, 1))),
        LoopMode::NoLoop,
    );
    pad
}

impl DrumMachineDevice {
    /// Build a full 16-pad GM-mapped procedural factory drum kit (`TR-808`, `TR-909`, `IDM/Glitch`, or `Gabber`).
    pub fn with_procedural_kit(sample_rate: u32, preset: DrumKitPreset) -> Self {
        let sr = sample_rate.max(8_000);
        let mut dev = Self::new(preset.display_name());
        dev.macro_view.master_gain = 1.0;

        let (k_start, k_end, k_dec, k_drv, k_clk, s_hz, s_dec, s_snap, h_pm, g_scale) = match preset
        {
            DrumKitPreset::Tr808 => (135.0, 44.0, 0.34, 1.35, 0.25, 175.0, 0.16, 1.15, 1.00, 1.0),
            DrumKitPreset::Tr909 => (175.0, 50.0, 0.22, 1.65, 0.65, 195.0, 0.14, 1.40, 1.12, 1.0),
            DrumKitPreset::IdmGlitch => {
                (190.0, 48.0, 0.16, 1.85, 0.80, 230.0, 0.10, 1.55, 1.34, 1.15)
            }
            DrumKitPreset::GabberOverdrive => {
                (220.0, 52.0, 0.38, 4.20, 0.95, 210.0, 0.15, 1.50, 1.18, 1.1)
            }
            DrumKitPreset::AcousticStudio => {
                (148.0, 56.0, 0.19, 1.18, 0.48, 188.0, 0.13, 1.05, 1.04, 0.92)
            }
        };

        let specs: [PadSpec; 16] = [
            (
                "Kick",
                36,
                0.0,
                1.0,
                k_dec * 1.4,
                None,
                synth_kick(sr, k_start, k_end, k_dec, k_drv, k_clk),
            ),
            (
                "Rimshot",
                37,
                -0.15,
                0.82,
                0.09,
                None,
                synth_fm_perc(sr, 480.0 * g_scale, 2.75, 2.2, 0.045),
            ),
            (
                "Snare",
                38,
                0.05,
                0.94,
                s_dec * 1.8,
                None,
                synth_snare(sr, s_hz, s_dec, s_snap, 0.88),
            ),
            (
                "Clap",
                39,
                -0.08,
                0.88,
                0.28,
                None,
                synth_clap(sr, 0.11, 10.0),
            ),
            (
                "E-Snare / Snap",
                40,
                0.12,
                0.88,
                0.20,
                None,
                synth_snare(sr, s_hz * 1.22, 0.11, s_snap * 1.2, 0.91),
            ),
            (
                "Low Tom",
                41,
                -0.35,
                0.85,
                0.26,
                None,
                synth_tom(sr, 145.0, 72.0, 0.15),
            ),
            (
                "Closed Hat",
                42,
                0.22,
                0.72,
                0.08,
                Some(1),
                synth_metallic_hat(sr, 0.032, h_pm, 0.65),
            ),
            (
                "Mid-Low Tom",
                43,
                -0.18,
                0.84,
                0.24,
                None,
                synth_tom(sr, 185.0, 96.0, 0.13),
            ),
            (
                "Pedal Hat",
                44,
                0.20,
                0.68,
                0.09,
                Some(1),
                synth_metallic_hat(sr, 0.042, h_pm * 0.95, 0.55),
            ),
            (
                "Mid Tom",
                45,
                0.18,
                0.84,
                0.22,
                None,
                synth_tom(sr, 230.0, 122.0, 0.12),
            ),
            (
                "Open Hat",
                46,
                0.24,
                0.74,
                0.48,
                Some(1),
                synth_metallic_hat(sr, 0.22, h_pm, 0.70),
            ),
            (
                "High Tom",
                47,
                0.35,
                0.82,
                0.20,
                None,
                synth_tom(sr, 290.0, 155.0, 0.10),
            ),
            (
                "Crash Cymbal",
                49,
                -0.28,
                0.70,
                0.75,
                None,
                synth_metallic_hat(sr, 0.36, h_pm * 0.78, 0.82),
            ),
            (
                "Ride Cymbal",
                51,
                0.30,
                0.68,
                0.55,
                None,
                synth_metallic_hat(sr, 0.26, h_pm * 1.24, 0.75),
            ),
            (
                "IDM Metallic Ping",
                54,
                -0.42,
                0.78,
                0.18,
                None,
                synth_fm_perc(sr, 690.0 * g_scale, std::f32::consts::PI, 4.5, 0.08),
            ),
            (
                "808 Cowbell / Zap",
                56,
                0.38,
                0.78,
                0.18,
                None,
                synth_fm_perc(sr, 540.0 * g_scale, 1.481, 3.2, 0.09),
            ),
        ];

        for spec in specs {
            dev.add_pad(build_pad(sr, spec));
        }
        dev
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::SignalProcessor;
    use summoner_core::node::{NodeEvent, ProcessContext};

    #[test]
    fn test_all_four_procedural_kits_render_audible_gm_hits() {
        let sr = 48_000;
        let ctx = ProcessContext::new(sr, 140.0, 0);
        for preset in [
            DrumKitPreset::Tr808,
            DrumKitPreset::Tr909,
            DrumKitPreset::IdmGlitch,
            DrumKitPreset::GabberOverdrive,
            DrumKitPreset::AcousticStudio,
        ] {
            let mut dev = DrumMachineDevice::with_procedural_kit(sr, preset);
            assert_eq!(dev.pads.len(), 16);

            for &note in &[36u8, 38, 39, 42, 46, 54, 56] {
                dev.handle_event(
                    &NodeEvent::NoteOn {
                        note,
                        velocity: 0.95,
                    },
                    &ctx,
                );
                // Immediate NoteOff must not clip one-shot drum tails!
                dev.handle_event(&NodeEvent::NoteOff { note }, &ctx);

                let mut l = [0.0f32; 512];
                let mut r = [0.0f32; 512];
                dev.process_block(&[], &mut [&mut l, &mut r], &ctx);
                let peak = l
                    .iter()
                    .chain(r.iter())
                    .fold(0.0f32, |m, &x| m.max(x.abs()));
                assert!(l.iter().chain(r.iter()).all(|v| v.is_finite()));
                assert!(
                    peak > 0.15,
                    "Expected audible hit for {:?} note {}, got peak={peak}",
                    preset,
                    note
                );
            }
        }
    }

    #[test]
    fn test_hihat_choke_group_silences_open_hat() {
        let sr = 44_100;
        let ctx = ProcessContext::new(sr, 120.0, 0);
        let mut dev = DrumMachineDevice::with_procedural_kit(sr, DrumKitPreset::Tr808);
        dev.handle_event(
            &NodeEvent::NoteOn {
                note: 46,
                velocity: 1.0,
            },
            &ctx,
        );
        dev.handle_event(
            &NodeEvent::NoteOn {
                note: 42,
                velocity: 0.8,
            },
            &ctx,
        );
        let open_hat = dev.pads.iter().find(|p| p.midi_note == 46).unwrap();
        assert!(
            !open_hat.is_active(),
            "Closed hat 42 must choke Open hat 46"
        );
    }
}
