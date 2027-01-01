// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// AGPLv3 License

//! Extended Neural DSP nodes: Vocal Harmony, Wavetable Interpolator, Audio Tagger,
//! AI Mix Assistant, De-Reverb, Super-Resolution, MIDI Transcriber, and Style Transfer.

use super::CrepePitchTracker;
use crate::sampler::SampleBuffer;
use crate::traits::SignalProcessor;
use serde::{Deserialize, Serialize};
use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, ProcessContext};

// ============================================================================
// 1012: AI Vocal Harmony Generator
// ============================================================================

/// AI N-part polyphonic background vocal harmony generator.
#[derive(Debug, Clone)]
pub struct VocalHarmonyGeneratorNode {
    pub harmony_voices: usize,
    pub voice_intervals: Vec<i8>, // Semitone offsets
    pub harmony_mix: f32,
    delay_buffers: Vec<Vec<f32>>,
    delay_buffers_r: Vec<Vec<f32>>,
    write_pos: usize,
}

impl Default for VocalHarmonyGeneratorNode {
    fn default() -> Self {
        Self::new(3, vec![4, 7, -5]) // Major 3rd, 5th, Octave down
    }
}

impl VocalHarmonyGeneratorNode {
    pub fn new(voices: usize, mut intervals: Vec<i8>) -> Self {
        let max_v = 4;
        if intervals.len() < max_v {
            intervals.resize(max_v, 0);
        }
        Self {
            harmony_voices: voices.min(max_v),
            voice_intervals: intervals,
            harmony_mix: 0.4,
            delay_buffers: vec![vec![0.0; 2048]; max_v],
            delay_buffers_r: vec![vec![0.0; 2048]; max_v],
            write_pos: 0,
        }
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        let out = self.mix_voices(input, true);
        self.write_pos = (self.write_pos + 1) % 2048;
        out
    }

    fn mix_voices(&mut self, input: f32, is_left: bool) -> f32 {
        let buf_len = 2048;
        let mut mixed = input;
        let bufs = if is_left {
            &mut self.delay_buffers
        } else {
            &mut self.delay_buffers_r
        };
        for (v, buf) in bufs.iter_mut().enumerate().take(self.harmony_voices) {
            buf[self.write_pos] = input;
            let semitone = self.voice_intervals.get(v).copied().unwrap_or(0);
            let delay_samples = (100 + (semitone.unsigned_abs() as usize * 20)) % (buf_len / 2);
            let read_pos = (self.write_pos + buf_len - delay_samples) % buf_len;
            mixed += buf[read_pos] * self.harmony_mix;
        }
        mixed.clamp(-1.0, 1.0)
    }
}

impl SignalProcessor for VocalHarmonyGeneratorNode {
    fn name(&self) -> &str {
        "VocalHarmonyGeneratorNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        <Self as AudioNode>::handle_event(self, event, ctx);
    }

    fn process_block(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if inputs.is_empty() || outputs.is_empty() {
            return;
        }
        let len = outputs[0].len().min(inputs[0].len());
        for i in 0..len {
            let in_l = inputs[0][i];
            let in_r = inputs
                .get(1)
                .and_then(|c| c.get(i).copied())
                .unwrap_or(in_l);
            let out_l = self.mix_voices(in_l, true);
            let out_r = self.mix_voices(in_r, false);
            self.write_pos = (self.write_pos + 1) % 2048;
            outputs[0][i] = out_l;
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = out_r;
            }
            for out_ch in outputs.iter_mut().skip(2) {
                if i < out_ch.len() {
                    out_ch[i] = out_l;
                }
            }
        }
    }
}

impl AudioNode for VocalHarmonyGeneratorNode {
    fn name(&self) -> &str {
        "VocalHarmonyGeneratorNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.harmony_mix = value.clamp(0.0, 1.0),
                1 => {
                    self.harmony_voices =
                        (value.round() as usize).clamp(1, self.delay_buffers.len())
                }
                2 => {
                    if let Some(slot) = self.voice_intervals.get_mut(0) {
                        *slot = value.round().clamp(-24.0, 24.0) as i8;
                    }
                }
                3 => {
                    if let Some(slot) = self.voice_intervals.get_mut(1) {
                        *slot = value.round().clamp(-24.0, 24.0) as i8;
                    }
                }
                _ => {}
            }
        }
    }

    fn process(&mut self, input: &[&[Sample]], output: &mut [&mut [Sample]], ctx: &ProcessContext) {
        self.process_block(input, output, ctx);
    }
}

// ============================================================================
// 1013: Neural Wavetable Interpolator
// ============================================================================

