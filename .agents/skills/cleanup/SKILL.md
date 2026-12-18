---
name: cleanup
description: >-
  Safely clean Summoner temporary, staging, and stale Cargo debug artifacts without
  interfering with active builds, tests, or renders. Use when the user invokes /cleanup
  or asks to clean up temporary files, free disk space, or prune target/ and packs_staging/.
---

# Summoner Safe Cleanup (`/cleanup`)

Reclaims disk space from regenerable Summoner temporary and build artifacts (`local/packs_staging/`, orphaned `%TEMP%/*summon*`, and oversized `target/debug/` caches) while **never** interfering with an active run and **never** touching source code, `local/songs/`, `local/packs/*.spack`, `local/samples/`, or rendered WAV outputs.

## Modes
- `/cleanup` (default safe mode): removes `local/packs_staging/`, `%TEMP%/*summon*` older than 2 hours, and selectively prunes `target/debug/` (incremental cache, artifacts > 2 days old, and heavy `.pdb` files) only when `target/` exceeds **10 GB** (`target/release/` is always preserved).
- `/cleanup dry-run`: inspects sizes and reports reclaimable space without deleting anything.
- `/cleanup deep` (or `/cleanup aggressive`): same active-run guard, plus removes all of `target/debug/` and prunes stale `~/.cargo/registry/cache/*.crate` files (> 30 days) while still preserving `target/release/`, `local/packs/*.spack`, and `local/songs/`.

## Steps

1. **Preview and check for active runs first:**
   ```powershell
   python scripts/cleanup_temp.py --dry-run
   ```
   - If the output notices active `cargo`, `rustc`, `link.exe`, `summon`, or `build_sample_packs.py` processes, **STOP** and tell the user an active run is in progress so cleanup does not interfere.
   - If the user asked for `/cleanup dry-run`, report the breakdown and stop here.

2. **Execute cleanup:**
   - Default (`/cleanup`):
     ```powershell
     python scripts/cleanup_temp.py
     ```
   - Deep (`/cleanup deep` or `/cleanup aggressive`):
     ```powershell
     python scripts/cleanup_temp.py --aggressive --cargo-cache --temp-age-hours 0
     ```

3. **Report exact results:**
   - Report total space freed, remaining sizes of `target/` and `local/packs/`, and confirm no protected directories (`local/packs/*.spack`, `local/songs/`, rendered WAVs) were touched.
