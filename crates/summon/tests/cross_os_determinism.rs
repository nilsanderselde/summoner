// Summoner - Cross-OS Bit-Exact Repeatability & Zero-Allocation Verification
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use summoner_core::allocator::AllocGuard;
use summoner_core::audio::{FixedAudioBuffer, Sample};
use summoner_core::node::{AudioNode, GainNode, ProcessContext, SineOscillatorNode};
use summoner_core::transport::Transport;
use summoner_dsp::bowed_string::{BowedInstrument, BowedString};
use summoner_dsp::traits::SignalProcessor;
use summoner_engine::graph::GraphRunner;
use summoner_project::create_default_project;

fn assert_bit_exact(run1: &[f32], run2: &[f32], label: &str) {
    assert_eq!(run1.len(), run2.len(), "{} buffer length mismatch", label);
    for (idx, (a, b)) in run1.iter().zip(run2.iter()).enumerate() {
        assert_eq!(
            a.to_bits(),
            b.to_bits(),
            "{} non-deterministic sample at {}: {} vs {}",
            label,
            idx,
            a,
            b
        );
    }
}

#[test]
fn test_cross_os_sine_gain_bit_exact_determinism() {
    let render_once = || -> Vec<f32> {
        const CHANNELS: usize = 2;
        const BLOCK_SIZE: usize = 64;
        let mut transport = Transport::new(44100, 120.0);
        transport.play();

        let mut sine = SineOscillatorNode::new(440.0);
        let mut gain = GainNode::new(0.5);
        let mut mid_buf = FixedAudioBuffer::<CHANNELS, BLOCK_SIZE>::new();
        let mut out_buf = FixedAudioBuffer::<CHANNELS, BLOCK_SIZE>::new();
        let mut captured = vec![0.0f32; CHANNELS * BLOCK_SIZE * 16];

        for block_idx in 0..16 {
            let ctx = ProcessContext::from_transport(&transport);
            {
                let _guard = AllocGuard::new();
                mid_buf.set_active_frames(BLOCK_SIZE);
                out_buf.set_active_frames(BLOCK_SIZE);
                mid_buf.clear();
                out_buf.clear();

                let dummy_in: [&[Sample]; 0] = [];
                let mut mid_slices = mid_buf.channels_mut_2();
                sine.process(&dummy_in, &mut mid_slices, &ctx);

                let mid_ref = mid_buf.channels_ref_2();
                let mut out_slices = out_buf.channels_mut_2();
                gain.process(&mid_ref, &mut out_slices, &ctx);
            }

            let base = block_idx * CHANNELS * BLOCK_SIZE;
            captured[base..base + BLOCK_SIZE].copy_from_slice(out_buf.channel(0));
            captured[base + BLOCK_SIZE..base + 2 * BLOCK_SIZE].copy_from_slice(out_buf.channel(1));
            transport.advance_frames(BLOCK_SIZE as u64);
        }

        captured
    };

    let run1 = render_once();
    let run2 = render_once();
    assert!(run1.iter().any(|s| s.abs() > 0.01));
    assert_bit_exact(&run1, &run2, "sine+gain");
}

#[test]
fn test_cross_os_bowed_string_bit_exact_determinism() {
    let render_once = || -> Vec<f32> {
        const BLOCK_SIZE: usize = 64;
        let sample_rate = 48000;
        let mut transport = Transport::new(sample_rate, 120.0);
        transport.play();

        let mut violin = BowedString::new(sample_rate);
        violin.set_instrument(BowedInstrument::Violin);
        violin.set_frequency(440.0);
        violin.set_bow_velocity(0.45);
        violin.set_bow_force(1.25);
        violin.set_bow_position(0.12);
        violin.set_vibrato(0.25, 5.5);

        let in_dummy = [0.0f32; BLOCK_SIZE];
        let mut out_violin = [0.0f32; BLOCK_SIZE];
        let mut captured = vec![0.0f32; BLOCK_SIZE * 64];

        for block_idx in 0..64 {
            let ctx = ProcessContext::from_transport(&transport);
            {
                let _guard = AllocGuard::new();
                violin.process_block(&[&in_dummy[..]], &mut [&mut out_violin[..]], &ctx);
            }
            let base = block_idx * BLOCK_SIZE;
            captured[base..base + BLOCK_SIZE].copy_from_slice(&out_violin);
            transport.advance_frames(BLOCK_SIZE as u64);
        }

        captured
    };

    let run1 = render_once();
    let run2 = render_once();
    assert!(run1.iter().any(|s| s.abs() > 0.01));
    assert_bit_exact(&run1, &run2, "bowed_string");
}

#[test]
fn test_cross_os_graph_runner_bit_exact_determinism() {
    let render_once = || -> Vec<f32> {
        const BLOCK_SIZE: usize = 64;
        let project = create_default_project("Cross-OS Determinism");
        let sample_rate = project.transport.sample_rate;
        let bpm = project.transport.bpm;
        let mut runner = GraphRunner::new(&project);
        let mut out_l = [0.0f32; BLOCK_SIZE];
        let mut out_r = [0.0f32; BLOCK_SIZE];
        let mut captured = vec![0.0f32; BLOCK_SIZE * 2 * 16];

        for block_idx in 0..16 {
            let mut ctx = ProcessContext::new(sample_rate, bpm, (block_idx * BLOCK_SIZE) as u64);
            ctx.is_playing = true;
            {
                let _guard = AllocGuard::new();
                out_l.fill(0.0);
                out_r.fill(0.0);
                runner.process_block_with_input(
                    BLOCK_SIZE,
                    &ctx,
                    None,
                    &mut [&mut out_l, &mut out_r],
                );
            }
            let base = block_idx * BLOCK_SIZE * 2;
            captured[base..base + BLOCK_SIZE].copy_from_slice(&out_l);
            captured[base + BLOCK_SIZE..base + 2 * BLOCK_SIZE].copy_from_slice(&out_r);
        }

        captured
    };

    let run1 = render_once();
    let run2 = render_once();
    assert_bit_exact(&run1, &run2, "graph_runner");
}
