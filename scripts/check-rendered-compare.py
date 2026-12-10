#!/usr/bin/env python3
"""Per-region rendered comparison of our shots against the exe references.

The scene-parity gate (check-scene-parity.py) washes glyph detail with a
Gaussian blur and asks one SSIM number per scene. That hides a wrong
sprite in a corner. This check asks, per named region rect in
regions.json, what fraction of pixels differ beyond a tolerance, and gates
on a committed baseline: a region that gets worse than its baseline fails.

Usage: scripts/check-rendered-compare.py <shots-dir>
       [--references-root DIR] [--baseline FILE] [--tolerance 8]
       [--write-baseline]
"""
from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

from PIL import Image

SCRIPT_DIR = Path(__file__).resolve().parent
DEFAULT_REFERENCES_ROOT = Path.home() / "scratch" / "references-o2jam"
DEFAULT_BASELINE = SCRIPT_DIR / "rendered-compare-baseline.json"

WAVE1_SCENES = [
    "playing",
    "waiting-master",
    "waiting-guest",
    "options-key",
    "itemshop-entry",
    "itemshop-cart",
    "channel",
    "room",
    "musicshop",
    "myroom",
    "myroom-native",
]

SCENE_TO_SHOT = {
    "playing": "playing-matched-native",
    "waiting-master": "waiting-master-native",
    "waiting-guest": "waiting-guest-native",
    "options-key": "options-key-native",
    "itemshop-entry": "shop-native",
    "itemshop-cart": "shop-cart-native",
    "channel": "channel-native",
    "room": "room-native",
    "musicshop": "musicshop-native",
    "myroom": "myroom-native",
    "myroom-native": "myroom-native",
}


def region_diff(exe_img: Image.Image, ours_img: Image.Image, rect, tol: int) -> float:
    x, y, w, h = rect
    changed = 0
    total = w * h
    for py in range(y, y + h):
        for px in range(x, x + w):
            e = exe_img.getpixel((px, py))
            o = ours_img.getpixel((px, py))
            if any(abs(e[i] - o[i]) > tol for i in range(3)):
                changed += 1
    if total == 0:
        return 0.0
    return 100.0 * changed / total


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("shots_dir")
    ap.add_argument("--references-root", default=str(DEFAULT_REFERENCES_ROOT))
    ap.add_argument("--baseline", default=str(DEFAULT_BASELINE))
    ap.add_argument("--tolerance", type=int, default=8)
    ap.add_argument("--write-baseline", action="store_true")
    args = ap.parse_args()

    refs_root = Path(args.references_root).expanduser()
    shots_dir = Path(args.shots_dir).expanduser()
    baseline_path = Path(args.baseline).expanduser()

    if not refs_root.is_dir() or not shots_dir.is_dir():
        print(f"SKIP check-rendered-compare: {refs_root} or {shots_dir} is absent")
        return 0

    baseline = {}
    if baseline_path.is_file() and not args.write_baseline:
        baseline = json.loads(baseline_path.read_text(encoding="utf-8"))
    # baseline may be {scene: {region: number}} or {"scenes": {...}}
    if "scenes" in baseline and isinstance(baseline["scenes"], dict):
        baseline = baseline["scenes"]

    rows = []
    failures = []
    new_baseline = {}
    discovered = sorted(
        d.name for d in refs_root.iterdir()
        if d.is_dir() and (d / "exe.png").is_file() and (d / "regions.json").is_file()
    )
    scenes = discovered if discovered else WAVE1_SCENES
    for scene in scenes:
        ref_dir = refs_root / scene
        exe_path = ref_dir / "exe.png"
        regions_path = ref_dir / "regions.json"
        shot_name = SCENE_TO_SHOT.get(scene, scene)
        ours_path = shots_dir / f"{shot_name}.png"
        if not (exe_path.is_file() and regions_path.is_file() and ours_path.is_file()):
            failures.append(f"{scene}: missing reference or shot")
            continue
        regions = json.loads(regions_path.read_text(encoding="utf-8"))["regions"]
        exe_img = Image.open(exe_path).convert("RGB")
        ours_img = Image.open(ours_path).convert("RGB")
        if exe_img.size != ours_img.size:
            failures.append(f"{scene}: size mismatch {exe_img.size} vs {ours_img.size}")
            continue
        scene_baseline = baseline.get(scene, {})
        scene_new = {}
        for region in regions:
            name = region["name"]
            rect = region["rect"]
            value = region_diff(exe_img, ours_img, rect, args.tolerance)
            scene_new[name] = round(value, 4)
            base = scene_baseline.get(name)
            status = ""
            if base is None:
                status = "NEW"
            elif value > base + 1e-9:
                status = "REGRESSION"
                failures.append(f"{scene}/{name}: {value:.4f} exceeds baseline {base:.4f}")
            else:
                status = "ok"
            rows.append((scene, name, value, base, status))
            print(f"{scene:16} {name:10} diff={value:8.4f}%  baseline={base if base is not None else '-':>8}  {status}")
        new_baseline[scene] = scene_new

    if args.write_baseline:
        baseline_path.write_text(json.dumps(new_baseline, indent=2) + "\n", encoding="utf-8")
        print(f"\nWrote baseline: {baseline_path}")
        return 0

    if failures:
        print("\ncheck-rendered-compare: " + "; ".join(failures))
        return 1
    print(f"\nPASS: {len(rows)} region(s) within baseline")
    return 0


if __name__ == "__main__":
    sys.exit(main())
