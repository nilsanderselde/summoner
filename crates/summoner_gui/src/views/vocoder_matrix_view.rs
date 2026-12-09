// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// Interactive 64-Band Vocoder Modulator & Carrier Harmonic Matrix View (Step 1401).

use crate::layout_math::Rect;
use crate::touch_controls::{ContrastColorPalette, MIN_HIT_TARGET_PT};

#[cfg(feature = "gui")]
use eframe::egui::{self, Color32, Stroke, Vec2};

pub const VOCODER_NUM_BANDS: usize = 64;
pub const VOCODER_BAND_HANDLE_HIT_RADIUS: f32 = 22.0; // 44x44pt touch bounding box
pub const VOCODER_MIN_FREQ_HZ: f32 = 50.0;
pub const VOCODER_MAX_FREQ_HZ: f32 = 12000.0;

/// Carrier routing mode for the 16-band vocoder engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VocoderCarrierRoute {
    #[default]
    InternalSawChord,
    ExternalSidechain,
    HybridMix,
}

impl VocoderCarrierRoute {
    pub fn label(&self) -> &'static str {
        match self {
            Self::InternalSawChord => "Internal Saw/Chord",
            Self::ExternalSidechain => "External Sidechain (Ch 2)",
            Self::HybridMix => "Hybrid (Internal + Ext)",
        }
    }
}

/// Solo / Mute state for an individual vocoder filter band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VocoderBandState {
    Active,
    Solo,
    Mute,
    Bypass,
}

/// Single band in the 64-band vocoder filter bank.
#[derive(Debug, Clone, PartialEq)]
pub struct VocoderBand {
    pub index: usize,
    pub center_freq_hz: f32,
    pub bandwidth_hz: f32,
    pub modulator_level: f32, // 0.0 ..= 1.0
    pub carrier_level: f32,   // 0.0 ..= 1.0
    pub gain_db: f32,         // -24.0 ..= +12.0 dB
    pub pan: f32,             // -1.0 ..= +1.0
    pub state: VocoderBandState,
}

impl VocoderBand {
    pub fn new(index: usize, center_freq_hz: f32, bandwidth_hz: f32) -> Self {
        Self {
            index,
            center_freq_hz,
            bandwidth_hz,
            modulator_level: 0.0,
            carrier_level: 0.0,
            gain_db: 0.0,
            pan: 0.0,
            state: VocoderBandState::Active,
        }
    }
}

/// Interactive 64-Band Vocoder Matrix View (Step 1401).
#[derive(Debug, Clone)]
pub struct VocoderMatrixView {
    pub bands: Vec<VocoderBand>,
    pub formant_tilt_db_oct: f32,     // -6.0 ..= +6.0 dB/oct
    pub formant_shift_semitones: f32, // -12.0 ..= +12.0 st
    pub freeze_buffer_enabled: bool,
    pub frozen_modulator_spectrum: Vec<f32>,
    pub active_band_idx: usize,
    pub dragging_band_idx: Option<usize>,
    pub modulator_gain_db: f32,         // -24.0 ..= +12.0 dB
    pub carrier_gain_db: f32,           // -24.0 ..= +12.0 dB
    pub output_gain_db: f32,            // -24.0 ..= +12.0 dB
    pub dry_wet_pct: f32,               // 0.0 ..= 100.0%
    pub envelope_attack_ms: f32,        // 0.5 ..= 50.0 ms
    pub envelope_release_ms: f32,       // 5.0 ..= 500.0 ms
    pub high_pass_unvoiced_thresh: f32, // 0.0 ..= 1.0 (sibilance noise generator)
    pub carrier_route: VocoderCarrierRoute,
    pub live_16_band_envelopes: [f32; 16],
    pub color_palette: ContrastColorPalette,
}

impl Default for VocoderMatrixView {
    fn default() -> Self {
        Self::new()
    }
}

