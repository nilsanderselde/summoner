# Summoner DAW — DSP Primitives & Composite Devices

This document outlines the **Don't Repeat Yourself (DRY) DSP Architecture** in Summoner DAW, detailing atomic signal processing nodes, factory preset devices, and the dual Micro/Macro presentation system.

---

## 1. DRY DSP Architecture

Synthesizers, samplers, and effect units in Summoner DAW are not monolithic, hardcoded binaries. Instead, they are defined strictly as **modular sub-graphs dynamically constructed from a shared pool of atomic DSP primitives**.

Every instrument is a declarative graph configuration. The engine treats native factory synths and custom user patches identically.

```
                  ┌─────────────────────────────────────┐
                  │          Atomic Primitives          │
                  │  (OscSaw, FilterLadder, EnvADSR...) │
                  └──────────────────┬──────────────────┘
                                     │ Patch Connections
                                     ▼
                  ┌─────────────────────────────────────┐
                  │          Composite Device           │
                  │    (AetherSynth / Pluck / FM Pair)  │
                  └──────────┬──────────────────────┬───┘
                             │                      │
                             ▼                      ▼
                     ┌───────────────┐      ┌───────────────┐
                     │  Micro View   │      │  Macro View   │
                     │  (Node Graph) │      │  (Control UI) │
                     └───────────────┘      └───────────────┘
```

---

## 2. Atomic Oscillator & Processor Primitives

The core building blocks reside in `summoner_dsp`. All primitives implement the `AudioNode` trait with zero-allocation `process_block` routines.

### Oscillators (Audio-Rate Generators)

- **`OscSaw`**: Band-limited sawtooth wave generator using PolyBLEP anti-aliasing. Supports $V/\text{Oct}$ pitch modulation and hard phase sync.
- **`OscPulse`**: Square and pulse wave generator with modulatable pulse width (PWM) and anti-aliasing.
- **`OscSine`**: Pure sine wave generator for clean sub-bass and FM (Phase Modulation) operator synthesis.
- **`OscTriangle`**: Band-limited triangle wave for soft subtractive synthesis foundations.
- **`NoiseGen`**: Algorithmic noise generator producing White, Pink, and Brown noise using a non-allocating PRNG.

### Filters & Processors

- **`FilterLadder`**: 4-pole (24 dB/octave) Moog-style nonlinear ladder filter with saturating resonance control.
- **`FilterSVF`**: State Variable Filter outputting simultaneous Lowpass, Highpass, Bandpass, and Notch signals.
- **`FilterComb`**: Tuned delay line with feedback for Karplus-Strong physical modeling and flanging effects.

### Modulators & Utilities

- **`EnvADSR`**: Standard 4-stage exponential envelope generator driven by gate triggers ($0.0$ to $1.0$ unipolar output).
- **`LFO`**: Low-Frequency Oscillator with Sine, Triangle, Square, and Sample & Hold shapes (Hz or tempo-synced).
- **`MacroKnob`**: Virtual control node mapping GUI or MIDI CC parameters to multiple destination nodes simultaneously.
- **`MathAdd` / `MathMult`**: Signal summing mixers and ring modulators/amplification multipliers.
- **`VCA`**: Voltage-Controlled Amplifier for shaping audio rate signals with envelope control signals.

---

## 3. Composite Devices & Factory Presets

### 1. AetherSynth (`.preset.toml`)

- **Architecture:** Subtractive and FM dual-oscillator synthesizer.
- **Topology:** `OscSaw` (Osc 1) and `OscPulse` (Osc 2) -> `MathAdd` -> `FilterLadder` -> `VCA`.
- **Modulation:** `EnvADSR` 1 controls `VCA` amplitude. `EnvADSR` 2 controls `FilterLadder` cutoff. `LFO` modulates `OscPulse` PWM.

### 2. Pluck (`.preset.toml` — Physical Modeling)

- **Architecture:** Karplus-Strong plucked string acoustic simulator.
- **Topology:** Short `NoiseGen` burst (exciter) -> `FilterComb` (tuned to MIDI pitch feedback delay) -> `FilterSVF` lowpass inside feedback loop (simulates string damping over time).

### 3. FmOperatorPair (`.preset.toml`)

- **Architecture:** 2-operator Phase Modulation synthesizer.
- **Topology:** `OscSine` (Modulator) scaled by `EnvADSR` 1 -> Phase modulation input of `OscSine` (Carrier) -> `VCA` scaled by `EnvADSR` 2.

### 4. SamplerDevice (`SamplerDevice`)

- **Architecture:** Multi-sample keyzone/velocity-zone instrument engine.
- **Capabilities:** Supports WAV and FLAC sample playback, keycenter tracking, ADSR envelope shaping, and multi-region `.preset.toml` mapping.

---

## 4. Micro View vs. Macro View

Every composite device provides two complementary presentation interfaces in `summoner_gui`:

1. **Micro View:** Full modular canvas exposing the underlying node graph, allowing users to rewire signals, add modulation nodes, or inspect internal node outputs.
2. **Macro View:** Streamlined control panel presenting primary parameters (e.g., Cutoff, Resonance, Attack, Release, Osc Mix) as macro knobs.

