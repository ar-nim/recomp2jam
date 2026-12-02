#!/usr/bin/env python3
"""Pin the interactive-control screening to the census and its residual queue.

The census statuses are worksheet signals, not verdicts. This test requires
each UNHANDLED/UNKNOWN row to be accounted for exactly once: either in the
screening table with a closed verdict and a cited exe site or code path, or in
the short "Needs one more read" list with the next evidence step.
"""

import re
import unittest
from collections import Counter
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
CENSUS = REPO / "docs/pins/control-census.md"
SCREENING = REPO / "docs/pins/control-screening.md"

VERDICTS = {"DEAD", "RANGE", "ELSEWHERE", "UNPORTED", "PORTED"}
ROW = re.compile(r"^\| (0x[0-9A-Fa-f]+) \| ([^|]+?) \| ([^|]+?) \| (UNHANDLED|UNKNOWN) \| ([^|]+?) \| ([^|]+?) \|$")
QUEUE_ROW = re.compile(r"^\| \d+ \| [^|]+ \| .*`0x[0-9A-Fa-f]+.*` \| [^|]+ \| [^|]+ \| (\d+) \|$")
NEEDS_ROW = re.compile(r"^- `(0x[0-9A-Fa-f]+)`:")


def census_rows():
    """Return the codes and previous statuses the screening must cover."""
    found = {}
    for line in CENSUS.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| 0x"):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) == 7 and cells[5] in {"UNHANDLED", "UNKNOWN"}:
            found[cells[0].upper()] = cells[5]
    return found


def screening_rows():
    """Return screened rows, the needs-read codes, and residual family sizes."""
    text = SCREENING.read_text(encoding="utf-8")
    rows = []
    needs = []
    sizes = []
    section = "front"
    for line in text.splitlines():
        if line.startswith("## "):
            heading = line[3:].strip()
            if heading.startswith("Needs one more read"):
                section = "needs"
            elif heading.startswith("Screened rows"):
                section = "rows"
            elif heading.startswith("Residual queue"):
                section = "queue"
            else:
                section = "other"
            continue
        if section == "rows":
            match = ROW.match(line)
            if match:
                rows.append(match.groups())
        elif section == "needs":
            match = NEEDS_ROW.match(line)
            if match:
                needs.append(match.group(1).upper())
        elif section == "queue":
            match = QUEUE_ROW.match(line)
            if match:
                sizes.append(int(match.group(1)))
    return rows, needs, sizes


EXPECTED = census_rows()
SCREENED, NEEDS, QUEUE_SIZES = screening_rows()
RESIDUAL_SIZE = sum(QUEUE_SIZES)
print(f"control-screening residual size: {RESIDUAL_SIZE} (UNPORTED rows)")


class ControlScreeningTest(unittest.TestCase):
    def test_every_census_row_is_accounted_for_exactly_once(self):
        screened = [row[0].upper() for row in SCREENED]
        self.assertEqual(len(screened), len(set(screened)), "duplicate row in the screening table")
        self.assertEqual(set(screened) & set(NEEDS), set(), "row appears both screened and needs-read")
        self.assertEqual(sorted(screened + NEEDS), sorted(EXPECTED), "screening does not cover the census")

    def test_every_screened_row_has_a_closed_verdict_and_a_citation(self):
        for code, name, scene, previous, verdict, evidence in SCREENED:
            with self.subTest(code=code):
                self.assertIn(verdict, VERDICTS, f"{code}: unknown verdict {verdict}")
                self.assertEqual(EXPECTED[code.upper()], previous, f"{code}: previous status drift")
                self.assertTrue(name.strip() and scene.strip(), f"{code}: missing name or scene")
                self.assertTrue(
                    "0x" in evidence or "crates/" in evidence,
                    f"{code}: evidence cell must name an exe offset or a code path",
                )

    def test_residual_queue_counts_only_unported_rows(self):
        unported = sum(1 for row in SCREENED if row[4] == "UNPORTED")
        self.assertEqual(RESIDUAL_SIZE, unported, "residual queue size differs from UNPORTED count")
        self.assertTrue(QUEUE_SIZES and all(size > 0 for size in QUEUE_SIZES), "queue must list positive family sizes")

    def test_needs_read_rows_name_a_next_evidence_step(self):
        needs_section = SCREENING.read_text(encoding="utf-8").split("## Needs one more read", 1)[1]
        for code in NEEDS:
            with self.subTest(code=code):
                line = next(line for line in needs_section.splitlines() if line.startswith(f"- `{code}`:"))
                self.assertIn("read", line.lower(), f"{code}: name what to read next")


if __name__ == "__main__":
    unittest.main()
