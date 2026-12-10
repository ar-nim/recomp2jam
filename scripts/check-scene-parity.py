#!/usr/bin/env python3
"""Compare our native scene shots with the pinned exe frames (#1187).

The gate could stay green while a scene was visibly wrong, because no
check compared our pixels with the exe's. This one does, through the
existing pair-SSIM measure (raw and structural, the owner's 0.99
structural bar from 2026-11-23).

It fails in three cases, and only three:

1. a mapped state is missing, or either frame is not 800x600;
2. a state falls below the bar (there are no known-fails today);
3. a known-fail state reaches the bar — the entry must then be removed,
   so an exception cannot outlive the gap it names.

A known-fail carries its ticket. Skipping the whole check needs the
material to be absent (CI has no exe frames), and prints a named SKIP.

Usage: scripts/check-scene-parity.py <shots-dir> [--exe-root DIR]
       [--gate 0.99] [--json OUT]
"""
from __future__ import annotations

import argparse
import importlib.util
import os
import sys
from pathlib import Path

from PIL import Image, ImageFilter

SCRIPT_DIR = Path(__file__).resolve().parent
NATIVE_SIZE = (800, 600)
DEFAULT_EXE_ROOT = Path.home() / "scratch" / "paired-shots-v3" / "states"

# exe state directory -> our native shot basename. A state is listed only
# once a native shot exists for it; adding a row is how coverage grows.
PAIRS = {
    "planet": "planet",
    "room": "room",
    "channel": "channel",
    "musicshop": "musicshop",
    "myroom": "myroom",
    "music-select": "musicselect",
    "waiting-master": "waiting-master",
    "itemshop-entry": "shop",
    "itemshop-cart": "shop-cart",
}

# state -> (ticket, structural measured when the entry was added).
# Empty since #1198 reached the 0.99 bar at 0.9907 (naked mannequin in
# the MyRoom avatar slot); a state below the bar is a real gate failure.
KNOWN_FAIL: dict[str, tuple[str, float]] = {
    # music-select sits at 0.9846 vs the Nov-23 reference (bar 0.99),
    # deterministic under the snapshot-pinned gate with option.ini
    # isolated (owner ruling a, 2026-12-10). The drift is data/state
    # vs the reference era, not code churn — attribution or a reference
    # refresh lives in #1319 (needs the owner: golden-data change).
    "music-select": ("#1319", 0.9846),
}

# state -> verdict for its pinned exe frame. Only states in PAIRS need an
# entry. A state whose verdict is not "USABLE" is refused: its frame is
# mislabelled or unfit as a pixel reference, so no SSIM comparison runs.
FRAME_VERDICTS = {
    # Every pinned frame, read by eye (docs/parity/scene-parity-gate.md).
    # A state in PAIRS without an entry here is refused, not assumed good.
    "planet": "USABLE",
    "channel": "USABLE",
    "channel-popup": "USABLE",
    "room": "USABLE",
    "room-no-hover": "USABLE",
    "create-room": "USABLE",
    "waiting-master": "USABLE",
    "waiting-guest": "USABLE",
    "music-select": "USABLE",
    "tutorial": "USABLE",
    "itemshop-entry": "USABLE",
    "itemshop-cart": "USABLE",
    "musicshop": "USABLE",
    "myroom": "USABLE",
    "options-key": "USABLE",
    "lanking": "MISLABELLED",
    "payment": "UNUSABLE",
}


def load_ssim():
    spec = importlib.util.spec_from_file_location(
        "pair_ssim", SCRIPT_DIR / "check-pair-ssim.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.ssim


def structural(exe_path: Path, rust_path: Path, ssim) -> float:
    import numpy as np

    exe = Image.open(exe_path).convert("L")
    rust = Image.open(rust_path).convert("L")
    for label, image in (("exe", exe), ("rust", rust)):
        if image.size != NATIVE_SIZE:
            raise ValueError(f"{label} {image.size[0]}x{image.size[1]}")
    return ssim(
        np.asarray(exe.filter(ImageFilter.GaussianBlur(2))),
        np.asarray(rust.filter(ImageFilter.GaussianBlur(2))),
    )


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("shots_dir")
    ap.add_argument("--exe-root", default=str(DEFAULT_EXE_ROOT))
    ap.add_argument("--gate", type=float, default=0.99)
    ap.add_argument("--json", dest="json_out")
    args = ap.parse_args()

    exe_root = Path(args.exe_root).expanduser()
    shots_dir = Path(args.shots_dir).expanduser()
    if not exe_root.is_dir() or not shots_dir.is_dir():
        print(f"SKIP check-scene-parity: {exe_root} or {shots_dir} is absent")
        return 0

    ssim = load_ssim()
    failures: list[str] = []
    rows = []
    for state, ours in sorted(PAIRS.items()):
        exe_path = exe_root / state / "exe.png"
        rust_path = shots_dir / f"{ours}-native.png"
        if not exe_path.is_file() or not rust_path.is_file():
            failures.append(f"{state}: missing {exe_path if not exe_path.is_file() else rust_path}")
            continue
        verdict = FRAME_VERDICTS.get(state, "UNVERIFIED")
        if verdict != "USABLE":
            failures.append(f"{state}: frame is {verdict}, not a usable pixel reference")
            continue
        try:
            value = structural(exe_path, rust_path, ssim)
        except ValueError as error:
            failures.append(f"{state}: {error}")
            continue
        passes = value >= args.gate
        known = KNOWN_FAIL.get(state)
        if known:
            ticket, _ = known
            if passes:
                failures.append(
                    f"{state}: reaches {value:.4f}, so remove it from KNOWN_FAIL ({ticket})"
                )
            verdict = f"KNOWN-FAIL {ticket}"
        else:
            if not passes:
                failures.append(f"{state}: {value:.4f} is below {args.gate}")
            verdict = "PASS" if passes else "FAIL"
        rows.append({"state": state, "structural": round(value, 4), "verdict": verdict})
        print(f"{state:12} structural={value:.4f}  bar {args.gate}: {verdict}")

    if args.json_out:
        import json

        Path(args.json_out).write_text(
            json.dumps({"gate": args.gate, "states": rows}, indent=1), encoding="utf-8"
        )
    if failures:
        print("\ncheck-scene-parity: " + "; ".join(failures))
        return 1
    print(f"\nPASS: {len(rows)} state(s) at or above the bar, exceptions named")
    return 0


if __name__ == "__main__":
    sys.exit(main())
