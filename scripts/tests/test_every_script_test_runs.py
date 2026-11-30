"""Meta-guard: every script test file must actually run (gate step, #1197).

The quick arm runs the two styles that live in this directory: unittest
TestCase modules found by discovery, and plain-function modules with a
__main__ runner invoked per file. On 2026-11-30 the step ran discovery
only, so three files — two written the same night — were silently
skipped while the step stayed green.

This guard fails when a file in this directory would not be executed by
either route: it carries no TestCase and its __main__ runner is missing.
"""
from __future__ import annotations

import unittest
from pathlib import Path

TESTS_DIR = Path(__file__).resolve().parent


def test_files() -> list[Path]:
    return sorted(p for p in TESTS_DIR.glob("test_*.py") if p.name != Path(__file__).name)


class EveryScriptTestRuns(unittest.TestCase):
    def test_each_file_is_executed_by_discovery_or_its_runner(self) -> None:
        for path in test_files():
            source = path.read_text(encoding="utf-8")
            collected = "unittest.TestCase" in source
            runnable = "__main__" in source
            self.assertTrue(
                collected or runnable,
                f"{path.name}: neither a TestCase (discovery would skip it) "
                "nor a __main__ runner (the per-file sweep would run nothing)",
            )

    def test_discovery_finds_the_testcase_modules(self) -> None:
        suite = unittest.defaultTestLoader.discover(str(TESTS_DIR), pattern="test_*.py")
        self.assertGreater(suite.countTestCases(), 200)


if __name__ == "__main__":
    unittest.main()
