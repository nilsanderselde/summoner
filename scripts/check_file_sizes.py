#!/usr/bin/env python3
"""Check Rust source file sizes across `crates/` against a maximum line threshold."""

from __future__ import annotations

import argparse
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> int:
    parser = argparse.ArgumentParser(description="Audit Rust file sizes in crates/.")
    parser.add_argument(
        "--max-lines",
        type=int,
        default=1500,
        help="Maximum allowed line count per .rs file (default: 1500).",
    )
    parser.add_argument(
        "--report-only",
        action="store_true",
        help="Print offending files without exiting non-zero.",
    )
    args = parser.parse_args()

    offenders: list[tuple[int, str]] = []
    for path in sorted((ROOT / "crates").rglob("*.rs")):
        lines = len(path.read_text(encoding="utf-8", errors="replace").splitlines())
        if lines > args.max_lines:
            offenders.append((lines, str(path.relative_to(ROOT)).replace("\\", "/")))

    offenders.sort(reverse=True)
    if offenders:
        print(f"Files exceeding {args.max_lines} lines ({len(offenders)}):")
        for count, rel in offenders:
            print(f"  {count:6d}  {rel}")
        return 0 if args.report_only else 1

    print(f"All .rs files in crates/ are <= {args.max_lines} lines.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
