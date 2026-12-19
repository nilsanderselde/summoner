# Changelog

All notable changes to **Summoner DAW** are documented in this file.

## [Unreleased]

### CI Unblock, RT Hardening, Acoustic Realism, GUI Polish & Docs Parity (`V11`)
- **Engine Module Split (`276cd02`)**: Split `crates/summoner_engine/src/audio_engine.rs` (`1752` lines) into `audio_engine/{mod.rs,render.rs,tests.rs}` and `crates/summoner_engine/src/graph/runner.rs` (`1539` lines) into `graph/runner/{mod.rs,build.rs,track_dsp.rs}` to pass `scripts/check_file_sizes.py` (`<= 1500` lines) and unblock Ubuntu CI on PR #9.
- **Active-Audio RT Safety Suite (`3ad06a3`)**: Upgraded `crates/summoner_engine/tests/rt_safety.rs` with a non-vacuous upstream `OscSine` + `NoteOn`/`NoteOff` + 5 swept `SetParam` automation lanes test under `AllocGuard`.
- **Acoustic Realism, DC Cleanup & `AcousticStudio` Kit (`5cf06ff`, `7c26302`, `11289a9`, `3fa1456`, `d2d28a2`)**:
  - Diagnosed, repaired, and upgraded 17 physical-modeling & composite instruments to literature-grounded acoustic realism + true-stereo reverb.
  - Fixed `TapeSaturationNode` 19.2 kHz AC bias buzz, gated `VocalTractNode` on MIDI/upstream excitation, separated `Clavinet` coil-aperture LP state from differentiator state with post-wah 18 Hz DC blocker and dual-coil stereo width, removed idle triggers in `GlitchPercussionSynth`/`PluckedStringNode`, added post-envelope DC blockers + early-reflection stereo room width to `BowedStringNode`/`VocalTractNode`, added `NoteOff` damping & decay `SetParam` to `PluckedStringNode`, and added DC-clean kick + 5th procedural `AcousticStudio` drum kit (`kit = 4`).
- **8-Band LR4 Multiband Compressor (`e81f9a0`)**: Added zero-allocation 8-band Linkwitz-Riley (LR4) `MultibandCompressor8Node` with integrated `TruePeakLimiter` maximizer, registered it in the Studio GUI Dynamics/Master catalog (keeping `MultibandCompressorNode` accurately labeled as the 3-band SVF compressor).
- **Stereo Bus Compressor Fix & Dynamic Tempo Map (`V11.6`)**: Added `StereoCompressorNode` (linked `max(|L|, |R|)` detector, optional 3rd sidechain input, preserves L/R imaging) for factory `"CompressorNode"` (fixes bus stereo collapse from `TODO_20261209_184500.md`), and wired `TransportConfig::tempo_points` into `schedule.rs` and `default_render_frames` via `TempoMap::beat_to_frame`.
- **Automation Targeting & Open `.spack` Sample Packs (`9eb2c39`, `e831f8c`, `bd5029e`)**: Added per-node automation targeting (`node_idx` / `node.<idx>.<param>`), beat-aligned breakpoints, curve/cubic-Bezier TOML serialization, open `.spack` archive resolver, external library mounts (`pack://`, `lib://`), and `summon pack` CLI.
- **GUI Bug Fixes, Help Overhaul & Asset Browser (`20a06cf`, `dc1ebbc`)**: Fixed About dialog version (`v0.1.0` -> `v1.4.0`), stripped internal `(Step ...)` labels from Accessibility modal, wired First-Run Wizard preset selection, replaced hardcoded status bar `Root: C` with live harmonic root, prevented Piano Roll double `Ctrl+Z`/`Ctrl+Y`, expanded Shortcuts modal to all 33 real bindings, added lightweight Markdown rendering + 4 new topics to the Help modal, wired Command Palette actions, removed `.take(8)` truncation in `+ Add Device`, and replaced placeholder browser samples with real procedural kits & `.spack` URIs.
- **Documentation Sync**: Updated `docs/CLI_AND_HEADLESS.md`, `docs/VERSION_CONTROL_ENGINE.md`, `docs/README.md`, `docs/ARCHITECTURE.md`, `docs/PATCH_AND_SESSION_SPEC.md`, `docs/DSP_PRIMITIVES_AND_PRESETS.md`, `docs/HARMONIC_BUS_AND_MICROTONAL.md`, `docs/tutorials/onboarding_tutorials.json`, and `README.md`.

