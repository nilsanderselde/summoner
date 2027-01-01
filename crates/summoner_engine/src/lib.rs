// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Shared audio rendering engine, node factory, graph runner, and live CPAL stream host.

pub mod audio_clip_ops;
pub mod audio_engine;
pub mod ble_midi_transport;
pub mod disk_stream;
pub mod graph;
pub mod latency_probe;
pub mod metronome;
pub mod midi_engine;
pub mod midi_recorder;
pub mod pack_loader;
pub mod plugin_discovery;
pub mod recorder;
pub mod ump_transport;
pub mod virtual_midi;

pub use audio_clip_ops::{auto_slice_audio_clip, stem_split_audio_clip, AudioSliceMode};
pub use audio_engine::{
    backend_to_host_id, bounce_project_stems_to_wav, bounce_project_stems_with_format,
    default_render_frames, freeze_track_in_place, host_id_to_backend,
    render_project_to_audio_buffer, render_project_to_file_with_format, render_project_to_wav,
    render_project_to_wav_with_options, render_project_track_stems, run_live, spawn_live_engine,
    spawn_live_engine_with_settings, unfreeze_track, AudioDeviceInfo, AudioDeviceManager,
    AudioEngineSettings, EngineCommand, LiveEngineHandle, LiveMeterBank, MasterTelemetrySnapshot,
    ParamUpdate, StemBounceOptions, StemBounceReport, WavRenderOptions, MAX_LIVE_METER_TRACKS,
};
pub use ble_midi_transport::{
    os_ble_midi_available, probe_ble_midi_endpoints, BleMidiEndpointInfo, BleMidiGattSender,
    BleMidiGattTransport, BleMidiTransportBackend, BLE_MIDI_LOOPBACK_ENDPOINT_ID,
};
pub use disk_stream::{DiskStreamConfig, DiskStreamHandle, DiskStreamManager};
pub use graph::{graph_from_project, GraphRunner, NodeFactory};
pub use latency_probe::{
    run_loopback_matrix_diagnostic, HardwareLatencyMatrixReport, LatencyDetector,
    LatencyProbeGenerator, RecordingLatencyCompensation, RoundTripLatency,
};
pub use metronome::MetronomeGenerator;
pub use midi_engine::{
    MidiClockOutRunner, MidiDeviceManager, MidiInputReceiver, MidiOutputSender, MidiPortInfo,
    MidiSyncReceiver, MidiSyncState, TimestampedMidiEvent,
};
pub use midi_recorder::{
    MidiRecordMode, MidiRecorder, QuantizeGrid, RecordedMidiNote, RetrospectiveMidiBuffer,
    StepInputController,
};
pub use plugin_discovery::{
    default_plugin_search_dirs, inspect_plugin_file, node_config_for_plugin, scan_plugins_in_dir,
    scan_system_plugins, DiscoveredPlugin,
};
pub use recorder::{
    AudioInputSource, AudioRecorder, LoopRecordSettings, PunchSettings, RecordState,
    RecordedTakeResult,
};
pub use ump_transport::{
    os_native_ump_available, probe_ump_endpoints, TimestampedUmpPacket, UmpEndpointInfo,
    UmpOutputPort, UmpTransportBackend, UmpTransportBridge,
};
pub use virtual_midi::{
    VirtualMidiDirection, VirtualMidiManager, VirtualMidiPort, VirtualMidiPortInfo,
};
