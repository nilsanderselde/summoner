// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Zero-allocation early-reflection stereo room decorrelator and 1-pole DC blocker
//! shared across physical-modeling `AudioNode` wrappers.

use std::f32::consts::TAU;
use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, NodeEvent, ProcessContext};

/// 1-pole DC-blocking highpass filter (strictly zero-allocation).
#[derive(Debug, Clone, Copy, Default)]
pub struct DcBlocker1Pole {
    x1: f32,
    y1: f32,
    r: f32,
}

impl DcBlocker1Pole {
    /// Creates a DC blocker tuned to `cutoff_hz` (typically 18–28 Hz) at `sample_rate`.
    pub fn new(cutoff_hz: f32, sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000) as f32;
        let r = (1.0 - TAU * cutoff_hz.clamp(5.0, 120.0) / sr).clamp(0.90, 0.9995);
        Self {
            x1: 0.0,
            y1: 0.0,
            r,
        }
    }

    #[inline]
    pub fn set_sample_rate(&mut self, cutoff_hz: f32, sample_rate: u32) {
        let sr = sample_rate.max(8000) as f32;
        self.r = (1.0 - TAU * cutoff_hz.clamp(5.0, 120.0) / sr).clamp(0.90, 0.9995);
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = x - self.x1 + self.r * self.y1;
        self.x1 = x;
        self.y1 = y;
        y
    }

    #[inline]
    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.y1 = 0.0;
    }
}

/// Zero-allocation 512-sample early-reflection stereo room decorrelator.
#[derive(Debug, Clone)]
pub struct StereoRoomDecorrelator {
    buf: [f32; 512],
    idx: usize,
    tap_l: usize,
    tap_r: usize,
    gain_main: f32,
    gain_cross: f32,
}

impl StereoRoomDecorrelator {
    /// Creates a decorrelator with configurable early-reflection tap offsets (`1..512`) and cross-mix.
    pub fn new(tap_l: usize, tap_r: usize, gain_main: f32, gain_cross: f32) -> Self {
        Self {
            buf: [0.0; 512],
            idx: 0,
            tap_l: tap_l.clamp(1, 511),
            tap_r: tap_r.clamp(1, 511),
            gain_main: gain_main.clamp(0.0, 0.5),
            gain_cross: gain_cross.clamp(0.0, 0.5),
        }
    }

    /// Processes a mono sample into a subtly decorrelated `(left, right)` stereo pair.
    #[inline]
    pub fn process_pair(&mut self, mono: f32) -> (f32, f32) {
        let refl_l = self.buf[(self.idx + 512 - self.tap_l) & 511];
        let refl_r = self.buf[(self.idx + 512 - self.tap_r) & 511];
        self.buf[self.idx] = mono;
        self.idx = (self.idx + 1) & 511;
        let out_l = (mono + self.gain_main * refl_l - self.gain_cross * refl_r).clamp(-1.0, 1.0);
        let out_r = (mono + self.gain_main * refl_r - self.gain_cross * refl_l).clamp(-1.0, 1.0);
        (out_l, out_r)
    }

    /// Writes a mono sample directly to mono or stereo+ output slices at frame `i`.
    #[inline]
    pub fn write_sample(&mut self, outputs: &mut [&mut [Sample]], i: usize, mono: f32) {
        if outputs.len() >= 2 {
            let (out_l, out_r) = self.process_pair(mono);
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
        } else if !outputs.is_empty() && i < outputs[0].len() {
            outputs[0][i] = mono.clamp(-1.0, 1.0);
        }
    }

    #[inline]
    pub fn reset(&mut self) {
        self.buf = [0.0; 512];
        self.idx = 0;
    }
}

impl Default for StereoRoomDecorrelator {
    fn default() -> Self {
        Self::new(179, 293, 0.14, 0.06)
    }
}

/// Zero-allocation output-stage wrapper applying gain calibration, optional DC blocking,
/// and optional early-reflection stereo room decorrelation around any `AudioNode`.
#[derive(Debug)]
pub struct StudioStageNode<T> {
    pub inner: T,
    gain: f32,
    dc_l: Option<DcBlocker1Pole>,
    dc_r: Option<DcBlocker1Pole>,
    room: Option<StereoRoomDecorrelator>,
}

impl<T: AudioNode> StudioStageNode<T> {
    pub fn new(
        inner: T,
        gain: f32,
        dc_cutoff_hz: Option<(f32, u32)>,
        room: Option<StereoRoomDecorrelator>,
    ) -> Self {
        let (dc_l, dc_r) = match dc_cutoff_hz {
            Some((hz, sr)) => (
                Some(DcBlocker1Pole::new(hz, sr)),
                Some(DcBlocker1Pole::new(hz, sr)),
            ),
            None => (None, None),
        };
        Self {
            inner,
            gain,
            dc_l,
            dc_r,
            room,
        }
    }
}

