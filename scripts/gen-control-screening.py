#!/usr/bin/env python3
"""Render docs/pins/control-screening.md from its verdict source and the census.

The markdown is derived data: one row per interactive id that
``docs/pins/control-census.md`` marks UNHANDLED or UNKNOWN, a residual queue of
the UNPORTED ids, and counts over both. A lane edits
``docs/pins/control-screening.tsv`` (code, verdict, evidence), runs this script,
and commits the TSV and the generated markdown together. ``--check`` fails when
the committed markdown differs from what this script would write.

Usage: ``python3 scripts/gen-control-screening.py [--check]``.
"""

from __future__ import annotations

import argparse
import difflib
import re
import sys
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parent
REPO_DIR = SCRIPTS_DIR.parent
TSV = REPO_DIR / "docs/pins/control-screening.tsv"
CENSUS = REPO_DIR / "docs/pins/control-census.md"
OUTPUT = REPO_DIR / "docs/pins/control-screening.md"

EXE_SHA256 = "83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b"
BATCH_EVIDENCE_ID = "ev_f10e43ea44e2f1cc0538cf10bb9fc0de7cb5c3504bf35f03e0d9a72b0e11292f"
VERDICTS = ("DEAD", "RANGE", "ELSEWHERE", "UNPORTED", "PORTED")
CENSUS_STATUSES = {"HANDLED", "UNHANDLED", "UNKNOWN"}
SCREENED_STATUSES = {"UNHANDLED", "UNKNOWN"}
CODE = re.compile(r"^0[xX][0-9A-Fa-f]{8}$")
CITATION = re.compile(r"0x[0-9a-fA-F]+|crates/")
TSV_HEADER = "code\tverdict\tevidence"


@dataclass(frozen=True)
class Verdict:
    """One editable verdict from the TSV."""

    code: str
    verdict: str
    evidence: str


@dataclass(frozen=True)
class CensusEntry:
    """One interactive id whose name and scene come from the census."""

    code: str
    name: str
    scene: str
    status: str


def read_verdicts(path: Path = TSV) -> list[Verdict]:
    """Read the sorted verdict source; comment lines document the workflow."""
    verdicts: list[Verdict] = []
    seen: set[str] = set()
    for line_number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("#") or line == TSV_HEADER:
            continue
        cells = line.split("\t")
        if len(cells) != 3:
            raise ValueError(f"TSV line {line_number}: expected 3 tab-separated cells")
        code, verdict, evidence = (cell.strip() for cell in cells)
        if not CODE.match(code):
            raise ValueError(f"TSV line {line_number}: malformed code {code!r}")
        if verdict not in VERDICTS:
            raise ValueError(f"TSV line {line_number}: unknown verdict {verdict!r}")
        if not evidence or CITATION.search(evidence) is None:
            raise ValueError(f"TSV line {line_number}: evidence must cite an exe offset or crates/ path")
        if code.upper() in seen:
            raise ValueError(f"TSV line {line_number}: duplicate code {code}")
        normalized = f"0x{code[2:].upper()}"
        seen.add(normalized)
        verdicts.append(Verdict(normalized, verdict, evidence))
    ordered = [verdict.code for verdict in verdicts]
    if ordered != sorted(ordered, key=lambda code: int(code, 16)):
        raise ValueError("TSV codes must be sorted by numeric value")
    return verdicts


def read_census(path: Path = CENSUS) -> list[CensusEntry]:
    """Read every interactive id and its worksheet status from the census."""
    entries: list[CensusEntry] = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| 0x"):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) == 7 and cells[5] in CENSUS_STATUSES:
            entries.append(CensusEntry(cells[0], cells[1], cells[2], cells[5]))
    return entries


def index_verdicts(
    entries: list[CensusEntry], verdicts: list[Verdict]
) -> dict[str, Verdict]:
    """Require a verdict for every screened id and no verdict for any other id."""
    by_code = {verdict.code: verdict for verdict in verdicts}
    targets = {entry.code for entry in entries if entry.status in SCREENED_STATUSES}
    missing = sorted(targets - by_code.keys())
    extra = sorted(by_code.keys() - targets)
    if missing or extra:
        raise ValueError(
            f"verdict source drift: {len(missing)} missing, {len(extra)} extra; "
            f"first missing={missing[:3]}, first extra={extra[:3]}"
        )
    return by_code


def render_screened_rows(
    entries: list[CensusEntry], by_code: dict[str, Verdict]
) -> list[str]:
    """Render one table row per id the census still marks UNHANDLED/UNKNOWN."""
    lines = [
        "## Screened rows",
        "",
        "| id | name | scene | previous status | verdict | evidence |",
        "|---|---|---|---|---|---|",
    ]
    for entry in entries:
        if entry.status not in SCREENED_STATUSES:
            continue
        verdict = by_code[entry.code]
        lines.append(
            f"| {entry.code} | {entry.name} | {entry.scene} | {entry.status} | "
            f"{verdict.verdict} | {verdict.evidence} |"
        )
    return lines


def render_summary(
    entries: list[CensusEntry], by_code: dict[str, Verdict]
) -> list[str]:
    """Derive the verdict and per-scene counts from the verdict source."""
    screened = [entry for entry in entries if entry.status in SCREENED_STATUSES]
    counts = Counter(by_code[entry.code].verdict for entry in screened)
    by_scene: dict[str, Counter[str]] = defaultdict(Counter)
    for entry in screened:
        by_scene[entry.scene][by_code[entry.code].verdict] += 1

    lines = [
        "## Summary",
        "",
        "Counts per verdict:",
        "",
        "| verdict | ids |",
        "|---|---:|",
    ]
    lines += [f"| {verdict} | {counts[verdict]} |" for verdict in VERDICTS]
    lines += [f"| **total** | **{len(screened)}** |", "", "Per scene:", ""]
    lines.append("| scene | " + " | ".join(VERDICTS) + " | total |")
    lines.append("|" + "|".join(["---"] + ["---:"] * (len(VERDICTS) + 1)) + "|")
    for scene in sorted(by_scene):
        per_verdict = [by_scene[scene][verdict] for verdict in VERDICTS]
        cells = " | ".join(str(count) for count in per_verdict)
        lines.append(f"| {scene} | {cells} | {sum(per_verdict)} |")
    return lines