### Physical-Modeling Realism, Master Inserts, Parameter Locks & Studio Polish (`V11.4`–`V12.5`)
- **Single & Double Reed Woodwinds (`3617c73`)**: Added zero-allocation `ReedWoodwindNode` (`Clarinet`, `Saxophone`, `Oboe`, `Bassoon`) with pressure-controlled nonlinear reed-bore waveguides, Hermite fractional delay, loss phase-lag compensation, conical bore AC coupling, body formants, 28 Hz DC blocker, stereo room width, and `sync_dsp_catalog.py` alias routing.
- **Self-Excited `WaveguideBrass` & `WoodwindJet` (`3b66a8a`, `f64e194`)**: Replaced synthetic sine crutches on `WaveguideBrass` (self-excited bandpass outward-striking lip valve, fixed passive RBJ `horn_reflection.rs` `|R| <= 0.985`, backward Hermite fix) and `WoodwindJet` (Cook/STK cubic jet-table waveguide, analytical LP/DC phase compensation within ~±10c across G3..C6, pitch-class fingering, stereo room width). Exposed `EffectDelay` `damp` and `TapeSaturationNode` `wow_flutter`/`hysteresis` in `NodeFactory`.
- **Automatable `SetParam`, `NoteOff` Damping & `TubeSaturation` Fix (`0f1680e`, `4d20df1`)**: Wired `SetParam` across 12 acoustic/physical-model nodes (+ `CommutedPluckedStringNode` `NoteOff` palm-muting) and centered `TubeSaturationNode::eval_tube_sample` at quiescent bias to eliminate idle frame-0 pops.
- **Shared Stereo Room & 16-Model Gain-Staging QA (`b68f305`, `8fa27b0`)**: Added `stereo_room::{StereoRoomDecorrelator, DcBlocker1Pole}` across 7 physical-model wrappers and calibrated `WaveguideMeshNode`, `PercussionMembraneNode`, `StruckIdiophoneResonatorNode`, `VocalTractNode`, and `GlottalPulseNode` (all 16 models verified finite, DC `<= 0.000152`, peak `[-13.0, -1.41]` dB, stereo `L-R max` `0.077..0.387`).
- **Master Bus Inserts & Per-Step `param_locks` (`4d20df1`, `a201286`)**: Added `ProjectConfig::master_nodes` zero-alloc serial insert chain, `TrackerStepConfig::param_locks: BTreeMap<String, f32>` emitted post-`NoteOn`, and re-categorized 8 physical-model entries to `AcousticPhysicalModel` routing to their real DSP canonicals.
- **Modern Studio Visual Polish (`b6732cc`, `c3a0898`, `6bd0c63`)**: Fixed left Asset Browser height/width and Device Rack header overlap, added proportional `-60..0 dB` top-bar VU meter with `-∞ dB` idle readout, expanded Inspector tuning selector to 19 scales with editable Ratio/Root/Octave `DragValue`s, eliminated right-edge Inspector clipping, added Undo/Redo toolbar buttons, dynamic theme-visual backgrounds, and empty-timeline onboarding hint.
- **Audio-Rate Vocoder Carrier Routing, Multi-Target Macro Fan-Out & Dynamic Tuning Morphing (`1c20304`, `7aade11`, `8343a8b`)**: Added `SidechainRouteConfig::route_to_aux_input` for zero-alloc audio-rate dual-input Vocoder carrier/modulator routing, declarative `ProjectConfig::macro_bindings` fanning `macro.<name>` automation out across multiple tracks/nodes with per-target `min`/`max`/`inverted`, and live mid-song `track.tuning_edo` + `track.tuning_root_hz` automation morphing (all deterministic and verified under `AllocGuard`).
- **Cross-Track Modulation Matrix, Tracker FX, Asset Browser Curation & Engine Split (`74851b8`, `97907eb`, `5325bca`, `84ae7e7`, `92bbd3c`, `c2c2bda`, `4f02967`)**: Added `ProjectConfig::modulation_links` (`EnvelopeFollower`, `BipolarAudio`, `UnipolarPositive`, zero-alloc block-end `SetParam` dispatch), tracker `fx.arp` (`0xy`), `fx.glide` (`3xx`), `fx.vol` (`Cxx`), and sampler-targeted `fx.offset` (`9xx`) step commands via `param_locks`, track-level `VoiceMode` (`Poly`/`Mono`/`Legato`), `RtWorkerPool` panic recovery deadlock fix, in-app Help `power_routing_macros` topic + `docs/` parity, Asset Browser `"Show engine internals"` toggle + interactive icon dock & favorites filter, theme-aware chrome/HUD button tinting (`theme::tinted_surface`) across Dark/Light/High-Contrast themes, and rebalanced `factory.rs` (`1,483 -> 802` lines) / `factory_extended.rs` (`571 -> 1,253` lines).

