// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Unit tests for composite sub-graph devices.

use super::*;
use crate::modulators::{LfoShape, MacroModulationMatrix, ModulationCurve};
use crate::sampler::MultiSampleBank;
use summoner_core::allocator::AllocGuard;

#[test]
fn test_zero_heap_allocation_in_composites_and_mod_matrix() {
    let mut pad = AtmosphericPadSynth::new(220.0);
    let mut perc = GlitchPercussionSynth::new(110.0);
    let mut sampler_dev = SamplerDevice::new(MultiSampleBank::new());
    sampler_dev.trigger_note(60, 100);

    let mut matrix = MacroModulationMatrix::new("RT Matrix");
    let lfo = matrix.add_lfo(2.0, LfoShape::Sine);
    let env = matrix.add_envelope(0.01, 0.1, 0.5, 0.2);
    let mac = matrix.add_macro(0.5);
    let target = matrix.add_target("Cutoff", 1000.0, 20.0, 20000.0);
    matrix.add_assignment(lfo, target, 0.5, true, ModulationCurve::Linear);
    matrix.add_assignment(env, target, 0.3, false, ModulationCurve::Linear);
    matrix.add_assignment(mac, target, 0.2, false, ModulationCurve::Linear);
    matrix.trigger_envelope(0, true);

    let mut out_l = [0.0f32; 256];
    let mut out_r = [0.0f32; 256];
    let ctx = ProcessContext::new(48000, 120.0, 0);

    let _guard = AllocGuard::new();
    {
        let mut outs = [&mut out_l[..], &mut out_r[..]];
        pad.process_block(&[], &mut outs, &ctx);
    }
    {
        let mut outs = [&mut out_l[..], &mut out_r[..]];
        perc.process_block(&[], &mut outs, &ctx);
    }
    {
        let mut outs = [&mut out_l[..], &mut out_r[..]];
        sampler_dev.process_block(&[], &mut outs, &ctx);
    }
    for _ in 0..256 {
        matrix.process_sample(48000);
    }
}

