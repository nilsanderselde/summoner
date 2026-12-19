// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

use crate::traits::SignalProcessor;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterType {
    Lowpass,
    Highpass,
    Bandpass,
    Notch,
    Peaking,
    LowShelf,
    HighShelf,
}

#[derive(Debug, Clone)]
pub struct FilterBiquad {
    pub filter_type: FilterType,
    pub freq: f32,
    pub q: f32,
    pub gain_db: f32,
    pub sample_rate: f32,

    // coeffs
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,

    // state (Direct Form II Transposed, stereo)
    z1: f32,
    z2: f32,
    z1_r: f32,
    z2_r: f32,
}

impl FilterBiquad {
    pub fn new(filter_type: FilterType, sample_rate: f32) -> Self {
        let mut b = Self {
            filter_type,
            freq: 1000.0,
            q: 0.707,
            gain_db: 0.0,
            sample_rate,
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1: 0.0,
            z2: 0.0,
            z1_r: 0.0,
            z2_r: 0.0,
        };
        b.calculate_coeffs();
        b
    }

    /// Clear filter delay states for both stereo channels.
    pub fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
        self.z1_r = 0.0;
        self.z2_r = 0.0;
    }

    pub fn calculate_coeffs(&mut self) {
        use std::f32::consts::PI;
        let sr = if self.sample_rate > 0.0 {
            self.sample_rate
        } else {
            44100.0
        };
        let w0 = 2.0 * PI * self.freq.clamp(10.0, sr * 0.49) / sr;
        let alpha = w0.sin() / (2.0 * self.q.max(0.01));
        let a = 10.0f32.powf(self.gain_db / 40.0);

        let (b0, b1, b2, a0, a1, a2) = match self.filter_type {
            FilterType::Lowpass => {
                let cos_w0 = w0.cos();
                (
                    (1.0 - cos_w0) / 2.0,
                    1.0 - cos_w0,
                    (1.0 - cos_w0) / 2.0,
                    1.0 + alpha,
                    -2.0 * cos_w0,
                    1.0 - alpha,
                )
            }
            FilterType::Highpass => {
                let cos_w0 = w0.cos();
                (
                    (1.0 + cos_w0) / 2.0,
                    -(1.0 + cos_w0),
                    (1.0 + cos_w0) / 2.0,
                    1.0 + alpha,
                    -2.0 * cos_w0,
                    1.0 - alpha,
                )
            }
            FilterType::Bandpass => {
                let cos_w0 = w0.cos();
                (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos_w0, 1.0 - alpha)
            }
            FilterType::Notch => {
                let cos_w0 = w0.cos();
                (
                    1.0,
                    -2.0 * cos_w0,
                    1.0,
                    1.0 + alpha,
                    -2.0 * cos_w0,
                    1.0 - alpha,
                )
            }
            FilterType::Peaking => {
                let cos_w0 = w0.cos();
                (
                    1.0 + alpha * a,
                    -2.0 * cos_w0,
                    1.0 - alpha * a,
                    1.0 + alpha / a,
                    -2.0 * cos_w0,
                    1.0 - alpha / a,
                )
            }
            FilterType::LowShelf => {
                let cos_w0 = w0.cos();
                let sq_a = a.sqrt();
                (
                    a * ((a + 1.0) - (a - 1.0) * cos_w0 + 2.0 * sq_a * alpha),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0),
                    a * ((a + 1.0) - (a - 1.0) * cos_w0 - 2.0 * sq_a * alpha),
                    (a + 1.0) + (a - 1.0) * cos_w0 + 2.0 * sq_a * alpha,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0),
                    (a + 1.0) + (a - 1.0) * cos_w0 - 2.0 * sq_a * alpha,
                )
            }
            FilterType::HighShelf => {
                let cos_w0 = w0.cos();
                let sq_a = a.sqrt();
                (
                    a * ((a + 1.0) + (a - 1.0) * cos_w0 + 2.0 * sq_a * alpha),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0),
                    a * ((a + 1.0) + (a - 1.0) * cos_w0 - 2.0 * sq_a * alpha),
                    (a + 1.0) - (a - 1.0) * cos_w0 + 2.0 * sq_a * alpha,
                    2.0 * ((a - 1.0) - (a + 1.0) * cos_w0),
                    (a + 1.0) - (a - 1.0) * cos_w0 - 2.0 * sq_a * alpha,
                )
            }
        };

        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    pub fn process_sample(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }

    pub fn process_sample_r(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1_r;
        self.z1_r = self.b1 * x - self.a1 * y + self.z2_r;
        self.z2_r = self.b2 * x - self.a2 * y;
        y
    }
}

