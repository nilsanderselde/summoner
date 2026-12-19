// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// AGPLv3 License

//! Wavetable and SIMD polyphonic wavetable oscillators.

use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

pub const WAVETABLE_SIZE: usize = 2048;

/// Wavetable oscillator supporting dual-table morphing (Step 472, 475).
#[derive(Debug, Clone)]
pub struct OscWavetable {
    pub frequency: f32,
    pub phase: f32,
    pub table: std::sync::Arc<[f32; WAVETABLE_SIZE]>,
    pub table2: Option<std::sync::Arc<[f32; WAVETABLE_SIZE]>>,
    pub morph: f32,
    pub amplitude: f32,
    smoothed_amp: f32,
    has_processed: bool,
}

impl OscWavetable {
    pub fn new(frequency: f32, table: std::sync::Arc<[f32; WAVETABLE_SIZE]>) -> Self {
        Self {
            frequency,
            phase: 0.0,
            table,
            table2: None,
            morph: 0.0,
            amplitude: 1.0,
            smoothed_amp: 1.0,
            has_processed: false,
        }
    }

    pub fn with_table2(
        mut self,
        table2: std::sync::Arc<[f32; WAVETABLE_SIZE]>,
        morph: f32,
    ) -> Self {
        self.table2 = Some(table2);
        self.morph = morph;
        self
    }

    pub fn default_sine() -> std::sync::Arc<[f32; WAVETABLE_SIZE]> {
        let mut data = [0.0f32; WAVETABLE_SIZE];
        for (i, val) in data.iter_mut().enumerate().take(WAVETABLE_SIZE) {
            *val = (2.0 * std::f32::consts::PI * i as f32 / WAVETABLE_SIZE as f32).sin();
        }
        std::sync::Arc::new(data)
    }

    pub fn default_saw() -> std::sync::Arc<[f32; WAVETABLE_SIZE]> {
        let mut data = [0.0f32; WAVETABLE_SIZE];
        for (i, val) in data.iter_mut().enumerate().take(WAVETABLE_SIZE) {
            *val = 2.0 * (i as f32 / WAVETABLE_SIZE as f32) - 1.0;
        }
        std::sync::Arc::new(data)
    }

    pub fn default_square() -> std::sync::Arc<[f32; WAVETABLE_SIZE]> {
        let mut data = [0.0f32; WAVETABLE_SIZE];
        for (i, val) in data.iter_mut().enumerate().take(WAVETABLE_SIZE) {
            *val = if i < WAVETABLE_SIZE / 2 { 1.0 } else { -1.0 };
        }
        std::sync::Arc::new(data)
    }

    pub fn default_triangle() -> std::sync::Arc<[f32; WAVETABLE_SIZE]> {
        let mut data = [0.0f32; WAVETABLE_SIZE];
        for (i, val) in data.iter_mut().enumerate().take(WAVETABLE_SIZE) {
            let phase = i as f32 / WAVETABLE_SIZE as f32;
            *val = 2.0 * (2.0 * (phase - (phase + 0.5).floor())).abs() - 1.0;
        }
        std::sync::Arc::new(data)
    }

    pub fn trigger(&mut self, note: u8, ctx: &ProcessContext) {
        self.frequency = ctx.note_to_hz(note as i32);
    }

    pub fn process_sample(&mut self, sample_rate: u32) -> f32 {
        if sample_rate == 0 {
            return 0.0;
        }
        let index_float = self.phase * (WAVETABLE_SIZE as f32);
        let idx0 = index_float.floor() as usize % WAVETABLE_SIZE;
        let idx1 = (idx0 + 1) % WAVETABLE_SIZE;
        let frac = index_float - index_float.floor();

        let s1 = self.table[idx0] * (1.0 - frac) + self.table[idx1] * frac;
        let val = if let Some(ref t2) = self.table2 {
            let morph_clamped = self.morph.clamp(0.0, 1.0);
            let s2 = t2[idx0] * (1.0 - frac) + t2[idx1] * frac;
            s1 * (1.0 - morph_clamped) + s2 * morph_clamped
        } else {
            s1
        };

        let dt = self.frequency / sample_rate as f32;
        self.phase = (self.phase + dt) % 1.0;
        val
    }
}