#[test]
fn test_composite_synths_handle_note_events() {
    use summoner_core::node::NodeEvent;
    let ctx = ProcessContext::new(48000, 120.0, 0);
    let mut aether = AetherSynth::new(220.0);
    let mut out_l = [0.0f32; 128];
    let mut out_r = [0.0f32; 128];

    // Initially silent (envelope not triggered)
    aether.process_block(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
    assert!(out_l.iter().all(|&s| s == 0.0));

    // NoteOn triggers envelope and sets note frequency
    aether.handle_event(
        &NodeEvent::NoteOn {
            note: 69,
            velocity: 0.9,
        },
        &ctx,
    );
    aether.process_block(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
    assert!(out_l.iter().any(|&s| s.abs() > 1e-4));
    assert!((aether.osc_saw.frequency - 440.0).abs() < 0.01);
}

#[test]
fn test_atmospheric_pad_respects_base_cutoff_param() {
    use summoner_core::node::NodeEvent;
    let ctx = ProcessContext::new(48000, 120.0, 0);

    let render_with_cutoff = |cutoff: f32| {
        let mut pad = AtmosphericPadSynth::new(220.0);
        pad.handle_event(
            &NodeEvent::NoteOn {
                note: 57,
                velocity: 1.0,
            },
            &ctx,
        );
        pad.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: cutoff,
            },
            &ctx,
        );
        let mut out_l = vec![0.0f32; 2048];
        let mut out_r = vec![0.0f32; 2048];
        pad.process_block(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
        (pad.base_cutoff, pad.svf.cutoff, out_l)
    };

    let (base_low, svf_low, out_low) = render_with_cutoff(150.0);
    let (base_high, svf_high, out_high) = render_with_cutoff(6000.0);

    assert!((base_low - 150.0).abs() < 1e-3);
    assert!((base_high - 6000.0).abs() < 1e-3);
    assert!(
        svf_low < 600.0,
        "low base cutoff should stay near 150 Hz + LFO, got {svf_low}"
    );
    assert!(
        svf_high > 5500.0,
        "high base cutoff should stay near 6000 Hz + LFO, got {svf_high}"
    );
    let max_diff = out_low
        .iter()
        .zip(out_high.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        max_diff > 1e-3,
        "AtmosphericPadSynth SetParam cutoff must alter audio output, max_diff={max_diff}"
    );
}

#[test]
fn test_pluck_cyberpunk_pad_set_param_resonance_and_pitch_audible() {
    use summoner_core::node::NodeEvent;
    let ctx = ProcessContext::new(48000, 120.0, 0);
    let max_diff = |a: &[f32], b: &[f32]| -> f32 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f32, f32::max)
    };

    // PluckSynth: resonance (id: 3) and pitch (id: 0)
    let render_pluck = |res: f32, freq: f32| {
        let mut pluck = PluckSynth::new(220.0);
        pluck.handle_event(
            &NodeEvent::NoteOn {
                note: 57,
                velocity: 1.0,
            },
            &ctx,
        );
        pluck.handle_event(&NodeEvent::SetParam { id: 3, value: res }, &ctx);
        pluck.handle_event(&NodeEvent::SetParam { id: 0, value: freq }, &ctx);
        let mut out = vec![0.0f32; 2048];
        pluck.process_block(&[], &mut [&mut out[..]], &ctx);
        (
            pluck.damping_filter.resonance,
            pluck.comb_filter.frequency,
            out,
        )
    };
    let (p_res_lo, _, p_out_lo) = render_pluck(0.5, 220.0);
    let (p_res_hi, _, p_out_hi) = render_pluck(6.0, 220.0);
    let (_, p_freq_hi, p_out_pitch) = render_pluck(0.5, 440.0);
    assert!((p_res_lo - 0.5).abs() < 1e-3);
    assert!((p_res_hi - 6.0).abs() < 1e-3);
    assert!((p_freq_hi - 440.0).abs() < 1e-3);
    assert!(
        max_diff(&p_out_lo, &p_out_hi) > 1e-3,
        "PluckSynth SetParam resonance (id: 3) must alter output"
    );
    assert!(
        max_diff(&p_out_lo, &p_out_pitch) > 1e-3,
        "PluckSynth SetParam pitch (id: 0) must alter output"
    );

    // CyberpunkSubSynth: resonance (id: 2) and pitch (id: 3)
    let render_sub = |res: f32, freq: f32| {
        let mut sub = CyberpunkSubSynth::new(110.0);
        sub.handle_event(
            &NodeEvent::NoteOn {
                note: 45,
                velocity: 1.0,
            },
            &ctx,
        );
        sub.handle_event(&NodeEvent::SetParam { id: 2, value: res }, &ctx);
        sub.handle_event(&NodeEvent::SetParam { id: 3, value: freq }, &ctx);
        let mut out = vec![0.0f32; 2048];
        sub.process_block(&[], &mut [&mut out[..]], &ctx);
        (
            sub.filter_svf.resonance,
            sub.sub_sine.frequency,
            sub.drive_saw.frequency,
            out,
        )
    };
    let (s_res_lo, _, _, s_out_lo) = render_sub(0.5, 110.0);
    let (s_res_hi, _, _, s_out_hi) = render_sub(8.0, 110.0);
    let (_, s_f_sub, s_f_saw, s_out_pitch) = render_sub(0.5, 220.0);
    assert!((s_res_lo - 0.5).abs() < 1e-3);
    assert!((s_res_hi - 8.0).abs() < 1e-3);
    assert!((s_f_sub - 220.0).abs() < 1e-3);
    assert!((s_f_saw - 440.0).abs() < 1e-3);
    assert!(
        max_diff(&s_out_lo, &s_out_hi) > 1e-3,
        "CyberpunkSubSynth SetParam resonance (id: 2) must alter output"
    );
    assert!(
        max_diff(&s_out_lo, &s_out_pitch) > 1e-3,
        "CyberpunkSubSynth SetParam pitch (id: 3) must alter output"
    );

    // AtmosphericPadSynth: resonance (id: 2) and pitch (id: 3)
    let render_pad = |res: f32, freq: f32| {
        let mut pad = AtmosphericPadSynth::new(220.0);
        pad.handle_event(
            &NodeEvent::NoteOn {
                note: 57,
                velocity: 1.0,
            },
            &ctx,
        );
        pad.handle_event(&NodeEvent::SetParam { id: 2, value: res }, &ctx);
        pad.handle_event(&NodeEvent::SetParam { id: 3, value: freq }, &ctx);
        let mut out_l = vec![0.0f32; 2048];
        let mut out_r = vec![0.0f32; 2048];
        pad.process_block(&[], &mut [&mut out_l[..], &mut out_r[..]], &ctx);
        (
            pad.svf.resonance,
            pad.saw1.frequency,
            pad.tri2.frequency,
            out_l,
        )
    };
    let (a_res_lo, _, _, a_out_lo) = render_pad(0.5, 220.0);
    let (a_res_hi, _, _, a_out_hi) = render_pad(8.0, 220.0);
    let (_, a_f_saw, a_f_tri, a_out_pitch) = render_pad(0.5, 440.0);
    assert!((a_res_lo - 0.5).abs() < 1e-3);
    assert!((a_res_hi - 8.0).abs() < 1e-3);
    assert!((a_f_saw - 440.0).abs() < 1e-3);
    assert!((a_f_tri - 440.0 * 1.003).abs() < 1e-2);
    assert!(
        max_diff(&a_out_lo, &a_out_hi) > 1e-3,
        "AtmosphericPadSynth SetParam resonance (id: 2) must alter output"
    );
    assert!(
        max_diff(&a_out_lo, &a_out_pitch) > 1e-3,
        "AtmosphericPadSynth SetParam pitch (id: 3) must alter output"
    );
}

