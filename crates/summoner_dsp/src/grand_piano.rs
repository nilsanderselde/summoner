// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Physical Modeling 88-Key Concert Grand Piano Synthesis Engine (Milestone 26).
//!
//! Provides a high-precision physical acoustic grand piano synthesizer featuring:
//! - 3-string unison coupling per note (trichords, bichords, monochords) with prompt & aftersound dual-decay dynamics
//! - Non-linear felt hammer contact law ($F \propto \delta^p$) with strike velocity scaling and Una Corda soft-pedal shift
//! - Stiff string dispersion allpass cascades ($B \approx 0.0001..0.0004$) for authentic inharmonic overtone stretching
//! - Bi-directional multi-port bridge impedance coupling to anisotropic spruce soundboard 2D modal matrix
//! - Continuous Sustain / Half-Pedaling, Sostenuto latch bitmask, and sympathetic damper release mechanics
//!
//! Enforces zero heap allocations in audio render loops under `AllocGuard`.

use crate::soundboard_bridge::{
    BridgeWaveCoupler, GrandPianoFeltHammer, SoundboardProfile, SpruceSoundboard,
    MAX_UNISONS_PER_NOTE,
};
use crate::traits::SignalProcessor;
use serde::{Deserialize, Serialize};
use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, ProcessContext};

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

fn default_piano_delay_buffer() -> Box<[f32; MAX_PIANO_DELAY]> {
    Box::new([0.0; MAX_PIANO_DELAY])
}

fn default_sostenuto_keys() -> [bool; TOTAL_PIANO_KEYS] {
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

    #[inline]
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
    #[inline]
    pub fn read_delay(&self, delay_samples: f32) -> f32 {
        let d = delay_samples.clamp(2.0, (MAX_PIANO_DELAY - 5) as f32);
        let int_d = d.floor() as usize;
        let frac = d - d.floor();

        let idx1 = (self.write_idx + MAX_PIANO_DELAY - int_d) % MAX_PIANO_DELAY;
        let idx0 = (idx1 + 1) % MAX_PIANO_DELAY;
        let idx2 = (idx1 + MAX_PIANO_DELAY - 1) % MAX_PIANO_DELAY;
        let idx3 = (idx2 + MAX_PIANO_DELAY - 1) % MAX_PIANO_DELAY;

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
    #[inline]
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
        self.write_idx = (self.write_idx + 1) % MAX_PIANO_DELAY;

        self.loss_filter_state
    }
}

/// A polyphonic voice modeling a single grand piano note with 1, 2, or 3 coupled string unisons.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrandPianoVoice {
    pub note_number: u8,
    pub frequency_hz: f32,
    pub velocity: f32,
    pub num_unisons: usize,
    pub strings: [PianoStringWaveguide; MAX_UNISONS_PER_NOTE],
    pub detune_cents: [f32; MAX_UNISONS_PER_NOTE],
    pub hammer: GrandPianoFeltHammer,
    pub is_key_down: bool,
    pub is_sostenuto_held: bool,
    pub damper_position: f32, // 0.0 = fully damped, 1.0 = damper lifted
    pub prompt_t60: f32,
    pub aftersound_t60: f32,
    pub inharmonicity_b: f32,
    pub age_samples: u64,
    pub is_active: bool,
    pub sample_rate: u32,
    #[serde(skip, default = "default_hammer_hist")]
    hammer_hist: [f32; 96],
    #[serde(skip)]
    hammer_hist_idx: usize,
    #[serde(skip)]
    phantom_dc_x: f32,
    #[serde(skip)]
    phantom_dc_y: f32,
    #[serde(skip)]
    phantom_lp: f32,
}

fn default_hammer_hist() -> [f32; 96] {
    [0.0; 96]
}

impl Default for GrandPianoVoice {
    fn default() -> Self {
        Self {
            note_number: 60,
            frequency_hz: 261.63,
            velocity: 0.0,
            num_unisons: 3,
            strings: [
                PianoStringWaveguide::new(),
                PianoStringWaveguide::new(),
                PianoStringWaveguide::new(),
            ],
            detune_cents: [-0.75, 0.0, 0.75],
            hammer: GrandPianoFeltHammer::default(),
            is_key_down: false,
            is_sostenuto_held: false,
            damper_position: 0.0,
            prompt_t60: 2.2,
            aftersound_t60: 14.0,
            inharmonicity_b: 0.00018,
            age_samples: 0,
            is_active: false,
            sample_rate: 48000,
            hammer_hist: [0.0; 96],
            hammer_hist_idx: 0,
            phantom_dc_x: 0.0,
            phantom_dc_y: 0.0,
            phantom_lp: 0.0,
        }
    }
}

