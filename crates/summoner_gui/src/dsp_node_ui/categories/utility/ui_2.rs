// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "FederatedMarketplace" => Box::new(
            GenericDspNodeUi::new("FederatedMarketplace", "Decentralized Soundpack & Plugin Marketplace HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("catalog_cache_ttl_hours", "Marketplace Metadata Catalog Refresh TTL", 1.0, 72.0, 12.0, "h", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("asset_signature_verification", "Cryptographic Publisher Signature Rigor", vec!["Strict Ed25519 Required".into(), "Warn on Unsigned".into(), "Allow Development Builds".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_local_download_cache_gb", "Audition Preview Cache Storage Cap", 2.0, 100.0, 20.0, "GB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("preview_audio_bitrate_kbps", "Sample Pack Preview Streaming Bitrate", vec!["64 kbps (Mobile/Fast)".into(), "128 kbps (Standard)".into(), "256 kbps (High Quality)".into(), "320 kbps (Studio MP3)".into()], 2, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_check_plugin_updates", "Automatic Background Plugin Update Checks", true, (34, 197, 94)))
        ),
        "ZkPatchVerifier" => Box::new(
            GenericDspNodeUi::new("ZkPatchVerifier", "Zero-Knowledge Preset & Bytecode Verifier HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("proof_verification_rigor", "Zero-Knowledge Proof Verification Rigor", vec!["Fast Checksum Check".into(), "ZK-SNARK Groth16".into(), "PLONK Constraint Proof".into(), "Full Formal Verification".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_instruction_count_budget", "Virtual Machine Opcode Execution Budget", 1000.0, 1000000.0, 50000.0, "ops", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("memory_safety_bounds_check", "Static Array & Buffer Memory Bounds Check", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("audit_trail_logging_enable", "Tamper-Proof Receipt Audit Trail Logging", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("zero_allocation_guarantee_enforce", "Enforce Zero Heap Allocations in Audio Loop", true, (168, 85, 247)))
        ),
        "ContinuousBackupEngine" => Box::new(
            GenericDspNodeUi::new("ContinuousBackupEngine", "Continuous Non-Blocking Session Backup HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("journal_tick_rate_seconds", "Incremental Journal Write Cadence Rate", 0.5, 30.0, 2.0, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("deduplication_block_size_kb", "Content-Defined Chunk Deduplication Size", vec!["16 KB (Fine-Grained)".into(), "64 KB (Balanced)".into(), "256 KB (Large Audio)".into(), "1024 KB (Fast I/O)".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_rollback_depth_actions", "Maximum Rolling Undo Actions Rollback Depth", 50.0, 2000.0, 500.0, "actions", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("disk_quota_storage_limit_gb", "Journal History Total Storage Disk Quota", 1.0, 50.0, 8.0, "GB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("background_flush_low_priority", "Low-Priority Background Thread Disk Flush", true, (34, 197, 94)))
        ),
        "WebSocketSyncTransport" => Box::new(
            GenericDspNodeUi::new("WebSocketSyncTransport", "Real-Time WebSocket Sync Protocol HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("cloud_server_url_port", "Collaborative Cloud Server Endpoint", vec!["wss://cloud.summoner.audio:443".into(), "wss://eu-west.summoner.audio:443".into(), "wss://us-east.summoner.audio:443".into(), "ws://127.0.0.1:9001 (Local)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("heartbeat_ping_interval_sec", "Keep-Alive Ping Heartbeat Cadence", 1.0, 60.0, 10.0, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("reconnect_backoff_max_sec", "Maximum Exponential Reconnection Backoff", 1.0, 120.0, 30.0, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("compression_threshold_bytes", "Payload WebSocket Compression Threshold", 64.0, 4096.0, 512.0, "bytes", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("binary_protocol_framing", "Use Packed Binary Protocol Framing", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("auto_reconnect_on_disconnect", "Automatic Connection Loss Recovery", true, (56, 189, 248)))
        ),
        "CursorTracker" => Box::new(
            GenericDspNodeUi::new("CursorTracker", "Multi-User Remote Collaborator Cursor HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("cursor_broadcast_rate_hz", "Cursor Coordinates Broadcast Cadence", 5.0, 120.0, 30.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cursor_lerp_smoothing_factor", "Remote Cursor Linear Interpolation Smoothing", 0.05, 1.0, 0.35, "factor", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("show_remote_selection_bounds", "Display Collaborator Clip & Track Selections", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("collaborator_color_palette", "User Color Attribution Visual Scheme", vec!["Pastel Distinct".into(), "Vibrant Neon".into(), "High Contrast WCAG".into(), "Role Monochromatic".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("display_remote_user_labels", "Render Floating Username Badges", true, (34, 197, 94)))
        ),
        "CloudBranchingManager" => Box::new(
            GenericDspNodeUi::new("CloudBranchingManager", "Project Branch & Pull Request Review HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("active_branch_strategy", "Project Revision Branching Topology", vec!["Linear Main (Direct)".into(), "Feature Topic Branches".into(), "Fork & Pull Request".into(), "Snapshot Forking".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("three_way_merge_driver", "Three-Way Merge Reconciliation Algorithm", vec!["CRDT Auto-Reconcile".into(), "Interactive Diff Editor".into(), "Latest Timestamp Wins".into(), "Manual Conflict Gate".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("auto_fetch_remote_commits", "Periodic Background Remote Branch Polling", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("retention_prune_merged_branches", "Auto-Prune Merged Feature Branches", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_commit_tree_depth", "Branch Commit History Retention Limit", 10.0, 500.0, 100.0, "commits", (34, 197, 94)))
        ),
        "CloudAssetSync" => Box::new(
            GenericDspNodeUi::new("CloudAssetSync", "Content-Addressed BLAKE3 Cloud Asset Sync HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("asset_chunk_block_size_kb", "Content-Defined Chunking Block Size", vec!["32 KB (Fast Fine)".into(), "64 KB (Balanced)".into(), "128 KB (Large Samples)".into(), "512 KB (WAV Blocks)".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_concurrent_chunk_transfers", "Maximum Parallel Asset Transfer Streams", 1.0, 16.0, 4.0, "streams", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bandwidth_throttle_upload_mbps", "Asset Upload Bandwidth Throttle Ceiling", 1.0, 500.0, 50.0, "Mbps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("blake3_deduplication_cache_gb", "Local Deduplication Content Storage Quota", 1.0, 100.0, 20.0, "GB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("verify_blake3_integrity_hashes", "Verify BLAKE3 Hashes on Receipt", true, (34, 197, 94)))
        ),
        "AutomatedCloudBackup" => Box::new(
            GenericDspNodeUi::new("AutomatedCloudBackup", "Geo-Distributed Cloud Backup Scheduler HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("cloud_backup_cadence_min", "Automated Cloud Snapshot Backup Cadence", 5.0, 120.0, 15.0, "min", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("retention_geo_redundant_copies", "Geo-Redundant Region Replica Count", 1.0, 5.0, 3.0, "regions", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("encryption_at_rest_cipher", "Cloud Storage Encryption-at-Rest Cipher", vec!["ChaCha20-Poly1305".into(), "AES-256-GCM".into(), "Zero-Knowledge Enclave".into(), "Unencrypted (Private LAN)".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("point_in_time_recovery_days", "Point-in-Time Recovery Retention Window", 1.0, 90.0, 30.0, "days", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("defer_during_audio_record", "Defer Cloud Backup Upload During Recording", true, (34, 197, 94)))
        ),
        "AccessControlPolicy" => Box::new(
            GenericDspNodeUi::new("AccessControlPolicy", "Role-Based Workspace Access Control HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("default_guest_permission_role", "Default Permission Role for New Guests", vec!["Read-Only Audition".into(), "Commenter & Marker".into(), "Stem Editor".into(), "Full Co-Producer".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("require_multi_factor_auth", "Require MFA for Write & Publish Operations", false, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("stem_download_watermarking", "Imperceptible Acoustic Stem Watermarking", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("session_lock_timeout_min", "Inactivity Session Screen Lock Timeout", 5.0, 240.0, 30.0, "min", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("audit_access_log_level", "Security Audit Log Detail Verbosity", vec!["None".into(), "Errors Only".into(), "Edit Actions".into(), "Verbose Telemetry".into()], 2, (34, 197, 94)))
        ),
        "RenderFarmDispatchApi" => Box::new(
            GenericDspNodeUi::new("RenderFarmDispatchApi", "Headless Cloud Render Farm Dispatcher HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("target_worker_cluster", "Cloud Render Compute Worker Cluster", vec!["Local LAN Swarm".into(), "Summoner Cloud EU".into(), "Summoner Cloud US".into(), "Custom S3/Compute".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("render_priority_tier", "Compute Priority & Execution Tier", vec!["Low (Batch Eco)".into(), "Standard (Normal)".into(), "High (Priority Studio)".into(), "Immediate Real-Time".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_allocated_compute_cores", "Maximum Parallel Distributed CPU Cores", 2.0, 128.0, 16.0, "cores", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("job_timeout_minutes", "Render Job Execution Timeout Window", 5.0, 180.0, 30.0, "min", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_stitch_rendered_stems", "Auto-Stitch Rendered Chunks Upon Completion", true, (34, 197, 94)))
        ),
        "E2eeProjectEncryptor" => Box::new(
            GenericDspNodeUi::new("E2eeProjectEncryptor", "End-to-End Zero-Knowledge Project Cryptor HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("envelope_cipher_mode", "Authenticated Symmetric Stream Cipher", vec!["ChaCha20-Poly1305-AEAD".into(), "AES-256-GCM Hardware".into(), "Quantum-Resistant Kyber-1024".into(), "Twofish-256".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("key_derivation_argon2_iterations", "Argon2id Memory Hardening Iterations", 1.0, 10.0, 3.0, "passes", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("key_derivation_memory_mb", "Argon2id Key Derivation Memory Footprint", 32.0, 1024.0, 256.0, "MB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("ephemeral_session_key_ratchet", "Cryptographic Forward-Secret Key Ratchet", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("wipe_decrypted_keys_on_idle", "Wipe Decrypted Key Cache During Workstation Idle", true, (34, 197, 94)))
        ),
        "OfflineChangeQueue" => Box::new(
            GenericDspNodeUi::new("OfflineChangeQueue", "Resilient Offline Mutation Journal & Replay HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_queued_offline_ops", "Maximum Queued Mutation Operations", 100.0, 50000.0, 5000.0, "ops", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("disk_spillover_storage_mb", "Local Journal Disk Spillover Capacity", 10.0, 500.0, 100.0, "MB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("conflict_resolution_mode", "Reconnection Conflict Replay Strategy", vec!["Automatic CRDT Convergence".into(), "Prompt User on Conflict".into(), "Server Overwrite".into(), "Local Preserved as Branch".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("drain_rate_burst_limit", "Reconnection Queue Drain Rate Throttle", 10.0, 500.0, 100.0, "ops/s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("sync_status_badge_visible", "Render Offline Queue Status Badge in Top Bar", true, (34, 197, 94)))
        ),
        "GitHubActionsBotIntegration" => Box::new(
            GenericDspNodeUi::new("GitHubActionsBotIntegration", "CI Audio Test Bot & PR Audio Diff HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("ci_target_platform", "Continuous Integration Target Runner OS", vec!["Linux x86_64 Headless".into(), "macOS Universal Metal".into(), "Windows x86_64 DirectX".into(), "Multi-OS Matrix".into()], 3, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("regression_render_tolerance_db", "Sample-Exact Audio Null Test Ceiling", -120.0, -40.0, -80.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("post_pr_waveform_image_diffs", "Render Spectrogram Diffs in PR Comments", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("check_dsp_deadline_violations", "Fail CI on Real-Time Buffer Deadline Overruns", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("bot_comment_verbosity", "GitHub Pull Request Comment Verbosity", vec!["Minimal Pass/Fail".into(), "Summary & Stats".into(), "Detailed Audio Diffs".into(), "Verbose Stack Trace".into()], 1, (34, 197, 94)))
        ),
        "TemplateMarketplace" => Box::new(
            GenericDspNodeUi::new("TemplateMarketplace", "Interactive Project Template Repository HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("genre_filter_category", "Production Template Genre Filter", vec!["All Genres".into(), "Electronic & Techno".into(), "Cinematic & Orchestral".into(), "Hip-Hop & Trap".into(), "Ambient & Experimental".into(), "Rock & Metal".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("include_bundled_samples", "Download Bundled Stems & Audio Samples", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("audio_audition_volume_db", "Template Preview Audio Audition Gain", -24.0, 6.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("cache_template_artwork", "Cache Artwork & Visual Demo Cards Locally", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_featured_carousel_items", "Featured Community Templates Carousel Count", 3.0, 20.0, 8.0, "items", (34, 197, 94)))
        ),
        "GitSessionDag" => Box::new(
            GenericDspNodeUi::new("GitSessionDag", "Git DAG Commit & Nonlinear Undo Tree HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("micro_commit_interval_actions", "Granular Micro-Commit Action Threshold", 1.0, 50.0, 5.0, "actions", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("dag_branch_collapse_depth", "Undo Branch Auto-Collapse Visual Threshold", 5.0, 100.0, 20.0, "commits", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("auto_garbage_collect_loose_objects", "Periodic Git Garbage Collection & Repack", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("commit_signing_gpg_enable", "Sign Session Commits with GPG Key", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("visualizer_tree_orientation", "Undo Tree Visual Layout Orientation", vec!["Vertical Compact".into(), "Horizontal Flow".into(), "Graphviz Orthogonal".into(), "Radial Tree".into()], 0, (34, 197, 94)))
        ),
        "ApiChangelogGenerator" => Box::new(
            GenericDspNodeUi::new("ApiChangelogGenerator", "DSP API Parameter Reflection Auditor HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("api_diff_target_version", "Baseline Comparison Release Version", vec!["Latest Git Tag".into(), "Semantic Major 1.0".into(), "Current Branch HEAD".into(), "Custom Commit Ref".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("include_private_d_nodes", "Audit Internal Non-Exported DSP Shims", false, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("markdown_changelog_format", "Generated Changelog Document Format", vec!["KeepAChangelog Markdown".into(), "JSON Schema Diff".into(), "HTML Release Notes".into(), "Plain Summary".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("breakage_severity_audit", "Highlight Breaking Parameter Changes", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("export_parameter_migration_map", "Generate Automated Preset Migration Table", true, (34, 197, 94)))
        ),
        "LuaProfiler" => Box::new(
            GenericDspNodeUi::new("LuaProfiler", "Real-Time Lua DSP Execution Profiler HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("profiler_sampling_interval_us", "Microsecond Profiling Sampling Cadence", 10.0, 1000.0, 50.0, "us", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("top_slowest_functions_count", "Top Bottleneck Functions Listed", 5.0, 50.0, 15.0, "funcs", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("detect_gc_pause_spikes", "Detect Lua Garbage Collector Pauses", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("flamegraph_visualizer_enable", "Render Interactive SVG Flamegraph in GUI", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_profiler_memory_overhead_mb", "Maximum Profiler Trace Buffer Memory Limit", 4.0, 64.0, 16.0, "MB", (34, 197, 94)))
        ),
        "LiveClipMatrix" => Box::new(
            GenericDspNodeUi::new("LiveClipMatrix", "Live Session Non-Linear Clip Matrix & Scene Launcher HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("clip_quantization_interval", "Clip Launch Quantization Interval", vec!["1/16 Note".into(), "1/8 Note".into(), "1/4 Note".into(), "1 Bar".into(), "2 Bars".into(), "Off".into()], 3, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("follow_action_probability", "Follow-Action Transition Probability", 0.0, 1.0, 0.8, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("launch_mode", "Clip Trigger Launch Behavior", vec!["Trigger".into(), "Gate".into(), "Toggle".into(), "Repeat".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("legato_clip_transition", "Legato Playback Phase Preservation", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("scene_tempo_sync_enable", "Scene Master Tempo & Meter Sync", true, (34, 197, 94)))
        ),
        "CompingTakeManager" => Box::new(
            GenericDspNodeUi::new("CompingTakeManager", "Multi-Take Audio Comping Lane & Crossfade Editor HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("comp_crossfade_time_ms", "Comp Transition Crossfade Duration", 1.0, 100.0, 10.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("crossfade_curve_type", "Comp Crossfade Mathematical Curve", vec!["Equal Power".into(), "Linear".into(), "S-Curve".into(), "Exponential".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("active_take_lane_index", "Active Selected Audio Take Lane", 1.0, 16.0, 1.0, "lane", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("audition_solo_current_take", "Audition Solo Selected Take Lane", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_heal_comp_splits", "Auto-Heal Redundant Comp Region Splits", true, (34, 197, 94)))
        ),
        "MidiStreamAnalyzer" => Box::new(
            GenericDspNodeUi::new("MidiStreamAnalyzer", "Real-Time MIDI Stream Inspector & Event Filter HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("event_buffer_capacity", "Circular Event Log Buffer Capacity", 128.0, 4096.0, 1024.0, "events", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("filter_active_sensing_clock", "Suppress Active Sensing & Raw Clock Packets", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cc_transformation_channel", "Continuous Controller Target Channel", 1.0, 16.0, 1.0, "ch", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("jitter_measurement_window_ms", "Packet Jitter Moving Average Window", 10.0, 500.0, 100.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("hex_dump_stream_log", "Render Hexadecimal Byte Dump in HUD", false, (34, 197, 94)))
        ),
        "MidiClockSyncHub" => Box::new(
            GenericDspNodeUi::new("MidiClockSyncHub", "Master MIDI Clock, DIN Sync & Jitter Compensator HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("clock_source_mode", "Master Clock Source Synchronization Master", vec!["Internal Master DAW Clock".into(), "External MIDI In Clock".into(), "DIN Sync Pulse 24 PPQN".into(), "PTP Network Clock".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_tempo_bpm", "Master Transport Metronome Tempo", 30.0, 300.0, 120.0, "BPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase_offset_adjustment_ms", "Manual Clock Latency Phase Offset Trim", -50.0, 50.0, 0.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pll_smoothing_damping", "Phase-Locked Loop Drift Damping Factor", 0.1, 1.0, 0.6, "damping", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("send_start_stop_messages", "Transmit Real-Time System Start/Stop/Continue", true, (34, 197, 94)))
        ),
        "MidiMessageFilterMatrix" => Box::new(
            GenericDspNodeUi::new("MidiMessageFilterMatrix", "Multi-Channel MIDI Event Router & Velocity Curve Filter HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("input_midi_channel_mask", "Target Input Channel Filter Mask", 1.0, 16.0, 1.0, "channel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("velocity_curve_transfer", "Dynamic Velocity Transfer Response Curve", vec!["Linear Direct".into(), "Exponential Soft".into(), "Logarithmic Hard".into(), "S-Curve Compressed".into(), "Fixed 127".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("filter_pitch_bend_messages", "Mute / Filter Pitch Bend Message Stream", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("filter_polyphonic_aftertouch", "Mute / Filter Polyphonic Aftertouch Data", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transpose_semitones", "Real-Time Channel Pitch Transposition", -36.0, 36.0, 0.0, "st", (34, 197, 94)))
        ),
        "MultiTenantRenderManager" => Box::new(
            GenericDspNodeUi::new("MultiTenantRenderManager", "Parallel Stem Rendering & Multi-Job Pipeline Queue HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("parallel_worker_threads", "Parallel CPU Worker Threads Allocated", 1.0, 64.0, 8.0, "threads", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("render_chunk_size_samples", "Audio Block Processing Chunk Frame Size", 256.0, 16384.0, 2048.0, "samples", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("export_target_bit_depth", "Master Export Target Word Bit Depth", vec!["16-bit Integer PCM".into(), "24-bit Integer PCM".into(), "32-bit Float PCM".into(), "64-bit Double Float".into()], 1, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("normalize_stems_to_true_peak", "Apply -0.1 dBTP True-Peak Normalization", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("notify_system_on_completion", "Post OS Notification on Queue Completion", true, (34, 197, 94)))
        ),
        "HardwareEncoderController" => Box::new(
            GenericDspNodeUi::new("HardwareEncoderController", "Rotary Encoder Acceleration & Switch Debounce Conditioner HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("debounce_time_window_ms", "Mechanical Switch Debounce Window Duration", 1.0, 50.0, 8.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("encoder_acceleration_curve", "Rotary Knob Velocity Acceleration Profile", vec!["Linear 1:1".into(), "Quadratic Moderate".into(), "Cubic High Velocity".into(), "Adaptive Stepped".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pulses_per_revolution", "Hardware Quadrature Pulses Per Revolution (PPR)", 12.0, 64.0, 24.0, "PPR", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("click_detent_haptic_feedback", "Detent Click Haptic Vibration Impulse", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("invert_rotary_direction", "Invert Clockwise / Counter-Clockwise Polarities", false, (34, 197, 94)))
        ),
        "ClapPluginHostBridge" => Box::new(
            GenericDspNodeUi::new("ClapPluginHostBridge", "CLAP Polyphonic MPE Host & Modulation Sandbox HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("clap_polyphonic_modulation_slots", "Per-Note Polyphonic Modulation Voice Channels", 1.0, 32.0, 8.0, "slots", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("sample_accurate_automation", "Sample-Accurate Parameter Automation Framing", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("remote_process_isolation_guard", "Crash-Proof Out-of-Process Shared Memory Guard", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("gui_frame_rate_fps", "Embedded Plugin GUI Viewport Refresh Cadence", vec!["30 FPS Standard".into(), "60 FPS Smooth".into(), "120 FPS High-Refresh".into(), "144 FPS Pro".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("thread_pool_worker_count", "CLAP Multi-Core Audio Thread Pool Size", 1.0, 16.0, 4.0, "threads", (34, 197, 94)))
        ),
        "HardwareSurfaceController" => Box::new(
            GenericDspNodeUi::new("HardwareSurfaceController", "Ableton Push, Launchpad & MCU Motorized Fader Surface HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("connected_control_surface_protocol", "Connected Hardware Surface Communication Protocol", vec!["Ableton Push 2/3 Embedded".into(), "Novation Launchpad Pro MK3".into(), "Mackie Control Universal (MCU)".into(), "Behringer X-Touch / HUI".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("fader_motor_response_speed", "Motorized Fader Servo Tracking Response Speed", 10.0, 100.0, 60.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("rgb_led_brightness", "RGB Pad Matrix Backlight Illumination Level", 10.0, 100.0, 80.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rotary_lcd_strip_contrast", "LCD / OLED Scribble Strip Display Contrast", 20.0, 100.0, 85.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("touch_sensitive_motor_touch_override", "Capacitive Fader Touch Motor Override Guard", true, (34, 197, 94)))
        ),
        "AnalogSyncTransceiver" => Box::new(
            GenericDspNodeUi::new("AnalogSyncTransceiver", "Eurorack CV/Gate, DIN Sync & BLE-MIDI Transceiver HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("cv_volts_per_octave_scale", "Analog CV Output Pitch Scaling Calibration", vec!["1.0 V/Oct (Eurorack/Moog)".into(), "1.2 V/Oct (Buchla)".into(), "Hz/V (Korg/Yamaha)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gate_trigger_voltage_v", "Gate & Trigger Pulse Amplitude Level", 3.3, 12.0, 5.0, "V", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("din_sync_clock_rate", "Roland DIN Sync Vintage Clock Multiplier", vec!["Sync24 (Roland Standard)".into(), "Sync48 (Korg DDM)".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("ble_midi_advertising_enable", "Broadcast Bluetooth Low Energy MIDI Beacon", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cv_output_calibration_offset_mv", "DAC DC Output Offset Trimming Calibration", -100.0, 100.0, 0.0, "mV", (34, 197, 94)))
        ),
        "WasmPackageExporter" => Box::new(
            GenericDspNodeUi::new("WasmPackageExporter", "WebAssembly & AudioWorklet Standalone Bundle Packager HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("target_runtime_environment", "Target WASM Runtime Environment", vec!["Browser AudioWorklet".into(), "Node.js Headless".into(), "Standalone WASI".into(), "Deno Edge".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("simd_vector_extensions", "Enable WebAssembly 128-bit SIMD Acceleration", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("memory_page_allocation", "Initial Linear Memory Page Allocation", 16.0, 512.0, 64.0, "pages", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("optimization_level", "Binary Compiler Optimization Level", vec!["O0 (Debug)".into(), "O2 (Balanced)".into(), "O3 (Maximum Speed)".into(), "Oz (Minimal Size)".into()], 2, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("generate_typescript_bindings", "Emit TypeScript Type Definitions & Web Audio Wrapper", true, (34, 197, 94)))
        ),
        "RaspberryPiApplianceBuilder" => Box::new(
            GenericDspNodeUi::new("RaspberryPiApplianceBuilder", "Embedded Raspberry Pi Standalone Synth Appliance Builder HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("target_soc_architecture", "Target Embedded SoC Architecture", vec!["Raspberry Pi 5 (BCM2712 Quad Cortex-A76)".into(), "Raspberry Pi Zero 2 W (BCM2710A1)".into(), "Raspberry Pi 4B (BCM2711)".into(), "CM4 Compute Module".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("realtime_kernel_flavor", "Linux Kernel Latency Profile", vec!["PREEMPT_RT Real-Time Linux".into(), "Standard Low-Latency 1000Hz".into(), "Bare-Metal Audio Kernel".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("audio_hat_codec_driver", "Hardware I2S Audio HAT Codec Driver", vec!["HiFiBerry DAC+ Pro".into(), "IQaudio DAC Pro".into(), "Pisound Low-Latency Ultra".into(), "Generic I2S Master".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("headless_boot_time_seconds", "Target Cold-Boot to Audio Active Target", 1.0, 15.0, 3.5, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("read_only_root_filesystem", "OverlayFS Flash Corruption Protection Guard", true, (34, 197, 94)))
        ),
        "ProjectSemanticDiffer" => Box::new(
            GenericDspNodeUi::new("ProjectSemanticDiffer", "Visual Semantic Session & Node Graph AST Diff Inspector HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("semantic_diff_granularity", "AST Difference Inspection Scope", vec!["Node Graph & Topology".into(), "Parameter Values & Automation".into(), "Audio Regions & Timing".into(), "Full Deep AST Semantic".into()], 3, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tolerance_threshold_cents", "Microtonal Pitch Drift Alert Tolerance", 0.1, 50.0, 1.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gain_difference_threshold_db", "Audio Gain Variation Highlighting Threshold", 0.01, 6.0, 0.2, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("ignore_viewport_layout_changes", "Filter Cosmetic UI Pan/Zoom Layout Edits", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("auto_merge_conflict_strategy", "Three-Way Session Conflict Resolution Strategy", vec!["Three-Way Git Merge".into(), "Favor Working Tree (Mine)".into(), "Favor Remote Branch (Theirs)".into(), "Interactive Resolve".into()], 0, (34, 197, 94)))
        ),
        "SessionHotReloadWatcher" => Box::new(
            GenericDspNodeUi::new("SessionHotReloadWatcher", "Real-Time Filesystem Audio Session Hot-Reload Watcher HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("polling_interval_ms", "Filesystem Change Polling Cadence", 5.0, 1000.0, 25.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("crossfade_duration_ms", "Graph Hot-Swap Equal-Power Crossfade", 0.5, 100.0, 10.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("preserve_voice_stealing_state", "Preserve Active Polyphonic Voice Stealing", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_compile_rust_dsp_plugins", "Trigger Incremental Rust Compilation on Save", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("notification_verbosity", "Hot-Reload Status Notification Mode", vec!["Silent Background".into(), "Subtle Toast Status".into(), "Comprehensive Event Log".into(), "Strict Error Modal".into()], 1, (34, 197, 94)))
        ),
        "ProjectSchemaMigrator" => Box::new(
            GenericDspNodeUi::new("ProjectSchemaMigrator", "Schema Version Migrator & Deprecated Node Transformer HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("target_schema_version", "Target Session TOML Schema Specification", vec!["Schema v1 (Legacy 2024)".into(), "Schema v2 (CRDT 2025)".into(), "Schema v3 (Current 2026)".into(), "Schema v4-preview (Experimental)".into()], 2, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("deprecated_node_fallback_mode", "Deprecated Node Handling Policy", vec!["Auto-Upgrade Equivalent".into(), "Wrap in Legacy Shim".into(), "Flag Warning & Bypass".into(), "Strict Abort".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("backup_before_migrating", "Create Cryptographic Pre-Migration Snapshot", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("vacuum_stale_uuid_entries", "Purge Orphaned Automation Curves & Clips", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("compression_codec", "Session File Compression Format", vec!["Uncompressed TOML".into(), "Zstd Level 9 Fast".into(), "Zstd Level 19 Ultra".into()], 1, (34, 197, 94)))
        ),
        "PresetCachePrewarmer" => Box::new(
            GenericDspNodeUi::new("PresetCachePrewarmer", "Preset Wavetable Baking & Pre-Warmed Cache Compiler HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("wavetable_pre_render_voices", "Parallel Wavetable Render Worker Threads", 1.0, 16.0, 8.0, "threads", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bandlimited_tables_per_octave", "Bandlimited Fourier Tables Per Octave", 1.0, 12.0, 6.0, "tables", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("prewarm_memory_cache_mb", "Pre-Warmed RAM Cache Memory Pool", 64.0, 2048.0, 512.0, "MB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("compress_cached_mipmaps", "Compress In-Memory Tables with LZ4", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("cache_eviction_strategy", "Cache Pool Memory Eviction Policy", vec!["Least Recently Used (LRU)".into(), "Pin Flagship Presets".into(), "Session Working Set Only".into()], 0, (34, 197, 94)))
        ),
        "InteractiveAudioRepl" => Box::new(
            GenericDspNodeUi::new("InteractiveAudioRepl", "Interactive Real-Time DSP REPL & Script Evaluator HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("expression_evaluator_engine", "Scripting Language Execution Engine", vec!["Lua 5.4 JIT Engine".into(), "Lisp / Scheme Audio DSL".into(), "Rust Micro-Kernel JIT".into(), "Math Formula Parser".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_buffer_eval_latency_ms", "Evaluation Execution Timeout Budget", 1.0, 100.0, 5.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("live_signal_audition_bus", "Audition Monitoring Audio Bus", vec!["Master Output Bus".into(), "Cue / Headphone Bus".into(), "Dedicated Sandbox Bus".into(), "Muted / Visual Only".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("syntax_highlighting_theme", "Editor Syntax Highlighting Theme", vec!["Summoner Neon Dark".into(), "Solarized Cyberpunk".into(), "High-Contrast Monochrome".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_reload_on_enter_keystroke", "Evaluate Automatically on Shift+Enter", true, (34, 197, 94)))
        ),
        "DspScriptTestHarness" => Box::new(
            GenericDspNodeUi::new("DspScriptTestHarness", "Automated DSP Script Unit Testing & Benchmark Harness HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("test_suite_execution_target", "Test Suite Execution Scope", vec!["All Registered Scripts".into(), "Active Track Scripts Only".into(), "Benchmark Performance Suite".into(), "Memory Leak / Allocation Audit".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("realtime_deadline_margin_us", "Audio Thread Real-Time Deadline Margin", 10.0, 500.0, 50.0, "us", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_tolerated_jitter_samples", "Allowed Clock Jitter Tolerance", 0.0, 16.0, 1.0, "samples", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("generate_flamegraph_profile", "Generate Execution Flamegraph SVG", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("halt_pipeline_on_assertion_failure", "Halt Test Suite on First Failure", false, (34, 197, 94)))
        ),
        "BroadcastFormatTranscoder" => Box::new(
            GenericDspNodeUi::new("BroadcastFormatTranscoder", "Universal Broadcast Audio Transcoder (FLAC/Ogg/WAV) HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("target_audio_codec", "Output Destination Audio Codec Format", vec!["FLAC 24-bit Lossless".into(), "Ogg Vorbis 320kbps".into(), "Opus Voice/Music Low-Latency".into(), "Broadcast Wave (BWF) Linear PCM".into(), "MP3 LAME 320kbps".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("sample_rate_resampling_quality", "Bandlimited Sinc Resampling Quality", vec!["Sinc Best Quality (144dB SNR)".into(), "Sinc Medium Quality".into(), "Linear Fast Preview".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("dither_bit_reduction", "Re-quantization Word Length Dither", vec!["No Dither (Keep 24/32-bit)".into(), "TPDF Triangular".into(), "Optimized Noise Shaping".into()], 1, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("preserve_metadata_tags", "Preserve Audio Metadata & Broadcast BEXT", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("parallel_transcode_threads", "Concurrent CPU Transcode Worker Threads", 1.0, 32.0, 8.0, "threads", (34, 197, 94)))
        ),
        "MidiClockPllSynchronizer" => Box::new(
            GenericDspNodeUi::new("MidiClockPllSynchronizer", "Sample-Accurate Phase-Locked Loop MIDI Clock Master HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("pll_filter_bandwidth_hz", "PLL Tracking Loop Filter Bandwidth", 0.1, 10.0, 1.5, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("clock_multiplier_ppqn", "Output Clock Pulse Density (PPQN)", vec!["24 PPQN (Standard MIDI)".into(), "48 PPQN (Korg DIN)".into(), "96 PPQN (High-Res DAW)".into(), "1 PPQN (Analog Modular Pulse)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase_compensation_offset_us", "Hardware DAC Latency Phase Offset Trim", -5000.0, 5000.0, 0.0, "us", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("drift_correction_damping", "Phase Correction Damping Factor", 0.1, 1.0, 0.7, "damping", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("broadcast_midi_start_stop_triggers", "Transmit System Real-Time Start/Stop Packets", true, (34, 197, 94)))
        ),
        "PatchPrGenerator" => Box::new(
            GenericDspNodeUi::new("PatchPrGenerator", "GitHub Audio Patch Pull Request & Diff Generator HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("target_git_remote_branch", "Target Base Repository Branch", vec!["origin/master".into(), "origin/main".into(), "upstream/develop".into(), "feature/audio-patch".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("commit_message_semantic_prefix", "Conventional Commit Semantic Prefix", vec!["feat(patch): ".into(), "fix(dsp): ".into(), "chore(preset): ".into(), "perf(tuning): ".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("include_rendered_mp3_audition_stem", "Attach 15s MP3 Audition Audio Snippet", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_generate_param_diff_table", "Embed Markdown Parameter Difference Table", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("pr_draft_status", "Publish Pull Request as Draft", false, (34, 197, 94)))
        ),
        "AssetIntegrityAuditor" => Box::new(
            GenericDspNodeUi::new("AssetIntegrityAuditor", "BLAKE3 Cryptographic Audio Asset Integrity Auditor HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("audit_hash_algorithm", "Cryptographic Hash Algorithm Verification", vec!["BLAKE3 (High-Speed AVX2/AVX-512)".into(), "SHA-256".into(), "XXHash64 (Fast Non-Crypto)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("auto_relink_search_depth", "Missing Asset Auto-Relink Directory Depth", 1.0, 10.0, 4.0, "levels", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("verify_sample_rate_header", "Verify Audio Header Sample Rate Matches Session", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("quarantine_corrupt_files", "Quarantine Corrupted Sample Buffers Automatically", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("parallel_hasher_threads", "Concurrent Background Hashing Worker Threads", 1.0, 16.0, 4.0, "threads", (34, 197, 94)))
        ),
        "ProjectHealthValidator" => Box::new(
            GenericDspNodeUi::new("ProjectHealthValidator", "Project Structure & TOML Schema Health Validator HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("validation_strictness_level", "Schema Validation Strictness Profile", vec!["Permissive (Ignore Unknown Fields)".into(), "Standard Warning (Log Schema Drifts)".into(), "Strict CI/CD (Fail on Any Warning)".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("verify_node_kind_registry", "Enforce Valid Registered DSP Node Kinds", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("detect_orphaned_audio_routes", "Flag Dangling / Unconnected Track Sends", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("check_clip_boundary_overlaps", "Detect Non-Overlapping Clip Boundary Violations", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_diagnostic_warning_limit", "Maximum Displayed Diagnostic Warning Entries", 10.0, 200.0, 50.0, "warnings", (34, 197, 94)))
        ),
        "RealtimeCpuProfiler" => Box::new(
            GenericDspNodeUi::new("RealtimeCpuProfiler", "Real-Time Audio Thread Cycle & Block Profiler HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("profiling_sample_window_blocks", "Timing Averaging Window Size in Audio Blocks", 16.0, 1024.0, 256.0, "blocks", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("overrun_warning_threshold_pct", "Audio Thread Deadline Alert Margin", 50.0, 99.0, 85.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("track_breakdown_display_mode", "Per-Track Resource Sorting Mode", vec!["Highest CPU Consumption".into(), "Longest Processing Delay".into(), "Alphabetical Track Name".into(), "Track Graph Execution Order".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("detect_heap_allocations_in_dsp", "Trap Unexpected Heap Allocations Under AllocGuard", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("export_profiler_json_report", "Generate Detailed JSON Benchmark Dump on Stop", false, (34, 197, 94)))
        ),
        "CpalAudioDeviceInspector" => Box::new(
            GenericDspNodeUi::new("CpalAudioDeviceInspector", "CPAL Native Hardware Audio Host & Driver Inspector HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("audio_driver_host_api", "Target Audio Driver Host Subsystem", vec!["Default OS Host (WASAPI / CoreAudio / ALSA)".into(), "WASAPI Exclusive Low-Latency Mode".into(), "JACK / PipeWire Low-Latency Daemon".into(), "ASIO Low-Latency Audio Driver".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("requested_hardware_buffer_size", "Desired Hardware Audio Buffer Frames", vec!["32 Frames (0.7ms @ 48kHz)".into(), "64 Frames (1.3ms @ 48kHz)".into(), "128 Frames (2.7ms @ 48kHz)".into(), "256 Frames (5.3ms @ 48kHz)".into(), "512 Frames (10.7ms @ 48kHz)".into()], 2, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("target_dac_sample_rate", "Hardware DAC Sampling Frequency", vec!["44100 Hz (CD Audio)".into(), "48000 Hz (Broadcast Standard)".into(), "96000 Hz (High-Resolution Studio)".into(), "192000 Hz (Ultra High-Res)".into()], 1, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("channel_count_interleaved", "Hardware Output Channel Configuration", vec!["Stereo (2 Channels)".into(), "Surround 5.1 (6 Channels)".into(), "Immersive 7.1.4 (12 Channels)".into(), "Mono (1 Channel)".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("monitor_buffer_underruns", "Real-Time XRun / Underrun Glitch Logging", true, (34, 197, 94)))
        ),
        "DemucsNeuralStemSplitter" => Box::new(
            GenericDspNodeUi::new("DemucsNeuralStemSplitter", "Demucs v4 Hybrid Neural 4-Stem Audio Splitter HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("separation_stem_target", "Stem Extraction Focus Destination", vec!["Full 4-Stem Separation (All Stems)".into(), "Isolated Drums Stem Only".into(), "Isolated Bassline Stem Only".into(), "Isolated Vocals / Melody Stem Only".into(), "Residual Instrumental Accompaniment".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("overlap_window_hop_fraction", "Spectral Window Overlap Hop Ratio", 0.25, 0.75, 0.5, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spectral_mask_softness", "Frequency Mask Transition Softness", 0.1, 4.0, 1.2, "gamma", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("residual_ambient_bleed_db", "Background Residual Bleed Suppression", -60.0, -6.0, -24.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("write_individual_stem_wavs", "Export Separated Stems to WAV Files Automatically", true, (34, 197, 94)))
        ),
        "ClapStandaloneExporter" => Box::new(
            GenericDspNodeUi::new("ClapStandaloneExporter", "Standalone CLAP Audio Plugin Crate Exporter HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("target_clap_plugin_type", "Exported CLAP Plugin Category Descriptor", vec!["Instrument / Synthesizer Plugin".into(), "Audio Effect / Processor Plugin".into(), "MIDI FX / Sequencer Plugin".into(), "Spatial / Ambisonics Processor".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("embed_dsp_core_crate_mode", "Dependency Linking Architecture", vec!["Local Workspace Path Reference".into(), "Git Repository Submodule".into(), "Vendored In-Tree Source Code".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_clap_mpe_support", "Expose CLAP MPE Per-Note Timbre & Pressure", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_sample_accurate_params", "Expose Sample-Accurate Parameter Automation", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bundle_minimal_gui_embed", "Include Embedded Custom Egui Plugin GUI Window", true, (34, 197, 94)))
        ),
        "LuaSecuritySandboxAuditor" => Box::new(
            GenericDspNodeUi::new("LuaSecuritySandboxAuditor", "Lua DSP Script Sandbox Security & Memory Auditor HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("sandbox_enforcement_profile", "Security Isolation Sandbox Level", vec!["Strict Hardened DSP Sandbox (No OS/IO/FFI)".into(), "Balanced DSP (Math + Clock Access Only)".into(), "Developer Mode (Permit Local File Read)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("maximum_execution_instruction_budget", "Per-Block Lua Bytecode Execution Budget", 1000.0, 100000.0, 10000.0, "ops", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_permitted_script_memory_kb", "Per-Script Heap Memory Allocation Quota", 64.0, 4096.0, 512.0, "KB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("block_global_namespace_pollution", "Prevent Modifying Global Lua Environment", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("audit_realtime_memory_allocs", "Assert Zero Dynamic Allocations in Process Callback", true, (34, 197, 94)))
        ),
        "LuaAstLinterFormatter" => Box::new(
            GenericDspNodeUi::new("LuaAstLinterFormatter", "Lua DSP AST Syntax Linter & Code Formatter HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("code_style_indentation_spaces", "Source Code Indentation Rule", vec!["2 Spaces".into(), "4 Spaces".into(), "Tab Characters".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("warn_on_implicit_globals", "Report Warnings for Implicit Global Variables", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("warn_on_unused_function_args", "Highlight Unused Callback Function Arguments", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("maximum_cyclomatic_complexity", "Maximum Permitted Cyclomatic Complexity", 5.0, 50.0, 15.0, "complexity", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_format_on_file_save", "Auto-Format Source on Session Save Keystroke", true, (34, 197, 94)))
        ),
        "LuaBundleOptimizer" => Box::new(
            GenericDspNodeUi::new("LuaBundleOptimizer", "Lua Multi-Module Bundle Optimizer & Tree Shaker HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("optimization_pass_profile", "Code Bundle Optimization Level", vec!["None (Keep Debug Symbols & Comments)".into(), "Fast Minification (Strip Whitespace)".into(), "Aggressive Tree-Shaking & Dead Code Strip".into()], 2, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("mangle_local_identifiers", "Mangle Private Local Variable Names", false, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("inline_pure_math_functions", "Inline Pure Mathematical Helper Functions", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("emit_source_map_file", "Generate Debugging Source Map (v3)", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("precompile_lua_bytecode", "Precompile to Native LuaJIT / Lua Bytecode", false, (34, 197, 94)))
        ),
        "LuaDocumentationGenerator" => Box::new(
            GenericDspNodeUi::new("LuaDocumentationGenerator", "Lua DSP API Markdown Documentation Generator HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("documentation_output_format", "Generated Documentation Format", vec!["GitHub Flavored Markdown (GFM)".into(), "Standalone HTML Web Page".into(), "LaTeX Audio Engineering Paper".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("include_dsp_parameter_tables", "Embed Interactive Parameter Range & Default Tables", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("include_signal_flow_diagrams", "Generate Mermaid Signal Flow Routing Diagrams", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("include_unit_test_examples", "Embed Extracted Unit Test Execution Snippets", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("docstring_compliance_strictness", "Docstring Completeness Requirement", vec!["Lax (Warn Only)".into(), "Strict (Require Types & Descriptions for All Params)".into()], 0, (34, 197, 94)))
        ),
        "SmfMidiStreamExporter" => Box::new(
            GenericDspNodeUi::new("SmfMidiStreamExporter", "Standard MIDI File (SMF Type 0) Stream Exporter HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("smf_ticks_per_quarter_note", "MIDI File Time Division Resolution (PPQN)", vec!["480 PPQN (Studio Standard)".into(), "960 PPQN (High Precision)".into(), "192 PPQN (Vintage Sequencer)".into(), "96 PPQN (Hardware Compatible)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("include_tempo_meta_event", "Embed Project Transport BPM Meta Event", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("include_time_signature_event", "Embed Time Signature Meta Event (4/4)", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("export_active_track_only", "Export Selected Active Track vs All Tracks", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("velocity_scaling_multiplier", "Output MIDI Velocity Scaling Multiplier", 0.5, 1.5, 1.0, "gain", (34, 197, 94)))
        ),
        "LiveAudioMonitorEngine" => Box::new(
            GenericDspNodeUi::new("LiveAudioMonitorEngine", "Real-Time CPAL Audio Engine Hardware Playback Monitor HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("engine_playback_state", "Hardware Audio Engine Transport State", vec!["Playing (Active Real-Time DAC Output)".into(), "Paused (DAC Streams Silence)".into(), "Stopped (Audio Device Released)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("master_safety_limiter_threshold_dbfs", "Master DAC Output Safety Limiter Ceiling", -6.0, 0.0, -0.1, "dBFS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("audio_thread_underrun_count", "Accumulated Hardware Buffer Underruns (XRuns)", 0.0, 1000.0, 0.0, "underruns", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hardware_latency_reported_ms", "Reported Hardware Round-Trip Latency", 0.5, 100.0, 5.3, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("mute_on_extreme_dc_offset", "Instant Mute on Severe DC Offset / NaN Detection", true, (34, 197, 94)))
        ),
        "ProjectScaffoldWizard" => Box::new(
            GenericDspNodeUi::new("ProjectScaffoldWizard", "Interactive Session Scaffolding & Project Wizard HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("starter_project_template", "Session Archetype Starter Template", vec!["Electronic Production (Drums, Bass, AetherSynth, Reverb)".into(), "Cinematic Immersive Atmos (Spatial Audio + Ambisonics)".into(), "Microtonal Explorations (19-EDO + Scala Tuner)".into(), "Minimal Techno (Analog Kick + 303 Acid Synth)".into(), "Blank Modular Canvas (Zero Tracks)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("initial_session_tempo_bpm", "Initial Project Transport Tempo", 40.0, 240.0, 120.0, "BPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("default_time_signature", "Default Master Time Signature", vec!["4/4 Standard Common Time".into(), "3/4 Waltz Time".into(), "7/8 Asymmetric Balkan Meter".into(), "5/4 Dave Brubeck Time".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("initialize_git_dag_repository", "Initialize Git Session DAG Repository in Project Root", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("create_default_audio_assets_folder", "Create Local assets/ and stems/ Subdirectories", true, (34, 197, 94)))
        ),
        "PresenceSyncServer" => Box::new(
            GenericDspNodeUi::new("PresenceSyncServer", "Multi-User Presence & Viewport Synchronization Engine HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("heartbeat_interval_ms", "Presence Heartbeat Broadcast Interval", 50.0, 2000.0, 250.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cursor_interpolation_smoothness", "Remote Cursor Slew Interpolation", 0.0, 1.0, 0.8, "smooth", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_active_remote_collaborators", "Maximum Tracked Peer Collaborators", 2.0, 64.0, 16.0, "users", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("presence_broadcast_scope", "Collaborator Presence Broadcast Scope", vec!["Global Project Scope".into(), "Active Track Group Only".into(), "Spatial Horizon (Nearby Tracks)".into(), "Stealth Mode (Observe Only)".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("broadcast_playhead_scrub", "Broadcast Live Playhead Scrub Positions", true, (34, 197, 94)))
        ),
        "IpfsAssetStore" => Box::new(
            GenericDspNodeUi::new("IpfsAssetStore", "Decentralized Content-Addressed Sample & Asset Store HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("local_cache_quota_gb", "Local Disk Content Cache Quota", 1.0, 100.0, 10.0, "GB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pinning_redundancy_factor", "Decentralized Pinning Redundancy", 1.0, 5.0, 3.0, "copies", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gateway_connection_timeout_sec", "IPFS Gateway Connect Timeout", 1.0, 30.0, 5.0, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("ipfs_storage_gateway_provider", "Primary IPFS Gateway Provider", vec!["Infura Dedicated Gateway".into(), "Pinata Cloud".into(), "Local IPFS Daemon (localhost:5001)".into(), "Filecoin Decentralized Storage".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_pin_imported_audio_samples", "Automatically Pin Imported Audio Stems", true, (34, 197, 94)))
        ),
        "TomlMergeDriver" => Box::new(
            GenericDspNodeUi::new("TomlMergeDriver", "Syntactic 3-Way TOML Project Schema Merge Driver HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("merge_conflict_resolution_mode", "3-Way Conflict Resolution Mode", vec!["Semantic 3-Way AST Merge".into(), "Prefer Local Changes (Ours)".into(), "Prefer Incoming Changes (Theirs)".into(), "Interactive Conflict HUD Prompt".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("plugin_state_merge_strategy", "DSP Plugin State Merge Policy", vec!["Latest Timestamp Wins".into(), "Keep Dual Branches".into(), "Parameter-by-Parameter Diff".into(), "Fail Fast on Conflict".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("ast_syntax_validation_strictness", "AST Schema Validation Strictness", vec!["Strict Schema Compliance".into(), "Permissive with Deprecation Warnings".into(), "Lossy Auto-Repair".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("dry_run_simulation_mode", "Simulate Merge Dry-Run (No Disk Write)", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_create_pre_merge_checkpoint", "Create Git Checkpoint Before Auto-Merge", true, (34, 197, 94)))
        ),
        "SessionChatCrypto" => Box::new(
            GenericDspNodeUi::new("SessionChatCrypto", "Double-Ratchet End-to-End Encrypted Session Chat HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("ratchet_rekeying_frequency_msgs", "Symmetric Ratchet Rekey Interval", 10.0, 100.0, 25.0, "msgs", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("session_key_expiry_hours", "Ephemeral Session Key Time-To-Live", 1.0, 72.0, 24.0, "hours", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("voice_memo_audio_bitrate_kbps", "Voice Memo Encrypted Opus Bitrate", 16.0, 128.0, 32.0, "kbps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("crypto_identity_key_fingerprint", "Identity Key Fingerprint Algorithm", vec!["Curve25519 Modern Diffie-Hellman".into(), "Kyber-768 Post-Quantum Hybrid".into(), "Ed25519 Legacy Verify".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("ephemeral_disappearing_messages", "Enable Disappearing Messages (Self-Destruct)", false, (34, 197, 94)))
        ),
        "WasmPluginRunner" => Box::new(
            GenericDspNodeUi::new("WasmPluginRunner", "Sandboxed WebAssembly DSP & Plugin Runtime HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("wasm_memory_heap_limit_mb", "Wasm Memory Heap Allocation Ceiling", 16.0, 512.0, 64.0, "MB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("fuel_instruction_budget_per_block", "Wasm Instruction Fuel Budget Per Block", 1000.0, 100000.0, 25000.0, "fuel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("simd_vectorization_mode", "Wasm Vectorization Acceleration Mode", vec!["Wasm SIMD128 Enabled".into(), "Scalar Emulation Fallback".into(), "Relaxed SIMD Experimental".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("sandbox_isolation_tier", "Security Sandbox Isolation Level", vec!["Strict Sandboxing (No Host Access)".into(), "Audio & MIDI Pipe Only".into(), "Full Shared Array Buffer".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("hot_reload_wasm_on_file_save", "Hot-Reload Wasm Module on Binary Save", true, (34, 197, 94)))
        ),
        "DidAuthenticator" => Box::new(
            GenericDspNodeUi::new("DidAuthenticator", "W3C DID Cryptographic Identity & Access Authenticator HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("did_method_standard", "W3C DID Identifier Method", vec!["did:key (Ed25519 Public Key)".into(), "did:web (Domain Verified SSL)".into(), "did:ion (Decentralized Sidetree)".into(), "did:pkh (EVM Account Binding)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("collaborator_role_permission", "Active Collaborator Access Role", vec!["Full Admin (Edit Tracks & Settings)".into(), "Mix Engineer (DSP & Faders Only)".into(), "Musician (Record & Takes Only)".into(), "Auditor (Read-Only Playback)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("token_revocation_grace_period_min", "Revocation Grace Period Window", 1.0, 60.0, 15.0, "min", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("signature_cache_lifetime_sec", "Cryptographic Signature Cache TTL", 30.0, 3600.0, 300.0, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("require_hardware_token_confirmation", "Require FIDO2 / U2F Hardware Confirmation", false, (34, 197, 94)))
        ),
        "PtpSyncClock" => Box::new(
            GenericDspNodeUi::new("PtpSyncClock", "IEEE 1588 Precision Time Protocol Nanosecond Clock Synchronizer HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("ptp_sync_packet_interval_log2", "PTP Synchronization Heartbeat Rate", vec!["64 Hz (Ultra-Fast LAN)".into(), "32 Hz (Standard Studio)".into(), "16 Hz (Wi-Fi Tolerant)".into(), "8 Hz (Low Overhead)".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("hardware_timestamping_interface", "Timestamping Network Interface Layer", vec!["Hardware NIC PHY Layer".into(), "Kernel Software Timestamping".into(), "User-Space Socket Fallback".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("drift_compensation_gain", "Servo Clock Drift Compensation Gain", 0.01, 1.0, 0.25, "gain", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("allowed_clock_jitter_threshold_us", "Maximum Tolerated Clock Jitter Threshold", 0.1, 50.0, 5.0, "us", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("ptp_grandmaster_failover_enabled", "Automatic Grandmaster Clock Failover", true, (34, 197, 94)))
        ),
        "AdaptiveBandwidthManager" => Box::new(
            GenericDspNodeUi::new("AdaptiveBandwidthManager", "Dynamic Real-Time Audio Bitrate & Packet Loss Adapter HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_audio_bitrate_kbps", "Target Audio Stream Bitrate", 32.0, 320.0, 160.0, "kbps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("forward_error_correction_pct", "Forward Error Correction (FEC) Overhead", 0.0, 100.0, 20.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("packet_loss_probe_interval_ms", "Network Round-Trip Ping Probe Interval", 50.0, 1000.0, 200.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("adaptive_rate_control_profile", "Bandwidth Adaptation Profile", vec!["Aggressive Bandwidth Preservation".into(), "Balanced Low-Latency Audio".into(), "Audiophile Pristine Fidelity".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_dynamic_frame_expansion", "Dynamic Frame Size Expansion on Congestion", true, (34, 197, 94)))
        ),
        "PolyphonicVoicePool" => Box::new(
            GenericDspNodeUi::new("PolyphonicVoicePool", "MPE Dynamic Voice Stealing & Polyphonic Allocation Pool HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("maximum_polyphonic_voices", "Maximum Simultaneous Polyphonic Voices", 1.0, 32.0, 16.0, "voices", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("voice_stealing_algorithm", "Polyphonic Voice Stealing Policy", vec!["Oldest Active Voice".into(), "Quietist / Lowest Envelope".into(), "Highest Pitch Priority".into(), "Round-Robin Cyclic".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("voice_retrigger_mode", "Voice Envelope Retriggering Behavior", vec!["Hard Reset Phase (Zero-Crossing)".into(), "Soft Retrigger (Catch from Current Envelope)".into(), "Legato NoteGlide".into()], 1, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("unison_voice_stack_count", "Unison Voice Multiplier Stacking", 1.0, 4.0, 1.0, "stack", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("preserve_sustained_pedal_notes", "Protect Sustained Damper Pedal Notes", true, (34, 197, 94)))
        ),
        "MidiMonitorLog" => Box::new(
            GenericDspNodeUi::new("MidiMonitorLog", "Real-Time Diagnostic MIDI Event Stream Logger & Hex Analyzer HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("event_capture_buffer_size", "Diagnostic Event Log Ring Buffer Depth", vec!["256 Events".into(), "1024 Events".into(), "4096 Events".into(), "16384 Events".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("display_notation_format", "Event Stream Display Representation", vec!["Raw Hexadecimal (90 3C 64)".into(), "Musical Notes (Ch1 NoteOn C4 Vel100)".into(), "Continuous Control Graph".into(), "SysEx Dump View".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("channel_view_filter", "MIDI Hardware Channel Scope Filter", vec!["Omni (All 16 Channels)".into(), "Channel 1 Only".into(), "Channel 10 (Percussion)".into(), "MPE Channels (2-16)".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("minimum_logged_velocity_threshold", "Minimum Logged Note Velocity Threshold", 0.0, 127.0, 0.0, "vel", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("freeze_logging_on_next_trigger", "Freeze Diagnostic Log on Error / Next Trigger", false, (34, 197, 94)))
        ),
        "NodeGraphScheduler" => Box::new(
            GenericDspNodeUi::new("NodeGraphScheduler", "Kahn's Topological DAG Scheduler & Double-Buffered Hot-Swap Engine HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("multithreaded_parallel_dispatch", "Multi-Threaded Parallel Level Dispatch", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_worker_thread_pool", "Allocated DSP Audio Worker Thread Count", 1.0, 32.0, 8.0, "threads", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("anti_pop_crossfade_generation_ms", "Graph Hot-Swap Anti-Pop Crossfade Time", 1.0, 20.0, 3.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("cycle_detection_fallback_action", "Cyclic Dependency Fallback Strategy", vec!["Break Feedback Edge with 1-Block Delay".into(), "Mute Cyclic Node Branch".into(), "Throw Hard Compilation Error".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("profile_per_node_cpu_cycles", "Record High-Precision Per-Node CPU Timings", true, (34, 197, 94)))
        ),
        "PhaseFlipPolarityInverter" => Box::new(
            GenericDspNodeUi::new("PhaseFlipPolarityInverter", "Sample-Accurate Phase Inversion & Polarity Flip Utility HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("channel_phase_inversion_scope", "Channel Polarity Inversion Scope", vec!["Both Channels (Stereo Invert)".into(), "Left Channel Only".into(), "Right Channel Only".into(), "M/S Side Channel Invert".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("phase_inversion_active", "Engage Polarity Inversion (-1x Multiplier)", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sub_sample_delay_phase_trim_deg", "Micro-Phase Sinc Delay Phase Trim", -180.0, 180.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("dc_blocking_highpass_guard", "DC Offset Removal High-Pass Guard", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("mono_compatibility_audition", "Sum to Mono for Phase Cancellation Check", false, (34, 197, 94)))
        ),
        "Vst3PluginScanner" => Box::new(
            GenericDspNodeUi::new("Vst3PluginScanner", "VST3 & CLAP Dynamic Plugin Discovery & Architecture Quarantine HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("rescan_plugins_on_startup", "Scan System Plugin Directories on DAW Boot", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("quarantine_unstable_binaries", "Auto-Quarantine Crashing or Unstable Modules", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("sandboxing_ipc_isolation", "Host Execution Sandboxing & Memory Isolation Profile", vec!["Zero-Latency In-Process".into(), "Sub-Process Shared-Memory IPC (Crash-Safe)".into(), "Strict Out-of-Process Sandbox".into()], 1, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("scan_timeout_seconds", "Per-Plugin Initialization Timeout Deadline", 1.0, 60.0, 15.0, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("plugin_architecture_target", "CPU Architecture & SIMD Target Validation", vec!["x86_64 Native AVX2".into(), "ARM64 Rosetta/Native".into(), "Universal Multi-Arch".into(), "WebAssembly Wasm32".into()], 0, (34, 197, 94)))
        ),
        "AudioWorkletExporter" => Box::new(
            GenericDspNodeUi::new("AudioWorkletExporter", "WebAssembly AudioWorklet Real-Time Script Exporter HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("export_quantum_frames", "AudioWorklet Quantum Frame Buffer Chunk Size", 32.0, 256.0, 128.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("simd_128_vectorization", "Enable WebAssembly SIMD-128 Instruction Optimization", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("thread_pool_sab_sync", "Engage SharedArrayBuffer Atomic Worker Synchronization", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("js_wrapper_scaffold", "JavaScript Host Glue Code & Scaffold Generator", vec!["TypeScript ES6 Module".into(), "CommonJS Bundled".into(), "Standalone HTML5 Single-File Demo".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("wasm_opt_level", "Binary wasm-opt Compiler Optimization Profile", vec!["Size Optimization (-Oz)".into(), "Speed Optimization (-O3)".into(), "Ultra Aggressive (-O4 + LTO)".into(), "Debug Unoptimized (-O0)".into()], 1, (34, 197, 94)))
        ),
        "EqualPowerCrossfader" => Box::new(
            GenericDspNodeUi::new("EqualPowerCrossfader", "Sample-Accurate Sine/Cosine Equal-Power Audio Crossfader HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("crossfade_position", "Horizontal Channel A to Channel B Crossfade Blend", 0.0, 1.0, 0.5, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("crossfade_curve_mode", "Gain Transfer Function & Crossfade Energy Characteristic", vec!["Sine/Cosine Equal-Power (3dB Center)".into(), "Linear Voltage Ramp (6dB Dip)".into(), "Exponential Steep Cut".into(), "S-Curve Logarithmic Blend".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transition_time_ms", "Automated Cue Transition Interpolation Duration", 1.0, 500.0, 25.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("invert_channel_b_phase", "Invert Polarity on Channel B to Verify Phase Coherence", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_dj_cue_trigger", "Engage Automatic Beat-Synchronized Cue Fade Trigger", false, (34, 197, 94)))
        ),
        "ZeroLatencyBufferBridge" => Box::new(
            GenericDspNodeUi::new("ZeroLatencyBufferBridge", "Lock-Free Atomic Ring-Buffer Audio/GUI Telemetry Bridge HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("buffer_capacity_frames", "Atomic Circular Ring Buffer Capacity in Audio Frames", vec!["512 Frames (Fast Telemetry)".into(), "1024 Frames (Standard HUD)".into(), "2048 Frames (High-Res)".into(), "4096 Frames (Deep Scope)".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("telemetry_fps_cadence", "GUI Telemetry Poll and Repaint Cadence", 15.0, 120.0, 60.0, "FPS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("peak_hold_decay_time_ms", "Visual Peak Hold Marker Ballistics Falloff Rate", 100.0, 3000.0, 800.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("drop_frames_on_overrun", "Drop Telemetry Frames to Prevent Blocking Real-Time Audio Render", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("stream_waveform_oscilloscope", "Enable Real-Time Oscilloscope Waveform Vector Streaming", true, (34, 197, 94)))
        ),
        "CrdtEngine" => Box::new(
            GenericDspNodeUi::new("CrdtEngine", "Conflict-Free Replicated Data Type Real-Time Session Engine HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("peer_node_id", "Local Mesh Cluster Peer Identity & Node Role", vec!["Peer Node #1 (Local Leader)".into(), "Peer Node #2 (Studio Client)".into(), "Peer Node #3 (Remote Producer)".into(), "Peer Node #4 (Broadcast Monitor)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vector_clock_sync_interval_ms", "Vector Clock State Synchronization Cadence", 5.0, 500.0, 50.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("conflict_resolution_strategy", "Concurrent Edit Conflict Resolution Strategy", vec!["Last-Write-Wins (LWW) Timestamp".into(), "Multi-Value Register (MVR)".into(), "State-Based Merkle DAG".into(), "Deterministic Agent Priority".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_compact_tombstones", "Garbage Collect Deleted Entity Tombstones Automatically", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bandwidth_throttle_kbps", "Session Network Synchronization Bandwidth Ceiling", 64.0, 4096.0, 1024.0, "kbps", (34, 197, 94)))
        ),
        "CloudProjectManager" => Box::new(
            GenericDspNodeUi::new("CloudProjectManager", "Distributed Cloud Project Synchronization & Template Hub HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("cloud_storage_provider", "Target Cloud Object Storage & CDN Provider", vec!["Decentralized IPFS Pinning".into(), "AWS S3 / Cloudflare R2".into(), "Self-Hosted S3 Compatible".into(), "Local Mesh Cluster".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("auto_snapshot_on_transport_stop", "Create Cloud Session Snapshot on Transport Stop", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("stem_compression_format", "Multi-Track Cloud Stem Compression Codec", vec!["Lossless FLAC 24-bit".into(), "Ogg Vorbis 320kbps".into(), "Uncompressed IEEE Float WAV".into(), "Opus Voice High-Speed".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("max_snapshot_history_depth", "Maximum Cloud Snapshot Version History Retention", 5.0, 100.0, 25.0, "snapshots", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("background_upload_concurrency", "Parallel Background Stem Upload Workers", 1.0, 8.0, 3.0, "workers", (34, 197, 94)))
        ),
        "GraphSchedule" => Box::new(
            GenericDspNodeUi::new("GraphSchedule", "Deterministic Topological DAG Audio Graph Execution Scheduler HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("multicore_worker_threads", "Parallel Audio Processing Worker Thread Count", 1.0, 16.0, 4.0, "cores", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("work_stealing_enabled", "Enable Lock-Free Work-Stealing Between Audio Worker Threads", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("block_quantum_size_frames", "Audio Graph Block Evaluation Quantum Buffer Size", vec!["64 Frames (Ultra-Low Latency)".into(), "128 Frames (Standard Studio)".into(), "256 Frames (Safe Buffer)".into(), "512 Frames (Mastering)".into()], 1, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("subgraph_parallelism_depth", "Maximum Concurrency Stage Depth for Node Branching", 1.0, 8.0, 3.0, "stages", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("cycle_detection_behavior", "Feedback Loop Cycle Detection & Handling Policy", vec!["Abort and Warn".into(), "Mute Feedback Edges".into(), "Auto-Insert 1-Sample Delay".into(), "Quarantine Node".into()], 2, (34, 197, 94)))
        ),
        "LuaDspGraphBuilder" => Box::new(
            GenericDspNodeUi::new("LuaDspGraphBuilder", "Dynamic Lua Script Audio Graph & Node Topology Builder HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("memory_quota_megabytes", "Lua Script VM Real-Time Heap Memory Allocation Quota", 2.0, 64.0, 16.0, "MB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("realtime_gc_pause_budget_us", "Incremental Garbage Collector Maximum Step Pause Budget", 10.0, 500.0, 50.0, "us", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("api_sandbox_security_level", "Lua DSP API Environment Security & Isolation Sandbox", vec!["Strict Isolated (No IO/OS)".into(), "Audio & MIDI IO Only".into(), "Network OSC Allowed".into(), "Developer Unrestricted".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_compile_on_save", "Compile and Hot-Swap Node Topology on Script Save", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_script_nodes_limit", "Maximum Allowed Programmatic Nodes per Script Graph", 10.0, 200.0, 50.0, "nodes", (34, 197, 94)))
        ),
        "LuaLspServer" => Box::new(
            GenericDspNodeUi::new("LuaLspServer", "Embedded Lua DSP Language Server Protocol Diagnostics HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("lsp_listen_port", "LSP Daemon TCP Server Listening Port", 1024.0, 65535.0, 9257.0, "port", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("type_checking_strictness", "Static Type Checking & Luau Type Annotation Strictness", vec!["Strict Luau / Teal Typings".into(), "Standard Typed Lua".into(), "Lenient Dynamic".into(), "Syntax Only".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("inline_parameter_diagnostics", "Display Inline DSP Parameter Type & Range Diagnostics", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("docstring_markdown_generation", "Generate Live Markdown Tooltips from API Docstrings", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_diagnostics_concurrency", "Maximum Parallel AST Parsing & Linting Threads", 1.0, 8.0, 2.0, "threads", (34, 197, 94)))
        ),
        "LuaHotReloader" => Box::new(
            GenericDspNodeUi::new("LuaHotReloader", "Zero-Click Real-Time DSP Script File Watcher & Hot-Reloader HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("debounce_delay_ms", "Filesystem Change Notification Debounce Delay", 20.0, 1000.0, 120.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("state_migration_policy", "Internal Node Memory & State Preservation Policy", vec!["Preserve Param Values & Memory".into(), "Reset to Script Defaults".into(), "Snapshot and Interpolate".into(), "Prompt User on Mismatch".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("flash_ui_on_reload", "Flash HUD Visual Feedback Banner on Successful Reload", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_revert_on_syntax_error", "Preserve Previous Working State If New Script Errors", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reload_crossfade_frames", "Equal-Power Audio Crossfade Duration on Code Hot-Swap", 32.0, 1024.0, 128.0, "frames", (34, 197, 94)))
        ),
        "LuaOscServer" => Box::new(
            GenericDspNodeUi::new("LuaOscServer", "Open Sound Control (OSC) UDP Network Telemetry Server HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("osc_bind_port", "OSC UDP Network Receiver Bind Port", 1024.0, 65535.0, 8000.0, "port", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("transport_protocol", "Network Transport Protocol & Socket Framing Profile", vec!["UDP Datagrams (Fast)".into(), "TCP Stream (Reliable)".into(), "WebSockets (Browser UI)".into(), "Multicast Group".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("slip_packet_framing", "Enable SLIP Packet Framing for Serial and Stream Transports", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("incoming_queue_capacity", "Lock-Free OSC Message Ingest Ring-Buffer Capacity", 64.0, 2048.0, 512.0, "packets", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("echo_telemetry_replies", "Echo Outgoing State Telemetry to Transmitter Origin", true, (34, 197, 94)))
        ),
        "AudioMeshPacket" => Box::new(
            GenericDspNodeUi::new("AudioMeshPacket", "Decentralized Peer-to-Peer Low-Latency Audio Streaming Mesh HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_audio_bitrate_kbps", "Per-Channel Compressed Audio Stream Bitrate", 32.0, 512.0, 256.0, "kbps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jitter_buffer_safety_ms", "Adaptive Jitter Buffer Target Safety Margin", 5.0, 200.0, 25.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("forward_error_correction_pct", "Reed-Solomon Forward Error Correction Overhead", 0.0, 50.0, 15.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("mesh_network_topology", "Peer-to-Peer Interconnection Topology Profile", vec!["Full Mesh (Low Latency < 6 Peers)".into(), "Star Relay Hub".into(), "DHT Peer-Assisted Tree".into(), "Direct Point-to-Point".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("mute_on_high_packet_loss", "Mute Audio Stream Automatically When Packet Loss Exceeds 30%", true, (34, 197, 94)))
        ),
        "NodeGraph" => Box::new(
            GenericDspNodeUi::new("NodeGraph", "Deterministic Directed Acyclic Audio Computation Graph HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("node_count", "Total Active Audio Processing Nodes", 1.0, 256.0, 16.0, "nodes", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("cycle_detection", "Graph Cycle Detection Policy", vec!["Strict Panic (Zero Tolerance)".into(), "Warn and Break Cycles".into(), "Silent Bypass Branch".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("worker_threads", "Parallel Worker Thread Allocation", 1.0, 64.0, 8.0, "threads", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("buffer_quantum_frames", "Buffer Execution Quantum Block Size", vec!["32 Frames".into(), "64 Frames".into(), "128 Frames".into(), "256 Frames".into()], 2, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("topological_generation", "Active Graph Topology Generation Counter", 0.0, 100000.0, 1.0, "gen", (34, 197, 94)))
        ),
        "Track" => Box::new(
            GenericDspNodeUi::new("Track", "Multitrack Mixer Channel Strip & Insert FX Chain HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("volume_db", "Track Fader Output Volume", -60.0, 12.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pan", "Stereo Panning Balance", -1.0, 1.0, 0.0, "pan", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mute", "Track Channel Output Mute", 0.0, 1.0, 0.0, "bool", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("solo", "Track Channel Output Solo", 0.0, 1.0, 0.0, "bool", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("send_1_level_db", "Auxiliary Send 1 Reverb/Delay Level", -60.0, 6.0, -12.0, "dB", (34, 197, 94)))
        ),
        "Transport" => Box::new(
            GenericDspNodeUi::new("Transport", "DAW Master Transport, Playhead & Timeline Clock HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("bpm", "Master Timeline Musical Tempo", 20.0, 300.0, 120.0, "BPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("playhead_frame", "Sample-Accurate Playhead Position", 0.0, 10000000.0, 0.0, "frames", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("loop_enabled", "Timeline Loop Region Playback", 0.0, 1.0, 1.0, "bool", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("time_signature", "Project Metric Time Signature", vec!["4/4 Standard".into(), "3/4 Waltz".into(), "6/8 Compound".into(), "7/8 Asymmetric".into(), "5/4 Quintuple".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("preroll_bars", "Record Count-In Preroll Duration", vec!["No Preroll".into(), "1 Bar Preroll".into(), "2 Bars Preroll".into(), "4 Bars Preroll".into()], 1, (34, 197, 94)))
        ),
        "WavWriter" => Box::new(
            GenericDspNodeUi::new("WavWriter", "Broadcast 32-Bit Float & 24-Bit PCM WAV Audio File Exporter HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("bit_depth", "Target Audio Sample Encoding Bit Depth", vec!["32-Bit IEEE Float (Mastering)".into(), "24-Bit PCM Broadcast".into(), "16-Bit PCM Redbook CD".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("channel_count", "Channel Configuration Format", vec!["Stereo (2 Ch)".into(), "Mono (1 Ch)".into(), "5.1 Surround (6 Ch)".into(), "7.1.4 Atmos Bed (12 Ch)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("sample_rate", "Export Master Audio Sample Rate", vec!["48 kHz Broadcast".into(), "44.1 kHz Standard".into(), "96 kHz High-Res".into(), "192 kHz Studio".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dither_enabled", "Triangular PDF Noise Dithering", 0.0, 1.0, 0.0, "bool", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("normalize_headroom_db", "Target Peak Headroom Normalization", -6.0, 0.0, -0.3, "dBFS", (34, 197, 94)))
        ),
        "FixedAudioBuffer" => Box::new(
            GenericDspNodeUi::new("FixedAudioBuffer", "Zero-Allocation Pre-Allocated Audio Buffer Frame Block HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("capacity_frames", "Fixed Ring Buffer Capacity Size", vec!["64 Frames".into(), "128 Frames".into(), "256 Frames".into(), "512 Frames".into(), "1024 Frames".into()], 2, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("current_fill_frames", "Instantaneous Buffer Occupancy Count", 0.0, 1024.0, 256.0, "frames", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gain_trim", "Internal Buffer Gain Calibration Trim", 0.0, 2.0, 1.0, "gain", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("clear_on_read", "Auto-Zero Buffer Memory on Read", 0.0, 1.0, 1.0, "bool", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("saturation_guard", "Hard Linear Clamping Protection", 0.0, 1.0, 1.0, "bool", (34, 197, 94)))
        ),
        "StemMetadata" => Box::new(
            GenericDspNodeUi::new("StemMetadata", "Stem Separation Routing Profile & Stem Metadata Manager HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("stem_type", "Acoustic Audio Stem Classification", vec!["Vocals".into(), "Drums".into(), "Bass".into(), "Other Accompaniment".into(), "Full Mix".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("gain_offset_db", "Stem Level Calibration Offset", -24.0, 12.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pan_position", "Stem Stereo Placement Coordinate", -1.0, 1.0, 0.0, "pan", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("confidence_score", "Neural Separation Confidence Metric", 0.0, 1.0, 0.95, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mute_bleed", "Spectral Cross-Bleed Suppression", 0.0, 1.0, 1.0, "bool", (34, 197, 94)))
        ),
        "OnnxCpuSimdExecutionProvider" => Box::new(
            GenericDspNodeUi::new("OnnxCpuSimdExecutionProvider", "Hardware SIMD Neural Network ONNX Execution Runtime HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("thread_count", "SIMD Worker Inference Thread Pool", 1.0, 16.0, 4.0, "threads", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("simd_instruction_set", "CPU Vector SIMD Acceleration Level", vec!["Auto Detect (Best)".into(), "AVX-512 (512-Bit)".into(), "AVX2 + FMA (256-Bit)".into(), "SSE4.2 (128-Bit)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("execution_priority", "Thread Scheduler Priority Level", vec!["Real-Time Audio Thread".into(), "High Priority Background".into(), "Normal Worker".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("cache_opt_level", "Tensor Memory Cache Pre-warming", vec!["Maximum Memory Pre-warming".into(), "Balanced Cache".into(), "Low Footprint".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("latency_limit_ms", "Maximum Inference Latency Budget", 0.1, 10.0, 1.0, "ms", (34, 197, 94)))
        ),
        "MixSuggestions" => Box::new(
            GenericDspNodeUi::new("MixSuggestions", "Intelligent AI Mix Advisor & Collision Diagnostic Report HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_loudness_lufs", "Integrated Target Program Loudness", -24.0, -6.0, -14.0, "LUFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("masking_sensitivity", "Frequency Masking Detection Threshold", 0.1, 1.0, 0.65, "sens", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("genre_target", "Genre Mixing Curve Reference", vec!["Modern EDM / Pop".into(), "Rock / Metal Punch".into(), "Acoustic / Jazz Natural".into(), "Hip-Hop Heavy Bass".into(), "Cinematic Orchestral".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("suggested_cut_max_db", "Maximum Automated EQ Cut Ceiling", 1.0, 12.0, 3.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("auto_apply_suggestions", "Auto-Apply Proposed Dynamic EQ Cuts", 0.0, 1.0, 0.0, "bool", (34, 197, 94)))
        ),
        "CompLane" => Box::new(
            GenericDspNodeUi::new("CompLane", "Vocal & Instrument Take Comping Lane HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("take_gain_db", "Take Lane Gain Offset", -24.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("audition_solo", "Take Lane Solo Audition Monitor", 0.0, 1.0, 0.0, "bool", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("phase_invert", "180-Degree Acoustic Polarity Inversion", 0.0, 1.0, 0.0, "bool", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lane_pan", "Stereo Panoramic Field Balance", -1.0, 1.0, 0.0, "pan", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("active_rating", "Subjective Take Performance Quality Star Rating", 1.0, 5.0, 3.0, "stars", (34, 197, 94)))
        ),
        "CompRegion" => Box::new(
            GenericDspNodeUi::new("CompRegion", "Audio Comping Splice Slice & Crossfade Region HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("crossfade_duration_ms", "Splice Boundary Crossfade Duration", 0.1, 100.0, 8.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("fade_curve_shape", "Equal-Power Splice Crossfade Profile", vec!["Equal Power (3dB)".into(), "Linear Fade".into(), "S-Curve Cosine".into(), "Exponential Smooth".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("region_gain_db", "Comp Region Segment Trim", -12.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("boundary_lock", "Splice Boundary Edit Lock", 0.0, 1.0, 0.0, "bool", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("time_nudge_samples", "Micro-Timing Transient Phase Alignment Nudge", -512.0, 512.0, 0.0, "smp", (34, 197, 94)))
        ),
        "AudioTake" => Box::new(
            GenericDspNodeUi::new("AudioTake", "Recorded Audio Take Buffer & Latency Compensator HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("latency_offset_samples", "Hardware Roundtrip Latency Pre-Delay", -4096.0, 4096.0, 0.0, "smp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("channel_count", "Recorded Audio Buffer Channel Width", 1.0, 8.0, 2.0, "ch", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("peak_headroom_db", "Pre-Clipping True Peak Headroom", -48.0, 0.0, -3.0, "dBTP", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rms_energy_db", "Integrated Take RMS Signal Level", -60.0, 0.0, -18.0, "dBFS", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("normalize_take", "Auto-Normalize Take to -0.1 dBFS", 0.0, 1.0, 0.0, "bool", (34, 197, 94)))
        ),
        "LooperLayer" => Box::new(
            GenericDspNodeUi::new("LooperLayer", "Sound-on-Sound Multi-Layer Loop Layer HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("feedback_decay", "Overdub Sound-on-Sound Layer Retention Decay", 0.0, 1.0, 0.95, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("layer_level_db", "Loop Layer Output Level", -36.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("layer_pan", "Stereo Spatial Panoramic Position", -1.0, 1.0, 0.0, "pan", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("reverse_playback", "Reverse Audio Playback Direction", 0.0, 1.0, 0.0, "bool", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("half_speed", "Octave-Down Half-Speed Playback", 0.0, 1.0, 0.0, "bool", (34, 197, 94)))
        ),
        "SessionMarker" => Box::new(
            GenericDspNodeUi::new("SessionMarker", "Arrangement Timeline Section Bookmark HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("marker_sample_pos", "Timeline Sample Offset Position", 0.0, 20000000.0, 0.0, "smp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("section_type", "Arrangement Musical Section Type", vec!["Intro".into(), "Verse".into(), "Pre-Chorus".into(), "Chorus (Hook)".into(), "Bridge".into(), "Drop".into(), "Outro".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("marker_color_hue", "Marker Visual Banner Color Hue", 0.0, 360.0, 140.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("loop_section", "Loop Between Consecutive Markers", 0.0, 1.0, 0.0, "bool", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lock_marker", "Lock Marker Against Accidental Dragging", 0.0, 1.0, 0.0, "bool", (34, 197, 94)))
        ),
        "ExportPreset" => Box::new(
            GenericDspNodeUi::new("ExportPreset", "Broadcast Multi-Stem Master Render Preset HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("sample_rate_khz", "Export Target Audio Sample Rate", vec!["44.1 kHz (CD Quality)".into(), "48.0 kHz (Broadcast Video)".into(), "96.0 kHz (Hi-Res Audio)".into(), "192.0 kHz (Master Archival)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("bit_depth", "PCM Quantization Bit Depth", vec!["32-Bit IEEE Float (No Clip)".into(), "24-Bit Studio High-Res".into(), "16-Bit Red Book Audio".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("audio_format", "Audio Container Encoding Format", vec!["WAV (Uncompressed PCM)".into(), "FLAC (Lossless Compressed)".into(), "MP3 (320kbps CBR)".into(), "OGG Vorbis (VBR)".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("normalize_target_lufs", "EBU R128 Integrated Target Loudness", -24.0, -6.0, -14.0, "LUFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("apply_tpdf_dither", "Apply Triangular TPDF Dithering Noise", 0.0, 1.0, 1.0, "bool", (34, 197, 94)))
        ),
        "StemExportReport" => Box::new(
            GenericDspNodeUi::new("StemExportReport", "Rendered Stems QC & Loudness Verification Report HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("true_peak_max_dbtp", "Maximum Measured Inter-Sample True Peak", -12.0, 3.0, -1.0, "dBTP", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("integrated_lufs", "Measured Integrated Program Loudness", -30.0, -6.0, -14.0, "LUFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("loudness_range_lu", "Dynamic Loudness Range Measure (LRA)", 1.0, 24.0, 6.5, "LU", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("clipping_samples_count", "Total Detected Clipped Sample Count", 0.0, 1000.0, 0.0, "smp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stem_count_rendered", "Total Stems Successfully Rendered", 1.0, 64.0, 8.0, "stems", (34, 197, 94)))
        ),
        "BatchConvertReport" => Box::new(
            GenericDspNodeUi::new("BatchConvertReport", "Batch Audio Converter Diagnostic Report HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("files_converted_count", "Total Audio Files Converted Successfully", 0.0, 10000.0, 128.0, "files", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("conversion_speed_factor", "Processing Speed Relative to Real-Time", 1.0, 250.0, 65.0, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("total_duration_sec", "Total Batch Wall-Clock Processing Time", 0.1, 3600.0, 14.2, "sec", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("failed_files_count", "Conversion Failures or Corrupt Files", 0.0, 100.0, 0.0, "err", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("resampling_quality", "Sinc Resampling Polyphase Filter Quality", vec!["Ultra High (64-Tap Sinc)".into(), "Standard High (32-Tap)".into(), "Draft Fast (Linear)".into()], 0, (34, 197, 94)))
        ),
        "MicroCommit" => Box::new(
            GenericDspNodeUi::new("MicroCommit", "Git-Backed Time-Machine Undo Micro-Commit HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("commit_history_depth", "Stored Micro-Commit History Stack Size", 1.0, 1000.0, 150.0, "commits", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("auto_snapshot_interval_sec", "Automated Time-Machine Snapshot Period", 10.0, 600.0, 60.0, "sec", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("memory_footprint_mb", "Snapshot In-Memory Delta Footprint", 1.0, 512.0, 18.5, "MB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("instant_rollback", "Rollback Session State to Selected Commit", 0.0, 1.0, 0.0, "bool", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("branch_head_state", "Active Versioning Branch Workspace", vec!["Main Timeline".into(), "Alternative Mix A".into(), "Experimental Edit B".into(), "Scratch Sandbox".into()], 0, (34, 197, 94)))
        ),
        "MidiControllerMapping" => Box::new(
            GenericDspNodeUi::new("MidiControllerMapping", "Hardware MIDI Control Surface Mapping Matrix HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("midi_cc_number", "Continuous Controller CC Identifier", 0.0, 127.0, 1.0, "CC", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("midi_channel", "Target MIDI Reception Channel", 1.0, 16.0, 1.0, "ch", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("target_min_val", "Target Parameter Bound Minimum Mapping", 0.0, 1.0, 0.0, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("target_max_val", "Target Parameter Bound Maximum Mapping", 0.0, 1.0, 1.0, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("curve_response", "Hardware Fader Response Transfer Curve", vec!["Linear Taper".into(), "Exponential Audio Volume".into(), "Logarithmic Sensitivity".into(), "Inverted Reverse".into()], 0, (34, 197, 94)))
        ),
        "PluginResourceBudget" => Box::new(
            GenericDspNodeUi::new("PluginResourceBudget", "Real-Time DSP Audio Thread Resource Guard HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_cpu_percent", "Maximum Allowed Real-Time CPU Ceiling", 10.0, 95.0, 75.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("max_memory_heap_mb", "Allocated Memory Maximum Quota Limit", 16.0, 2048.0, 256.0, "MB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("buffer_overrun_threshold", "Permitted Consecutive Buffer Overruns", 1.0, 10.0, 3.0, "xruns", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("auto_kill_unresponsive", "Auto-Bypass Failing Plugin Instances", 0.0, 1.0, 1.0, "bool", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("sandbox_isolation_level", "DSP Plugin Memory Isolation Architecture", vec!["In-Process High Performance".into(), "Out-of-Process Shared Memory".into(), "Strict Sandboxed Worker".into()], 0, (34, 197, 94)))
        ),
        "EmbeddedHardwareConfig" => Box::new(
            GenericDspNodeUi::new("EmbeddedHardwareConfig", "Raspberry Pi Synth Hardware Supervisor & Thermal Guard HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_memory_mb", "Maximum Allowed Heap Memory", 32.0, 512.0, 128.0, "MB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("thermal_threshold_c", "CPU Thermal Throttling Ceiling", 50.0, 95.0, 75.0, "°C", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("battery_critical_volts", "Battery Emergency Cutoff Voltage", 2.8, 3.8, 3.3, "V", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("polling_interval_ms", "Telemetry Interrogation Interval", 10.0, 1000.0, 100.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("watchdog_grace_sec", "Hardware Watchdog Grace Window", 1.0, 30.0, 5.0, "sec", (34, 197, 94)))
        ),
        "RecordingStats" => Box::new(
            GenericDspNodeUi::new("RecordingStats", "Live Session Disk Recording Telemetry & Stream HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("duration_seconds", "Total Recorded Audio Session Duration", 0.0, 3600.0, 120.0, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("total_samples", "Sample Count Recorded to Disk", 0.0, 200000000.0, 5760000.0, "samples", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("file_size_mb", "Output WAV File Size in Megabytes", 0.1, 4096.0, 45.0, "MB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("recording_headroom_dbfs", "Peak Audio Recording Safety Headroom", -24.0, 0.0, -1.5, "dBFS", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("auto_flush_interval_sec", "Background Disk Flush Cadence", 0.5, 30.0, 5.0, "s", (34, 197, 94)))
        ),
        "TunerResult" => Box::new(
            GenericDspNodeUi::new("TunerResult", "Chromatic Strobe Pitch Tuner & Intonation HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("detected_pitch_hz", "Real-Time Autocorrelation Fundamental Pitch", 20.0, 2000.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("nearest_midi_note", "Nearest Chromatic MIDI Note Number", 0.0, 127.0, 69.0, "MIDI", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cents_deviation", "Cents Tuning Intonation Deviation", -50.0, 50.0, 0.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("reference_a4_hz", "Master Concert Pitch Reference A4", 415.0, 466.0, 440.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("detection_confidence", "Autocorrelation Peak Prominence Confidence", 0.0, 1.0, 0.95, "%", (34, 197, 94)))
        ),
        "VisualizerFrameData" => Box::new(
            GenericDspNodeUi::new("VisualizerFrameData", "External Visualizer 64-Band Frame Buffer HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("bass_energy", "Tri-Band Sub-Bass Energy Magnitude", 0.0, 2.0, 0.85, "nrg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mid_energy", "Mid-Range Vocal Energy Magnitude", 0.0, 2.0, 0.65, "nrg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("treble_energy", "High-Frequency Treble Energy", 0.0, 2.0, 0.45, "nrg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("peak_amplitude", "Master Frame Peak Amplitude", 0.0, 2.0, 0.95, "amp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bpm_cadence", "Visual Pulse Tempo Sync BPM", 20.0, 300.0, 120.0, "BPM", (34, 197, 94)))
        ),
        "VisualizerPreset" => Box::new(
            GenericDspNodeUi::new("VisualizerPreset", "Milkdrop & Modern GPU Visualizer Preset HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("render_fps_limit", "Visualizer Target Rendering Frame Rate", 30.0, 144.0, 60.0, "FPS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("video_overlay_blend", "Video Stream Background Alpha Blending", 0.0, 1.0, 0.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("color_decay_speed", "Phosphor Waveform Color Decay Duration", 10.0, 2000.0, 250.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("reaction_sensitivity", "Audio Dynamic Reaction Sensitivity", 0.1, 4.0, 1.2, "sens", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bloom_glow_intensity", "Post-Processing Bloom & Shimmer Glow", 0.0, 1.0, 0.35, "glow", (34, 197, 94)))
        ),
        "AllocGuard" => Box::new(
            GenericDspNodeUi::new("AllocGuard", "Deterministic Real-Time Zero-Heap Allocation Guard HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("heap_violation_panic", "Panic Immediately Upon Audio Thread Heap Allocation", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stack_watermark_limit_kb", "High Watermark Stack Usage Threshold", 16.0, 512.0, 64.0, "KB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tls_warmup_frames", "Thread-Local Storage Warmup Audio Frames", 1.0, 64.0, 8.0, "frames", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("allocation_counter_tolerance", "Permitted Cold Allocations Before Lock", 0.0, 10.0, 0.0, "allocs", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("alloc_audit_sample_interval", "Allocation Audit Sampling Frequency", 10.0, 1000.0, 100.0, "Hz", (34, 197, 94)))
        ),
        "PluginStateConfig" => Box::new(
            GenericDspNodeUi::new("PluginStateConfig", "CLAP / VST3 Plugin Serialized State & Preset Blob HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("plugin_format_mode", "Plugin Standard Hosting Architecture", vec!["CLAP Native Audio".into(), "VST3 Steinberg".into(), "AudioUnit macOS".into(), "LV2 Linux".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("state_payload_kb", "Serialized State Blob Footprint", 0.1, 1024.0, 8.5, "KB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("parameter_count", "Active Parameter State Snapshot Count", 0.0, 2048.0, 32.0, "params", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("latency_compensation_samples", "Plugin Processing Delay Compensation", 0.0, 4096.0, 0.0, "samples", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bypass_state", "Master Plugin Processing Bypass", false, (34, 197, 94)))
        ),
        "ClapProcessBuffer" => Box::new(
            GenericDspNodeUi::new("ClapProcessBuffer", "CLAP Zero-Copy SIMD Frame Processing Buffer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("buffer_capacity_frames", "Buffer Frame Capacity", 32.0, 4096.0, 512.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("channel_count", "Active Interleaved Channel Count", 1.0, 16.0, 2.0, "ch", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("simd_alignment_bytes", "SIMD Cache-Line Alignment", 16.0, 64.0, 64.0, "bytes", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("denormal_flushing", "Flush Denormal Subnormal Numbers to Zero", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("block_headroom_db", "Digital Signal Ceiling Headroom", -12.0, 6.0, 0.0, "dB", (34, 197, 94)))
        ),
        "PluginDescriptor" => Box::new(
            GenericDspNodeUi::new("PluginDescriptor", "CLAP / VST3 Plugin Metadata & Capability Scanner", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("input_channels", "Audio Bus Inputs Configured", 0.0, 32.0, 2.0, "ch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("output_channels", "Audio Bus Outputs Configured", 1.0, 32.0, 2.0, "ch", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("reported_latency_samples", "Plugin Processing Delay Latency", 0.0, 16384.0, 0.0, "samples", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tail_length_seconds", "Plugin Decay Reverb/Echo Tail Length", 0.0, 30.0, 0.0, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("is_hard_realtime", "Declared Hard Real-Time Audio Safe Flag", true, (34, 197, 94)))
        ),
        "PluginParamInfo" => Box::new(
            GenericDspNodeUi::new("PluginParamInfo", "Remote Plugin Parameter Host Descriptor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("param_index", "Host Parameter Slot Index", 0.0, 4096.0, 0.0, "idx", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("default_normalized_val", "Manufacturer Default Normalized Level", 0.0, 1.0, 0.5, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("step_count", "Discrete Parameter Quantization Steps", 0.0, 256.0, 0.0, "steps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("is_automatable", "Host Automation Envelope Enabled", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("is_bipolar", "Parameter Excursion is Center-Zero Bipolar", false, (34, 197, 94)))
        ),
        "ProcessContext" => Box::new(
            GenericDspNodeUi::new("ProcessContext", "Audio Graph Execution Frame & Timing Context", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("sample_rate_hz", "Audio Engine Native Sampling Rate", 22050.0, 192000.0, 48000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("frame_block_size", "Frame Render Buffer Block Size", 32.0, 2048.0, 256.0, "frames", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transport_bpm", "Active Musical Tempo", 20.0, 320.0, 120.0, "BPM", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("song_beat_position", "Current Absolute Timeline Beat Location", 0.0, 10000.0, 0.0, "beats", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("engine_load_percent", "Real-Time Audio Engine Thread CPU Load", 0.0, 100.0, 14.5, "%", (34, 197, 94)))
        ),
        "RenderJob" => Box::new(
            GenericDspNodeUi::new("RenderJob", "Asynchronous Multi-Stem Master Bounce Pipeline", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("sample_rate_khz", "Target Export Audio Sample Rate", 44.1, 192.0, 48.0, "kHz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("bit_depth", "Quantization Bit Depth Resolution", vec!["16-bit Fixed WAV".into(), "24-bit Broadcast WAV".into(), "32-bit Floating Point".into(), "64-bit Double Precision".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("dither_mode", "TPDF Psychoacoustic Dither Noise Shaping", vec!["None Raw Truncate".into(), "Flat TPDF Dither".into(), "High-Pass Shaped Dither".into(), "Lipshitz Psychoacoustic Optimal".into()], 2, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("target_lufs_normalization", "Automated Master EBU R128 Integrated Target", -36.0, -6.0, -14.0, "LUFS", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("multithreaded_worker_threads", "Concurrent Offline Render Thread Pool", 1.0, 32.0, 8.0, "threads", (34, 197, 94)))
        ),
        "SmoothParam" => Box::new(
            GenericDspNodeUi::new("SmoothParam", "Single-Pole Anti-Zipper Parameter Slew Smoother", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("smoothing_time_ms", "Filter Smoothing Time Constant", 0.1, 1000.0, 15.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_value", "Destination Parameter Setpoint", 0.0, 1.0, 0.707, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("slew_mode", "Smoothing Filter Mathematical Architecture", vec!["Single-Pole Exponential IIR".into(), "Linear Slew Rate Limited".into(), "Two-Pole Critically Damped".into(), "Min-Phase Hermite Spline".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("anti_denormal_threshold", "Subnormal Flushing Guard Epsilon", 1e-12, 0.0001, 1e-07, "eps", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("instant_snap_threshold", "Snap to Target Threshold Delta", 1e-05, 0.05, 0.001, "delta", (34, 197, 94)))
        ),
        "OscMappingRule" => Box::new(
            GenericDspNodeUi::new("OscMappingRule", "Hardware Controller OSC/MIDI Parameter Linkage", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("min_val", "Input Calibration Range Minimum", -100.0, 100.0, 0.0, "val", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_val", "Input Calibration Range Maximum", -100.0, 100.0, 1.0, "val", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("bidirectional", "Bi-Directional Controller Handshake", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("curve_exponent", "Response Transfer Curve Shape", 0.1, 5.0, 1.0, "pow", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("port_slot", "Target Network UDP Port Slot", 1.0, 16.0, 1.0, "port", (34, 197, 94)))
        ),
        "SongSection" => Box::new(
            GenericDspNodeUi::new("SongSection", "Arrangement Structure Timeline Section Marker", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("start_sec", "Section Timeline In-Point", 0.0, 3600.0, 0.0, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("end_sec", "Section Timeline Out-Point", 0.1, 3600.0, 30.0, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("section_type", "Arrangement Functional Role", vec!["Intro".into(), "Verse".into(), "Pre-Chorus".into(), "Chorus".into(), "Bridge".into(), "Drop".into(), "Outro".into()], 3, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("energy_level", "Target Density Energy Level", 0.0, 1.0, 0.75, "energy", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("color_group", "Arrangement Lane Color Code", 1.0, 8.0, 1.0, "idx", (34, 197, 94)))
        ),
        "TimeSignature" => Box::new(
            GenericDspNodeUi::new("TimeSignature", "Musical Metric Meter & Subdivision Descriptor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("numerator", "Beats per Measure Numerator", 1.0, 32.0, 4.0, "beats", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("denominator", "Beat Unit Division Denominator", vec!["1 (Whole Note)".into(), "2 (Half Note)".into(), "4 (Quarter Note)".into(), "8 (Eighth Note)".into(), "16 (Sixteenth Note)".into()], 2, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("swing_percentage", "Groove Shuffle Microtiming Swing", 50.0, 75.0, 50.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("click_volume_db", "Metronome Click Monitor Level", -36.0, 6.0, -6.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("compound_meter", "Compound Triple Subdivision Meter", false, (34, 197, 94)))
        ),
        "Clip" => Box::new(
            GenericDspNodeUi::new("Clip", "Timeline Audio & MIDI Arranger Clip Container", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("start_time_beats", "Clip Timeline Start Position", 0.0, 1024.0, 0.0, "beats", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("length_beats", "Clip Play Duration Length", 0.25, 128.0, 16.0, "beats", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("loop_length_beats", "Loop Boundary Cycle Length", 0.25, 64.0, 16.0, "beats", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("gain_db", "Clip Trim Gain Level", -36.0, 12.0, 0.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("mute", "Clip Mute State", false, (34, 197, 94)))
        ),
        "TimelineEvaluation" => Box::new(
            GenericDspNodeUi::new("TimelineEvaluation", "Real-Time Transport Playhead Cursor & Audio Clock", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("position_samples", "Playhead Timeline Absolute Sample Frame", 0.0, 100000000.0, 0.0, "samples", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tempo_bpm", "Musical Transport Tempo", 20.0, 300.0, 120.0, "BPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("sample_rate", "Hardware Audio Sample Rate", vec!["44100 Hz".into(), "48000 Hz".into(), "88200 Hz".into(), "96000 Hz".into(), "192000 Hz".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("playing", "Transport Engine Running Flag", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("loop_active", "Timeline Transport Loop Region Active", false, (34, 197, 94)))
        ),
        "MidiLogEntry" => Box::new(
            GenericDspNodeUi::new("MidiLogEntry", "Real-Time MIDI Hardware Event Monitor & Logger", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("timestamp_ms", "Hardware Packet Receipt Timestamp", 0.0, 3600000.0, 0.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("channel", "MIDI Message Target Channel (1-16)", 1.0, 16.0, 1.0, "ch", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("status_type", "MIDI Message Status Protocol Type", vec!["Note On (0x90)".into(), "Note Off (0x80)".into(), "Control Change (0xB0)".into(), "Pitch Bend (0xE0)".into(), "Channel Aftertouch (0xD0)".into(), "Poly Aftertouch (0xA0)".into(), "Program Change (0xC0)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("data1", "Message Primary Data Byte (Note/CC)", 0.0, 127.0, 60.0, "byte", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("data2", "Message Secondary Data Byte (Vel/Val)", 0.0, 127.0, 100.0, "byte", (34, 197, 94)))
        ),
        "ParamId" => Box::new(
            GenericDspNodeUi::new("ParamId", "Parameter Bus Address Routing & Smoothing Target", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("node_id", "Target Audio DSP Node Unique ID", 0.0, 65535.0, 1.0, "id", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("param_index", "Target Parameter Slot Index", 0.0, 255.0, 0.0, "idx", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("target_value", "Target Parameter Normalized Value", 0.0, 1.0, 0.5, "val", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("smoothing_time_ms", "Lag Filter Parameter Smoothing Time", 0.0, 500.0, 10.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("locked", "Parameter Automation Write-Lock Protection", false, (34, 197, 94)))
        ),
        "SampleHash" => Box::new(
            GenericDspNodeUi::new("SampleHash", "Cryptographic Audio Sample Content Hash & Integrity", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("block_size_kb", "Audio Hash Chunk Block Size", 4.0, 1024.0, 64.0, "KB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chunk_count", "Processed Audio Chunk Buffer Count", 1.0, 4096.0, 16.0, "chunks", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("digest_low", "BLAKE3 Cryptographic Digest Low Word", 0.0, 4294967295.0, 2863311530.0, "u32", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("digest_high", "BLAKE3 Cryptographic Digest High Word", 0.0, 4294967295.0, 3435973836.0, "u32", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("verified", "Sample Asset Cryptographic Integrity Status", true, (34, 197, 94)))
        ),
        "Edge" => Box::new(
            GenericDspNodeUi::new("Edge", "Directed DSP Audio & Modulation Routing Graph Patch Cord", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("source_node", "Source Output Node Graph Index", 0.0, 1024.0, 0.0, "node", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_node", "Target Input Node Graph Index", 0.0, 1024.0, 1.0, "node", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("channel_index", "Signal Bus Channel Routing Index", 0.0, 32.0, 0.0, "ch", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("attenuation_db", "Edge Patch Connection Gain Attenuation", -60.0, 12.0, 0.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("feedback_enabled", "Permit Directed Feedback Loop Cycles", false, (34, 197, 94)))
        ),
        "Frame" => Box::new(
            GenericDspNodeUi::new("Frame", "Interleaved Multi-Channel Floating-Point Sample Frame", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("sample_l", "Left Channel Normalized Sample Amplitude", -2.0, 2.0, 0.0, "amp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sample_r", "Right Channel Normalized Sample Amplitude", -2.0, 2.0, 0.0, "amp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("peak_level", "Instantaneous Peak Frame Amplitude", 0.0, 2.0, 0.0, "peak", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dc_offset", "DC Offset Polar Bias Component", -0.1, 0.1, 0.0, "bias", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("saturation_clipped", "Frame Sample Floating-Point Saturation Clip Flag", false, (34, 197, 94)))
        ),
        "AudioGraphBenchmarkConfig" => Box::new(
            GenericDspNodeUi::new("AudioGraphBenchmarkConfig", "DSP Audio Processing Graph Benchmark Configuration", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("buffer_block_size", "Benchmark Sweep Audio Buffer Block Size", 0.0, 5.0, 2.0, "block", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("worker_thread_concurrency", "Parallel Render Graph Worker Threads", 1.0, 64.0, 8.0, "threads", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("iteration_cycles", "Audio Frame Stress Iteration Count", 10.0, 10000.0, 1000.0, "runs", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stress_duration_seconds", "Continuous Load Stress Benchmark Time", 1.0, 60.0, 5.0, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cache_prewarming", "Pre-Warm CPU Data Caches Before Run", 0.0, 1.0, 1.0, "flag", (34, 197, 94)))
        ),
        "AudioGraphBenchmarkReport" => Box::new(
            GenericDspNodeUi::new("AudioGraphBenchmarkReport", "Real-Time DSP Audio Graph Execution Benchmark Report", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("avg_render_time_us", "Average Frame Compute Duration", 1.0, 10000.0, 120.0, "us", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("peak_latency_us", "Worst-Case Peak Frame Render Latency", 5.0, 20000.0, 280.0, "us", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("buffer_underruns", "Detected Buffer Underruns & Misses", 0.0, 100.0, 0.0, "drops", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cpu_utilization_percent", "Audio Engine Total CPU Core Load", 0.0, 100.0, 18.5, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("memory_bandwidth_mb_s", "Audio Buffer Cache Throughput Bandwidth", 10.0, 50000.0, 1450.0, "MB/s", (34, 197, 94)))
        ),
        "ExportSettings" => Box::new(
            GenericDspNodeUi::new("ExportSettings", "Professional Mixdown & Multi-Track Export Settings", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("sample_rate", "Digital Audio Output Sampling Frequency", 0.0, 4.0, 1.0, "rate", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bit_depth", "Quantization Bit Depth Word Resolution", 0.0, 3.0, 2.0, "bits", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dither_algorithm", "Quantization Noise Shaping Dither", 0.0, 3.0, 1.0, "dither", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("peak_ceiling_db", "True-Peak Limiter Margin Ceiling", -6.0, 0.0, -0.3, "dBFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("normalize_loudness", "EBU R128 Loudness Target Normalization", 0.0, 1.0, 0.0, "norm", (34, 197, 94)))
        ),
        "DevicePreset" => Box::new(
            GenericDspNodeUi::new("DevicePreset", "Serialized Modular Device & DSP Preset Container", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("bank_index", "Device Library Bank Program Index", 0.0, 127.0, 0.0, "bank", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("schema_version", "Serialized Parameter Schema Version", 1.0, 16.0, 1.0, "v", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("parameter_count", "Active DSP Node Parameters In Snapshot", 1.0, 512.0, 32.0, "params", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("macro_role_count", "Bound Top-Level Novice Macro Knobs", 1.0, 8.0, 4.0, "macros", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("read_only", "Write-Protect Lock In Device Library", 0.0, 1.0, 0.0, "lock", (34, 197, 94)))
        ),
        "CrashAnalysisResult" => Box::new(
            GenericDspNodeUi::new("CrashAnalysisResult", "DSP Audio Engine Panic & Crash Diagnostics Analyzer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("faulting_node_id", "Faulting Audio Graph Node ID", 0.0, 65535.0, 0.0, "id", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("nan_detected", "Floating Point NaN/Inf Anomaly Detected", 0.0, 1.0, 0.0, "flag", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("backtrace_depth", "Captured Stack Frame Backtrace Depth", 0.0, 128.0, 16.0, "frames", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("recovery_strategy", "Autonomous Safe Audio Engine Recovery Action", 0.0, 3.0, 1.0, "action", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("telemetry_logged", "Persist Crash Diagnostics To Storage", 0.0, 1.0, 1.0, "log", (34, 197, 94)))
        ),
        "CollaborationSession" => Box::new(
            GenericDspNodeUi::new("CollaborationSession", "Real-Time Multi-User CRDT Collaboration Session", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("remote_peers_count", "Connected Remote Musicians Count", 0.0, 32.0, 1.0, "peers", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sync_latency_ms", "Relay Synchronization Network Latency", 1.0, 1000.0, 28.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sequence_delta", "Unacknowledged Operational Edit Delta", 0.0, 100000.0, 0.0, "ops", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("active_cursor_track", "Focused Remote Collaborator Track Lane", 1.0, 64.0, 1.0, "track", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("auto_merge_conflicts", "Autonomous Non-Destructive Conflict Resolution", 0.0, 1.0, 1.0, "merge", (34, 197, 94)))
        ),
        "MacroRackLuaDevice" => Box::new(
            GenericDspNodeUi::new("MacroRackLuaDevice", "Scriptable Lua DSP Device & Macro Interface", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("lua_engine_execution_tier", "Lua Sandbox Optimization Mode", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("macro_knob_count", "Active Macro Rotary Knobs", 1.0, 16.0, 8.0, "knobs", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sample_block_subdivision", "Buffer Slice Processing Granularity", 1.0, 64.0, 16.0, "samples", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("instruction_limit_mips", "Lua Real-Time Cycle Quota", 1.0, 50.0, 10.0, "MIPS", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("zero_alloc_realtime_guard", "Audio Thread Allocation Guard", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("macro_parameter_bidirectional_sync", "Bidirectional DAW Parameter Host Sync", true, (16, 185, 129)))
        ),
        "LuaDspContext" => Box::new(
            GenericDspNodeUi::new("LuaDspContext", "Lua Audio DSP Evaluation Context", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("buffer_precision_mode", "Internal Processing Precision Mode", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("context_sample_rate", "Audio Engine Base Sample Rate", 22050.0, 192000.0, 48000.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("scratch_buffer_capacity_kb", "Script Scratch Memory Buffer Pool", 16.0, 1024.0, 128.0, "KB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("fft_analysis_window_size", "Spectral Analysis Window Size", 128.0, 8192.0, 1024.0, "bins", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("dc_offset_auto_suppression", "Automatic DC Offset Removal Filter", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("denormal_number_clamping", "DAZ / FTZ Denormalized Float Clamp", true, (16, 185, 129)))
        ),
        "LuaMidiMessage" => Box::new(
            GenericDspNodeUi::new("LuaMidiMessage", "Lua MIDI Event Transformer & Filter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("message_filter_type", "Filtered Event Message Type", 0.0, 4.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transpose_semitones", "Chromatic Pitch Transpose Interval", -36.0, 36.0, 0.0, "st", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("velocity_scale_factor", "Note Velocity Dynamic Scaling Gain", 0.1, 2.0, 1.0, "gain", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("channel_remap_target", "Target MIDI Channel Routing Destination", 1.0, 16.0, 1.0, "ch", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("time_delay_ticks", "Micro-Timing Swing & Delay Offset", -96.0, 96.0, 0.0, "ticks", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("mpe_expression_preservation", "Preserve MPE Lower/Upper Zone Boundaries", true, (16, 185, 129)))
        ),
        "LuaDspObjectMetatable" => Box::new(
            GenericDspNodeUi::new("LuaDspObjectMetatable", "Lua DSP Class Metatable Dispatcher", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("metatable_dispatch_mode", "Method Lookup & VTable Dispatch Strategy", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_voice_instances", "Maximum Allocated Dynamic Voices", 1.0, 64.0, 16.0, "voices", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gc_memory_step_kb", "Incremental Garbage Collector Step Size", 4.0, 256.0, 32.0, "KB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("inheritance_recursion_depth", "Maximum Metatable Inheritance Depth", 1.0, 8.0, 3.0, "depth", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("operator_overload_overhead_ns", "Arithmetic Operator Profiling Budget", 10.0, 500.0, 45.0, "ns", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("strict_nil_indexing_guard", "Enforce Strict Nil Field Access Panic Guard", true, (16, 185, 129)))
        ),
        "LuaEventSystem" => Box::new(
            GenericDspNodeUi::new("LuaEventSystem", "Lua Audio Event Bus & PubSub Dispatcher", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("queue_buffering_policy", "Ring Buffer Overflow Spill Policy", 0.0, 4.0, 0.0, "policy", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("event_queue_capacity", "Ring Buffer Maximum Event Slots", 32.0, 4096.0, 512.0, "events", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dispatch_latency_target_us", "Maximum Allowable Dispatch Latency", 5.0, 500.0, 50.0, "us", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("subscriber_priority_levels", "Event Subscriber Priority Priority Bands", 1.0, 8.0, 4.0, "levels", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("event_filtering_mask", "Bitwise Channel Event Routing Mask", 0.0, 255.0, 255.0, "mask", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("lock_free_spsc_ring", "Enforce Lock-Free Single-Producer Ring Queue", true, (16, 185, 129)))
        ),
        "LuaUiWidget" => Box::new(
            GenericDspNodeUi::new("LuaUiWidget", "Lua Scriptable Vector UI Widget", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("widget_visual_type", "Rendered Control Surface Widget Type", 0.0, 4.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("widget_width_points", "Logical Horizontal Display Width", 32.0, 512.0, 128.0, "pt", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("widget_height_points", "Logical Vertical Display Height", 16.0, 512.0, 64.0, "pt", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("corner_rounding_radius", "Background Panel Corner Bevel Radius", 0.0, 24.0, 6.0, "px", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("accent_hue_rotation_deg", "Interactive Accent Color Palette Rotation", 0.0, 360.0, 180.0, "deg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("hover_interaction_glow", "High-Contrast Neon Edge Glow on Pointer Hover", true, (16, 185, 129)))
        ),
        "LuaUiLayout" => Box::new(
            GenericDspNodeUi::new("LuaUiLayout", "Lua Responsive Device Flexbox Layout", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("flex_direction", "Primary Flex Layout Flow Direction", 0.0, 4.0, 0.0, "dir", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("item_spacing_pixels", "Inter-Widget Layout Separation Gap", 0.0, 48.0, 8.0, "px", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("padding_inner_pixels", "Container Frame Inner Padding", 0.0, 64.0, 12.0, "px", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("flex_grow_factor", "Dynamic Space Expansion Weight Factor", 0.0, 5.0, 1.0, "grow", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("minimum_container_width", "Responsive Collapsible Width Threshold", 100.0, 1200.0, 320.0, "px", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("auto_scroll_overflow", "Enable Smooth Momentum Scroll on Content Overflow", true, (16, 185, 129)))
        ),
        _ => return None,
    };
    Some(node)
}
