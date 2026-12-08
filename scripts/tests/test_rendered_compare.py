"""Self-test for scripts/check-rendered-compare.py (ticket #1296)."""
from __future__ import annotations

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from PIL import Image

SCRIPT = Path(__file__).resolve().parents[1] / "check-rendered-compare.py"
PYTHON = sys.executable


class RenderedCompareTest(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.refs = self.root / "refs"
        self.shots = self.root / "shots"
        self.baseline = self.root / "baseline.json"
        self.refs.mkdir()
        self.shots.mkdir()
        # one scene, one region covering the whole 4x4 image
        scene = self.refs / "channel"
        scene.mkdir()
        img = Image.new("RGB", (4, 4), (10, 20, 30))
        img.save(scene / "exe.png")
        shot = Image.new("RGB", (4, 4), (10, 20, 30))
        shot.save(self.shots / "channel-native.png")
        (scene / "regions.json").write_text(
            json.dumps({"regions": [{"name": "r0", "rect": [0, 0, 4, 4]}]}),
            encoding="utf-8",
        )
        # write baseline (0 diff)
        subprocess.run(
            [PYTHON, str(SCRIPT), str(self.shots),
             "--references-root", str(self.refs),
             "--baseline", str(self.baseline),
             "--write-baseline"],
            check=True, capture_output=True, text=True,
        )

    def test_clean_passes(self) -> None:
        result = subprocess.run(
            [PYTHON, str(SCRIPT), str(self.shots),
             "--references-root", str(self.refs),
             "--baseline", str(self.baseline)],
            capture_output=True, text=True,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_mutated_region_fails(self) -> None:
        # mutate one pixel in our shot -> region diff > baseline 0
        img = Image.open(self.shots / "channel-native.png").convert("RGB")
        img.putpixel((0, 0), (255, 255, 255))
        img.save(self.shots / "channel-native.png")
        result = subprocess.run(
            [PYTHON, str(SCRIPT), str(self.shots),
             "--references-root", str(self.refs),
             "--baseline", str(self.baseline)],
            capture_output=True, text=True,
        )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("REGRESSION", result.stdout + result.stderr)

    def test_missing_reference_skips_or_fails_gracefully(self) -> None:
        # references root absent -> SKIP exit 0
        result = subprocess.run(
            [PYTHON, str(SCRIPT), str(self.shots),
             "--references-root", str(self.root / "nope"),
             "--baseline", str(self.baseline)],
            capture_output=True, text=True,
        )
        self.assertEqual(result.returncode, 0)
        self.assertIn("SKIP", result.stdout)


if __name__ == "__main__":
    unittest.main()