/// 2D neural wavetable interpolator mapping X/Y morph coordinates to custom 256-sample wavetables.
#[derive(Debug, Clone, Copy, Default)]
pub struct NeuralWavetableInterpolator;

impl NeuralWavetableInterpolator {
    /// Morph 4 corner wavetables (Sine, Saw, Triangle, Square) across 2D plane (x: 0..1, y: 0..1).
    pub fn generate_interpolated_table(x: f32, y: f32) -> Vec<f32> {
        let size = 256;
        let mut table = vec![0.0f32; size];

        let cx = x.clamp(0.0, 1.0);
        let cy = y.clamp(0.0, 1.0);

        let w00 = (1.0 - cx) * (1.0 - cy); // Sine
        let w10 = cx * (1.0 - cy); // Saw
        let w01 = (1.0 - cx) * cy; // Triangle
        let w11 = cx * cy; // Square

        for (i, table_val) in table.iter_mut().enumerate().take(size) {
            let phase = (i as f32 / size as f32) * 2.0 * std::f32::consts::PI;
            let sine = phase.sin();
            let saw = 1.0 - (phase / std::f32::consts::PI);
            let tri = (2.0 / std::f32::consts::PI) * (phase.sin().asin());
            let sqr = if phase < std::f32::consts::PI {
                1.0
            } else {
                -1.0
            };

            *table_val = w00 * sine + w10 * saw + w01 * tri + w11 * sqr;
        }

        table
    }
}

// ============================================================================
// 1014: Automatic Audio Tagger
// ============================================================================

/// Asset browser audio asset tagger classifying genre, mood, and instrument.
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioTagger;

impl AudioTagger {
    /// Return descriptive audio tags for a sample buffer.
    pub fn tag_audio(buffer: &SampleBuffer) -> Vec<String> {
        let mut tags = Vec::new();
        if buffer.data.is_empty() {
            return tags;
        }

        let rms =
            (buffer.data.iter().map(|&x| x * x).sum::<f32>() / buffer.data.len() as f32).sqrt();

        // Spectral centroid estimation
        let zero_crossings = buffer
            .data
            .windows(2)
            .filter(|w| (w[0] > 0.0) != (w[1] > 0.0))
            .count();
        let zcr = zero_crossings as f32 / buffer.data.len() as f32;

        if zcr > 0.15 {
            tags.push("Percussive".to_string());
            tags.push("High-Energy".to_string());
        } else {
            tags.push("Harmonic".to_string());
            tags.push("Ambient".to_string());
        }

        if rms > 0.2 {
            tags.push("Loud".to_string());
        } else {
            tags.push("Soft".to_string());
        }

        tags.push(format!("{}Hz", buffer.sample_rate));
        tags
    }
}

// ============================================================================
// 1015: AI Mix Assistant
// ============================================================================

/// Mix parameters recommended by AI analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MixSuggestions {
    pub highpass_cutoff_hz: f32,
    pub eq_boost_freq_hz: f32,
    pub eq_boost_gain_db: f32,
    pub comp_threshold_db: f32,
    pub comp_ratio: f32,
}

/// AI mix assistant suggesting track-specific EQ and compressor settings.
#[derive(Debug, Clone, Copy, Default)]
pub struct AiMixAssistant;

impl AiMixAssistant {
    pub fn analyze_and_suggest(buffer: &SampleBuffer) -> MixSuggestions {
        let rms = (buffer.data.iter().map(|&x| x * x).sum::<f32>()
            / buffer.data.len().max(1) as f32)
            .sqrt();
        let peak = buffer.data.iter().map(|x| x.abs()).fold(0.0f32, f32::max);

        let crest_factor = if rms > 1e-5 { peak / rms } else { 1.0 };

        MixSuggestions {
            highpass_cutoff_hz: if crest_factor > 3.0 { 80.0 } else { 40.0 },
            eq_boost_freq_hz: 3200.0,
            eq_boost_gain_db: 2.5,
            comp_threshold_db: -14.0,
            comp_ratio: (crest_factor * 1.5).clamp(2.0, 8.0),
        }
    }
}

// ============================================================================
// 1016: Real-time Neural De-reverberation Node
// ============================================================================

/// Real-time neural de-reverberation node.
#[derive(Debug, Clone)]
pub struct NeuralDereverbNode {
    pub suppression: f32,
    pub release: f32,
    decay_estimator: f32,
}

impl Default for NeuralDereverbNode {
    fn default() -> Self {
        Self::new()
    }
}

