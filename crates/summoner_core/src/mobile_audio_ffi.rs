// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Native Android NDK AAudio (`libaaudio`) and iOS CoreAudio `RemoteIO` AudioUnit FFI bridge (`NET-4`).
//!
//! Declares exact C-ABI constants and `extern "C"` linkage for mobile low-latency audio drivers
//! alongside a cross-platform zero-allocation [`MobileAudioSession`] callback harness.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// AAudio `aaudio_result_t` success code (`0`).
pub const AAUDIO_OK: i32 = 0;
/// AAudio output direction constant (`0`).
pub const AAUDIO_DIRECTION_OUTPUT: i32 = 0;
/// AAudio 32-bit IEEE float PCM format (`2`).
pub const AAUDIO_FORMAT_PCM_FLOAT: i32 = 2;
/// AAudio exclusive MMAP sharing mode (`0`).
pub const AAUDIO_SHARING_MODE_EXCLUSIVE: i32 = 0;
/// AAudio low-latency performance mode (`12`).
pub const AAUDIO_PERFORMANCE_MODE_LOW_LATENCY: i32 = 12;
/// AAudio callback return value continuing stream execution (`0`).
pub const AAUDIO_CALLBACK_RESULT_CONTINUE: i32 = 0;

/// iOS CoreAudio output component type `'auou'`.
pub const K_AUDIO_UNIT_TYPE_OUTPUT: u32 = 0x6175_6F75;
/// iOS CoreAudio RemoteIO component subtype `'rioc'`.
pub const K_AUDIO_UNIT_SUBTYPE_REMOTE_IO: u32 = 0x7269_6F63;
/// Apple AudioUnit manufacturer code `'appl'`.
pub const K_AUDIO_UNIT_MANUFACTURER_APPLE: u32 = 0x6170_706C;

/// Opaque Android NDK `AAudioStreamBuilder`.
#[repr(C)]
pub struct AAudioStreamBuilder {
    _private: [u8; 0],
}

/// Opaque Android NDK `AAudioStream`.
#[repr(C)]
pub struct AAudioStream {
    _private: [u8; 0],
}

/// Standard Android NDK AAudio real-time audio callback function signature.
pub type AAudioDataCallback = unsafe extern "C" fn(
    stream: *mut AAudioStream,
    user_data: *mut c_void,
    audio_data: *mut c_void,
    num_frames: i32,
) -> i32;

/// iOS `AudioComponentDescription` ABI struct for locating `RemoteIO`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IosAudioComponentDescription {
    pub component_type: u32,
    pub component_sub_type: u32,
    pub component_manufacturer: u32,
    pub component_flags: u32,
    pub component_flags_mask: u32,
}

#[cfg(target_os = "android")]
#[link(name = "aaudio")]
extern "C" {
    pub fn AAudio_createStreamBuilder(builder: *mut *mut AAudioStreamBuilder) -> i32;
    pub fn AAudioStreamBuilder_setSampleRate(builder: *mut AAudioStreamBuilder, sample_rate: i32);
    pub fn AAudioStreamBuilder_setChannelCount(
        builder: *mut AAudioStreamBuilder,
        channel_count: i32,
    );
    pub fn AAudioStreamBuilder_setFormat(builder: *mut AAudioStreamBuilder, format: i32);
    pub fn AAudioStreamBuilder_setPerformanceMode(builder: *mut AAudioStreamBuilder, mode: i32);
    pub fn AAudioStreamBuilder_setSharingMode(builder: *mut AAudioStreamBuilder, mode: i32);
    pub fn AAudioStreamBuilder_openStream(
        builder: *mut AAudioStreamBuilder,
        stream: *mut *mut AAudioStream,
    ) -> i32;
    pub fn AAudioStreamBuilder_delete(builder: *mut AAudioStreamBuilder) -> i32;
    pub fn AAudioStream_requestStart(stream: *mut AAudioStream) -> i32;
    pub fn AAudioStream_requestStop(stream: *mut AAudioStream) -> i32;
    pub fn AAudioStream_close(stream: *mut AAudioStream) -> i32;
    pub fn AAudioStream_getFramesPerBurst(stream: *mut AAudioStream) -> i32;
}

