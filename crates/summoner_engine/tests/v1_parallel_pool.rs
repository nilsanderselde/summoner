// Summoner - Multi-Core Lock-Free RT Worker Pool Verification (V1.1 / P1.2)
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use std::time::Instant;
use summoner_core::allocator::AllocGuard;
use summoner_core::node::ProcessContext;
use summoner_engine::graph::GraphRunner;
use summoner_project::create_default_project;
use summoner_project::schema::{NodeConfig, ProjectConfig, TrackConfig, TrackSendConfig};

fn build_multistage_project() -> ProjectConfig {
    let mut project = create_default_project("V1.1 Parallel Parity");
    project.tracks.clear();

    // Return tracks (Stage 2): IDs 101, 102
    project.tracks.push(TrackConfig {
        id: 101,
        name: "Return A".to_string(),
        is_return_track: true,
        gain: 0.35,
        pan: -0.25,
        send_to_master: true,
        ..Default::default()
    });
    project.tracks.push(TrackConfig {
        id: 102,
        name: "Return B".to_string(),
        is_return_track: true,
        gain: 0.25,
        pan: 0.25,
        send_to_master: true,
        ..Default::default()
    });

    // Folder tracks (Stage 1): IDs 201, 202
    project.tracks.push(TrackConfig {
        id: 201,
        name: "Folder Left".to_string(),
        is_folder_track: true,
        gain: 0.9,
        bus_target: Some("Bus Main".to_string()),
        send_to_master: false,
        ..Default::default()
    });
    project.tracks.push(TrackConfig {
        id: 202,
        name: "Folder Right".to_string(),
        is_folder_track: true,
        gain: 0.85,
        bus_target: Some("Bus Sub".to_string()),
        send_to_master: false,
        ..Default::default()
    });

    // Subgroup Bus tracks (Stage 3): IDs 301, 302
    project.tracks.push(TrackConfig {
        id: 301,
        name: "Bus Main".to_string(),
        is_bus_track: true,
        gain: 0.8,
        send_to_master: true,
        ..Default::default()
    });
    project.tracks.push(TrackConfig {
        id: 302,
        name: "Bus Sub".to_string(),
        is_bus_track: true,
        gain: 0.75,
        sidechain_source_track_id: Some(1),
        send_to_master: true,
        ..Default::default()
    });

    // 16 Regular Synth Tracks (Stage 0): IDs 1..=16
    for i in 0..16u64 {
        let mut tc = TrackConfig {
            id: i + 1,
            name: format!("Synth {}", i + 1),
            gain: 0.12 + (i as f32 * 0.01),
            pan: ((i as f32 / 15.0) * 1.6) - 0.8,
            dc_block: i % 2 == 0,
            low_cut_hz: if i % 3 == 0 { Some(80.0) } else { None },
            high_cut_hz: if i % 4 == 0 { Some(8000.0) } else { None },
            parent_folder_id: Some(if i % 2 == 0 { 201 } else { 202 }),
            send_to_master: false,
            sends: vec![TrackSendConfig {
                target_track_id: if i % 2 == 0 { 101 } else { 102 },
                amount: 0.25,
                is_pre_fader: i % 3 == 0,
                muted: false,
            }],
            ..Default::default()
        };
        tc.nodes.push(NodeConfig {
            kind: "SineOscillatorNode".to_string(),
            params: [("freq".to_string(), 110.0 + (i as f32 * 27.5))]
                .into_iter()
                .collect(),
            plugin_state: None,
        });
        project.tracks.push(tc);
    }

    project
}

fn build_200_track_synth_project() -> ProjectConfig {
    let mut project = create_default_project("V1.1 200-Track Parallel Bench");
    project.tracks.clear();

    project.tracks.push(TrackConfig {
        id: 901,
        name: "Return Bus".to_string(),
        is_return_track: true,
        gain: 0.3,
        send_to_master: true,
        ..Default::default()
    });
    project.tracks.push(TrackConfig {
        id: 902,
        name: "Master Subgroup".to_string(),
        is_bus_track: true,
        gain: 0.5,
        send_to_master: true,
        ..Default::default()
    });

    for i in 0..198u64 {
        let mut tc = TrackConfig {
            id: i + 1,
            name: format!("Track {}", i + 1),
            gain: 0.01,
            pan: ((i % 9) as f32 - 4.0) * 0.2,
            bus_target: if i % 2 == 0 {
                Some("Master Subgroup".to_string())
            } else {
                None
            },
            send_to_master: true,
            sends: vec![TrackSendConfig {
                target_track_id: 901,
                amount: 0.1,
                is_pre_fader: false,
                muted: false,
            }],
            ..Default::default()
        };
        tc.nodes.push(NodeConfig {
            kind: "SineOscillatorNode".to_string(),
            params: [("freq".to_string(), 55.0 + (i as f32 * 3.0))]
                .into_iter()
                .collect(),
            plugin_state: None,
        });
        project.tracks.push(tc);
    }

    project
}

