#!/usr/bin/env python3
"""Guards for the interactive control census.

The census is committed documentation, so these checks need no game data and
no exe. They run in CI: every interactive id from the Interface1.opi census
must appear exactly once with a status, a mapped id must name its exe dispatch
function and handler, and an UNKNOWN id must say what was searched. The gap is
printed on every run so an UNHANDLED family cannot rot in silence.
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
CENSUS = REPO / "docs/parity/census.md"
CONTROL_CENSUS = REPO / "docs/pins/control-census.md"
GENERATOR = REPO / "scripts/gen-control-census.py"
DECOMPILE_DIR = Path.home() / "scratch/p374-rea/decomp/functions"

PARITY_HEADER = "| id | name | state | kind | status |"
CONTROL_HEADER = (
    "| id | name | state | dispatch (file offset) | handler VA | status | note |"
)
STATUSES = {"HANDLED", "UNHANDLED", "UNKNOWN"}
TOTALS_LINE = re.compile(
    r"^TOTALS: ids=(\d+) mapped=(\d+) HANDLED=(\d+) UNHANDLED=(\d+) "
    r"UNKNOWN=(\d+)$",
    re.MULTILINE,
)
DISPATCH_CELL = re.compile(r"^`(FUN_[0-9a-f]+)` \(`0x[0-9a-f]+`\)$")
HANDLER_CELL = re.compile(r"^(?:`(FUN_[0-9a-f]+)` \(`0x[0-9a-f]+`\)|inline)$")


def read_rows(path: Path, header: str) -> list[list[str]]:
    """Read a markdown table after its header, including malformed rows."""
    lines = path.read_text(encoding="utf-8").splitlines()
    start = lines.index(header)
    rows: list[list[str]] = []
    for line in lines[start + 2 :]:
        if not line.startswith("|"):
            break
        rows.append([cell.strip() for cell in line.strip("|").split("|")])
    return rows


def interactive_ids() -> dict[str, tuple[str, str]]:
    """Map interactive code to (name, state) from the archive census."""
    return {
        cells[0]: (cells[1], cells[2])
        for cells in read_rows(CENSUS, PARITY_HEADER)
        if len(cells) == 5 and cells[3] == "interactive"
    }


def control_rows() -> list[list[str]]:
    """Read the interactive dispatch census rows."""
    return read_rows(CONTROL_CENSUS, CONTROL_HEADER)


def family_of(name: str) -> str:
    """Collapse a control name to its family by dropping its trailing index."""
    first = name.split(",", 1)[0]
    return re.sub(r"\d+$", "", first)


class ControlCensusTest(unittest.TestCase):
    def test_every_interactive_id_has_exactly_one_row(self) -> None:
        """An omitted or duplicated id would hide a gap in the census."""
        expected = interactive_ids()
        rows = control_rows()
        self.assertEqual(len(rows), len(expected))
        seen = Counter(cells[0] for cells in rows)
        self.assertEqual(
            [code for code, count in seen.items() if count != 1],
            [],
            "every id must have exactly one row",
        )
        self.assertEqual(set(seen), set(expected))
        for code, count in seen.items():
            self.assertEqual(count, 1, f"{code} appears {count} times")

    def test_every_row_has_a_status(self) -> None:
        """A row without a status is the failure this guard exists to catch."""
        missing: list[str] = []
        invalid: list[str] = []
        for cells in control_rows():
            code = cells[0] if cells else "<empty>"
            if len(cells) != 7:
                missing.append(f"{code}: {len(cells)} cells")
                continue
            if cells[5] not in STATUSES:
                missing.append(f"{code}: status {cells[5]!r}")
            if cells[5] in STATUSES and not cells[6]:
                invalid.append(f"{code}: empty note")
        self.assertEqual(missing, [], "these ids have no valid status")
        self.assertEqual(invalid, [], "these rows have no explanation")

    def test_mapped_rows_name_a_dispatch_and_a_handler(self) -> None:
        """A mapped row must pin the exe function and the arm's first call."""
        for cells in control_rows():
            if cells[5] == "UNKNOWN":
                self.assertRegex(
                    cells[6],
                    r"(?:searched `FUN_|full-image search)",
                    f"{cells[0]}: an UNKNOWN id must name what was searched",
                )
                continue
            self.assertRegex(
                cells[3], DISPATCH_CELL, f"{cells[0]}: dispatch cell is not a VA"
            )
            self.assertRegex(
                cells[4], HANDLER_CELL, f"{cells[0]}: handler cell is not a VA"
            )
            self.assertEqual(cells[6], "arm read in exe")

    def test_totals_match_the_rows_and_the_gap_is_printed(self) -> None:
        """The headline counts must describe the rows, and the gap is visible."""
        text = CONTROL_CENSUS.read_text(encoding="utf-8")
        match = TOTALS_LINE.search(text)
        self.assertIsNotNone(match, "TOTALS line is missing")
        rows = control_rows()
        statuses = Counter(cells[5] for cells in rows)
        totals = (len(rows), sum(cells[3] != "none" for cells in rows)) + tuple(
            statuses[name] for name in ("HANDLED", "UNHANDLED", "UNKNOWN")
        )
        self.assertEqual(tuple(int(value) for value in match.groups()), totals)
        per_scene: dict[str, int] = defaultdict(int)
        families: Counter[str] = Counter()
        for cells in rows:
            if cells[5] == "UNHANDLED":
                per_scene[cells[2]] += 1
                families[family_of(cells[1])] += 1
        biggest = families.most_common(1)[0] if families else ("none", 0)
        self.assertIn(
            f"BIGGEST UNHANDLED FAMILY: {biggest[0]} ({biggest[1]} ids)", text
        )
        print(f"UNHANDLED count: {statuses['UNHANDLED']}")
        print(f"UNHANDLED by scene: {dict(sorted(per_scene.items()))}")
        print(f"Biggest UNHANDLED family: {biggest[0]} ({biggest[1]})")

    def test_names_and_states_match_the_archive_census(self) -> None:
        """A row may not rename an id or move it to another scene."""
        expected = interactive_ids()
        for cells in control_rows():
            name, state = expected[cells[0]]
            self.assertEqual(cells[1], name, f"{cells[0]}: name drifted")
            self.assertEqual(cells[2], state, f"{cells[0]}: state drifted")

    def test_committed_census_matches_the_generator_when_corpus_exists(self) -> None:
        """With the pinned decompile present, the committed doc must be fresh."""
        if not DECOMPILE_DIR.is_dir():
            self.skipTest(f"decompile corpus absent: {DECOMPILE_DIR}")
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "control-census.md"
            result = subprocess.run(
                [sys.executable, str(GENERATOR), "--output", str(output)],
                cwd=REPO,
                env=dict(os.environ),
                capture_output=True,
                text=True,
                timeout=120,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            generated = output.read_text(encoding="utf-8")
        self.assertEqual(
            CONTROL_CENSUS.read_text(encoding="utf-8"),
            generated,
            "regenerate docs/pins/control-census.md",
        )


if __name__ == "__main__":
    unittest.main()
