// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Physical Modeling Waveguide Brass Lip-Reed Modeler (Milestone 14).
//!
//! Provides a physical acoustic brass synthesizer based on a non-linear Bernoulli lip-reed
//! excitation model coupled with a dual-delay waveguide bore and a frequency-dependent Bessel
//! horn radiation reflection filter.
//!
//! Enforces zero heap allocations in audio processing loops under `AllocGuard`.

use crate::horn_reflection::{HornFlarePreset, HornMuteType, HornReflectionFilter};
use crate::traits::SignalProcessor;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, ProcessContext};

/// Maximum delay buffer capacity in samples (~20 Hz at 192 kHz).
pub const MAX_BRASS_DELAY: usize = 8192;

/// Acoustic brass instrument preset profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BrassInstrumentType {
    /// Standard Bb Trumpet with bright attack and 3 piston valves.
    #[default]
    Trumpet,
    /// French Horn with warm harmonic series and deep hyperbolic flare.
    FrenchHorn,
    /// Tenor Trombone with continuous slide position.
    Trombone,
    /// Bass Tuba with massive bore volume and heavy low-end acoustic mass.
    Tuba,
}

impl BrassInstrumentType {
    /// Returns default fundamental frequency in Hz.
    pub fn default_fundamental_hz(&self) -> f32 {
        match self {
            Self::Trumpet => 233.08,    // Bb3
            Self::FrenchHorn => 174.61, // F3
            Self::Trombone => 116.54,   // Bb2
            Self::Tuba => 58.27,        // Bb1
        }
    }

    /// Returns default horn flare preset matching this instrument.
    pub fn horn_preset(&self) -> HornFlarePreset {
        match self {
            Self::Trumpet => HornFlarePreset::Trumpet,
            Self::FrenchHorn => HornFlarePreset::FrenchHorn,
            Self::Trombone => HornFlarePreset::Trombone,
            Self::Tuba => HornFlarePreset::Tuba,
        }
    }

    /// Returns nominal lip mass coefficient.
    pub fn lip_mass(&self) -> f32 {
        match self {
            Self::Trumpet => 0.0015,
            Self::FrenchHorn => 0.0022,
            Self::Trombone => 0.0035,
            Self::Tuba => 0.0070,
        }
    }

    /// Decode brass instrument profile from numeric parameter (`0=Trumpet, 1=FrenchHorn, 2=Trombone, 3=Tuba`).
    pub fn from_param(v: f32) -> Self {
        match v.round() as i32 {
            1 => Self::FrenchHorn,
            2 => Self::Trombone,
            3 => Self::Tuba,
            _ => Self::Trumpet,
        }
    }

    /// Nominal lip-buzz transient attack time in seconds.
    pub fn nominal_attack_sec(&self) -> f32 {
        match self {
            Self::Trumpet => 0.009,
            Self::FrenchHorn => 0.022,
            Self::Trombone => 0.016,
            Self::Tuba => 0.028,
        }
    }
}

fn default_brass_buffer() -> [f32; MAX_BRASS_DELAY] {
    [0.0; MAX_BRASS_DELAY]
}

fn default_brassiness() -> f32 {
    0.45
}

/// Physical Waveguide Brass Lip-Reed Synthesizer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaveguideBrass {
    /// Instrument profile.
    pub instrument: BrassInstrumentType,
    /// Fundamental bore target frequency in Hz.
    pub frequency_hz: f32,
    /// Blowing mouth pressure [0.0 ..= 1.5].
    pub blowing_pressure: f32,
    /// Lip tension parameter [0.0 ..= 2.0] scaling lip mechanical resonance.
    pub lip_tension: f32,
    /// Lip aperture resting offset [0.01 ..= 0.50].
    pub lip_aperture: f32,
    /// Lip mechanical damping factor.
    pub lip_damping: f32,
    /// Piston valve 1 (lowers pitch by 2 semitones).
    pub valve_1: bool,
    /// Piston valve 2 (lowers pitch by 1 semitone).
    pub valve_2: bool,
    /// Piston valve 3 (lowers pitch by 3 semitones).
    pub valve_3: bool,
    /// Continuous trombone slide position [0.0 ..= 1.0].
    pub slide_position: f32,
    /// Bore wall loss damping factor [0.95 ..= 0.999].
    pub bore_loss: f32,
    /// Nonlinear shockwave brassiness ("cuivré") drive [0.0 ..= 1.0].
    #[serde(default = "default_brassiness")]
    pub brassiness: f32,
    /// Acoustic horn flare convolver & reflection filter.
    pub horn: HornReflectionFilter,
    /// Audio sample rate.
    pub sample_rate: u32,

    // Internal delay lines for bidirectional waveguide bore
    #[serde(skip, default = "default_brass_buffer")]
    fwd_delay: [f32; MAX_BRASS_DELAY],
    #[serde(skip, default = "default_brass_buffer")]
    rev_delay: [f32; MAX_BRASS_DELAY],
    #[serde(skip)]
    fwd_write_idx: usize,
    #[serde(skip)]
    rev_write_idx: usize,

    // Internal lip oscillator physical state
    #[serde(skip)]
    lip_x_curr: f32,
    #[serde(skip)]
    lip_x_prev: f32,
    #[serde(skip)]
    prev_bore_loss_sample: f32,
    #[serde(skip)]
    back_dc_x1: f32,
    #[serde(skip)]
    back_dc_y1: f32,
    #[serde(skip)]
    flow_dc_avg: f32,
    #[serde(skip)]
    lip_phase: f32,
    #[serde(skip)]
    out_dc_x1: f32,
    #[serde(skip)]
    out_dc_y1: f32,
    #[serde(skip)]
    shock_prev: f32,
    #[serde(skip)]
    shock_dc_x: f32,
    #[serde(skip)]
    shock_dc_y: f32,
    #[serde(skip)]
    cached_delay_key: (u32, u32, u32, u32, u8, u32),
    #[serde(skip)]
    cached_delay_len: f32,
    #[serde(skip)]
    cached_lip_key: (u32, u32, u32, u32, u8),
    #[serde(skip)]
    cached_lip_r: f32,
    #[serde(skip)]
    cached_lip_a1: f32,
    #[serde(skip)]
    cached_lip_a2: f32,
}