fn render_blocks_guarded(
    runner: &mut GraphRunner,
    blocks: usize,
    block_size: usize,
    sample_rate: u32,
    bpm: f64,
) -> (Vec<f32>, Vec<f32>) {
    let mut left_all = vec![0.0f32; blocks * block_size];
    let mut right_all = vec![0.0f32; blocks * block_size];
    let mut block_l = vec![0.0f32; block_size];
    let mut block_r = vec![0.0f32; block_size];

    {
        let _guard = AllocGuard::new();
        for blk in 0..blocks {
            let ctx = ProcessContext::new(sample_rate, bpm, (blk * block_size) as u64);
            runner.process_block(block_size, &ctx, &mut [&mut block_l[..], &mut block_r[..]]);
            let start = blk * block_size;
            left_all[start..start + block_size].copy_from_slice(&block_l);
            right_all[start..start + block_size].copy_from_slice(&block_r);
        }
    }

    (left_all, right_all)
}

#[test]
fn test_v1_parallel_worker_pool_bit_exact_parity_vs_sequential() {
    const BLOCKS: usize = 16;
    const BLOCK_SIZE: usize = 256;

    let project = build_multistage_project();
    let sample_rate = project.transport.sample_rate;
    let bpm = project.transport.bpm;

    let mut runner_par = GraphRunner::new(&project);
    runner_par.set_parallel_execution(true);

    let mut runner_seq = GraphRunner::new(&project);
    runner_seq.set_parallel_execution(false);

    let (par_l, par_r) =
        render_blocks_guarded(&mut runner_par, BLOCKS, BLOCK_SIZE, sample_rate, bpm);
    let (seq_l, seq_r) =
        render_blocks_guarded(&mut runner_seq, BLOCKS, BLOCK_SIZE, sample_rate, bpm);

    assert!(par_l.iter().any(|s| s.abs() > 0.01));
    assert!(par_r.iter().any(|s| s.abs() > 0.01));

    for i in 0..par_l.len() {
        assert_eq!(
            par_l[i].to_bits(),
            seq_l[i].to_bits(),
            "Left channel sample mismatch at {} (parallel={} vs sequential={})",
            i,
            par_l[i],
            seq_l[i]
        );
        assert_eq!(
            par_r[i].to_bits(),
            seq_r[i].to_bits(),
            "Right channel sample mismatch at {} (parallel={} vs sequential={})",
            i,
            par_r[i],
            seq_r[i]
        );
    }

    if std::thread::available_parallelism().map_or(1, |n| n.get()) > 1 {
        assert!(runner_par.active_worker_count() > 0);
        assert!(runner_par.parallel_batches_executed() > 0);
    }
}

#[test]
fn test_v1_200_track_parallel_zero_alloc_benchmark() {
    const BLOCKS: usize = 16;
    const BLOCK_SIZE: usize = 256;

    let project = build_200_track_synth_project();
    assert_eq!(project.tracks.len(), 200);
    let sample_rate = project.transport.sample_rate;
    let bpm = project.transport.bpm;

    let mut runner_par = GraphRunner::new(&project);
    runner_par.set_parallel_execution(true);
    let mut runner_seq = GraphRunner::new(&project);
    runner_seq.set_parallel_execution(false);

    let t0 = Instant::now();
    let (par_l, par_r) =
        render_blocks_guarded(&mut runner_par, BLOCKS, BLOCK_SIZE, sample_rate, bpm);
    let par_elapsed = t0.elapsed();

    let (seq_l, seq_r) =
        render_blocks_guarded(&mut runner_seq, BLOCKS, BLOCK_SIZE, sample_rate, bpm);

    assert!(par_l.iter().all(|s| s.is_finite()) && par_r.iter().all(|s| s.is_finite()));
    assert!(par_l.iter().any(|s| s.abs() > 0.05));
    assert_eq!(runner_par.scheduler.tasks_dispatched, (200 * BLOCKS) as u64);

    for i in 0..par_l.len() {
        assert_eq!(par_l[i].to_bits(), seq_l[i].to_bits());
        assert_eq!(par_r[i].to_bits(), seq_r[i].to_bits());
    }

    if std::thread::available_parallelism().map_or(1, |n| n.get()) > 1 {
        assert!(runner_par.parallel_batches_executed() > 0);
    }
    eprintln!(
        "200-track parallel 16x256 render completed in {:?} ({} worker threads, {} worker batches)",
        par_elapsed,
        runner_par.active_worker_count(),
        runner_par.parallel_batches_executed()
    );
}
