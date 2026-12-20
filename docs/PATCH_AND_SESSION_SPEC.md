# Summoner DAW — Session & Patch Schema Specification

> **Specification Version:** 1.4.0  
> **Format:** TOML Document (`summoner_project::schema`)

This document defines the schema for declarative session documents (`.toml`), device presets (`.preset.toml`), routing topologies, sequence step data, and automation lanes.

---

## 1. Complete Session Document Example (`.toml`)

```toml
name = "Generative Ambient Session"
tuning_file = "preset:19-edo"

[transport]
sample_rate = 44100
bpm = 118.0
time_signature = "4/4"

[[tracks]]
id = 1
name = "Subtractive Lead"
channels = 2
gain = 0.8
pan = 0.0
muted = false
tuning_edo = 19
tuning_root_hz = 440.0

[[tracks.nodes]]
kind = "OscSaw"
params = { freq = 440.0 }

[[tracks.nodes]]
kind = "FilterLadder"
params = { cutoff = 1800.0, res = 0.5 }

[[tracks.connections]]
from = "0:0"
to = "1:0"

[tracks.sequence]
step_division = 0.25

[[tracks.sequence.steps]]
note = 60.0
velocity = 0.8
gate = 0.5
probability = 0.9
ratchet = 2
micro_shift = 0
active = true

[[automation_lanes]]
track_id = 1
node_idx = 1
param_id = "cutoff"

[[automation_lanes.events]]
beat = 0.0
value = 400.0
curve = "bezier"
bezier = [0.42, 0.0]

[[automation_lanes.events]]
beat = 4.0
value = 3200.0
curve = "linear"
```

---

## 2. Device Preset Schema (`.preset.toml`)

Presets describe modular composite sub-graphs or multi-sample zone mappings.

### 1. Sampler Preset (`.preset.toml`)

```toml
name = "Grand Piano"
instrument_type = "SamplerDevice"
attack_sec = 0.005
release_sec = 0.4

[[regions]]
lokey = 0
hikey = 60
pitch_keycenter = 48
lovel = 0
hivel = 127
sample_path = "samples/piano_c3.flac"

[[regions]]
lokey = 61
hikey = 127
pitch_keycenter = 72
lovel = 0
hivel = 127
sample_path = "samples/piano_c5.flac"
```

### 2. Synthesizer Preset (`.preset.toml`)

```toml
name = "Aether Lead"
device_kind = "AetherSynth"

[params]
frequency = 440.0
cutoff = 2400.0
resonance = 0.6
attack = 0.01
release = 0.5
sub_osc_gain = 0.3
```

---

## 3. Polymetric Step Sequencer Schema

Step sequencers support non-standard meter and polymetric step divisions.

- **`step_division`**: Length of step in quarter note beats ($0.25 = \text{16th note}$).
- **`probability`**: Chance of note trigger ($0.0$ to $1.0$).
- **`ratchet`**: Number of sub-burst note triggers within the step duration.
- **`micro_shift`**: Micro-timing offset in ticks for humanization.
- **`param_locks`**: Optional `BTreeMap<String, f32>` mapping parameter name or numeric ID to a step-local override value, emitted deterministically as `NodeEvent::SetParam` right after `NoteOn` on the step trigger frame. Also supports tracker `fx.*` commands: `fx.vol` (velocity multiplier `0.0..=2.0`), `fx.arp` (`x*16 + y` 50 Hz 3-note chip arpeggio in active EDO), `fx.glide` (portamento ms), and `fx.offset` (`0.0..=0.999` normalized sample start offset targeted exclusively to sampler nodes).
- **`voice_mode`**: Track-level `VoiceMode` enum (`Poly` default, `Mono` overlapping note choke, `Legato` overlapping pitch retune without envelope retrigger).

### Project-Level Routing, Master Chain & Macro Fan-Out

