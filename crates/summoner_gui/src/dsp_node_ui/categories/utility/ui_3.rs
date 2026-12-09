// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "LuaPainterBuffer" => Box::new(
            GenericDspNodeUi::new("LuaPainterBuffer", "Lua Retained Vector Painter Buffer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("primitive_tessellation_quality", "GPU Tessellation Curve Subdivision Density", 0.0, 4.0, 2.0, "qual", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vertex_buffer_capacity", "Pre-Allocated Vertex Buffer Capacity", 256.0, 65536.0, 4096.0, "verts", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("path_stroke_thickness", "Vector Stroke Line Width", 0.5, 16.0, 2.0, "px", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mesh_transparency_alpha", "Global Canvas Layer Blend Opacity", 0.0, 1.0, 0.9, "alpha", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("color_gradient_stop", "Two-Tone Gradient Color Interpolation Stop", 0.0, 1.0, 0.5, "pos", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("hardware_clip_rect_culling", "Hardware Scissor Rect Geometric Clipping", true, (16, 185, 129)))
        ),
        "LuaMidiInputSubscriber" => Box::new(
            GenericDspNodeUi::new("LuaMidiInputSubscriber", "Lua Polyphonic MIDI Input Subscriber", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("channel_listen_mask", "Input Channel Subscription Mode", 0.0, 4.0, 0.0, "mask", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("active_midi_channel", "Dedicated Listening MIDI Channel Number", 1.0, 16.0, 1.0, "ch", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lower_key_limit", "Lowest Keyboard Split Bound MIDI Note", 0.0, 127.0, 0.0, "note", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("upper_key_limit", "Highest Keyboard Split Bound MIDI Note", 0.0, 127.0, 127.0, "note", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("note_off_choke_group", "Exclusive Voice Stealing Choke Group", 0.0, 16.0, 0.0, "group", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("pass_through_unhandled_events", "Echo Unmatched MIDI Events Downstream", true, (16, 185, 129)))
        ),
        "BlockSizePerformance" => Box::new(
            GenericDspNodeUi::new("BlockSizePerformance", "Audio Block Size & DSP Latency Profiler", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("test_signal_topology", "DSP Stress-Test Audio Load Graph", 0.0, 4.0, 1.0, "topo", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("buffer_sample_size", "Evaluated Audio Block Size Sample Count", 16.0, 4096.0, 256.0, "spl", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("synthetic_cpu_load_burn", "Synthetic CPU DSP Burn Cycles", 0.0, 100.0, 0.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("latency_alert_threshold_ms", "XRun Dropped Frame Latency Warning Threshold", 0.5, 50.0, 5.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("memory_bandwidth_read_mbps", "Observed Memory Bus Bandwidth Read Rate", 10.0, 5000.0, 450.0, "MB/s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("record_xrun_event_history", "Log All Real-Time Buffer Underruns To CSV File", true, (16, 185, 129)))
        ),
        "PeerNode" => Box::new(
            GenericDspNodeUi::new("PeerNode", "WebRTC Audio Peer Collaboration Node", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("ice_transport_policy", "WebRTC Network NAT Traversal Policy", 0.0, 4.0, 0.0, "policy", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("audio_stream_bitrate_kbps", "Opus / Lossless FLAC Stem Bitrate", 64.0, 1411.0, 320.0, "kbps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_jitter_buffer_ms", "Adaptive Network Jitter Buffer Target", 5.0, 250.0, 40.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bandwidth_throttle_mbps", "Max Collaborative Outbound Bandwidth Limit", 1.0, 100.0, 15.0, "Mbps", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("ping_heartbeat_interval_s", "Keepalive Ping Heartbeat Beacon Period", 0.5, 30.0, 3.0, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("e2ee_srtp_payload_encryption", "AES-256-GCM End-to-End Media Encryption", true, (16, 185, 129)))
        ),
        "ZkPatchProof" => Box::new(
            GenericDspNodeUi::new("ZkPatchProof", "Zero-Knowledge Preset Authenticity Verifier", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("proof_system_scheme", "Zero-Knowledge Proof Cryptographic Scheme", 0.0, 4.0, 1.0, "scheme", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("proof_verification_budget_ms", "Maximum Proof Verification Time Quota", 1.0, 500.0, 25.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("public_input_count", "Publicly Verified DSP Attestation Claims", 1.0, 32.0, 8.0, "claims", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("reputation_trust_threshold", "Author Trust Score Minimum Acceptance Level", 0.0, 100.0, 75.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("zk_circuit_constraint_k", "Circuit Complexity Arithmetic Constraints", 1.0, 64.0, 16.0, "kGates", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("quarantine_unverified_patches", "Auto-Quarantine Patches Failing Cryptographic Proof", true, (16, 185, 129)))
        ),
        "UserPresence" => Box::new(
            GenericDspNodeUi::new("UserPresence", "Real-Time Collaboration Presence Tracker", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("presence_broadcast_mode", "Telemetry Broadcast Rate Throttling", 0.0, 4.0, 1.0, "rate", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("collaborator_halo_color_hue", "User Visual Cursor Halo Hue Color", 0.0, 360.0, 210.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("idle_timeout_seconds", "Collaborator Inactivity Idle Detection Threshold", 10.0, 600.0, 120.0, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cursor_interpolation_smoothing", "Remote Mouse Pointer Vector Smoothing", 0.0, 1.0, 0.75, "smooth", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_simultaneous_users", "Session Concurrent User Collaboration Limit", 2.0, 32.0, 8.0, "users", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("show_remote_track_lock_badges", "Display Padlock Badges on Tracks Being Edited by Others", true, (16, 185, 129)))
        ),
        "RenderTaskBlock" => Box::new(
            GenericDspNodeUi::new("RenderTaskBlock", "Distributed Cloud Audio Render Coordinator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("chunking_strategy", "Render Timeline Partitioning Strategy", 0.0, 4.0, 2.0, "strat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("time_chunk_duration_bars", "Audio Segment Length Per Parallel Job", 1.0, 128.0, 16.0, "bars", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("crossfade_overlap_samples", "Inter-Block Boundary Seamless Crossfade", 64.0, 8192.0, 1024.0, "samples", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("max_parallel_workers", "Maximum Active Cloud Worker Node Instances", 1.0, 64.0, 8.0, "nodes", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chunk_retry_limit", "Automatic Chunk Re-Compute Failure Retries", 0.0, 5.0, 2.0, "retries", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("lossless_checksum_verification", "Verify Bit-for-Bit SHA-256 Checksum on Recombined Audio", true, (16, 185, 129)))
        ),
        "MarketplacePreset" => Box::new(
            GenericDspNodeUi::new("MarketplacePreset", "Community Preset Manifest & Metadata Hub", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("license_distribution_type", "Preset Pack Distribution License", 0.0, 4.0, 0.0, "lic", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sample_asset_count", "Embedded Audio WAV/FLAC Sample Assets", 0.0, 512.0, 16.0, "samples", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("manifest_semantic_version", "Preset Bundle Schema Semantic Version", 1.0, 10.0, 2.0, "ver", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("download_compression_ratio", "Preset Bundle Archive Compression Level", 1.0, 9.0, 6.0, "level", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("curated_rating_score", "Community Verified Quality Rating Score", 1.0, 5.0, 4.8, "stars", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("auto_resolve_missing_dependencies", "Auto-Download Missing Free Plugins & Impulses", true, (16, 185, 129)))
        ),
        "PermissionToken" => Box::new(
            GenericDspNodeUi::new("PermissionToken", "Role-Based Access Control Security Token", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("role_authorization_level", "Granted Collaboration User Role", 0.0, 4.0, 0.0, "role", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("token_expiration_hours", "Cryptographic Token Validity Window", 1.0, 720.0, 72.0, "hrs", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_export_stems_per_day", "Daily Stem Bounce & Download Quota", 1.0, 100.0, 25.0, "bounces", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("session_revocation_nonce", "Session Revocation Nonce Sequence Counter", 0.0, 10000.0, 1.0, "nonce", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("audit_log_retention_days", "Security Event Audit Trail Log Retention", 7.0, 365.0, 90.0, "days", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enforce_hardware_key_auth", "Require WebAuthn / FIDO2 Hardware Security Key", false, (16, 185, 129)))
        ),
        "PendingMutation" => Box::new(
            GenericDspNodeUi::new("PendingMutation", "Optimistic CRDT Mutation Buffer Coordinator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("debounce_coalesce_policy", "Parameter Adjustment Coalesce Strategy", 0.0, 4.0, 0.0, "strat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("coalesce_window_ms", "Mutation Deduplication Time Window", 1.0, 200.0, 15.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_unconfirmed_mutations", "Maximum Buffered In-Flight Adjustments", 10.0, 1000.0, 128.0, "mutations", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("causal_dependency_depth", "Causal Order Vector Clock History Depth", 1.0, 64.0, 8.0, "depth", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rollback_compensation_slew_ms", "Optimistic Rollback Audio Smoothing Slew", 0.5, 50.0, 5.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("strict_transactional_rollback", "Revert Corrupted Mutations to Snapshot State", true, (16, 185, 129)))
        ),
        "OfflineCrdtQueue" => Box::new(
            GenericDspNodeUi::new("OfflineCrdtQueue", "Offline Conflict-Free Delta Reconciliation Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("conflict_resolution_strategy", "Branch Divergence Merging Strategy", 0.0, 4.0, 0.0, "strat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("offline_event_buffer_capacity", "Maximum Queued Offline Edit Operations", 100.0, 50000.0, 5000.0, "events", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sync_batch_size", "Reconnection Network Packet Batch Size", 10.0, 500.0, 100.0, "events", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("max_offline_duration_days", "Maximum Allowable Offline Stale Time", 1.0, 30.0, 7.0, "days", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reconciliation_bandwidth_cap_kbps", "Background Sync Bandwidth Limit", 32.0, 2048.0, 256.0, "kbps", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("compress_delta_payloads", "LZ4 Compression on Serialized CRDT Delta Packets", true, (16, 185, 129)))
        ),
        "AutoUpdateChecker" => Box::new(
            GenericDspNodeUi::new("AutoUpdateChecker", "Automatic Update Notification & Channel Selector", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("release_channel", "Target Release Update Channel", 0.0, 3.0, 0.0, "chan", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("polling_interval_hours", "Background Update Check Cadence", 1.0, 168.0, 24.0, "hrs", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("auto_notify_banner", "Display Notification Toast on New Release", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("allow_prerelease_builds", "Permit Pre-Release Beta Builds", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("download_bandwidth_limit_kbps", "Update Background Download Cap", 128.0, 10000.0, 1024.0, "kbps", (34, 197, 94)))
        ),
        "UpdateInstaller" => Box::new(
            GenericDspNodeUi::new("UpdateInstaller", "One-Click Background Update Package Installer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("installation_strategy", "Binary Staging & Update Strategy", 0.0, 3.0, 0.0, "strat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("signature_verification_level", "GPG / SHA-256 Binary Integrity Check", 0.0, 2.0, 0.0, "sec", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("auto_preserve_user_plugins", "Preserve Third-Party Installed CLAP Plugins", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("post_install_benchmark", "Run Deterministic DSP Regression Suite Post-Install", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("install_timeout_seconds", "Maximum Staging Timeout Before Abort", 10.0, 300.0, 60.0, "s", (34, 197, 94)))
        ),
        "RollbackManager" => Box::new(
            GenericDspNodeUi::new("RollbackManager", "Rollback Engine Restoring Previous Stable DAW Binaries", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("available_restore_points", "Select Available Engine Restore Snapshot", 0.0, 2.0, 0.0, "snap", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("auto_rollback_on_crash_loop", "Auto-Trigger Rollback on Repeated Engine Panics", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_retained_backups", "Maximum Retained Previous Binary Snapshots", 1.0, 10.0, 3.0, "builds", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("preserve_project_compatibility", "Enforce Project TOML Schema Backward Compatibility", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rollback_grace_window_days", "Time Window to Rollback After Installation", 1.0, 30.0, 14.0, "days", (34, 197, 94)))
        ),
        "CrashReporter" => Box::new(
            GenericDspNodeUi::new("CrashReporter", "Anonymized Crash Report Generator & Telemetry Dispatcher", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("scrub_personal_identifiers", "Scrub File Paths, Track Titles & Personal Identifiers", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("include_audio_buffer_dumps", "Include Muted Audio Buffer Waveform Snapshots", false, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stack_unwind_depth", "Call Stack Unwinding Frame Depth", 8.0, 128.0, 64.0, "frames", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("submission_endpoint_protocol", "Report Telemetry Transport Security", 0.0, 2.0, 0.0, "proto", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_prompt_before_send", "Prompt User Confirmation Dialog Before Sending", true, (34, 197, 94)))
        ),
        "UsageTelemetry" => Box::new(
            GenericDspNodeUi::new("UsageTelemetry", "Privacy-First Opt-In Feature Usage & Heatmap Tracker", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("opt_in_telemetry_status", "Telemetry Data Collection Status", 0.0, 2.0, 0.0, "opt", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("metric_aggregation_window_min", "Metrics Aggregation Flush Window", 1.0, 60.0, 15.0, "min", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("track_dsp_underrun_events", "Log Real-Time Audio Buffer Underruns / Dropouts", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("anonymize_session_uuid", "Rotate Random Session Hash Every Startup", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("local_telemetry_cache_limit_mb", "Maximum Disk Size for Local Telemetry Cache", 1.0, 50.0, 10.0, "MB", (34, 197, 94)))
        ),
        "PrivacyPolicyProvider" => Box::new(
            GenericDspNodeUi::new("PrivacyPolicyProvider", "Embedded Privacy Compliance & Telemetry Disclosure Manager", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("displayed_policy_section", "Active Privacy Disclosure Section", 0.0, 3.0, 0.0, "sec", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("user_acknowledgement_status", "User Policy Acceptance Status", 0.0, 2.0, 0.0, "stat", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enforce_strict_offline_mode", "Block All Outbound Network Sockets DAW-Wide", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("telemetry_audit_logging", "Log All Outbound Telemetry Payloads Locally", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("export_policy_pdf", "Export Signed Privacy Disclosure Document", false, (34, 197, 94)))
        ),
        "GdprComplianceExporter" => Box::new(
            GenericDspNodeUi::new("GdprComplianceExporter", "GDPR Personal Audio Data & Telemetry Archive Exporter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("export_data_scope", "GDPR Archive Data Ingestion Scope", 0.0, 3.0, 0.0, "scope", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("compression_format", "Archive Packaging & Compression Format", 0.0, 2.0, 0.0, "fmt", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("include_ip_connection_logs", "Include Network IP Connection Timestamps", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("purge_after_export", "Purge All Exported Local Telemetry Data On Disk", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("data_retention_horizon_days", "Personal Data Purge Retention Horizon", 30.0, 730.0, 365.0, "days", (34, 197, 94)))
        ),
        "FactoryResetManager" => Box::new(
            GenericDspNodeUi::new("FactoryResetManager", "Safe Factory Reset & Configuration Restoration Coordinator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("reset_scope", "Factory Reset Restoration Scope", 0.0, 3.0, 0.0, "scope", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("create_pre_reset_backup", "Create Cryptographic Backup ZIP Before Reset", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("preserve_audio_projects", "Enforce Preservation of Projects & Stems Folder", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("preserve_cloud_credentials", "Preserve Cloud Login Tokens & Auth Credentials", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_restart_after_reset", "Automatically Relaunch Engine Post Reset", false, (34, 197, 94)))
        ),
        "SystemSettingsBackup" => Box::new(
            GenericDspNodeUi::new("SystemSettingsBackup", "System Settings & Keybindings ZIP Archive Manager", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("backup_contents_mask", "Settings Archive Components Included", 0.0, 3.0, 0.0, "mask", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("include_plugin_scan_cache", "Include Cached CLAP/VST3 Plugin Scan Index", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("encryption_passphrase_enable", "Password-Protect Backup Archive", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("max_backup_history_slots", "Retained Automatic Rolling Backup Slots", 1.0, 20.0, 5.0, "slots", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_backup_on_shutdown", "Trigger Silent Settings Backup on DAW Exit", true, (34, 197, 94)))
        ),
        "PersistentLogin" => Box::new(
            GenericDspNodeUi::new("PersistentLogin", "Cloud Account SSO Session & JWT Credentials Vault", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("auth_provider", "Authentication Single Sign-On Provider", 0.0, 3.0, 0.0, "prov", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("session_duration_days", "Persistent Session Token Lifespan", 1.0, 90.0, 30.0, "days", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("auto_refresh_tokens", "Silently Refresh Expiring Bearer Tokens", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("biometric_unlock_required", "Require OS Biometric / Pin Unlock on Startup", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("remote_session_kill_switch", "Enable Remote Session Revocation Nonce", true, (34, 197, 94)))
        ),
        "CloudRenderJobSubmission" => Box::new(
            GenericDspNodeUi::new("CloudRenderJobSubmission", "Distributed Cloud Stem Render Job Dispatcher & Progress HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("render_quality_preset", "Cloud Export Quality & Word Length", 0.0, 3.0, 1.0, "qual", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("parallel_cloud_workers", "Allocated Parallel Cloud Cluster Nodes", 1.0, 64.0, 16.0, "workers", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("notify_on_render_finish", "Send Webhook / Email Notification on Completion", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stem_isolation_level", "Stem Separation Bouncing Granularity", 0.0, 2.0, 0.0, "iso", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("timeout_per_chunk_seconds", "Worker Node Max Render Time Per Chunk", 10.0, 600.0, 120.0, "s", (34, 197, 94)))
        ),
        "CloudCollaborationWorkspace" => Box::new(
            GenericDspNodeUi::new("CloudCollaborationWorkspace", "Real-Time Multi-Producer Cloud Collaboration Workspace Session", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("workspace_privacy", "Collaboration Workspace Access Policy", 0.0, 2.0, 0.0, "priv", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_active_collaborators", "Maximum Concurrent Active Room Members", 2.0, 32.0, 8.0, "users", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("sync_cursor_positions", "Broadcast Real-Time Arrangement Cursors", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("allow_guest_audio_recording", "Permit Guest Roles to Arm Audio Recording", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bandwidth_throttle_kbps", "Per-Peer Streaming Bandwidth Limit", 64.0, 4096.0, 512.0, "kbps", (34, 197, 94)))
        ),
        "OfflineModeIndicator" => Box::new(
            GenericDspNodeUi::new("OfflineModeIndicator", "Offline Network State Monitor & Graceful Fallback Coordinator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("ping_heartbeat_interval_s", "Network Connectivity Heartbeat Cadence", 1.0, 60.0, 5.0, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("auto_reconnect_retry_limit", "Reconnection Attempt Retries Before Silent Mode", 1.0, 20.0, 5.0, "retries", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("suppress_offline_warning_toasts", "Mute Non-Intrusive Offline Notification Toasts", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("local_cache_priority_mode", "Prefer Cached Local Samples Over Remote CDN", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("graceful_degradation_active", "Active Graceful Degradation State", 0.0, 2.0, 0.0, "deg", (34, 197, 94)))
        ),
        "CloudStorageQuota" => Box::new(
            GenericDspNodeUi::new("CloudStorageQuota", "Cloud Asset Storage Allocation & Quota Enforcement Monitor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("allocated_quota_gb", "Total Account Storage Quota Tier", 1.0, 1000.0, 5.0, "GB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("used_storage_gb", "Currently Consumed Asset Storage", 0.0, 1000.0, 1.2, "GB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("warning_threshold_percent", "Low Storage Warning Notification Threshold", 50.0, 95.0, 80.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_evict_stale_cache", "Auto-Purge Local Temporary Cloud Render Chunks", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("storage_tier_type", "Cloud Subscription Storage Plan", 0.0, 3.0, 0.0, "tier", (34, 197, 94)))
        ),
        "PluginRatingReview" => Box::new(
            GenericDspNodeUi::new("PluginRatingReview", "User Plugin Community Rating, Compatibility Reporting & Review Hub", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("user_rating_stars", "Plugin Evaluation Score", 1.0, 5.0, 5.0, "stars", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("reported_stability", "Reported DSP Stability & Crash Resistance", 0.0, 3.0, 0.0, "stab", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("host_compatibility_version", "Verified DAW Compatibility Target Version", 0.0, 2.0, 0.0, "compat", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("submit_anonymously", "Anonymize Submitter User Credentials", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("helpful_vote_counter", "Community Verified Helpful Vote Count", 0.0, 1000.0, 42.0, "votes", (34, 197, 94)))
        ),
        "PluginBlacklist" => Box::new(
            GenericDspNodeUi::new("PluginBlacklist", "Unstable Plugin Blacklist & Audio Crash Shield", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("quarantine_mode", "Blacklist Enforcement & Quarantine Action", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("auto_blacklist_on_crash", "Auto-Blacklist Any Plugin Crashing Twice", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("blacklisted_plugin_count", "Total Plugins Currently in Quarantine", 0.0, 100.0, 1.0, "plugins", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("synchronize_cloud_blacklist", "Pull Community Curated Blacklist Definitions", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("allow_whitelisted_fingerprints", "Permit Signed Verified Plugin Hash Overrides", true, (34, 197, 94)))
        ),
        "PluginConflictDetector" => Box::new(
            GenericDspNodeUi::new("PluginConflictDetector", "Conflicting Third-Party Audio Driver & Plugin Incompatibility Detector", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("detection_sensitivity", "Conflict Heuristic Detection Strictness", 0.0, 2.0, 1.0, "sens", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("auto_resolve_driver_conflicts", "Automatically Serialize Conflicting Audio Drivers", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("detected_conflicts_count", "Currently Active Incompatible Plugin Pairs", 0.0, 20.0, 0.0, "pairs", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("log_driver_interceptions", "Log Driver Hook Collisions to Console", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("isolate_conflicting_instances", "Spawn Separate Memory Sandbox Per Conflicting Node", true, (34, 197, 94)))
        ),
        "PluginStateBackup" => Box::new(
            GenericDspNodeUi::new("PluginStateBackup", "Pre-Update Plugin State Snapshot & Recovery Storage", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("backup_trigger_event", "Automatic State Snapshot Trigger Policy", 0.0, 3.0, 0.0, "trig", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("compression_algorithm", "Binary Chunk Storage Compression", 0.0, 2.0, 0.0, "comp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("retained_snapshots_per_plugin", "Retained Snapshot Revisions Per Plugin", 1.0, 20.0, 5.0, "versions", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("verify_chunk_checksum", "Verify Bit-for-Bit BLAKE3 Checksum on Restore", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_restore_on_failed_load", "Revert to Last Known Good State on Load Failure", true, (34, 197, 94)))
        ),
        "OfflineLocalProjectManager" => Box::new(
            GenericDspNodeUi::new("OfflineLocalProjectManager", "Offline-First Local Project Storage & Zero-Cloud Isolation Manager", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("storage_isolation_level", "Project File System Isolation Level", 0.0, 2.0, 0.0, "iso", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("local_autosave_interval_min", "Local Project Autosave Interval", 0.5, 30.0, 3.0, "min", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("atomic_disk_writes", "Atomic Temporary File Renaming on Save", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("retain_local_revisions", "Maximum Stored Local Project Revisions", 5.0, 100.0, 25.0, "revisions", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("zero_cloud_leak_guard", "Enforce Zero Outbound Cloud Socket Assertion", true, (34, 197, 94)))
        ),
        "PluginMarketplace" => Box::new(
            GenericDspNodeUi::new("PluginMarketplace", "Decentralized CLAP & VST3 Plugin Marketplace Catalog", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("marketplace_filter_category", "Catalog Plugin Category Filter", 0.0, 5.0, 0.0, "cat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("license_filter_tier", "Plugin License & Pricing Tier", 0.0, 3.0, 0.0, "tier", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("show_only_clap_plugins", "Filter Exclusively for Native CLAP Plugins", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("catalog_items_per_page", "Marketplace Catalog Display Density", 10.0, 100.0, 25.0, "items", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_verify_sha256_checksum", "Enforce Strict SHA-256 Hash Verification on Install", true, (34, 197, 94)))
        ),
        "PluginLatencyCompensationEngine" => Box::new(
            GenericDspNodeUi::new("PluginLatencyCompensationEngine", "Sample-Accurate Plugin Delay Compensation (PDC) Matrix HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("pdc_alignment_mode", "PDC Delay Alignment Calculation Mode", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_system_latency_samples", "Detected Maximum Chain Delay", 0.0, 8192.0, 256.0, "samples", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sidechain_lookahead_padding", "Sidechain Pre-Delay Timing Compensation", 0.0, 50.0, 10.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("realtime_low_latency_override", "Engage Low-Latency Live Record Monitoring", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("compensated_audio_tracks_count", "Total Delay-Compensated Active Tracks", 1.0, 128.0, 16.0, "tracks", (34, 197, 94)))
        ),
        "LuaScriptMarketplace" => Box::new(
            GenericDspNodeUi::new("LuaScriptMarketplace", "Community Lua DSP & Sequencer Script Exchange Hub", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("script_repository_branch", "Lua Script Community Repository Branch", 0.0, 3.0, 0.0, "branch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("script_category_filter", "Target Script Functional Category", 0.0, 4.0, 0.0, "filter", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("require_sandbox_safe_declaration", "Require Strict Sandboxed Permission Declaration", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("script_download_cache_mb", "Local Lua Script Cache Storage Limit", 10.0, 500.0, 50.0, "MB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_check_script_updates", "Check for Updated Script Versions on Startup", true, (34, 197, 94)))
        ),
        "LuaScriptSafeMode" => Box::new(
            GenericDspNodeUi::new("LuaScriptSafeMode", "Sandboxed Lua Virtual Machine Security & Resource Governor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("sandbox_isolation_tier", "Lua VM Sandbox Isolation Level", 0.0, 2.0, 0.0, "tier", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_instruction_cycles_k", "Maximum Instruction Execution Limit Per Block", 10.0, 1000.0, 100.0, "k-ops", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_memory_allocation_mb", "Per-Script Heap Memory Allocation Limit", 1.0, 64.0, 8.0, "MB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("intercept_fatal_lua_panics", "Catch Lua Runtime Panics Without Host Crash", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("log_blocked_syscall_attempts", "Log Unauthorized File/Network Access to Console", true, (34, 197, 94)))
        ),
        "RemoteUserCursorSync" => Box::new(
            GenericDspNodeUi::new("RemoteUserCursorSync", "Real-Time Multi-Producer Cursor & Selection Broadcaster", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("cursor_broadcast_rate_hz", "Cursor Coordinates Network Broadcast Rate", 10.0, 60.0, 30.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("remote_cursor_smoothing_ms", "Remote Pointer Interpolation Smoothing", 10.0, 100.0, 35.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("display_user_nameplates", "Render Remote Collaborator Name Badges", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("highlight_remote_track_focus", "Highlight Tracks Currently Edited by Peers", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("inactive_cursor_fade_mode", "Idle Collaborator Cursor Disappearance", 0.0, 2.0, 0.0, "mode", (34, 197, 94)))
        ),
        "VoiceMemoAnnotation" => Box::new(
            GenericDspNodeUi::new("VoiceMemoAnnotation", "Arrangement Timeline Voice Memo & Spoken Annotation HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("audio_recording_quality", "Voice Note Audio Compression Codec", 0.0, 3.0, 0.0, "codec", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("voice_memo_playback_volume", "Voice Memo Audition Playback Gain", 0.0, 2.0, 1.0, "gain", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("duck_song_mix_during_memo", "Auto-Duck Musical Mix While Auditioning Memos", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_transcribe_speech_to_text", "Generate Local Offline Speech Transcription", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("max_voice_memo_duration_s", "Maximum Single Memo Duration Limit", 10.0, 300.0, 60.0, "s", (34, 197, 94)))
        ),
        "SynchronizedPatternTrigger" => Box::new(
            GenericDspNodeUi::new("SynchronizedPatternTrigger", "Peer-to-Peer Quantized MIDI Pattern Launch & Phase Lock", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("quantize_launch_grid", "Musical Beat Quantization Launch Grid", 0.0, 4.0, 0.0, "grid", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("network_latency_anticipation_ms", "Predictive Network Latency Compensation", 0.0, 200.0, 45.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("enforce_tempo_master_lock", "Designate Session Host as Exclusive Tempo Clock", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("phase_drift_tolerance_us", "Sub-Sample Phase Synchronization Drift Cap", 100.0, 5000.0, 500.0, "us", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("late_packet_behavior", "Action on Packets Arriving Past Grid Boundary", 0.0, 2.0, 0.0, "act", (34, 197, 94)))
        ),
        "WebRtcMidiPacket" => Box::new(
            GenericDspNodeUi::new("WebRtcMidiPacket", "Low-Latency WebRTC Data Channel MIDI & MPE Packetizer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("transport_protocol_type", "Low-Latency Network Transport Protocol", 0.0, 2.0, 0.0, "proto", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("enable_midi2_per_note_pitch", "Stream High-Res 32-bit MIDI 2.0 Pitch Bends", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("datagram_bundle_cadence_ms", "Packet Aggregation Window Before Send", 0.5, 20.0, 2.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("packet_loss_retransmission", "Selective NACK Retransmission for Note-Offs", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("active_midi_channels_mask", "Streamed MIDI Channels Bitmask", 1.0, 16.0, 16.0, "ch", (34, 197, 94)))
        ),
        "RecordingFormat" => Box::new(
            GenericDspNodeUi::new("RecordingFormat", "Multi-Track Audio Engine Stem & Session Recording Format", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("audio_recording_format_type", "Session Audio Export & Capture Format", 0.0, 3.0, 0.0, "format", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("recording_sample_rate_khz", "Session Recording Sampling Rate", 44.1, 192.0, 48.0, "kHz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("recording_buffer_preroll_s", "Pre-Roll Rolling Cache Ring Buffer", 0.0, 10.0, 2.0, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("multi_track_stem_count", "Parallel Stem Recording Channels", 1.0, 64.0, 8.0, "stems", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("disk_write_chunk_size_kb", "Disk Write Async Buffer Chunk Size", 64.0, 1024.0, 256.0, "KB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_automatic_peak_limiter", "Transparent Headroom Guard Limiter", true, (14, 165, 233)))
        ),
        "ChannelLayout" => Box::new(
            GenericDspNodeUi::new("ChannelLayout", "Surround, Stereo, Ambisonic & Dolby Atmos Multi-Channel Layout Matrix", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("channel_layout_mode", "Active Multi-Channel Audio Topology", 0.0, 5.0, 1.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lfe_sub_gain_db", "LFE Subwoofer Level Attenuation / Boost", -60.0, 12.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("center_speaker_spread", "Center Channel Divergence & Spread", 0.0, 1.0, 0.5, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("surround_rear_depth_ratio", "Surround Rear / Side Depth Balance", 0.0, 2.0, 1.0, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("height_top_channel_elevation", "Atmos Top Bed Height Channel Elevation", 0.0, 90.0, 45.0, "deg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_binaural_downmix_virtualization", "HRTF Binaural Headphone Downmix Virtualization", true, (14, 165, 233)))
        ),
        "GpioEvent" => Box::new(
            GenericDspNodeUi::new("GpioEvent", "Embedded Hardware GPIO & Rotary Quadrature Protocol Dispatcher", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("gpio_event_action", "Hardware Event Trigger Condition", 0.0, 3.0, 0.0, "action", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pin_number_assignment", "Microcontroller Target GPIO Pin Index", 0.0, 64.0, 12.0, "pin", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("debounce_filter_interval_ms", "Mechanical Switch Debounce Timer", 1.0, 100.0, 15.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rotary_pulses_per_detent", "Quadrature Pulses Per Physical Detent", 1.0, 4.0, 2.0, "ppr", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("encoder_velocity_multiplier", "Rotary Knob Dynamic Acceleration Factor", 1.0, 10.0, 2.5, "x", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_hardware_interrupt_low_latency", "Direct Hardware Interrupt Priority Servicing", true, (14, 165, 233)))
        ),
        "LaunchpadMode" => Box::new(
            GenericDspNodeUi::new("LaunchpadMode", "Novation Launchpad RGB Grid Surface Controller Mode Architecture", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("launchpad_grid_mode", "Launchpad Surface Operational State", 0.0, 1.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rgb_brightness_level", "RGB LED Backlight Global Intensity", 0.1, 1.0, 0.85, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pad_pressure_velocity_curve", "Pad Velocity Sensor Dynamic Sensitivity", 0.0, 2.0, 1.0, "curve", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pad_aftertouch_slew_ms", "Polyphonic Aftertouch Response Slew Rate", 1.0, 100.0, 10.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("led_feedback_latency_ms", "USB SysEx LED Refresh Frame Interval", 0.5, 20.0, 2.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_bi_directional_daw_sync", "Bi-Directional Track State SysEx Sync", true, (14, 165, 233)))
        ),
        "PluginFormat" => Box::new(
            GenericDspNodeUi::new("PluginFormat", "External Audio Plugin Format Architecture & Host Bridge", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("plugin_format_architecture", "Plugin Host Architecture Standard", 0.0, 2.0, 0.0, "abi", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("host_buffer_block_size", "Audio Buffer Process Block Size", 32.0, 4096.0, 256.0, "spl", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("thread_pool_concurrency", "Multi-Threaded DSP Parallel Worker Cores", 1.0, 32.0, 8.0, "cores", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("process_isolation_timeout_ms", "Sandboxed IPC Watchdog Timeout", 10.0, 5000.0, 500.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_conversion_quality", "Real-Time Resampling Filter Quality", 1.0, 5.0, 4.0, "qual", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_hardened_process_sandbox", "Run External Plugins in Sandboxed Child Process", true, (14, 165, 233)))
        ),
        "SidechainTapPoint" => Box::new(
            GenericDspNodeUi::new("SidechainTapPoint", "Modular Sidechain Routing Bus Tap Point Architecture", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("sidechain_tap_source", "Sidechain Matrix Tap Origin Point", 0.0, 2.0, 0.0, "src", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sidechain_send_gain_db", "Sidechain Routing Send Gain Boost/Cut", -60.0, 12.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("highpass_detection_cutoff_hz", "Sidechain Highpass Key Filter Cutoff", 20.0, 2000.0, 120.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lowpass_detection_cutoff_hz", "Sidechain Lowpass Key Filter Cutoff", 1000.0, 20000.0, 8000.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lookahead_feed_delay_ms", "Sidechain Key Pre-Delay Anticipation", 0.0, 50.0, 5.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_sidechain_audition_listen", "Audition Sidechain Filtered Key Signal", false, (14, 165, 233)))
        ),
        "SongSectionType" => Box::new(
            GenericDspNodeUi::new("SongSectionType", "AI Song Structure Arranger & Timeline Section Classifier", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("timeline_section_role", "Song Arrangement Section Category", 0.0, 4.0, 2.0, "role", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("section_energy_target", "Target Dynamic Energy & Loudness Level", 0.0, 1.0, 0.75, "energy", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("crossfade_transition_bars", "Section Boundary Morphing Transition Time", 0.0, 8.0, 1.0, "bars", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("auto_harmony_density_scale", "Chord Voicing & Harmony Density Factor", 0.5, 2.0, 1.0, "scale", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("section_length_bars", "Target Section Nominal Length in Bars", 4.0, 64.0, 16.0, "bars", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_macro_parameter_scene_snapshot", "Snapshot Macro Rack States per Section", true, (14, 165, 233)))
        ),
        "TuningRemapMode" => Box::new(
            GenericDspNodeUi::new("TuningRemapMode", "Microtonal Dynamic Tuning Matrix & Scale Remapper", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("tuning_remapping_architecture", "Pitch Remapping & Quantization Engine", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("master_reference_a4_hz", "Master Concert Pitch Reference Frequency", 415.0, 466.0, 440.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("microtonal_scale_edo", "Equal Division of Octave (EDO) Division Count", 5.0, 72.0, 19.0, "EDO", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("temperament_morph_factor", "Historical Temperament Interpolation Slew", 0.0, 1.0, 0.0, "factor", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_drift_compensation_cents", "Global Micro-Tuning Cent Transposition", -50.0, 50.0, 0.0, "cents", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_mpe_per_note_retuning", "Transmit Microtonal Retuning via MPE Pitch Bend", true, (14, 165, 233)))
        ),
        "MidiEvent" => Box::new(
            GenericDspNodeUi::new("MidiEvent", "Real-Time MIDI Protocol Message Event Processor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("event_message_status", "MIDI Protocol Status Message Type", 0.0, 5.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("midi_channel_routing", "MIDI Channel Destination Routing", 1.0, 16.0, 1.0, "ch", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("velocity_scaling_percentage", "Velocity Dynamic Scaling & Gain Multiplier", 10.0, 200.0, 100.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pitch_bend_semitone_range", "Pitch Wheel Semitone Bend Range Limit", 1.0, 48.0, 2.0, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cc_smoothing_filter_ms", "Continuous Controller Lowpass Smoothing", 0.0, 50.0, 5.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_high_resolution_14bit_cc", "Decode Paired CC MSB/LSB as 14-Bit Precision", true, (14, 165, 233)))
        ),
        "HarmonicFunction" => Box::new(
            GenericDspNodeUi::new("HarmonicFunction", "Cadence Graph Harmonic Function & Tonal Role Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("functional_harmonic_role", "Tonal Harmony Structural Function Role", 0.0, 3.0, 0.0, "role", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("harmonic_tension_level", "Calculated Harmonic Tension & Instability", 0.0, 1.0, 0.35, "tension", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("voice_leading_smoothness", "Minimal Voice Leading Parsimony Factor", 0.0, 1.0, 0.85, "smooth", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tonic_gravity_strength", "Tonal Center Gravitational Pull Intensity", 0.0, 2.0, 1.0, "gravity", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("secondary_dominant_probability", "Secondary Dominant Insertion Probability", 0.0, 1.0, 0.20, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_modal_interchange_borrowing", "Allow Modal Interchange & Borrowed Chords", true, (14, 165, 233)))
        ),
        "IsomorphicLayoutType" => Box::new(
            GenericDspNodeUi::new("IsomorphicLayoutType", "Isomorphic Microtonal Keybed Layout & Coordinate Router", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("keybed_layout_geometry", "Isomorphic 2D Grid Topology Architecture", 0.0, 4.0, 0.0, "geom", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("grid_columns_count", "Keybed Matrix Total Column Width", 4.0, 32.0, 8.0, "cols", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("grid_rows_count", "Keybed Matrix Total Row Height", 2.0, 16.0, 8.0, "rows", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("column_semitone_interval", "Horizontal Inter-Key Semitone Step Offset", 1.0, 12.0, 2.0, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("row_semitone_interval", "Vertical Inter-Key Semitone Step Offset", 1.0, 19.0, 7.0, "st", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_color_coded_harmonic_triads", "Color Code Root, Third, and Fifth Keys", true, (14, 165, 233)))
        ),
        "LaunchQuantize" => Box::new(
            GenericDspNodeUi::new("LaunchQuantize", "Live Clip Matrix Quantization Scheduler & Phase Lock", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("quantization_interval", "Clip Launch Quantization Time Interval", 0.0, 7.0, 5.0, "quant", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("phase_nudge_ms", "Transport Phase Nudge Fine Offset", -50.0, 50.0, 0.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("groove_shuffle_amount", "Swing / Shuffle Quantize Phase Delay", 0.0, 1.0, 0.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("legato_launch_sync_offset", "Legato Playhead Position Offset Tracking", 0.0, 1.0, 1.0, "sync", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("trigger_latency_compensation_ms", "Controller Input Latency Compensation", 0.0, 30.0, 2.5, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_global_transport_tempo_sync", "Lock Quantization Phase to Global Transport", true, (14, 165, 233)))
        ),
        "LaunchMode" => Box::new(
            GenericDspNodeUi::new("LaunchMode", "Interactive Clip Trigger Behavior & Performance Mode", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("clip_trigger_interaction", "Clip Launch Interactive Trigger Mode", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gate_release_fade_out_ms", "Gate Mode Key Release Fade-Out Time", 1.0, 250.0, 15.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("repeat_subdivision_rate", "Repeat Mode Retrigger Subdivision Rate", 1.0, 32.0, 16.0, "div", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("velocity_sensitivity_ratio", "Trigger Dynamic Velocity Sensitivity", 0.0, 1.0, 0.8, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("choke_group_index", "Exclusive Choke / Mute Group Index", 0.0, 16.0, 0.0, "grp", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_legato_playback_continuation", "Continue Playing from Running Playhead Position", true, (14, 165, 233)))
        ),
        "FollowActionType" => Box::new(
            GenericDspNodeUi::new("FollowActionType", "Algorithmic Clip Chaining & Generative Follow Actions", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("action_transition_target", "Follow Action Playback Target Behavior", 0.0, 7.0, 2.0, "act", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("trigger_time_beats", "Follow Action Trigger Duration in Beats", 1.0, 64.0, 4.0, "beats", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("execution_probability", "Follow Action Execution Probability", 0.0, 1.0, 1.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("jump_target_scene_index", "Target Scene Index for Jump Actions", 0.0, 15.0, 0.0, "scene", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("random_seed_variation", "Stochastic Random Number Generator Seed", 1.0, 100.0, 1.0, "seed", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_weighted_markov_selection", "Use Markov Transition Probabilities for Random Follow", true, (14, 165, 233)))
        ),
        "AutomationMode" => Box::new(
            GenericDspNodeUi::new("AutomationMode", "DAW Automation Lane Recording & Playback Mode Controller", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("automation_recording_mode", "Active Parameter Automation State Mode", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("touch_return_time_ms", "Touch Mode Release Auto-Return Time", 10.0, 1000.0, 250.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("punch_in_fade_duration_ms", "Write Mode Crossfade Boundary Slew", 0.0, 50.0, 5.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("point_reduction_thinning_tolerance", "Ramer-Douglas-Peucker Curve Thinning", 0.001, 0.1, 0.01, "tol", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("read_smoothing_lowpass_ms", "Automation Read Lowpass Filter Slew Time", 0.0, 50.0, 2.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_motorized_fader_feedback", "Stream Feedback to Motorized Controller Faders", true, (14, 165, 233)))
        ),
        "ChapterType" => Box::new(
            GenericDspNodeUi::new("ChapterType", "Session Marker Timeline Chapter Hierarchy & Section Tag", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("timeline_chapter_section_type", "Song Structural Arrangement Chapter Role", 0.0, 5.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chapter_start_bar", "Chapter Beginning Arrangement Bar Index", 1.0, 512.0, 1.0, "bar", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chapter_duration_bars", "Chapter Length in Whole Arrangement Bars", 1.0, 128.0, 16.0, "bars", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("color_tag_identifier", "Visual Timeline Marker Color Index Palette", 0.0, 15.0, 1.0, "color", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("auto_loop_repetition_count", "Section Rehearsal Auto-Loop Cycles", 1.0, 16.0, 1.0, "rep", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_navigation_hotkey_jump", "Enable QWERTY Chapter Jump Hotkey Binding", true, (14, 165, 233)))
        ),
        "ChatMessage" => Box::new(
            GenericDspNodeUi::new("ChatMessage", "Collaborative Multi-User Session Text & Cryptographic Message Channel", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("message_payload_type", "Collaborative Data Payload Content Type", 0.0, 3.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("peer_sender_id", "Collaborator Originating Peer Identifier", 0.0, 32.0, 1.0, "peer", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("message_timestamp_ms", "Session Synchronized UTC Millisecond Clock", 0.0, 86400000.0, 0.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("ed25519_signature_verified", "Cryptographic Authentication Proof Status", 0.0, 1.0, 1.0, "valid", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("channel_target_index", "Discussion Sub-Channel Destination Index", 0.0, 8.0, 0.0, "chan", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_end_to_end_encryption", "Encrypt Message Payload with AES-256-GCM", true, (14, 165, 233)))
        ),
        "ClipContent" => Box::new(
            GenericDspNodeUi::new("ClipContent", "Non-Destructive Timeline Arrangement Clip Content Container", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("clip_media_payload_type", "Internal Clip Payload MediaType Category", 0.0, 2.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("clip_start_offset_beats", "Clip Timeline Placement Start Point in Beats", 0.0, 128.0, 0.0, "beats", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("clip_loop_length_beats", "Clip Internal Looping Repetition Duration", 0.25, 64.0, 16.0, "beats", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("clip_gain_trim_db", "Non-Destructive Clip Level Gain Trim", -24.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("clip_transpose_semitones", "Real-Time Clip Pitch Transposition", -24.0, 24.0, 0.0, "st", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_clip_non_destructive_slip", "Allow Non-Destructive Media Slip Editing", true, (14, 165, 233)))
        ),
        "CloudBranch" => Box::new(
            GenericDspNodeUi::new("CloudBranch", "Decentralized Version Control CRDT Project Branch Hierarchy", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("vcs_branch_hierarchy_level", "Branch Relationship & Topology Level", 0.0, 4.0, 0.0, "branch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("ahead_commit_count", "Unpublished Outgoing CRDT Patch Delta Count", 0.0, 50.0, 0.0, "commits", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("behind_commit_count", "Unmerged Inbound Remote Patch Delta Count", 0.0, 50.0, 0.0, "commits", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("crdt_lamport_timestamp", "Logical Lamport Clock Vector Sequence", 0.0, 1000000.0, 100.0, "clock", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("auto_sync_interval_sec", "Peer Mesh Synchronization Polling Interval", 5.0, 300.0, 30.0, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_three_way_toml_merge", "Automatic Semantic Three-Way TOML Merge", true, (14, 165, 233)))
        ),
        "CloudProjectTemplate" => Box::new(
            GenericDspNodeUi::new("CloudProjectTemplate", "Cloud Community Project Starter Template & Routing Layout", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("template_genre_archetype", "Production Template Genre Archetype", 0.0, 5.0, 0.0, "template", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("track_lane_count", "Default Pre-Configured Track Channel Count", 1.0, 64.0, 8.0, "tracks", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("default_tempo_bpm", "Initial Project Song Master Tempo BPM", 40.0, 240.0, 120.0, "BPM", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("send_bus_return_count", "Auxiliary Send Reverb/Delay Return Buses", 0.0, 8.0, 2.0, "returns", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("master_limiter_ceiling_dbfs", "Master Output Bus Limiter True Peak Ceiling", -3.0, 0.0, -0.3, "dBFS", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_embedded_stock_presets", "Load Standard Production Instrument Patches", true, (14, 165, 233)))
        ),
        "CrashSeverity" => Box::new(
            GenericDspNodeUi::new("CrashSeverity", "Diagnostic Crash Dump Exception Severity & Watchdog Classifier", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("exception_fault_level", "Runtime Audio Exception Fault Severity Level", 0.0, 3.0, 1.0, "severity", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("audio_thread_underrun_count", "Detected Real-Time Audio Buffer Underrun Count", 0.0, 100.0, 0.0, "xruns", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("buffer_recovery_timeout_ms", "Watchdog Thread Recovery Reset Timeout", 5.0, 500.0, 50.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("minidump_stack_frame_depth", "Captured Callstack Trace Frame Inspection Depth", 4.0, 64.0, 16.0, "frames", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("auto_restart_safe_mode_trigger", "Crash Threshold for Automatic Safe Mode Reboot", 1.0, 5.0, 3.0, "attempts", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_alloc_guard_watchdog", "Enforce Real-Time Heap Allocation Ban Watchdog", true, (14, 165, 233)))
        ),
        "MatrixEvent" => Box::new(
            GenericDspNodeUi::new("MatrixEvent", "Live Matrix Clip Launch Event Dispatcher & Session State Stream", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("matrix_event_type_action", "Matrix Event Action Classification", 0.0, 3.0, 0.0, "event", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("source_track_index", "Source Track Channel Index Destination", 0.0, 63.0, 0.0, "track", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("target_scene_index", "Target Scene / Row Matrix Index", 0.0, 127.0, 0.0, "scene", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("event_dispatch_phase_offset", "Transport Sub-Frame Launch Timing Phase", 0.0, 1.0, 0.0, "phase", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("event_propagation_latency_us", "Internal Lock-Free Bus Queue Dispatch Latency", 10.0, 2000.0, 120.0, "us", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_lock_free_event_bus", "Broadcast Events via Ring Buffer", true, (14, 165, 233)))
        ),
        "MidiMappingType" => Box::new(
            GenericDspNodeUi::new("MidiMappingType", "Hardware MIDI Continuous Controller Target Protocol Mapping", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("midi_control_target_protocol", "Hardware MIDI Continuous Target Type", 0.0, 2.0, 0.0, "proto", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("midi_cc_number", "Mapped MIDI Controller CC Continuous Number", 0.0, 127.0, 1.0, "CC", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("controller_min_range_val", "Mapped Parameter Minimum Normalized Range", 0.0, 1.0, 0.0, "min", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("controller_max_range_val", "Mapped Parameter Maximum Normalized Range", 0.0, 1.0, 1.0, "max", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("deadband_filtering_threshold", "Hardware Jitter Deadband Filter Width", 0.0, 0.05, 0.005, "deadband", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_per_channel_mpe_filtering", "Filter CC Messages to MPE Target Channel", true, (14, 165, 233)))
        ),
        "SlotState" => Box::new(
            GenericDspNodeUi::new("SlotState", "Interactive Clip Matrix Slot Execution Lifecycle State", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("slot_lifecycle_operational_state", "Clip Matrix Slot Current Lifecycle State", 0.0, 4.0, 0.0, "state", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("slot_playing_elapsed_fraction", "Clip Playback Phase Progress Fraction", 0.0, 1.0, 0.0, "phase", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("slot_loop_turnaround_time_ms", "Loop Seam Equal-Power Turnaround Fade Time", 1.0, 100.0, 10.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("clip_waveform_cached_lod", "Cached Waveform Display Detail Resolution", 1.0, 5.0, 3.0, "lod", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("slot_trigger_delay_frames", "Latency Aligned Trigger Delay Offset", 0.0, 2048.0, 0.0, "frames", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_slot_auto_choke_release", "Auto-Choke Simultaneous Playing Row Slots", true, (14, 165, 233)))
        ),
        "NavigationCommand" => Box::new(
            GenericDspNodeUi::new("NavigationCommand", "Session Marker Timeline Navigation & Hotkey Command Trigger", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("navigation_action_type", "Timeline Navigation Action Type", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_jump_beat", "Target Transport Navigation Timeline Beat", 0.0, 1024.0, 0.0, "beat", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chapter_loop_lead_in_beats", "Rehearsal Loop Pre-Roll Lead-In Offset", 0.0, 16.0, 4.0, "beats", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("marker_color_palette_index", "Visual Navigation Marker Color Palette Tag", 0.0, 15.0, 2.0, "id", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hotkey_debounce_interval_ms", "QWERTY Navigation Key Debounce Slew", 10.0, 500.0, 50.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_seamless_audio_scrubbing", "Enable Sample-Accurate Audio Scrubbing", true, (14, 165, 233)))
        ),
        "LicenseCompliance" => Box::new(
            GenericDspNodeUi::new("LicenseCompliance", "DAW Workspace Dependency License Compliance & Security Auditor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("license_compatibility_policy", "Dependency License Compatibility Policy", 0.0, 3.0, 0.0, "pol", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("dependency_depth_scan_limit", "Maximum Transitive Dependency Scan Depth", 1.0, 10.0, 4.0, "depth", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_transitive_dependencies", "Total Allowed Workspace Dependencies Limit", 10.0, 1000.0, 250.0, "crates", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vulnerability_severity_threshold", "Minimum Vulnerability CVSS Alert Level", 1.0, 4.0, 3.0, "cvss", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("audit_cache_ttl_hours", "Advisory Security Audit Database Cache TTL", 1.0, 168.0, 24.0, "hours", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_fail_build_on_copyleft_breach", "Fail CI/CD on Incompatible License Detection", true, (14, 165, 233)))
        ),
        "LuaScriptSandboxMode" => Box::new(
            GenericDspNodeUi::new("LuaScriptSandboxMode", "Multi-Tenant Lua Script Execution Sandbox & Memory Isolation Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("sandbox_security_isolation_level", "Lua Virtual Machine Sandbox Isolation Level", 0.0, 3.0, 0.0, "lvl", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_memory_allocation_mb", "Maximum Heap Memory Quota Allocation", 1.0, 64.0, 8.0, "MB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("instruction_cycle_quota_kips", "Execution Instruction Cycle Limit per Block", 10.0, 1000.0, 100.0, "kips", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("gc_pause_step_ratio", "Lua Garbage Collector Step Ratio Speed", 100.0, 300.0, 200.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("panic_recovery_timeout_ms", "Script Panic Watchdog Timeout Threshold", 1.0, 50.0, 5.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_realtime_audio_hook_checks", "Enforce Real-Time Audio Block Deadlines", true, (14, 165, 233)))
        ),
        "LuaDrawCommand" => Box::new(
            GenericDspNodeUi::new("LuaDrawCommand", "Scriptable GPU Custom Canvas UI Draw Command Pipeline", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("canvas_blend_mode", "GPU Vector Canvas Alpha Blend Mode", 0.0, 3.0, 1.0, "blend", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mesh_vertex_capacity_k", "Dynamic Vertex Buffer Geometry Capacity", 1.0, 64.0, 16.0, "k-verts", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("anti_aliasing_supersample_factor", "MSAA Anti-Aliasing Supersample Factor", 1.0, 4.0, 2.0, "x", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("render_target_scale_dpi", "Display DPI Scale Coordinate Scaling", 1.0, 3.0, 1.0, "scale", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("frame_rate_throttle_fps", "Maximum Visualizer Refresh Frame Rate", 30.0, 240.0, 60.0, "FPS", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_subpixel_text_cleartype", "Enable ClearType Subpixel Glyph Rasterization", true, (14, 165, 233)))
        ),
        "WorkspaceRole" => Box::new(
            GenericDspNodeUi::new("WorkspaceRole", "CRDT Collaborative Multi-User Session Access & Privilege Role", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("peer_access_authorization_role", "Collaborative Workspace Peer Authority Role", 0.0, 4.0, 2.0, "role", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("concurrent_editor_seat_limit", "Maximum Allowed Simultaneous Active Editors", 1.0, 32.0, 8.0, "users", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("conflict_resolution_priority", "Peer Write Conflict Tie-Breaking Priority", 1.0, 10.0, 5.0, "prio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("heartbeat_keepalive_interval_sec", "Peer Session Heartbeat Broadcast Interval", 1.0, 30.0, 5.0, "sec", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("network_jitter_buffer_window_ms", "CRDT Operation Re-Order Jitter Buffer", 10.0, 250.0, 50.0, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_cryptographic_peer_signing", "Sign Collaborative Packets with Ed25519 Keys", true, (14, 165, 233)))
        ),
        "CrdtOperationType" => Box::new(
            GenericDspNodeUi::new("CrdtOperationType", "Real-Time CRDT Operational Transform State Synchronization Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("crdt_delta_sync_strategy", "Distributed CRDT Document Mutation Strategy", 0.0, 3.0, 1.0, "strat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vector_clock_lamport_timestamp", "Logical Lamport Clock Sequence Timestamp", 0.0, 1000000.0, 1.0, "ticks", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("peer_node_identifier", "Distributed Workstation Unique Peer Machine ID", 1.0, 256.0, 1.0, "id", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tombstone_garbage_collection_sec", "Deleted Item Tombstone Purge Lifetime", 60.0, 3600.0, 300.0, "sec", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("delta_compression_zstd_level", "Network Wire Delta Zstandard Compression Level", 1.0, 9.0, 3.0, "lvl", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_causal_dependency_validation", "Verify Causal Dependencies Before Application", true, (14, 165, 233)))
        ),
        "GitMicroCommitDag" => Box::new(
            GenericDspNodeUi::new("GitMicroCommitDag", "Session Directed Acyclic Graph Git Micro-Commit History Visualizer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("commit_graph_view_mode", "Git Session DAG Visualization Layout Mode", 0.0, 3.0, 1.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_history_entries_cached", "Maximum Cached Historical Commits Buffer", 10.0, 500.0, 100.0, "commits", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("auto_commit_coalesce_window_sec", "Auto-Commit Edit Coalescing Idle Window", 1.0, 60.0, 5.0, "sec", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("snapshot_diff_detail_verbosity", "Structural Diff Inspection Verbosity Level", 1.0, 3.0, 2.0, "lvl", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("branch_visual_color_saturation", "Branch Visual Lane Hue Saturation Palette", 0.0, 1.0, 0.8, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_instant_checkout_preview", "Instant Audio Preview on Commit Hover", true, (14, 165, 233)))
        ),
        "ClapPluginExportConfig" => Box::new(
            GenericDspNodeUi::new("ClapPluginExportConfig", "CLAP Audio Plugin Binary Code Generator & Cross-Platform Compiler", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("clap_export_target_architecture", "CLAP Audio Plugin Binary Target Architecture", 0.0, 3.0, 0.0, "arch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("simd_vector_width_bits", "Target Vector SIMD Register Instruction Width", 128.0, 512.0, 256.0, "bits", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_support_ceiling_khz", "Plugin Maximum Supported Audio Sample Rate", 44.1, 384.0, 192.0, "kHz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("parameter_smoothing_buffer_samples", "Host Parameter Automation Smoothing Buffer", 16.0, 256.0, 64.0, "spl", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("binary_optimization_effort", "LLVM Compiler Binary Optimization Level", 1.0, 3.0, 3.0, "opt", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_clap_gui_extensions", "Bundle Hardware-Accelerated egui Surface", true, (14, 165, 233)))
        ),
        "AssetBlake3Verifier" => Box::new(
            GenericDspNodeUi::new("AssetBlake3Verifier", "Cryptographic BLAKE3 Audio Asset Integrity & Deduplication Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("verification_audit_mode", "Audio Asset Checksum Verification Mode", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("parallel_hash_worker_threads", "Parallel BLAKE3 Hashing Worker Threads", 1.0, 16.0, 4.0, "threads", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("read_buffer_chunk_size_kb", "Disk File Streaming Read Chunk Size", 64.0, 1024.0, 256.0, "KB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("max_recovery_search_depth", "Missing Sample Auto-Relocate Search Depth", 1.0, 8.0, 3.0, "dirs", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("io_throttle_rate_mb_s", "Background Disk Read Rate Throttle Limit", 10.0, 500.0, 100.0, "MB/s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_automatic_duplicate_symlink", "Deduplicate Redundant Identical Samples", true, (14, 165, 233)))
        ),
        "MarkerConfig" => Box::new(
            GenericDspNodeUi::new("MarkerConfig", "Session Timeline Marker & Navigation Anchor Config", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("timeline_beat_position", "Quarter Note Beat Timeline Start Position", 0.0, 4096.0, 0.0, "beats", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("marker_color_scheme", "Arrangement Section Palette Color Index", 0.0, 15.0, 2.0, "color", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("loop_length_beats", "Associated Cycle Loop Playback Region Length", 0.0, 256.0, 16.0, "beats", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tempo_bpm_override", "Marker Cue Automatic Tempo Change Override", 20.0, 300.0, 120.0, "BPM", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("time_signature_numerator", "Section Time Signature Beats per Measure", 1.0, 16.0, 4.0, "beats", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_loop_cycle_on_locate", "Automatically Engage Loop Region on Navigate", false, (14, 165, 233)))
        ),
        "AutomationLaneConfig" => Box::new(
            GenericDspNodeUi::new("AutomationLaneConfig", "Multi-Track Parameter Automation Lane Configuration", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("automation_record_mode", "Automation Armed Mode (Read, Touch, Latch, Write)", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("minimum_value_display_clamp", "Visual Lane Vertical Minimum Display Bound", -100.0, 100.0, 0.0, "val", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("maximum_value_display_clamp", "Visual Lane Vertical Maximum Display Bound", -100.0, 100.0, 1.0, "val", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lane_vertical_height_px", "Timeline Automation Lane Track Height", 24.0, 240.0, 64.0, "px", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bezier_reduction_tolerance", "Point Decimation Thinning Error Tolerance", 0.0001, 0.05, 0.002, "tol", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_lane_bypass_lock", "Bypass Automation Playback and Lock Points", false, (14, 165, 233)))
        ),
        "MidiMappingConfig" => Box::new(
            GenericDspNodeUi::new("MidiMappingConfig", "Hardware MIDI CC & Pitch Wheel Target Mapping Config", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("midi_input_channel", "Target MIDI Channel Number (1-16, 0=Omni)", 0.0, 16.0, 1.0, "ch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("controller_number_cc", "Hardware Continuous Controller CC Number", 0.0, 127.0, 1.0, "CC", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("output_parameter_min", "Scaled Parameter Output Value at Minimum CC", 0.0, 1.0, 0.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("output_parameter_max", "Scaled Parameter Output Value at Maximum CC", 0.0, 1.0, 1.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("response_curve_exponent", "Transfer Function Curvature Power Exponent", 0.2, 5.0, 1.0, "exp", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_bidirectional_motor_fader_feedback", "Send CC Updates to Motorized Fader Surface", true, (14, 165, 233)))
        ),
        "AssetConfig" => Box::new(
            GenericDspNodeUi::new("AssetConfig", "Audio Sample & Impulse Response Asset Descriptor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("asset_storage_policy", "Asset Memory Allocation & Streaming Cache Mode", 0.0, 3.0, 1.0, "policy", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_target_hz", "Asset Target Resampling Sample Rate", 22050.0, 192000.0, 48000.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("channel_count_channels", "Audio Channel Layout Configuration Count", 1.0, 8.0, 2.0, "ch", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pre_load_buffer_size_kb", "Direct-From-Disk Streaming Preload Buffer", 16.0, 2048.0, 256.0, "KB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("root_key_pitch_center", "Sampler Multi-Sample Pitch Mapping Center Key", 0.0, 127.0, 60.0, "MIDI", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_blake3_integrity_check", "Verify File Cryptographic BLAKE3 Checksum", true, (14, 165, 233)))
        ),
        "ConnectionConfig" => Box::new(
            GenericDspNodeUi::new("ConnectionConfig", "Modular Audio & Modulation Graph Edge Router", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("connection_signal_type", "Signal Transmission Type (Audio, CV, MIDI, Bus)", 0.0, 3.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("attenuverter_gain_factor", "Signal Attenuation & Inversion Gain Multiplier", -2.0, 2.0, 1.0, "gain", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("signal_slew_filter_cutoff_hz", "Anti-Click Port Modulation Slew Bandwidth", 10.0, 10000.0, 1000.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("feedback_delay_samples", "Feedback Cycle One-Sample Delay Compensation", 0.0, 128.0, 0.0, "smp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pan_spread_distribution", "Stereo Cable Cross-Bleed & Spread Factor", 0.0, 1.0, 0.0, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("is_connection_active", "Engage Signal Routing Connection Path", true, (14, 165, 233)))
        ),
        "TrackConfig" => Box::new(
            GenericDspNodeUi::new("TrackConfig", "Multi-Track Channel Strip & Audio Mixer Config", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("fader_volume_gain_db", "Channel Strip Master Fader Output Gain", -60.0, 12.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pan_potentiometer", "Stereo Balance & Spatial Panning Position", -1.0, 1.0, 0.0, "pan", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("aux_send_a_level_db", "Auxiliary Send A Post-Fader Send Gain", -60.0, 6.0, -12.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("aux_send_b_level_db", "Auxiliary Send B Post-Fader Send Gain", -60.0, 6.0, -18.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("channel_color_tag", "Mixer Channel Strip Visual Color Tag Index", 0.0, 15.0, 3.0, "color", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("mute_channel_switch", "Mute Audio Track Output to Mix Bus", false, (14, 165, 233)))
        ),
        "TransportConfig" => Box::new(
            GenericDspNodeUi::new("TransportConfig", "Master Audio Engine Transport & Clock Timing Config", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("master_tempo_bpm", "Master Project Transport Tempo in BPM", 20.0, 300.0, 120.0, "BPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("time_signature_numerator", "Measures Time Signature Metric Numerator", 1.0, 16.0, 4.0, "num", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("time_signature_denominator", "Metric Subdivision Denominator Power", 1.0, 16.0, 4.0, "den", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("loop_cycle_start_beat", "Loop Cycle Playback Left Boundary Position", 0.0, 4096.0, 0.0, "beats", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("loop_cycle_end_beat", "Loop Cycle Playback Right Boundary Position", 0.0, 4096.0, 16.0, "beats", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_transport_looping", "Enable Master Transport Cycle Playback Looping", true, (14, 165, 233)))
        ),
        "ProjectMetadata" => Box::new(
            GenericDspNodeUi::new("ProjectMetadata", "Project Master Identity, Metadata & Licensing Config", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("project_schema_version", "Project TOML Serialization Schema Version", 1.0, 10.0, 1.0, "ver", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_audio_sample_rate_hz", "Nominal Project Master Sample Rate Target", 44100.0, 192000.0, 48000.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("master_headroom_target_lufs", "Target Integrated Loudness Mastering Standard", -30.0, -6.0, -14.0, "LUFS", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("auto_save_snapshot_interval_min", "Background Backup Auto-Save Period", 1.0, 60.0, 5.0, "min", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("collaborative_access_permissions", "Multi-User CRDT Session Access Level", 0.0, 3.0, 1.0, "perm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_session_crash_protection", "Enable Real-Time Crash Dump Auto-Recovery", true, (14, 165, 233)))
        ),
        "ProjectConfig" => Box::new(
            GenericDspNodeUi::new("ProjectConfig", "Master DAW Session & Project Document Manifest", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("master_sample_rate_hz", "Master Engine Target Audio Sample Rate", 44100.0, 192000.0, 48000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("loop_start_beat", "Playback Loop Cycle Start Position", 0.0, 4096.0, 0.0, "beats", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("loop_end_beat", "Playback Loop Cycle End Position", 0.0, 4096.0, 16.0, "beats", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("punch_in_beat", "Automated Punch-In Record Marker", 0.0, 4096.0, 0.0, "beats", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tempo_bpm", "Nominal Project Transport Tempo", 20.0, 300.0, 120.0, "BPM", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("loop_enabled", "Enable Timeline Cycle Playback Looping", true, (14, 165, 233)))
        ),
        "SequenceConfig" => Box::new(
            GenericDspNodeUi::new("SequenceConfig", "Polymetric Track Sequence & Clip Pattern Config", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("start_beat", "Clip Arrangement Start Beat Location", 0.0, 4096.0, 0.0, "beats", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("step_division", "Tracker Grid Step Beat Division Multiplier", 0.0625, 4.0, 0.25, "beats", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gain", "Clip Playback Output Trim Gain Factor", 0.0, 4.0, 1.0, "x", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("time_stretch", "Polyphonic Time-Stretch Expansion Ratio", 0.25, 4.0, 1.0, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("fade_in", "Clip Head Crossfade Fade-In Duration", 0.0, 16.0, 0.0, "beats", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("is_reversed", "Reverse Note and Step Playback Sequence", false, (14, 165, 233)))
        ),
        "NodeConfig" => Box::new(
            GenericDspNodeUi::new("NodeConfig", "Modular DSP Graph Node Configuration Schema", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("node_instance_id", "Graph Node Instance Topology Identifier", 1.0, 1024.0, 1.0, "id", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bypass_crossfade_ms", "Smooth Node Bypass Crossfade Slew Time", 1.0, 100.0, 15.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("oversampling_factor", "Internal DSP Voice Oversampling Multiplier", 1.0, 8.0, 1.0, "x", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("channel_routing_mask", "Audio Channel Routing Input Mask", 0.0, 255.0, 3.0, "mask", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("processing_precision", "Floating Point Internal DSP Precision", 0.0, 3.0, 0.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_node_processing", "Engage Modular Node in Audio DAG", true, (14, 165, 233)))
        ),
        "SystemSettings" => Box::new(
            GenericDspNodeUi::new("SystemSettings", "Summoner Host Audio & System Preferences", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("buffer_size_samples", "Audio Hardware Buffer Size in Samples", 64.0, 2048.0, 512.0, "smp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_sample_rate_hz", "Hardware Audio Driver Output Sample Rate", 44100.0, 192000.0, 48000.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dsp_thread_pool_count", "Real-Time Parallel Audio Worker Threads", 1.0, 64.0, 8.0, "cores", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("theme_preset", "Summoner GUI Visual Theme Preset", 0.0, 3.0, 0.0, "theme", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("telemetry_enabled", "Opt-In Anonymous Diagnostic Telemetry", false, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("auto_update_enabled", "Automatically Check for DAW Application Updates", true, (14, 165, 233)))
        ),
        "CrashDump" => Box::new(
            GenericDspNodeUi::new("CrashDump", "Telemetry Crash Dump & Diagnostic Report", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("stack_trace_depth", "Captured Call Stack Frame Trace Depth", 1.0, 128.0, 24.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("log_context_lines", "Diagnostic Ring Buffer Log Context Lines", 10.0, 500.0, 50.0, "lines", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("system_memory_usage_mb", "Host System Memory Footprint at Crash", 128.0, 65536.0, 1024.0, "MB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("crash_severity", "Panic Severity Classification Level", 0.0, 3.0, 1.0, "level", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("failing_subsystem", "Failing Architecture Subsystem Identifier", 0.0, 4.0, 0.0, "sub", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("auto_generate_minidump", "Generate Compressed Minidump ZIP Archive", true, (14, 165, 233)))
        ),
        "CrashDumpSummaryReport" => Box::new(
            GenericDspNodeUi::new("CrashDumpSummaryReport", "Aggregated Crash Diagnostics & Stability Summary", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("total_dumps_analyzed", "Total Historical Crash Dumps Parsed", 1.0, 1000.0, 12.0, "dumps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("critical_severity_count", "Critical Severity Incident Count", 0.0, 100.0, 0.0, "dumps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("average_mtbf_hours", "Mean Time Between Subsystem Failures (MTBF)", 1.0, 720.0, 168.0, "hrs", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("primary_root_cause", "Most Frequent Panic Root Cause Signature", 0.0, 3.0, 1.0, "sig", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("generate_remediation_plan", "Compile Automated Remediation Checklist", true, (14, 165, 233)))
        ),
        "RecoveryPoint" => Box::new(
            GenericDspNodeUi::new("RecoveryPoint", "Transactional Session Snapshot Recovery Point", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("snapshot_index", "Sequential Recovery Point Index Number", 1.0, 1000.0, 1.0, "idx", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("snapshot_size_kb", "Serialized Snapshot Document Size on Disk", 1.0, 65536.0, 128.0, "KB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("auto_snapshot_frequency_min", "Auto-Snapshot Background Period in Minutes", 1.0, 60.0, 5.0, "min", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("snapshot_storage_tier", "Recovery Point Storage Destination", 0.0, 3.0, 0.0, "tier", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("verify_snapshot_checksum", "Verify SHA-256 Snapshot Integrity on Write", true, (14, 165, 233)))
        ),
        "RenderJobSpec" => Box::new(
            GenericDspNodeUi::new("RenderJobSpec", "Offline Stem Render Farm Job Specification", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("render_priority", "Background Thread Scheduling Priority", 1.0, 10.0, 5.0, "prio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("progress_percentage", "Offline Audio Rendering Completion Progress", 0.0, 100.0, 0.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("target_sample_rate_hz", "Rendered Audio File Sample Rate", 22050.0, 192000.0, 48000.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("target_format", "Audio File Container and Compression Format", 0.0, 3.0, 0.0, "fmt", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bit_depth_resolution", "Output Audio Sample Bit Depth Resolution", 0.0, 3.0, 1.0, "bits", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("normalize_peak_levels", "Normalize Output Stems to -0.1 dBFS Peak", true, (14, 165, 233)))
        ),
        "CrdtOp" => Box::new(
            GenericDspNodeUi::new("CrdtOp", "Real-Time Collaborative CRDT Operation", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("site_id_index", "Authoring Peer Network Site Index Identifier", 0.0, 128.0, 1.0, "site", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("op_sequence_clock", "Monotonic Sequence Counter Clock Value", 1.0, 1000000.0, 1.0, "seq", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("parameter_delta_value", "Floating-Point Parameter Modification Delta", -1.0, 1.0, 0.0, "delta", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("operation_kind", "CRDT Edit Operation Payload Category", 0.0, 4.0, 2.0, "kind", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("is_conflict_free_merged", "Verify Automatic Deterministic Convergence", true, (14, 165, 233)))
        ),
        "VectorClock" => Box::new(
            GenericDspNodeUi::new("VectorClock", "Distributed Multi-Peer Causal Vector Clock", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("total_peer_sites", "Number of Participating Collaborative Sites", 1.0, 64.0, 4.0, "peers", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("local_clock_tick", "Local Workstation Logical Clock Tick Value", 0.0, 100000.0, 42.0, "ticks", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_concurrency_skew", "Maximum Observed Multi-Peer Clock Skew", 0.0, 1000.0, 2.0, "ticks", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("causal_ordering_mode", "Event Causal Sequencing Arbitration Mode", 0.0, 3.0, 1.0, "order", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_automatic_pruning", "Prune Stale Vector Clock Entries for Inactive Peers", true, (14, 165, 233)))
        ),
        "RemoteUserCursor" => Box::new(
            GenericDspNodeUi::new("RemoteUserCursor", "Collaborative Remote User Arrangement Cursor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("playhead_beat", "Remote Peer Current Playhead Beat Position", 0.0, 4096.0, 32.0, "beats", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("selected_track_id", "Selected Channel Strip or Track Index", 0.0, 128.0, 1.0, "trk", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("selected_note_index", "Selected Note or Tracker Step Index Number", 0.0, 1024.0, 0.0, "step", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("user_color_tag", "Remote Collaborator Identity Color Palette", 0.0, 4.0, 0.0, "col", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("broadcast_cursor_presence", "Broadcast Local Cursor Position to Remote Peers", true, (14, 165, 233)))
        ),
        "NetworkStatus" => Box::new(
            GenericDspNodeUi::new("NetworkStatus", "Collaborative P2P Network Connection Telemetry", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("round_trip_ping_ms", "Peer Mesh Round-Trip Transmission Latency", 1.0, 500.0, 24.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("packet_loss_percentage", "UDP Network Packet Loss Rate Ratio", 0.0, 50.0, 0.1, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("peer_connection_count", "Active Peer Workstations Connected in Mesh", 0.0, 32.0, 3.0, "peers", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("network_transport_protocol", "Peer-to-Peer Transport Protocol Architecture", 0.0, 3.0, 0.0, "proto", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("is_online", "Collaborative Peer Network Status Online", true, (14, 165, 233)))
        ),
        "LuaScriptConfig" => Box::new(
            GenericDspNodeUi::new("LuaScriptConfig", "Embedded Lua Procedural Script Configuration", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("bound_midi_cc", "Hardware MIDI CC Target Control Number", 0.0, 127.0, 16.0, "CC", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_execution_cycles", "Real-Time CPU Cycle Budget per Audio Block", 1000.0, 500000.0, 50000.0, "cyc", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("memory_allocation_limit_kb", "Lua Sandbox Memory Heap Quota in Kilobytes", 64.0, 8192.0, 512.0, "KB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("script_execution_hook", "Audio Processing Script Invocation Hook", 0.0, 3.0, 0.0, "hook", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("sandbox_fs", "Enforce Strict Read-Only Filesystem Sandbox", true, (14, 165, 233)))
        ),
        "LuaScriptErrorRecovery" => Box::new(
            GenericDspNodeUi::new("LuaScriptErrorRecovery", "Fault-Tolerant Lua Script Runtime Error Recovery", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("consecutive_error_count", "Consecutive Runtime Exception Counter", 0.0, 50.0, 0.0, "errs", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("restart_cooldown_ms", "Sandbox Auto-Restart Holdoff Delay", 50.0, 2000.0, 250.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("error_ring_buffer_depth", "Captured Script Error History Depth", 1.0, 32.0, 8.0, "logs", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("recovery_action_policy", "Uncaught Exception Recovery Policy", 0.0, 3.0, 0.0, "act", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("has_error", "Lua Script Runtime Error Currently Active", false, (14, 165, 233)))
        ),
        "LuaScriptInfo" => Box::new(
            GenericDspNodeUi::new("LuaScriptInfo", "Lua Procedural Script Metadata & Signature Manifest", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("api_version_major", "Summoner Lua DSP API Major Version", 1.0, 10.0, 1.0, "ver", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("exported_function_count", "Total Global Functions Exported by Script", 1.0, 64.0, 3.0, "funcs", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("script_loc_count", "Total Source Code Lines of Code (LOC)", 10.0, 2000.0, 85.0, "lines", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("script_category", "Procedural Script Architectural Domain", 0.0, 3.0, 0.0, "dom", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("require_cryptographic_signature", "Verify Author GPG Cryptographic Signature", false, (14, 165, 233)))
        ),
        "LuaTestRunner" => Box::new(
            GenericDspNodeUi::new("LuaTestRunner", "Automated Procedural Lua DSP Unit Test Runner", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("float_tolerance_epsilon", "Numerical Floating-Point Equality Epsilon", 0.0000001, 0.01, 0.000001, "eps", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("test_timeout_limit_ms", "Individual Test Execution Timeout Limit", 10.0, 5000.0, 200.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_assertion_count", "Maximum Assertions Evaluated per Test Suite", 10.0, 10000.0, 1000.0, "asserts", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("test_execution_mode", "Unit Test Execution Trigger Mode", 0.0, 3.0, 0.0, "mode", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("halt_on_first_failure", "Abort Test Suite Execution on First Assertion Failure", false, (14, 165, 233)))
        ),
        "LuaTestResult" => Box::new(
            GenericDspNodeUi::new("LuaTestResult", "Unit Test Execution Result & Diagnostic Reporter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("execution_time_us", "Test Case Execution Elapsed Duration", 0.1, 10000.0, 45.0, "us", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("assertions_passed_count", "Total Successful Assertions in Test Case", 0.0, 500.0, 12.0, "pass", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("assertions_failed_count", "Total Failed Assertions in Test Case", 0.0, 50.0, 0.0, "fail", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("result_verdict", "Unit Test Diagnostic Overall Verdict", 0.0, 3.0, 0.0, "res", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("passed", "Test Suite Verification Case Passed Cleanly", true, (14, 165, 233)))
        ),
        "LuaUsageAnalytics" => Box::new(
            GenericDspNodeUi::new("LuaUsageAnalytics", "Real-Time Lua DSP Execution Profiler & Analytics", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("total_invocations_count", "Cumulative Script Function Invocations", 0.0, 10000000.0, 44100.0, "calls", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("peak_cycle_cost", "Peak CPU Cycles Measured per Audio Callback", 100.0, 200000.0, 12500.0, "cyc", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("average_dsp_load_pct", "Average DSP Audio Thread Load Contribution", 0.0, 100.0, 1.8, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("heap_allocation_rate_kps", "Dynamic Memory Allocation Rate per Second", 0.0, 1024.0, 0.0, "KB/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_profiler_sampling", "Engage Real-Time High-Resolution Profiler", true, (14, 165, 233)))
        ),
        "MarketplacePlugin" => Box::new(
            GenericDspNodeUi::new("MarketplacePlugin", "Community DSP Plugin & Extension Package Manifest", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("user_rating_stars", "Community User Review Average Rating", 1.0, 5.0, 4.8, "stars", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("total_downloads_count", "Verified Total Community Download Count", 0.0, 100000.0, 3420.0, "dl", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("user_reviews_count", "Total Written Community User Reviews", 0.0, 1000.0, 45.0, "rev", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("package_license", "Open-Source / Commercial Package License", 0.0, 3.0, 0.0, "lic", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("is_verified_by_team", "Deepmind / Summoner Official Security Audit Verified", true, (14, 165, 233)))
        ),
        "DependencyAuditReport" => Box::new(
            GenericDspNodeUi::new("DependencyAuditReport", "Cargo Dependency Security & License Audit Report", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("total_workspace_crates", "Summoner Workspace Internal Crate Count", 1.0, 32.0, 6.0, "crates", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("total_dependencies_audited", "Total Third-Party Cargo Dependencies Scanned", 10.0, 1000.0, 142.0, "deps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("vulnerabilities_found", "Known CVE Security Vulnerabilities Detected", 0.0, 20.0, 0.0, "CVEs", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wildcard_dependencies_found", "Disallowed Wildcard Version Specifications", 0.0, 20.0, 0.0, "wild", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("is_security_compliant", "Summoner Enterprise Security Compliance Certified", true, (14, 165, 233)))
        ),
        "WorkspaceCrateAudit" => Box::new(
            GenericDspNodeUi::new("WorkspaceCrateAudit", "Workspace Internal Crate Integrity & License Validator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("internal_crate_index", "Workspace Crate Ordinal Index in Topological Sort", 1.0, 16.0, 1.0, "idx", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("direct_dependency_count", "Direct First-Party & Third-Party Dependencies", 0.0, 64.0, 8.0, "deps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("loc_codebase_volume", "Crate Total Lines of Pure Rust Code (LOC)", 100.0, 50000.0, 4200.0, "LOC", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("crate_domain_tier", "Architectural Domain Layer Classification", 0.0, 4.0, 1.0, "tier", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("is_license_header_present", "Verify Open-Source License Header in All Files", true, (14, 165, 233)))
        ),
        "AuditedCrateDependency" => Box::new(
            GenericDspNodeUi::new("AuditedCrateDependency", "Audited Crate Dependency License & Integrity Check", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("version_req", "Dependency Semantic Version Requirement Range", 0.0, 100.0, 1.0, "ver", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("license_compliance", "License Compliance Tier Classification", 0.0, 4.0, 0.0, "tier", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("is_wildcard", "Disallowed Wildcard Version Specifier Detected", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("is_offline_safe", "Crate Source Embedded for Air-Gapped Builds", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("audit_severity_score", "Dependency Vulnerability Audit Severity Score", 0.0, 10.0, 0.0, "score", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("direct_dependents", "Internal Workspace Crates Depending on Crate", 1.0, 16.0, 3.0, "crates", (52, 211, 153)))
        ),
        "LuaAutomationOnlyGuard" => Box::new(
            GenericDspNodeUi::new("LuaAutomationOnlyGuard", "Lua Automation Context Execution Sandbox Guard", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("automation_only", "Strict Automation Thread Only Execution Gate", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("context_security_level", "Runtime Execution Context Security Isolation", 0.0, 3.0, 2.0, "level", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("blocked_evaluations", "Disallowed Audio-Thread Evaluation Rejections", 0.0, 1000.0, 0.0, "blocks", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("allow_dsp_hooks", "Allow Whitelisted Pure Realtime DSP Blocks", false, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("sandbox_timeout_ms", "Max Execution Time Limit Before Thread Abort", 0.1, 50.0, 2.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("quarantine_violations", "Script Quarantine Violation Trigger Threshold", 1.0, 10.0, 3.0, "violations", (52, 211, 153)))
        ),
        "LuaClipboard" => Box::new(
            GenericDspNodeUi::new("LuaClipboard", "Sandboxed Lua System Clipboard Text Buffer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("buffer_capacity_kb", "Clipboard Buffer Maximum Capacity Limit", 1.0, 1024.0, 64.0, "KB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("content_length_chars", "Active Buffer Character Content Length", 0.0, 65536.0, 256.0, "chars", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("read_access_count", "Cumulative Clipboard Read Operations", 0.0, 10000.0, 14.0, "reads", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("write_access_count", "Cumulative Clipboard Write Operations", 0.0, 10000.0, 6.0, "writes", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("sanitize_escapes", "Sanitize Control Characters & ANSI Sequences", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("is_clipboard_locked", "Lock Buffer Against External Script Overwrite", false, (52, 211, 153)))
        ),
        "LuaFileWatcher" => Box::new(
            GenericDspNodeUi::new("LuaFileWatcher", "Live Lua Script Filesystem Hot-Reload Watcher", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("poll_interval_ms", "Filesystem Modification Polling Rate Interval", 10.0, 2000.0, 100.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("debounce_window_ms", "Write Flush Event Debounce Window", 5.0, 500.0, 50.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("reload_event_count", "Total Hot-Reload Script Invocations", 0.0, 500.0, 3.0, "reloads", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_recompile", "Automatic Syntax Validation Before Hot Reload", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("preserve_dsp_state", "Preserve Internal Parameter State Across Reload", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("watch_active_status", "Filesystem Directory Watcher Thread Running", true, (52, 211, 153)))
        ),
        "LuaGitScriptTracker" => Box::new(
            GenericDspNodeUi::new("LuaGitScriptTracker", "Lua Script Git Version Tracking & Hash Ledger", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("tracked_scripts_count", "Total Project Lua Scripts in Version Control", 1.0, 100.0, 8.0, "scripts", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("commit_history_depth", "Historical Commit Graph Retained Checkpoints", 1.0, 1000.0, 25.0, "commits", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("blake3_hash_valid", "Verify Content Integrity Against Blake3 Hash", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("uncommitted_deltas", "Modified Scripts With Uncommitted Local Changes", 0.0, 50.0, 1.0, "deltas", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_checkpoint_on_save", "Auto-Create Git Checkpoint on Project Save", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("git_branch_id", "Active Version Control Working Branch Index", 0.0, 16.0, 0.0, "branch", (52, 211, 153)))
        ),
        "LuaProjectBuilder" => Box::new(
            GenericDspNodeUi::new("LuaProjectBuilder", "Procedural Lua DAW Project & Track Graph Builder", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("project_bpm", "Procedural Project Master Tempo Setting", 20.0, 300.0, 120.0, "BPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("track_count", "Generated Multi-Track Channel Count", 1.0, 128.0, 8.0, "tracks", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("clip_regions_count", "Procedurally Placed Timeline Audio Regions", 0.0, 512.0, 32.0, "clips", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_khz", "Project Master Audio Clock Sample Rate", 44.1, 192.0, 48.0, "kHz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("time_signature_num", "Time Signature Beats Per Measure Numerator", 1.0, 16.0, 4.0, "beats", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("enable_master_limiter", "Insert True-Peak Limiter on Master Output Bus", true, (52, 211, 153)))
        ),
        "LuaScriptAnalytics" => Box::new(
            GenericDspNodeUi::new("LuaScriptAnalytics", "Lua Script Performance Analytics & Execution Profiler", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("telemetry_opt_in", "Enable Performance Metric Collection Opt-In", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("total_scripts_profiled", "Active Monitored Procedural Scripts Count", 1.0, 64.0, 5.0, "scripts", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("total_runtime_ms", "Cumulative Script Execution Duration", 0.0, 100000.0, 420.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("average_call_time_us", "Average Script Invocation Wall Time", 0.5, 5000.0, 8.5, "us", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("peak_memory_usage_kb", "Peak Memory Consumed by Script Execution", 16.0, 32768.0, 512.0, "KB", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("profiler_sampling_rate", "Statistical Profiling Sampling Frequency", 10.0, 1000.0, 100.0, "Hz", (52, 211, 153)))
        ),
        "LuaScriptInspectorState" => Box::new(
            GenericDspNodeUi::new("LuaScriptInspectorState", "Real-Time Lua Runtime Variable Inspector Panel", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("inspected_variables", "Total Live Monitored Script Variables Count", 0.0, 256.0, 16.0, "vars", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("last_update_frame", "Last Processed Audio Frame Index Offset", 0.0, 1000000.0, 48000.0, "frame", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("refresh_rate_fps", "Inspector GUI Surface Refresh Frame Rate", 10.0, 120.0, 60.0, "FPS", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("pause_on_change", "Pause Audio Callback on Monitored Value Mutation", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("display_hex_floats", "Display Floating Point Numbers in Hexadecimal", false, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("max_history_entries", "Historical Variable Value State Buffer Depth", 1.0, 100.0, 20.0, "states", (52, 211, 153)))
        ),
        "MarketplaceScriptEntry" => Box::new(
            GenericDspNodeUi::new("MarketplaceScriptEntry", "Community Lua DSP Script Marketplace Manifest", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("script_version_major", "Marketplace Script Semantic Major Version", 0.0, 99.0, 1.0, "ver", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("script_version_minor", "Marketplace Script Semantic Minor Version", 0.0, 99.0, 2.0, "ver", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("user_star_rating", "Community Crowd-Sourced Star Rating Score", 0.0, 5.0, 4.9, "stars", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("download_count", "Total Community Verified Script Downloads", 0.0, 100000.0, 3420.0, "downloads", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("comments_count", "Community Review Discussion Comments Count", 0.0, 1000.0, 18.0, "comments", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("is_curated_verified", "Verified Summoner Core Developer Script Seal", true, (52, 211, 153)))
        ),
        "CloudPullRequest" => Box::new(
            GenericDspNodeUi::new("CloudPullRequest", "Collaborative Cloud Project Branch Merge Request", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("pr_id", "Federated Project Pull Request Numeric ID", 1.0, 999999.0, 1042.0, "id", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("changed_tracks", "Divergent Arrangement Tracks Count", 0.0, 64.0, 4.0, "tracks", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("merge_conflict_count", "Automated Three-Way Merge Conflict Tally", 0.0, 50.0, 0.0, "conflicts", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("review_approvals", "Peer Peer-Review Cryptographic Signatures", 0.0, 10.0, 2.0, "reviews", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("ci_pipeline_status", "Automated Audio Regression CI Pipeline Status", 0.0, 3.0, 2.0, "status", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("target_branch", "Destination Merge Target Branch", 0.0, 3.0, 0.0, "branch", (52, 211, 153)))
        ),
        "PresetComment" => Box::new(
            GenericDspNodeUi::new("PresetComment", "Cloud Community Preset Discussion & Feedback Item", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("comment_id", "Preset Comment Entity Unique Identifier", 1.0, 999999.0, 1.0, "id", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("timestamp_epoch", "Normalized Comment Post Timestamp Epoch", 0.0, 2000000000.0, 1780000000.0, "epoch", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("user_rating", "Individual User Rating Score Contribution", 1.0, 5.0, 5.0, "stars", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("upvote_count", "Helpful Community Review Upvote Count", 0.0, 10000.0, 42.0, "upvotes", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("is_verified_owner", "Verified Hardware / License Owner Badge", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("parent_reply_id", "Parent Comment Thread Reply Identifier", 0.0, 999999.0, 0.0, "id", (52, 211, 153)))
        ),
        "ScriptMergeConflict" => Box::new(
            GenericDspNodeUi::new("ScriptMergeConflict", "Collaborative Script Three-Way Merge Conflict Resolver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("conflict_line_number", "Conflicting Script Source Code Line Number", 1.0, 5000.0, 42.0, "line", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("active_conflicts_count", "Total Unresolved Concurrent Merge Collisions", 0.0, 50.0, 1.0, "conflicts", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("resolution_strategy", "Merge Resolution Strategy Selection", 0.0, 3.0, 0.0, "strat", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("diff_context_lines", "Divergence Context Inspection Window Lines", 1.0, 20.0, 3.0, "lines", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_resolve_whitespace", "Automatically Resolve Whitespace Discrepancies", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("syntax_safety_verified", "Validate Merged Syntax Before Committing", true, (52, 211, 153)))
        ),
        "UserSessionMetric" => Box::new(
            GenericDspNodeUi::new("UserSessionMetric", "Real-Time Audio Performance & Latency Telemetry", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("dsp_load_pct", "Real-Time Audio Thread DSP Load Percentage", 0.0, 100.0, 18.5, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("buffer_underruns", "Session Accumulated Buffer Underrun / XRun Tally", 0.0, 1000.0, 0.0, "xruns", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("latency_roundtrip_ms", "Driver Audio Roundtrip Latency in Milliseconds", 0.5, 100.0, 5.8, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("jitter_std_dev_us", "Audio Buffer Callback Timing Jitter Deviation", 0.1, 500.0, 4.2, "us", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("active_voice_count", "Active Polyphonic DSP Synthesizer Voice Count", 0.0, 256.0, 32.0, "voices", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_khz", "Operating Audio Engine Hardware Sample Rate", 44.1, 192.0, 48.0, "kHz", (52, 211, 153)))
        ),
        "TelemetryEvent" => Box::new(
            GenericDspNodeUi::new("TelemetryEvent", "Distributed Analytics & Diagnostic Telemetry Event", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("event_category", "Diagnostic Event Subsystem Category", 0.0, 5.0, 1.0, "cat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("severity_level", "Event Severity Classification Level", 0.0, 4.0, 0.0, "level", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("duration_us", "Event Execution Elapsed Time in Microseconds", 0.0, 100000.0, 150.0, "us", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("memory_delta_kb", "Resident Set Memory Allocation Differential", -10240.0, 10240.0, 0.0, "KB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("thread_priority", "Executing Thread OS Scheduling Priority", 0.0, 99.0, 80.0, "prio", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("breadcrumbs_count", "Preceding Diagnostic Breadcrumb Log Depth", 0.0, 100.0, 12.0, "items", (52, 211, 153)))
        ),
        "ProjectError" => Box::new(
            GenericDspNodeUi::new("ProjectError", "Project File Serialization & TOML Parser Diagnostics", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("error_kind_code", "Project Error Classification Enum Code", 0.0, 5.0, 0.0, "code", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("corrupted_line_number", "Estimated Corrupted Configuration File Line", 0.0, 10000.0, 0.0, "line", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("backup_recovery_available", "Automatic Backup Recovery Snapshot Available", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("error_severity", "Diagnostic Fault Severity Level Rating", 0.0, 3.0, 1.0, "level", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("recovery_attempts", "Automated Parser Error Recovery Retries", 0.0, 10.0, 0.0, "retries", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("strict_schema_validation", "Reject Non-Standard Forward-Compatible Keys", false, (52, 211, 153)))
        ),
        "GitBlameEntry" => Box::new(
            GenericDspNodeUi::new("GitBlameEntry", "Git DAG Audio Clip Authorship & Revision History", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("commit_depth", "Git Revision History DAG Node Depth", 0.0, 10000.0, 42.0, "commits", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("track_index", "Target Audio / MIDI Track Identifier Index", 0.0, 127.0, 1.0, "idx", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("clip_start_bar", "Timeline Clip Position Measure Offset", 1.0, 500.0, 16.0, "bars", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("edits_count", "Cumulative Historical Revisions for Clip", 1.0, 200.0, 7.0, "edits", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("author_id", "Author Collaborator Numerical Hash Identifier", 1.0, 9999.0, 101.0, "id", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("is_head_version", "Clip Corresponds to Working Tree HEAD Branch", true, (52, 211, 153)))
        ),
        "ScriptBlameInfo" => Box::new(
            GenericDspNodeUi::new("ScriptBlameInfo", "Procedural Lua DSP Script Revision & Audit Log", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("script_line_count", "Total Script Executable Source Code Lines", 10.0, 5000.0, 320.0, "lines", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("modified_lines", "Lines Modified in Current Working Delta", 0.0, 500.0, 18.0, "lines", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("function_count", "Registered Lua DSP Processing Callbacks Count", 1.0, 64.0, 6.0, "fns", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("author_confidence", "Author Code Review Verification Confidence", 0.0, 1.0, 0.95, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sandbox_security", "Lua JIT Sandbox Security Isolation Level", 0.0, 2.0, 2.0, "level", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_linear("audit_timestamp", "Normalized Script Audit Check Timestamp Epoch", 0.0, 2000000000.0, 1780000000.0, "epoch", (52, 211, 153)))
        ),
        "ScriptExecutionLog" => Box::new(
            GenericDspNodeUi::new("ScriptExecutionLog", "Sandboxed Lua Execution Telemetry & Cycle Counter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("cpu_cycles_per_sample", "Measured CPU Instruction Cycles Per Sample", 10.0, 50000.0, 450.0, "cycles", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("execution_time_ns", "Nanoseconds Per Audio Block Process Call", 100.0, 1000000.0, 2400.0, "ns", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gc_memory_allocated_kb", "Lua VM Total Garbage Collection Memory Pool", 64.0, 65536.0, 1024.0, "KB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("invocations_count", "Total Audio Block Processing Callback Invocations", 0.0, 1000000.0, 48000.0, "calls", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("error_recovery_count", "Runtime Script Error Catch & Recovery Tally", 0.0, 100.0, 0.0, "errors", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("jit_compilation_status", "LuaJIT Native Machine Code Trace Compilation", true, (52, 211, 153)))
        ),
        "CloudPresetEntry" => Box::new(
            GenericDspNodeUi::new("CloudPresetEntry", "Cloud Collaborative Preset Manifest & Social Synchronization", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("upvote_count", "Community Crowd-Sourced Upvote Tally", 0.0, 10000.0, 142.0, "votes", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("comments_count", "Peer Discussion Comments Thread Depth", 0.0, 500.0, 18.0, "items", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("download_tally", "Global Community Preset Installs Count", 0.0, 50000.0, 850.0, "downloads", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("version_revision", "Preset Semantic Patch Evolution Revision", 1.0, 100.0, 3.0, "rev", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cloud_sync_latency_ms", "Peer-to-Peer CRDT Patch Synchronization Latency", 1.0, 2000.0, 45.0, "ms", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("is_verified_creator", "Verified Sound Designer Cryptographic Badge", true, (52, 211, 153)))
        ),
        "CloudRenderJob" => Box::new(
            GenericDspNodeUi::new("CloudRenderJob", "Distributed Cloud Audio Render Farm Task Dispatcher", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("render_progress_pct", "Batch Cloud Render Task Completion Percentage", 0.0, 100.0, 72.5, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("worker_nodes_allocated", "Active Render Farm Parallel Compute Nodes", 1.0, 64.0, 8.0, "nodes", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chunk_block_size_samples", "Distributed Processing Audio Chunk Size", 256.0, 16384.0, 4096.0, "smpl", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("elapsed_render_time_sec", "Total Render Elapsed Wall Clock Time in Seconds", 0.0, 3600.0, 14.2, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("audio_sample_rate", "Export Master Audio Sample Rate Target", 0.0, 3.0, 1.0, "rate", (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("lossless_flac_compression", "Encode Stems in Lossless FLAC Format", true, (52, 211, 153)))
        ),
        "CrashReport" => Box::new(
            GenericDspNodeUi::new("CrashReport", "Deterministic Crash Dump Diagnostic Telemetry & Exception Reporter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("stack_depth_frames", "Captured Crash Stack Trace Call Depth", 1.0, 128.0, 32.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("memory_rss_at_crash_mb", "Resident Set Memory Footprint at Fault Incident", 16.0, 8192.0, 384.0, "MB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("audio_buffer_underruns", "Cumulative Pre-Crash Buffer Underrun Count", 0.0, 1000.0, 0.0, "xruns", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("os_kernel_id", "Operating System Kernel Environment Platform", 0.0, 2.0, 0.0, "os", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("is_anonymized", "Scrub Personal File Paths & Sensitive User Data", true, (14, 165, 233)))
                .with_param(DspParamDescriptor::new_bool("auto_submit_diagnostics", "Submit Crash Telemetry to Developers", false, (52, 211, 153)))
        ),
        _ => return None,
    };
    Some(node)
}