impl<T: AudioNode> AudioNode for StudioStageNode<T> {
    fn name(&self) -> &str {
        self.inner.name()
    }

    fn handle_event(&mut self, event: &NodeEvent, ctx: &ProcessContext) {
        self.inner.handle_event(event, ctx);
    }

    fn process(
        &mut self,
        inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        self.inner.process(inputs, outputs, ctx);
        if outputs.is_empty() {
            return;
        }
        let frames = outputs[0].len();
        if outputs.len() >= 2 {
            let (left, right) = outputs.split_at_mut(1);
            let out_l = &mut left[0][..frames];
            let out_r = &mut right[0][..frames];
            for i in 0..frames {
                let mut l = out_l[i] * self.gain;
                let mut r = out_r[i] * self.gain;
                if let Some(ref mut dc) = self.dc_l {
                    l = dc.process(l);
                }
                if let Some(ref mut dc) = self.dc_r {
                    r = dc.process(r);
                }
                if let Some(ref mut room) = self.room {
                    let mono = 0.5 * (l + r);
                    let (wl, wr) = room.process_pair(mono);
                    out_l[i] = wl;
                    out_r[i] = wr;
                } else {
                    out_l[i] = l.clamp(-1.0, 1.0);
                    out_r[i] = r.clamp(-1.0, 1.0);
                }
            }
        } else {
            let out = &mut outputs[0][..frames];
            for sample in out.iter_mut() {
                let mut s = *sample * self.gain;
                if let Some(ref mut dc) = self.dc_l {
                    s = dc.process(s);
                }
                *sample = s.clamp(-1.0, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::allocator::AllocGuard;

    #[test]
    fn test_stereo_room_and_dc_blocker_zero_alloc() {
        let mut dc = DcBlocker1Pole::new(22.0, 48_000);
        let mut room = StereoRoomDecorrelator::new(137, 251, 0.16, 0.07);
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];

        let _guard = AllocGuard::new();
        for i in 0..512 {
            let x = 0.5 + (TAU * 440.0 * i as f32 / 48_000.0).sin() * 0.4;
            let y = dc.process(x);
            room.write_sample(&mut [&mut out_l[..], &mut out_r[..]], i, y);
        }
        drop(_guard);

        let stereo_diff = out_l
            .iter()
            .zip(out_r.iter())
            .map(|(l, r)| (l - r).abs())
            .fold(0.0f32, f32::max);
        assert!(
            stereo_diff > 0.02,
            "Expected stereo early-reflection spread, diff={stereo_diff}"
        );
        // Settle DC blocker over 4096 samples of pure DC
        let mut last = 0.0;
        for _ in 0..4096 {
            last = dc.process(0.5);
        }
        assert!(last.abs() < 0.005, "Expected DC blocked, got {last}");
    }

    #[test]
    fn test_studio_stage_node_zero_alloc_and_stereo() {
        struct MonoDcStub;
        impl AudioNode for MonoDcStub {
            fn name(&self) -> &str {
                "MonoDcStub"
            }
            fn handle_event(&mut self, _event: &NodeEvent, _ctx: &ProcessContext) {}
            fn process(
                &mut self,
                _inputs: &[&[Sample]],
                outputs: &mut [&mut [Sample]],
                _ctx: &ProcessContext,
            ) {
                for ch in outputs.iter_mut() {
                    for (i, s) in ch.iter_mut().enumerate() {
                        *s = 0.4 + (TAU * 330.0 * i as f32 / 48_000.0).sin() * 0.5;
                    }
                }
            }
        }

        let mut node = StudioStageNode::new(
            MonoDcStub,
            0.5,
            Some((24.0, 48_000)),
            Some(StereoRoomDecorrelator::new(131, 223, 0.16, 0.07)),
        );
        let ctx = ProcessContext::new(48_000, 120.0, 0);
        let inputs: [&[Sample]; 0] = [];
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];

        let _guard = AllocGuard::new();
        node.process(&inputs, &mut [&mut out_l[..], &mut out_r[..]], &ctx);
        drop(_guard);

        let diff = out_l
            .iter()
            .zip(out_r.iter())
            .map(|(l, r)| (l - r).abs())
            .fold(0.0f32, f32::max);
        assert!(diff > 0.01, "Expected stereo decorrelation, got {diff}");
    }
}
