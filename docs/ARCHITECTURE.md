# Summoner DAW — System Architecture

This document details the software architecture, crate topology, real-time audio thread constraints, and asset storage model of **Summoner DAW**.

---

## 1. Core Principles

- **Determinism First:** Given identical project configurations, audio buffers, and seed states, `summon` MUST produce bit-identical rendered audio output across all systems and operating systems.
- **Real-Time Audio Safety:** Zero heap allocation (`malloc`/`free`) and zero locking primitives (mutexes, sync channels) inside the DSP render loop (`process_block`).
- **Headless Native:** The engine core is decoupled from rendering and UI. All synthesis, sequencing, and processing functionality is accessible via the CLI daemon (`summon.exe`).
- **Declarative State:** Complete session state is represented in human-readable, Git-friendly plain-text `.toml` files.

---

## 2. Workspace Topology & Crate Division

The project is structured as a modular Rust workspace (2021 edition):

```
summoner/
├── Cargo.toml
├── docs/                      # Open-source technical documentation
├── crates/
│   ├── summon                 # CLI binary, headless renderer & GUI launcher
│   ├── summoner_core          # Lock-free buffers, signal graph, AudioNode traits, AllocGuard
│   ├── summoner_dsp           # SIMD DSP algorithms, physical models, effects, samplers
│   ├── summoner_engine        # GraphRunner, NodeFactory, live CPAL/MIDI I/O, stem bounce
│   ├── summoner_harmony       # Global Harmonic Bus, N-EDO/Scala tuning, progression generator
│   ├── summoner_project       # TOML schema, .spack library resolver, libgit2 micro-commit DAG
│   ├── summoner_sequencer     # Timeline scheduling, pattern tools, MIDI FX & gesture engines
│   └── summoner_gui           # GPU-accelerated UI (eframe/egui), NodeGraph & Modern Studio
└── fuzz/                      # LibFuzzer targets for DSP algorithms
```

### Crate Responsibilities

- **`summon` (CLI App):** Binary wrapper providing command-line parsing, headless rendering (`summon render-wav`, `summon export-stems`), live audio playback (`summon play`), GUI launch (`summon gui`), UDP OSC server, `.spack` management, and MIDI Clock outputs.
- **`summoner_core`:** Core abstractions including `AudioNode`, `AudioBuffer`, `SignalGraph`, `AllocGuard`, lock-free atomic ring buffers (`AudioRingBuffer`), and transport primitives.
- **`summoner_dsp`:** Zero-allocation audio generators and effects (`OscSaw`, `OscPulse`, `FilterLadder`, `FilterSVF`, `SpectralFreezeNode`, `FormantMorphFilterNode`, 8-band LR4 `MultibandCompressor8Node`), multi-sample streaming (`SamplerDevice`), procedural drum kits, and literature-grounded physical models.
- **`summoner_engine`:** Multi-track `GraphRunner`, topological PDC, work-stealing `RtWorkerPool`, `NodeFactory`, live CPAL audio/MIDI engines, `.spack` pack loader, and stem bounce/freeze utilities.
- **`summoner_harmony`:** Engine-wide reactive harmonic context (`HarmonicContext`), scale definitions, $N$-EDO tuning calculations, Scala (`.scl`/`.kbm`) parser, and voice-led progression generator.
- **`summoner_project`:** TOML project schema serialization/deserialization, automation curves, `.spack` registry/resolver, in-app `UserManual`, and embedded `libgit2` version control engine.
- **`summoner_sequencer`:** Euclidean/Markov/CA pattern generators, articulation gesture engines, MIDI effects, and live session looper.
- **`summoner_gui`:** Cross-platform GUI library powered by `eframe`/`egui`/`wgpu`. Includes Arranger, Piano Roll, NodeGraph modular routing editor, Mixer, StageView, Modern Studio inspector/device rack, and searchable Help modal.

---

## 3. Real-Time Audio Execution Model

```
                    ┌─────────────────────────┐
                    │      GUI / CLI Layer    │
                    └────────────┬────────────┘
                                 │ Atomically Queued
                                 │ Parameter Commands
                                 ▼
┌──────────────────────────────────────────────────────────────┐
│                    Audio Render Thread                       │
│                                                              │
│  ┌──────────────────┐   ┌─────────────────┐   ┌───────────┐  │
│  │ Global Harmonic  │──►│ NodeGraph DSP   │──►│ Multi-Bus │  │
│  │ Context (N-EDO)  │   │ Evaluation Loop │   │ Master    │  │
│  └──────────────────┘   └─────────────────┘   └───────────┘  │
│          Zero Allocation | Lock-Free | Bit-Exact            │
└──────────────────────────────────────────────────────────────┘
```

### Real-Time Thread Constraints

1. **Zero Heap Allocation:** Allocating memory (`Box::new`, `Vec::push`, string operations) is prohibited inside `process_block`. All audio buffers, node state, and delay lines are pre-allocated during initial graph construction.
2. **Lock-Free Parameter Sync:** GUI-to-Audio parameter updates are transferred exclusively using atomic variables (`AtomicF32`, `AtomicU32`) or lock-free SPSC queues (`AtomicRingBuffer`).
3. **Graph Evaluation:** The DSP node graph is evaluated block-by-block using static buffer allocations. Topological execution order is pre-computed on graph updates, eliminating dynamic traversal overhead during audio rendering.

---

## 4. Content-Addressed Asset Storage

Audio assets, sample banks, and audio clips are referenced and indexed by their **BLAKE3 content hash**, rather than fragile relative file paths.

- **Sample Deduplication:** Identical audio files stored in different locations are recognized and loaded once based on content hash.
- **Project Portability:** Session files refer to sample content hashes, making project sharing across directories or machines robust against broken path references.
