#!/usr/bin/env python3
"""
Safe, non-interfering temporary & build artifact cleanup for Summoner DAW.

Strictly cleans ONLY regenerable build/staging/temp artifacts:
  1. `local/packs_staging/`       — upstream pack downloads & transcode scratch
                                    (NEVER touches finished `local/packs/*.spack`)
  2. `<TEMP>/*summon*`            — orphaned Summoner test/GUI temp files & nested Cargo dirs
  3. `target/debug/` stale files  — when `target/` exceeds `--target-threshold-gb` (default 10 GB),
                                    prunes `target/debug/incremental/` and stale hashed artifacts
                                    older than `--keep-days` (default 2 days), or wipes `target/debug`
                                    under `--aggressive` (ALWAYS preserves `target/release/`!).
  4. `~/.cargo/registry/cache/`   — pruned only when `--cargo-cache` is passed or registry > 4 GB.

Active-run safety guard:
  Checks for running `cargo`, `rustc`, `link.exe`, `lld-link`, `summon`, or
  `build_sample_packs.py` processes before touching any build/staging directory.
  Refuses to interfere with an in-progress run unless `--force` is explicitly passed.

NEVER touches:
  - Source files, `.git/`, `packs/`, `local/songs/`, `local/packs/*.spack`, `local/samples/`,
    or rendered audio outputs.
"""

from __future__ import annotations

import argparse
import os
import platform
import shutil
import stat
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from typing import List, Tuple

ROOT = Path(__file__).resolve().parent.parent
TARGET_DIR = ROOT / "target"
TARGET_DEBUG = TARGET_DIR / "debug"
TARGET_RELEASE = TARGET_DIR / "release"
PACKS_STAGING = ROOT / "local" / "packs_staging"
PACKS_FINAL = ROOT / "local" / "packs"
CARGO_REGISTRY = Path.home() / ".cargo" / "registry"

ACTIVE_PROCESS_NAMES = {
    "cargo",
    "cargo.exe",
    "rustc",
    "rustc.exe",
    "link.exe",
    "lld-link.exe",
    "rust-lld.exe",
    "summon",
    "summon.exe",
}


def fmt_size(num_bytes: int) -> str:
    if num_bytes >= 1024**3:
        return f"{num_bytes / (1024**3):.2f} GB"
    return f"{num_bytes / (1024**2):.1f} MB"


def dir_size(path: Path) -> int:
    if not path.exists():
        return 0
    if path.is_file():
        try:
            return path.stat().st_size
        except OSError:
            return 0
    total = 0
    for root, _, files in os.walk(path):
        for fn in files:
            try:
                total += (Path(root) / fn).stat().st_size
            except OSError:
                pass
    return total


def _on_rm_error(func, path, _exc_info) -> None:
    try:
        os.chmod(path, stat.S_IWRITE)
        func(path)
    except OSError:
        pass


def remove_path(path: Path, dry_run: bool) -> int:
    sz = dir_size(path)
    if dry_run or not path.exists():
        return sz
    try:
        if path.is_dir() and not path.is_symlink():
            shutil.rmtree(path, onerror=_on_rm_error)
        else:
            os.chmod(path, stat.S_IWRITE)
            path.unlink(missing_ok=True)
        return sz
    except OSError as exc:
        print(f"  [warn] skipped locked path {path}: {exc}")
        return 0


def detect_active_runs() -> List[str]:
    """Return active Summoner/Cargo build or render processes so cleanup never interferes."""
    found: List[str] = []
    system = platform.system().lower()
    if system == "windows":
        try:
            out = subprocess.check_output(
                [
                    "powershell",
                    "-NoProfile",
                    "-Command",
                    "Get-CimInstance Win32_Process | Select-Object Name, CommandLine | ConvertTo-Csv -NoTypeInformation",
                ],
                text=True,
                stderr=subprocess.DEVNULL,
                timeout=10,
            )
            my_pid_str = str(os.getpid())
            for line in out.splitlines()[1:]:
                low = line.lower()
                for pname in ACTIVE_PROCESS_NAMES:
                    if f'"{pname}"' in low:
                        found.append(pname)
                        break
                if "build_sample_packs.py" in low and my_pid_str not in low:
                    found.append("build_sample_packs.py")
        except Exception:
            pass
    else:
        try:
            out = subprocess.check_output(["ps", "-eo", "comm,args"], text=True, timeout=5)
            for line in out.splitlines()[1:]:
                parts = line.strip().split(None, 1)
                if not parts:
                    continue
                comm = parts[0].lower()
                cmdline = parts[1].lower() if len(parts) > 1 else ""
                if comm in ACTIVE_PROCESS_NAMES:
                    found.append(comm)
                elif "build_sample_packs.py" in cmdline:
                    found.append("build_sample_packs.py")
        except Exception:
            pass
    return sorted(set(found))