impl GrandPianoVoice {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            ..Default::default()
        }
    }

    /// Configure voice parameters for a specific MIDI note and piano physics profile (12-TET A440).
    pub fn init_for_note(
        &mut self,
        note: u8,
        velocity: f32,
        profile: GrandPianoProfile,
        una_corda_shift: f32,
        global_inharmonicity_b: f32,
        global_unison_detune_cents: f32,
    ) {
        let stretch_cents = if note < 60 {
            -22.0 * ((60.0 - note as f32) / 39.0).powi(2)
        } else {
            36.0 * ((note as f32 - 60.0) / 48.0).powf(2.1)
        };
        let stretched_hz = 440.0 * 2.0_f32.powf((note as f32 - 69.0 + stretch_cents * 0.01) / 12.0);
        self.init_for_note_with_stretched_freq(
            note,
            velocity,
            stretched_hz,
            profile,
            una_corda_shift,
            global_inharmonicity_b,
            global_unison_detune_cents,
        );
    }

    /// Configure voice parameters with an explicit microtonal base frequency (Railsback stretch applied on top).
    #[allow(clippy::too_many_arguments)]
    pub fn init_for_note_with_freq(
        &mut self,
        note: u8,
        velocity: f32,
        base_hz: f32,
        profile: GrandPianoProfile,
        una_corda_shift: f32,
        global_inharmonicity_b: f32,
        global_unison_detune_cents: f32,
    ) {
        let stretch_cents = if note < 60 {
            -22.0 * ((60.0 - note as f32) / 39.0).powi(2)
        } else {
            36.0 * ((note as f32 - 60.0) / 48.0).powf(2.1)
        };
        self.init_for_note_with_stretched_freq(
            note,
            velocity,
            base_hz * 2.0_f32.powf(stretch_cents / 1200.0),
            profile,
            una_corda_shift,
            global_inharmonicity_b,
            global_unison_detune_cents,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn init_for_note_with_stretched_freq(
        &mut self,
        note: u8,
        velocity: f32,
        stretched_hz: f32,
        profile: GrandPianoProfile,
        una_corda_shift: f32,
        global_inharmonicity_b: f32,
        global_unison_detune_cents: f32,
    ) {
        self.note_number = note;
        self.velocity = velocity.clamp(0.0, 1.0);
        self.frequency_hz = stretched_hz;
        self.is_key_down = true;
        self.is_active = true;
        self.age_samples = 0;
        self.damper_position = 1.0; // Damper lifted while key is held down

        // Determine unison count based on piano register:
        // Bass notes (21..32): 1 single wound string (monochord)
        // Low-tenor notes (33..44): 2 wound strings (bichord)
        // Mid & Treble notes (45..108): 3 plain steel strings (trichord)
        self.num_unisons = if note <= 32 {
            1
        } else if note <= 44 {
            2
        } else {
            3
        };

        let (prompt_t60, after_t60, detune_cents, _, hammer_hardness) = profile.nominal_physics();
        self.prompt_t60 = prompt_t60;
        self.aftersound_t60 = after_t60;
        // Key-dependent Fletcher inharmonicity B(note) matching a 9ft Steinway Model D
        let key_b = (0.000_10 * 2.0_f32.powf((note as f32 - 50.0) / 10.5)
            + 0.000_14 * (-(note as f32 - 21.0) / 7.5).exp())
        .clamp(0.000_08, 0.015);
        self.inharmonicity_b =
            (key_b * (global_inharmonicity_b / 0.00018).clamp(0.4, 2.5)).clamp(0.000_06, 0.02);

        let detune = if global_unison_detune_cents > 0.0 {
            global_unison_detune_cents
        } else {
            detune_cents
        };

        match self.num_unisons {
            1 => {
                self.detune_cents = [0.0, 0.0, 0.0];
            }
            2 => {
                self.detune_cents = [-detune * 0.7, detune * 0.7, 0.0];
            }
            3 => {
                self.detune_cents = [-detune, 0.0, detune];
            }
            _ => {}
        }

        // Graded hammer mass: ~9 grams at A0 down to ~3 grams at C8
        let norm_pitch = ((note as f32 - 21.0) / (108.0 - 21.0)).clamp(0.0, 1.0);
        let hammer_mass = 0.009 * (1.0 - 0.65 * norm_pitch);
        // Scale stiffness strongly with pitch so treble hammer contact time drops to ~0.3-0.6 ms
        let hammer_stiffness =
            1.0e8 * 2.0_f32.powf(3.8 * norm_pitch) * (1.0 + 2.0 * hammer_hardness);
        let hammer_p = 2.2 + 0.6 * (1.0 - norm_pitch);
        let strike_beta = 0.125 - 0.04 * norm_pitch; // 1/8 in bass to 1/12 in treble

        self.hammer =
            GrandPianoFeltHammer::new(hammer_mass, hammer_stiffness, hammer_p, 0.35, strike_beta);
        self.hammer.una_corda_shift = una_corda_shift;

        // Strike velocity in m/s: 0.15 m/s (pianissimo) to 6.2 m/s (fortissimo)
        let strike_mps = 0.15 + self.velocity.powf(1.6) * 6.0;
        self.hammer.trigger_strike(strike_mps);
        self.hammer_hist.fill(0.0);
        self.hammer_hist_idx = 0;
        self.phantom_dc_x = 0.0;
        self.phantom_dc_y = 0.0;
        self.phantom_lp = 0.0;

        // Positive-sign Rauhala/Välimäki dispersion allpass (a > 0 => sharp inharmonic partials!)
        let stages: u8 = if note < 60 {
            4
        } else if note < 88 {
            2
        } else {
            1
        };
        let b = self.inharmonicity_b;
        let period = (self.sample_rate as f32) / self.frequency_hz.max(20.0);
        // Ensure total DC dispersion delay fits comfortably within one pitch period
        let per_stage_budget = ((period * 0.42) / stages as f32).max(1.02);
        let max_a = ((per_stage_budget - 1.0) / (per_stage_budget + 1.0)).clamp(0.0, 0.56);
        let desired_a = (0.04 + 2.2 * b.sqrt()).clamp(0.0, 0.56);
        let disp_coeff = desired_a.min(max_a);

        // Pitch-dependent T60 scaling (real bass rings ~12s, middle ~5s, treble ~1.2s)
        let pitch_t60_scale = (261.63 / self.frequency_hz.max(27.5))
            .powf(0.55)
            .clamp(0.22, 2.5);
        for i in 0..self.num_unisons {
            self.strings[i].reset();
            self.strings[i].dispersion = PianoDispersionAllpass::new(disp_coeff);
            self.strings[i].num_disp_stages = stages;

            // Weinreich two-stage decay: string 0 carries prompt-sound fast loss,
            // remaining unison strings sustain the longer singing aftersound!
            let base_t60 = if i == 0 && self.num_unisons >= 2 {
                self.prompt_t60 * 1.6
            } else {
                self.aftersound_t60
            };
            let eff_t60 = (base_t60 * pitch_t60_scale).max(0.35);
            let eff_f0 = self.frequency_hz * 2.0_f32.powf(self.detune_cents[i] / 1200.0);
            let period_sec = 1.0 / eff_f0.max(20.0);
            let atten_db_per_period = (60.0 / eff_t60) * period_sec;
            self.strings[i].loop_gain = 10.0_f32
                .powf(-atten_db_per_period / 20.0)
                .clamp(0.90, 0.99995);
            // Authentic Steinway felt/bridge HF damping: warm singing bass/mid, shimmering treble
            self.strings[i].loss_cutoff_coeff = (0.26 - 0.15 * norm_pitch).clamp(0.06, 0.30);
            self.strings[i].is_active = true;
        }
    }

    /// Process one sample for this voice and return the string force transmitted to the bridge.
    #[inline]
    pub fn process_sample(&mut self, sustain_pedal: f32) -> f32 {
        self.process_sample_coupled(sustain_pedal, 0.0)
    }

    /// Process one sample with sympathetic/bridge wave feedback coupling (Weinreich 1977).
    #[inline]
    pub fn process_sample_coupled(&mut self, sustain_pedal: f32, bridge_coupling: f32) -> f32 {
        if !self.is_active {
            return 0.0;
        }

        self.age_samples += 1;
        let sr = self.sample_rate as f32;

        // Top octaves above F6 (MIDI 89) have NO dampers on a real grand piano!
        let has_damper = self.note_number < 89;
        let target_lift = if !has_damper || self.is_key_down || self.is_sostenuto_held {
            1.0
        } else {
            sustain_pedal.clamp(0.0, 1.0)
        };
        // Smooth felt damper engagement (~22 ms) eliminates 1-sample release clicks
        let damper_slew = 1.0 / (0.022 * sr).max(1.0);
        if self.damper_position < target_lift {
            self.damper_position = (self.damper_position + damper_slew * 4.0).min(target_lift);
        } else if self.damper_position > target_lift {
            self.damper_position = (self.damper_position - damper_slew).max(target_lift);
        }

        // Convex continuous half-pedaling felt absorption curve
        let felt_contact = (1.0 - self.damper_position).clamp(0.0, 1.0);
        let damper_damping = felt_contact.powf(1.55) * 0.30;

        // Step hammer dynamics
        let mut avg_string_disp = 0.0;
        for s in self.strings.iter().take(self.num_unisons) {
            avg_string_disp += s.loss_filter_state;
        }
        avg_string_disp = (avg_string_disp / self.num_unisons as f32) * 0.0005;

        let hammer_force_n = self.hammer.step(avg_string_disp, self.sample_rate);
        let hammer_impulse = hammer_force_n * 0.002;

        // Feedforward strike-position comb (1 - z^-d_beta) on hammer impulse only — never feeds
        // circulating string wave back into the hammer differentiator.
        let period = sr / self.frequency_hz.max(20.0);
        let comb_beta = (period * self.hammer.strike_position_beta.clamp(0.06, 0.20))
            .round()
            .clamp(1.0, 95.0) as usize;
        let hist_read = (self.hammer_hist_idx + 96 - comb_beta) % 96;
        let comb_exc = hammer_impulse - 0.65 * self.hammer_hist[hist_read];
        self.hammer_hist[self.hammer_hist_idx] = hammer_impulse;
        self.hammer_hist_idx = (self.hammer_hist_idx + 1) % 96;

        // Process coupled unisons with bridge reflection coupling
        let mut total_bridge_force = 0.0;
        let mut total_energy = 0.0;

        for i in 0..self.num_unisons {
            let detune_ratio = 2.0_f32.powf(self.detune_cents[i] / 1200.0);
            let eff_f0 = (self.frequency_hz * detune_ratio).clamp(20.0, sr * 0.45);
            // Compensate 1-pole loss LP + exact DC phase delay of N cascaded dispersion allpasses
            let alpha = self.strings[i].loss_cutoff_coeff.clamp(0.01, 0.45);
            let lp_delay = alpha / (1.0 - alpha);
            let a_d = self.strings[i].dispersion.coefficient;
            let disp_delay = ((self.strings[i].num_disp_stages as f32)
                * ((1.0_f32 + a_d) / (1.0_f32 - a_d).max(0.08)))
            .clamp(0.0, 20.0);
            let delay_len =
                (sr / eff_f0 - lp_delay - disp_delay).clamp(2.0, (MAX_PIANO_DELAY - 5) as f32);

            // When Una Corda is engaged, string 0 receives reduced strike impulse (shifted hammer)
            let string_excitation = if i == 0 && self.hammer.una_corda_shift > 0.5 {
                comb_exc * (1.0 - self.hammer.una_corda_shift)
            } else {
                comb_exc
            };

            let string_out = self.strings[i].step(delay_len, string_excitation, damper_damping);
            // Gentle sympathetic bridge coupling injected directly into delay buffer (bypassing hammer differentiator!)
            if bridge_coupling.abs() > 1e-6 {
                let prev_idx = (self.strings[i].write_idx + MAX_PIANO_DELAY - 1) % MAX_PIANO_DELAY;
                self.strings[i].delay_buffer[prev_idx] =
                    (self.strings[i].delay_buffer[prev_idx] + bridge_coupling).clamp(-4.0, 4.0);
            }
            total_bridge_force += string_out;
            total_energy += string_out.abs();
        }

        // Bank & Sujbert (2005) longitudinal tension modulation phantom partials (2*f_k, f_k + f_m):
        // quadratic bridge coupling weighted toward bass/tenor strings and fortissimo strikes.
        let bass_weight = ((66.0 - self.note_number as f32) / 45.0).clamp(0.0, 1.0);
        if bass_weight > 0.0 {
            let vel_scale = self.velocity.clamp(0.0, 1.0).powf(1.5);
            let sq = (total_bridge_force * 0.5).clamp(-2.0, 2.0);
            let quad = sq * sq;
            let hp = quad - self.phantom_dc_x + 0.992 * self.phantom_dc_y;
            self.phantom_dc_x = quad;
            self.phantom_dc_y = if hp.is_finite() { hp } else { 0.0 };
            let lp_alpha = (2.0 * std::f32::consts::PI * 3200.0 / sr).clamp(0.05, 0.55);
            self.phantom_lp += lp_alpha * (self.phantom_dc_y - self.phantom_lp);
            total_bridge_force += self.phantom_lp * 0.14 * bass_weight * vel_scale;
        }

        // Voice deactivation check when energy decays below threshold and key is released
        if self.age_samples > (sr * 0.05) as u64
            && !self.is_key_down
            && self.damper_position < 0.05
            && total_energy < 1e-5
            && !self.hammer.in_contact
        {
            self.is_active = false;
        }

        total_bridge_force
    }

    pub fn note_off(&mut self) {
        self.is_key_down = false;
    }
}

/// 88-Key Physical Modeling Concert Grand Piano Synthesizer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConcertGrandPiano {
    pub profile: GrandPianoProfile,
    pub soundboard: SpruceSoundboard,
    pub bridge: BridgeWaveCoupler,
    pub voices: [GrandPianoVoice; MAX_PIANO_VOICES],
    pub sustain_pedal: f32,    // [0.0 ..= 1.0] continuous damper lift
    pub una_corda_pedal: f32,  // [0.0 ..= 1.0] soft pedal shift
    pub sostenuto_pedal: bool, // Sostenuto latch engaged
    #[serde(skip, default = "default_sostenuto_keys")]
    pub sostenuto_latch_keys: [bool; TOTAL_PIANO_KEYS],
    pub master_gain: f32,
    #[serde(default = "default_duplex_mix")]
    pub duplex_mix: f32,
    pub unison_detune_cents: f32,
    pub string_inharmonicity_b: f32,
    pub sample_rate: u32,
    // Fixed-size 8-channel Hadamard FDN spruce soundboard diffuse tail (zero alloc in process!)
    #[serde(skip, default = "default_piano_fdn_buf")]
    fdn_buf: Box<[[f32; 512]; 8]>,
    #[serde(skip)]
    fdn_idx: [usize; 8],
    #[serde(skip)]
    fdn_lp: [f32; 8],
    #[serde(skip, default = "default_duplex_modes")]
    duplex_modes: [crate::bowed_string::BodyResonatorMode; 4],
    #[serde(skip)]
    last_bridge_fb: f32,
    #[serde(skip)]
    knock_env: f32,
    #[serde(skip)]
    knock_lp: f32,
    #[serde(skip)]
    thud_env: f32,
    #[serde(skip)]
    pedal_noise_env: f32,
    #[serde(skip)]
    pedal_lp: f32,
    #[serde(skip, default = "default_piano_prng")]
    prng_state: u32,
    #[serde(skip)]
    dc_x1_l: f32,
    #[serde(skip)]
    dc_y1_l: f32,
    #[serde(skip)]
    dc_x1_r: f32,
    #[serde(skip)]
    dc_y1_r: f32,
}

