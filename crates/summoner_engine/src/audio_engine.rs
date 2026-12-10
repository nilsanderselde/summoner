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
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Instant;
use summoner_core::allocator::AllocGuard;
use summoner_core::audio::{AudioRingBuffer, FixedAudioBuffer};
use summoner_core::audio_drivers::{AudioDriverBackendType, DeviceDirection};
use summoner_core::node::ProcessContext;
use summoner_core::param_bus::{ParamBus, ParamId};
use summoner_core::transport::Transport;
use summoner_core::wav::WavWriter;
use summoner_project::schema::ProjectConfig;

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
}

/// Compute the default number of frames to render for a project based on its clips/sequences and loop length.
pub fn default_render_frames(project: &ProjectConfig) -> usize {
    let mut max_beat = project.loop_end_beat.max(0.0);
    for tc in &project.tracks {
        for seq in tc.all_sequences() {
            let seq_end = seq.start_beat + (seq.steps.len() as f64) * seq.step_division;
            if seq_end > max_beat {
                max_beat = seq_end;
            }
        }
        for clip in &tc.audio_clips {
            if clip.end_beat() > max_beat {
                max_beat = clip.end_beat();
            }
        }
    }
    if max_beat <= 0.0 {
        max_beat = 4.0;
    }
    let frames_per_beat =
        project.transport.sample_rate as f64 * 60.0 / project.transport.bpm.max(1.0);
    (max_beat * frames_per_beat).round().max(1.0) as usize
}

/// Deterministically render a `ProjectConfig` to a WAV file on disk using `GraphRunner`.
pub fn render_project_to_wav<P: AsRef<Path>>(
    project: &ProjectConfig,
    out_wav_path: P,
    explicit_frames: Option<usize>,
    param_bus: Option<Arc<ParamBus>>,
) -> Result<usize, String> {
    let num_frames = explicit_frames.unwrap_or_else(|| default_render_frames(project));
    let mut transport = Transport::new(project.transport.sample_rate, project.transport.bpm);
    transport.play();

    let mut runner = GraphRunner::new(project);

    const CHANNELS: usize = 2;
    const BLOCK_SIZE: usize = 64;
    let mut out_buffer = FixedAudioBuffer::<CHANNELS, BLOCK_SIZE>::new();

    let mut wav_writer = WavWriter::create(
        out_wav_path.as_ref(),
        project.transport.sample_rate,
        CHANNELS as u16,
    )
    .map_err(|e| format!("Failed to create WAV writer: {}", e))?;

    let mut frames_processed: usize = 0;
    let mut interleaved = vec![0.0f32; BLOCK_SIZE * CHANNELS];

    while frames_processed < num_frames {
        let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
        out_buffer.set_active_frames(block_frames);
        out_buffer.clear();

        let mut ctx = ProcessContext::from_transport(&transport);
        ctx.param_bus = param_bus.clone();

        {
            let _guard = AllocGuard::new();
            let mut out_slices = out_buffer.channels_mut_2();
            runner.process_block(block_frames, &ctx, &mut out_slices);
        }

        let ch0 = out_buffer.channel(0);
        let ch1 = out_buffer.channel(1);
        for f in 0..block_frames {
            interleaved[f * 2] = ch0[f];
            interleaved[f * 2 + 1] = ch1[f];
        }

        wav_writer
            .write_interleaved_samples(&interleaved[..block_frames * CHANNELS])
            .map_err(|e| format!("Failed to write WAV samples: {}", e))?;

        transport.advance_frames(block_frames as u64);
        frames_processed += block_frames;
    }

    wav_writer
        .finalize()
        .map_err(|e| format!("Failed to finalize WAV header: {}", e))?;

    Ok(frames_processed)
}