def clean_packs_staging(dry_run: bool) -> int:
    if not PACKS_STAGING.exists():
        return 0
    sz = dir_size(PACKS_STAGING)
    if sz == 0:
        return 0
    action = "would remove" if dry_run else "removed"
    freed = remove_path(PACKS_STAGING, dry_run)
    print(f"  [{action}] local/packs_staging/ ({fmt_size(freed)})")
    return freed


def clean_system_temp(dry_run: bool, min_age_hours: float) -> int:
    tmp_root = Path(tempfile.gettempdir())
    cutoff = time.time() - (min_age_hours * 3600.0)
    freed = 0
    count = 0
    try:
        entries = list(tmp_root.iterdir())
    except OSError:
        return 0

    for entry in entries:
        low = entry.name.lower()
        if "summon" not in low:
            continue
        try:
            mtime = entry.stat().st_mtime
        except OSError:
            continue
        if min_age_hours > 0 and mtime > cutoff:
            continue
        freed += remove_path(entry, dry_run)
        count += 1

    if count > 0:
        action = "would remove" if dry_run else "removed"
        print(f"  [{action}] {count} item(s) in {tmp_root} matching *summon* ({fmt_size(freed)})")
    return freed


def clean_target_debug(
    dry_run: bool,
    threshold_gb: float,
    keep_days: float,
    aggressive: bool,
) -> int:
    if not TARGET_DEBUG.exists():
        return 0

    total_target = dir_size(TARGET_DIR)
    debug_sz = dir_size(TARGET_DEBUG)
    threshold_bytes = int(threshold_gb * (1024**3))

    if not aggressive and total_target <= threshold_bytes:
        print(
            f"  [ok] target/ is {fmt_size(total_target)} (under {threshold_gb:.1f} GB threshold — keeping incremental cache)"
        )
        return 0

    if aggressive:
        action = "would remove" if dry_run else "removed"
        freed = remove_path(TARGET_DEBUG, dry_run)
        print(
            f"  [{action}] target/debug/ ({fmt_size(freed)}; target/release/ preserved at {fmt_size(dir_size(TARGET_RELEASE))})"
        )
        return freed

    # Threshold exceeded -> safe selective prune:
    # 1. Remove target/debug/incremental/ (safely regenerated, often multi-GB)
    # 2. Remove stale files/dirs in target/debug/{deps,build,examples} older than `keep_days`
    # 3. If still above threshold, also remove old `.pdb` files in target/debug/deps/
    freed = 0
    inc_dir = TARGET_DEBUG / "incremental"
    if inc_dir.exists():
        inc_freed = remove_path(inc_dir, dry_run)
        freed += inc_freed
        action = "would remove" if dry_run else "removed"
        print(f"  [{action}] target/debug/incremental/ ({fmt_size(inc_freed)})")

    cutoff = time.time() - (keep_days * 86400.0)
    stale_freed = 0
    stale_count = 0
    for sub in ("deps", "build", "examples"):
        sub_dir = TARGET_DEBUG / sub
        if not sub_dir.is_dir():
            continue
        for entry in list(sub_dir.iterdir()):
            try:
                mtime = entry.stat().st_mtime
            except OSError:
                continue
            if mtime < cutoff:
                stale_freed += remove_path(entry, dry_run)
                stale_count += 1

    if stale_count > 0:
        action = "would remove" if dry_run else "removed"
        print(
            f"  [{action}] {stale_count} stale artifact(s) (> {keep_days:.1f}d) in target/debug/{{deps,build}} ({fmt_size(stale_freed)})"
        )
        freed += stale_freed

    # If target/debug is STILL above threshold (e.g., all artifacts were compiled today under old full-debug settings),
    # prune heavy `.pdb` symbol files in deps/ and build/ (instant multi-GB savings without wiping `.rlib`s).
    est_remaining = total_target - freed
    if est_remaining > threshold_bytes:
        pdb_freed = 0
        pdb_count = 0
        for sub in ("deps", "build"):
            sub_dir = TARGET_DEBUG / sub
            if not sub_dir.is_dir():
                continue
            for p in sub_dir.rglob("*.pdb"):
                pdb_freed += remove_path(p, dry_run)
                pdb_count += 1
        if pdb_count > 0:
            action = "would remove" if dry_run else "removed"
            print(f"  [{action}] {pdb_count} heavy .pdb symbol file(s) in target/debug/ ({fmt_size(pdb_freed)})")
            freed += pdb_freed

    return freed