impl VocoderMatrixView {
    pub fn new() -> Self {
        let mut bands = Vec::with_capacity(VOCODER_NUM_BANDS);
        let log_min = VOCODER_MIN_FREQ_HZ.log10();
        let log_max = VOCODER_MAX_FREQ_HZ.log10();

        for i in 0..VOCODER_NUM_BANDS {
            let norm = i as f32 / (VOCODER_NUM_BANDS - 1) as f32;
            let log_freq = log_min + norm * (log_max - log_min);
            let center_freq = 10.0_f32.powf(log_freq);
            let next_log_freq =
                log_min + ((i + 1) as f32 / (VOCODER_NUM_BANDS - 1) as f32) * (log_max - log_min);
            let bandwidth = (10.0_f32.powf(next_log_freq) - center_freq).max(10.0);
            bands.push(VocoderBand::new(i, center_freq, bandwidth));
        }

        Self {
            bands,
            formant_tilt_db_oct: 0.0,
            formant_shift_semitones: 0.0,
            freeze_buffer_enabled: false,
            frozen_modulator_spectrum: vec![0.0; VOCODER_NUM_BANDS],
            active_band_idx: 16,
            dragging_band_idx: None,
            modulator_gain_db: 0.0,
            carrier_gain_db: 0.0,
            output_gain_db: 0.0,
            dry_wet_pct: 100.0,
            envelope_attack_ms: 5.0,
            envelope_release_ms: 45.0,
            high_pass_unvoiced_thresh: 0.25,
            carrier_route: VocoderCarrierRoute::default(),
            live_16_band_envelopes: [0.0; 16],
            color_palette: ContrastColorPalette::default(),
        }
    }

    /// Convert band index (0..63) to normalized horizontal coordinate [0.0 ..= 1.0].
    pub fn band_to_norm_x(band_idx: usize) -> f32 {
        if VOCODER_NUM_BANDS <= 1 {
            return 0.5;
        }
        (band_idx as f32 / (VOCODER_NUM_BANDS - 1) as f32).clamp(0.0, 1.0)
    }

    /// Convert screen coordinate to closest band index.
    pub fn screen_x_to_band_idx(&self, screen_x: f32, canvas: Rect) -> usize {
        if canvas.width <= 0.0 {
            return 0;
        }
        let norm = ((screen_x - canvas.x) / canvas.width).clamp(0.0, 1.0);
        ((norm * (VOCODER_NUM_BANDS - 1) as f32).round() as usize).min(VOCODER_NUM_BANDS - 1)
    }

    /// Convert band index to screen X pixel coordinate.
    pub fn band_idx_to_screen_x(&self, band_idx: usize, canvas: Rect) -> f32 {
        canvas.x + Self::band_to_norm_x(band_idx) * canvas.width
    }

    /// Calculate effective gain modifier for a band based on formant tilt (in dB).
    pub fn calculate_formant_tilt_gain_db(&self, band_idx: usize) -> f32 {
        if band_idx >= self.bands.len() {
            return 0.0;
        }
        let center_freq = self.bands[band_idx].center_freq_hz;
        let ref_freq = 1000.0_f32; // 1 kHz reference pivot
        let octaves_from_ref = (center_freq / ref_freq).log2();
        octaves_from_ref * self.formant_tilt_db_oct
    }

    /// Hit-test individual band handle with ergonomic minimum hit target (>=44x44pt).
    pub fn hit_test_band_handle(&self, pos: (f32, f32), canvas: Rect) -> Option<usize> {
        if pos.1 < canvas.y - 10.0 || pos.1 > canvas.y + canvas.height + 10.0 {
            return None;
        }
        let band_idx = self.screen_x_to_band_idx(pos.0, canvas);
        let band_x = self.band_idx_to_screen_x(band_idx, canvas);
        if (pos.0 - band_x).abs() <= VOCODER_BAND_HANDLE_HIT_RADIUS {
            Some(band_idx)
        } else {
            None
        }
    }

    /// Toggle freeze buffer to lock current modulator spectral envelope.
    pub fn toggle_freeze_buffer(&mut self) {
        self.freeze_buffer_enabled = !self.freeze_buffer_enabled;
        if self.freeze_buffer_enabled {
            for (i, band) in self.bands.iter().enumerate() {
                self.frozen_modulator_spectrum[i] = band.modulator_level;
            }
        }
    }

