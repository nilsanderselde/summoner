// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Pitch-accurate sympathetic open-string bank, key-release damper resonance bloom,
//! and binaural player/audience microphone perspective for `ConcertGrandPiano`.
//! Zero heap allocations in all audio-thread methods.

use crate::bowed_string::BodyResonatorMode;

/// Compute Railsback-stretched frequency for a MIDI key matching `GrandPianoVoice::init_for_note`.
#[inline]
fn stretched_midi_hz(note: u8) -> f32 {
    let stretch_cents = if note < 60 {
        -22.0 * ((60.0 - note as f32) / 39.0).powi(2)
    } else {
        36.0 * ((note as f32 - 60.0) / 48.0).powf(2.1)
    };
    440.0 * 2.0_f32.powf((note as f32 - 69.0 + stretch_cents * 0.01) / 12.0)
}

/// 24-resonator sympathetic open-string harmonic bank (`C3..B3` + `C4..B4`, Railsback-tuned).
///
/// Tracks per-pitch-class damper openness from held/sostenuto keys and continuous sustain
/// half-pedaling, plus a transient key-release damper resonance bloom.
#[derive(Debug, Clone)]
pub struct SympatheticStringBank {
    modes_low: [BodyResonatorMode; 12],
    modes_high: [BodyResonatorMode; 12],
    damper_body_mode: BodyResonatorMode,
    openness: [f32; 12],
    release_bloom_env: f32,
    bloom_lp: f32,
    prng: u32,
    sample_rate: u32,
}

impl Default for SympatheticStringBank {
    fn default() -> Self {
        Self::new(48_000)
    }
}

impl SympatheticStringBank {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8_000);
        let modes_low = std::array::from_fn(|pc| {
            let hz = stretched_midi_hz(48 + pc as u8);
            BodyResonatorMode::new(hz, 220.0, 1.0, sr)
        });
        let modes_high = std::array::from_fn(|pc| {
            let hz = stretched_midi_hz(60 + pc as u8);
            BodyResonatorMode::new(hz, 260.0, 0.72, sr)
        });
        Self {
            modes_low,
            modes_high,
            damper_body_mode: BodyResonatorMode::new(240.0, 4.0, 1.0, sr),
            openness: [0.0; 12],
            release_bloom_env: 0.0,
            bloom_lp: 0.0,
            prng: 0x6C8E_9CF5,
            sample_rate: sr,
        }
    }

    /// Inject key-release felt damper contact energy into the sympathetic bloom envelope.
    #[inline]
    pub fn notify_key_release(&mut self, residual_energy: f32, damper_resonance: f32) {
        if damper_resonance > 1e-4 && residual_energy > 1e-6 {
            let bump = residual_energy.clamp(0.05, 0.75) * damper_resonance.clamp(0.0, 1.0);
            self.release_bloom_env = (self.release_bloom_env + bump).min(0.95);
        }
    }

    /// Step the sympathetic string bank by one sample, returning `(left, right)`.
    #[inline]
    pub fn step(
        &mut self,
        bridge_force: f32,
        sustain_pedal: f32,
        held_pc_mask: u16,
        sympathetic_mix: f32,
        damper_resonance: f32,
    ) -> (f32, f32) {
        if sympathetic_mix <= 1e-6 && damper_resonance <= 1e-6 {
            return (0.0, 0.0);
        }
        let sr = self.sample_rate.max(8_000) as f32;
        let open_slew = 1.0 / (0.018 * sr).max(1.0);
        let pedal = sustain_pedal.clamp(0.0, 1.0);

        let bloom_decay = (1.0 - 1.0 / (0.065 * sr).max(1.0)).clamp(0.95, 0.9998);
        self.release_bloom_env *= bloom_decay;
        if self.release_bloom_env < 1e-6 {
            self.release_bloom_env = 0.0;
        }

        let bloom_ac = if self.release_bloom_env > 1e-5 && damper_resonance > 1e-4 {
            let mut x = self.prng;
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            self.prng = x;
            let wn = ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0;
            // Band-limited felt-contact AC excitation (no DC!)
            self.bloom_lp = 0.72 * self.bloom_lp + 0.28 * wn;
            self.bloom_lp * self.release_bloom_env * damper_resonance.clamp(0.0, 1.0)
        } else {
            self.bloom_lp = 0.0;
            0.0
        };
        let body_bloom = if self.release_bloom_env > 1e-5 && damper_resonance > 1e-4 {
            self.damper_body_mode.step(bloom_ac) * 1.8
        } else {
            0.0
        };
        let exc = bridge_force * 0.18;
        let mut symp_l = 0.0f32;
        let mut symp_r = 0.0f32;

        for pc in 0..12 {
            let target = if (held_pc_mask & (1u16 << pc)) != 0 {
                1.0
            } else {
                pedal
            };
            let o = self.openness[pc];
            let next_o = if o < target {
                (o + open_slew * 3.0).min(target)
            } else if o > target {
                (o - open_slew).max(target)
            } else {
                o
            };
            self.openness[pc] = next_o;

            if next_o < 1e-4 && self.release_bloom_env < 1e-5 {
                continue;
            }
            let drive = exc * next_o
                + bridge_force * (self.release_bloom_env * damper_resonance * 0.35)
                + bloom_ac;
            let wt = next_o.max(if self.release_bloom_env > 1e-5 {
                damper_resonance.clamp(0.0, 1.0)
            } else {
                0.0
            });
            let v = (self.modes_low[pc].step(drive) + self.modes_high[pc].step(drive) * 0.55) * wt;
            let pan = (pc as f32 / 11.0) * 1.10 - 0.55;
            symp_l += v * ((1.0 - pan) * 0.5).sqrt();
            symp_r += v * ((1.0 + pan) * 0.5).sqrt();
        }

        let gain = (sympathetic_mix.max(damper_resonance * 0.55) * 0.24).clamp(0.0, 0.45);
        (
            (symp_l * gain + body_bloom * 0.92).clamp(-1.5, 1.5),
            (symp_r * gain + body_bloom * 1.08).clamp(-1.5, 1.5),
        )
    }

    #[inline]
    pub fn is_quiet(&self) -> bool {
        self.release_bloom_env < 1e-5 && self.openness.iter().all(|&o| o < 1e-4)
    }

    pub fn reset(&mut self) {
        for m in &mut self.modes_low {
            m.reset();
        }
        for m in &mut self.modes_high {
            m.reset();
        }
        self.damper_body_mode.reset();
        self.openness.fill(0.0);
        self.release_bloom_env = 0.0;
        self.bloom_lp = 0.0;
        self.prng = 0x6C8E_9CF5;
    }
}

