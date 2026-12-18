#!/usr/bin/env python3
"""
Reproducible builder for Summoner open `.spack` sample packs.

Downloads legally redistributable (CC0 / Public Domain / CC-BY / CC-BY-SA) drum
libraries into `local/packs_staging/` (gitignored), converts uncompressed WAV/AIFF
samples to lossless FLAC via ffmpeg (keeping existing FLAC/OGG untouched), embeds
verbatim LICENSE + ATTRIBUTION.md + PACK.toml + SFZ mappings + curated Summoner
`.preset.toml` drum kits, writes standard uncompressed-ZIP `.spack` archives into
`local/packs/`, and updates `packs/registry.toml` + lightweight `packs/presets/`.

Usage:
    python scripts/build_sample_packs.py --all
    python scripts/build_sample_packs.py virtuosity-drums oramics-drum-machines
    python scripts/build_sample_packs.py --list
"""

from __future__ import annotations

import argparse
import concurrent.futures
import os
import re
import shutil
import subprocess
import sys
import urllib.request
import zipfile
from dataclasses import dataclass, field
from pathlib import Path
from typing import Dict, List, Optional, Tuple

ROOT = Path(__file__).resolve().parent.parent
STAGING_DIR = ROOT / "local" / "packs_staging"
OUT_PACKS_DIR = ROOT / "local" / "packs"
REGISTRY_PATH = ROOT / "packs" / "registry.toml"
REPO_PRESETS_DIR = ROOT / "packs" / "presets"
RELEASE_BASE_URL = "https://github.com/nilsanderselde/summoner/releases/download/packs-v1"

AUDIO_EXTS = {".wav", ".aif", ".aiff", ".flac", ".ogg"}
TRANSCODE_TO_FLAC = {".wav", ".aif", ".aiff"}

# Standard GM drum note metadata: (midi_note, canonical_name, choke_group, pan, decay_sec, keywords)
GM_DRUM_SLOTS: List[Tuple[int, str, Optional[int], float, float, Tuple[str, ...]]] = [
    (36, "Kick", None, 0.0, 0.70, ("kick", "bd", "bassdrum", "bass_drum", "bass-drum", "kd")),
    (37, "Sidestick / Rim", None, -0.10, 0.25, ("sidestick", "side_stick", "rim", "xstick", "crossstick", "rs")),
    (38, "Snare", None, -0.05, 0.55, ("snare", "sd", "snr", "frankensnare")),
    (39, "Hand Clap", None, 0.08, 0.35, ("clap", "cp", "handclap")),
    (40, "Snare Rimshot", None, -0.05, 0.50, ("rimshot", "rim_shot", "snare_rim", "snarerim", "flam")),
    (42, "Hi-Hat Closed", 1, -0.25, 0.22, ("hh_closed", "hhclosed", "closed_hh", "closedhh", "chh", "cl_hat", "clhat", "hat_closed", "hatclosed", "hihat_c", "hihatc", "hhc", "ch_", "hat_cl", "tight")),
    (44, "Hi-Hat Pedal", 1, -0.25, 0.20, ("pedal", "hhp", "foot", "chick", "hh_ped")),
    (46, "Hi-Hat Open", 1, -0.25, 0.85, ("hh_open", "hhopen", "open_hh", "openhh", "ohh", "op_hat", "ophat", "hat_open", "hatopen", "hihat_o", "hihato", "hho", "oh_", "hat_op", "sizzle", "loose")),
    (41, "Floor Tom Low", None, 0.45, 0.90, ("floortom", "floor_tom", "floor-tom", "ftom", "tom_low", "tomlow", "lowtom", "low_tom", "lt_", "tom3", "tom4", "tom_3", "tom_4")),
    (45, "Mid Tom", None, 0.15, 0.75, ("midtom", "mid_tom", "mid-tom", "mtom", "mt_", "tom2", "tom_2", "racktom2", "rack_tom_2")),
    (48, "High Tom", None, -0.15, 0.65, ("hightom", "high_tom", "high-tom", "hitom", "htom", "ht_", "tom1", "tom_1", "racktom", "rack_tom")),
    (49, "Crash 1", None, -0.40, 1.80, ("crash", "cr_", "cr1", "crash1", "crash_1", "crashl", "crash_l")),
    (57, "Crash 2", None, 0.40, 1.80, ("crash2", "crash_2", "crashr", "crash_r", "cr2")),
    (51, "Ride", None, 0.35, 1.60, ("ride", "rd_", "rd1", "cym_ride")),
    (53, "Ride Bell", None, 0.35, 1.40, ("bell", "ride_bell", "ridebell", "rdbell")),
    (52, "China", None, 0.45, 1.60, ("china", "ch_cym", "swish")),
    (55, "Splash", None, -0.30, 1.10, ("splash", "spl_")),
    (56, "Cowbell", None, 0.20, 0.40, ("cowbell", "cb_", "cow_bell")),
    (54, "Tambourine / Shaker", None, 0.25, 0.45, ("tamb", "shaker", "maraca", "cabasa", "clave", "guiro")),
    (60, "Perc / Wood / Conga", None, -0.20, 0.45, ("conga", "bongo", "timbale", "woodblock", "agogo", "perc", "brush", "swirl", "scrape")),
]


@dataclass
class PackSpec:
    id: str
    name: str
    version: str
    license_spdx: str
    authors: List[str]
    upstream_url: str
    attribution: str
    description: str
    tags: List[str]
    zip_url: Optional[str] = None
    git_url: Optional[str] = None
    subdir_filter: Optional[str] = None
    per_subfolder_kits: bool = False
    fallback_license_text: str = ""


