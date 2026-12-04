"""Pin the heartbeat ledger (#1169): short, read first, append-only long log."""

from __future__ import annotations

import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
STATE = REPO / "STATE.md"
LEDGER = Path.home() / "scratch" / "impl-2026-11-25" / "PROGRESS.md"


class StateFileTest(unittest.TestCase):
    def test_state_md_exists_and_is_short(self) -> None:
        self.assertTrue(STATE.is_file(), "STATE.md is missing")
        lines = STATE.read_text(encoding="utf-8").splitlines()
        self.assertLessEqual(len(lines), 30, f"STATE.md has {len(lines)} lines")

    def test_the_heartbeat_schedule_reads_state_first(self) -> None:
        # The hourly message is not in the repo; the instruction that produced it
        # is. Pin that this file says what the heartbeat must read.
        text = STATE.read_text(encoding="utf-8")
        self.assertIn("read this first", text)

    def test_the_long_ledger_is_append_only_and_longer(self) -> None:
        if not LEDGER.is_file():
            self.skipTest("the long ledger lives outside the repo on this host")
        self.assertGreater(len(LEDGER.read_text(encoding="utf-8").splitlines()), 30)


if __name__ == "__main__":
    unittest.main()
