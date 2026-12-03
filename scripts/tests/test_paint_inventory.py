"""Pin the paint inventory generator: it reports the census, never a lookup."""

from __future__ import annotations

import re
import subprocess
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
GENERATOR = REPO / "scripts/gen-paint-inventory.py"
OUTPUT = REPO / "docs/parity/paint-inventory.md"


class PaintInventoryTest(unittest.TestCase):
    def test_generator_carries_no_hardcoded_staged_block(self) -> None:
        """A table naming a block as staged is documentation pretending to be a pin."""
        source = GENERATOR.read_text(encoding="utf-8")
        self.assertNotIn("BIND_STAGERS", source)
        self.assertNotRegex(source, r'"stage_[a-z_]+_sheet"')

    def test_check_passes_on_the_committed_report(self) -> None:
        done = subprocess.run(
            ["python3", str(GENERATOR), "--check"], capture_output=True, text=True, check=False
        )
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)

    def test_report_counts_every_reason_letter(self) -> None:
        text = OUTPUT.read_text(encoding="utf-8")
        for letter in "BNPCRXZ":
            self.assertRegex(text, rf"(?m)^\| {letter} \|", f"reason {letter} missing from the table")
        self.assertIn("301 OPEN rows", text)


if __name__ == "__main__":
    unittest.main()