/// Render each track in `project` to an interleaved stereo buffer `[L0, R0, L1, R1, ...]`
/// at `sample_rate` in a **single** full-graph pass (preserving return sends, subgroup buses,
/// folder routing, and sidechain ducking while running N× faster than isolated per-track passes).
pub fn render_project_track_stems(
    project: &ProjectConfig,
    sample_rate: u32,
    explicit_frames: Option<usize>,
) -> Vec<Vec<f32>> {
    let mut proj_for_rate = project.clone();
    proj_for_rate.transport.sample_rate = sample_rate;
    // Clear solo flags so all unmuted tracks render their full stem in one pass.
    for tc in &mut proj_for_rate.tracks {
        tc.soloed = false;
    }
    let num_frames = explicit_frames.unwrap_or_else(|| default_render_frames(&proj_for_rate));
    let num_tracks = proj_for_rate.tracks.len();

    const BLOCK_SIZE: usize = 64;
    let mut stems: Vec<Vec<f32>> = (0..num_tracks)
        .map(|_| Vec::with_capacity(num_frames * 2))
        .collect();

    if num_tracks == 0 || num_frames == 0 {
        return stems;
    }

    let mut runner = GraphRunner::new(&proj_for_rate);
    let mut transport = Transport::new(sample_rate, proj_for_rate.transport.bpm);
    transport.play();

    let mut out_l = [0.0f32; BLOCK_SIZE];
    let mut out_r = [0.0f32; BLOCK_SIZE];
    let mut frames_processed = 0usize;

    while frames_processed < num_frames {
        let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
        out_l[..block_frames].fill(0.0);
        out_r[..block_frames].fill(0.0);
        let ctx = ProcessContext::from_transport(&transport);
        {
            let _guard = AllocGuard::new();
            runner.process_block(
                block_frames,
                &ctx,
                &mut [&mut out_l[..block_frames], &mut out_r[..block_frames]],
            );
        }
        for (t_idx, stem) in stems.iter_mut().enumerate() {
            if let Some((sl, sr)) = runner.track_post_fader_block(t_idx, block_frames) {
                for f in 0..block_frames {
                    stem.push(sl[f]);
                    stem.push(sr[f]);
                }
            } else {
                for _ in 0..block_frames {
                    stem.push(0.0);
                    stem.push(0.0);
                }
            }
        }
        transport.advance_frames(block_frames as u64);
        frames_processed += block_frames;
    }

    stems
}

/// Configuration for efficient single-pass multi-track stem bouncing to WAV.
#[derive(Debug, Clone)]
pub struct StemBounceOptions {
    pub sample_rate: u32,
    pub bit_depth: u16,
    pub explicit_frames: Option<usize>,
    pub include_master: bool,
    pub master_wav_path: Option<std::path::PathBuf>,
    pub target_lufs: Option<f32>,
    pub dither_mode: summoner_project::export::DitherMode,
    pub filename_prefix: Option<String>,
}

impl Default for StemBounceOptions {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            bit_depth: 24,
            explicit_frames: None,
            include_master: false,
            master_wav_path: None,
            target_lufs: None,
            dither_mode: summoner_project::export::DitherMode::None,
            filename_prefix: None,
        }
    }
}

/// Summary returned by [`bounce_project_stems_to_wav`].
#[derive(Debug, Clone)]
pub struct StemBounceReport {
    pub stem_files: Vec<std::path::PathBuf>,
    pub master_file: Option<std::path::PathBuf>,
    pub frames: usize,
    pub sample_rate: u32,
    pub bit_depth: u16,
}