impl SignalProcessor for OscWavetable {
    fn name(&self) -> &str {
        "OscWavetable"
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
                if !self.has_processed {
                    self.smoothed_amp = 0.0;
                }
                self.trigger(note, ctx);
                self.amplitude = velocity;
            }
            NodeEvent::NoteOff { .. } => {
                self.amplitude = 0.0;
                if !self.has_processed {
                    self.smoothed_amp = 0.0;
                }
            }
            NodeEvent::SetParam { id: 0, value } => self.frequency = value,
            NodeEvent::SetParam { id: 1, value } => self.morph = value.clamp(0.0, 1.0),
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process_block(
        &mut self,
        _inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if ctx.sample_rate == 0 || outputs.is_empty() {
            return;
        }
        let num_samples = outputs[0].len();
        let slew = 1.0 / (0.0035 * ctx.sample_rate.max(8000) as f32);
        for i in 0..num_samples {
            let diff = self.amplitude - self.smoothed_amp;
            if diff.abs() <= slew {
                self.smoothed_amp = self.amplitude;
            } else {
                self.smoothed_amp += slew.copysign(diff);
            }
            let val = self.process_sample(ctx.sample_rate) * self.smoothed_amp;
            for out_ch in outputs.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = val;
                }
            }
        }
        self.has_processed = true;
    }
}

/// Renders a 2048-sample wavetable from an input sample buffer, normalized to 1.0 peak (Step 471).
pub fn render_buffer_to_wavetable(samples: &[f32]) -> std::sync::Arc<[f32; WAVETABLE_SIZE]> {
    let mut table = [0.0f32; WAVETABLE_SIZE];
    if samples.is_empty() {
        return std::sync::Arc::new(table);
    }
    let len = samples.len();
    let mut max_abs = 1e-6f32;
    for (i, val_ref) in table.iter_mut().enumerate().take(WAVETABLE_SIZE) {
        let src_idx = (i * len) / WAVETABLE_SIZE;
        let val = samples[src_idx.min(len - 1)];
        *val_ref = val;
        if val.abs() > max_abs {
            max_abs = val.abs();
        }
    }
    for val_ref in table.iter_mut().take(WAVETABLE_SIZE) {
        *val_ref /= max_abs;
    }
    std::sync::Arc::new(table)
}

pub const DEFAULT_MAX_VOICES: usize = 16;

/// Voice state for the SIMD Polyphonic Wavetable Oscillator (Step 1261).
#[derive(Debug, Clone)]
pub struct SimdPolyVoice {
    pub note: u8,
    pub frequency: f32,
    pub velocity: f32,
    pub phase: f32,
    pub active: bool,
    pub releasing: bool,
    pub env_level: f32,
    pub age: u64,
}

impl SimdPolyVoice {
    pub fn new() -> Self {
        Self {
            note: 0,
            frequency: 440.0,
            velocity: 0.0,
            phase: 0.0,
            active: false,
            releasing: false,
            env_level: 0.0,
            age: 0,
        }
    }
}

impl Default for SimdPolyVoice {
    fn default() -> Self {
        Self::new()
    }
}

/// SIMD-accelerated polyphonic wavetable oscillator with dynamic anti-aliasing interpolation (Step 1261).
#[derive(Debug, Clone)]
pub struct SimdPolyWavetableOscillator {
    pub sample_rate: u32,
    pub max_voices: usize,
    pub voices: Vec<SimdPolyVoice>,
    pub table: std::sync::Arc<[f32; WAVETABLE_SIZE]>,
    pub table2: Option<std::sync::Arc<[f32; WAVETABLE_SIZE]>>,
    pub morph: f32,
    pub release_decay_rate: f32,
    pub attack_rate: f32,
    pub age_counter: u64,
}

impl SimdPolyWavetableOscillator {
    pub fn new(sample_rate: u32) -> Self {
        let max_voices = DEFAULT_MAX_VOICES;
        let mut voices = Vec::with_capacity(max_voices);
        for _ in 0..max_voices {
            voices.push(SimdPolyVoice::new());
        }
        Self {
            sample_rate,
            max_voices,
            voices,
            table: OscWavetable::default_sine(),
            table2: None,
            morph: 0.0,
            release_decay_rate: 0.999,
            attack_rate: 0.1,
            age_counter: 0,
        }
    }

    pub fn with_table(mut self, table: std::sync::Arc<[f32; WAVETABLE_SIZE]>) -> Self {
        self.table = table;
        self
    }

    pub fn with_table2(
        mut self,
        table2: std::sync::Arc<[f32; WAVETABLE_SIZE]>,
        morph: f32,
    ) -> Self {
        self.table2 = Some(table2);
        self.morph = morph.clamp(0.0, 1.0);
        self
    }