PACK_SPECS: List[PackSpec] = [
    PackSpec(
        id="oramics-drum-machines",
        name="Oramics Vintage Drum Machines",
        version="1.0.0",
        license_spdx="CC0-1.0",
        authors=["Oramics Contributors", "Hyperreal Drum Machine Archive"],
        upstream_url="https://github.com/oramics/sampled",
        attribution="Vintage drum machine samples curated by Oramics (https://github.com/oramics/sampled), Public Domain / CC0.",
        description="Classic electronic drum machines (TR-909, LinnDrum LM-2, CR-78, DM series) in lossless FLAC with per-machine Summoner drum kits.",
        tags=["drums", "electronic", "drum-machine", "909", "linndrum", "cr-78", "cc0"],
        git_url="https://github.com/oramics/sampled.git",
        subdir_filter="DM",
        per_subfolder_kits=True,
        fallback_license_text="CC0 1.0 Universal (Public Domain Dedication)\nSource: https://github.com/oramics/sampled (DM/ directory)\n",
    ),
    PackSpec(
        id="avl-drumkits",
        name="AVL Drumkits (Black Pearl, Red Zeppelin, Blonde Bop)",
        version="1.0.0",
        license_spdx="CC-BY-SA-3.0",
        authors=["Glen MacArthur (AVLinux)", "Robin Gareus", "StudioRack"],
        upstream_url="https://github.com/studiorack/avl-drumkits",
        attribution="AVL Drumkits by Glen MacArthur (AVLinux), packaged via StudioRack (https://github.com/studiorack/avl-drumkits). Licensed under CC-BY-SA-3.0.",
        description="Multi-velocity acoustic drum kits (Black Pearl, Red Zeppelin, Blonde Bop) ready for rock, funk, and jazz.",
        tags=["drums", "acoustic", "rock", "jazz", "sfz", "cc-by-sa"],
        zip_url="https://github.com/studiorack/avl-drumkits/releases/download/v1.1.0/avl-drumkits.zip",
        fallback_license_text="Creative Commons Attribution-ShareAlike 3.0 Unported (CC-BY-SA-3.0)\nOriginal samples by Glen MacArthur (AVLinux).\nSource: https://github.com/studiorack/avl-drumkits\n",
    ),
    PackSpec(
        id="salamander-drumkit",
        name="Salamander Drumkit",
        version="1.0.0",
        license_spdx="CC-BY-SA-3.0",
        authors=["Alexander Holm", "kinwie", "StudioRack"],
        upstream_url="https://github.com/studiorack/salamander-drumkit",
        attribution="Salamander Drumkit recorded by Alexander Holm, SFZ mapping by kinwie (https://github.com/studiorack/salamander-drumkit). Licensed under CC-BY-SA-3.0.",
        description="Organic garage-recorded acoustic drum kit with detailed snare and hi-hat velocity layers.",
        tags=["drums", "acoustic", "garage", "indie", "sfz", "cc-by-sa"],
        zip_url="https://github.com/studiorack/salamander-drumkit/releases/download/v1.0.0/salamander-drumkit.zip",
        fallback_license_text="Creative Commons Attribution-ShareAlike 3.0 Unported (CC-BY-SA-3.0)\nRecorded by Alexander Holm.\nSource: https://github.com/studiorack/salamander-drumkit\n",
    ),
    PackSpec(
        id="muldjord-kit",
        name="DrumGizmo MuldjordKit",
        version="1.0.0",
        license_spdx="CC-BY-4.0",
        authors=["Lars Muldjord", "DrumGizmo Team", "sfzinstruments"],
        upstream_url="https://github.com/sfzinstruments/DrumGizmo.MuldjordKit",
        attribution="MuldjordKit recorded by Lars Muldjord for DrumGizmo, SFZ port by sfzinstruments (https://github.com/sfzinstruments/DrumGizmo.MuldjordKit). Licensed under CC-BY-4.0.",
        description="Heavy rock and metal Tama Superstar acoustic drum kit with deep velocity layers and round-robins.",
        tags=["drums", "acoustic", "rock", "metal", "sfz", "cc-by"],
        git_url="https://github.com/sfzinstruments/DrumGizmo.MuldjordKit.git",
        fallback_license_text="Creative Commons Attribution 4.0 International (CC-BY-4.0)\nCopyright Lars Muldjord / DrumGizmo.\nSource: https://github.com/sfzinstruments/DrumGizmo.MuldjordKit\n",
    ),
    PackSpec(
        id="karoryfer-frankensnare",
        name="Karoryfer Frankensnare",
        version="1.0.0",
        license_spdx="CC0-1.0",
        authors=["Karoryfer Samples"],
        upstream_url="https://github.com/sfzinstruments/karoryfer.frankensnare",
        attribution="Frankensnare by Karoryfer Samples (https://github.com/sfzinstruments/karoryfer.frankensnare), CC0 1.0 Public Domain.",
        description="Deeply sampled collection of acoustic snare drums ranging from tight piccolo to massive booming snares.",
        tags=["drums", "snare", "acoustic", "sfz", "cc0"],
        zip_url="https://github.com/sfzinstruments/karoryfer.frankensnare/releases/download/v2.100/Frankensnare_2100.zip",
        fallback_license_text="CC0 1.0 Universal (Public Domain Dedication)\nAuthor: Karoryfer Samples\nSource: https://github.com/sfzinstruments/karoryfer.frankensnare\n",
    ),
    PackSpec(
        id="karoryfer-big-rusty-drums",
        name="Karoryfer Big Rusty Drums",
        version="1.0.0",
        license_spdx="CC0-1.0",
        authors=["Karoryfer Samples"],
        upstream_url="https://github.com/sfzinstruments/karoryfer.big-rusty-drums",
        attribution="Big Rusty Drums by Karoryfer Samples (https://github.com/sfzinstruments/karoryfer.big-rusty-drums), CC0 1.0 Public Domain.",
        description="Oversized, gritty vintage 1980s Polish acoustic drum kit with multi-mic recordings and round-robins.",
        tags=["drums", "acoustic", "vintage", "gritty", "sfz", "cc0"],
        git_url="https://github.com/sfzinstruments/karoryfer.big-rusty-drums.git",
        fallback_license_text="CC0 1.0 Universal (Public Domain Dedication)\nAuthor: Karoryfer Samples\nSource: https://github.com/sfzinstruments/karoryfer.big-rusty-drums\n",
    ),
    PackSpec(
        id="karoryfer-swirly-drums",
        name="Karoryfer Swirly Drums",
        version="1.0.0",
        license_spdx="CC0-1.0",
        authors=["Karoryfer Samples"],
        upstream_url="https://github.com/sfzinstruments/karoryfer.swirly-drums",
        attribution="Swirly Drums by Karoryfer Samples (https://github.com/sfzinstruments/karoryfer.swirly-drums), CC0 1.0 Public Domain.",
        description="Indie/punk acoustic drums and unusual percussion played with brushes and alternative beaters.",
        tags=["drums", "acoustic", "brushes", "indie", "sfz", "cc0"],
        git_url="https://github.com/sfzinstruments/karoryfer.swirly-drums.git",
        fallback_license_text="CC0 1.0 Universal (Public Domain Dedication)\nAuthor: Karoryfer Samples\nSource: https://github.com/sfzinstruments/karoryfer.swirly-drums\n",
    ),
    PackSpec(
        id="virtuosity-drums",
        name="Virtuosity Drums",
        version="1.0.0",
        license_spdx="CC0-1.0",
        authors=["Versilian Studios", "Karoryfer Samples"],
        upstream_url="https://github.com/sfzinstruments/virtuosity_drums",
        attribution="Virtuosity Drums by Versilian Studios & Karoryfer Samples (https://github.com/sfzinstruments/virtuosity_drums), CC0 1.0 Public Domain.",
        description="Contemporary studio jazz acoustic drum kit with 6 mixable microphone perspectives, deep velocity layers, and round-robins.",
        tags=["drums", "acoustic", "jazz", "studio", "multi-mic", "sfz", "cc0"],
        zip_url="https://github.com/sfzinstruments/virtuosity_drums/releases/download/v0.925/Virtuosity_Drums_v0.925.zip",
        fallback_license_text="CC0 1.0 Universal (Public Domain Dedication)\nAuthors: Versilian Studios & Karoryfer Samples\nSource: https://github.com/sfzinstruments/virtuosity_drums\n",
    ),
    PackSpec(
        id="sm-drums",
        name="SM Drums",
        version="1.0.0",
        license_spdx="CC0-1.0",
        authors=["Scott McLean", "Tod Stillwell", "Suleiman Ali"],
        upstream_url="https://github.com/sfzinstruments/SMDrums",
        attribution="SM Drums by Scott McLean, Tod Stillwell, and Suleiman Ali (https://github.com/sfzinstruments/SMDrums), Public Domain.",
        description="Deeply sampled collector 1960s Ludwig acoustic drum kit with extensive velocity layers and round-robins.",
        tags=["drums", "acoustic", "ludwig", "vintage", "sfz", "public-domain", "cc0"],
        git_url="https://github.com/sfzinstruments/SMDrums.git",
        fallback_license_text="Public Domain (SM Drums - Drums for the Masses)\nAuthors: Scott McLean, Tod Stillwell, Suleiman Ali\nSource: https://github.com/sfzinstruments/SMDrums\n",
    ),
]


