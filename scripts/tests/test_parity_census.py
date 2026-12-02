#!/usr/bin/env python3
"""Guards for the generated Interface1.opi parity census.

The archive is game data and is absent in CI: every test skips when it is not
reachable. With data, the committed census must equal a fresh generation, and
every row must carry a parseable id, a kind, and a reported UNKNOWN bucket.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
import tempfile
import unittest
from collections import Counter, defaultdict
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
GENERATOR = REPO / "scripts/gen-parity-census.py"
CENSUS = REPO / "docs/parity/census.md"
SCENES_TSV = REPO / "scripts/parity-census-scenes.tsv"
ARCHIVE_RELATIVE_PATH = Path("O2Jam/Image/Interface1.opi")
ROW_HEADER = "| id | name | state | kind | status |"

UNKNOWN_LINE = re.compile(
    r"^UNKNOWN: (\d+) ids across (\d+) subjects: (.+)\.$", re.MULTILINE
)
TOTALS_LINE = re.compile(
    r"^TOTALS: ids=(\d+) interactive=(\d+) paint=(\d+) states=(\d+)$", re.MULTILINE
)


def read_rows(text: str) -> list[list[str]]:
    """Read the committed row table, including malformed rows, without filter."""
    lines = text.splitlines()
    header = lines.index(ROW_HEADER)
    rows = []
    for line in lines[header + 2 :]:
        if not line.startswith("|"):
            break
        rows.append([cell.strip() for cell in line.strip("|").split("|")])
    return rows


def subject_of(name_cell: str) -> str:
    """Take the subject from the first name in a census row."""
    return name_cell.split(",", 1)[0].split("_")[2]


class ParityCensusTest(unittest.TestCase):
    def setUp(self) -> None:
        self.env = dict(os.environ)
        override = self.env.get("O2JAM_INSTALL_ROOT")
        if override is not None:
            root = Path(override) if override else REPO / ".empty-install-root"
        else:
            root = Path(self.env.get("CARGO_MANIFEST_DIR", REPO)) / "install-root"
        self.archive = root / ARCHIVE_RELATIVE_PATH
        if not self.archive.is_file():
            self.skipTest(f"archive absent: {self.archive}")

    def generate_to_temp(self) -> tuple[str, str]:
        """Run the generator with data; return its stdout and rendered text."""
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "census.md"
            result = subprocess.run(
                [sys.executable, str(GENERATOR), "--output", str(output)],
                cwd=REPO,
                env=self.env,
                capture_output=True,
                text=True,
                timeout=120,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            return result.stdout, output.read_text(encoding="utf-8")

    def test_committed_census_matches_the_generator_now(self) -> None:
        """A stale committed file fails instead of drifting from the archive."""
        _, generated = self.generate_to_temp()
        committed = CENSUS.read_text(encoding="utf-8")
        self.assertEqual(committed, generated, "regenerate docs/parity/census.md")

    def test_every_row_has_a_parseable_hex_id_and_a_kind(self) -> None:
        """No row may hide an unparsed id or an unclassified control."""
        rows = read_rows(CENSUS.read_text(encoding="utf-8"))
        self.assertGreater(len(rows), 0, "the census has no rows")
        for cells in rows:
            with self.subTest(id=cells[0] if cells else "<empty>"):
                self.assertEqual(len(cells), 5, cells)
                value = int(cells[0], 16)
                self.assertEqual(cells[0], f"0x{value:08X}")
                self.assertIn(cells[3], {"interactive", "paint"})
                self.assertTrue(cells[2], "state is empty")
                self.assertEqual(cells[4], "OPEN")

    def test_totals_match_the_rows(self) -> None:
        """The ledger line counts real rows, and cannot say zero for them."""
        text = CENSUS.read_text(encoding="utf-8")
        match = TOTALS_LINE.search(text)
        self.assertIsNotNone(match, "TOTALS line is missing")
        rows = read_rows(text)
        self.assertEqual(int(match.group(1)), len(rows))
        self.assertEqual(int(match.group(2)), sum(row[3] == "interactive" for row in rows))
        self.assertEqual(int(match.group(3)), sum(row[3] == "paint" for row in rows))
        states = {row[2] for row in rows if row[2] != "UNKNOWN"}
        self.assertEqual(int(match.group(4)), len(states))

    def test_unknown_bucket_is_reported_with_its_size_and_subjects(self) -> None:
        """UNKNOWN is never zero-silenced or hidden in an untallied row."""
        text = CENSUS.read_text(encoding="utf-8")
        match = UNKNOWN_LINE.search(text)
        self.assertIsNotNone(match, "UNKNOWN line is missing")
        unknown_rows = [row for row in read_rows(text) if row[2] == "UNKNOWN"]
        subjects = Counter(subject_of(row[1]) for row in unknown_rows)
        self.assertEqual(int(match.group(1)), len(unknown_rows))
        self.assertEqual(int(match.group(2)), len(subjects))
        for subject, count in subjects.items():
            self.assertIn(f"{subject} {count}", match.group(3))
        print(f"UNKNOWN count: {len(unknown_rows)}; subjects: {dict(subjects)}")

    def test_tsv_conflicts_are_named_in_the_census(self) -> None:
        """A subject mapped twice in the authority is shown, not resolved."""
        scenes: dict[str, set[str]] = defaultdict(set)
        for line in SCENES_TSV.read_text(encoding="utf-8").splitlines():
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            columns = line.split("\t")
            if len(columns) >= 2 and columns[0].strip():
                scenes[columns[0].strip().upper()].add(columns[1].strip())
        text = CENSUS.read_text(encoding="utf-8")
        for subject, found in scenes.items():
            if len(found) > 1:
                with self.subTest(subject=subject):
                    self.assertIn(f"TSV conflict: `{subject}`", text)


if __name__ == "__main__":
    unittest.main()