## [1.4.0] - 2026-12-09

### Interactive Harmony Studio, Spectral Rack & Formant Morph DSP (`V10.1`–`V10.4`)
- **Piano Roll Voice-Led Progression Generator (`V10.1`)**: Added `apply_generated_progression_to_transport` and a 1-click `Gen Prog` menu (`IDM Modal`, `Dark Techno`, `Neo-Soul`, `Cinematic Dorian`, `Bohlen-Pierce Alien`) directly inside the Piano Roll `Chords:` header bar (`harmony_mpe.rs`, Vision QA `9.8/10`).
- **Studio GUI Catalog & Device Rack Parity (`V10.2`)**: Registered `SpectralFreezeNode` (`freeze`, `shimmer_semitones`, `blur`, `mix`) across `DspNodeRegistry`, `create_node_ui`, aliases, and browseable inventory (`1869` synced aliases).
- **Zero-Alloc `FormantMorphFilterNode` DSP (`V10.3`)**: Implemented pre-allocated stereo 3-band parallel biquad vocal-tract vowel morphing resonator (`A-E-I-O-U`, `vowel_morph`, `formant_shift`, `resonance`, `mix`) in `crates/summoner_dsp/src/formant_morph.rs`, wired into `NodeFactory` and Studio Filter/EQ catalog, and verified zero RT allocations under `AllocGuard`.
- **Modern Inspector Layout Restoration & Polish (`V10.4`)**: Restored vertical `top_down(Align::Min)` layout inheritance in `show_modern_inspector_with_context`, added a compact selected-track device/scale summary badge, balanced `Ratio / Root / Octave` into 3 equal columns, and verified full 3-column studio legibility via Vision QA (`02_modern_studio.png` **PASS 9.7/10**).

## [1.3.0] - 2026-12-09

### Voice-Led Harmony CLI, Spectral Freeze DSP & Studio Top Bar Polish (`V9.1`–`V9.3`)
- **Voice-Led Harmonic Progression Generator & `summon harmonize` (`V9.1`)**: Implemented deterministic voice-leading chord progression generation (`idm-modal`, `dark-techno`, `neo-soul`, `cinematic-dorian`, `bohlen-pierce-alien`) in `crates/summoner_harmony/src/progression_gen.rs` and exposed `summon harmonize <PROJECT_PATH> [--style=...] [--tonic=N] [--bars=N] [--seed=N] [--output=OUT_TOML]`.
- **Zero-Alloc `SpectralFreezeNode` DSP Effect (`V9.2`)**: Built pre-allocated dual-window Hann-squared overlap-add freeze/shimmer DSP effect (`freeze`, `shimmer_semitones`, `blur`, `mix`) in `crates/summoner_dsp/src/spectral_freeze.rs`, registered `"SpectralFreezeNode"` (alias `"SpectralFreeze"`) in `NodeFactory`, and verified zero RT allocations under `AllocGuard`.
- **Active Tuning Badge & Full 7-View Studio Vision QA (`V9.3`)**: Added live-synced compact `TUNING` badge (`12-TET`, `19-EDO`, `31-EDO`, `BP-13`, `5-JI`, `Alpha`, or custom `.scl` stem) to the Modern Top Bar (`modern_top_bar.rs` + `methods_06.rs`), tightened top-bar horizontal spacing, and passed full 7-view Vision QA (`7/7 PASS`, `9.6/10` overall).