impl SignalProcessor for FilterBiquad {
    fn name(&self) -> &str {
        "FilterBiquad"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, _ctx: &ProcessContext) {
        if let summoner_core::node::NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.freq = value.clamp(20.0, (self.sample_rate * 0.49).max(20.0)),
                1 => self.q = value.clamp(0.1, 20.0),
                2 => self.gain_db = value.clamp(-24.0, 24.0),
                3 => {
                    self.filter_type = match value.round() as i32 {
                        1 => FilterType::Highpass,
                        2 => FilterType::Bandpass,
                        3 => FilterType::Notch,
                        4 => FilterType::Peaking,
                        5 => FilterType::LowShelf,
                        6 => FilterType::HighShelf,
                        _ => FilterType::Lowpass,
                    };
                }
                _ => return,
            }
            self.calculate_coeffs();
        }
    }

    fn process_block(
        &mut self,
        input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if input.is_empty() || output.is_empty() {
            return;
        }
        if ctx.sample_rate > 0 && (self.sample_rate - ctx.sample_rate as f32).abs() > 0.5 {
            self.sample_rate = ctx.sample_rate as f32;
            self.calculate_coeffs();
        }
        let num_samples = input[0].len().min(output[0].len());

        for i in 0..num_samples {
            let x_l = input[0][i];
            let x_r = if input.len() > 1 && i < input[1].len() {
                input[1][i]
            } else {
                x_l
            };
            let y_l = self.process_sample(x_l);
            let y_r = self.process_sample_r(x_r);

            output[0][i] = y_l;
            if output.len() > 1 && i < output[1].len() {
                output[1][i] = y_r;
            }
            for out_ch in output.iter_mut().skip(2) {
                if i < out_ch.len() {
                    out_ch[i] = y_l;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::transport::Transport;

    #[test]
    fn test_biquad_filtering() {
        let transport = Transport::new(44100, 120.0);
        let ctx = ProcessContext::from_transport(&transport);
        let mut filter = FilterBiquad::new(FilterType::Lowpass, 44100.0);
        let in_buf = vec![1.0f32; 64];
        let mut out_buf = vec![0.0f32; 64];
        filter.process_block(&[&in_buf[..]], &mut [&mut out_buf[..]], &ctx);
        assert!(out_buf.iter().any(|&v| v != 0.0));
    }

    #[test]
    fn test_biquad_df2t_lowpass_attenuates_high_freq_and_is_stereo() {
        use std::f32::consts::TAU;
        use summoner_core::node::NodeEvent;
        let sr = 48000.0_f32;
        let ctx = ProcessContext::new(48000, 120.0, 0);
        let mut filter = FilterBiquad::new(FilterType::Lowpass, sr);
        filter.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: f32::NAN,
            },
            &ctx,
        );
        filter.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: 500.0,
            },
            &ctx,
        );
        filter.handle_event(
            &NodeEvent::SetParam {
                id: 1,
                value: 0.707,
            },
            &ctx,
        );

        let n = 4096usize;
        let low: Vec<f32> = (0..n)
            .map(|i| (TAU * 100.0 * i as f32 / sr).sin())
            .collect();
        let high: Vec<f32> = (0..n)
            .map(|i| (TAU * 10000.0 * i as f32 / sr).sin())
            .collect();
        let mut out_l = vec![0.0f32; n];
        let mut out_r = vec![0.0f32; n];
        filter.process_block(&[&low, &high], &mut [&mut out_l, &mut out_r], &ctx);

        let rms_l = (out_l[2048..].iter().map(|v| v * v).sum::<f32>() / 2048.0).sqrt();
        let rms_r = (out_r[2048..].iter().map(|v| v * v).sum::<f32>() / 2048.0).sqrt();
        assert!(rms_l > 0.65, "100 Hz should pass LP@500 Hz, got {rms_l}");
        assert!(
            rms_r < 0.02,
            "10 kHz should be attenuated >30 dB by LP@500 Hz, got {rms_r}"
        );
    }
}