def render_queue(
    entries: list[CensusEntry], by_code: dict[str, Verdict]
) -> list[str]:
    """Group the UNPORTED ids by census scene and show the arm to port."""
    by_scene: dict[str, list[str]] = defaultdict(list)
    for entry in entries:
        if entry.status in SCREENED_STATUSES and by_code[entry.code].verdict == "UNPORTED":
            by_scene[entry.scene].append(entry.code)

    total = sum(len(codes) for codes in by_scene.values())
    lines = [
        "## Residual queue",
        "",
        f"Only `UNPORTED` rows: {total} ids, grouped by census scene. Each row names "
        "the exe arm to port and pin with a Guard (`docs/live-path-reachability.md`); "
        "the census status alone is not a verdict.",
        "",
        "| order | scene | ids | exe handler | suggested ticket | size |",
        "|---:|---|---|---|---|---:|",
    ]
    for order, scene in enumerate(sorted(by_scene), 1):
        codes = by_scene[scene]
        ids = ", ".join(f"`{code}`" for code in codes)
        handlers = "; ".join(by_code[code].evidence for code in codes)
        lines.append(
            f"| {order} | {scene} | {ids} | {handlers} | port arm + Guard | {len(codes)} |"
        )
    return lines


DEAD_NOTE = """### DEAD means no player-reachable input, not "the control is absent"

A `DEAD` row is a control the player cannot reach as an input: no live dispatch arm
reads its code, or the block stages it with a zero rect so no hit area exists. It
does not mean the archive lacks the control. `STATE_CHANNEL` is the clearest case:
its 18 interactive rows are **created** (the state-open gate builds them) with a
zero rect, because the block's bare `BOUND` selects no rect list, and no arm reads
the codes. If a later change gives that block geometry, these rows must be screened
again - the verdict is about reachability, not existence."""

VERDICT_NOTE = """The verdict set is closed: `DEAD` (no live arm; the block or control is not reachable as an input), `RANGE` (covered by code arithmetic, not a per-id branch), `ELSEWHERE` (dispatch found in a function outside the census 66), `UNPORTED` (a real exe arm with no shell equivalent), and `PORTED` (the shell has the behavior under another code path). Only `UNPORTED` enters the residual queue. `HANDLED` in the census stays a grep signal; it is not re-verified here."""


def render_document() -> str:
    """Render the whole screening document from the TSV and the census."""
    entries = read_census()
    by_code = index_verdicts(entries, read_verdicts())
    screened = [entry for entry in entries if entry.status in SCREENED_STATUSES]
    unhandled = sum(entry.status == "UNHANDLED" for entry in screened)
    unknown = sum(entry.status == "UNKNOWN" for entry in screened)

    lines = [
        "# Interactive control screening — 7.55",
        "",
        f"Target: `OTwo.exe` 7.55, SHA-256 `{EXE_SHA256}`. Input: "
        f"`docs/pins/control-census.md` ({len(entries)} ids; {unhandled} UNHANDLED and "
        f"{unknown} UNKNOWN screened here). Method: `docs/parity-method.md`; static "
        "evidence from a full `decompile_all` export, "
        f"`{BATCH_EVIDENCE_ID}`. Ghidra VA = file offset + `0x400000`. Every row below "
        "was read in that export; constants are spelled in hex and decimal in the "
        "decompiler output.",
        "",
        "Generated by `scripts/gen-control-screening.py` from "
        "`docs/pins/control-screening.tsv`; do not edit by hand.",
        "",
        VERDICT_NOTE,
        "",
        "## Needs one more read",
        "",
        f"(none) — the full export settles all {len(screened)} screened rows. A row "
        "that could not be read would be listed here with the exact function or "
        "capture to read next, and would not appear in the table.",
        "",
    ]
    lines += render_screened_rows(entries, by_code)
    lines += ["", *render_summary(entries, by_code), "", *render_queue(entries, by_code)]
    lines += ["", DEAD_NOTE]
    return "\n".join(lines) + "\n"


def report_difference(committed: str, generated: str) -> None:
    """Show why --check fails, with paths that name both sides of the diff."""
    diff = difflib.unified_diff(
        committed.splitlines(keepends=True),
        generated.splitlines(keepends=True),
        fromfile=str(OUTPUT.relative_to(REPO_DIR)),
        tofile="generated",
        n=2,
    )
    sys.stderr.writelines(diff)
    print(
        "control-screening: run python3 scripts/gen-control-screening.py to regenerate",
        file=sys.stderr,
    )


def main() -> None:
    """Write the generated markdown, or verify it against the committed file."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="fail when the committed markdown differs from generated output",
    )
    arguments = parser.parse_args()
    try:
        generated = render_document()
    except ValueError as error:
        print(f"control-screening: {error}", file=sys.stderr)
        raise SystemExit(1) from error

    if arguments.check:
        committed = OUTPUT.read_text(encoding="utf-8")
        if committed == generated:
            print("control-screening: generated markdown is current")
            return
        report_difference(committed, generated)
        raise SystemExit(1)

    OUTPUT.write_text(generated, encoding="utf-8")
    print(f"wrote {OUTPUT.relative_to(REPO_DIR)}: {len(read_verdicts())} verdicts")


if __name__ == "__main__":
    main()
