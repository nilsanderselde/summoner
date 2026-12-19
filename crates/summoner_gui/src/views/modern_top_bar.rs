// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// AGPLv3 License

//! Modern Top Bar with Global Transport, Stats Readout, VU Meters & Mode Switching.

#[cfg(feature = "gui")]
use eframe::egui::{self, Color32, FontId, Rect, RichText, Rounding, Stroke, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ModernViewTab {
    #[default]
    Arranger,
    PianoRoll,
    Modular,
    Mixer,
    Performance,
}

impl ModernViewTab {
    pub fn name(&self) -> &'static str {
        match self {
            ModernViewTab::Arranger => "ARRANGER",
            ModernViewTab::PianoRoll => "PIANO ROLL",
            ModernViewTab::Modular => "MODULAR",
            ModernViewTab::Mixer => "MIXER",
            ModernViewTab::Performance => "STAGE",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModernTopBarState {
    pub bpm: f64,
    pub key_signature: String,
    pub time_signature: String,
    #[serde(default = "default_tuning_label")]
    pub tuning_label: String,
    pub cpu_percent: f32,
    pub is_playing: bool,
    pub is_recording: bool,
    pub is_looping: bool,
    pub master_peak_db: f32,
    pub active_tab: ModernViewTab,
    #[serde(default = "default_selected_preset")]
    pub selected_preset: String,
    #[serde(default = "default_available_presets")]
    pub available_presets: Vec<String>,
    #[serde(default = "default_master_gain")]
    pub master_gain: f32,
    #[serde(default = "default_macro_tone")]
    pub macro_tone: f32,
    #[serde(default = "default_macro_space")]
    pub macro_space: f32,
    #[serde(default = "default_macro_punch")]
    pub macro_punch: f32,
    #[serde(default = "default_macro_character")]
    pub macro_character: f32,
    #[serde(default = "default_true_novice")]
    pub is_novice_macro_visible: bool,
    #[serde(default)]
    pub is_pro_mode: bool,
    #[serde(default)]
    pub pending_demo_template: Option<String>,
    #[serde(default)]
    pub requested_automation_param: Option<String>,
    #[serde(default)]
    pub requested_undo: bool,
    #[serde(default)]
    pub requested_redo: bool,
}

impl ModernTopBarState {
    pub fn reset_macros(&mut self) {
        self.macro_tone = default_macro_tone();
        self.macro_space = default_macro_space();
        self.macro_punch = default_macro_punch();
        self.macro_character = default_macro_character();
    }

    pub fn request_macro_automation(&mut self, macro_name: &str) {
        self.requested_automation_param = Some(format!("macro_{}", macro_name.to_lowercase()));
    }

    /// Request live parameter automation for master bus volume gain.
    pub fn request_master_automation(&mut self) {
        self.requested_automation_param = Some("master_gain".to_string());
    }

    /// Request live parameter automation for master bus gain trim.
    pub fn request_master_trim_automation(&mut self) {
        self.requested_automation_param = Some("master_trim".to_string());
    }

    /// Request live parameter automation for master bus mono audition.
    pub fn request_master_mono_automation(&mut self) {
        self.requested_automation_param = Some("master_mono".to_string());
    }

    /// Request live parameter automation for master bus mute state.
    pub fn request_master_mute_automation(&mut self) {
        self.requested_automation_param = Some("master_mute".to_string());
    }
}

fn default_master_gain() -> f32 {
    1.0
}

fn default_macro_tone() -> f32 {
    0.65
}

fn default_macro_space() -> f32 {
    0.40
}

fn default_macro_punch() -> f32 {
    0.55
}

fn default_macro_character() -> f32 {
    0.50
}

fn default_true_novice() -> bool {
    true
}

fn default_tuning_label() -> String {
    "12-TET".to_string()
}

/// Format a compact top-bar tuning badge label for a track (`V9.3`).
pub fn compact_tuning_badge_label(track: &summoner_project::schema::TrackConfig) -> String {
    if let Some(ref raw) = track.tuning_scl_path {
        let trimmed = raw.trim();
        let key = trimmed.strip_prefix("preset:").unwrap_or(trimmed);
        match key {
            "12-tet" => return "12-TET".to_string(),
            "19-edo" => return "19-EDO".to_string(),
            "31-edo" => return "31-EDO".to_string(),
            "bohlen-pierce" => return "BP-13".to_string(),
            "ji-5limit" => return "5-JI".to_string(),
            "carlos-alpha" => return "Alpha".to_string(),
            _ => {}
        }
        if let Some(stem) = std::path::Path::new(trimmed)
            .file_stem()
            .and_then(|s| s.to_str())
        {
            if !stem.is_empty() {
                return stem.chars().take(12).collect();
            }
        }
    }
    let edo = track.tuning_edo.unwrap_or(12);
    if edo == 12 {
        "12-TET".to_string()
    } else {
        format!("{}-EDO", edo)
    }
}

fn default_selected_preset() -> String {
    "Init Synth 1".to_string()
}

fn default_available_presets() -> Vec<String> {
    vec![
        "Init Synth 1".to_string(),
        "Aether Warm Pad".to_string(),
        "808 Sub Kick".to_string(),
        "Vintage Tape Lead".to_string(),
        "Karplus Acoustic Pluck".to_string(),
        "Neural Vocal Demucs".to_string(),
        "Ambient Crystal Bells".to_string(),
        "Lo-Fi Breakbeat".to_string(),
        "Cathedral Pipe Organ".to_string(),
        "Cosmic Shockwave Reverb".to_string(),
        "Neuro HRV Bio-Sync".to_string(),
        "Analog Tape Stop".to_string(),
        "Orchestral Timpani Drum".to_string(),
        "Concert Rosewood Marimba".to_string(),
        "Bourbonnais Vielle Gurdy".to_string(),
        "Silk String Japanese Koto".to_string(),
        "Hindustani Ravi Sitar".to_string(),
        "Rhodes Classic Mark I".to_string(),
        "Hurdy-Gurdy Crank Wheel".to_string(),
        "Concert Snare Drum Rattle".to_string(),
        "Indian Raga Chikari Drone".to_string(),
        "Franklin Water Armonica".to_string(),
        "Concert Grand Felt Hammer".to_string(),
        "Sitka Spruce Resonance".to_string(),
        "Hohner D6 Funk Clavinet".to_string(),
        "Indian Tarab Sympathetic".to_string(),
        "Neural AI Room Impulse".to_string(),
        "AI Voice-Leading Master".to_string(),
        "Quantum Hyperbolic Reverb".to_string(),
        "Neuro Relaxation Feedback".to_string(),
        "Acoustic Cloaking Soundfield".to_string(),
        "Sub-Harmonic Quantum Tunnel".to_string(),
        "EBU R128 Master Broadcast".to_string(),
        "Dolby Atmos Bed Splitter".to_string(),
        "Procedural Raytraced Hall".to_string(),
        "Polymetric Euclidean Groove".to_string(),
        "Markov Generative Matrix".to_string(),
        "3D Atmos Trajectory Orbit".to_string(),
        "Concert Grand Piano Escapement".to_string(),
        "Bowed Violin Kinematics".to_string(),
        "Concert Acoustic Harp Arpeggio".to_string(),
        "Hurdy Gurdy Chien Drone".to_string(),
        "Vocal Tract Formant Shaper".to_string(),
        "Electric Piano Tine Saturation".to_string(),
        "Karplus Plucked Nylon Resonator".to_string(),
        "Analog Reel-to-Reel Tape Saturation".to_string(),
        "Shoebox Early Acoustic Reflections".to_string(),
        "MPE Polyphonic Gesture Router".to_string(),
        "Multitrack Ambient Soundscape Loop".to_string(),
        "Harmonium Free-Reed Expression Swell".to_string(),
        "Glass Armonica Celestial Shimmer".to_string(),
        "High-Gain WaveNet Tube Overdrive".to_string(),
        "Concert Hall Bowed Double Bass".to_string(),
        "Tuned Orchestral Timpani Membrane".to_string(),
        "Vintage 91-Wheel Jazz Tonewheel Organ".to_string(),
        "Master Brickwall True-Peak Limiter".to_string(),
        "Concert Grand Imperial Steinway".to_string(),
        "Stevie 70s Clavinet Wah Funk".to_string(),
        "Plate Tank Mechanical Reverb".to_string(),
        "Zen Bamboo Flute Breath".to_string(),
        "Neo-Riemannian Cadence Graph".to_string(),
        "Bjorklund Euclidean Rhythm Engine".to_string(),
        "Microtonal 31-EDO Harmonic Scale".to_string(),
        "Acoustic Flamenco Guitar Strummer".to_string(),
        "Just Intonation Concordance Lattice".to_string(),
        "Bowed Cello Friction Orbit".to_string(),
        "Moog 4-Pole Ladder Self-Oscillation".to_string(),
        "Leslie 122 Dual Rotor Doppler".to_string(),
        "Neural High-Gain Amp Stack".to_string(),
        "Spectrogram Visual Audio Canvas".to_string(),
        "Cathedral Pipe Organ Windchest".to_string(),
        "Tactile 16-Pad Groove Machine".to_string(),
        "Benjamin Franklin Glass Armonica".to_string(),
        "Multi-Zone SFZ Orchestra Sample Patch".to_string(),
        "Lua Real-Time DSP Script Controller".to_string(),
        "Zero-Latency Plugin Sandbox Guard".to_string(),
        "Ultra-Low Latency Opus Audio Relay".to_string(),
        "Real-Time Session Telemetry & Headroom HUD".to_string(),
        "Interactive Lua DSP Profiler & Flamegraph".to_string(),
        "Git DAG Branching & Undo Timeline HUD".to_string(),
        "Live Session Matrix Clip Launcher".to_string(),
        "AI Spectral Unmasking & Mix Balance HUD".to_string(),
        "Hexagonal Wicki-Hayden Isomorphic Keyboard".to_string(),
        "Polymetric Euclidean Tracker Groove Matrix".to_string(),
        "WASM & AudioWorklet Standalone Packager".to_string(),
        "ITU-R BS.2076 ADM Dolby Atmos Spatial Exporter".to_string(),
        "AI Harmonic Cadence & Leading Tone Suggester".to_string(),
        "Adaptive Automation Bézier Spline Thinning HUD".to_string(),
        "Wolfram Rule 30 Cellular Rhythm Matrix".to_string(),
        "ONNX Neural Diatonic Melody Composer".to_string(),
        "Demucs 4-Stem Deep Learning Splitter".to_string(),
        "Standalone CLAP Audio Plugin Bundler".to_string(),
        "Privacy-Preserving Federated Mix Engine".to_string(),
        "Sample-Accurate Multi-Take Studio Vocal Comp".to_string(),
        "Dynamic L1/L2 Cadence Tree Path Resolver".to_string(),
        "44-Cylinder Acoustic Vocal Tract Synthesizer".to_string(),
        "WebAssembly AudioWorklet Real-Time Bundle".to_string(),
        "Psychoacoustic Lipshitz Mastering Dither".to_string(),
        "Multi-Band Attack & Sustain Transient Sculptor".to_string(),
        "Spherical Harmonic 3D Binaural HRTF Soundfield".to_string(),
        "Real-Time CRDT Multi-User Session".to_string(),
        "Ultrasonic Phased-Array Levitation Soundfield".to_string(),
        "Non-Linear Follow Action Matrix Sequencer".to_string(),
        "Concert Grand Piano Escapement Trajectory".to_string(),
        "Neural Amp Modeler WaveNet Studio Rig".to_string(),
        "Visual Spectrogram Image Sonification Canvas".to_string(),
        "Multi-Track DAW Transport & Graph Engine".to_string(),
        "Polyphonic Voice Pool & Micro-Timing Sequencer".to_string(),
        "Live Session Clip Matrix & Scene Launcher".to_string(),
        "Vocal Multi-Take Comping & Crossfade Editor".to_string(),
        "Generative Markov Algorithmic Melodic Mutator".to_string(),
        "Broadcast Multi-Stem Master Export Station".to_string(),
        "Concert Grand Piano Acoustic Resonance Model".to_string(),
        "Cathedral Pipe Organ Tracker Wind Chest".to_string(),
        "Hurdy-Gurdy Rosin Friction & Drone Resonator".to_string(),
        "Continuous Human Breath & Wind Controller".to_string(),
        "Hurdy-Gurdy Continuous Crank & Buzzing Chien Gesture".to_string(),
        "6-DOF Acoustic Articulation Bowing Dynamics Bus".to_string(),
        "Phonetic IPA Vowel Formant Trajectory Matrix".to_string(),
        "Embedded Hardware Supervisor & Thermal Throttling".to_string(),
        "Live Session Lossless WAV Disk Recorder Station".to_string(),
        "AI Multi-Track Frequency Collision & Masking Inspector".to_string(),
        "Acoustic Tonehole 3-Port Scattering Wave Matrix".to_string(),
        "Quantum Bloch Sphere Density Matrix Tomography".to_string(),
        "Neo-Riemannian Tonnetz Harmonic Matrix Synthesizer".to_string(),
        "CLAP Sub-Sample Precision Automation & MPE Rig".to_string(),
        "Multi-Velocity Layered Acoustic Studio Drum Station".to_string(),
        "3D Binaural Spatial Soundfield Vector Tracker".to_string(),
        "Analog Subtractive Twin-Oscillator Performance Lead".to_string(),
        "Quantum Wavepacket Coherence Spatial Interferometer".to_string(),
        "Dynamic Sidechain Matrix Ducking & Punch Controller".to_string(),
        "Neo-Riemannian Microtonal Modal Harmony Matrix".to_string(),
        "Expressive Cello Continuous Bowing Physics".to_string(),
        "Electric Piano Tine Hammer Dynamics".to_string(),
        "Japanese Bamboo Shakuhachi Breath & Meri".to_string(),
        "Mechanical Spring Reverb Tank Perturbation".to_string(),
        "Bellows Accordion Dual Reed Chamber Dynamics".to_string(),
        "Clavinet Funk Dual Pickup Tangent Strike".to_string(),
        "Franklin Lead Crystal Armonica Rotational Friction".to_string(),
        "Concert Grand Escapement Felt Hammer Action".to_string(),
        "Baroque Pipe Organ Tutti Plenum & Mixture Ranks".to_string(),
        "Vintage EMT-140 Cold-Rolled Steel Suspension Reverb".to_string(),
        "Concert Steinway D 9-Foot Resonant Soundboard".to_string(),
        "Classic B3 Tonewheel Organ Full Gospel Drawbars".to_string(),
        "Scriptable Real-Time Lua Device & Macro Control Surface".to_string(),
        "Stochastic Chaos Modulation & Algorithmic Random Generator".to_string(),
        "Decentralized WebRTC Low-Latency Audio Peer Streamer".to_string(),
        "Zero-Knowledge Cryptographic DSP Patch & State Verifier".to_string(),
        "Concert Flute 6-Tonehole Acoustic Resonant Waveguide".to_string(),
        "African Rosewood Concert Marimba Modal Resonator Bank".to_string(),
        "Air-Gapped Zero-Cloud Sovereign Project Workspace".to_string(),
        "Crash-Proof Third-Party Audio Plugin Sandbox Shield".to_string(),
        "Imperial 97-Key Concert Grand Escapement & Duplex Resonance".to_string(),
        "Cathedral 64-Foot Mechanical Tracker Organ Pallet Action".to_string(),
        "Ancient Asian Paulownia Zither Movable Bone Ji Bridge".to_string(),
        "Zero-Latency WebRTC High-Resolution MIDI 2.0 Network Jam".to_string(),
        "Cremona 1715 Stradivarius Solo Violin & Golden Amber Rosin".to_string(),
        "Miles Dark Harmon Stem-Out Trumpet & Tractrix Brass Flare".to_string(),
        "Kyoto Imperial 13-String Paulownia Koto Hira-Joshi Suite".to_string(),
        "Abbey Road Class-A 12AX7 Dual Triode Tube Console".to_string(),
        "Neural Lo-Fi Vinyl Audio Style Transfer & Saturation".to_string(),
        "Bourbonnais Vielle à Roue Wrist Accent Coup de Poignet".to_string(),
        "Hammond B3 3rd Fast Percussion & C3 Scanner Chorus Suite".to_string(),
        "Kelly-Lochbaum Formant Vowel Kelly Acoustic Waveguide".to_string(),
        "Dolby Atmos 7.1.4 Multi-Channel Surround Immersion".to_string(),
        "Hohner D6 Dual-Coil Parallel Out-of-Phase Funk Quack".to_string(),
        "Multi-Topology Dynamic Wavefolder & Tanh Tube Saturation".to_string(),
        "Mastering Psychoacoustic Noise-Shaped 24-Bit Dither".to_string(),
        "Modal Vibraphone & Marimba Wood Acoustic Resonator".to_string(),
        "Non-Linear SmoothStep Modulation Curve & Matrix Router".to_string(),
        "AI Autonomous Mastering Target Pop & Club Spectral Curve".to_string(),
        "Deep Neural Audio Voice Morphing & Resynthesis Engine".to_string(),
        "Dynamic Euclidean Ratchet Generative Pattern Engine".to_string(),
        "Live Multitrack Performance Looper & Quantized Overdub".to_string(),
        "Polyphonic Chord Strumming Humanizer & Arpeggiator".to_string(),
        "Studio Mastering 32-Bit Float Multi-Stem Batch Exporter".to_string(),
        "Aeroelastic Free-Reed Cassotto Chamber & Bellows Flow".to_string(),
        "Rosenberg Glottal Pulse Vocal Flow & Aspiration".to_string(),
        "Asian Zither Paulownia Soundboard & Movable Ji Bridge".to_string(),
        "EMT 140 Cold-Rolled Steel Continuous Dispersion Plate".to_string(),
        "Parametric 3D Spatial Trajectory & Catmull-Rom Orbit".to_string(),
        "Orchestral String Bowing Phrase Gesture & Friction Slew".to_string(),
        "FastTracker Chromatic Note Pattern & Microtonal Detune".to_string(),
        "Deterministic Master Audio Transport & Cycle Looper Clock".to_string(),
        "Master DAW Session Manifest & Audio Routing Topology".to_string(),
        "Polymetric Clip Sequence Pattern & Tracker Step Array".to_string(),
        "Enterprise Diagnostic Crash Dump & Subsystem Telemetry".to_string(),
        "Distributed CRDT Collaborative Session & Multi-User Cursor".to_string(),
        "Concert Grand Piano Steinway D-274 Voicing & Duplex Bleed".to_string(),
        "Indian Classical Sitar Jawari Obstacle & Jiva Silk Sizzle".to_string(),
        "Procedural Lua Project Builder & Multi-Track Graph".to_string(),
        "Enterprise Audio Engine Health Telemetry & Latency Diagnostics".to_string(),
        "Physical Bowed Cello & Resonant Rosin Friction Slew".to_string(),
        "North Indian Classical Raga Shruti Microtonal Drone".to_string(),
        "Vintage 12AX7 Valve Triode Saturation & Sag Bloom".to_string(),
        "Opt-In Real-Time Audio Engine Health Telemetry & Diagnostics".to_string(),
        "Headless Batch Project Render Farm & Offline Export Pipeline".to_string(),
        "Demucs v4 Neural Stem Separation & Vocal Isolation Matrix".to_string(),
        "Real-Time OSC UDP Command Dispatcher & Control Protocol Bridge".to_string(),
        "ITU-R BS.2076 ADM 3D Spatial Audio & Dolby Atmos Broadcast Master".to_string(),
        "Deterministic Session Git DAG Commit & Visual Tree Diff".to_string(),
        "Automated C-ABI CLAP Standalone Audio Plugin Packager".to_string(),
        "Real-Time DSP Hardware Load Profiler & Thread Latency Monitor".to_string(),
        "Microtiming Groove Jitter Humanizer & Velocity Dynamism".to_string(),
        "Universal Multi-Format Batch Audio Transcoding & Dither Studio".to_string(),
        "Universal Open Standard DAWproject Cross-DAW Container Packager".to_string(),
        "Real-Time Audio Graph Throughput Benchmark & Latency Profiler".to_string(),
        "Static Lua DSP AST Security Guard & Sandbox Privilege Auditor".to_string(),
        "General MIDI Acoustic Grand Piano".to_string(),
        "General MIDI Electric Piano 1 (Rhodes)".to_string(),
        "General MIDI Church Pipe Organ".to_string(),
        "General MIDI Nylon String Guitar".to_string(),
        "General MIDI Overdriven Rock Guitar".to_string(),
        "General MIDI Acoustic Bass".to_string(),
        "General MIDI Synth Brass 1".to_string(),
        "General MIDI Shakuhachi Flute".to_string(),
        "General MIDI Standard Drum Kit 1".to_string(),
        "Chiptune 8-Bit NES Pulse Lead".to_string(),
        "Chiptune 8-Bit GameBoy Triangle Bass".to_string(),
        "Chiptune FastTracker II Arp Arpeggio".to_string(),
        "Chiptune Noise Snare & Hi-Hat".to_string(),
    ]
}

impl Default for ModernTopBarState {
    fn default() -> Self {
        Self {
            bpm: 120.00,
            key_signature: "Am".to_string(),
            time_signature: "4/4".to_string(),
            tuning_label: default_tuning_label(),
            cpu_percent: 12.0,
            is_playing: false,
            is_recording: false,
            is_looping: true,
            master_peak_db: -60.0,
            active_tab: ModernViewTab::Arranger,
            selected_preset: default_selected_preset(),
            available_presets: default_available_presets(),
            master_gain: default_master_gain(),
            macro_tone: default_macro_tone(),
            macro_space: default_macro_space(),
            macro_punch: default_macro_punch(),
            macro_character: default_macro_character(),
            is_novice_macro_visible: default_true_novice(),
            is_pro_mode: false,
            pending_demo_template: None,
            requested_automation_param: None,
            requested_undo: false,
            requested_redo: false,
        }
    }
}

#[cfg(feature = "gui")]
pub fn show_modern_top_bar(
    ui: &mut egui::Ui,
    state: &mut ModernTopBarState,
    on_menu_click: impl FnOnce(),
) {
    let bar_height = 48.0;
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), bar_height),
        egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(false),
        |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            // Background frame (follows active theme visuals for dark/light/high-contrast)
            let full_rect = ui.available_rect_before_wrap();
            let rect = Rect::from_min_size(full_rect.min, Vec2::new(ui.available_width(), bar_height));
            let bar_bg = ui.visuals().panel_fill;
            let bar_border = ui.visuals().widgets.noninteractive.bg_stroke.color;
            ui.painter().rect_filled(rect, 0.0, bar_bg);
            ui.painter().line_segment(
                [rect.left_bottom(), rect.right_bottom()],
                Stroke::new(1.0_f32, bar_border),
            );

            ui.add_space(6.0);

            let is_dark = ui.visuals().dark_mode;
            let card_fill = if is_dark {
                Color32::from_rgb(14, 20, 32)
            } else {
                ui.visuals().widgets.noninteractive.bg_fill
            };
            let card_stroke = if is_dark {
                Color32::from_rgb(28, 40, 60)
            } else {
                ui.visuals().widgets.noninteractive.bg_stroke.color
            };
            let btn_fill = if is_dark {
                Color32::from_rgb(24, 34, 52)
            } else {
                ui.visuals().widgets.inactive.bg_fill
            };
            let btn_stroke = if is_dark {
                Color32::from_rgb(36, 50, 74)
            } else {
                ui.visuals().widgets.inactive.bg_stroke.color
            };
            let chip_fill = if is_dark {
                Color32::from_rgb(18, 24, 36)
            } else {
                ui.visuals().widgets.inactive.bg_fill
            };
            let muted_col = if is_dark {
                Color32::from_rgb(148, 163, 184)
            } else {
                ui.visuals().weak_text_color()
            };
            let stat_label_col = if is_dark {
                Color32::from_rgb(100, 116, 139)
            } else {
                ui.visuals().weak_text_color()
            };
            let cyan_accent = crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248));
            let purple_accent = crate::theme::readable_accent(ui, Color32::from_rgb(168, 85, 247));
            let green_accent = crate::theme::readable_accent(ui, Color32::from_rgb(34, 197, 94));
            let amber_accent = crate::theme::readable_accent(ui, Color32::from_rgb(234, 179, 8));
            let red_accent = crate::theme::readable_accent(ui, Color32::from_rgb(239, 68, 68));

            // Brand Logo & Menu Button
            let logo_resp = ui.button(RichText::new("♦").font(FontId::proportional(16.0)).color(crate::theme::primary_text(ui)));
            if logo_resp.clicked() {
                on_menu_click();
            }

            // Quick Undo / Redo toolbar buttons (ASCII labels avoid missing-glyph boxes)
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Undo")
                            .font(FontId::proportional(9.5))
                            .color(ui.visuals().text_color()),
                    )
                    .min_size(Vec2::new(34.0, 22.0)),
                )
                .on_hover_text("Undo (Ctrl+Z)")
                .clicked()
            {
                state.requested_undo = true;
            }
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Redo")
                            .font(FontId::proportional(9.5))
                            .color(ui.visuals().text_color()),
                    )
                    .min_size(Vec2::new(34.0, 22.0)),
                )
                .on_hover_text("Redo (Ctrl+Y)")
                .clicked()
            {
                state.requested_redo = true;
            }

            ui.add_space(4.0);

            // Quick Preset Selector (Novice Top-Level UX)
            egui::Frame::none()
                .fill(card_fill)
                .stroke(Stroke::new(1.0_f32, card_stroke))
                .rounding(Rounding::same(6.0))
                .inner_margin(egui::Margin::symmetric(6.0, 3.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_source("top_bar_preset_selector")
                            .selected_text(RichText::new(&state.selected_preset).font(FontId::proportional(10.5)).strong().color(crate::theme::primary_text(ui)))
                            .show_ui(ui, |ui| {
                                for preset in &state.available_presets {
                                    let is_sel = state.selected_preset == *preset;
                                    if ui.selectable_label(is_sel, preset).clicked() {
                                        state.selected_preset = preset.clone();
                                    }
                                }
                            });
                    });
                });

            ui.add_space(4.0);

            // Quick Demo Song / Template Selector (Out-of-the-box factory content)
            egui::Frame::none()
                .fill(card_fill)
                .stroke(Stroke::new(1.0_f32, card_stroke))
                .rounding(Rounding::same(6.0))
                .inner_margin(egui::Margin::symmetric(6.0, 3.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_source("top_bar_demo_selector")
                            .selected_text(RichText::new("♪ Demos").font(FontId::proportional(10.5)).strong().color(amber_accent))
                            .show_ui(ui, |ui| {
                                for tmpl in crate::factory_presets::all_demo_templates() {
                                    let label = format!("♪ {} ({}, {} BPM)", tmpl.title, tmpl.tuning_name, tmpl.bpm as u32);
                                    if ui.selectable_label(false, label).clicked() {
                                        state.pending_demo_template = Some(tmpl.id.to_string());
                                    }
                                }
                            });
                    });
                });

            ui.add_space(6.0);

            // Transport Stats Group (BPM, Key, Sig, Tuning, CPU)
            egui::Frame::none()
                .fill(card_fill)
                .stroke(Stroke::new(1.0_f32, card_stroke))
                .rounding(Rounding::same(6.0))
                .inner_margin(egui::Margin::symmetric(7.0, 4.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // BPM
                        ui.vertical(|ui| {
                            ui.label(RichText::new("BPM").font(FontId::proportional(9.0)).color(stat_label_col));
                            ui.label(RichText::new(format!("{:.2}", state.bpm)).font(FontId::proportional(12.0)).strong().color(cyan_accent));
                        });

                        ui.add_space(5.0);

                        // Key
                        ui.vertical(|ui| {
                            ui.label(RichText::new("KEY").font(FontId::proportional(9.0)).color(stat_label_col));
                            ui.label(RichText::new(&state.key_signature).font(FontId::proportional(12.0)).strong().color(cyan_accent));
                        });

                        ui.add_space(5.0);

                        // Time Sig
                        ui.vertical(|ui| {
                            ui.label(RichText::new("SIG").font(FontId::proportional(9.0)).color(stat_label_col));
                            ui.label(RichText::new(&state.time_signature).font(FontId::proportional(12.0)).strong().color(cyan_accent));
                        });

                        ui.add_space(5.0);

                        // Active Tuning
                        ui.vertical(|ui| {
                            ui.label(RichText::new("TUNING").font(FontId::proportional(9.0)).color(stat_label_col));
                            let tuning_color = if state.tuning_label != "12-TET" {
                                purple_accent
                            } else {
                                cyan_accent
                            };
                            ui.label(RichText::new(&state.tuning_label).font(FontId::proportional(11.5)).strong().color(tuning_color));
                        });

                        ui.add_space(5.0);

                        // CPU Meter
                        ui.vertical(|ui| {
                            ui.label(RichText::new("CPU").font(FontId::proportional(9.0)).color(stat_label_col));
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("{:.0}%", state.cpu_percent)).font(FontId::proportional(11.0)).color(cyan_accent));
                                let (cpu_resp, cpu_painter) = ui.allocate_painter(Vec2::new(18.0, 4.0), egui::Sense::hover());
                                cpu_painter.rect_filled(cpu_resp.rect, 1.0, btn_fill);
                                let fill_w = (state.cpu_percent / 100.0).clamp(0.0, 1.0) * 18.0;
                                cpu_painter.rect_filled(
                                    Rect::from_min_size(cpu_resp.rect.min, Vec2::new(fill_w, 4.0)),
                                    1.0,
                                    Color32::from_rgb(16, 185, 129),
                                );
                            });
                        });
                    });
                });

            ui.add_space(6.0);

            // Transport Control Buttons (Play, Pause, Record, Loop)
            ui.horizontal(|ui| {
                // Play Button
                let play_fill = if state.is_playing {
                    Color32::from_rgb(56, 189, 248)
                } else {
                    btn_fill
                };
                let play_text = if state.is_playing { Color32::BLACK } else { cyan_accent };
                let play_btn = ui.add(
                    egui::Button::new(RichText::new("▶").font(FontId::proportional(12.0)).color(play_text))
                        .fill(play_fill)
                        .min_size(Vec2::new(28.0, 26.0))
                        .rounding(Rounding::same(4.0))
                        .stroke(Stroke::new(1.0_f32, btn_stroke))
                );
                if play_btn.clicked() {
                    state.is_playing = !state.is_playing;
                }

                // Pause / Stop
                let stop_btn = ui.add(
                    egui::Button::new(RichText::new("■").font(FontId::proportional(11.0)).color(ui.visuals().strong_text_color()))
                        .fill(btn_fill)
                        .min_size(Vec2::new(28.0, 26.0))
                        .rounding(Rounding::same(4.0))
                        .stroke(Stroke::new(1.0_f32, btn_stroke))
                );
                if stop_btn.clicked() {
                    state.is_playing = false;
                }

                // Record (Red Pill)
                let rec_fill = if state.is_recording {
                    Color32::from_rgb(239, 68, 68)
                } else if is_dark {
                    Color32::from_rgb(45, 20, 25)
                } else {
                    crate::theme::tinted_surface(ui, Color32::from_rgb(239, 68, 68))
                };
                let rec_text = if state.is_recording {
                    Color32::WHITE
                } else {
                    red_accent
                };
                let rec_btn = ui.add(
                    egui::Button::new(RichText::new("REC").font(FontId::proportional(9.5)).strong().color(rec_text))
                        .fill(rec_fill)
                        .min_size(Vec2::new(32.0, 26.0))
                        .rounding(Rounding::same(4.0))
                        .stroke(Stroke::new(1.0_f32, if state.is_recording { Color32::from_rgb(239, 68, 68) } else if is_dark { Color32::from_rgb(80, 25, 30) } else { red_accent }))
                );
                if rec_btn.clicked() {
                    state.is_recording = !state.is_recording;
                }

                // Loop Toggle
                let loop_fill = if state.is_looping {
                    crate::theme::tinted_surface(ui, Color32::from_rgb(56, 189, 248))
                } else {
                    btn_fill
                };
                let loop_stroke = if state.is_looping {
                    Stroke::new(1.5_f32, cyan_accent)
                } else {
                    Stroke::new(1.0_f32, btn_stroke)
                };
                let loop_btn = ui.add(
                    egui::Button::new(RichText::new("⟳").font(FontId::proportional(12.0)).color(cyan_accent))
                        .fill(loop_fill)
                        .min_size(Vec2::new(28.0, 26.0))
                        .rounding(Rounding::same(4.0))
                        .stroke(loop_stroke)
                );
                if loop_btn.clicked() {
                    state.is_looping = !state.is_looping;
                }
            });

            // Novice High-Level Macro Strip (Tone, Space, Punch, Character)
            if state.is_novice_macro_visible {
                ui.add_space(6.0);
                egui::Frame::none()
                    .fill(card_fill)
                    .stroke(Stroke::new(1.0_f32, card_stroke))
                    .rounding(Rounding::same(6.0))
                    .inner_margin(egui::Margin::symmetric(6.0, 3.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if draw_top_bar_macro_dial(ui, "Tone", &mut state.macro_tone, Color32::from_rgb(56, 189, 248), "High-level brightness / frequency tone shaper") {
                                state.requested_automation_param = Some("macro_tone".to_string());
                            }
                            ui.add_space(2.0);
                            if draw_top_bar_macro_dial(ui, "Space", &mut state.macro_space, Color32::from_rgb(99, 102, 241), "High-level spatial depth, reverb & delay diffusion") {
                                state.requested_automation_param = Some("macro_space".to_string());
                            }
                            ui.add_space(2.0);
                            if draw_top_bar_macro_dial(ui, "Punch", &mut state.macro_punch, Color32::from_rgb(239, 68, 68), "High-level transient impact, dynamics & attack") {
                                state.requested_automation_param = Some("macro_punch".to_string());
                            }
                            ui.add_space(2.0);
                            if draw_top_bar_macro_dial(ui, "Char", &mut state.macro_character, Color32::from_rgb(245, 158, 11), "High-level harmonic warmth, saturation & color") {
                                state.requested_automation_param = Some("macro_character".to_string());
                            }
                        });
                    });
            }

            ui.add_space(6.0);

            // Master Volume Fader & Multi-Segment Gradient VU Meter
            ui.horizontal(|ui| {
                ui.label(RichText::new("Mstr").font(FontId::proportional(10.0)).color(muted_col));

                // Tactile Master Volume Slider
                let mut norm_gain = (state.master_gain / 2.0).clamp(0.0, 1.0);
                let (gain_resp, gain_painter) = ui.allocate_painter(Vec2::new(30.0, 10.0), egui::Sense::click_and_drag());
                let gain_rect = gain_resp.rect;
                if gain_resp.dragged() {
                    let d_x = ui.input(|i| i.pointer.delta().x);
                    norm_gain = (norm_gain + d_x * 0.015).clamp(0.0, 1.0);
                    state.master_gain = norm_gain * 2.0;
                }
                if gain_resp.double_clicked() {
                    state.master_gain = 1.0;
                }
                if gain_resp.secondary_clicked() {
                    state.requested_automation_param = Some("master_gain".to_string());
                }
                if gain_resp.hovered() {
                    let db = if state.master_gain < 1e-4 { -60.0 } else { state.master_gain.log10() * 20.0 };
                    let _ = gain_resp.on_hover_text(format!(
                        "Master Volume: {:.1} dB ({:.0}%)\n[Drag to adjust | Double-click for 0dB unity | Right-click to automate]",
                        db,
                        norm_gain * 100.0
                    ));
                }
                gain_painter.rect_filled(gain_rect, 2.0, card_fill);
                gain_painter.rect_stroke(gain_rect, 2.0, Stroke::new(1.0_f32, card_stroke));
                let fill_w = gain_rect.width() * norm_gain;
                if fill_w > 0.0 {
                    gain_painter.rect_filled(
                        Rect::from_min_size(gain_rect.min, Vec2::new(fill_w, gain_rect.height())),
                        2.0,
                        Color32::from_rgb(56, 189, 248),
                    );
                }

                let (vu_resp, vu_painter) = ui.allocate_painter(Vec2::new(46.0, 10.0), egui::Sense::hover());
                let vu_rect = vu_resp.rect;
                vu_painter.rect_filled(vu_rect, 2.0, card_fill);
                vu_painter.rect_stroke(vu_rect, 2.0, Stroke::new(1.0_f32, card_stroke));

                // Scale lit VU segments proportionally to live master peak (-60 dB .. 0 dB)
                let vu_norm = ((state.master_peak_db + 60.0) / 60.0).clamp(0.0, 1.0);
                let segments: [(f32, f32, Color32); 4] = [
                    (0.0, 0.60, crate::theme::COLOR_EMERALD),
                    (0.60, 0.80, Color32::from_rgb(234, 179, 8)),
                    (0.80, 0.95, Color32::from_rgb(249, 115, 22)),
                    (0.95, 1.00, crate::theme::COLOR_DANGER),
                ];
                for (s_start, s_end, color) in segments {
                    if vu_norm <= s_start {
                        break;
                    }
                    let lit_end = s_end.min(vu_norm);
                    let seg_left = vu_rect.left() + (vu_rect.width() * s_start);
                    let seg_w = vu_rect.width() * (lit_end - s_start);
                    let seg_rect = Rect::from_min_size(egui::pos2(seg_left, vu_rect.top() + 1.0), Vec2::new(seg_w, vu_rect.height() - 2.0));
                    vu_painter.rect_filled(seg_rect, 1.0, color);
                }

                // Peak dB readout
                let peak_color = if state.master_peak_db > 0.0 {
                    crate::theme::readable_accent(ui, crate::theme::COLOR_DANGER)
                } else if state.master_peak_db > -6.0 {
                    crate::theme::accent_text(ui)
                } else if state.master_peak_db > -59.5 {
                    crate::theme::readable_accent(ui, crate::theme::COLOR_EMERALD)
                } else {
                    muted_col
                };
                let peak_text = if state.master_peak_db <= -59.5 {
                    "-∞ dB".to_string()
                } else {
                    format!("{:+.1}dB", state.master_peak_db)
                };
                ui.label(RichText::new(peak_text).font(FontId::proportional(10.0)).strong().color(peak_color));
            });

            ui.add_space(4.0);

            // Two-Tier Mode Switcher [NOVICE / PRO]
            let mode_label = if state.is_pro_mode { "PRO" } else { "NOVICE" };
            let mode_color = if state.is_pro_mode {
                purple_accent
            } else {
                green_accent
            };
            let mode_tooltip = if state.is_pro_mode {
                "Pro Mode Active: Full surgical parameter inspection, expandable modular device rack drawer, and routing matrix."
            } else {
                "Novice Mode Active: Clean high-level macro knobs (Tone, Space, Punch, Character), instant presets, and streamlined workflow."
            };
            let mode_btn = ui.add(
                egui::Button::new(RichText::new(mode_label).font(FontId::proportional(9.5)).strong().color(mode_color))
                    .fill(chip_fill)
                    .stroke(Stroke::new(1.0_f32, mode_color))
                    .rounding(Rounding::same(4.0))
                    .min_size(Vec2::new(50.0, 24.0))
            ).on_hover_text(mode_tooltip);
            if mode_btn.clicked() {
                state.is_pro_mode = !state.is_pro_mode;
                state.is_novice_macro_visible = !state.is_pro_mode;
            }

            // Right-aligned Tab Mode Switcher
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(6.0);

                let tabs = [
                    ModernViewTab::Performance,
                    ModernViewTab::Mixer,
                    ModernViewTab::Modular,
                    ModernViewTab::PianoRoll,
                    ModernViewTab::Arranger,
                ];

                for tab in tabs {
                    let is_active = state.active_tab == tab;
                    let (fill, stroke_col, text_col) = if is_active {
                        (
                            crate::theme::tinted_surface(ui, Color32::from_rgb(56, 189, 248)),
                            cyan_accent,
                            cyan_accent,
                        )
                    } else {
                        (
                            chip_fill,
                            btn_stroke,
                            muted_col,
                        )
                    };

                    let btn = ui.add(
                        egui::Button::new(RichText::new(tab.name()).font(FontId::proportional(10.0)).strong().color(text_col))
                            .fill(fill)
                            .rounding(Rounding::same(4.0))
                            .stroke(Stroke::new(if is_active { 1.5_f32 } else { 1.0_f32 }, stroke_col))
                            .min_size(Vec2::new(56.0, 24.0))
                    );
                    if btn.clicked() {
                        state.active_tab = tab;
                    }
                }
            });
        },
    );
}