- **`master_nodes`**: Optional `Vec<NodeConfig>` serial insert DSP chain executed zero-alloc across the summed stereo master bus prior to telemetry metering.
- **`sidechain_routes[].route_to_aux_input`**: Optional boolean (`false` by default). When `true`, routes the source track's mono sum into the destination track's auxiliary input (`in[1]`, e.g., external carrier for `VocoderNode`) instead of driving envelope ducking.
- **`macro_bindings`**: Optional `Vec<MacroBindingConfig>` fanning normalized `0.0..=1.0` `macro.<name>` automation lanes (or static `value`) out across multiple tracks/nodes with per-target `min`, `max`, and `inverted` mapping.
- **`modulation_links`**: Optional `Vec<ModulationLinkConfig>` driving continuous zero-alloc cross-track control-rate `SetParam` updates (`EnvelopeFollower`, `BipolarAudio`, or `UnipolarPositive`) from one track's output to target track/node parameters.

### Automation Parameter Aliases & Microtonal Compliance

- **`GranularCloudNode`**: `grain_duration_ms` (1), `density` (2), `scrub_position` (3), `spray` (4), `dry_wet` (5), `freeze` (6), `cloud_feedback` (7), `reverse_probability` (8), `stereo_spread` (9), plus pitch (0, Hz -> semitones).
- **`PlateTank`**: `decay_t60_sec` (1), `high_damping` (2), `dispersion_factor` (3), `wet_mix` (4), `stereo_width` (5).
- **`SpringLattice`**: frequency Hz (0), `ground_damping` (1), `duffing_nonlinearity` (2), `boundary_tension` (3).
- **`GenCodeNode`**: `p1`..`p8` mapped directly to parameter slots `0`..`7` (zero-alloc, NaN-safe).
- **Classic Studio & Mastering FX (`SetParam`, zero-alloc, finite-guarded)**: `TapeSaturationNode` (`drive`, `mix`, `tone`, `saturation`, `bias`, `head_bump`, `wow_flutter`, `hysteresis`, `output_gain`), `TubeSaturationNode` (`drive`, `mix`, `warmth`, `sag_compression`, `asymmetry`, `output_gain` at id `5`), `ConsoleEmulationNode` (`drive`, `mix`, `warmth`, `transformer_iron`, `crosstalk`, `output_gain` at id `5`), `TruePeakLimiter` (`threshold_db`, `ceiling_db`, `knee_db`, `release_ms`, `isp_protection`), `RotarySpeakerNode` (`0`=speed, `mix`, `horn_drum_balance_pct`, `drive_saturation_db`, `mic_spread_deg`), `SpatialRoomNode` (`rt60`, `mix`), `MultibandDynamicsProcessor` (`master_output_gain_db`, `master_dry_wet`), and `AutoWah` (`base_freq_hz`, `mix`, `resonance_q`, `sensitivity`, `sweep_range_octaves`, `drive_db`).
- **Exotic Sound Design, AutoTune & Spectral (`SetParam`, zero-alloc, finite-guarded)**: all 15 `zero_gravity_fluid` nodes, `AutoTuneNode` (`0`=speed, `1`=formant preservation), `QuantumStateVectorOscillator`, `SubHarmonicQuantumTunnelingFilter`, `RelativisticDopplerShiftNode`, `StochasticQuantumDecoherenceNoise`, and `SpectralResynthesisEngine` (`0`=fundamental Hz, `1`=morph, `2`=inharmonicity, `3`=odd/even, `4`=tilt dB, `5`=formant shift, `6`=noise gain).
- **Node-Kind-Aware Core, Creative, Neural & `ai_mixing` FX Automation (`V28.5–V30.2`, `SetParam`, zero-alloc, finite-guarded)**: Targeted `node.<idx>.<param>` automation lanes (including `macro_bindings` fan-out) and targeted `modulation_links` resolve parameter names against each node's canonical type via `NodeFactory::resolve_canonical` (supporting all 1,821 catalog aliases): `EffectDelay` (`delay_time`/`delay_time_sec`, `feedback`, `damp`/`damping`, `mix`), `EffectReverb` (`room_size`, `damp`/`damping`, `mix`), `ConvolutionReverb` (`mix`), `EffectChorus` (`rate`, `depth`, `mix`), `EffectFlanger` (`rate`, `depth`, `feedback`, `mix`), `EffectPhaser` (`rate`, `depth`, `feedback`, `stages`, `mix`), `NoiseGateNode` (`threshold`, `ratio`, `attack`, `release`), `DeesserNode` (`freq`, `threshold`, `ratio`, `attack`, `release`), `HarmonicExciterNode` (`freq`, `drive`, `blend`/`mix`), `MultibandCompressorNode` (`low_mid_freq`, `mid_high_freq`, `low_threshold`, `mid_threshold`, `high_threshold`), `FilterBiquad` (`freq`/`cutoff`, `q`/`res`, `gain_db`, `filter_type`), `LimiterNode` (`ceiling`, `release_time`), `MidSideNode` (`width`), `DistortionNode` (`drive`, `mix`, `tone`, `bit_depth`, `sample_reduction`), `BitcrusherNode` (`bit_depth`, `sample_rate_reduction`, `mix`), `WavefolderNode` (`drive`, `threshold`, `folds`, `mix`), `RingModulator` (`freq`, `waveform`), `FrequencyShifter` (`freq`), `PitchShifterNode` (`semitones`, `mix`), `GlitchGate` (`rate`, `pulse_width`), `GlitchStutter` (`active`, `stutter_len_frames`), `GlitchShuffle` (`shuffle_amount`), `TapeStop` (`active`/`stop`, `stop_time_sec`, `start_time_sec`), `AudioReverse` (`block_size`), `ParametricEqNode` (`band_0_gain`..`band_7_gain`, `band_0_freq`..`band_7_freq`), `MultiChannelSpectralEqualizerNode` (`band_0_gain`..`band_127_gain`), `NamAmpNode` (`drive`, `output_gain`, `gate_threshold`), `RnnoiseNode` (`suppression_db`), `AiAutoGainNode` (`target_lufs`), `DdspTimbreTransferNode` (`noise_level`), `SpectralNeuralResynthesizerNode` (`morph_amount`), `VocalPitchFormantCorrectorNode` (`correction_speed`, `formant_shift`), `NeuralAudioRepairNode` (`click_threshold`), `NeuralHarmonicExciterNode` (`drive`, `mix`), `AutomatedDynamicEqNode` (`notch_frequency_hz`, `max_cut_db`, `sidechain_threshold`), `NeuralTransientShaperNode` (`attack_gain`, `sustain_gain`), and `NeuralBassGeneratorNode` (`sub_octave_mix`).
- **Per-Track Microtonal Tuning**: `tuning_edo` and `tuning_root_hz` propagate via `ProcessContext::note_to_hz` into 38 pitched synth, sampler, organ, tracker, vocal, granular, spectral, molecular, and physical-modeling nodes (`Acid303Synth`, `BinauralEntrainmentGen`, `BowedStringNode`, `ChiptuneTrackerNode`, `Clavinet`, `CommutedPluckedStringNode`, `ConcertGrandPianoNode` with Railsback stretch, `DailySampler`, `DailyWavetableSynth`, `ElectricPiano`, `FreeReedNode`, `GenCodeNode`, `GlassArmonica`, `GlottalPulseNode`, `GranularCloudNode`, `GranularNode`, `HurdyGurdy`, `Koto`, `ModalSynthesisNode`, `MolecularVibrationResonatorNode`, `MultiSamplerNode`, `PercussionMembraneNode`, `PipeOrganNode`, `QuantumStateVectorOscillator`, `SamplerDevice`, `SamplerNode`, `Shakuhachi`, `SimdPolyWavetableOscillator`, `Sitar`, `SpectralResynthesisEngine`, `SpectrogramArtNode`, `SpringLatticeNode`, `StreamingSamplerNode`, `StruckIdiophoneResonatorNode`, `TonewheelOrganNode` with Hammond gear ratios, `VocalTractNode`, `VocoderNode`, `WaveguideBrassNode`).

---

## 4. Key Schema Invariants

1. **Deterministic Execution:** Given identical session `.toml` documents, audio renders produce bit-identical WAV/FLAC output across platforms.
2. **Schema Validation:** Presets and session files validate via `summoner_project::schema` and `summon validate <PROJECT_PATH>`.
3. **Channel Agnostic:** Track channels can be configured dynamically ($1$ mono, $2$ stereo, $4$ quad, or multi-bus surround).
