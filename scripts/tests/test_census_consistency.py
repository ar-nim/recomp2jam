#!/usr/bin/env python3
"""Pin check-census-consistency.py to red on each rule it claims (#916, #1230).

The checker guards three contradictions: a settled census row that names a
guard no test declares, a census row still saying OPEN for an id the inventory
classes LIVE, and a status cell that opens with no known verdict form. A guard
that has never been seen red is not a guard, so each rule gets a mutated copy
that must fail, plus the untouched tree, which must pass.
"""

import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
CHECKER = REPO / "scripts" / "check-census-consistency.py"
CENSUS = REPO / "docs/interaction-census.md"
INVENTORY = REPO / "docs/parity/interaction-gap-inventory.md"

# One settled row and one LIVE-but-OPEN row the fixtures rewrite.
SETTLED_GUARD = "room_pager_steps_six_rows_and_clamps_at_the_last_start"
LIVE_OPEN_CODE = "0x1320000C"

# The two forms #1230 retired: `DONE:` said a Tier 3 guard ran, and
# `pinned (static + live)` mixed a static evidence id with a live guard, so
# neither rule 1 nor rule 2 parsed either of them.
RETIRED_FORMS = (
    "DONE: Tier 3 `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot`",
    "pinned (static + live): file `0x5a430`, `ev_fc65c169`; "
    "Guard: `tier3_live_gift_view_ok_press_reads_the_shown_message_from_boot`",
)

# Every form the vocabulary accepts, in the shape a real row writes it.
KNOWN_FORMS = (
    "VERIFIED: `{guard}` (Tier 0)",
    "VERIFIED (exe inert, Tier 0 seam): `{guard}`",
    "OPEN: live click leg; seam `{guard}` (Tier 0)",
    "pinned (static): file `0x5a430`; Guard: `{guard}`",
    "REFUTED (static sweep): never staged, no consumer",
    "PARITY (exe inert): statics pin; residual OPEN",
    "CODE LIVE as the bag pager button",
)


def load_checker():
    """Import the hyphen-named checker so its parsers are testable in place."""
    spec = importlib.util.spec_from_file_location("check_census_consistency", CHECKER)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def run_checker(root: Path) -> subprocess.CompletedProcess:
    return subprocess.run(
        [
            sys.executable,
            str(CHECKER),
            "--census",
            str(root / "census.md"),
            "--inventory",
            str(root / "inventory.md"),
            "--crates",
            str(root / "crates"),
            "--baseline",
            str(root / "baseline.txt"),
        ],
        check=False,
        capture_output=True,
        text=True,
    )


class CensusFixture:
    """A throwaway tree holding one census row, one inventory row, one guard."""

    def __init__(self, census_status: str, inventory_class: str, guard: str):
        self._directory = tempfile.TemporaryDirectory()
        self.root = Path(self._directory.name)
        (self.root / "crates").mkdir()
        (self.root / "crates" / "guards.rs").write_text(
            "#[cfg(test)]\nmod tests {\n"
            f"    #[test]\n    fn {guard}() {{}}\n"
            "}\n",
            encoding="utf-8",
        )
        (self.root / "census.md").write_text(
            "| Ord | Control id (code) | Kind | Exe behavior pin | Status |\n"
            "|---:|---|---|---|---|\n"
            f"| 11 | `IDC_BUTTON_SROOM_LEFT` (`{LIVE_OPEN_CODE}`) | pager | pin | "
            f"{census_status} |\n",
            encoding="utf-8",
        )
        (self.root / "inventory.md").write_text(
            "| id | control | exe arm | class | guard | basis |\n"
            "|---|---|---|---|---|---|\n"
            f"| `{LIVE_OPEN_CODE}` | `IDC_BUTTON_SROOM_LEFT` | arm | "
            f"**{inventory_class}** | guard | VERIFIED · HANDLED |\n",
            encoding="utf-8",
        )
        (self.root / "baseline.txt").write_text("", encoding="utf-8")

    def close(self):
        self._directory.cleanup()