    pub fn set_morph(&mut self, morph: f32) {
        self.morph = morph.clamp(0.0, 1.0);
    }

    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        self.sample_rate = sample_rate;
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        let freq = 440.0 * 2.0f32.powf((note as f32 - 69.0) / 12.0);
        self.note_on_with_freq(note, velocity, freq);
    }

    pub fn note_on_with_freq(&mut self, note: u8, velocity: f32, freq: f32) {
        self.age_counter += 1;

        // Try to find an inactive voice first
        if let Some(voice) = self.voices.iter_mut().find(|v| !v.active) {
            voice.note = note;
            voice.frequency = freq;
            voice.velocity = velocity.clamp(0.0, 1.0);
            voice.phase = 0.0;
            voice.active = true;
            voice.releasing = false;
            voice.env_level = 0.0;
            voice.age = self.age_counter;
            return;
        }

        // Voice stealing: steal oldest voice
        if let Some(oldest) = self.voices.iter_mut().min_by_key(|v| v.age) {
            oldest.note = note;
            oldest.frequency = freq;
            oldest.velocity = velocity.clamp(0.0, 1.0);
            oldest.phase = 0.0;
            oldest.active = true;
            oldest.releasing = false;
            oldest.env_level = 0.0;
            oldest.age = self.age_counter;
        }
    }

    pub fn note_off(&mut self, note: u8) {
        for voice in self
            .voices
            .iter_mut()
            .filter(|v| v.active && v.note == note)
        {
            voice.releasing = true;
        }
    }

    pub fn all_notes_off(&mut self) {
        for voice in self.voices.iter_mut() {
            if voice.active {
                voice.releasing = true;
            }
        }
    }

    pub fn active_voice_count(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    /// Evaluates dynamic anti-aliasing wavetable interpolation for a single voice phase and frequency.
    pub fn interpolate_voice_sample(&self, phase: f32, frequency: f32) -> f32 {
        Self::interpolate_wavetable_sample(
            &self.table,
            self.table2.as_deref(),
            self.morph,
            self.sample_rate,
            phase,
            frequency,
        )
    }

    /// Evaluates dynamic anti-aliasing wavetable interpolation given explicit table references.
    pub fn interpolate_wavetable_sample(
        table: &[f32; WAVETABLE_SIZE],
        table2: Option<&[f32; WAVETABLE_SIZE]>,
        morph: f32,
        sample_rate: u32,
        phase: f32,
        frequency: f32,
    ) -> f32 {
        if sample_rate == 0 {
            return 0.0;
        }

        let dt = frequency / sample_rate as f32;
        let index_float = phase * (WAVETABLE_SIZE as f32);
        let idx0 = index_float.floor() as usize % WAVETABLE_SIZE;
        let idx_prev = (idx0 + WAVETABLE_SIZE - 1) % WAVETABLE_SIZE;
        let idx1 = (idx0 + 1) % WAVETABLE_SIZE;
        let idx2 = (idx0 + 2) % WAVETABLE_SIZE;
        let frac = index_float - index_float.floor();

        // 4-point Hermite cubic interpolation for table 1
        let y0 = table[idx_prev];
        let y1 = table[idx0];
        let y2 = table[idx1];
        let y3 = table[idx2];

        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        let cubic1 = ((c3 * frac + c2) * frac + c1) * frac + c0;

        // Dynamic anti-aliasing interpolation parameter based on phase increment dt vs Nyquist threshold
        let aa_blend = (1.0 - (dt * WAVETABLE_SIZE as f32 * 1.5)).clamp(0.0, 1.0);
        let linear1 = y1 * (1.0 - frac) + y2 * frac;
        let s1 = aa_blend * cubic1 + (1.0 - aa_blend) * linear1;

        if let Some(t2) = table2 {
            let y0_2 = t2[idx_prev];
            let y1_2 = t2[idx0];
            let y2_2 = t2[idx1];
            let y3_2 = t2[idx2];

            let c0_2 = y1_2;
            let c1_2 = 0.5 * (y2_2 - y0_2);
            let c2_2 = y0_2 - 2.5 * y1_2 + 2.0 * y2_2 - 0.5 * y3_2;
            let c3_2 = 0.5 * (y3_2 - y0_2) + 1.5 * (y1_2 - y2_2);
            let cubic2 = ((c3_2 * frac + c2_2) * frac + c1_2) * frac + c0_2;

            let linear2 = y1_2 * (1.0 - frac) + y2_2 * frac;
            let s2 = aa_blend * cubic2 + (1.0 - aa_blend) * linear2;

            let morph_clamped = morph.clamp(0.0, 1.0);
            s1 * (1.0 - morph_clamped) + s2 * morph_clamped
        } else {
            s1
        }
    }

    /// Process a single audio frame across all active polyphonic voices using SIMD vectorization.
    pub fn process_sample(&mut self) -> f32 {
        if self.sample_rate == 0 {
            return 0.0;
        }

        // Collect indices of active voices without heap allocation
        let mut active_indices = [0usize; DEFAULT_MAX_VOICES];
        let mut num_active = 0;
        for (idx, voice) in self.voices.iter().enumerate().take(DEFAULT_MAX_VOICES) {
            if voice.active {
                active_indices[num_active] = idx;
                num_active += 1;
            }
        }

        if num_active == 0 {
            return 0.0;
        }

        let active_slice = &active_indices[..num_active];

        let t1_ref = &self.table;
        let t2_ref = self.table2.as_deref();
        let morph_val = self.morph;
        let sr = self.sample_rate;

        let mut mix_sample = 0.0f32;

        // Process in SIMD 4-wide batches
        let (chunks, remainder) = active_slice.as_chunks::<4>();

        for chunk in chunks {
            // Pack voice parameters into arrays for SIMD processing
            let mut phases_arr = [0.0f32; 4];
            let mut freqs_arr = [0.0f32; 4];
            let mut gains_arr = [0.0f32; 4];

            for b in 0..4 {
                let v = &self.voices[chunk[b]];
                phases_arr[b] = v.phase;
                freqs_arr[b] = v.frequency;
                gains_arr[b] = v.env_level;
            }

            use wide::f32x4;
            let phases_v = f32x4::new(phases_arr);
            let dts_v = f32x4::new([
                freqs_arr[0] / sr as f32,
                freqs_arr[1] / sr as f32,
                freqs_arr[2] / sr as f32,
                freqs_arr[3] / sr as f32,
            ]);
            let gains_v = f32x4::new(gains_arr);

            // Compute voice sample for each voice in batch
            let mut samples_arr = [0.0f32; 4];
            for b in 0..4 {
                samples_arr[b] = Self::interpolate_wavetable_sample(
                    t1_ref,
                    t2_ref,
                    morph_val,
                    sr,
                    phases_arr[b],
                    freqs_arr[b],
                );
            }

            let samples_v = f32x4::new(samples_arr);
            let out_v = samples_v * gains_v;
            let out_arr = out_v.to_array();

            mix_sample += out_arr[0] + out_arr[1] + out_arr[2] + out_arr[3];

            // Advance voice phases using SIMD
            let next_phases_v = phases_v + dts_v;
            let next_phases = next_phases_v.to_array();

            for b in 0..4 {
                let v = &mut self.voices[chunk[b]];
                v.phase = next_phases[b] % 1.0;
            }
        }

        // Process scalar remainder
        for &idx in remainder {
            let v = &mut self.voices[idx];
            let s = Self::interpolate_wavetable_sample(
                t1_ref,
                t2_ref,
                morph_val,
                sr,
                v.phase,
                v.frequency,
            );
            mix_sample += s * v.env_level;

            let dt = v.frequency / sr as f32;
            v.phase = (v.phase + dt) % 1.0;
        }

        // Update voice envelopes and release state
        for voice in self.voices.iter_mut().filter(|v| v.active) {
            if voice.releasing {
                voice.env_level *= self.release_decay_rate;
                if voice.env_level < 1e-4 {
                    voice.active = false;
                    voice.releasing = false;
                    voice.env_level = 0.0;
                }
            } else {
                voice.env_level = (voice.env_level + self.attack_rate).min(voice.velocity);
            }
        }

        mix_sample
    }
}

impl SignalProcessor for SimdPolyWavetableOscillator {
    fn name(&self) -> &str {
        "SimdPolyWavetableOscillator"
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
                self.note_on_with_freq(note, velocity, ctx.note_to_hz(note as i32));
            }
            NodeEvent::NoteOff { note } => {
                self.note_off(note);
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.set_morph(value);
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
        if ctx.sample_rate == 0 || outputs.is_empty() {
            return;
        }
        self.set_sample_rate(ctx.sample_rate);
        let num_samples = outputs[0].len();
        for i in 0..num_samples {
            let val = self.process_sample();
            for out_ch in outputs.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = val;
                }
            }
        }
    }
}
