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

//! Literature-grounded physical models for single-reed (`Clarinet`, `Saxophone`)
//! and double-reed (`Oboe`, `Bassoon`) woodwind instruments.
//!
//! Based on McIntyre, Schumacher & Woodhouse (1983), Smith (1986), and Scavone & Smith (1997):
//! - Nonlinear pressure-controlled reed reflection table `r(Δp)` coupled to a fractional-delay
//!   digital waveguide bore (4-point Hermite cubic interpolation + phase-lag compensation).
//! - Cylindrical stopped-pipe bore (`Clarinet`) produces an inverting half-period round trip
//!   that strongly emphasizes odd harmonics (`f0, 3*f0, 5*f0, ...`).
//! - Conical bores (`Saxophone`, `Oboe`, `Bassoon`) yield full-period all-harmonic spectra
//!   shaped by instrument-specific resonant formants and thermal-viscous bell losses.
//! - Zero heap allocation in `process` / `process_block` / `handle_event`.

use std::f32::consts::TAU;
use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, NodeEvent, ProcessContext};

const MAX_REED_DELAY: usize = 4096;
const ROOM_BUF_LEN: usize = 512;

/// Reed woodwind bore and reed geometry profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReedInstrument {
    /// Cylindrical stopped-pipe single reed (strong odd harmonics).
    #[default]
    Clarinet,
    /// Conical brass-body single reed (warm full-harmonic spectrum).
    Saxophone,
    /// Conical narrow-bore double reed (focused nasal formants around 1.1 kHz & 2.9 kHz).
    Oboe,
    /// Long conical bass double reed (woody low formants around 450 Hz & 1.2 kHz).
    Bassoon,
}

impl ReedInstrument {
    pub fn from_param(v: f32) -> Self {
        match v.round() as i32 {
            1 => Self::Saxophone,
            2 => Self::Oboe,
            3 => Self::Bassoon,
            _ => Self::Clarinet,
        }
    }

    #[inline]
    fn is_cylindrical(self) -> bool {
        matches!(self, Self::Clarinet)
    }

    #[inline]
    fn reed_offset(self) -> f32 {
        match self {
            Self::Clarinet => 0.52,
            Self::Saxophone => 0.50,
            Self::Oboe => 0.46,
            Self::Bassoon => 0.48,
        }
    }

    #[inline]
    fn reed_slope(self) -> f32 {
        match self {
            Self::Clarinet => -0.44,
            Self::Saxophone => -0.48,
            Self::Oboe => -0.54,
            Self::Bassoon => -0.50,
        }
    }

    #[inline]
    fn bell_loss_coeff(self) -> f32 {
        // One-pole lowpass coefficient in y = (1-a)*x + a*y_prev (higher = darker bore wall loss)
        match self {
            Self::Clarinet => 0.24,
            Self::Saxophone => 0.18,
            Self::Oboe => 0.14,
            Self::Bassoon => 0.28,
        }
    }

    #[inline]
    fn reflection_gain(self) -> f32 {
        match self {
            Self::Clarinet => -0.95,
            Self::Saxophone => -0.94,
            Self::Oboe => -0.94,
            Self::Bassoon => -0.95,
        }
    }

    #[inline]
    fn body_formant_hz(self) -> (f32, f32, f32, f32) {
        // (f1_hz, f1_q, f2_hz, f2_q)
        match self {
            Self::Clarinet => (1500.0, 2.2, 3400.0, 2.6),
            Self::Saxophone => (920.0, 1.8, 2250.0, 2.4),
            Self::Oboe => (1150.0, 3.6, 2900.0, 4.0),
            Self::Bassoon => (460.0, 2.8, 1220.0, 3.2),
        }
    }

    #[inline]
    fn upper_formant_hz(self) -> (f32, f32, f32, f32) {
        // Upper body & bell presence formants (f3_hz, f3_q, f4_hz, f4_q)
        match self {
            Self::Clarinet => (2450.0, 2.4, 4100.0, 2.8),
            Self::Saxophone => (1550.0, 2.1, 3150.0, 2.5),
            Self::Oboe => (1850.0, 3.4, 3650.0, 3.8),
            Self::Bassoon => (780.0, 3.0, 1950.0, 3.2),
        }
    }