class CensusConsistencyTest(unittest.TestCase):
    def test_the_repository_passes_the_check(self):
        result = subprocess.run(
            [sys.executable, str(CHECKER)], check=False, capture_output=True, text=True
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("PASS", result.stdout)

    def test_settled_row_naming_an_undeclared_guard_fails(self):
        fixture = CensusFixture(
            census_status="VERIFIED: `renamed_or_never_existed_guard_name` (Tier 3)",
            inventory_class="LIVE",
            guard=SETTLED_GUARD,
        )
        try:
            result = run_checker(fixture.root)
        finally:
            fixture.close()
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn("NO GUARD", result.stdout)
        self.assertIn("renamed_or_never_existed_guard_name", result.stdout)

    def test_settled_row_naming_a_declared_guard_passes(self):
        fixture = CensusFixture(
            census_status=f"VERIFIED: `{SETTLED_GUARD}` (Tier 0)",
            inventory_class="LIVE",
            guard=SETTLED_GUARD,
        )
        try:
            result = run_checker(fixture.root)
        finally:
            fixture.close()
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertIn("PASS", result.stdout)

    def test_open_row_for_a_live_id_fails(self):
        fixture = CensusFixture(
            census_status="OPEN: live click leg",
            inventory_class="LIVE",
            guard=SETTLED_GUARD,
        )
        try:
            result = run_checker(fixture.root)
        finally:
            fixture.close()
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn("LAGGED", result.stdout)
        self.assertIn(LIVE_OPEN_CODE, result.stdout)

    def test_open_row_for_a_seam_id_passes(self):
        fixture = CensusFixture(
            census_status="OPEN: live click leg",
            inventory_class="SEAM",
            guard=SETTLED_GUARD,
        )
        try:
            result = run_checker(fixture.root)
        finally:
            fixture.close()
        self.assertEqual(result.returncode, 0, result.stdout)

    def test_a_baselined_open_row_is_tolerated_and_reported_resolved_when_fixed(self):
        fixture = CensusFixture(
            census_status="OPEN: live click leg",
            inventory_class="LIVE",
            guard=SETTLED_GUARD,
        )
        try:
            (fixture.root / "baseline.txt").write_text(
                f"# tolerated debt\n{LIVE_OPEN_CODE}\n", encoding="utf-8"
            )
            tolerated = run_checker(fixture.root)
            (fixture.root / "census.md").write_text(
                "| Ord | Control id (code) | Kind | Exe behavior pin | Status |\n"
                "|---:|---|---|---|---|\n"
                f"| 11 | `IDC_BUTTON_SROOM_LEFT` (`{LIVE_OPEN_CODE}`) | pager | pin | "
                f"VERIFIED: `{SETTLED_GUARD}` (Tier 0) |\n",
                encoding="utf-8",
            )
            fixed = run_checker(fixture.root)
        finally:
            fixture.close()
        self.assertEqual(tolerated.returncode, 0, tolerated.stdout)
        self.assertIn("1 baselined", tolerated.stdout)
        self.assertEqual(fixed.returncode, 0, fixed.stdout)
        self.assertIn(f"RESOLVED: {LIVE_OPEN_CODE}", fixed.stdout)

    def test_a_status_cell_with_an_unknown_verdict_form_fails(self):
        for retired in RETIRED_FORMS:
            with self.subTest(retired=retired.split(":")[0]):
                fixture = CensusFixture(
                    census_status=retired,
                    inventory_class="SEAM",
                    guard=SETTLED_GUARD,
                )
                try:
                    result = run_checker(fixture.root)
                finally:
                    fixture.close()
                self.assertEqual(result.returncode, 1, result.stdout)
                self.assertIn("BAD FORM", result.stdout)
                self.assertIn(LIVE_OPEN_CODE, result.stdout)
                self.assertIn("known verdict form", result.stdout)

    def test_every_known_verdict_form_passes_rule_three(self):
        for form in KNOWN_FORMS:
            with self.subTest(form=form.split(":")[0]):
                fixture = CensusFixture(
                    census_status=form.format(guard=SETTLED_GUARD),
                    inventory_class="SEAM",
                    guard=SETTLED_GUARD,
                )
                try:
                    result = run_checker(fixture.root)
                finally:
                    fixture.close()
                self.assertEqual(result.returncode, 0, result.stdout)
                self.assertIn("UNKNOWN VERDICT FORM: 0", result.stdout)

    def test_the_shipped_census_opens_every_status_cell_with_a_known_form(self):
        module = load_checker()
        rows = module.read_census_rows(CENSUS)
        unknown = module.rows_with_unknown_verdict(rows)
        self.assertEqual(
            [f"line {row.line} {row.code}: {row.status[:60]}" for row in unknown],
            [],
            "every census status cell opens with a known verdict form",
        )
        # The two retired forms are gone, not merely tolerated (#1230).
        retired = [
            row.line
            for row in rows
            if row.status.lstrip("`").startswith(("DONE:", "pinned (static + live)"))
        ]
        self.assertEqual(retired, [], "no census row uses a retired verdict form")

    def test_the_parsers_agree_with_the_shipped_documents(self):
        module = load_checker()
        rows = module.read_census_rows(CENSUS)
        live = module.read_inventory_live(INVENTORY)
        self.assertGreater(len(rows), 1000, "the census table walks its rows")
        # Wave 86 moved the music-shop EXIT row to LIVE (+1) and withdrew
        # the two item-shop scroll faces no guard presses (-2): 202 -> 201.
        # Wave 87 pressed the music-shop NEW plate from boot (+1) and
        # mounted the Waiting change-title press (+1); wave 88 guards the
        # two item-shop scroll faces 0x1420004A/0x1420004B (+2): 201 -> 205.
        # Wave 90 settled the music-select random ALL latch 0x2720004E and
        # its tier-3 from-boot leg (+1): 205 -> 206.
        self.assertEqual(len(live), 206, "the inventory LIVE column reads 206 ids")
        settled = [row for row in rows if row.settled]
        self.assertTrue(
            all(row.cited_names() for row in settled),
            "every settled row offers at least one guard-name candidate",
        )


if __name__ == "__main__":
    unittest.main()
