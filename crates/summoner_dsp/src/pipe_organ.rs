// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Physical Modeling Pipe Organ Synthesis Engine (Milestone 24).
//!
//! Provides a physical modeling pipe organ engine simulating open and stopped metal/wooden
//! flue pipes (Principal 8', Bourdon 16', Octave 4', Flute 4', Super Octave 2', Mixture IV compound ranks)
//! coupled with beating brass reed pipes (Trompette 8', Vox Humana 8'), chiff vortex attack transients
//! (t_chiff in [5, 80] ms), non-linear windchest aerodynamics with reservoir pressure sag,
//! tracker action key velocity dynamics, and pneumatic tremulant modulation.
//!
//! Enforces zero heap allocations in audio render loops under `AllocGuard`.

use crate::windchest::Windchest;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, ProcessContext};

/// Maximum number of polyphonic Pipe Organ voices.
pub const MAX_ORGAN_VOICES: usize = 32;

/// Maximum number of simultaneous pipe ranks.
pub const NUM_RANKS: usize = 8;

/// Stop registration bitmask definitions.
pub const STOP_PRINCIPAL_8: u32 = 1 << 0; // Open metal flue (8')
pub const STOP_BOURDON_16: u32 = 1 << 1; // Stopped wooden flue (16')
pub const STOP_OCTAVE_4: u32 = 1 << 2; // Open metal flue (4')
pub const STOP_FLUTE_4: u32 = 1 << 3; // Stopped wooden flute (4')
pub const STOP_SUPER_OCTAVE_2: u32 = 1 << 4; // Open metal flue (2')
pub const STOP_MIXTURE_IV: u32 = 1 << 5; // Compound 4-rank chorus (1-1/3', 1', 2/3', 1/2')
pub const STOP_TROMPETTE_8: u32 = 1 << 6; // Beating brass reed (8')
pub const STOP_VOX_HUMANA_8: u32 = 1 << 7; // Short cylindrical reed with formant (8')

/// 8-stop mechanical registration drawknobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PipeOrganStops {
    pub principal_8: bool,
    pub bourdon_16: bool,
    pub octave_4: bool,
    pub flute_4: bool,
    pub super_octave_2: bool,
    pub mixture_iv: bool,
    pub trompette_8: bool,
    pub vox_humana_8: bool,
}

impl Default for PipeOrganStops {
    fn default() -> Self {
        Self {
            principal_8: true,
            bourdon_16: true,
            octave_4: true,
            flute_4: false,
            super_octave_2: true,
            mixture_iv: true,
            trompette_8: true,
            vox_humana_8: false,
        }
    }
}

impl PipeOrganStops {
    /// Encode active stops to 32-bit bitmask.
    pub fn to_bitmask(&self) -> u32 {
        let mut mask = 0u32;
        if self.principal_8 {
            mask |= STOP_PRINCIPAL_8;
        }
        if self.bourdon_16 {
            mask |= STOP_BOURDON_16;
        }
        if self.octave_4 {
            mask |= STOP_OCTAVE_4;
        }
        if self.flute_4 {
            mask |= STOP_FLUTE_4;
        }
        if self.super_octave_2 {
            mask |= STOP_SUPER_OCTAVE_2;
        }
        if self.mixture_iv {
            mask |= STOP_MIXTURE_IV;
        }
        if self.trompette_8 {
            mask |= STOP_TROMPETTE_8;
        }
        if self.vox_humana_8 {
            mask |= STOP_VOX_HUMANA_8;
        }
        mask
    }

    /// Decode active stops from 32-bit bitmask.
    pub fn from_bitmask(mask: u32) -> Self {
        Self {
            principal_8: (mask & STOP_PRINCIPAL_8) != 0,
            bourdon_16: (mask & STOP_BOURDON_16) != 0,
            octave_4: (mask & STOP_OCTAVE_4) != 0,
            flute_4: (mask & STOP_FLUTE_4) != 0,
            super_octave_2: (mask & STOP_SUPER_OCTAVE_2) != 0,
            mixture_iv: (mask & STOP_MIXTURE_IV) != 0,
            trompette_8: (mask & STOP_TROMPETTE_8) != 0,
            vox_humana_8: (mask & STOP_VOX_HUMANA_8) != 0,
        }
    }

    /// Count number of active ranks.
    pub fn active_rank_count(&self) -> usize {
        let mut count = 0;
        if self.principal_8 {
            count += 1;
        }
        if self.bourdon_16 {
            count += 1;
        }
        if self.octave_4 {
            count += 1;
        }
        if self.flute_4 {
            count += 1;
        }
        if self.super_octave_2 {
            count += 1;
        }
        if self.mixture_iv {
            count += 4;
        } // Compound rank has 4 pipes
        if self.trompette_8 {
            count += 1;
        }
        if self.vox_humana_8 {
            count += 1;
        }
        count
    }
}

/// Factory sound profiles for pipe organ synthesis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PipeOrganProfile {
    /// Grand Baroque Tutti / Organo Pleno (Principal 8', Bourdon 16', Octave 4', Super Octave 2', Mixture IV, Trompette 8').
    #[default]
    ToccataPlenum,
    /// Warm introspective devotional registration (Bourdon 16', Principal 8', Flute 4').
    BaroqueChorale,
    /// Massive Gothic swell with full reeds and compound mixtures.
    GothicCathedral,
    /// Symphonic Cavaille-Coll reed solo (Trompette 8', Vox Humana 8', Principal 8', Octave 4').
    FrenchRomanticReed,
    /// Intimate Vox Humana with Tremulant and Bourdon 16' backing.
    VocalVoxHumana,
    /// Delicate flute duo (Bourdon 16', Flute 4', Super Octave 2').
    SilverFlutes,
}

