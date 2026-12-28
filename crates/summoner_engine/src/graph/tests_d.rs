// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::runner::*;
use std::f32::consts::TAU;
use std::fs;
use summoner_core::allocator::AllocGuard;
use summoner_project::schema::{
    AutomationEventConfig, AutomationLaneConfig, MacroBindingConfig, MacroTargetConfig,
    ModulationLinkConfig, ModulationLinkMode, NodeConfig, ProjectConfig, SequenceConfig,
    TrackConfig, TrackerStepConfig,
};

#[test]
fn test_instrument_preset_shifts_node_indices_for_automation_macro_and_modulation() {
    let temp_dir = std::env::temp_dir().join("summoner_engine_preset_node_offset_test");
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();

    let wav_path = temp_dir.join("tone.wav");
    {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut w = hound::WavWriter::create(&wav_path, spec).unwrap();
        for i in 0..9_600 {
            let s = ((TAU * 440.0 * i as f32 / 48_000.0).sin() * 24_000.0) as i16;
            w.write_sample(s).unwrap();
        }
        w.finalize().unwrap();
    }
    let sfz_path = temp_dir.join("tone.sfz");
    fs::write(
        &sfz_path,
        "<region> sample=tone.wav lokey=0 hikey=127 pitch_keycenter=60 loop_mode=loop_continuous\n",
    )
    .unwrap();

    let base_track = || TrackConfig {
        id: 1,
        name: "PresetWithInserts".into(),
        channels: 2,
        gain: 1.0,
        send_to_master: true,
        instrument_preset: Some(sfz_path.to_string_lossy().to_string()),
        // Schema indices 0 and 1 live at runtime indices 1 and 2 because instrument_preset is at 0.
        nodes: vec![
            NodeConfig {
                kind: "EffectDelay".into(),
                params: [("mix".into(), 0.0)].into_iter().collect(),
                plugin_state: None,
            },
            NodeConfig {
                kind: "GainNode".into(),
                params: [("gain".into(), 1.0)].into_iter().collect(),
                plugin_state: None,
            },
        ],
        sequence: Some(SequenceConfig {
            start_beat: 0.0,
            step_division: 1.0,
            steps: vec![TrackerStepConfig {
                note: 60.0,
                velocity: 1.0,
                gate: 1.0,
                active: true,
                ..Default::default()
            }],
            ..Default::default()
        }),
        ..Default::default()
    };

    let render_peak = |proj: &ProjectConfig| {
        let mut runner = GraphRunner::new(proj);
        assert_eq!(
            runner.tracks[0].nodes.len(),
            3,
            "instrument_preset + 2 insert nodes must yield 3 runtime nodes"
        );
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];
        let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        ctx.is_playing = true;
        let _guard = AllocGuard::new();
        for b in 0..4 {
            ctx.frame_position = b * 512;
            runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
        }
        drop(_guard);
        out_l
            .iter()
            .chain(out_r.iter())
            .fold(0.0f32, |m, &x| m.max(x.abs()))
    };

    // Baseline: unautomated preset + GainNode(1.0) is clearly audible.
    let mut baseline = ProjectConfig::default();
    baseline.transport.sample_rate = 48_000;
    baseline.transport.bpm = 120.0;
    baseline.tracks = vec![base_track()];
    let baseline_peak = render_peak(&baseline);
    assert!(
        baseline_peak > 0.1,
        "baseline preset+inserts must be audible, got peak={baseline_peak}"
    );

    // 1. Direct AutomationLane targeting schema node_idx=1 (GainNode) must shift to runtime index 2.
    let mut auto_proj = baseline.clone();
    auto_proj.automation_lanes.push(AutomationLaneConfig {
        track_id: 1,
        node_idx: Some(1),
        param_id: "gain".into(),
        events: vec![AutomationEventConfig::at_frame(0, 0.0)],
    });
    let auto_peak = render_peak(&auto_proj);
    assert!(
        auto_peak < 1e-5,
        "automation on shifted GainNode(node_idx=1 -> runtime 2) must mute audio, got {auto_peak}"
    );

    // 2. MacroBinding targeting schema node_idx=1 (GainNode) must shift to runtime index 2.
    let mut macro_proj = baseline.clone();
    macro_proj.macro_bindings.push(MacroBindingConfig {
        name: "insert_gain".into(),
        value: 0.0,
        targets: vec![MacroTargetConfig {
            track_id: 1,
            node_idx: Some(1),
            param_id: "gain".into(),
            min: 0.0,
            max: 1.0,
            inverted: false,
        }],
    });
    let macro_peak = render_peak(&macro_proj);
    assert!(
        macro_peak < 1e-5,
        "macro binding on shifted GainNode(node_idx=1 -> runtime 2) must mute audio, got {macro_peak}"
    );

    // 3. Cross-track ModulationLink targeting dest_node_idx=1 (GainNode) must shift to runtime index 2.
    let mut mod_proj = baseline.clone();
    mod_proj.tracks.push(TrackConfig {
        id: 2,
        name: "ModSrc".into(),
        channels: 2,
        gain: 1.0,
        send_to_master: false,
        nodes: vec![NodeConfig {
            kind: "OscSine".into(),
            params: [("freq".into(), 110.0)].into_iter().collect(),
            plugin_state: None,
        }],
        ..Default::default()
    });
    mod_proj.modulation_links.push(ModulationLinkConfig {
        source_track_id: 2,
        dest_track_id: 1,
        dest_node_idx: Some(1),
        param_id: "gain".into(),
        min: 0.0,
        max: 0.0,
        attack_ms: 1.0,
        release_ms: 20.0,
        depth: 1.0,
        inverted: false,
        mode: ModulationLinkMode::EnvelopeFollower,
        enabled: true,
    });
    let mod_runner = GraphRunner::new(&mod_proj);
    assert_eq!(
        mod_runner.modulation_links[0].dest_node_idx,
        Some(2),
        "ModulationLink dest_node_idx=1 must be offset to runtime node 2"
    );
    let mod_peak = render_peak(&mod_proj);
    assert!(
        mod_peak < 1e-5,
        "ModulationLink on shifted GainNode(dest_node_idx=1 -> runtime 2) must mute audio, got {mod_peak}"
    );

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_master_nodes_automation_and_macro_alter_audio_zero_alloc() {
    let build_base = || {
        let mut project = ProjectConfig::default();
        project.transport.sample_rate = 48_000;
        project.transport.bpm = 120.0;
        project.tracks = vec![TrackConfig {
            id: 1,
            name: "Tone2k".into(),
            channels: 2,
            gain: 0.8,
            send_to_master: true,
            nodes: vec![NodeConfig {
                kind: "OscSine".into(),
                params: [("freq".into(), 2000.0)].into_iter().collect(),
                plugin_state: None,
            }],
            ..Default::default()
        }];
        project.master_nodes = vec![
            NodeConfig {
                kind: "FilterBiquad".into(),
                params: [("cutoff".into(), 10_000.0), ("resonance".into(), 0.707)]
                    .into_iter()
                    .collect(),
                plugin_state: None,
            },
            NodeConfig {
                kind: "GainNode".into(),
                params: [("gain".into(), 1.0)].into_iter().collect(),
                plugin_state: None,
            },
        ];
        project
    };

    let render_tail_rms = |proj: &ProjectConfig| {
        let mut runner = GraphRunner::new(proj);
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];
        let mut ctx = summoner_core::node::ProcessContext::new(48_000, 120.0, 0);
        ctx.is_playing = true;
        let _guard = AllocGuard::new();
        for b in 0..4 {
            ctx.frame_position = b * 512;
            runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);
        }
        drop(_guard);
        (out_l.iter().map(|s| s * s).sum::<f32>() / out_l.len() as f32).sqrt()
    };

    let baseline_rms = render_tail_rms(&build_base());
    assert!(
        baseline_rms > 0.4,
        "baseline 2kHz tone through open master nodes must be loud, rms={baseline_rms}"
    );

    // 1. Direct master automation lane targeting master_nodes[0] (FilterBiquad cutoff -> 200 Hz).
    let mut filter_auto = build_base();
    filter_auto.automation_lanes.push(AutomationLaneConfig {
        track_id: 0,
        node_idx: Some(0),
        param_id: "cutoff".into(),
        events: vec![AutomationEventConfig::at_frame(0, 200.0)],
    });
    let filtered_rms = render_tail_rms(&filter_auto);
    assert!(
        filtered_rms < baseline_rms * 0.05,
        "master_nodes[0] cutoff=200Hz automation must strongly attenuate 2kHz tone: base={baseline_rms}, filtered={filtered_rms}"
    );

    // 2. Prefix form `"master.node.1.gain"` also routes to master_nodes[1].
    let mut prefix_auto = build_base();
    prefix_auto.automation_lanes.push(AutomationLaneConfig {
        track_id: 0,
        node_idx: None,
        param_id: "master.node.1.gain".into(),
        events: vec![AutomationEventConfig::at_frame(0, 0.5)],
    });
    let prefix_rms = render_tail_rms(&prefix_auto);
    assert!(
        (prefix_rms - baseline_rms * 0.5).abs() < 0.02,
        "master.node.1.gain=0.5 must scale output to 50%: base={baseline_rms}, prefix={prefix_rms}"
    );

    // 3. Macro binding targeting master_nodes[1] (GainNode gain -> 0.25).
    let mut macro_gain = build_base();
    macro_gain.macro_bindings.push(MacroBindingConfig {
        name: "master_trim_macro".into(),
        value: 0.25,
        targets: vec![MacroTargetConfig {
            track_id: 0,
            node_idx: Some(1),
            param_id: "gain".into(),
            min: 0.0,
            max: 1.0,
            inverted: false,
        }],
    });
    let macro_rms = render_tail_rms(&macro_gain);
    assert!(
        (macro_rms - baseline_rms * 0.25).abs() < 0.02,
        "master_nodes[1] macro gain=0.25 must scale output to 25%: base={baseline_rms}, macro={macro_rms}"
    );
}