## [1.2.0] - 2026-12-09

### Live Microtonal Audio Synthesis, Studio UX & Templates (`V7.1`–`V8.3`)
- **Real-Time MPE Pitch-Curve & Live Scala `.scl` Synthesis (`V7.1`, `V8.1`)**: Wired 64-frame interpolated MPE per-note pitch glides (`mpe_playback.rs`) and live Scala `.scl` preset & file-path microtonal synthesis (`scala_playback.rs`) in `GraphRunner` with zero RT allocations (`AllocGuard`).
- **Microtonal Tuning Preset Bank & CLI (`V7.3`, `V8.2`, `V8.3`)**: Shipped built-in `.scl` presets (`12-tet`, `19-edo`, `31-edo`, `bohlen-pierce`, `ji-5limit`, `carlos-alpha`), `summon tuning-info`, 1-click Piano Roll `Tuning` + `Chords` header bar (Vision QA `9.8/10`), and `summon generate-template <19edo-idm|idm-crown-jewel|synthwave>` with canonical audible DSP nodes.
- **Studio Ergonomics & Hygiene (`V7.2`, `V7.4`)**: Compacted Piano Roll secondary toolbars with pinned Velocity/MPE bottom sub-lane (Vision QA `9.7/10`), and modularized `command_palette` (`309` + `1207` lines) and `graph/tests` (`781` + `712` lines) cleanly under the 1,500-line file-size cap.

## [1.1.0] - 2026-12-09

### Harmony, MPE & Hardware Matrix (`V6.3`, `V6.4`, `V6.1`)
- **Deep Harmony & Per-Note MPE Curves (`V6.4`)**: Added `summoner_project::harmony_lane` (`MpePitchPoint`, `evaluate_mpe_pitch_curve`, `upsert_mpe_pitch_point`, `upsert_chord_event`, `remove_chord_event_at_beat`, `cycle_chord_quality`), wired `mpe_pitch_curve` on `TrackerStepConfig`, shipped `StockContentRegistry::microtonal_19edo_idm_template`, and added an interactive master Chord Track bar + `BottomLaneMode::MpePitch` curve editor in the Piano Roll.
- **Hardware Loopback & Low-Latency Matrix (`V6.3`)**: Added `HardwareLatencyMatrixReport`, `run_loopback_matrix_diagnostic`, and `summon latency-probe [--sample-rate N] [--block-size S] [--budget-ms M] [--json]` verifying `<= 12 ms` @ `128 samples / 48 kHz`, CPAL audio endpoint discovery, `256` MIDI 2.0 UMP loopback events, and `64` BLE-MIDI GATT events.
- **Windows Code Signing Script (`V6.1`)**: Replaced PowerShell 7 `?.Source` syntax in `packaging/windows/sign_installer.ps1` with PowerShell 5.1-compatible branching so GitHub Actions `windows-latest` completes NSIS packaging and `SHA256SUMS-windows.txt` hashing.

## [1.0.2] - 2026-12-09

### Release Engineering
- **Windows NSIS Runner Setup (`V6.1`)**: Added an `Install NSIS (Windows)` step (`choco install nsis -y --no-progress` + `GITHUB_PATH` wiring) in `.github/workflows/release.yml` so `makensis` compiles `SummonerDAW-Installer-v1.0.2-x64.exe` on `windows-latest`.

## [1.0.1] - 2026-12-09

