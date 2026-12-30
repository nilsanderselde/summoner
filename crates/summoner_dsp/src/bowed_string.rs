// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Physical Modeling Bowed String Non-Linear Digital Waveguide Synthesizer (Milestone 16).
//!
//! Provides a physical acoustic bowed string synthesizer based on a dual-delay digital waveguide
//! string model with non-linear stick-slip friction interaction (hyperbolic friction curve,
//! normal bow force, bow velocity, rosin adhesion, string damping filter) coupled to a
//! 5-mode acoustic instrument body resonator.
//!
//! Enforces zero heap allocations in audio processing loops under `AllocGuard`.

use crate::friction_model::{FrictionModel, RosinType};
use crate::traits::SignalProcessor;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, ProcessContext};

/// Maximum delay buffer capacity in samples (~20 Hz fundamental at 192 kHz).
pub const MAX_BOWED_DELAY: usize = 8192;

/// Acoustic bowed string instrument preset profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BowedInstrument {
    /// Concert Violin with bright overtone projection and rapid Helmholtz attack.
    #[default]
    Violin,
    /// Concert Viola with warm, rich alto acoustic body resonances.
    Viola,
    /// Concert Cello with deep harmonic resonance and expressive dynamic range.
    Cello,
    /// Orchestral Double Bass with massive low-end acoustic mass and high string tension.
    DoubleBass,
}

impl BowedInstrument {
    /// Returns default fundamental frequency in Hz (A string / open fundamental).
    pub fn default_fundamental_hz(&self) -> f32 {
        match self {
            Self::Violin => 440.0,    // A4
            Self::Viola => 220.0,     // A3
            Self::Cello => 110.0,     // A2
            Self::DoubleBass => 55.0, // A1
        }
    }

    /// Returns default rosin type best suited for this instrument.
    pub fn default_rosin(&self) -> RosinType {
        match self {
            Self::Violin => RosinType::LightViolin,
            Self::Viola => RosinType::MediumCello,
            Self::Cello => RosinType::MediumCello,
            Self::DoubleBass => RosinType::DarkDoubleBass,
        }
    }

    /// Returns 10 literature-calibrated corpus mode specs `(freq_hz, q, gain)`
    /// (A0, CBR, B1-, B1+, C3, C4, mid-plate, Bridge Hill 1 & 2, upper spruce air).
    pub fn body_modal_specs(&self) -> [(f32, f32, f32); 10] {
        match self {
            Self::Violin => [
                (275.0, 14.0, 1.00),
                (405.0, 18.0, 0.55),
                (460.0, 16.0, 1.15),
                (545.0, 16.0, 1.25),
                (710.0, 14.0, 0.65),
                (980.0, 12.0, 0.70),
                (1450.0, 10.0, 0.60),
                (2350.0, 7.5, 1.10),
                (2850.0, 8.0, 0.95),
                (3900.0, 6.5, 0.55),
            ],
            Self::Viola => [
                (225.0, 13.0, 1.05),
                (330.0, 17.0, 0.55),
                (370.0, 15.0, 1.15),
                (445.0, 15.0, 1.25),
                (590.0, 13.0, 0.65),
                (820.0, 11.5, 0.70),
                (1180.0, 9.5, 0.60),
                (1850.0, 7.5, 1.05),
                (2250.0, 8.0, 0.90),
                (3100.0, 6.5, 0.50),
            ],
            Self::Cello => [
                (98.0, 12.0, 1.10),
                (145.0, 16.0, 0.55),
                (175.0, 15.0, 1.20),
                (215.0, 15.0, 1.25),
                (310.0, 13.0, 0.65),
                (440.0, 11.0, 0.70),
                (680.0, 9.5, 0.60),
                (1120.0, 7.5, 1.05),
                (1450.0, 8.0, 0.85),
                (2150.0, 6.5, 0.50),
            ],
            Self::DoubleBass => [
                (58.0, 11.0, 1.15),
                (86.0, 15.0, 0.55),
                (104.0, 14.0, 1.20),
                (136.0, 14.0, 1.25),
                (195.0, 12.0, 0.65),
                (275.0, 10.5, 0.68),
                (420.0, 9.0, 0.58),
                (720.0, 7.0, 0.95),
                (960.0, 7.5, 0.80),
                (1450.0, 6.0, 0.45),
            ],
        }
    }

