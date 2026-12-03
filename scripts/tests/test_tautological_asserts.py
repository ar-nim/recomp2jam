"""Pin the self-comparing-assert check: it must fail on a tautology, pass on a literal."""

from __future__ import annotations

import subprocess
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
CHECK = REPO / "scripts/check-tautological-asserts.sh"


def run_check(root: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["bash", str(root / "scripts/check-tautological-asserts.sh")],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )


class TautologicalAssertTest(unittest.TestCase):
    def fixture(self, body: str) -> tempfile.TemporaryDirectory[str]:
        holder = tempfile.TemporaryDirectory()
        crate = Path(holder.name) / "crates" / "demo" / "src"
        crate.mkdir(parents=True)
        (crate / "lib.rs").write_text(body, encoding="utf-8")
        (Path(holder.name) / "scripts").mkdir()
        scripts = Path(holder.name) / "scripts"
        (scripts / "check-tautological-asserts.sh").write_bytes(CHECK.read_bytes())
        (scripts / "tautological_asserts.py").write_bytes(
            (REPO / "scripts/tautological_asserts.py").read_bytes()
        )
        return holder

    def test_identical_sides_fail(self) -> None:
        holder = self.fixture("fn t() { assert_eq!(phase(9), phase(9)); }\n")
        with holder:
            done = run_check(Path(holder.name))
        self.assertEqual(done.returncode, 1, done.stdout)
        self.assertIn("same token on both sides", done.stdout)

    def test_literal_pin_passes(self) -> None:
        holder = self.fixture("fn t() { assert_eq!(phase(9), 9); }\n")
        with holder:
            done = run_check(Path(holder.name))
        self.assertEqual(done.returncode, 0, done.stdout)
        self.assertIn("no self-comparing guard found", done.stdout)


if __name__ == "__main__":
    unittest.main()