    /// Update live modulator and carrier levels for visualization.
    pub fn update_band_levels(&mut self, band_idx: usize, mod_lvl: f32, car_lvl: f32) {
        if let Some(band) = self.bands.get_mut(band_idx) {
            if !self.freeze_buffer_enabled {
                band.modulator_level = mod_lvl.clamp(0.0, 1.0);
            }
            band.carrier_level = car_lvl.clamp(0.0, 1.0);
        }
    }

    /// Deterministic ASCII render of the 64-band vocoder matrix.
    pub fn render_ascii(&self, width: usize) -> String {
        let step = (VOCODER_NUM_BANDS as f32 / width as f32).max(1.0);
        let mut out = String::with_capacity(width);
        for col in 0..width {
            let band_idx = ((col as f32 * step).round() as usize).min(VOCODER_NUM_BANDS - 1);
            let band = &self.bands[band_idx];
            let lvl = if self.freeze_buffer_enabled {
                self.frozen_modulator_spectrum[band_idx]
            } else {
                band.modulator_level
            };
            let char_val = if lvl > 0.75 {
                '#'
            } else if lvl > 0.50 {
                '='
            } else if lvl > 0.25 {
                '-'
            } else {
                '.'
            };
            out.push(char_val);
        }
        out
    }

    /// Build `VocoderNode` `ParamId(0..=4)` `NodeEvent::SetParam` events from the current view state.
    pub fn vocoder_param_events(&self) -> [summoner_core::node::NodeEvent; 5] {
        use summoner_core::node::NodeEvent;
        [
            NodeEvent::SetParam {
                id: 0,
                value: (self.formant_shift_semitones / 3.0).clamp(-4.0, 4.0),
            },
            NodeEvent::SetParam {
                id: 1,
                value: self.envelope_release_ms.clamp(5.0, 500.0),
            },
            NodeEvent::SetParam {
                id: 2,
                value: self.high_pass_unvoiced_thresh.clamp(0.0, 1.0),
            },
            NodeEvent::SetParam {
                id: 3,
                value: if self.freeze_buffer_enabled { 1.0 } else { 0.0 },
            },
            NodeEvent::SetParam {
                id: 4,
                value: (self.dry_wet_pct / 100.0).clamp(0.0, 1.0),
            },
        ]
    }

    /// Push all `ParamId(0..=4)` parameter values into a live `VocoderNode`.
    pub fn sync_to_vocoder_node(
        &self,
        node: &mut summoner_dsp::VocoderNode,
        ctx: &summoner_core::node::ProcessContext,
    ) {
        use summoner_core::node::AudioNode;
        for ev in &self.vocoder_param_events() {
            node.handle_event(ev, ctx);
        }
    }

    /// Pull the live 16-band envelope activity from `VocoderNode` into the view's 16-band
    /// telemetry array and 64-band display matrix.
    pub fn pull_live_envelopes_from_node(&mut self, node: &summoner_dsp::VocoderNode) {
        let envs = node.band_envelopes();
        self.live_16_band_envelopes = *envs;
        for (band_16, &lvl) in envs.iter().enumerate() {
            let clamped = (lvl * 4.0).clamp(0.0, 1.0);
            for sub in 0..4 {
                let idx64 = band_16 * 4 + sub;
                if idx64 < self.bands.len() {
                    self.bands[idx64].modulator_level = clamped;
                }
            }
        }
    }
}