fn default_duplex_mix() -> f32 {
    0.35
}

fn default_duplex_modes() -> [crate::bowed_string::BodyResonatorMode; 4] {
    let specs = GrandPianoProfile::SteinwayD9Foot.duplex_specs();
    std::array::from_fn(|i| {
        let (f, q, g) = specs[i];
        crate::bowed_string::BodyResonatorMode::new(f, q, g, 48000)
    })
}

fn default_piano_fdn_buf() -> Box<[[f32; 512]; 8]> {
    Box::new([[0.0f32; 512]; 8])
}

fn default_piano_prng() -> u32 {
    0xA5A5_1337
}

impl ConcertGrandPiano {
    pub fn new(sample_rate: u32) -> Self {
        let profile = GrandPianoProfile::SteinwayD9Foot;
        let sb_profile = profile.to_soundboard_profile();
        let soundboard = SpruceSoundboard::new(sample_rate, sb_profile);
        let (_decay_scale, zb, bleed, b, _) = (1.0, 420.0, 0.35, 0.00018, 0.65);
        let bridge = BridgeWaveCoupler::new(zb, bleed);

        let voices = [
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
            GrandPianoVoice::new(sample_rate),
        ];

        let duplex_specs = profile.duplex_specs();
        let duplex_modes = std::array::from_fn(|i| {
            let (f, q, g) = duplex_specs[i];
            crate::bowed_string::BodyResonatorMode::new(f, q, g, sample_rate)
        });

        Self {
            profile,
            soundboard,
            bridge,
            voices,
            sustain_pedal: 0.0,
            una_corda_pedal: 0.0,
            sostenuto_pedal: false,
            sostenuto_latch_keys: [false; TOTAL_PIANO_KEYS],
            master_gain: 1.0,
            duplex_mix: default_duplex_mix(),
            unison_detune_cents: 0.75,
            string_inharmonicity_b: b,
            sample_rate,
            fdn_buf: default_piano_fdn_buf(),
            fdn_idx: [0; 8],
            fdn_lp: [0.0; 8],
            duplex_modes,
            last_bridge_fb: 0.0,
            knock_env: 0.0,
            knock_lp: 0.0,
            thud_env: 0.0,
            pedal_noise_env: 0.0,
            pedal_lp: 0.0,
            prng_state: default_piano_prng(),
            dc_x1_l: 0.0,
            dc_y1_l: 0.0,
            dc_x1_r: 0.0,
            dc_y1_r: 0.0,
        }
    }