impl Default for WaveguideBrass {
    fn default() -> Self {
        Self::new(48000)
    }
}

impl WaveguideBrass {
    /// Creates a new Waveguide Brass modeler for the given sample rate.
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        let instrument = BrassInstrumentType::Trumpet;
        let mut brass = Self {
            instrument,
            frequency_hz: instrument.default_fundamental_hz(),
            blowing_pressure: 0.85,
            lip_tension: 1.0,
            lip_aperture: 0.15,
            lip_damping: 0.08,
            valve_1: false,
            valve_2: false,
            valve_3: false,
            slide_position: 0.0,
            bore_loss: 0.997,
            brassiness: default_brassiness(),
            horn: HornReflectionFilter::new(sr),
            sample_rate: sr,
            fwd_delay: [0.0; MAX_BRASS_DELAY],
            rev_delay: [0.0; MAX_BRASS_DELAY],
            fwd_write_idx: 0,
            rev_write_idx: 0,
            lip_x_curr: 0.0,
            lip_x_prev: 0.0,
            prev_bore_loss_sample: 0.0,
            back_dc_x1: 0.0,
            back_dc_y1: 0.0,
            flow_dc_avg: 0.0,
            lip_phase: 0.0,
            out_dc_x1: 0.0,
            out_dc_y1: 0.0,
            shock_prev: 0.0,
            shock_dc_x: 0.0,
            shock_dc_y: 0.0,
            cached_delay_key: (u32::MAX, 0, 0, 0, u8::MAX, 0),
            cached_delay_len: 0.0,
            cached_lip_key: (u32::MAX, 0, 0, 0, u8::MAX),
            cached_lip_r: 0.0,
            cached_lip_a1: 0.0,
            cached_lip_a2: 0.0,
        };
        brass.horn.set_preset(instrument.horn_preset());
        brass
    }

    /// Sets instrument preset profile and configures physical horn/lip parameters.
    pub fn set_instrument(&mut self, instrument: BrassInstrumentType) {
        self.instrument = instrument;
        self.frequency_hz = instrument.default_fundamental_hz();
        // Invalidating delay cache on mute/instrument change happens automatically via cutoff/freq,
        // and explicitly here for safety.
        self.cached_delay_key.0 = u32::MAX;
        self.cached_lip_key.0 = u32::MAX;
        self.horn.set_preset(instrument.horn_preset());
    }

    /// Sets the target fundamental pitch frequency in Hz.
    pub fn set_frequency(&mut self, frequency_hz: f32) {
        self.frequency_hz = frequency_hz.clamp(20.0, self.sample_rate as f32 * 0.45);
    }

    /// Sets blowing mouth pressure [0.0 ..= 1.5].
    pub fn set_blowing_pressure(&mut self, pressure: f32) {
        self.blowing_pressure = pressure.clamp(0.0, 1.5);
    }

    /// Sets lip tension factor [0.0 ..= 2.0].
    pub fn set_lip_tension(&mut self, tension: f32) {
        self.lip_tension = tension.clamp(0.01, 3.0);
    }

    /// Sets 3-valve states for brass piston switching.
    pub fn set_valves(&mut self, v1: bool, v2: bool, v3: bool) {
        self.valve_1 = v1;
        self.valve_2 = v2;
        self.valve_3 = v3;
    }

    /// Sets continuous slide extension [0.0 ..= 1.0].
    pub fn set_slide(&mut self, slide: f32) {
        self.slide_position = slide.clamp(0.0, 1.0);
    }

    /// Sets nonlinear shockwave brassiness ("cuivré") intensity [0.0 ..= 1.0].
    pub fn set_brassiness(&mut self, value: f32) {
        self.brassiness = value.clamp(0.0, 1.0);
    }

    /// Sets horn mute coloration type.
    pub fn set_mute(&mut self, mute_type: HornMuteType) {
        self.cached_delay_key.0 = u32::MAX;
        self.horn.set_mute(mute_type);
    }

    /// Applies a tonguing articulation attack impulse to trigger lip oscillation.
    pub fn tongue_articulation(&mut self, velocity: f32) {
        let vel = velocity.clamp(0.0, 1.0);
        self.lip_x_curr += vel * 0.25;
        self.lip_x_prev = self.lip_x_curr - vel * 0.15;
    }

    /// Resets all delay lines and lip physical states to zero.
    pub fn reset(&mut self) {
        self.fwd_delay = [0.0; MAX_BRASS_DELAY];
        self.rev_delay = [0.0; MAX_BRASS_DELAY];
        self.fwd_write_idx = 0;
        self.rev_write_idx = 0;
        self.lip_x_curr = 0.0;
        self.lip_x_prev = 0.0;
        self.prev_bore_loss_sample = 0.0;
        self.back_dc_x1 = 0.0;
        self.back_dc_y1 = 0.0;
        self.flow_dc_avg = 0.0;
        self.lip_phase = 0.0;
        self.out_dc_x1 = 0.0;
        self.out_dc_y1 = 0.0;
        self.shock_prev = 0.0;
        self.shock_dc_x = 0.0;
        self.shock_dc_y = 0.0;
        self.horn.reset();
    }

    /// Returns total bore length multiplier from piston valves and trombone slide.
    #[inline]
    fn bore_length_multiplier(&self) -> f32 {
        let mut valve_ratio = 1.0f32;
        if self.valve_1 {
            valve_ratio *= 2.0f32.powf(2.0 / 12.0); // 2 semitones lower
        }
        if self.valve_2 {
            valve_ratio *= 2.0f32.powf(1.0 / 12.0); // 1 semitone lower
        }
        if self.valve_3 {
            valve_ratio *= 2.0f32.powf(3.0 / 12.0); // 3 semitones lower
        }
        let slide_mult = 1.0 + self.slide_position * 0.4142; // Up to 6 semitones slide
        valve_ratio * slide_mult
    }

    /// Computes effective total bore delay length in fractional samples.
    #[inline]
    pub fn compute_bore_delay_samples(&self) -> f32 {
        let sr = self.sample_rate as f32;
        let total_mult = self.bore_length_multiplier();

        // Round-trip bore time = 1 / f0 = 2 * one_way_delay + filter_lags + 1 sample write-before-read offset
        let effective_f0 = (self.frequency_hz.max(10.0) / total_mult).clamp(15.0, sr * 0.45);
        let period_samples = sr / effective_f0;
        let horn_delay = self.horn.phase_delay_samples(effective_f0);
        let loss = self.bore_loss.clamp(0.90, 0.999);
        let w = (2.0 * PI * effective_f0 / sr).max(1e-5);
        let (sw, cw) = w.sin_cos();
        let a_loss = 1.0 - loss;
        let loss_phase = (a_loss * sw).atan2(1.0 - a_loss * cw);
        let loss_delay = (loss_phase / w).max(0.0);

        // +2.4 samples compensates the write-before-read offset and slight phase lead of the
        // mouthpiece DC blocker + outward-striking bandpass lip valve so self-oscillation locks
        // cleanly onto concert pitch across C4..A4.
        let one_way_delay = (period_samples - horn_delay - loss_delay + 2.4) * 0.5;
        one_way_delay.clamp(2.0, (MAX_BRASS_DELAY - 4) as f32)
    }

    /// Reads sample from delay buffer with 4-point Hermite fractional interpolation.
    #[inline(always)]
    fn read_fractional_delay(
        buffer: &[f32; MAX_BRASS_DELAY],
        write_idx: usize,
        delay_samples: f32,
    ) -> f32 {
        const MASK: usize = MAX_BRASS_DELAY - 1;
        let floor_d = delay_samples.floor();
        let int_delay = floor_d as usize;
        let frac = delay_samples - floor_d;

        let base_idx = write_idx.wrapping_sub(int_delay) & MASK;
        let i0 = (base_idx + 1) & MASK;
        let i1 = base_idx;
        let i2 = base_idx.wrapping_sub(1) & MASK;
        let i3 = base_idx.wrapping_sub(2) & MASK;

        let y0 = buffer[i0];
        let y1 = buffer[i1];
        let y2 = buffer[i2];
        let y3 = buffer[i3];

        // 4-point Hermite cubic interpolation
        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);

        ((c3 * frac + c2) * frac + c1) * frac + c0
    }

    /// Computes discrete time step of the self-excited bore-coupled Bernoulli lip-reed valve
    /// (bandpass outward-striking mass-spring lip resonator coupled to the passive flared horn bore,
    /// with zero synthetic phase-locked sine oscillator).
    #[inline]
    fn step_lip_model(&mut self, mouth_pressure: f32, backward_wave_ac: f32) -> f32 {
        let sr = self.sample_rate as f32;
        let total_mult = self.bore_length_multiplier();
        let eff_f0 = (self.frequency_hz.max(10.0) / total_mult).clamp(15.0, sr * 0.45);
        let p = mouth_pressure.clamp(0.0, 1.5);
        if p <= 1e-4 {
            self.lip_x_curr *= 0.992;
            self.lip_x_prev *= 0.992;
            self.lip_phase *= 0.95;
            self.flow_dc_avg *= 0.995;
            return (backward_wave_ac * 0.72).clamp(-1.5, 1.5);
        }

        // Bandpass outward-striking mechanical lip resonator (zero at DC so steady mouth pressure
        // never pins the lip shut; sign -1 matches outward-striking pressure-controlled valve).
        let valves_bits =
            (self.valve_1 as u8) | ((self.valve_2 as u8) << 1) | ((self.valve_3 as u8) << 2);
        let lip_key = (
            self.frequency_hz.to_bits(),
            self.slide_position.to_bits(),
            self.lip_tension.to_bits(),
            self.lip_damping.to_bits(),
            valves_bits,
        );
        let (r, a1, a2) = if lip_key == self.cached_lip_key {
            (self.cached_lip_r, self.cached_lip_a1, self.cached_lip_a2)
        } else {
            let f_lip = eff_f0 * self.lip_tension.clamp(0.3, 2.5);
            let w = (2.0 * PI * f_lip.clamp(20.0, sr * 0.40) / sr).min(0.85 * PI);
            let r = (-PI * (self.lip_damping.clamp(0.04, 0.45) * 1.45 * eff_f0) / sr)
                .exp()
                .clamp(0.95, 0.993);
            let a1 = -2.0 * r * w.cos();
            let a2 = r * r;
            self.cached_lip_key = lip_key;
            self.cached_lip_r = r;
            self.cached_lip_a1 = a1;
            self.cached_lip_a2 = a2;
            (r, a1, a2)
        };

        let dp = -(p - 0.85 * backward_wave_ac).clamp(-2.5, 2.5);
        let d_dp = dp - self.lip_phase;
        self.lip_phase = dp;
        let b0 = (1.15 + 0.45 * p) * (1.0 - r);
        let t_raw = b0 * d_dp - a1 * self.lip_x_curr - a2 * self.lip_x_prev;
        let t = if t_raw.is_finite() {
            t_raw.clamp(-2.0, 2.0)
        } else {
            0.0
        };
        self.lip_x_prev = self.lip_x_curr;
        self.lip_x_curr = t;

        // Nonlinear Bernoulli aperture opening modulated by forte blowing pressure
        let opening = (t + self.lip_aperture.clamp(0.06, 0.35)).max(0.0);
        let raw_flow = (opening * p.sqrt() * (1.35 + 0.45 * p)).tanh();
        let dc_alpha = 1.0 - (2.0 * PI * 14.0 / sr).clamp(0.0005, 0.02);
        self.flow_dc_avg = dc_alpha * self.flow_dc_avg + (1.0 - dc_alpha) * raw_flow;
        let u_jet_ac = raw_flow - self.flow_dc_avg;

        // Flared bore standing wave locks exact concert pitch; lip valve supplies sustained energy
        (backward_wave_ac * 0.93 + u_jet_ac * 0.32).clamp(-1.5, 1.5)
    }

    /// Computes and returns the next output audio sample.
    #[inline]
    pub fn process_sample(&mut self, excitation: f32) -> Sample {
        let valves_bits =
            (self.valve_1 as u8) | ((self.valve_2 as u8) << 1) | ((self.valve_3 as u8) << 2);
        let delay_key = (
            self.frequency_hz.to_bits(),
            self.slide_position.to_bits(),
            self.bore_loss.to_bits(),
            self.horn.cutoff_hz.to_bits(),
            valves_bits,
            self.sample_rate,
        );
        let delay_len = if delay_key == self.cached_delay_key {
            self.cached_delay_len
        } else {
            let d = self.compute_bore_delay_samples();
            self.cached_delay_key = delay_key;
            self.cached_delay_len = d;
            d
        };

        // 1. Read backward wave emerging from bore back to mouthpiece, flip bell's -1 sign so
        // full-period round trip T = 1/f0 has positive feedback (+1) for all harmonics n*f0,
        // and DC-block so steady mouth pressure never saturates the bore.
        let bore_back_raw =
            Self::read_fractional_delay(&self.rev_delay, self.rev_write_idx, delay_len);
        let back_inverted = -bore_back_raw;
        let dc_r = 0.9985;
        let bore_back_ac = back_inverted - self.back_dc_x1 + dc_r * self.back_dc_y1;
        self.back_dc_x1 = back_inverted;
        self.back_dc_y1 = bore_back_ac;

        // 2. Modulate mouth pressure with external excitation / tonguing
        let eff_mouth_pressure = (self.blowing_pressure + excitation).clamp(0.0, 2.0);

        // 3. Step non-linear Bernoulli lip model to inject forward wave
        let fwd_wave_in = self.step_lip_model(eff_mouth_pressure, bore_back_ac);

        // Write forward wave into forward delay line
        self.fwd_delay[self.fwd_write_idx] = fwd_wave_in;
        self.fwd_write_idx = (self.fwd_write_idx + 1) & (MAX_BRASS_DELAY - 1);

        // 4. Read forward wave emerging at the flared horn bell
        let fwd_bell_wave =
            Self::read_fractional_delay(&self.fwd_delay, self.fwd_write_idx, delay_len);

        // Apply bore wall damping loss (one-pole lowpass)
        let loss = self.bore_loss.clamp(0.90, 0.999);
        let fwd_bell_damped = loss * fwd_bell_wave + (1.0 - loss) * self.prev_bore_loss_sample;
        self.prev_bore_loss_sample = fwd_bell_damped;

        // 5. Process reflection and radiation at horn flare (keep bore strictly linear for pitch accuracy)
        let (reflected_wave, radiated_out) = self.horn.process_reflection(fwd_bell_damped);

        // Write reflected wave into reverse delay line
        self.rev_delay[self.rev_write_idx] = reflected_wave;
        self.rev_write_idx = (self.rev_write_idx + 1) & (MAX_BRASS_DELAY - 1);

        // Hirschberg (1996) / Msallam (2000) nonlinear bore wave steepening ("cuivré" brassiness):
        // shock harmonics above horn cutoff radiate straight out of the bell.
        let sr = self.sample_rate as f32;
        let drive = self.brassiness.clamp(0.0, 1.0) * eff_mouth_pressure.clamp(0.0, 1.5).powf(1.5);
        let dp_dt = (radiated_out - self.shock_prev) * (sr / 4800.0);
        self.shock_prev = radiated_out;
        let nl_raw = drive * (2.8 * radiated_out * dp_dt + 0.85 * radiated_out * radiated_out);
        let nl_delta = nl_raw.tanh() * 0.55;
        let nl_ac = nl_delta - self.shock_dc_x + 0.992 * self.shock_dc_y;
        self.shock_dc_x = nl_delta;
        self.shock_dc_y = if nl_ac.is_finite() { nl_ac } else { 0.0 };
        let radiated_cuivre = radiated_out + self.shock_dc_y;

        // Output sample DC-blocked and soft-clamped to [-1.0, 1.0]
        let dc_out = radiated_cuivre - self.out_dc_x1 + 0.995 * self.out_dc_y1;
        self.out_dc_x1 = radiated_cuivre;
        self.out_dc_y1 = dc_out;
        (dc_out * 0.48).clamp(-1.0, 1.0)
    }
}

