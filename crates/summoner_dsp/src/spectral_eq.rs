// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Multi-Channel Spectral Equalizer Node with cascaded DF2T biquad bands and live FFT feedback.

use crate::biquad::{FilterBiquad, FilterType};
use crate::traits::SignalProcessor;
use std::f32::consts::PI;
use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, NodeEvent, ProcessContext};

/// Multi-channel spectral equalizer with log-spaced DF2T biquad bands and live FFT analysis.
#[derive(Debug, Clone)]
pub struct MultiChannelSpectralEqualizerNode {
    pub sample_rate: u32,
    pub num_channels: usize,
    pub num_bands: usize,
    pub band_gains: Vec<f32>, // Gains in dB (-24.0 to +24.0)
    pub fft_size: usize,
    filters: Vec<Vec<FilterBiquad>>, // [channel][band]
    buffer: Vec<Vec<f32>>,
    live_spectrum: Vec<Vec<f32>>, // [channel][bin]
    write_pos: usize,
}

impl MultiChannelSpectralEqualizerNode {
    pub fn new(sample_rate: u32, num_channels: usize, num_bands: usize) -> Self {
        let sr = sample_rate.max(8000);
        let num_channels = num_channels.max(1);
        let num_bands = num_bands.clamp(4, 128);
        let fft_size = 512;
        let filters = Self::build_filter_bank(sr as f32, num_channels, num_bands);
        Self {
            sample_rate: sr,
            num_channels,
            num_bands,
            band_gains: vec![0.0; num_bands],
            fft_size,
            filters,
            buffer: vec![vec![0.0; fft_size]; num_channels],
            live_spectrum: vec![vec![0.0; fft_size / 2]; num_channels],
            write_pos: 0,
        }
    }

    fn build_filter_bank(sr: f32, num_channels: usize, num_bands: usize) -> Vec<Vec<FilterBiquad>> {
        let min_freq = 40.0f32;
        let max_freq = (sr * 0.42).clamp(min_freq * 2.0, 16000.0);
        let log_span = (max_freq / min_freq).ln();
        let oct_per_band = ((max_freq / min_freq).log2() / num_bands.max(1) as f32).max(0.15);
        let peak_q = (1.0 / (2.0 * (oct_per_band * 0.5).sinh())).clamp(0.5, 8.0);

        let mut bank = Vec::with_capacity(num_channels);
        for _ in 0..num_channels {
            let mut ch_filters = Vec::with_capacity(num_bands);
            for b in 0..num_bands {
                let frac = b as f32 / (num_bands - 1).max(1) as f32;
                let freq = min_freq * (log_span * frac).exp();
                let ftype = if b == 0 {
                    FilterType::LowShelf
                } else if b + 1 == num_bands {
                    FilterType::HighShelf
                } else {
                    FilterType::Peaking
                };
                let mut bq = FilterBiquad::new(ftype, sr);
                bq.freq = freq.clamp(20.0, sr * 0.49);
                bq.q = if ftype == FilterType::Peaking {
                    peak_q
                } else {
                    0.707
                };
                bq.gain_db = 0.0;
                bq.calculate_coeffs();
                ch_filters.push(bq);
            }
            bank.push(ch_filters);
        }
        bank
    }

    fn sync_sample_rate(&mut self, sr: u32) {
        let sr = sr.max(8000);
        if sr == self.sample_rate {
            return;
        }
        self.sample_rate = sr;
        let sr_f = sr as f32;
        for ch_filters in &mut self.filters {
            for bq in ch_filters.iter_mut() {
                bq.sample_rate = sr_f;
                bq.freq = bq.freq.clamp(20.0, sr_f * 0.49);
                bq.calculate_coeffs();
            }
        }
    }

    pub fn set_band_gain(&mut self, band_idx: usize, gain_db: f32) {
        if band_idx < self.num_bands && gain_db.is_finite() {
            let g = gain_db.clamp(-24.0, 24.0);
            self.band_gains[band_idx] = g;
            for ch_filters in &mut self.filters {
                if let Some(bq) = ch_filters.get_mut(band_idx) {
                    bq.gain_db = g;
                    bq.calculate_coeffs();
                }
            }
        }
    }

    pub fn get_live_spectrum(&self, channel: usize) -> &[f32] {
        let ch = channel % self.num_channels;
        &self.live_spectrum[ch]
    }

    fn compute_fft_magnitude(&mut self, ch: usize) {
        let n = self.fft_size;
        let half = n / 2;
        let buf = &self.buffer[ch];

        for k in 0..half {
            let mut re = 0.0f32;
            let mut im = 0.0f32;
            let step = 4; // Sub-sample step for fast realtime spectral estimation
            for i in (0..n).step_by(step) {
                let angle = 2.0 * PI * (k as f32) * (i as f32) / (n as f32);
                let window = 0.5 * (1.0 - (2.0 * PI * (i as f32) / (n as f32)).cos());
                let sample = buf[(self.write_pos + i) % n] * window;
                re += sample * angle.cos();
                im -= sample * angle.sin();
            }
            let mag = (re * re + im * im).sqrt() / (n as f32 / step as f32);
            self.live_spectrum[ch][k] = mag;
        }
    }