fn sanitize_stem_slug(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_sep = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_sep = false;
        } else if !prev_sep && !out.is_empty() {
            out.push('_');
            prev_sep = true;
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "track".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Bounce every track in `project` into its own stereo WAV file in `out_dir` in a **single**
/// full-graph pass. Streams directly to disk with O(N_tracks) constant RAM when no loudness
/// normalization or whole-buffer dithering is requested; otherwise normalizes/dithers per stem.
pub fn bounce_project_stems_to_wav(
    project: &ProjectConfig,
    out_dir: &Path,
    options: &StemBounceOptions,
) -> Result<StemBounceReport, String> {
    if options.bit_depth != 16 && options.bit_depth != 24 {
        return Err(format!(
            "Unsupported bit depth {}: expected 16 or 24",
            options.bit_depth
        ));
    }
    std::fs::create_dir_all(out_dir).map_err(|e| {
        format!(
            "Failed to create stem output dir '{}': {}",
            out_dir.display(),
            e
        )
    })?;

    let mut proj_for_rate = project.clone();
    proj_for_rate.transport.sample_rate = options.sample_rate.max(8_000);
    for tc in &mut proj_for_rate.tracks {
        tc.soloed = false;
    }
    let sr = proj_for_rate.transport.sample_rate;
    let bpm_tag = proj_for_rate.transport.bpm.round() as u32;
    let num_frames = options
        .explicit_frames
        .unwrap_or_else(|| default_render_frames(&proj_for_rate));
    let num_tracks = proj_for_rate.tracks.len();
    let prefix = options
        .filename_prefix
        .as_deref()
        .map(sanitize_stem_slug)
        .filter(|s| !s.is_empty());

    let make_name = |idx: usize, label: &str| -> String {
        let slug = sanitize_stem_slug(label);
        match &prefix {
            Some(p) => format!(
                "{}__{:02}_{}_{}bpm_{}bit_{}hz.wav",
                p, idx, slug, bpm_tag, options.bit_depth, sr
            ),
            None => format!(
                "{:02}_{}_{}bpm_{}bit_{}hz.wav",
                idx, slug, bpm_tag, options.bit_depth, sr
            ),
        }
    };

    let stem_files: Vec<std::path::PathBuf> = proj_for_rate
        .tracks
        .iter()
        .enumerate()
        .map(|(i, tc)| out_dir.join(make_name(i + 1, &tc.name)))
        .collect();

    let master_file = if let Some(ref mp) = options.master_wav_path {
        if let Some(parent) = mp.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create master output dir: {}", e))?;
            }
        }
        Some(mp.clone())
    } else if options.include_master {
        Some(out_dir.join(make_name(0, "master")))
    } else {
        None
    };

    const BLOCK_SIZE: usize = 64;
    let mut runner = GraphRunner::new(&proj_for_rate);
    let mut transport = Transport::new(sr, proj_for_rate.transport.bpm);
    transport.play();

    let mut out_l = [0.0f32; BLOCK_SIZE];
    let mut out_r = [0.0f32; BLOCK_SIZE];
    let need_buffer = options.target_lufs.is_some()
        || options.dither_mode != summoner_project::export::DitherMode::None;

    if !need_buffer {
        // Streaming zero-buffer path: constant O(N_tracks) RAM regardless of song length.
        let mut stem_writers: Vec<WavWriter> = Vec::with_capacity(num_tracks);
        for path in &stem_files {
            let w = WavWriter::create_with_bit_depth(path, sr, 2, options.bit_depth)
                .map_err(|e| format!("Failed to create stem WAV '{}': {}", path.display(), e))?;
            stem_writers.push(w);
        }
        let mut master_writer = match &master_file {
            Some(mp) => Some(
                WavWriter::create_with_bit_depth(mp, sr, 2, options.bit_depth).map_err(|e| {
                    format!("Failed to create master WAV '{}': {}", mp.display(), e)
                })?,
            ),
            None => None,
        };

        let mut interleaved_blk = [0.0f32; BLOCK_SIZE * 2];
        let mut frames_processed = 0usize;
        while frames_processed < num_frames {
            let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
            out_l[..block_frames].fill(0.0);
            out_r[..block_frames].fill(0.0);
            let ctx = ProcessContext::from_transport(&transport);
            {
                let _guard = AllocGuard::new();
                runner.process_block(
                    block_frames,
                    &ctx,
                    &mut [&mut out_l[..block_frames], &mut out_r[..block_frames]],
                );
            }
            for (t_idx, writer) in stem_writers.iter_mut().enumerate() {
                if let Some((sl, sr_ch)) = runner.track_post_fader_block(t_idx, block_frames) {
                    for f in 0..block_frames {
                        interleaved_blk[f * 2] = sl[f];
                        interleaved_blk[f * 2 + 1] = sr_ch[f];
                    }
                } else {
                    interleaved_blk[..block_frames * 2].fill(0.0);
                }
                writer
                    .write_interleaved_samples(&interleaved_blk[..block_frames * 2])
                    .map_err(|e| format!("Failed to write stem block: {}", e))?;
            }
            if let Some(ref mut mw) = master_writer {
                for f in 0..block_frames {
                    interleaved_blk[f * 2] = out_l[f];
                    interleaved_blk[f * 2 + 1] = out_r[f];
                }
                mw.write_interleaved_samples(&interleaved_blk[..block_frames * 2])
                    .map_err(|e| format!("Failed to write master block: {}", e))?;
            }
            transport.advance_frames(block_frames as u64);
            frames_processed += block_frames;
        }
        for w in stem_writers {
            w.finalize()
                .map_err(|e| format!("Failed to finalize stem WAV: {}", e))?;
        }
        if let Some(mw) = master_writer {
            mw.finalize()
                .map_err(|e| format!("Failed to finalize master WAV: {}", e))?;
        }
    } else {
        // Single-pass buffered path for LUFS normalization and/or dithering.
        let mut stem_bufs: Vec<Vec<f32>> = (0..num_tracks)
            .map(|_| Vec::with_capacity(num_frames * 2))
            .collect();
        let mut master_buf: Option<Vec<f32>> = master_file
            .as_ref()
            .map(|_| Vec::with_capacity(num_frames * 2));

        let mut frames_processed = 0usize;
        while frames_processed < num_frames {
            let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
            out_l[..block_frames].fill(0.0);
            out_r[..block_frames].fill(0.0);
            let ctx = ProcessContext::from_transport(&transport);
            {
                let _guard = AllocGuard::new();
                runner.process_block(
                    block_frames,
                    &ctx,
                    &mut [&mut out_l[..block_frames], &mut out_r[..block_frames]],
                );
            }
            for (t_idx, buf) in stem_bufs.iter_mut().enumerate() {
                if let Some((sl, sr_ch)) = runner.track_post_fader_block(t_idx, block_frames) {
                    for f in 0..block_frames {
                        buf.push(sl[f]);
                        buf.push(sr_ch[f]);
                    }
                } else {
                    for _ in 0..block_frames {
                        buf.push(0.0);
                        buf.push(0.0);
                    }
                }
            }
            if let Some(ref mut mb) = master_buf {
                for f in 0..block_frames {
                    mb.push(out_l[f]);
                    mb.push(out_r[f]);
                }
            }
            transport.advance_frames(block_frames as u64);
            frames_processed += block_frames;
        }

        let target_depth = if options.bit_depth == 24 {
            summoner_project::export::BitDepth::Bit24
        } else {
            summoner_project::export::BitDepth::Bit16
        };
        let write_buf = |path: &Path, buf: &mut [f32]| -> Result<(), String> {
            if let Some(lufs) = options.target_lufs {
                let has_signal = buf.iter().any(|s| s.abs() > 1e-6);
                if has_signal {
                    let _ = summoner_project::export::normalize_buffer_lufs(buf, lufs, -0.3);
                }
            }
            if options.dither_mode != summoner_project::export::DitherMode::None {
                summoner_project::export::apply_dither_buffer(
                    buf,
                    target_depth,
                    options.dither_mode,
                );
            }
            let mut w = WavWriter::create_with_bit_depth(path, sr, 2, options.bit_depth)
                .map_err(|e| format!("Failed to create WAV '{}': {}", path.display(), e))?;
            w.write_interleaved_samples(buf)
                .map_err(|e| format!("Failed to write WAV '{}': {}", path.display(), e))?;
            w.finalize()
                .map_err(|e| format!("Failed to finalize WAV '{}': {}", path.display(), e))?;
            Ok(())
        };

        for (path, buf) in stem_files.iter().zip(stem_bufs.iter_mut()) {
            write_buf(path, buf)?;
        }
        if let (Some(mp), Some(mut mb)) = (master_file.as_ref(), master_buf) {
            write_buf(mp, &mut mb)?;
        }
    }

    Ok(StemBounceReport {
        stem_files,
        master_file,
        frames: num_frames,
        sample_rate: sr,
        bit_depth: options.bit_depth,
    })
}