impl SignalProcessor for WaveguideBrass {
    fn name(&self) -> &str {
        "WaveguideBrass"
    }

    fn process_block(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if outputs.is_empty() {
            return;
        }

        let num_samples = outputs[0].len();
        for i in 0..num_samples {
            let excitation = if !inputs.is_empty() && !inputs[0].is_empty() && i < inputs[0].len() {
                inputs[0][i]
            } else {
                0.0
            };

            let out_sample = self.process_sample(excitation);
            for ch in outputs.iter_mut() {
                if i < ch.len() {
                    ch[i] = out_sample;
                }
            }
        }
    }
}

/// Expressive lip-flex gesture mode for `WaveguideBrassNode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrassGesture {
    #[default]
    Sustain,
    Fall,
    Doit,
    Shake,
}

impl BrassGesture {
    pub fn from_param(v: f32) -> Self {
        match v.round() as i32 {
            1 => Self::Fall,
            2 => Self::Doit,
            3 => Self::Shake,
            _ => Self::Sustain,
        }
    }
}

/// AudioNode wrapper for Waveguide Brass physical synthesizer.
#[derive(Debug)]
pub struct WaveguideBrassNode {
    pub brass: WaveguideBrass,
    pub gesture: BrassGesture,
    pub bell_angle: f32,
    active_note: Option<u8>,
    gate: bool,
    base_freq_hz: f32,
    pub vibrato_depth: f32,
    vibrato_phase: f32,
    vibrato_onset_env: f32,
    note_age_samples: u32,
    shake_phase: f32,
    bell_offaxis_lp: f32,
    target_pressure: f32,
    current_pressure: f32,
    amp_env: f32,
    mute_cavity: crate::bowed_string::BodyResonatorMode,
    stereo_buf: [f32; 512],
    stereo_pos: usize,
}

