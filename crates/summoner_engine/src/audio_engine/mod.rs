// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

use crate::graph::GraphRunner;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossbeam_channel::{Receiver, Sender};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Instant;
use summoner_core::allocator::AllocGuard;
use summoner_core::audio::AudioRingBuffer;
use summoner_core::audio_drivers::{AudioDriverBackendType, DeviceDirection};
use summoner_core::node::ProcessContext;
use summoner_core::param_bus::{ParamBus, ParamId};
use summoner_core::transport::Transport;
use summoner_project::schema::ProjectConfig;

/// Maximum number of tracks exposed through [`LiveMeterBank`].
pub const MAX_LIVE_METER_TRACKS: usize = 64;

/// Lock-free snapshot of master bus peaks, EBU R128 loudness, true peak, and stereo phase correlation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MasterTelemetrySnapshot {
    pub peak_l: f32,
    pub peak_r: f32,
    pub true_peak_db: f32,
    pub momentary_lufs: f32,
    pub short_term_lufs: f32,
    pub integrated_lufs: f32,
    pub phase_correlation: f32,
}

impl Default for MasterTelemetrySnapshot {
    fn default() -> Self {
        Self {
            peak_l: 0.0,
            peak_r: 0.0,
            true_peak_db: -120.0,
            momentary_lufs: -70.0,
            short_term_lufs: -70.0,
            integrated_lufs: -70.0,
            phase_correlation: 1.0,
        }
    }
}

/// Lock-free, zero-allocation meter bank populated by the real-time audio callback.
pub struct LiveMeterBank {
    master_peak_l: AtomicU32,
    master_peak_r: AtomicU32,
    master_lufs_milli: AtomicI32,
    master_short_term_lufs_milli: AtomicI32,
    master_integrated_lufs_milli: AtomicI32,
    master_true_peak_db_milli: AtomicI32,
    master_phase_corr_milli: AtomicI32,
    track_peak_l: [AtomicU32; MAX_LIVE_METER_TRACKS],
    track_peak_r: [AtomicU32; MAX_LIVE_METER_TRACKS],
}

impl Default for LiveMeterBank {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveMeterBank {
    pub fn new() -> Self {
        Self {
            master_peak_l: AtomicU32::new(0),
            master_peak_r: AtomicU32::new(0),
            master_lufs_milli: AtomicI32::new(-70_000),
            master_short_term_lufs_milli: AtomicI32::new(-70_000),
            master_integrated_lufs_milli: AtomicI32::new(-70_000),
            master_true_peak_db_milli: AtomicI32::new(-120_000),
            master_phase_corr_milli: AtomicI32::new(1_000),
            track_peak_l: std::array::from_fn(|_| AtomicU32::new(0)),
            track_peak_r: std::array::from_fn(|_| AtomicU32::new(0)),
        }
    }

    /// Record peak and loudness telemetry from `runner` without allocating or locking.
    #[inline]
    pub fn record_from_runner(&self, runner: &GraphRunner) {
        let ml = (runner.telemetry.channels[0].peak.clamp(0.0, 4.0) * 10_000.0) as u32;
        let mr = (runner.telemetry.channels[1].peak.clamp(0.0, 4.0) * 10_000.0) as u32;
        self.master_peak_l.fetch_max(ml, Ordering::Relaxed);
        self.master_peak_r.fetch_max(mr, Ordering::Relaxed);
        let lufs = (runner.telemetry.momentary_lufs.clamp(-120.0, 24.0) * 1000.0) as i32;
        self.master_lufs_milli.store(lufs, Ordering::Relaxed);
        let s_lufs = (runner.telemetry.short_term_lufs.clamp(-120.0, 24.0) * 1000.0) as i32;
        self.master_short_term_lufs_milli
            .store(s_lufs, Ordering::Relaxed);
        let i_lufs = (runner.telemetry.integrated_lufs.clamp(-120.0, 24.0) * 1000.0) as i32;
        self.master_integrated_lufs_milli
            .store(i_lufs, Ordering::Relaxed);
        let tp = (runner.telemetry.true_peak_db.clamp(-120.0, 24.0) * 1000.0) as i32;
        self.master_true_peak_db_milli.store(tp, Ordering::Relaxed);
        let corr = (runner.telemetry.phase_correlation.clamp(-1.0, 1.0) * 1000.0) as i32;
        self.master_phase_corr_milli.store(corr, Ordering::Relaxed);

        for (i, tm) in runner
            .track_telemetry
            .iter()
            .enumerate()
            .take(MAX_LIVE_METER_TRACKS)
        {
            let pl = (tm[0].peak.clamp(0.0, 4.0) * 10_000.0) as u32;
            let pr = (tm[1].peak.clamp(0.0, 4.0) * 10_000.0) as u32;
            self.track_peak_l[i].fetch_max(pl, Ordering::Relaxed);
            self.track_peak_r[i].fetch_max(pr, Ordering::Relaxed);
        }
    }