def toml_escape(val: str) -> str:
    return val.replace("\\", "\\\\").replace('"', '\\"').replace("\r", "").replace("\n", "\\n")


def download_file(url: str, dest: Path) -> None:
    if dest.exists() and dest.stat().st_size > 0:
        print(f"  [cache] {dest.name} ({dest.stat().st_size / 1e6:.1f} MB)")
        return
    dest.parent.mkdir(parents=True, exist_ok=True)
    tmp = dest.with_suffix(dest.suffix + ".part")
    print(f"  [download] {url}")
    req = urllib.request.Request(url, headers={"User-Agent": "Summoner-PackBuilder/1.0"})
    with urllib.request.urlopen(req, timeout=120) as resp, open(tmp, "wb") as out:
        total = int(resp.headers.get("Content-Length") or 0)
        done = 0
        last_pct = -1
        while True:
            chunk = resp.read(256 * 1024)
            if not chunk:
                break
            out.write(chunk)
            done += len(chunk)
            if total > 0:
                pct = int(done * 100 / total)
                if pct >= last_pct + 20:
                    print(f"    {pct}% ({done / 1e6:.1f} / {total / 1e6:.1f} MB)", flush=True)
                    last_pct = pct
    tmp.replace(dest)


def fetch_upstream(spec: PackSpec) -> Path:
    src_dir = STAGING_DIR / spec.id / "upstream"
    marker = STAGING_DIR / spec.id / ".fetched"
    if marker.exists() and src_dir.exists():
        print(f"  [cache] upstream already fetched in {src_dir}")
        return src_dir

    src_dir.mkdir(parents=True, exist_ok=True)
    if spec.zip_url:
        zip_path = STAGING_DIR / spec.id / Path(spec.zip_url).name
        download_file(spec.zip_url, zip_path)
        print(f"  [extract] {zip_path.name} -> staging")
        with zipfile.ZipFile(zip_path, "r") as zf:
            zf.extractall(src_dir)
    elif spec.git_url:
        if (src_dir / ".git").exists():
            print(f"  [git] reusing existing clone in {src_dir}")
        else:
            if src_dir.exists():
                shutil.rmtree(src_dir)
            print(f"  [git clone] {spec.git_url}")
            subprocess.run(
                ["git", "clone", "--depth", "1", spec.git_url, str(src_dir)],
                check=True,
            )
    else:
        raise ValueError(f"PackSpec {spec.id} has neither zip_url nor git_url")

    marker.write_text("ok\n", encoding="utf-8")
    return src_dir


