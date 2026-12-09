//! Real-time & offline MPE pitch-curve synthesis verification (`V7.1`).

use summoner_core::allocator::AllocGuard;
use summoner_core::node::ProcessContext;
use summoner_engine::graph::GraphRunner;
use summoner_project::harmony_lane::MpePitchPoint;
use summoner_project::{NodeConfig, ProjectConfig, SequenceConfig, TrackConfig, TrackerStepConfig};

#[test]
fn test_v7_1_mpe_pitch_curve_renders_audible_frequency_glide() {
    let mut project = ProjectConfig::default();
    project.transport.sample_rate = 44_100;
    project.transport.bpm = 60.0; // 1 beat == 1 second == 44_100 frames

    let mut tc = TrackConfig {
        id: 1,
        name: "MPE Glide Synth".to_string(),
        gain: 1.0,
        ..Default::default()
    };
    tc.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params: [("freq".to_string(), 261.63)].into_iter().collect(),
        plugin_state: None,
    });
    tc.sequence = Some(SequenceConfig {
        start_beat: 0.0,
        step_division: 1.0,
        steps: vec![TrackerStepConfig {
            note: 60.0, // C4 (~261.63 Hz)
            velocity: 0.9,
            gate: 1.0,
            active: true,
            mpe_pitch_curve: vec![
                MpePitchPoint {
                    time_norm: 0.0,
                    semitones: 0.0,
                },
                MpePitchPoint {
                    time_norm: 1.0,
                    semitones: 12.0, // +1 octave glide (~523.25 Hz)
                },
            ],
            ..Default::default()
        }],
        ..Default::default()
    });
    project.tracks.push(tc);

    let mut runner = GraphRunner::new(&project);
    let block_size = 256usize;
    let total_frames = 44_100usize;
    let num_blocks = total_frames / block_size;
    let mut rendered_l = Vec::with_capacity(total_frames);
    let mut block_l = vec![0.0f32; block_size];
    let mut block_r = vec![0.0f32; block_size];

    // Warmup first block, then enforce zero RT allocations across remaining render blocks.
    for b in 0..num_blocks {
        block_l.fill(0.0);
        block_r.fill(0.0);
        let ctx = ProcessContext::new(44_100, 60.0, (b * block_size) as u64);
        if b == 0 {
            runner.process_block(block_size, &ctx, &mut [&mut block_l[..], &mut block_r[..]]);
        } else {
            let _guard = AllocGuard::new();
            runner.process_block(block_size, &ctx, &mut [&mut block_l[..], &mut block_r[..]]);
        }
        rendered_l.extend_from_slice(&block_l);
    }

    assert!(rendered_l.iter().all(|s| s.is_finite()));
    let peak = rendered_l.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
    assert!(
        peak > 0.1,
        "MPE glide should render audible signal, peak={peak}"
    );

    let zcr = |slice: &[f32]| -> usize {
        slice
            .windows(2)
            .filter(|w| (w[0] <= 0.0 && w[1] > 0.0) || (w[0] >= 0.0 && w[1] < 0.0))
            .count()
    };
    let early_zcr = zcr(&rendered_l[2_200..11_000]);
    let late_zcr = zcr(&rendered_l[33_000..41_800]);
    assert!(
        (late_zcr as f32) >= (early_zcr as f32) * 1.5,
        "Expected octave upward glide in late window: early_zcr={early_zcr}, late_zcr={late_zcr}"
    );
}
