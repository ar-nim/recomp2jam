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