def find_license_text(src_dir: Path, spec: PackSpec) -> str:
    candidates = []
    for p in src_dir.rglob("*"):
        if not p.is_file():
            continue
        low = p.name.lower()
        if low in {"license", "license.txt", "license.md", "copying", "copying.txt"} or low.startswith("license"):
            if p.stat().st_size < 200_000:
                candidates.append(p)
    candidates.sort(key=lambda p: (len(p.parts), len(p.name)))
    for c in candidates:
        try:
            txt = c.read_text(encoding="utf-8", errors="replace").strip()
            if len(txt) >= 20:
                return txt + "\n"
        except OSError:
            pass
    return spec.fallback_license_text


def transcode_to_flac_task(pair: Tuple[Path, Path]) -> Tuple[Path, Optional[str]]:
    src, dst = pair
    if dst.exists() and dst.stat().st_size > 0:
        return dst, None
    dst.parent.mkdir(parents=True, exist_ok=True)
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-i",
        str(src),
        "-vn",
        "-c:a",
        "flac",
        "-compression_level",
        "5",
        str(dst),
    ]
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0:
        # Fallback: copy original file if ffmpeg rejects an exotic header
        return dst, res.stderr.strip() or f"ffmpeg exit {res.returncode}"
    return dst, None


def sanitize_rel(path: Path) -> str:
    return path.as_posix().lstrip("/")


def classify_gm_slot(rel_path: str) -> Optional[Tuple[int, str, Optional[int], float, float]]:
    low = rel_path.lower().replace("-", "_").replace(" ", "_")
    for midi_note, name, choke, pan, decay, keywords in GM_DRUM_SLOTS:
        for kw in keywords:
            if kw in low:
                return (midi_note, name, choke, pan, decay)
    return None


def parse_sfz_regions(sfz_text: str) -> List[Dict[str, str]]:
    """Lightweight SFZ parser extracting global/group/region opcodes (including key, lovel, hivel, sample)."""
    regions: List[Dict[str, str]] = []
    global_ops: Dict[str, str] = {}
    group_ops: Dict[str, str] = {}
    current: Optional[Dict[str, str]] = None
    section = ""
    default_path = ""

    # Handle #define macros if present
    defines: Dict[str, str] = {}
    for line in sfz_text.splitlines():
        m = re.match(r"^\s*#define\s+(\$\S+)\s+(.+?)\s*$", line)
        if m:
            defines[m.group(1)] = m.group(2)

    for raw_line in sfz_text.splitlines():
        line = raw_line.split("//", 1)[0].strip()
        if not line or line.startswith("#"):
            continue
        for k, v in defines.items():
            if k in line:
                line = line.replace(k, v)

        # Split headers cleanly
        parts = re.split(r"(<(?:control|global|master|group|region)>)", line, flags=re.IGNORECASE)
        for part in parts:
            part = part.strip()
            if not part:
                continue
            low = part.lower()
            if low in {"<control>", "<global>", "<master>", "<group>", "<region>"}:
                if current is not None:
                    regions.append(current)
                    current = None
                section = low
                if section == "<group>":
                    group_ops = dict(global_ops)
                elif section == "<region>":
                    current = dict(group_ops if group_ops else global_ops)
                    if default_path:
                        current.setdefault("_default_path", default_path)
                continue

            # Parse opcodes; sample= can contain spaces so grab it specially
            sample_match = re.search(r"\bsample=(.+?)(?=\s+[a-zA-Z_][a-zA-Z0-9_]*=|$)", part)
            sample_val = None
            if sample_match:
                sample_val = sample_match.group(1).strip()
                part = part[: sample_match.start()] + " " + part[sample_match.end() :]

            dp_match = re.search(r"\bdefault_path=(.+?)(?=\s+[a-zA-Z_][a-zA-Z0-9_]*=|$)", part)
            if dp_match:
                default_path = dp_match.group(1).strip().replace("\\", "/")
                part = part[: dp_match.start()] + " " + part[dp_match.end() :]

            target = None
            if section in {"<global>", "<master>"}:
                target = global_ops
            elif section == "<group>":
                target = group_ops
            elif section == "<region>":
                target = current

            if target is not None:
                for tok in part.split():
                    if "=" in tok:
                        k, v = tok.split("=", 1)
                        target[k.lower()] = v.strip()
                if sample_val is not None:
                    target["sample"] = sample_val.replace("\\", "/")

    if current is not None:
        regions.append(current)
    return regions


def parse_note_number(val: str) -> Optional[int]:
    val = val.strip()
    if val.isdigit():
        return int(val)
    m = re.match(r"^([a-gA-G])([#b]?)(-?\d)$", val)
    if not m:
        return None
    base = {"c": 0, "d": 2, "e": 4, "f": 5, "g": 7, "a": 9, "b": 11}[m.group(1).lower()]
    acc = {"#": 1, "b": -1, "": 0}[m.group(2)]
    octv = int(m.group(3))
    return (octv + 1) * 12 + base + acc