impl PipeOrganProfile {
    /// Map a numeric parameter (`0..=5`) to one of the 6 pipe organ profiles.
    pub fn from_param(v: f32) -> Self {
        match v.round().clamp(0.0, 5.0) as i32 {
            0 => Self::ToccataPlenum,
            1 => Self::BaroqueChorale,
            2 => Self::GothicCathedral,
            3 => Self::FrenchRomanticReed,
            4 => Self::VocalVoxHumana,
            _ => Self::SilverFlutes,
        }
    }

    /// Return nominal stop registration for this profile.
    pub fn default_stops(&self) -> PipeOrganStops {
        match self {
            Self::ToccataPlenum => PipeOrganStops {
                principal_8: true,
                bourdon_16: true,
                octave_4: true,
                flute_4: false,
                super_octave_2: true,
                mixture_iv: true,
                trompette_8: true,
                vox_humana_8: false,
            },
            Self::BaroqueChorale => PipeOrganStops {
                principal_8: true,
                bourdon_16: true,
                octave_4: false,
                flute_4: true,
                super_octave_2: false,
                mixture_iv: false,
                trompette_8: false,
                vox_humana_8: false,
            },
            Self::GothicCathedral => PipeOrganStops {
                principal_8: true,
                bourdon_16: true,
                octave_4: true,
                flute_4: true,
                super_octave_2: true,
                mixture_iv: true,
                trompette_8: true,
                vox_humana_8: true,
            },
            Self::FrenchRomanticReed => PipeOrganStops {
                principal_8: true,
                bourdon_16: false,
                octave_4: true,
                flute_4: false,
                super_octave_2: false,
                mixture_iv: false,
                trompette_8: true,
                vox_humana_8: true,
            },
            Self::VocalVoxHumana => PipeOrganStops {
                principal_8: false,
                bourdon_16: true,
                octave_4: false,
                flute_4: true,
                super_octave_2: false,
                mixture_iv: false,
                trompette_8: false,
                vox_humana_8: true,
            },
            Self::SilverFlutes => PipeOrganStops {
                principal_8: false,
                bourdon_16: true,
                octave_4: false,
                flute_4: true,
                super_octave_2: true,
                mixture_iv: false,
                trompette_8: false,
                vox_humana_8: false,
            },
        }
    }

    /// Return nominal wind pressure (in mmH2O) and tremulant settings.
    pub fn default_wind_and_tremulant(&self) -> (f32, bool, f32, f32) {
        match self {
            Self::ToccataPlenum => (85.0, false, 5.5, 0.10),
            Self::BaroqueChorale => (65.0, false, 5.0, 0.08),
            Self::GothicCathedral => (110.0, false, 6.0, 0.12),
            Self::FrenchRomanticReed => (95.0, false, 5.8, 0.15),
            Self::VocalVoxHumana => (70.0, true, 5.2, 0.22),
            Self::SilverFlutes => (60.0, false, 4.8, 0.05),
        }
    }
}

/// A single polyphonic voice synthesizing all active pipe ranks for one note.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct OrganVoice {
    pub active: bool,
    pub note: u8,
    pub velocity: f32,
    pub base_freq: f32,
    pub age: usize,
    /// Pallet valve opening envelope (0.0 to 1.0)
    pub pallet_envelope: f32,
    pub pallet_target: f32,
    /// Attack chiff transient phase and noise filter state
    pub chiff_time_samples: u32,
    pub chiff_duration_samples: u32,
    pub chiff_noise_seed: u32,
    pub chiff_filter_state: f32,
    /// Continuous phase accumulators for flue and reed ranks:
    /// [Principal 8', Bourdon 16', Octave 4', Flute 4', Super Octave 2', Mixture IV (4 sub-phases), Trompette 8', Vox Humana 8']
    pub phase_principal_8: f32,
    pub phase_bourdon_16: f32,
    pub phase_octave_4: f32,
    pub phase_flute_4: f32,
    pub phase_super_octave_2: f32,
    pub phase_mixture_1: f32,
    pub phase_mixture_2: f32,
    pub phase_mixture_3: f32,
    pub phase_mixture_4: f32,
    pub phase_trompette_8: f32,
    pub phase_vox_humana_8: f32,
    /// Reed mechanical displacement and formant filter memory
    pub reed_trompette_state: f32,
    pub formant_vox_bpf1: (f32, f32),
    pub formant_vox_bpf2: (f32, f32),
}

