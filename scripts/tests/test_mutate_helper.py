"""Contract tests for scripts/mutate.sh and scripts/t.sh.

Each test uses a tracked, synthetic crate in a temporary git repository, so
`git checkout -- <file>` and cargo freshness are exercised for real without
touching the lane's production tree.

The five mutate outcomes are: red, duplicate --from, missing test, green
guard, and a pre-existing dirty tree. `t.sh` gets its own zero-test guard.
"""
from __future__ import annotations

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
SCRIPTS = REPO_ROOT / "scripts"
FIXTURE = SCRIPTS / "tests" / "fixtures" / "mutate-helper" / "constant-crate"
SOURCE_REL = "src/lib.rs"
ORIGINAL_CONSTANT = "pub const LANE_FIXTURE_VALUE: u32 = 7;"
MUTANT_CONSTANT = "pub const LANE_FIXTURE_VALUE: u32 = 11;"

# Owner identity, used only for the disposable fixture commit. No repo config
# is changed and no lane commit is made here.
FIXTURE_COMMIT_IDENTITY = {
    "GIT_AUTHOR_NAME": "Arif Rahman Ibrahim",
    "GIT_AUTHOR_EMAIL": "1311330+ar-nim@users.noreply.github.com",
    "GIT_COMMITTER_NAME": "Arif Rahman Ibrahim",
    "GIT_COMMITTER_EMAIL": "1311330+ar-nim@users.noreply.github.com",
}


class MutationHelperTests(unittest.TestCase):
    """Drive both scripts through their public command-line contract."""

    def setUp(self) -> None:
        temp_dir = tempfile.TemporaryDirectory(prefix="mutate-helper-")
        self.addCleanup(temp_dir.cleanup)
        self.repo = Path(temp_dir.name) / "fixture"
        shutil.copytree(FIXTURE, self.repo)
        source_template = self.repo / "src" / "lib.rs.in"
        (self.repo / SOURCE_REL).write_text(source_template.read_text())
        source_template.unlink()
        self.git("init", "-q")
        self.git("add", ".")
        commit_env = os.environ.copy()
        commit_env.update(FIXTURE_COMMIT_IDENTITY)
        subprocess.run(
            ["git", "commit", "-qm", "fixture"],
            cwd=self.repo,
            env=commit_env,
            check=True,
            capture_output=True,
            text=True,
        )

    def git(self, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            ["git", *args],
            cwd=self.repo,
            check=True,
            capture_output=True,
            text=True,
        )

    def run_script(self, name: str, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [str(SCRIPTS / name), *args],
            cwd=self.repo,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )

    def mutate(
        self,
        test: str,
        *,
        source_text: str = ORIGINAL_CONSTANT,
        mutant_text: str = MUTANT_CONSTANT,
    ) -> subprocess.CompletedProcess[str]:
        return self.run_script(
            "mutate.sh",
            "--file",
            SOURCE_REL,
            "--from",
            source_text,
            "--to",
            mutant_text,
            "--test",
            test,
        )

    def assert_clean_tree_with_original_source(self) -> None:
        self.assertEqual(self.git("status", "--porcelain").stdout, "")
        self.assertIn(ORIGINAL_CONSTANT, (self.repo / SOURCE_REL).read_text())

    def assert_restore_and_rebuild_printed(self, output: str) -> None:
        self.assertIn(f"RESTORE: git checkout -- {SOURCE_REL}", output)
        self.assertIn(f"TOUCH: touch {SOURCE_REL}", output)
        self.assertIn("REBUILD: cargo test --no-run", output)

    def test_mutating_a_constant_goes_red_and_restores_the_tree(self) -> None:
        result = self.mutate("tests::guard_detects_pinned_value")

        self.assertEqual(result.returncode, 101, result.stdout)
        self.assertIn("MUTATION RED", result.stdout)
        self.assertIn(
            f"COMMAND: {SCRIPTS / 't.sh'} tests::guard_detects_pinned_value",
            result.stdout,
        )
        self.assertIn(
            "COMMAND: cargo test --workspace --all-targets -- --exact "
            "tests::guard_detects_pinned_value --nocapture",
            result.stdout,
        )
        self.assert_restore_and_rebuild_printed(result.stdout)
        self.assert_clean_tree_with_original_source()

        after_restore = self.run_script("t.sh", "tests::guard_detects_pinned_value")
        self.assertEqual(after_restore.returncode, 0, after_restore.stdout)

    def test_refuses_when_from_text_occurs_more_than_once(self) -> None:
        result = self.mutate(
            "tests::guard_detects_pinned_value",
            source_text="lane_fixture_value()",
            mutant_text="changed_value()",
        )

        self.assertEqual(result.returncode, 2, result.stdout)
        self.assertIn("REFUSAL:", result.stdout)
        self.assertIn("exactly one occurrence", result.stdout)
        self.assert_clean_tree_with_original_source()

    def test_refuses_a_test_name_that_runs_zero_tests(self) -> None:
        result = self.mutate("tests::guard_that_does_not_exist")

        self.assertEqual(result.returncode, 3, result.stdout)
        self.assertIn("REFUSAL: no test ran", result.stdout)
        self.assertIn("MUTATION NOT RED", result.stdout)
        self.assert_restore_and_rebuild_printed(result.stdout)
        self.assert_clean_tree_with_original_source()

    def test_reports_not_red_when_the_named_guard_stays_green(self) -> None:
        result = self.mutate("tests::guard_ignores_pinned_value")

        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn("MUTATION NOT RED", result.stdout)
        self.assertIn("guard stayed GREEN", result.stdout)
        self.assert_restore_and_rebuild_printed(result.stdout)
        self.assert_clean_tree_with_original_source()

    def test_refuses_a_tree_that_is_already_dirty(self) -> None:
        (self.repo / "README.md").write_text("uncommitted lane note\n")

        result = self.mutate("tests::guard_detects_pinned_value")

        self.assertEqual(result.returncode, 2, result.stdout)
        self.assertIn("REFUSAL: tree is dirty", result.stdout)
        self.assertIn(ORIGINAL_CONSTANT, (self.repo / SOURCE_REL).read_text())
        self.assertEqual(
            (self.repo / "README.md").read_text(), "uncommitted lane note\n"
        )

    def test_t_runs_exactly_one_named_test(self) -> None:
        result = self.run_script("t.sh", "tests::guard_detects_pinned_value")

        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertIn("test result: ok. 1 passed; 0 failed", result.stdout)
        self.assertIn(
            "COMMAND: cargo test --workspace --all-targets -- --exact "
            "tests::guard_detects_pinned_value --nocapture",
            result.stdout,
        )

    def test_t_refuses_a_zero_test_run(self) -> None:
        result = self.run_script("t.sh", "tests::guard_that_does_not_exist")

        self.assertEqual(result.returncode, 3, result.stdout)
        self.assertIn("REFUSAL: no test ran", result.stdout)
        self.assertIn("0 passed", result.stdout)

    def test_t_fails_when_the_named_test_fails(self) -> None:
        source = self.repo / SOURCE_REL
        source.write_text(source.read_text().replace(ORIGINAL_CONSTANT, MUTANT_CONSTANT))

        result = self.run_script("t.sh", "tests::guard_detects_pinned_value")

        self.assertEqual(result.returncode, 101, result.stdout)
        self.assertIn("test result: FAILED. 0 passed; 1 failed", result.stdout)


if __name__ == "__main__":
    unittest.main()
