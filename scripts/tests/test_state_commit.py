"""state-commit.sh refuses when the tree carries changes outside the
named files, and commits when only named files changed (retro S3)."""
import os
import pathlib
import subprocess
import tempfile
import unittest

REPO = pathlib.Path(__file__).resolve().parent.parent.parent
SCRIPT = REPO / "scripts" / "state-commit.sh"


class StateCommitTest(unittest.TestCase):
    def run_script(self, cwd, *args):
        return subprocess.run(
            ["bash", str(SCRIPT), *args],
            cwd=cwd, capture_output=True, text=True,
        )

    def test_refuses_and_names_strays(self):
        with tempfile.TemporaryDirectory(dir="/home/arnim/scratch") as td:
            subprocess.run(["git", "init", "-q"], cwd=td, check=True)
            subprocess.run(["git", "config", "user.email", "t@t"], cwd=td, check=True)
            subprocess.run(["git", "config", "user.name", "t"], cwd=td, check=True)
            for f in ("STATE.md", "stray.rs"):
                pathlib.Path(td, f).write_text("base\n")
            subprocess.run(["git", "add", "-A"], cwd=td, check=True)
            subprocess.run(["git", "commit", "-qm", "base"], cwd=td, check=True)
            pathlib.Path(td, "STATE.md").write_text("changed\n")
            pathlib.Path(td, "stray.rs").write_text("changed\n")
            r = self.run_script(td, "msg")
            self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
            self.assertIn("stray.rs", r.stderr)
            self.assertIn("REFUSING", r.stderr)

    def test_commits_named_files_only(self):
        with tempfile.TemporaryDirectory(dir="/home/arnim/scratch") as td:
            subprocess.run(["git", "init", "-q"], cwd=td, check=True)
            subprocess.run(["git", "config", "user.email", "t@t"], cwd=td, check=True)
            subprocess.run(["git", "config", "user.name", "t"], cwd=td, check=True)
            pathlib.Path(td, "STATE.md").write_text("base\n")
            subprocess.run(["git", "add", "-A"], cwd=td, check=True)
            subprocess.run(["git", "commit", "-qm", "base"], cwd=td, check=True)
            pathlib.Path(td, "STATE.md").write_text("changed\n")
            r = self.run_script(td, "state update")
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            show = subprocess.run(
                ["git", "show", "--stat", "--format=%s", "HEAD"],
                cwd=td, capture_output=True, text=True, check=True,
            )
            self.assertIn("state update", show.stdout)
            self.assertIn("STATE.md", show.stdout)


if __name__ == "__main__":
    unittest.main()