def clean_cargo_registry_cache(dry_run: bool, force_prune: bool, max_age_days: float = 30.0) -> int:
    cache_dir = CARGO_REGISTRY / "cache"
    if not cache_dir.is_dir():
        return 0
    reg_sz = dir_size(CARGO_REGISTRY)
    if not force_prune and reg_sz < 4 * (1024**3):
        return 0
    cutoff = time.time() - (max_age_days * 86400.0)
    freed = 0
    count = 0
    for p in cache_dir.rglob("*.crate"):
        try:
            if p.stat().st_mtime < cutoff:
                freed += remove_path(p, dry_run)
                count += 1
        except OSError:
            pass
    if count > 0:
        action = "would remove" if dry_run else "removed"
        print(f"  [{action}] {count} stale .crate archive(s) in ~/.cargo/registry/cache ({fmt_size(freed)})")
    return freed


def main() -> int:
    parser = argparse.ArgumentParser(description="Safe temp & build artifact cleanup for Summoner DAW")
    parser.add_argument("--dry-run", action="store_true", help="Report reclaimable space without deleting anything")
    parser.add_argument(
        "--target-threshold-gb",
        type=float,
        default=10.0,
        help="Prune stale target/debug artifacts when target/ exceeds this size in GB (default: 10.0)",
    )
    parser.add_argument(
        "--keep-days",
        type=float,
        default=2.0,
        help="Keep target/debug artifacts newer than N days during selective prune (default: 2.0)",
    )
    parser.add_argument(
        "--temp-age-hours",
        type=float,
        default=2.0,
        help="Only delete TEMP/*summon* entries older than N hours (default: 2.0; use 0 for all)",
    )
    parser.add_argument(
        "--aggressive",
        action="store_true",
        help="Remove all of target/debug/ (always preserves target/release/, local/packs/, local/songs/)",
    )
    parser.add_argument(
        "--cargo-cache",
        action="store_true",
        help="Also prune ~/.cargo/registry/cache/*.crate files older than 30 days",
    )
    parser.add_argument(
        "--force",
        action="store_true",
        help="Proceed even if an active cargo/rustc/summon process is detected",
    )
    args = parser.parse_args()

    mode = "DRY-RUN" if args.dry_run else ("AGGRESSIVE CLEANUP" if args.aggressive else "SAFE CLEANUP")
    print(f"=== Summoner Cleanup ({mode}) ===")

    active = detect_active_runs()
    if active and not args.dry_run and not args.force:
        print(f"ABORTED: Active build/render process(es) detected: {', '.join(active)}")
        print("Re-run after they finish (or pass --force to override).")
        return 2
    if active:
        print(f"  [notice] Active process(es) detected: {', '.join(active)}")

    before_target = dir_size(TARGET_DIR)
    before_staging = dir_size(PACKS_STAGING)
    before_packs = dir_size(PACKS_FINAL)
    before_reg = dir_size(CARGO_REGISTRY)
    print("Current usage:")
    print(f"  target/               : {fmt_size(before_target)} (release={fmt_size(dir_size(TARGET_RELEASE))})")
    print(f"  local/packs_staging/  : {fmt_size(before_staging)}")
    print(f"  local/packs/ (kept)   : {fmt_size(before_packs)}")
    print(f"  ~/.cargo/registry/    : {fmt_size(before_reg)}")
    print("Actions:")

    freed = 0
    freed += clean_packs_staging(args.dry_run)
    freed += clean_system_temp(args.dry_run, args.temp_age_hours)
    freed += clean_target_debug(
        args.dry_run,
        threshold_gb=args.target_threshold_gb,
        keep_days=args.keep_days,
        aggressive=args.aggressive,
    )
    freed += clean_cargo_registry_cache(args.dry_run, force_prune=args.cargo_cache)

    verb = "Reclaimable" if args.dry_run else "Freed"
    print(f"\nTotal {verb}: {fmt_size(freed)}")
    if not args.dry_run:
        print(
            f"Remaining: target/={fmt_size(dir_size(TARGET_DIR))}, "
            f"local/packs_staging/={fmt_size(dir_size(PACKS_STAGING))}, "
            f"local/packs/={fmt_size(dir_size(PACKS_FINAL))} (preserved)"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