    pub fn set_profile(&mut self, profile: GrandPianoProfile) {
        self.profile = profile;
        let sb_profile = profile.to_soundboard_profile();
        self.soundboard.set_profile(sb_profile);
        let (_, zb, bleed, _) = sb_profile.nominal_physics();
        let (_, _, detune_cents, b, _) = profile.nominal_physics();
        self.bridge.bridge_impedance = zb;
        self.bridge.sympathetic_bleed = bleed;
        self.unison_detune_cents = detune_cents;
        self.string_inharmonicity_b = b;
        let duplex_specs = profile.duplex_specs();
        for (i, &(f, q, g)) in duplex_specs.iter().enumerate() {
            self.duplex_modes[i] =
                crate::bowed_string::BodyResonatorMode::new(f, q, g, self.sample_rate);
        }
    }

    /// Set duplex-scale sympathetic shimmer wet mix $[0.0 ..= 1.0]$.
    pub fn set_duplex_mix(&mut self, mix: f32) {
        self.duplex_mix = mix.clamp(0.0, 1.0);
    }

    /// Set continuous sustain / half-pedaling position $[0.0 ..= 1.0]$.
    pub fn set_sustain_pedal(&mut self, pos: f32) {
        let clamped = pos.clamp(0.0, 1.0);
        if (clamped - self.sustain_pedal).abs() > 0.18 {
            self.pedal_noise_env = (self.pedal_noise_env + 0.20).min(0.35);
        }
        self.sustain_pedal = clamped;
    }

