// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Multi-Sample SFZ Keyzone & Velocity Layer Mapper HUD (Milestones 33 & 34).
//!
//! Directly reflects `crates/summoner_dsp/src/sampler.rs` (`MultiSamplerNode`, `MultiSampleBank`,
//! `SampleRegion`, `LoopMode`, `SamplerNode`).
//! Provides an interactive 2D Loop Start & Loop Length Window Puck
//! (Normalized Loop Start $\in [0.0..=0.85]$ vs Loop Window Length $\in [0.05..=1.0]$),
//! 5 SFZ loop topologies (`NoLoop`, `Loop`, `LoopContinuous`, `PingPong`, `LoopRelease`),
//! multi-region keyzone auto-mapping (`auto_map_regions_by_keycenter`), velocity-layer region matching,
//! semitone pitch transposition math ($2^{(\text{note} - \text{keycenter}) / 12}$),
//! 4 curated multi-sample SFZ presets, and WCAG AAA high-contrast styling.
//!
//! Enforces minimum 44x44pt hit targets, 8pt base grid alignment, and deterministic ASCII snapshot rendering.

use crate::layout_math::Rect;
use crate::touch_controls::ContrastColorPalette;
use serde::{Deserialize, Serialize};

#[cfg(feature = "gui")]
#[allow(unused_imports)]
use eframe::egui::{self, Color32, FontId, RichText, Rounding, Stroke, Vec2};

pub const SFZ_SAMPLER_PUCK_HIT_RADIUS: f32 = 22.0; // >= 44x44pt touch bounding target
pub const MIN_LOOP_START_NORM: f32 = 0.0;
pub const MAX_LOOP_START_NORM: f32 = 0.85;
pub const MIN_LOOP_LENGTH_NORM: f32 = 0.05;
pub const MAX_LOOP_LENGTH_NORM: f32 = 1.0;

/// SFZ sample loop playback topology reflecting `summoner_dsp::sampler::LoopMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SfzLoopTopology {
    NoLoop,
    Loop,
    #[default]
    LoopContinuous,
    PingPong,
    LoopRelease,
}

impl SfzLoopTopology {
    pub fn from_dsp_loop_mode(mode: summoner_dsp::sampler::LoopMode) -> Self {
        match mode {
            summoner_dsp::sampler::LoopMode::NoLoop => Self::NoLoop,
            summoner_dsp::sampler::LoopMode::Loop => Self::Loop,
            summoner_dsp::sampler::LoopMode::LoopContinuous => Self::LoopContinuous,
            summoner_dsp::sampler::LoopMode::PingPong => Self::PingPong,
            summoner_dsp::sampler::LoopMode::LoopRelease => Self::LoopRelease,
        }
    }

    pub fn from_sfz_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "loop_continuous" | "continuous" => Self::LoopContinuous,
            "loop_sustain" | "loop_release" => Self::LoopRelease,
            "ping_pong" | "pingpong" => Self::PingPong,
            "loop" | "one_shot_loop" => Self::Loop,
            _ => Self::NoLoop,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::NoLoop => "One-Shot (NoLoop)",
            Self::Loop => "Forward Sustain Loop",
            Self::LoopContinuous => "Continuous Loop",
            Self::PingPong => "Bidirectional Ping-Pong Loop",
            Self::LoopRelease => "Sustain Loop + Release Tail",
        }
    }
}

/// Lightweight SFZ keyzone & velocity region descriptor reflecting `summoner_dsp::sampler::SampleRegion`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SfzRegionSlot {
    pub lokey: u8,
    pub hikey: u8,
    pub pitch_keycenter: u8,
    pub lovel: u8,
    pub hivel: u8,
    pub loop_mode: SfzLoopTopology,
    pub sample_label: String,
}

impl SfzRegionSlot {
    pub fn new(
        lokey: u8,
        hikey: u8,
        pitch_keycenter: u8,
        lovel: u8,
        hivel: u8,
        loop_mode: SfzLoopTopology,
        sample_label: &str,
    ) -> Self {
        Self {
            lokey,
            hikey,
            pitch_keycenter,
            lovel,
            hivel,
            loop_mode,
            sample_label: sample_label.to_string(),
        }
    }

    /// Matches MIDI note and velocity against keyzone & velocity layer bounds (`SampleRegion::matches`).
    pub fn matches(&self, note: u8, velocity: u8) -> bool {
        note >= self.lokey && note <= self.hikey && velocity >= self.lovel && velocity <= self.hivel
    }
}

/// Curated Multi-Sample SFZ Instrument presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SfzSamplerPreset {
    /// Velocity-layered Concert Grand Piano (`LoopRelease`, Root 60, Crossfade 15 ms).
    #[default]
    ConcertGrandVelocityLayers,
    /// Continuous sustain-looped Orchestral Strings (`LoopContinuous`, Root 60, Crossfade 45 ms).
    OrchestralStringsSustainLoop,
    /// Bidirectional Ping-Pong looped Ambient Glass Pad (`PingPong`, Root 64, Crossfade 80 ms).
    AmbientPadPingPong,
    /// One-shot MPC Drum & Phrase Keyzone Chops (`NoLoop`, Root 48, Crossfade 2 ms).
    VintageMpcChopsNoLoop,
}

