use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.show_with_optional_project(ui, None);
    }

    #[cfg(feature = "gui")]
    pub fn show_with_project(
        &mut self,
        ui: &mut egui::Ui,
        project: &mut summoner_project::schema::ProjectConfig,
    ) {
        self.show_with_optional_project(ui, Some(project));
    }

    #[cfg(feature = "gui")]
    fn show_with_optional_project(
        &mut self,
        ui: &mut egui::Ui,
        project: Option<&mut summoner_project::schema::ProjectConfig>,
    ) {
        // 0. Handle Pending Factory Demo Template load request
        if let Some(ref tmpl_id) = self.top_bar_state.pending_demo_template.take() {
            self.load_factory_demo_template(tmpl_id);
        }

        // 1. Synchronize Novice Presets to Active Device Rack & Inspector
        if self.top_bar_state.selected_preset != self.last_applied_preset {
            self.last_applied_preset = self.top_bar_state.selected_preset.clone();
            if let Some(preset) = crate::factory_presets::find_preset(&self.last_applied_preset) {
                self.top_bar_state.macro_tone = preset.macro_tone;
                self.top_bar_state.macro_space = preset.macro_space;
                self.top_bar_state.macro_punch = preset.macro_punch;
                self.top_bar_state.macro_character = preset.macro_character;
                self.last_applied_macros = [
                    preset.macro_tone,
                    preset.macro_space,
                    preset.macro_punch,
                    preset.macro_character,
                ];

                self.device_rack_state.selected_node_kind =
                    Some(preset.target_node_kind.to_string());
                self.device_rack_state.device_name = preset.name.to_string();
                self.device_rack_state.cutoff = preset.macro_tone;
                self.device_rack_state.decay = preset.macro_space;
                self.device_rack_state.drive = preset.macro_punch;
                self.device_rack_state.mod_amt = preset.macro_character;
                self.device_rack_state.node_param_values.clear();
                for &(p_name, p_val) in preset.params {
                    self.device_rack_state
                        .node_param_values
                        .insert(p_name.to_string(), p_val);
                }

                self.inspector_state.selected_node_kind = Some(preset.target_node_kind.to_string());
                self.inspector_state.target_name = preset.name.to_string();
                self.inspector_state.node_param_values.clear();
                for &(p_name, p_val) in preset.params {
                    self.inspector_state
                        .node_param_values
                        .insert(p_name.to_string(), p_val);
                }

                if let Some(edo) = preset.tuning_edo {
                    self.inspector_state.scale_name = format!("{}-EDO Microtonal", edo);
                    self.top_bar_state.key_signature = format!("{}-EDO", edo);
                }

                if let Some(track) = self.tracks.get_mut(self.selected_track_idx) {
                    track.name = preset.name.to_string();
                }
            } else {
                let registry = crate::dsp_node_ui::DspNodeRegistry::new();
                let target_node = match self.last_applied_preset.as_str() {
                    "Init Synth 1" => "AetherSynth",
                    "Aether Warm Pad" => "AtmosphericPadSynth",
                    "808 Sub Kick" => "CyberpunkSubSynth",
                    "Vintage Tape Lead" => "TapeSaturation",
                    "Karplus Acoustic Pluck" => "PluckSynth",
                    "Neural Vocal Demucs" => "DemucsV4Separator",
                    "Ambient Crystal Bells" => "CrystalResonator",
                    "Lo-Fi Breakbeat" => "LoopSlicerNode",
                    "Cathedral Pipe Organ" => "PipeOrganModel",
                    "Cosmic Shockwave Reverb" => "IsmShockwaveReverb",
                    "Neuro HRV Bio-Sync" => "HrvTempoSyncEngine",
                    "Analog Tape Stop" => "TapeStop",
                    "Orchestral Timpani Drum" => "PercussionMembrane",
                    "Concert Rosewood Marimba" => "StruckIdiophoneResonator",
                    "Bourbonnais Vielle Gurdy" => "HurdyGurdySoundboxBody",
                    "Silk String Japanese Koto" => "SitarSoundboxBody",
                    "Hindustani Ravi Sitar" => "JawariBridge",
                    "Rhodes Classic Mark I" => "TineResonator",
                    "Hurdy-Gurdy Crank Wheel" => "FrictionWheelExciter",
                    "Concert Snare Drum Rattle" => "SnareRattleModel",
                    "Indian Raga Chikari Drone" => "ChikariDroneBank",
                    "Franklin Water Armonica" => "ArmonicaChassisResonator",
                    "Concert Grand Felt Hammer" => "GrandPianoFeltHammer",
                    "Sitka Spruce Resonance" => "SpruceSoundboardMode",
                    "Hohner D6 Funk Clavinet" => "ClavinetVoice",
                    "Indian Tarab Sympathetic" => "TarabStringResonator",
                    "Neural AI Room Impulse" => "NeuralIrSynthesizer",
                    "AI Voice-Leading Master" => "AiChordGenerator",
                    "Quantum Hyperbolic Reverb" => "NonEuclideanHyperbolicReverb",
                    "Neuro Relaxation Feedback" => "NeuroFeedbackOscillator",
                    "Acoustic Cloaking Soundfield" => "AcousticCloakingSpatializer",
                    "Sub-Harmonic Quantum Tunnel" => "SubharmonicQuantumTunnelingFilter",
                    "EBU R128 Master Broadcast" => "EbuR128LoudnessMeter",
                    "Dolby Atmos Bed Splitter" => "SurroundStemSplitterBedObject",
                    "Procedural Raytraced Hall" => "ProceduralSpatialIrGenerator",
                    "Polymetric Euclidean Groove" => "PolymetricSequencer",
                    "Markov Generative Matrix" => "MarkovSequenceMutator",
                    "3D Atmos Trajectory Orbit" => "SpatialAutomationEngine",
                    "Concert Grand Piano Escapement" => "GrandPianoGestureEngine",
                    "Bowed Violin Kinematics" => "BowingGestureEngine",
                    "Concert Acoustic Harp Arpeggio" => "PlectrumBus",
                    "Hurdy Gurdy Chien Drone" => "HurdyGurdyBus",
                    "Vocal Tract Formant Shaper" => "FormantBus",
                    "Electric Piano Tine Saturation" => "EpBus",
                    "Karplus Plucked Nylon Resonator" => "KarplusStrongString",
                    "Analog Reel-to-Reel Tape Saturation" => "TapeChannelState",
                    "Shoebox Early Acoustic Reflections" => "ImageReflection",
                    "MPE Polyphonic Gesture Router" => "MpeRouter",
                    "Multitrack Ambient Soundscape Loop" => "MultitrackSessionLooper",
                    "Harmonium Free-Reed Expression Swell" => "FreeReedVoice",
                    "Glass Armonica Celestial Shimmer" => "ArmonicaChassisMode",
                    "High-Gain WaveNet Tube Overdrive" => "NamWaveNetEngine",
                    "Concert Hall Bowed Double Bass" => "BowedStringNode",
                    "Tuned Orchestral Timpani Membrane" => "PercussionMembraneNode",
                    "Vintage 91-Wheel Jazz Tonewheel Organ" => "TonewheelOrganNode",
                    "Master Brickwall True-Peak Limiter" => "MasterLimiter",
                    "Concert Grand Imperial Steinway" => "ConcertGrandPiano",
                    "Stevie 70s Clavinet Wah Funk" => "Clavinet",
                    "Plate Tank Mechanical Reverb" => "PlateTank",
                    "Zen Bamboo Flute Breath" => "Shakuhachi",
                    "Neo-Riemannian Cadence Graph" => "CadenceGraph",
                    "Bjorklund Euclidean Rhythm Engine" => "GenerativeEngine",
                    "Microtonal 31-EDO Harmonic Scale" => "EdoTuning",
                    "Acoustic Flamenco Guitar Strummer" => "Strummer",
                    "Just Intonation Concordance Lattice" => "ConcordanceLattice",
                    "Bowed Cello Friction Orbit" => "FrictionOrbit",
                    "Moog 4-Pole Ladder Self-Oscillation" => "LadderFilterBode",
                    "Leslie 122 Dual Rotor Doppler" => "RotaryDoppler",
                    "Neural High-Gain Amp Stack" => "NamModelConfig",
                    "Spectrogram Visual Audio Canvas" => "SpectrogramSoundGenerator",
                    "Cathedral Pipe Organ Windchest" => "WindchestReservoir",
                    "Tactile 16-Pad Groove Machine" => "DrumMacroStrip",
                    "Benjamin Franklin Glass Armonica" => "GlassArmonicaBus",
                    "Multi-Zone SFZ Orchestra Sample Patch" => "SfzPresetPatch",
                    "Lua Real-Time DSP Script Controller" => "LuaScriptEngine",
                    "Zero-Latency Plugin Sandbox Guard" => "PluginSandbox",
                    "Ultra-Low Latency Opus Audio Relay" => "OpusAudioRelay",
                    "Real-Time Session Telemetry & Headroom HUD" => "SessionAnalyticsDashboard",
                    "Interactive Lua DSP Profiler & Flamegraph" => "LuaProfiler",
                    "Git DAG Branching & Undo Timeline HUD" => "GitSessionDag",
                    "Live Session Matrix Clip Launcher" => "LiveClipMatrix",
                    "AI Spectral Unmasking & Mix Balance HUD" => "AiMixBalanceInspector",
                    "Hexagonal Wicki-Hayden Isomorphic Keyboard" => "IsomorphicKeyboardRouter",
                    "Polymetric Euclidean Tracker Groove Matrix" => "PolymetricTrackerSequencer",
                    "WASM & AudioWorklet Standalone Packager" => "WasmPackageExporter",
                    "ITU-R BS.2076 ADM Dolby Atmos Spatial Exporter" => "AdmSpatialBwfExporter",
                    "AI Harmonic Cadence & Leading Tone Suggester" => "AiHarmonySuggester",
                    "Adaptive Automation Bézier Spline Thinning HUD" => "CurveThinningOptimizer",
                    "Wolfram Rule 30 Cellular Rhythm Matrix" => "CellularAutomataRhythmGenerator",
                    "ONNX Neural Diatonic Melody Composer" => "NeuralOnnxMelodyGenerator",
                    "Demucs 4-Stem Deep Learning Splitter" => "DemucsNeuralStemSplitter",
                    "Standalone CLAP Audio Plugin Bundler" => "ClapStandaloneExporter",
                    "Privacy-Preserving Federated Mix Engine" => "FederatedMixLearner",
                    "Sample-Accurate Multi-Take Studio Vocal Comp" => "MultiTakeCompManager",
                    "Dynamic L1/L2 Cadence Tree Path Resolver" => "CadencePathResolver",
                    "44-Cylinder Acoustic Vocal Tract Synthesizer" => {
                        "VowelCylinderAreaSynthesizer"
                    }
                    "WebAssembly AudioWorklet Real-Time Bundle" => "AudioWorkletExporter",
                    "Psychoacoustic Lipshitz Mastering Dither" => "DitherNoiseShaper",
                    "Multi-Band Attack & Sustain Transient Sculptor" => "TransientShaperMatrix",
                    "Spherical Harmonic 3D Binaural HRTF Soundfield" => "BinauralHrtfInterpolator",
                    "Real-Time CRDT Multi-User Session" => "CrdtEngine",
                    "Ultrasonic Phased-Array Levitation Soundfield" => "AcousticLevitationTrap",
                    "Non-Linear Follow Action Matrix Sequencer" => "FollowAction",
                    "Concert Grand Piano Escapement Trajectory" => "GrandPianoWaypoint",
                    "Neural Amp Modeler WaveNet Studio Rig" => "NamModel",
                    "Visual Spectrogram Image Sonification Canvas" => "SpectrogramArtConfig",
                    "Multi-Track DAW Transport & Graph Engine" => "Transport",
                    "Polyphonic Voice Pool & Micro-Timing Sequencer" => "VoicePool",
                    "Live Session Clip Matrix & Scene Launcher" => "ClipSlot",
                    "Vocal Multi-Take Comping & Crossfade Editor" => "CompLane",
                    "Generative Markov Algorithmic Melodic Mutator" => "MarkovMutatorConfig",
                    "Broadcast Multi-Stem Master Export Station" => "ExportPreset",
                    "Concert Grand Piano Acoustic Resonance Model" => "GrandPianoBusSnapshot",
                    "Cathedral Pipe Organ Tracker Wind Chest" => "PipeOrganBusSnapshot",
                    "Hurdy-Gurdy Rosin Friction & Drone Resonator" => "HurdyGurdyBusSnapshot",
                    "Continuous Human Breath & Wind Controller" => "BreathBusSnapshot",
                    "Hurdy-Gurdy Continuous Crank & Buzzing Chien Gesture" => "HurdyGurdyWaypoint",
                    "6-DOF Acoustic Articulation Bowing Dynamics Bus" => "ArticulationBusSnapshot",
                    "Phonetic IPA Vowel Formant Trajectory Matrix" => "VowelNode",
                    "Embedded Hardware Supervisor & Thermal Throttling" => "EmbeddedHardwareConfig",
                    "Live Session Lossless WAV Disk Recorder Station" => "RecordingStats",
                    "AI Multi-Track Frequency Collision & Masking Inspector" => "MaskingReport",
                    "Acoustic Tonehole 3-Port Scattering Wave Matrix" => "ToneholeScatteringResult",
                    "Quantum Bloch Sphere Density Matrix Tomography" => "QuantumTomographyData",
                    "Neo-Riemannian Tonnetz Harmonic Matrix Synthesizer" => "HarmonicNode",
                    "CLAP Sub-Sample Precision Automation & MPE Rig" => {
                        "ClapSampleAccurateAutomation"
                    }
                    "Multi-Velocity Layered Acoustic Studio Drum Station" => "DrumPad",
                    "3D Binaural Spatial Soundfield Vector Tracker" => "AtomicSpatialSlot",
                    "Analog Subtractive Twin-Oscillator Performance Lead" => "AetherMacroView",
                    "Quantum Wavepacket Coherence Spatial Interferometer" => "Complex32",
                    "Dynamic Sidechain Matrix Ducking & Punch Controller" => "ControlEvent",
                    "Neo-Riemannian Microtonal Modal Harmony Matrix" => "Scale",
                    "Expressive Cello Continuous Bowing Physics" => "BowingGesturePattern",
                    "Electric Piano Tine Hammer Dynamics" => "EpGesturePattern",
                    "Japanese Bamboo Shakuhachi Breath & Meri" => "ShakuhachiGesturePattern",
                    "Mechanical Spring Reverb Tank Perturbation" => "SpringGesturePattern",
                    "Bellows Accordion Dual Reed Chamber Dynamics" => "BellowsGesturePattern",
                    "Clavinet Funk Dual Pickup Tangent Strike" => "ClavinetGesturePattern",
                    "Franklin Lead Crystal Armonica Rotational Friction" => "GlassGesturePattern",
                    "Concert Grand Escapement Felt Hammer Action" => "GrandPianoGesturePattern",
                    "Baroque Pipe Organ Tutti Plenum & Mixture Ranks" => "PipeOrganProfile",
                    "Vintage EMT-140 Cold-Rolled Steel Suspension Reverb" => "PlateReverbProfile",
                    "Concert Steinway D 9-Foot Resonant Soundboard" => "SoundboardProfile",
                    "Classic B3 Tonewheel Organ Full Gospel Drawbars" => "TonewheelOrganProfile",
                    "Scriptable Real-Time Lua Device & Macro Control Surface" => {
                        "MacroRackLuaDevice"
                    }
                    "Stochastic Chaos Modulation & Algorithmic Random Generator" => {
                        "LuaRandomEngine"
                    }
                    "Decentralized WebRTC Low-Latency Audio Peer Streamer" => "PeerNode",
                    "Zero-Knowledge Cryptographic DSP Patch & State Verifier" => "ZkPatchProof",
                    "Concert Flute 6-Tonehole Acoustic Resonant Waveguide" => "ToneholeGrid",
                    "African Rosewood Concert Marimba Modal Resonator Bank" => "IdiophoneResonator",
                    "Air-Gapped Zero-Cloud Sovereign Project Workspace" => {
                        "OfflineLocalProjectManager"
                    }
                    "Crash-Proof Third-Party Audio Plugin Sandbox Shield" => "PluginBlacklist",
                    "Imperial 97-Key Concert Grand Escapement & Duplex Resonance" => {
                        "GrandPianoArticulation"
                    }
                    "Cathedral 64-Foot Mechanical Tracker Organ Pallet Action" => {
                        "PipeOrganArticulation"
                    }
                    "Ancient Asian Paulownia Zither Movable Bone Ji Bridge" => "JiBridgeProfile",
                    "Zero-Latency WebRTC High-Resolution MIDI 2.0 Network Jam" => {
                        "WebRtcMidiPacket"
                    }
                    "Cremona 1715 Stradivarius Solo Violin & Golden Amber Rosin" => {
                        "BowedInstrumentModel"
                    }
                    "Miles Dark Harmon Stem-Out Trumpet & Tractrix Brass Flare" => {
                        "HornAcousticMute"
                    }
                    "Kyoto Imperial 13-String Paulownia Koto Hira-Joshi Suite" => {
                        "KotoTuningSchema"
                    }
                    "Abbey Road Class-A 12AX7 Dual Triode Tube Console" => "VacuumTubeTopology",
                    "Neural Lo-Fi Vinyl Audio Style Transfer & Saturation" => "AudioStylePreset",
                    "Bourbonnais Vielle à Roue Wrist Accent Coup de Poignet" => {
                        "HurdyGurdyArticulation"
                    }
                    "Hammond B3 3rd Fast Percussion & C3 Scanner Chorus Suite" => {
                        "PercussionHarmonic"
                    }
                    "Kelly-Lochbaum Formant Vowel Kelly Acoustic Waveguide" => "VowelPreset",
                    "Dolby Atmos 7.1.4 Multi-Channel Surround Immersion" => "ChannelLayout",
                    "Hohner D6 Dual-Coil Parallel Out-of-Phase Funk Quack" => {
                        "ClavinetPickupSelection"
                    }
                    "Multi-Topology Dynamic Wavefolder & Tanh Tube Saturation" => "DistortionType",
                    "Mastering Psychoacoustic Noise-Shaped 24-Bit Dither" => "DitherType",
                    "Modal Vibraphone & Marimba Wood Acoustic Resonator" => "ModalMaterialPreset",
                    "Non-Linear SmoothStep Modulation Curve & Matrix Router" => "ModulationCurve",
                    "AI Autonomous Mastering Target Pop & Club Spectral Curve" => "TargetCurve",
                    "Deep Neural Audio Voice Morphing & Resynthesis Engine" => "TargetTimbre",
                    "Dynamic Euclidean Ratchet Generative Pattern Engine" => "MutationStrategy",
                    "Live Multitrack Performance Looper & Quantized Overdub" => "LooperCommand",
                    "Polyphonic Chord Strumming Humanizer & Arpeggiator" => "StrumDirection",
                    "Studio Mastering 32-Bit Float Multi-Stem Batch Exporter" => "StemExportFormat",
                    "Aeroelastic Free-Reed Cassotto Chamber & Bellows Flow" => "FreeReedExciter",
                    "Rosenberg Glottal Pulse Vocal Flow & Aspiration" => "GlottalFlowModel",
                    "Asian Zither Paulownia Soundboard & Movable Ji Bridge" => "JiBridgeCoupling",
                    "EMT 140 Cold-Rolled Steel Continuous Dispersion Plate" => "PlateReverbTank",
                    "Parametric 3D Spatial Trajectory & Catmull-Rom Orbit" => "TrajectoryPathType",
                    "Orchestral String Bowing Phrase Gesture & Friction Slew" => {
                        "GestureInterpolationCurve"
                    }
                    "FastTracker Chromatic Note Pattern & Microtonal Detune" => "TrackerStepConfig",
                    "Deterministic Master Audio Transport & Cycle Looper Clock" => {
                        "TransportConfig"
                    }
                    "Master DAW Session Manifest & Audio Routing Topology" => "ProjectConfig",
                    "Polymetric Clip Sequence Pattern & Tracker Step Array" => "SequenceConfig",
                    "Enterprise Diagnostic Crash Dump & Subsystem Telemetry" => "CrashDump",
                    "Distributed CRDT Collaborative Session & Multi-User Cursor" => {
                        "RemoteUserCursor"
                    }
                    "Concert Grand Piano Steinway D-274 Voicing & Duplex Bleed" => {
                        "GrandPianoProfile"
                    }
                    "Indian Classical Sitar Jawari Obstacle & Jiva Silk Sizzle" => "JawariProfile",
                    "Procedural Lua Project Builder & Multi-Track Graph" => "LuaProjectBuilder",
                    "Enterprise Audio Engine Health Telemetry & Latency Diagnostics" => {
                        "UserSessionMetric"
                    }
                    "Physical Bowed Cello & Resonant Rosin Friction Slew" => "BowedInstrument",
                    "North Indian Classical Raga Shruti Microtonal Drone" => "RagaScale",
                    "Vintage 12AX7 Valve Triode Saturation & Sag Bloom" => "TubeTopology",
                    "Opt-In Real-Time Audio Engine Health Telemetry & Diagnostics" => {
                        "TelemetryManager"
                    }
                    "Headless Batch Project Render Farm & Offline Export Pipeline" => {
                        "CliBatchRenderEngine"
                    }
                    "Demucs v4 Neural Stem Separation & Vocal Isolation Matrix" => {
                        "CliStemSeparatorEngine"
                    }
                    "Real-Time OSC UDP Command Dispatcher & Control Protocol Bridge" => "OscServer",
                    "ITU-R BS.2076 ADM 3D Spatial Audio & Dolby Atmos Broadcast Master" => {
                        "CliAdmSpatialExporter"
                    }
                    "Deterministic Session Git DAG Commit & Visual Tree Diff" => {
                        "CliCommitHistoryViewer"
                    }
                    "Automated C-ABI CLAP Standalone Audio Plugin Packager" => {
                        "CliClapPluginExporter"
                    }
                    "Real-Time DSP Hardware Load Profiler & Thread Latency Monitor" => {
                        "CliDspProfiler"
                    }
                    "Microtiming Groove Jitter Humanizer & Velocity Dynamism" => {
                        "CliGrooveHumanizer"
                    }
                    "Universal Multi-Format Batch Audio Transcoding & Dither Studio" => {
                        "CliBatchAudioConverter"
                    }
                    "Universal Open Standard DAWproject Cross-DAW Container Packager" => {
                        "CliDawprojectExporter"
                    }
                    "Real-Time Audio Graph Throughput Benchmark & Latency Profiler" => {
                        "CliAudioBenchmarkRunner"
                    }
                    "Static Lua DSP AST Security Guard & Sandbox Privilege Auditor" => {
                        "CliScriptSecurityAuditor"
                    }
                    "General MIDI Acoustic Grand Piano" => "GrandPianoModel",
                    "General MIDI Electric Piano 1 (Rhodes)" => "ElectricPianoModel",
                    "General MIDI Church Pipe Organ" => "PipeOrganModel",
                    "General MIDI Nylon String Guitar" => "PluckSynth",
                    "General MIDI Overdriven Rock Guitar" => "DistortionNode",
                    "General MIDI Acoustic Bass" => "BowedStringModel",
                    "General MIDI Synth Brass 1" => "WaveguideBrassModel",
                    "General MIDI Shakuhachi Flute" => "ShakuhachiModel",
                    "General MIDI Standard Drum Kit 1" => "DrumMachineDevice",
                    "Chiptune 8-Bit NES Pulse Lead" => "OscPulse",
                    "Chiptune 8-Bit GameBoy Triangle Bass" => "OscTriangle",
                    "Chiptune FastTracker II Arp Arpeggio" => "TrackerStepConfig",
                    "Chiptune Noise Snare & Hi-Hat" => "NoiseGen",
                    _ => "AetherSynth",
                };
                if let Some(desc) = registry.get(target_node) {
                    self.device_rack_state.selected_node_kind = Some(desc.kind_id.clone());
                    self.device_rack_state.device_name = desc.display_name.clone();
                    self.inspector_state.selected_node_kind = Some(desc.kind_id.clone());
                    self.inspector_state.target_name = desc.display_name.clone();
                }
            }
        }

        // 2. Synchronize Novice Macro Strip Knobs to Active Device Rack
        let cur_macros = [
            self.top_bar_state.macro_tone,
            self.top_bar_state.macro_space,
            self.top_bar_state.macro_punch,
            self.top_bar_state.macro_character,
        ];
        if cur_macros != self.last_applied_macros {
            self.last_applied_macros = cur_macros;
            self.device_rack_state.cutoff = cur_macros[0];
            self.device_rack_state.decay = cur_macros[1];
            self.device_rack_state.drive = cur_macros[2];
            self.device_rack_state.mod_amt = cur_macros[3];

            self.device_rack_state
                .node_param_values
                .insert("cutoff".to_string(), cur_macros[0]);
            self.device_rack_state
                .node_param_values
                .insert("decay".to_string(), cur_macros[1]);
            self.device_rack_state
                .node_param_values
                .insert("drive".to_string(), cur_macros[2]);
            self.device_rack_state
                .node_param_values
                .insert("character".to_string(), cur_macros[3]);
        }

        // Synchronize Two-Tier Mode between Top Bar and Device Rack / Inspector
        if self.top_bar_state.is_pro_mode {
            self.top_bar_state.is_novice_macro_visible = false;
            self.device_rack_state.is_minimized = false;
            self.device_rack_state.is_expanded_params = true;
            self.inspector_state.is_collapsed = false;
        } else {
            self.top_bar_state.is_novice_macro_visible = true;
            self.device_rack_state.is_expanded_params = false;
        }

        // Synchronize Master Gain from Novice / Top Bar if adjusted
        if (self.top_bar_state.master_gain - self.last_applied_master_gain).abs() > 0.001 {
            self.last_applied_master_gain = self.top_bar_state.master_gain;
            if let Some(track) = self.tracks.get_mut(self.selected_track_idx) {
                track.gain = self.top_bar_state.master_gain;
                self.inspector_state.gain_db = (track.gain - 1.0) * 12.0;
                self.last_inspector_gain_db = self.inspector_state.gain_db;
            }
            if let Some(ref bus) = self.live_param_bus {
                let m_pid = summoner_core::param_bus::ParamId(9999);
                if bus.get(m_pid).is_some() {
                    bus.set(m_pid, self.top_bar_state.master_gain);
                }
            }
        }

        // 3. Bidirectional Track <--> Inspector Synchronization
        if self.selected_track_idx != self.last_selected_track_idx {
            self.last_selected_track_idx = self.selected_track_idx;
            if let Some(track) = self.tracks.get(self.selected_track_idx) {
                self.inspector_state.target_name = track.name.clone();
                self.inspector_state.gain_db = (track.gain - 1.0) * 12.0;
                self.inspector_state.pan_val = track.pan;
                self.inspector_state.is_muted = track.is_muted;
                self.inspector_state.is_soloed = track.is_soloed;
                self.inspector_state.is_armed = track.is_armed;
                let tr_phase = self.is_track_phase_inverted(track.id);
                let tr_trim = self.get_track_input_trim(track.id);
                self.inspector_state.phase_inverted = tr_phase;
                self.inspector_state.input_trim_db = tr_trim;
                self.last_inspector_gain_db = self.inspector_state.gain_db;
                self.last_inspector_pan = self.inspector_state.pan_val;
                self.last_inspector_muted = self.inspector_state.is_muted;
                self.last_inspector_soloed = self.inspector_state.is_soloed;
                self.last_inspector_armed = self.inspector_state.is_armed;
                self.last_inspector_phase = tr_phase;
                self.last_inspector_trim_db = tr_trim;
            }
        } else if let Some(track) = self.tracks.get_mut(self.selected_track_idx) {
            let tid = track.id;
            if (self.inspector_state.gain_db - self.last_inspector_gain_db).abs() > 0.01 {
                track.gain = ((self.inspector_state.gain_db / 12.0) + 1.0).clamp(0.0, 2.0);
                self.last_inspector_gain_db = self.inspector_state.gain_db;
            } else if (track.gain - ((self.last_inspector_gain_db / 12.0) + 1.0)).abs() > 0.01 {
                self.inspector_state.gain_db = (track.gain - 1.0) * 12.0;
                self.last_inspector_gain_db = self.inspector_state.gain_db;
            }

            if (self.inspector_state.pan_val - self.last_inspector_pan).abs() > 0.01 {
                track.pan = self.inspector_state.pan_val;
                self.last_inspector_pan = self.inspector_state.pan_val;
            } else if (track.pan - self.last_inspector_pan).abs() > 0.01 {
                self.inspector_state.pan_val = track.pan;
                self.last_inspector_pan = track.pan;
            }

            if self.inspector_state.is_muted != self.last_inspector_muted {
                track.is_muted = self.inspector_state.is_muted;
                self.last_inspector_muted = self.inspector_state.is_muted;
            } else if track.is_muted != self.last_inspector_muted {
                self.inspector_state.is_muted = track.is_muted;
                self.last_inspector_muted = track.is_muted;
            }

            if self.inspector_state.is_soloed != self.last_inspector_soloed {
                track.is_soloed = self.inspector_state.is_soloed;
                self.last_inspector_soloed = self.inspector_state.is_soloed;
            } else if track.is_soloed != self.last_inspector_soloed {
                self.inspector_state.is_soloed = track.is_soloed;
                self.last_inspector_soloed = track.is_soloed;
            }

            if self.inspector_state.is_armed != self.last_inspector_armed {
                track.is_armed = self.inspector_state.is_armed;
                self.last_inspector_armed = self.inspector_state.is_armed;
            } else if track.is_armed != self.last_inspector_armed {
                self.inspector_state.is_armed = track.is_armed;
                self.last_inspector_armed = track.is_armed;
            }

            if self.inspector_state.phase_inverted != self.last_inspector_phase {
                self.track_phase_inverted
                    .insert(tid, self.inspector_state.phase_inverted);
                self.last_inspector_phase = self.inspector_state.phase_inverted;
                if let Some(ref bus) = self.live_param_bus {
                    let pid = summoner_core::param_bus::ParamId(tid as u32 * 1000 + 204);
                    bus.set(
                        pid,
                        if self.inspector_state.phase_inverted {
                            1.0
                        } else {
                            0.0
                        },
                    );
                }
            } else {
                let actual_phase = self
                    .track_phase_inverted
                    .get(&tid)
                    .copied()
                    .unwrap_or(false);
                if actual_phase != self.last_inspector_phase {
                    self.inspector_state.phase_inverted = actual_phase;
                    self.last_inspector_phase = actual_phase;
                }
            }

            if (self.inspector_state.input_trim_db - self.last_inspector_trim_db).abs() > 0.01 {
                self.track_input_trim_db
                    .insert(tid, self.inspector_state.input_trim_db);
                self.last_inspector_trim_db = self.inspector_state.input_trim_db;
                if let Some(ref bus) = self.live_param_bus {
                    let pid = summoner_core::param_bus::ParamId(tid as u32 * 1000 + 205);
                    bus.set(pid, self.inspector_state.input_trim_db);
                }
            } else {
                let actual_trim = self.track_input_trim_db.get(&tid).copied().unwrap_or(0.0);
                if (actual_trim - self.last_inspector_trim_db).abs() > 0.01 {
                    self.inspector_state.input_trim_db = actual_trim;
                    self.last_inspector_trim_db = actual_trim;
                }
            }
        }

        // 4. Robust Bidirectional Synchronization across Modular Canvas, Rack & Inspector
        let rack_kind_changed =
            self.device_rack_state.selected_node_kind != self.last_device_rack_node_kind;
        let inspector_kind_changed =
            self.inspector_state.selected_node_kind != self.last_inspector_node_kind;

        if inspector_kind_changed && !rack_kind_changed {
            // User changed module in Inspector dropdown
            self.device_rack_state.selected_node_kind =
                self.inspector_state.selected_node_kind.clone();
            self.device_rack_state.device_name = self.inspector_state.target_name.clone();
        } else if rack_kind_changed {
            // User changed module in Device Rack dropdown
            self.inspector_state.selected_node_kind =
                self.device_rack_state.selected_node_kind.clone();
            self.inspector_state.target_name = self.device_rack_state.device_name.clone();
        }
        self.last_device_rack_node_kind = self.device_rack_state.selected_node_kind.clone();
        self.last_inspector_node_kind = self.inspector_state.selected_node_kind.clone();

        // Detect parameter changes made in Inspector and propagate to Device Rack
        for (k, v) in &self.inspector_state.node_param_values {
            if let Some(last_val) = self.last_inspector_node_param_values.get(k) {
                if (v - last_val).abs() > 1e-5 {
                    self.device_rack_state
                        .node_param_values
                        .insert(k.clone(), *v);
                }
            } else {
                self.device_rack_state
                    .node_param_values
                    .insert(k.clone(), *v);
            }
        }
        // Detect parameter changes made in Device Rack and propagate to Inspector
        for (k, v) in &self.device_rack_state.node_param_values {
            if let Some(last_val) = self.last_device_rack_node_param_values.get(k) {
                if (v - last_val).abs() > 1e-5 {
                    self.inspector_state.node_param_values.insert(k.clone(), *v);
                }
            } else {
                self.inspector_state.node_param_values.insert(k.clone(), *v);
            }
        }
        // Mirror any missing keys between both maps
        for (k, v) in &self.device_rack_state.node_param_values {
            self.inspector_state
                .node_param_values
                .entry(k.clone())
                .or_insert(*v);
        }
        for (k, v) in &self.inspector_state.node_param_values {
            self.device_rack_state
                .node_param_values
                .entry(k.clone())
                .or_insert(*v);
        }
        self.last_inspector_node_param_values = self.inspector_state.node_param_values.clone();
        self.last_device_rack_node_param_values = self.device_rack_state.node_param_values.clone();
        self.sync_selected_modular_node_params();

        ui.vertical(|ui| {
            // Zone 1: Top Bar
            show_modern_top_bar(ui, &mut self.top_bar_state, || {});

            // Main Workspace Frame (Zone 2: Left, Zone 3: Center Canvas + Bottom Rack, Zone 4: Right Inspector)
            ui.horizontal_top(|ui| {
                // Zone 2: Left Collapsible Asset Browser (strictly width-bounded so center & inspector never clip)
                let body_h = ui.available_height();
                let left_w = if self.asset_browser_state.is_collapsed {
                    72.0
                } else {
                    248.0
                };
                let mut selected_asset = None;
                ui.allocate_ui_with_layout(
                    Vec2::new(left_w, body_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_max_width(left_w);
                        show_modern_asset_browser(
                            ui,
                            &mut self.asset_browser_state,
                            |drag_preset| {
                                selected_asset = Some(drag_preset.to_string());
                            },
                        );
                    },
                );
                if let Some(asset) = selected_asset {
                    if let Some(tmpl) = crate::factory_presets::find_demo_template(&asset) {
                        self.load_factory_demo_template(tmpl.id);
                    } else if !self.apply_factory_preset(&asset, None) {
                        let registry = crate::dsp_node_ui::DspNodeRegistry::new();
                        if let Some(desc) = registry.get(&asset) {
                            self.device_rack_state.selected_node_kind = Some(desc.kind_id.clone());
                            self.device_rack_state.device_name = desc.display_name.clone();
                            self.inspector_state.selected_node_kind = Some(desc.kind_id.clone());
                            self.inspector_state.target_name = desc.display_name.clone();
                        } else {
                            self.inspector_state.target_name = asset;
                        }
                    }
                }

                // Center Column (Dynamic Canvas + Bottom Dock), bounded so Right Inspector stays visible
                let right_reserve = if self.top_bar_state.active_tab
                    == crate::views::modern_top_bar::ModernViewTab::Performance
                {
                    0.0
                } else if self.inspector_state.is_collapsed {
                    38.0
                } else {
                    264.0
                };
                let center_w = (ui.available_width() - right_reserve - 12.0).max(340.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(center_w, ui.available_height()),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_max_width(center_w);
                        match self.top_bar_state.active_tab {
                            crate::views::modern_top_bar::ModernViewTab::Arranger => {
                                self.show_arranger_canvas(ui);
                            }
                            crate::views::modern_top_bar::ModernViewTab::PianoRoll => {
                                self.show_piano_roll_canvas(ui);
                            }
                            crate::views::modern_top_bar::ModernViewTab::Modular => {
                                self.show_modular_canvas(ui);
                            }
                            crate::views::modern_top_bar::ModernViewTab::Mixer => {
                                self.show_mixer_canvas(ui);
                            }
                            crate::views::modern_top_bar::ModernViewTab::Performance => {
                                self.show_stage_canvas(ui);
                            }
                        }

                        // Zone 5: Bottom Dock (Reusable Device Rack)
                        if self.top_bar_state.active_tab
                            != crate::views::modern_top_bar::ModernViewTab::Performance
                        {
                            let cur_track_id = if self.inspecting_master {
                                9
                            } else {
                                self.tracks
                                    .get(self.selected_track_idx)
                                    .map(|t| t.id)
                                    .unwrap_or(1)
                            };
                            show_modern_device_rack_with_context(
                                ui,
                                &mut self.device_rack_state,
                                self.current_oscilloscope_samples.as_deref(),
                                self.live_param_bus.as_deref(),
                                cur_track_id,
                            );
                        }
                    },
                );

                // Zone 4: Right Collapsible Inspector
                if self.top_bar_state.active_tab
                    != crate::views::modern_top_bar::ModernViewTab::Performance
                {
                    let cur_track_id = if self.inspecting_master {
                        9
                    } else {
                        self.tracks
                            .get(self.selected_track_idx)
                            .map(|t| t.id)
                            .unwrap_or(1)
                    };
                    show_modern_inspector_with_context(
                        ui,
                        &mut self.inspector_state,
                        self.live_param_bus.as_deref(),
                        cur_track_id,
                    );
                }
            });
        });

        // Handle 1-click live automation requests from Top Bar, Inspector & Device Rack
        if let Some(param) = self.top_bar_state.requested_automation_param.take() {
            if param == "master_gain" {
                self.open_master_automation_editor();
            } else if param == "master_trim" {
                self.open_master_trim_automation_editor();
            } else if param == "master_mono" || param == "mono" {
                self.open_master_mono_automation_editor();
            } else if param == "master_mute" {
                self.open_master_mute_automation_editor();
            } else if !self.open_macro_automation_editor(&param) {
                let cur_track_id = if self.inspecting_master {
                    9
                } else {
                    self.tracks
                        .get(self.selected_track_idx)
                        .map(|t| t.id)
                        .unwrap_or(1)
                };
                self.open_track_automation_editor(cur_track_id, &param);
            }
        }
        if let Some(param) = self.inspector_state.requested_automation_param.take() {
            if self.inspecting_master {
                if param == "master_gain" || param == "gain" {
                    self.open_master_automation_editor();
                } else if param == "master_trim" || param == "trim" {
                    self.open_master_trim_automation_editor();
                } else if param == "master_mono" || param == "mono" {
                    self.open_master_mono_automation_editor();
                } else if param == "master_mute" || param == "mute" {
                    self.open_master_mute_automation_editor();
                } else if let Some(rest) = param.strip_prefix("node_") {
                    if let Some((slot_str, p_id)) = rest.split_once('_') {
                        if let Ok(slot) = slot_str.parse::<usize>() {
                            self.open_master_device_automation_editor(slot, p_id);
                        } else {
                            self.open_master_device_automation_editor(
                                self.selected_master_chain_idx,
                                &param,
                            );
                        }
                    } else {
                        self.open_master_device_automation_editor(
                            self.selected_master_chain_idx,
                            &param,
                        );
                    }
                } else {
                    self.open_master_device_automation_editor(
                        self.selected_master_chain_idx,
                        &param,
                    );
                }
            } else {
                let cur_track_id = self
                    .tracks
                    .get(self.selected_track_idx)
                    .map(|t| t.id)
                    .unwrap_or(1);
                self.open_track_automation_editor(cur_track_id, &param);
            }
        }
        if let Some(param) = self.device_rack_state.requested_automation_param.take() {
            if self.inspecting_master {
                if param == "master_gain" || param == "gain" {
                    self.open_master_automation_editor();
                } else if param == "master_trim" || param == "trim" {
                    self.open_master_trim_automation_editor();
                } else if param == "master_mono" || param == "mono" {
                    self.open_master_mono_automation_editor();
                } else if param == "master_mute" || param == "mute" {
                    self.open_master_mute_automation_editor();
                } else if let Some(rest) = param.strip_prefix("node_") {
                    if let Some((slot_str, p_id)) = rest.split_once('_') {
                        if let Ok(slot) = slot_str.parse::<usize>() {
                            self.open_master_device_automation_editor(slot, p_id);
                        } else {
                            self.open_master_device_automation_editor(
                                self.selected_master_chain_idx,
                                &param,
                            );
                        }
                    } else {
                        self.open_master_device_automation_editor(
                            self.selected_master_chain_idx,
                            &param,
                        );
                    }
                } else {
                    self.open_master_device_automation_editor(
                        self.selected_master_chain_idx,
                        &param,
                    );
                }
            } else {
                let cur_track_id = self
                    .tracks
                    .get(self.selected_track_idx)
                    .map(|t| t.id)
                    .unwrap_or(1);
                self.open_track_automation_editor(cur_track_id, &param);
            }
        }
        self.handle_hud_open_requests_a();
        self.handle_hud_open_requests_b();

        // Global Modal Windows: Live Parameter Automation Editor, Modular DSP Catalog, Physical Modeling, Ambisonic & Neural HUDs, Stems Exporter
        self.show_modular_automation_editor_window(ui);
        self.show_modular_dsp_catalog_window(ui);
        self.show_crystal_resonator_modal_window(ui);
        self.show_glass_armonica_modal_window(ui);
        self.show_hurdy_gurdy_modal_window(ui);
        self.show_trompette_bridge_modal_window(ui);
        self.show_hoa5_radar_modal_window(ui);
        self.show_neural_morph_modal_window(ui);
        self.show_stems_export_modal_window(ui);
        self.show_bowed_string_modal_window(ui);
        self.show_shakuhachi_modal_window(ui);
        self.show_sitar_modal_window(ui);
        self.show_turkish_ney_modal_window(ui);
        self.show_steelpan_modal_window(ui);
        self.show_mbira_modal_window(ui);
        self.show_koto_modal_window(ui);
        self.show_gamelan_modal_window(ui);
        self.show_dulcimer_modal_window(ui);
        self.show_clavinet_modal_window(ui);
        self.show_grand_piano_modal_window(ui);
        self.show_pipe_organ_modal_window(ui);
        self.show_electric_piano_modal_window(ui);
        self.show_tonewheel_organ_modal_window(ui);
        self.show_waveguide_brass_modal_window(ui);
        self.show_vocal_tract_modal_window(ui);
        self.show_rotary_speaker_modal_window(ui);
        self.show_free_reed_modal_window(ui);
        self.show_granular_cloud_modal_window(ui);
        self.show_spring_lattice_modal_window(ui);
        self.show_waveguide_mesh_modal_window(ui);
        self.show_plucked_string_modal_window(ui);
        self.show_bellows_modal_window(ui);
        self.show_jawari_bridge_modal_window(ui);
        self.show_soundboard_modal_window(ui);
        self.show_sympathetic_modal_window(ui);
        self.show_woodwind_jet_modal_window(ui);
        self.show_tonehole_matrix_modal_window(ui);
        self.show_plate_dispersion_modal_window(ui);
        self.show_membrane_cavity_modal_window(ui);
        self.show_embouchure_angle_modal_window(ui);
        self.show_friction_orbit_modal_window(ui);
        self.show_rank_voicing_modal_window(ui);
        self.show_tine_resonator_modal_window(ui);
        self.show_spring_reverb_modal_window(ui);
        self.show_comb_resonator_modal_window(ui);
        self.show_wavefront_reflection_modal_window(ui);
        self.show_diffractive_propagation_modal_window(ui);
        self.show_membrane_resonator_modal_window(ui);
        self.show_membrane_plate_modal_window(ui);
        self.show_idiophone_spectrum_modal_window(ui);
        self.show_sonar_hydrophone_modal_window(ui);
        self.show_hoa5_binaural_modal_window(ui);
        self.show_mpegh_3d_modal_window(ui);
        self.show_atmos_916_spatializer_modal_window(ui);
        self.show_auro3d_spatializer_modal_window(ui);
        self.show_nhk222_spatializer_modal_window(ui);
        self.show_wfs_array_spatializer_modal_window(ui);
        self.show_binaural_panner_modal_window(ui);
        self.show_binaural_brir_modal_window(ui);
        self.show_continuous_doppler_modal_window(ui);
        self.show_spatial_room_modal_window(ui);
        self.show_rotary_doppler_modal_window(ui);
        self.show_raytraced_reverb_modal_window(ui);
        self.show_atmos_surround_modal_window(ui);
        self.show_atmos_proximity_modal_window(ui);
        self.show_mpegh_trajectory_modal_window(ui);
        self.show_nhk222_immersion_modal_window(ui);
        self.show_hoa4_spatializer_modal_window(ui);
        self.show_mpegh_spatializer_modal_window(ui);
        self.show_spatial_trajectory_modal_window(ui);
        self.show_ambisonic_radar_modal_window(ui);
        self.show_hoa_spatializer_modal_window(ui);
        self.show_neural_timbre_morph_modal_window(ui);
        self.show_neural_radiance_modal_window(ui);
        self.show_neural_vocal_stylizer_modal_window(ui);
        self.show_neural_speech_to_singing_modal_window(ui);
        self.show_neural_choir_formant_modal_window(ui);
        self.show_neural_vocoder_morph_modal_window(ui);
        self.show_neural_wavetable_modal_window(ui);
        self.show_neural_phoneme_modal_window(ui);
        self.show_neural_dereverb_modal_window(ui);
        self.show_neural_super_resolution_modal_window(ui);
        self.show_nam_amp_modal_window(ui);
        self.show_neural_inpaint_modal_window(ui);
        self.show_neural_timbre_modal_window(ui);
        self.show_bitcrusher_morph_modal_window(ui);
        self.show_bbd_chorus_modal_window(ui);
        self.show_tube_bias_modal_window(ui);
        self.show_tape_saturation_modal_window(ui);
        self.show_ladder_filter_modal_window(ui);
        self.show_granular_freeze_modal_window(ui);
        self.show_auto_wah_modal_window(ui);
        self.show_formant_filter_modal_window(ui);
        self.show_oversampled_limiter_modal_window(ui);
        self.show_vari_mu_master_modal_window(ui);
        self.show_through_zero_flanger_modal_window(ui);
        self.show_multitap_delay_modal_window(ui);
        self.show_frequency_shifter_modal_window(ui);
        self.show_optical_compressor_modal_window(ui);
        self.show_harmonic_exciter_modal_window(ui);
        self.show_stereo_widener_modal_window(ui);
        self.show_subharmonic_synth_modal_window(ui);
        self.show_tape_flutter_modal_window(ui);
        self.show_transient_designer_modal_window(ui);
        self.show_upward_compressor_modal_window(ui);
        self.show_resonance_suppressor_modal_window(ui);
        self.show_fm_matrix_modal_window(ui);
        self.show_spectral_deesser_modal_window(ui);
        self.show_spectral_matching_eq_modal_window(ui);
        self.show_multiband_saturator_modal_window(ui);
        self.show_multiband_imager_modal_window(ui);
        self.show_multiband_clipper_modal_window(ui);
        self.show_multiband_expander_modal_window(ui);
        self.show_multiband_decompressor_modal_window(ui);
        self.show_dynamic_stereo_width_modal_window(ui);
        self.show_dynamic_crest_shaper_modal_window(ui);
        self.show_linear_phase_crossover_modal_window(ui);
        self.show_parallel_transient_saturator_modal_window(ui);
        self.show_midside_focuser_modal_window(ui);
        self.show_transient_clipper_modal_window(ui);
        self.show_tape_flux_master_modal_window(ui);
        self.show_transient_declicker_modal_window(ui);
        self.show_transient_gate_modal_window(ui);
        self.show_dialog_gating_modal_window(ui);
        self.show_transient_reconstructor_modal_window(ui);
        self.show_transient_unwrapper_modal_window(ui);
        self.show_spectral_unmasker_modal_window(ui);
        self.show_spectral_debleed_modal_window(ui);
        self.show_spectral_reshaper_modal_window(ui);
        self.show_cassotto_chamber_modal_window(ui);
        self.show_zero_gravity_fluid_modal_window(ui);
        self.show_horn_reflection_modal_window(ui);
        self.show_glottal_pulse_modal_window(ui);
        self.show_hammer_strike_modal_window(ui);
        self.show_console_emulation_modal_window(ui);
        self.show_biwa_sawari_modal_window(ui);
        self.show_schottky_wavefolder_modal_window(ui);
        self.show_windchest_reservoir_modal_window(ui);
        self.show_tape_stop_glitch_modal_window(ui);
        self.show_quantum_bloch_sphere_modal_window(ui);
        self.show_chaotic_attractor_modal_window(ui);
        self.show_spectrogram_art_modal_window(ui);
        self.show_bci_eeg_decoder_modal_window(ui);
        self.show_ring_mod_modal_window(ui);
        self.show_dither_quantizer_modal_window(ui);
        self.show_air_reed_modal_window(ui);
        self.show_stem_separator_modal_window(ui);
        self.show_chromatic_tuner_modal_window(ui);
        self.show_drum_machine_modal_window(ui);
        self.show_live_session_recorder_modal_window(ui);
        self.show_plugin_host_modal_window(ui);
        self.show_ai_autonomous_mastering_modal_window(ui);
        self.show_hardware_control_surface_modal_window(ui);
        self.show_parametric_eq_modal_window(ui);
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        let active_track =
            project.and_then(|proj| proj.tracks.iter_mut().find(|t| t.id == cur_track_id));
        self.show_sfz_sampler_modal_window_with_track(ui, active_track);
        self.show_loop_slicer_modal_window(ui);
        self.show_vocoder_matrix_modal_window(ui);
        self.show_aether_synth_modal_window(ui);
        self.show_polyphase_oversampler_modal_window(ui);
        self.show_simd_poly_wavetable_modal_window(ui);
        self.show_multiband_compressor_modal_window(ui);
    }

    #[cfg(feature = "gui")]
    pub fn show_global_huds(
        &mut self,
        ctx: &egui::Context,
        project: &mut summoner_project::schema::ProjectConfig,
    ) {
        if !self.show_sfz_sampler_modal
            && !self.show_loop_slicer_modal
            && !self.show_vocoder_matrix_modal
        {
            return;
        }
        let cur_track_id = if self.inspecting_master {
            9
        } else {
            self.tracks
                .get(self.selected_track_idx)
                .map(|t| t.id)
                .unwrap_or(1)
        };
        egui::Area::new(egui::Id::new("summoner_global_huds_host"))
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let active_track = project.tracks.iter_mut().find(|t| t.id == cur_track_id);
                self.show_sfz_sampler_modal_window_with_track(ui, active_track);
                self.show_loop_slicer_modal_window(ui);
                self.show_vocoder_matrix_modal_window(ui);
            });
    }
}