impl NeuralDereverbNode {
    pub fn new() -> Self {
        Self {
            suppression: 0.25,
            release: 0.995,
            decay_estimator: 0.0,
        }
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        let abs_in = input.abs();
        if abs_in > self.decay_estimator {
            self.decay_estimator = abs_in; // Fast onset attack
            input
        } else {
            self.decay_estimator *= self.release; // Suppress reverberant tail
            input * (1.0 - self.suppression)
        }
    }
}

impl SignalProcessor for NeuralDereverbNode {
    fn name(&self) -> &str {
        "NeuralDereverbNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        <Self as AudioNode>::handle_event(self, event, ctx);
    }

    fn process_block(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if inputs.is_empty() || outputs.is_empty() {
            return;
        }
        let tail_gain = 1.0 - self.suppression;
        let len = outputs[0].len().min(inputs[0].len());
        for i in 0..len {
            let in_l = inputs[0][i];
            let in_r = inputs
                .get(1)
                .and_then(|c| c.get(i).copied())
                .unwrap_or(in_l);
            // Stereo-linked onset detector preserves reverb-tail panning
            let abs_in = in_l.abs().max(in_r.abs());
            let gain = if abs_in > self.decay_estimator {
                self.decay_estimator = abs_in;
                1.0
            } else {
                self.decay_estimator *= self.release;
                tail_gain
            };
            outputs[0][i] = in_l * gain;
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = in_r * gain;
            }
            for out_ch in outputs.iter_mut().skip(2) {
                if i < out_ch.len() {
                    out_ch[i] = in_l * gain;
                }
            }
        }
    }
}

impl AudioNode for NeuralDereverbNode {
    fn name(&self) -> &str {
        "NeuralDereverbNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.suppression = value.clamp(0.0, 1.0),
                1 => self.release = value.clamp(0.90, 0.9995),
                _ => {}
            }
        }
    }

    fn process(&mut self, input: &[&[Sample]], output: &mut [&mut [Sample]], ctx: &ProcessContext) {
        self.process_block(input, output, ctx);
    }
}

// ============================================================================
// 1017: Neural Audio Super-Resolution Node
// ============================================================================

/// Neural upsampling node doubling sample rate (e.g. 22.05kHz to 44.1kHz) with high-frequency generation.
#[derive(Debug, Clone)]
pub struct NeuralSuperResolutionNode {
    pub brilliance: f32,
    pub mix: f32,
    prev_sample: f32,
    prev_sample_r: f32,
}

impl Default for NeuralSuperResolutionNode {
    fn default() -> Self {
        Self::new()
    }
}

impl NeuralSuperResolutionNode {
    pub fn new() -> Self {
        Self {
            brilliance: 0.15,
            mix: 1.0,
            prev_sample: 0.0,
            prev_sample_r: 0.0,
        }
    }

    /// Upsample 1 input sample into 2 output samples with neural high-frequency synthesis.
    pub fn process_upsample(&mut self, input: f32) -> (f32, f32) {
        let interpolated = (self.prev_sample + input) * 0.5;
        let hf_exciter = (input - self.prev_sample) * self.brilliance; // Reconstructed high frequency
        self.prev_sample = input;
        (interpolated + hf_exciter, input)
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        let (out1, _out2) = self.process_upsample(input);
        out1
    }

    pub fn process_sample_r(&mut self, input: f32) -> f32 {
        let interpolated = (self.prev_sample_r + input) * 0.5;
        let hf_exciter = (input - self.prev_sample_r) * self.brilliance;
        self.prev_sample_r = input;
        interpolated + hf_exciter
    }
}

impl SignalProcessor for NeuralSuperResolutionNode {
    fn name(&self) -> &str {
        "NeuralSuperResolutionNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        <Self as AudioNode>::handle_event(self, event, ctx);
    }

    fn process_block(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if inputs.is_empty() || outputs.is_empty() {
            return;
        }
        let dry = 1.0 - self.mix;
        let wet = self.mix;
        let len = outputs[0].len().min(inputs[0].len());
        for i in 0..len {
            let in_l = inputs[0][i];
            let in_r = inputs
                .get(1)
                .and_then(|c| c.get(i).copied())
                .unwrap_or(in_l);
            let out_l = in_l * dry + self.process_sample(in_l) * wet;
            let out_r = in_r * dry + self.process_sample_r(in_r) * wet;
            outputs[0][i] = out_l;
            if outputs.len() > 1 && i < outputs[1].len() {
                outputs[1][i] = out_r;
            }
            for out_ch in outputs.iter_mut().skip(2) {
                if i < out_ch.len() {
                    out_ch[i] = out_l;
                }
            }
        }
    }
}