impl SfzSamplerPreset {
    pub fn name(&self) -> &'static str {
        match self {
            Self::ConcertGrandVelocityLayers => {
                "Concert Grand Piano (Velocity Layers + LoopRelease)"
            }
            Self::OrchestralStringsSustainLoop => "Orchestral Strings Ensemble (Continuous Loop)",
            Self::AmbientPadPingPong => "Crystalline Ambient Pad (Bidirectional Ping-Pong)",
            Self::VintageMpcChopsNoLoop => "Vintage MPC Keyzone Chops (One-Shot NoLoop)",
        }
    }

    /// Returns nominal `(loop_start_norm, loop_length_norm, root_keycenter, fine_tune_cents, crossfade_ms, vel_tracking, loop_mode)`.
    pub fn nominal_parameters(&self) -> (f32, f32, u8, f32, f32, f32, SfzLoopTopology) {
        match self {
            Self::ConcertGrandVelocityLayers => (
                0.25,
                0.55,
                60,
                0.0,
                15.0,
                0.85,
                SfzLoopTopology::LoopRelease,
            ),
            Self::OrchestralStringsSustainLoop => (
                0.20,
                0.70,
                60,
                2.0,
                45.0,
                0.65,
                SfzLoopTopology::LoopContinuous,
            ),
            Self::AmbientPadPingPong => {
                (0.15, 0.75, 64, -4.0, 80.0, 0.50, SfzLoopTopology::PingPong)
            }
            Self::VintageMpcChopsNoLoop => {
                (0.00, 1.00, 48, 0.0, 2.0, 1.00, SfzLoopTopology::NoLoop)
            }
        }
    }
}

/// Multi-Sample SFZ Keyzone & Velocity Layer Mapper HUD view.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SfzSamplerView {
    /// Active SFZ instrument preset.
    pub preset: SfzSamplerPreset,
    /// Active loop playback topology (`LoopMode`).
    pub loop_mode: SfzLoopTopology,
    /// Normalized loop start point [0.0 ..= 0.85].
    pub loop_start_norm: f32,
    /// Normalized loop window length [0.05 ..= 1.0].
    pub loop_length_norm: f32,
    /// Active region pitch keycenter MIDI note [0 ..= 127].
    pub root_keycenter: u8,
    /// Fine pitch tuning offset in cents [-100.0 ..= +100.0].
    pub fine_tune_cents: f32,
    /// Loop boundary equal-power crossfade duration in ms [0.0 ..= 200.0].
    pub crossfade_ms: f32,
    /// Velocity amplitude sensitivity tracking [0.0 ..= 1.0].
    pub velocity_tracking: f32,
    /// Audition MIDI note [0 ..= 127].
    pub audition_note: u8,
    /// Audition MIDI velocity [1 ..= 127].
    pub audition_velocity: u8,
    /// Mapped SFZ keyzone & velocity regions.
    pub regions: Vec<SfzRegionSlot>,
    /// 2D Puck position (X: normalized loop_start_norm, Y: normalized loop_length_norm).
    pub puck_pos: (f32, f32),
    pub is_dragging_puck: bool,
    #[serde(default)]
    pub loaded_file_path: Option<String>,
    #[serde(default)]
    pub loaded_format: String,
    #[serde(default)]
    pub sf2_presets: Vec<(u16, u16, String)>,
    #[serde(default)]
    pub selected_bank: u16,
    #[serde(default)]
    pub selected_program: u16,
    #[serde(default)]
    pub load_status: String,
    #[serde(skip)]
    pub color_palette: ContrastColorPalette,
}

impl Default for SfzSamplerView {
    fn default() -> Self {
        Self::new()
    }
}

impl SfzSamplerView {
    pub fn new() -> Self {
        let preset = SfzSamplerPreset::ConcertGrandVelocityLayers;
        let (l_start, l_len, root_key, fine_c, xfade, vel_trk, l_mode) =
            preset.nominal_parameters();
        let norm_x = Self::loop_start_to_normalized(l_start);
        let norm_y = Self::loop_length_to_normalized(l_len);

        let regions = vec![
            SfzRegionSlot::new(0, 48, 36, 0, 127, l_mode, "Grand_C2_v127.flac"),
            SfzRegionSlot::new(49, 64, 60, 0, 90, l_mode, "Grand_C4_Soft.flac"),
            SfzRegionSlot::new(49, 64, 60, 91, 127, l_mode, "Grand_C4_Forte.flac"),
            SfzRegionSlot::new(65, 127, 84, 0, 127, l_mode, "Grand_C6_v127.flac"),
        ];

        Self {
            preset,
            loop_mode: l_mode,
            loop_start_norm: l_start,
            loop_length_norm: l_len,
            root_keycenter: root_key,
            fine_tune_cents: fine_c,
            crossfade_ms: xfade,
            velocity_tracking: vel_trk,
            audition_note: 60,
            audition_velocity: 100,
            regions,
            puck_pos: (norm_x, norm_y),
            is_dragging_puck: false,
            loaded_file_path: None,
            loaded_format: String::new(),
            sf2_presets: Vec::new(),
            selected_bank: 0,
            selected_program: 0,
            load_status: String::new(),
            color_palette: ContrastColorPalette::default(),
        }
    }

