"""One check script for CI and the merge gate (issue #741).

Fake cargo proves which arms run and that --hidden is no longer a no-op.
The CI test pins that the workflow is a thin caller: no duplicated cargo
command list.
"""
from __future__ import annotations

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

from gate_fixtures import copy_census_fixture, copy_generated_screening_fixture

SCRIPTS_DIR = Path(__file__).resolve().parents[1]
REPO_DIR = SCRIPTS_DIR.parent
GATE_SCRIPT = SCRIPTS_DIR / "gate-check.sh"
CI_WORKFLOW = REPO_DIR / ".github" / "workflows" / "ci.yml"
PRESENT_CANARY_OK = (
    "test live_art::live_art_tests::"
    "live_matches_declaration_on_walked_screens_when_archives_present ... ok"
)


def write_fixture_script_test(repo: Path, marker: Path) -> None:
    """Give a stub repo one script test that records when the gate runs it."""
    tests_dir = repo / "scripts" / "tests"
    tests_dir.mkdir(parents=True)
    (tests_dir / "test_gate_script_step.py").write_text(
        "import unittest\n"
        "from pathlib import Path\n\n"
        "class GateScriptStepTest(unittest.TestCase):\n"
        "    def test_gate_runs_this_script_test(self):\n"
        f"        Path({str(marker)!r}).write_text('ran', encoding='utf-8')\n",
        encoding="utf-8",
    )


