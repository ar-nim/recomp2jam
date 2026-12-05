#!/usr/bin/env python3
"""Fail when the interaction census contradicts the guards or the inventory.

Two rules keep ``docs/interaction-census.md`` honest against its two neighbours:

1. **A settled row names a guard that exists.** Every row whose status cell
   carries a ``VERIFIED`` verdict must cite at least one guard name that a
   ``#[test]`` function in ``crates/`` declares. A row that says "guards above"
   or names a guard that was renamed is red. The rule is textual: it proves the
   name exists, never that the guard covers the row.
2. **No open row for an id the inventory calls LIVE.** A row whose status
   carries an ``OPEN`` verdict but no ``VERIFIED`` verdict, and whose code
   ``docs/parity/interaction-gap-inventory.md`` classes ``LIVE``, is red: the
   inventory already credits a tier-2/3 guard, so the census is lagging its own
   close-time re-read. The reverse direction is not checked here — a
   ``VERIFIED`` census row that the inventory still calls ``SEAM`` or ``NONE`` is
   a separate question, and inventory classes are never changed by this script.

The baseline (``scripts/census-consistency-baseline.txt``) lists the codes that
are still red, one per line. It is a ratchet: new reds fail, and a baseline line
that no longer trips a rule prints ``RESOLVED`` so the next lane can delete it.
Trimming the file is the close-time work; growing it needs a reason in the
commit message.

Limits, stated so nobody over-reads a green run: the guard list is a **source
declaration scan** of ``crates/**/*.rs`` (``#[test]`` + ``fn``), not
``cargo test --list``, so a name inside a ``#[cfg]``-off module still counts and
a macro-generated name is invisible. The census parser reads one row per
``| ord | `NAME` (`0x...`) | kind | pin | status |`` line; tables without a code
cell (input-edge rows) are skipped. Rule 2 keys on the code alone, so two census
rows for one code share a baseline line. A row that carries neither verdict
form (``DONE:``, ``pinned (static + live)``, ``REFUTED``) is judged by neither
rule; that debt is the census method's, not this gate's.

Usage: ``python3 scripts/check-census-consistency.py`` (exit 0 green, 1 red).
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parent
REPO_DIR = SCRIPTS_DIR.parent
CENSUS = REPO_DIR / "docs/interaction-census.md"
INVENTORY = REPO_DIR / "docs/parity/interaction-gap-inventory.md"
CRATES = REPO_DIR / "crates"
BASELINE = SCRIPTS_DIR / "census-consistency-baseline.txt"

CODE = re.compile(r"0x[0-9A-Fa-f]{8}")
TEST_ATTRIBUTE = re.compile(r"#\[\s*(?:tokio::)?test\b")
FUNCTION = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:async\s+)?(?:const\s+)?fn\s+"
    r"([A-Za-z_][A-Za-z0-9_]*)"
)
ATTRIBUTE_LINE = re.compile(r"^\s*#\[")
BACKTICK = re.compile(r"`([^`]+)`")
IDENTIFIER = re.compile(r"[A-Za-z_][A-Za-z0-9_]{9,}")
SETTLED = "VERIFIED"
OPEN_VERDICT = re.compile(r"\bOPEN\b")


@dataclass(frozen=True)
class CensusRow:
    """One census table row: where it sits, which control, what it claims."""

    line: int
    code: str
    status: str

    @property
    def settled(self) -> bool:
        return SETTLED in self.status

    @property
    def open_verdict(self) -> bool:
        """An OPEN claim, with no settled verdict beside it."""
        return not self.settled and OPEN_VERDICT.search(self.status) is not None

    def cited_names(self) -> list[str]:
        """Guard-name candidates the status cell offers, in reading order."""
        quoted = [name for cell in BACKTICK.findall(self.status) for name in IDENTIFIER.findall(cell)]
        loose = [name for name in IDENTIFIER.findall(self.status) if "_" in name]
        return quoted + loose


def normalized_code(code: str) -> str:
    """Uppercase the hex digits only, so ``0x1320000c`` and ``0X1320000C`` agree."""
    return f"0x{code[2:].upper()}"


def split_row(line: str) -> list[str]:
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def read_census_rows(path: Path) -> list[CensusRow]:
    """Every table row that carries a control code, in file order."""
    rows: list[CensusRow] = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line.startswith("|"):
            continue
        cells = split_row(line)
        if len(cells) < 5:
            continue
        match = CODE.search(cells[1])
        if match is None:
            continue
        rows.append(CensusRow(number, normalized_code(match.group(0)), cells[-1]))
    return rows


def read_inventory_live(path: Path) -> set[str]:
    """The codes the inventory classes LIVE (its class column is authoritative)."""
    live: set[str] = set()
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|"):
            continue
        cells = split_row(line)
        if len(cells) < 5 or "LIVE" not in cells[3]:
            continue
        match = CODE.search(cells[0])
        if match is not None:
            live.add(normalized_code(match.group(0)))
    return live


def declared_test_names(crates: Path) -> set[str]:
    """Names of functions announced by a ``#[test]`` attribute in the sources."""
    names: set[str] = set()
    for source in sorted(crates.rglob("*.rs")):
        pending: list[str] = []
        for line in source.read_text(encoding="utf-8", errors="replace").splitlines():
            if ATTRIBUTE_LINE.match(line):
                pending.append(line)
                continue
            function = FUNCTION.match(line)
            if function is not None:
                if any(TEST_ATTRIBUTE.search(attribute) for attribute in pending):
                    names.add(function.group(1))
                pending = []
                continue
            if line.strip():
                pending = []
    return names


