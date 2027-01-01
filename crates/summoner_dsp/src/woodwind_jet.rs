// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Physical Modeling Woodwind Air-Jet Embouchure & Tonehole Radiation Impedance Waveguide (Milestone 17).
//!
//! Provides a physical acoustic woodwind synthesizer based on a non-linear air-jet flue embouchure
//! excitation model (Bernoulli jet velocity, jet transit delay line, hyperbolic/polynomial jet deflection,
//! labium splitting edge) coupled to a bidirectional digital waveguide acoustic bore with discrete
//! 6-tonehole lattice scattering junctions and radiation filters.
//!
//! Enforces zero heap allocations in audio processing loops under `AllocGuard`.

use crate::tonehole_grid::{ToneholeLattice, AIR_DENSITY_KG_M3, NUM_TONEHOLES, SPEED_OF_SOUND_MPS};
use crate::traits::SignalProcessor;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, NodeEvent, ProcessContext};

/// Maximum delay line capacity in samples (~20 Hz at 192 kHz).
pub const MAX_WOODWIND_DELAY: usize = 8192;

/// Maximum air-jet propagation delay buffer capacity in samples (~50 ms at 192 kHz).
pub const MAX_JET_DELAY: usize = 4096;

/// Woodwind acoustic instrument preset profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WoodwindInstrumentProfile {
    /// Concert Flute C4 with cylindrical headjoint and open toneholes.
    #[default]
    FluteC,
    /// Piccolo C5 with conical tapered body and high radiation cutoff.
    PiccoloC,
    /// Alto Recorder with fixed fipple flue duct.
    RecorderAlto,
    /// Japanese Shakuhachi bamboo flute with wide open blowing edge and heavy breath modulation.
    Shakuhachi,
    /// Pan Flute stopped pipe array with strong odd harmonic distribution.
    PanFlute,
}

impl WoodwindInstrumentProfile {
    /// Returns default fundamental frequency in Hz (all holes closed).
    pub fn default_fundamental_hz(&self) -> f32 {
        match self {
            Self::FluteC => 261.63,       // C4
            Self::PiccoloC => 523.25,     // C5
            Self::RecorderAlto => 349.23, // F4
            Self::Shakuhachi => 293.66,   // D4
            Self::PanFlute => 261.63,     // C4
        }
    }

    /// Returns nominal total bore physical length in meters.
    pub fn nominal_bore_length_m(&self) -> f32 {
        match self {
            Self::FluteC => 0.60,
            Self::PiccoloC => 0.32,
            Self::RecorderAlto => 0.47,
            Self::Shakuhachi => 0.545,
            Self::PanFlute => 0.30,
        }
    }

    /// Returns nominal embouchure jet distance in millimeters.
    pub fn nominal_jet_distance_mm(&self) -> f32 {
        match self {
            Self::FluteC => 7.0,
            Self::PiccoloC => 4.5,
            Self::RecorderAlto => 3.5,
            Self::Shakuhachi => 10.0,
            Self::PanFlute => 5.0,
        }
    }

    /// Returns whether this instrument is an acoustically stopped pipe (e.g. Pan Flute).
    pub fn is_stopped_pipe(&self) -> bool {
        matches!(self, Self::PanFlute)
    }

    /// Returns nominal air breath noise injection fraction.
    pub fn breath_noise_fraction(&self) -> f32 {
        match self {
            Self::FluteC => 0.08,
            Self::PiccoloC => 0.05,
            Self::RecorderAlto => 0.04,
            Self::Shakuhachi => 0.18,
            Self::PanFlute => 0.12,
        }
    }
}

fn default_bore_buffer() -> [f32; MAX_WOODWIND_DELAY] {
    [0.0; MAX_WOODWIND_DELAY]
}

fn default_jet_buffer() -> [f32; MAX_JET_DELAY] {
    [0.0; MAX_JET_DELAY]
}

