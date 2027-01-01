// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Grand piano acoustic preset profiles, dispersion allpass, and string waveguide.

use crate::soundboard_bridge::SoundboardProfile;
use serde::{Deserialize, Serialize};

/// Maximum delay buffer capacity in samples (~20 Hz fundamental at 192 kHz).
pub const MAX_PIANO_DELAY: usize = 16384;

/// Maximum polyphonic voices allocated in the zero-heap voice pool.
pub const MAX_PIANO_VOICES: usize = 32;

/// Total number of standard keys on a concert grand piano (A0=21 .. C8=108).
pub const TOTAL_PIANO_KEYS: usize = 88;

/// Minimum MIDI note number on standard 88-key piano (A0 = 21, 27.5 Hz).
pub const MIN_PIANO_NOTE: u8 = 21;

/// Maximum MIDI note number on standard 88-key piano (C8 = 108, 4186.01 Hz).
pub const MAX_PIANO_NOTE: u8 = 108;

pub(super) fn default_piano_delay_buffer() -> Box<[f32; MAX_PIANO_DELAY]> {
    Box::new([0.0; MAX_PIANO_DELAY])
}

pub(super) fn default_sostenuto_keys() -> [bool; TOTAL_PIANO_KEYS] {
    [false; TOTAL_PIANO_KEYS]
}

/// Concert grand piano acoustic preset profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GrandPianoProfile {
    /// 9-foot Steinway D Concert Grand (expansive dynamic range, balanced prompt/aftersound).
    #[default]
    SteinwayD9Foot,
    /// 9.5-foot Bösendorfer Imperial 290 (deep sub-bass resonance, dark warm sustain).
    BösendorferImperial,
    /// 9-foot Yamaha CFX (bright, crisp prompt attack, crystalline treble radiation).
    YamahaCFX,
    /// Intimate Warm Studio Grand (felted damping, close mic dispersion, mellow body).
    IntimateStudio,
    /// Impressionist Una Corda (delicate ethereal shimmer, soft pedal character).
    ImpressionistUnaCorda,
    /// Prepared Avant-Garde (muted string junctions, metallic boundary reflections).
    PreparedAvantGarde,
}

impl GrandPianoProfile {
    pub fn from_param(v: f32) -> Self {
        match v.round() as i32 {
            1 => Self::BösendorferImperial,
            2 => Self::YamahaCFX,
            3 => Self::IntimateStudio,
            4 => Self::ImpressionistUnaCorda,
            5 => Self::PreparedAvantGarde,
            _ => Self::SteinwayD9Foot,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::SteinwayD9Foot => "Steinway D-274 Concert Grand (9ft)",
            Self::BösendorferImperial => "Bösendorfer Imperial 290 (9.5ft)",
            Self::YamahaCFX => "Yamaha CFX Concert Grand (9ft)",
            Self::IntimateStudio => "Intimate Warm Studio Grand",
            Self::ImpressionistUnaCorda => "Impressionist Una Corda Grand",
            Self::PreparedAvantGarde => "Prepared Avant-Garde Grand",
        }
    }

    pub fn to_soundboard_profile(&self) -> SoundboardProfile {
        match self {
            Self::SteinwayD9Foot => SoundboardProfile::SteinwayD9Foot,
            Self::BösendorferImperial => SoundboardProfile::BösendorferImperial,
            Self::YamahaCFX => SoundboardProfile::YamahaCFX,
            Self::IntimateStudio => SoundboardProfile::IntimateStudio,
            Self::ImpressionistUnaCorda => SoundboardProfile::ImpressionistUnaCorda,
            Self::PreparedAvantGarde => SoundboardProfile::PreparedAvantGarde,
        }
    }

    /// Returns nominal $(T_{60\text{prompt}}, T_{60\text{after}}, \text{detune\_cents}, B_{\text{dispersion}}, \text{hammer\_hardness})$.
    pub fn nominal_physics(&self) -> (f32, f32, f32, f32, f32) {
        match self {
            Self::SteinwayD9Foot => (2.2, 14.0, 0.75, 0.00018, 0.65),
            Self::BösendorferImperial => (2.8, 18.0, 0.60, 0.00012, 0.50),
            Self::YamahaCFX => (1.8, 11.0, 0.90, 0.00025, 0.80),
            Self::IntimateStudio => (1.5, 9.0, 0.50, 0.00010, 0.35),
            Self::ImpressionistUnaCorda => (3.2, 20.0, 1.10, 0.00015, 0.30),
            Self::PreparedAvantGarde => (0.6, 3.5, 2.50, 0.00060, 0.90),
        }
    }