impl Default for OrganVoice {
    fn default() -> Self {
        Self {
            active: false,
            note: 60,
            velocity: 0.8,
            base_freq: 261.63,
            age: 0,
            pallet_envelope: 0.0,
            pallet_target: 0.0,
            chiff_time_samples: 0,
            chiff_duration_samples: 1500,
            chiff_noise_seed: 123456789,
            chiff_filter_state: 0.0,
            phase_principal_8: 0.0,
            phase_bourdon_16: 0.0,
            phase_octave_4: 0.0,
            phase_flute_4: 0.0,
            phase_super_octave_2: 0.0,
            phase_mixture_1: 0.0,
            phase_mixture_2: 0.0,
            phase_mixture_3: 0.0,
            phase_mixture_4: 0.0,
            phase_trompette_8: 0.0,
            phase_vox_humana_8: 0.0,
            reed_trompette_state: 0.0,
            formant_vox_bpf1: (0.0, 0.0),
            formant_vox_bpf2: (0.0, 0.0),
        }
    }
}

impl OrganVoice {
    /// PRNG step for chiff acoustic turbulence.
    #[inline]
    fn next_noise(&mut self) -> f32 {
        self.chiff_noise_seed = self
            .chiff_noise_seed
            .wrapping_mul(1664525)
            .wrapping_add(1013904223);
        ((self.chiff_noise_seed >> 9) as f32 / 8388607.0) - 1.0
    }
}

