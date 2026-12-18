# Summoner Open Sample Packs (`.spack`)

This directory stores **only lightweight text files** in Git:
- `registry.toml` — pack catalog with download URLs, `blake3` checksums, licenses, and attribution.
- `presets/<pack-id>/*.preset.toml` — ready-to-play Summoner `DrumMachineDevice` kits referencing samples via `pack://<pack-id>/samples/...` (zero audio copied into Git or projects).

Large audio binaries live outside Git in `.spack` archives (unencrypted standard ZIP containers storing lossless `.flac` audio with `STORE` method 0 for instant zero-extraction streaming, plus `PACK.toml`, verbatim `LICENSE`, `ATTRIBUTION.md`, `presets/`, and `sfz/`).

For the full end-user guide, see [`docs/SAMPLE_PACKS.md`](../docs/SAMPLE_PACKS.md).

## Drop-In Install Folders

Drop `.spack` files into any of these directories for automatic discovery:
- **Windows:** `%LOCALAPPDATA%\Summoner\packs\`
- **macOS:** `~/Library/Application Support/Summoner/packs/`
- **Linux:** `~/.local/share/summoner/packs/` (or `$XDG_DATA_HOME/summoner/packs/`)
- **Override:** `SUMMONER_PACKS_DIR=/path/to/packs` (or `./local/packs/` during workspace development)

## Using Packs in Summoner

```bash
# List installed packs and registry catalog
summon pack list

# Inspect a pack's license, attribution, presets, and SFZ maps
summon pack inspect virtuosity-drums

# Install one or all official packs (verifies BLAKE3 digest automatically)
summon pack install virtuosity-drums
summon pack install --all

# Mount any external sample folder or archive without copying (lib://<name>/...)
summon pack mount my_drums "C:/Path/To/DrumSamples"
summon pack mounts

# Verify a local .spack archive's structure, LICENSE, ATTRIBUTION.md, and BLAKE3 hash
summon pack verify local/packs/virtuosity-drums-1.0.0.spack
```

In a project `.toml` song file, reference kits or individual samples without copying them:

```toml
[[tracks]]
id = 1
name = "Studio Kit"
instrument_preset = "pack://virtuosity-drums/presets/virtuosity_drums_studio.preset.toml"
```

## Rebuilding & Publishing Packs

```bash
# Download upstream sources, transcode WAV -> lossless FLAC, build local/packs/*.spack, and refresh registry.toml
python scripts/build_sample_packs.py --all

# Publish local/packs/*.spack to GitHub Releases (`packs-v1`) so `summon pack install` works for all users:
gh release create packs-v1 local/packs/*.spack --title "Summoner Official Open Sample Packs v1" --notes "Open-licensed (.spack) lossless FLAC drum packs with verbatim LICENSE & ATTRIBUTION.md."
```

## Included Libraries & Licenses

| Pack ID | Library | License | Authors | Upstream |
|---|---|---|---|---|
| `oramics-drum-machines` | Oramics Vintage Drum Machines (TR-909, LinnDrum LM-2, CR-78, TR-808, TR-505, MRK-2) | `CC0-1.0` | Oramics Contributors, Hyperreal Archive | https://github.com/oramics/sampled |
| `virtuosity-drums` | Virtuosity Drums (multi-mic studio jazz kit) | `CC0-1.0` | Versilian Studios, Karoryfer Samples | https://github.com/sfzinstruments/virtuosity_drums |
| `sm-drums` | SM Drums (1960s Ludwig acoustic kit) | `CC0-1.0` | Scott McLean, Tod Stillwell, Suleiman Ali | https://github.com/sfzinstruments/SMDrums |
| `karoryfer-frankensnare` | Karoryfer Frankensnare | `CC0-1.0` | Karoryfer Samples | https://github.com/sfzinstruments/karoryfer.frankensnare |
| `karoryfer-big-rusty-drums` | Karoryfer Big Rusty Drums | `CC0-1.0` | Karoryfer Samples | https://github.com/sfzinstruments/karoryfer.big-rusty-drums |
| `karoryfer-swirly-drums` | Karoryfer Swirly Drums | `CC0-1.0` | Karoryfer Samples | https://github.com/sfzinstruments/karoryfer.swirly-drums |
| `muldjord-kit` | DrumGizmo MuldjordKit (Tama Superstar) | `CC-BY-4.0` | Lars Muldjord, DrumGizmo Team | https://github.com/sfzinstruments/DrumGizmo.MuldjordKit |
| `salamander-drumkit` | Salamander Drumkit | `CC-BY-SA-3.0` | Alexander Holm, kinwie | https://github.com/studiorack/salamander-drumkit |
| `avl-drumkits` | AVL Drumkits (Black Pearl, Red Zeppelin, Blonde Bop) | `CC-BY-SA-3.0` | Glen MacArthur (AVLinux), Robin Gareus | https://github.com/studiorack/avl-drumkits |