    /// 4 literature-calibrated duplex-scale shimmer modes `(freq_hz, q, gain)`.
    pub fn duplex_specs(&self) -> [(f32, f32, f32); 4] {
        match self {
            Self::SteinwayD9Foot => [
                (2180.0, 65.0, 0.28),
                (3110.0, 75.0, 0.24),
                (4186.0, 85.0, 0.20),
                (5420.0, 90.0, 0.14),
            ],
            Self::YamahaCFX => [
                (2180.0, 65.0, 0.34),
                (3110.0, 75.0, 0.30),
                (4186.0, 85.0, 0.26),
                (5420.0, 90.0, 0.20),
            ],
            Self::BösendorferImperial => [
                (1880.0, 62.0, 0.24),
                (2680.0, 70.0, 0.20),
                (3620.0, 80.0, 0.16),
                (4680.0, 85.0, 0.10),
            ],
            Self::IntimateStudio => [
                (2180.0, 60.0, 0.16),
                (3110.0, 70.0, 0.14),
                (4186.0, 80.0, 0.10),
                (5420.0, 85.0, 0.08),
            ],
            Self::ImpressionistUnaCorda => [
                (2350.0, 72.0, 0.26),
                (3320.0, 80.0, 0.24),
                (4440.0, 88.0, 0.20),
                (5600.0, 92.0, 0.15),
            ],
            Self::PreparedAvantGarde => [
                (1940.0, 78.0, 0.36),
                (2970.0, 85.0, 0.32),
                (4310.0, 90.0, 0.28),
                (5890.0, 96.0, 0.22),
            ],
        }
    }
}

/// A first-order allpass filter section for stiff-string inharmonic dispersion.
///
/// $H_{\text{disp}}(z) = \frac{-a + z^{-1}}{1 - a z^{-1}}$
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PianoDispersionAllpass {
    pub coefficient: f32,
    x_prev: f32,
    y_prev: f32,
}

impl Default for PianoDispersionAllpass {
    fn default() -> Self {
        Self {
            coefficient: 0.0,
            x_prev: 0.0,
            y_prev: 0.0,
        }
    }
}

impl PianoDispersionAllpass {
    pub fn new(coefficient: f32) -> Self {
        Self {
            coefficient: coefficient.clamp(-0.99, 0.99),
            x_prev: 0.0,
            y_prev: 0.0,
        }
    }

    #[inline(always)]
    pub fn step(&mut self, input: f32) -> f32 {
        let a = self.coefficient;
        let y = -a * input + self.x_prev + a * self.y_prev;
        self.x_prev = input;
        self.y_prev = y;
        y
    }

    pub fn reset(&mut self) {
        self.x_prev = 0.0;
        self.y_prev = 0.0;
    }
}

/// A single digital waveguide string with inharmonic dispersion, fractional delay, and loss filtering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PianoStringWaveguide {
    #[serde(skip, default = "default_piano_delay_buffer")]
    pub delay_buffer: Box<[f32; MAX_PIANO_DELAY]>,
    pub write_idx: usize,
    pub dispersion: PianoDispersionAllpass,
    #[serde(skip)]
    pub extra_disp_x: [f32; 3],
    #[serde(skip)]
    pub extra_disp_y: [f32; 3],
    #[serde(skip, default = "default_disp_stages")]
    pub num_disp_stages: u8,
    pub loss_filter_state: f32,
    pub loop_gain: f32,
    pub loss_cutoff_coeff: f32,
    pub is_active: bool,
    #[serde(skip)]
    pub prev_excitation: f32,
    #[serde(skip)]
    pub dc_x1: f32,
    #[serde(skip)]
    pub dc_y1: f32,
}

fn default_disp_stages() -> u8 {
    1
}