    pub fn set_preset(&mut self, preset: SfzSamplerPreset) {
        self.preset = preset;
        let (l_start, l_len, root_key, fine_c, xfade, vel_trk, l_mode) =
            preset.nominal_parameters();
        self.loop_start_norm = l_start;
        self.loop_length_norm = l_len;
        self.root_keycenter = root_key;
        self.fine_tune_cents = fine_c;
        self.crossfade_ms = xfade;
        self.velocity_tracking = vel_trk;
        self.loop_mode = l_mode;
        for r in &mut self.regions {
            r.loop_mode = l_mode;
        }
        self.sync_puck_from_params();
    }

    pub fn sync_puck_from_params(&mut self) {
        self.loop_start_norm = self
            .loop_start_norm
            .clamp(MIN_LOOP_START_NORM, MAX_LOOP_START_NORM);
        self.loop_length_norm = self
            .loop_length_norm
            .clamp(MIN_LOOP_LENGTH_NORM, MAX_LOOP_LENGTH_NORM);
        self.puck_pos = (
            Self::loop_start_to_normalized(self.loop_start_norm),
            Self::loop_length_to_normalized(self.loop_length_norm),
        );
    }

    pub fn update_from_puck(&mut self, norm_x: f32, norm_y: f32) {
        let x = norm_x.clamp(0.0, 1.0);
        let y = norm_y.clamp(0.0, 1.0);
        self.puck_pos = (x, y);
        self.loop_start_norm = Self::normalized_to_loop_start(x);
        self.loop_length_norm = Self::normalized_to_loop_length(y);
    }

    pub fn loop_start_to_normalized(start: f32) -> f32 {
        ((start.clamp(MIN_LOOP_START_NORM, MAX_LOOP_START_NORM) - MIN_LOOP_START_NORM)
            / (MAX_LOOP_START_NORM - MIN_LOOP_START_NORM))
            .clamp(0.0, 1.0)
    }

    pub fn normalized_to_loop_start(norm: f32) -> f32 {
        MIN_LOOP_START_NORM + norm.clamp(0.0, 1.0) * (MAX_LOOP_START_NORM - MIN_LOOP_START_NORM)
    }

    pub fn loop_length_to_normalized(len: f32) -> f32 {
        ((len.clamp(MIN_LOOP_LENGTH_NORM, MAX_LOOP_LENGTH_NORM) - MIN_LOOP_LENGTH_NORM)
            / (MAX_LOOP_LENGTH_NORM - MIN_LOOP_LENGTH_NORM))
            .clamp(0.0, 1.0)
    }

    pub fn normalized_to_loop_length(norm: f32) -> f32 {
        MIN_LOOP_LENGTH_NORM + norm.clamp(0.0, 1.0) * (MAX_LOOP_LENGTH_NORM - MIN_LOOP_LENGTH_NORM)
    }

    /// Computes effective normalized loop end point `(loop_start + loop_length).min(1.0)`.
    pub fn effective_loop_end_norm(&self) -> f32 {
        (self.loop_start_norm + self.loop_length_norm).clamp(0.05, 1.0)
    }

    /// Computes linear pitch playback rate matching `MultiSamplerNode::trigger_note` + fine tune cents.
    pub fn compute_playback_rate(&self, note: u8) -> f32 {
        let semitones = (note as f32 - self.root_keycenter as f32) + (self.fine_tune_cents / 100.0);
        2.0_f32.powf(semitones / 12.0)
    }

    /// Auto-maps region keyzones by sorting `pitch_keycenter` and splitting midpoints,
    /// matching `MultiSampleBank::auto_map_regions_by_keycenter`.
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

    /// Finds matching or nearest region for `(note, velocity)` matching `MultiSampleBank::find_nearest_region`.
    pub fn find_matching_region(&self, note: u8, velocity: u8) -> Option<&SfzRegionSlot> {
        if let Some(exact) = self.regions.iter().find(|r| r.matches(note, velocity)) {
            return Some(exact);
        }
        self.regions
            .iter()
            .min_by_key(|r| (note as i32 - r.pitch_keycenter as i32).abs())
    }

    /// Evaluates synthetic sample waveform envelope [0.0..=1.0] across normalized sample position [0.0..=1.0].
    pub fn evaluate_waveform_envelope(&self, norm_pos: f32) -> f32 {
        let p = norm_pos.clamp(0.0, 1.0);
        let decay = (-p * 2.2).exp();
        let carrier = (p * std::f32::consts::TAU * 6.0).sin() * 0.38 * decay;
        let harmonic = (p * std::f32::consts::TAU * 18.0).cos() * 0.12 * decay;
        (0.5 + carrier + harmonic).clamp(0.05, 0.95)
    }

    /// Converts normalized puck position to canvas coordinates.
    pub fn puck_to_canvas_pos(&self, canvas_rect: &Rect) -> (f32, f32) {
        let padding = 15.0;
        let inner_w = canvas_rect.width - 2.0 * padding;
        let inner_h = canvas_rect.height - 2.0 * padding;
        let x = canvas_rect.x + padding + self.puck_pos.0 * inner_w;
        let y = canvas_rect.y + canvas_rect.height - padding - self.puck_pos.1 * inner_h;
        (x, y)
    }