/// Physical Modeling Woodwind Air-Jet Waveguide Synthesizer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WoodwindJet {
    /// Active instrument profile.
    pub instrument: WoodwindInstrumentProfile,
    /// Target fundamental frequency in Hz.
    pub frequency_hz: f32,
    /// Blowing mouth pressure in kPa [0.05 ..= 4.00].
    pub blowing_pressure_kpa: f32,
    /// Distance from lip/flue slit to labium splitting edge in mm [1.5 ..= 15.0].
    pub jet_distance_mm: f32,
    /// Embouchure jet angle relative to labium in radians [-0.5 ..= 0.5].
    pub embouchure_angle_rad: f32,
    /// Non-linear jet amplification gain coefficient alpha [0.5 ..= 4.0].
    pub jet_gain: f32,
    /// Bore wall thermal-viscous damping loss [0.95 ..= 0.999].
    pub bore_loss: f32,
    /// Bell / open end radiation reflection coefficient [-0.99 ..= -0.80].
    pub bell_reflection_coeff: f32,
    /// Discrete 6-tonehole acoustic lattice.
    pub lattice: ToneholeLattice,
    /// Vibrato depth in semitones [0.0 ..= 2.0].
    pub vibrato_depth: f32,
    /// Vibrato rate in Hz [0.5 ..= 15.0].
    pub vibrato_rate_hz: f32,
    /// Flutter tongue frequency in Hz [0.0 = disabled, 10.0 ..= 40.0].
    pub flutter_rate_hz: f32,
    /// Breath turbulence air noise mix [0.0 ..= 0.50].
    pub breath_noise_mix: f32,
    /// Audio sample rate.
    pub sample_rate: u32,

    // Internal delay lines for bidirectional acoustic bore
    #[serde(skip, default = "default_bore_buffer")]
    fwd_delay: [f32; MAX_WOODWIND_DELAY],
    #[serde(skip, default = "default_bore_buffer")]
    rev_delay: [f32; MAX_WOODWIND_DELAY],
    #[serde(skip)]
    fwd_write_idx: usize,
    #[serde(skip)]
    rev_write_idx: usize,

    // Internal delay line for air-jet travel from flue slit to labium edge
    #[serde(skip, default = "default_jet_buffer")]
    jet_delay: [f32; MAX_JET_DELAY],
    #[serde(skip)]
    jet_write_idx: usize,

    // Damping and filter history
    #[serde(skip)]
    prev_bore_loss_sample: f32,
    #[serde(skip)]
    prev_radiation_out: f32,
    #[serde(skip)]
    prev_rad_diff: f32,

    // Phase accumulators, DC blocker, attack ramp, and tone lowpass
    #[serde(skip)]
    vibrato_phase: f32,
    #[serde(skip)]
    flutter_phase: f32,
    #[serde(skip)]
    dc_x1: f32,
    #[serde(skip)]
    dc_y1: f32,
    #[serde(skip)]
    breath_env: f32,
    #[serde(skip)]
    tone_lp: f32,
    #[serde(skip)]
    prng_state: u64,
}

impl Default for WoodwindJet {
    fn default() -> Self {
        Self::new(48000)
    }
}

