"""CLI selftest for the wine-scene scene-signature gate.

The review leg feeds a synthetic frame to wine-scene.py itself: a frame that
misses the measured channel signature must be refused with a nonzero exit,
and a frame that matches must be labelled. No Wine, X server, Memoryer or game
data is used.
"""
from __future__ import annotations

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np
from PIL import Image

SCRIPTS_DIR = Path(__file__).resolve().parents[1]
WINE_SCENE = Path(os.environ.get(
    "WINE_SCENE_SCRIPT", str(SCRIPTS_DIR / "wine-scene.py")))
REFUSAL_LINE = (
    "stage channel NOT captured: screen shows 'unknown' cue=selftest:mismatch"
)
PROMPT_LINE = (
    "stage planet FAILED reason=wine component prompt present "
    "shot=probe-failure.png"
)
BLANK_LINE = (
    "stage planet FAILED reason=scene did not paint "
    "shot=probe-failure.png"
)
# Measured on the #1176 reference PNG: the dialog's near-white panel sits
# at x=317..706, y=302..491 on a black frame.
PROMPT_PANEL_BOX = (317, 302, 707, 492)


def run_signature_case(case: str, out_dir: Path) -> subprocess.CompletedProcess[str]:
    """Run one CLI selftest case; the script owns the refusal and the exit."""
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    return subprocess.run(
        [sys.executable, str(WINE_SCENE), "--attach", str(out_dir),
         "--display", ":299", "--signature-selftest", case],
        capture_output=True, text=True, env=env, check=False,
    )


def write_prompt_check_frame(path: Path, kind: str) -> None:
    """Paint a dialog frame or a blank frame at the measured placement."""
    frame = np.zeros((600, 800, 3), dtype=np.uint8)
    if kind == "prompt":
        left, top, right, bottom = PROMPT_PANEL_BOX
        frame[top:bottom, left:right] = (245, 245, 245)
    Image.fromarray(frame).save(path)


def run_prompt_check(path: Path, out_dir: Path) -> subprocess.CompletedProcess[str]:
    """Ask wine-scene.py to name the failure for one captured frame."""
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    return subprocess.run(
        [sys.executable, str(WINE_SCENE), "--attach", str(out_dir),
         "--display", ":299", "--prompt-check", str(path)],
        capture_output=True, text=True, env=env, check=False,
    )


class ComponentPromptGateSelftest(unittest.TestCase):
    def test_prompt_panel_names_the_modal_in_the_stage_failure(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            frame = Path(tmp) / "prompt.png"
            write_prompt_check_frame(frame, "prompt")
            result = run_prompt_check(frame, Path(tmp))
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertIn(PROMPT_LINE, result.stdout)
        self.assertNotIn("scene did not paint", result.stdout)

    def test_blank_frame_names_scene_not_painted_in_the_stage_failure(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            frame = Path(tmp) / "blank.png"
            write_prompt_check_frame(frame, "blank")
            result = run_prompt_check(frame, Path(tmp))
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertIn(BLANK_LINE, result.stdout)
        self.assertNotIn("wine component prompt present", result.stdout)


class SignatureGateSelftest(unittest.TestCase):
    def test_mismatched_frame_is_refused_with_nonzero_exit(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            result = run_signature_case("mismatch", Path(tmp))
            shots = list((Path(tmp) / "selftest-shots").glob("*.png"))
        self.assertEqual(1, result.returncode, result.stderr)
        self.assertIn(REFUSAL_LINE, result.stdout)
        self.assertEqual([], shots)

    def test_matching_frame_passes_the_gate_with_zero_exit(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            result = run_signature_case("match", Path(tmp))
            shot_written = (
                Path(tmp) / "selftest-shots" / "channel.png").is_file()
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertIn("frame 1 screen=channel", result.stdout)
        self.assertTrue(shot_written)


if __name__ == "__main__":
    unittest.main()