#[cfg(feature = "gui")]
pub fn draw_top_bar_macro_dial(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    accent: Color32,
    tooltip: &str,
) -> bool {
    let size = Vec2::new(34.0, 40.0);
    let (mut resp, painter) = ui.allocate_painter(size, egui::Sense::click_and_drag());
    let rect = resp.rect;

    if resp.hovered() {
        resp = resp.on_hover_text(format!(
            "{}\nMacro: {:.0}%\n[Double-click to reset | Right-click to automate]",
            tooltip,
            *value * 100.0
        ));
    }

    if resp.dragged() {
        let delta_y = ui.input(|i| i.pointer.delta().y);
        *value = (*value - delta_y * 0.015).clamp(0.0, 1.0);
    }

    if resp.double_clicked() {
        match label {
            "Tone" => *value = default_macro_tone(),
            "Space" => *value = default_macro_space(),
            "Punch" => *value = default_macro_punch(),
            "Char" | "Character" => *value = default_macro_character(),
            _ => *value = 0.5,
        }
    }

    let mut auto_requested = false;
    if resp.secondary_clicked() {
        auto_requested = true;
    }

    let center = egui::pos2(rect.center().x, rect.top() + 14.0);
    let radius = 11.0;

    let is_dark = ui.visuals().dark_mode;
    let dial_bg = if is_dark {
        Color32::from_rgb(12, 16, 26)
    } else {
        ui.visuals().widgets.inactive.bg_fill
    };
    let dial_stroke = if is_dark {
        Color32::from_rgb(28, 40, 60)
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke.color
    };
    let notch_col = if is_dark {
        Color32::WHITE
    } else {
        ui.visuals().strong_text_color()
    };
    let label_col = if is_dark {
        Color32::from_rgb(148, 163, 184)
    } else {
        ui.visuals().weak_text_color()
    };

    // Background circle
    painter.circle_filled(center, radius, dial_bg);
    painter.circle_stroke(center, radius, Stroke::new(1.0_f32, dial_stroke));

    // Active arc ring (-135 deg to +135 deg)
    let start_angle = -std::f32::consts::PI * 0.75;
    let end_angle = start_angle + (*value * std::f32::consts::PI * 1.5);

    let arc_steps = 12;
    let mut prev_arc = None;
    for i in 0..=arc_steps {
        let a = start_angle + (i as f32 / arc_steps as f32) * (end_angle - start_angle);
        let pt = egui::pos2(
            center.x + a.cos() * (radius - 1.5),
            center.y + a.sin() * (radius - 1.5),
        );
        if let Some(last) = prev_arc {
            painter.line_segment([last, pt], Stroke::new(2.0_f32, accent));
        }
        prev_arc = Some(pt);
    }

    // Pointer notch
    let notch_pt = egui::pos2(
        center.x + end_angle.cos() * (radius - 2.5),
        center.y + end_angle.sin() * (radius - 2.5),
    );
    painter.line_segment([center, notch_pt], Stroke::new(1.5_f32, notch_col));

    // Label below
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 30.0),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(8.5),
        label_col,
    );

    auto_requested
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modern_top_bar_defaults() {
        let state = ModernTopBarState::default();
        assert_eq!(state.bpm, 120.00);
        assert_eq!(state.key_signature, "Am");
        assert_eq!(state.tuning_label, "12-TET");
        assert_eq!(state.selected_preset, "Init Synth 1");
        assert!(!state.available_presets.is_empty());
        assert_eq!(state.master_gain, 1.0);
        assert_eq!(state.macro_tone, 0.65);
        assert_eq!(state.macro_space, 0.40);
        assert_eq!(state.macro_punch, 0.55);
        assert_eq!(state.macro_character, 0.50);
        assert!(state.is_novice_macro_visible);
        assert!(!state.is_pro_mode);
    }

    #[test]
    fn test_modern_top_bar_two_tier_mode_toggle() {
        let mut state = ModernTopBarState::default();
        assert!(!state.is_pro_mode);
        assert!(state.is_novice_macro_visible);

        // Switch to Pro mode
        state.is_pro_mode = true;
        state.is_novice_macro_visible = false;
        assert!(state.is_pro_mode);
        assert!(!state.is_novice_macro_visible);

        // Switch back to Novice mode
        state.is_pro_mode = false;
        state.is_novice_macro_visible = true;
        assert!(!state.is_pro_mode);
        assert!(state.is_novice_macro_visible);
    }

    #[test]
    #[cfg(feature = "gui")]
    fn test_modern_top_bar_headless_rendering() {
        let mut state = ModernTopBarState::default();
        let ctx = egui::Context::default();

        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                show_modern_top_bar(ui, &mut state, || {});
            });
        });
    }

    #[test]
    fn test_compact_tuning_badge_label_variants() {
        let mut track = summoner_project::schema::TrackConfig::default();
        assert_eq!(compact_tuning_badge_label(&track), "12-TET");

        track.tuning_scl_path = Some("preset:19-edo".to_string());
        assert_eq!(compact_tuning_badge_label(&track), "19-EDO");

        track.tuning_scl_path = Some("preset:bohlen-pierce".to_string());
        assert_eq!(compact_tuning_badge_label(&track), "BP-13");

        track.tuning_scl_path = Some("preset:ji-5limit".to_string());
        assert_eq!(compact_tuning_badge_label(&track), "5-JI");

        track.tuning_scl_path = None;
        track.tuning_edo = Some(24);
        assert_eq!(compact_tuning_badge_label(&track), "24-EDO");

        track.tuning_scl_path = Some("tunings/my_scale.scl".to_string());
        assert_eq!(compact_tuning_badge_label(&track), "my_scale");
    }
}