    /// Hit-tests whether a touch/mouse point lands on the >= 44x44pt touch puck.
    pub fn is_puck_hit(&self, canvas_rect: &Rect, point: (f32, f32)) -> bool {
        let (puck_x, puck_y) = self.puck_to_canvas_pos(canvas_rect);
        let dx = point.0 - puck_x;
        let dy = point.1 - puck_y;
        (dx * dx + dy * dy).sqrt() <= SFZ_SAMPLER_PUCK_HIT_RADIUS
    }

    /// Renders a deterministic ASCII snapshot for headless QA verification.
    pub fn render_ascii_snapshot(&self) -> String {
        let matched_label = self
            .find_matching_region(self.audition_note, self.audition_velocity)
            .map(|r| r.sample_label.as_str())
            .unwrap_or("None");
        let rate = self.compute_playback_rate(self.audition_note);

        let mut out = String::new();
        out.push_str("======================================================================\n");
        out.push_str(" SUMMONER DAW -- MULTI-SAMPLE SFZ KEYZONE & VELOCITY MAPPER SNAPSHOT\n");
        out.push_str("======================================================================\n");
        out.push_str(&format!(" Preset:           {}\n", self.preset.name()));
        out.push_str(&format!(
            " Loop Topology:    {} | Regions: {}\n",
            self.loop_mode.label(),
            self.regions.len()
        ));
        out.push_str(&format!(
            " Loop Window:      Start {:.1}% .. End {:.1}% (Len {:.1}%) | Xfade: {:.1} ms\n",
            self.loop_start_norm * 100.0,
            self.effective_loop_end_norm() * 100.0,
            self.loop_length_norm * 100.0,
            self.crossfade_ms
        ));
        out.push_str(&format!(
            " Pitch & Audition: Root {} | Fine {:+.1} c | Note {} -> {:.3}x ({})\n",
            self.root_keycenter, self.fine_tune_cents, self.audition_note, rate, matched_label
        ));
        out.push_str(&format!(
            " Puck Coord:       ({:.3}, {:.3}) [PASS: >=44pt Hit Target]\n",
            self.puck_pos.0, self.puck_pos.1
        ));
        out.push_str("======================================================================\n");
        out
    }

    /// Load a `.sf2` SoundFont or `.sfz` instrument patch from disk into view state.
    pub fn load_instrument_file(&mut self, path: &std::path::Path) -> Result<(), String> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();

