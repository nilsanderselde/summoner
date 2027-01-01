#![allow(clippy::all)]

use crate::traits::SignalProcessor;
use std::sync::Arc;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

/// Loop mode for sample playback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoopMode {
    #[default]
    NoLoop,
    Loop,
    LoopContinuous,
    PingPong,
    LoopRelease,
}

/// Round-robin cycling mode for multisampled instruments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RoundRobinMode {
    #[default]
    Sequential,
    Random,
    Cycle,
}

/// A shared buffer holding audio samples (e.g., loaded from a WAV/FLAC file).
#[derive(Debug, Clone)]
pub struct SampleBuffer {
    pub data: Vec<Sample>,
    pub sample_rate: u32,
    pub channels: usize,
}

impl SampleBuffer {
    pub fn new(data: Vec<Sample>, sample_rate: u32, channels: usize) -> Self {
        Self {
            data,
            sample_rate,
            channels,
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

/// A mapped region in a multi-sampled instrument.
#[derive(Debug, Clone)]
pub struct SampleRegion {
    pub lokey: u8,
    pub hikey: u8,
    pub pitch_keycenter: u8,
    pub lovel: u8,
    pub hivel: u8,
    pub loop_mode: LoopMode,
    pub loop_start: usize,
    pub loop_end: usize,
    pub sample_path: String,
    pub buffer: Option<Arc<SampleBuffer>>,
    /// Round-robin group identifier.
    pub round_robin_group: u8,
    /// Specific 0-based round-robin index within the group.
    pub round_robin_index: u8,
    /// Total round-robin variations available in this group.
    pub round_robin_count: u8,
}

impl SampleRegion {
    pub fn new(lokey: u8, hikey: u8, pitch_keycenter: u8, sample_path: impl Into<String>) -> Self {
        Self {
            lokey,
            hikey,
            pitch_keycenter,
            lovel: 0,
            hivel: 127,
            loop_mode: LoopMode::NoLoop,
            loop_start: 0,
            loop_end: 0,
            sample_path: sample_path.into(),
            buffer: None,
            round_robin_group: 0,
            round_robin_index: 0,
            round_robin_count: 1,
        }
    }

    pub fn with_velocity(mut self, lovel: u8, hivel: u8) -> Self {
        self.lovel = lovel;
        self.hivel = hivel;
        self
    }

    pub fn with_round_robin(mut self, group: u8, index: u8, count: u8) -> Self {
        self.round_robin_group = group;
        self.round_robin_index = index;
        self.round_robin_count = count.max(1);
        self
    }

    pub fn matches(&self, note: u8, velocity: u8) -> bool {
        note >= self.lokey && note <= self.hikey && velocity >= self.lovel && velocity <= self.hivel
    }

    pub fn matches_with_rr(&self, note: u8, velocity: u8, rr_idx: u8) -> bool {
        if !self.matches(note, velocity) {
            return false;
        }
        if self.round_robin_count <= 1 {
            true
        } else {
            self.round_robin_index == (rr_idx % self.round_robin_count)
        }
    }
}

/// Bank of multi-sample regions for SFZ/SF2 instrument loading.
#[derive(Debug, Clone)]
pub struct MultiSampleBank {
    pub regions: Vec<SampleRegion>,
    pub round_robin_mode: RoundRobinMode,
    rr_counters: std::collections::HashMap<u8, u8>,
}

impl Default for MultiSampleBank {
    fn default() -> Self {
        Self {
            regions: Vec::new(),
            round_robin_mode: RoundRobinMode::Sequential,
            rr_counters: std::collections::HashMap::new(),
        }
    }
}

impl MultiSampleBank {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_region(&mut self, region: SampleRegion) {
        self.regions.push(region);
    }

    pub fn find_region(&self, note: u8, velocity: u8) -> Option<&SampleRegion> {
        self.regions.iter().find(|r| r.matches(note, velocity))
    }

    /// Selects a matching region taking round-robin state into account and advances the RR counter.
    pub fn select_region(&mut self, note: u8, velocity: u8) -> Option<SampleRegion> {
        let matching: Vec<(usize, &SampleRegion)> = self
            .regions
            .iter()
            .enumerate()
            .filter(|(_, r)| r.matches(note, velocity))
            .collect();

        if matching.is_empty() {
            return self.find_nearest_region(note, velocity).cloned();
        }

        // Check if there is round-robin differentiation among matches
        let has_rr = matching.iter().any(|(_, r)| r.round_robin_count > 1);
        if !has_rr {
            return Some((*matching[0].1).clone());
        }

        let counter = self.rr_counters.entry(note).or_insert(0);
        let cur_rr = match self.round_robin_mode {
            RoundRobinMode::Sequential | RoundRobinMode::Cycle => *counter,
            RoundRobinMode::Random => {
                // Pseudo-random index without extra dependencies
                ((*counter as u32 * 1103515245 + 12345) & 0x7F) as u8
            }
        };

        let selected = matching
            .iter()
            .find(|(_, r)| r.matches_with_rr(note, velocity, cur_rr))
            .map(|(_, r)| (*r).clone())
            .unwrap_or_else(|| (*matching[0].1).clone());

        *counter = counter.wrapping_add(1);
        Some(selected)
    }

    pub fn auto_map_regions_by_keycenter(&mut self) {
        if self.regions.is_empty() {
            return;
        }
        self.regions.sort_by_key(|r| r.pitch_keycenter);
        let n = self.regions.len();
        for i in 0..n {
            let lokey = if i == 0 {
                0
            } else {
                ((self.regions[i - 1].pitch_keycenter as u16
                    + self.regions[i].pitch_keycenter as u16)
                    / 2
                    + 1) as u8
            };
            let hikey = if i == n - 1 {
                127
            } else {
                ((self.regions[i].pitch_keycenter as u16
                    + self.regions[i + 1].pitch_keycenter as u16)
                    / 2) as u8
            };
            self.regions[i].lokey = lokey;
            self.regions[i].hikey = hikey;
        }
    }

    pub fn find_nearest_region(&self, note: u8, velocity: u8) -> Option<&SampleRegion> {
        if self.regions.is_empty() {
            return None;
        }
        if let Some(r) = self.find_region(note, velocity) {
            return Some(r);
        }
        let vel_matches: Vec<&SampleRegion> = self
            .regions
            .iter()
            .filter(|r| velocity >= r.lovel && velocity <= r.hivel)
            .collect();

        let pool = if !vel_matches.is_empty() {
            vel_matches
        } else {
            self.regions.iter().collect()
        };

        pool.into_iter()
            .min_by_key(|r| (note as i32 - r.pitch_keycenter as i32).abs())
    }

    /// Build a zero-external-asset General MIDI fallback multi-sample bank spanning notes `0..=127`
    /// across 4 harmonic keyzones (sub/bass, warm piano/e-piano, bright bell/lead, high crystal)
    /// so `SamplerDevice`, `MultiSamplerNode`, and `Sf2SoundFont` produce rich playable audio immediately.
    pub fn new_default_gm_bank(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        let mut bank = Self::new();
        let zones: [(u8, u8, u8, f32, usize, &str); 4] = [
            (0, 47, 36, 0.35, 3, "builtin_gm_bass"),
            (48, 71, 60, 0.55, 5, "builtin_gm_piano"),
            (72, 95, 84, 0.70, 7, "builtin_gm_lead"),
            (96, 127, 108, 0.45, 4, "builtin_gm_crystal"),
        ];

        for (lokey, hikey, root, brightness, harmonics, label) in zones {
            let root_hz = 440.0 * 2.0f32.powf((root as f32 - 69.0) / 12.0);
            // Compute integer period cycles inside 4096+ frames for clickless looping
            let min_frames = (sr as f32 * 0.25).round() as usize;
            let period = (sr as f32 / root_hz).max(8.0);
            let cycles = ((min_frames as f32) / period).round().max(1.0);
            let total_frames = (cycles * period).round().max(64.0) as usize;

            let mut data = Vec::with_capacity(total_frames);
            for i in 0..total_frames {
                let phase = (i as f32 / sr as f32) * root_hz;
                let mut samp = 0.0f32;
                for h in 1..=harmonics {
                    let h_f = h as f32;
                    let amp = brightness.powf(h_f - 1.0) / h_f;
                    samp += (2.0 * std::f32::consts::PI * phase * h_f).sin() * amp;
                }
                data.push((samp * 0.45).clamp(-1.0, 1.0));
            }

            let buf = Arc::new(SampleBuffer::new(data, sr, 1));
            let mut region = SampleRegion::new(lokey, hikey, root, label);
            region.loop_mode = LoopMode::LoopContinuous;
            region.loop_start = 0;
            region.loop_end = total_frames;
            region.buffer = Some(buf);
            bank.add_region(region);
        }

        bank
    }

    /// Ensure at least one keyzone has an active sample buffer loaded, populating the built-in
    /// General MIDI fallback bank when `self.regions` has no loaded buffers.
    pub fn ensure_default_fallback(&mut self, sample_rate: u32) {
        let has_loaded = self.regions.iter().any(|r| r.buffer.is_some());
        if !has_loaded {
            let fallback = Self::new_default_gm_bank(sample_rate);
            self.regions = fallback.regions;
        }
    }

    /// Convert a parsed `Sf2SoundFont` (SoundFont 2.04) into a playable `MultiSampleBank`,
    /// falling back to the built-in GM bank if the SF2 contains no valid presets or samples.
    pub fn from_sf2(sf2: &crate::sf2_parser::Sf2SoundFont, sample_rate: u32) -> Self {
        if !sf2.presets.is_empty() {
            if let Ok(mut bank) = sf2.build_bank_for_preset(0) {
                bank.ensure_default_fallback(sample_rate);
                return bank;
            }
        }
        Self::new_default_gm_bank(sample_rate)
    }
}

pub fn load_flac(path: &std::path::Path) -> Result<SampleBuffer, String> {
    let mut reader = claxon::FlacReader::open(path).map_err(|e| e.to_string())?;
    let info = reader.streaminfo();
    let mut data = Vec::new();

    let scale = 1.0 / (1i64 << (info.bits_per_sample - 1)) as f32;

    for sample in reader.samples() {
        let s = sample.map_err(|e| e.to_string())?;
        data.push(s as f32 * scale);
    }

    Ok(SampleBuffer::new(
        data,
        info.sample_rate,
        info.channels as usize,
    ))
}

pub fn load_wav(path: &std::path::Path) -> Result<SampleBuffer, String> {
    let mut reader = hound::WavReader::open(path).map_err(|e| e.to_string())?;
    let spec = reader.spec();
    let mut data = Vec::new();

    if spec.sample_format == hound::SampleFormat::Float {
        for sample in reader.samples::<f32>() {
            data.push(sample.map_err(|e| e.to_string())?);
        }
    } else {
        let scale = 1.0 / (1i64 << (spec.bits_per_sample - 1)) as f32;
        for sample in reader.samples::<i32>() {
            let s = sample.map_err(|e| e.to_string())?;
            data.push(s as f32 * scale);
        }
    }

    Ok(SampleBuffer::new(
        data,
        spec.sample_rate,
        spec.channels as usize,
    ))
}

pub fn load_sample_file(path: &std::path::Path) -> Result<SampleBuffer, String> {
    match path.extension().and_then(|e| e.to_str()) {
        Some("flac") | Some("FLAC") => load_flac(path),
        Some("wav") | Some("WAV") => load_wav(path),
        _ => Err(format!("Unsupported file format for {}", path.display())),
    }
}

pub fn load_bank_buffers(bank: &mut MultiSampleBank, base_path: &std::path::Path) -> Vec<String> {
    let mut errors = Vec::new();
    for region in &mut bank.regions {
        if region.buffer.is_none() {
            let full_path = base_path.join(&region.sample_path);
            match load_sample_file(&full_path) {
                Ok(buf) => region.buffer = Some(Arc::new(buf)),
                Err(e) => errors.push(e),
            }
        }
    }
    errors
}

/// A Sampler node that plays back a loaded single `SampleBuffer`.
#[derive(Debug, Clone)]
pub struct SamplerNode {
    buffer: Option<Arc<SampleBuffer>>,
    playback_position: f64,
    playback_rate: f64,
    playing: bool,
    loop_enabled: bool,
    env_gain: f32,
    releasing: bool,
    attack_inc: f32,
    release_inc: f32,
    pub master_gain: f32,
}

impl Default for SamplerNode {
    fn default() -> Self {
        Self {
            buffer: None,
            playback_position: 0.0,
            playback_rate: 1.0,
            playing: false,
            loop_enabled: false,
            env_gain: 1.0,
            releasing: false,
            attack_inc: 1.0,
            release_inc: 1.0,
            master_gain: 1.0,
        }
    }
}

impl SamplerNode {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a `SamplerNode` preloaded with a clickless-looping built-in warm harmonic tone
    /// centered at MIDI note 60 (C4) and smooth anti-click onset/release envelopes.
    pub fn new_with_fallback(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        let root_hz = 261.6256_f32;
        let min_frames = (sr as f32 * 0.5).round() as usize;
        let period = (sr as f32 / root_hz).max(8.0);
        let cycles = (min_frames as f32 / period).round().max(1.0);
        let total_frames = (cycles * period).round().max(64.0) as usize;

        let mut data = Vec::with_capacity(total_frames);
        for i in 0..total_frames {
            let phase = (i as f32 / sr as f32) * root_hz;
            let mut samp = 0.0f32;
            for h in 1..=6usize {
                let h_f = h as f32;
                let amp = 0.55f32.powf(h_f - 1.0) / h_f;
                samp += (2.0 * std::f32::consts::PI * phase * h_f).sin() * amp;
            }
            data.push((samp * 0.48).clamp(-1.0, 1.0));
        }

        let atk_samples = (sr as f32 * 0.005).max(1.0);
        let rel_samples = (sr as f32 * 0.015).max(1.0);
        Self {
            buffer: Some(Arc::new(SampleBuffer::new(data, sr, 1))),
            playback_position: 0.0,
            playback_rate: 1.0,
            playing: false,
            loop_enabled: true,
            env_gain: 0.0,
            releasing: false,
            attack_inc: 1.0 / atk_samples,
            release_inc: 1.0 / rel_samples,
            master_gain: 1.0,
        }
    }

    pub fn set_buffer(&mut self, buffer: Arc<SampleBuffer>) {
        self.buffer = Some(buffer);
        self.playback_position = 0.0;
    }

    pub fn trigger(&mut self, rate: f64) {
        self.playback_rate = rate;
        self.playback_position = 0.0;
        self.playing = true;
        self.releasing = false;
        self.env_gain = if self.attack_inc < 1.0 { 0.0 } else { 1.0 };
    }

    pub fn trigger_pitch(&mut self, semitones: f64) {
        self.playback_rate = 2.0f64.powf(semitones / 12.0);
        self.playback_position = 0.0;
        self.playing = true;
        self.releasing = false;
        self.env_gain = if self.attack_inc < 1.0 { 0.0 } else { 1.0 };
    }

    pub fn stop(&mut self) {
        if self.release_inc < 1.0 && self.playing {
            self.releasing = true;
        } else {
            self.playing = false;
        }
    }
}

impl SignalProcessor for SamplerNode {
    fn name(&self) -> &str {
        "SamplerNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, .. } => {
                if ctx.tuning_edo_divisions == 12 && (ctx.tuning_root_hz - 440.0).abs() < 1e-3 {
                    self.trigger_pitch(note as f64 - 60.0);
                } else {
                    let root_c4_12tet = 440.0 * 2.0f32.powf(-9.0 / 12.0);
                    self.trigger_pitch(0.0);
                    self.playback_rate =
                        (ctx.note_to_hz(note as i32) / root_c4_12tet).clamp(0.0625, 16.0) as f64;
                }
            }
            NodeEvent::NoteOff { .. } => {
                self.stop();
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.playback_rate = (value as f64).max(0.01);
            }
            NodeEvent::SetParam { id: 1, value } => {
                if let Some(buf) = &self.buffer {
                    let total_frames = buf.data.len() / buf.channels.max(1);
                    if total_frames > 0 {
                        let frac = (value as f64).clamp(0.0, 0.999);
                        self.playback_position = frac * total_frames as f64;
                    }
                }
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.master_gain = value.clamp(0.0, 2.0);
            }
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process_block(
        &mut self,
        _inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if outputs.is_empty() {
            return;
        }

        let block_size = outputs[0].len();

        if let Some(buf) = &self.buffer {
            if self.playing && !buf.data.is_empty() {
                let total_frames = buf.data.len() / buf.channels.max(1);
                if total_frames == 0 {
                    for out in outputs.iter_mut() {
                        out.fill(0.0);
                    }
                    return;
                }

                for i in 0..block_size {
                    if self.releasing {
                        self.env_gain = (self.env_gain - self.release_inc).max(0.0);
                        if self.env_gain <= 0.0 {
                            self.playing = false;
                            self.releasing = false;
                            for ch in outputs.iter_mut() {
                                ch[i..block_size].fill(0.0);
                            }
                            break;
                        }
                    } else if self.env_gain < 1.0 {
                        self.env_gain = (self.env_gain + self.attack_inc).min(1.0);
                    }

                    if self.loop_enabled && self.playback_position >= total_frames as f64 {
                        self.playback_position %= total_frames as f64;
                    }

                    let pos_floor = self.playback_position.floor() as usize;
                    let frac = (self.playback_position - pos_floor as f64) as f32;

                    if pos_floor >= total_frames {
                        self.playing = false;
                        for ch in outputs.iter_mut() {
                            ch[i..block_size].fill(0.0);
                        }
                        break;
                    }

                    let next_pos = if self.loop_enabled {
                        (pos_floor + 1) % total_frames
                    } else {
                        (pos_floor + 1).min(total_frames - 1)
                    };
                    if buf.channels == 1 {
                        let s0 = buf.data[pos_floor];
                        let s1 = buf.data[next_pos];
                        let s = (s0 + frac * (s1 - s0)) * self.env_gain;
                        for ch in outputs.iter_mut() {
                            ch[i] = s;
                        }
                    } else {
                        for (ch_idx, out_ch) in outputs.iter_mut().enumerate() {
                            let src_ch = ch_idx.min(buf.channels - 1);
                            let s0 = buf.data[pos_floor * buf.channels + src_ch];
                            let s1 = buf.data[next_pos * buf.channels + src_ch];
                            out_ch[i] = (s0 + frac * (s1 - s0)) * self.env_gain;
                        }
                    }

                    self.playback_position += self.playback_rate;
                }
                if (self.master_gain - 1.0).abs() > 1e-6 {
                    let g = self.master_gain;
                    for out in outputs.iter_mut() {
                        for s in out.iter_mut() {
                            *s *= g;
                        }
                    }
                }
            } else {
                for out in outputs.iter_mut() {
                    out.fill(0.0);
                }
            }
        } else {
            for out in outputs.iter_mut() {
                out.fill(0.0);
            }
        }
    }
}

/// Multi-region Sampler Node supporting SFZ regions, linear interpolation, pitch scaling, and continuous looping.
#[derive(Debug, Clone)]
pub struct MultiSamplerNode {
    pub bank: MultiSampleBank,
    active_region_idx: Option<usize>,
    playback_position: f64,
    playback_rate: f64,
    playback_reverse: bool,
    key_released: bool,
    playing: bool,
    pub master_gain: f32,
}

impl Default for MultiSamplerNode {
    fn default() -> Self {
        Self::new(MultiSampleBank::default())
    }
}

impl MultiSamplerNode {
    pub fn new(bank: MultiSampleBank) -> Self {
        Self {
            bank,
            active_region_idx: None,
            playback_position: 0.0,
            playback_rate: 1.0,
            playback_reverse: false,
            key_released: false,
            playing: false,
            master_gain: 1.0,
        }
    }

    pub fn trigger_note(&mut self, note: u8, velocity: u8) {
        if let Some(region) = self.bank.select_region(note, velocity) {
            if let Some(idx) = self.bank.regions.iter().position(|r| {
                r.sample_path == region.sample_path
                    && r.pitch_keycenter == region.pitch_keycenter
                    && r.round_robin_index == region.round_robin_index
            }) {
                let semitone_diff = note as f64 - region.pitch_keycenter as f64;
                self.playback_rate = 2.0f64.powf(semitone_diff / 12.0);
                self.active_region_idx = Some(idx);
                self.playback_position = 0.0;
                self.playback_reverse = false;
                self.key_released = false;
                self.playing = true;
            }
        }
    }

    /// Trigger a matching sample region without any heap allocations (RT-safe for drum pads).
    pub fn trigger_note_zero_alloc(&mut self, note: u8, velocity: u8) {
        if self.bank.regions.is_empty() {
            return;
        }
        let chosen_idx = self
            .bank
            .regions
            .iter()
            .position(|r| r.matches(note, velocity))
            .or_else(|| {
                self.bank
                    .regions
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, r)| (note as i32 - r.pitch_keycenter as i32).abs())
                    .map(|(i, _)| i)
            });
        if let Some(idx) = chosen_idx {
            let semitone_diff = note as f64 - self.bank.regions[idx].pitch_keycenter as f64;
            self.playback_rate = 2.0f64.powf(semitone_diff / 12.0);
            self.active_region_idx = Some(idx);
            self.playback_position = 0.0;
            self.playback_reverse = false;
            self.key_released = false;
            self.playing = true;
        }
    }

    /// Zero-allocation note trigger honoring per-track microtonal tuning in `ctx`.
    pub fn trigger_note_with_ctx(&mut self, note: u8, velocity: u8, ctx: &ProcessContext) {
        self.trigger_note_zero_alloc(note, velocity);
        if ctx.tuning_edo_divisions != 12 || (ctx.tuning_root_hz - 440.0).abs() >= 1e-3 {
            if let Some(idx) = self.active_region_idx {
                if let Some(region) = self.bank.regions.get(idx) {
                    let root_hz =
                        440.0 * 2.0f32.powf((region.pitch_keycenter as f32 - 69.0) / 12.0);
                    self.playback_rate =
                        (ctx.note_to_hz(note as i32) / root_hz).clamp(0.0625, 16.0) as f64;
                }
            }
        }
    }

    /// Current playback rate multiplier.
    pub fn playback_rate(&self) -> f64 {
        self.playback_rate
    }

    pub fn stop(&mut self) {
        self.key_released = true;
        if let Some(idx) = self.active_region_idx {
            let region = &self.bank.regions[idx];
            if matches!(region.loop_mode, LoopMode::NoLoop | LoopMode::LoopRelease) {
                if region.loop_mode == LoopMode::NoLoop {
                    self.playing = false;
                }
            } else {
                self.playing = false;
            }
        } else {
            self.playing = false;
        }
    }
}

impl SignalProcessor for MultiSamplerNode {
    fn name(&self) -> &str {
        "MultiSamplerNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, velocity } => {
                let vel_u8 = (velocity.clamp(0.0, 1.0) * 127.0).round() as u8;
                self.trigger_note_with_ctx(note, vel_u8.max(1), ctx);
            }
            NodeEvent::NoteOff { .. } => {
                self.stop();
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.playback_rate = (value as f64).max(0.01);
            }
            NodeEvent::SetParam { id: 1, value } => {
                if let Some(idx) = self.active_region_idx {
                    if let Some(region) = self.bank.regions.get(idx) {
                        if let Some(buf) = &region.buffer {
                            let total_frames = buf.data.len() / buf.channels.max(1);
                            if total_frames > 0 {
                                let frac = (value as f64).clamp(0.0, 0.999);
                                self.playback_position = frac * total_frames as f64;
                            }
                        }
                    }
                }
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.master_gain = value.clamp(0.0, 2.0);
            }
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process_block(
        &mut self,
        _inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if outputs.is_empty() {
            return;
        }

        let block_size = outputs[0].len();

        if let Some(region_idx) = self.active_region_idx {
            let region = &self.bank.regions[region_idx];
            if let Some(buf) = &region.buffer {
                if self.playing {
                    let channels = outputs.len().min(buf.channels);
                    let total_frames = buf.data.len() / buf.channels;

                    for i in 0..block_size {
                        let pos_floor = self.playback_position.floor() as usize;
                        let frac = (self.playback_position - pos_floor as f64) as f32;

                        let is_looping_mode =
                            matches!(region.loop_mode, LoopMode::Loop | LoopMode::LoopContinuous)
                                || (region.loop_mode == LoopMode::LoopRelease
                                    && !self.key_released);

                        let is_pingpong = region.loop_mode == LoopMode::PingPong;

                        if (is_looping_mode || is_pingpong)
                            && region.loop_end > region.loop_start
                            && region.loop_end <= total_frames
                        {
                            let loop_start_f = region.loop_start as f64;
                            let loop_end_f = region.loop_end as f64;
                            let loop_len = loop_end_f - loop_start_f;

                            if is_pingpong {
                                if !self.playback_reverse && pos_floor >= region.loop_end {
                                    self.playback_reverse = true;
                                    let over = self.playback_position - loop_end_f;
                                    self.playback_position = (loop_end_f - over).max(loop_start_f);
                                } else if self.playback_reverse
                                    && self.playback_position <= loop_start_f
                                {
                                    self.playback_reverse = false;
                                    let under = loop_start_f - self.playback_position;
                                    self.playback_position = (loop_start_f + under).min(loop_end_f);
                                }
                            } else if pos_floor >= region.loop_end {
                                self.playback_position = loop_start_f
                                    + ((self.playback_position - loop_start_f) % loop_len);
                            }
                        } else if pos_floor >= total_frames || self.playback_position < 0.0 {
                            self.playing = false;
                            for ch in 0..outputs.len() {
                                outputs[ch][i..block_size].fill(0.0);
                            }
                            break;
                        }

                        let cur_pos = self.playback_position.floor() as usize;
                        let next_pos = (cur_pos + 1).min(total_frames - 1);
                        for ch in 0..channels {
                            let s0 = buf.data[cur_pos * buf.channels + ch];
                            let s1 = buf.data[next_pos * buf.channels + ch];
                            outputs[ch][i] = s0 + frac * (s1 - s0);
                        }

                        if self.playback_reverse {
                            self.playback_position -= self.playback_rate;
                        } else {
                            self.playback_position += self.playback_rate;
                        }
                    }
                    if (self.master_gain - 1.0).abs() > 1e-6 {
                        let g = self.master_gain;
                        for out in outputs.iter_mut() {
                            for s in out.iter_mut() {
                                *s *= g;
                            }
                        }
                    }
                } else {
                    for out in outputs.iter_mut() {
                        out.fill(0.0);
                    }
                }
            } else {
                for out in outputs.iter_mut() {
                    out.fill(0.0);
                }
            }
        } else {
            for out in outputs.iter_mut() {
                out.fill(0.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multi_sampler_node_pitch_and_region_matching() {
        let mut bank = MultiSampleBank::new();
        let mut reg = SampleRegion::new(60, 72, 60, "samples/Piano/C4.wav");

        let sin_data: Vec<f32> = (0..44100)
            .map(|i| (i as f32 * 440.0 * 2.0 * std::f32::consts::PI / 44100.0).sin())
            .collect();
        reg.buffer = Some(Arc::new(SampleBuffer::new(sin_data, 44100, 1)));

        bank.add_region(reg);
        let mut sampler = MultiSamplerNode::new(bank);

        sampler.trigger_note(60, 100);
        assert!(sampler.playing);
        assert_eq!(sampler.playback_rate, 1.0);

        sampler.trigger_note(72, 100);
        assert!((sampler.playback_rate - 2.0).abs() < 1e-4);
    }
    #[test]
    fn test_wav_file_loading() {
        use hound::{SampleFormat, WavSpec, WavWriter};

        let file_path = std::env::temp_dir().join("test_load.wav");
        let spec = WavSpec {
            channels: 1,
            sample_rate: 44100,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };

        let mut writer = WavWriter::create(&file_path, spec).unwrap();
        // Generate a 440 Hz sine wave
        for t in 0..44100 {
            let sample = (t as f32 * 440.0 * 2.0 * std::f32::consts::PI / 44100.0).sin();
            let amplitude = i16::MAX as f32;
            writer.write_sample((sample * amplitude) as i16).unwrap();
        }
        writer.finalize().unwrap();

        let buffer = super::load_wav(&file_path).unwrap();
        assert_eq!(buffer.sample_rate, 44100);
        assert_eq!(buffer.channels, 1);
        assert_eq!(buffer.data.len(), 44100);

        // Check first few samples
        for t in 0..10 {
            let expected = (t as f32 * 440.0 * 2.0 * std::f32::consts::PI / 44100.0).sin();
            assert!((buffer.data[t] - expected).abs() < 1e-4);
        }

        std::fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn test_load_bank_buffers_fills_regions() {
        use hound::{SampleFormat, WavSpec, WavWriter};
        let temp_dir = std::env::temp_dir();
        let wav_path = temp_dir.join("bank_test.wav");
        let spec = WavSpec {
            channels: 1,
            sample_rate: 44100,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        let mut writer = WavWriter::create(&wav_path, spec).unwrap();
        writer.write_sample(0i16).unwrap();
        writer.finalize().unwrap();

        let mut bank = MultiSampleBank::new();
        let reg = SampleRegion::new(60, 60, 60, "bank_test.wav");
        bank.add_region(reg);

        let errs = load_bank_buffers(&mut bank, &temp_dir);
        assert!(
            errs.is_empty(),
            "load_bank_buffers returned errors: {:?}",
            errs
        );
        assert!(
            bank.regions[0].buffer.is_some(),
            "Region buffer should be loaded"
        );

        let _ = std::fs::remove_file(wav_path);
    }

    #[test]
    fn test_load_wav_round_trip() {
        use hound::{SampleFormat, WavSpec, WavWriter};

        let file_path = std::env::temp_dir().join("test_load_wav_round_trip.wav");
        let spec = WavSpec {
            channels: 2,
            sample_rate: 48000,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };

        let mut writer = WavWriter::create(&file_path, spec).unwrap();
        for t in 0..100 {
            writer.write_sample((t * 100) as i16).unwrap();
            writer.write_sample((-t * 100) as i16).unwrap();
        }
        writer.finalize().unwrap();

        let buffer = load_wav(&file_path).unwrap();
        assert_eq!(buffer.sample_rate, 48000);
        assert_eq!(buffer.channels, 2);
        assert_eq!(buffer.data.len(), 200);

        let _ = std::fs::remove_file(file_path);
    }

    #[test]
    fn test_load_flac_round_trip() {
        let flac_path = std::path::Path::new(
            "local/FreePatsGM-SFZ+FLAC-20221026/samples/Applause/Applause.flac",
        );
        if flac_path.exists() {
            let buffer = load_flac(flac_path).unwrap();
            assert!(buffer.sample_rate > 0);
            assert!(buffer.channels > 0);
            assert!(!buffer.data.is_empty());
        }
    }

    #[test]
    fn test_load_sample_file_wav() {
        use hound::{SampleFormat, WavSpec, WavWriter};
        let file_path = std::env::temp_dir().join("test_sample_file.wav");
        let spec = WavSpec {
            channels: 1,
            sample_rate: 44100,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        let mut writer = WavWriter::create(&file_path, spec).unwrap();
        writer.write_sample(1000i16).unwrap();
        writer.finalize().unwrap();

        let buffer = load_sample_file(&file_path).unwrap();
        assert_eq!(buffer.sample_rate, 44100);
        assert_eq!(buffer.channels, 1);

        let _ = std::fs::remove_file(file_path);
    }

    #[test]
    fn test_load_sample_file_flac() {
        let flac_path = std::path::Path::new(
            "local/FreePatsGM-SFZ+FLAC-20221026/samples/Applause/Applause.flac",
        );
        if flac_path.exists() {
            let buffer = load_sample_file(flac_path).unwrap();
            assert!(buffer.sample_rate > 0);
            assert!(buffer.channels > 0);
            assert!(!buffer.data.is_empty());
        }
    }

    #[test]
    fn test_auto_map_regions_by_keycenter() {
        let mut bank = MultiSampleBank::new();
        bank.add_region(SampleRegion::new(0, 0, 36, "c2.wav"));
        bank.add_region(SampleRegion::new(0, 0, 60, "c4.wav"));
        bank.add_region(SampleRegion::new(0, 0, 84, "c6.wav"));

        bank.auto_map_regions_by_keycenter();

        assert_eq!(bank.regions[0].lokey, 0);
        assert_eq!(bank.regions[0].hikey, 48); // (36+60)/2 = 48
        assert_eq!(bank.regions[1].lokey, 49);
        assert_eq!(bank.regions[1].hikey, 72); // (60+84)/2 = 72
        assert_eq!(bank.regions[2].lokey, 73);
        assert_eq!(bank.regions[2].hikey, 127);
    }

    #[test]
    fn test_find_nearest_region_and_velocity() {
        let mut bank = MultiSampleBank::new();
        let mut r1 = SampleRegion::new(0, 50, 40, "low.wav");
        r1.lovel = 0;
        r1.hivel = 64;

        let mut r2 = SampleRegion::new(51, 127, 80, "high.wav");
        r2.lovel = 65;
        r2.hivel = 127;

        bank.add_region(r1);
        bank.add_region(r2);

        // Note 55 is outside r1's note range, but matches r1 keycenter (40) better than r2 (80)
        let nearest = bank.find_nearest_region(55, 30);
        assert!(nearest.is_some());
        assert_eq!(nearest.unwrap().sample_path, "low.wav");
    }

    #[test]
    fn test_ping_pong_loop_mode() {
        let mut bank = MultiSampleBank::new();
        let mut reg = SampleRegion::new(0, 127, 60, "test_pp.wav");
        reg.loop_mode = LoopMode::PingPong;
        reg.loop_start = 10;
        reg.loop_end = 20;

        let dummy_data: Vec<f32> = (0..100).map(|i| i as f32).collect();
        reg.buffer = Some(Arc::new(SampleBuffer::new(dummy_data, 44100, 1)));

        bank.add_region(reg);
        let mut node = MultiSamplerNode::new(bank);
        node.trigger_note(60, 100);

        let inputs: [&[f32]; 0] = [];
        let mut out_l = vec![0.0f32; 30];
        let mut outputs = [&mut out_l[..]];
        let ctx = ProcessContext::new(44100, 120.0, 0);

        node.process_block(&inputs, &mut outputs, &ctx);
        // Position should advance into loop and reverse at 20
        assert!(node.playing);
    }

    #[test]
    fn test_multisample_velocity_and_round_robin() {
        let mut bank = MultiSampleBank::new();
        // Two velocity layers (soft, hard), with 2 round-robin variations each on C4 (note 60)
        let r_soft_rr1 = SampleRegion::new(60, 60, 60, "snare_soft_1.wav")
            .with_velocity(1, 64)
            .with_round_robin(0, 0, 2);
        let r_soft_rr2 = SampleRegion::new(60, 60, 60, "snare_soft_2.wav")
            .with_velocity(1, 64)
            .with_round_robin(0, 1, 2);
        let r_hard_rr1 = SampleRegion::new(60, 60, 60, "snare_hard_1.wav")
            .with_velocity(65, 127)
            .with_round_robin(1, 0, 2);
        let r_hard_rr2 = SampleRegion::new(60, 60, 60, "snare_hard_2.wav")
            .with_velocity(65, 127)
            .with_round_robin(1, 1, 2);

        bank.add_region(r_soft_rr1);
        bank.add_region(r_soft_rr2);
        bank.add_region(r_hard_rr1);
        bank.add_region(r_hard_rr2);

        // First trigger at soft velocity (vel 30): should pick soft_1
        let reg1 = bank.select_region(60, 30).unwrap();
        assert_eq!(reg1.sample_path, "snare_soft_1.wav");

        // Second trigger at soft velocity: should alternate to soft_2
        let reg2 = bank.select_region(60, 30).unwrap();
        assert_eq!(reg2.sample_path, "snare_soft_2.wav");

        // Third trigger at hard velocity (vel 100): counter is at 2 -> 2 % 2 = 0 -> hard_1
        let reg3 = bank.select_region(60, 100).unwrap();
        assert_eq!(reg3.sample_path, "snare_hard_1.wav");

        // Fourth trigger at hard velocity: counter is at 3 -> 3 % 2 = 1 -> hard_2
        let reg4 = bank.select_region(60, 100).unwrap();
        assert_eq!(reg4.sample_path, "snare_hard_2.wav");
    }

    #[test]
    fn test_default_gm_bank_and_sf2_fallback() {
        let bank = MultiSampleBank::new_default_gm_bank(44100);
        assert_eq!(bank.regions.len(), 4);
        assert!(bank.regions.iter().all(|r| r.buffer.is_some()));

        let mut node = MultiSamplerNode::new(bank);
        node.trigger_note(60, 100);
        let inputs: [&[f32]; 0] = [];
        let mut out_l = vec![0.0f32; 256];
        let mut outputs = [&mut out_l[..]];
        let ctx = ProcessContext::new(44100, 120.0, 0);
        node.process_block(&inputs, &mut outputs, &ctx);
        let energy: f32 = out_l.iter().map(|s| s * s).sum();
        assert!(
            energy > 1e-4,
            "Default GM bank should produce audible waveform"
        );

        let empty_sf2 = crate::sf2_parser::Sf2SoundFont {
            info: Default::default(),
            samples: Vec::new(),
            instruments: Vec::new(),
            presets: Vec::new(),
        };
        let sf2_bank = MultiSampleBank::from_sf2(&empty_sf2, 44100);
        assert_eq!(sf2_bank.regions.len(), 4);
    }

    #[test]
    fn test_sampler_and_multi_sampler_start_offset_param() {
        use summoner_core::node::NodeEvent;
        let ctx = ProcessContext::new(48_000, 120.0, 0);
        let data: Vec<f32> = (0..1000).map(|i| i as f32 / 1000.0).collect();

        let mut sampler = SamplerNode::new();
        sampler.set_buffer(Arc::new(SampleBuffer::new(data.clone(), 48_000, 1)));
        sampler.handle_event(
            &NodeEvent::NoteOn {
                note: 60,
                velocity: 1.0,
            },
            &ctx,
        );
        sampler.handle_event(&NodeEvent::SetParam { id: 1, value: 0.5 }, &ctx);
        let inputs: [&[f32]; 0] = [];
        let mut out = [0.0f32; 4];
        sampler.process_block(&inputs, &mut [&mut out[..]], &ctx);
        assert!(
            (out[0] - 0.5).abs() < 0.01,
            "Expected SamplerNode offset start at ~0.5, got {}",
            out[0]
        );

        let mut bank = MultiSampleBank::new_default_gm_bank(48_000);
        bank.regions[0].buffer = Some(Arc::new(SampleBuffer::new(data, 48_000, 1)));
        bank.regions[0].loop_mode = LoopMode::NoLoop;
        bank.regions[0].lokey = 0;
        bank.regions[0].hikey = 127;
        let mut multi = MultiSamplerNode::new(bank);
        multi.handle_event(
            &NodeEvent::NoteOn {
                note: 60,
                velocity: 1.0,
            },
            &ctx,
        );
        multi.handle_event(&NodeEvent::SetParam { id: 1, value: 0.75 }, &ctx);
        let mut out_m = [0.0f32; 4];
        multi.process_block(&inputs, &mut [&mut out_m[..]], &ctx);
        assert!(
            (out_m[0] - 0.75).abs() < 0.01,
            "Expected MultiSamplerNode offset start at ~0.75, got {}",
            out_m[0]
        );
    }

    #[test]
    fn test_samplers_microtonal_note_on() {
        use summoner_core::node::NodeEvent;
        let data = vec![0.25f32; 256];
        let mut sampler = SamplerNode::new();
        sampler.set_buffer(Arc::new(SampleBuffer::new(data.clone(), 48_000, 1)));
        let mut ctx = ProcessContext::new(48_000, 120.0, 0);
        ctx.tuning_edo_divisions = 19;
        ctx.tuning_root_hz = 432.0;

        let _guard = summoner_core::allocator::AllocGuard::new();
        sampler.handle_event(
            &NodeEvent::NoteOn {
                note: 60,
                velocity: 0.9,
            },
            &ctx,
        );
        drop(_guard);

        let root_c4_12tet = 440.0 * 2.0f32.powf(-9.0 / 12.0);
        let expected_rate = (ctx.note_to_hz(60) / root_c4_12tet) as f64;
        assert!(
            (sampler.playback_rate - expected_rate).abs() < 1e-4,
            "Expected microtonal playback_rate {}, got {}",
            expected_rate,
            sampler.playback_rate
        );

        let mut bank = MultiSampleBank::new_default_gm_bank(48_000);
        bank.regions[0].buffer = Some(Arc::new(SampleBuffer::new(data, 48_000, 1)));
        bank.regions[0].lokey = 0;
        bank.regions[0].hikey = 127;
        bank.regions[0].pitch_keycenter = 60;
        let mut multi = MultiSamplerNode::new(bank);
        multi.handle_event(
            &NodeEvent::NoteOn {
                note: 60,
                velocity: 0.9,
            },
            &ctx,
        );
        assert!(
            (multi.playback_rate - expected_rate).abs() < 1e-4,
            "Expected MultiSamplerNode microtonal playback_rate {}, got {}",
            expected_rate,
            multi.playback_rate
        );
    }
}