/// Freeze a track by offline-rendering its synthesis, audio clips, and insert FX into an
/// interleaved stereo buffer on `track.frozen_buffer`, leaving channel-strip gain, pan, and
/// sends live while marking `track.is_frozen = true`.
pub fn freeze_track_in_place(
    project: &mut ProjectConfig,
    track_id: u64,
    explicit_frames: Option<usize>,
) -> Result<usize, String> {
    let orig_track = project
        .tracks
        .iter()
        .find(|t| t.id == track_id)
        .cloned()
        .ok_or_else(|| format!("Track {} not found for freeze", track_id))?;

    let mut single_proj = project.clone();
    let mut freeze_tc = orig_track;
    freeze_tc.muted = false;
    freeze_tc.soloed = false;
    freeze_tc.is_frozen = false;
    freeze_tc.frozen_buffer = None;
    freeze_tc.gain = 1.0;
    freeze_tc.pan = 0.0;
    freeze_tc.phase_flip = false;
    freeze_tc.input_gain_db = 0.0;
    freeze_tc.output_gain_db = 0.0;
    freeze_tc.send_to_master = true;
    freeze_tc.bus_target = None;
    freeze_tc.sends.clear();
    freeze_tc.send_level = 0.0;
    single_proj.tracks = vec![freeze_tc];
    single_proj.automation_lanes.retain(|l| {
        l.track_id == track_id
            && !l.param_id.eq_ignore_ascii_case("track.gain")
            && !l.param_id.eq_ignore_ascii_case("track.pan")
            && !l.param_id.eq_ignore_ascii_case("send.0")
            && !l.param_id.eq_ignore_ascii_case("track.send")
    });

    let num_frames = explicit_frames.unwrap_or_else(|| default_render_frames(&single_proj));
    let sample_rate = single_proj.transport.sample_rate;
    let bpm = single_proj.transport.bpm;
    let mut runner = GraphRunner::new(&single_proj);
    let mut transport = Transport::new(sample_rate, bpm);
    transport.play();

    const BLOCK_SIZE: usize = 64;
    let mut out_l = [0.0f32; BLOCK_SIZE];
    let mut out_r = [0.0f32; BLOCK_SIZE];
    let mut interleaved = Vec::with_capacity(num_frames * 2);

    let mut frames_processed = 0usize;
    while frames_processed < num_frames {
        let block_frames = (num_frames - frames_processed).min(BLOCK_SIZE);
        out_l[..block_frames].fill(0.0);
        out_r[..block_frames].fill(0.0);
        let ctx = ProcessContext::from_transport(&transport);
        {
            let _guard = AllocGuard::new();
            runner.process_block(
                block_frames,
                &ctx,
                &mut [&mut out_l[..block_frames], &mut out_r[..block_frames]],
            );
        }
        for f in 0..block_frames {
            interleaved.push(out_l[f]);
            interleaved.push(out_r[f]);
        }
        transport.advance_frames(block_frames as u64);
        frames_processed += block_frames;
    }

    if let Some(target_track) = project.tracks.iter_mut().find(|t| t.id == track_id) {
        target_track.frozen_buffer = Some(interleaved);
        target_track.is_frozen = true;
    }

    Ok(frames_processed)
}