---

## 5. Spectral, Formant, Dynamics & Physical-Modeling Suite

All processors below run with zero heap allocations inside `process` / `process_block` (verified by `crates/summoner_engine/tests/rt_safety.rs` under `AllocGuard` with active upstream audio, `NoteOn`/`NoteOff`, and swept `SetParam` lanes).

### Spectral, Formant & Mastering Processors
- **`SpectralFreezeNode`** (alias `SpectralFreeze`): Dual-window Hann-squared overlap-add spectral freeze/shimmer (`freeze`, `shimmer_semitones`, `blur`, `mix`).
- **`FormantMorphFilterNode`**: Stereo 3-band parallel biquad vocal-tract resonator (`A-E-I-O-U`, `vowel_morph`, `formant_shift`, `resonance`, `mix`).
- **`MultibandCompressor8Node`** (aliases `Multiband8`, `MasteringMultiband8`, `EightBandCompressor`): 8-band Linkwitz-Riley (LR4) crossover dynamics processor with integrated `TruePeakLimiter` brickwall maximizer.
- **`StereoCompressorNode` (factory `"CompressorNode"`)**: Stereo-linked peak detector preserving L/R bus imaging (optional 3rd input for external sidechain). `MultibandCompressorNode` remains the lightweight 3-band SVF multiband compressor.
- **`TapeSaturationNode`**: Hysteresis tape saturation with high-frequency AC bias buzz eliminated.
- **`ReverbTrueStereo`**: Decorrelated true-stereo algorithmic room/cathedral reverb.