### Release Engineering & Studio Polish
- **Multi-Platform Release Workflow & Packaging (`V6.1`)**: Added `libasound2-dev`, `libudev-dev`, and `pkg-config` to the Ubuntu `capability-gate` job in `.github/workflows/release.yml`, wired dynamic tag version propagation (`GITHUB_REF_NAME`) across Linux (`AppImage` / `.deb`), Windows (NSIS), and macOS (`create_dmg.sh`), and guarded optional `LICENSE` bundling in `packaging/windows/installer.nsi` with `/nonfatal`.
- **Rotary Dial Angle Clamping (`V6.2`)**: Normalized and clamped rotary dial & fader pointer geometry in `modern_device_rack` (`Moog Fil.` cutoff, pitch, and width controls) to prevent over-rotation polygon artifacts.

## [1.0.0] - 2026-12-09

### Capabilities & Hardware / Format Parity (`19 / 19 Fidelity::Real`)
- **Plugin Hosting (`PLG-1`..`PLG-5`)**: Cross-platform dynamic shared-library loading for **VST3** (`libloading` + COM `IPluginFactory`), **CLAP** (`clap_entry` / `CLAP_PLUGIN_FACTORY_ID`), **LV2** (`.lv2/manifest.ttl` + `lv2_descriptor`), and **AudioUnit** (`.component/Contents/Info.plist` + CoreAudio `AudioToolbox.framework`), plus native `raw-window-handle` (`0.6`) embedded plugin editor windows (`clap.gui` / `IPlugView`).
- **Transport, MIDI 2.0 & Hardware Sync (`AIO-8`..`AIO-10`)**: Zero-allocation MIDI 2.0 Universal MIDI Packet (UMP) codec with M2-104-UM bit scaling and OS transport/loopback bridge (`midi2.transport`), OS BLE-MIDI GATT transport probe + MTU-framed loopback & per-event timestamp framing (`ble_midi.backend`), hardware `midir` I/O (`midi.io`), and UDP Ableton Link discovery/clock sync (`link.ableton`).
- **Native Audio, Mobile FFI & Codecs (`NET-4`, `IOX-*`)**: CPAL WASAPI/ALSA/CoreAudio I/O (`audio.cpal_io`), multi-format audio decode (`audio.decode`) and WAV/AIFF/FLAC/OGG/MP3 compressed encoding with metadata tags (`audio.encode_compressed`), Blackman-Harris polyphase resampling (`audio.sample_rate_conversion`), SMVD video frame decoding (`video.decode`), and Android NDK AAudio / iOS `RemoteIO` AudioUnit FFI session (`mobile.audio`).
- **Distributed Audio, Wasm & Neural Runtime (`NET-1`..`NET-3`, `NET-5`)**: Non-blocking UDP P2P audio mesh (`webrtc.mesh`), length-framed TCP distributed cloud render coordinator & worker client (`cloud.render`), spec-compliant WebAssembly 1.0 binary parser, linear memory, & headless DSP interpreter (`wasm.runtime`), and dynamic `onnxruntime` C-API loader (`OrtGetApiBase`) + `.onnx` Protobuf header parser & zero-alloc SIMD inference (`neural.onnx`).

### Real-Time Safety, Determinism & Scalability
- Zero-allocation `AllocGuard` verification across all `NodeFactory::create_node_with_rate` arms, UMP/BLE-MIDI codecs, LV2/AU dynamic loops, ONNX stem-mask inference, and mobile RT callbacks.
- Lock-free 200-track work-stealing parallel graph execution pool with bit-identical sequential parity and deterministic cross-OS audio hashing (`summon soak`).

### Studio GUI & Security
- Multi-view dark studio interface (`Arranger`, `Modern Studio`, `Piano Roll & Harmony`, `Mixer Console`) plus live-wired `SFZ Sampler`, `Loop Slicer`, and `Vocoder Matrix` HUDs verified via `summon gui --screenshot-tour` and multimodal Vision QA.
- Parallel `summoner_gui` test isolation, `serde_json` upgraded to `1.0.157` (`RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, `RUSTSEC-2026-0659`), and GitHub Actions workflow concurrency deduplication.