    pub fn process_sample(&mut self, input: Sample) -> Sample {
        let mut out = input;
        if let Some(ch0) = self.filters.first_mut() {
            for (b, bq) in ch0.iter_mut().enumerate() {
                if self.band_gains[b].abs() > 1e-4 {
                    out = bq.process_sample(out);
                }
            }
        }
        out
    }

    pub fn reset(&mut self) {
        for ch_buf in &mut self.buffer {
            ch_buf.fill(0.0);
        }
        for ch_spec in &mut self.live_spectrum {
            ch_spec.fill(0.0);
        }
        for ch_filters in &mut self.filters {
            for bq in ch_filters.iter_mut() {
                bq.reset();
            }
        }
        self.write_pos = 0;
    }
}

impl SignalProcessor for MultiChannelSpectralEqualizerNode {
    fn name(&self) -> &str {
        "MultiChannelSpectralEqualizerNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
        if let NodeEvent::SetParam { id, value } = *event {
            if value.is_finite() {
                self.set_band_gain(id as usize, value);
            }
        }
    }

    fn process_block(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        self.process(inputs, outputs, ctx);
    }
}

impl AudioNode for MultiChannelSpectralEqualizerNode {
    fn name(&self) -> &str {
        "MultiChannelSpectralEqualizerNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, ctx: &ProcessContext) {
        <Self as SignalProcessor>::handle_event(self, event, ctx);
    }

    fn process(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if outputs.is_empty() || inputs.is_empty() {
            return;
        }
        if ctx.sample_rate > 0 {
            self.sync_sample_rate(ctx.sample_rate);
        }

        let channels = outputs.len().min(self.num_channels);
        let block_size = outputs[0].len();
        let n = self.fft_size;

        for (ch, out_ch) in outputs.iter_mut().enumerate().take(channels) {
            let in_ch = if ch < inputs.len() {
                inputs[ch]
            } else {
                inputs[0]
            };
            let len = out_ch.len().min(block_size);
            for (i, dst) in out_ch.iter_mut().enumerate().take(len) {
                let mut sample = if i < in_ch.len() { in_ch[i] } else { 0.0 };
                for (b, bq) in self.filters[ch].iter_mut().enumerate() {
                    if self.band_gains[b].abs() > 1e-4 {
                        sample = bq.process_sample(sample);
                    }
                }
                self.buffer[ch][(self.write_pos + i) % n] = sample;
                *dst = sample;
            }
            self.compute_fft_magnitude(ch);
        }
        self.write_pos = (self.write_pos + block_size) % n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spectral_eq_frequency_shaping_stereo_and_set_param() {
        let mut eq = MultiChannelSpectralEqualizerNode::new(48000, 2, 8);
        let ctx = ProcessContext::new(48000, 120.0, 0);

        // NaN/Inf SetParam must be ignored
        AudioNode::handle_event(
            &mut eq,
            &NodeEvent::SetParam {
                id: 0,
                value: f32::NAN,
            },
            &ctx,
        );
        AudioNode::handle_event(
            &mut eq,
            &NodeEvent::SetParam {
                id: 0,
                value: f32::INFINITY,
            },
            &ctx,
        );
        assert_eq!(eq.band_gains[0], 0.0);

        // Boost low shelf (band 0) by +12 dB
        AudioNode::handle_event(&mut eq, &NodeEvent::SetParam { id: 0, value: 12.0 }, &ctx);
        assert!((eq.band_gains[0] - 12.0).abs() < 1e-5);

        let n = 8192;
        let low_in: Vec<f32> = (0..n)
            .map(|i| (2.0 * PI * 25.0 * i as f32 / 48000.0).sin() * 0.2)
            .collect();
        let high_in: Vec<f32> = (0..n)
            .map(|i| (2.0 * PI * 8000.0 * i as f32 / 48000.0).sin() * 0.2)
            .collect();
        let zeros = vec![0.0f32; n];
        let mut low_out = vec![0.0f32; n];
        let mut r_out = vec![0.0f32; n];
        let mut high_out = vec![0.0f32; n];
        let mut high_r = vec![0.0f32; n];

        eq.process(&[&low_in, &zeros], &mut [&mut low_out, &mut r_out], &ctx);
        let mut eq_hi = MultiChannelSpectralEqualizerNode::new(48000, 2, 8);
        eq_hi.set_band_gain(0, 12.0);
        eq_hi.process(&[&high_in, &zeros], &mut [&mut high_out, &mut high_r], &ctx);

        let rms_low: f32 = (low_out[4096..].iter().map(|s| s * s).sum::<f32>() / 4096.0).sqrt();
        let rms_high: f32 = (high_out[4096..].iter().map(|s| s * s).sum::<f32>() / 4096.0).sqrt();
        assert!(
            rms_low > rms_high * 2.0,
            "Low shelf boost should amplify 25 Hz far more than 8 kHz (low={rms_low}, high={rms_high})"
        );
        assert!(r_out.iter().all(|s| s.abs() < 1e-6));
        assert!(eq.get_live_spectrum(0).iter().any(|&v| v > 1e-4));
    }
}
