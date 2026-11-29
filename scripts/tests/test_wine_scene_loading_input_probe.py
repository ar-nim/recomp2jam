"""CLI guards for the #611 Loading X/back probe.

The probe must judge the frame it tapped: a late frame after the song ended
is not evidence about Loading input. These guards feed synthetic frames and
a synthetic wire log through the same wine-scene.py seam the live drive
uses; no Wine, X server, Memoryer or game data is involved.
"""
from __future__ import annotations

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parents[1]
WINE_SCENE = Path(os.environ.get(
    "WINE_SCENE_SCRIPT", str(SCRIPTS_DIR / "wine-scene.py")))


def run_probe_case(case: str, out_dir: Path) -> subprocess.CompletedProcess[str]:
    """Run one Loading input probe case through the script's own CLI."""
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    return subprocess.run(
        [sys.executable, str(WINE_SCENE), "--attach", str(out_dir),
         "--display", ":299", "--loading-input-probe-selftest", case],
        capture_output=True, text=True, env=env, check=False,
    )


class LoadingInputProbeSelftest(unittest.TestCase):
    def test_tap_keeps_both_frames_and_the_wire_view(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            result = run_probe_case("loader-x", Path(tmp))
            shots = Path(tmp) / "loading-input-probe-shots"
            logs = (Path(tmp) / "loading-input-probe.log").read_text(
                encoding="utf-8")
            before = (shots / "loading-input-before.png").is_file()
            after = (shots / "loading-input-after.png").is_file()
        self.assertEqual(0, result.returncode, result.stdout + result.stderr)
        self.assertIn("frame 1 screen=loading", result.stdout)
        self.assertIn("loading input BEFORE", result.stdout)
        self.assertIn("loading input key=x", result.stdout)
        self.assertIn("loading input AFTER frames=3", result.stdout)
        self.assertIn("loading input wire C2S:2021", result.stdout)
        self.assertTrue(before)
        self.assertTrue(after)
        self.assertNotIn("loading input FAILED", logs)

    def test_no_loading_frame_refuses_the_tap(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            result = run_probe_case("song-ended", Path(tmp))
            logs = (Path(tmp) / "loading-input-probe.log").read_text(
                encoding="utf-8")
        self.assertEqual(1, result.returncode, result.stdout + result.stderr)
        self.assertIn("loading input FAILED reason=no Loading frame", result.stdout)
        self.assertNotIn("loading input key=", logs)


if __name__ == "__main__":
    unittest.main()
