"""Hermetic shape guard for the #620 Loading-gate timing file.

The drive writes one TSV beside the screenshots: four named legs, each with
monotonic start/end instants and a non-negative duration. This guard runs the
script's own synthetic timing case, so it needs no Wine, Memoryer, or game
data.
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
EXPECTED_HEADER = (
    "leg\tstart_cue\tend_cue\tstart_ns\tend_ns\tduration_ms")
EXPECTED_LEGS = ("validation", "staging", "decrypt", "codec")


def run_timing_case(out_dir: Path) -> subprocess.CompletedProcess[str]:
    """Ask wine-scene.py to write one synthetic timing file."""
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    return subprocess.run(
        [sys.executable, str(WINE_SCENE), "--attach", str(out_dir),
         "--display", ":299", "--timing-selftest"],
        capture_output=True, text=True, env=env, check=False,
    )


def timing_rows(path: Path) -> list[dict[str, str]]:
    """Read the TSV as named rows with its header removed."""
    lines = path.read_text(encoding="utf-8").splitlines()
    names = lines[0].split("\t")
    return [dict(zip(names, line.split("\t"), strict=True))
            for line in lines[1:]]


class LoadingGateTimingShape(unittest.TestCase):
    def test_four_named_legs_carry_non_negative_monotonic_spans(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out_dir = Path(tmp)
            result = run_timing_case(out_dir)
            timing_path = out_dir / "artifacts" / "loading-gate-timing.tsv"
            lines = timing_path.read_text(encoding="utf-8").splitlines()
            rows = timing_rows(timing_path)

        self.assertEqual(0, result.returncode, result.stdout + result.stderr)
        self.assertEqual(EXPECTED_HEADER, lines[0])
        self.assertEqual(list(EXPECTED_LEGS), [row["leg"] for row in rows])
        for row in rows:
            start_ns = int(row["start_ns"])
            end_ns = int(row["end_ns"])
            duration_ms = float(row["duration_ms"])
            self.assertLessEqual(0, start_ns, row["leg"])
            self.assertLessEqual(start_ns, end_ns, row["leg"])
            self.assertAlmostEqual(
                (end_ns - start_ns) / 1_000_000, duration_ms, places=3,
                msg=row["leg"])


if __name__ == "__main__":
    unittest.main()