    /// Set continuous Una Corda soft pedal shift $[0.0 ..= 1.0]$.
    pub fn set_una_corda_pedal(&mut self, shift: f32) {
        self.una_corda_pedal = shift.clamp(0.0, 1.0);
        for voice in &mut self.voices {
            if voice.is_active {
                voice.hammer.una_corda_shift = self.una_corda_pedal;
            }
        }
    }

    /// Set Sostenuto pedal engagement latch.
    pub fn set_sostenuto_pedal(&mut self, engaged: bool) {
        if engaged && !self.sostenuto_pedal {
            // Latch only currently active held keys
            for voice in &mut self.voices {
                if voice.is_active && voice.is_key_down {
                    let key_idx = (voice.note_number.saturating_sub(MIN_PIANO_NOTE) as usize)
                        .min(TOTAL_PIANO_KEYS - 1);
                    self.sostenuto_latch_keys[key_idx] = true;
                    voice.is_sostenuto_held = true;
                }
            }
        } else if !engaged && self.sostenuto_pedal {
            // Release sostenuto latch
            self.sostenuto_latch_keys.fill(false);
            for voice in &mut self.voices {
                voice.is_sostenuto_held = false;
            }
        }
        self.sostenuto_pedal = engaged;
    }

    /// Trigger piano note on (MIDI note 21..108, velocity 0.0..1.0).
    pub fn note_on(&mut self, note: u8, velocity: f32) {
        self.note_on_inner(note, velocity, None);
    }

    pub fn note_on_with_freq(&mut self, note: u8, velocity: f32, base_hz: f32) {
        self.note_on_inner(note, velocity, Some(base_hz));
    }

    fn note_on_inner(&mut self, note: u8, velocity: f32, base_hz: Option<f32>) {
        let clamped_note = note.clamp(MIN_PIANO_NOTE, MAX_PIANO_NOTE);
        let vel = velocity.clamp(0.0, 1.0);
        if vel <= 0.001 {
            self.note_off(clamped_note);
            return;
        }

        // Find inactive voice, or oldest voice to steal
        let mut selected_idx = 0;
        let mut max_age = 0;

        for (i, voice) in self.voices.iter().enumerate() {
            if !voice.is_active {
                selected_idx = i;
                break;
            }
            if voice.age_samples > max_age {
                max_age = voice.age_samples;
                selected_idx = i;
            }
        }

        let voice = &mut self.voices[selected_idx];
        if let Some(hz) = base_hz {
            voice.init_for_note_with_freq(
                clamped_note,
                vel,
                hz,
                self.profile,
                self.una_corda_pedal,
                self.string_inharmonicity_b,
                self.unison_detune_cents,
            );
        } else {
            voice.init_for_note(
                clamped_note,
                vel,
                self.profile,
                self.una_corda_pedal,
                self.string_inharmonicity_b,
                self.unison_detune_cents,
            );
        }

        // Check if note is latched by sostenuto
        let key_idx =
            (clamped_note.saturating_sub(MIN_PIANO_NOTE) as usize).min(TOTAL_PIANO_KEYS - 1);
        if self.sostenuto_pedal && self.sostenuto_latch_keys[key_idx] {
            voice.is_sostenuto_held = true;
        }
        // Subtle velocity-scaled wooden hammer-shank / keybed knock transient
        self.knock_env = (self.knock_env + vel.powf(1.5) * 0.42).min(0.65);
    }

    /// Trigger piano note off for MIDI note.
    pub fn note_off(&mut self, note: u8) {
        for voice in &mut self.voices {
            if voice.is_active && voice.note_number == note {
                voice.note_off();
                if note < 89 && self.sustain_pedal < 0.25 {
                    self.thud_env = (self.thud_env + 0.14).min(0.35);
                }
            }
        }
    }