    #[inline]
    fn tonehole_cutoff_hz(self) -> f32 {
        // Benade (1976) / Scavone & Smith (1997) open-tonehole lattice cutoff frequency
        match self {
            Self::Clarinet => 1550.0,
            Self::Saxophone => 1250.0,
            Self::Oboe => 1700.0,
            Self::Bassoon => 680.0,
        }
    }

    #[inline]
    fn body_formant_mix(self) -> f32 {
        match self {
            Self::Clarinet => 0.22,
            Self::Saxophone => 0.28,
            Self::Oboe => 0.44,
            Self::Bassoon => 0.36,
        }
    }

    #[inline]
    fn default_breath_noise(self) -> f32 {
        match self {
            Self::Clarinet => 0.045,
            Self::Saxophone => 0.065,
            Self::Oboe => 0.035,
            Self::Bassoon => 0.040,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct BandpassBiquad {
    b0: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl BandpassBiquad {
    const fn new() -> Self {
        Self {
            b0: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    fn configure(&mut self, freq_hz: f32, q: f32, sample_rate: u32) {
        let sr = sample_rate.max(8_000) as f32;
        let f = freq_hz.clamp(40.0, sr * 0.44);
        let w0 = TAU * f / sr;
        let (sin_w, cos_w) = w0.sin_cos();
        let alpha = sin_w / (2.0 * q.max(0.5));
        let a0 = 1.0 + alpha;
        self.b0 = alpha / a0;
        self.b2 = -alpha / a0;
        self.a1 = (-2.0 * cos_w) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    #[inline(always)]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = if y.is_finite() { y } else { 0.0 };
        self.y1
    }

    fn reset(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.y1 = 0.0;
        self.y2 = 0.0;
    }
}

/// Zero-allocation single/double-reed digital waveguide synthesizer node.
#[derive(Debug, Clone)]
pub struct ReedWoodwindNode {
    pub instrument: ReedInstrument,
    pub frequency_hz: f32,
    pub sample_rate: u32,
    pub target_pressure: f32,
    pub reed_stiffness: f32,
    pub breath_noise: f32,
    pub vibrato_depth: f32,
    pub vibrato_rate_hz: f32,
    pub key_click: f32,
    pub register_vent: f32,
    pub subtone: f32,
    delay: [f32; MAX_REED_DELAY],
    write_idx: usize,
    loss_state: f32,
    rad_prev: f32,
    back_dc_x1: f32,
    back_dc_y1: f32,
    dc_x1: f32,
    dc_y1: f32,
    formant1: BandpassBiquad,
    formant2: BandpassBiquad,
    formant3: BandpassBiquad,
    formant4: BandpassBiquad,
    turb_lp: f32,
    tonehole_lp: f32,
    current_pressure: f32,
    amp_env: f32,
    vibrato_phase: f32,
    vibrato_delay_env: f32,
    tongue_env: f32,
    key_click_env: f32,
    key_click_lp: f32,
    key_click_hp_prev: f32,
    rng_state: u64,
    gate: bool,
    active_note: Option<u8>,
    stereo_buf: [f32; ROOM_BUF_LEN],
    stereo_pos: usize,
    cached_loss_key: (u32, u32),
    cached_loss_delay: f32,
    cached_tongue_decay: f32,
    cached_click_decay: f32,
}

impl ReedWoodwindNode {
    pub fn new(sample_rate: u32, instrument: ReedInstrument) -> Self {
        let sr = sample_rate.max(8_000);
        let mut node = Self {
            instrument,
            frequency_hz: match instrument {
                ReedInstrument::Bassoon => 146.83,
                ReedInstrument::Saxophone => 233.08,
                _ => 261.63,
            },
            sample_rate: sr,
            target_pressure: 0.0,
            reed_stiffness: 1.0,
            breath_noise: instrument.default_breath_noise(),
            vibrato_depth: 0.14,
            vibrato_rate_hz: 5.2,
            key_click: 0.25,
            register_vent: 0.0,
            subtone: 0.0,
            delay: [0.0; MAX_REED_DELAY],
            write_idx: 0,
            loss_state: 0.0,
            rad_prev: 0.0,
            back_dc_x1: 0.0,
            back_dc_y1: 0.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
            formant1: BandpassBiquad::new(),
            formant2: BandpassBiquad::new(),
            formant3: BandpassBiquad::new(),
            formant4: BandpassBiquad::new(),
            turb_lp: 0.0,
            tonehole_lp: 0.0,
            current_pressure: 0.0,
            amp_env: 0.0,
            vibrato_phase: 0.0,
            vibrato_delay_env: 0.0,
            tongue_env: 0.0,
            key_click_env: 0.0,
            key_click_lp: 0.0,
            key_click_hp_prev: 0.0,
            rng_state: 0x517C_C1B7_2722_0A95,
            gate: false,
            active_note: None,
            stereo_buf: [0.0; ROOM_BUF_LEN],
            stereo_pos: 0,
            cached_loss_key: (u32::MAX, 0),
            cached_loss_delay: 0.0,
            cached_tongue_decay: (-1.0 / (0.008 * sr as f32)).exp(),
            cached_click_decay: (-1.0 / (0.004 * sr as f32)).exp(),
        };
        node.reconfigure_formants();
        node
    }

    pub fn set_instrument(&mut self, instrument: ReedInstrument) {
        self.instrument = instrument;
        self.breath_noise = instrument.default_breath_noise();
        self.reconfigure_formants();
    }

    pub fn apply_config_params(
        &mut self,
        pressure: Option<f32>,
        reed_stiffness: Option<f32>,
        breath_noise: Option<f32>,
        vibrato_depth: Option<f32>,
    ) {
        if let Some(v) = pressure {
            if v.is_finite() {
                self.target_pressure = v.clamp(0.0, 1.4);
            }
        }
        if let Some(v) = reed_stiffness {
            if v.is_finite() {
                self.reed_stiffness = v.clamp(0.4, 2.0);
            }
        }
        if let Some(v) = breath_noise {
            if v.is_finite() {
                self.breath_noise = v.clamp(0.0, 0.35);
            }
        }
        if let Some(v) = vibrato_depth {
            if v.is_finite() {
                self.vibrato_depth = v.clamp(0.0, 1.5);
            }
        }
    }

    pub fn apply_extended_params(
        &mut self,
        key_click: Option<f32>,
        register_vent: Option<f32>,
        subtone: Option<f32>,
    ) {
        if let Some(v) = key_click.filter(|v| v.is_finite()) {
            self.key_click = v.clamp(0.0, 1.0);
        }
        if let Some(v) = register_vent.filter(|v| v.is_finite()) {
            self.register_vent = v.clamp(0.0, 1.0);
        }
        if let Some(v) = subtone.filter(|v| v.is_finite()) {
            self.subtone = v.clamp(0.0, 1.0);
        }
    }

    fn reconfigure_formants(&mut self) {
        let (f1, q1, f2, q2) = self.instrument.body_formant_hz();
        let (f3, q3, f4, q4) = self.instrument.upper_formant_hz();
        self.formant1.configure(f1, q1, self.sample_rate);
        self.formant2.configure(f2, q2, self.sample_rate);
        self.formant3.configure(f3, q3, self.sample_rate);
        self.formant4.configure(f4, q4, self.sample_rate);
    }

    #[inline]
    fn next_noise(&mut self) -> f32 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.rng_state >> 40) as f32 / 16_777_215.0) * 2.0 - 1.0
    }

    #[inline(always)]
    fn read_hermite(&self, delay_samples: f32) -> f32 {
        const MASK: usize = MAX_REED_DELAY - 1;
        let floor_d = delay_samples.floor();
        let int_d = floor_d as usize;
        let frac = delay_samples - floor_d;
        let base = self.write_idx.wrapping_sub(int_d) & MASK;
        let i0 = base.wrapping_sub(1) & MASK;
        let i1 = base;
        let i2 = (base + 1) & MASK;
        let i3 = (base + 2) & MASK;
        let y0 = self.delay[i0];
        let y1 = self.delay[i1];
        let y2 = self.delay[i2];
        let y3 = self.delay[i3];
        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * frac + c2) * frac + c1) * frac + c0
    }

    #[inline]
    fn reed_reflection(&self, dp: f32) -> f32 {
        // McIntyre/Smith piecewise-clamped pressure-controlled reed table
        let eff_stiff = self.reed_stiffness.clamp(0.4, 2.0) * (1.0 - 0.22 * self.subtone);
        let slope = self.instrument.reed_slope() * eff_stiff;
        let offset = self.instrument.reed_offset();
        let raw = offset + slope * dp;
        raw.clamp(-1.0, 1.0)
    }

    #[inline]
    pub fn process_sample(&mut self, external_exc: f32) -> f32 {
        let sr = self.sample_rate.max(8_000) as f32;
        // Delayed expressive vibrato
        let vib_ramp = 1.0 / (0.28 * sr);
        if self.gate {
            self.vibrato_delay_env = (self.vibrato_delay_env + vib_ramp).min(1.0);
        } else {
            self.vibrato_delay_env = (self.vibrato_delay_env - vib_ramp * 4.0).max(0.0);
        }
        self.vibrato_phase = (self.vibrato_phase + TAU * self.vibrato_rate_hz / sr) % TAU;
        let vib_semi = self.vibrato_phase.sin() * self.vibrato_depth * self.vibrato_delay_env;
        let vent_mult = if self.register_vent >= 0.5 {
            if self.instrument.is_cylindrical() {
                3.0
            } else {
                2.0
            }
        } else {
            1.0
        };
        let eff_hz = if vib_semi == 0.0 {
            (self.frequency_hz * vent_mult).clamp(30.0, sr * 0.42)
        } else {
            (self.frequency_hz * vent_mult * 2.0f32.powf(vib_semi / 12.0)).clamp(30.0, sr * 0.42)
        };

        // Phase-lag compensation for the 1-pole bell loss filter (subtone softens upper harmonics)
        let a_loss = (self.instrument.bell_loss_coeff() + self.subtone * 0.20).clamp(0.08, 0.55);
        let loss_key = (eff_hz.to_bits(), a_loss.to_bits());
        let loss_delay = if loss_key == self.cached_loss_key {
            self.cached_loss_delay
        } else {
            let w = (TAU * eff_hz / sr).max(1e-5);
            let (sw, cw) = w.sin_cos();
            let loss_phase = (a_loss * sw).atan2(1.0 - a_loss * cw);
            let d = (loss_phase / w).max(0.0);
            self.cached_loss_key = loss_key;
            self.cached_loss_delay = d;
            d
        };

        // Stopped cylindrical pipe (Clarinet) has a 2-pass inverting round trip -> half-period delay!
        // Conical pipe (Sax/Oboe/Bassoon) completes one full cycle per round trip -> full-period delay!
        let nominal_delay = if self.instrument.is_cylindrical() {
            (0.5 * sr / eff_hz) - loss_delay
        } else {
            (sr / eff_hz) - loss_delay
        };
        let delay_samples = nominal_delay.clamp(2.0, (MAX_REED_DELAY - 4) as f32);

        let delayed = self.read_hermite(delay_samples);
        // Bell lowpass loss + inverting open-end reflection (cylindrical) or coherent reflection (conical)
        let lp = (1.0 - a_loss) * delayed + a_loss * self.loss_state;
        self.loss_state = if lp.is_finite() { lp } else { 0.0 };
        let bell_out = self.loss_state;
        let bore_back = if self.instrument.is_cylindrical() {
            // Cylindrical stopped pipe: inverting reflection (-R) with T/2 delay -> odd harmonics
            bell_out * self.instrument.reflection_gain()
        } else {
            // Conical pipe: coherent reflection (+R) with AC coupling to avoid DC latchup
            let raw_back = bell_out * self.instrument.reflection_gain().abs();
            let r_back = (1.0 - TAU * 16.0 / sr).clamp(0.990, 0.9995);
            let ac = raw_back - self.back_dc_x1 + r_back * self.back_dc_y1;
            self.back_dc_x1 = raw_back;
            self.back_dc_y1 = if ac.is_finite() { ac } else { 0.0 };
            self.back_dc_y1
        };

        // Tongue burst and band-limited embouchure air turbulence (~1.9 kHz 1-pole LP)
        self.tongue_env *= self.cached_tongue_decay;
        let raw_noise = self.next_noise();
        let turb_alpha = (TAU * 1900.0 / sr).clamp(0.02, 0.45);
        self.turb_lp += turb_alpha * (raw_noise - self.turb_lp);
        let noise = self.turb_lp * (self.breath_noise + self.subtone * 0.16);
        let mouth_p = (self.current_pressure + external_exc + self.tongue_env * 0.14).max(0.0);
        let p_in = mouth_p * (1.0 + noise * 0.45);

        // Exact STK / Smith (1986) single- and double-reed scattering junction:
        // Small-signal slope at pd = -p_in exceeds 1.0, driving clean self-sustained oscillation!
        let pd = (bore_back - p_in).clamp(-2.5, 2.5);
        let r_reed = self.reed_reflection(pd);
        let out_bore = (p_in + pd * r_reed).clamp(-1.8, 1.8);

        self.delay[self.write_idx] = if out_bore.is_finite() { out_bore } else { 0.0 };
        self.write_idx = (self.write_idx + 1) & (MAX_REED_DELAY - 1);

        // Bell spherical radiation + Benade open-tonehole high-frequency radiation split
        let th_alpha = (TAU * self.instrument.tonehole_cutoff_hz() / sr).clamp(0.02, 0.55);
        self.tonehole_lp += th_alpha * (delayed - self.tonehole_lp);
        let vent_leak = if self.register_vent > 0.01 {
            self.register_vent * 0.22
        } else {
            0.0
        };
        let open_hole_rad = (delayed - self.tonehole_lp) * (0.28 + vent_leak);
        let rad = (self.loss_state - 0.68 * self.rad_prev) * 1.15 + open_hole_rad;
        self.rad_prev = self.loss_state;
        // 4-formant literature-calibrated body/bell resonant bank
        let body = (self.formant1.process(rad)
            + 0.65 * self.formant2.process(rad)
            + 0.38 * self.formant3.process(rad)
            + 0.24 * self.formant4.process(rad))
            * 0.72;
        let mix = self.instrument.body_formant_mix();
        let mut click = 0.0f32;
        if self.key_click_env > 1e-4 {
            let click_alpha = (TAU * 2400.0 / sr).clamp(0.04, 0.55);
            self.key_click_lp += click_alpha * (raw_noise - self.key_click_lp);
            let hp = self.key_click_lp - self.key_click_hp_prev;
            self.key_click_hp_prev = self.key_click_lp;
            click = hp * self.key_click_env * 0.14;
            self.key_click_env *= self.cached_click_decay;
        }
        let raw_out = ((1.0 - mix) * rad + mix * body + click) * self.amp_env;

        // Post-envelope 28 Hz DC blocker
        let r_dc = (1.0 - TAU * 28.0 / sr).clamp(0.990, 0.9995);
        let dc = raw_out - self.dc_x1 + r_dc * self.dc_y1;
        self.dc_x1 = raw_out;
        self.dc_y1 = if dc.is_finite() { dc } else { 0.0 };
        (self.dc_y1 * 1.15).clamp(-1.0, 1.0)
    }

    pub fn reset(&mut self) {
        self.delay.fill(0.0);
        self.write_idx = 0;
        self.loss_state = 0.0;
        self.rad_prev = 0.0;
        self.back_dc_x1 = 0.0;
        self.back_dc_y1 = 0.0;
        self.dc_x1 = 0.0;
        self.dc_y1 = 0.0;
        self.formant1.reset();
        self.formant2.reset();
        self.formant3.reset();
        self.formant4.reset();
        self.turb_lp = 0.0;
        self.tonehole_lp = 0.0;
        self.key_click_env = 0.0;
        self.key_click_lp = 0.0;
        self.key_click_hp_prev = 0.0;
        self.stereo_buf.fill(0.0);
        self.stereo_pos = 0;
    }
}

impl AudioNode for ReedWoodwindNode {
    fn name(&self) -> &str {
        match self.instrument {
            ReedInstrument::Clarinet => "Clarinet",
            ReedInstrument::Saxophone => "Saxophone",
            ReedInstrument::Oboe => "Oboe",
            ReedInstrument::Bassoon => "Bassoon",
        }
    }