impl WaveguideBrassNode {
    pub fn new(sample_rate: u32) -> Self {
        Self::new_with_instrument(sample_rate, BrassInstrumentType::Trumpet)
    }

    pub fn new_with_instrument(sample_rate: u32, instrument: BrassInstrumentType) -> Self {
        let mut brass = WaveguideBrass::new(sample_rate);
        brass.set_instrument(instrument);
        brass.set_blowing_pressure(0.0);
        let base_freq_hz = brass.frequency_hz;
        Self {
            brass,
            gesture: BrassGesture::Sustain,
            bell_angle: 0.0,
            active_note: None,
            gate: false,
            base_freq_hz,
            vibrato_depth: 0.0,
            vibrato_phase: 0.0,
            vibrato_onset_env: 0.0,
            note_age_samples: 0,
            shake_phase: 0.0,
            bell_offaxis_lp: 0.0,
            target_pressure: 0.0,
            current_pressure: 0.0,
            amp_env: 0.0,
            mute_cavity: crate::bowed_string::BodyResonatorMode::new(
                2150.0,
                3.2,
                0.65,
                sample_rate.max(8000),
            ),
            stereo_buf: [0.0; 512],
            stereo_pos: 0,
        }
    }

    /// Set horn mute and configure the secondary acoustic mute-cavity resonator.
    pub fn set_mute(&mut self, mute: HornMuteType) {
        self.brass.set_mute(mute);
        let sr = self.brass.sample_rate.max(8000);
        self.mute_cavity = match mute {
            HornMuteType::Straight => {
                crate::bowed_string::BodyResonatorMode::new(2150.0, 3.2, 0.65, sr)
            }
            HornMuteType::Harmon => {
                crate::bowed_string::BodyResonatorMode::new(1680.0, 5.5, 0.90, sr)
            }
            HornMuteType::Cup => crate::bowed_string::BodyResonatorMode::new(820.0, 1.4, 0.45, sr),
            HornMuteType::Open => crate::bowed_string::BodyResonatorMode::new(2150.0, 3.2, 0.0, sr),
        };
    }