impl WoodwindJet {
    /// Creates a new Woodwind Air-Jet modeler initialized for the given sample rate.
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        let instrument = WoodwindInstrumentProfile::FluteC;
        let mut woodwind = Self {
            instrument,
            frequency_hz: instrument.default_fundamental_hz(),
            blowing_pressure_kpa: 1.25,
            jet_distance_mm: instrument.nominal_jet_distance_mm(),
            embouchure_angle_rad: 0.0,
            jet_gain: 1.8,
            bore_loss: 0.997,
            bell_reflection_coeff: -0.92,
            lattice: ToneholeLattice::new_standard_flute(instrument.nominal_bore_length_m()),
            vibrato_depth: 0.0,
            vibrato_rate_hz: 5.5,
            flutter_rate_hz: 0.0,
            breath_noise_mix: instrument.breath_noise_fraction(),
            sample_rate: sr,
            fwd_delay: [0.0; MAX_WOODWIND_DELAY],
            rev_delay: [0.0; MAX_WOODWIND_DELAY],
            fwd_write_idx: 0,
            rev_write_idx: 0,
            jet_delay: [0.0; MAX_JET_DELAY],
            jet_write_idx: 0,
            prev_bore_loss_sample: 0.0,
            prev_radiation_out: 0.0,
            prev_rad_diff: 0.0,
            vibrato_phase: 0.0,
            flutter_phase: 0.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
            breath_env: 0.0,
            tone_lp: 0.0,
            prng_state: 0x9E3779B97F4A7C15,
        };
        woodwind.update_frequency_tuning();
        woodwind
    }

    /// Sets instrument preset profile and adjusts physical geometry.
    pub fn set_instrument(&mut self, instrument: WoodwindInstrumentProfile) {
        self.instrument = instrument;
        self.frequency_hz = instrument.default_fundamental_hz();
        self.jet_distance_mm = instrument.nominal_jet_distance_mm();
        self.breath_noise_mix = instrument.breath_noise_fraction();
        self.lattice = ToneholeLattice::new_standard_flute(instrument.nominal_bore_length_m());
        self.bell_reflection_coeff = if instrument.is_stopped_pipe() {
            0.95
        } else {
            -0.92
        };
        self.update_frequency_tuning();
    }

    /// Sets target fundamental frequency in Hz.
    pub fn set_frequency(&mut self, frequency_hz: f32) {
        self.frequency_hz = frequency_hz.clamp(20.0, self.sample_rate as f32 * 0.45);
        self.update_frequency_tuning();
    }

    /// Sets blowing mouth pressure in kPa [0.05 ..= 4.00].
    pub fn set_blowing_pressure(&mut self, pressure_kpa: f32) {
        self.blowing_pressure_kpa = pressure_kpa.clamp(0.05, 4.00);
    }

    /// Sets embouchure distance in mm [1.5 ..= 15.0].
    pub fn set_jet_distance(&mut self, distance_mm: f32) {
        self.jet_distance_mm = distance_mm.clamp(1.5, 15.0);
    }

    /// Sets embouchure jet angle relative to labium in radians [-0.5 ..= 0.5].
    pub fn set_embouchure_angle(&mut self, angle_rad: f32) {
        self.embouchure_angle_rad = angle_rad.clamp(-0.5, 0.5);
    }

    /// Sets 6-tonehole fingering bitmask (bits 0..5: 1 = closed, 0 = open).
    pub fn set_fingering_mask(&mut self, mask: u8) {
        self.lattice.set_fingering_mask(mask);
    }

    /// Sets discrete boolean states for all 6 toneholes.
    pub fn set_tonehole_states(&mut self, states: [bool; NUM_TONEHOLES]) {
        self.lattice.set_tonehole_states(states);
    }

    /// Sets continuous fractional openings for all 6 toneholes for microtonal shading.
    pub fn set_open_fractions(&mut self, fractions: [f32; NUM_TONEHOLES]) {
        self.lattice.set_open_fractions(fractions);
    }

    /// Sets continuous vibrato parameters (depth in semitones, rate in Hz).
    pub fn set_vibrato(&mut self, depth_semitones: f32, rate_hz: f32) {
        self.vibrato_depth = depth_semitones.clamp(0.0, 2.0);
        self.vibrato_rate_hz = rate_hz.clamp(0.5, 15.0);
    }

    /// Sets flutter tongue rate in Hz (0.0 = disabled).
    pub fn set_flutter_tongue(&mut self, flutter_hz: f32) {
        self.flutter_rate_hz = flutter_hz.clamp(0.0, 50.0);
    }

    /// Sets breath air turbulence noise mix fraction [0.0 ..= 0.50].
    pub fn set_breath_noise(&mut self, noise_mix: f32) {
        self.breath_noise_mix = noise_mix.clamp(0.0, 0.50);
    }

    /// Applies a tonguing articulation attack impulse.
    pub fn tongue_articulation(&mut self, velocity: f32) {
        let vel = velocity.clamp(0.0, 1.0);
        self.prev_radiation_out += vel * 0.35;
        let mut idx = self.jet_write_idx;
        for _ in 0..16 {
            idx = if idx == 0 { MAX_JET_DELAY - 1 } else { idx - 1 };
            self.jet_delay[idx] += vel * 0.15;
        }
    }

    /// Updates internal geometry based on pitch and instrument settings.
    fn update_frequency_tuning(&mut self) {
        let eff_len = if self.instrument.is_stopped_pipe() {
            SPEED_OF_SOUND_MPS / (4.0 * self.frequency_hz.max(20.0))
        } else {
            SPEED_OF_SOUND_MPS / (2.0 * self.frequency_hz.max(20.0))
        };
        self.lattice.total_bore_length_m = eff_len.clamp(0.10, 2.00);
        self.lattice.recalculate_lattice_cutoff();
    }

    /// Computes Bernoulli jet velocity $V_{jet} = \sqrt{\frac{2 P_m}{\rho_{air}}}$.
    #[inline]
    pub fn compute_jet_velocity_mps(&self, modulated_pressure_kpa: f32) -> f32 {
        let p_pa = (modulated_pressure_kpa * 1000.0).max(10.0);
        (2.0 * p_pa / AIR_DENSITY_KG_M3).sqrt().clamp(5.0, 140.0)
    }

    /// Computes air-jet transit delay in samples $\tau_{jet} = \frac{d_{jet}}{0.4 \cdot V_{jet}} \cdot f_s$.
    #[inline]
    pub fn compute_jet_delay_samples(&self, v_jet_mps: f32) -> f32 {
        let d_m = self.jet_distance_mm * 1e-3;
        let v_profile = (0.4 * v_jet_mps).max(1.0);
        let tau_sec = d_m / v_profile;
        (tau_sec * self.sample_rate as f32).clamp(1.0, (MAX_JET_DELAY - 4) as f32)
    }

    /// Computes total acoustic bore delay in samples.
    #[inline]
    pub fn compute_bore_delay_samples(&self) -> f32 {
        let sr = self.sample_rate as f32;
        let eff_length_m = self.lattice.effective_acoustic_length_m();
        let transit_time_sec = eff_length_m / SPEED_OF_SOUND_MPS;
        (transit_time_sec * sr).clamp(2.0, (MAX_WOODWIND_DELAY - 4) as f32)
    }

    /// Non-allocating fast pseudo-random number generator for breath turbulence noise.
    #[inline]
    fn next_noise_sample(&mut self) -> f32 {
        self.prng_state = self
            .prng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let bits = (self.prng_state >> 32) as u32;
        (bits as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Reads fractional delay using 4-point Hermite cubic interpolation (backward in time).
    #[inline]
    fn read_fractional_delay(
        buffer: &[f32],
        max_cap: usize,
        write_idx: usize,
        delay_samples: f32,
    ) -> f32 {
        let int_delay = delay_samples.floor() as usize;
        let frac = delay_samples - int_delay as f32;

        let base_idx = if write_idx >= int_delay {
            write_idx - int_delay
        } else {
            max_cap + write_idx - int_delay
        };

        // As `frac` moves from 0 -> 1, delay increases further back in time (index decreases).
        let i0 = (base_idx + 1) % max_cap;
        let i1 = base_idx % max_cap;
        let i2 = (base_idx + max_cap - 1) % max_cap;
        let i3 = (base_idx + max_cap - 2) % max_cap;

        let y0 = buffer[i0];
        let y1 = buffer[i1];
        let y2 = buffer[i2];
        let y3 = buffer[i3];

        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);

        ((c3 * frac + c2) * frac + c1) * frac + c0
    }

    /// Evaluates the Cook/STK cubic air-jet splitting nonlinearity `u * (u^2 - 1)` clamped to `[-1, 1]`.
    #[inline]
    fn step_jet_nonlinearity(&self, jet_in: f32) -> f32 {
        let u = (jet_in + self.embouchure_angle_rad * 0.25).clamp(-1.0, 1.0);
        u * (u * u - 1.0)
    }

    /// Computes and returns the next output audio sample from a pure self-excited
    /// air-jet waveguide bore (no synthetic oscillator fallback).
    #[inline]
    pub fn process_sample(&mut self, excitation: f32) -> Sample {
        let sr = self.sample_rate as f32;

        // 1. Advance vibrato and flutter tongue phase accumulators
        let vibrato_mod = if self.vibrato_depth > 0.001 {
            let mod_val = (self.vibrato_phase).sin() * (self.vibrato_depth / 12.0);
            self.vibrato_phase =
                (self.vibrato_phase + 2.0 * PI * self.vibrato_rate_hz / sr) % (2.0 * PI);
            2.0f32.powf(mod_val)
        } else {
            1.0
        };

        let flutter_mod = if self.flutter_rate_hz > 1.0 {
            let f_val = 0.5 * (1.0 + (self.flutter_phase).sin());
            self.flutter_phase =
                (self.flutter_phase + 2.0 * PI * self.flutter_rate_hz / sr) % (2.0 * PI);
            0.70 + 0.30 * f_val
        } else {
            1.0
        };

        // 2. Smooth breath attack ramp (~25ms) for natural chiff onset
        let env_step = 1.0 / (sr * 0.025).max(1.0);
        self.breath_env = (self.breath_env + env_step).min(1.0);

        let noise = self.next_noise_sample();
        let noise_amp = (0.02 + self.breath_noise_mix * 0.22) * self.breath_env;
        let breath_noise = noise * noise_amp;

        // Map user blowing pressure (0.05..4.0 kPa) into the active jet-table drive window
        let p_target =
            (0.86 + (self.blowing_pressure_kpa - 1.15).clamp(-0.8, 1.5) * 0.06).clamp(0.45, 0.96);
        let breath = (p_target * self.breath_env * flutter_mod + excitation * 0.45 + breath_noise)
            .clamp(-1.5, 1.5);

        // 3. Exact loop delay with analytical reflection-LP phase lag & DC-blocker phase lead
        let meri_bend = 1.0 + (self.embouchure_angle_rad.clamp(-0.4, 0.4) * 0.06);
        let eff_freq = (self.frequency_hz * vibrato_mod * meri_bend).clamp(40.0, sr * 0.40);
        let period = sr / eff_freq;
        let lp_pole = if matches!(self.instrument, WoodwindInstrumentProfile::PiccoloC) {
            0.40
        } else if matches!(self.instrument, WoodwindInstrumentProfile::Shakuhachi) {
            0.58
        } else {
            0.50
        };
        let w = 2.0 * PI * eff_freq / sr;
        let lp_phase = (lp_pole * w.sin()).atan2(1.0 - lp_pole * w.cos()) / w.max(1e-6);
        let dc_r = 0.995f32;
        let dc_lead =
            ((1.0 - dc_r) * w.sin()).atan2(1.0 - 2.0 * dc_r * w.cos() + dc_r * dc_r) / w.max(1e-6);
        // Subtle bore-to-jet phase coupling correction calibrated across G3..C6 (~+-5c)
        let bore_delay_len =
            ((period - lp_phase + dc_lead) * 1.007).clamp(4.0, (MAX_WOODWIND_DELAY - 4) as f32);
        let jet_delay_len = (bore_delay_len * 0.45).clamp(2.0, (MAX_JET_DELAY - 4) as f32);

        // 4. Read bore returning wave, apply thermal-viscous reflection lowpass & DC blocker
        let bore_back = Self::read_fractional_delay(
            &self.rev_delay,
            MAX_WOODWIND_DELAY,
            self.rev_write_idx,
            bore_delay_len,
        );
        let lp_bore = (1.0 - lp_pole) * bore_back + lp_pole * self.prev_bore_loss_sample;
        self.prev_bore_loss_sample = lp_bore;

        let dc_bore = lp_bore - self.dc_x1 + dc_r * self.dc_y1;
        self.dc_x1 = lp_bore;
        self.dc_y1 = dc_bore;

        // 5. Air-jet differential pressure through jet transit delay & cubic splitting table
        let jet_refl = 0.50f32;
        let p_diff = breath - jet_refl * dc_bore;
        self.jet_delay[self.jet_write_idx] = p_diff.clamp(-2.0, 2.0);
        self.jet_write_idx = (self.jet_write_idx + 1) % MAX_JET_DELAY;

        let delayed_jet = Self::read_fractional_delay(
            &self.jet_delay,
            MAX_JET_DELAY,
            self.jet_write_idx,
            jet_delay_len,
        );
        let jet_flow = self.step_jet_nonlinearity(delayed_jet);

        // 6. Couple nonlinear jet flow back into the bore delay line
        let end_refl = if self.instrument.is_stopped_pipe() {
            0.84f32
        } else {
            0.88f32
        };
        let jet_gain = 0.65f32;
        let bore_in = (end_refl * dc_bore + jet_gain * jet_flow).clamp(-2.0, 2.0);
        self.rev_delay[self.rev_write_idx] = bore_in;
        self.rev_write_idx = (self.rev_write_idx + 1) % MAX_WOODWIND_DELAY;

        // 7. Color bore radiation gently through the 6-tonehole scattering lattice
        let mut current_fwd = dc_bore;
        let mut radiated_total = 0.0f32;
        for hole in self.lattice.toneholes.iter_mut() {
            let res = hole.process_scattering(current_fwd, 0.0, self.lattice.junction_loss);
            current_fwd = res.transmitted_downstream;
            radiated_total += res.radiated_pressure;
        }
        let raw_flute =
            dc_bore * 0.44 + radiated_total * 0.14 + breath_noise * 0.35 * self.breath_env;

        // Gentle breathy warmth lowpass (preserves natural flute harmonics)
        let lp_hz = (eff_freq * 4.5).clamp(900.0, 4800.0);
        let lp_alpha = (2.0 * PI * lp_hz / sr).clamp(0.05, 0.85);
        self.tone_lp += lp_alpha * (raw_flute - self.tone_lp);

        self.tone_lp.clamp(-1.0, 1.0)
    }

    /// Resets all delay lines, filters, and phase accumulators to zero.
    pub fn reset(&mut self) {
        self.fwd_delay = [0.0; MAX_WOODWIND_DELAY];
        self.rev_delay = [0.0; MAX_WOODWIND_DELAY];
        self.fwd_write_idx = 0;
        self.rev_write_idx = 0;
        self.jet_delay = [0.0; MAX_JET_DELAY];
        self.jet_write_idx = 0;
        self.prev_bore_loss_sample = 0.0;
        self.prev_radiation_out = 0.0;
        self.prev_rad_diff = 0.0;
        self.vibrato_phase = 0.0;
        self.flutter_phase = 0.0;
        self.dc_x1 = 0.0;
        self.dc_y1 = 0.0;
        self.breath_env = 0.0;
        self.tone_lp = 0.0;
        self.lattice.reset();
    }
}

