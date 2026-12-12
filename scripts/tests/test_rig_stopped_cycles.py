"""Seam guards for the stopped-state cycle controller (783596 legs).

Synthetic winedbg x-read logs (the observed line shape
`0xADDR module+0xOFF:  w0 w1 w2 w3`, x/8x continuing on the +0x10
line) feed the same parsers and tutorial verdict the live controller
uses; no Wine process is attached here. The live attach half is
proven by the packs that carry it, never by this seam alone.
"""
from __future__ import annotations

import importlib.util
import tempfile
import unittest
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parents[1]


def load_cycles():
    spec = importlib.util.spec_from_file_location(
        "rig_stopped_cycles", SCRIPTS_DIR / "rig-stopped-cycles.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def x_line(addr: int, words: list[int], module: bool = True) -> str:
    tag = " otwo+0x37ee50:" if module else ":"
    body = "  ".join(f"{w:08x}" for w in words)
    return f"0x{addr:016x}{tag}  {body}\n"


class FakeSession:
    """Duck-typed AttachSession: read() serves preset words by addr."""

    def __init__(self, table: dict[int, list[int]]) -> None:
        self.table = table
        self.summary: list[str] = []

    def read(self, addr: int, count_words: int = 4) -> list[int] | None:
        return self.table.get(addr)


def tutorial_table(sel: int, page: int) -> dict[int, list[int]]:
    P, S, bank, player = 0x1000, 0x2000, 0x3000, 0x4000
    return {
        0x762B44: [P, 0, 0, 0x685C3A5A],
        P + 0xF6C: [S, 0, 0, 0],
        S + 0x518: [bank, player, 0, 0],
        S + 0x230: [0, 0, 0xFFFFFFFF, 0],
        bank + 0x134: [sel, 0x11111111, 0, 0],
        player + 0x148: [12, 0, 0, 0],
        player + 0x160: [0x22222222, page, 0, 0],
    }


class StoppedCyclesGuard(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.cycles = load_cycles()

    def test_word_at_address_is_the_first_token(self) -> None:
        # Attempt-1 parse bug: the last word of the x/4x line was taken
        # as the word AT the address; the chain must read word zero.
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "cycle.log"
            log.write_text(x_line(0x762B44, [0x18FADE0, 0, 0, 0x685C3A5A]))
            self.assertEqual([0x18FADE0, 0, 0, 0x685C3A5A],
                             self.cycles.line_words(log, 0x762B44))

    def test_wide_cluster_crosses_the_second_x8_line(self) -> None:
        # x/8x 0x77ee50 prints line ..50 (words 50..5c) then ..60
        # (60..6c); the BP word 0x77ee6c is word 7 on the second line.
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "cycle.log"
            log.write_text(
                x_line(0x77EE50, [10, 11, 12, 13])
                + x_line(0x77EE60, [14, 15, 16, 4]))
            words = self.cycles.words_at(log, 0x77EE50, 8)
            self.assertEqual([10, 11, 12, 13, 14, 15, 16, 4], words)

    def test_default_marker_per_mode(self) -> None:
        # tutorial-scan must wait for the tutorial capture, not the
        # BP wire-mash cue (bank2 boot: controller waited 600 s for a
        # cue a tutorial drive never emits).
        self.assertEqual("screen=tutorial",
                         self.cycles.default_marker("tutorial"))
        self.assertEqual("screen=tutorial",
                         self.cycles.default_marker("tutorial-scan"))
        self.assertEqual("wire mash first 4014",
                         self.cycles.default_marker("bp"))

    def test_tutorial_verdict_matches_the_slot_rule(self) -> None:
        session = FakeSession(tutorial_table(sel=1, page=2))
        self.assertTrue(self.cycles.tutorial_cycle(session))
        self.assertTrue(any("VERDICT CONSISTENT" in line
                            for line in session.summary))
        session = FakeSession(tutorial_table(sel=0, page=2))
        self.assertFalse(self.cycles.tutorial_cycle(session))
        self.assertTrue(any("VERDICT INCONSISTENT" in line
                            for line in session.summary))

    def test_bp_verdict_counts_only_the_bp_words(self) -> None:
        # 0x77ee50 tracks life during Playing (640 -> 310 across the
        # leg3 cycles) while both BP words stay 0: that is BP-ZERO,
        # not a transition. A nonzero 0x77ee6c is the witness.
        zero_bp = FakeSession({
            0x77EE50: [640, 0, 0, 0, 0, 0, 0, 0],
            0x77EE6C: [0, 0, 0, 0],
            0x791C7C: [0, 0, 0, 0],
        })
        self.assertTrue(self.cycles.bp_cycle(zero_bp))
        self.assertTrue(any("VERDICT BP-ZERO" in line
                            and "0x77ee50" in line
                            for line in zero_bp.summary))
        struck = FakeSession({
            0x77EE50: [640, 0, 0, 0, 0, 0, 0, 3],
            0x77EE6C: [3, 0, 0, 0],
            0x791C7C: [0, 0, 0, 0],
        })
        self.assertTrue(self.cycles.bp_cycle(struck))
        self.assertTrue(any("VERDICT BP-NONZERO" in line
                            for line in struck.summary))

    def test_tutorial_scan_finds_the_consistent_candidate(self) -> None:
        # [P+0xf6c] reads bank/player (0,0) while the tutorial state
        # lives in another slot: the scan probes pointer-shaped dump
        # words and names the base whose bank+0x134 == page - 1.
        P, S, T = 0x11000, 0x12000, 0x19000
        bank, player = 0x1A000, 0x1B000
        table = {
            0x762B44: [P, 0, 0, 0],
            P + 0xF6C: [S, 0, 0, 0],
            S + 0x518: [0, 0, 6, 0],
            S + 0x500: [0] * 24,
            T + 0x518: [bank, player, 0, 0],
            bank + 0x134: [2, 0, 0, 0],
            player + 0x160: [0, 3, 0, 0],
        }
        slots = [0] * 24
        slots[7] = T
        table[P + 0xF50] = slots
        session = FakeSession(table)
        self.assertTrue(self.cycles.tutorial_scan_cycle(session))
        self.assertTrue(any("CANDIDATE-CONSISTENT" in line
                            and "0x19000" in line
                            for line in session.summary))

    def test_tutorial_zero_bank_is_inconsistent_not_a_crash(self) -> None:
        table = tutorial_table(sel=1, page=2)
        table[0x2000 + 0x518] = [0, 0, 0, 0]
        session = FakeSession(table)
        self.assertFalse(self.cycles.tutorial_cycle(session))
        self.assertTrue(any("bank/player zero" in line
                            for line in session.summary))


if __name__ == "__main__":
    unittest.main()