    /// Read and reset accumulated stereo master peaks since the last call.
    pub fn take_master_peaks(&self) -> (f32, f32) {
        let l = self.master_peak_l.swap(0, Ordering::Relaxed) as f32 / 10_000.0;
        let r = self.master_peak_r.swap(0, Ordering::Relaxed) as f32 / 10_000.0;
        (l, r)
    }

    /// Read the most recent momentary LUFS value.
    pub fn master_lufs(&self) -> f32 {
        self.master_lufs_milli.load(Ordering::Relaxed) as f32 / 1000.0
    }

    /// Read full master telemetry snapshot without resetting peak accumulators.
    pub fn master_telemetry(&self) -> MasterTelemetrySnapshot {
        MasterTelemetrySnapshot {
            peak_l: self.master_peak_l.load(Ordering::Relaxed) as f32 / 10_000.0,
            peak_r: self.master_peak_r.load(Ordering::Relaxed) as f32 / 10_000.0,
            true_peak_db: self.master_true_peak_db_milli.load(Ordering::Relaxed) as f32 / 1000.0,
            momentary_lufs: self.master_lufs_milli.load(Ordering::Relaxed) as f32 / 1000.0,
            short_term_lufs: self.master_short_term_lufs_milli.load(Ordering::Relaxed) as f32
                / 1000.0,
            integrated_lufs: self.master_integrated_lufs_milli.load(Ordering::Relaxed) as f32
                / 1000.0,
            phase_correlation: self.master_phase_corr_milli.load(Ordering::Relaxed) as f32 / 1000.0,
        }
    }