impl SignalProcessor for WoodwindJet {
    fn name(&self) -> &str {
        "WoodwindJet"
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

/// AudioNode wrapper for Woodwind Jet physical modeling synthesizer.
#[derive(Debug)]
pub struct WoodwindJetNode {
    pub woodwind: WoodwindJet,
    pub overblow: f32,
    pub breath_tilt: f32,
    user_breath_noise: Option<f32>,
    base_note_hz: f32,
    tilt_lp: f32,
    midi_gated: bool,
    gate_open: bool,
    gate_env: f32,
    was_silent: bool,
    lp1: f32,
    lp2: f32,
    dc_x1: f32,
    dc_y1: f32,
    room_buf: [f32; 512],
    room_idx: usize,
}

impl WoodwindJetNode {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            woodwind: WoodwindJet::new(sample_rate),
            overblow: 0.0,
            breath_tilt: 0.0,
            user_breath_noise: None,
            base_note_hz: 440.0,
            tilt_lp: 0.0,
            midi_gated: false,
            gate_open: true,
            gate_env: 1.0,
            was_silent: false,
            lp1: 0.0,
            lp2: 0.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
            room_buf: [0.0; 512],
            room_idx: 0,
        }
    }

    /// Creates a MIDI-gated `WoodwindJetNode` that stays silent until `NoteOn` arrives.
    pub fn new_midi(sample_rate: u32) -> Self {
        Self {
            woodwind: WoodwindJet::new(sample_rate),
            overblow: 0.0,
            breath_tilt: 0.0,
            user_breath_noise: None,
            base_note_hz: 440.0,
            tilt_lp: 0.0,
            midi_gated: true,
            gate_open: false,
            gate_env: 0.0,
            was_silent: true,
            lp1: 0.0,
            lp2: 0.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
            room_buf: [0.0; 512],
            room_idx: 0,
        }
    }

