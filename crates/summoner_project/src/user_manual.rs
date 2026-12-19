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

//! Step 1260: Comprehensive User Manual, In-App Searchable Help System,
//! and Interactive Step-by-Step Workflow Tutorials.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Functional taxonomy categories for user manual documentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HelpCategory {
    GettingStarted,
    RecordingAndAudio,
    ArrangingAndEditing,
    MidiAndSequencing,
    MixingAndEffects,
    InstrumentsAndSampling,
    ModularAndScripting,
    MasteringAndDelivery,
    ShortcutsAndWorkflows,
}

impl HelpCategory {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::GettingStarted => "Getting Started",
            Self::RecordingAndAudio => "Recording & Audio Tracking",
            Self::ArrangingAndEditing => "Arranging & Clip Editing",
            Self::MidiAndSequencing => "MIDI & Piano Roll",
            Self::MixingAndEffects => "Mixing & Signal Routing",
            Self::InstrumentsAndSampling => "Instruments & Sampling",
            Self::ModularAndScripting => "Modular Patching & Scripting",
            Self::MasteringAndDelivery => "Mastering & Delivery",
            Self::ShortcutsAndWorkflows => "Shortcuts & Productivity",
        }
    }
}

/// An individual help article / topic in the user manual.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpTopic {
    pub id: String,
    pub title: String,
    pub category: HelpCategory,
    pub keywords: Vec<String>,
    pub summary: String,
    pub content_markdown: String,
    pub keyboard_shortcut: Option<String>,
    pub related_topic_ids: Vec<String>,
}

impl HelpTopic {
    pub fn new(
        id: &str,
        title: &str,
        category: HelpCategory,
        summary: &str,
        content_markdown: &str,
    ) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            category,
            keywords: Vec::new(),
            summary: summary.to_string(),
            content_markdown: content_markdown.to_string(),
            keyboard_shortcut: None,
            related_topic_ids: Vec::new(),
        }
    }

    pub fn with_keywords(mut self, keywords: &[&str]) -> Self {
        self.keywords = keywords.iter().map(|k| k.to_string()).collect();
        self
    }

    pub fn with_shortcut(mut self, shortcut: &str) -> Self {
        self.keyboard_shortcut = Some(shortcut.to_string());
        self
    }

    pub fn with_related(mut self, related_ids: &[&str]) -> Self {
        self.related_topic_ids = related_ids.iter().map(|s| s.to_string()).collect();
        self
    }

    /// Computes keyword relevance score for a search term.
    pub fn match_score(&self, query: &str) -> usize {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return 0;
        }

        let mut score = 0;
        let title_lower = self.title.to_lowercase();
        if title_lower == q {
            score += 100;
        } else if title_lower.contains(&q) {
            score += 40;
        }

        for kw in &self.keywords {
            let kw_lower = kw.to_lowercase();
            if kw_lower == q {
                score += 50;
            } else if kw_lower.contains(&q) {
                score += 20;
            }
        }

        if self.summary.to_lowercase().contains(&q) {
            score += 15;
        }

        if self.content_markdown.to_lowercase().contains(&q) {
            score += 5;
        }

        score
    }
}

/// A discrete step in an interactive walkthrough tutorial.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TutorialStep {
    pub step_number: usize,
    pub title: String,
    pub instruction: String,
    pub target_ui_element: String,
    pub action_hint: String,
    pub keyboard_shortcut: Option<String>,
}

/// Interactive guided workflow tutorial.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowTutorial {
    pub id: String,
    pub title: String,
    pub description: String,
    pub difficulty: String,
    pub estimated_minutes: u32,
    pub steps: Vec<TutorialStep>,
}

impl WorkflowTutorial {
    pub fn new(
        id: &str,
        title: &str,
        description: &str,
        difficulty: &str,
        estimated_minutes: u32,
    ) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            description: description.to_string(),
            difficulty: difficulty.to_string(),
            estimated_minutes,
            steps: Vec::new(),
        }
    }

    pub fn add_step(
        mut self,
        title: &str,
        instruction: &str,
        target_ui: &str,
        hint: &str,
        shortcut: Option<&str>,
    ) -> Self {
        let step_number = self.steps.len() + 1;
        self.steps.push(TutorialStep {
            step_number,
            title: title.to_string(),
            instruction: instruction.to_string(),
            target_ui_element: target_ui.to_string(),
            action_hint: hint.to_string(),
            keyboard_shortcut: shortcut.map(|s| s.to_string()),
        });
        self
    }
}

/// Central User Manual and Documentation Engine.
#[derive(Debug, Clone)]
pub struct UserManual {
    topics: HashMap<String, HelpTopic>,
    tutorials: HashMap<String, WorkflowTutorial>,
}