    /// Process one stereo audio sample `(Left, Right)`.
    #[inline]
    pub fn process_sample(&mut self) -> (Sample, Sample) {
        // Low-level sympathetic string coupling normalized safely so polyphonic chords never self-oscillate
        let active_prev = self.voices.iter().filter(|v| v.is_active).count().max(1) as f32;
        let sympathetic_fb =
            (self.last_bridge_fb / active_prev) * (0.0015 + 0.004 * self.sustain_pedal);
        let mut total_bridge_force = 0.0;
        let mut stereo_l = 0.0f32;
        let mut stereo_r = 0.0f32;
        let mut active_count = 0;

        for voice in &mut self.voices {
            if voice.is_active {
                let f = voice.process_sample_coupled(self.sustain_pedal, sympathetic_fb);
                total_bridge_force += f;
                // Natural concert-grand perspective: bass left, treble right
                let pan = ((voice.note_number as f32 - 60.0) / 48.0).clamp(-0.72, 0.72);
                stereo_l += f * ((1.0 - pan) * 0.5).sqrt();
                stereo_r += f * ((1.0 + pan) * 0.5).sqrt();
                active_count += 1;
            }
        }

        // PRNG for subtle hammer-knock / damper-thud mechanical realism
        let mut x = self.prng_state;
        if x == 0 {
            x = default_piano_prng();
        }
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.prng_state = x;
        let noise = ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0;

        let mut mech = 0.0f32;
        if self.knock_env > 1e-4 {
            self.knock_lp = 0.80 * self.knock_lp + 0.20 * noise;
            mech += self.knock_lp * self.knock_env * 0.055;
            self.knock_env *= 0.992;
        }
        if self.thud_env > 1e-4 {
            self.knock_lp = 0.92 * self.knock_lp + 0.08 * noise;
            mech += self.knock_lp * self.thud_env * 0.04;
            self.thud_env *= 0.996;
        }
        if self.pedal_noise_env > 1e-4 {
            self.pedal_lp = 0.95 * self.pedal_lp + 0.05 * noise;
            mech += self.pedal_lp * self.pedal_noise_env * 0.03;
            self.pedal_noise_env *= 0.9975;
        }

        if active_count == 0 && mech.abs() < 1e-6 && self.fdn_lp.iter().all(|v| v.abs() < 1e-6) {
            self.last_bridge_fb = 0.0;
            return (0.0, 0.0);
        }

        // Drive bridge scattering junction and feed reflection back into next frame (Weinreich coupling)
        let bridge_forces_in = [total_bridge_force];
        let mut reflected_out = [0.0];
        let transmitted_force = self
            .bridge
            .process_scattering_junction(&bridge_forces_in, &mut reflected_out);
        self.last_bridge_fb = reflected_out[0].clamp(-1.0, 1.0);

        let (sb_l, sb_r) = self.soundboard.process_bridge_force(transmitted_force);

        // 8-channel Hadamard FDN spruce soundboard diffuse plate tail (zero alloc!)
        const FDN_LENS: [usize; 8] = [149, 193, 241, 293, 353, 409, 467, 503];
        let mut rd = [0.0f32; 8];
        for c in 0..8 {
            let v = self.fdn_buf[c][self.fdn_idx[c]];
            self.fdn_lp[c] = 0.58 * v + 0.42 * self.fdn_lp[c];
            rd[c] = self.fdn_lp[c];
        }
        // Fast Walsh-Hadamard orthogonal mixing (lossless, O(8 log 8)!)
        let mut h = rd;
        for c in (0..8).step_by(2) {
            let (a, b) = (h[c], h[c + 1]);
            h[c] = a + b;
            h[c + 1] = a - b;
        }
        for c in (0..8).step_by(4) {
            for k in 0..2 {
                let (a, b) = (h[c + k], h[c + k + 2]);
                h[c + k] = a + b;
                h[c + k + 2] = a - b;
            }
        }
        for k in 0..4 {
            let (a, b) = (h[k], h[k + 4]);
            h[k] = a + b;
            h[k + 4] = a - b;
        }
        let inv_sqrt8 = 0.353_553_4_f32;
        let fdn_fb = 0.72 + 0.10 * self.sustain_pedal;
        let fdn_in = transmitted_force * 0.65 + mech * 0.35;
        for c in 0..8 {
            let sign = if c % 2 == 0 { 1.0 } else { -1.0 };
            self.fdn_buf[c][self.fdn_idx[c]] =
                (h[c] * inv_sqrt8 * fdn_fb + fdn_in * sign * 0.35).clamp(-4.0, 4.0);
            self.fdn_idx[c] = (self.fdn_idx[c] + 1) % FDN_LENS[c];
        }
        let duplex_in = transmitted_force * 0.25;
        let d0 = self.duplex_modes[0].step(duplex_in);
        let d1 = self.duplex_modes[1].step(duplex_in);
        let d2 = self.duplex_modes[2].step(duplex_in);
        let d3 = self.duplex_modes[3].step(duplex_in);
        let duplex_l = d0 + d2;
        let duplex_r = d1 + d3;

        let fdn_l = (rd[0] + rd[2] + rd[4] + rd[6]) * 0.24;
        let fdn_r = (rd[1] + rd[3] + rd[5] + rd[7]) * 0.24;

        let g = self.master_gain * 9.0;
        let mg = self.master_gain;
        // Spruce soundboard + FDN diffuse bloom + duplex shimmer lead; stereo direct adds clarity
        let raw_l = (sb_l * g * 0.62
            + fdn_l * g * 0.28
            + duplex_l * self.duplex_mix * mg * 1.4
            + stereo_l * mg * 0.42
            + mech * mg * 0.45)
            .tanh();
        let raw_r = (sb_r * g * 0.62
            + fdn_r * g * 0.28
            + duplex_r * self.duplex_mix * mg * 1.4
            + stereo_r * mg * 0.42
            + mech * mg * 0.45)
            .tanh();
        let r_dc = (1.0 - std::f32::consts::TAU * 18.0 / self.sample_rate.max(1) as f32)
            .clamp(0.98, 0.9995);
        let dc_l = raw_l - self.dc_x1_l + r_dc * self.dc_y1_l;
        self.dc_x1_l = raw_l;
        self.dc_y1_l = if dc_l.is_finite() { dc_l } else { 0.0 };
        let dc_r = raw_r - self.dc_x1_r + r_dc * self.dc_y1_r;
        self.dc_x1_r = raw_r;
        self.dc_y1_r = if dc_r.is_finite() { dc_r } else { 0.0 };

        (self.dc_y1_l.clamp(-1.0, 1.0), self.dc_y1_r.clamp(-1.0, 1.0))
    }