    /// Returns 5 body resonance modal frequencies $(A_0, B_1^-, B_1^+, C_3, \text{BridgeHill})$ in Hz.
    pub fn body_modal_frequencies(&self) -> (f32, f32, f32, f32, f32) {
        match self {
            Self::Violin => (280.0, 460.0, 550.0, 1100.0, 2500.0),
            Self::Viola => (230.0, 360.0, 440.0, 900.0, 2000.0),
            Self::Cello => (100.0, 170.0, 220.0, 450.0, 1200.0),
            Self::DoubleBass => (60.0, 100.0, 140.0, 280.0, 800.0),
        }
    }
}

/// A second-order resonant bandpass biquad section for acoustic body modeling.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BodyResonatorMode {
    pub freq_hz: f32,
    pub q: f32,
    pub gain: f32,
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Default for BodyResonatorMode {
    fn default() -> Self {
        Self::new(440.0, 10.0, 1.0, 48000)
    }
}

impl BodyResonatorMode {
    pub fn new(freq_hz: f32, q: f32, gain: f32, sample_rate: u32) -> Self {
        let mut mode = Self {
            freq_hz,
            q: q.max(0.5),
            gain,
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        };
        mode.recalculate(sample_rate);
        mode
    }

    pub fn recalculate(&mut self, sample_rate: u32) {
        let sr = (sample_rate.max(8000)) as f32;
        let w0 = 2.0 * PI * (self.freq_hz.clamp(20.0, sr * 0.45)) / sr;
        let alpha = (w0.sin()) / (2.0 * self.q.max(0.1));
        let cos_w0 = w0.cos();

        let a0 = 1.0 + alpha;
        self.b0 = (alpha * self.gain) / a0;
        self.b1 = 0.0;
        self.b2 = (-alpha * self.gain) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    #[inline]
    pub fn step(&mut self, input: f32) -> f32 {
        let out = self.b0 * input + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = input;
        self.y2 = self.y1;
        self.y1 = if out.is_finite() { out } else { 0.0 };
        self.y1
    }

    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.y1 = 0.0;
        self.y2 = 0.0;
    }
}

fn default_bowed_buffer() -> [f32; MAX_BOWED_DELAY] {
    [0.0; MAX_BOWED_DELAY]
}

/// Physical Modeling Bowed String Synthesizer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BowedString {
    /// Instrument acoustic profile.
    pub instrument: BowedInstrument,
    /// Target fundamental frequency in Hz.
    pub frequency_hz: f32,
    /// Transverse bow velocity (m/s) [0.0 ..= 2.0].
    pub bow_velocity: f32,
    /// Clamping normal bow force ($F_N$ in Newtons) [0.0 ..= 5.0].
    pub bow_force: f32,
    /// Bridge proximity ratio $\beta = x_{bow} / L$ [0.02 ..= 0.50].
    pub bow_position: f32,
    /// String damping loss coefficient [0.0 ..= 1.0].
    pub string_damping: f32,
    /// Acoustic instrument body resonator mix [0.0 ..= 1.0].
    pub body_mix: f32,
    /// Vibrato depth in semitones [0.0 ..= 2.0].
    pub vibrato_depth: f32,
    /// Vibrato rate in Hz [0.5 ..= 15.0].
    pub vibrato_rate: f32,
    /// Sample rate.
    pub sample_rate: u32,
    /// Non-linear stick-slip friction solver.
    pub friction_model: FrictionModel,
    /// 10-mode literature-calibrated acoustic body resonator bank.
    pub body_modes: [BodyResonatorMode; 10],

    #[serde(skip, default = "default_bowed_buffer")]
    nut_delay: [f32; MAX_BOWED_DELAY],
    #[serde(skip, default = "default_bowed_buffer")]
    bridge_delay: [f32; MAX_BOWED_DELAY],
    #[serde(skip)]
    nut_write_idx: usize,
    #[serde(skip)]
    bridge_write_idx: usize,
    #[serde(skip)]
    bridge_damping_state: f32,
    #[serde(skip)]
    nut_damping_state: f32,
    #[serde(skip)]
    vibrato_phase: f32,
    #[serde(skip)]
    output_lp_state: f32,
    #[serde(skip)]
    dc_x1: f32,
    #[serde(skip)]
    dc_y1: f32,
    #[serde(skip)]
    rosin_rng: u32,
    #[serde(skip)]
    rosin_lp: f32,
}