#[cfg(feature = "gui")]
impl VocoderMatrixView {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.show_with_node(ui, None);
    }

    pub fn show_with_node(
        &mut self,
        ui: &mut egui::Ui,
        mut node: Option<&mut summoner_dsp::VocoderNode>,
    ) {
        if let Some(ref mut v) = node {
            self.pull_live_envelopes_from_node(v);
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
                // 1. Header Toolbar
                ui.horizontal(|ui| {
                    ui.heading(
                        egui::RichText::new("64-BAND HARMONIC VOCODER MATRIX")
                            .color(Color32::from_rgb(240, 245, 255))
                            .strong(),
                    );
                    ui.separator();
                    ui.label(
                        egui::RichText::new(format!(
                            "Active Band: #{:02} ({:.0} Hz) | Tilt: {:+.1} dB/oct",
                            self.active_band_idx + 1,
                            self.bands[self.active_band_idx].center_freq_hz,
                            self.formant_tilt_db_oct
                        ))
                        .color(Color32::from_rgb(0, 229, 255))
                        .strong(),
                    );
                    ui.separator();

                    // Freeze Buffer Toggle Button (>=60x44pt)
                    let freeze_btn = egui::Button::new(
                        egui::RichText::new(if self.freeze_buffer_enabled {
                            "FREEZE: ON"
                        } else {
                            "FREEZE: OFF"
                        })
                        .color(if self.freeze_buffer_enabled {
                            Color32::from_rgb(10, 14, 22)
                        } else {
                            Color32::from_rgb(220, 235, 255)
                        })
                        .strong(),
                    )
                    .min_size(Vec2::new(90.0, MIN_HIT_TARGET_PT))
                    .fill(if self.freeze_buffer_enabled {
                        Color32::from_rgb(0, 229, 255)
                    } else {
                        Color32::from_rgb(35, 45, 65)
                    });

                    if ui.add(freeze_btn).clicked() {
                        self.toggle_freeze_buffer();
                    }
                });

                ui.add_space(6.0);

                // 2. 64-Band Harmonic Matrix Canvas
                let canvas_w = ui.available_width().max(680.0);
                let canvas_h = 220.0;
                let (response, painter) = ui
                    .allocate_painter(Vec2::new(canvas_w, canvas_h), egui::Sense::click_and_drag());
                let canvas = Rect::new(
                    response.rect.min.x,
                    response.rect.min.y,
                    response.rect.width(),
                    response.rect.height(),
                );

                // Canvas Background
                painter.rect_filled(response.rect, 6.0_f32, Color32::from_rgb(10, 14, 22));
                painter.rect_stroke(
                    response.rect,
                    6.0_f32,
                    Stroke::new(1.5_f32, Color32::from_rgb(40, 55, 80)),
                );

                // Frequency Grid Markers
                let freq_markers = [100.0_f32, 500.0_f32, 1000.0_f32, 4000.0_f32, 10000.0_f32];
                for f in freq_markers {
                    let norm = (f.log10() - VOCODER_MIN_FREQ_HZ.log10())
                        / (VOCODER_MAX_FREQ_HZ.log10() - VOCODER_MIN_FREQ_HZ.log10());
                    let gx = canvas.x + norm.clamp(0.0, 1.0) * canvas.width;
                    painter.line_segment(
                        [
                            egui::pos2(gx, canvas.y),
                            egui::pos2(gx, canvas.y + canvas.height),
                        ],
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(60, 80, 110, 70)),
                    );
                    let label = if f >= 1000.0 {
                        format!("{:.0}k", f / 1000.0)
                    } else {
                        format!("{:.0}Hz", f)
                    };
                    painter.text(
                        egui::pos2(gx + 3.0, canvas.y + canvas.height - 12.0),
                        egui::Align2::LEFT_BOTTOM,
                        label,
                        egui::FontId::proportional(10.0),
                        Color32::from_rgb(130, 155, 185),
                    );
                }

                // Draw 64 Band Bars (gain profile + live modulator/carrier overlays)
                let col_w = (canvas.width / VOCODER_NUM_BANDS as f32).max(4.0);
                let bar_base_y = canvas.y + canvas.height - 20.0;
                let bar_max_h = canvas.height - 34.0;
                for i in 0..VOCODER_NUM_BANDS {
                    let bx = canvas.x + i as f32 * col_w;
                    let band = &self.bands[i];
                    let is_act = i == self.active_band_idx;

                    // Gain EQ contour bar (visible at rest across all 64 bands)
                    let gain_norm = ((band.gain_db + 24.0) / 36.0).clamp(0.06, 1.0);
                    let gain_h = gain_norm * bar_max_h;
                    let gain_color = match band.state {
                        VocoderBandState::Mute => Color32::from_rgba_unmultiplied(71, 85, 105, 90),
                        VocoderBandState::Bypass => {
                            Color32::from_rgba_unmultiplied(100, 116, 139, 130)
                        }
                        VocoderBandState::Solo => {
                            Color32::from_rgba_unmultiplied(245, 158, 11, 160)
                        }
                        VocoderBandState::Active => {
                            Color32::from_rgba_unmultiplied(30, 64, 105, 150)
                        }
                    };
                    painter.rect_filled(
                        egui::Rect::from_min_max(
                            egui::pos2(bx + 1.0, bar_base_y - gain_h),
                            egui::pos2(bx + col_w - 1.0, bar_base_y),
                        ),
                        1.5_f32,
                        gain_color,
                    );
                    painter.line_segment(
                        [
                            egui::pos2(bx + 1.0, bar_base_y - gain_h),
                            egui::pos2(bx + col_w - 1.0, bar_base_y - gain_h),
                        ],
                        Stroke::new(1.5_f32, Color32::from_rgb(56, 189, 248)),
                    );

                    // Modulator Bar (Cyan)
                    let mod_h = band.modulator_level * (canvas.height - 40.0);
                    if mod_h > 0.5 {
                        painter.rect_filled(
                            egui::Rect::from_min_max(
                                egui::pos2(bx + 1.5, bar_base_y - mod_h),
                                egui::pos2(bx + col_w * 0.5 - 0.5, bar_base_y),
                            ),
                            1.5_f32,
                            Color32::from_rgb(0, 229, 255),
                        );
                    }

                    // Carrier Bar (Gold)
                    let car_h = band.carrier_level * (canvas.height - 40.0);
                    if car_h > 0.5 {
                        painter.rect_filled(
                            egui::Rect::from_min_max(
                                egui::pos2(bx + col_w * 0.5 + 0.5, bar_base_y - car_h),
                                egui::pos2(bx + col_w - 1.5, bar_base_y),
                            ),
                            1.5_f32,
                            Color32::from_rgb(255, 215, 0),
                        );
                    }

                    if is_act {
                        // Highlight Active Band Frame
                        painter.rect_stroke(
                            egui::Rect::from_min_max(
                                egui::pos2(bx - 1.0, canvas.y + 8.0),
                                egui::pos2(bx + col_w + 1.0, canvas.y + canvas.height - 16.0),
                            ),
                            2.0_f32,
                            Stroke::new(2.0_f32, Color32::from_rgb(255, 255, 255)),
                        );
                    }
                }

                // Draw Formant Tilt Slope Line
                let tilt_y_left =
                    canvas.y + canvas.height * 0.5 - self.calculate_formant_tilt_gain_db(0) * 4.0;
                let tilt_y_right = canvas.y + canvas.height * 0.5
                    - self.calculate_formant_tilt_gain_db(VOCODER_NUM_BANDS - 1) * 4.0;
                painter.line_segment(
                    [
                        egui::pos2(canvas.x, tilt_y_left),
                        egui::pos2(canvas.x + canvas.width, tilt_y_right),
                    ],
                    Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(255, 107, 43, 200)),
                );

                // Drag & Click Hit Testing
                if response.drag_started() || response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let b_idx = self.screen_x_to_band_idx(pos.x, canvas);
                        self.active_band_idx = b_idx;
                        self.dragging_band_idx = Some(b_idx);
                    }
                }

                if response.dragged() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let b_idx = self.screen_x_to_band_idx(pos.x, canvas);
                        self.active_band_idx = b_idx;
                        let norm_gain = 1.0 - ((pos.y - canvas.y) / canvas.height).clamp(0.0, 1.0);
                        self.bands[b_idx].gain_db = -24.0 + norm_gain * 36.0;
                    }
                }

                if response.drag_stopped() {
                    self.dragging_band_idx = None;
                }

                ui.add_space(10.0);

                // 3. Selected Band Parameter Controls (>=44pt Touch Targets)
                let curr_band = &mut self.bands[self.active_band_idx];
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "BAND #{:02}: {:.0} Hz (BW: {:.0} Hz)",
                                curr_band.index + 1,
                                curr_band.center_freq_hz,
                                curr_band.bandwidth_hz
                            ))
                            .color(Color32::from_rgb(255, 215, 0))
                            .strong(),
                        );
                        ui.separator();

                        let modes = [
                            (VocoderBandState::Active, "ACTIVE"),
                            (VocoderBandState::Solo, "SOLO"),
                            (VocoderBandState::Mute, "MUTE"),
                            (VocoderBandState::Bypass, "BYPASS"),
                        ];
                        for (m, lbl) in modes {
                            let is_act = curr_band.state == m;
                            let btn = egui::Button::new(
                                egui::RichText::new(lbl)
                                    .color(if is_act {
                                        Color32::from_rgb(10, 14, 22)
                                    } else {
                                        Color32::from_rgb(220, 235, 255)
                                    })
                                    .strong(),
                            )
                            .min_size(Vec2::new(64.0, MIN_HIT_TARGET_PT))
                            .fill(if is_act {
                                Color32::from_rgb(0, 229, 255)
                            } else {
                                Color32::from_rgb(30, 40, 60)
                            });

                            if ui.add(btn).clicked() {
                                curr_band.state = m;
                            }
                        }
                    });

                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("Band Gain").strong());
                            ui.add(
                                egui::Slider::new(&mut curr_band.gain_db, -24.0..=12.0).text("dB"),
                            );
                        });

                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("Band Stereo Pan").strong());
                            ui.add(egui::Slider::new(&mut curr_band.pan, -1.0..=1.0).text("L/R"));
                        });

                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("Modulator Attack").strong());
                            ui.add(
                                egui::Slider::new(&mut self.envelope_attack_ms, 0.5..=50.0)
                                    .text("ms"),
                            );
                        });

                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("Modulator Release").strong());
                            ui.add(
                                egui::Slider::new(&mut self.envelope_release_ms, 5.0..=500.0)
                                    .text("ms"),
                            );
                        });
                    });
                });

                ui.add_space(8.0);

                // 4. Global Formant & Output Controls
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Formant Shift").strong());
                    ui.add(
                        egui::Slider::new(&mut self.formant_shift_semitones, -12.0..=12.0)
                            .text("st"),
                    );

                    ui.separator();
                    ui.label(egui::RichText::new("Formant Tilt").strong());
                    ui.add(
                        egui::Slider::new(&mut self.formant_tilt_db_oct, -6.0..=6.0).text("dB/oct"),
                    );

                    ui.separator();
                    ui.label(egui::RichText::new("Sibilance Thresh").strong());
                    ui.add(
                        egui::Slider::new(&mut self.high_pass_unvoiced_thresh, 0.0..=1.0)
                            .text("sens"),
                    );

                    ui.separator();
                    ui.label(egui::RichText::new("Dry/Wet").strong());
                    ui.add(egui::Slider::new(&mut self.dry_wet_pct, 0.0..=100.0).text("%"));

                    ui.separator();
                    ui.label(egui::RichText::new("Carrier").strong());
                    egui::ComboBox::from_id_source("vocoder_carrier_route")
                        .selected_text(self.carrier_route.label())
                        .show_ui(ui, |ui| {
                            for route in [
                                VocoderCarrierRoute::InternalSawChord,
                                VocoderCarrierRoute::ExternalSidechain,
                                VocoderCarrierRoute::HybridMix,
                            ] {
                                ui.selectable_value(&mut self.carrier_route, route, route.label());
                            }
                        });
                });

                ui.add_space(6.0);

                // 5. Live 16-Band Vocoder DSP Envelope Telemetry Strip
                let strip_w = ui.available_width().max(320.0);
                let strip_h = 34.0;
                let (strip_resp, strip_painter) =
                    ui.allocate_painter(Vec2::new(strip_w, strip_h), egui::Sense::hover());
                strip_painter.rect_filled(strip_resp.rect, 4.0_f32, Color32::from_rgb(12, 18, 28));
                strip_painter.rect_stroke(
                    strip_resp.rect,
                    4.0_f32,
                    Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)),
                );
                let cell_w = strip_resp.rect.width() / 16.0;
                for (b, &env) in self.live_16_band_envelopes.iter().enumerate() {
                    let norm = (env * 4.0).clamp(0.08, 1.0);
                    let x0 = strip_resp.rect.left() + b as f32 * cell_w + 3.0;
                    let x1 = strip_resp.rect.left() + (b + 1) as f32 * cell_w - 3.0;
                    let y1 = strip_resp.rect.bottom() - 3.0;
                    let y0 = y1 - norm * (strip_resp.rect.height() - 14.0);
                    strip_painter.rect_filled(
                        egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1)),
                        2.0_f32,
                        if env > 0.001 {
                            Color32::from_rgb(0, 229, 255)
                        } else {
                            Color32::from_rgb(38, 65, 95)
                        },
                    );
                }
                strip_painter.text(
                    egui::pos2(strip_resp.rect.left() + 6.0, strip_resp.rect.top() + 2.0),
                    egui::Align2::LEFT_TOP,
                    "16-Band Live Output Envelope Telemetry",
                    egui::FontId::proportional(9.0),
                    Color32::from_rgb(148, 163, 184),
                );
            });
        });

        if let Some(v) = node {
            let ctx = summoner_core::node::ProcessContext::new(44100, 120.0, 0);
            self.sync_to_vocoder_node(v, &ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::node::{AudioNode, NodeEvent, ProcessContext};

    #[test]
    fn test_vocoder_matrix_view_param_sync_and_16_band_telemetry() {
        let mut view = VocoderMatrixView::new();
        view.formant_shift_semitones = 6.0; // -> id 0 = 2.0
        view.envelope_release_ms = 120.0; // -> id 1 = 120.0
        view.high_pass_unvoiced_thresh = 0.65; // -> id 2 = 0.65
        view.freeze_buffer_enabled = false; // -> id 3 = 0.0
        view.dry_wet_pct = 85.0; // -> id 4 = 0.85

        let events = view.vocoder_param_events();
        assert_eq!(events[0], NodeEvent::SetParam { id: 0, value: 2.0 });
        assert_eq!(
            events[1],
            NodeEvent::SetParam {
                id: 1,
                value: 120.0
            }
        );
        assert_eq!(events[2], NodeEvent::SetParam { id: 2, value: 0.65 });
        assert_eq!(events[3], NodeEvent::SetParam { id: 3, value: 0.0 });
        assert_eq!(events[4], NodeEvent::SetParam { id: 4, value: 0.85 });

        let mut node = summoner_dsp::VocoderNode::new(44100);
        let ctx = ProcessContext::new(44100, 120.0, 0);
        view.sync_to_vocoder_node(&mut node, &ctx);
        node.handle_event(
            &NodeEvent::NoteOn {
                note: 48,
                velocity: 0.9,
            },
            &ctx,
        );

        let mut mod_in = [0.0f32; 512];
        for (i, s) in mod_in.iter_mut().enumerate() {
            *s = (i as f32 * 0.11).sin() * 0.7;
        }
        let mut out_l = [0.0f32; 512];
        let mut out_r = [0.0f32; 512];
        node.process(&[&mod_in], &mut [&mut out_l, &mut out_r], &ctx);

        view.pull_live_envelopes_from_node(&node);
        assert!(
            view.live_16_band_envelopes.iter().any(|&v| v > 1e-4),
            "expected live 16-band envelope activity"
        );
        assert!(view.bands.iter().any(|b| b.modulator_level > 1e-4));

        // Freeze toggle propagates to ParamId(3)
        view.toggle_freeze_buffer();
        let frozen_events = view.vocoder_param_events();
        assert_eq!(frozen_events[3], NodeEvent::SetParam { id: 3, value: 1.0 });
        view.sync_to_vocoder_node(&mut node, &ctx);
    }
}