def format_drum_kit_preset(
    kit_name: str,
    spec: PackSpec,
    pads: List[Dict],
    description: str,
) -> str:
    lines = [
        f"# Summoner DrumMachineDevice Preset (External .spack Reference — Zero Copying)",
        f"# Pack: {spec.name} ({spec.id} v{spec.version})",
        f"# License: {spec.license_spdx}",
        "",
        "[meta]",
        f'name = "{toml_escape(kit_name)}"',
        'version = "1.0"',
        'instrument_type = "DrumMachineDevice"',
        f'samples_base_dir = "pack://{spec.id}/samples"',
        f"pad_count = {len(pads)}",
        f'pack_id = "{spec.id}"',
        f'license_spdx = "{spec.license_spdx}"',
        f'attribution = "{toml_escape(spec.attribution)}"',
        f'description = "{toml_escape(description)}"',
        "",
    ]
    for pad in pads[:24]:
        lines.append("[[pads]]")
        lines.append(f'name = "{toml_escape(pad["name"])}"')
        lines.append(f'midi_note = {pad["midi_note"]}')
        lines.append(f'gain = {pad.get("gain", 0.95):.2f}')
        lines.append(f'pan = {pad.get("pan", 0.0):.2f}')
        lines.append(f'pitch_semitones = {pad.get("pitch_semitones", 0.0):.2f}')
        if pad.get("choke_group") is not None:
            lines.append(f'choke_group = {pad["choke_group"]}')
        lines.append("one_shot = true")
        env = pad.get("envelope", {"attack": 0.001, "decay": 0.65, "sustain": 0.0, "release": 0.15})
        lines.append("[pads.envelope]")
        lines.append(f'attack = {env["attack"]:.4f}')
        lines.append(f'decay = {env["decay"]:.4f}')
        lines.append(f'sustain = {env["sustain"]:.4f}')
        lines.append(f'release = {env["release"]:.4f}')
        for layer in pad["samples"]:
            lines.append("[[pads.samples]]")
            lines.append(f'sample_path = "{toml_escape(layer["sample_path"])}"')
            lines.append(f'lovel = {layer.get("lovel", 0)}')
            lines.append(f'hivel = {layer.get("hivel", 127)}')
            if layer.get("round_robin_count", 1) > 1:
                lines.append(f'round_robin_group = {layer.get("round_robin_group", 0)}')
                lines.append(f'round_robin_index = {layer.get("round_robin_index", 0)}')
                lines.append(f'round_robin_count = {layer["round_robin_count"]}')
            lines.append('loop_mode = "NoLoop"')
        lines.append("")
    return "\n".join(lines)


def build_pads_from_samples(sample_rels: List[str], max_layers_per_pad: int = 8) -> List[Dict]:
    """Group sample paths into up to 24 GM drum pads with velocity/round-robin layers."""
    buckets: Dict[int, Dict] = {}
    unclassified: List[str] = []

    for rel in sorted(sample_rels):
        slot = classify_gm_slot(rel)
        if slot is None:
            unclassified.append(rel)
            continue
        midi_note, name, choke, pan, decay = slot
        if midi_note not in buckets:
            buckets[midi_note] = {
                "midi_note": midi_note,
                "name": name,
                "choke_group": choke,
                "pan": pan,
                "decay": decay,
                "files": [],
            }
        buckets[midi_note]["files"].append(rel)

    # Assign unclassified samples to spare GM notes (60..79) if needed
    next_note = 60
    if not buckets and unclassified:
        for rel in unclassified[:24]:
            stem = Path(rel).stem.replace("_", " ").replace("-", " ")[:28]
            buckets[36 + len(buckets)] = {
                "midi_note": 36 + len(buckets),
                "name": stem,
                "choke_group": None,
                "pan": 0.0,
                "decay": 0.65,
                "files": [rel],
            }
    elif len(buckets) < 16 and unclassified:
        # Group unclassified by parent directory or prefix
        extra_groups: Dict[str, List[str]] = {}
        for rel in unclassified:
            key = Path(rel).parent.name or Path(rel).stem[:10]
            extra_groups.setdefault(key, []).append(rel)
        for gname, files in sorted(extra_groups.items()):
            while next_note in buckets and next_note < 84:
                next_note += 1
            if len(buckets) >= 24 or next_note >= 84:
                break
            buckets[next_note] = {
                "midi_note": next_note,
                "name": gname[:28],
                "choke_group": None,
                "pan": 0.0,
                "decay": 0.60,
                "files": files,
            }

    pads: List[Dict] = []
    for midi_note in sorted(buckets.keys())[:24]:
        b = buckets[midi_note]
        files = b["files"]
        # Evenly pick up to `max_layers_per_pad` representative samples across dynamic range
        if len(files) > max_layers_per_pad:
            step = (len(files) - 1) / (max_layers_per_pad - 1)
            selected = [files[round(i * step)] for i in range(max_layers_per_pad)]
        else:
            selected = files

        layers = []
        n = len(selected)
        for idx, srel in enumerate(selected):
            lovel = int(idx * 128 / n)
            hivel = 127 if idx == n - 1 else int((idx + 1) * 128 / n) - 1
            layers.append(
                {
                    "sample_path": srel,
                    "lovel": lovel,
                    "hivel": max(lovel, hivel),
                    "round_robin_group": midi_note,
                    "round_robin_index": 0,
                    "round_robin_count": 1,
                }
            )
        pads.append(
            {
                "name": b["name"],
                "midi_note": midi_note,
                "gain": 0.95 if midi_note in (36, 38) else 0.85,
                "pan": b["pan"],
                "pitch_semitones": 0.0,
                "choke_group": b["choke_group"],
                "envelope": {
                    "attack": 0.001,
                    "decay": b["decay"],
                    "sustain": 0.0,
                    "release": min(0.35, b["decay"] * 0.4),
                },
                "samples": layers,
            }
        )
    return pads


