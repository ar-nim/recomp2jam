#!/usr/bin/env python3
"""Guards for the generated paint-id census tables.

With game data, every committed coverage file must match a fresh run of
the generator. Without data, the data-bearing checks skip cleanly; the
synthetic render checks still run in CI.
"""

from __future__ import annotations

import importlib.util
import os
import subprocess
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
GENERATOR = REPO / "scripts/gen-paint-census-open.py"
COVERAGE = REPO / "docs/parity/coverage"
ARCHIVE = Path("O2Jam/Image/Interface1.opi")


def load_generator():
    """Import the generator module by file path."""
    spec = importlib.util.spec_from_file_location("gen_paint_census_open", GENERATOR)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def install_root() -> Path:
    """Mirror the Rust data-root override in the guard."""
    override = os.environ.get("O2JAM_INSTALL_ROOT")
    if override is not None:
        return Path(override) if override else REPO / ".empty-install-root"
    return Path(os.environ.get("CARGO_MANIFEST_DIR", REPO)) / "install-root"


class GeneratedCensusTests(unittest.TestCase):
    """The committed docs are a build product of the guard's print mode."""

    @classmethod
    def setUpClass(cls) -> None:
        cls.generator = load_generator()

    def setUp(self) -> None:
        if not (install_root() / ARCHIVE).is_file():
            self.skipTest(f"archive absent: {install_root() / ARCHIVE}")

    def test_committed_coverage_files_match_a_fresh_generation(self) -> None:
        """A stale table fails instead of drifting from the stage call."""
        result = subprocess.run(
            [sys.executable, str(GENERATOR), "--check"],
            cwd=REPO,
            capture_output=True,
            text=True,
            timeout=300,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_channel_lists_every_declared_id_as_zero_geometry_open(self) -> None:
        """The bare-BOUND block cannot ink, so all 31 ids stay OPEN."""
        text = (COVERAGE / "channel.md").read_text(encoding="utf-8")
        self.assertIn("| `STATE_CHANNEL` | 31 | 0 | 31 |", text)
        rows = [
            line
            for line in text.splitlines()
            if line.startswith("| `IDC_") and "`STATE_CHANNEL`" in line
        ]
        self.assertEqual(len(rows), 31)
        self.assertTrue(
            all("Z: declared with no geometry" in line for line in rows),
            "every channel OPEN row must name the zero-rect reason",
        )


class LedgerRenderingTests(unittest.TestCase):
    """Pure rendering checks, independent of archives."""

    @classmethod
    def setUpClass(cls) -> None:
        cls.generator = load_generator()

    def test_render_replaces_tables_and_keeps_the_scene_prose(self) -> None:
        """Only the derived tables and the shared guard line move."""
        source = "\n".join(
            [
                "# Sample",
                "",
                "## Paint-id census",
                "",
                "Guard: `paint_declared_ids_are_staged_or_documented_open` in old wording.",
                "",
                "| block | declared | resolved | OPEN |",
                "|---|---|---:|---:|",
                "| `STATE_OLD` | 1 | 1 | 0 |",
                "",
                "Scene prose that must survive regeneration.",
                "",
            ]
        )
        ledger = self.generator.Ledger(
            census=(
                self.generator.TABLE_HEADER,
                self.generator.TABLE_SEPARATOR,
                "| `STATE_SAMPLE` | 1 | 0 | 1 |",
            ),
            open_rows=(
                self.generator.OPEN_HEADER,
                self.generator.OPEN_SEPARATOR,
                "| `IDC_IMAGE_SAMPLE` | `STATE_SAMPLE` | reason Z |",
            ),
        )
        rendered = self.generator.render_document(source, ledger)
        self.assertIn("| `STATE_SAMPLE` | 1 | 0 | 1 |", rendered)
        self.assertNotIn("STATE_OLD", rendered)
        self.assertIn("Scene prose that must survive regeneration.", rendered)
        self.assertIn("`rect.w > 0 && rect.h > 0`", rendered)
        self.assertIn("| `IDC_IMAGE_SAMPLE` | `STATE_SAMPLE` | reason Z |", rendered)

    def test_validate_rejects_a_table_whose_counts_do_not_add_up(self) -> None:
        """A corrupt generator line must not be written into the docs."""
        ledger = self.generator.Ledger(
            census=(
                self.generator.TABLE_HEADER,
                self.generator.TABLE_SEPARATOR,
                "| `STATE_SAMPLE` | 2 | 0 | 1 |",
            ),
            open_rows=(),
        )
        with self.assertRaises(SystemExit):
            self.generator.validate_ledger("sample.md", ledger)


if __name__ == "__main__":
    unittest.main()