#[test]
fn test_composites_stereo_width_and_sub_mono_compatibility_zero_alloc() {
    let ctx = ProcessContext::new(48_000, 120.0, 0);
    let on = summoner_core::node::NodeEvent::NoteOn {
        note: 57,
        velocity: 0.9,
    };
    let mut l = [0.0f32; 512];
    let mut r = [0.0f32; 512];
    let side_max = |l: &[f32], r: &[f32]| -> f32 {
        l.iter()
            .zip(r.iter())
            .map(|(a, b)| {
                assert!(a.is_finite() && b.is_finite());
                assert!((-1.0..=1.0).contains(a) && (-1.0..=1.0).contains(b));
                (a - b).abs()
            })
            .fold(0.0f32, f32::max)
    };

    let mut aether = AetherSynth::new(220.0);
    let mut pluck = PluckSynth::new(220.0);
    let mut fm = FmOperatorPair::new(220.0, 2.0);
    let mut glitch = GlitchAetherMachine::new(220.0);
    let mut sub = CyberpunkSubSynth::new(110.0);
    let mut bank = MultiSampleBank::new();
    bank.ensure_default_fallback(48_000);
    let mut samp = SamplerDevice::new(bank);

    let _guard = AllocGuard::new();
    for (name, proc_node) in [
        ("AetherSynth", &mut aether as &mut dyn SignalProcessor),
        ("PluckSynth", &mut pluck),
        ("FmOperatorPair", &mut fm),
        ("GlitchAetherMachine", &mut glitch),
        ("CyberpunkSubSynth", &mut sub),
        ("SamplerDevice", &mut samp),
    ] {
        l.fill(0.0);
        r.fill(0.0);
        proc_node.handle_event(&on, &ctx);
        proc_node.process_block(&[], &mut [&mut l[..], &mut r[..]], &ctx);
        proc_node.process_block(&[], &mut [&mut l[..], &mut r[..]], &ctx);
        let side = side_max(&l, &r);
        assert!(
            side > 1e-4,
            "{name} must emit non-zero stereo width, got side={side}"
        );
    }
}

#[test]
fn test_sprint34_cyberpunk_sub_synth_plus_ladder_dc_free_and_zero_alloc() {
    let sr = 48_000u32;
    let block = 256usize;
    let ctx = ProcessContext::new(sr, 126.0, 0);
    let mut sub = CyberpunkSubSynth::new(32.7);
    let mut ladder = crate::filters::FilterLadder::new(550.0, 1.2);
    let notes = [24u8, 31u8, 29u8];
    let note_samples = (sr as usize) / 2;
    let total_samples = note_samples * notes.len();
    let total_blocks = total_samples / block;

    let mut sub_l = [0.0f32; 256];
    let mut sub_r = [0.0f32; 256];
    let mut out_l = [0.0f32; 256];
    let mut out_r = [0.0f32; 256];

    let mut sum_sq = 0.0f64;
    let mut sum_dc = 0.0f64;
    let mut peak = 0.0f32;
    let mut settled_count = 0usize;
    let mut frame = 0usize;
    let settle_start = sr as usize / 4;

    let _guard = AllocGuard::new();
    for b in 0..total_blocks {
        let block_start = b * block;
        if block_start % note_samples < block {
            let note_idx = (block_start / note_samples).min(notes.len() - 1);
            let on = summoner_core::node::NodeEvent::NoteOn {
                note: notes[note_idx],
                velocity: 0.9,
            };
            sub.handle_event(&on, &ctx);
        }
        sub_l.fill(0.0);
        sub_r.fill(0.0);
        out_l.fill(0.0);
        out_r.fill(0.0);
        sub.process_block(&[], &mut [&mut sub_l[..], &mut sub_r[..]], &ctx);
        ladder.process_block(
            &[&sub_l[..], &sub_r[..]],
            &mut [&mut out_l[..], &mut out_r[..]],
            &ctx,
        );
        for i in 0..block {
            let s = 0.5 * (out_l[i] + out_r[i]);
            assert!(out_l[i].is_finite() && out_r[i].is_finite());
            peak = peak.max(out_l[i].abs()).max(out_r[i].abs());
            sum_sq += (s as f64) * (s as f64);
            if frame >= settle_start {
                sum_dc += s as f64;
                settled_count += 1;
            }
            frame += 1;
        }
    }
    drop(_guard);

    let rms = (sum_sq / frame.max(1) as f64).sqrt();
    let dc = sum_dc / settled_count.max(1) as f64;
    assert!(
        rms > 0.04,
        "expected audible CyberpunkSubSynth+FilterLadder RMS > 0.04, got {rms}"
    );
    assert!(peak <= 1.0, "expected peak <= 1.0, got {peak}");
    assert!(
        dc.abs() < 0.001,
        "expected settled |DC| < 0.001, got {dc:.6}"
    );
}