def generate_pack_presets(
    spec: PackSpec,
    sample_rels: List[str],
    sfz_files: List[Tuple[str, str]],
) -> List[Tuple[str, str]]:
    """Generate ready-to-play Summoner `.preset.toml` files (dry + character variants)."""
    presets: List[Tuple[str, str]] = []

    if spec.per_subfolder_kits:
        # Group by top-level machine folder (e.g. LM-2, TR-909, CR-78)
        by_machine: Dict[str, List[str]] = {}
        for rel in sample_rels:
            parts = rel.split("/")
            machine = parts[0] if len(parts) > 1 else "default"
            by_machine.setdefault(machine, []).append(rel)
        for machine, mfiles in sorted(by_machine.items()):
            if len(mfiles) < 3:
                continue
            slug = re.sub(r"[^a-z0-9]+", "_", machine.lower()).strip("_")
            pads = build_pads_from_samples(mfiles, max_layers_per_pad=4)
            if pads:
                toml_txt = format_drum_kit_preset(
                    f"{spec.name} - {machine}",
                    spec,
                    pads,
                    f"{machine} electronic drum machine kit referenced from pack://{spec.id}.",
                )
                presets.append((f"{slug}.preset.toml", toml_txt))

    # Build primary full kit from all samples
    base_pads = build_pads_from_samples(sample_rels, max_layers_per_pad=8)
    if base_pads:
        slug = spec.id.replace("-", "_")
        # 1. Studio / Dry natural kit
        presets.append(
            (
                f"{slug}_studio.preset.toml",
                format_drum_kit_preset(
                    f"{spec.name} (Studio)",
                    spec,
                    base_pads,
                    f"Natural velocity-layered kit built on pack://{spec.id}.",
                ),
            )
        )
        # 2. Tight / Punchy IDM variant (shorter envelopes, hotter kick/snare, slight pitch tightening)
        tight_pads = []
        for p in base_pads:
            tp = dict(p)
            env = dict(p["envelope"])
            env["decay"] = max(0.08, env["decay"] * 0.45)
            env["release"] = max(0.03, env["release"] * 0.45)
            tp["envelope"] = env
            tp["gain"] = min(1.0, p["gain"] * 1.08)
            tp["pitch_semitones"] = 1.0 if p["midi_note"] in (38, 40, 42) else 0.0
            tight_pads.append(tp)
        presets.append(
            (
                f"{slug}_tight_idm.preset.toml",
                format_drum_kit_preset(
                    f"{spec.name} (Tight IDM)",
                    spec,
                    tight_pads,
                    f"Snappy short-envelope IDM/breakbeat variant of pack://{spec.id}.",
                ),
            )
        )
        # 3. Deep / Pitched-Down Dub variant (-3 semitones, longer tails)
        dub_pads = []
        for p in base_pads:
            dp = dict(p)
            env = dict(p["envelope"])
            env["decay"] = min(2.5, env["decay"] * 1.35)
            dp["envelope"] = env
            dp["pitch_semitones"] = -3.0
            dub_pads.append(dp)
        presets.append(
            (
                f"{slug}_deep_dub.preset.toml",
                format_drum_kit_preset(
                    f"{spec.name} (Deep Dub)",
                    spec,
                    dub_pads,
                    f"Pitched-down (-3 st) spacious dub variant of pack://{spec.id}.",
                ),
            )
        )

    return presets


def compute_blake3_via_summon(spack_path: Path) -> str:
    """Compute BLAKE3 via Python's blake3 package if installed, or `summon pack verify`."""
    try:
        import blake3  # type: ignore

        h = blake3.blake3()
        with open(spack_path, "rb") as f:
            while True:
                buf = f.read(1024 * 1024)
                if not buf:
                    break
                h.update(buf)
        return h.hexdigest()
    except ImportError:
        pass

    summon_exe = ROOT / "target" / "debug" / "summon.exe"
    if not summon_exe.exists():
        summon_exe = ROOT / "target" / "debug" / "summon"
    cmd = [str(summon_exe), "pack", "verify", str(spack_path)] if summon_exe.exists() else [
        "cargo", "run", "-q", "-p", "summon", "--", "pack", "verify", str(spack_path)
    ]
    res = subprocess.run(cmd, capture_output=True, text=True, cwd=str(ROOT), check=True)
    for line in res.stdout.splitlines():
        if "blake3:" in line:
            return line.split("blake3:", 1)[1].strip()
    raise RuntimeError(f"Could not parse blake3 from summon output:\n{res.stdout}")