impl Default for PianoStringWaveguide {
    fn default() -> Self {
        Self {
            delay_buffer: default_piano_delay_buffer(),
            write_idx: 0,
            dispersion: PianoDispersionAllpass::default(),
            extra_disp_x: [0.0; 3],
            extra_disp_y: [0.0; 3],
            num_disp_stages: 1,
            loss_filter_state: 0.0,
            loop_gain: 0.995,
            loss_cutoff_coeff: 0.08,
            is_active: false,
            prev_excitation: 0.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
        }
    }
}

impl PianoStringWaveguide {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.delay_buffer.fill(0.0);
        self.write_idx = 0;
        self.dispersion.reset();
        self.extra_disp_x = [0.0; 3];
        self.extra_disp_y = [0.0; 3];
        self.loss_filter_state = 0.0;
        self.is_active = false;
        self.prev_excitation = 0.0;
        self.dc_x1 = 0.0;
        self.dc_y1 = 0.0;
    }

    /// Read fractional delay from circular buffer with 4-point Hermite cubic interpolation.
    #[inline(always)]
    pub fn read_delay(&self, delay_samples: f32) -> f32 {
        const MASK: usize = MAX_PIANO_DELAY - 1;
        let d = delay_samples.clamp(2.0, (MAX_PIANO_DELAY - 5) as f32);
        let floor_d = d.floor();
        let int_d = floor_d as usize;
        let frac = d - floor_d;

        let idx1 = (self.write_idx + MAX_PIANO_DELAY - int_d) & MASK;
        let idx0 = (idx1 + 1) & MASK;
        let idx2 = (idx1 + MAX_PIANO_DELAY - 1) & MASK;
        let idx3 = (idx2 + MAX_PIANO_DELAY - 1) & MASK;

        let y0 = self.delay_buffer[idx0];
        let y1 = self.delay_buffer[idx1];
        let y2 = self.delay_buffer[idx2];
        let y3 = self.delay_buffer[idx3];

        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * frac + c2) * frac + c1) * frac + y1
    }

    /// Step the waveguide: read delayed traveling wave, pass through multi-stage positive-B
    /// dispersion allpasses, bridge reflection and loss filtering, and write back into buffer.
    #[inline(always)]
    pub fn step(
        &mut self,
        delay_samples: f32,
        incoming_excitation: f32,
        damper_damping: f32,
    ) -> f32 {
        // Read traveling wave from delay buffer
        let delayed_wave = self.read_delay(delay_samples);

        // Multi-stage first-order dispersion allpass cascade (a > 0 stretches partials sharp!)
        let mut dispersed = self.dispersion.step(delayed_wave);
        let a = self.dispersion.coefficient;
        let extra_stages = (self.num_disp_stages.saturating_sub(1) as usize).min(3);
        for st in 0..extra_stages {
            let x_in = dispersed;
            let y_out = -a * x_in + self.extra_disp_x[st] + a * self.extra_disp_y[st];
            self.extra_disp_x[st] = x_in;
            self.extra_disp_y[st] = if y_out.is_finite() { y_out } else { 0.0 };
            dispersed = self.extra_disp_y[st];
        }

        // Reflection at termination: full round-trip period has two -1 inversions => +1 net sign
        let eff_gain = self.loop_gain * (1.0 - damper_damping).max(0.01);
        let reflected = dispersed * eff_gain;

        // One-pole lowpass loss filter (felt half-pedaling progressively damps highs first)
        let alpha = (self.loss_cutoff_coeff + damper_damping * 0.55).clamp(0.01, 0.62);
        self.loss_filter_state = (1.0 - alpha) * reflected + alpha * self.loss_filter_state;

        // Warm Hunt-Crossley hammer pulse with light velocity-edge bite; inner loop stays
        // strictly passive (< 1.0 gain at all frequencies including Nyquist).
        let exc_ac = incoming_excitation - self.prev_excitation;
        self.prev_excitation = incoming_excitation;
        let total_in =
            (self.loss_filter_state + incoming_excitation * 0.92 + exc_ac * 0.16).clamp(-4.0, 4.0);
        self.delay_buffer[self.write_idx] = total_in;
        self.write_idx = (self.write_idx + 1) & (MAX_PIANO_DELAY - 1);

        self.loss_filter_state
    }
}