#[cfg(target_os = "ios")]
#[link(name = "AudioToolbox", kind = "framework")]
extern "C" {
    pub fn AudioComponentFindNext(
        in_component: *mut c_void,
        in_desc: *const IosAudioComponentDescription,
    ) -> *mut c_void;
    pub fn AudioComponentInstanceNew(
        in_component: *mut c_void,
        out_instance: *mut *mut c_void,
    ) -> i32;
    pub fn AudioComponentInstanceDispose(in_instance: *mut c_void) -> i32;
    pub fn AudioUnitInitialize(in_unit: *mut c_void) -> i32;
    pub fn AudioUnitUninitialize(in_unit: *mut c_void) -> i32;
    pub fn AudioOutputUnitStart(ci: *mut c_void) -> i32;
    pub fn AudioOutputUnitStop(ci: *mut c_void) -> i32;
}

/// Active mobile hardware target selected for [`MobileAudioSession`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobileAudioTarget {
    AndroidAAudio,
    IosRemoteIo,
    DesktopHostFallback,
}

/// Low-latency configuration parameters for mobile audio stream creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MobileAudioStreamConfig {
    pub sample_rate: u32,
    pub channels: u16,
    pub frames_per_burst: usize,
    pub exclusive_low_latency: bool,
}

impl Default for MobileAudioStreamConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            channels: 2,
            frames_per_burst: 192,
            exclusive_low_latency: true,
        }
    }
}

/// Native mobile audio stream session wrapping AAudio (`android`), `RemoteIO` (`ios`), or
/// a pre-allocated deterministic zero-allocation host runner on desktop builds.
pub struct MobileAudioSession {
    target: MobileAudioTarget,
    config: MobileAudioStreamConfig,
    running: AtomicBool,
    frames_rendered: AtomicU64,
    #[cfg(target_os = "android")]
    aaudio_stream: *mut AAudioStream,
    #[cfg(target_os = "ios")]
    ios_unit: *mut c_void,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    _marker: *mut c_void,
}

unsafe impl Send for MobileAudioSession {}
unsafe impl Sync for MobileAudioSession {}

