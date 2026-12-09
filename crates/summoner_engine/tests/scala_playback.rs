//! Live Scala (`.scl`) & built-in microtonal preset synthesis verification (`V8.1`).

use summoner_core::allocator::AllocGuard;
use summoner_core::node::ProcessContext;
use summoner_engine::graph::GraphRunner;
use summoner_project::{NodeConfig, ProjectConfig, SequenceConfig, TrackConfig, TrackerStepConfig};

fn zero_crossings(slice: &[f32]) -> usize {
    slice
        .windows(2)
        .filter(|w| (w[0] <= 0.0 && w[1] > 0.0) || (w[0] >= 0.0 && w[1] < 0.0))
        .count()
}

#[test]
fn test_v8_1_bohlen_pierce_tritave_synthesis_and_zero_alloc() {
    let mut project = ProjectConfig::default();
    project.transport.sample_rate = 44_100;
    project.transport.bpm = 60.0; // 1 beat == 1 second == 44_100 frames

    let mut tc = TrackConfig {
        id: 1,
        name: "Bohlen-Pierce Synth".to_string(),
        gain: 1.0,
        tuning_scl_path: Some("preset:bohlen-pierce".to_string()),
        ..Default::default()
    };
    tc.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params: [("freq".to_string(), 440.0)].into_iter().collect(),
        plugin_state: None,
    });
    tc.sequence = Some(SequenceConfig {
        start_beat: 0.0,
        step_division: 1.0,
        steps: vec![
            TrackerStepConfig {
                note: 69.0, // Reference A4 = 440.0 Hz
                velocity: 0.9,
                gate: 0.95,
                active: true,
                ..Default::default()
            },
            TrackerStepConfig {
                note: 82.0, // 69 + 13 BP steps = 1320.0 Hz (exact 3/1 tritave)
                velocity: 0.9,
                gate: 0.95,
                active: true,
                ..Default::default()
            },
        ],
        ..Default::default()
    });
    project.tracks.push(tc);

    let mut runner = GraphRunner::new(&project);
    let block_size = 256usize;
    let total_frames = 88_200usize;
    let num_blocks = total_frames / block_size;
    let mut rendered_l = Vec::with_capacity(total_frames);
    let mut block_l = vec![0.0f32; block_size];
    let mut block_r = vec![0.0f32; block_size];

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
    let step0 = &rendered_l[4_410..39_690];
    let step1 = &rendered_l[48_510..83_790];
    assert!(step0.iter().fold(0.0f32, |m, &s| m.max(s.abs())) > 0.1);
    assert!(step1.iter().fold(0.0f32, |m, &s| m.max(s.abs())) > 0.1);

    let z0 = zero_crossings(step0) as f32;
    let z1 = zero_crossings(step1) as f32;
    let ratio = z1 / z0.max(1.0);
    assert!(
        (2.8..=3.2).contains(&ratio),
        "Expected exact 3/1 tritave ratio (~3.0), got {ratio} (z0={z0}, z1={z1})"
    );
}

#[test]
fn test_v8_1_scl_file_path_loading() {
    let scl_path = std::env::temp_dir().join("summoner_v8_1_test_ji5.scl");
    std::fs::write(
        &scl_path,
        "5-Limit JI\n12\n!\n16/15\n9/8\n6/5\n5/4\n4/3\n45/32\n3/2\n8/5\n5/3\n9/5\n15/8\n2/1\n",
    )
    .expect("write temp .scl");

    let mut project = ProjectConfig::default();
    project.transport.sample_rate = 44_100;
    project.transport.bpm = 60.0;

    let mut tc = TrackConfig {
        id: 1,
        name: "JI File Synth".to_string(),
        gain: 1.0,
        tuning_scl_path: Some(scl_path.to_string_lossy().into_owned()),
        ..Default::default()
    };
    tc.nodes.push(NodeConfig {
        kind: "SineOscillatorNode".to_string(),
        params: [("freq".to_string(), 440.0)].into_iter().collect(),
        plugin_state: None,
    });
    tc.sequence = Some(SequenceConfig {
        start_beat: 0.0,
        step_division: 1.0,
        steps: vec![TrackerStepConfig {
            note: 76.0, // 69 + 7 -> 3/2 pure fifth = 660.0 Hz
            velocity: 0.85,
            gate: 0.9,
            active: true,
            ..Default::default()
        }],
        ..Default::default()
    });
    project.tracks.push(tc);

    let mut runner = GraphRunner::new(&project);
    let mut rendered_l = Vec::with_capacity(22_050);
    let mut block_l = vec![0.0f32; 256];
    let mut block_r = vec![0.0f32; 256];
    for b in 0..86 {
        block_l.fill(0.0);
        block_r.fill(0.0);
        let ctx = ProcessContext::new(44_100, 60.0, (b * 256) as u64);
        runner.process_block(256, &ctx, &mut [&mut block_l[..], &mut block_r[..]]);
        rendered_l.extend_from_slice(&block_l);
    }

    let _ = std::fs::remove_file(&scl_path);
    assert!(rendered_l.iter().all(|s| s.is_finite()));
    let peak = rendered_l.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
    assert!(peak > 0.1, "JI file tuning should render audio");
    // 660 Hz over 0.5s -> ~660 zero-crossings
    let z = zero_crossings(&rendered_l);
    assert!(
        (600..=720).contains(&z),
        "Expected ~660 ZCR for 660Hz/0.5s, got {z}"
    );
}
