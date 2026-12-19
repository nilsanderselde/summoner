# Summoner DAW

[![Summoner CI](https://github.com/nilsanderselde/Summoner/actions/workflows/summoner-ci.yml/badge.svg)](https://github.com/nilsanderselde/Summoner/actions/workflows/summoner-ci.yml)
[![License: AGPL v3](https://img.shields.io/badge/License-AGPL_v3-blue.svg)](https://www.gnu.org/licenses/agpl-3.0)

**Summoner** is a deterministic, microtonal, headless-first Digital Audio Workstation (DAW) built in Rust. It combines low-latency real-time DSP, microtonal harmony engines (N-EDO, Scala `.scl`/`.kbm`), generative music sequencing, Git-backed project versioning, and an egui-based interface.

---

## Key Features

- **Headless-First Architecture**: Full CLI engine for rendering, pattern generation, auto-slicing, and preset loading (`summon play`, `summon render-wav`, `summon sfz-convert`, `summon generate-pattern`).
- **Low-Latency Audio & SIMD DSP**: Pre-allocated zero-alloc audio graph callbacks with SIMD-accelerated synthesis primitives (wide `f32x4`).
- **Microtonal & Harmonic Bus**: Dynamic N-EDO tuning systems, custom scales, pitch-class mapping, and real-time chord suggestion engines.
- **Git Micro-Commit Engine**: Native Git DAG tracking for every state mutation with built-in `undo`/`redo` and automated patch branch PR generation.
- **Generative Engines**: Higher-order Markov chains and 1D cellular automata (Rule 30, Rule 90) for rhythm and melody synthesis.
- **Modular GUI**: Cross-platform egui interface featuring Arranger, Node Graph Editor, Piano Roll, Macro Rack, Console Mixer, and Live Stage View.
- **Open Sample Packs (`.spack`) & External Mounts**: Zero-extraction lossless FLAC sample packs (`pack://...`) and external sample library mounts (`lib://...`) with embedded SPDX license & attribution metadata — never copying audio into your project folders.

---

## Quickstart

### Headless CLI

```bash
# Build the headless CLI
cargo build --release -p summon

# Initialize a new Summoner project (creates my_project/summoner_session.toml)
cargo run -p summon -- init my_project --template=Default

# Or generate a starter 19-EDO IDM project directly
cargo run -p summon -- generate-template 19edo-idm my_project/summoner_session.toml

# Validate project TOML and render offline to WAV
cargo run -p summon -- validate my_project/summoner_session.toml
cargo run -p summon -- render-wav my_project/summoner_session.toml output.wav

# Play audio live
cargo run -p summon -- play my_project/summoner_session.toml
```

### Graphical Interface

```bash
# Launch GUI
cargo run -p summon --features gui -- gui

# Capture a 19-view Dark & Light Theme screenshot tour
cargo run -p summon --features gui -- gui --screenshot-tour out_screenshots
```

### Sample Packs & External Libraries

Summoner loads open `.spack` sample packs and your existing sample folders by external reference (zero extraction, zero copying into projects):

```bash
# List installed and available official open-licensed drum packs
cargo run -p summon -- pack list

# Install a pack (verifies BLAKE3 checksum automatically) or install all packs
cargo run -p summon -- pack install virtuosity-drums
cargo run -p summon -- pack install --all

# Mount any external sample directory without copying (`lib://my_drums/...`)
cargo run -p summon -- pack mount my_drums "/path/to/your/samples"
```

Drop `.spack` files into `%LOCALAPPDATA%\Summoner\packs\` (Windows), `~/Library/Application Support/Summoner/packs/` (macOS), or `~/.local/share/summoner/packs/` (Linux), or set `SUMMONER_PACKS_DIR`. See [docs/SAMPLE_PACKS.md](docs/SAMPLE_PACKS.md) and [packs/README.md](packs/README.md) for full instructions, URI syntax, and attribution.

---

## Architecture

| Crate | Responsibilities |
|---|---|
| [`summoner_core`](crates/summoner_core) | Core data structures, audio node traits, transport clock, memory allocator guard, voice pool. |
| [`summoner_dsp`](crates/summoner_dsp) | SIMD DSP algorithms, oscillators, filters, modulators, physical models, sampler, granular synth, drum kits, effects. |
| [`summoner_engine`](crates/summoner_engine) | Multi-track `GraphRunner`, topological PDC, work-stealing `RtWorkerPool`, `NodeFactory`, live CPAL/MIDI I/O, stem bounce. |
| [`summoner_harmony`](crates/summoner_harmony) | Microtonal tuning (N-EDO, `.scl`), harmonic bus, voice-led progression generator, chord suggestions, scale snapping. |
| [`summoner_project`](crates/summoner_project) | Project schema, TOML serialization, Git micro-commit DAG, asset hashing. |
| [`summoner_sequencer`](crates/summoner_sequencer) | Automation timeline, step sequencers, generative engines (Markov, Cellular Automata). |
| [`summoner_gui`](crates/summoner_gui) | Graphical user interface views (Arranger, Node Graph, Piano Roll, Mixer, Stage View). |
| [`summon`](crates/summon) | Headless CLI application and audio stream runtime. |

---

## License

Copyright (C) 2026 nilsanderselde.
Licensed under the [GNU Affero General Public License v3.0](https://www.gnu.org/licenses/agpl-3.0.html).