impl Default for BowedString {
    fn default() -> Self {
        Self::new(48000)
    }
}

impl BowedString {
    /// Creates a new Bowed String synthesizer initialized to Violin profile at 440 Hz.
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        let instrument = BowedInstrument::Violin;
        let specs = instrument.body_modal_specs();
        let body_modes = std::array::from_fn(|i| {
            let (f, q, g) = specs[i];
            BodyResonatorMode::new(f, q, g, sr)
        });

        let mut bowed = Self {
            instrument,
            frequency_hz: instrument.default_fundamental_hz(),
            bow_velocity: 0.35,
            bow_force: 1.20,
            bow_position: 0.12, // Normale bowing position
            string_damping: 0.15,
            body_mix: 0.65,
            vibrato_depth: 0.0,
            vibrato_rate: 5.5,
            sample_rate: sr,
            friction_model: FrictionModel::new(sr),
            body_modes,
            nut_delay: [0.0; MAX_BOWED_DELAY],
            bridge_delay: [0.0; MAX_BOWED_DELAY],
            nut_write_idx: 0,
            bridge_write_idx: 0,
            bridge_damping_state: 0.0,
            nut_damping_state: 0.0,
            vibrato_phase: 0.0,
            output_lp_state: 0.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
            rosin_rng: 0x9E37_79B9,
            rosin_lp: 0.0,
        };
        bowed.friction_model.set_rosin(instrument.default_rosin());
        bowed
    }

    /// Sets the instrument preset profile and reconfigures body modes and rosin.
    pub fn set_instrument(&mut self, instrument: BowedInstrument) {
        self.instrument = instrument;
        self.frequency_hz = instrument.default_fundamental_hz();
        self.friction_model.set_rosin(instrument.default_rosin());

        let specs = instrument.body_modal_specs();
        for (i, &(f, q, g)) in specs.iter().enumerate() {
            self.body_modes[i] = BodyResonatorMode::new(f, q, g, self.sample_rate);
        }
    }

    /// Sets target fundamental pitch in Hz.
    pub fn set_frequency(&mut self, frequency_hz: f32) {
        self.frequency_hz = frequency_hz.clamp(20.0, self.sample_rate as f32 * 0.45);
    }

    /// Sets transverse bow velocity in m/s [0.0 ..= 2.0].
    pub fn set_bow_velocity(&mut self, velocity: f32) {
        self.bow_velocity = velocity.clamp(0.0, 2.0);
    }

    /// Sets normal clamping bow force in Newtons [0.0 ..= 5.0].
    pub fn set_bow_force(&mut self, force_n: f32) {
        self.bow_force = force_n.clamp(0.0, 5.0);
    }

    /// Sets bridge proximity ratio $\beta = x_{bow} / L$ [0.02 ..= 0.50].
    pub fn set_bow_position(&mut self, beta: f32) {
        self.bow_position = beta.clamp(0.02, 0.50);
    }

    /// Sets high frequency string damping factor [0.0 ..= 1.0].
    pub fn set_string_damping(&mut self, damping: f32) {
        self.string_damping = damping.clamp(0.0, 1.0);
    }

    /// Sets acoustic body resonator wet mix [0.0 ..= 1.0].
    pub fn set_body_mix(&mut self, mix: f32) {
        self.body_mix = mix.clamp(0.0, 1.0);
    }

    /// Sets vibrato depth in semitones and rate in Hz.
    pub fn set_vibrato(&mut self, depth_semitones: f32, rate_hz: f32) {
        self.vibrato_depth = depth_semitones.clamp(0.0, 2.0);
        self.vibrato_rate = rate_hz.clamp(0.5, 15.0);
    }

    /// Resets all internal delay buffers, friction states, and resonator filters.
    pub fn reset(&mut self) {
        self.nut_delay = [0.0; MAX_BOWED_DELAY];
        self.bridge_delay = [0.0; MAX_BOWED_DELAY];
        self.nut_write_idx = 0;
        self.bridge_write_idx = 0;
        self.bridge_damping_state = 0.0;
        self.nut_damping_state = 0.0;
        self.vibrato_phase = 0.0;
        self.output_lp_state = 0.0;
        self.dc_x1 = 0.0;
        self.dc_y1 = 0.0;
        self.rosin_rng = 0x9E37_79B9;
        self.rosin_lp = 0.0;
        self.friction_model.reset();
        for mode in &mut self.body_modes {
            mode.reset();
        }
    }

    /// Reads sample from delay buffer with 4-point Hermite cubic fractional interpolation.
    #[inline]
    fn read_fractional_delay(
        buffer: &[f32; MAX_BOWED_DELAY],
        write_idx: usize,
        delay_samples: f32,
    ) -> f32 {
        let int_delay = delay_samples.floor() as usize;
        let frac = delay_samples - int_delay as f32;

        let base_idx = if write_idx >= int_delay {
            write_idx - int_delay
        } else {
            MAX_BOWED_DELAY + write_idx - int_delay
        };

        let i0 = (base_idx + 1) % MAX_BOWED_DELAY;
        let i1 = base_idx;
        let i2 = if base_idx == 0 {
            MAX_BOWED_DELAY - 1
        } else {
            base_idx - 1
        };
        let i3 = if base_idx >= 2 {
            base_idx - 2
        } else {
            MAX_BOWED_DELAY + base_idx - 2
        };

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

    /// Computes effective total period and dual-delay lengths in fractional samples.
    #[inline]
    fn compute_delays(&mut self) -> (f32, f32) {
        let sr = self.sample_rate as f32;
        let dt = 1.0 / sr;

        // Delayed organic vibrato (fades in naturally with subtle rate drift like a human left hand)
        let vib_pitch_mult = if self.vibrato_depth > 0.0 {
            let drift = 1.0 + 0.04 * (self.vibrato_phase * 0.37 * 2.0 * PI).sin();
            let vib_lfo = (self.vibrato_phase * 2.0 * PI).sin();
            self.vibrato_phase = (self.vibrato_phase + self.vibrato_rate * drift * dt) % 100.0;
            2.0f32.powf((self.vibrato_depth * vib_lfo) / 12.0)
        } else {
            1.0
        };

        let f0_eff = (self.frequency_hz * vib_pitch_mult).clamp(20.0, sr * 0.45);
        let total_period = sr / f0_eff;

        let beta = self.bow_position.clamp(0.02, 0.50);
        // Compensate 1-pole nut (a=0.28 -> ~0.39) and bridge (a~0.48 -> ~0.92) LP phase delays
        let damp_coeff = (0.38 + 0.44 * self.string_damping).clamp(0.25, 0.88);
        let lp_delay_nut = 0.28 / (1.0 - 0.28);
        let lp_delay_bridge = damp_coeff / (1.0 - damp_coeff);
        let d_bridge =
            (total_period * beta - lp_delay_bridge).clamp(2.0, (MAX_BOWED_DELAY / 2 - 4) as f32);
        let d_nut = (total_period * (1.0 - beta) - lp_delay_nut)
            .clamp(2.0, (MAX_BOWED_DELAY / 2 - 4) as f32);

        (d_nut, d_bridge)
    }

    /// Computes and returns the next output audio sample.
    #[inline]
    pub fn process_sample(&mut self, excitation: f32) -> Sample {
        let (d_nut, d_bridge) = self.compute_delays();

        // 1. Read wave returning from nut section (reflected with phase inversion -1.0)
        let nut_wave_raw = Self::read_fractional_delay(&self.nut_delay, self.nut_write_idx, d_nut);
        let nut_loss = 0.998;
        let nut_wave_reflected = -nut_loss * nut_wave_raw;
        // Mild nut damping lowpass
        self.nut_damping_state = 0.72 * nut_wave_reflected + 0.28 * self.nut_damping_state;
        let v_in_nut = self.nut_damping_state;

        // 2. Read wave returning from bridge section (reflected with phase inversion -1.0 and bridge damping)
        let bridge_wave_raw =
            Self::read_fractional_delay(&self.bridge_delay, self.bridge_write_idx, d_bridge);
        let bridge_loss = 0.995;
        let bridge_wave_reflected = -bridge_loss * bridge_wave_raw;

        // String bridge termination loss filter (frequency dependent damping)
        let damp_coeff = (0.38 + 0.44 * self.string_damping).clamp(0.25, 0.88);
        self.bridge_damping_state =
            (1.0 - damp_coeff) * bridge_wave_reflected + damp_coeff * self.bridge_damping_state;
        let v_in_bridge = self.bridge_damping_state;

        // 3. Modulate bow velocity and force with external excitation / articulation
        let base_bow_vel = (self.bow_velocity + excitation * 0.20).clamp(0.0, 2.0);
        // Scale bow force gently down with velocity during onset to stay in Schelleng Helmholtz regime
        let vel_scale = (base_bow_vel / 0.35).clamp(0.15, 1.0);
        let eff_bow_force = (self.bow_force * 0.65 * vel_scale).clamp(0.0, 5.0);

        // Deterministic zero-alloc horsehair rosin stick-slip micro-roughness (~2.4 kHz LP)
        if self.rosin_rng == 0 {
            self.rosin_rng = 0x9E37_79B9;
        }
        self.rosin_rng ^= self.rosin_rng << 13;
        self.rosin_rng ^= self.rosin_rng >> 17;
        self.rosin_rng ^= self.rosin_rng << 5;
        let raw_rosin = (self.rosin_rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
        let sr = (self.sample_rate as f32).max(8000.0);
        let rosin_alpha = (2.0 * PI * 2400.0 / sr).clamp(0.02, 0.45);
        self.rosin_lp += rosin_alpha * (raw_rosin - self.rosin_lp);
        let rosin_tex = self.rosin_lp * 0.0045 * (base_bow_vel * eff_bow_force).min(1.5);
        let eff_bow_vel = (base_bow_vel + rosin_tex).clamp(0.0, 2.0);

        // 4. Solve non-linear stick-slip friction scattering junction
        let friction_res =
            self.friction_model
                .solve(v_in_nut, v_in_bridge, eff_bow_vel, eff_bow_force);

        // 5. Write scattered waves into delay lines
        self.nut_delay[self.nut_write_idx] = friction_res.out_nut;
        self.nut_write_idx = (self.nut_write_idx + 1) % MAX_BOWED_DELAY;

        self.bridge_delay[self.bridge_write_idx] = friction_res.out_bridge;
        self.bridge_write_idx = (self.bridge_write_idx + 1) % MAX_BOWED_DELAY;

        // 6. Bridge force transmitted into acoustic body: F_bridge = 2 * Z_0 * v_bridge
        let bridge_driving_force = 2.0 * self.friction_model.params.string_impedance * v_in_bridge;

        // 7. Process through 10-mode acoustic corpus resonator bank
        let mut body_output = 0.0f32;
        for mode in &mut self.body_modes {
            body_output += mode.step(bridge_driving_force);
        }

        // 8. Predominantly body-radiated tone preserving the Violin/Cello Bridge Hill (2-3 kHz)
        //    and bowing shimmer
        let smooth_bridge = v_in_bridge * 0.38;
        let mix = (self.body_mix * 0.88).clamp(0.0, 0.88);
        let blended = (1.0 - mix) * smooth_bridge + mix * body_output * 0.62;
        let lp_hz = match self.instrument {
            BowedInstrument::Violin => 6200.0,
            BowedInstrument::Viola => 4800.0,
            BowedInstrument::Cello => 3600.0,
            BowedInstrument::DoubleBass => 2200.0,
        };
        let lp_alpha = (2.0 * PI * lp_hz / (self.sample_rate as f32).max(8000.0)).clamp(0.05, 0.65);
        self.output_lp_state += lp_alpha * (blended - self.output_lp_state);
        let dc_out = self.output_lp_state - self.dc_x1 + 0.995 * self.dc_y1;
        self.dc_x1 = self.output_lp_state;
        self.dc_y1 = dc_out;

        dc_out.clamp(-1.0, 1.0)
    }
}

impl SignalProcessor for BowedString {
    fn name(&self) -> &str {
        "BowedString"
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

/// AudioNode wrapper for Bowed String physical synthesizer.
#[derive(Debug)]
pub struct BowedStringNode {
    pub bowed_string: BowedString,
    active_note: Option<u8>,
    gate: bool,
    target_bow_vel: f32,
    current_bow_vel: f32,
    amp_env: f32,
    out_dc_x1: f32,
    out_dc_y1: f32,
    stereo_buf: [f32; 512],
    stereo_pos: usize,
}

impl BowedStringNode {
    pub fn new(sample_rate: u32) -> Self {
        Self::new_with_instrument(sample_rate, BowedInstrument::Violin)
    }

    pub fn new_with_instrument(sample_rate: u32, instrument: BowedInstrument) -> Self {
        let mut bowed_string = BowedString::new(sample_rate);
        bowed_string.set_instrument(instrument);
        bowed_string.set_bow_velocity(0.0);
        Self {
            bowed_string,
            active_note: None,
            gate: false,
            target_bow_vel: 0.0,
            current_bow_vel: 0.0,
            amp_env: 0.0,
            out_dc_x1: 0.0,
            out_dc_y1: 0.0,
            stereo_buf: [0.0; 512],
            stereo_pos: 0,
        }
    }
}

impl AudioNode for BowedStringNode {
    fn name(&self) -> &str {
        "BowedStringNode"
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
                        self.target_bow_vel = 0.0;
                    }
                    return;
                }
                let freq = ctx.note_to_hz(note as i32);
                self.bowed_string.set_frequency(freq);
                self.target_bow_vel = (0.18 + vel * 0.42).clamp(0.0, 1.2);
                self.active_note = Some(note);
                self.gate = true;
            }
            NodeEvent::NoteOff { note } => {
                if self.active_note == Some(note) {
                    self.gate = false;
                    self.target_bow_vel = 0.0;
                }
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.bowed_string.set_bow_force(value);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.bowed_string.set_bow_position(value);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.bowed_string.vibrato_depth = value.clamp(0.0, 2.0);
            }
            NodeEvent::SetParam { id: 3, value } => {
                self.bowed_string.string_damping = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { id: 4, value } => {
                self.bowed_string.body_mix = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process(&mut self, input: &[&[Sample]], output: &mut [&mut [Sample]], ctx: &ProcessContext) {
        if output.is_empty() {
            return;
        }
        let frames = output[0].len();
        if !self.gate && self.amp_env < 1e-5 && self.current_bow_vel < 1e-5 {
            for ch in output.iter_mut() {
                ch.fill(0.0);
            }
            return;
        }

        let sr = ctx.sample_rate.max(8000) as f32;
        if self.bowed_string.sample_rate != ctx.sample_rate.max(8000) {
            self.bowed_string.sample_rate = ctx.sample_rate.max(8000);
            for m in &mut self.bowed_string.body_modes {
                m.recalculate(self.bowed_string.sample_rate);
            }
            self.bowed_string.friction_model.sample_rate = self.bowed_string.sample_rate;
        }
        let atk_coeff = 1.0 - (-1.0 / (0.045 * sr)).exp();
        let bow_rel_coeff = 1.0 - (-1.0 / (0.055 * sr)).exp();
        // Let string & body resonate naturally after bow lift (slow gentle tail fade)
        let tail_coeff = 1.0 - (-1.0 / (0.280 * sr)).exp();

        let r_dc = (1.0 - 2.0 * PI * 18.0 / sr).clamp(0.990, 0.9995);
        let tap_l = ((0.0047 * sr) as usize).clamp(16, 511);
        let tap_r = ((0.0073 * sr) as usize).clamp(24, 511);
        for i in 0..frames {
            let b_coeff = if self.gate { atk_coeff } else { bow_rel_coeff };
            let e_coeff = if self.gate { atk_coeff } else { tail_coeff };
            self.current_bow_vel += (self.target_bow_vel - self.current_bow_vel) * b_coeff;
            let env_target = if self.gate { 1.0 } else { 0.0 };
            self.amp_env += (env_target - self.amp_env) * e_coeff;
            self.bowed_string.bow_velocity = self.current_bow_vel;

            let excitation = if !input.is_empty() && !input[0].is_empty() && i < input[0].len() {
                input[0][i]
            } else {
                0.0
            };
            let raw = self.bowed_string.process_sample(excitation) * self.amp_env;
            // Post-envelope DC blocker removes sub-18 Hz residual from asymmetric Helmholtz wave shaping
            let dc = raw - self.out_dc_x1 + r_dc * self.out_dc_y1;
            self.out_dc_x1 = raw;
            self.out_dc_y1 = if dc.is_finite() { dc } else { 0.0 };
            let mono = self.out_dc_y1;
            self.stereo_buf[self.stereo_pos] = mono;
            let ref_l = self.stereo_buf[(self.stereo_pos + 512 - tap_l) & 511];
            let ref_r = self.stereo_buf[(self.stereo_pos + 512 - tap_r) & 511];
            self.stereo_pos = (self.stereo_pos + 1) & 511;
            let out_l = (mono + 0.14 * (ref_l - ref_r)).clamp(-1.0, 1.0);
            let out_r = (mono + 0.14 * (ref_r - ref_l)).clamp(-1.0, 1.0);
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

    #[test]
    fn test_bowed_string_helmholtz_oscillation() {
        let mut synth = BowedString::new(48000);
        synth.set_instrument(BowedInstrument::Violin);
        synth.set_frequency(440.0);
        synth.set_bow_velocity(0.40);
        synth.set_bow_force(1.50);
        synth.set_bow_position(0.12);

        let mut max_amp = 0.0f32;
        for _ in 0..4800 {
            let s = synth.process_sample(0.0);
            assert!(s.is_finite());
            assert!((-1.0..=1.0).contains(&s));
            max_amp = max_amp.max(s.abs());
        }
        assert!(
            max_amp > 0.05,
            "Bowed string should produce non-zero Helmholtz oscillation"
        );
    }

    #[test]
    fn test_bowed_string_zero_allocation_in_audio_loop() {
        let mut synth = BowedString::new(48000);
        let mut buf = [0.0f32; 512];
        let mut out_slices = [&mut buf[..]];
        let in_buf = [0.0f32; 512];
        let in_slices = [&in_buf[..]];
        let ctx = ProcessContext::new(48000, 120.0, 0);

        let _guard = AllocGuard::new();
        for _ in 0..10 {
            synth.process_block(&in_slices, &mut out_slices, &ctx);
        }
    }

    #[test]
    fn test_bowed_string_node_event_gating_and_release() {
        use summoner_core::node::NodeEvent;
        let mut node = BowedStringNode::new(48000);
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let mut out_l = [0.0f32; 256];
        let mut out_r = [0.0f32; 256];

        // Silent before NoteOn
        node.process(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
        assert!(
            out_l.iter().all(|&s| s.abs() < 1e-6),
            "BowedStringNode must be silent before NoteOn"
        );

        // Audible on NoteOn & clean release on NoteOff under AllocGuard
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
            for _ in 0..40 {
                node.process(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
                for &s in &out_l {
                    assert!(s.is_finite());
                    max_amp = max_amp.max(s.abs());
                }
            }
            assert!(max_amp > 0.01, "BowedStringNode should sound on NoteOn");

            node.handle_event(&NodeEvent::NoteOff { note: 69 }, &ctx);
            for _ in 0..160 {
                node.process(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
            }
            let tail_max = out_l.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
            assert!(
                tail_max < 1e-3,
                "BowedStringNode must release cleanly after NoteOff, got {tail_max}"
            );
        }
    }

    #[test]
    fn test_bowed_string_low_dc_and_smooth_output() {
        let mut synth = BowedString::new(48000);
        synth.set_frequency(293.66);
        synth.set_bow_velocity(0.45);
        synth.set_bow_force(1.4);

        let mut sum = 0.0f64;
        let n = 4800;
        for _ in 0..n {
            let s = synth.process_sample(0.0);
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
            sum += s as f64;
        }
        let mean = (sum / n as f64).abs();
        assert!(mean < 0.01, "BowedString DC offset too high: {mean}");
    }

    #[test]
    fn test_bowed_string_10_mode_corpus_and_four_instruments_zero_alloc() {
        use summoner_core::node::NodeEvent;
        let sr = 48000;
        let ctx = ProcessContext::new(sr, 120.0, 0);
        let mut centroids = Vec::new();
        for (inst, note) in [
            (BowedInstrument::Violin, 69),
            (BowedInstrument::Viola, 57),
            (BowedInstrument::Cello, 45),
            (BowedInstrument::DoubleBass, 33),
        ] {
            let mut node = BowedStringNode::new_with_instrument(sr, inst);
            assert_eq!(node.bowed_string.body_modes.len(), 10);
            let mut l = [0.0f32; 256];
            let mut r = [0.0f32; 256];
            let mut sum_sq = 0.0f64;
            let mut diff_sum = 0.0f64;
            let mut abs_sum = 0.0f64;
            let mut prev = 0.0f32;
            let rms = {
                let _guard = AllocGuard::new();
                node.handle_event(
                    &NodeEvent::NoteOn {
                        note,
                        velocity: 0.85,
                    },
                    &ctx,
                );
                for _ in 0..32 {
                    node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                    for &s in &l {
                        assert!(s.is_finite());
                        sum_sq += (s as f64) * (s as f64);
                        diff_sum += (s - prev).abs() as f64;
                        abs_sum += s.abs() as f64;
                        prev = s;
                    }
                }
                (sum_sq / (32.0 * 256.0)).sqrt()
            };
            assert!(rms > 0.005, "{inst:?} too quiet: rms={rms}");
            centroids.push(diff_sum / abs_sum.max(1e-9));
        }
        assert!(
            centroids[0] > centroids[3],
            "Violin should be brighter than DoubleBass: violin={}, bass={}",
            centroids[0],
            centroids[3]
        );
    }
}