/// Complete Physical Modeling Pipe Organ Synthesizer.
fn default_chest_width() -> f32 {
    0.42
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipeOrgan {
    pub sample_rate: u32,
    pub profile: PipeOrganProfile,
    pub stops: PipeOrganStops,
    pub windchest: Windchest,
    pub voices: [OrganVoice; MAX_ORGAN_VOICES],
    pub master_gain: f32,
    /// Cutup mouth height-to-width ratio [0.15 ..= 0.50].
    pub cutup_ratio: f32,
    /// Nominal chiff duration in milliseconds [5.0 ..= 80.0].
    pub chiff_duration_ms: f32,
    /// Tracker action mechanical speed multiplier [0.5 ..= 2.0].
    pub tracker_speed: f32,
    /// Cathedral C/C# stereo pipe-chest imaging width [0.0 ..= 1.0].
    #[serde(default = "default_chest_width")]
    pub chest_width: f32,
    pub voice_age_counter: usize,
    #[serde(skip)]
    dc_x1: f32,
    #[serde(skip)]
    dc_y1: f32,
    #[serde(skip)]
    dc_x1_r: f32,
    #[serde(skip)]
    dc_y1_r: f32,
}

impl Default for PipeOrgan {
    fn default() -> Self {
        Self::new(48000)
    }
}

impl PipeOrgan {
    /// Create a new Pipe Organ engine for given sample rate.
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(1);
        let mut windchest = Windchest::new(sr);
        let profile = PipeOrganProfile::ToccataPlenum;
        let stops = profile.default_stops();
        let (nominal_p, trem_en, trem_rate, trem_depth) = profile.default_wind_and_tremulant();
        windchest.set_nominal_pressure(nominal_p);
        windchest.set_tremulant(trem_en, trem_rate, trem_depth);

        Self {
            sample_rate: sr,
            profile,
            stops,
            windchest,
            voices: [OrganVoice::default(); MAX_ORGAN_VOICES],
            master_gain: 0.85,
            cutup_ratio: 0.25,
            chiff_duration_ms: 28.0,
            tracker_speed: 1.0,
            chest_width: default_chest_width(),
            voice_age_counter: 0,
            dc_x1: 0.0,
            dc_y1: 0.0,
            dc_x1_r: 0.0,
            dc_y1_r: 0.0,
        }
    }

    /// Set sample rate.
    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        self.sample_rate = sample_rate.max(1);
        self.windchest.set_sample_rate(self.sample_rate);
    }

    /// Set sound profile.
    pub fn set_profile(&mut self, profile: PipeOrganProfile) {
        self.profile = profile;
        self.stops = profile.default_stops();
        let (p, trem_en, trem_rate, trem_depth) = profile.default_wind_and_tremulant();
        self.windchest.set_nominal_pressure(p);
        self.windchest.set_tremulant(trem_en, trem_rate, trem_depth);
    }

    /// Adjust windchest tremulant depth (`0.0..=0.5`), auto-enabling when `> 0.01`.
    pub fn set_tremulant_depth(&mut self, depth: f32) {
        let d = depth.clamp(0.0, 0.5);
        let rate = self.windchest.config.tremulant_rate_hz;
        self.windchest.set_tremulant(d > 0.01, rate, d);
    }

    /// Adjust windchest tremulant pulsation rate in Hz (`2.0..=10.0`).
    pub fn set_tremulant_rate_hz(&mut self, rate_hz: f32) {
        let r = rate_hz.clamp(2.0, 10.0);
        let en = self.windchest.config.tremulant_enabled;
        let d = self.windchest.config.tremulant_depth;
        self.windchest.set_tremulant(en, r, d);
    }

    /// Trigger MIDI note on using 12-TET A440 pitch.
    pub fn note_on(&mut self, note: u8, velocity: f32) {
        let freq = 440.0 * 2.0_f32.powf((note as f32 - 69.0) / 12.0);
        self.note_on_with_freq(note, velocity, freq);
    }

    /// Trigger MIDI note on at an explicit microtonal frequency in Hz.
    pub fn note_on_with_freq(&mut self, note: u8, velocity: f32, freq: f32) {
        let vel = velocity.clamp(0.01, 1.0);

        // Check if note is already sounding -> retrigger
        for voice in self.voices.iter_mut() {
            if voice.active && voice.note == note {
                voice.velocity = vel;
                voice.base_freq = freq;
                voice.pallet_target = 1.0;
                voice.chiff_time_samples = 0;
                voice.chiff_duration_samples =
                    ((self.chiff_duration_ms * 0.001 * self.sample_rate as f32) as u32).max(10);
                voice.age = self.voice_age_counter;
                self.voice_age_counter += 1;
                return;
            }
        }

        // Find free voice slot or steal oldest
        let mut best_slot = 0;
        let mut oldest_age = usize::MAX;
        for (i, voice) in self.voices.iter().enumerate() {
            if !voice.active {
                best_slot = i;
                break;
            }
            if voice.age < oldest_age {
                oldest_age = voice.age;
                best_slot = i;
            }
        }

        let voice = &mut self.voices[best_slot];
        voice.active = true;
        voice.note = note;
        voice.velocity = vel;
        voice.base_freq = freq;
        voice.pallet_envelope = 0.0;
        voice.pallet_target = 1.0;
        voice.chiff_time_samples = 0;
        voice.chiff_duration_samples =
            ((self.chiff_duration_ms * 0.001 * self.sample_rate as f32) as u32).max(10);
        voice.chiff_noise_seed = 123456789 + (note as u32 * 7919) + (best_slot as u32 * 997);
        voice.chiff_filter_state = 0.0;
        voice.age = self.voice_age_counter;
        self.voice_age_counter += 1;
    }

    /// Release MIDI note.
    pub fn note_off(&mut self, note: u8) {
        for voice in self.voices.iter_mut() {
            if voice.active && voice.note == note {
                voice.pallet_target = 0.0;
            }
        }
    }

    /// Release all active notes.
    pub fn all_notes_off(&mut self) {
        for voice in self.voices.iter_mut() {
            voice.pallet_target = 0.0;
            voice.active = false;
        }
    }

    /// Render a single sample of the Pipe Organ simulation.
    #[inline]
    pub fn process_sample(&mut self) -> (f32, f32) {
        let dt = 1.0 / self.sample_rate as f32;

        // Calculate octave-weighted instantaneous air demand (bass pipes draw far more wind than treble!)
        let mut total_air_demand = 0.0f32;
        let active_ranks = self.stops.active_rank_count() as f32;
        for voice in self.voices.iter() {
            if voice.active && voice.pallet_envelope > 0.001 {
                let scale_w = 2.0_f32
                    .powf((60.0 - voice.note as f32) / 24.0)
                    .clamp(0.45, 2.5);
                total_air_demand += voice.pallet_envelope * scale_w * (0.65 + 0.14 * active_ranks);
            }
        }

        // Process windchest pressure dynamics
        let effective_p = self.windchest.process_sample(total_air_demand);
        let air_vel = self.windchest.air_velocity();
        let nominal_p = self.windchest.config.nominal_pressure_mmh2o.max(1.0);
        let pressure_ratio = (effective_p / nominal_p).clamp(0.5, 1.8);
        let pitch_mod = (pressure_ratio - 1.0) * 0.035; // Slight pneumatic pitch droop/rise

        let mut mix_left = 0.0f32;
        let mut mix_right = 0.0f32;
        let pallet_attack_rate = dt / (0.012 / self.tracker_speed).max(0.001);
        let pallet_release_rate = dt / (0.025 / self.tracker_speed).max(0.001);

        for voice in self.voices.iter_mut() {
            if !voice.active {
                continue;
            }

            // Tracker pallet valve motion
            if voice.pallet_target > voice.pallet_envelope {
                voice.pallet_envelope = (voice.pallet_envelope + pallet_attack_rate).min(1.0);
            } else if voice.pallet_target < voice.pallet_envelope {
                voice.pallet_envelope = (voice.pallet_envelope - pallet_release_rate).max(0.0);
                if voice.pallet_envelope <= 0.0001 {
                    voice.active = false;
                    continue;
                }
            }

            let env = voice.pallet_envelope;
            let note_freq = voice.base_freq * (1.0 + pitch_mod);
            let vel = voice.velocity;

            // Chiff vortex attack transient (bandpass around pipe mouth ~3.5 * fundamental)
            let mut chiff_signal = 0.0f32;
            if voice.chiff_time_samples < voice.chiff_duration_samples {
                let progress =
                    voice.chiff_time_samples as f32 / voice.chiff_duration_samples as f32;
                let chiff_decay = (-4.5 * progress).exp();
                let raw_noise = voice.next_noise();
                let mouth_freq = (note_freq * 3.5).min(self.sample_rate as f32 * 0.42);
                let w = (TAU * mouth_freq / self.sample_rate as f32).min(0.95);
                let prev_lp = voice.chiff_filter_state;
                voice.chiff_filter_state += w * (raw_noise - prev_lp);
                let chiff_bp = voice.chiff_filter_state - prev_lp;
                chiff_signal = chiff_bp * chiff_decay * (0.55 + 0.35 * self.cutup_ratio) * vel;
                voice.chiff_time_samples += 1;
            }

            let mut voice_out = 0.0f32;
            let sr = self.sample_rate as f32;
            let nyq = sr * 0.45;

            // 1. Principal 8' (Open metal flue with Töpfer pipe scaling & asymmetric jet saturation)
            if self.stops.principal_8 && note_freq < nyq {
                let f = note_freq;
                let inc = (TAU * f) / sr;
                voice.phase_principal_8 = (voice.phase_principal_8 + inc) % TAU;
                let p = voice.phase_principal_8;
                // Treble pipes scale warmer; bass pipes carry richer upper partials
                let bright = ((84.0 - voice.note as f32) / 48.0).clamp(0.35, 1.25)
                    * (1.15 - 0.55 * self.cutup_ratio);
                let mut raw = p.sin();
                if f * 2.0 < nyq {
                    raw += 0.55 * bright * (2.0 * p).sin();
                }
                if f * 3.0 < nyq {
                    raw += 0.35 * bright * (3.0 * p).sin();
                }
                if f * 4.0 < nyq {
                    raw += 0.22 * bright * (4.0 * p).sin();
                }
                if f * 5.0 < nyq {
                    raw += 0.14 * bright * (5.0 * p).sin();
                }
                if f * 6.0 < nyq {
                    raw += 0.09 * bright * (6.0 * p).sin();
                }
                if f * 7.0 < nyq {
                    raw += 0.05 * bright * (7.0 * p).sin();
                }
                // Mild asymmetry models open-mouth Helmholtz jet-offset even harmonics (exact zero mean when raw = 0)
                let jet_scale = air_vel / 35.0;
                let jet_sat = ((raw + 0.12) * jet_scale).tanh() - (0.12 * jet_scale).tanh();
                voice_out += jet_sat * 0.40;
            }

            // 2. Bourdon 16' (Stopped wooden flue, sub-octave, odd harmonics only)
            if self.stops.bourdon_16 && note_freq * 0.5 < nyq {
                let f = note_freq * 0.5;
                let inc = (TAU * f) / sr;
                voice.phase_bourdon_16 = (voice.phase_bourdon_16 + inc) % TAU;
                let p = voice.phase_bourdon_16;
                let mut raw_odd = p.sin();
                if f * 2.0 < nyq {
                    raw_odd += 0.02 * (2.0 * p).sin();
                }
                if f * 3.0 < nyq {
                    raw_odd += 0.38 * (3.0 * p).sin();
                }
                if f * 5.0 < nyq {
                    raw_odd += 0.15 * (5.0 * p).sin();
                }
                if f * 7.0 < nyq {
                    raw_odd += 0.06 * (7.0 * p).sin();
                }
                let wood_sat = (raw_odd * 1.1).tanh();
                voice_out += wood_sat * 0.55;
            }

            // 3. Octave 4' (Open metal flue, 1 octave higher)
            if self.stops.octave_4 && note_freq * 2.0 < nyq {
                let f = note_freq * 2.0;
                let inc = (TAU * f) / sr;
                voice.phase_octave_4 = (voice.phase_octave_4 + inc) % TAU;
                let p = voice.phase_octave_4;
                let mut raw = p.sin();
                if f * 2.0 < nyq {
                    raw += 0.48 * (2.0 * p).sin();
                }
                if f * 3.0 < nyq {
                    raw += 0.25 * (3.0 * p).sin();
                }
                if f * 4.0 < nyq {
                    raw += 0.12 * (4.0 * p).sin();
                }
                voice_out += raw * 0.35;
            }

            // 4. Flute 4' (Stopped wooden flute, hollow sweetened tone)
            if self.stops.flute_4 && note_freq * 2.0 < nyq {
                let f = note_freq * 2.0;
                let inc = (TAU * f) / sr;
                voice.phase_flute_4 = (voice.phase_flute_4 + inc) % TAU;
                let p = voice.phase_flute_4;
                let mut raw_flute = p.sin();
                if f * 3.0 < nyq {
                    raw_flute += 0.25 * (3.0 * p).sin();
                }
                if f * 5.0 < nyq {
                    raw_flute += 0.05 * (5.0 * p).sin();
                }
                voice_out += raw_flute * 0.38;
            }

            // 5. Super Octave 2' (Open metal flue, 2 octaves higher, strictly band-limited)
            if self.stops.super_octave_2 && note_freq * 4.0 < nyq {
                let f = note_freq * 4.0;
                let inc = (TAU * f) / sr;
                voice.phase_super_octave_2 = (voice.phase_super_octave_2 + inc) % TAU;
                let p = voice.phase_super_octave_2;
                let mut raw = p.sin();
                if f * 2.0 < nyq {
                    raw += 0.35 * (2.0 * p).sin();
                }
                if f * 3.0 < nyq {
                    raw += 0.15 * (3.0 * p).sin();
                }
                voice_out += raw * 0.25;
            }

            // 6. Mixture IV (Compound 4-rank chorus with octave breaks, band-limited)
            if self.stops.mixture_iv {
                let (m1_mult, m2_mult, m3_mult, m4_mult) = if voice.note < 60 {
                    (3.0, 4.0, 6.0, 8.0)
                } else if voice.note < 72 {
                    (2.0, 3.0, 4.0, 6.0)
                } else {
                    (1.5, 2.0, 3.0, 4.0)
                };

                let mut mix_sig = 0.0f32;
                let f1 = note_freq * m1_mult;
                if f1 < nyq {
                    voice.phase_mixture_1 = (voice.phase_mixture_1 + TAU * f1 / sr) % TAU;
                    mix_sig += voice.phase_mixture_1.sin() * 0.35;
                }
                let f2 = note_freq * m2_mult;
                if f2 < nyq {
                    voice.phase_mixture_2 = (voice.phase_mixture_2 + TAU * f2 / sr) % TAU;
                    mix_sig += voice.phase_mixture_2.sin() * 0.30;
                }
                let f3 = note_freq * m3_mult;
                if f3 < nyq {
                    voice.phase_mixture_3 = (voice.phase_mixture_3 + TAU * f3 / sr) % TAU;
                    mix_sig += voice.phase_mixture_3.sin() * 0.25;
                }
                let f4 = note_freq * m4_mult;
                if f4 < nyq {
                    voice.phase_mixture_4 = (voice.phase_mixture_4 + TAU * f4 / sr) % TAU;
                    mix_sig += voice.phase_mixture_4.sin() * 0.20;
                }
                voice_out += mix_sig * 0.30;
            }

            // 7. Trompette 8' (Zero-mean band-limited beating brass reed with conical horn flare)
            if self.stops.trompette_8 && note_freq < nyq {
                let f = note_freq;
                let inc = (TAU * f) / sr;
                voice.phase_trompette_8 = (voice.phase_trompette_8 + inc) % TAU;
                let p = voice.phase_trompette_8;
                let max_h = ((nyq / f.max(1.0)) as u32).clamp(1, 14);
                let mut reed_sum = 0.0f32;
                for h in 1..=max_h {
                    let hf = h as f32;
                    // Conical horn envelope: strong fundamentals + prominent bright harmonics 3..9
                    let tilt = if h == 1 {
                        1.0
                    } else {
                        (1.15 / hf.powf(0.82)) * (1.0 + 0.18 * (hf * 0.9).sin())
                    };
                    reed_sum += tilt * (hf * p).sin();
                }
                let brass_horn = (reed_sum * 0.65).tanh();
                voice_out += brass_horn * 0.42;
            }

            // 8. Vox Humana 8' (Short cylindrical reed through dual TPT SVF formant bandpass filters)
            if self.stops.vox_humana_8 && note_freq < nyq {
                let f = note_freq;
                let inc = (TAU * f) / sr;
                voice.phase_vox_humana_8 = (voice.phase_vox_humana_8 + inc) % TAU;
                let p = voice.phase_vox_humana_8;
                // Band-limited odd-weighted cylindrical reed excitation
                let mut reed_raw = p.sin();
                if f * 3.0 < nyq {
                    reed_raw += 0.50 * (3.0 * p).sin();
                }
                if f * 5.0 < nyq {
                    reed_raw += 0.30 * (5.0 * p).sin();
                }
                if f * 7.0 < nyq {
                    reed_raw += 0.18 * (7.0 * p).sin();
                }
                let reed_sat = (reed_raw * 1.15).tanh();
                // True TPT SVF bandpass filters (F1: 750 Hz, F2: 2100 Hz)
                let g1 = (std::f32::consts::PI * 750.0_f32.min(nyq) / sr)
                    .tan()
                    .min(2.0);
                let k1 = 0.25_f32;
                let a1_1 = 1.0 / (1.0 + g1 * (g1 + k1));
                let a2_1 = g1 * a1_1;
                let a3_1 = g1 * a2_1;
                let v3_1 = reed_sat - voice.formant_vox_bpf1.1;
                let v1_1 = a1_1 * voice.formant_vox_bpf1.0 + a2_1 * v3_1;
                let v2_1 = voice.formant_vox_bpf1.1 + a2_1 * voice.formant_vox_bpf1.0 + a3_1 * v3_1;
                voice.formant_vox_bpf1.0 = if v1_1.is_finite() {
                    2.0 * v1_1 - voice.formant_vox_bpf1.0
                } else {
                    0.0
                };
                voice.formant_vox_bpf1.1 = if v2_1.is_finite() {
                    2.0 * v2_1 - voice.formant_vox_bpf1.1
                } else {
                    0.0
                };

                let g2 = (std::f32::consts::PI * 2100.0_f32.min(nyq) / sr)
                    .tan()
                    .min(2.0);
                let k2 = 0.22_f32;
                let a1_2 = 1.0 / (1.0 + g2 * (g2 + k2));
                let a2_2 = g2 * a1_2;
                let a3_2 = g2 * a2_2;
                let v3_2 = reed_sat - voice.formant_vox_bpf2.1;
                let v1_2 = a1_2 * voice.formant_vox_bpf2.0 + a2_2 * v3_2;
                let v2_2 = voice.formant_vox_bpf2.1 + a2_2 * voice.formant_vox_bpf2.0 + a3_2 * v3_2;
                voice.formant_vox_bpf2.0 = if v1_2.is_finite() {
                    2.0 * v1_2 - voice.formant_vox_bpf2.0
                } else {
                    0.0
                };
                voice.formant_vox_bpf2.1 = if v2_2.is_finite() {
                    2.0 * v2_2 - voice.formant_vox_bpf2.1
                } else {
                    0.0
                };

                let vox_sig = (v1_1 * 0.55 + v1_2 * 0.45) * 0.90;
                voice_out += vox_sig * 0.40;
            }

            // Mix flue/reed audio with initial chiff transient, C/C#-side cathedral windchest panning!
            let final_voice = (voice_out + chiff_signal) * env * (0.5 + 0.5 * vel);
            let pan: f32 = if voice.note % 2 == 0 {
                -self.chest_width
            } else {
                self.chest_width
            };
            mix_left += final_voice * ((1.0_f32 - pan) * 0.5).sqrt();
            mix_right += final_voice * ((1.0_f32 + pan) * 0.5).sqrt();
        }

        // Soft-limit windchest output BEFORE DC blockers so heavy chords stay zero-mean without hard clipping
        let scaled_l = (mix_left * self.master_gain * 0.65).tanh();
        let scaled_r = (mix_right * self.master_gain * 0.65).tanh();
        let r_dc = (1.0 - TAU * 12.0 / self.sample_rate.max(1) as f32).clamp(0.98, 0.9995);
        let dc_out_l = scaled_l - self.dc_x1 + r_dc * self.dc_y1;
        self.dc_x1 = scaled_l;
        self.dc_y1 = if dc_out_l.is_finite() { dc_out_l } else { 0.0 };
        let dc_out_r = scaled_r - self.dc_x1_r + r_dc * self.dc_y1_r;
        self.dc_x1_r = scaled_r;
        self.dc_y1_r = if dc_out_r.is_finite() { dc_out_r } else { 0.0 };
        let clean_l = self.dc_y1.clamp(-1.0, 1.0);
        let clean_r = self.dc_y1_r.clamp(-1.0, 1.0);
        (clean_l, clean_r)
    }
}