impl Default for UserManual {
    fn default() -> Self {
        let mut manual = Self {
            topics: HashMap::new(),
            tutorials: HashMap::new(),
        };
        manual.load_default_manual();
        manual
    }
}

impl UserManual {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_topic(&mut self, topic: HelpTopic) {
        self.topics.insert(topic.id.clone(), topic);
    }

    pub fn insert_tutorial(&mut self, tutorial: WorkflowTutorial) {
        self.tutorials.insert(tutorial.id.clone(), tutorial);
    }

    pub fn get_topic(&self, id: &str) -> Option<&HelpTopic> {
        self.topics.get(id)
    }

    pub fn get_tutorial(&self, id: &str) -> Option<&WorkflowTutorial> {
        self.tutorials.get(id)
    }

    pub fn all_topics(&self) -> Vec<&HelpTopic> {
        self.topics.values().collect()
    }

    pub fn all_tutorials(&self) -> Vec<&WorkflowTutorial> {
        self.tutorials.values().collect()
    }

    /// Search documentation topics by natural language keywords or title fragments.
    pub fn search(&self, query: &str) -> Vec<&HelpTopic> {
        let mut scored: Vec<(&HelpTopic, usize)> = self
            .topics
            .values()
            .map(|t| (t, t.match_score(query)))
            .filter(|(_, score)| *score > 0)
            .collect();

        scored.sort_by_key(|b| std::cmp::Reverse(b.1));
        scored.into_iter().map(|(t, _)| t).collect()
    }

    /// Compiles all manual topics into a single cohesive Markdown document.
    pub fn generate_full_markdown_manual(&self) -> String {
        let mut md = String::new();
        md.push_str("# Summoner DAW -- Comprehensive User Manual\n\n");
        md.push_str(
            "Welcome to Summoner, the deterministic, headless-first digital audio workstation.\n\n",
        );
        md.push_str("## Table of Contents\n\n");

        let categories = [
            HelpCategory::GettingStarted,
            HelpCategory::RecordingAndAudio,
            HelpCategory::ArrangingAndEditing,
            HelpCategory::MidiAndSequencing,
            HelpCategory::MixingAndEffects,
            HelpCategory::InstrumentsAndSampling,
            HelpCategory::ModularAndScripting,
            HelpCategory::MasteringAndDelivery,
            HelpCategory::ShortcutsAndWorkflows,
        ];

        for cat in &categories {
            let mut cat_topics: Vec<&HelpTopic> = self
                .topics
                .values()
                .filter(|t| t.category == *cat)
                .collect();
            cat_topics.sort_by(|a, b| a.title.cmp(&b.title));

            if !cat_topics.is_empty() {
                md.push_str(&format!("### {}\n", cat.display_name()));
                for topic in &cat_topics {
                    md.push_str(&format!("- [{}]({})\n", topic.title, topic.id));
                }
                md.push('\n');
            }
        }

        md.push_str("## Articles\n\n");
        for cat in &categories {
            let mut cat_topics: Vec<&HelpTopic> = self
                .topics
                .values()
                .filter(|t| t.category == *cat)
                .collect();
            cat_topics.sort_by(|a, b| a.title.cmp(&b.title));

            for topic in cat_topics {
                md.push_str(&format!("### {}\n\n", topic.title));
                md.push_str(&format!(
                    "*Category: {}*\n\n",
                    topic.category.display_name()
                ));
                if let Some(ref sc) = topic.keyboard_shortcut {
                    md.push_str(&format!("**Keyboard Shortcut:** `{}`\n\n", sc));
                }
                md.push_str(&format!("{}\n\n", topic.content_markdown));
                md.push_str("---\n\n");
            }
        }

        md
    }