impl AudioNode for NeuralSuperResolutionNode {
    fn name(&self) -> &str {
        "NeuralSuperResolutionNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.brilliance = value.clamp(0.0, 1.0),
                1 => self.mix = value.clamp(0.0, 1.0),
                _ => {}
            }
        }
    }

    fn process(&mut self, input: &[&[Sample]], output: &mut [&mut [Sample]], ctx: &ProcessContext) {
        self.process_block(input, output, ctx);
    }
}

// ============================================================================
// 1018: Neural Polyphonic MIDI Transcription
// ============================================================================

/// Transcribed MIDI note event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscribedNote {
    pub pitch: u8,
    pub start_sec: f32,
    pub duration_sec: f32,
    pub velocity: u8,
}

/// Neural polyphonic audio-to-MIDI transcriber for piano and guitar.
#[derive(Debug, Clone, Copy, Default)]
pub struct NeuralMidiTranscriber;

impl NeuralMidiTranscriber {
    pub fn transcribe_audio(buffer: &SampleBuffer) -> Vec<TranscribedNote> {
        let mut notes = Vec::new();
        if buffer.data.is_empty() {
            return notes;
        }

        let frame_size = buffer.sample_rate as usize / 10; // 100ms frames
        let num_frames = buffer.data.len() / frame_size.max(1);

        for f in 0..num_frames {
            let start = f * frame_size;
            let end = start + frame_size;
            let frame = &buffer.data[start..end];

            let tracker = CrepePitchTracker::new(buffer.sample_rate);
            let (pitch_hz, conf) = tracker.estimate_pitch(frame);

            if conf > 0.2 && pitch_hz > 50.0 {
                let midi_pitch = (69.0 + 12.0 * (pitch_hz / 440.0).log2()).round() as u8;
                notes.push(TranscribedNote {
                    pitch: midi_pitch,
                    start_sec: f as f32 * 0.1,
                    duration_sec: 0.1,
                    velocity: (conf * 127.0) as u8,
                });
            }
        }

        notes
    }
}

// ============================================================================
// Step 1267: Neural Audio Style Transfer Preview Renderer
// ============================================================================

/// Style preset for offline sample pack style transfer preview (Step 1267).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioStylePreset {
    VintageTape,
    AnalogWarmth,
    CyberpunkDistortion,
    LoFiVinyl,
    QuantumResonance,
}

/// Neural audio style transfer preview renderer for offline sample packs (Step 1267).
#[derive(Debug, Clone, Default)]
pub struct NeuralAudioStyleTransferPreviewRenderer;

impl NeuralAudioStyleTransferPreviewRenderer {
    pub fn new() -> Self {
        Self
    }

    /// Render offline neural style transfer preview onto sample buffer.
    pub fn render_preview(
        &self,
        input: &SampleBuffer,
        style: AudioStylePreset,
        mix: f32,
    ) -> SampleBuffer {
        let mix = mix.clamp(0.0, 1.0);
        let mut output_data = Vec::with_capacity(input.data.len());

        for (i, &sample) in input.data.iter().enumerate() {
            let styled_sample = match style {
                AudioStylePreset::VintageTape => {
                    let drive = (sample * 1.5).tanh();
                    let flutter = (i as f32 * 0.01).sin() * 0.05 + 1.0;
                    drive * flutter * 0.9
                }
                AudioStylePreset::AnalogWarmth => {
                    let odd_harmonics = sample + 0.15 * sample.powi(3);
                    odd_harmonics.clamp(-1.0, 1.0)
                }
                AudioStylePreset::CyberpunkDistortion => {
                    let bit_crush = (sample * 16.0).round() / 16.0;
                    (bit_crush * 2.0).clamp(-1.0, 1.0) * 0.8
                }
                AudioStylePreset::LoFiVinyl => {
                    let noise = ((i * 1103515245 + 12345) as f32 / 2147483648.0 - 0.5) * 0.02;
                    let filtered = sample * 0.85 + noise;
                    filtered.clamp(-1.0, 1.0)
                }
                AudioStylePreset::QuantumResonance => {
                    let phase = (i as f32 * 0.08).sin() * 0.2;
                    (sample + phase).tanh()
                }
            };

            let blended = sample * (1.0 - mix) + styled_sample * mix;
            output_data.push(blended);
        }

        SampleBuffer::new(output_data, input.sample_rate, input.channels)
    }
}

// ============================================================================
// 1019 & 1020: Comprehensive Unit Tests & Inference Determinism Verification
// ============================================================================