    /// Switch brass instrument geometry without overwriting the current playing pitch.
    pub fn set_instrument_preserving_pitch(&mut self, inst: BrassInstrumentType) {
        self.brass.instrument = inst;
        self.brass.horn.set_preset(inst.horn_preset());
    }
}

impl AudioNode for WaveguideBrassNode {
    fn name(&self) -> &str {
        "WaveguideBrassNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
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
                if !self.gate && self.amp_env < 1e-3 {
                    self.brass.reset();
                    self.mute_cavity.reset();
                }
                let freq = ctx.note_to_hz(note as i32);
                self.base_freq_hz = freq;
                self.vibrato_onset_env = 0.0;
                self.note_age_samples = 0;
                self.shake_phase = 0.0;
                self.brass.set_frequency(freq);
                self.target_pressure = (0.55 + vel * 0.60).clamp(0.0, 1.25);
                self.active_note = Some(note);
                self.gate = true;
                self.brass.tongue_articulation(vel);
            }
            NodeEvent::NoteOff { note } => {
                if self.active_note == Some(note) {
                    self.gate = false;
                    self.target_pressure = 0.0;
                }
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.target_pressure = value.clamp(0.0, 1.5);
                self.brass.set_blowing_pressure(self.target_pressure);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.brass.set_lip_tension(value);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.brass.set_slide(value);
            }
            NodeEvent::SetParam { id: 3, value } => {
                self.brass.set_brassiness(value);
            }
            NodeEvent::SetParam { id: 4, value } => {
                self.set_mute(HornMuteType::from_param(value));
            }
            NodeEvent::SetParam { id: 5, value } => {
                self.set_instrument_preserving_pitch(BrassInstrumentType::from_param(value));
            }
            NodeEvent::SetParam { id: 6, value } => {
                self.vibrato_depth = value.clamp(0.0, 1.5);
            }
            NodeEvent::SetParam { id: 7, value } => {
                self.gesture = BrassGesture::from_param(value);
            }
            NodeEvent::SetParam { id: 8, value } => {
                self.bell_angle = value.clamp(-1.0, 1.0);
            }
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process(&mut self, input: &[&[Sample]], output: &mut [&mut [Sample]], ctx: &ProcessContext) {
        if output.is_empty() {
            return;
        }
        let frames = output[0].len();
        if !self.gate && self.amp_env < 1e-5 && self.current_pressure < 1e-5 {
            for ch in output.iter_mut() {
                ch.fill(0.0);
            }
            return;
        }

        let sr_u32 = ctx.sample_rate.max(8000);
        let sr = sr_u32 as f32;
        if self.brass.sample_rate != sr_u32 {
            self.brass.sample_rate = sr_u32;
            self.mute_cavity.recalculate(sr_u32);
        }
        let atk_sec = self.brass.instrument.nominal_attack_sec();
        let atk_coeff = 1.0 - (-1.0 / (atk_sec * sr)).exp();
        let rel_coeff = 1.0 - (-1.0 / (0.055 * sr)).exp();
        let vib_onset_step = 1.0 / (0.22 * sr);
        let has_mute = self.brass.horn.mute_type != HornMuteType::Open;

        let tap_l = ((0.0043 * sr) as usize).clamp(16, 511);
        let tap_r = ((0.0071 * sr) as usize).clamp(24, 511);
        let has_angle = self.bell_angle.abs() > 1e-3;
        let pan = (self.bell_angle * 0.65).clamp(-0.85, 0.85);
        let pan_l = ((1.0 - pan) * 0.5).sqrt();
        let pan_r = ((1.0 + pan) * 0.5).sqrt();
        let off_alpha =
            (2.0 * PI * (8500.0 - 6300.0 * self.bell_angle.abs()) / sr).clamp(0.08, 0.72);
        for i in 0..frames {
            let coeff = if self.gate { atk_coeff } else { rel_coeff };
            self.current_pressure += (self.target_pressure - self.current_pressure) * coeff;
            let env_target = if self.gate { 1.0 } else { 0.0 };
            self.amp_env += (env_target - self.amp_env) * coeff;
            self.brass.blowing_pressure = self.current_pressure;
            if self.gate {
                self.note_age_samples = self.note_age_samples.saturating_add(1);
            }
            let age_s = self.note_age_samples as f32 / sr;
            let mut semi_off = 0.0f32;
            let mut shake_am = 1.0f32;
            if self.vibrato_depth > 0.0 {
                if self.gate {
                    self.vibrato_onset_env = (self.vibrato_onset_env + vib_onset_step).min(1.0);
                } else {
                    self.vibrato_onset_env =
                        (self.vibrato_onset_env - vib_onset_step * 4.0).max(0.0);
                }
                self.vibrato_phase = (self.vibrato_phase + 2.0 * PI * 5.4 / sr) % (2.0 * PI);
                semi_off += self.vibrato_phase.sin() * self.vibrato_depth * self.vibrato_onset_env;
            }
            match self.gesture {
                BrassGesture::Sustain => {}
                BrassGesture::Fall => {
                    if age_s > 0.14 {
                        let t = ((age_s - 0.14) / 0.30).clamp(0.0, 1.0);
                        semi_off -= 5.5 * t * t;
                    }
                }
                BrassGesture::Doit => {
                    if age_s > 0.12 {
                        let t = ((age_s - 0.12) / 0.24).clamp(0.0, 1.0);
                        semi_off += 4.5 * t * t;
                    }
                }
                BrassGesture::Shake => {
                    self.shake_phase = (self.shake_phase + 2.0 * PI * 6.8 / sr) % (2.0 * PI);
                    let ramp = (age_s / 0.12).clamp(0.0, 1.0);
                    let s = self.shake_phase.sin();
                    semi_off += s * 1.15 * ramp;
                    shake_am = 1.0 + s * 0.12 * ramp;
                }
            }
            if semi_off != 0.0 {
                self.brass.frequency_hz =
                    (self.base_freq_hz * 2.0f32.powf(semi_off / 12.0)).clamp(20.0, sr * 0.45);
            } else if self.gesture != BrassGesture::Sustain || self.vibrato_depth > 0.0 {
                self.brass.frequency_hz = self.base_freq_hz;
            }

            let excitation = if !input.is_empty() && !input[0].is_empty() && i < input[0].len() {
                input[0][i]
            } else {
                0.0
            };
            let mut mono = self.brass.process_sample(excitation) * self.amp_env * shake_am;
            if has_mute {
                mono = (mono * 0.80 + self.mute_cavity.step(mono) * 0.42).clamp(-1.0, 1.0);
            }
            self.stereo_buf[self.stereo_pos] = mono;
            let ref_l = self.stereo_buf[(self.stereo_pos + 512 - tap_l) & 511];
            let ref_r = self.stereo_buf[(self.stereo_pos + 512 - tap_r) & 511];
            self.stereo_pos = (self.stereo_pos + 1) & 511;
            let (out_l, out_r) = if has_angle {
                self.bell_offaxis_lp += off_alpha * (mono - self.bell_offaxis_lp);
                let l_src = if self.bell_angle > 0.0 {
                    self.bell_offaxis_lp
                } else {
                    mono
                };
                let r_src = if self.bell_angle < 0.0 {
                    self.bell_offaxis_lp
                } else {
                    mono
                };
                (
                    ((l_src + 0.13 * (ref_l - ref_r)) * pan_l * 1.414).clamp(-1.0, 1.0),
                    ((r_src + 0.13 * (ref_r - ref_l)) * pan_r * 1.414).clamp(-1.0, 1.0),
                )
            } else {
                (
                    (mono + 0.13 * (ref_l - ref_r)).clamp(-1.0, 1.0),
                    (mono + 0.13 * (ref_r - ref_l)).clamp(-1.0, 1.0),
                )
            };
            for (ch_idx, ch) in output.iter_mut().enumerate() {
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
    use summoner_core::transport::Transport;

    #[test]
    fn test_waveguide_brass_bernoulli_oscillation_and_stability() {
        let mut brass = WaveguideBrass::new(48000);
        brass.set_instrument(BrassInstrumentType::Trumpet);
        brass.set_blowing_pressure(0.90);
        brass.tongue_articulation(0.8);

        let mut has_oscillated = false;
        for _ in 0..2000 {
            let sample = brass.process_sample(0.0);
            assert!(sample.is_finite());
            assert!((-1.0..=1.0).contains(&sample));
            if sample.abs() > 0.05 {
                has_oscillated = true;
            }
        }
        assert!(
            has_oscillated,
            "Brass lip-reed should self-oscillate under blowing pressure"
        );
    }

    #[test]
    fn test_waveguide_brass_valve_switching_extends_bore() {
        let mut brass = WaveguideBrass::new(48000);
        let d_open = brass.compute_bore_delay_samples();

        brass.set_valves(true, false, false);
        let d_v1 = brass.compute_bore_delay_samples();
        assert!(d_v1 > d_open, "Valve 1 must increase bore acoustic delay");

        brass.set_valves(true, true, true);
        let d_all = brass.compute_bore_delay_samples();
        assert!(d_all > d_v1, "All valves open must maximize bore delay");
    }

    #[test]
    fn test_waveguide_brass_zero_allocation_in_process_block() {
        let mut brass = WaveguideBrass::new(48000);
        brass.set_instrument(BrassInstrumentType::Trombone);
        brass.set_blowing_pressure(0.85);
        brass.tongue_articulation(0.9);

        let transport = Transport::new(48000, 120.0);
        let ctx = ProcessContext::from_transport(&transport);

        let in_buf = [0.0f32; 64];
        let mut out_l = [0.0f32; 64];
        let mut out_r = [0.0f32; 64];

        {
            let _guard = AllocGuard::new();
            brass.process_block(&[&in_buf[..]], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
        }

        assert!(out_l.iter().all(|s| s.is_finite()));
        assert!(out_l.iter().all(|s| (-1.0..=1.0).contains(s)));
    }

    #[test]
    fn test_waveguide_brass_node_event_gating_and_release() {
        use summoner_core::node::NodeEvent;
        let mut node = WaveguideBrassNode::new(48000);
        let transport = Transport::new(48000, 120.0);
        let ctx = ProcessContext::from_transport(&transport);
        let mut out_l = [0.0f32; 256];
        let mut out_r = [0.0f32; 256];

        // 1. Silent before NoteOn (no constant idle drone)
        node.process(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
        assert!(
            out_l.iter().all(|&s| s.abs() < 1e-6),
            "WaveguideBrassNode must be silent before NoteOn"
        );

        // 2. Audible oscillation on NoteOn under AllocGuard
        {
            let _guard = AllocGuard::new();
            node.handle_event(
                &NodeEvent::NoteOn {
                    note: 69,
                    velocity: 0.85,
                },
                &ctx,
            );
            let mut max_amp = 0.0f32;
            for _ in 0..32 {
                node.process(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
                for &s in &out_l {
                    assert!(s.is_finite());
                    max_amp = max_amp.max(s.abs());
                }
            }
            assert!(max_amp > 0.02, "WaveguideBrassNode should sound on NoteOn");

            // 3. Clean release after NoteOff (no hanging drone)
            node.handle_event(&NodeEvent::NoteOff { note: 69 }, &ctx);
            for _ in 0..120 {
                node.process(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
            }
            let tail_max = out_l.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
            assert!(
                tail_max < 1e-3,
                "WaveguideBrassNode must release cleanly after NoteOff, got {tail_max}"
            );
        }
    }

    #[test]
    fn test_waveguide_brass_pitch_accuracy() {
        let sr = 48000u32;
        for &(note, expected_hz) in &[(60u8, 261.63f32), (65u8, 349.23f32), (69u8, 440.0f32)] {
            let mut node = WaveguideBrassNode::new(sr);
            let ctx = ProcessContext::new(sr, 120.0, 0);
            node.handle_event(
                &summoner_core::node::NodeEvent::NoteOn {
                    note,
                    velocity: 0.90,
                },
                &ctx,
            );
            let mut buf = Vec::with_capacity(9600);
            let mut out_l = [0.0f32; 64];
            let mut out_r = [0.0f32; 64];
            for blk in 0..225 {
                node.process(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
                if blk >= 75 {
                    buf.extend_from_slice(&out_l);
                }
            }
            let min_lag = ((sr as f32 / (expected_hz * 1.45)).floor() as usize).max(16);
            let max_lag = ((sr as f32 / (expected_hz * 0.45)).ceil() as usize).min(buf.len() / 2);
            let mut corrs = vec![0.0f32; max_lag + 1];
            let mut global_max = f32::NEG_INFINITY;
            for lag in min_lag..=max_lag {
                let mut corr = 0.0f32;
                let mut e0 = 0.0f32;
                let mut e1 = 0.0f32;
                for i in 0..(buf.len() - lag) {
                    corr += buf[i] * buf[i + lag];
                    e0 += buf[i] * buf[i];
                    e1 += buf[i + lag] * buf[i + lag];
                }
                let norm = corr / (e0 * e1).sqrt().max(1e-12);
                corrs[lag] = norm;
                if norm > global_max {
                    global_max = norm;
                }
            }
            // Pick first local peak reaching >= 85% of global max (standard fundamental-period rule
            // so a periodic wave doesn't match 2*T while still catching genuine f0/2 sub-octaves).
            let thresh = (global_max * 0.85).max(0.5);
            let mut best_lag = min_lag;
            for lag in (min_lag + 1)..max_lag {
                if corrs[lag] >= thresh
                    && corrs[lag] >= corrs[lag - 1]
                    && corrs[lag] >= corrs[lag + 1]
                {
                    best_lag = lag;
                    break;
                }
            }
            let y0 = corrs[best_lag - 1];
            let y1 = corrs[best_lag];
            let y2 = corrs[best_lag + 1];
            let denom = y0 - 2.0 * y1 + y2;
            let shift = if denom.abs() > 1e-6 {
                0.5 * (y0 - y2) / denom
            } else {
                0.0
            };
            let exact_lag = best_lag as f32 + shift.clamp(-0.5, 0.5);
            let est_hz = sr as f32 / exact_lag;
            let cents = 1200.0 * (est_hz / expected_hz).log2().abs();
            let rms = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
            assert!(
                cents < 25.0,
                "WaveguideBrass note {note} ({expected_hz:.2} Hz) out of tune: est={est_hz:.2} Hz ({cents:.1} cents), rms={rms:.5}, global_max={global_max:.4}, best_lag={best_lag}"
            );
        }
    }

    #[test]
    fn test_waveguide_brass_cuivre_brassiness_scales_with_pressure() {
        let sr = 48000;
        let roughness = |pressure: f32, brassiness: f32| -> f32 {
            let mut brass = WaveguideBrass::new(sr);
            brass.set_frequency(233.08);
            brass.set_blowing_pressure(pressure);
            brass.set_brassiness(brassiness);
            brass.tongue_articulation(0.85);

            let mut buf = [0.0f32; 4096];
            let _guard = AllocGuard::new();
            for s in &mut buf {
                *s = brass.process_sample(0.0);
                assert!(s.is_finite());
            }
            let steady = &buf[1024..];
            let rms = (steady.iter().map(|x| x * x).sum::<f32>() / steady.len() as f32)
                .sqrt()
                .max(1e-6);
            let mean_abs_diff = steady.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f32>()
                / (steady.len() - 1) as f32;
            mean_abs_diff / rms
        };

        let ff_linear = roughness(1.15, 0.0);
        let pp_cuivre = roughness(0.55, 0.9);
        let ff_cuivre = roughness(1.15, 0.9);
        assert!(
            ff_cuivre > ff_linear,
            "brassiness should enrich upper harmonics at forte: linear={ff_linear:.5}, cuivre={ff_cuivre:.5}"
        );
        assert!(
            ff_cuivre > pp_cuivre,
            "forte cuivré brassiness should bloom over piano: pp={pp_cuivre:.5}, ff={ff_cuivre:.5}"
        );
    }

    #[test]
    fn test_sprint33_all_four_brass_instruments_mutes_and_zero_alloc() {
        use summoner_core::node::NodeEvent;
        let sr = 48_000u32;
        let ctx = ProcessContext::new(sr, 120.0, 0);
        for (inst, note) in [
            (BrassInstrumentType::Trumpet, 60),
            (BrassInstrumentType::FrenchHorn, 53),
            (BrassInstrumentType::Trombone, 46),
            (BrassInstrumentType::Tuba, 34),
        ] {
            let mut node = WaveguideBrassNode::new_with_instrument(sr, inst);
            let mut l = [0.0f32; 256];
            let mut r = [0.0f32; 256];
            let mut sum_l = 0.0f64;
            let mut peak = 0.0f32;
            let mut n = 0usize;
            {
                let _guard = AllocGuard::new();
                node.handle_event(&NodeEvent::SetParam { id: 6, value: 0.25 }, &ctx);
                node.handle_event(
                    &NodeEvent::NoteOn {
                        note,
                        velocity: 0.85,
                    },
                    &ctx,
                );
                for blk in 0..160 {
                    node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                    for &s in &l {
                        assert!(s.is_finite() && s.abs() <= 1.0);
                        peak = peak.max(s.abs());
                        if blk >= 64 {
                            sum_l += s as f64;
                            n += 1;
                        }
                    }
                }
            }
            let dc = (sum_l / n as f64).abs();
            assert!(peak > 0.02, "{inst:?} too quiet: peak={peak}");
            assert!(dc < 0.002, "{inst:?} DC too high: dc={dc}");
        }

        // Verify all 3 mutes differ measurably from Open
        fn render_mute(mute_id: f32) -> Vec<f32> {
            let sr = 48_000u32;
            let ctx = ProcessContext::new(sr, 120.0, 0);
            let mut node =
                WaveguideBrassNode::new_with_instrument(sr, BrassInstrumentType::Trumpet);
            let mut l = [0.0f32; 256];
            let mut r = [0.0f32; 256];
            let mut out = Vec::with_capacity(32 * 256);
            let _guard = AllocGuard::new();
            node.handle_event(
                &NodeEvent::SetParam {
                    id: 4,
                    value: mute_id,
                },
                &ctx,
            );
            node.handle_event(
                &NodeEvent::NoteOn {
                    note: 60,
                    velocity: 0.85,
                },
                &ctx,
            );
            for _ in 0..32 {
                node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                out.extend_from_slice(&l);
            }
            out
        }
        let open = render_mute(0.0);
        for (id, label) in [(1.0, "Straight"), (2.0, "Harmon"), (3.0, "Cup")] {
            let muted = render_mute(id);
            let diff = open
                .iter()
                .zip(muted.iter())
                .map(|(a, b)| (a - b).abs())
                .fold(0.0f32, f32::max);
            assert!(
                diff > 0.01,
                "{label} mute should differ measurably from Open, got {diff}"
            );
        }
    }

    #[test]
    fn test_sprint48_brass_gestures_bell_angle_and_zero_alloc() {
        use summoner_core::node::NodeEvent;
        fn render_brass(gesture_id: f32, bell_angle: f32) -> (Vec<f32>, Vec<f32>) {
            let sr = 48_000u32;
            let ctx = ProcessContext::new(sr, 120.0, 0);
            let mut node =
                WaveguideBrassNode::new_with_instrument(sr, BrassInstrumentType::Trumpet);
            let mut out_l = Vec::with_capacity(64 * 256);
            let mut out_r = Vec::with_capacity(64 * 256);
            let mut l = [0.0f32; 256];
            let mut r = [0.0f32; 256];
            let _guard = AllocGuard::new();
            node.handle_event(
                &NodeEvent::SetParam {
                    id: 7,
                    value: gesture_id,
                },
                &ctx,
            );
            node.handle_event(
                &NodeEvent::SetParam {
                    id: 8,
                    value: bell_angle,
                },
                &ctx,
            );
            node.handle_event(
                &NodeEvent::NoteOn {
                    note: 60,
                    velocity: 0.88,
                },
                &ctx,
            );
            for _ in 0..64 {
                node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                out_l.extend_from_slice(&l);
                out_r.extend_from_slice(&r);
            }
            (out_l, out_r)
        }
        let rms = |b: &[f32]| {
            (b.iter().map(|&x| (x as f64).powi(2)).sum::<f64>() / b.len() as f64).sqrt()
        };
        let dc = |b: &[f32]| b.iter().map(|&x| x as f64).sum::<f64>() / b.len() as f64;
        let (sus_l, _) = render_brass(0.0, 0.0);
        for (id, label) in [(1.0, "Fall"), (2.0, "Doit"), (3.0, "Shake")] {
            let (gl, _) = render_brass(id, 0.0);
            let diff = (sus_l
                .iter()
                .zip(&gl)
                .map(|(&a, &b)| ((a - b) as f64).powi(2))
                .sum::<f64>()
                / gl.len() as f64)
                .sqrt();
            assert!(rms(&gl) > 1e-3, "{label} must be audible");
            assert!(dc(&gl).abs() < 0.01, "{label} |DC| must be < 0.01");
            assert!(
                diff > 1e-3,
                "{label} must differ measurably from Sustain, diff={diff}"
            );
        }
        let (ang_l, ang_r) = render_brass(0.0, 0.8);
        assert!(
            rms(&ang_r) > rms(&ang_l) * 1.15,
            "bell_angle=0.8 must shift energy right: l={}, r={}",
            rms(&ang_l),
            rms(&ang_r)
        );
    }
}
