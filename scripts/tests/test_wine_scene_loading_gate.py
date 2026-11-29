"""CLI guards for the #1178 Loading gate.

The gate must judge the frame it was asked for: the loader art is a
short-lived scene, so a frame captured after the song ends is not a
signature mismatch. These guards feed synthetic frames through the same
wine-scene.py seam the live drive uses; no Wine, X server, Memoryer or game
data is involved.
"""
from __future__ import annotations

import hashlib
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parents[1]
WINE_SCENE = Path(os.environ.get(
    "WINE_SCENE_SCRIPT", str(SCRIPTS_DIR / "wine-scene.py")))


def run_loading_case(case: str, out_dir: Path) -> subprocess.CompletedProcess[str]:
    """Run one Loading probe case through the script's own CLI."""
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    return subprocess.run(
        [sys.executable, str(WINE_SCENE), "--attach", str(out_dir),
         "--display", ":299", "--loading-probe-selftest", case],
        capture_output=True, text=True, env=env, check=False,
    )


class LoadingGateSelftest(unittest.TestCase):
    def test_loader_frame_is_judged_before_the_song_end(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            result = run_loading_case("early-loader", Path(tmp))
            shots = Path(tmp) / "loading-probe-shots"
            captured = (shots / "loading.png").is_file()
            logs = (Path(tmp) / "loading-probe.log").read_text(encoding="utf-8")
        self.assertEqual(0, result.returncode, result.stdout + result.stderr)
        self.assertIn("frame 1 screen=loading", result.stdout)
        self.assertIn("loading signature warm=", result.stdout)
        self.assertTrue(captured)
        self.assertNotIn("stage loading FAILED", logs)

    def test_failure_names_the_judged_frame_size_and_hash(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            result = run_loading_case("song-ended", Path(tmp))
            shots = Path(tmp) / "loading-probe-shots"
            judged = shots / "probe-failure.png"
            expected_sha256 = hashlib.sha256(judged.read_bytes()).hexdigest()
            logs = (Path(tmp) / "loading-probe.log").read_text(encoding="utf-8")
        self.assertEqual(1, result.returncode, result.stdout + result.stderr)
        self.assertIn("stage loading FAILED", result.stdout)
        self.assertIn(f"frame={judged}", result.stdout)
        self.assertIn("size=800x600", result.stdout)
        self.assertIn(f"sha256={expected_sha256}", result.stdout)
        self.assertIn("badge=0.000", result.stdout)
        self.assertIn(f"frame={judged}", logs)


if __name__ == "__main__":
    unittest.main()