impl MobileAudioSession {
    /// Open and start a low-latency mobile audio stream session.
    pub fn open(config: MobileAudioStreamConfig) -> Result<Self, String> {
        let channels = config.channels.max(1);
        let sample_rate = config.sample_rate.max(8_000);
        let burst = config.frames_per_burst.max(32);

        #[cfg(target_os = "android")]
        {
            let mut builder: *mut AAudioStreamBuilder = std::ptr::null_mut();
            let res = unsafe { AAudio_createStreamBuilder(&mut builder) };
            if res != AAUDIO_OK || builder.is_null() {
                return Err(format!("AAudio_createStreamBuilder failed ({})", res));
            }
            unsafe {
                AAudioStreamBuilder_setSampleRate(builder, sample_rate as i32);
                AAudioStreamBuilder_setChannelCount(builder, channels as i32);
                AAudioStreamBuilder_setFormat(builder, AAUDIO_FORMAT_PCM_FLOAT);
                if config.exclusive_low_latency {
                    AAudioStreamBuilder_setPerformanceMode(
                        builder,
                        AAUDIO_PERFORMANCE_MODE_LOW_LATENCY,
                    );
                    AAudioStreamBuilder_setSharingMode(builder, AAUDIO_SHARING_MODE_EXCLUSIVE);
                }
            }
            let mut stream: *mut AAudioStream = std::ptr::null_mut();
            let open_res = unsafe { AAudioStreamBuilder_openStream(builder, &mut stream) };
            unsafe {
                let _ = AAudioStreamBuilder_delete(builder);
            }
            if open_res != AAUDIO_OK || stream.is_null() {
                return Err(format!(
                    "AAudioStreamBuilder_openStream failed ({})",
                    open_res
                ));
            }
            let hw_burst = unsafe { AAudioStream_getFramesPerBurst(stream) };
            let start_res = unsafe { AAudioStream_requestStart(stream) };
            if start_res != AAUDIO_OK {
                unsafe {
                    let _ = AAudioStream_close(stream);
                }
                return Err(format!("AAudioStream_requestStart failed ({})", start_res));
            }
            Ok(Self {
                target: MobileAudioTarget::AndroidAAudio,
                config: MobileAudioStreamConfig {
                    sample_rate,
                    channels,
                    frames_per_burst: if hw_burst > 0 {
                        hw_burst as usize
                    } else {
                        burst
                    },
                    exclusive_low_latency: config.exclusive_low_latency,
                },
                running: AtomicBool::new(true),
                frames_rendered: AtomicU64::new(0),
                aaudio_stream: stream,
            })
        }

        #[cfg(target_os = "ios")]
        {
            let desc = IosAudioComponentDescription {
                component_type: K_AUDIO_UNIT_TYPE_OUTPUT,
                component_sub_type: K_AUDIO_UNIT_SUBTYPE_REMOTE_IO,
                component_manufacturer: K_AUDIO_UNIT_MANUFACTURER_APPLE,
                component_flags: 0,
                component_flags_mask: 0,
            };
            let comp = unsafe { AudioComponentFindNext(std::ptr::null_mut(), &desc) };
            if comp.is_null() {
                return Err("CoreAudio RemoteIO AudioComponent not found on iOS".to_string());
            }
            let mut unit: *mut c_void = std::ptr::null_mut();
            let new_err = unsafe { AudioComponentInstanceNew(comp, &mut unit) };
            if new_err != 0 || unit.is_null() {
                return Err(format!("AudioComponentInstanceNew failed ({})", new_err));
            }
            let init_err = unsafe { AudioUnitInitialize(unit) };
            if init_err != 0 {
                unsafe {
                    let _ = AudioComponentInstanceDispose(unit);
                }
                return Err(format!("AudioUnitInitialize failed ({})", init_err));
            }
            let start_err = unsafe { AudioOutputUnitStart(unit) };
            if start_err != 0 {
                unsafe {
                    let _ = AudioUnitUninitialize(unit);
                    let _ = AudioComponentInstanceDispose(unit);
                }
                return Err(format!("AudioOutputUnitStart failed ({})", start_err));
            }
            Ok(Self {
                target: MobileAudioTarget::IosRemoteIo,
                config: MobileAudioStreamConfig {
                    sample_rate,
                    channels,
                    frames_per_burst: burst,
                    exclusive_low_latency: config.exclusive_low_latency,
                },
                running: AtomicBool::new(true),
                frames_rendered: AtomicU64::new(0),
                ios_unit: unit,
            })
        }

        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            Ok(Self {
                target: MobileAudioTarget::DesktopHostFallback,
                config: MobileAudioStreamConfig {
                    sample_rate,
                    channels,
                    frames_per_burst: burst,
                    exclusive_low_latency: config.exclusive_low_latency,
                },
                running: AtomicBool::new(true),
                frames_rendered: AtomicU64::new(0),
                _marker: std::ptr::null_mut(),
            })
        }
    }

    /// Execute one real-time interleaved audio render callback with zero heap allocation.
    #[inline]
    pub fn render_callback_interleaved<F>(&mut self, output: &mut [f32], mut render_fn: F) -> usize
    where
        F: FnMut(&mut [f32]),
    {
        if !self.is_running() || output.is_empty() {
            return 0;
        }
        render_fn(output);
        for s in output.iter_mut() {
            if !s.is_finite() {
                *s = 0.0;
            } else {
                *s = s.clamp(-1.0, 1.0);
            }
        }
        let ch = self.config.channels.max(1) as usize;
        let frames = output.len() / ch;
        self.frames_rendered
            .fetch_add(frames as u64, Ordering::Relaxed);
        frames
    }

    pub fn target(&self) -> MobileAudioTarget {
        self.target
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn frames_rendered(&self) -> u64 {
        self.frames_rendered.load(Ordering::Relaxed)
    }

    /// Estimated double-buffered round-trip hardware burst latency in milliseconds.
    pub fn estimated_latency_ms(&self) -> f32 {
        (self.config.frames_per_burst as f32 / self.config.sample_rate as f32) * 1000.0 * 2.0
    }

    /// Stop the mobile audio stream cleanly.
    pub fn stop(&mut self) {
        if self.running.swap(false, Ordering::Relaxed) {
            #[cfg(target_os = "android")]
            if !self.aaudio_stream.is_null() {
                unsafe {
                    let _ = AAudioStream_requestStop(self.aaudio_stream);
                }
            }
            #[cfg(target_os = "ios")]
            if !self.ios_unit.is_null() {
                unsafe {
                    let _ = AudioOutputUnitStop(self.ios_unit);
                }
            }
        }
    }
}