    /// Read and reset accumulated stereo peaks for `track_idx`.
    pub fn take_track_peaks(&self, track_idx: usize) -> (f32, f32) {
        if track_idx >= MAX_LIVE_METER_TRACKS {
            return (0.0, 0.0);
        }
        let l = self.track_peak_l[track_idx].swap(0, Ordering::Relaxed) as f32 / 10_000.0;
        let r = self.track_peak_r[track_idx].swap(0, Ordering::Relaxed) as f32 / 10_000.0;
        (l, r)
    }
}

pub enum ParamUpdate {
    Set(ParamId, f32),
}

pub enum EngineCommand {
    ReloadProject(Box<ProjectConfig>),
    SeekFrame(u64),
    SetBpm(f64),
    SetMetronomeEnabled(bool),
    SetMetronomeGain(f32),
    StartCountIn(u32),
    AuditionNote {
        track_idx: usize,
        note: u8,
        velocity: f32,
        on: bool,
    },
}

#[cfg(target_os = "windows")]
pub fn set_realtime_audio_thread_priority() {
    unsafe {
        use winapi::um::processthreadsapi::{GetCurrentThread, SetThreadPriority};
        // THREAD_PRIORITY_TIME_CRITICAL = 15
        SetThreadPriority(GetCurrentThread(), 15);
    }
}

#[cfg(target_os = "linux")]
pub fn set_realtime_audio_thread_priority() {
    unsafe {
        let mut param: libc::sched_param = std::mem::zeroed();
        param.sched_priority = 50;
        if libc::pthread_setschedparam(libc::pthread_self(), libc::SCHED_FIFO, &param) != 0 {
            libc::setpriority(libc::PRIO_PROCESS, 0, -10);
        }
    }
}

#[cfg(target_os = "macos")]
pub fn set_realtime_audio_thread_priority() {
    unsafe {
        libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0);
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
pub fn set_realtime_audio_thread_priority() {}

/// Serializes non-RT CPAL host/device/stream lifecycle calls across parallel threads
/// so shared platform audio singletons are never initialized or mutated concurrently.
static CPAL_API_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Ensures CPAL's WASAPI `IMMDeviceEnumerator` singleton is created inside a
/// long-lived COM apartment thread that never tears down while the process runs.
fn ensure_cpal_com_initialized() {
    #[cfg(target_os = "windows")]
    {
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| {
            let (ready_tx, ready_rx) = crossbeam_channel::bounded::<()>(1);
            if thread::Builder::new()
                .name("summoner-wasapi-com".to_string())
                .spawn(move || {
                    let _ = cpal::default_host().default_output_device();
                    let _ = ready_tx.send(());
                    loop {
                        thread::park();
                    }
                })
                .is_ok()
            {
                let _ = ready_rx.recv();
            }
        });
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AudioDeviceInfo {
    pub name: String,
    pub is_default: bool,
    pub max_channels: u16,
    pub default_sample_rate: u32,
    pub supported_sample_rates: Vec<u32>,
}

/// Convert an `AudioDriverBackendType` to the corresponding CPAL `HostId` if available on this platform.
pub fn backend_to_host_id(backend: AudioDriverBackendType) -> Option<cpal::HostId> {
    let target_names: &[&str] = match backend {
        AudioDriverBackendType::Wasapi => &["wasapi"],
        AudioDriverBackendType::Asio => &["asio"],
        AudioDriverBackendType::CoreAudio => &["coreaudio"],
        AudioDriverBackendType::Alsa => &["alsa"],
        AudioDriverBackendType::Jack => &["jack"],
        AudioDriverBackendType::PipeWire => &["jack", "alsa"],
        AudioDriverBackendType::Mock => return None,
    };
    for host_id in cpal::available_hosts() {
        let name = host_id.name().to_lowercase();
        if target_names.iter().any(|&target| name.contains(target)) {
            return Some(host_id);
        }
    }
    None
}

/// Convert a CPAL `HostId` to the matching `AudioDriverBackendType`.
pub fn host_id_to_backend(host_id: cpal::HostId) -> AudioDriverBackendType {
    let name = host_id.name().to_lowercase();
    if name.contains("wasapi") {
        AudioDriverBackendType::Wasapi
    } else if name.contains("asio") {
        AudioDriverBackendType::Asio
    } else if name.contains("coreaudio") {
        AudioDriverBackendType::CoreAudio
    } else if name.contains("alsa") {
        AudioDriverBackendType::Alsa
    } else if name.contains("jack") {
        AudioDriverBackendType::Jack
    } else {
        AudioDriverBackendType::Mock
    }
}

pub struct AudioDeviceManager;

impl AudioDeviceManager {
    /// Return all active or available audio driver backends on the current host.
    pub fn available_backends() -> Vec<AudioDriverBackendType> {
        ensure_cpal_com_initialized();
        let _cpal_guard = CPAL_API_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut backends = Vec::new();
        for host_id in cpal::available_hosts() {
            let b = host_id_to_backend(host_id);
            if !backends.contains(&b) && b != AudioDriverBackendType::Mock {
                backends.push(b);
            }
        }
        #[cfg(target_os = "linux")]
        {
            if !backends.contains(&AudioDriverBackendType::PipeWire) {
                backends.push(AudioDriverBackendType::PipeWire);
            }
        }
        backends
    }

    /// List all audio devices for a specific audio driver backend and streaming direction.
    pub fn list_devices_for_backend(
        backend: AudioDriverBackendType,
        direction: DeviceDirection,
    ) -> Vec<AudioDeviceInfo> {
        ensure_cpal_com_initialized();
        let _cpal_guard = CPAL_API_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let host = if let Some(id) = backend_to_host_id(backend) {
            match cpal::host_from_id(id) {
                Ok(h) => h,
                Err(_) => return Vec::new(),
            }
        } else {
            return Vec::new();
        };

        match direction {
            DeviceDirection::Output => Self::list_devices_from_host(&host, true),
            DeviceDirection::Input => Self::list_devices_from_host(&host, false),
            DeviceDirection::Duplex => {
                let mut out = Self::list_devices_from_host(&host, true);
                let inp = Self::list_devices_from_host(&host, false);
                for d in inp {
                    if !out.iter().any(|existing| existing.name == d.name) {
                        out.push(d);
                    }
                }
                out
            }
        }
    }

    /// List all audio output devices available on the default audio host.
    pub fn list_output_devices() -> Vec<AudioDeviceInfo> {
        ensure_cpal_com_initialized();
        let _cpal_guard = CPAL_API_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        Self::list_devices_from_host(&cpal::default_host(), true)
    }

    /// List all audio input devices available on the default audio host.
    pub fn list_input_devices() -> Vec<AudioDeviceInfo> {
        ensure_cpal_com_initialized();
        let _cpal_guard = CPAL_API_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        Self::list_devices_from_host(&cpal::default_host(), false)
    }

    fn list_devices_from_host(host: &cpal::Host, output: bool) -> Vec<AudioDeviceInfo> {
        let default_name = if output {
            host.default_output_device().and_then(|d| d.name().ok())
        } else {
            host.default_input_device().and_then(|d| d.name().ok())
        };
        let mut devices = Vec::new();
        let dev_iter = if output {
            host.output_devices().ok()
        } else {
            host.input_devices().ok()
        };
        if let Some(dev_iter) = dev_iter {
            for dev in dev_iter {
                if let Ok(name) = dev.name() {
                    let is_default = default_name.as_deref() == Some(&name);
                    let mut max_channels = if output { 2 } else { 1 };
                    let mut default_sr = 44100;
                    let mut supported_rates = Vec::new();
                    if output {
                        if let Ok(configs) = dev.supported_output_configs() {
                            for c in configs {
                                max_channels = max_channels.max(c.channels());
                                let min_r = c.min_sample_rate().0;
                                let max_r = c.max_sample_rate().0;
                                for r in [44100, 48000, 88200, 96000, 192000] {
                                    if r >= min_r && r <= max_r && !supported_rates.contains(&r) {
                                        supported_rates.push(r);
                                    }
                                }
                            }
                        }
                        if let Ok(cfg) = dev.default_output_config() {
                            default_sr = cfg.sample_rate().0;
                        }
                    } else {
                        if let Ok(configs) = dev.supported_input_configs() {
                            for c in configs {
                                max_channels = max_channels.max(c.channels());
                                let min_r = c.min_sample_rate().0;
                                let max_r = c.max_sample_rate().0;
                                for r in [44100, 48000, 88200, 96000] {
                                    if r >= min_r && r <= max_r && !supported_rates.contains(&r) {
                                        supported_rates.push(r);
                                    }
                                }
                            }
                        }
                        if let Ok(cfg) = dev.default_input_config() {
                            default_sr = cfg.sample_rate().0;
                        }
                    }
                    devices.push(AudioDeviceInfo {
                        name,
                        is_default,
                        max_channels,
                        default_sample_rate: default_sr,
                        supported_sample_rates: supported_rates,
                    });
                }
            }
        }
        devices
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AudioEngineSettings {
    pub backend: Option<AudioDriverBackendType>,
    pub wasapi_exclusive: bool,
    pub output_device_name: Option<String>,
    pub input_device_name: Option<String>,
    pub enable_input: bool,
    pub midi_input_device_name: Option<String>,
    pub enable_midi: bool,
    pub requested_sample_rate: Option<u32>,
    pub requested_buffer_size: Option<u32>,
}

impl Default for AudioEngineSettings {
    fn default() -> Self {
        Self {
            backend: None,
            wasapi_exclusive: false,
            output_device_name: None,
            input_device_name: None,
            enable_input: true,
            midi_input_device_name: None,
            enable_midi: true,
            requested_sample_rate: None,
            requested_buffer_size: None,
        }
    }
}

pub struct LiveEngineHandle {
    pub playing: Arc<AtomicBool>,
    pub frame_position: Arc<AtomicU64>,
    pub sample_rate: u32,
    pub param_bus: Arc<ParamBus>,
    pub cmd_tx: Sender<EngineCommand>,
    pub param_tx: Sender<ParamUpdate>,
    pub input_active: Arc<AtomicBool>,
    pub cpu_load_milli_pct: Arc<AtomicU32>,
    pub xrun_count: Arc<AtomicU64>,
    pub stream_error: Arc<AtomicBool>,
    pub reconnect_count: Arc<AtomicU32>,
    pub input_ring_buffer: Arc<AudioRingBuffer>,
    pub output_ring_buffer: Arc<AudioRingBuffer>,
    pub meters: Arc<LiveMeterBank>,
    pub midi_receiver: Option<Arc<crate::midi_engine::MidiInputReceiver>>,
    _stream: Option<cpal::Stream>,
    _input_stream: Option<cpal::Stream>,
}

impl LiveEngineHandle {
    pub fn set_playing(&self, play: bool) {
        self.playing.store(play, Ordering::Relaxed);
    }

    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }

    pub fn has_stream_error(&self) -> bool {
        self.stream_error.load(Ordering::Relaxed)
    }

    pub fn simulate_stream_error(&self) {
        self.stream_error.store(true, Ordering::Relaxed);
    }

    pub fn reconnects(&self) -> u32 {
        self.reconnect_count.load(Ordering::Relaxed)
    }

    /// Re-open audio streams if a hardware disconnect or stream error occurred.
    /// Returns `true` if recovery ran.
    pub fn recover_if_needed(
        &mut self,
        project: &ProjectConfig,
        settings: &AudioEngineSettings,
    ) -> bool {
        if !self.has_stream_error() {
            return false;
        }
        let was_playing = self.is_playing();
        let prev_reconnects = self.reconnect_count.load(Ordering::Relaxed);
        let prev_frame = self.frame_position.load(Ordering::Relaxed);

        // Drop old streams before opening replacements
        self._stream = None;
        self._input_stream = None;

        let fresh = spawn_live_engine_with_settings(
            project,
            Arc::clone(&self.param_bus),
            was_playing,
            settings,
        );
        fresh
            .reconnect_count
            .store(prev_reconnects + 1, Ordering::Relaxed);
        if prev_frame > 0 {
            fresh.seek_frame(prev_frame);
        }
        *self = fresh;
        true
    }

    pub fn seek_frame(&self, frame: u64) {
        let _ = self.cmd_tx.try_send(EngineCommand::SeekFrame(frame));
        self.frame_position.store(frame, Ordering::Relaxed);
    }

    pub fn reload_project(&self, project: ProjectConfig) {
        let _ = self
            .cmd_tx
            .try_send(EngineCommand::ReloadProject(Box::new(project)));
    }

    pub fn cpu_load_pct(&self) -> f32 {
        self.cpu_load_milli_pct.load(Ordering::Relaxed) as f32 / 1000.0
    }

    pub fn xruns(&self) -> u64 {
        self.xrun_count.load(Ordering::Relaxed)
    }

    pub fn is_input_active(&self) -> bool {
        self.input_active.load(Ordering::Relaxed)
    }

    pub fn read_input_samples(&self, dest: &mut [f32]) -> usize {
        self.input_ring_buffer.pop_slice(dest)
    }

    pub fn read_output_samples(&self, dest: &mut [f32]) -> usize {
        self.output_ring_buffer.pop_slice(dest)
    }

    pub fn take_master_peaks(&self) -> (f32, f32) {
        self.meters.take_master_peaks()
    }

    pub fn master_lufs(&self) -> f32 {
        self.meters.master_lufs()
    }

    pub fn master_telemetry(&self) -> MasterTelemetrySnapshot {
        self.meters.master_telemetry()
    }

    pub fn take_track_peaks(&self, track_idx: usize) -> (f32, f32) {
        self.meters.take_track_peaks(track_idx)
    }

    pub fn is_midi_active(&self) -> bool {
        self.midi_receiver
            .as_ref()
            .map(|r| r.is_active())
            .unwrap_or(false)
    }

    pub fn try_recv_midi(&self) -> Option<crate::midi_engine::TimestampedMidiEvent> {
        self.midi_receiver.as_ref().and_then(|r| r.try_recv())
    }

    pub fn set_metronome_enabled(&self, enabled: bool) {
        let _ = self
            .cmd_tx
            .try_send(EngineCommand::SetMetronomeEnabled(enabled));
    }

    pub fn set_metronome_gain(&self, gain: f32) {
        let _ = self.cmd_tx.try_send(EngineCommand::SetMetronomeGain(gain));
    }

    pub fn start_count_in(&self, bars: u32) {
        let _ = self.cmd_tx.try_send(EngineCommand::StartCountIn(bars));
    }

    pub fn audition_note(&self, track_idx: usize, note: u8, velocity: f32, on: bool) {
        let _ = self.cmd_tx.try_send(EngineCommand::AuditionNote {
            track_idx,
            note,
            velocity,
            on,
        });
    }
}

mod render;
pub use render::{
    bounce_project_stems_to_wav, bounce_project_stems_with_format, default_render_frames,
    freeze_track_in_place, render_project_to_audio_buffer, render_project_to_file_with_format,
    render_project_to_wav, render_project_to_wav_with_options, render_project_track_stems,
    unfreeze_track, StemBounceOptions, StemBounceReport, WavRenderOptions,
};

/// Start a non-blocking real-time CPAL audio stream for the given project and shared `ParamBus`.
/// If no audio output device is available (e.g. headless CI), returns a handle without an active hardware stream.
pub fn spawn_live_engine(
    project: &ProjectConfig,
    param_bus: Arc<ParamBus>,
    start_playing: bool,
) -> LiveEngineHandle {
    spawn_live_engine_with_settings(
        project,
        param_bus,
        start_playing,
        &AudioEngineSettings::default(),
    )
}

/// Start real-time CPAL audio playback and input capture using the provided `AudioEngineSettings`.
pub fn spawn_live_engine_with_settings(
    project: &ProjectConfig,
    param_bus: Arc<ParamBus>,
    start_playing: bool,
    settings: &AudioEngineSettings,
) -> LiveEngineHandle {
    let playing = Arc::new(AtomicBool::new(start_playing));
    let frame_position = Arc::new(AtomicU64::new(0));
    let input_active = Arc::new(AtomicBool::new(false));
    let cpu_load_milli_pct = Arc::new(AtomicU32::new(0));
    let xrun_count = Arc::new(AtomicU64::new(0));
    let stream_error = Arc::new(AtomicBool::new(false));
    let reconnect_count = Arc::new(AtomicU32::new(0));
    let input_ring_buffer = Arc::new(AudioRingBuffer::new(65536));
    let output_ring_buffer = Arc::new(AudioRingBuffer::new(65536));
    let meters = Arc::new(LiveMeterBank::new());

    let (cmd_tx, cmd_rx): (Sender<EngineCommand>, Receiver<EngineCommand>) =
        crossbeam_channel::bounded(64);
    let (param_tx, param_rx): (Sender<ParamUpdate>, Receiver<ParamUpdate>) =
        crossbeam_channel::bounded(1024);

    // Pre-build a swap slot for GraphRunner so project reloads happen off the audio thread.
    let (runner_tx, runner_rx): (Sender<GraphRunner>, Receiver<GraphRunner>) =
        crossbeam_channel::bounded(8);
    let cmd_rx_worker = cmd_rx.clone();
    let sample_rate_default = project.transport.sample_rate;

    // Background worker builds new GraphRunners when ReloadProject is sent, avoiding allocation on audio callback.
    let (reload_proj_tx, reload_proj_rx) = crossbeam_channel::bounded::<ProjectConfig>(8);
    thread::spawn(move || {
        while let Ok(proj) = reload_proj_rx.recv() {
            let new_runner = GraphRunner::new(&proj);
            let _ = runner_tx.try_send(new_runner);
        }
    });

    ensure_cpal_com_initialized();
    let _cpal_guard = CPAL_API_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let host = if let Some(b) = settings.backend {
        if let Some(host_id) = backend_to_host_id(b) {
            cpal::host_from_id(host_id).unwrap_or_else(|err| {
                eprintln!(
                    "Warning: failed to load audio backend {:?}: {}. Falling back to default host.",
                    b, err
                );
                cpal::default_host()
            })
        } else {
            cpal::default_host()
        }
    } else {
        cpal::default_host()
    };

    // 1. Resolve output device
    let device_opt = if let Some(ref name) = settings.output_device_name {
        host.output_devices()
            .ok()
            .and_then(|mut devs| devs.find(|d| d.name().map(|n| n == *name).unwrap_or(false)))
            .or_else(|| host.default_output_device())
    } else {
        host.default_output_device()
    };

    let config_opt = device_opt
        .as_ref()
        .and_then(|d| d.default_output_config().ok());

    // 2. Resolve input device & build input stream if enabled
    let mut in_stream: Option<cpal::Stream> = None;
    let mut in_channels = 0usize;

    if settings.enable_input {
        let in_dev_opt = if let Some(ref name) = settings.input_device_name {
            host.input_devices()
                .ok()
                .and_then(|mut devs| devs.find(|d| d.name().map(|n| n == *name).unwrap_or(false)))
                .or_else(|| host.default_input_device())
        } else {
            host.default_input_device()
        };

        if let Some(in_dev) = in_dev_opt {
            if let Ok(in_cfg) = in_dev.default_input_config() {
                let mut stream_cfg: cpal::StreamConfig = in_cfg.into();
                if let Some(req_sr) = settings.requested_sample_rate {
                    let supported = in_dev
                        .supported_input_configs()
                        .ok()
                        .map(|mut cfgs| {
                            cfgs.any(|c| {
                                req_sr >= c.min_sample_rate().0 && req_sr <= c.max_sample_rate().0
                            })
                        })
                        .unwrap_or(false);
                    if supported {
                        stream_cfg.sample_rate = cpal::SampleRate(req_sr);
                    }
                }
                if let Some(buf_size) = settings.requested_buffer_size {
                    stream_cfg.buffer_size = cpal::BufferSize::Fixed(buf_size);
                }
                in_channels = stream_cfg.channels as usize;
                let rb_producer = Arc::clone(&input_ring_buffer);
                let in_active_flag = Arc::clone(&input_active);
                let err_flag_in = Arc::clone(&stream_error);

                let res = in_dev.build_input_stream(
                    &stream_cfg,
                    move |data: &[f32], _: &cpal::InputCallbackInfo| {
                        let _guard = AllocGuard::new();
                        rb_producer.push_slice(data);
                        in_active_flag.store(true, Ordering::Relaxed);
                    },
                    move |err| {
                        eprintln!("Live audio input stream error: {}", err);
                        err_flag_in.store(true, Ordering::Relaxed);
                    },
                    None,
                );
                if let Ok(s) = res {
                    let _ = s.play();
                    in_stream = Some(s);
                }
            }
        }
    }

    // 3. Resolve MIDI input device if enabled
    let midi_receiver = if settings.enable_midi {
        crate::midi_engine::MidiInputReceiver::open_port(settings.midi_input_device_name.as_deref())
            .ok()
            .map(|(rx, _)| Arc::new(rx))
    } else {
        None
    };

    if let (Some(device), Some(config)) = (device_opt, config_opt) {
        let mut stream_config: cpal::StreamConfig = config.into();
        if let Some(req_sr) = settings.requested_sample_rate {
            let supported = device
                .supported_output_configs()
                .ok()
                .map(|mut cfgs| {
                    cfgs.any(|c| req_sr >= c.min_sample_rate().0 && req_sr <= c.max_sample_rate().0)
                })
                .unwrap_or(false);
            if supported {
                stream_config.sample_rate = cpal::SampleRate(req_sr);
            }
        }
        if let Some(buf_size) = settings.requested_buffer_size {
            stream_config.buffer_size = cpal::BufferSize::Fixed(buf_size);
        }
        let sample_rate = stream_config.sample_rate.0;
        let channels = stream_config.channels as usize;

        let mut proj_for_rate = project.clone();
        proj_for_rate.transport.sample_rate = sample_rate;
        let mut runner = GraphRunner::new(&proj_for_rate);
        let mut bpm = project.transport.bpm;
        let mut loop_enabled = project.loop_enabled;
        let mut loop_start_beat = project.loop_start_beat;
        let mut loop_end_beat = project.loop_end_beat;
        let mut current_frame = 0u64;
        let mut audition_tail_frames = 0u64;
        let mut metronome = crate::metronome::MetronomeGenerator::new(sample_rate);

        let playing_cb = Arc::clone(&playing);
        let frame_pos_cb = Arc::clone(&frame_position);
        let param_bus_audio = Arc::clone(&param_bus);
        let rb_consumer = Arc::clone(&input_ring_buffer);
        let out_rb_cb = Arc::clone(&output_ring_buffer);
        let meters_cb = Arc::clone(&meters);
        let cpu_cb = Arc::clone(&cpu_load_milli_pct);
        let xrun_cb = Arc::clone(&xrun_count);

        const MAX_BLOCK_SIZE: usize = 8192;
        let mut out_l = Box::new([0.0f32; MAX_BLOCK_SIZE]);
        let mut out_r = Box::new([0.0f32; MAX_BLOCK_SIZE]);
        let mut in_l = Box::new([0.0f32; MAX_BLOCK_SIZE]);
        let mut in_r = Box::new([0.0f32; MAX_BLOCK_SIZE]);
        let mut in_interleaved = Box::new([0.0f32; MAX_BLOCK_SIZE * 2]);

        let err_flag_out = Arc::clone(&stream_error);
        let stream_res = device.build_output_stream(
            &stream_config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                set_realtime_audio_thread_priority();

                // Drain non-allocating commands & pre-built runners outside AllocGuard if needed
                while let Ok(cmd) = cmd_rx_worker.try_recv() {
                    match cmd {
                        EngineCommand::ReloadProject(mut p) => {
                            p.transport.sample_rate = sample_rate;
                            bpm = p.transport.bpm;
                            loop_enabled = p.loop_enabled;
                            loop_start_beat = p.loop_start_beat;
                            loop_end_beat = p.loop_end_beat;
                            let _ = reload_proj_tx.try_send(*p);
                        }
                        EngineCommand::SeekFrame(f) => {
                            current_frame = f;
                            frame_pos_cb.store(f, Ordering::Relaxed);
                        }
                        EngineCommand::SetBpm(b) => {
                            bpm = b;
                        }
                        EngineCommand::SetMetronomeEnabled(en) => {
                            metronome.enabled = en;
                        }
                        EngineCommand::SetMetronomeGain(g) => {
                            metronome.gain = g;
                        }
                        EngineCommand::StartCountIn(bars) => {
                            metronome.start_count_in(bars);
                        }
                        EngineCommand::AuditionNote {
                            track_idx,
                            note,
                            velocity,
                            on,
                        } => {
                            let mut actx = ProcessContext::new(sample_rate, bpm, current_frame);
                            actx.is_playing = false;
                            runner.send_live_note(track_idx, note, velocity, on, &actx);
                            if on {
                                audition_tail_frames = (sample_rate as u64) * 3;
                            } else {
                                // Short release tail on NoteOff instead of extending to another 3s
                                audition_tail_frames =
                                    audition_tail_frames.min((sample_rate as u64) / 2);
                            }
                        }
                    }
                }
                while let Ok(new_r) = runner_rx.try_recv() {
                    runner = new_r;
                }

                let _alloc_guard = AllocGuard::new();

                while let Ok(update) = param_rx.try_recv() {
                    match update {
                        ParamUpdate::Set(id, val) => param_bus_audio.set(id, val),
                    }
                }

                let is_playing = playing_cb.load(Ordering::Relaxed);
                if !is_playing && audition_tail_frames == 0 {
                    data.fill(0.0);
                    return;
                }

                let frames = (data.len() / channels.max(1)).min(MAX_BLOCK_SIZE);

                // Drain input ring buffer for live monitoring into graph
                let mut has_input = false;
                if in_channels > 0 {
                    let needed = frames * in_channels;
                    let to_pop = needed.min(in_interleaved.len());
                    let popped = rb_consumer.pop_slice(&mut in_interleaved[..to_pop]);
                    let popped_frames = popped / in_channels;
                    for f in 0..popped_frames {
                        in_l[f] = in_interleaved[f * in_channels];
                        in_r[f] = if in_channels > 1 {
                            in_interleaved[f * in_channels + 1]
                        } else {
                            in_interleaved[f * in_channels]
                        };
                    }
                    if popped_frames < frames {
                        in_l[popped_frames..frames].fill(0.0);
                        in_r[popped_frames..frames].fill(0.0);
                    }
                    has_input = popped_frames > 0;
                }

                let in_slices: Option<&[&[f32]]> = if has_input {
                    Some(&[&in_l[..frames], &in_r[..frames]])
                } else {
                    None
                };

                let mut ctx_bus = Some(Arc::clone(&param_bus_audio));

                let buf_l = &mut out_l[..frames];
                let buf_r = &mut out_r[..frames];
                buf_l.fill(0.0);
                buf_r.fill(0.0);

                // Sub-block at the offline renderer's exact 64-frame boundary so live
                // playback matches `render_project_to_wav` event timing sample-for-sample.
                const OFFLINE_BLOCK_SIZE: usize = 64;
                let start_time = Instant::now();
                let mut offset = 0usize;
                while offset < frames {
                    let cur = current_frame + offset as u64;
                    let rem_in_64 = OFFLINE_BLOCK_SIZE - (cur as usize % OFFLINE_BLOCK_SIZE);
                    let sub = (frames - offset).min(rem_in_64);
                    let mut sub_ctx = ProcessContext::new(sample_rate, bpm, cur);
                    sub_ctx.is_playing = is_playing;
                    sub_ctx.param_bus = ctx_bus.take();
                    let sub_in: Option<&[&[f32]]> = if has_input {
                        Some(&[&in_l[offset..offset + sub], &in_r[offset..offset + sub]])
                    } else {
                        None
                    };
                    let sub_l = &mut buf_l[offset..offset + sub];
                    let sub_r = &mut buf_r[offset..offset + sub];
                    runner.process_block_with_input(sub, &sub_ctx, sub_in, &mut [sub_l, sub_r]);
                    ctx_bus = sub_ctx.param_bus.take();
                    offset += sub;
                }
                let _ = in_slices;
                meters_cb.record_from_runner(&runner);

                if is_playing && (metronome.enabled || metronome.is_counting_in) {
                    let mut transport = Transport::new(sample_rate, bpm);
                    transport.seek_frame(current_frame);
                    transport.play();
                    metronome.process_block(&transport, frames, buf_l, buf_r);
                }
                out_rb_cb.push_slice(&out_l[..frames]);
                let elapsed = start_time.elapsed();
                let block_duration = frames as f64 / sample_rate as f64;
                let cpu_pct = (elapsed.as_secs_f64() / block_duration.max(0.0001) * 100.0) as f32;
                cpu_cb.store(
                    (cpu_pct.clamp(0.0, 1000.0) * 1000.0) as u32,
                    Ordering::Relaxed,
                );
                if elapsed.as_secs_f64() > block_duration {
                    xrun_cb.fetch_add(1, Ordering::Relaxed);
                }

                for (i, frame) in data.chunks_mut(channels.max(1)).enumerate() {
                    if i >= frames {
                        break;
                    }
                    let l = out_l[i];
                    let r = if channels > 1 { out_r[i] } else { out_l[i] };

                    frame[0] = l;
                    if channels > 1 {
                        frame[1] = r;
                    }
                }
                if is_playing {
                    current_frame += frames as u64;
                    if loop_enabled && loop_end_beat > loop_start_beat && bpm > 0.0 {
                        let frames_per_beat = (sample_rate as f64 * 60.0) / bpm;
                        let loop_start_frame = (loop_start_beat * frames_per_beat).round() as u64;
                        let loop_end_frame = (loop_end_beat * frames_per_beat).round() as u64;
                        if current_frame >= loop_end_frame && loop_end_frame > loop_start_frame {
                            let loop_len = loop_end_frame - loop_start_frame;
                            current_frame =
                                loop_start_frame + ((current_frame - loop_start_frame) % loop_len);
                        }
                    }
                    frame_pos_cb.store(current_frame, Ordering::Relaxed);
                } else {
                    audition_tail_frames = audition_tail_frames.saturating_sub(frames as u64);
                }
            },
            move |err| {
                eprintln!("an error occurred on output stream: {}", err);
                err_flag_out.store(true, Ordering::Relaxed);
            },
            None,
        );

        if let Ok(stream) = stream_res {
            let _ = stream.play();
            return LiveEngineHandle {
                playing,
                frame_position,
                sample_rate,
                param_bus,
                cmd_tx,
                param_tx,
                input_active,
                cpu_load_milli_pct,
                xrun_count,
                stream_error,
                reconnect_count,
                input_ring_buffer,
                output_ring_buffer,
                meters,
                midi_receiver,
                _stream: Some(stream),
                _input_stream: in_stream,
            };
        }
    }

    LiveEngineHandle {
        playing,
        frame_position,
        sample_rate: settings
            .requested_sample_rate
            .unwrap_or(sample_rate_default),
        param_bus,
        cmd_tx,
        param_tx,
        input_active,
        cpu_load_milli_pct,
        xrun_count,
        stream_error,
        reconnect_count,
        input_ring_buffer,
        output_ring_buffer,
        meters,
        midi_receiver,
        _stream: None,
        _input_stream: in_stream,
    }
}

/// Start the real-time audio thread using cpal and block forever (for `summon play`).
pub fn run_live(project: &ProjectConfig) -> ! {
    let param_bus = Arc::new(ParamBus::new());
    let _handle = spawn_live_engine(project, param_bus, true);
    loop {
        thread::park();
    }
}

#[cfg(test)]
mod tests;
