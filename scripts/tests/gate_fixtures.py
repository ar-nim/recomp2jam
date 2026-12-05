"""Shared static fixture files for the fake repos used by gate tests."""

import shutil
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parent
REPO_DIR = SCRIPTS_DIR.parents[1]

GENERATED_SCREENING_FILES = (
    "scripts/gen-control-screening.py",
    "docs/pins/control-screening.tsv",
    "docs/pins/control-census.md",
    "docs/pins/control-screening.md",
)


def copy_generated_screening_fixture(repo: Path) -> None:
    """Give a stub repo the files the generated-screening gate step reads."""
    for relative in GENERATED_SCREENING_FILES:
        destination = repo / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(REPO_DIR / relative, destination)

CENSUS_ROW = (
    "| 11 | `IDC_BUTTON_SROOM_LEFT` (`0x1320000C`) | pager | fixture pin | "
    "VERIFIED: `computes_expected_score` (Tier 0) |"
)


def copy_census_fixture(repo: Path) -> None:
    """Give a stub repo the files the census-consistency gate step reads.

    The fixture declares one guard in ``crates/fixture/guards.rs`` and one
    census row that cites it, so the step runs green on a consistent tree
    instead of skipping for want of a document.
    """
    shutil.copy(
        SCRIPTS_DIR.parent / "check-census-consistency.py",
        repo / "scripts" / "check-census-consistency.py",
    )
    census = repo / "docs/interaction-census.md"
    census.parent.mkdir(parents=True, exist_ok=True)
    census.write_text(
        "# Interaction census (fixture)\n\n"
        "| Ord | Control id (code) | Kind | Exe behavior pin | Status |\n"
        "|---:|---|---|---|---|\n" + CENSUS_ROW + "\n",
        encoding="utf-8",
    )
    inventory = repo / "docs" / "parity" / "interaction-gap-inventory.md"
    inventory.parent.mkdir(parents=True, exist_ok=True)
    inventory.write_text(
        "# Interaction gap inventory (fixture)\n\n"
        "| id | control | exe arm | class | guard | basis |\n"
        "|---|---|---|---|---|---|\n"
        "| `0x1320000C` | `IDC_BUTTON_SROOM_LEFT` | fixture arm | **LIVE** | "
        "T0 `computes_expected_score` | VERIFIED · HANDLED |\n",
        encoding="utf-8",
    )
    (repo / "scripts" / "census-consistency-baseline.txt").write_text(
        "# fixture baseline: empty, the one row is settled\n", encoding="utf-8"
    )