### Upgraded Physical Models & Procedural Drum Kits
- **Keys:** `ConcertGrandPiano`, `ElectricPianoNode` (Rhodes Mk I tine/bell/bark), `Clavinet` (Hohner D6 dual-coil pickups, separated differentiator/coil-LP state, post-wah 18 Hz DC blocker, stereo coil parallax).
- **Strings & Plucked:** `BowedString` (post-envelope DC blocker + early-reflection stereo room width), `PluckedStringNode` (quiescent init, `NoteOff` damping, decay `SetParam`), `CommutedPluckedString`, `SitarNode`, `Koto`, `HurdyGurdy`.
- **Glass, Organs, Winds & Vocal:** `GlassArmonica`, `PipeOrgan`, `TonewheelOrgan`, `FreeReed` (accordion/bandoneon), `Shakuhachi`, and MIDI-gated `VocalTractNode` (post-envelope DC blocker + stereo chamber width).
- **Percussion:** `StruckIdiophoneResonatorNode`, `PercussionMembraneNode`, `GlitchPercussionSynth` (quiescent init + stereo DC blocker), and `DrumMachineDevice` with 5 built-in 16-pad GM kits (`kit = 0..=4`: `Tr808`, `Tr909`, `IdmGlitch`, `GabberOverdrive`, `AcousticStudio`).
- **Reed & Air-Jet Woodwinds / Self-Excited Brass:** `ReedWoodwindNode` (`Clarinet`, `Saxophone`, `Oboe`, `Bassoon` pressure-controlled nonlinear reed-bore waveguides), pure self-excited `WoodwindJet` (Cook/STK cubic air-jet waveguide with pitch-class fingering and ±10c accuracy across G3..C6), and self-excited `WaveguideBrass` (bandpass outward-striking lip valve with passive Butterworth `HornReflectionFilter`).
- **Shared Stereo Room & Calibrated Gain Staging:** `stereo_room::{StereoRoomDecorrelator, DcBlocker1Pole, StudioStageNode}` adds zero-alloc early-reflection stereo room width, DC blocking, and pre-clamp headroom calibration across physical-model wrappers. All **22/22** core physical-modeling engines render finite, zero-clipping audio (`Peak` `-13.53..-1.01 dBFS`, `DC <= 0.000020`, true stereo spread), including calibrated `Clavinet`, `PercussionMembraneNode` (`output_gain`), `Koto`, `GlassArmonica` (C4–C7 octave folding), `HurdyGurdy`, `Shakuhachi`, and `TonewheelOrganNode`.
- **Automatable Granular, Mechanical, Studio FX & Exotic DSP (`SetParam` + TOML `[tracks.nodes.params]`):**
  - **`GranularCloudNode`**: `0` pitch Hz→semitones, `1`/`grain_duration_ms`, `2`/`density`, `3`/`scrub_position`, `4`/`spray`, `5`/`dry_wet`, `6`/`freeze`, `7`/`cloud_feedback` (TOML `feedback`), `8`/`reverse_probability`, `9`/`stereo_spread`.
  - **`PlateTank` (`PlateTankNode`)**: `1`/`decay_t60_sec`, `2`/`high_damping`, `3`/`dispersion_factor`, `4`/`wet_mix`, `5`/`stereo_width`.
  - **`SpringLattice` (`SpringLatticeNode`)**: `0` frequency Hz (microtonal EDO & legato), `1`/`ground_damping`, `2`/`duffing_nonlinearity`, `3`/`boundary_tension`.
  - **`GenCodeNode`**: `0..=7` / `p1..p8` (zero-alloc, finite-guarded); `GenCompiler` supports `out1`/`out2` readback (`GenOp::LoadOut`) and fixed `AcidResonantOnePole`, `SubOctaveDivider`, and `StereoHaasWidener` starter presets.
  - **Studio, Mastering & Spatial FX**: zero-alloc finite-guarded `SetParam` on `TapeSaturationNode`, `TubeSaturationNode`, `ConsoleEmulationNode`, `TruePeakLimiter`, `RotarySpeakerNode` (direct `AudioNode`), `SpatialRoomNode`, `MultibandDynamicsProcessor`, `AutoWah` (dynamic sample rate), `AutoTuneNode`, `SpectralResynthesisEngine`, 4 `quantum_audio` nodes, all 15 `zero_gravity_fluid` nodes, 12 neural/spectral nodes (incl. `NamAmpNode`, `RnnoiseNode`, `AiAutoGainNode`, `DdspTimbreTransferNode`), `TonewheelOrganNode` (`key_click`, `organ_crosstalk`/`leakage`, `percussion_enabled`, `vibrato_mode`, `drawbar_1..9`), and 3D spatial panners (`BinauralSpatialPannerNode`, `AmbisonicsBinauralConvolver3D`, `ContinuousSpatialPannerDoppler3D`).
  - **96 kHz / 192 kHz FX, DF2T `FilterBiquad` & True-Stereo Creative/IDM FX (`V26–V30.2`)**: pre-allocated `192000`-sample live `delay::EffectDelay` (full `2.0 s` at `96 kHz`) with finite-guarded `SetParam`, and sample-rate-scaled live `reverb::EffectReverb` (up to `192 kHz` comb/allpass & DC-blocker scaling via `new_with_rate`) with finite-guarded `SetParam`; `FilterBiquad` converted to stereo Direct Form II Transposed (fixing pole-feedback bug) with `reset()`, dynamic `ctx.sample_rate`, and `SetParam`; `EffectPhaser` bilinear transform fixed from `w0.tan()` to `(w0 * 0.5).clamp(1e-4, 1.4).tan()` (accurate `200..4000 Hz` sweep at `22.05–96 kHz`); `ctx.sample_rate` wired into `SpectralNeuralResynthesizerNode`, `NeuralBassGeneratorNode`, and `DdspTimbreTransferNode`; stereo-linked 3-band `MultibandCompressorNode` (`process_stereo_linked_block` + crossover/threshold `SetParam`); true-stereo `DistortionNode`, `FilterLadder` (SIMD + scalar), and `FilterComb` (`4800`-sample `Box<[f32]>` = `20 Hz @ 96 kHz`); cascaded per-channel DF2T biquad `MultiChannelSpectralEqualizerNode` (replacing per-sample band-gain ring-modulator + `write_pos` overwrite bug); true-stereo + `SignalProcessor::handle_event` forwarding across all 7 live `neural_dsp` nodes (`NamAmpNode` with zero-centered WaveNet `tanh * sigmoid` activation cutting DC `9.1x`, `RnnoiseNode`, `AiAutoGainNode`, `DdspTimbreTransferNode`, `VocalHarmonyGeneratorNode`, `NeuralDereverbNode`, `NeuralSuperResolutionNode`) and 6 `ai_mixing` nodes; true-stereo finite-guarded `SetParam` across `EffectChorus`, `EffectFlanger`, `EffectPhaser`, `BitcrusherNode`, `WavefolderNode`, `RingModulator`, `FrequencyShifter`, `PitchShifterNode`, `GlitchGate`, `GlitchStutter`, `GlitchShuffle`, `TapeStop`, `AudioReverse`, `ParametricEqNode`, `LimiterNode` (stereo-linked lookahead), `MidSideNode`, `HarmonicExciterNode`, and `ConvolutionReverbNode`; `NodeFactory` TOML `params` wired for `EffectReverb` (`damping` + `sample_rate`), `MultibandCompressorNode`, `DeesserNode`, and `HarmonicExciterNode`; and node-kind-aware `resolve_param_id_for_kind` across 36+ FX/`neural_dsp`/`ai_mixing` nodes (+ all 1,821 catalog aliases).
  - **Additional RT Hardening**: eliminated per-sample `vec!` allocation in oversampled `DistortionNode::process_sample` (`[0.0f32; 16]`, guarded by `AllocGuard`), per-block `vec!` in `HyperDimensionalSpatialPanner` (`[0.0f32; 64]`), and pre-allocated `AmbisonicsBinauralConvolver3D` (`4096` frames) and `WsolaTimeStretcher` (`4096 + win_sz` frames).
- **Catalog Routing & Factory Presets:** `scripts/sync_dsp_catalog.py` routes all 1,821 aliases (including flute, shakuhachi, celesta, nyckelharpa, guitar, harp, lute, oud, biwa, dulcimer/cimbalom, and `AcousticSoundboardResonator` → `ModalSynthesis`) to authentic DSP canonicals. All **47/47** factory presets are guard-tested (`tier84_turn6_tests.rs`) via `NodeFactory::resolve_canonical` to resolve to real DSP engines.