def build_pack(spec: PackSpec, workers: int = 4, keep_staging: bool = False) -> Dict:
    print(f"\n=== Building pack: {spec.id} ({spec.name}) ===")
    src_dir = fetch_upstream(spec)
    scan_root = src_dir / spec.subdir_filter if spec.subdir_filter else src_dir
    if not scan_root.exists():
        # Try case-insensitive subdir lookup
        for child in src_dir.iterdir():
            if child.is_dir() and spec.subdir_filter and child.name.lower() == spec.subdir_filter.lower():
                scan_root = child
                break
    if not scan_root.exists():
        raise FileNotFoundError(f"Subdir '{spec.subdir_filter}' not found in {src_dir}")

    license_text = find_license_text(src_dir, spec)
    flac_cache = STAGING_DIR / spec.id / "flac_cache"
    flac_cache.mkdir(parents=True, exist_ok=True)

    # Collect audio files & SFZ files
    audio_sources: List[Tuple[Path, str]] = []  # (src_abs, rel_posix)
    sfz_sources: List[Tuple[Path, str]] = []
    for p in sorted(scan_root.rglob("*")):
        if not p.is_file():
            continue
        if ".git" in p.parts:
            continue
        rel = sanitize_rel(p.relative_to(scan_root))
        ext = p.suffix.lower()
        if ext in AUDIO_EXTS:
            audio_sources.append((p, rel))
        elif ext == ".sfz":
            sfz_sources.append((p, rel))

    print(f"  Found {len(audio_sources)} audio files, {len(sfz_sources)} SFZ files")

    # Transcode WAV/AIFF -> lossless FLAC in parallel
    transcode_jobs: List[Tuple[Path, Path]] = []
    final_audio: List[Tuple[Path, str]] = []  # (disk_path, rel_inside_samples/)
    wav_to_flac_map: Dict[str, str] = {}

    for src_abs, rel in audio_sources:
        ext = src_abs.suffix.lower()
        if ext in TRANSCODE_TO_FLAC:
            new_rel = str(Path(rel).with_suffix(".flac")).replace("\\", "/")
            dst_flac = flac_cache / new_rel
            transcode_jobs.append((src_abs, dst_flac))
            final_audio.append((dst_flac, new_rel))
            wav_to_flac_map[rel.lower()] = new_rel
        else:
            final_audio.append((src_abs, rel))

    if transcode_jobs:
        print(f"  Transcoding {len(transcode_jobs)} WAV/AIFF -> lossless FLAC ({workers} workers)...")
        failures = 0
        with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as ex:
            for idx, (dst, err) in enumerate(ex.map(transcode_to_flac_task, transcode_jobs), 1):
                if err:
                    failures += 1
                if idx % 200 == 0 or idx == len(transcode_jobs):
                    print(f"    transcoded {idx}/{len(transcode_jobs)} (fallbacks={failures})", flush=True)
        # Replace any failed transcodes with original WAV
        repaired: List[Tuple[Path, str]] = []
        src_lookup = {str(Path(r).with_suffix(".flac")).replace("\\", "/"): (s, r) for s, r in audio_sources if s.suffix.lower() in TRANSCODE_TO_FLAC}
        for disk_p, rel_p in final_audio:
            if disk_p.exists() and disk_p.stat().st_size > 0:
                repaired.append((disk_p, rel_p))
            elif rel_p in src_lookup:
                orig_abs, orig_rel = src_lookup[rel_p]
                repaired.append((orig_abs, orig_rel))
                wav_to_flac_map.pop(orig_rel.lower(), None)
        final_audio = repaired

    # Rewrite SFZ files to point at `../samples/...` and `.flac` where transcoded
    rewritten_sfz: List[Tuple[str, str]] = []
    for sfz_abs, sfz_rel in sfz_sources:
        raw = sfz_abs.read_text(encoding="utf-8", errors="replace")
        # Rewrite .wav/.aif/.aiff extensions to .flac when converted
        if wav_to_flac_map:
            raw = re.sub(r"\.(wav|WAV|aif|AIF|aiff|AIFF)\b", ".flac", raw)
        # Preserve nested sfz name cleanly
        rewritten_sfz.append((sfz_rel, raw))

    sample_rels = [rel for _, rel in final_audio]
    presets = generate_pack_presets(spec, sample_rels, rewritten_sfz)

    # Write lightweight presets into repo `packs/presets/<pack-id>/`
    repo_preset_dir = REPO_PRESETS_DIR / spec.id
    repo_preset_dir.mkdir(parents=True, exist_ok=True)
    preset_uris: List[str] = []
    for pname, ptxt in presets:
        (repo_preset_dir / pname).write_text(ptxt, encoding="utf-8", newline="\n")
        preset_uris.append(f"pack://{spec.id}/presets/{pname}")

    # Build PACK.toml & ATTRIBUTION.md
    authors_toml = ", ".join(f'"{toml_escape(a)}"' for a in spec.authors)
    tags_toml = ", ".join(f'"{toml_escape(t)}"' for t in spec.tags)
    pack_toml = (
        f'id = "{spec.id}"\n'
        f'name = "{toml_escape(spec.name)}"\n'
        f'version = "{spec.version}"\n'
        f'license_spdx = "{spec.license_spdx}"\n'
        f"authors = [{authors_toml}]\n"
        f'description = "{toml_escape(spec.description)}"\n'
        f'upstream_url = "{spec.upstream_url}"\n'
        f'attribution = "{toml_escape(spec.attribution)}"\n'
        f"tags = [{tags_toml}]\n"
        f"sample_count = {len(final_audio)}\n"
        f"preset_count = {len(presets)}\n"
        f"sfz_count = {len(rewritten_sfz)}\n"
    )
    attribution_md = (
        f"# Attribution — {spec.name}\n\n"
        f"- **Pack ID:** `{spec.id}` v{spec.version}\n"
        f"- **License:** `{spec.license_spdx}` (see bundled `LICENSE` file)\n"
        f"- **Authors:** {', '.join(spec.authors)}\n"
        f"- **Upstream Source:** {spec.upstream_url}\n\n"
        f"{spec.attribution}\n\n"
        f"Packaged in Summoner's open `.spack` format (unencrypted ZIP with `STORE` lossless FLAC audio).\n"
    )

    OUT_PACKS_DIR.mkdir(parents=True, exist_ok=True)
    filename = f"{spec.id}-{spec.version}.spack"
    spack_path = OUT_PACKS_DIR / filename
    tmp_spack = spack_path.with_suffix(".spack.part")

    print(f"  [pack] writing {spack_path.name} ({len(final_audio)} samples, {len(presets)} presets, {len(rewritten_sfz)} sfz)...")
    with zipfile.ZipFile(tmp_spack, "w", compression=zipfile.ZIP_STORED, allowZip64=True) as zf:
        zf.writestr("PACK.toml", pack_toml.encode("utf-8"))
        zf.writestr("LICENSE", license_text.encode("utf-8"))
        zf.writestr("ATTRIBUTION.md", attribution_md.encode("utf-8"))
        for pname, ptxt in presets:
            zf.writestr(f"presets/{pname}", ptxt.encode("utf-8"))
        for sfz_rel, sfz_txt in rewritten_sfz:
            zf.writestr(f"sfz/{sfz_rel}", sfz_txt.encode("utf-8"))
        for disk_p, rel_p in final_audio:
            zf.write(disk_p, f"samples/{rel_p}")
    tmp_spack.replace(spack_path)

    size_bytes = spack_path.stat().st_size
    digest = compute_blake3_via_summon(spack_path)
    print(f"  [done] {filename} | {size_bytes / 1e6:.1f} MB | blake3={digest[:16]}...")

    if not keep_staging:
        pack_stage = STAGING_DIR / spec.id
        if pack_stage.exists():
            shutil.rmtree(pack_stage, ignore_errors=True)
            print(f"  [cleanup] removed staging directory {pack_stage}")

    return {
        "spec": spec,
        "filename": filename,
        "size_bytes": size_bytes,
        "blake3": digest,
        "presets": preset_uris,
    }