/// Continuous binaural player (`0.0`) <-> concert-hall audience (`1.0`) microphone perspective.
///
/// Exact bypass at `perspective <= 1e-6` preserves bit-exact golden regression hashes.
#[derive(Debug, Clone)]
pub struct BinauralPerspective {
    itd_l: [f32; 32],
    itd_r: [f32; 32],
    itd_idx: usize,
    air_lp_l: f32,
    air_lp_r: f32,
    sample_rate: u32,
}

impl Default for BinauralPerspective {
    fn default() -> Self {
        Self::new(48_000)
    }
}

impl BinauralPerspective {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            itd_l: [0.0; 32],
            itd_r: [0.0; 32],
            itd_idx: 0,
            air_lp_l: 0.0,
            air_lp_r: 0.0,
            sample_rate: sample_rate.max(8_000),
        }
    }

    /// Transform close player-perspective stereo `(player_l, player_r)` into blended audience field.
    #[inline]
    pub fn process(
        &mut self,
        player_l: f32,
        player_r: f32,
        fdn_l: f32,
        fdn_r: f32,
        perspective: f32,
    ) -> (f32, f32) {
        if perspective <= 1e-6 {
            return (player_l, player_r);
        }
        let p = perspective.clamp(0.0, 1.0);
        // Open-lid concert-hall reflection reverses bass/treble orientation relative to player bench
        let raw_aud_l = 0.22 * player_l + 0.78 * player_r;
        let raw_aud_r = 0.78 * player_l + 0.22 * player_r;

        let sr = self.sample_rate.max(8_000) as f32;
        let alpha = (std::f32::consts::TAU * 6200.0 / sr).clamp(0.15, 0.85);
        self.air_lp_l += alpha * (raw_aud_l - self.air_lp_l);
        self.air_lp_r += alpha * (raw_aud_r - self.air_lp_r);

        self.itd_l[self.itd_idx] = self.air_lp_l;
        self.itd_r[self.itd_idx] = self.air_lp_r;
        let itd_samples = ((0.000_42 * sr).round() as usize).clamp(1, 30);
        let r_delayed = self.itd_r[(self.itd_idx + 32 - itd_samples) & 31];
        self.itd_idx = (self.itd_idx + 1) & 31;

        let aud_l = self.air_lp_l * 0.86 + fdn_r * 0.16;
        let aud_r = r_delayed * 0.86 + fdn_l * 0.16;

        (
            player_l * (1.0 - p) + aud_l * p,
            player_r * (1.0 - p) + aud_r * p,
        )
    }

    pub fn reset(&mut self) {
        self.itd_l = [0.0; 32];
        self.itd_r = [0.0; 32];
        self.itd_idx = 0;
        self.air_lp_l = 0.0;
        self.air_lp_r = 0.0;
    }
}
