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

//! Universal N-channel track abstraction and node processing chain container.

use crate::node::{AudioNode, NodeEvent};

/// Track unique identifier type.
pub type TrackId = u64;

/// A control event scheduled at an absolute frame position.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScheduledEvent {
    pub frame: u64,
    pub event: NodeEvent,
    /// Optional 0-based index into `Track::nodes`. When `None`, the event is
    /// broadcast to all nodes on the track (notes, legacy untargeted automation).
    pub target_node: Option<usize>,
}

impl ScheduledEvent {
    /// Create a scheduled event broadcast to all nodes on the track.
    #[inline]
    pub const fn broadcast(frame: u64, event: NodeEvent) -> Self {
        Self {
            frame,
            event,
            target_node: None,
        }
    }

    /// Create a scheduled event routed exclusively to `Track::nodes[node_idx]`.
    #[inline]
    pub const fn for_node(frame: u64, node_idx: usize, event: NodeEvent) -> Self {
        Self {
            frame,
            event,
            target_node: Some(node_idx),
        }
    }
}

/// Track representation holding node graph chain, routing, and channel layout.
pub struct Track {
    pub id: TrackId,
    pub name: String,
    pub channels: usize,
    pub gain: f32,
    pub pan: f32,
    pub muted: bool,
    pub soloed: bool,
    pub solo_safe: bool,
    pub phase_flip: bool,
    pub input_gain_db: f32,
    pub output_gain_db: f32,
    pub tuning_edo: Option<u32>,
    pub tuning_root_hz: Option<f32>,
    pub fine_tune_cents: f32,
    pub input_monitoring: bool,
    pub armed_for_recording: bool,
    pub nodes: Vec<Box<dyn AudioNode>>,
    schedule: Vec<ScheduledEvent>,
    cursor: usize,
    last_pos: u64,
    temp_buf_a: Vec<Vec<crate::audio::Sample>>,
    temp_buf_b: Vec<Vec<crate::audio::Sample>>,
}

impl Track {
    pub fn new(id: TrackId, name: impl Into<String>, channels: usize) -> Self {
        const MAX_INITIAL_BLOCK_SIZE: usize = 8192;
        let mut temp_buf_a = Vec::with_capacity(channels);
        let mut temp_buf_b = Vec::with_capacity(channels);
        for _ in 0..channels {
            temp_buf_a.push(vec![0.0; MAX_INITIAL_BLOCK_SIZE]);
            temp_buf_b.push(vec![0.0; MAX_INITIAL_BLOCK_SIZE]);
        }
        Self {
            id,
            name: name.into(),
            channels,
            gain: 1.0,
            pan: 0.0,
            muted: false,
            soloed: false,
            solo_safe: false,
            phase_flip: false,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            tuning_edo: None,
            tuning_root_hz: None,
            fine_tune_cents: 0.0,
            input_monitoring: false,
            armed_for_recording: false,
            nodes: Vec::new(),
            schedule: Vec::new(),
            cursor: 0,
            last_pos: 0,
            temp_buf_a,
            temp_buf_b,
        }
    }

    pub fn add_node(&mut self, node: Box<dyn AudioNode>) {
        self.nodes.push(node);
    }

    /// Calculate total processing latency introduced by nodes in this track.
    pub fn total_latency_samples(&self) -> usize {
        self.nodes.iter().map(|n| n.latency_samples()).sum()
    }

    /// Replace the event schedule (sorted by frame; stable for equal frames).
    pub fn set_schedule(&mut self, mut events: Vec<ScheduledEvent>) {
        events.sort_by_key(|e| e.frame);
        self.schedule = events;
        self.cursor = 0;
        self.last_pos = 0;
    }

