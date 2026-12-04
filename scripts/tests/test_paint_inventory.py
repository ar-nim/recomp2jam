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
        # A reason letter may legitimately reach zero and leave the table (C
        # did on 2026-12-02), so only the letters still present are counted;
        # their sum must equal the generator total.
        letters = set(re.findall(r"(?m)^\| ([A-Z]) \|", text))
        self.assertLessEqual(letters, set("BNPCRXZ"), "unknown reason letter")
        self.assertGreaterEqual(len(letters), 1, "no reason rows at all")
        # The reason table's counts must sum to the generator's own total, so a
        # row cannot be dropped without the number changing.
        counts = [int(m.group(1)) for m in re.finditer(r"(?m)^\| [A-Z] \|[^|]*\| (\d+) \|", text)]
        self.assertEqual(sum(counts), self.generator_total(), "reason counts do not sum to the total")

    @staticmethod
    def generator_total() -> int:
        done = subprocess.run(
            ["python3", str(GENERATOR), "--check"], capture_output=True, text=True, check=False
        )
        match = re.search(r"(\d+) OPEN rows", done.stdout)
        assert match is not None, done.stdout
        return int(match.group(1))


if __name__ == "__main__":
    unittest.main()
