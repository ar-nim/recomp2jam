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

    def arms_table(self, mode_byte: int = 6, arm_e6: int = 0,
                   arm_ee86: int = 0, dev_mode: int = 6,
                   lanes: list[int] | None = None,
                   head: int = 0, tail: int = 0,
                   mgr_vtable: int = 0x64CD40) -> dict[int, list[int]]:
        # Consumer/forward/ring statics: gate bytes read through
        # aligned dwords (mode at 0x77cd30 byte3, arm at 0x7789e4
        # byte2, ee at 0x77ee84 byte2); ring on G = O+0x134 with
        # head/tail at +0x400/+0x404 and u16 edge lanes at +0x408
        # (two lanes per dword); input device D = [M+0x58] with
        # M = [0x768124], mode word at D+0x30. The clock chain
        # is merged in so the G validators parse.
        if lanes is None:
            lanes = [1] * 7
        P, S, O = 0x11000, 0x12000, 0x13000
        G = O + 0x134
        M, D, Q = 0x21000, 0x22000, 0x23000
        edge_words = []
        for i in range(0, 7, 2):
            hi = lanes[i + 1] if i + 1 < 7 else 0xBEEF
            edge_words.append(lanes[i] | (hi << 16))
        ring = [head, tail] + edge_words + [0, 0x41841841]
        table = self.clock_table(play=2, start=123456, lead=1)
        table.update({
            0x77CD30: [mode_byte << 24, 0, 0, 0],
            0x7789E4: [(0x11 | (0x22 << 8) | (arm_e6 << 16)
                        | (0x44 << 24)), 0, 0, 0],
            0x77EE84: [(arm_ee86 << 16), 0, 0, 0],
            G + 0x400: ring,
            G: [0, 0, 0, 0],
            S + 0x34: [Q, 0, 0, 0],
            Q + 0xC: [0, 0, 0, 0],
            0x768124: [M, 0, 0, 0],
            M: [mgr_vtable, 0, 0, 0],
            M + 0x58: [D, 0, 0, 0],
            D + 0x2C: [0x1234, dev_mode, 0, 77],
            D + 0x7C: [0x8300, 0x9999, 0x67EBB0, 0],
            D + 0x344: [0x21201F00, 0x26252439, 0, 0],
        })
        return table

    def test_arms_on_at_init(self) -> None:
        # Mode byte 6, arm byte 0 (press arm open), ee86 ignored,
        # input mode word 6, every ring edge flag at init 1:
        # a press would reach the forward. Same stop, ring empty.
        session = FakeSession(self.arms_table())
        self.assertTrue(self.cycles.arms_cycle(session))
        self.assertTrue(any("VERDICT ARMS-ON" in line
                            and "press_forwardable=True" in line
                            for line in session.summary))
        self.assertTrue(any("mode_byte=6" in line and "arm_e6=0"
                            in line for line in session.summary))
        self.assertEqual("wire mash first 4014",
                         self.cycles.default_marker("arms"))

    def test_arms_off_mode_byte_and_arm_pair(self) -> None:
        # Mode byte outside {5,6} closes the press arm even with
        # arm_e6 == 0. Arm pair (1, 3) closes it too; pair (1, 0)
        # leaves it open (the second consumer arm).
        bad_mode = FakeSession(self.arms_table(mode_byte=4))
        self.assertTrue(self.cycles.arms_cycle(bad_mode))
        self.assertTrue(any("VERDICT ARMS-OFF" in line
                            and "press_forwardable=False" in line
                            for line in bad_mode.summary))
        closed = FakeSession(self.arms_table(arm_e6=1, arm_ee86=3))
        self.assertTrue(self.cycles.arms_cycle(closed))
        self.assertTrue(any("VERDICT ARMS-OFF" in line
                            and "arm_e6=1" in line
                            and "arm_ee86=3" in line
                            for line in closed.summary))
        open_pair = FakeSession(self.arms_table(arm_e6=1, arm_ee86=0))
        self.assertTrue(self.cycles.arms_cycle(open_pair))
        self.assertTrue(any("VERDICT ARMS-ON" in line
                            for line in open_pair.summary))

    def test_arms_off_input_mode_and_edge_lane(self) -> None:
        # Input mode word != 6 and a single edge lane off its init
        # value each turn the verdict off, naming the sub-arm.
        bad_input = FakeSession(self.arms_table(dev_mode=2))
        self.assertTrue(self.cycles.arms_cycle(bad_input))
        self.assertTrue(any("VERDICT ARMS-OFF" in line
                            and "input_mode6=False" in line
                            and "dev_mode=2" in line
                            for line in bad_input.summary))
        lanes = [1, 1, 1, 0, 1, 1, 1]
        bad_edge = FakeSession(self.arms_table(lanes=lanes))
        self.assertTrue(self.cycles.arms_cycle(bad_edge))
        self.assertTrue(any("VERDICT ARMS-OFF" in line
                            and "edges_init1=False" in line
                            for line in bad_edge.summary))

    def test_arms_invalid_on_zero_manager_or_bad_vtable(self) -> None:
        zero_mgr = FakeSession(self.arms_table())
        zero_mgr.table[0x768124] = [0, 0, 0, 0]
        self.assertFalse(self.cycles.arms_cycle(zero_mgr))
        self.assertTrue(any("ARMS-INVALID" in line
                            for line in zero_mgr.summary))
        bad_vt = FakeSession(self.arms_table(mgr_vtable=0x1234))
        self.assertFalse(self.cycles.arms_cycle(bad_vt))
        self.assertTrue(any("ARMS-INVALID" in line
                            and "manager_vtable_ok=False" in line
                            for line in bad_vt.summary))

    def judge_table(self, head: int, tail: int,
                    events: list[tuple[int, int, int]],
                    a18: int = 0, consumer_count: int = 0,
                    send_count: int = 0, start834: int = 100000,
                    sink: int = 0x56E170) -> dict[int, list[int]]:
        # Judge statics (this lane): mode-0 judge FUN_00576540 is
        # called only when G+0xa18 == 0 (FUN_00575c20); the ring
        # producer writes {lane, pressed, time} at G+idx*8, head at
        # +0x400, tail at +0x404; slots keep written words after a
        # pop. Events are (lane, pressed, dt from +0x834). The
        # arms/queue tables supply the chain and queue words.
        table = self.arms_table(head=head, tail=tail)
        # Distinct session base: with sess == S the send-queue
        # count at manager+0x2c would alias [S+0x34].
        table.update(self.queue_table(remaining=0, sent=16,
                                      count=send_count, sess=0x51000))
        # queue_table re-seeds the clock chain with start 123456;
        # keep one chain: overwrite its start word below.
        P, S, O = 0x11000, 0x12000, 0x13000
        G = O + 0x134
        cluster = [0] * 12
        cluster[1] = O
        cluster[2] = 2
        cluster[5] = start834
        cluster[8] = 0
        slots = [0x29A7A7A7] * 256
        for idx, (lane, pressed, dt) in enumerate(events):
            slots[2 * idx] = lane | (pressed << 16)
            slots[2 * idx + 1] = start834 + dt
        table.update({
            G + 0x820: cluster,
            G + 0xA14: [sink, 0, 0, 0],
            G + 0xA18: [a18, 0, 0, 0],
            G + 0x864: [0x31000, 0, 0x32000, 0, 0, 0, 0],
            G: slots,
            S + 0x34: [0x23000, 0, 0, 0],
            0x23000 + 0xC: [consumer_count, 100, 0, 0],
        })
        return table

    def test_judge_ring_consumed_after_heads(self) -> None:
        # 7200/8100 heads on lanes 0 and 2, 80 ms holds: eight
        # plausible events written and popped (head == tail == 8),
        # selector a18 == 0, both queues drained at the stop.
        events = [(0, 0, 7200), (2, 0, 7200), (0, 1, 7280),
                  (2, 1, 7280), (0, 0, 8100), (2, 0, 8100),
                  (0, 1, 8180), (2, 1, 8180)]
        session = FakeSession(self.judge_table(head=8, tail=8,
                                               events=events))
        self.assertTrue(self.cycles.judge_cycle(session))
        self.assertTrue(any("VERDICT JUDGE-RING-CONSUMED" in line
                            and "plausible=8" in line
                            and "judge_selector_a18=0" in line
                            for line in session.summary))
        self.assertTrue(any("dt" not in line or "7200" in line
                            for line in session.summary))

    def test_judge_ring_queued_and_never_written(self) -> None:
        events = [(0, 0, 7200), (2, 0, 7200)]
        queued = FakeSession(self.judge_table(head=0, tail=2,
                                              events=events,
                                              consumer_count=3))
        self.assertTrue(self.cycles.judge_cycle(queued))
        self.assertTrue(any("VERDICT JUDGE-RING-QUEUED" in line
                            and "queued_idx=[0, 1]" in line
                            and "consumer_count=3" in line
                            for line in queued.summary))
        never = FakeSession(self.judge_table(head=0, tail=0, events=[]))
        self.assertTrue(self.cycles.judge_cycle(never))
        self.assertTrue(any("VERDICT JUDGE-RING-NEVER" in line
                            and "plausible=0" in line
                            for line in never.summary))

    def test_judge_stop_reads_bonus_score_and_map(self) -> None:
        # Same-stop sub-reads for a no-map-stop boot: the stats
        # cluster at 0x77ee50 carries Bonus at word 2 (0x77ee58)
        # and score at word 4 (0x77ee60) (4014 builder trailing
        # u32s), and map_cycle in the same stop reports MAP-OK
        # for the loader-default table. The ring verdict stays
        # keyed on head/tail/plausible events.
        events = [(0, 0, 7200), (2, 0, 7200), (0, 1, 7280),
                  (2, 1, 7280), (0, 0, 8100), (2, 0, 8100),
                  (0, 1, 8180), (2, 1, 8180)]
        table = self.judge_table(head=8, tail=8, events=events)
        table.update(self.map_table())
        table[0x77EE50] = [1000, 0, 50, 0, 600, 0, 0, 0]
        # Combo-helper witnesses: G = O + 0x134 with O = 0x13000 in
        # judge_table. Mode byte at G+0x3673 reads 6 (the +10
        # exemption value) while the accumulator at G+0x3978 holds
        # 50, mirroring the Bonus word.
        g_base = 0x13000 + 0x134
        table[g_base + 0x3670] = [0x06000000, 0, 0, 0]
        table[g_base + 0x3978] = [50, 0, 0, 0]
        session = FakeSession(table)
        self.assertTrue(self.cycles.judge_cycle(session))
        self.assertTrue(any("bonus_word[0x77ee58]=50" in line
                            and "score_word[0x77ee60]=600" in line
                            for line in session.summary))
        self.assertTrue(any("hold_mode_byte[G+0x3673]=6" in line
                            and "hold_acc[G+0x3978]=50" in line
                            for line in session.summary))
        self.assertTrue(any("hold_mode_byte_3673=6" in line
                            and "hold_acc_3978=50" in line
                            for line in session.summary))
        self.assertTrue(any("VERDICT JUDGE-RING-CONSUMED" in line
                            and "bonus_word=50" in line
                            and "score_word=600" in line
                            for line in session.summary))
        self.assertTrue(any("VERDICT MAP-OK" in line
                            and "table_slots1_7=[31, 32, 33, 57, 36, 37, 38]"
                            in line for line in session.summary))
        self.assertTrue(any("key_mode_0x7789e4=2" in line
                            for line in session.summary))

    def test_judge_invalid_on_bad_sink_and_epoch_parse(self) -> None:
        bad = FakeSession(self.judge_table(head=0, tail=0, events=[],
                                           sink=0x1234))
        self.assertFalse(self.cycles.judge_cycle(bad))
        self.assertTrue(any("JUDGE-INVALID" in line
                            for line in bad.summary))
        line = ("inject di-feed wrote C:/feed.bin epoch_ms=1797068698904 "
                "epoch_source=starter starter_stamp_ms=97547968")
        self.assertEqual((1797068698904, "starter"),
                         self.cycles.parse_feed_epoch(line))
        self.assertEqual("inject di-feed wrote",
                         self.cycles.default_marker("judge"))

    def map_table(self, slots: list[int] | None = None,
                  zero_diks: tuple[int, ...] = (),
                  edges: list[int] | None = None,
                  mgr_vtable: int = 0x64CD40) -> dict[int, list[int]]:
        # Loader statics (FUN_00543290): table slots 1-7 default to
        # DIK 1f 20 21 39 24 25 26; the global map at 0x67ebb0
        # sends each slot DIK to its slot index, else 0. Words are
        # packed little-endian exactly as the live reads return
        # them (10 table words = 40 bytes >= 0x25; 16 map words =
        # 64 bytes covers DIK 0x39; 8 edge words idx 0..7).
        if slots is None:
            slots = [0x1F, 0x20, 0x21, 0x39, 0x24, 0x25, 0x26]
        if edges is None:
            edges = [0] * 8
        M, D = 0x21000, 0x22000
        table = [0] * 0x25
        for idx, dik in enumerate(slots, start=1):
            table[idx] = dik
        table[8] = 1
        table[9] = 0x1C
        mapb = [0] * 64
        for idx, dik in enumerate(slots, start=1):
            if dik < 64:
                mapb[dik] = idx
        for dik in zero_diks:
            mapb[dik] = 0

        def pack(bs: list[int]) -> list[int]:
            words = []
            for i in range(0, len(bs), 4):
                chunk = bs[i:i + 4] + [0] * (4 - len(bs[i:i + 4]))
                words.append(chunk[0] | chunk[1] << 8
                             | chunk[2] << 16 | chunk[3] << 24)
            return words

        return {
            0x768124: [M, 0, 0, 0],
            M: [mgr_vtable, 0, 0, 0],
            M + 0x58: [D, 0, 0, 0],
            D + 0x2C: [0x1234, 6, 0, 77],
            D + 0x7C: [0x8300, 0x9999, 0x67EBB0, 0],
            D + 0x344: pack(table + [0, 0, 0]),
            D + 0x188: edges,
            0x7789E4: [2, 0, 0, 0],
            0x67EBB0: pack(mapb),
        }

    def test_map_ok_with_loader_defaults(self) -> None:
        # Slots 1-7 at the loader defaults and every lane DIK map
        # byte nonzero (9 words at 0x67ebb0 pack DIK 0x1f at byte
        # 31 lane 1, 0x39 at byte 57 lane 4): MAP-OK, edges zero.
        session = FakeSession(self.map_table())
        self.assertTrue(self.cycles.map_cycle(session))
        self.assertTrue(any("VERDICT MAP-OK" in line
                            and "dropped_diks=[]" in line
                            for line in session.summary))
        self.assertTrue(any("table_slots1_7=[31, 32, 33, 57, 36, 37, 38]"
                            in line for line in session.summary))
        self.assertTrue(any("key_mode_byte [0x7789e4]=2" in line
                            for line in session.summary))
        self.assertTrue(any("VERDICT MAP-OK" in line
                            and "key_mode_0x7789e4=2" in line
                            for line in session.summary))
        self.assertEqual("wire mash first 4014",
                         self.cycles.default_marker("map"))

    def test_map_zero_lane_byte_is_thread_drop(self) -> None:
        # A zero map byte for a lane DIK drops the record in the
        # input thread's mapped branch: MAP-DROP-THREAD naming
        # every dropped DIK (all seven here), table still parsed.
        session = FakeSession(self.map_table(
            zero_diks=(0x1F, 0x20, 0x21, 0x39, 0x24, 0x25, 0x26)))
        self.assertTrue(self.cycles.map_cycle(session))
        self.assertTrue(any("VERDICT MAP-DROP-THREAD" in line
                            and "0x1f" in line and "0x26" in line
                            for line in session.summary))

    def test_map_table_override_drops_default_diks(self) -> None:
        # Option.ini-style override: slots 1-7 hold other DIKs and
        # the map is rebuilt from them, so the default lane DIKs
        # map to 0 and drop even though map/table agree.
        session = FakeSession(self.map_table(
            slots=[0x2A, 0x36, 0x1C, 0x2B, 0x2C, 0x2D, 0x2E]))
        self.assertTrue(self.cycles.map_cycle(session))
        self.assertTrue(any("VERDICT MAP-DROP-THREAD" in line
                            for line in session.summary))
        self.assertTrue(any("table_defaults_match=False" in line
                            and "map_mismatches=[]" in line
                            for line in session.summary))

    def test_map_invalid_on_zero_manager_or_bad_vtable(self) -> None:
        zero = FakeSession(self.map_table())
        zero.table[0x768124] = [0, 0, 0, 0]
        self.assertFalse(self.cycles.map_cycle(zero))
        self.assertTrue(any("MAP-INVALID" in line
                            for line in zero.summary))
        bad = FakeSession(self.map_table(mgr_vtable=0x1234))
        self.assertFalse(self.cycles.map_cycle(bad))
        self.assertTrue(any("MAP-INVALID reason=validator" in line
                            for line in bad.summary))

    def test_tutorial_zero_bank_is_inconsistent_not_a_crash(self) -> None:
        table = tutorial_table(sel=1, page=2)
        table[0x2000 + 0x518] = [0, 0, 0, 0]
        session = FakeSession(table)
        self.assertFalse(self.cycles.tutorial_cycle(session))
        self.assertTrue(any("bank/player zero" in line
                            for line in session.summary))

    def tick_table(self, page: int, v_page: int, sel: int,
                   latch: int = 0) -> dict[int, list[int]]:
        # Direct tick chain: state+0x8CC tick page, player =
        # [[state+0x914]+0x58], bank = [player+4]; the old
        # [state+0x518] pair reads (0,0) as in the live boots.
        P, S, ctrl, player, bank = 0x1000, 0x2000, 0x5000, 0x4100, 0x3100
        return {
            0x762B44: [P, 0, 0, 0],
            P + 0xF6C: [S, 0, 0, 0],
            S + 0x518: [0, 0, 6, 0],
            S + 0x230: [S + 0x258, 0, 0, 0],
            0x77CD30: [5 << 24, 0, 0, 0],
            S: [0x64B488, 0, 0, 0],
            S + 0x8CC: [page, 0, 0, 0],
            S + 0x8D0: [latch, 0, 0, 0],
            S + 0x914: [ctrl, 0, 0, 0],
            S + 0x898: [0] * 13,
            ctrl + 0x58: [player, 0, 0, 0],
            player + 4: [bank, 0, 0, 0],
            player + 0x14: [1, 0, 0, 0],
            player + 0x148: [12, 0, 0, 0],
            player + 0x160: [0, v_page, 0, 0],
            bank + 0x134: [sel, 0, 0, 0],
            bank + 0x11C: [12, 0, 0, 0],
        }

    def test_tutorial_direct_tick_chain_matches_the_slot_rule(self) -> None:
        session = FakeSession(self.tick_table(page=2, v_page=2, sel=1))
        self.assertTrue(self.cycles.tutorial_cycle(session))
        self.assertTrue(any("bank/player zero" in line
                            for line in session.summary))
        self.assertTrue(any("VERDICT-BANK CONSISTENT" in line
                            for line in session.summary))
        self.assertTrue(any("TICK-CONSISTENT" in line
                            and "sel=1" in line
                            for line in session.summary))
        bad = FakeSession(self.tick_table(page=2, v_page=2, sel=0))
        self.assertFalse(self.cycles.tutorial_cycle(bad))
        self.assertTrue(any("VERDICT-BANK INCONSISTENT" in line
                            for line in bad.summary))

    def test_tutorial_hold_window_keeps_the_previous_sel(self) -> None:
        # Deadline passed: tick page already incremented, latch
        # armed, player page 0, bank sel still page-2.
        session = FakeSession(
            self.tick_table(page=3, v_page=0, sel=1, latch=1))
        self.assertTrue(self.cycles.tutorial_cycle(session))
        self.assertTrue(any("TICK-HOLD-CONSISTENT" in line
                            for line in session.summary))


if __name__ == "__main__":
    unittest.main()
