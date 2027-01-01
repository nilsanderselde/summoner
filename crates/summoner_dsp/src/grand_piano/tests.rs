// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::*;
use summoner_core::allocator::AllocGuard;

#[test]
fn test_grand_piano_bass_phantom_partials_active_and_zero_alloc() {
    let sr = 48000;
    let mut bass_voice = GrandPianoVoice::new(sr);
    bass_voice.init_for_note(
        33,
        0.95,
        GrandPianoProfile::SteinwayD9Foot,
        0.0,
        0.00018,
        0.75,
    );

    let mut treble_voice = GrandPianoVoice::new(sr);
    treble_voice.init_for_note(
        96,
        0.95,
        GrandPianoProfile::SteinwayD9Foot,
        0.0,
        0.00018,
        0.75,
    );

    let mut max_bass_phantom = 0.0f32;
    let mut max_bass_out = 0.0f32;
    let mut max_treble_phantom = 0.0f32;

    {
        let _guard = AllocGuard::new();
        for _ in 0..2048 {
            let b = bass_voice.process_sample_coupled(0.0, 0.0);
            assert!(b.is_finite(), "non-finite bass piano sample");
            max_bass_out = max_bass_out.max(b.abs());
            max_bass_phantom = max_bass_phantom.max(bass_voice.phantom_lp.abs());

            let t = treble_voice.process_sample_coupled(0.0, 0.0);
            assert!(t.is_finite(), "non-finite treble piano sample");
            max_treble_phantom = max_treble_phantom.max(treble_voice.phantom_lp.abs());
        }
    }

    assert!(max_bass_out > 0.01, "bass note A1 should be audible");
    assert!(
        max_bass_phantom > 1e-4,
        "bass note A1 should excite phantom partials, got {max_bass_phantom}"
    );
    assert_eq!(
        max_treble_phantom, 0.0,
        "high treble note C7 must have zero phantom partial energy"
    );
}

#[test]
fn test_concert_grand_piano_node_profile_and_physics_set_param() {
    use summoner_core::node::NodeEvent;
    let ctx = ProcessContext::new(48000, 120.0, 0);
    let mut node = ConcertGrandPianoNode::new(48000);
    let _guard = AllocGuard::new();
    node.handle_event(&NodeEvent::SetParam { id: 3, value: 2.0 }, &ctx);
    node.handle_event(&NodeEvent::SetParam { id: 4, value: 1.5 }, &ctx);
    node.handle_event(
        &NodeEvent::SetParam {
            id: 5,
            value: 0.0004,
        },
        &ctx,
    );
    node.handle_event(&NodeEvent::SetParam { id: 6, value: 0.75 }, &ctx);
    assert_eq!(node.piano.profile, GrandPianoProfile::YamahaCFX);
    assert!((node.piano.unison_detune_cents - 1.5).abs() < 1e-6);
    assert!((node.piano.string_inharmonicity_b - 0.0004).abs() < 1e-6);
    assert!((node.piano.master_gain - 0.75).abs() < 1e-6);
}

#[test]
fn test_sprint32_gain_staging_profile_impedance_dc_stereo_and_zero_alloc() {
    use summoner_core::node::NodeEvent;
    let sr = 48_000u32;
    let ctx = ProcessContext::new(sr, 120.0, 0);
    let mut node = ConcertGrandPianoNode::new(sr);
    for p in 0..=5 {
        node.handle_event(
            &NodeEvent::SetParam {
                id: 3,
                value: p as f32,
            },
            &ctx,
        );
        assert!(
            node.piano.bridge.bridge_impedance >= 300.0,
            "Profile {p} bridge impedance corrupted: {}",
            node.piano.bridge.bridge_impedance
        );
    }
    node.handle_event(&NodeEvent::SetParam { id: 3, value: 0.0 }, &ctx);
    node.handle_event(&NodeEvent::SetParam { id: 6, value: 1.0 }, &ctx);
    let mut l = [0.0f32; 256];
    let mut r = [0.0f32; 256];
    let mut peak = 0.0f32;
    let mut max_lr = 0.0f32;
    let mut sum_l = 0.0f64;
    let mut n = 0usize;
    {
        let _guard = AllocGuard::new();
        for note in [33, 60, 84] {
            node.handle_event(
                &NodeEvent::NoteOn {
                    note,
                    velocity: 0.85,
                },
                &ctx,
            );
        }
        for blk in 0..192 {
            node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
            for (&sl, &sr_s) in l.iter().zip(r.iter()) {
                assert!(sl.is_finite() && sr_s.is_finite());
                peak = peak.max(sl.abs().max(sr_s.abs()));
                max_lr = max_lr.max((sl - sr_s).abs());
                if blk >= 24 {
                    sum_l += sl as f64;
                    n += 1;
                }
            }
        }
    }
    let dc = (sum_l / n as f64).abs();
    assert!(
        (0.12..=1.0).contains(&peak),
        "Grand piano peak out of nominal range: {peak}"
    );
    assert!(dc < 0.002, "Grand piano DC too high: {dc}");
    assert!(max_lr > 0.01, "Grand piano should be stereo: {max_lr}");
}

#[test]
fn test_sprint32_duplex_shimmer_and_half_pedal_curve() {
    use summoner_core::node::NodeEvent;
    fn render_duplex(mix: f32) -> Vec<f32> {
        let sr = 48_000u32;
        let ctx = ProcessContext::new(sr, 120.0, 0);
        let mut node = ConcertGrandPianoNode::new(sr);
        let mut l = [0.0f32; 256];
        let mut r = [0.0f32; 256];
        let mut out = Vec::with_capacity(48 * 256);
        let _guard = AllocGuard::new();
        node.handle_event(&NodeEvent::SetParam { id: 7, value: mix }, &ctx);
        node.handle_event(
            &NodeEvent::NoteOn {
                note: 72,
                velocity: 0.85,
            },
            &ctx,
        );
        for _ in 0..48 {
            node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
            out.extend_from_slice(&l);
        }
        out
    }
    let dry = render_duplex(0.0);
    let wet = render_duplex(0.9);
    let diff = dry
        .iter()
        .zip(wet.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(diff > 1e-3, "Expected duplex shimmer delta, got {diff}");

    fn tail_energy(sustain: f32) -> f64 {
        let sr = 48_000u32;
        let ctx = ProcessContext::new(sr, 120.0, 0);
        let mut node = ConcertGrandPianoNode::new(sr);
        let mut l = [0.0f32; 256];
        let mut r = [0.0f32; 256];
        node.handle_event(
            &NodeEvent::SetParam {
                id: 0,
                value: sustain,
            },
            &ctx,
        );
        node.handle_event(
            &NodeEvent::NoteOn {
                note: 60,
                velocity: 0.85,
            },
            &ctx,
        );
        for _ in 0..16 {
            node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
        }
        node.handle_event(&NodeEvent::NoteOff { note: 60 }, &ctx);
        let mut e = 0.0f64;
        for blk in 0..80 {
            node.process(&[], &mut [&mut l[..], &mut r[..]], &ctx);
            if blk >= 32 {
                e += l.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>();
            }
        }
        e
    }
    let t0 = tail_energy(0.0);
    let th = tail_energy(0.5);
    let t1 = tail_energy(1.0);
    assert!(
        t0 < th && th < t1,
        "Expected monotonic half-pedal curve: t0={t0:.5} < th={th:.5} < t1={t1:.5}"
    );
}