def write_registry(built: Dict[str, Dict]) -> None:
    REGISTRY_PATH.parent.mkdir(parents=True, exist_ok=True)
    # Preserve existing registry entries for any packs not rebuilt in this run
    existing: Dict[str, Dict] = {}
    if REGISTRY_PATH.exists():
        import tomllib

        data = tomllib.loads(REGISTRY_PATH.read_text(encoding="utf-8"))
        for entry in data.get("packs", []):
            existing[entry["id"]] = entry

    lines = [
        "# Summoner Official Open Sample Pack Registry",
        "# Generated by scripts/build_sample_packs.py — text-only metadata (zero audio binaries in git).",
        "# Install any pack locally with: summon pack install <id>  (or --all)",
        'version = "1.0"',
        "",
    ]

    for spec in PACK_SPECS:
        info = built.get(spec.id)
        prev = existing.get(spec.id)
        filename = info["filename"] if info else (prev["filename"] if prev else f"{spec.id}-{spec.version}.spack")
        size_bytes = info["size_bytes"] if info else (prev.get("size_bytes", 0) if prev else 0)
        blake3_hex = info["blake3"] if info else (prev.get("blake3", "") if prev else "")
        presets = info["presets"] if info else (prev.get("presets", []) if prev else [])

        authors_toml = ", ".join(f'"{toml_escape(a)}"' for a in spec.authors)
        tags_toml = ", ".join(f'"{toml_escape(t)}"' for t in spec.tags)
        presets_toml = ", ".join(f'"{toml_escape(p)}"' for p in presets)
        lines.extend(
            [
                "[[packs]]",
                f'id = "{spec.id}"',
                f'name = "{toml_escape(spec.name)}"',
                f'version = "{spec.version}"',
                f'filename = "{filename}"',
                f'download_url = "{RELEASE_BASE_URL}/{filename}"',
                f'blake3 = "{blake3_hex}"',
                f"size_bytes = {size_bytes}",
                f'license_spdx = "{spec.license_spdx}"',
                f"authors = [{authors_toml}]",
                f'upstream_url = "{spec.upstream_url}"',
                f'attribution = "{toml_escape(spec.attribution)}"',
                f'description = "{toml_escape(spec.description)}"',
                f"tags = [{tags_toml}]",
                f"presets = [{presets_toml}]",
                "",
            ]
        )

    REGISTRY_PATH.write_text("\n".join(lines), encoding="utf-8", newline="\n")
    print(f"\nUpdated {REGISTRY_PATH} ({len(PACK_SPECS)} packs)")


def main() -> int:
    parser = argparse.ArgumentParser(description="Build Summoner open .spack sample packs")
    parser.add_argument("packs", nargs="*", help="Pack IDs to build")
    parser.add_argument("--all", action="store_true", help="Build all packs in PACK_SPECS")
    parser.add_argument("--list", action="store_true", help="List available pack IDs")
    parser.add_argument("--workers", type=int, default=max(2, (os.cpu_count() or 4) // 2))
    parser.add_argument(
        "--keep-staging",
        action="store_true",
        help="Retain local/packs_staging/<id> after verifying the built .spack (default: auto-delete)",
    )
    args = parser.parse_args()

    if args.list:
        for s in PACK_SPECS:
            print(f"{s.id:<28} [{s.license_spdx:<12}] {s.name}")
        return 0

    selected = PACK_SPECS if args.all else [s for s in PACK_SPECS if s.id in args.packs]
    if not selected:
        parser.print_help()
        return 1

    built: Dict[str, Dict] = {}
    for spec in selected:
        built[spec.id] = build_pack(spec, workers=args.workers, keep_staging=args.keep_staging)
    write_registry(built)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