use crate::traits::SignalProcessor;

impl SignalProcessor for PipeOrgan {
    fn name(&self) -> &str {
        "PipeOrgan"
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
            let (l, r) = self.process_sample();
            let in_l = inputs
                .first()
                .and_then(|c| c.get(i).copied())
                .unwrap_or(0.0);
            let in_r = inputs
                .get(1)
                .or_else(|| inputs.first())
                .and_then(|c| c.get(i).copied())
                .unwrap_or(0.0);
            if outputs.len() >= 2 {
                if i < outputs[0].len() {
                    outputs[0][i] = (in_l + l).clamp(-1.0, 1.0);
                }
                if i < outputs[1].len() {
                    outputs[1][i] = (in_r + r).clamp(-1.0, 1.0);
                }
            } else if !outputs.is_empty() && i < outputs[0].len() {
                outputs[0][i] = (in_l + (l + r) * 0.5).clamp(-1.0, 1.0);
            }
        }
    }
}

/// AudioNode wrapper for Pipe Organ generator.
#[derive(Debug)]
pub struct PipeOrganNode {
    pub organ: PipeOrgan,
}

impl PipeOrganNode {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            organ: PipeOrgan::new(sample_rate),
        }
    }
}

impl AudioNode for PipeOrganNode {
    fn name(&self) -> &str {
        "PipeOrganNode"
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
                self.organ
                    .note_on_with_freq(note, velocity, ctx.note_to_hz(note as i32));
            }
            NodeEvent::NoteOff { note } => self.organ.note_off(note),
            NodeEvent::SetParam { id: 0, value } => self.organ.master_gain = value.clamp(0.0, 2.0),
            NodeEvent::SetParam { id: 1, value } => {
                self.organ.cutup_ratio = value.clamp(0.15, 0.50)
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.organ.chiff_duration_ms = value.clamp(5.0, 80.0);
            }
            NodeEvent::SetParam { id: 3, value } => {
                self.organ.tracker_speed = value.clamp(0.5, 2.0);
            }
            NodeEvent::SetParam { id: 4, value } => {
                self.organ.set_tremulant_depth(value);
            }
            NodeEvent::SetParam { id: 5, value } => {
                self.organ.set_tremulant_rate_hz(value);
            }
            NodeEvent::SetParam { id: 6, value } => {
                self.organ.set_profile(PipeOrganProfile::from_param(value));
            }
            NodeEvent::SetParam { id: 7, value } => {
                self.organ.chest_width = value.clamp(0.0, 1.0);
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
        self.organ.process_block(inputs, outputs, ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::allocator::AllocGuard;

    #[test]
    fn test_pipe_organ_stops_bitmask_round_trip() {
        let stops = PipeOrganStops {
            principal_8: true,
            bourdon_16: false,
            octave_4: true,
            flute_4: false,
            super_octave_2: true,
            mixture_iv: false,
            trompette_8: true,
            vox_humana_8: true,
        };
        let mask = stops.to_bitmask();
        let decoded = PipeOrganStops::from_bitmask(mask);
        assert_eq!(stops, decoded);
        assert_eq!(stops.active_rank_count(), 5);
    }

    #[test]
    fn test_pipe_organ_zero_heap_allocation_under_alloc_guard() {
        let mut organ = PipeOrgan::new(48000);
        organ.note_on(60, 0.9);
        organ.note_on(64, 0.85);
        organ.note_on(67, 0.85);

        // Run audio loop under AllocGuard to verify zero heap allocation
        let _guard = AllocGuard::new();
        for _ in 0..1024 {
            let (l, r) = organ.process_sample();
            assert!(l.is_finite());
            assert!(r.is_finite());
        }
    }

    #[test]
    fn test_pipe_organ_stopped_pipe_odd_harmonics_dominance() {
        let mut organ = PipeOrgan::new(48000);
        // Only activate Bourdon 16' (stopped pipe)
        organ.stops = PipeOrganStops {
            principal_8: false,
            bourdon_16: true,
            octave_4: false,
            flute_4: false,
            super_octave_2: false,
            mixture_iv: false,
            trompette_8: false,
            vox_humana_8: false,
        };
        organ.note_on(60, 1.0);

        // Warm up and collect samples
        for _ in 0..5000 {
            organ.process_sample();
        }

        let n = 2048;
        let mut buf = Vec::with_capacity(n);
        for _ in 0..n {
            buf.push(organ.process_sample().0);
        }

        // Discrete Fourier transform to check fundamental (odd) vs 2nd harmonic (even)
        // Bourdon 16' on note 60 (C4 = 261.63 Hz) sounds at C3 (130.81 Hz).
        let f1 = 130.8128;
        let f2 = 261.6256;
        let f3 = 392.4384;

        let compute_dft_mag = |target_f: f32| -> f32 {
            let mut re = 0.0f32;
            let mut im = 0.0f32;
            for (t, &s) in buf.iter().enumerate() {
                let angle = TAU * target_f * (t as f32 / 48000.0);
                re += s * angle.cos();
                im -= s * angle.sin();
            }
            (re * re + im * im).sqrt() / n as f32
        };

        let mag_f1 = compute_dft_mag(f1); // Odd (fundamental)
        let mag_f2 = compute_dft_mag(f2); // Even (2nd harmonic)
        let mag_f3 = compute_dft_mag(f3); // Odd (3rd harmonic)

        assert!(
            mag_f1 > 0.1,
            "Bourdon fundamental must be strong, mag_f1={}",
            mag_f1
        );
        assert!(
            mag_f3 > 0.01,
            "Bourdon 3rd harmonic must be present, mag_f3={}",
            mag_f3
        );
        assert!(
            mag_f1 > mag_f2 * 3.0,
            "Stopped pipe odd harmonics must dominate even harmonics! mag_f1={}, mag_f2={}",
            mag_f1,
            mag_f2
        );
    }

    #[test]
    fn test_sprint40_pipe_organ_tremulant_profiles_chest_width_and_zero_alloc() {
        use summoner_core::node::NodeEvent;
        let sr = 48_000u32;
        let ctx = ProcessContext::new(sr, 120.0, 0);

        let render_chord = |profile_id: f32, width: f32, trem: f32| -> (Vec<f32>, Vec<f32>) {
            let mut node = PipeOrganNode::new(sr);
            let mut l = [0.0f32; 256];
            let mut r = [0.0f32; 256];
            let mut out_l = Vec::with_capacity(32 * 256);
            let mut out_r = Vec::with_capacity(32 * 256);
            let _guard = AllocGuard::new();
            node.handle_event(
                &NodeEvent::SetParam {
                    id: 6,
                    value: profile_id,
                },
                &ctx,
            );
            node.handle_event(
                &NodeEvent::SetParam {
                    id: 7,
                    value: width,
                },
                &ctx,
            );
            node.handle_event(&NodeEvent::SetParam { id: 4, value: trem }, &ctx);
            node.handle_event(&NodeEvent::SetParam { id: 5, value: 6.0 }, &ctx);
            for note in [60u8, 64, 67] {
                node.handle_event(
                    &NodeEvent::NoteOn {
                        note,
                        velocity: 0.85,
                    },
                    &ctx,
                );
            }
            for _ in 0..32 {
                l.fill(0.0);
                r.fill(0.0);
                node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
                for (&a, &b) in l.iter().zip(&r) {
                    assert!(a.is_finite() && b.is_finite());
                    out_l.push(a);
                    out_r.push(b);
                }
            }
            (out_l, out_r)
        };

        let (ml, mr) = render_chord(0.0, 0.0, 0.0);
        let mono_diff = ml
            .iter()
            .zip(&mr)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(
            mono_diff < 1e-4,
            "expected mono at width=0.0, got {mono_diff}"
        );

        let (wl, wr) = render_chord(0.0, 0.85, 0.0);
        let wide_diff = wl
            .iter()
            .zip(&wr)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(
            wide_diff > 0.05,
            "expected wide stereo at width=0.85, got {wide_diff}"
        );

        let (tl, _) = render_chord(0.0, 0.42, 0.45);
        let (nl, _) = render_chord(0.0, 0.42, 0.0);
        let trem_diff = (tl
            .iter()
            .zip(&nl)
            .map(|(&a, &b)| ((a - b) as f64).powi(2))
            .sum::<f64>()
            / tl.len() as f64)
            .sqrt();
        assert!(trem_diff > 1e-3, "tremulant diff too small: {trem_diff}");

        for pid in 0..=5 {
            let (pl, pr) = render_chord(pid as f32, 0.42, 0.0);
            let n = pl.len() as f64;
            let rms = (pl
                .iter()
                .zip(&pr)
                .map(|(&a, &b)| (0.5 * (a + b) as f64).powi(2))
                .sum::<f64>()
                / n)
                .sqrt();
            let dc = (pl[1024..]
                .iter()
                .zip(&pr[1024..])
                .map(|(&a, &b)| 0.5 * (a + b) as f64)
                .sum::<f64>()
                / (pl.len() - 1024) as f64)
                .abs();
            assert!(rms > 0.02, "PipeOrgan profile {pid} RMS too low: {rms}");
            assert!(dc < 0.002, "PipeOrgan profile {pid} |DC| too high: {dc}");
        }
    }
}