    /// Populates factory manual content covering complete real-world DAW workflows.
    fn load_default_manual(&mut self) {
        // Topic 1: Audio Recording
        let t_rec = HelpTopic::new(
            "audio_recording",
            "Multi-Track Audio Recording & Low-Latency Monitoring",
            HelpCategory::RecordingAndAudio,
            "How to arm audio tracks, select inputs, configure hardware buffer sizes, and punch in.",
            "Summoner supports zero-latency direct audio recording from ASIO, CoreAudio, ALSA, and PipeWire drivers.\n\n\
            1. Create an Audio Track (`Ctrl+T` / `Cmd+T`).\n\
            2. Choose your hardware input channel from the Track Inspector.\n\
            3. Enable the **Arm** button (`R`).\n\
            4. Enable pre-roll count-in in the Transport bar.\n\
            5. Press `Space` to start recording. To punch in on the fly, press `R` during playback.",
        )
        .with_keywords(&["record", "audio", "mic", "latency", "arm", "punch in"])
        .with_shortcut("R")
        .with_related(&["buffer_size", "comping"]);
        self.insert_topic(t_rec);

        // Topic 2: Slip and Crossfade Editing
        let t_edit = HelpTopic::new(
            "clip_editing",
            "Arranger Clip Editing: Split, Trim, Slip, and Crossfades",
            HelpCategory::ArrangingAndEditing,
            "Non-destructive clip arrangement with equal-power crossfades and transient slip editing.",
            "Clips in the arranger are non-destructive viewports into underlying audio buffers.\n\n\
            - **Split at Playhead:** Press `S` to divide the selected clip at the current playhead position.\n\
            - **Slip Editing:** Hold `Alt` and drag inside a clip to slip the audio without moving the clip boundaries.\n\
            - **Equal-Power Crossfades:** Overlap two adjacent clips to automatically create an equal-power 3dB cosine crossfade.\n\
            - **Ripple Edit:** Toggle Ripple Mode to slide all subsequent clips when deleting or inserting time.",
        )
        .with_keywords(&["split", "trim", "slip", "crossfade", "fade", "ripple", "slice"])
        .with_shortcut("S")
        .with_related(&["audio_recording", "tempo_warp"]);
        self.insert_topic(t_edit);

        // Topic 3: MIDI Piano Roll
        let t_midi = HelpTopic::new(
            "piano_roll",
            "Expressive MIDI Piano Roll & CC Automation",
            HelpCategory::MidiAndSequencing,
            "Note entry, velocity scaling, MIDI CC curves, microtonal tuning, and chord stamp tools.",
            "The Piano Roll offers per-note articulation and CC automation.\n\n\
            - Double-click in the MIDI track to insert or open a MIDI clip.\n\
            - Use the Pencil Tool (`P`) to click and drag note placements.\n\
            - Quantize selected notes to the active grid using `Q`.\n\
            - Switch between velocity lanes, pitch bend, and modulation CCs below the key bed.",
        )
        .with_keywords(&["midi", "piano roll", "velocity", "quantize", "cc", "automation"])
        .with_shortcut("Q")
        .with_related(&["clip_editing", "stock_synths"]);
        self.insert_topic(t_midi);

        // Topic 4: Mixing and Sidechain Routing
        let t_mix = HelpTopic::new(
            "mixer_sidechain",
            "Bus Groups, VCA Faders, and Sidechain Compression",
            HelpCategory::MixingAndEffects,
            "Routing signals to sub-mixes, setting up ducking compressors, and managing delay compensation.",
            "Summoner's mixer engine features automatic whole-graph Plugin Delay Compensation (PDC).\n\n\
            - **Bus Tracks:** Create a Bus Track (`Tracks` menu -> `New Bus Track`) and assign individual track outputs to it.\n\
            - **Sidechain Ducking:** Add a compressor to your bass track. In the Sidechain Source selector, choose your Kick drum track.\n\
            - **VCA Groups:** Control relative fader levels across multiple tracks without altering their audio routing.",
        )
        .with_keywords(&["mixer", "sidechain", "compressor", "ducking", "vca", "bus", "sends"])
        .with_shortcut("M")
        .with_related(&["immersive_downmix", "metering"]);
        self.insert_topic(t_mix);

        // Topic 5: Immersive & ADM BWF Export
        let t_surround = HelpTopic::new(
            "immersive_mastering",
            "Immersive Audio (5.1 & Dolby Atmos) & ADM BWF Export",
            HelpCategory::MasteringAndDelivery,
            "Spatial multichannel panning, bus downmixing matrices, and ITU-R BS.2076 ADM BWF metadata export.",
            "Summoner provides full spatial surround and immersive audio capabilities.\n\n\
            - Route tracks to 5.1, 7.1, or Atmos bed format.\n\
            - The built-in Multichannel Downmixer allows real-time fold-down preview to stereo with Lo/Ro and Lt/Rt matrix profiles.\n\
            - Export your session as a Broadcast Wave Format (BWF) WAV file embedding full ITU-R BS.2076 ADM XML metadata.",
        )
        .with_keywords(&["surround", "5.1", "atmos", "adm", "bwf", "downmix", "spatial", "loudness"])
        .with_related(&["mixer_sidechain", "clip_editing"]);
        self.insert_topic(t_surround);

        // Topic 6: Modular Cable Patching
        let t_modular = HelpTopic::new(
            "modular_patching",
            "Rear-Panel CV/Gate Patching & Live DSP Scripting",
            HelpCategory::ModularAndScripting,
            "Connecting control voltages, custom Lua scripts, and JIT-compiled Faust code nodes.",
            "Press `Tab` to flip the device rack and access the modular patching canvas.\n\n\
            - Drag virtual patch cables between CV LFO outputs and filter cutoff inputs.\n\
            - Insert a **Lua Script Node** to implement custom MIDI processors or parameter modulators.\n\
            - Insert a **Code Node** to write real-time Faust DSP algorithms that compile instantly without restarting.",
        )
        .with_keywords(&["modular", "patch", "cv", "gate", "lua", "script", "gen", "faust"])
        .with_shortcut("Tab")
        .with_related(&["piano_roll", "mixer_sidechain"]);
        self.insert_topic(t_modular);

        // Topic 7: Open Sample Packs (.spack) & External Sample Libraries
        let t_packs = HelpTopic::new(
            "sample_packs",
            "Open Sample Packs (.spack) & External Libraries",
            HelpCategory::InstrumentsAndSampling,
            "Install open-licensed .spack drum libraries, mount your own sample folders, and reference them in songs without copying audio.",
            "Summoner loads open `.spack` sample packs and external sample folders directly by reference — never extracting archives to disk or copying audio into your song folders.\n\n\
            ### Installing Official Drum Packs\n\
            - List installed & downloadable packs: `summon pack list`\n\
            - Install a pack (auto-verifies BLAKE3 hash): `summon pack install virtuosity-drums`\n\
            - Install all official packs: `summon pack install --all`\n\
            - Inspect a pack's license, attribution, presets & SFZ maps: `summon pack inspect virtuosity-drums`\n\
            - Verify a local `.spack` archive: `summon pack verify <path.spack>`\n\n\
            ### Drop-In Pack Folders (Auto-Discovered)\n\
            - **Windows:** `%LOCALAPPDATA%\\Summoner\\packs\\`\n\
            - **macOS:** `~/Library/Application Support/Summoner/packs/`\n\
            - **Linux:** `~/.local/share/summoner/packs/` (or `$XDG_DATA_HOME/summoner/packs/`)\n\
            - **Custom Override:** Set `SUMMONER_PACKS_DIR=/path/to/packs` (or place packs in `./local/packs/`)\n\n\
            ### Mounting Your Own External Sample Folders (Zero Copying)\n\
            - Mount any WAV/FLAC/AIFF/OGG/MP3 folder or `.dslibrary`/`.zip` archive:\n\
              `summon pack mount my_drums \"/path/to/your/samples\"`\n\
            - View configured mounts: `summon pack mounts`\n\n\
            ### Using External URIs in Songs\n\
            - **Installed `.spack` kit preset:** `instrument_preset = \"pack://virtuosity-drums/presets/virtuosity_drums_studio.preset.toml\"`\n\
            - **Mounted folder sample:** `file_path = \"lib://my_drums/kicks/kick_01.wav\"`\n\
            - **Direct archive entry:** `file_path = \"D:/Packs/custom.spack#samples/snare.flac\"`\n\n\
            Every official `.spack` is a standard unencrypted ZIP storing lossless FLAC audio plus `PACK.toml`, verbatim `LICENSE` (`CC0-1.0`, `CC-BY-4.0`, or `CC-BY-SA-3.0`), and `ATTRIBUTION.md`. See `docs/SAMPLE_PACKS.md` for full details.",
        )
        .with_keywords(&[
            "sample pack",
            "spack",
            "pack",
            "drums",
            "external",
            "library",
            "mount",
            "pack://",
            "lib://",
            "sfz",
            "flac",
            "install",
            "license",
            "attribution",
        ])
        .with_related(&["piano_roll", "clip_editing"]);
        self.insert_topic(t_packs);

        // Walkthrough Tutorials
        let tut_first_track = WorkflowTutorial::new(
            "tut_first_track",
            "Recording Your First Multi-Track Audio Session",
            "Step-by-step walkthrough from audio interface setup to your first recorded vocal or instrument take.",
            "Beginner",
            10,
        )
        .add_step(
            "Configure Audio Hardware",
            "Open Preferences (`Ctrl+,`), select Audio Device, and verify input/output channel mapping.",
            "dialog.preferences.audio",
            "Select ASIO or CoreAudio driver with 256 frame buffer size.",
            Some("Ctrl+,"),
        )
        .add_step(
            "Add Audio Track",
            "Create a new Audio Track and name it 'Lead Vocal'.",
            "arranger.add_track",
            "Press Ctrl+T or click the '+' icon in the track header list.",
            Some("Ctrl+T"),
        )
        .add_step(
            "Arm and Set Input",
            "Select hardware Input 1 and enable the Record Arm button (red circle).",
            "track.arm_button",
            "Sing or play your instrument to confirm healthy green/yellow peak levels (-18 to -12 dBFS).",
            Some("R"),
        )
        .add_step(
            "Enable Metronome & Count-In",
            "Turn on the Metronome click and set a 1-bar pre-roll count-in.",
            "transport.metronome",
            "Click the metronome icon in the top transport bar or press Ctrl+Shift+M.",
            Some("Ctrl+Shift+M"),
        )
        .add_step(
            "Record & Play Back",
            "Hit Space or the Record button to begin recording. Press Space when finished to review your waveform.",
            "transport.record",
            "Press Space to stop, then Zero ('0') to return playhead to start and listen back.",
            Some("Space"),
        );
        self.insert_tutorial(tut_first_track);

        let tut_sidechain = WorkflowTutorial::new(
            "tut_sidechain_ducking",
            "Sidechain Compression & Dynamic Ducking",
            "Learn how to create pumping basslines by sidechaining the bass compressor to the kick drum.",
            "Intermediate",
            8,
        )
        .add_step(
            "Create Kick and Bass Tracks",
            "Ensure you have a Kick Drum track and a Bass track in your arrangement.",
            "arranger.tracks",
            "Use the Synthwave or EDM template for instant setup.",
            None,
        )
        .add_step(
            "Insert Compressor on Bass",
            "Drag the Master Compressor DSP node onto the Bass track rack.",
            "device_rack.insert",
            "Double-click Compressor in the content browser.",
            None,
        )
        .add_step(
            "Assign Sidechain Source",
            "In the Compressor inspector, select 'Kick Drum' as the External Sidechain Source.",
            "compressor.sidechain_source",
            "Set Sidechain Mode to 'Peak' with 15ms release time.",
            None,
        )
        .add_step(
            "Dial Ratio & Threshold",
            "Lower the threshold until 4-6 dB of gain reduction occurs on each kick hit.",
            "compressor.threshold",
            "Listen to how the bass automatically ducks out of the kick's fundamental frequency.",
            None,
        );
        self.insert_tutorial(tut_sidechain);

        let tut_packs = WorkflowTutorial::new(
            "tut_sample_packs",
            "Installing & Using External Sample Packs (.spack)",
            "Download open-licensed drum libraries or mount your own sample folders without copying audio into projects.",
            "Beginner",
            5,
        )
        .add_step(
            "Check Available & Installed Packs",
            "Run `summon pack list` in a terminal to view installed packs and the official catalog in `packs/registry.toml`.",
            "cli.pack_list",
            "Packs live in %LOCALAPPDATA%\\Summoner\\packs (Windows), ~/Library/Application Support/Summoner/packs (macOS), or ~/.local/share/summoner/packs (Linux).",
            None,
        )
        .add_step(
            "Install a Pack or Drop In a .spack File",
            "Run `summon pack install virtuosity-drums` (or `--all`) — or drop any `.spack` archive into your packs folder.",
            "cli.pack_install",
            "Summoner verifies the BLAKE3 checksum, LICENSE, and ATTRIBUTION.md automatically.",
            None,
        )
        .add_step(
            "Mount Your Own Sample Library Folder",
            "Run `summon pack mount my_drums \"/path/to/samples\"` to link existing WAV/FLAC/SFZ folders as `lib://my_drums/...` without copying files.",
            "cli.pack_mount",
            "Mounts are saved in mounts.toml and can also be declared per-project via [[library_mounts]].",
            None,
        )
        .add_step(
            "Reference a Kit or Sample in a Song",
            "Set `instrument_preset = \"pack://virtuosity-drums/presets/virtuosity_drums_studio.preset.toml\"` on a track (or `file_path = \"lib://my_drums/kick.wav\"` on an audio clip).",
            "track.instrument_preset",
            "Audio is decoded directly from the .spack archive into memory with zero extraction to disk.",
            None,
        );
        self.insert_tutorial(tut_packs);

        // Topic 8: Voice-Led Progression Generator & Microtonal Tuning Presets
        let t_harmony = HelpTopic::new(
            "harmony_gen_prog",
            "Harmony Generator (Gen Prog) & Microtonal Tuning Bank",
            HelpCategory::MidiAndSequencing,
            "Generate voice-led chord progressions directly into the Piano Roll and switch between built-in .scl and N-EDO tuning systems.",
            "Summoner treats harmony and microtonal tuning as first-class primitives across the GUI and CLI.\n\n\
            ### Piano Roll Progression Generator (`Gen Prog`)\n\
            - Open the Piano Roll and locate the `Chords:` strip.\n\
            - Click **Gen Prog** to pick a style (`IDM Modal`, `Dark Techno`, `Neo-Soul`, `Cinematic Dorian`, or `Bohlen-Pierce Alien`).\n\
            - Apply the generated voice-led progression directly to the transport and chord track.\n\
            - Headless equivalent: `summon harmonize`.\n\n\
            ### Microtonal Tuning Presets\n\
            - Switch between 12-EDO, 19-EDO, 31-EDO, Bohlen-Pierce, and custom `.scl` Scala files.\n\
            - Inspect tuning ratios and intervals from the CLI with `summon tuning-info`.",
        )
        .with_keywords(&[
            "harmony",
            "gen prog",
            "progression",
            "chord",
            "voice leading",
            "tuning",
            "scala",
            "scl",
            "edo",
            "bohlen-pierce",
            "microtonal",
            "harmonize",
        ])
        .with_related(&["piano_roll", "modular_patching"]);
        self.insert_topic(t_harmony);

        // Topic 9: Automation Per-Node Targeting, Beat Timestamps & Bezier Curves
        let t_auto = HelpTopic::new(
            "automation_curves",
            "Automation Node Targeting, Beat Timestamps & Bezier Curves",
            HelpCategory::MixingAndEffects,
            "Automate individual DSP nodes in a chain independently using beat-aligned breakpoints and shaped curves.",
            "Automation lanes support precise per-node targeting and expressive curves in both TOML sessions and real-time playback.\n\n\
            ### Targeting a Specific Node\n\
            - Set `node_idx = 0` (or prefix `param_id = \"node.1.cutoff\"`) to sweep one device independently of other devices on the same track.\n\
            - Leave `node_idx` unset to broadcast legacy parameter automation across all nodes on the track.\n\n\
            ### Beat-Aligned Breakpoints & Curves\n\
            - Events accept either `beat` (tempo-relative) or `frame` (sample-exact) timestamps.\n\
            - Supported curve types include `Linear`, `Step`, `Exponential`, `Logarithmic`, `SCurve`, and cubic `Bezier` (`bezier = [c1, c2]`).",
        )
        .with_keywords(&[
            "automation",
            "node_idx",
            "bezier",
            "curve",
            "beat",
            "breakpoint",
            "envelope",
            "parameter",
            "sweep",
        ])
        .with_shortcut("Shift+R")
        .with_related(&["mixer_sidechain", "modular_patching"]);
        self.insert_topic(t_auto);

        // Topic 10: Spectral, Formant & 8-Band Mastering DSP
        let t_master = HelpTopic::new(
            "spectral_formant_mastering",
            "Spectral Freeze, Formant Morphing & 8-Band LR4 Mastering",
            HelpCategory::MasteringAndDelivery,
            "Shape textures with SpectralFreezeNode and FormantMorphFilterNode, and master with the 8-band LR4 MultibandCompressorNode.",
            "Summoner includes zero-allocation spectral, vocal-tract, and mastering processors.\n\n\
            ### Creative Spectral & Formant DSP\n\
            - `SpectralFreezeNode`: Capture and sustain spectral snapshots with `freeze`, `shimmer_semitones`, `blur`, and `mix`.\n\
            - `FormantMorphFilterNode`: 3-band parallel biquad vocal-tract resonator with `vowel_morph`, `formant_shift`, `resonance`, and `mix`.\n\
            - `TapeSaturationNode`: Hysteresis tape saturation fixed to eliminate high-frequency AC bias buzz.\n\n\
            ### 8-Band LR4 Multiband Dynamics & Maximizer\n\
            - `MultibandCompressor8Node`: Zero-allocation 8-band Linkwitz-Riley (LR4) crossover compressor with an integrated `TruePeakLimiter` brickwall ceiling (alongside the lightweight 3-band `MultibandCompressorNode`).\n\
            - Export finished stems and masters with `summon render-wav --stems <DIR>` or `Ctrl+Shift+E`.",
        )
        .with_keywords(&[
            "spectral",
            "freeze",
            "formant",
            "vowel",
            "multiband",
            "lr4",
            "8-band",
            "limiter",
            "true peak",
            "tape",
            "mastering",
        ])
        .with_shortcut("Ctrl+Shift+E")
        .with_related(&["mixer_sidechain", "immersive_mastering"]);
        self.insert_topic(t_master);

        // Topic 11: Physical-Modeling Instruments & Procedural Drum Kits
        let t_phys = HelpTopic::new(
            "physical_modeling_drums",
            "Physical-Modeling Instruments & Procedural Drum Kits",
            HelpCategory::InstrumentsAndSampling,
            "Explore 22 literature-grounded physical models, true-stereo reverb, MIDI-gated VocalTractNode, and 5 built-in drum kits.",
            "Every acoustic instrument model runs deterministically with zero heap allocation on the audio thread.\n\n\
            ### Upgraded Physical Models\n\
            - **Keys:** `ConcertGrandPiano`, `ElectricPianoNode` (Rhodes Mk I), and `Clavinet` (Hohner D6 dual-coil pickups with auto-wah).\n\
            - **Strings & Plucked:** `BowedString`, `PluckedStringNode`, `CommutedPluckedString`, `SitarNode`, `Koto`, and `HurdyGurdy`.\n\
            - **Glass, Organs & Winds:** `GlassArmonica`, `PipeOrgan`, `TonewheelOrgan`, `FreeReed` (accordion/bandoneon), `Shakuhachi`, `WoodwindJet` (pure self-excited cubic air-jet waveguide), `ReedWoodwindNode` (`Clarinet`, `Saxophone`, `Oboe`, `Bassoon`), `WaveguideBrass` (self-excited lip valve + passive horn bell reflection), and MIDI-gated `VocalTractNode`.\n\
            - **Percussion & Space:** `StruckIdiophoneResonatorNode`, `PercussionMembraneNode`, `ModalSynthesisNode`, `WaveguideMeshNode`, and `ReverbTrueStereo` (all 22/22 core physical-model nodes feature DC-clean calibrated gain staging, zero clipping, and zero-alloc early-reflection stereo room width).\n\
            - **Microtonal Tuning & Verified Presets:** 38 pitched synth, sampler, organ, tracker, vocal, granular, spectral, molecular, and physical-model engines honor per-track `tuning_edo` and `tuning_root_hz` via `ProcessContext::note_to_hz` (preserving Railsback stretch on `ConcertGrandPianoNode`, gear-ratio offsets on `TonewheelOrganNode`, continuous chanterelle tangents on `HurdyGurdy`, quartz bowls on `GlassArmonica`, and dual-segment waveguides on `Koto`). All 47/47 factory presets resolve to authentic DSP engines.\n\n\
            ### Procedural Factory Drum Kits (`DrumMachineDevice`)\n\
            - Select via `kit = 0..=4`: `0` TR-808, `1` TR-909, `2` IDM Glitch, `3` Gabber Overdrive, `4` Acoustic Studio.\n\
            - For multi-velocity recorded drums, install open `.spack` kits via `summon pack install virtuosity-drums`.",
        )
        .with_keywords(&[
            "physical modeling",
            "piano",
            "rhodes",
            "clavinet",
            "bowed",
            "sitar",
            "koto",
            "organ",
            "shakuhachi",
            "clarinet",
            "saxophone",
            "oboe",
            "bassoon",
            "brass",
            "flute",
            "vocal tract",
            "reverb",
            "drum kit",
            "808",
            "909",
            "acoustic studio",
        ])
        .with_related(&["sample_packs", "piano_roll"]);
        self.insert_topic(t_phys);

        // Topic 12: Master Inserts, Parameter Locks, Macro Fan-Out & Vocoder Routing
        let t_power = HelpTopic::new(
            "power_routing_macros",
            "Master Inserts, Parameter Locks, Macro Fan-Out & Vocoder Sidechain",
            HelpCategory::MixingAndEffects,
            "Use master_nodes inserts, Elektron-style step param_locks, multi-target macro_bindings, audio-rate Vocoder carrier routing, and live tuning morphing.",
            "Summoner exposes deterministic, zero-allocation routing and modulation controls identically offline and live.\n\n\
            ### Master Bus Inserts (`master_nodes`)\n\
            - Add `[[master_nodes]]` entries to your session TOML—or click **`Master FX ({n})`** in the **Console Mixer** top toolbar or Master bus strip—to process the summed stereo master bus through nodes like `CompressorNode` (`StereoCompressorNode`), `MultibandCompressor8Node`, `TruePeakLimiter`, `TapeSaturationNode`, `TubeSaturationNode`, and `FilterLadder`.\n\n\
            ### Per-Step Parameter Locks (`param_locks`)\n\
            - Attach a `param_locks` map (e.g. `{ freq = 880.0, cutoff = 1800.0 }`) to any `TrackerStepConfig`. Locks emit `SetParam` right after `NoteOn`/tuning on the step trigger frame.\n\
            - In the **Piano Roll / Step Grid**, locked steps show amber `FX:{n}` badges and `P` markers; expand **`Tracker FX & Param Locks`** to edit `fx.vol`, `fx.glide`, `fx.offset`, `fx.arp`, or clear all locks.\n\n\
            ### Multi-Target Macro Fan-Out (`macro_bindings`)\n\
            - Define `[[macro_bindings]]` with `name`, default `value` (`0.0..=1.0`), and `targets` (`track_id`, `node_idx`, `param_id`, `min`, `max`, `inverted`) to drive multiple tracks and parameters from one `macro.<name>` lane. Open **`Macros ({n})`** in the **Console Mixer** top toolbar to edit bindings live.\n\n\
            ### Vocoder Dual-Input Sidechain, Modulation Links & Dynamic Tuning Morphing\n\
            - Set `route_to_aux_input = true` on a `SidechainRouteConfig`—or tick **`Aux Input (Vocoder)`** in the **Sidechain Matrix** view—to feed a source track into a destination track's auxiliary input (`in[1]`, such as `VocoderNode`'s external carrier) instead of gain ducking.\n\
            - Define `[[modulation_links]]` (`ModulationLinkConfig` with `source_track_id`, `dest_track_id`, `dest_node_idx`, `param_id`, `min`, `max`, `attack_ms`, `release_ms`, `depth`, `inverted`, `mode` = `EnvelopeFollower` | `BipolarAudio` | `UnipolarPositive`)—or click **`Mod Links ({n})`** in the **Console Mixer** top toolbar—to drive parameters continuously at control rate (zero RT allocation).\n\
            - Automate `track.tuning_edo` and `track.tuning_root_hz` to morph microtonal divisions (e.g. `12` -> `19`-EDO) and concert pitch (`440` -> `432` Hz) mid-song across bars.\n\n\
            ### Tracker Effect Commands & Track Voice Modes\n\
            - Step `param_locks` support classic tracker commands: `fx.vol` (`Cxx` velocity multiplier `0.0..=2.0`), `fx.arp` (`0xy` 50 Hz 3-note chip arp in active EDO), `fx.glide` (`3xx` exponential portamento in ms), and `fx.offset` (`9xx` `0.0..=0.999` sample start offset targeted exclusively to sampler nodes).\n\
            - Set `voice_mode` on any track—or toggle **`Voices: Poly | Mono | Legato`** in the **Modern Inspector**—to `Poly` (default), `Mono` (choke overlapping notes before retrigger), or `Legato` (retune active voice via `SetParam id=0` without retriggering envelopes).\n\n\
            ### Automatable FX, Granular/Resonators, GenCode & Offline Co-Producer\n\
            - Zero-alloc `SetParam` automation and aliases cover `GranularCloudNode`, `PlateTank`, `SpringLattice`, `GenCodeNode` (`p1`..`p8`), studio/mastering FX (`TapeSaturationNode`, `TubeSaturationNode`, `ConsoleEmulationNode`, `TruePeakLimiter`, `RotarySpeakerNode`, `SpatialRoomNode`, `MultibandDynamicsProcessor`, `AutoWah`), `AutoTuneNode`, `SpectralResynthesisEngine`, `neural_dsp`/`ai_mixing`, all 15 `zero_gravity_fluid` nodes, 4 `quantum_audio` nodes, and 3D spatial panners (`pos_x`, `pos_y`, `pos_z`).\n\
            - Open **AI Co-Producer** (works fully offline with no API key) for live project-aware advice via quick-prompt chips (`Audit Mix`, `Harmony & Tuning`, `Routing & Macros`, `Arrangement Ideas`).",
        )
        .with_keywords(&[
            "master_nodes",
            "master insert",
            "param_locks",
            "parameter lock",
            "macro",
            "macro_bindings",
            "fan-out",
            "vocoder",
            "carrier",
            "route_to_aux_input",
            "tuning_edo",
            "tuning_root_hz",
            "modulation_links",
            "envelope follower",
            "fx.arp",
            "fx.glide",
            "fx.vol",
            "fx.offset",
            "voice_mode",
            "legato",
            "mono",
        ])
        .with_related(&["automation_curves", "mixer_sidechain", "harmony_gen_prog"]);
        self.insert_topic(t_power);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_manual_initialization_and_topics() {
        let manual = UserManual::new();
        assert!(manual.all_topics().len() >= 6);
        assert!(manual.all_tutorials().len() >= 2);

        let rec_topic = manual.get_topic("audio_recording").unwrap();
        assert_eq!(rec_topic.category, HelpCategory::RecordingAndAudio);
        assert_eq!(rec_topic.keyboard_shortcut, Some("R".to_string()));
    }

    #[test]
    fn test_search_scoring_relevance() {
        let manual = UserManual::new();

        // Exact keyword match
        let results = manual.search("crossfade");
        assert!(!results.is_empty());
        assert_eq!(results[0].id, "clip_editing");

        // Surround search
        let surround_results = manual.search("atmos");
        assert!(!surround_results.is_empty());
        assert_eq!(surround_results[0].id, "immersive_mastering");

        // Empty search returns nothing
        assert!(manual.search("").is_empty());

        // Sample pack search finds the .spack guide & walkthrough tutorial
        let pack_results = manual.search("spack");
        assert!(!pack_results.is_empty());
        assert_eq!(pack_results[0].id, "sample_packs");
        assert!(manual.get_tutorial("tut_sample_packs").is_some());
    }

    #[test]
    fn test_tutorial_steps_sequence() {
        let manual = UserManual::new();
        let tut = manual.get_tutorial("tut_first_track").unwrap();
        assert_eq!(tut.steps.len(), 5);
        assert_eq!(tut.steps[0].title, "Configure Audio Hardware");
        assert_eq!(tut.steps[4].keyboard_shortcut, Some("Space".to_string()));
    }

    #[test]
    fn test_markdown_manual_generation() {
        let manual = UserManual::new();
        let md = manual.generate_full_markdown_manual();
        assert!(md.contains("# Summoner DAW -- Comprehensive User Manual"));
        assert!(md.contains("Table of Contents"));
        assert!(md.contains("Recording & Audio Tracking"));
        assert!(md.contains("Rear-Panel CV/Gate Patching"));
    }
}