    fn handle_event(&mut self, event: &NodeEvent, ctx: &ProcessContext) {
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, velocity } => {
                let vel = velocity.clamp(0.0, 1.0);
                if vel <= 0.001 {
                    if self.active_note == Some(note) {
                        self.gate = false;
                        self.target_pressure = 0.0;
                    }
                    return;
                }
                self.frequency_hz = ctx.note_to_hz(note as i32).clamp(35.0, 4200.0);
                self.target_pressure = (0.48 + vel * 0.42).clamp(0.0, 1.25);
                self.tongue_env = vel;
                self.key_click_env = (self.key_click * (0.55 + 0.45 * vel)).clamp(0.0, 1.0);
                self.active_note = Some(note);
                self.gate = true;
            }
            NodeEvent::NoteOff { note } => {
                if self.active_note.is_none() || self.active_note == Some(note) {
                    self.gate = false;
                    self.target_pressure = 0.0;
                }
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.frequency_hz = value.clamp(35.0, 4200.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.target_pressure = value.clamp(0.0, 1.4);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.reed_stiffness = value.clamp(0.4, 2.0);
            }
            NodeEvent::SetParam { id: 3, value } => {
                self.breath_noise = value.clamp(0.0, 0.35);
            }
            NodeEvent::SetParam { id: 4, value } => {
                self.vibrato_depth = value.clamp(0.0, 1.5);
            }
            NodeEvent::SetParam { id: 5, value } => {
                self.set_instrument(ReedInstrument::from_param(value));
            }
            NodeEvent::SetParam { id: 6, value } => {
                self.key_click = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { id: 7, value } => {
                self.register_vent = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { id: 8, value } => {
                self.subtone = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if outputs.is_empty() {
            return;
        }
        let frames = outputs[0].len();
        if !self.gate && self.amp_env < 1e-5 && self.current_pressure < 1e-5 {
            for ch in outputs.iter_mut() {
                ch.fill(0.0);
            }
            return;
        }
        let sr = ctx.sample_rate.max(8_000);
        if self.sample_rate != sr {
            self.sample_rate = sr;
            self.reconfigure_formants();
        }
        let sr_f = sr as f32;
        let atk = 1.0 - (-1.0 / (0.014 * sr_f)).exp();
        let rel = 1.0 - (-1.0 / (0.042 * sr_f)).exp();
        let tap_l = ((0.0041 * sr_f) as usize).clamp(16, ROOM_BUF_LEN - 1);
        let tap_r = ((0.0069 * sr_f) as usize).clamp(24, ROOM_BUF_LEN - 1);

        for i in 0..frames {
            let coeff = if self.gate { atk } else { rel };
            self.current_pressure += (self.target_pressure - self.current_pressure) * coeff;
            let target_env = if self.gate { 1.0 } else { 0.0 };
            self.amp_env += (target_env - self.amp_env) * coeff;

            let ext = if !inputs.is_empty() && !inputs[0].is_empty() && i < inputs[0].len() {
                inputs[0][i]
            } else {
                0.0
            };
            let mono = self.process_sample(ext);
            self.stereo_buf[self.stereo_pos] = mono;
            let ref_l =
                self.stereo_buf[(self.stereo_pos + ROOM_BUF_LEN - tap_l) & (ROOM_BUF_LEN - 1)];
            let ref_r =
                self.stereo_buf[(self.stereo_pos + ROOM_BUF_LEN - tap_r) & (ROOM_BUF_LEN - 1)];
            self.stereo_pos = (self.stereo_pos + 1) & (ROOM_BUF_LEN - 1);
            let out_l = (mono + 0.13 * (ref_l - ref_r)).clamp(-1.0, 1.0);
            let out_r = (mono + 0.13 * (ref_r - ref_l)).clamp(-1.0, 1.0);
            for (ch_idx, ch) in outputs.iter_mut().enumerate() {
                if i < ch.len() {
                    ch[i] = if ch_idx == 1 { out_r } else { out_l };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::allocator::AllocGuard;

    fn goertzel_mag(samples: &[f32], sr: f32, target_hz: f32) -> f32 {
        let w = TAU * target_hz / sr;
        let coeff = 2.0 * w.cos();
        let mut s1 = 0.0f32;
        let mut s2 = 0.0f32;
        for &x in samples {
            let s0 = x + coeff * s1 - s2;
            s2 = s1;
            s1 = s0;
        }
        (s1 * s1 + s2 * s2 - coeff * s1 * s2).max(0.0).sqrt()
    }

    #[test]
    fn test_all_reed_instruments_audible_dc_clean_stereo_and_zero_alloc() {
        let sr = 48_000;
        let ctx = ProcessContext::new(sr, 120.0, 0);
        for inst in [
            ReedInstrument::Clarinet,
            ReedInstrument::Saxophone,
            ReedInstrument::Oboe,
            ReedInstrument::Bassoon,
        ] {
            let mut node = ReedWoodwindNode::new(sr, inst);
            let mut l = [0.0f32; 512];
            let mut r = [0.0f32; 512];

            // Quiescent before NoteOn
            node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
            assert!(l.iter().all(|&s| s == 0.0));

            let note = if inst == ReedInstrument::Bassoon {
                50
            } else {
                62
            };
            node.handle_event(
                &NodeEvent::NoteOn {
                    note,
                    velocity: 0.9,
                },
                &ctx,
            );
            let mut sum_l = 0.0f64;
            let mut mid_sq = 0.0f64;
            let mut side_sq = 0.0f64;
            let mut total = 0usize;
            {
                let _guard = AllocGuard::new();
                for _ in 0..48 {
                    node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                    for (&sl, &sr_s) in l.iter().zip(r.iter()) {
                        assert!(sl.is_finite() && sr_s.is_finite());
                        sum_l += sl as f64;
                        let m = 0.5 * (sl + sr_s) as f64;
                        let s = 0.5 * (sl - sr_s) as f64;
                        mid_sq += m * m;
                        side_sq += s * s;
                        total += 1;
                    }
                }
            }
            let rms = (mid_sq / total as f64).sqrt();
            let side_rms = (side_sq / total as f64).sqrt();
            let dc = (sum_l / total as f64).abs();
            assert!(rms > 0.01, "{inst:?} too quiet: rms={rms}");
            assert!(side_rms > 1e-4, "{inst:?} should have stereo room width");
            assert!(dc < 1e-3, "{inst:?} DC offset too high: dc={dc}");

            // NoteOff decays cleanly to silence
            node.handle_event(&NodeEvent::NoteOff { note }, &ctx);
            for _ in 0..64 {
                node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
            }
            assert!(
                l.iter().all(|&s| s.abs() < 1e-3),
                "{inst:?} should decay after NoteOff"
            );
        }
    }

    #[test]
    fn test_clarinet_emphasizes_odd_harmonics() {
        let sr = 48_000u32;
        let ctx = ProcessContext::new(sr, 120.0, 0);
        let mut node = ReedWoodwindNode::new(sr, ReedInstrument::Clarinet);
        node.breath_noise = 0.0;
        node.vibrato_depth = 0.0;
        node.handle_event(
            &NodeEvent::NoteOn {
                note: 60,
                velocity: 0.9,
            },
            &ctx,
        );
        let mut l = [0.0f32; 512];
        let mut r = [0.0f32; 512];
        let mut steady = Vec::new();
        for blk in 0..40 {
            node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
            if blk >= 16 {
                steady.extend_from_slice(&l);
            }
        }
        let f0 = ctx.note_to_hz(60);
        let h1 = goertzel_mag(&steady, sr as f32, f0);
        let h2 = goertzel_mag(&steady, sr as f32, f0 * 2.0);
        let h3 = goertzel_mag(&steady, sr as f32, f0 * 3.0);
        assert!(h1 > 1.0, "Clarinet fundamental missing: h1={h1}");
        assert!(
            h3 > h2,
            "Cylindrical clarinet bore should emphasize odd harmonic H3 ({h3}) over even H2 ({h2})"
        );
    }

    #[test]
    fn test_reed_woodwind_four_instruments_4formant_and_tonehole_radiation_zero_alloc() {
        let sr = 48_000u32;
        let ctx = ProcessContext::new(sr, 120.0, 0);
        let mut brightness = Vec::new();
        for (inst, note) in [
            (ReedInstrument::Clarinet, 62),
            (ReedInstrument::Saxophone, 62),
            (ReedInstrument::Oboe, 62),
            (ReedInstrument::Bassoon, 46),
        ] {
            let mut node = ReedWoodwindNode::new(sr, inst);
            node.apply_config_params(Some(0.85), Some(1.05), Some(0.05), Some(0.1));
            let mut l = [0.0f32; 256];
            let mut r = [0.0f32; 256];
            let mut diff_sum = 0.0f64;
            let mut abs_sum = 0.0f64;
            let mut prev = 0.0f32;
            {
                let _guard = AllocGuard::new();
                node.handle_event(
                    &NodeEvent::NoteOn {
                        note,
                        velocity: 0.9,
                    },
                    &ctx,
                );
                for _ in 0..32 {
                    node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                    for &s in &l {
                        assert!(s.is_finite());
                        diff_sum += (s - prev).abs() as f64;
                        abs_sum += s.abs() as f64;
                        prev = s;
                    }
                }
            }
            assert!(abs_sum > 1.0, "{inst:?} should be audible");
            brightness.push(diff_sum / abs_sum.max(1e-9));
        }
        assert!(
            brightness[2] > brightness[3],
            "Oboe should be brighter than Bassoon: oboe={}, bassoon={}",
            brightness[2],
            brightness[3]
        );
    }

    #[test]
    fn test_sprint33_register_vent_subtone_and_key_click_zero_alloc() {
        let sr = 48_000u32;
        let ctx = ProcessContext::new(sr, 120.0, 0);

        // 1. Register venting: Clarinet -> 12th (3*f0), Saxophone -> octave (2*f0)
        for (inst, note, mult) in [
            (ReedInstrument::Clarinet, 57, 3.0f32),
            (ReedInstrument::Saxophone, 57, 2.0f32),
        ] {
            let mut node = ReedWoodwindNode::new(sr, inst);
            node.vibrato_depth = 0.0;
            node.breath_noise = 0.0;
            let mut l = [0.0f32; 256];
            let mut r = [0.0f32; 256];
            let mut steady = Vec::with_capacity(32 * 256);
            {
                let _guard = AllocGuard::new();
                node.handle_event(&NodeEvent::SetParam { id: 7, value: 0.9 }, &ctx);
                node.handle_event(
                    &NodeEvent::NoteOn {
                        note,
                        velocity: 0.9,
                    },
                    &ctx,
                );
                for blk in 0..48 {
                    node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                    if blk >= 16 {
                        steady.extend_from_slice(&l);
                    }
                }
            }
            let f0 = ctx.note_to_hz(note as i32);
            let mag_base = goertzel_mag(&steady, sr as f32, f0);
            let mag_vent = goertzel_mag(&steady, sr as f32, f0 * mult);
            assert!(
                mag_vent > mag_base * 2.0,
                "{inst:?} register vent should jump to {mult}x f0: base={mag_base:.2}, vent={mag_vent:.2}"
            );
        }

        // 2. Subtone alters timbre measurably under AllocGuard
        fn render_woodwind(subtone: f32, key_click: f32, blocks: usize) -> Vec<f32> {
            let sr = 48_000u32;
            let ctx = ProcessContext::new(sr, 120.0, 0);
            let mut node = ReedWoodwindNode::new(sr, ReedInstrument::Saxophone);
            node.vibrato_depth = 0.0;
            let mut l = [0.0f32; 256];
            let mut r = [0.0f32; 256];
            let mut out = Vec::with_capacity(blocks * 256);
            let _guard = AllocGuard::new();
            node.handle_event(
                &NodeEvent::SetParam {
                    id: 8,
                    value: subtone,
                },
                &ctx,
            );
            node.handle_event(
                &NodeEvent::SetParam {
                    id: 6,
                    value: key_click,
                },
                &ctx,
            );
            node.handle_event(
                &NodeEvent::NoteOn {
                    note: 62,
                    velocity: 0.85,
                },
                &ctx,
            );
            for _ in 0..blocks {
                node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                out.extend_from_slice(&l);
            }
            out
        }
        let plain = render_woodwind(0.0, 0.0, 32);
        let sub = render_woodwind(0.9, 0.0, 32);
        let sub_diff = plain
            .iter()
            .zip(sub.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(sub_diff > 0.01, "Subtone should alter timbre: {sub_diff}");

        let no_click = render_woodwind(0.0, 0.0, 4);
        let with_click = render_woodwind(0.0, 0.9, 4);
        let click_diff = no_click
            .iter()
            .zip(with_click.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(
            click_diff > 1e-3,
            "Key-click should inject attack transient: {click_diff}"
        );
    }
}
