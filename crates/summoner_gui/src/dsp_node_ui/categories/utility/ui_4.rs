// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "TelemetryManager" => Box::new(
            GenericDspNodeUi::new("TelemetryManager", "Opt-In Engine Health, Latency & CPU Load Telemetry Manager", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("telemetry_opt_in", "Explicit User Privacy Telemetry Consent Flag", false, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("event_buffer_capacity", "In-Memory Circular Telemetry Buffer Capacity", 10.0, 5000.0, 500.0, "events", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("average_dsp_load_pct", "Session Average Audio Thread Load Percentage", 0.0, 100.0, 18.4, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_underrun_spike_ms", "Worst-Case Audio Callback Latency Spike Duration", 0.0, 100.0, 0.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("reporting_interval_sec", "Periodic Telemetry Aggregation Interval Period", 10.0, 3600.0, 300.0, "s", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("anonymous_session_hash", "Cryptographic Anonymized Session Identifier Hash", 1000.0, 999999.0, 482910.0, "hash", (52, 211, 153)))
        ),
        "UserAccount" => Box::new(
            GenericDspNodeUi::new("UserAccount", "Summoner Cloud User Identity & Storage Quota Manager", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("storage_quota_gb", "Total Cloud Storage Allocation Quota Limit", 1.0, 500.0, 50.0, "GB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("storage_used_pct", "Consumed Cloud Storage Allocation Percentage", 0.0, 100.0, 34.2, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("session_token_ttl_hours", "Bearer Authorization Token Lifetime Duration", 1.0, 720.0, 168.0, "hrs", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("is_logged_in", "Cloud Session Active Authentication Status", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("account_tier", "User Subscription & Access Tier Level", 0.0, 2.0, 1.0, "tier", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("two_factor_auth_enabled", "Two-Factor Cryptographic Hardware Key Active", true, (52, 211, 153)))
        ),
        "UpdateChecker" => Box::new(
            GenericDspNodeUi::new("UpdateChecker", "Software Automatic Version Release & Security Update Checker", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("check_frequency_hours", "Background Version Poll Frequency in Hours", 1.0, 168.0, 24.0, "hrs", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("release_channel", "Software Distribution Release Track Channel", 0.0, 2.0, 0.0, "chan", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("update_available", "New Binary Release Detected & Ready for Install", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("notification_pending", "Display Non-Intrusive Update Status Bar Toast", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("download_bandwidth_limit_mb", "Update Asset Download Bandwidth Cap Speed", 1.0, 100.0, 25.0, "MB/s", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("allow_major_version_upgrades", "Permit Breaking Major Version Auto-Upgrades", false, (52, 211, 153)))
        ),
        "GdprNotice" => Box::new(
            GenericDspNodeUi::new("GdprNotice", "GDPR Data Privacy Compliance, Data Inspection & Erasure Policy", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("export_data_archive", "Export Complete User Data Archive in JSON Format", false, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("data_retention_days", "Diagnostic Telemetry Data Retention Horizon Days", 7.0, 730.0, 90.0, "days", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("allow_crash_dump_retention", "Permit Local Crash Dump File Retention on Disk", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("allow_preset_telemetry", "Permit Anonymous Community Preset Telemetry", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("privacy_shield_active", "Cryptographic Privacy Shield & IP Masking Active", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("zero_trace_erasure_requested", "Execute Irrevocable Zero-Trace Data Erasure", false, (52, 211, 153)))
        ),
        "ParamUpdate" => Box::new(
            GenericDspNodeUi::new("ParamUpdate", "Audio Engine Lock-Free Parameter Update Event Queue", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("queue_priority", "Parameter Update Thread Priority", 0.0, 3.0, 0.0, "prio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("buffer_capacity", "Ring Buffer Allocation Capacity", 64.0, 8192.0, 1024.0, "events", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("slew_time_ms", "Inter-Parameter Value Smoothing Slew Duration", 0.0, 50.0, 5.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("drop_overflow", "Drop Overflowing Parameter Events Under Load", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("event_rate_limit", "UI Thread Dispatch Throttle Rate Limit", 30.0, 1000.0, 240.0, "Hz", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("atomic_cas_sync", "Atomic CAS Lock-Free Concurrency Guard", true, (52, 211, 153)))
        ),
        "GraphRunner" => Box::new(
            GenericDspNodeUi::new("GraphRunner", "Multi-Threaded Audio Graph Execution Scheduler & Cycle Profiler", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("thread_pool_workers", "Dedicated Audio Worker Thread Count", 1.0, 32.0, 8.0, "threads", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("scheduler_policy", "Topological Scheduling Strategy", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("quantum_block_size", "Internal Sub-Block SIMD Evaluation Quantum", 16.0, 512.0, 64.0, "frames", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("simd_vector_dispatch", "Enable AVX2 / AVX-512 / NEON Vectorized Node Dispatch", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("budget_deadline_us", "Real-Time Block Processing Deadline Budget", 100.0, 20000.0, 2900.0, "us", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("underrun_emergency_bypass", "Automatic Emergency Bypass On Audio Buffer Underrun", true, (239, 68, 68)))
        ),
        "NodeFactory" => Box::new(
            GenericDspNodeUi::new("NodeFactory", "Dynamic DSP Node Instantiation Factory & Topological Compiler", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("type_catalog", "Active DSP Node Registry Catalog Scope", 0.0, 3.0, 0.0, "cat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_voice_polyphony", "Dynamic Polyphony Voice Allocation Limit", 1.0, 128.0, 32.0, "voices", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("strict_pin_validation", "Enforce Strict Pin Buffer Type & Rate Compatibility", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("cold_cache_prealloc_mb", "Static Scratch Memory Preallocation Pool Size", 16.0, 1024.0, 128.0, "MB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("jit_subgraph_inline", "JIT Subgraph Inlining & Dead-Code Elimination", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("factory_instantiation_timeout_ms", "Instantiation & Warmup Max Timeout", 5.0, 250.0, 25.0, "ms", (239, 68, 68)))
        ),
        "OscCommand" => Box::new(
            GenericDspNodeUi::new("OscCommand", "Open Sound Control Protocol Command Router & Event Decoder", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("address_namespace", "OSC Address Root Namespace Routing", 0.0, 3.0, 0.0, "ns", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("message_buffer_depth", "OSC Ingress Packet Buffer Depth", 16.0, 2048.0, 256.0, "pkts", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("bundle_timestamp_sync", "Sample-Accurate OSC Bundle Timetag Execution", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("rescaling_curve", "Normalized Float-to-Parameter Rescaling Exponent", 0.1, 4.0, 1.0, "exp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("feedback_echo_suppression", "Bidirectional OSC Feedback Loop Prevention Guard", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("port_jitter_tolerance_ms", "Packet Timestamp Jitter Smoothing Window", 0.0, 100.0, 10.0, "ms", (14, 165, 233)))
        ),
        "OscServer" => Box::new(
            GenericDspNodeUi::new("OscServer", "Asynchronous High-Speed OSC UDP Listener & Network Bridge", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("listen_port", "Incoming UDP Network Port Number", 1024.0, 65535.0, 9000.0, "port", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("outgoing_port", "Outgoing Feedback UDP Network Port Number", 1024.0, 65535.0, 9001.0, "port", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("ip_bind_mode", "Network Interface Binding Mode", 0.0, 3.0, 0.0, "mode", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("broadcast_discovery", "Zeroconf / mDNS Daemon Discovery Broadcast", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("max_packet_size_bytes", "Maximum Inbound UDP Packet Buffer Size", 512.0, 65536.0, 4096.0, "bytes", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("dtls_encryption_tunnel", "Optional DTLS Secured Control Protocol Tunnel", false, (239, 68, 68)))
        ),
        "CliBatchRenderEngine" => Box::new(
            GenericDspNodeUi::new("CliBatchRenderEngine", "Headless Batch Project Render Farm & Manifest Dispatcher", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("render_quality", "Offline Rendering Oversampling & Dither Quality", 0.0, 3.0, 0.0, "qual", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("concurrency_threads", "Concurrent Project Render Thread Allocation", 1.0, 64.0, 8.0, "jobs", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("dither_noise_shaping", "High-Order Psychoacoustic Dither Noise Shaping", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("render_sample_rate", "Target Render Output Audio Sampling Rate", 44100.0, 192000.0, 96000.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_normalize_lufs", "Automatic Loudness Normalization to -14 LUFS Target", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("timeout_per_track_sec", "Individual Track Render Execution Timeout", 10.0, 600.0, 120.0, "sec", (239, 68, 68)))
        ),
        "CliStemSeparatorEngine" => Box::new(
            GenericDspNodeUi::new("CliStemSeparatorEngine", "Demucs v4 Deep Neural Multi-Track Audio Stem Separator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("neural_model", "Demucs Neural Architecture Selection", 0.0, 3.0, 0.0, "model", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("overlap_ratio", "Consecutive Prediction Window Overlap Ratio", 0.1, 0.75, 0.25, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("shifts_count", "Equivariant Random Time-Shift Predictions", 1.0, 8.0, 2.0, "shifts", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("gpu_acceleration", "Hardware Acceleration via CUDA / TensorRT / Metal", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("isolation_bleed_rejection_db", "Vocal Spill Rejection & Spectral Denoising", 0.0, 36.0, 18.0, "dB", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("export_aligned_stems", "Write Sample-Accurate Phase-Aligned STEM Output Tracks", true, (239, 68, 68)))
        ),
        "CliSfzPatchConverter" => Box::new(
            GenericDspNodeUi::new("CliSfzPatchConverter", "SoundFont & SFZ Multi-Velocity Instrument Converter & Keymapper", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("round_robin_mode", "Round-Robin Sample Playback Sequence Policy", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity_split_layers", "Maximum Velocity Layer Interpolation Steps", 1.0, 127.0, 16.0, "layers", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("crossfade_keyzones", "Equal-Power Keyzone Velocity Boundary Crossfading", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("loop_crossfade_ms", "Sustain Loop Transition Equal-Power Crossfade", 5.0, 500.0, 45.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("embed_sample_blobs", "Consolidate Extracted WAV Samples into Packed Binary", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("release_trigger_attenuation_db", "Key-Off Mechanical Release Resonance Level", -36.0, 6.0, -12.0, "dB", (239, 68, 68)))
        ),
        "CliProjectMigrator" => Box::new(
            GenericDspNodeUi::new("CliProjectMigrator", "Project Schema Migration & Legacy Version Compatibility Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_schema_version", "Target Summoner Project Schema Version", 0.0, 3.0, 0.0, "ver", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("create_backup_archive", "Create Compressed Pre-Migration ZIP Archive", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("compatibility_mode_strictness", "Schema Validation Invariant Check Strictness", 1.0, 3.0, 2.0, "level", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("auto_heal_missing_nodes", "Substitute Missing 3rd-Party Plugins with Native Stubs", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("uuid_collision_resolution", "Track & Node UUID Collision Re-Indexing Strategy", 0.0, 2.0, 0.0, "mode", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("prune_orphan_automation", "Prune Disconnected Automation Envelopes on Missing Parameters", true, (239, 68, 68)))
        ),
        "CliProjectDiffEngine" => Box::new(
            GenericDspNodeUi::new("CliProjectDiffEngine", "Structural Project AST Semantic Diff & Visual Comparator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("diff_granularity", "Semantic AST Comparison Granularity", 0.0, 3.0, 0.0, "gran", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("float_tolerance_epsilon", "Float Value Mutation Threshold Epsilon", 0.00001, 0.1, 0.001, "eps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("ignore_transient_session_state", "Ignore Non-Affective Viewport Pan & Zoom State", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("color_coded_terminal_output", "Generate ANSI Color-Coded Markdown Diff Report", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("max_diff_entries", "Maximum Diff Report Change Line Entries", 10.0, 5000.0, 500.0, "lines", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("generate_merge_patch", "Produce Reversible Inverted Patch TOML File", true, (239, 68, 68)))
        ),
        "CliWasmPackager" => Box::new(
            GenericDspNodeUi::new("CliWasmPackager", "Sandboxed WebAssembly Audio Plugin Compiler & Bundler", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("simd_instruction_set", "Target WebAssembly SIMD Instruction Set", 0.0, 3.0, 0.0, "simd", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("memory_heap_limit_mb", "Sandboxed Linear Memory Heap Size Limit", 4.0, 512.0, 64.0, "MB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("lto_optimization", "Enable LLVM Link-Time Optimization (LTO)", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("opt_level", "Binary Size vs Performance Optimization Level", 0.0, 3.0, 3.0, "level", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("strip_debug_symbols", "Strip Unneeded Function Names & DWARF Debug Symbols", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("warmup_cycles", "JIT Pre-Warmup Execution Iterations", 100.0, 10000.0, 1000.0, "cycles", (239, 68, 68)))
        ),
        "CliMicrotoneTuner" => Box::new(
            GenericDspNodeUi::new("CliMicrotoneTuner", "Scala (.scl) & Keyboard (.kbm) Microtonal Retuning Processor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("tuning_preset", "Microtonal Tuning Temperament Preset", 0.0, 5.0, 0.0, "tune", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("base_frequency_hz", "Concert Pitch Anchor Reference Frequency", 415.0, 450.0, 440.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("scale_period_cents", "Tuning System Period Interval in Cents", 1000.0, 1500.0, 1200.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cents_bend_depth", "Microtonal Per-Note Pitch Bend Sensitivity", 10.0, 200.0, 50.0, "cents", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("lock_octaves", "Preserve Strict 2:1 Octave Equivalence Across Keyboard", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("mpe_tuning_broadcast", "Broadcast Real-Time Microtonal Offsets via MPE Pitch Bend", true, (239, 68, 68)))
        ),
        "CliPiPlatformBuilder" => Box::new(
            GenericDspNodeUi::new("CliPiPlatformBuilder", "Raspberry Pi 5 Real-Time Audio Appliance Image Builder", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_board", "Target Single-Board Computer Architecture", 0.0, 3.0, 0.0, "board", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cpu_governor_frequency_mhz", "Fixed Performance CPU Governor Frequency", 1000.0, 2800.0, 2400.0, "MHz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("preempt_rt_kernel", "Enable Real-Time PREEMPT_RT Patchset & Thread Priority 95", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("i2s_dac_overlay", "I2S High-Resolution Audio DAC Driver Overlay", 0.0, 5.0, 1.0, "dac", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("headless_autostart_daemon", "Configure Auto-Start Systemd Service with Watchdog", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("ramdisk_scratch_size_mb", "In-Memory RAMDisk Scratch Storage Buffer Size", 32.0, 1024.0, 256.0, "MB", (239, 68, 68)))
        ),
        "CliAssetVerifier" => Box::new(
            GenericDspNodeUi::new("CliAssetVerifier", "Session Audio Sample Checksum & Asset Integrity Verifier", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("hash_algorithm", "Cryptographic Waveform Checksum Algorithm", 0.0, 3.0, 0.0, "algo", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("deep_header_inspection", "Verify RIFF/WAV, FLAC, and OGG Header Chunk Invariants", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("clipping_detection_threshold_db", "True-Peak Intersample Clipping Alert Threshold", -3.0, 0.0, -0.1, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("auto_relocate_missing_files", "Search Nearby Directories for Missing Audio Files", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("max_sample_rate_deviation", "Allowable Sample Rate Resampling Deviation", 0.0, 1000.0, 0.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("generate_health_badge", "Generate Project Audio Quality Compliance Badge", true, (239, 68, 68)))
        ),
        "CliSessionWatchDaemon" => Box::new(
            GenericDspNodeUi::new("CliSessionWatchDaemon", "Live File System Watcher & Hot-Reloading Audio Daemon", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("debounce_delay_ms", "File Modification Event Debounce Holdoff Time", 10.0, 1000.0, 150.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hot_reload_scope", "State Preservation During Hot-Reload", 0.0, 3.0, 0.0, "scope", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("sound_engine_persist", "Maintain Continuous Audio Stream Across Script Reloads", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("console_hud_notifications", "Display Visual HUD Notifications for Reload Events", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("max_watch_depth", "Directory Tree Traversal Monitoring Depth", 1.0, 10.0, 4.0, "depth", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_stage_git_changes", "Automatically Create Micro-Commits on File Changes", false, (239, 68, 68)))
        ),
        "CliProjectNormalizer" => Box::new(
            GenericDspNodeUi::new("CliProjectNormalizer", "Project TOML Canonical Formatting & ID Defragmenter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("formatting_indentation", "TOML Serialization Whitespace & Indent Policy", 0.0, 3.0, 0.0, "indent", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("strip_default_parameters", "Omit Parameters Matching Default Factory Values", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("defragment_track_indices", "Re-index Tracks Sequentially (1, 2, 3...)", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("float_precision_decimal_places", "Floating-Point Serialization Decimal Precision", 2.0, 9.0, 4.0, "digits", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("sort_plugin_parameters", "Sort Plugin Parameter Dictionaries Alphabetically", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("preserve_comments_and_docstrings", "Retain User Comments and Session Documentation", true, (239, 68, 68)))
        ),
        "CliProjectInitializer" => Box::new(
            GenericDspNodeUi::new("CliProjectInitializer", "Headless CLI Project Scaffolding & Session Initializer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("sample_rate_khz", "Sample Rate Clock Master", 0.0, 4.0, 1.0, "scope", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("initial_tempo_bpm", "Initial Project Tempo", 20.0, 300.0, 120.0, "BPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("master_headroom_db", "Master Mix Bus Headroom Ceiling", -18.0, 0.0, -6.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("scaffold_git_repo", "Initialize Git Tracking Repository", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("default_track_count", "Initial Track Channel Count", 1.0, 32.0, 4.0, "tracks", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_metronome_bus", "Allocate Dedicated Metronome Click Bus", true, (239, 68, 68)))
        ),
        "CliStubRenderer" => Box::new(
            GenericDspNodeUi::new("CliStubRenderer", "Fast Headless Audio Pipeline Verification Stub", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("verification_block_count", "Dry-Run Block Count", 1.0, 1024.0, 64.0, "blocks", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("strict_alloc_guard", "Enforce Strict Zero-Allocation Guard", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("max_acceptable_nan_count", "Maximum Acceptable NaN/Inf Samples", 0.0, 10.0, 0.0, "samples", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("timeout_seconds", "Process Timeout Watchdog", 0.5, 30.0, 5.0, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("headless_dry_run", "Headless Silent Dry Run Mode", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("report_dsp_cycles", "Report Per-Node CPU Cycle Consumption", true, (168, 85, 247)))
        ),
        "CliWavRenderer" => Box::new(
            GenericDspNodeUi::new("CliWavRenderer", "Offline Studio Floating-Point WAV Master Bounce Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("render_bit_depth", "Audio File Export Bit Depth", 0.0, 3.0, 2.0, "format", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("offline_render_speed", "Offline Render Throughput", 1.0, 64.0, 16.0, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("true_peak_ceiling_db", "True-Peak Master Limiter Ceiling", -6.0, 0.0, -0.3, "dBFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("target_integrated_lufs", "Target Integrated Broadcast Loudness", -24.0, -6.0, -14.0, "LUFS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dither_noise_shaping", "Dither & Noise Shaping Filter", 0.0, 3.0, 2.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("normalize_loudness", "Automatic Loudness Normalization", true, (52, 211, 153)))
        ),
        "CliBatchManifestRenderer" => Box::new(
            GenericDspNodeUi::new("CliBatchManifestRenderer", "Parallel Multi-Project Batch Render Farm Dispatcher", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_concurrent_workers", "Parallel Worker Thread Count", 1.0, 32.0, 8.0, "threads", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("retry_failed_jobs", "Automatic Fault-Tolerant Job Retry", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("memory_limit_mb", "Worker Memory Usage Ceiling", 512.0, 16384.0, 4096.0, "MB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("export_manifest_json", "Emit JSON Telemetry Render Summary", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("priority_scheduling", "Batch Queue Priority Policy", 0.0, 2.0, 0.0, "policy", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("halt_on_first_error", "Halt Queue Immediately on Failure", false, (239, 68, 68)))
        ),
        "CliPatchExporter" => Box::new(
            GenericDspNodeUi::new("CliPatchExporter", "Portable Modular Patch & Device Preset Packager", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("include_samples_inline", "Embed Audio Sample Data in Patch", false, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("compression_algorithm", "Patch Bundle Compression Format", 0.0, 3.0, 0.0, "format", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("schema_version", "Preset Schema Specification Version", 1.0, 5.0, 1.0, "rev", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("strip_unused_macros", "Strip Unassigned Macro Modulation Knobs", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("generate_checksum_sha256", "Generate SHA256 Integrity Checksum", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("export_target_bundle", "Export Archive File Architecture", 0.0, 2.0, 0.0, "bundle", (56, 189, 248)))
        ),
        "CliClapPluginExporter" => Box::new(
            GenericDspNodeUi::new("CliClapPluginExporter", "Automated C-ABI CLAP Plugin Generator & Bundler", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("bundle_gui_editor", "Bundle Embedded egui Parameter UI", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("optimization_level", "Rust Compiler Optimization Profile", 0.0, 2.0, 1.0, "opt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plugin_category", "CLAP Classification Category", 0.0, 4.0, 0.0, "category", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vendor_identifier", "Vendor Namespace Identifier", 0.0, 2.0, 0.0, "vendor", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("hard_realtime_asserts", "Enable Audio Thread Hard Realtime Asserts", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("clap_abi_version", "CLAP ABI Specification Standard", 1.0, 2.0, 1.0, "abi", (239, 68, 68)))
        ),
        "CliCommitHistoryViewer" => Box::new(
            GenericDspNodeUi::new("CliCommitHistoryViewer", "Session Micro-Commit DAG History & Diff Inspector", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_history_depth", "Maximum Commit History Depth", 10.0, 1000.0, 100.0, "commits", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("show_branch_forks", "Display Parallel Branch Forks & Merges", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("diff_granularity", "Diff Inspection Detail Resolution", 0.0, 2.0, 1.0, "granularity", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("filter_by_track_id", "Filter History by Track Channel ID", 0.0, 64.0, 0.0, "trk", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("compact_graph_view", "Compact Linearized DAG Representation", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("highlight_merge_conflicts", "Highlight Divergent Conflict States", true, (239, 68, 68)))
        ),
        "CliUndoManager" => Box::new(
            GenericDspNodeUi::new("CliUndoManager", "Immutable Session DAG Undo Controller & Pruner", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("history_retention_limit", "Maximum Undo Snapshot Retention", 10.0, 500.0, 64.0, "states", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("non_destructive_dag_pruning", "Non-Destructive DAG Branch Preservation", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("auto_group_rapid_edits", "Aggregate Rapid Continuous Parameter Changes", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("group_window_ms", "Rapid Edit Aggregation Window", 50.0, 2000.0, 350.0, "ms", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("restore_playback_position", "Restore Playhead Transport Position on Undo", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("persist_undo_history", "Persist Undo History Across Session Restarts", true, (239, 68, 68)))
        ),
        "CliRedoManager" => Box::new(
            GenericDspNodeUi::new("CliRedoManager", "Forward Timeline Fast-Forward & Redo Navigator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("forward_branch_policy", "Branch Resolution Navigation Policy", 0.0, 2.0, 0.0, "policy", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("auto_fast_forward", "Fast-Forward Through Unchanged Branches", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("preview_redo_state", "Live Audio Preview Before Applying Redo", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_redo_steps", "Maximum Redo History Step Capacity", 5.0, 250.0, 50.0, "steps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("verify_ast_checksum", "Verify AST Checksum Integrity Before Redo", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("notify_on_branch_switch", "Display HUD Alert on Divergent Branch Switch", true, (168, 85, 247)))
        ),
        "CliGitHubPrCreator" => Box::new(
            GenericDspNodeUi::new("CliGitHubPrCreator", "Direct Git Branch & GitHub Pull Request Bridge", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_remote_name", "Target Git Remote Repository", 0.0, 2.0, 0.0, "remote", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("auto_sign_commits", "Cryptographically Sign Git Commits", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("pr_template_selection", "Pull Request Documentation Template", 0.0, 2.0, 0.0, "template", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("create_draft_pr", "Open Pull Request in Draft Status", false, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("include_audio_diff_summary", "Generate Automated Audio Diff Summary", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("auto_link_issue_id", "Associate GitHub Issue Tracking ID", 0.0, 9999.0, 0.0, "#", (239, 68, 68)))
        ),
        "CliLivePlayerEngine" => Box::new(
            GenericDspNodeUi::new("CliLivePlayerEngine", "Real-Time Low-Latency Audio Streaming Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("buffer_latency_frames", "Hardware Audio Buffer Frame Size", 0.0, 3.0, 1.0, "buffer", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("realtime_priority_thread", "Elevate Audio Thread to Real-Time Priority", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("enable_midi_clock_output", "Broadcast Hardware MIDI Clock Pulses", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("clock_jitter_filter_alpha", "MIDI Clock PLL Smoothing Alpha", 0.0, 1.0, 0.8, "coef", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("underrun_recovery_mode", "Audio Underrun (XRun) Mitigation", 0.0, 2.0, 0.0, "recovery", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cpu_core_affinity_pin", "Dedicated CPU Core Affinity Pinning", -1.0, 15.0, 0.0, "core", (239, 68, 68)))
        ),
        "CliAssetManager" => Box::new(
            GenericDspNodeUi::new("CliAssetManager", "Content-Addressable Audio Asset & Sample Manager", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("blake3_deduplication", "Cryptographic Blake3 Content Deduplication", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("relative_path_aliasing", "Portable Workspace Relative Path Resolution", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("auto_resample_on_import", "Auto-Resample Audio to Project Sample Rate", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("target_resample_quality", "Band-Limited Sinc Interpolation Filter", 0.0, 3.0, 2.0, "quality", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("embedded_metadata_read", "Parse Embedded WAV BEXT & ACID Chunks", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("cache_peak_waveforms", "Precompute Multiresolution Peak Waveforms", true, (239, 68, 68)))
        ),
        "CliProjectValidator" => Box::new(
            GenericDspNodeUi::new("CliProjectValidator", "Deep TOML Schema & Audio Graph Integrity Validator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("strict_schema_validation", "Strict TOML AST Schema Type Checking", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("check_missing_audio_files", "Verify Sample Asset File Existence on Disk", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("dangling_node_routing_check", "Detect Orphaned Unconnected Nodes & Cords", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("feedback_loop_verification", "Topological Sort Directed Cycle Detection", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_allowable_gain_db", "Extreme Gain Level Warning Ceiling", 0.0, 36.0, 12.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_fix_minor_errors", "Automatically Repair Minor Structural Faults", false, (14, 165, 233)))
        ),
        "CliDspProfiler" => Box::new(
            GenericDspNodeUi::new("CliDspProfiler", "Real-Time Audio Thread Performance & Latency Profiler", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("profiling_interval_blocks", "Performance Sampling Block Window", 16.0, 2048.0, 256.0, "blocks", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("report_top_n_hotspots", "Number of Top Hotspots Monitored", 3.0, 20.0, 10.0, "nodes", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cpu_usage_threshold_percent", "DSP Load Alert Threshold Warning", 1.0, 100.0, 80.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("track_memory_cache_misses", "Hardware Performance Counter Cache Tracking", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("export_flamegraph_svg", "Generate Interactive SVG Flamegraph", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("realtime_audio_thread_watch", "Real-Time Jitter & Deadline Monitor", true, (14, 165, 233)))
        ),
        "CliPresetBaker" => Box::new(
            GenericDspNodeUi::new("CliPresetBaker", "Offline Preset Cache Prewarmer & Binary Serializer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("bake_simd_coefficients", "Precalculate Vectorized SIMD Filter Tables", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("precompute_wavetable_mips", "Generate Band-Limited Wavetable Mipmaps", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("memory_map_binary_cache", "Memory-Mapped File Storage Architecture", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("strip_debug_descriptions", "Strip Debug Metadata & Human Descriptions", false, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("cache_compression_level", "Binary Preset Compression Level", 0.0, 9.0, 3.0, "lvl", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("verify_baked_integrity", "Verify Checksum Integrity of Baked Presets", true, (239, 68, 68)))
        ),
        "CliMultiStemExporter" => Box::new(
            GenericDspNodeUi::new("CliMultiStemExporter", "Automated Multi-Track Stem Export & Naming Pipeline", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("include_master_bus_stem", "Export Master Mix Stereo Bus Stem", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("include_individual_tracks", "Export Individual Track Audio Stems", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("include_return_reverb_busses", "Export Auxiliary Return & Reverb Busses", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stem_naming_pattern", "Stem Filename Template Format", 0.0, 2.0, 0.0, "pattern", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tail_trimming_threshold_db", "Silence Reverb Tail Trimming Threshold", -90.0, -30.0, -60.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("render_dry_and_wet_stems", "Render Both Dry and Effect-Wet Stems", false, (168, 85, 247)))
        ),
        "CliAudioDeviceEnumerator" => Box::new(
            GenericDspNodeUi::new("CliAudioDeviceEnumerator", "CPAL Hardware Audio Interface Prober & Inspector", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("query_input_devices", "Probe Hardware Audio Input Channels", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("query_output_devices", "Probe Hardware Audio Output Channels", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("probe_min_max_sample_rates", "Discover Supported Hardware Sample Rates", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("probe_buffer_size_ranges", "Query Hardware Buffer Size Bounds", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("test_loopback_latency", "Perform Sub-Sample Loopback Latency Test", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("host_audio_api", "Preferred OS Host Audio Subsystem", 0.0, 4.0, 0.0, "api", (56, 189, 248)))
        ),
        "CliScriptEvaluator" => Box::new(
            GenericDspNodeUi::new("CliScriptEvaluator", "Headless Lua DSP Script Runner & Unit Test Harness", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("sandbox_timeout_ms", "Script Execution Execution Timeout", 50.0, 5000.0, 500.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_unit_test_assertions", "Execute Built-in DSP Assertion Tests", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("log_level", "Script Engine Console Logging Verbosity", 0.0, 3.0, 1.0, "level", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mock_audio_sample_rate", "Simulated Audio Sampling Rate", 0.0, 2.0, 1.0, "rate", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("generate_json_benchmark", "Emit Structured JSON Benchmark Metrics", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("allow_file_system_read", "Allow Sandboxed File System Read Access", false, (239, 68, 68)))
        ),
        "CliBatchAudioConverter" => Box::new(
            GenericDspNodeUi::new("CliBatchAudioConverter", "Batch Audio Format Transcoder & Sample Rate Converter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_format", "Output Audio Encoding Format", 0.0, 4.0, 0.0, "fmt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_sample_rate", "Target Resampling Clock Rate", 0.0, 4.0, 1.0, "sr", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dither_noise_shaping", "Quantization Dither & Noise Shaping", 0.0, 3.0, 1.0, "dither", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("trim_leading_trailing_silence", "Trim Leading & Trailing Silence", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("silence_threshold_db", "Silence Trimming Detection Floor", -96.0, -24.0, -60.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("normalize_peak_db", "Output Peak Level Normalization Ceiling", -12.0, 0.0, -0.3, "dBFS", (245, 158, 11)))
        ),
        "CliProjectZipBackup" => Box::new(
            GenericDspNodeUi::new("CliProjectZipBackup", "Automated Project Archive & Zip Backup Packager", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("include_sample_pool", "Pack Referenced Audio Samples into Archive", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("compression_level", "ZIP Deflate Compression Level", 0.0, 3.0, 1.0, "level", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("checksum_verification", "Validate Blake3 Hash Integrity on Store", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("exclude_temp_render_caches", "Exclude Temporary Render Caches", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("timestamp_archive_filename", "Append UTC Timestamp to Backup Name", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("max_backup_versions", "Maximum Retained Backup Versions", 1.0, 50.0, 10.0, "files", (239, 68, 68)))
        ),
        "CliAbletonExporter" => Box::new(
            GenericDspNodeUi::new("CliAbletonExporter", "Ableton Live XML (.als) Project Exporter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("live_version_target", "Target Ableton Live Specification Version", 0.0, 2.0, 0.0, "ver", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("export_automation_envelopes", "Export Continuous Automation Envelopes", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("export_warp_markers", "Generate Audio Clip Warp Markers", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("freeze_synth_tracks", "Freeze Modular Synthesizer Tracks to Audio", false, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("master_bus_headroom_db", "Master Mix Bus Padding Headroom", -12.0, 0.0, -3.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("embed_samples_relative", "Resolve Audio Paths to Relative Project Folder", true, (52, 211, 153)))
        ),
        "CliAbletonClipImporter" => Box::new(
            GenericDspNodeUi::new("CliAbletonClipImporter", "Ableton Live Clip (.alc) & Groove Parser", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("import_groove_timing", "Extract Humanize Groove Microtiming", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("quantize_imported_notes", "Note Event Quantization Grid", 0.0, 3.0, 0.0, "grid", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("import_clip_envelopes", "Import Modulator Envelope Curves", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("velocity_scaling_factor", "MIDI Velocity Dynamics Scaling", 0.2, 2.0, 1.0, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_crop_clip_silence", "Crop Empty Bars Before First Note", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("target_track_channel", "Target Track Channel Destination", 1.0, 64.0, 1.0, "trk", (56, 189, 248)))
        ),
        "CliReaperExporter" => Box::new(
            GenericDspNodeUi::new("CliReaperExporter", "Cockos REAPER Project (.rpp) Generator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("reaper_version_schema", "REAPER File Schema Compatibility", 0.0, 2.0, 0.0, "schema", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("export_track_colors", "Preserve Track Color Coding & Icons", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("export_pan_envelopes", "Export Volume & Pan Envelopes", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("export_tempo_markers", "Write Dynamic Tempo & Time Signature Markers", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("master_pan_law", "Stereo Panning Law Standard", 0.0, 3.0, 2.0, "law", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("render_stems_inline", "Render Offline DSP Stems with Project", false, (56, 189, 248)))
        ),
        "CliDawprojectExporter" => Box::new(
            GenericDspNodeUi::new("CliDawprojectExporter", "Bitwig/PreSonus DAWproject Universal Container Exporter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("container_compression", "Container Archive Compression", 0.0, 2.0, 0.0, "comp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("embed_audio_stems", "Embed Multitrack Audio Stems", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("include_channel_groups", "Preserve Submix Buses & Track Folders", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("include_midi_controllers", "Export MIDI Controller & CC Mappings", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_khz", "Exported Stems Sampling Frequency", 0.0, 2.0, 1.0, "sr", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("strict_schema_conformance", "Validate Against Official DAWproject JSON Schema", true, (52, 211, 153)))
        ),
        "CliDawprojectImporter" => Box::new(
            GenericDspNodeUi::new("CliDawprojectImporter", "DAWproject Universal Session Container Importer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("import_automation_lanes", "Import Automation Lanes & Curves", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("import_audio_clips", "Import Audio Clips & Waveforms", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("preserve_track_hierarchy", "Preserve Folder Tracks & Group Routing", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("map_instrument_presets", "Map Known Synth & Sampler Presets", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("tempo_map_adoption", "Tempo Map Import Behavior", 0.0, 2.0, 0.0, "policy", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sample_missing_policy", "Missing Audio File Handling", 0.0, 2.0, 1.0, "action", (56, 189, 248)))
        ),
        "CliMidiFileExporter" => Box::new(
            GenericDspNodeUi::new("CliMidiFileExporter", "Standard MIDI File (SMF Type 0/1) Multitrack Exporter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("smf_format_type", "Standard MIDI File Specification Type", 0.0, 1.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ppqn_clock_resolution", "Ticks Per Quarter Note (PPQN) Resolution", 0.0, 3.0, 0.0, "ppqn", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("export_pitch_bend", "Include High-Resolution Pitch Bend", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("export_polyphonic_aftertouch", "Include Polyphonic Aftertouch & MPE", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("export_tempo_track", "Embed Dedicated Tempo & Time Signature Track", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("include_track_names_meta", "Include Track Name & Instrument Meta Events", true, (56, 189, 248)))
        ),
        "CliMidiFileImporter" => Box::new(
            GenericDspNodeUi::new("CliMidiFileImporter", "Standard MIDI File (SMF) Sequence & Note Parser", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("clock_subdivision_filter", "Import Quantization Grid Filter", 0.0, 3.0, 0.0, "grid", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("import_sysex_events", "Parse System Exclusive (SysEx) Messages", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_split_channels_to_tracks", "Split MIDI Channels into Separate Tracks", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("strip_overlapping_notes", "Sanitize & Resolve Overlapping Notes", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transpose_semitones", "Global Pitch Transposition Offset", -48.0, 48.0, 0.0, "st", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("velocity_offset", "Note Velocity Dynamic Offset", -64.0, 64.0, 0.0, "val", (56, 189, 248)))
        ),
        "CliGraphSvgExporter" => Box::new(
            GenericDspNodeUi::new("CliGraphSvgExporter", "Vector SVG DSP Audio Graph Schematic Exporter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("diagram_orientation", "Schematic Layout Flow Direction", 0.0, 2.0, 0.0, "dir", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("color_code_signal_types", "Color-Code Audio vs Modulation Cords", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("render_parameter_values", "Display Parameter Values on Node Blocks", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("include_wire_curvatures", "Render Bézier Curvatures on Patch Cords", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("canvas_scale_factor", "Vector Canvas Render Scale", 0.5, 4.0, 1.0, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("dark_mode_palette", "Use Studio Dark High-Contrast Theme", true, (56, 189, 248)))
        ),
        "CliAudioBenchmarkRunner" => Box::new(
            GenericDspNodeUi::new("CliAudioBenchmarkRunner", "Audio Graph Throughput Benchmark Suite & Latency Profiler", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("benchmark_block_sizes", "Buffer Size Evaluation Range", 0.0, 3.0, 0.0, "range", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("iterations_per_block", "Measured Runs Per Block Size", 1.0, 20.0, 5.0, "runs", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("warmup_iterations", "Unmeasured Warmup Iterations", 0.0, 5.0, 1.0, "runs", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("test_duration_frames", "Total Audio Frames Processed Per Run", 44100.0, 441000.0, 220500.0, "frames", (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("output_format_json", "Emit Machine-Readable JSON Telemetry Report", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enforce_realtime_factor_pass", "Assert Realtime Factor > 1.0 (Pass/Fail)", true, (56, 189, 248)))
        ),
        "CliScriptTestRunner" => Box::new(
            GenericDspNodeUi::new("CliScriptTestRunner", "Automated Headless Lua Script Unit Test Suite Runner", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_test_runtime_ms", "Per-Test Timeout Watchdog", 50.0, 10000.0, 1000.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("halt_on_first_failure", "Halt Test Suite Immediately on Failure", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mock_sample_rate", "Simulated Audio Sampling Frequency", 0.0, 2.0, 1.0, "sr", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mock_audio_block_size", "Simulated Audio Buffer Block Size", 0.0, 3.0, 1.0, "block", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("coverage_instrumentation", "Record Statement & Branch Code Coverage", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("detailed_stack_traces", "Print Detailed Error Callstacks & Dumps", true, (56, 189, 248)))
        ),
        "CliScriptReplHarness" => Box::new(
            GenericDspNodeUi::new("CliScriptReplHarness", "Interactive Lua Read-Eval-Print Loop & Live Code Harness", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("execution_timeout_ms", "Interactive Command Timeout Budget", 10.0, 2000.0, 200.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("persistent_repl_state", "Preserve Global Variables Across Commands", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("auto_inspect_return_tables", "Auto-Format & Pretty-Print Return Tables", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("echo_audio_sample_output", "Audition Computed Audio Buffer Samples", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("syntax_highlighting_colors", "Enable ANSI Terminal Syntax Highlighting", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("history_retention_lines", "Command Line History Retention Limit", 100.0, 5000.0, 1000.0, "lines", (56, 189, 248)))
        ),
        "CliScriptSecurityAuditor" => Box::new(
            GenericDspNodeUi::new("CliScriptSecurityAuditor", "Static Lua AST Security Scanner & Sandbox Verifier", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("sandbox_security_level", "Sandbox Enforcement Security Profile", 0.0, 2.0, 0.0, "level", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("detect_infinite_loops", "Detect Unbounded While/For Loops via AST", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("flag_dangerous_syscalls", "Flag Forbidden OS Exec & IO Calls", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("ban_global_environment_writes", "Block Global _G Environment Pollution", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_linear("memory_quota_limit_kb", "Script Memory Allocation Quota Ceiling", 128.0, 32768.0, 2048.0, "KB", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("emit_sarif_vulnerability_report", "Generate SARIF Security Vulnerability Report", false, (56, 189, 248)))
        ),
        "CliScriptFormatter" => Box::new(
            GenericDspNodeUi::new("CliScriptFormatter", "Automated Lua Source Code AST Formatter & Beautifier", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("indentation_style", "Code Indentation Style Preference", 0.0, 2.0, 0.0, "indent", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("column_width_wrap", "Maximum Code Line Column Wrap Limit", 60.0, 140.0, 100.0, "cols", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("align_table_key_values", "Align Table Key-Value Assignment Operators", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("strip_trailing_whitespace", "Strip Trailing Whitespace Characters", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("quote_style_preference", "String Literal Quote Preference", 0.0, 1.0, 0.0, "quotes", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("insert_final_newline", "Ensure Clean Trailing Final Newline", true, (56, 189, 248)))
        ),
        "CliScriptLinter" => Box::new(
            GenericDspNodeUi::new("CliScriptLinter", "Real-Time Lua AST Syntax Linter & Diagnostics Analyzer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("warn_on_unused_variables", "Warn on Unused Local Variables & Parameters", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("warn_on_global_definitions", "Warn on Implicit Global Variable Creation", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("warn_on_shadowed_locals", "Warn on Variable Shadowing Across Scopes", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("enforce_type_annotations", "Enforce EmmyLua / Teal Type Annotations", false, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("max_cyclomatic_complexity", "Cyclomatic Complexity Warning Threshold", 5.0, 30.0, 12.0, "cx", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("report_format_standard", "Linter Diagnostics Output Format", 0.0, 2.0, 0.0, "fmt", (56, 189, 248)))
        ),
        "CliScriptMinifier" => Box::new(
            GenericDspNodeUi::new("CliScriptMinifier", "Production Lua AST Code Minifier & Comment Stripper", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("strip_all_comments", "Strip All Source Comments & Docstrings", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("strip_whitespace_and_newlines", "Collapse Whitespace to Single Line", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("mangle_local_identifiers", "Mangle Local Variable & Function Names", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("preserve_exported_api_symbols", "Preserve Public Exported Module Symbols", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("inline_constant_expressions", "Evaluate & Inline Constant Expressions", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_bytecode_compression", "Binary Bytecode Output Format", 0.0, 2.0, 0.0, "fmt", (56, 189, 248)))
        ),
        "CliScriptDocGenerator" => Box::new(
            GenericDspNodeUi::new("CliScriptDocGenerator", "EmmyLua / LDoc Markdown Documentation Generator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("output_markdown_format", "Output Markdown Dialect & Theme", 0.0, 2.0, 0.0, "fmt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("include_private_functions", "Document Internal Private Module Functions", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("extract_parameter_type_tables", "Generate Structured Parameter Tables", true, (52, 211, 153)))
                .with_param(DspParamDescriptor::new_bool("generate_usage_code_examples", "Include Interactive Usage Code Examples", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("include_toc_navigation", "Generate Table of Contents Navigation", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("sort_alphabetically", "Sort Functions Alphabetically", true, (56, 189, 248)))
        ),
        "AudioWatermarkEmbedder" => Box::new(
            GenericDspNodeUi::new("AudioWatermarkEmbedder", "Spread-Spectrum Audio Steganography Encoder & Metadata Watermarker", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("carrier_frequency_band", "Carrier Frequency Sub-Band", 0.0, 3.0, 0.0, "band", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("watermark_payload_bytes", "Watermark Payload Size", 16.0, 256.0, 64.0, "bytes", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("spread_spectrum_chip_rate", "DSSS Modulation Chip Rate", 100.0, 5000.0, 1000.0, "chips/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("embedding_strength_db", "Embedding Depth & Gain", -48.0, -12.0, -24.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("cryptographic_salt_nonce", "Cryptographic Salt Nonce", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("psychoacoustic_masking_guard", "Dynamic Auditory Masking Guard", true, (14, 165, 233)))
        ),
        "AudioWatermarkExtractor" => Box::new(
            GenericDspNodeUi::new("AudioWatermarkExtractor", "Inaudible Spread-Spectrum Watermark Detector & Correlator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("detection_sensitivity", "Correlation Detection Sensitivity", 0.1, 1.0, 0.75, "ratio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("correlation_window_size", "Cross-Correlation Window Size", 0.0, 3.0, 2.0, "win", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("ber_tolerance_threshold", "Bit Error Rate (BER) Tolerance", 0.01, 0.20, 0.05, "BER", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cross_correlation_mode", "Correlator Receiver Mode", 0.0, 2.0, 0.0, "mode", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("validate_crypto_signature", "Verify Ed25519 Cryptographic Signature", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("error_correction_reed_solomon", "Reed-Solomon Error Correction", true, (14, 165, 233)))
        ),
        "WaveformPngExporter" => Box::new(
            GenericDspNodeUi::new("WaveformPngExporter", "Deterministic Multi-Channel Audio Waveform PNG Generator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("image_width_pixels", "Rendered Image Width", 256.0, 8192.0, 1920.0, "px", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("image_height_pixels", "Rendered Image Height", 64.0, 2160.0, 480.0, "px", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("color_theme_palette", "Color Theme & Gradient Palette", 0.0, 3.0, 0.0, "theme", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("render_rms_energy_fill", "Render RMS Energy Fill Gradient", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("render_peak_outline", "Draw 1px Anti-Aliased Peak Line", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("transparent_background", "Transparent Alpha Background Channel", true, (14, 165, 233)))
        ),
        "SpectrogramPngExporter" => Box::new(
            GenericDspNodeUi::new("SpectrogramPngExporter", "High-Resolution STFT Spectral Heatmap PNG Visualizer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("fft_window_length", "FFT Analysis Window Size", 0.0, 4.0, 2.0, "win", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("frequency_scale", "Vertical Frequency Mapping Scale", 0.0, 2.0, 0.0, "scale", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("color_colormap", "Heatmap Energy Colormap", 0.0, 3.0, 0.0, "cmap", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("dynamic_range_db", "Display Dynamic Range Floor", 30.0, 120.0, 90.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("temporal_smoothing_factor", "Temporal Smoothing Filter Factor", 0.0, 0.95, 0.2, "fact", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("render_harmonic_frequency_grid", "Overlay Musical Pitch Grid Lines", true, (14, 165, 233)))
        ),
        "PianoRollPngExporter" => Box::new(
            GenericDspNodeUi::new("PianoRollPngExporter", "Multi-Track MIDI Piano Roll Sequence PNG Visualizer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("quantize_grid_view", "Background Beat Grid Subdivision", 0.0, 3.0, 0.0, "grid", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("key_range_min_note", "Minimum Visible Note Pitch", 0.0, 127.0, 24.0, "midi", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("key_range_max_note", "Maximum Visible Note Pitch", 0.0, 127.0, 96.0, "midi", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("velocity_alpha_shading", "Velocity-Based Opacity & Shading", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("render_pitchbend_overlays", "Render Pitch Bend Curve Splines", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("track_color_mode", "Track Color Assignment Scheme", 0.0, 2.0, 0.0, "col", (14, 165, 233)))
        ),
        "ProjectLayoutPdfExporter" => Box::new(
            GenericDspNodeUi::new("ProjectLayoutPdfExporter", "Vector PDF Session Routing Schematic & Architecture Exporter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("paper_page_format", "Target PDF Page Dimensions", 0.0, 3.0, 1.0, "fmt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("routing_cord_style", "Routing Patch Cord Vector Style", 0.0, 2.0, 1.0, "cord", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("include_sidechain_edges", "Include Auxiliary Sidechain Edges", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("include_plugin_parameter_summaries", "Display Key Plugin Parameter Values", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vector_color_palette", "PDF Architectural Color Theme", 0.0, 2.0, 0.0, "pal", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("group_busses_into_clusters", "Cluster Submix Busses & Groups", true, (14, 165, 233)))
        ),
        "SessionNotesPdfExporter" => Box::new(
            GenericDspNodeUi::new("SessionNotesPdfExporter", "Engineering Session Notes & Track Credits PDF Baker", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("document_page_layout", "Document Template & Styling", 0.0, 3.0, 0.0, "lay", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("include_git_commit_digest", "Include Git Revision Digest", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("include_stem_loudness_readouts", "Tabulate Stem Integrated LUFS & Peaks", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("embed_custom_studio_logo", "Embed Custom Studio Logo Header", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("include_musician_credits_table", "Include Performer & Engineer Credits", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("pdf_metadata_encryption", "PDF Read-Only Permission Encryption", false, (14, 165, 233)))
        ),
        "ProjectAes256Encryptor" => Box::new(
            GenericDspNodeUi::new("ProjectAes256Encryptor", "Zero-Knowledge AES-256 GCM Session Encryption & Cryptographer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("key_derivation_function", "Key Derivation Function (KDF)", 0.0, 2.0, 0.0, "kdf", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("kdf_iteration_cost", "KDF Iteration & Time Cost", 1000.0, 1000000.0, 65536.0, "iters", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cipher_block_mode", "Symmetric Cipher Mode", 0.0, 1.0, 0.0, "cipher", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("encrypt_raw_audio_stems", "Encrypt Audio Stem Waveforms", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("include_integrity_checksum", "Embed Blake3 Merkle Root Checksum", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("wipe_plaintext_after_crypt", "Securely Shred Plaintext Cache Files", false, (14, 165, 233)))
        ),
        "ProjectAes256Decryptor" => Box::new(
            GenericDspNodeUi::new("ProjectAes256Decryptor", "Zero-Knowledge AES-256 Session Decryption & Authentication Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("memory_unlock_duration_seconds", "In-Memory Key Cache Timeout", 30.0, 3600.0, 300.0, "sec", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("integrity_check_strictness", "Integrity Check Severity", 0.0, 2.0, 0.0, "str", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("decrypt_to_ram_disk_only", "Mount Audio Assets in RAM Disk Only", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("cache_decryption_keys_in_secure_enclave", "Store Keys in OS Secure Enclave", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_lock_on_daw_idle", "Auto-Lock Container When DAW Idles", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("audit_log_access_events", "Log Timestamped Decryption Events", true, (14, 165, 233)))
        ),
        "GitChangeAttributor" => Box::new(
            GenericDspNodeUi::new("GitChangeAttributor", "Per-Track Git Micro-Commit Blame & Acoustic Change History Analyzer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("blame_granularity_mode", "Attribution Granularity Level", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("history_depth_commits", "Commit DAG History Search Depth", 5.0, 500.0, 50.0, "commits", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("author_filter_selection", "Author Attribution Filter", 0.0, 2.0, 0.0, "auth", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("highlight_uncommitted_working_changes", "Highlight Working Tree Modifications", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("correlate_acoustic_loudness_delta", "Correlate LUFS Loudness Delta", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("cache_git_tree_in_memory", "Cache Commit DAG Tree in Memory", true, (14, 165, 233)))
        ),
        "TomlConflictResolver" => Box::new(
            GenericDspNodeUi::new("TomlConflictResolver", "Three-Way Project AST Conflict Resolution & Merge Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("merge_strategy_heuristic", "Conflict Resolution Heuristic", 0.0, 3.0, 0.0, "strat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("automation_curve_collision_handling", "Automation Collision Behavior", 0.0, 2.0, 0.0, "coll", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("preserve_unique_clip_uuid", "Regenerate Duplicate Clip UUIDs", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("backup_conflicting_project_file", "Generate Pre-Merge .bak Archive", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_resolve_non_overlapping_tracks", "Auto-Accept Non-Overlapping Tracks", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("validate_merged_dsp_graph_integrity", "Verify DSP Graph Acyclicity", true, (14, 165, 233)))
        ),
        "VideoMetadataExporter" => Box::new(
            GenericDspNodeUi::new("VideoMetadataExporter", "Stems Video Metadata & Social Media Chapter Marker Builder", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("metadata_output_target", "Metadata Target Platform", 0.0, 3.0, 0.0, "tgt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("timecode_format_display", "Timecode Display Format", 0.0, 3.0, 0.0, "tc", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("minimum_marker_interval_seconds", "Minimum Chapter Gap Threshold", 2.0, 60.0, 10.0, "sec", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("include_lyrics_cues_in_chapters", "Include Vocal Cue Subtitles", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("include_social_media_tags", "Include Social Hashtags & Credits", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("url_encode_output_text", "URL-Encode Output Text", false, (14, 165, 233)))
        ),
        "LuaBytecodeCompiler" => Box::new(
            GenericDspNodeUi::new("LuaBytecodeCompiler", "Ahead-Of-Time Lua Script Bytecode Compiler & Cache Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_bytecode_format", "Target Lua Bytecode Format", 0.0, 2.0, 1.0, "fmt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("optimization_pass_level", "Optimization Pipeline Level", 0.0, 3.0, 2.0, "level", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("strip_debug_symbol_names", "Strip Local Debug Names & Line Numbers", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_constant_folding", "Evaluate Constant Math Expressions", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("cache_compiled_bytecode_to_disk", "Persist Bytecode Cache on Disk", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("verify_bytecode_safety_verifier", "Run Static Bytecode Safety Verifier", true, (14, 165, 233)))
        ),
        "LuaAstLinter" => Box::new(
            GenericDspNodeUi::new("LuaAstLinter", "Static AST Diagnostics, Linting, and Type Checking Engine for Lua Scripts", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("linting_strictness_level", "Real-Time Audio Linting Strictness", 0.0, 2.0, 0.0, "strict", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("flag_implicit_global_assignments", "Reject Implicit Global Variables", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("forbid_runtime_table_allocations", "Forbid Table Allocations in Audio Loop", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("check_dsp_parameter_range_bounds", "Verify Parameter Bounds & Clamping", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_reported_lint_diagnostics", "Maximum Diagnostic Issues Displayed", 10.0, 200.0, 50.0, "issues", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("auto_format_quick_fix_suggestions", "Provide Automated Quick-Fix Patches", true, (14, 165, 233)))
        ),
        "LuaForeignFunctionBridge" => Box::new(
            GenericDspNodeUi::new("LuaForeignFunctionBridge", "High-Performance C/FFI & Rust Binding Bridge for External Lua DSP Extensions", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("ffi_sandbox_isolation_policy", "Native Library Isolation Policy", 0.0, 2.0, 0.0, "pol", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("buffer_memory_sharing_mode", "Audio Buffer Interop Memory Mode", 0.0, 2.0, 0.0, "buf", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_simultaneous_c_function_calls", "Maximum FFI Calls Per Block", 16.0, 1024.0, 256.0, "calls", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enforce_simd_alignment_32byte", "Enforce 32-Byte AVX SIMD Alignment", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("panic_recovery_catch_unwind", "Catch Native Panics via Unwind", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("log_ffi_execution_timing_us", "Profile FFI Call Latency in Microseconds", false, (14, 165, 233)))
        ),
        "LuaMemoryWatchdog" => Box::new(
            GenericDspNodeUi::new("LuaMemoryWatchdog", "Real-Time Memory Allocation Watchdog & GC Pause Budget Profiler for Audio Thread Lua", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_audio_thread_heap_kb", "Audio Thread Maximum Heap Size", 64.0, 8192.0, 512.0, "KB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gc_step_budget_microseconds", "Garbage Collector Step Pause Budget", 5.0, 500.0, 50.0, "us", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("heap_overflow_action", "Heap Quota Exceeded Policy", 0.0, 3.0, 0.0, "act", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("realtime_allocation_sentinel", "Intercept Audio Thread Heap Allocations", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("incremental_gc_pacing", "Paced Incremental GC Scheduling", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("record_heap_growth_telemetry", "Record Heap Allocation Telemetry", true, (14, 165, 233)))
        ),
        "LuaBytecodeDisassembler" => Box::new(
            GenericDspNodeUi::new("LuaBytecodeDisassembler", "Low-Level Lua VM Opcode Inspector & Register Allocation Analyzer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("disassembly_view_format", "Disassembly Presentation Format", 0.0, 3.0, 0.0, "view", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("highlight_expensive_opcodes", "Highlight Metamethod & Table Lookups", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("show_register_allocation_table", "Display Register Allocation Map", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("track_constant_pool_size", "Inspect Literal Constant Pool Table", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_disassembled_lines", "Maximum Output Listing Lines", 50.0, 2000.0, 500.0, "lines", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("export_cfg_mermaid_diagram", "Export Flow Graph as Mermaid Markdown", false, (14, 165, 233)))
        ),
        "LuaScriptMergeDetector" => Box::new(
            GenericDspNodeUi::new("LuaScriptMergeDetector", "Granular AST Difference & Collision Detector for Collaborative Lua Scripts", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("diff_comparison_mode", "Structural AST Diff Mode", 0.0, 2.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("ignore_whitespace_and_formatting", "Ignore Whitespace & Comment Formatting", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("detect_renamed_local_identifiers", "Detect Renamed Local Variables", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("similarity_matching_threshold", "Fuzzy Function Similarity Match", 0.5, 1.0, 0.85, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("highlight_audio_parameter_modifications", "Highlight DSP Parameter Changes", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("generate_collaborative_patch_file", "Generate Semantic AST Patch File", true, (14, 165, 233)))
        ),
        "SessionSnapshotDiffViewer" => Box::new(
            GenericDspNodeUi::new("SessionSnapshotDiffViewer", "Deterministic Git Session Tree Diff & Parameter Delta Inspector", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("diff_granularity_mode", "Structural AST Diff Granularity", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("compare_target_revision", "Baseline Comparison Revision", 0.0, 3.0, 0.0, "rev", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("parameter_drift_threshold", "Parameter Drift Delta Threshold", 0.001, 0.5, 0.01, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("ignore_pan_drift_below_threshold", "Ignore Sub-Threshold Pan Drift", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("highlight_routing_mutations", "Highlight Routing Matrix Mutations", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("export_diff_patch_markdown", "Export Diff Report as Markdown", false, (14, 165, 233)))
        ),
        "ProjectTreeDependencyGraph" => Box::new(
            GenericDspNodeUi::new("ProjectTreeDependencyGraph", "Audio Sample & External Asset Dependency Tree Inspector", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("asset_status_filter", "Asset Filter Criteria", 0.0, 3.0, 0.0, "filt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hash_verification_algorithm", "Integrity Checksum Hash", 0.0, 2.0, 0.0, "hash", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("auto_bundle_external_assets", "Auto-Bundle External Assets to Project Dir", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("purge_unreferenced_sample_clips", "Purge Unused Sample Clips from RAM", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_search_depth_levels", "Directory Search Depth", 1.0, 16.0, 6.0, "levels", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("quarantine_corrupt_files", "Quarantine Corrupted Audio Files", true, (14, 165, 233)))
        ),
        "SampleRateResamplingEngine" => Box::new(
            GenericDspNodeUi::new("SampleRateResamplingEngine", "Bandlimited Polyphase FIR Sinc Resampling & Quality Converter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_sample_rate", "Target Output Sample Rate", 0.0, 4.0, 1.0, "rate", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("polyphase_filter_quality", "Polyphase FIR Filter Quality", 0.0, 3.0, 0.0, "qual", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stopband_attenuation_db", "Stopband Rejection Attenuation", 60.0, 180.0, 144.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("anti_aliasing_cutoff_ratio", "Anti-Aliasing Nyquist Cutoff", 0.85, 0.99, 0.95, "nyq", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("linear_phase_steepness", "Linear-Phase Symmetric FIR Response", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("steep_transient_preservation", "Preserve Sharp Transient Onsets", true, (14, 165, 233)))
        ),
        "MultichannelStemAligner" => Box::new(
            GenericDspNodeUi::new("MultichannelStemAligner", "Cross-Correlation Sub-Sample Phase & Delay Stem Calibrator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("reference_stem_channel", "Master Reference Channel", 0.0, 3.0, 0.0, "ch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_search_window_ms", "Correlation Search Window", 1.0, 100.0, 20.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("sub_sample_fir_interpolation", "Sub-Sample Fractional Delay FIR", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("polarity_inversion_auto_detect", "Auto-Detect Polarity Inversion", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("correlation_metric_confidence", "Minimum Correlation Confidence", 0.5, 1.0, 0.85, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("spectral_band_weighting", "Spectral Correlation Band Filter", 0.0, 2.0, 0.0, "band", (14, 165, 233)))
        ),
        "MidiSysExMessageRouter" => Box::new(
            GenericDspNodeUi::new("MidiSysExMessageRouter", "System Exclusive MIDI Hex Parser & Hardware Librarian", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("manufacturer_id_filter", "Manufacturer SysEx Filter", 0.0, 5.0, 5.0, "mfg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sysex_buffer_packet_size", "SysEx Transfer Packet Size", 128.0, 65536.0, 4096.0, "bytes", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transmit_pacing_delay_ms", "Inter-Packet Transmission Delay", 1.0, 50.0, 10.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("checksum_verification_strict", "Strict Checksum Verification", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_handshake_device_query", "Auto-Query Device Identity", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("log_sysex_dumps_to_disk", "Log Raw Hex Dumps to Disk", false, (14, 165, 233)))
        ),
        "TransientPhaseAligner" => Box::new(
            GenericDspNodeUi::new("TransientPhaseAligner", "Multi-Microphone Acoustic Transient Phase Correlator & Micro-Delay", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("phase_correlation_threshold", "Minimum Phase Correlation Target", 0.2, 1.0, 0.85, "corr", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("maximum_delay_window_ms", "Correlation Search Time Window", 0.5, 30.0, 10.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sub_sample_fir_order", "Fractional Sinc Interpolation Order", 0.0, 2.0, 1.0, "order", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("phase_polarity_inversion", "Channel Polarity Management", 0.0, 2.0, 0.0, "pol", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("spectral_focus_band", "Correlation Spectral Focus Band", 0.0, 2.0, 0.0, "band", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_realtime_correlation_stream", "Continuous Real-Time Correlation Display", true, (14, 165, 233)))
        ),
        "StereoPhaseCorrelationMeter" => Box::new(
            GenericDspNodeUi::new("StereoPhaseCorrelationMeter", "Real-Time Lissajous Vectorscope & Polar Stereo Correlation HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("integration_ballistics_speed", "Meter Ballistics Integration Speed", 0.0, 3.0, 1.0, "speed", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vectorscope_polar_density", "Vectorscope Polar Trace Density", 100.0, 4096.0, 1024.0, "pts", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase_alarm_threshold", "Out-of-Phase Warning Alarm Threshold", -1.0, 0.5, 0.0, "corr", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("mono_cancellation_warning", "Audible Mono Cancellation Detector", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("frequency_split_correlation", "Multi-Band Phase Correlation Readouts", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("vectorscope_phosphor_glow_decay", "Phosphor Display Persistence Decay", 0.1, 2.0, 0.45, "s", (14, 165, 233)))
        ),
        "MicrotonalMtsEspBroadcast" => Box::new(
            GenericDspNodeUi::new("MicrotonalMtsEspBroadcast", "MTS-ESP Real-Time Microtonal Tuning Master Broadcaster & Hub", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("mts_tuning_table_preset", "Master Microtonal Temperament", 0.0, 4.0, 0.0, "preset", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("concert_tuning_reference_hz", "Concert Pitch A4 Master Reference", 415.0, 466.0, 440.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("broadcast_interval_packets_sec", "MTS Broadcast Update Frequency", 1.0, 60.0, 10.0, "pkt/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_bend_range_channels", "MTS Pitch Bend Channel Range", 1.0, 16.0, 16.0, "channels", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_remap_non_mts_plugins", "Fallback Pitch-Bend Emulation for Non-MTS", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("log_tuning_changes_to_console", "Log Tuning Updates to Debug Console", false, (14, 165, 233)))
        ),
        "OfflineLufsBatchNormalizer" => Box::new(
            GenericDspNodeUi::new("OfflineLufsBatchNormalizer", "Multi-Threaded Offline Stem Loudness Batch Normalizer & Conformer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("batch_target_integrated_lufs", "Target Integrated LUFS Loudness", -30.0, -8.0, -14.0, "LUFS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("batch_max_true_peak_ceiling", "Ceiling True-Peak Intersample Limit", -3.0, 0.0, -1.0, "dBFS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("loudness_compliance_standard", "Loudness Specification Standard", 0.0, 3.0, 2.0, "std", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("worker_thread_pool_concurrency", "Batch Worker Thread Pool Size", 1.0, 32.0, 8.0, "threads", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("preserve_relative_track_dynamics", "Preserve Relative Album Dynamics", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("generate_compliance_csv_report", "Export Detailed CSV Loudness Report", true, (14, 165, 233)))
        ),
        "SessionCrashRecoveryVault" => Box::new(
            GenericDspNodeUi::new("SessionCrashRecoveryVault", "Deterministic Write-Ahead Logging (WAL) & Auto-Save Session Vault", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("wal_checkpoint_frequency_seconds", "Write-Ahead Log Delta Frequency", 5.0, 300.0, 30.0, "sec", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_recovery_snapshots_retained", "Rolling Recovery Snapshots Retained", 3.0, 50.0, 10.0, "snapshots", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("compression_algorithm", "Snapshot Payload Compression", 0.0, 2.0, 0.0, "codec", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("background_disk_io_priority", "Background Journal I/O Priority", 0.0, 2.0, 1.0, "prio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_verify_snapshot_checksums", "Cryptographic Blake3 Checksum Verification", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("quarantine_partial_corrupted_deltas", "Quarantine Incomplete WAL Deltas", true, (14, 165, 233)))
        ),
        "AudioThreadJitterGuard" => Box::new(
            GenericDspNodeUi::new("AudioThreadJitterGuard", "Hardware Performance Counter & Audio Thread Jitter Sentinel", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("jitter_warning_threshold_microseconds", "Jitter Warning Threshold", 50.0, 5000.0, 500.0, "us", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sample_window_evaluation_blocks", "Sliding Diagnostic Evaluation Window", 10.0, 1000.0, 100.0, "blocks", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("os_thread_priority_policy", "Operating System Thread Priority", 0.0, 2.0, 0.0, "prio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("alert_sound_notification", "Audible Audio Glitch Beep Alert", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("record_latency_histogram_log", "Generate Latency Histogram Log", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("lock_memory_working_set_ram", "Lock Audio Memory in RAM (mlock)", true, (14, 165, 233)))
        ),
        "PipeOrganWindchest" => Box::new(
            GenericDspNodeUi::new("PipeOrganWindchest", "Pipe Organ Slider Windchest & Bellows Reservoir Dynamic Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wind_reservoir_weight_mm_water", "Static Bellows Pressure Weight", 40.0, 180.0, 75.0, "mmH2O", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("windchest_volume_liters", "Windchest Buffer Air Volume", 20.0, 500.0, 120.0, "L", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pallet_valve_pluck_force_n", "Key Pallet Valve Pluck Resistance", 0.2, 3.0, 0.85, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("full_organ_wind_sag_depth", "Full-Organ Tutti Wind Sag Depth", 0.0, 1.0, 0.35, "sag", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tremulant_pulsation_speed_hz", "Tremulant Flutter Valve Speed", 1.0, 8.0, 4.2, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("tremulant_depth_percent", "Tremulant Flutter Pressure Depth", 0.0, 100.0, 0.0, "%", (14, 165, 233)))
        ),
        "JiJustIntonationBridge" => Box::new(
            GenericDspNodeUi::new("JiJustIntonationBridge", "Harmonic Lattice Just Intonation Microtuning & Commas Bridge", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("prime_limit_harmonic_depth", "Prime Limit Harmonic Depth", 0.0, 3.0, 1.0, "depth", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("syntonic_comma_pumping_mitigation", "Syntonic Comma Drift Mitigation", 0.0, 2.0, 1.0, "mode", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("fundamental_tonic_root_hz", "Tonic Reference Fundamental Root", 20.0, 1000.0, 261.625, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cent_tolerance_magnetism", "Harmonic Integer Magnetism Window", 1.0, 50.0, 18.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tuning_transition_speed_ms", "Microtonal Retuning Glissando Time", 5.0, 500.0, 45.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_mpe_microtonal_pitch_bend", "Transmit Per-Voice MPE Pitch Bend", true, (14, 165, 233)))
        ),
        "AudioTelemetryStreamer" => Box::new(
            GenericDspNodeUi::new("AudioTelemetryStreamer", "Lock-Free Ring-Buffer Audio Telemetry & FFT Visualizer Streamer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("telemetry_fps_refresh_rate", "Telemetry Stream Frame Rate", 0.0, 3.0, 1.0, "fps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("fft_buffer_window_size", "FFT Analysis Window Length", 0.0, 3.0, 1.0, "pts", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("ring_buffer_capacity_kb", "Lock-Free Queue Buffer Capacity", 64.0, 2048.0, 256.0, "KB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("peak_meter_hold_time_ms", "Peak Meter Indicator Hold Time", 100.0, 3000.0, 800.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_phase_vector_stream", "Stream Real-Time Phase Vectorscope", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("drop_frame_on_backpressure", "Drop Frames Under GUI Backpressure", true, (14, 165, 233)))
        ),
        "PolyphonicAudioPitchTracker" => Box::new(
            GenericDspNodeUi::new("PolyphonicAudioPitchTracker", "High-Resolution Polyphonic FFT & YIN Fundamental Estimator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("pitch_detection_sensitivity", "Peak Salience Detection Sensitivity", 0.1, 1.0, 0.65, "sens", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("min_fundamental_hz", "Lowest Analysis Frequency Bound", 20.0, 200.0, 55.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_fundamental_hz", "Highest Analysis Frequency Bound", 500.0, 5000.0, 1760.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("algorithm_mode", "Pitch Estimation Core Engine", 0.0, 3.0, 1.0, "alg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("hysteresis_noise_gate_db", "Silence Threshold Hysteresis", -60.0, -12.0, -36.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("transmit_polyphonic_midi_cv", "Broadcast Transcribed Notes via MIDI CV", true, (14, 165, 233)))
        ),
        "RealtimeLatencyCompensationEngine" => Box::new(
            GenericDspNodeUi::new("RealtimeLatencyCompensationEngine", "Sample-Accurate Parallel Delay Compensation Graph Router", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("lookahead_delay_buffer_samples", "Latency Compensation FIFO Buffer", 0.0, 4096.0, 256.0, "spl", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("compensation_mode", "PDC Graph Routing Topology", 0.0, 2.0, 0.0, "mode", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_acceptable_latency_ms", "Latency Budget Ceiling Limit", 1.0, 100.0, 12.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("anti_comb_phase_alignment", "Phase Coherence Anti-Comb Factor", 0.0, 1.0, 0.95, "align", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("audition_isolated_delay_delta", "Audition Parallel Delay Delta Solo", false, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("hard_realtime_thread_safety", "Audio-Thread Realtime Lock-Free Safety", true, (14, 165, 233)))
        ),
        "AsynchronousSampleRateConverter" => Box::new(
            GenericDspNodeUi::new("AsynchronousSampleRateConverter", "Polyphase Sinc Interpolation Low-Jitter Audio Resampler", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_sample_rate_khz", "Destination Output Sample Rate", 0.0, 4.0, 1.0, "rate", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("anti_aliasing_filter_cutoff_ratio", "Bandwidth Nyquist Cutoff Fraction", 0.85, 0.99, 0.95, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("polyphase_filter_tap_count", "Polyphase FIR Filter Tap Count", 0.0, 3.0, 2.0, "taps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("clock_jitter_attenuation_db", "Asynchronous Clock Jitter Rejection", -140.0, -60.0, -120.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_linear_phase_anti_aliasing", "Symmetric Linear Phase Filtering", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("dynamic_clock_drift_compensation", "Time-Varying Clock Drift Tracking", true, (14, 165, 233)))
        ),
        "MultichannelStemAudioRouter" => Box::new(
            GenericDspNodeUi::new("MultichannelStemAudioRouter", "Matrix Stem Routing, Gain Trimming & Realtime Phase Invert Hub", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("matrix_bus_routing_preset", "Stem Matrix Routing Bus Configuration", 0.0, 3.0, 0.0, "pre", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("channel_gain_trim_master_db", "Master Stem Summing Gain Trim", -24.0, 12.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("channel_balance_pan_spread", "Stereo Matrix Balance & Pan Bias", -1.0, 1.0, 0.0, "bal", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("anti_clip_headroom_padding_db", "Summing Bus Anti-Clip Headroom Margin", 0.0, 12.0, 3.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_phase_invert_channel_left", "Invert Left Channel Signal Polarity", false, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_phase_invert_channel_right", "Invert Right Channel Signal Polarity", false, (14, 165, 233)))
        ),
        "EurorackCvHardwareBridge" => Box::new(
            GenericDspNodeUi::new("EurorackCvHardwareBridge", "Precision DC-Coupled Audio CV/Gate Hardware Interface", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("volts_per_octave_scale", "Voltage Scaling Standard Ratio", 0.5, 2.0, 1.0, "V/oct", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("dc_offset_calibration_mv", "Hardware DAC Output DC Offset Trim", -50.0, 50.0, 0.0, "mV", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("trigger_pulse_length_ms", "Gate-to-Trigger Pulse Width Duration", 0.5, 20.0, 5.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("gate_high_voltage_volts", "Logic High Gate Output Voltage", 2.5, 10.0, 5.0, "V", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("clock_division_ratio", "Master DAW Tempo Clock Division Multiplier", 0.0, 4.0, 2.0, "div", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_anti_jitter_filter", "Low-Pass Jitter Rejection on Modulation CV", true, (14, 165, 233)))
        ),
        "SandboxedPluginHostContainer" => Box::new(
            GenericDspNodeUi::new("SandboxedPluginHostContainer", "Crash-Resilient Sandboxed Plugin Container", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("process_isolation_mode", "Sandbox Process Isolation Architecture", 0.0, 3.0, 1.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("shared_memory_buffer_frames", "IPC Shared Ring-Buffer Frame Capacity", 64.0, 2048.0, 256.0, "frames", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("watchdog_timeout_ms", "Audio Thread Hang Watchdog Timeout", 5.0, 100.0, 20.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("oversampling_factor", "Plugin Wrapper Pre/Post Oversampling", 0.0, 3.0, 0.0, "factor", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bypass_plugin_processing", "Hard Real-Time Plugin Signal Bypass", false, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("freeze_state_on_crash", "Auto-Restore State & Quarantine on Plugin Fault", true, (14, 165, 233)))
        ),
        "MicrotonalScaleQuantizerBridge" => Box::new(
            GenericDspNodeUi::new("MicrotonalScaleQuantizerBridge", "MTS-ESP & Scala Microtonal Scale Quantizer Bridge", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("root_fundamental_hz", "Concert Reference Pitch (A4)", 20.0, 1000.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("scale_generator_interval_cents", "Scale Repetition Period Interval", 50.0, 1500.0, 1200.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("quantize_hysteresis_cents", "Scale Snap Hysteresis Deadband", 0.0, 50.0, 10.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("glide_retune_time_ms", "Temperament Retuning Slew Rate", 0.0, 500.0, 25.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cents_deviation_display", "Real-Time Pitch Deviation Trim", -100.0, 100.0, 0.0, "cents", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("broadcast_mts_esp_master", "Broadcast MTS-ESP Master Tuning Table", true, (14, 165, 233)))
        ),
        "AsynchronousJitterBufferClock" => Box::new(
            GenericDspNodeUi::new("AsynchronousJitterBufferClock", "Low-Jitter Asynchronous Audio Buffer & Clock Synchronizer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_buffer_latency_ms", "Baseline Safety Buffer Latency", 1.0, 50.0, 5.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("clock_drift_correction_ppm", "Clock Drift Resampling Correction", -500.0, 500.0, 0.0, "ppm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("packet_loss_concealment", "Packet Loss Spectral Concealment", 0.0, 1.0, 0.8, "plc", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("adaptive_headroom_padding", "Dynamic Latency Headroom Expansion", 0.5, 10.0, 2.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("buffer_fill_health_ratio", "Current Buffer Level Health", 0.0, 1.0, 0.5, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("mute_on_buffer_underrun", "Mute Audio Stream on Severe Underrun", false, (14, 165, 233)))
        ),
        "AdaptiveMainsHumCanceller" => Box::new(
            GenericDspNodeUi::new("AdaptiveMainsHumCanceller", "Automatic Fundamental-Tracking Mains De-Hummer & Notch Bank", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("pll_fundamental_tracking_range_hz", "Phase-Locked Loop Center Frequency", 45.0, 65.0, 60.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("harmonic_cancellation_depth_db", "Harmonic Notch Filter Cut Depth", 6.0, 60.0, 36.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("attenuated_harmonic_count", "Maximum Cancelled Harmonics Count", 1.0, 16.0, 8.0, "count", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("filter_adaptation_speed_ms", "Adaptive Notch Convergence Speed", 10.0, 1000.0, 150.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mains_freq_mode", "AC Mains Standard Mode", 0.0, 2.0, 0.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("listen_cancelled_hum_delta", "Audition Removed Hum & Buzz Delta", false, (14, 165, 233)))
        ),
        "MasteringPsychoacousticDither" => Box::new(
            GenericDspNodeUi::new("MasteringPsychoacousticDither", "Psychoacoustically Weighted Dither & Noise Shaper", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_bit_depth_bits", "Target Quantization Resolution", 8.0, 24.0, 16.0, "bits", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("dither_amplitude_lsb", "Dither Peak Noise Level", 0.5, 3.0, 1.0, "LSB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_shaping_gain_db", "High-Frequency Noise Lift Gain", 0.0, 18.0, 6.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("noise_shaping_curve_index", "Psychoacoustic Curve Preset", 0.0, 3.0, 0.0, "idx", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_mute_dither_on_digital_black", "Auto-Mute Dither on Digital Silence", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_highpass_dither_filter", "High-Pass Filter Quantization Noise", true, (14, 165, 233)))
        ),
        "StereoPhaseCorrelationAnalyzer" => Box::new(
            GenericDspNodeUi::new("StereoPhaseCorrelationAnalyzer", "Real-Time Goniometer, Correlation Factor & Mono Compatibility Guard", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("correlation_averaging_window_ms", "Correlation Meter Integration Time", 10.0, 1000.0, 200.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("goniometer_display_persistence", "Lissajous Vectorscope Beam Persistence", 0.1, 2.0, 0.8, "pers", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("low_end_mono_sum_threshold_hz", "Mono Bass Sentry Guard Cutoff", 20.0, 250.0, 80.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("anti_phase_alarm_threshold", "Negative Phase Alarm Trigger Level", -1.0, 0.0, -0.3, "corr", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("phase_inversion_left_channel", "Channel Phase Inversion Switch Mode", 0.0, 3.0, 0.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_auto_phase_cancellation_prevention", "Automatic Dynamic Elliptic Mono Sentry", false, (14, 165, 233)))
        ),
        "AiDemucsStemSeparationEngine" => Box::new(
            GenericDspNodeUi::new("AiDemucsStemSeparationEngine", "Deep Neural Hybrid Conv-Transformer 4-Stem Real-Time Isolator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("stem_isolation_drums_db", "Isolated Drum Stem Gain Level", -60.0, 12.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stem_isolation_bass_db", "Isolated Bass Stem Gain Level", -60.0, 12.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stem_isolation_vocals_db", "Isolated Vocal Stem Gain Level", -60.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stem_isolation_other_db", "Isolated Instrumental Residual Gain", -60.0, 12.0, 0.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("cross_stem_leakage_suppression", "Inter-Stem Crosstalk Bleed Suppression", 0.0, 1.0, 0.85, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_hybrid_spectrogram_inference", "Dual Time-Domain & Complex STFT Inference", true, (14, 165, 233)))
        ),
        "NeuralAudioRestorationRepair" => Box::new(
            GenericDspNodeUi::new("NeuralAudioRestorationRepair", "Deep Neural Forensic Waveform De-Click, De-Clip & De-Hum Repair", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("waveform_declip_headroom_db", "Clipped Peak Reconstruction Headroom", 0.0, 18.0, 6.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transient_declick_sensitivity", "Vinyl Scratch & Click Detection Sens", 0.0, 1.0, 0.65, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mains_hum_harmonic_rejection_db", "50/60 Hz Mains Hum Notch Depth", 0.0, 60.0, 36.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spectral_noise_floor_floor_db", "Target Spectral Noise Floor Threshold", -90.0, -20.0, -60.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reconstructed_wave_spectral_blend", "Restored vs Original Audio Wet Blend", 0.0, 1.0, 1.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_adaptive_background_spectral_learning", "Real-Time Adaptive Noise Fingerprint", true, (14, 165, 233)))
        ),
        "StemPhaseAlignmentOptimizer" => Box::new(
            GenericDspNodeUi::new("StemPhaseAlignmentOptimizer", "Sub-Sample Cross-Correlation Multi-Mic Phase Align Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_search_window_ms", "Cross-Correlation Time Search Window", 1.0, 50.0, 15.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sub_sample_sinc_interpolation", "Sinc Interpolation Reconstruction Factor", 4.0, 64.0, 16.0, "taps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("low_frequency_phase_rotation_deg", "Low-Frequency Phase Angle Rotation", -180.0, 180.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("spectral_coherence_weight", "GCC-PHAT Spectral Coherence Weight", 0.0, 1.0, 0.85, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dynamic_polarity_invert_auto", "Auto-Polarity Phase Inversion Check", 0.0, 1.0, 1.0, "auto", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_realtime_comb_filter_suppression", "Active Comb-Filter Resonance Cancellation", true, (14, 165, 233)))
        ),
        "MultitrackPhaseAlignMatrix" => Box::new(
            GenericDspNodeUi::new("MultitrackPhaseAlignMatrix", "N-Channel Multitrack Phase Coherence & Correlation Matrix", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("reference_lead_channel_index", "Master Reference Channel Lead Track", 1.0, 16.0, 1.0, "ch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cross_correlation_precision_mode", "Phase Delay Detection Algorithm Mode", 0.0, 2.0, 1.0, "mode", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("maximum_alignment_delay_samples", "Max Delay Compensation Buffer Depth", 0.0, 2048.0, 256.0, "smp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stereo_mono_folddown_guard_ratio", "Mono Compatibility Correlation Guard", 0.0, 1.0, 0.9, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("allpass_phase_shift_slope_deg", "Continuous Phase Angle Rotation", -180.0, 180.0, 0.0, "deg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_automatic_phase_lock_tracking", "Continuous Real-Time Phase Lock Tracking", true, (14, 165, 233)))
        ),
        "AnalogTapeHeadAzimuthAligner" => Box::new(
            GenericDspNodeUi::new("AnalogTapeHeadAzimuthAligner", "Analog Tape Head Azimuth & Phase Jitter Aligner", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("azimuth_skew_delay_samples", "Sub-Sample Azimuth Skew Correction", -128.0, 128.0, 0.0, "smp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_phase_rotation_deg", "High-Frequency Allpass Phase Rotation", -180.0, 180.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tape_weave_jitter_damping_ms", "Dynamic Tape Weave Tracking Damping", 1.0, 50.0, 10.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("correlation_threshold_alarm", "Mono Phase Correlation Guard Threshold", -1.0, 1.0, 0.8, "corr", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mono_sum_gain_trim_db", "Mono Folddown Sum Audition Trim", -12.0, 6.0, 0.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_auto_azimuth_phase_lock", "Continuous Cross-Correlation Phase Lock", true, (14, 165, 233)))
        ),
        "MultichannelSpeakerCalibrationMatrix" => Box::new(
            GenericDspNodeUi::new("MultichannelSpeakerCalibrationMatrix", "Multichannel Speaker Delay & Gain Calibrator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("channel_gain_trim_db", "Selected Channel Master Gain Trim", -24.0, 12.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("speaker_distance_delay_ms", "Physical Speaker Distance Delay Offset", 0.0, 50.0, 0.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("subwoofer_crossover_frequency_hz", "Bass Management Subwoofer Crossover", 40.0, 160.0, 80.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("selected_channel_target_index", "Active Target Speaker Channel Index", 1.0, 32.0, 1.0, "ch", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pink_noise_test_generator_gain_db", "Reference SPL Pink Noise Level", -60.0, 0.0, -20.0, "dBFS", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_channel_phase_inversion", "Invert Acoustic Signal Phase (180 deg)", false, (14, 165, 233)))
        ),
        "MultichannelSpeakerPhaseAlignmentUtility" => Box::new(
            GenericDspNodeUi::new("MultichannelSpeakerPhaseAlignmentUtility", "Multichannel Group Delay & Phase Align Precision Tool", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("subwoofer_crossover_frequency_hz", "Subwoofer Acoustic Crossover Frequency", 40.0, 250.0, 80.0, "Hz", (148, 163, 184)))
                .with_param(DspParamDescriptor::new_linear("subwoofer_fractional_delay_ms", "Fractional Group Alignment Delay", 0.0, 50.0, 4.2, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("allpass_phase_rotation_angle_deg", "All-Pass Continuous Phase Rotation", -180.0, 180.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("subwoofer_level_trim_db", "Subwoofer Channel Level Calibration", -24.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("phase_correlation_metering_window_ms", "Phase Correlation Metering Window", 10.0, 500.0, 100.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_sub_polarity_inversion", "180 Degree Polarity Inversion", false, (34, 197, 94)))
        ),
        "SubharmonicSubwooferCrossoverAlignment" => Box::new(
            GenericDspNodeUi::new("SubharmonicSubwooferCrossoverAlignment", "Sub-Bass Phase Coherence & Acoustic Delay Alignment", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("linkwitz_riley_crossover_hz", "Subwoofer Linkwitz-Riley Split Cutoff", 40.0, 240.0, 80.0, "Hz", (148, 163, 184)))
                .with_param(DspParamDescriptor::new_linear("room_mode_anti_notch_hz", "Standing Room Wave Anti-Resonant Notch", 25.0, 180.0, 52.0, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("subwoofer_delay_offset_ms", "Subwoofer Physical Center Alignment Delay", 0.0, 50.0, 5.2, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sub_satellite_phase_angle_deg", "Continuous All-Pass Phase Rotation", -180.0, 180.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("room_mode_notch_depth_db", "Room Resonance Attenuation Depth", -36.0, 0.0, -12.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_sub_bass_mono_summing", "Sub-Bass Mono Summation Elliptical Filter", true, (34, 197, 94)))
        ),
        "StereoCorrelationPhaseVectorScopeUtility" => Box::new(
            GenericDspNodeUi::new("StereoCorrelationPhaseVectorScopeUtility", "Stereo Correlation & Goniometer Vector Scope Utility", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("correlation_averaging_window_ms", "Phase Correlation Time Constant", 10.0, 1000.0, 200.0, "ms", (148, 163, 184)))
                .with_param(DspParamDescriptor::new_linear("stereo_balance_trim_db", "Left/Right Channel Balance Trim", -12.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mid_side_ratio_monitor_db", "Mid vs Side Energy Ratio Offset", -18.0, 18.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mono_compatibility_filter_hz", "Mono Low-End Elliptical Cutoff", 20.0, 300.0, 90.0, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("phase_inversion_switch_mode", "Inter-Channel Phase Inversion Mode", 0.0, 3.0, 0.0, "mode", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_out_of_phase_warning_flag", "Out-Of-Phase Cancellation Alert", true, (34, 197, 94)))
        ),
        "ParametricGoniometerPhaseCorrelator" => Box::new(
            GenericDspNodeUi::new("ParametricGoniometerPhaseCorrelator", "Precision Goniometer & Stereo Phase Correlator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("correlation_integration_window_ms", "Correlation Meter Ballistics Time", 10.0, 1000.0, 300.0, "ms", (148, 163, 184)))
                .with_param(DspParamDescriptor::new_linear("lissajous_vectorscope_decay_speed", "Goniometer Beam Persistence Decay", 0.05, 1.0, 0.35, "decay", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mid_side_stereo_balance_trim_db", "Mid vs Side Channel Level Trim", -12.0, 12.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mono_summing_safety_attenuation_db", "Mono Foldback Attenuation Margin", -6.0, 0.0, -3.0, "dB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("spectral_correlation_split_hz", "Low-Band Mono Crossover Frequency", 20.0, 500.0, 140.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("enable_low_frequency_mono_fold", "Low Frequency Mono Folding", true, (34, 197, 94)))
        ),
        "MasteringTruePeakDitherNoiseShaper" => Box::new(
            GenericDspNodeUi::new("MasteringTruePeakDitherNoiseShaper", "Mastering Psychoacoustic Noise-Shaped Dither", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_bit_depth_resolution", "Target Output Bit-Depth Resolution", 8.0, 24.0, 16.0, "bits", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("dither_noise_amplitude_lsb", "TPDF Dither Noise Peak Amplitude", 0.5, 3.0, 1.0, "LSB", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("noise_shaping_curve_order", "Psychoacoustic Noise Shaping Filter Order", 1.0, 9.0, 5.0, "order", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_hf_curve_aggressiveness", "Ultra-High Frequency Noise Curve Aggressiveness", 0.0, 1.0, 0.75, "curve", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("auto_blackout_silence_threshold_db", "Auto-Blackout Silence Mute Threshold", -140.0, -80.0, -100.0, "dB", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_inter_sample_clip_protection", "Inter-Sample Quantization Clip Protection", true, (34, 197, 94)))
        ),
        "MultichannelLufsTruePeakMasterMonitor" => Box::new(
            GenericDspNodeUi::new("MultichannelLufsTruePeakMasterMonitor", "ITU-R BS.1770-4 LUFS & True-Peak Broadcast Meter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_integrated_loudness_lufs", "Target Integrated Loudness Reference", -24.0, -8.0, -14.0, "LUFS", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_true_peak_ceiling_dbfs", "Permissible Inter-Sample True-Peak Limit", -3.0, 0.0, -1.0, "dBFS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("loudness_range_lra_gate_db", "Loudness Range (LRA) Low-Level Relative Gate", -70.0, -20.0, -70.0, "dB", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("momentary_integration_window_ms", "Momentary Loudness Sliding Window Time", 100.0, 1000.0, 400.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("short_term_integration_window_sec", "Short-Term Loudness Sliding Window Time", 1.0, 10.0, 3.0, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_true_peak_clipping_alert", "Visual Red Intersample Clip Alarm Indication", true, (34, 197, 94)))
        ),
        "DynamicStereoPhaseCorrelationExpander" => Box::new(
            GenericDspNodeUi::new("DynamicStereoPhaseCorrelationExpander", "Dynamic Psychoacoustic Stereo Field Correlation Expander", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("stereo_expansion_width_multiplier", "Stereo Panoramic Field Width Multiplier", 0.0, 3.0, 1.45, "width", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mono_compatibility_safety_clamp", "Phase Vector Correlation Floor Guard", 0.0, 1.0, 0.68, "corr", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mid_channel_bass_centering_hz", "Elliptic Bass Mono Crossover Frequency", 20.0, 400.0, 120.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_spatial_shimmer", "Psychoacoustic Haas Interaural Delay Time", 0.0, 25.0, 8.5, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("dynamic_anti_phase_reduction", "Dynamic Negative Phase Cancellation Dampening", 0.0, 1.0, 0.75, "damp", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_bool("enable_vectorscope_phase_monitoring", "Real-Time Lissajous Goniometer Energy Analysis", true, (34, 197, 94)))
        ),
        "MultichannelInterauralTimeDifferenceMonitor" => Box::new(
            GenericDspNodeUi::new("MultichannelInterauralTimeDifferenceMonitor", "Binaural ITD / ILD Vector Correlation Mastering Monitor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("itd_maximum_range_display_us", "ITD Display Time Scale Measurement Range", 200.0, 1200.0, 750.0, "us", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("critical_band_bark_filter_resolution", "Psychoacoustic Bark Filter Frequency Resolution", 4.0, 24.0, 12.0, "barks", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("correlation_ballistics_decay_ms", "Vectorscope Display Smoothing Ballistics Decay", 10.0, 1000.0, 250.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mono_summing_headroom_margin_db", "Mono Foldback Headroom Safety Margin", -12.0, 0.0, -3.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("out_of_phase_warning_threshold", "Negative Phase Correlation Alert Sensitivity", 0.0, 1.0, 0.65, "sens", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enable_auditory_polar_radar_display", "3D Polar Auditory Horizon Radar Display", true, (34, 197, 94)))
        ),
        "MasteringTruePeakNyquistDitherShaper" => Box::new(
            GenericDspNodeUi::new("MasteringTruePeakNyquistDitherShaper", "9th-Order Psychoacoustic Noise Shaper & True-Peak Dither", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_bit_depth_resolution", "Output Target Requantization Bit Depth", 8.0, 24.0, 16.0, "bits", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("noise_shaping_curve_contour", "Psychoacoustic Equal-Loudness Noise Shaping Contour", 0.0, 3.0, 2.0, "mode", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dither_amplitude_lsb_scale", "TPDF Dither Injection Level (LSB Multiplier)", 0.5, 4.0, 2.0, "LSB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("true_peak_margin_headroom_db", "True-Peak Reconstruction Headroom Margin", 0.0, 3.0, 0.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("auto_blanking_silence_gate_threshold_db", "Digital Black Auto-Blanking Mute Gate Threshold", -120.0, -60.0, -96.0, "dBFS", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_high_frequency_air_whitening", "Ultrasonic 22+ kHz Dither Energy Whitening", true, (34, 197, 94)))
        ),
        "MultichannelStereoVectorscopeGoniometerMonitor" => Box::new(
            GenericDspNodeUi::new("MultichannelStereoVectorscopeGoniometerMonitor", "Real-Time Lissajous Goniometer & Vectorscope Monitor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("display_phosphor_persistence_ms", "CRT Oscilloscope Phosphor Persistence Decay", 10.0, 1000.0, 150.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("goniometer_rotation_polar_angle_deg", "Lissajous Coordinate Rotation Angle", -45.0, 45.0, 45.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("phase_correlation_integration_window_ms", "Phase Correlation Integration Averaging Window", 50.0, 2000.0, 300.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stereo_energy_balance_weighting", "Stereo Left/Right Energy Balance Weighting", 0.0, 1.0, 0.5, "bal", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("anti_phase_cancellation_threshold", "Negative Phase Warning Trigger Sensitivity", 0.0, 1.0, 0.6, "sens", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_high_definition_vector_beam", "Multi-Sample Vector Anti-Aliasing Rasterizer", true, (34, 197, 94)))
        ),
        "MasteringZeroLatencyNyquistLinearPhaseFilter" => Box::new(
            GenericDspNodeUi::new("MasteringZeroLatencyNyquistLinearPhaseFilter", "Mastering Zero-Latency Nyquist Linear-Phase Filter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("nyquist_cutoff_frequency_hz", "Nyquist Anti-Imaging Cutoff Frequency", 18000.0, 24000.0, 20500.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("stopband_rejection_steepness_db", "Ultrasonic Stopband Rejection Depth", 48.0, 120.0, 96.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("phase_response_linear_minimum_blend", "Phase Response Optimization (Linear vs Minimum)", 0.0, 1.0, 0.5, "blend", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("passband_ripple_tolerance_db", "Passband Flatness Ripple Tolerance", 0.001, 0.1, 0.01, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("transient_pre_ringing_suppression", "Psychoacoustic Pre-Ringing Echo Dampener", 0.0, 1.0, 0.85, "damp", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_bool("enable_dither_noise_floor_masking", "Ultrasonic Requantization Noise Masking", true, (34, 197, 94)))
        ),
        _ => return None,
    };
    Some(node)
}