    /// Deliver all events due before the end of this block to their target node(s).
    fn dispatch_events(&mut self, block_size: usize, ctx: &crate::node::ProcessContext) {
        if self.schedule.is_empty() || !ctx.is_playing {
            return;
        }
        if ctx.frame_position < self.last_pos {
            self.cursor = self
                .schedule
                .partition_point(|e| e.frame < ctx.frame_position);
        }
        self.last_pos = ctx.frame_position;
        let end = ctx.frame_position + block_size as u64;
        while let Some(se) = self.schedule.get(self.cursor) {
            if se.frame >= end {
                break;
            }
            if let Some(node_idx) = se.target_node {
                if let Some(node) = self.nodes.get_mut(node_idx) {
                    node.handle_event(&se.event, ctx);
                }
            } else {
                for node in self.nodes.iter_mut() {
                    node.handle_event(&se.event, ctx);
                }
            }
            self.cursor += 1;
        }
    }

    pub fn process(
        &mut self,
        block_size: usize,
        ctx: &crate::node::ProcessContext,
        out_buffers: &mut [&mut [crate::audio::Sample]],
    ) {
        self.process_with_input(block_size, ctx, None, out_buffers);
    }

    pub fn process_with_input(
        &mut self,
        block_size: usize,
        ctx: &crate::node::ProcessContext,
        in_buffers: Option<&[&[crate::audio::Sample]]>,
        out_buffers: &mut [&mut [crate::audio::Sample]],
    ) {
        self.dispatch_events(block_size, ctx);
        if self.muted {
            for out in out_buffers.iter_mut() {
                out[..block_size].fill(0.0);
            }
            return;
        }

        if self.nodes.is_empty() {
            if let Some(ins) = in_buffers {
                for (ch, out) in out_buffers.iter_mut().enumerate() {
                    if let Some(in_ch) = ins.get(ch) {
                        let len = block_size.min(in_ch.len());
                        out[..len].copy_from_slice(&in_ch[..len]);
                        if len < block_size {
                            out[len..block_size].fill(0.0);
                        }
                    } else if let Some(in_0) = ins.first() {
                        let len = block_size.min(in_0.len());
                        out[..len].copy_from_slice(&in_0[..len]);
                        if len < block_size {
                            out[len..block_size].fill(0.0);
                        }
                    } else {
                        out[..block_size].fill(0.0);
                    }
                }
            } else {
                for out in out_buffers.iter_mut() {
                    out[..block_size].fill(0.0);
                }
            }
            return;
        }

        const MAX_TRACK_CHANNELS: usize = 16;
        let channels = self.channels.min(MAX_TRACK_CHANNELS);

        for buf in &mut self.temp_buf_a {
            buf[..block_size].fill(0.0);
        }
        for buf in &mut self.temp_buf_b {
            buf[..block_size].fill(0.0);
        }

        let mut a_is_input = true;

        for (node_idx, node) in self.nodes.iter_mut().enumerate() {
            let mut in_slices: [&[crate::audio::Sample]; MAX_TRACK_CHANNELS] =
                [&[]; MAX_TRACK_CHANNELS];
            let mut out_slices: [&mut [crate::audio::Sample]; MAX_TRACK_CHANNELS] =
                std::array::from_fn(|_| &mut [][..]);

            if a_is_input {
                for (ch, buf) in self.temp_buf_a.iter().take(channels).enumerate() {
                    in_slices[ch] = &buf[..block_size];
                }
                for (ch, buf) in self.temp_buf_b.iter_mut().take(channels).enumerate() {
                    out_slices[ch] = &mut buf[..block_size];
                }
                let in_slice_param: &[&[crate::audio::Sample]] = if node_idx == 0 {
                    if let Some(ins) = in_buffers {
                        ins
                    } else {
                        &[]
                    }
                } else {
                    &in_slices[..channels]
                };
                node.process(in_slice_param, &mut out_slices[..channels], ctx);
            } else {
                for (ch, buf) in self.temp_buf_b.iter().take(channels).enumerate() {
                    in_slices[ch] = &buf[..block_size];
                }
                for (ch, buf) in self.temp_buf_a.iter_mut().take(channels).enumerate() {
                    out_slices[ch] = &mut buf[..block_size];
                }
                let in_slice_param: &[&[crate::audio::Sample]] = if node_idx == 0 {
                    if let Some(ins) = in_buffers {
                        ins
                    } else {
                        &[]
                    }
                } else {
                    &in_slices[..channels]
                };
                node.process(in_slice_param, &mut out_slices[..channels], ctx);
            }

            a_is_input = !a_is_input;
        }

        let final_out = if a_is_input {
            &self.temp_buf_a
        } else {
            &self.temp_buf_b
        };
        for (ch, out) in out_buffers.iter_mut().enumerate() {
            if ch < self.channels {
                out[..block_size].copy_from_slice(&final_out[ch][..block_size]);
            } else {
                out[..block_size].fill(0.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::allocator::AllocGuard;
    use crate::node::{AudioNode, NodeEvent, ProcessContext};
    use std::sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    };

    struct ParamProbeNode {
        last_p0: Arc<AtomicU32>,
    }

    impl AudioNode for ParamProbeNode {
        fn name(&self) -> &str {
            "ParamProbeNode"
        }

        fn process(
            &mut self,
            input: &[&[crate::audio::Sample]],
            output: &mut [&mut [crate::audio::Sample]],
            _ctx: &ProcessContext,
        ) {
            for (ch, out) in output.iter_mut().enumerate() {
                if let Some(inp) = input.get(ch) {
                    let len = out.len().min(inp.len());
                    out[..len].copy_from_slice(&inp[..len]);
                } else {
                    out.fill(0.0);
                }
            }
        }

        fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
            if let NodeEvent::SetParam { id: 0, value } = *event {
                self.last_p0.store(value.to_bits(), Ordering::Relaxed);
            }
        }
    }

    #[test]
    fn test_targeted_node_dispatch_isolates_sibling_nodes_zero_alloc() {
        let p0_synth = Arc::new(AtomicU32::new(440.0f32.to_bits()));
        let p0_filter_a = Arc::new(AtomicU32::new(1000.0f32.to_bits()));
        let p0_filter_b = Arc::new(AtomicU32::new(2000.0f32.to_bits()));

        let mut track = Track::new(1, "Dual Filter Synth", 2);
        track.add_node(Box::new(ParamProbeNode {
            last_p0: Arc::clone(&p0_synth),
        }));
        track.add_node(Box::new(ParamProbeNode {
            last_p0: Arc::clone(&p0_filter_a),
        }));
        track.add_node(Box::new(ParamProbeNode {
            last_p0: Arc::clone(&p0_filter_b),
        }));

        track.set_schedule(vec![
            ScheduledEvent::for_node(
                0,
                1,
                NodeEvent::SetParam {
                    id: 0,
                    value: 320.0,
                },
            ),
            ScheduledEvent::for_node(
                0,
                2,
                NodeEvent::SetParam {
                    id: 0,
                    value: 5400.0,
                },
            ),
            // Out-of-bounds target must be safely ignored without panicking or allocating.
            ScheduledEvent::for_node(
                0,
                99,
                NodeEvent::SetParam {
                    id: 0,
                    value: 9999.0,
                },
            ),
        ]);

        let mut out_l = [0.0f32; 64];
        let mut out_r = [0.0f32; 64];
        let ctx = ProcessContext::new(48000, 120.0, 0);
        {
            let _guard = AllocGuard::new();
            track.process(64, &ctx, &mut [&mut out_l, &mut out_r]);
        }

        assert_eq!(f32::from_bits(p0_synth.load(Ordering::Relaxed)), 440.0);
        assert_eq!(f32::from_bits(p0_filter_a.load(Ordering::Relaxed)), 320.0);
        assert_eq!(f32::from_bits(p0_filter_b.load(Ordering::Relaxed)), 5400.0);
    }
}