    /// All notes off / emergency panic reset.
    pub fn all_notes_off(&mut self) {
        for voice in &mut self.voices {
            voice.is_active = false;
            voice.is_key_down = false;
            voice.is_sostenuto_held = false;
            for string in &mut voice.strings {
                string.reset();
            }
        }
        self.soundboard.reset();
        self.bridge.reset();
        for ch in self.fdn_buf.iter_mut() {
            ch.fill(0.0);
        }
        self.fdn_idx = [0; 8];
        self.fdn_lp = [0.0; 8];
        for m in &mut self.duplex_modes {
            m.reset();
        }
        self.last_bridge_fb = 0.0;
        self.knock_env = 0.0;
        self.thud_env = 0.0;
        self.pedal_noise_env = 0.0;
        self.pedal_lp = 0.0;
        self.sostenuto_latch_keys.fill(false);
        self.sostenuto_pedal = false;
        self.dc_x1_l = 0.0;
        self.dc_y1_l = 0.0;
        self.dc_x1_r = 0.0;
        self.dc_y1_r = 0.0;
    }
}

impl SignalProcessor for ConcertGrandPiano {
    fn name(&self) -> &str {
        "ConcertGrandPiano"
    }

    fn process_block(
        &mut self,
        _inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if outputs.is_empty() {
            return;
        }

        let num_samples = outputs[0].len();
        for i in 0..num_samples {
            let (l, r) = self.process_sample();
            if outputs.len() >= 2 {
                outputs[0][i] = l;
                outputs[1][i] = r;
            } else {
                outputs[0][i] = (l + r) * 0.5;
            }
        }
    }
}

/// AudioNode wrapper for Concert Grand Piano physical modeling synthesis engine.
#[derive(Debug)]
pub struct ConcertGrandPianoNode {
    pub piano: ConcertGrandPiano,
}

impl ConcertGrandPianoNode {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            piano: ConcertGrandPiano::new(sample_rate),
        }
    }
}