def read_baseline(path: Path) -> set[str]:
    if not path.is_file():
        return set()
    return {
        normalized_code(line.strip())
        for line in path.read_text(encoding="utf-8").splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    }


def guardless_settled_rows(rows: list[CensusRow], tests: set[str]) -> list[CensusRow]:
    """Rule 1: a settled row whose status names no declared guard."""
    return [
        row
        for row in rows
        if row.settled and not any(name in tests for name in row.cited_names())
    ]


def open_rows_for_live_ids(rows: list[CensusRow], live: set[str]) -> list[CensusRow]:
    """Rule 2 candidates: rows still saying OPEN for an id the inventory calls LIVE."""
    return [row for row in rows if row.open_verdict and row.code in live]


def report(
    rows: list[CensusRow], tests: set[str], live: set[str], baseline: set[str]
) -> int:
    guardless = guardless_settled_rows(rows, tests)
    lagging = open_rows_for_live_ids(rows, live)
    new_lag = [row for row in lagging if row.code not in baseline]
    settled = sum(1 for row in rows if row.settled)
    print(
        f"census rows: {len(rows)} ({settled} settled); "
        f"declared test names: {len(tests)}; inventory LIVE ids: {len(live)}"
    )

    for row in guardless:
        print(
            f"NO GUARD: line {row.line} {row.code} is settled but names no declared "
            f"test: {row.status[:120]}"
        )
    for row in new_lag:
        print(
            f"LAGGED: line {row.line} {row.code} still says OPEN and the inventory "
            f"calls it LIVE: {row.status[:120]}"
        )
    for code in sorted(baseline - {row.code for row in lagging}):
        print(f"RESOLVED: {code}")

    tolerated = len(lagging) - len(new_lag)
    print(
        f"SETTLED WITHOUT A GUARD: {len(guardless)} | "
        f"OPEN BUT LIVE: {len(new_lag)} new, {tolerated} baselined"
    )
    if guardless or new_lag:
        print(
            "FAIL: cite a guard that exists for every settled census row, and "
            "re-read every census row the inventory calls LIVE"
        )
        return 1
    print("PASS: settled rows cite live guards; no new open row for an inventory LIVE id")
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--census", type=Path, default=CENSUS)
    parser.add_argument("--inventory", type=Path, default=INVENTORY)
    parser.add_argument("--crates", type=Path, default=CRATES)
    parser.add_argument("--baseline", type=Path, default=BASELINE)
    arguments = parser.parse_args(argv)
    return report(
        read_census_rows(arguments.census),
        declared_test_names(arguments.crates),
        read_inventory_live(arguments.inventory),
        read_baseline(arguments.baseline),
    )


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
