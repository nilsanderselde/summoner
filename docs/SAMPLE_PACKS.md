# Sample Packs (`.spack`) & External Sample Libraries

Summoner loads high-quality acoustic and electronic sample libraries **directly by external reference** — never extracting archives to disk and never copying gigabytes of audio into your song folders.

---

## 1. Quick Start — Installing Official Drum Packs

Summoner ships a text-only pack catalog in [`packs/registry.toml`](../packs/registry.toml) along with 33 ready-to-play drum kit presets in [`packs/presets/`](../packs/presets/).

```bash
# See all installed and downloadable packs
summon pack list

# Install a single pack (downloads, verifies BLAKE3 hash, and mounts automatically)
summon pack install virtuosity-drums

# Or install all official open-licensed packs at once
summon pack install --all

# Inspect a pack's license, attribution, presets, and SFZ instruments
summon pack inspect virtuosity-drums

# Verify a local .spack file's structure, LICENSE, ATTRIBUTION.md, and BLAKE3 checksum
summon pack verify path/to/virtuosity-drums-1.0.0.spack
```

---

## 2. Where Summoner Looks for Packs (Drop-In Folders)

Drop any `.spack` file (or unpacked pack folder containing `PACK.toml`) into any of these locations and Summoner discovers it automatically:

| Platform | Default User Packs Directory |
| :--- | :--- |
| **Windows** | `%LOCALAPPDATA%\Summoner\packs\` |
| **macOS** | `~/Library/Application Support/Summoner/packs/` |
| **Linux** | `~/.local/share/summoner/packs/` (or `$XDG_DATA_HOME/summoner/packs/`) |
| **Custom Override** | Set environment variable `SUMMONER_PACKS_DIR=/path/to/packs` |
| **Workspace Dev** | `./local/packs/` or `./packs/` inside the project workspace |

---

## 3. Mounting Your Own External Sample Folders (Zero Copying)

You can reference any existing non-DRM sample library on your computer (WAV, FLAC, AIFF, OGG, MP3, SFZ, or DecentSampler `.dslibrary` / `.zip` archives) without copying files into your project:

```bash
# Mount an external folder under a logical name (`lib://my_drums/...`)
summon pack mount my_drums "C:\Users\You\Music\DrumSamples"

# List all configured external mounts
summon pack mounts
```

Mounts are saved in your user `mounts.toml` next to your packs folder (e.g. `%LOCALAPPDATA%\Summoner\mounts.toml`). You can also declare portable per-project mounts directly inside a song `.toml` file:

```toml
[[library_mounts]]
name = "studio_samples"
path = "D:/Samples/MyAcousticKit"
read_only = true
```

---

## 4. Referencing Packs & Samples in Songs

Summoner supports three external URI forms anywhere a preset or audio clip path is accepted:

| URI Scheme | Example | Meaning |
| :--- | :--- | :--- |
| `pack://` | `pack://virtuosity-drums/presets/virtuosity_drums_studio.preset.toml` | Preset, SFZ, or sample inside an installed `.spack` archive |
| `lib://` | `lib://my_drums/kicks/909_kick.wav` | File inside a user-mounted external library folder or archive |
| `<archive>#` | `D:/Packs/custom.spack#samples/snare.flac` | Direct entry inside a `.spack`, `.dslibrary`, or `.zip` archive |

### Example: Using a `.spack` Drum Kit on a Track

```toml
[[tracks]]
id = 1
name = "Acoustic Kit"
channels = 2
gain = 0.90
send_to_master = true
instrument_preset = "pack://virtuosity-drums/presets/virtuosity_drums_studio.preset.toml"
```

### Example: Referencing a Single Sample as an Audio Clip

```toml
[[tracks.audio_clips]]
id = "clip_1"
name = "909 Kick"
asset_id = "kick_909"
start_beat = 0.0
duration_beats = 1.0
file_path = "pack://oramics-drum-machines/samples/TR-909/bd01.flac"
```

---

## 5. Inside the Open `.spack` Format

A `.spack` file is a **standard, unencrypted ZIP archive** storing lossless `.flac` audio with `STORE` (method 0) compression so Summoner reads the ZIP central directory once and decodes samples straight into memory via `symphonia` with zero temporary extraction:

```text
virtuosity-drums-1.0.0.spack
├── PACK.toml          # Pack ID, version, SPDX license, authors, upstream URL
├── LICENSE            # Verbatim upstream license text
├── ATTRIBUTION.md     # Credits & provenance
├── presets/           # Ready-to-play Summoner .preset.toml drum kits
├── sfz/               # Velocity-layered & round-robin .sfz instruments
└── samples/           # Lossless .flac audio
```

Anyone can rename a `.spack` file to `.zip` and inspect its contents and license files directly.

---

## 6. Official Open-Licensed Drum Packs

All official packs use open licenses allowing legal redistribution and music production (`CC0-1.0`, `CC-BY-4.0`, or `CC-BY-SA-3.0`), with each library kept in its own `.spack` for clean license separation:

| Pack ID | Library | License | Presets Included |
| :--- | :--- | :--- | :--- |
| `oramics-drum-machines` | Oramics Vintage Drum Machines (TR-909, TR-808, TR-505, LinnDrum LM-2, CR-78, MRK-2) | `CC0-1.0` | 9 kits (per-machine + Studio / Tight IDM / Deep Dub) |
| `virtuosity-drums` | Virtuosity Drums (multi-mic studio jazz kit) | `CC0-1.0` | 3 kits + 419 SFZ maps |
| `sm-drums` | SM Drums (1960s Ludwig acoustic kit) | `CC0-1.0` | 3 kits + 37 SFZ maps |
| `karoryfer-frankensnare` | Karoryfer Frankensnare | `CC0-1.0` | 3 kits + 309 SFZ maps |
| `karoryfer-big-rusty-drums` | Karoryfer Big Rusty Drums | `CC0-1.0` | 3 kits + 347 SFZ maps |
| `karoryfer-swirly-drums` | Karoryfer Swirly Drums (brushes & hand perc) | `CC0-1.0` | 3 kits + 152 SFZ maps |
| `muldjord-kit` | DrumGizmo MuldjordKit (Tama Superstar) | `CC-BY-4.0` | 3 kits + 17 SFZ maps |
| `salamander-drumkit` | Salamander Drumkit | `CC-BY-SA-3.0` | 3 kits + 9 SFZ maps |
| `avl-drumkits` | AVL Drumkits (Black Pearl, Red Zeppelin, Blonde Bop) | `CC-BY-SA-3.0` | 3 kits + 5 SFZ maps |

> **Building packs locally from upstream sources:** Maintainers or users who prefer to build `.spack` archives directly from upstream GitHub repositories can run `python scripts/build_sample_packs.py --all` (requires `git`, `python`, and `ffmpeg`; staging files are automatically cleaned up after verification).
