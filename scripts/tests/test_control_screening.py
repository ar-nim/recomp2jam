#!/usr/bin/env python3
"""Pin the generated control screening to the census, the TSV and its queue.

The census statuses are worksheet signals, not verdicts. This test requires
each UNHANDLED/UNKNOWN row to be accounted for exactly once: the generated
screening table must cover it with a closed verdict and a cited source, and the
residual queue must list exactly the UNPORTED ids. The markdown is generated
from ``control-screening.tsv``; a hand edit fails the generator-equality test.
"""

import importlib.util
import re
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPTS = REPO / "scripts"
CENSUS = REPO / "docs/pins/control-census.md"
TSV = REPO / "docs/pins/control-screening.tsv"
SCREENING = REPO / "docs/pins/control-screening.md"

VERDICTS = {"DEAD", "RANGE", "ELSEWHERE", "UNPORTED", "PORTED"}
ROW = re.compile(
    r"^\| (0x[0-9A-Fa-f]+) \| ([^|]+?) \| ([^|]+?) \| "
    r"(UNHANDLED|UNKNOWN) \| ([^|]+?) \| ([^|]+?) \|$"
)
QUEUE_ROW = re.compile(
    r"^\| \d+ \| [^|]+ \| (?P<ids>[^|]+) \| [^|]+ \| [^|]+ \| (?P<size>\d+) \|$"
)
QUEUE_CODE = re.compile(r"`(0x[0-9A-Fa-f]+)`")
NEEDS_ROW = re.compile(r"^- `(0x[0-9A-Fa-f]+)`:")
TSV_HEADER = "code\tverdict\tevidence"


def normalized_code(code):
    """Uppercase hex digits without uppercasing the 0x prefix."""
    return f"0x{code[2:].upper()}"


def load_generator():
    """Import the hyphen-named generator as a module for the equality guard."""
    path = SCRIPTS / "gen-control-screening.py"
    spec = importlib.util.spec_from_file_location("gen_control_screening", path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def census_rows():
    """Return the codes and previous statuses the screening must cover."""
    found = {}
    for line in CENSUS.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| 0x"):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) == 7 and cells[5] in {"UNHANDLED", "UNKNOWN"}:
            found[normalized_code(cells[0])] = (cells[1], cells[2], cells[5])
    return found


def verdict_source():
    """Return TSV codes in file order and their editable verdict/evidence."""
    codes = []
    rows = {}
    for line in TSV.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#") or line == TSV_HEADER:
            continue
        cells = line.split("\t")
        if len(cells) != 3:
            raise AssertionError(f"malformed verdict row: {line!r}")
        code, verdict, evidence = cells
        normalized = normalized_code(code)
        codes.append(code)
        rows[normalized] = (verdict, evidence)
    return codes, rows


def screening_rows():
    """Return screened rows, needs-read codes and residual queue groups."""
    text = SCREENING.read_text(encoding="utf-8")
    rows = []
    needs = []
    queue = []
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
                needs.append(normalized_code(match.group(1)))
        elif section == "queue":
            match = QUEUE_ROW.match(line)
            if match:
                codes = [normalized_code(code) for code in QUEUE_CODE.findall(match.group("ids"))]
                queue.append((codes, int(match.group("size"))))
    return rows, needs, queue


EXPECTED = census_rows()
TSV_CODES, TSV_ROWS = verdict_source()
SCREENED, NEEDS, QUEUE = screening_rows()
RESIDUAL_SIZE = sum(size for _, size in QUEUE)


class ControlScreeningTest(unittest.TestCase):
    def test_every_census_row_is_accounted_for_exactly_once(self):
        screened = [normalized_code(row[0]) for row in SCREENED]
        self.assertEqual(len(screened), len(set(screened)), "duplicate row in the screening table")
        self.assertEqual(set(screened) & set(NEEDS), set(), "row appears both screened and needs-read")
        self.assertEqual(sorted(screened + NEEDS), sorted(EXPECTED), "screening does not cover the census")

    def test_every_screened_row_has_a_closed_verdict_and_a_citation(self):
        for code, name, scene, previous, verdict, evidence in SCREENED:
            with self.subTest(code=code):
                self.assertIn(verdict, VERDICTS, f"{code}: unknown verdict {verdict}")
                self.assertEqual(EXPECTED[normalized_code(code)][2], previous, f"{code}: previous status drift")
                self.assertEqual(EXPECTED[normalized_code(code)][0], name, f"{code}: name drift")
                self.assertEqual(EXPECTED[normalized_code(code)][1], scene, f"{code}: scene drift")
                self.assertTrue(name.strip() and scene.strip(), f"{code}: missing name or scene")
                self.assertTrue(
                    "0x" in evidence or "crates/" in evidence,
                    f"{code}: evidence cell must name an exe offset or a code path",
                )

    def test_residual_queue_counts_only_unported_rows(self):
        unported = sorted(normalized_code(row[0]) for row in SCREENED if row[4] == "UNPORTED")
        queued = [code for codes, _ in QUEUE for code in codes]
        self.assertEqual(RESIDUAL_SIZE, len(unported), "residual queue size differs from UNPORTED count")
        self.assertEqual(sorted(queued), unported, "queue must list each UNPORTED id exactly once")
        self.assertEqual(bool(QUEUE), bool(unported),
                         "an empty queue is valid only when no row is UNPORTED")
        self.assertTrue(all(size > 0 for _, size in QUEUE),
                        "queue must list positive family sizes")
        for codes, size in QUEUE:
            self.assertEqual(len(codes), size, f"queue group declares {size} ids but lists {len(codes)}")
            self.assertEqual(len({EXPECTED[code][1] for code in codes}), 1,
                             "queue group mixes scenes")

    def test_needs_read_rows_name_a_next_evidence_step(self):
        needs_section = SCREENING.read_text(encoding="utf-8").split("## Needs one more read", 1)[1]
        if not NEEDS:
            self.assertIn("(none)", needs_section, "an empty needs-read list must say so")
        for code in NEEDS:
            with self.subTest(code=code):
                line = next(line for line in needs_section.splitlines() if line.startswith(f"- `{code}`:"))
                self.assertIn("read", line.lower(), f"{code}: name what to read next")

    def test_verdict_tsv_matches_every_generated_row(self):
        self.assertEqual(TSV_CODES,
                         sorted(TSV_CODES, key=lambda code: int(code, 16)),
                         "the verdict source must stay sorted by code")
        self.assertEqual(set(TSV_ROWS), set(EXPECTED), "TSV codes must equal the census target")
        for code, _, _, _, verdict, evidence in SCREENED:
            with self.subTest(code=code):
                self.assertIn(verdict, VERDICTS)
                self.assertEqual(TSV_ROWS[normalized_code(code)], (verdict, evidence),
                                 f"{code}: markdown disagrees with the verdict source")

    def test_committed_markdown_is_the_generated_document(self):
        generator = load_generator()
        self.assertEqual(generator.render_document(), SCREENING.read_text(encoding="utf-8"),
                         "control-screening.md was hand-edited; regenerate it from the TSV")


if __name__ == "__main__":
    print(f"control-screening residual size: {RESIDUAL_SIZE} (UNPORTED rows)")
    unittest.main()