impl Drop for MobileAudioSession {
    fn drop(&mut self) {
        self.stop();
        #[cfg(target_os = "android")]
        if !self.aaudio_stream.is_null() {
            unsafe {
                let _ = AAudioStream_close(self.aaudio_stream);
            }
            self.aaudio_stream = std::ptr::null_mut();
        }
        #[cfg(target_os = "ios")]
        if !self.ios_unit.is_null() {
            unsafe {
                let _ = AudioUnitUninitialize(self.ios_unit);
                let _ = AudioComponentInstanceDispose(self.ios_unit);
            }
            self.ios_unit = std::ptr::null_mut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::allocator::AllocGuard;

    #[test]
    fn test_mobile_audio_abi_constants_and_latency_calculation() {
        assert_eq!(AAUDIO_OK, 0);
        assert_eq!(AAUDIO_FORMAT_PCM_FLOAT, 2);
        assert_eq!(AAUDIO_PERFORMANCE_MODE_LOW_LATENCY, 12);
        assert_eq!(K_AUDIO_UNIT_TYPE_OUTPUT, 0x6175_6F75);
        assert_eq!(K_AUDIO_UNIT_SUBTYPE_REMOTE_IO, 0x7269_6F63);
        assert_eq!(K_AUDIO_UNIT_MANUFACTURER_APPLE, 0x6170_706C);

        let session = MobileAudioSession::open(MobileAudioStreamConfig::default()).unwrap();
        assert!((session.estimated_latency_ms() - 8.0).abs() < 0.01);
    }

    #[test]
    fn test_mobile_audio_session_open_render_stop_and_zero_alloc() {
        let mut session = MobileAudioSession::open(MobileAudioStreamConfig {
            sample_rate: 48_000,
            channels: 2,
            frames_per_burst: 64,
            exclusive_low_latency: true,
        })
        .unwrap();
        assert!(session.is_running());

        let mut interleaved = [0.0f32; 128];
        let rendered = {
            let _guard = AllocGuard::new();
            session.render_callback_interleaved(&mut interleaved, |buf| {
                for (i, slot) in buf.iter_mut().enumerate() {
                    let sample = (i / 2) as f32 * 440.0 * std::f32::consts::TAU / 48_000.0;
                    *slot = sample.sin() * 0.5;
                }
            })
        };

        assert_eq!(rendered, 64);
        assert_eq!(session.frames_rendered(), 64);
        assert!(interleaved[2].abs() > 0.01);

        session.stop();
        assert!(!session.is_running());
        assert_eq!(
            session.render_callback_interleaved(&mut interleaved, |_| {}),
            0
        );
    }
}