impl AudioNode for ConcertGrandPianoNode {
    fn name(&self) -> &str {
        "ConcertGrandPianoNode"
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
                if ctx.tuning_edo_divisions == 12 && (ctx.tuning_root_hz - 440.0).abs() < 1e-4 {
                    self.piano.note_on(note, velocity);
                } else {
                    let clamped = note.clamp(MIN_PIANO_NOTE, MAX_PIANO_NOTE);
                    self.piano
                        .note_on_with_freq(note, velocity, ctx.note_to_hz(clamped as i32));
                }
            }
            NodeEvent::NoteOff { note } => self.piano.note_off(note),
            NodeEvent::SetParam { id: 0, value } => self.piano.set_sustain_pedal(value),
            NodeEvent::SetParam { id: 1, value } => self.piano.set_una_corda_pedal(value),
            NodeEvent::SetParam { id: 2, value } => self.piano.set_sostenuto_pedal(value > 0.5),
            NodeEvent::SetParam { id: 3, value } => {
                self.piano.set_profile(GrandPianoProfile::from_param(value));
            }
            NodeEvent::SetParam { id: 4, value } => {
                self.piano.unison_detune_cents = value.clamp(0.0, 5.0);
            }
            NodeEvent::SetParam { id: 5, value } => {
                self.piano.string_inharmonicity_b = value.clamp(0.000_05, 0.005);
            }
            NodeEvent::SetParam { id: 6, value } => {
                self.piano.master_gain = value.clamp(0.0, 2.0);
            }
            NodeEvent::SetParam { id: 7, value } => {
                self.piano.set_duplex_mix(value);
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
        self.piano.process_block(inputs, outputs, ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::allocator::AllocGuard;

    #[test]
    fn test_grand_piano_bass_phantom_partials_active_and_zero_alloc() {
        let sr = 48000;
        let mut bass_voice = GrandPianoVoice::new(sr);
        bass_voice.init_for_note(
            33,
            0.95,
            GrandPianoProfile::SteinwayD9Foot,
            0.0,
            0.00018,
            0.75,
        );

        let mut treble_voice = GrandPianoVoice::new(sr);
        treble_voice.init_for_note(
            96,
            0.95,
            GrandPianoProfile::SteinwayD9Foot,
            0.0,
            0.00018,
            0.75,
        );

        let mut max_bass_phantom = 0.0f32;
        let mut max_bass_out = 0.0f32;
        let mut max_treble_phantom = 0.0f32;

        {
            let _guard = AllocGuard::new();
            for _ in 0..2048 {
                let b = bass_voice.process_sample_coupled(0.0, 0.0);
                assert!(b.is_finite(), "non-finite bass piano sample");
                max_bass_out = max_bass_out.max(b.abs());
                max_bass_phantom = max_bass_phantom.max(bass_voice.phantom_lp.abs());

                let t = treble_voice.process_sample_coupled(0.0, 0.0);
                assert!(t.is_finite(), "non-finite treble piano sample");
                max_treble_phantom = max_treble_phantom.max(treble_voice.phantom_lp.abs());
            }
        }

        assert!(max_bass_out > 0.01, "bass note A1 should be audible");
        assert!(
            max_bass_phantom > 1e-4,
            "bass note A1 should excite phantom partials, got {max_bass_phantom}"
        );
        assert_eq!(
            max_treble_phantom, 0.0,
            "high treble note C7 must have zero phantom partial energy"
        );
    }

    #[test]
    fn test_concert_grand_piano_node_profile_and_physics_set_param() {
        use summoner_core::node::NodeEvent;
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let mut node = ConcertGrandPianoNode::new(48000);
        let _guard = AllocGuard::new();
        node.handle_event(&NodeEvent::SetParam { id: 3, value: 2.0 }, &ctx);
        node.handle_event(&NodeEvent::SetParam { id: 4, value: 1.5 }, &ctx);
        node.handle_event(
            &NodeEvent::SetParam {
                id: 5,
                value: 0.0004,
            },
            &ctx,
        );
        node.handle_event(&NodeEvent::SetParam { id: 6, value: 0.75 }, &ctx);
        assert_eq!(node.piano.profile, GrandPianoProfile::YamahaCFX);
        assert!((node.piano.unison_detune_cents - 1.5).abs() < 1e-6);
        assert!((node.piano.string_inharmonicity_b - 0.0004).abs() < 1e-6);
        assert!((node.piano.master_gain - 0.75).abs() < 1e-6);
    }

    #[test]
    fn test_sprint32_gain_staging_profile_impedance_dc_stereo_and_zero_alloc() {
        use summoner_core::node::NodeEvent;
        let sr = 48_000u32;
        let ctx = ProcessContext::new(sr, 120.0, 0);
        let mut node = ConcertGrandPianoNode::new(sr);
        for p in 0..=5 {
            node.handle_event(
                &NodeEvent::SetParam {
                    id: 3,
                    value: p as f32,
                },
                &ctx,
            );
            assert!(
                node.piano.bridge.bridge_impedance >= 300.0,
                "Profile {p} bridge impedance corrupted: {}",
                node.piano.bridge.bridge_impedance
            );
        }
        node.handle_event(&NodeEvent::SetParam { id: 3, value: 0.0 }, &ctx);
        node.handle_event(&NodeEvent::SetParam { id: 6, value: 1.0 }, &ctx);
        let mut l = [0.0f32; 256];
        let mut r = [0.0f32; 256];
        let mut peak = 0.0f32;
        let mut max_lr = 0.0f32;
        let mut sum_l = 0.0f64;
        let mut n = 0usize;
        {
            let _guard = AllocGuard::new();
            for note in [33, 60, 84] {
                node.handle_event(
                    &NodeEvent::NoteOn {
                        note,
                        velocity: 0.85,
                    },
                    &ctx,
                );
            }
            for blk in 0..192 {
                node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                for (&sl, &sr_s) in l.iter().zip(r.iter()) {
                    assert!(sl.is_finite() && sr_s.is_finite());
                    peak = peak.max(sl.abs().max(sr_s.abs()));
                    max_lr = max_lr.max((sl - sr_s).abs());
                    if blk >= 24 {
                        sum_l += sl as f64;
                        n += 1;
                    }
                }
            }
        }
        let dc = (sum_l / n as f64).abs();
        assert!(
            (0.12..=1.0).contains(&peak),
            "Grand piano peak out of nominal range: {peak}"
        );
        assert!(dc < 0.002, "Grand piano DC too high: {dc}");
        assert!(max_lr > 0.01, "Grand piano should be stereo: {max_lr}");
    }

    #[test]
    fn test_sprint32_duplex_shimmer_and_half_pedal_curve() {
        use summoner_core::node::NodeEvent;
        fn render_duplex(mix: f32) -> Vec<f32> {
            let sr = 48_000u32;
            let ctx = ProcessContext::new(sr, 120.0, 0);
            let mut node = ConcertGrandPianoNode::new(sr);
            let mut l = [0.0f32; 256];
            let mut r = [0.0f32; 256];
            let mut out = Vec::with_capacity(48 * 256);
            let _guard = AllocGuard::new();
            node.handle_event(&NodeEvent::SetParam { id: 7, value: mix }, &ctx);
            node.handle_event(
                &NodeEvent::NoteOn {
                    note: 72,
                    velocity: 0.85,
                },
                &ctx,
            );
            for _ in 0..48 {
                node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                out.extend_from_slice(&l);
            }
            out
        }
        let dry = render_duplex(0.0);
        let wet = render_duplex(0.9);
        let diff = dry
            .iter()
            .zip(wet.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(diff > 1e-3, "Expected duplex shimmer delta, got {diff}");

        fn tail_energy(sustain: f32) -> f64 {
            let sr = 48_000u32;
            let ctx = ProcessContext::new(sr, 120.0, 0);
            let mut node = ConcertGrandPianoNode::new(sr);
            let mut l = [0.0f32; 256];
            let mut r = [0.0f32; 256];
            node.handle_event(
                &NodeEvent::SetParam {
                    id: 0,
                    value: sustain,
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
            for _ in 0..16 {
                node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
            }
            node.handle_event(&NodeEvent::NoteOff { note: 60 }, &ctx);
            let mut e = 0.0f64;
            for blk in 0..80 {
                node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                if blk >= 32 {
                    e += l.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>();
                }
            }
            e
        }
        let t0 = tail_energy(0.0);
        let th = tail_energy(0.5);
        let t1 = tail_energy(1.0);
        assert!(
            t0 < th && th < t1,
            "Expected monotonic half-pedal curve: t0={t0:.5} < th={th:.5} < t1={t1:.5}"
        );
    }
}
