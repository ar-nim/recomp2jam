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

    def clock_table(self, play: int, start: int, lead: int,
                    sink: int = 0x56E170) -> dict[int, list[int]]:
        P, S, O = 0x11000, 0x12000, 0x13000
        G = O + 0x134
        cluster = [0] * 12
        cluster[1] = O            # G+0x824 back-pointer
        cluster[2] = play         # G+0x828 play state
        cluster[5] = start        # G+0x834 song-start word
        cluster[8] = lead         # G+0x840 lead-in flag
        return {
            0x762B44: [P, 0, 0, 0],
            P + 0xF6C: [S, 0, 0, 0],
            S + 0x620: [O, 0, 0, 0],
            S + 0x6D8: [0, 0, 0, 0],
            G + 0x820: cluster,
            G + 0xA14: [sink, 0, 0, 0],
        }

    def test_clock_starter_phase_reads_the_latched_word_chain(self) -> None:
        # First-4014 stop before the re-latch: play=2, lead=1, the
        # +0x834 word is the starter stamp; the back-pointer and
        # sink validators pin G = [S+0x620]+0x134.
        session = FakeSession(self.clock_table(play=2, start=123456,
                                               lead=1))
        self.assertTrue(self.cycles.clock_cycle(session, "first4014"))
        self.assertTrue(any("VERDICT CLOCK-STARTER" in line
                            and "chain=MATCH" in line
                            and "start834=123456" in line
                            for line in session.summary))

    def test_clock_waiting_prestart_and_latched_phases(self) -> None:
        # Waiting stop: nothing installed yet (play 0, word 0) is a
        # recorded PRESTART baseline, not a crash; a post-latch stop
        # (play 2, lead 0) reads the latched value directly.
        session = FakeSession(self.clock_table(play=0, start=0, lead=0,
                                               sink=0))
        self.assertTrue(self.cycles.clock_cycle(session, "waiting"))
        self.assertTrue(any("VERDICT CLOCK-PRESTART" in line
                            and "start834=0" in line
                            for line in session.summary))
        session = FakeSession(self.clock_table(play=2, start=125456,
                                               lead=0))
        self.assertTrue(self.cycles.clock_cycle(session, "first4014"))
        self.assertTrue(any("VERDICT CLOCK-LATCHED" in line
                            and "start834=125456" in line
                            for line in session.summary))
        self.assertEqual("screen=waiting",
                         self.cycles.default_marker("clock"))
        self.assertEqual("wire mash first 4014",
                         self.cycles.CLOCK_SECOND_MARKER)

    def queue_table(self, remaining: int, sent: int, count: int,
                    sess: int = 0x12000, vtable: int = 0x64CF8C,
                    sock_ok: bool = True) -> dict[int, list[int]]:
        # Virtual-send statics: manager = session+8 (vtable
        # 0x64cf8c), socket object at manager+0xc bound to
        # session+0x4110, remaining/sent at manager+0x8c/+0x90.
        # The queue is embedded at manager+0x1c (address
        # arithmetic in the flush, no load), so the count is at
        # manager+0x2c. Word 0 of the queue is planted with a
        # pointer-shaped decoy whose +0x10 word is 999: reading
        # the count through it (the queue1 boot bug) would turn
        # an empty queue into a queued one and fail these guards.
        # The clock chain is merged in so the best-effort anchor
        # read in the same stop also parses.
        manager = sess + 8
        decoy = 0x13000
        table = self.clock_table(play=2, start=123456, lead=1)
        table.update({
            0x76835C: [sess, 0, 0, 0],
            manager: [vtable, 0, 0, 0],
            manager + 0xC: [sess + 0x4110 if sock_ok else 0x99999,
                            0, 0, 0],
            manager + 0x8C: [remaining, sent, 0, 0],
            manager + 0x1C: [decoy, 0, 0, 0],
            decoy + 0x10: [999, 0, 0, 0],
            manager + 0x2C: [count, 0, 0, 0],
        })
        return table

    def test_queue_empty_at_first4014(self) -> None:
        # Fully sent last message: remaining 0, sent == its length
        # (16 here), queue empty. That is QUEUE-EMPTY, and the
        # same-stop clock anchor still reads CLOCK-STARTER.
        session = FakeSession(self.queue_table(remaining=0, sent=16,
                                               count=0))
        self.assertTrue(self.cycles.queue_cycle(session))
        self.assertTrue(any("VERDICT QUEUE-EMPTY remaining=0 sent=16 "
                            "count=0" in line for line in session.summary))
        self.assertTrue(any("VERDICT CLOCK-STARTER" in line
                            for line in session.summary))
        self.assertEqual("wire mash first 4014",
                         self.cycles.default_marker("queue"))

    def test_queue_remainder_is_the_deferral_case(self) -> None:
        # Partial/10035 send keeps the remainder across flushes:
        # remaining nonzero at the stop proves queued bytes wait
        # for the next flush or FD_WRITE wake.
        session = FakeSession(self.queue_table(remaining=5, sent=11,
                                               count=1))
        self.assertTrue(self.cycles.queue_cycle(session))
        self.assertTrue(any("VERDICT QUEUE-REMAINDER remaining=5 "
                            "sent=11 count=1" in line
                            for line in session.summary))

    def test_queue_queued_without_remainder_and_invalid_zero(self) -> None:
        session = FakeSession(self.queue_table(remaining=0, sent=16,
                                               count=2))
        self.assertTrue(self.cycles.queue_cycle(session))
        self.assertTrue(any("VERDICT QUEUE-QUEUED" in line
                            for line in session.summary))
        zero = FakeSession(self.queue_table(remaining=0, sent=0,
                                            count=0, sess=0))
        self.assertFalse(self.cycles.queue_cycle(zero))
        self.assertTrue(any("VERDICT QUEUE-INVALID reason=session zero"
                            in line for line in zero.summary))
        bad_vtable = FakeSession(
            self.queue_table(remaining=0, sent=16, count=0,
                             vtable=0x1234))
        self.assertFalse(self.cycles.queue_cycle(bad_vtable))
        self.assertTrue(any("VERDICT QUEUE-INVALID reason=validator"
                            in line for line in bad_vtable.summary))

    def test_tutorial_zero_bank_is_inconsistent_not_a_crash(self) -> None:
        table = tutorial_table(sel=1, page=2)
        table[0x2000 + 0x518] = [0, 0, 0, 0]
        session = FakeSession(table)
        self.assertFalse(self.cycles.tutorial_cycle(session))
        self.assertTrue(any("bank/player zero" in line
                            for line in session.summary))


if __name__ == "__main__":
    unittest.main()