class GateCiArmTest(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name)
        (self.repo / "scripts" / "lib").mkdir(parents=True)
        (self.repo / "fixtures").mkdir()
        shutil.copy(GATE_SCRIPT, self.repo / "scripts" / "gate-check.sh")
        copy_generated_screening_fixture(self.repo)
        copy_census_fixture(self.repo)
        shutil.copy(
            SCRIPTS_DIR / "check-guard-evidence.sh",
            self.repo / "scripts" / "check-guard-evidence.sh",
        )
        shutil.copy(
            SCRIPTS_DIR / "check-shell-patterns.sh",
            self.repo / "scripts" / "check-shell-patterns.sh",
        )
        shutil.copy(
            SCRIPTS_DIR / "reachability-audit.py",
            self.repo / "scripts" / "reachability-audit.py",
        )
        # An empty baseline keeps the fixture's audit output small; the
        # ratchet itself has dedicated fixture tests.
        (self.repo / "scripts" / "reachability-baseline.txt").write_text(
            "# empty fixture baseline\n", encoding="utf-8"
        )
        shutil.copy(
            SCRIPTS_DIR / "check-tautological-asserts.sh",
            self.repo / "scripts" / "check-tautological-asserts.sh",
        )
        shutil.copy(
            SCRIPTS_DIR / "tautological_asserts.py",
            self.repo / "scripts" / "tautological_asserts.py",
        )
        # the pin-audit ratchet runs in both arms, so the fixture needs it
        shutil.copy(
            SCRIPTS_DIR / "pin-audit.sh", self.repo / "scripts" / "pin-audit.sh"
        )
        shutil.copy(
            SCRIPTS_DIR / "pin-audit-baseline.txt",
            self.repo / "scripts" / "pin-audit-baseline.txt",
        )
        shutil.copy(
            SCRIPTS_DIR / "check-parity-ledger.sh",
            self.repo / "scripts" / "check-parity-ledger.sh",
        )
        shutil.copy(
            SCRIPTS_DIR / "parity-ledger-baseline.txt",
            self.repo / "scripts" / "parity-ledger-baseline.txt",
        )
        for lib in (SCRIPTS_DIR / "lib").glob("*.sh"):
            shutil.copy(lib, self.repo / "scripts" / "lib" / lib.name)
        guards = self.repo / "crates" / "fixture" / "guards.rs"
        guards.parent.mkdir(parents=True)
        guards.write_text("#[test]\nfn computes_expected_score() {}\n", encoding="utf-8")
        self.script_test_marker = self.repo / "script-test-ran.log"
        write_fixture_script_test(self.repo, self.script_test_marker)
        (self.repo / "fixtures" / "full-pack-sample.sha256").write_text("", encoding="utf-8")

        self.bin = self.repo / "bin"
        self.bin.mkdir()
        (self.bin / "cargo").write_text(
            "#!/usr/bin/env bash\n"
            "printf '%s\\n' \"$*\" >> \"$FAKE_CARGO_LOG\"\n"
            f"printf '%s\\n' \"{PRESENT_CANARY_OK}\"\n",
            encoding="utf-8",
        )
        (self.bin / "cargo").chmod(0o755)
        self.log = self.repo / "cargo.log"
        subprocess.run(['git', 'init', '-q'], cwd=self.repo, check=True)
        subprocess.run(['git', 'config', 'user.email', 't@t.com'], cwd=self.repo, check=True)
        subprocess.run(['git', 'config', 'user.name', 't'], cwd=self.repo, check=True)
        subprocess.run(['git', 'add', '-A'], cwd=self.repo, check=True)
        env = dict(os.environ)
        env['GIT_AUTHOR_NAME']='t'; env['GIT_AUTHOR_EMAIL']='t@t.com'
        env['GIT_COMMITTER_NAME']='t'; env['GIT_COMMITTER_EMAIL']='t@t.com'
        subprocess.run(['git', 'commit', '-q', '-m', 'fixture'], cwd=self.repo, check=True, env=env)
        self.env = dict(os.environ)
        self.env.update(PATH=f"{self.bin}:{self.env['PATH']}", FAKE_CARGO_LOG=str(self.log))

    def run_gate(self, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            ["bash", str(self.repo / "scripts" / "gate-check.sh"), "--no-push", *args],
            capture_output=True,
            text=True,
            env=self.env,
            cwd=self.repo,
            timeout=60,
        )

    def calls(self) -> str:
        return self.log.read_text(encoding="utf-8")

    def test_dirty_repo_fails_the_cleanliness_step(self) -> None:
        (self.repo / "crates" / "fixture" / "guards.rs").write_text(
            "dirty\n", encoding="utf-8"
        )
        result = self.run_gate("--arm", "quick")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("repo root is not clean at gate start", result.stdout + result.stderr)

    def test_quick_arm_runs_fmt_clippy_suite_and_build(self) -> None:
        result = self.run_gate("--arm", "quick")
        self.assertEqual(result.returncode, 0, result.stderr)
        calls = self.calls()
        self.assertIn("fmt --check", calls)
        self.assertIn("clippy --workspace --all-targets", calls)
        self.assertIn("test --workspace", calls)
        self.assertIn("build --workspace", calls)
        self.assertIn("guard evidence audit", result.stdout)
        self.assertIn("script tests (scripts/tests/test_*.py)", result.stdout)
        self.assertIn("reachability audit (new orphans only)", result.stdout)
        self.assertIn("NEW ORPHANS: 0", result.stdout)
        self.assertIn("generated control screening agrees with its TSV", result.stdout)
        self.assertEqual(self.script_test_marker.read_text(encoding="utf-8"), "ran")
        self.assertNotIn("push", result.stdout)

    def test_hidden_arm_runs_the_data_probe_and_the_hidden_suite(self) -> None:
        probe_log = self.repo / "probe.log"
        with (self.repo / "scripts" / "lib" / "data-root.sh").open("a", encoding="utf-8") as handle:
            handle.write(
                "\nassert_hidden_data_unreachable() { "
                f'echo probe >> "{probe_log}"; return 0; }}\n'
            )
        result = self.run_gate("--arm", "hidden")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(probe_log.is_file())
        self.assertIn("test --workspace", self.calls())

    def test_hidden_flag_is_not_a_no_op(self) -> None:
        probe_log = self.repo / "probe.log"
        with (self.repo / "scripts" / "lib" / "data-root.sh").open("a", encoding="utf-8") as handle:
            handle.write(
                "\nassert_hidden_data_unreachable() { "
                f'echo probe >> "{probe_log}"; return 1; }}\n'
            )
        result = self.run_gate("--hidden")
        self.assertEqual(result.returncode, 1)
        self.assertTrue(probe_log.is_file())

    def test_full_arm_runs_both_suites_and_the_build(self) -> None:
        result = self.run_gate("--arm", "full")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.calls().count("test --workspace"), 2)
        self.assertIn("build --workspace", self.calls())
        self.assertIn("guard evidence audit", result.stdout)
        self.assertIn("generated control screening agrees with its TSV", result.stdout)

    def test_ci_is_a_thin_caller_of_the_two_arms(self) -> None:
        workflow = CI_WORKFLOW.read_text(encoding="utf-8")
        self.assertIn("scripts/gate-check.sh --arm quick", workflow)
        self.assertIn("scripts/gate-check.sh --arm hidden", workflow)
        self.assertNotIn("run: cargo ", workflow)


if __name__ == "__main__":
    unittest.main()