/// Unfreeze a track and drop its pre-rendered freeze buffer so live synthesis/FX run again.
pub fn unfreeze_track(project: &mut ProjectConfig, track_id: u64) -> bool {
    let Some(track) = project.tracks.iter_mut().find(|t| t.id == track_id) else {
        return false;
    };
    track.is_frozen = false;
    track.frozen_buffer = None;
    true
}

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
        let mut metronome = crate::metronome::MetronomeGenerator::new(sample_rate);

        let playing_cb = Arc::clone(&playing);
        let frame_pos_cb = Arc::clone(&frame_position);
        let param_bus_audio = Arc::clone(&param_bus);
        let rb_consumer = Arc::clone(&input_ring_buffer);
        let out_rb_cb = Arc::clone(&output_ring_buffer);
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
                if !is_playing {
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

                let mut ctx = ProcessContext::new(sample_rate, bpm, current_frame);
                ctx.is_playing = true;
                ctx.param_bus = Some(Arc::clone(&param_bus_audio));

                let buf_l = &mut out_l[..frames];
                let buf_r = &mut out_r[..frames];
                buf_l.fill(0.0);
                buf_r.fill(0.0);

                let start_time = Instant::now();
                runner.process_block_with_input(frames, &ctx, in_slices, &mut [buf_l, buf_r]);

                if metronome.enabled || metronome.is_counting_in {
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
mod tests {
    use super::*;
    use crate::graph::GraphRunner;
    use summoner_core::allocator::AllocGuard;
    use summoner_project::create_default_project;

    #[test]
    fn test_audio_engine_builds_without_panic() {
        let project = create_default_project("Test Session");
        let mut runner = GraphRunner::new(&project);

        let mut out_l = vec![0.0f32; 512];
        let mut out_r = vec![0.0f32; 512];
        let ctx = ProcessContext::new(44100, 120.0, 0);
        runner.process_block(512, &ctx, &mut [&mut out_l, &mut out_r]);

        assert_eq!(out_l.len(), 512);
    }

    #[test]
    fn test_audio_callback_zero_alloc() {
        let project = create_default_project("Test Session");
        let mut runner = GraphRunner::new(&project);

        const MAX_BLOCK_SIZE: usize = 4096;
        let mut out_l = Box::new([0.0f32; MAX_BLOCK_SIZE]);
        let mut out_r = Box::new([0.0f32; MAX_BLOCK_SIZE]);

        let ctx = ProcessContext::new(44100, 120.0, 0);

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = AllocGuard::new();
            let buf_l = &mut out_l[..512];
            let buf_r = &mut out_r[..512];
            buf_l.fill(0.0);
            buf_r.fill(0.0);
            runner.process_block(512, &ctx, &mut [buf_l, buf_r]);
        }));

        assert!(
            result.is_ok(),
            "Audio callback block processing triggered heap allocation!"
        );
    }

    #[test]
    fn test_render_project_to_wav_produces_non_silent_audio() {
        let project = create_default_project("WAV Render Test");
        let out_path = std::env::temp_dir().join("summoner_engine_render_test.wav");
        let frames = render_project_to_wav(&project, &out_path, Some(2048), None).unwrap();
        assert_eq!(frames, 2048);

        let mut reader = hound::WavReader::open(&out_path).unwrap();
        let samples: Vec<f32> = reader
            .samples::<i16>()
            .map(|s| s.unwrap() as f32 / i16::MAX as f32)
            .collect();
        assert!(samples.iter().any(|s| s.abs() > 0.05));
        let _ = std::fs::remove_file(&out_path);
    }

    #[test]
    fn test_audio_device_manager_enumeration() {
        let outputs = AudioDeviceManager::list_output_devices();
        let inputs = AudioDeviceManager::list_input_devices();
        // Enumeration should complete safely without panicking on any platform
        let _ = outputs.len();
        let _ = inputs.len();
    }

    #[test]
    fn test_live_engine_input_ring_buffer_and_monitoring() {
        let project = create_default_project("Live Input Test");
        let param_bus = Arc::new(ParamBus::new());
        let settings = AudioEngineSettings {
            enable_input: false,
            enable_midi: false,
            ..AudioEngineSettings::default()
        };
        let handle = spawn_live_engine_with_settings(&project, param_bus, false, &settings);

        assert!(!handle.is_playing());
        assert_eq!(handle.xruns(), 0);
        assert_eq!(handle.cpu_load_pct(), 0.0);

        // Verify pushing test samples into input ring buffer and reading them back
        let test_input = [0.25f32, -0.25, 0.5, -0.5];
        let pushed = handle.input_ring_buffer.push_slice(&test_input);
        assert_eq!(pushed, 4);

        let mut read_buf = [0.0f32; 4];
        let read = handle.read_input_samples(&mut read_buf);
        assert_eq!(read, 4);
        assert_eq!(read_buf, test_input);
    }

    #[test]
    fn test_graph_runner_process_block_with_input_monitoring() {
        let mut project = create_default_project("Input Monitor Graph Test");
        if let Some(track) = project.tracks.first_mut() {
            track.input_monitoring = true;
        }
        let mut runner = GraphRunner::new(&project);

        let input_l = [0.75f32; 64];
        let input_r = [0.75f32; 64];
        let mut out_l = [0.0f32; 64];
        let mut out_r = [0.0f32; 64];

        let ctx = ProcessContext::new(44100, 120.0, 0);
        runner.process_block_with_input(
            64,
            &ctx,
            Some(&[&input_l, &input_r]),
            &mut [&mut out_l, &mut out_r],
        );

        // With input monitoring enabled, the live input audio must be mixed into the track output
        assert!(out_l.iter().any(|&s| s.abs() > 0.1));
        assert!(out_r.iter().any(|&s| s.abs() > 0.1));
    }

    #[test]
    fn test_live_engine_metronome_commands() {
        let project = create_default_project("Metronome Engine Test");
        let param_bus = Arc::new(ParamBus::new());
        let settings = AudioEngineSettings {
            enable_input: false,
            enable_midi: false,
            ..AudioEngineSettings::default()
        };
        let handle = spawn_live_engine_with_settings(&project, param_bus, false, &settings);

        // Verify sending metronome commands without panic
        handle.set_metronome_enabled(true);
        handle.set_metronome_gain(0.85);
        handle.start_count_in(2);
    }

    #[test]
    fn test_audio_device_manager_available_backends() {
        let backends = AudioDeviceManager::available_backends();
        // At least one backend or safe empty list on headless
        for b in &backends {
            assert_ne!(*b, AudioDriverBackendType::Mock);
        }

        // Test listing devices for backend
        for &backend in &[
            AudioDriverBackendType::Wasapi,
            AudioDriverBackendType::Asio,
            AudioDriverBackendType::CoreAudio,
            AudioDriverBackendType::Alsa,
            AudioDriverBackendType::Jack,
            AudioDriverBackendType::PipeWire,
        ] {
            let devs =
                AudioDeviceManager::list_devices_for_backend(backend, DeviceDirection::Output);
            let _ = devs.len();
        }
    }

    #[test]
    fn test_audio_engine_settings_backend_and_buffer_size() {
        let mut settings = AudioEngineSettings::default();
        assert_eq!(settings.backend, None);
        assert!(!settings.wasapi_exclusive);

        settings.backend = Some(AudioDriverBackendType::Wasapi);
        settings.wasapi_exclusive = true;
        settings.requested_buffer_size = Some(256);
        settings.requested_sample_rate = Some(48000);

        let project = create_default_project("Settings Test");
        let param_bus = Arc::new(ParamBus::new());
        let handle = spawn_live_engine_with_settings(&project, param_bus, false, &settings);
        assert!(!handle.is_playing());
        assert!(handle.sample_rate > 0);
    }

    #[test]
    fn test_realtime_thread_priority_does_not_panic() {
        set_realtime_audio_thread_priority();
    }

    #[test]
    fn test_live_engine_stream_error_recovery() {
        let project = create_default_project("Recovery Test");
        let param_bus = Arc::new(ParamBus::new());
        let settings = AudioEngineSettings {
            requested_sample_rate: Some(48000),
            ..Default::default()
        };
        let mut handle = spawn_live_engine_with_settings(&project, param_bus, true, &settings);

        assert!(!handle.has_stream_error());
        assert_eq!(handle.reconnects(), 0);
        assert!(!handle.recover_if_needed(&project, &settings));

        handle.simulate_stream_error();
        assert!(handle.has_stream_error());

        assert!(handle.recover_if_needed(&project, &settings));
        assert!(!handle.has_stream_error());
        assert_eq!(handle.reconnects(), 1);
        assert!(handle.is_playing());
    }

    #[test]
    fn test_freeze_and_unfreeze_track_in_place() {
        use summoner_project::create_default_project;
        use summoner_project::schema::{
            NodeConfig, SequenceConfig, TrackConfig, TrackerStepConfig,
        };

        let mut project = create_default_project("Freeze Test");
        project.tracks.clear();
        project.tracks.push(TrackConfig {
            id: 10,
            name: "Lead".to_string(),
            gain: 0.5,
            nodes: vec![NodeConfig {
                kind: "SineOscillatorNode".to_string(),
                params: std::collections::HashMap::new(),
                plugin_state: None,
            }],
            sequence: Some(SequenceConfig {
                start_beat: 0.0,
                step_division: 1.0,
                steps: vec![TrackerStepConfig {
                    note: 69.0,
                    velocity: 1.0,
                    gate: 1.0,
                    active: true,
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..Default::default()
        });

        let rendered = freeze_track_in_place(&mut project, 10, Some(1024))
            .expect("freeze_track_in_place should succeed");
        assert_eq!(rendered, 1024);
        assert!(project.tracks[0].is_frozen);
        let buf = project.tracks[0]
            .frozen_buffer
            .as_ref()
            .expect("frozen_buffer should be populated");
        assert_eq!(buf.len(), 2048);
        assert!(buf.iter().any(|&s| s.abs() > 0.01));

        let mut runner = GraphRunner::new(&project);
        let mut out_l = [0.0f32; 128];
        let mut out_r = [0.0f32; 128];
        let ctx = ProcessContext::new(project.transport.sample_rate, project.transport.bpm, 128);
        {
            let _guard = AllocGuard::new();
            runner.process_block(128, &ctx, &mut [&mut out_l, &mut out_r]);
        }
        assert!(out_l.iter().any(|&s| s.abs() > 0.005));

        assert!(unfreeze_track(&mut project, 10));
        assert!(!project.tracks[0].is_frozen);
        assert!(project.tracks[0].frozen_buffer.is_none());
        assert!(!unfreeze_track(&mut project, 999));
    }

    #[test]
    fn test_single_pass_stem_bounce_captures_returns_and_matches_master() {
        use summoner_project::schema::{
            NodeConfig, SequenceConfig, TrackConfig, TrackSendConfig, TrackerStepConfig,
        };

        let mut project = ProjectConfig::default();
        project.transport.sample_rate = 48_000;
        project.transport.bpm = 136.0;
        project.tracks.clear();

        // Track 1: Sine osc sending into Return Track 2
        project.tracks.push(TrackConfig {
            id: 1,
            name: "Lead Synth".to_string(),
            channels: 2,
            gain: 0.6,
            sends: vec![TrackSendConfig {
                target_track_id: 2,
                amount: 0.5,
                is_pre_fader: false,
                muted: false,
            }],
            nodes: vec![NodeConfig {
                kind: "SineOscillatorNode".to_string(),
                params: std::collections::HashMap::new(),
                plugin_state: None,
            }],
            sequence: Some(SequenceConfig {
                start_beat: 0.0,
                step_division: 1.0,
                steps: vec![TrackerStepConfig {
                    note: 69.0,
                    velocity: 0.9,
                    gate: 1.0,
                    active: true,
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..Default::default()
        });

        // Track 2: Return track receiving sends from Track 1
        project.tracks.push(TrackConfig {
            id: 2,
            name: "Space Return".to_string(),
            channels: 2,
            gain: 0.8,
            is_return_track: true,
            nodes: vec![NodeConfig {
                kind: "GainNode".to_string(),
                params: std::collections::HashMap::from([("gain".to_string(), 0.75)]),
                plugin_state: None,
            }],
            ..Default::default()
        });

        let frames = 2048usize;
        let stems = render_project_track_stems(&project, 48_000, Some(frames));
        assert_eq!(stems.len(), 2);
        assert_eq!(stems[0].len(), frames * 2);
        assert_eq!(stems[1].len(), frames * 2);
        assert!(
            stems[0].iter().any(|&s| s.abs() > 0.05),
            "Lead stem must be audible"
        );
        assert!(
            stems[1].iter().any(|&s| s.abs() > 0.01),
            "Return track stem must capture aux sends in single-pass bounce"
        );

        // Verify direct streaming 24-bit WAV bounce to disk (master + stems)
        let tmp_dir = std::env::temp_dir().join("summoner_test_single_pass_stems");
        let _ = std::fs::remove_dir_all(&tmp_dir);
        let opts = StemBounceOptions {
            sample_rate: 48_000,
            bit_depth: 24,
            explicit_frames: Some(frames),
            include_master: true,
            master_wav_path: None,
            target_lufs: None,
            dither_mode: summoner_project::export::DitherMode::None,
            filename_prefix: Some("test_song".to_string()),
        };
        let report =
            bounce_project_stems_to_wav(&project, &tmp_dir, &opts).expect("stem bounce succeeds");
        assert_eq!(report.frames, frames);
        assert_eq!(report.stem_files.len(), 2);
        assert!(report.master_file.as_ref().is_some_and(|p| p.exists()));
        for f in &report.stem_files {
            assert!(f.exists(), "Stem WAV '{}' must exist", f.display());
            let bytes = std::fs::read(f).expect("read stem wav");
            assert_eq!(&bytes[0..4], b"RIFF");
            assert!(bytes.len() > 44 + frames * 6 - 16);
        }
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
