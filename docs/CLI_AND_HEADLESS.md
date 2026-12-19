# Summoner DAW — CLI & Headless Operation

This document covers command-line flags, offline rendering commands, the **UDP OSC Remote Control Server**, and **MIDI Clock Synchronization** interfaces provided by `summon`.

---

## 1. CLI Commands & Headless Execution

The CLI binary (`summon`) provides full access to the audio engine, allowing offline rendering, script automation, diagnostics, and headless CI execution without running a GUI.

### Command Reference

```bash
# Play a session file live (optionally sending 24 PPQN MIDI clock)
summon play [PROJECT_PATH] [--midi-clock-out <DEVICE>]

# Launch the GPU-accelerated GUI (or capture a 19-view Dark/Light screenshot tour)
summon gui [PROJECT_PATH] [--screenshot-tour <OUT_DIR>]

# Initialize a new project, inspect history, diff, normalize, migrate, or watch
summon init [PATH]
summon watch [PROJECT_PATH]
summon diff [PROJECT_A] [PROJECT_B]
summon normalize-project [PROJECT_PATH]
summon migrate [PROJECT_PATH]
summon commit-history [PROJECT_PATH]
summon profile [PROJECT_PATH]

# Render a session file offline to WAV (bit-exact, 16-bit or 24-bit), stub, or batch
summon render-wav [PROJECT_PATH] [OUTPUT_WAV_PATH] [--frames <N>] [--sample-rate <HZ>] [--bit-depth 16|24] [--normalize-lufs <LUFS>] [--dither none|tpdf|shaped] [--stems <DIR>]
summon render-stub [PROJECT_PATH] [--frames <N>]
summon render-batch [MANIFEST_PATH]

# Export individual track stems (+ optional master) or Dolby Atmos ADM BWF
summon export-stems [PROJECT_PATH] [OUTPUT_DIR] [--bit-depth 16|24] [--sample-rate <HZ>] [--frames <N>] [--normalize-lufs <LUFS>] [--dither none|tpdf|shaped] [--include-master]
summon export-adm [PROJECT_PATH] [OUTPUT_ADM_PATH]

# Audio conversion, stem separation, transient slicing & tempo estimation
summon convert [INPUT_PATH] [OUTPUT_PATH] [--format=flac]
summon stem-split [INPUT_WAV] [OUTPUT_DIR]
summon auto-slice [ASSET_PATH] [OUTPUT_TOML] [--threshold 0.15] [--algorithm spectral_flux]
summon tempo-map [PROJECT_PATH]

# Assets, presets & SFZ conversion
summon asset-add [PROJECT_PATH] [WAV_PATH]
summon asset-verify [PROJECT_PATH]
summon sfz-convert [SFZ_DIR] [OUTPUT_DIR]
summon load-preset [PRESET_TOML] [SAMPLES_BASE_DIR]
summon bake-presets [PRESET_DIR]

# Generative composition, humanization, automation thinning & harmony
summon generate-template <19edo-idm|idm-crown-jewel|synthwave> [OUTPUT_TOML]
summon generate-pattern [PROJECT_PATH] [TRACK_ID] [--algo markov2|cellular_automata] [--rule 30] [--generations 4]
summon generate-melody [SEED_NOTES] [LENGTH]
summon harmonize [PROJECT_PATH] [--style=idm-modal] [--tonic=0] [--bars=4] [--seed=42] [--output=OUT_TOML]
summon harmony-suggest [PROJECT_PATH]
summon humanize [PROJECT_PATH] [TRACK_ID]
summon thin-automation [PROJECT_PATH]
summon tune [PROJECT_PATH] [SCL_PATH]

# Inspect microtonal tunings (.scl / N-EDO / built-in presets)
summon tuning-info [--preset <NAME> | --edo <N>] [--ref-hz 440.0] [--list] [--json]

# Live scripting, plugins, Wasm packaging & embedded image generation
summon list-scripts [PROJECT_PATH]
summon eval-script [PROJECT_PATH] [SCRIPT_PATH]
summon scan-plugin [PLUGIN_PATH]
summon package-wasm [SRC]
summon list-devices
summon analyze-crash-dump [FILE_OR_DIR]
summon-build-pi-img [OUTPUT_DIR] [--target pi5|pizero2w]

# Manage open .spack sample packs and external library mounts (see docs/SAMPLE_PACKS.md)
summon pack list [--registry <PATH>]
summon pack inspect <PACK_ID_OR_PATH>
summon pack verify <SPACK_PATH> [--blake3 <HEX>]
summon pack install <PACK_ID|--all> [--registry <PATH>] [--dir <DIR>]
summon pack mount <NAME> <DIR_OR_ARCHIVE>
summon pack mounts

# Verify zero simulated capabilities (CI gate)
summon capabilities [--deny-simulated]

# Hardware latency probe, benchmarks & zero-alloc soak tests
summon latency-probe [--sample-rate <N>] [--block-size <S>] [--budget-ms <M>] [--json]
summon benchmark [PROJECT_PATH] [--frames <N>] [--runs <R>] [--block-size <B>] [--json]
summon soak [--tracks <N>] [--blocks <B>] [--block-size <S>] [--json]

# Validate session schema (exits 1 on errors)
summon validate [PROJECT_PATH]

# Version control & patch / plugin export
summon patch-export [PROJECT_PATH]
summon patch-export-clap [PROJECT_PATH] [OUTPUT_DIR]
summon patch-to-pr [PROJECT_DIR] [--repo owner/repo] [--title "TITLE"]
summon undo [PROJECT_DIR]
summon redo [PROJECT_DIR]

# Print CLI usage (--help, -h, help, --version, -v)
summon --help
```

---

## 2. UDP OSC Remote Control Server

Summoner includes an embedded **UDP Open Sound Control (OSC) Server** (default UDP port `8000`) for remote playback and parameter control.

### Supported OSC Messages

| OSC Address | Arguments | Description |
| :--- | :--- | :--- |
| `/play` | None | Start session transport playback. |
| `/stop` | None | Stop session transport playback and reset playhead to zero. |
| `/bpm` | `[float]` | Update transport tempo in BPM dynamically. |
| `/param` | `[u64, f32]` | Set parameter by numeric `ParamId` (e.g., `"/param", 1001, 0.75`). |

---

## 3. MIDI Clock Synchronization

Summoner provides hardware-grade MIDI Clock synchronization in `summoner_core::midi_clock` and `summoner_engine::midi_engine`:

- **24 PPQN Generator:** Transmits `0xF8` MIDI Clock bytes every 1/24th of a quarter-note beat during playback.
- **Start / Stop / Continue:** Emits `0xFA` (Start), `0xFC` (Stop), and `0xFB` (Continue) System Real-Time messages.
- **Receiver / External Sync:** Listens to incoming MIDI clock streams to follow external transport tempo.