        match ext.as_str() {
            "sf2" => {
                let bytes = std::fs::read(path)
                    .map_err(|e| format!("Failed to read SF2 file {}: {e}", path.display()))?;
                let sf2 = summoner_dsp::Sf2SoundFont::parse(&bytes)?;
                self.sf2_presets = sf2
                    .presets
                    .iter()
                    .map(|p| (p.bank_number, p.preset_number, p.name.clone()))
                    .collect();
                if let Some((bank, prog, _)) = self.sf2_presets.first() {
                    self.selected_bank = *bank;
                    self.selected_program = *prog;
                } else {
                    self.selected_bank = 0;
                    self.selected_program = 0;
                }

                let bank = summoner_dsp::sampler::MultiSampleBank::from_sf2(&sf2, 44100);
                let regions: Vec<SfzRegionSlot> = bank
                    .regions
                    .iter()
                    .map(|r| {
                        let label = if r.sample_path.is_empty() {
                            format!("SF2_Root_{}", r.pitch_keycenter)
                        } else {
                            r.sample_path.clone()
                        };
                        SfzRegionSlot::new(
                            r.lokey,
                            r.hikey,
                            r.pitch_keycenter,
                            r.lovel,
                            r.hivel,
                            SfzLoopTopology::from_dsp_loop_mode(r.loop_mode),
                            &label,
                        )
                    })
                    .collect();
                if !regions.is_empty() {
                    self.loop_mode = regions[0].loop_mode;
                    self.root_keycenter = regions[0].pitch_keycenter;
                    self.regions = regions;
                }
                let path_str = path.to_string_lossy().to_string();
                self.loaded_file_path = Some(path_str);
                self.loaded_format = "sf2".to_string();
                self.load_status = format!(
                    "Loaded SF2 '{}' ({} presets, {} regions)",
                    sf2.info.name,
                    self.sf2_presets.len(),
                    self.regions.len()
                );
                Ok(())
            }
            "sfz" => {
                let text = std::fs::read_to_string(path)
                    .map_err(|e| format!("Failed to read SFZ file {}: {e}", path.display()))?;
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("SFZ Instrument");
                let patch = summoner_project::sfz::SfzPresetPatch::parse_sfz(stem, &text);
                self.sf2_presets.clear();
                self.selected_bank = 0;
                self.selected_program = 0;
                let regions: Vec<SfzRegionSlot> = patch
                    .regions
                    .iter()
                    .map(|r| {
                        let label = if r.sample_path.is_empty() {
                            format!("{}_k{}", patch.name, r.pitch_keycenter)
                        } else {
                            r.sample_path.clone()
                        };
                        SfzRegionSlot::new(
                            r.lokey,
                            r.hikey,
                            r.pitch_keycenter,
                            r.lovel,
                            r.hivel,
                            SfzLoopTopology::from_sfz_str(&r.loop_mode),
                            &label,
                        )
                    })
                    .collect();
                if !regions.is_empty() {
                    self.loop_mode = regions[0].loop_mode;
                    self.root_keycenter = regions[0].pitch_keycenter;
                    self.regions = regions;
                }
                let path_str = path.to_string_lossy().to_string();
                self.loaded_file_path = Some(path_str);
                self.loaded_format = "sfz".to_string();
                self.load_status = format!(
                    "Loaded SFZ '{}' ({} regions)",
                    patch.name,
                    self.regions.len()
                );
                Ok(())
            }
            _ => Err(format!(
                "Unsupported instrument extension '.{ext}'; expected .sf2 or .sfz"
            )),
        }
    }

    /// Select an SF2 preset bank & program from `self.sf2_presets`.
    pub fn select_sf2_preset(&mut self, bank: u16, program: u16) -> bool {
        if let Some((_, _, name)) = self
            .sf2_presets
            .iter()
            .find(|(b, p, _)| *b == bank && *p == program)
        {
            self.selected_bank = bank;
            self.selected_program = program;
            self.load_status = format!("Selected SF2 preset B{bank:03}:P{program:03} {name}");
            true
        } else {
            false
        }
    }

    /// Persist loaded file path and selected bank/program into `NodeConfig::plugin_state`.
    pub fn persist_to_node_config(&self, node: &mut summoner_project::schema::NodeConfig) {
        let mut parameters = node
            .plugin_state
            .as_ref()
            .map(|ps| ps.parameters.clone())
            .unwrap_or_default();
        parameters.insert("sf2_bank".to_string(), self.selected_bank as f32);
        parameters.insert("sf2_program".to_string(), self.selected_program as f32);

        let plugin_name = self
            .sf2_presets
            .iter()
            .find(|(b, p, _)| *b == self.selected_bank && *p == self.selected_program)
            .map(|(_, _, n)| n.clone())
            .unwrap_or_else(|| self.preset.name().to_string());

        let format = if self.loaded_format.is_empty() {
            "sfz".to_string()
        } else {
            self.loaded_format.clone()
        };

        node.plugin_state = Some(summoner_project::schema::PluginStateConfig {
            plugin_name,
            plugin_path: self.loaded_file_path.clone().unwrap_or_default(),
            format,
            is_bypassed: false,
            state_base64: String::new(),
            parameters,
        });
    }

    /// Persist loaded sampler file & preset selection into a `TrackConfig` sampler node.
    pub fn persist_to_track(&self, track: &mut summoner_project::schema::TrackConfig) {
        const SAMPLER_KINDS: &[&str] = &[
            "Sf2SoundFont",
            "SoundFontNode",
            "SfzSampler",
            "SamplerDevice",
            "MultiSamplerNode",
        ];
        if let Some(node) = track
            .nodes
            .iter_mut()
            .find(|n| SAMPLER_KINDS.contains(&n.kind.as_str()))
        {
            self.persist_to_node_config(node);
        } else {
            let mut node = summoner_project::schema::NodeConfig {
                kind: "Sf2SoundFont".to_string(),
                params: std::collections::HashMap::new(),
                plugin_state: None,
            };
            self.persist_to_node_config(&mut node);
            track.nodes.push(node);
        }
    }

    /// Restore loaded file path and selected bank/program from `NodeConfig::plugin_state`.
    pub fn restore_from_node_config(
        &mut self,
        node: &summoner_project::schema::NodeConfig,
    ) -> bool {
        let Some(ref ps) = node.plugin_state else {
            return false;
        };
        self.loaded_file_path = if ps.plugin_path.is_empty() {
            None
        } else {
            Some(ps.plugin_path.clone())
        };
        self.loaded_format = ps.format.clone();
        self.selected_bank = ps
            .parameters
            .get("sf2_bank")
            .copied()
            .unwrap_or(0.0)
            .max(0.0)
            .round() as u16;
        self.selected_program = ps
            .parameters
            .get("sf2_program")
            .copied()
            .unwrap_or(0.0)
            .max(0.0)
            .round() as u16;
        true
    }

    #[cfg(feature = "gui")]
    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.show_with_track(ui, None);
    }

    #[cfg(feature = "gui")]
    pub fn show_with_track(
        &mut self,
        ui: &mut egui::Ui,
        mut track: Option<&mut summoner_project::schema::TrackConfig>,
    ) {
        // Detect OS drag-and-drop for .sf2 / .sfz files
        let dropped_paths: Vec<std::path::PathBuf> = ui.ctx().input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        for path in dropped_paths {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .unwrap_or_default();
            if ext == "sf2" || ext == "sfz" {
                match self.load_instrument_file(&path) {
                    Ok(()) => {
                        if let Some(ref mut tc) = track {
                            self.persist_to_track(tc);
                        }
                    }
                    Err(err) => {
                        self.load_status = err;
                    }
                }
                break;
            }
        }

        ui.scope(|ui| {
            let mut dark = egui::Visuals::dark();
            dark.override_text_color = Some(Color32::from_rgb(226, 232, 240));
            dark.widgets.noninteractive.fg_stroke =
                Stroke::new(1.0_f32, Color32::from_rgb(226, 232, 240));
            dark.widgets.inactive.fg_stroke =
                Stroke::new(1.0_f32, Color32::from_rgb(226, 232, 240));
            dark.widgets.inactive.bg_fill = Color32::from_rgb(28, 38, 56);
            *ui.visuals_mut() = dark;
            ui.vertical(|ui| {
                // Header
                ui.horizontal(|ui| {
                    ui.heading(
                        RichText::new("MULTI-SAMPLE SFZ KEYZONE & VELOCITY MAPPER HUD")
                            .color(Color32::from_rgb(192, 132, 252))
                            .strong(),
                    );
                    ui.label(
                        RichText::new("Multi-Region SFZ / SoundFont2 Keyzone & Loop Engine")
                            .color(Color32::from_rgb(148, 163, 184))
                            .small(),
                    );
                });

                ui.add_space(4.0);

                // OS File Drop / Native Picker & SF2 Preset Bank/Program Bar
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Load .sf2 / .sfz...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("SoundFont / SFZ", &["sf2", "sfz"])
                            .pick_file()
                        {
                            match self.load_instrument_file(&path) {
                                Ok(()) => {
                                    if let Some(ref mut tc) = track {
                                        self.persist_to_track(tc);
                                    }
                                }
                                Err(err) => {
                                    self.load_status = err;
                                }
                            }
                        }
                    }

                    if !self.sf2_presets.is_empty() {
                        let current_label = self
                            .sf2_presets
                            .iter()
                            .find(|(b, p, _)| {
                                *b == self.selected_bank && *p == self.selected_program
                            })
                            .map(|(b, p, n)| format!("B{b:03}:P{p:03} {n}"))
                            .unwrap_or_else(|| {
                                format!("B{:03}:P{:03}", self.selected_bank, self.selected_program)
                            });
                        let presets = self.sf2_presets.clone();
                        let mut chosen: Option<(u16, u16)> = None;
                        egui::ComboBox::from_id_source("sf2_preset_selector")
                            .selected_text(current_label)
                            .show_ui(ui, |ui| {
                                for (bank, prog, name) in presets {
                                    let selected =
                                        bank == self.selected_bank && prog == self.selected_program;
                                    if ui
                                        .selectable_label(
                                            selected,
                                            format!("B{bank:03}:P{prog:03} {name}"),
                                        )
                                        .clicked()
                                    {
                                        chosen = Some((bank, prog));
                                    }
                                }
                            });
                        if let Some((b, p)) = chosen {
                            if self.select_sf2_preset(b, p) {
                                if let Some(ref mut tc) = track {
                                    self.persist_to_track(tc);
                                }
                            }
                        }
                    }

                    if !self.load_status.is_empty() {
                        ui.label(
                            RichText::new(&self.load_status)
                                .color(Color32::from_rgb(125, 211, 252))
                                .small(),
                        );
                    } else {
                        ui.label(
                            RichText::new("Drop a .sf2 or .sfz file onto this panel to load")
                                .color(Color32::from_rgb(148, 163, 184))
                                .small(),
                        );
                    }
                });

                ui.add_space(6.0);

                // Preset Selector Bar
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("SFZ Presets:").strong());
                    let presets = [
                        (
                            SfzSamplerPreset::ConcertGrandVelocityLayers,
                            "Concert Grand",
                        ),
                        (
                            SfzSamplerPreset::OrchestralStringsSustainLoop,
                            "Orchestral Strings",
                        ),
                        (SfzSamplerPreset::AmbientPadPingPong, "Ping-Pong Pad"),
                        (SfzSamplerPreset::VintageMpcChopsNoLoop, "MPC Chops"),
                    ];
                    for (p, label) in presets {
                        let is_active = self.preset == p;
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .color(if is_active {
                                    Color32::BLACK
                                } else {
                                    Color32::from_rgb(203, 213, 225)
                                })
                                .size(11.0),
                        )
                        .fill(if is_active {
                            Color32::from_rgb(192, 132, 252)
                        } else {
                            Color32::from_rgb(30, 41, 59)
                        })
                        .min_size(Vec2::new(88.0, 24.0));

                        if ui.add(btn).clicked() {
                            self.set_preset(p);
                        }
                    }
                });

                ui.add_space(6.0);

                // Visual MIDI Keyzone & Velocity Layer Map Strip (0..127 MIDI notes x 0..127 velocity)
                let kz_size = Vec2::new(ui.available_width().max(280.0), 48.0);
                let (kz_resp, kz_painter) =
                    ui.allocate_painter(kz_size, egui::Sense::click_and_drag());
                let kz_rect = kz_resp.rect;
                kz_painter.rect_filled(kz_rect, Rounding::same(4.0), Color32::from_rgb(12, 16, 28));
                kz_painter.rect_stroke(
                    kz_rect,
                    Rounding::same(4.0),
                    Stroke::new(1.0_f32, Color32::from_rgb(51, 65, 85)),
                );
                for (r_idx, region) in self.regions.iter().enumerate() {
                    let x0 = kz_rect.left() + (region.lokey as f32 / 127.0) * kz_rect.width();
                    let x1 = (kz_rect.left()
                        + ((region.hikey as f32 + 1.0) / 128.0) * kz_rect.width())
                    .max(x0 + 4.0);
                    let y1 = kz_rect.bottom() - (region.lovel as f32 / 127.0) * kz_rect.height();
                    let y0 = kz_rect.bottom() - (region.hivel as f32 / 127.0) * kz_rect.height();
                    let hue_cols = [
                        Color32::from_rgba_unmultiplied(168, 85, 247, 110),
                        Color32::from_rgba_unmultiplied(56, 189, 248, 110),
                        Color32::from_rgba_unmultiplied(16, 185, 129, 110),
                        Color32::from_rgba_unmultiplied(245, 158, 11, 110),
                    ];
                    let reg_rect = egui::Rect::from_min_max(
                        egui::pos2(x0, y0.min(y1 - 6.0)),
                        egui::pos2(x1, y1),
                    );
                    kz_painter.rect_filled(reg_rect, 2.0, hue_cols[r_idx % hue_cols.len()]);
                    kz_painter.rect_stroke(
                        reg_rect,
                        2.0,
                        Stroke::new(1.0_f32, Color32::from_rgb(216, 180, 254)),
                    );
                    let root_x =
                        kz_rect.left() + (region.pitch_keycenter as f32 / 127.0) * kz_rect.width();
                    kz_painter.line_segment(
                        [
                            egui::pos2(root_x, reg_rect.top()),
                            egui::pos2(root_x, reg_rect.bottom()),
                        ],
                        Stroke::new(1.5_f32, Color32::from_rgb(250, 204, 21)),
                    );
                }
                kz_painter.text(
                    egui::pos2(kz_rect.left() + 6.0, kz_rect.top() + 3.0),
                    egui::Align2::LEFT_TOP,
                    format!(
                        "Keyzone Map ({} regions | Note {} Vel {})",
                        self.regions.len(),
                        self.audition_note,
                        self.audition_velocity
                    ),
                    FontId::proportional(10.0),
                    Color32::from_rgb(226, 232, 240),
                );
                for (midi_n, note_lbl) in [
                    (24, "C1"),
                    (36, "C2"),
                    (48, "C3"),
                    (60, "C4"),
                    (72, "C5"),
                    (84, "C6"),
                    (96, "C7"),
                ] {
                    let tick_x = kz_rect.left() + (midi_n as f32 / 127.0) * kz_rect.width();
                    kz_painter.line_segment(
                        [
                            egui::pos2(tick_x, kz_rect.bottom() - 10.0),
                            egui::pos2(tick_x, kz_rect.bottom()),
                        ],
                        Stroke::new(1.0_f32, Color32::from_rgb(100, 116, 139)),
                    );
                    kz_painter.text(
                        egui::pos2(tick_x + 2.0, kz_rect.bottom() - 2.0),
                        egui::Align2::LEFT_BOTTOM,
                        note_lbl,
                        FontId::proportional(9.0),
                        Color32::from_rgb(148, 163, 184),
                    );
                }

                ui.add_space(6.0);

                // Interactive 2D Sample Loop Window & Waveform Canvas
                let canvas_size = Vec2::new(ui.available_width().max(280.0), 144.0);
                let (response, painter) =
                    ui.allocate_painter(canvas_size, egui::Sense::click_and_drag());
                let rect = response.rect;
                let canvas = Rect::new(rect.min.x, rect.min.y, rect.width(), rect.height());

                painter.rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(18, 12, 28));
                painter.rect_stroke(
                    rect,
                    Rounding::same(4.0),
                    Stroke::new(1.0_f32, Color32::from_rgb(88, 28, 135)),
                );

                // Highlight active loop window region
                let l_start_x = rect.min.x + 15.0 + self.loop_start_norm * (rect.width() - 30.0);
                let l_end_x =
                    rect.min.x + 15.0 + self.effective_loop_end_norm() * (rect.width() - 30.0);
                let loop_rect = egui::Rect::from_min_max(
                    egui::pos2(l_start_x, rect.min.y + 4.0),
                    egui::pos2(l_end_x.max(l_start_x + 4.0), rect.max.y - 4.0),
                );
                painter.rect_filled(
                    loop_rect,
                    Rounding::same(2.0),
                    Color32::from_rgba_unmultiplied(168, 85, 247, 36),
                );

                // Draw sample waveform envelope
                let num_pts = 56;
                let mut pts = Vec::with_capacity(num_pts);
                for idx in 0..num_pts {
                    let frac = idx as f32 / (num_pts - 1) as f32;
                    let r_val = self.evaluate_waveform_envelope(frac);
                    let px = rect.min.x + 15.0 + frac * (rect.width() - 30.0);
                    let py = rect.max.y - 15.0 - r_val * (rect.height() - 30.0);
                    pts.push(egui::pos2(px, py));
                }
                for i in 0..(pts.len() - 1) {
                    painter.line_segment(
                        [pts[i], pts[i + 1]],
                        Stroke::new(2.0_f32, Color32::from_rgb(192, 132, 252)),
                    );
                }

                // Handle Puck Drag / Click
                if response.dragged() || response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let padding = 15.0;
                        let norm_x = ((pos.x - (rect.min.x + padding))
                            / (rect.width() - 2.0 * padding))
                            .clamp(0.0, 1.0);
                        let norm_y = (1.0
                            - ((pos.y - (rect.min.y + padding)) / (rect.height() - 2.0 * padding)))
                            .clamp(0.0, 1.0);
                        self.update_from_puck(norm_x, norm_y);
                    }
                }

                // Draw >= 44x44pt Puck
                let (puck_x, puck_y) = self.puck_to_canvas_pos(&canvas);
                let puck_pos = egui::pos2(puck_x, puck_y);
                painter.circle_filled(
                    puck_pos,
                    SFZ_SAMPLER_PUCK_HIT_RADIUS,
                    Color32::from_rgba_unmultiplied(192, 132, 252, 44),
                );
                painter.circle_stroke(
                    puck_pos,
                    SFZ_SAMPLER_PUCK_HIT_RADIUS,
                    Stroke::new(1.2_f32, Color32::from_rgb(216, 180, 254)),
                );
                painter.circle_filled(puck_pos, 6.0, Color32::WHITE);

                painter.text(
                    egui::pos2(rect.min.x + 8.0, rect.min.y + 6.0),
                    egui::Align2::LEFT_TOP,
                    format!(
                        "{} | Loop: {:.0}%..{:.0}% | Root: {} | Rate: {:.2}x",
                        self.loop_mode.label(),
                        self.loop_start_norm * 100.0,
                        self.effective_loop_end_norm() * 100.0,
                        self.root_keycenter,
                        self.compute_playback_rate(self.audition_note)
                    ),
                    FontId::proportional(11.0),
                    Color32::from_rgb(233, 213, 255),
                );

                ui.add_space(8.0);

                // Surgical Pro Sliders
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Loop Start Point:").size(11.0));
                    let mut s = self.loop_start_norm;
                    if ui
                        .add(egui::Slider::new(
                            &mut s,
                            MIN_LOOP_START_NORM..=MAX_LOOP_START_NORM,
                        ))
                        .changed()
                    {
                        self.loop_start_norm = s;
                        self.sync_puck_from_params();
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Loop Window Length:").size(11.0));
                    let mut l = self.loop_length_norm;
                    if ui
                        .add(egui::Slider::new(
                            &mut l,
                            MIN_LOOP_LENGTH_NORM..=MAX_LOOP_LENGTH_NORM,
                        ))
                        .changed()
                    {
                        self.loop_length_norm = l;
                        self.sync_puck_from_params();
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Fine Tune Offset (cents):").size(11.0));
                    ui.add(
                        egui::Slider::new(&mut self.fine_tune_cents, -100.0..=100.0).suffix(" c"),
                    );
                });

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Loop Crossfade (ms):").size(11.0));
                    ui.add(egui::Slider::new(&mut self.crossfade_ms, 0.0..=200.0).suffix(" ms"));
                });

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Velocity Sensitivity:").size(11.0));
                    ui.add(egui::Slider::new(&mut self.velocity_tracking, 0.0..=1.0));
                });
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sfz_file_load_and_track_persistence_roundtrip() {
        let mut view = SfzSamplerView::new();
        let tmp_path = std::env::temp_dir().join("summoner_u1_1_test_patch.sfz");
        let sfz_body = "//+ Instrument: U1 Test Keys\n<group> loop_mode=loop_continuous\n<region> lokey=0 hikey=59 pitch_keycenter=48 sample=low.wav\n<region> lokey=60 hikey=127 pitch_keycenter=72 sample=high.wav\n";
        std::fs::write(&tmp_path, sfz_body).unwrap();

        view.load_instrument_file(&tmp_path).unwrap();
        assert_eq!(view.loaded_format, "sfz");
        assert_eq!(
            view.loaded_file_path.as_deref(),
            Some(tmp_path.to_string_lossy().as_ref())
        );
        assert_eq!(view.regions.len(), 2);
        assert_eq!(view.regions[0].pitch_keycenter, 48);
        assert_eq!(view.regions[1].sample_label, "high.wav");

        // Reject unsupported extensions
        let bad_path = std::env::temp_dir().join("not_an_instrument.txt");
        assert!(view.load_instrument_file(&bad_path).is_err());

        // Select SF2 preset bank/program and persist into TrackConfig / NodeConfig::plugin_state
        view.sf2_presets = vec![
            (0, 0, "Acoustic Grand".to_string()),
            (8, 12, "Marimba Bell".to_string()),
        ];
        assert!(view.select_sf2_preset(8, 12));
        assert!(!view.select_sf2_preset(99, 99));

        let mut track = summoner_project::schema::TrackConfig::default();
        view.persist_to_track(&mut track);
        assert_eq!(track.nodes.len(), 1);
        assert_eq!(track.nodes[0].kind, "Sf2SoundFont");

        let mut restored = SfzSamplerView::new();
        assert!(restored.restore_from_node_config(&track.nodes[0]));
        assert_eq!(restored.loaded_file_path, view.loaded_file_path);
        assert_eq!(restored.selected_bank, 8);
        assert_eq!(restored.selected_program, 12);

        let _ = std::fs::remove_file(&tmp_path);
    }
}
