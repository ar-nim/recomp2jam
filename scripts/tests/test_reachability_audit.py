"""Reachability audit against synthetic Rust workspace fixtures (#1213).

A seam caller inside #[cfg(test)] must not count as production reachability.
A newly added orphan must fail the ratchet; a real caller must clear it.
"""
from __future__ import annotations

import subprocess
import unittest
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parents[1]
AUDIT = SCRIPTS_DIR / "reachability-audit.py"
FIXTURES = Path(__file__).resolve().parent / "fixtures" / "reachability"
BASELINE = FIXTURES / "baseline.txt"


class ReachabilityAuditTest(unittest.TestCase):
    def run_audit(self, root_name: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            ["python3", str(AUDIT), "--root", str(FIXTURES / root_name), "--baseline", str(BASELINE)],
            capture_output=True,
            text=True,
            timeout=30,
        )

    def test_seam_caller_does_not_hide_an_orphan(self) -> None:
        result = self.run_audit("baseline-root")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("o2jam_shell::orphan::orphaned_sheet_arm", result.stdout)
        self.assertIn("TOTAL ORPHANS: 2", result.stdout)
        self.assertIn("NEW ORPHANS: 0", result.stdout)

    def test_new_orphan_fails_the_ratchet(self) -> None:
        result = self.run_audit("new-orphan-root")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("o2jam_shell::orphan::brand_new_orphan", result.stdout)
        self.assertIn("NEW ORPHANS: 1", result.stdout)

    def test_real_caller_clears_the_orphan(self) -> None:
        result = self.run_audit("resolved-root")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("RESOLVED: o2jam_shell::orphan::orphaned_sheet_arm", result.stdout)
        self.assertIn("TOTAL ORPHANS: 0", result.stdout)

    def test_feature_name_containing_test_is_not_a_test_cfg(self) -> None:
        result = self.run_audit("baseline-root")
        self.assertIn("o2jam_shell::used::feature_gated_helper", result.stdout)

    def test_trait_impl_reexport_and_const_accessor_are_excluded(self) -> None:
        result = self.run_audit("baseline-root")
        self.assertNotIn("::current", result.stdout)
        self.assertNotIn("::handle", result.stdout)
        self.assertNotIn("::reexported_api", result.stdout)


if __name__ == "__main__":
    unittest.main()
