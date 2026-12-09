#[test]
fn test_steps_721_to_740_system_tools_and_cloud() {
    use std::path::PathBuf;
    use summoner_project::schema::ProjectConfig;
    use summoner_project::system_tools::*;

    // Step 721: Automatic Update Checker
    let mut checker = UpdateChecker::new("1.0.0");
    assert!(checker.check_for_updates());
    assert!(checker.update_available);
    assert!(checker.notification_pending);
    checker.dismiss_notification();
    assert!(!checker.notification_pending);

    // Step 722: One-Click Installer
    let install_res = checker.install_update("1.1.0");
    assert!(install_res.is_ok());
    assert_eq!(checker.current_version, "1.1.0");

    // Step 723: Rollback Option
    let rollback_res = checker.rollback_update();
    assert!(rollback_res.is_ok());
    assert_eq!(checker.current_version, "1.0.0");

    // Step 724: Crash Reporter
    let report = CrashReport::generate("1.0.0", "Null pointer in DSP node");
    assert!(report.anonymized);
    assert!(report.send_anonymized().is_ok());

    // Step 725: Opt-In Telemetry
    let mut telem = TelemetryManager::new(true);
    telem.track("button_click", "play_transport");
    assert_eq!(telem.events.len(), 1);
    let log = telem.export_log();
    assert!(log.contains("play_transport"));

    // Step 726: Privacy Policy
    let policy = get_privacy_policy();
    assert!(policy.contains("Privacy Policy"));

    // Step 727: GDPR Compliance & Data Export
    let gdpr_dump = GdprNotice::export_user_data(&telem, "theme=Dark");
    assert!(gdpr_dump.contains("GDPR Compliance Notice"));

    // Step 728: Factory Reset
    let reset_settings = factory_reset_settings();
    assert_eq!(reset_settings.theme, "Dark Hybrid");

    // Step 729: Settings Backup & Restore ZIP
    let backup_p = PathBuf::from("local/scratch/settings_test.zip");
    let settings = SystemSettings::default();
    settings
        .export_backup_zip(&backup_p)
        .expect("Export settings ZIP");
    let restored = SystemSettings::restore_backup_zip(&backup_p).expect("Restore settings ZIP");
    assert_eq!(settings, restored);
    let _ = std::fs::remove_file(&backup_p);

    // Step 730: Account Panel & Login
    let mut user = UserAccount::login("nils", "nils@example.com", "tok_9988");
    assert!(user.is_logged_in);

    // Step 731: Cloud Save & Restore
    let proj = ProjectConfig::default();
    let cloud_id = CloudProjectManager::cloud_save_project(&proj, &user).expect("Cloud save");
    let restored_proj =
        CloudProjectManager::cloud_restore_project(&cloud_id, &user).expect("Cloud restore");
    assert_eq!(restored_proj.name, proj.name);

    // Step 732: Cloud Render Submission
    let render_job = submit_cloud_render(&proj, "wav", &user).expect("Submit render");
    assert_eq!(render_job.status, "Completed");

    // Step 733: Cloud Collaboration
    let mut collab = CollaborationSession::create_session("workspace-alpha", "nils");
    collab.invite_member("alice");
    assert_eq!(collab.members.len(), 2);
    collab.remove_member("alice");
    assert_eq!(collab.members.len(), 1);

    // Step 734: Offline Mode Indicator
    let net = NetworkStatus::check_status();
    assert!(net.is_offline());
    assert!(net.degrade_gracefully().contains("Offline mode active"));

    // Step 735: Cloud Storage Quota Display
    let quota_str = user.formatted_quota_display();
    assert!(quota_str.contains("GB"));
    user.logout();
    assert!(!user.is_logged_in);

    // Step 736: Plugin Marketplace & Installation
    let mut market = PluginMarketplace::fetch_catalog();
    assert!(!market.plugins.is_empty());
    let install_msg = market
        .install_plugin("clap.surge_synth", &PathBuf::from("local/scratch"))
        .expect("Install plugin");
    assert!(install_msg.contains("Surge XT"));

    // Step 737: Plugin Rating & Review
    market
        .rate_plugin("clap.surge_synth", 5, "Awesome synth")
        .expect("Rate plugin");
    assert!(market.plugins[0]
        .user_reviews
        .iter()
        .any(|r| r.contains("Awesome synth")));

    // Step 738: Plugin Sandbox
    let sandbox = PluginSandbox::spawn_sandbox("clap.surge_synth");
    let in_pcm = vec![0.5f32; 64];
    let mut out_pcm = vec![0.0f32; 64];
    sandbox
        .process_audio_sandboxed(&in_pcm, &mut out_pcm)
        .expect("Sandbox process");
    assert_eq!(in_pcm, out_pcm);

    // Step 739: Plugin Crash Protection
    let mut crash_guard = PluginCrashGuard::default();
    let res_ok = crash_guard.execute_safe("clap.surge_synth", || Ok(()));
    assert!(res_ok.is_ok());
    let res_err = crash_guard.execute_safe("clap.buggy_plugin", || {
        panic!("Plugin Segfault!");
    });
    assert!(res_err.is_err());
    assert!(crash_guard.faulted_plugins.contains("clap.buggy_plugin"));

    // Step 740: Plugin Latency Compensation
    let mut lat_comp = PluginLatencyCompensation::default();
    lat_comp.set_latency("plugin_a", 128);
    lat_comp.set_latency("plugin_b", 32);
    let delays = lat_comp.calculate_alignment_delays();
    assert_eq!(*delays.get("plugin_b").unwrap(), 96);
    assert_eq!(*delays.get("plugin_a").unwrap(), 0);

    let mut buf_out = vec![0.0f32; 8];
    PluginLatencyCompensation::apply_delay_compensation(
        &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
        &mut buf_out,
        2,
    );
    assert_eq!(buf_out, vec![0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
}

#[test]
fn test_steps_741_to_760_plugin_and_param_tools() {
    use crate::param_controls::{
        format_hover_tooltip, randomize_parameter, reset_param_to_default, FxChainBypassManager,
        InlineValueEditor, LinkedParamGroup, ParamClipboard, ParamGroup, ParamLfoModulator,
        ParamLockManager, ParamUnit, SendFxRoute,
    };
    use crate::touch_gestures::{SwipeDirection, TouchGestureManager, ViewModeDirection};
    use summoner_project::system_tools::{
        PluginBlacklist, PluginConflictDetector, PluginResourceBudget, PluginStateBackup,
    };

    // Step 741: Plugin Resource Budget
    let budget = PluginResourceBudget::new("clap.synth", 50.0, 512);
    assert!(budget.check_budget(30.0, 256).is_ok());
    assert!(budget.check_budget(60.0, 256).is_err());
    assert!(budget.check_budget(30.0, 1024).is_err());

    // Step 742: Plugin Blacklist
    let mut blacklist = PluginBlacklist::new();
    assert!(blacklist.is_blacklisted("clap.unstable_legacy_synth"));
    blacklist.add_to_blacklist("clap.bad_plugin", "Causes crash");
    let allowed = blacklist.filter_allowed(&[
        "clap.good_plugin".to_string(),
        "clap.bad_plugin".to_string(),
    ]);
    assert_eq!(allowed, vec!["clap.good_plugin".to_string()]);

    // Step 743: Plugin Conflict Detector
    let detector = PluginConflictDetector::new();
    let active = vec![
        "clap.legacy_driver_v1".to_string(),
        "clap.legacy_driver_v2".to_string(),
    ];
    let conflicts = detector.detect_conflicts(&active);
    assert_eq!(conflicts.len(), 1);

    // Step 744: Plugin State Backup
    let mut backup = PluginStateBackup::default();
    backup.create_backup("clap.synth", "1.0.0", &[1, 2, 3, 4]);
    assert!(backup.has_backup("clap.synth"));
    let (ver, data) = backup.restore_backup("clap.synth").expect("Restore backup");
    assert_eq!(ver, "1.0.0");
    assert_eq!(data, vec![1, 2, 3, 4]);

    // Step 745: Touch Screen & Target Scaling & Swipes
    let touch_mgr = TouchGestureManager::new();
    assert_eq!(touch_mgr.scaled_target_size((10.0, 20.0)), (15.0, 30.0));
    let swipe_right = touch_mgr.detect_swipe((0.0, 0.0), (100.0, 0.0));
    assert_eq!(swipe_right, Some(SwipeDirection::Right));

    // Step 746: Two-finger zoom
    let zoom_factor = TouchGestureManager::two_finger_zoom(100.0, 150.0);
    assert_eq!(zoom_factor, 1.5);

    // Step 747: Three-finger swipe
    let starts = [(0.0, 0.0), (0.0, 10.0), (0.0, 20.0)];
    let ends = [(-100.0, 0.0), (-100.0, 10.0), (-100.0, 20.0)];
    let view_swipe = TouchGestureManager::three_finger_swipe(&starts, &ends);
    assert_eq!(view_swipe, Some(ViewModeDirection::NextView));

    // Step 749: Inline Value Editor
    let mut editor = InlineValueEditor::default();
    editor.start_edit("cutoff_freq", 440.0);
    editor.text_buffer = "880.0".to_string();
    let (id, val) = editor.submit_edit().expect("Submit edit");
    assert_eq!(id, "cutoff_freq");
    assert_eq!(val, 880.0);

    // Step 750: Value Reset
    assert_eq!(reset_param_to_default(100.0), 100.0);

    // Step 751: Param Clipboard
    let mut clipboard = ParamClipboard::default();
    clipboard.copy(42.5);
    assert_eq!(clipboard.paste(), Some(42.5));

    // Step 752: Param Lock Manager
    let mut lock_mgr = ParamLockManager::default();
    lock_mgr.lock("vol");
    assert_eq!(lock_mgr.apply_mutation("vol", 0.5, 1.0), 0.5);
    lock_mgr.unlock("vol");
    assert_eq!(lock_mgr.apply_mutation("vol", 0.5, 1.0), 1.0);

    // Step 753: Param LFO Modulator
    let lfo = ParamLfoModulator::new("cutoff", 1.0, 0.5);
    let val_at_0 = lfo.evaluate(1.0, 0.0);
    assert!((val_at_0 - 1.0).abs() < 1e-4);

    // Step 754: Parameter Randomizer
    let rand_val = randomize_parameter("cutoff", 20.0, 20000.0, 12345);
    assert!((20.0..=20000.0).contains(&rand_val));

    // Step 755: Param Unit Display
    assert_eq!(ParamUnit::Hz.format_value(440.0), "440.0 Hz");
    assert_eq!(ParamUnit::Db.format_value(-6.0), "-6.0 dB");

    // Step 756: Hover Tooltip
    let tooltip = format_hover_tooltip("Cutoff", 440.0, 20.0, 20000.0, &ParamUnit::Hz);
    assert!(tooltip.contains("Cutoff: 440.0 Hz"));

    // Step 757: Linked Parameters
    let mut linked = LinkedParamGroup::default();
    linked.link("filter_l", "filter_r", 1.0);
    let updates = linked.compute_linked_values("filter_l", 1000.0);
    assert_eq!(updates, vec![("filter_r".to_string(), 1000.0)]);

    // Step 758: Param Group
    let mut group = ParamGroup::new("Filter Controls", &["cutoff", "res"]);
    assert!(!group.collapsed);
    group.toggle_collapsed();
    assert!(group.collapsed);

    // Step 759: Send FX Route
    let route = SendFxRoute::new(1, "ReverbBus", 0.75);
    assert_eq!(route.send_amount, 0.75);

    // Step 760: FX Chain Bypass Manager
    let mut bypass_mgr = FxChainBypassManager::default();
    assert!(!bypass_mgr.insert_bypassed);
    bypass_mgr.toggle_bypass();
    assert!(bypass_mgr.insert_bypassed);
    let dry = [1.0, 2.0];
    let wet = [0.5, 0.5];
    assert_eq!(bypass_mgr.process_chain(&dry, &wet), &[1.0, 2.0]);
}

#[test]
fn test_step681_step682_clean_and_collect_project_assets() {
    use summoner_project::{
        clean_project, collect_and_save,
        schema::{AssetConfig, ProjectConfig},
    };
    let temp_dir = std::env::temp_dir().join("summoner_test_project_assets");
    let assets_dir = temp_dir.join("assets");
    let _ = std::fs::create_dir_all(&assets_dir);

    let file_used = assets_dir.join("kick.wav");
    let file_unused = assets_dir.join("unused_snare.wav");
    let _ = std::fs::write(&file_used, b"RIFF....WAVEfmt ");
    let _ = std::fs::write(&file_unused, b"RIFF....WAVEfmt ");

    let mut project = ProjectConfig::default();
    project.assets.push(AssetConfig {
        id: "1".to_string(),
        hash: "123".to_string(),
        path: "assets/kick.wav".to_string(),
        auto_slice: false,
        slice_threshold: 0.15,
    });

    // Step 681: Clean Project
    let removed = clean_project(&mut project, &temp_dir).unwrap();
    assert_eq!(removed, vec!["unused_snare.wav"]);
    assert!(!file_unused.exists());
    assert!(file_used.exists());

    // Step 682: Collect and Save
    let external_file = temp_dir.join("external_synth.wav");
    let _ = std::fs::write(&external_file, b"RIFF....WAVEfmt ");
    project.assets.push(AssetConfig {
        id: "2".to_string(),
        hash: "456".to_string(),
        path: external_file.to_string_lossy().to_string(),
        auto_slice: false,
        slice_threshold: 0.15,
    });

    let copied = collect_and_save(&mut project, &temp_dir).unwrap();
    assert_eq!(copied, 1);
    assert_eq!(project.assets[1].path, "assets/external_synth.wav");

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_step683_freeze_and_unfreeze_track() {
    use summoner_project::{freeze_track, schema::TrackConfig, unfreeze_track};
    let mut track = TrackConfig::default();
    assert!(!track.is_frozen);
    assert!(track.frozen_buffer.is_none());

    let audio = vec![0.1, 0.2, 0.3, 0.4];
    freeze_track(&mut track, audio.clone());
    assert!(track.is_frozen);
    assert_eq!(track.frozen_buffer, Some(audio));

    unfreeze_track(&mut track);
    assert!(!track.is_frozen);
    assert!(track.frozen_buffer.is_none());
}

#[test]
fn test_step684_parallel_compression_template() {
    use summoner_project::{apply_parallel_compression_template, create_default_project};
    let mut project = create_default_project("Parallel Comp Test");
    let initial_count = project.tracks.len();
    let target_id = project.tracks[0].id;

    let bus_id = apply_parallel_compression_template(&mut project, target_id).unwrap();
    assert_eq!(project.tracks.len(), initial_count + 1);
    let bus_track = project.tracks.iter().find(|t| t.id == bus_id).unwrap();
    assert!(bus_track.name.contains("Comp"));
    assert_eq!(bus_track.nodes[0].kind, "CompressorNode");
}

#[test]
fn test_step685_step686_sidechain_and_bus_routing() {
    use summoner_project::{route_track_to_bus, schema::TrackConfig, set_sidechain_routing};
    let mut track = TrackConfig::default();

    set_sidechain_routing(&mut track, Some(42));
    assert_eq!(track.sidechain_source_track_id, Some(42));

    route_track_to_bus(&mut track, Some("Drums Bus".to_string()));
    assert_eq!(track.bus_target, Some("Drums Bus".to_string()));
}

#[test]
fn test_step687_phase_flip() {
    use summoner_dsp::apply_phase_flip;
    let mut samples = vec![0.5, -0.8, 0.0, 1.0];
    apply_phase_flip(&mut samples);
    assert_eq!(samples, vec![-0.5, 0.8, -0.0, -1.0]);
}

#[test]
fn test_step688_step689_dc_block_and_quick_filters() {
    use summoner_dsp::{DcBlockFilter, HighCutFilter, LowCutFilter};

    // Step 688: DC Block
    let mut dc_block = DcBlockFilter::new();
    let mut dc_signal = vec![1.0; 1000];
    dc_block.process_buffer(&mut dc_signal);
    assert!(dc_signal.last().unwrap().abs() < 0.1);

    // Step 689: Low Cut & High Cut filters
    let mut low_cut = LowCutFilter::new(100.0);
    let mut high_cut = HighCutFilter::new(5000.0);
    let out_lc = low_cut.process_sample(1.0, 44100);
    let out_hc = high_cut.process_sample(1.0, 44100);
    assert!(out_lc.is_finite());
    assert!(out_hc.is_finite());
}

#[test]
fn test_step690_auto_level_track_gain() {
    use summoner_project::{auto_level_track_gain, schema::TrackConfig};
    let mut track = TrackConfig {
        gain: 1.0,
        ..Default::default()
    };

    // Current -18 LUFS, Target -14 LUFS (+4 dB)
    auto_level_track_gain(&mut track, -18.0, -14.0);
    let expected_gain = 10.0f32.powf(4.0 / 20.0);
    assert!((track.gain - expected_gain).abs() < 1e-3);
}

#[test]
fn test_step691_spectrum_matching_gain_offsets() {
    use summoner_dsp::compute_spectrum_matching_gain_offsets;
    let source = vec![0.1, 0.5, 1.0];
    let target = vec![0.2, 0.5, 0.5];
    let offsets = compute_spectrum_matching_gain_offsets(&source, &target);
    assert_eq!(offsets.len(), 3);
    assert!((offsets[0] - 6.02).abs() < 0.1); // +6dB
    assert!((offsets[1] - 0.0).abs() < 0.1); // 0dB
    assert!((offsets[2] - (-6.02)).abs() < 0.1); // -6dB
}

#[test]
fn test_step692_stereo_correlation_meter() {
    use summoner_dsp::compute_stereo_correlation;
    let l = vec![1.0, 0.5, -0.5, -1.0];
    let r_in_phase = vec![1.0, 0.5, -0.5, -1.0];
    let r_out_of_phase = vec![-1.0, -0.5, 0.5, 1.0];

    let corr_in = compute_stereo_correlation(&l, &r_in_phase);
    let corr_out = compute_stereo_correlation(&l, &r_out_of_phase);
    assert!((corr_in - 1.0).abs() < 1e-3);
    assert!((corr_out - (-1.0)).abs() < 1e-3);
}

#[test]
fn test_step693_step694_master_and_track_gain_trims() {
    use summoner_dsp::{apply_input_gain, apply_master_trim, apply_output_gain};

    let mut samples_master = vec![1.0, 1.0];
    apply_master_trim(&mut samples_master, 6.0206);
    assert!((samples_master[0] - 2.0).abs() < 1e-3);

    let mut samples_in = vec![1.0, 1.0];
    apply_input_gain(&mut samples_in, -6.0206);
    assert!((samples_in[0] - 0.5).abs() < 1e-3);

    let mut samples_out = vec![1.0, 1.0];
    apply_output_gain(&mut samples_out, 0.0);
    assert_eq!(samples_out, vec![1.0, 1.0]);
}

#[test]
fn test_step695_bounce_track_to_new_track() {
    use summoner_project::{bounce_track_to_new_track, create_default_project};
    let mut project = create_default_project("Bounce Test");
    let source_id = project.tracks[0].id;
    let rendered = vec![0.0; 1000];

    let bounced_id = bounce_track_to_new_track(&mut project, source_id, rendered.clone()).unwrap();
    let bounced = project.tracks.iter().find(|t| t.id == bounced_id).unwrap();
    assert!(bounced.name.contains("Bounced"));
    assert!(bounced.is_frozen);
    assert_eq!(bounced.frozen_buffer, Some(rendered));
    assert!(project.tracks[0].muted);
}

#[test]
fn test_step696_to_step700_sample_editor_tools() {
    use summoner_dsp::{
        audition_sample_at_c4, chop_sample_to_pads, crossfade_sample_loop, fade_in_sample,
        fade_out_sample, normalize_sample, remove_dc_offset_sample, reverse_sample, trim_sample,
        SampleBuffer, SampleEditor,
    };

    // Step 696: Audition sample at C4
    let buf = SampleBuffer::new(vec![0.5; 100], 44100, 1);
    let auditioned = audition_sample_at_c4(&buf, 60);
    assert_eq!(auditioned.data.len(), 100);

    // Step 697: Destructive editing
    let mut data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    trim_sample(&mut data, 1, 4);
    assert_eq!(data, vec![2.0, 3.0, 4.0]);

    normalize_sample(&mut data, 0.0); // 0 dB = 1.0 max peak
    assert_eq!(
        *data
            .iter()
            .max_by(|a, b| a.partial_cmp(b).unwrap())
            .unwrap(),
        1.0
    );

    reverse_sample(&mut data);
    assert_eq!(data[0], 1.0);

    fade_in_sample(&mut data, 2);
    assert_eq!(data[0], 0.0);

    fade_out_sample(&mut data, 2);
    assert_eq!(*data.last().unwrap(), 0.0);

    let mut dc_data = vec![2.0, 4.0, 6.0];
    remove_dc_offset_sample(&mut dc_data);
    assert_eq!(dc_data, vec![-2.0, 0.0, 2.0]);

    // Step 698: Sample crossfade loop
    let mut loop_data = vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8];
    crossfade_sample_loop(&mut loop_data, 2, 6, 2);
    assert_eq!(loop_data.len(), 8);

    // Step 699: SampleMarker editor
    let mut editor = SampleEditor::new();
    editor.add_marker(100, "Transient 1");
    editor.add_marker(50, "Transient 0");
    assert_eq!(editor.markers[0].label, "Transient 0");
    assert!(editor.move_marker(0, 200));
    assert!(editor.remove_marker(0));

    // Step 700: Chop to pads
    let pads_signal = vec![0.1; 400];
    let regions = chop_sample_to_pads(&pads_signal, 44100, 4);
    assert!(!regions.is_empty());
    assert!(regions.len() <= 4);
}

#[test]
fn test_step761_to_step780_tier32_features() {
    use crate::param_controls::{
        compute_auto_crossfade, compute_pad_click_velocity, export_clip_to_sfz, get_drum_pad_color,
        get_wire_stroke_style, humanize_drum_pattern, load_fx_chain_preset,
        process_insert_fx_with_position, save_fx_chain_preset, set_effect_sidechain,
        DrumMachineGrid, FullScreenToggle, FxChainCompare, FxCompareSlot, InsertFxPosition,
        LayoutManager, PadChokeGroupManager, PadMuteGroupManager, PadNoteAssignmentTable,
        StageViewWindowConfig,
    };
    use std::collections::HashSet;
    use summoner_core::node::ProcessContext;
    use summoner_core::transport::Transport;
    use summoner_dsp::{DeesserNode, HarmonicExciterNode, NoiseGateNode, SignalProcessor};

    // Step 761: FX Chain Compare A/B
    let mut compare = FxChainCompare::default();
    assert_eq!(compare.active_slot, FxCompareSlot::SlotA);
    assert_eq!(compare.toggle_slot(), FxCompareSlot::SlotB);
    let dry = [1.0, 2.0];
    let wet = [0.5, 0.5];
    assert_eq!(compare.process_compare(&dry, &wet), &dry);

    // Step 762: FX Preset Save/Load
    let nodes = vec![summoner_project::schema::NodeConfig {
        kind: "NoiseGateNode".to_string(),
        params: std::collections::HashMap::new(),
        plugin_state: None,
    }];
    let preset = save_fx_chain_preset("Vocal Chain", &nodes);
    assert_eq!(preset.name, "Vocal Chain");
    let loaded = load_fx_chain_preset(&preset);
    assert_eq!(loaded.len(), 1);

    // Step 763: Pre/Post Fader Position Selector
    let input_samples = vec![1.0, 1.0];
    let fx_samples = vec![2.0, 2.0];
    let pre_out = process_insert_fx_with_position(
        InsertFxPosition::PreFader,
        0.5,
        &input_samples,
        &fx_samples,
    );
    assert_eq!(pre_out, vec![1.0, 1.0]);
    let post_out = process_insert_fx_with_position(
        InsertFxPosition::PostFader,
        0.5,
        &input_samples,
        &fx_samples,
    );
    assert_eq!(post_out, vec![2.0, 2.0]);

    // Step 764: Sidechain source selector
    let mut sidechain_cfgs = Vec::new();
    set_effect_sidechain(&mut sidechain_cfgs, 0, Some(42));
    assert_eq!(sidechain_cfgs[0].sidechain_source_track_id, Some(42));

    // Step 765: Node graph wire style
    let wire_style = get_wire_stroke_style(true);
    assert!(wire_style.stroke_dashed);

    // Step 766: NoiseGateNode
    let transport = Transport::new(44100, 120.0);
    let ctx = ProcessContext::from_transport(&transport);
    let mut gate = NoiseGateNode::new();
    let in_buf = vec![0.0001f32; 64];
    let mut out_buf = vec![0.0f32; 64];
    gate.process_block(&[&in_buf[..]], &mut [&mut out_buf[..]], &ctx);
    assert!(out_buf.iter().all(|v| v.abs() < 0.001));

    // Step 767: DeesserNode
    let mut deesser = DeesserNode::new();
    let mut deesser_out = vec![0.0f32; 64];
    deesser.process_block(&[&in_buf[..]], &mut [&mut deesser_out[..]], &ctx);
    assert_eq!(deesser.name(), "DeesserNode");

    // Step 768: HarmonicExciterNode
    let mut exciter = HarmonicExciterNode::new();
    let mut exciter_out = vec![0.0f32; 64];
    let exciter_in = vec![0.5f32; 64];
    exciter.process_block(&[&exciter_in[..]], &mut [&mut exciter_out[..]], &ctx);
    assert!(exciter_out.iter().any(|v| *v != 0.0));

    // Step 769: Auto-Crossfade
    let fade = compute_auto_crossfade(0.0, 4.0, 3.5, 0.5);
    assert_eq!(fade, Some((0.5, 0.5)));

    // Step 770: Export Clip to SFZ
    let temp_dir = std::env::temp_dir().join("summoner_sfz_export_test");
    let pcm = vec![0.1f32; 100];
    let (wav_p, sfz_p) = export_clip_to_sfz("test_clip", &pcm, 44100, 60, &temp_dir).unwrap();
    assert!(wav_p.exists());
    assert!(sfz_p.exists());
    let _ = std::fs::remove_dir_all(&temp_dir);

    // Step 771: Drum Machine Grid
    let mut grid = DrumMachineGrid::default();
    assert!(!grid.is_step_active(0, 0));
    assert!(grid.toggle_step(0, 0));
    assert!(grid.is_step_active(0, 0));

    // Step 772: Pad click velocity
    let vel = compute_pad_click_velocity(0.0, 100.0);
    assert_eq!(vel, 127);

    // Step 773: Pad color mapping
    let color = get_drum_pad_color(36);
    assert_eq!(color, [231, 76, 60]);

    // Step 774: Pad mute groups
    let mut mute_mgr = PadMuteGroupManager::default();
    mute_mgr.set_pad_mute_group(0, 1);
    mute_mgr.set_pad_mute_group(1, 1);
    let mut active_pads = HashSet::new();
    mute_mgr.trigger_pad(0, &mut active_pads);
    mute_mgr.trigger_pad(1, &mut active_pads);
    assert!(!active_pads.contains(&0));
    assert!(active_pads.contains(&1));

    // Step 775: Pad note assignment
    let mut assign_table = PadNoteAssignmentTable::default();
    assign_table.assign_note(0, 36, "Kick Drum");
    let (note, label) = assign_table.get_note(0);
    assert_eq!(note, 36);
    assert_eq!(label, "Kick Drum");

    // Step 776: Pad choke groups
    let mut choke_mgr = PadChokeGroupManager::default();
    choke_mgr.set_choke_group(0, 1);
    choke_mgr.set_choke_group(1, 1);
    let mut active_voices = vec![0];
    choke_mgr.choke_active_voices(1, &mut active_voices);
    assert_eq!(active_voices, vec![1]);

    // Step 777: Drum pattern humanize
    let mut steps = vec![summoner_project::schema::TrackerStepConfig {
        note: 60.0,
        velocity: 1.0,
        gate: 0.5,
        probability: 1.0,
        micro_shift: 0,
        ratchet: 1,
        ..Default::default()
    }];
    humanize_drum_pattern(&mut steps, 5.0, 10, 42);
    assert!(steps[0].micro_shift != 0 || steps[0].velocity != 1.0);

    // Step 778: Full-screen toggle
    let mut fs = FullScreenToggle::default();
    assert!(fs.handle_key_event(true));

    // Step 779: Always-on-top mode
    let mut stage_cfg = StageViewWindowConfig::default();
    assert!(stage_cfg.toggle_always_on_top());

    // Step 780: Layout manager
    let mut layout_mgr = LayoutManager::default();
    let mut vis = std::collections::HashMap::new();
    vis.insert("Mixer".to_string(), true);
    let mut sizes = std::collections::HashMap::new();
    sizes.insert("Mixer".to_string(), (300.0, 400.0));
    layout_mgr.save_layout("Mixing", vis.clone(), sizes.clone());
    let restored = layout_mgr.restore_layout("Mixing").unwrap();
    assert_eq!(restored.panel_visibility, vis);
}

#[test]
fn test_step781_to_step800_tier32_final_features() {
    use crate::param_controls::{
        create_preset_from_subgraph, generate_bug_report_url, get_default_layout_presets,
        get_github_feature_request_url, get_node_graph_lod, get_unique_node_types_used,
        search_project, AppearancePreferencesConfig, AudioPreferencesConfig,
        DependencyGraphOverview, LayoutHotkeyManager, MidiPreferencesConfig, NodeGraphLod,
        PluginsPreferencesConfig, PreferencesCategory, PreferencesState, ProjectStatistics,
        SearchResultKind, ShortcutsPreferencesConfig, SignalFlowAnimation, SubGraphGroup,
        TimelineZoomState, ViewZoomPersistence,
    };
    use summoner_project::schema::{
        ConnectionConfig, NodeConfig, ProjectConfig, SequenceConfig, TrackConfig,
    };

    // Step 781: Default layout presets
    let presets = get_default_layout_presets();
    assert!(presets.contains_key("Composition"));
    assert!(presets.contains_key("Mixing"));
    assert!(presets.contains_key("Mastering"));
    assert!(presets.contains_key("Live"));

    // Step 782: Layout hotkeys
    let hk_mgr = LayoutHotkeyManager::new_default();
    assert_eq!(hk_mgr.handle_hotkey("F1"), Some("Composition"));
    assert_eq!(hk_mgr.handle_hotkey("F2"), Some("Mixing"));

    // Step 783: Timeline zoom helper
    let mut zoom_state = TimelineZoomState::default();
    assert_eq!(zoom_state.zoom_to_fit(10.0, 1000.0), 100.0);
    assert_eq!(zoom_state.zoom_to_selection(2.0, 6.0, 400.0), 100.0);

    // Step 784: Per-view zoom persistence
    let view_zoom = ViewZoomPersistence::default();
    assert_eq!(view_zoom.arranger_ppb, 50.0);

    // Prepare test project for steps 785-788
    let mut proj = ProjectConfig::default();
    let track = TrackConfig {
        id: 1,
        name: "Lead Synth".to_string(),
        sequence: Some(SequenceConfig {
            clip_name: Some("Lead Pattern".to_string()),
            ..Default::default()
        }),
        nodes: vec![
            NodeConfig {
                kind: "OscSine".to_string(),
                params: [("freq".to_string(), 440.0)].into_iter().collect(),
                plugin_state: None,
            },
            NodeConfig {
                kind: "GainNode".to_string(),
                params: [("gain".to_string(), 0.8)].into_iter().collect(),
                plugin_state: None,
            },
        ],
        ..Default::default()
    };
    proj.tracks.push(track);

    // Step 785: Find in project
    let search_res = search_project(&proj, "Lead");
    assert!(search_res
        .iter()
        .any(|r| r.kind == SearchResultKind::Track && r.name == "Lead Synth"));
    assert!(search_res
        .iter()
        .any(|r| r.kind == SearchResultKind::Clip && r.name == "Lead Pattern"));

    // Step 786: Project statistics
    let stats = ProjectStatistics::compute(&proj);
    assert_eq!(stats.total_tracks, 1);
    assert_eq!(stats.total_clips, 1);
    assert_eq!(stats.total_nodes, 2);
    assert_eq!(stats.total_parameters, 2);

    // Step 787: Node Usage
    let node_types = get_unique_node_types_used(&proj);
    assert_eq!(
        node_types,
        vec!["GainNode".to_string(), "OscSine".to_string()]
    );

    // Step 788: Dependency graph overview
    let connections = vec![ConnectionConfig {
        from: "0".to_string(),
        to: "1".to_string(),
    }];
    let dep_graph = DependencyGraphOverview::from_connections(&connections);
    assert_eq!(dep_graph.adjacency.get(&0), Some(&vec![1]));

    // Step 789: Signal flow animation
    let mut anim = SignalFlowAnimation::default();
    let phase = anim.step(0.1);
    assert!(phase > 0.0);
    let dot_pos = anim.compute_dot_position((0.0, 0.0), (100.0, 200.0));
    assert!(dot_pos.0 > 0.0 && dot_pos.1 > 0.0);

    // Step 790: LOD switching in Node Graph
    assert_eq!(get_node_graph_lod(1.0), NodeGraphLod::Detailed);
    assert_eq!(get_node_graph_lod(0.5), NodeGraphLod::Simplified);
    assert_eq!(get_node_graph_lod(0.2), NodeGraphLod::Compact);

    // Step 791: Subgraph group
    let mut group = SubGraphGroup::new(100, "Osc Group", vec![0, 1]);
    assert!(!group.collapsed);
    assert!(group.toggle_collapsed());
    assert!(group.collapsed);

    // Step 792: Preset from subgraph
    let nodes = proj.tracks[0].nodes.as_slice();
    let preset = create_preset_from_subgraph(&group, nodes, "My Osc Preset");
    assert_eq!(preset.name, "My Osc Preset");
    assert_eq!(preset.device_kind, "Subgraph");

    // Step 793: Feature request URL
    assert!(get_github_feature_request_url().contains("issues/new"));

    // Step 794: Report bug URL
    let bug_url = generate_bug_report_url("Windows 11", "v1.0.0");
    assert!(bug_url.contains("Bug%20Report"));
    assert!(bug_url.contains("Windows%2011"));

    // Step 795-800: Preferences panels
    let pref_state = PreferencesState::default();
    assert_eq!(pref_state.active_category, PreferencesCategory::Audio);

    let audio_pref = AudioPreferencesConfig::default();
    assert_eq!(audio_pref.sample_rate, 44100);

    let midi_pref = MidiPreferencesConfig::default();
    assert_eq!(midi_pref.latency_ms, 5.0);

    let app_pref = AppearancePreferencesConfig::default();
    assert_eq!(app_pref.theme, "Dark");

    let mut sc_pref = ShortcutsPreferencesConfig::default();
    sc_pref.set_binding("Play", "Space");
    assert_eq!(sc_pref.get_binding("Play"), Some("Space"));

    let plug_pref = PluginsPreferencesConfig::default();
    assert!(plug_pref.safe_mode);
}