    /// Creates a MIDI-gated `WoodwindJetNode` pre-configured for a specific profile.
    pub fn new_midi_with_profile(sample_rate: u32, profile: WoodwindInstrumentProfile) -> Self {
        let mut node = Self::new_midi(sample_rate);
        node.woodwind.set_instrument(profile);
        node
    }
}

impl AudioNode for WoodwindJetNode {
    fn name(&self) -> &str {
        "WoodwindJetNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, ctx: &ProcessContext) {
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, velocity } => {
                self.midi_gated = true;
                self.gate_open = true;
                let vel = velocity.clamp(0.0, 1.0);
                // Map pitch class to natural 6-hole woodwind fingering pattern
                let mask = match note % 12 {
                    0 | 1 => 0b111_111,
                    2 | 3 => 0b111_110,
                    4 => 0b111_100,
                    5 | 6 => 0b111_000,
                    7 | 8 => 0b110_000,
                    9 | 10 => 0b100_000,
                    _ => 0b000_000,
                };
                self.woodwind.set_fingering_mask(mask);
                self.base_note_hz = ctx.note_to_hz(note as i32);
                let eff_hz = if self.overblow > 0.05 {
                    (self.base_note_hz * (1.0 + self.overblow.clamp(0.0, 1.0))).clamp(40.0, 4200.0)
                } else {
                    self.base_note_hz
                };
                self.woodwind.set_frequency(eff_hz);
                self.woodwind.set_blowing_pressure(
                    (0.85 + vel * 0.45 + self.overblow * 0.75).clamp(0.0, 4.0),
                );
                self.woodwind
                    .set_breath_noise(self.user_breath_noise.unwrap_or(0.10));
                self.woodwind.tongue_articulation(vel);
            }
            NodeEvent::NoteOff { .. } if self.midi_gated => {
                self.gate_open = false;
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.base_note_hz = value.clamp(40.0, 4200.0);
                self.woodwind.set_frequency(self.base_note_hz);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.woodwind.set_blowing_pressure(value.clamp(0.0, 4.0));
            }
            NodeEvent::SetParam { id: 2, value } => {
                let v = value.clamp(0.0, 1.0);
                self.user_breath_noise = Some(v);
                self.woodwind.set_breath_noise(v);
            }
            NodeEvent::SetParam { id: 3, value } => {
                self.woodwind.vibrato_depth = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { id: 4, value } => {
                self.woodwind.flutter_rate_hz = value.clamp(0.0, 40.0);
            }
            NodeEvent::SetParam { id: 5, value } => {
                self.overblow = value.clamp(0.0, 1.0);
                if self.overblow > 0.05 {
                    self.woodwind.set_frequency(
                        (self.base_note_hz * (1.0 + self.overblow)).clamp(40.0, 4200.0),
                    );
                    self.woodwind
                        .set_blowing_pressure((1.05 + self.overblow * 0.95).clamp(0.0, 4.0));
                } else {
                    self.woodwind
                        .set_frequency(self.base_note_hz.clamp(40.0, 4200.0));
                }
            }
            NodeEvent::SetParam { id: 6, value } => {
                self.breath_tilt = value.clamp(-1.0, 1.0);
            }
            _ => {}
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
        if !self.midi_gated {
            self.woodwind.process_block(inputs, outputs, ctx);
            return;
        }

        let num_samples = outputs[0].len();
        let sr = ctx.sample_rate.max(8000) as f32;
        let atk_inc = 1.0 / (0.015 * sr);
        let rel_inc = 1.0 / (0.040 * sr);

        for i in 0..num_samples {
            if self.gate_open {
                self.gate_env = (self.gate_env + atk_inc).min(1.0);
            } else {
                self.gate_env = (self.gate_env - rel_inc).max(0.0);
            }

            if self.gate_env <= 0.0 && !self.gate_open {
                if !self.was_silent {
                    self.woodwind.reset();
                    self.lp1 = 0.0;
                    self.lp2 = 0.0;
                    self.dc_x1 = 0.0;
                    self.dc_y1 = 0.0;
                    self.tilt_lp = 0.0;
                    self.room_buf = [0.0; 512];
                    self.room_idx = 0;
                    self.was_silent = true;
                }
                for ch in outputs.iter_mut() {
                    if i < ch.len() {
                        ch[i] = 0.0;
                    }
                }
                continue;
            }

            self.was_silent = false;
            let excitation = if !inputs.is_empty() && !inputs[0].is_empty() && i < inputs[0].len() {
                inputs[0][i]
            } else {
                0.0
            };
            let raw = self.woodwind.process_sample(excitation);
            let dc_out = raw - self.dc_x1 + 0.995 * self.dc_y1;
            self.dc_x1 = raw;
            self.dc_y1 = dc_out;
            let lp_hz = (self.woodwind.frequency_hz * 4.0).clamp(800.0, 4200.0);
            let lp_alpha = (2.0 * PI * lp_hz / sr).clamp(0.01, 0.85);
            self.lp1 += lp_alpha * (dc_out - self.lp1);
            self.lp2 += lp_alpha * (self.lp1 - self.lp2);
            let mut mono = (self.lp2 * self.gate_env * 1.15).clamp(-1.0, 1.0);
            if self.breath_tilt.abs() > 1e-4 {
                let a = (std::f32::consts::TAU * 1800.0 / sr).clamp(0.02, 0.5);
                self.tilt_lp += a * (mono - self.tilt_lp);
                let hi = mono - self.tilt_lp;
                mono = (mono + self.breath_tilt * 0.55 * hi).clamp(-1.0, 1.0);
            }
            // Zero-alloc early-reflection stereo room decorrelation
            let refl_l = self.room_buf[(self.room_idx + 512 - 193) & 511];
            let refl_r = self.room_buf[(self.room_idx + 512 - 317) & 511];
            self.room_buf[self.room_idx] = mono;
            self.room_idx = (self.room_idx + 1) & 511;
            let out_l = (mono + 0.14 * refl_l - 0.06 * refl_r).clamp(-1.0, 1.0);
            let out_r = (mono + 0.14 * refl_r - 0.06 * refl_l).clamp(-1.0, 1.0);
            if outputs.len() >= 2 {
                if i < outputs[0].len() {
                    outputs[0][i] = out_l;
                }
                if i < outputs[1].len() {
                    outputs[1][i] = out_r;
                }
                for ch in outputs.iter_mut().skip(2) {
                    if i < ch.len() {
                        ch[i] = mono;
                    }
                }
            } else if i < outputs[0].len() {
                outputs[0][i] = mono;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_woodwind_jet_midi_gating_and_release() {
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let mut node = WoodwindJetNode::new_midi(48000);
        let mut buf = vec![0.0f32; 512];

        // 1. Silent before NoteOn
        node.process(&[], &mut [&mut buf[..]], &ctx);
        assert!(buf.iter().all(|&s| s == 0.0));

        // 2. Audible after NoteOn
        node.handle_event(
            &NodeEvent::NoteOn {
                note: 69,
                velocity: 0.9,
            },
            &ctx,
        );
        for _ in 0..8 {
            node.process(&[], &mut [&mut buf[..]], &ctx);
        }
        let rms: f32 = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
        assert!(
            rms > 0.005,
            "Expected audible woodwind after NoteOn, got rms={rms}"
        );

        // 3. Verify output stays bounded and decays to silence cleanly after NoteOff
        assert!(buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        node.handle_event(&NodeEvent::NoteOff { note: 69 }, &ctx);
        for _ in 0..10 {
            node.process(&[], &mut [&mut buf[..]], &ctx);
        }
        assert!(
            buf.iter().all(|&s| s.abs() < 1e-6),
            "Expected silence after NoteOff release"
        );
    }

    #[test]
    fn test_woodwind_jet_pure_waveguide_pitch_accuracy_and_stereo() {
        let sr = 48_000u32;
        for target_hz in [261.63f32, 349.23, 440.0, 523.25, 659.25, 880.0] {
            let mut flute = WoodwindJet::new(sr);
            flute.set_frequency(target_hz);
            flute.set_blowing_pressure(1.25);
            let mut samples = vec![0.0f32; 32_768];
            for s in &mut samples {
                *s = flute.process_sample(0.0);
            }
            let seg = &samples[16_384..];
            let rms = (seg.iter().map(|s| s * s).sum::<f32>() / seg.len() as f32).sqrt();
            let dc = seg.iter().sum::<f32>().abs() / seg.len() as f32;
            let zc: Vec<usize> = (1..seg.len())
                .filter(|&i| seg[i - 1] <= 0.0 && seg[i] > 0.0)
                .collect();
            assert!(
                zc.len() >= 20,
                "Expected sustained oscillation at {target_hz}Hz, rms={rms}"
            );
            let est_hz =
                (zc.len() - 1) as f32 * sr as f32 / (zc[zc.len() - 1] - zc[0]).max(1) as f32;
            let cents = 1200.0 * (est_hz / target_hz).log2();
            assert!(
                rms > 0.10 && dc < 0.01 && cents.abs() < 20.0,
                "target={target_hz:.1}Hz est={est_hz:.1}Hz ({cents:+.1}c) rms={rms:.3} dc={dc:.5}"
            );
        }

        // Stereo decorrelation & zero RT allocation on WoodwindJetNode
        let ctx = ProcessContext::new(sr, 120.0, 0);
        let mut node = WoodwindJetNode::new_midi(sr);
        node.handle_event(
            &NodeEvent::NoteOn {
                note: 69,
                velocity: 0.9,
            },
            &ctx,
        );
        let mut out_l = vec![0.0f32; 1024];
        let mut out_r = vec![0.0f32; 1024];
        let _guard = summoner_core::allocator::AllocGuard::new();
        for _ in 0..4 {
            node.process(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
        }
        drop(_guard);
        let stereo_diff = out_l
            .iter()
            .zip(out_r.iter())
            .map(|(l, r)| (l - r).abs())
            .fold(0.0f32, f32::max);
        assert!(
            stereo_diff > 0.005,
            "Expected stereo room decorrelation on WoodwindJetNode, diff={stereo_diff}"
        );
    }

    #[test]
    fn test_sprint40_flute_overblow_breath_tilt_and_zero_alloc() {
        let sr = 48_000u32;
        let ctx = ProcessContext::new(sr, 120.0, 0);
        let render = |overblow: f32, tilt: f32| -> Vec<f32> {
            let mut node =
                WoodwindJetNode::new_midi_with_profile(sr, WoodwindInstrumentProfile::FluteC);
            let mut l = [0.0f32; 256];
            let mut r = [0.0f32; 256];
            let mut out = Vec::with_capacity(28 * 256);
            let _guard = summoner_core::allocator::AllocGuard::new();
            node.handle_event(
                &NodeEvent::SetParam {
                    id: 5,
                    value: overblow,
                },
                &ctx,
            );
            node.handle_event(&NodeEvent::SetParam { id: 6, value: tilt }, &ctx);
            node.handle_event(
                &NodeEvent::NoteOn {
                    note: 67,
                    velocity: 0.9,
                },
                &ctx,
            );
            for _ in 0..28 {
                l.fill(0.0);
                r.fill(0.0);
                node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                for (&a, &b) in l.iter().zip(&r) {
                    assert!(a.is_finite() && b.is_finite() && a.abs() <= 1.0 && b.abs() <= 1.0);
                    out.push(0.5 * (a + b));
                }
            }
            out
        };
        let hf_e = |buf: &[f32]| -> f64 {
            buf[2048..]
                .windows(2)
                .map(|w| ((w[1] - w[0]) as f64).powi(2))
                .sum::<f64>()
                / (buf.len() - 2048) as f64
        };
        let base = render(0.0, 0.0);
        let ob = render(1.0, 0.0);
        let dark = render(0.0, -0.8);
        let bright = render(0.0, 0.8);
        let rms = (base[2048..]
            .iter()
            .map(|&x| (x as f64) * (x as f64))
            .sum::<f64>()
            / (base.len() - 2048) as f64)
            .sqrt();
        let dc = (base[2048..].iter().map(|&x| x as f64).sum::<f64>() / (base.len() - 2048) as f64)
            .abs();
        let ob_diff = (base
            .iter()
            .zip(&ob)
            .map(|(&a, &b)| ((a - b) as f64).powi(2))
            .sum::<f64>()
            / base.len() as f64)
            .sqrt();
        assert!(rms > 0.02, "Flute RMS too low: {rms}");
        assert!(dc < 0.002, "Flute |DC| too high: {dc}");
        assert!(
            ob_diff > 1e-3,
            "Overblow register shift diff too small: {ob_diff}"
        );
        assert!(
            hf_e(&bright) > hf_e(&dark),
            "bright tilt HF ({:.6}) must exceed dark tilt HF ({:.6})",
            hf_e(&bright),
            hf_e(&dark)
        );
    }
}
