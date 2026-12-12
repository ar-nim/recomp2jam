#!/usr/bin/env python3
"""Stopped-state winedbg read cycles for the 783596 rig legs.

Attaches winedbg to the running OTwo.exe (attach stops the process),
queues memory reads, and quits (detach resumes; never `cont`). The
Wine PID comes from `wine tasklist` in the caller's prefix/display
env: winedbg wants the Wine PID, not the unix PID (the error-87 root
cause, docs/captures/783596-rig-legs.md follow-up). The caller owns
the client lifetime (rig-run stop by recorded PIDs after all cycles).

Modes (caller chain: pack/manual boot -> drive writes drive.log ->
this controller waits for the marker -> cycles at marker+offsets):

  tutorial  marker `screen=tutorial` in drive.log (first attach only
            after that capture, so no attach stop can freeze the
            tutorial settle before its page-2 latch), or a
            --marker override (e.g. the room-firststep click line,
            with offsets from tutorial entry). Per cycle read
            [0x762b44] -> P, [P+0xf6c] -> state, [state+0x518] ->
            bank/player, [state+0x230], bank+0x134, [player+0x148],
            [player+0x160] (page word +0x164 is the second word),
            and the direct tick chain (statics below): tick page
            at state+0x8CC, player = [[state+0x914]+0x58], bank =
            [player+4]; bank+0x134 vs player+0x164. Verdicts per
            cycle: bank+0x134 == page - 1 on either chain (statics
            FUN_004f0950/FUN_004f19e0, evidence ev_03e2cbf76118...;
            direct-chain pull ev_449a33600ad114a3 / ev_4c79b17b /
            ev_a74c9fe8 / ev_4418cdf2, this lane).
  bp        marker `wire mash first 4014` in drive.log. Per cycle at
            marker+offsets read x/8x 0x77ee50 (the wider cluster:
            words ..0x77ee6c are lines at ..50 and ..60), x/4x
            0x77ee6c cross-check, and x/4x 0x791c7c (right mirror).
  clock     two attaches, no offsets: one at `screen=waiting` in
            drive.log, one at `wire mash first 4014`. Per cycle read
            [0x762b44] -> P, [P+0xf6c] -> state S, [S+0x620] -> song
            object O (the NORMAL-mode arm of the handoff
            FUN_004db6e0; [S+0x6d8] is dumped as the mode-1/2
            candidate), G = O+0x134 (embedded dispatcher object),
            the x/12x cluster at G+0x820 (back-pointer +0x824,
            play state +0x828, song-start word +0x834, lead-in
            flag +0x840) and the sink word at G+0xa14. Validators:
            [G+0x824] == O and [G+0xa14] == 0x56e170. The +0x840
            flag separates a starter stamp (pre-latch) from the
            latched reading. A Waiting parse failure is recorded
            and does not abort the first-4014 cycle.
  queue     one attach at `wire mash first 4014` (fast marker poll).
            Per the virtual-send statics (docs/di-interposer.md
            \u00a7 Final virtual send trace): session = [0x76835c],
            manager = session+8 (vtable 0x64cf8c validator),
            [manager+0xc] == session+0x4110 (JTCPSocket validator),
            remaining at manager+0x8c, sent offset at manager+0x90,
            embedded queue at manager+0x1c (the flush computes
            that address, it does not load a pointer there) with
            count at queue+0x10 = manager+0x2c.
            A best-effort clock-anchor read (the clock chain) in
            the same stop prices this boot's own starter gap; its
            failure never overrides the queue verdict. Remainder
            nonzero is the deferral case (the 4014 flush sent only
            the old remainder); remainder zero with count zero is
            QUEUE-EMPTY.
  map       one attach at `wire mash first 4014` (fast marker poll).
            Per the key-loader statics (FUN_00543290, file 0x143290):
            read the full 0x25-byte scancode table at D+0x344 (D =
            [[0x768124]+0x58]; slots 1-7 are Option.ini KEY_1..KEY_7
            with defaults DIK 1f 20 21 39 24 25 26), the global
            128-byte map bytes at 0x67ebb0+DIK for those lane DIKs
            (x/16x at the base covers DIK 0x39 too), and the thread
            edge-state words at D+0x188 + idx*4 for idx 1-7. The
            input thread's mapped branch (FUN_00544ca0, file
            0x144ca0) drops any record whose map byte is 0, so a
            zero lane map byte proves the thread-stage drop.
            Verdicts: MAP-DROP-THREAD (any lane DIK maps to 0),
            MAP-OK (every lane DIK maps nonzero), MAP-INVALID
            (parse/validator failure; raw words still reported).
  judge     epoch-anchored attach(es) at chart offsets from the
            di-feed wrote line (see judge_cycle). The same stop
            also runs the map sub-read (map_cycle, reported only)
            and reads the stats cluster at 0x77ee50, whose word 2
            at 0x77ee58 is the long-note Bonus word and word 4 at
            0x77ee60 the running score word (4014 builder
            FUN_004dd460 trailing u32s, docs/di-interposer.md).
            That lets a no-map-stop boot still price MAP-OK and
            Bonus in the judge stop instead of at first 4014.
  arms      one attach at `wire mash first 4014` (fast marker poll).
            Per the consumer/forward/ring statics (docs/di-
            interposer.md \u00a7 Buffered-discard trace): the press
            gate bytes (mode byte at 0x77cd33, arm bytes at
            0x7789e6 and 0x77ee86, each read through its aligned
            dword), the dispatcher chain [0x762b44] -> P ->
            [P+0xf6c] -> S -> [S+0x620] -> O with G = O+0x134
            (validators [G+0x824] == O, [G+0xa14] == 0x56e170,
            play [G+0x828] == 2), ring head/tail at G+0x400/
            +0x404 and edge flags u16[lane] at G+0x408 + lane*2
            (forward FUN_005714b0 adds 0x134 to ECX = [S+0x620]
            before the ring producer FUN_00579b80), the consumer
            queue count at [[S+0x34]+0xc], and the input device
            object D = [[0x768124]+0x58] (manager vtable
            0x64cd40 validator) with mode word [D+0x30] (expect
            6), flags [D+0x7c] and scancode table at D+0x344.
            Verdict ARMS-ON when a press would forward (mode
            byte 5/6 and arm byte 0x7789e6 == 0, or == 1 with
            0x77ee86 != 3), the input mode word is 6, and every
            ring edge flag is at its init value 1; else ARMS-OFF
            with each sub-verdict named; ARMS-INVALID on a parse
            or validator failure (raw words still reported).

Usage (env DISPLAY and WINEPREFIX must name the run's own):
  DISPLAY=:NNN WINEPREFIX=~/scratch/wine-prefix-ko \
    python3 scripts/rig-stopped-cycles.py --mode tutorial \
      --out-dir OUT --drive-log OUT/drive.log --offsets 0,31,62
  DISPLAY=:NNN WINEPREFIX=~/scratch/wine-prefix-ko \
    python3 scripts/rig-stopped-cycles.py --mode bp \
      --out-dir OUT --drive-log OUT/drive.log --offsets 16,20
"""
from __future__ import annotations

import argparse
import os
import re
import struct
import subprocess
import threading
import time
import tty
from pathlib import Path

ANSI_ESCAPE = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07")
DATA_LINE = re.compile(r"^\s*(?:0x)?([0-9a-fA-F]{4,16})\b[^:]*:\s+(.*)$")
WORD_TOKEN = re.compile(r"(?<![0-9a-fA-F])([0-9a-fA-F]{8})(?![0-9a-fA-F])")


def wait_for_text(log_path: Path, needle: bytes, base: int,
                  timeout: float) -> bool:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            data = log_path.read_bytes()
        except FileNotFoundError:
            data = b""
        if data.count(needle) > base:
            return True
        time.sleep(0.25)
    return False


def send_cmd(fd: int, log_path: Path, cmd: str, timeout: float = 30.0) -> None:
    base = log_path.read_bytes().count(b"Wine-dbg>")
    os.write(fd, cmd.encode() + b"\r")
    if not wait_for_text(log_path, b"Wine-dbg>", base, timeout):
        print(f"warning: no prompt after {cmd!r}", flush=True)


def line_words(log_path: Path, addr: int) -> list[int] | None:
    """Words on the x-read line whose printed address equals addr.

    winedbg prints `0x0000000077ee50 otwo+0x37ee50:  w0 w1 w2 w3`;
    an x/8x read continues on the addr+0x10 line. The word AT the
    address is the first token (an early parser took the last).
    """
    text = ANSI_ESCAPE.sub("", log_path.read_text(errors="replace"))
    for line in text.splitlines():
        if "Invalid address" in line:
            continue
        match = DATA_LINE.match(line)
        if match is None:
            continue
        try:
            printed = int(match.group(1), 16)
        except ValueError:
            continue
        if printed != addr:
            continue
        vals = [int(tok, 16) for tok in WORD_TOKEN.findall(match.group(2))]
        if vals:
            return vals
    return None


def words_at(log_path: Path, addr: int, count: int) -> list[int] | None:
    """`count` words starting at addr, crossing x/8x lines if needed."""
    out: list[int] = []
    cursor = addr
    while len(out) < count:
        vals = line_words(log_path, cursor)
        if not vals:
            return None
        out.extend(vals)
        cursor += 4 * len(vals)
    return out[:count]


def find_wpid(env: dict, timeout: float = 300.0) -> int | None:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            out = subprocess.run(
                ["wine", "tasklist"], env=env, capture_output=True,
                text=True, timeout=30).stdout
        except Exception:
            out = ""
        for line in out.splitlines():
            parts = line.split()
            if len(parts) >= 2 and parts[0] == "OTwo.exe" \
                    and parts[1].isdigit():
                return int(parts[1])
        time.sleep(3.0)
    return None


def wait_marker(path: Path, marker: str, timeout: float,
                poll_s: float = 0.25) -> float | None:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if path.exists() and marker in path.read_text(errors="replace"):
            return time.monotonic()
        time.sleep(poll_s)
    return None


class AttachSession:
    """One winedbg attach: stop, queued reads, quit-detach (no cont)."""

    def __init__(self, wpid: int, log_path: Path, env: dict) -> None:
        self.wpid = wpid
        self.log_path = log_path
        self.env = env
        self.summary: list[str] = []
        self.ok = False
        self._proc: subprocess.Popen | None = None
        self._master_fd: int | None = None
        self._handle = None

    def __enter__(self) -> "AttachSession":
        self.log_path.parent.mkdir(parents=True, exist_ok=True)
        master_fd, slave_fd = os.openpty()
        tty.setraw(slave_fd)
        self._master_fd = master_fd
        self._proc = subprocess.Popen(
            ["winedbg", str(self.wpid)], stdin=slave_fd,
            stdout=slave_fd, stderr=subprocess.STDOUT, env=self.env)
        os.close(slave_fd)
        self._handle = self.log_path.open("wb", buffering=0)

        def pump() -> None:
            while True:
                try:
                    chunk = os.read(master_fd, 4096)
                except OSError:
                    break
                if not chunk:
                    break
                self._handle.write(chunk)

        threading.Thread(target=pump, daemon=True).start()
        attached = wait_for_text(self.log_path, b"Wine-dbg>", 0, 30.0)
        text = (self.log_path.read_text(errors="replace")
                if self.log_path.exists() else "")
        if "Can't attach" in text or not attached:
            self.summary.append(
                f"ATTACH FAILED wpid={self.wpid} tail={text[-160:]!r}")
        else:
            self.ok = True
            self.summary.append(f"attached wpid={self.wpid}")
        return self

    def __exit__(self, *exc: object) -> None:
        if self._master_fd is not None and self.ok:
            try:
                os.write(self._master_fd, b"quit\r")
            except OSError:
                pass
        if self._proc is not None:
            try:
                self._proc.wait(timeout=20)
            except subprocess.TimeoutExpired:
                self._proc.terminate()
        if self._handle is not None:
            self._handle.close()

    def read(self, addr: int, count_words: int = 4) -> list[int] | None:
        assert self._master_fd is not None
        send_cmd(self._master_fd, self.log_path, f"x/{count_words}x 0x{addr:x}")
        if count_words <= 4:
            return line_words(self.log_path, addr)
        return words_at(self.log_path, addr, count_words)


def _fmt_word(word: int | None) -> str:
    return f"{word:#x}" if word is not None else "None"


def _probe_tick_object(session: AttachSession, base: int, label: str,
                       screen: bool) -> bool:
    """Direct tick-object chain for one candidate base.

    Statics (this lane, exe 83a04541...): the page tick
    FUN_004f19e0 (file 0xf19e0) runs on the current-state object
    ([0x762b44] -> P, [P+0xf6c] -> state; the allocator
    FUN_00477990 case at file 0x7862d allocates 0x91c bytes and
    constructs CStateTutorial, vtable 0x64b488). Its page word
    is at this+0x8CC, the 1000 ms latch flag at +0x8D0, page
    deadline floats at +0x898. It obtains the player as
    [[this+0x914]+0x58] (getter FUN_0050dd90 returns [ecx+0x58])
    and calls FUN_0042f870(page, 0) on it: that setter stores
    the page at player+0x164 clamped by player+0x148, takes the
    kind-1 bank at player+4 (FUN_0042fe40) and calls
    FUN_0041e0f0(page-1) on the bank, which writes bank+0x134
    when page-1 < bank count (u16 at bank+0x11C, FUN_0041e140).
    During the 1000 ms hold after a deadline the tick has
    already incremented +0x8CC, the setter ran with page 0
    (player+0x164 == 0, bank+0x134 unchanged), so
    latch==1 with sel == page-2 is the hold-window shape.
    With screen=True a candidate is fully probed only when its
    vtable is a tutorial vtable candidate (0x64b488 label /
    0x64b49c stored value, read live in the tut-bank boot) or
    its +0x8CC page is plausible (1..13); the state base is
    always fully probed.
    """
    out = session.summary

    def first(addr: int) -> int | None:
        vals = session.read(addr)
        return vals[0] if vals else None

    vtable = first(base)
    page = first(base + 0x8CC)
    if screen and vtable not in (0x64B488, 0x64B49C, 0x64B4A0) \
            and not (page is not None and 1 <= page <= 13):
        out.append(f"tickprobe {label} base={base:#x} "
                   f"vtable={_fmt_word(vtable)} page8cc={page} skip")
        return False
    latch = first(base + 0x8D0)
    ctrl = first(base + 0x914)
    player = first(ctrl + 0x58) if ctrl else None
    bank = first(player + 4) if player else None
    sel = first(bank + 0x134) if bank else None
    bank_count = None
    if bank:
        bcw = first(bank + 0x11C)
        bank_count = bcw & 0xFFFF if bcw is not None else None
    v_count = first(player + 0x148) if player else None
    page_vals = session.read(player + 0x160) if player else None
    v_page = page_vals[1] if page_vals and len(page_vals) >= 2 else None
    kind_vals = session.read(player + 0x14) if player else None
    deadlines = session.read(base + 0x898, count_words=13) or []
    deadline_s = [round(_as_float(w), 3) for w in deadlines]
    normal = page is not None and 1 <= page <= 13 \
        and v_page == page and sel is not None and sel == page - 1 \
        and (bank_count is None or sel < bank_count)
    hold = latch == 1 and page is not None and page >= 2 \
        and v_page == 0 and sel is not None and sel == page - 2
    verdict = "TICK-CONSISTENT" if normal else \
        "TICK-HOLD-CONSISTENT" if hold else "tickprobe"
    out.append(f"{verdict} {label} base={base:#x} "
               f"vtable={_fmt_word(vtable)} page8cc={page} "
               f"latch={latch} ctrl={_fmt_word(ctrl)} "
               f"player={_fmt_word(player)} kind_word={kind_vals} "
               f"bank={_fmt_word(bank)} bank+0x134 sel={sel} "
               f"bankcount16={bank_count} player+0x148={v_count} "
               f"player+0x164={v_page} deadlines_s={deadline_s}")
    return bool(normal or hold)


def _scan_tick_candidates(session: AttachSession, P: int, S: int,
                          pg_word: int | None) -> bool:
    """Screen P's vector/slot pointer candidates for the tick base."""
    out = session.summary
    candidates: list[int] = []

    def add(word: int | None) -> None:
        if word is not None and _ptr_like(word) \
                and word not in candidates and word != S:
            candidates.append(word)

    vec = session.read(P + 0xF74)
    if vec and len(vec) >= 2 and _ptr_like(vec[0]):
        begin, end = vec[0], vec[1]
        count = (end - begin) // 4 if end > begin else 0
        elems = session.read(begin, count_words=min(count, 16)) \
            if count else []
        out.append(f"tickscan P+0xf70 vector begin={begin:#x} "
                   f"end={end:#x} count={count} elems={elems}")
        for word in elems or []:
            add(word)
    slots = session.read(P + 0xF50, count_words=24)
    out.append(f"tickscan P+0xf50 slots={slots}")
    for word in slots or []:
        add(word)
    add(pg_word)
    found = False
    for base in candidates[:28]:
        if _probe_tick_object(session, base, "cand", screen=True):
            found = True
    out.append(f"tickscan candidates={[hex(c) for c in candidates[:28]]} "
               f"found={found}")
    return found


def tutorial_cycle(session: AttachSession) -> bool:
    """Bank+0x134 chains; returns True when sel == page - 1 on
    the [state+0x518] chain or on the direct tick chain."""
    out = session.summary

    def first(addr: int, label: str) -> int | None:
        vals = session.read(addr)
        node = vals[0] if vals else None
        out.append(f"{label} [{addr:#x}] = {node:#x}" if node is not None
                   else f"{label} [{addr:#x}] parse FAILED")
        return node

    P = first(0x762B44, "[0x762b44] P")
    if not P:
        return False
    S = first(P + 0xF6C, "[P+0xf6c] state")
    if not S:
        return False
    pair = session.read(S + 0x518)
    out.append(f"[state+0x518] bank/player={pair}")
    pg = session.read(S + 0x230)
    pg_word = pg[0] if pg else None
    out.append(f"[state+0x230]={pg_word:#010x} page_byte(+0x233)="
               f"{(pg_word >> 24) & 0xFF}" if pg_word is not None
               else "[state+0x230] parse FAILED")
    consistent = False
    if not pair or len(pair) < 2:
        out.append("VERDICT INCONSISTENT reason=bank/player parse FAILED")
    elif pair[0] == 0 or pair[1] == 0:
        out.append("VERDICT INCONSISTENT reason=bank/player zero "
                   "(current state is not a populated Tutorial state)")
    else:
        bank, player = pair[0], pair[1]
        sel_vals = session.read(bank + 0x134)
        sel = sel_vals[0] if sel_vals else None
        cnt_vals = session.read(player + 0x148)
        cnt = cnt_vals[0] if cnt_vals else None
        page_vals = session.read(player + 0x160)
        page = page_vals[1] if page_vals and len(page_vals) >= 2 else None
        out.append(f"bank={bank:#x} bank+0x134 sel={sel} pair={sel_vals}")
        out.append(f"player={player:#x} player+0x148 count={cnt:#x}"
                   if cnt is not None else f"player={player:#x} count FAILED")
        out.append(f"player+0x160 pair(+0x164 page word 2nd)={page_vals} "
                   f"page={page}")
        consistent = sel is not None and page is not None \
            and page > 0 and sel == page - 1
        out.append(f"VERDICT {'CONSISTENT' if consistent else 'INCONSISTENT'} "
                   f"bank+0x134={sel} page={page} expect_sel={page - 1 if page else '?'}")
    # Direct tick chain (this lane): the [state+0x518] pair read
    # (0,0) in every prior tutorial boot while the screen was up,
    # so price the tick's own fields on the state object, with a
    # screened candidate scan as the fallback in the same stop.
    mode_vals = session.read(0x77CD30)
    mode_word = mode_vals[0] if mode_vals else None
    out.append(f"mode dword [0x77cd30]={mode_word:#010x} "
               f"mode_byte_33={(mode_word >> 24) & 0xFF}" if mode_word is not None
               else "mode dword [0x77cd30] parse FAILED")
    bank_ok = _probe_tick_object(session, S, "state+0xf6c", screen=False)
    if not bank_ok:
        bank_ok = _scan_tick_candidates(session, P, S, pg_word)
    out.append(f"VERDICT-BANK {'CONSISTENT' if bank_ok else 'INCONSISTENT'} "
               f"chain=direct-tick")
    return consistent or bank_ok


def _ptr_like(word: int) -> bool:
    """Heap-pointer shape for scan candidates (aligned, mapped range)."""
    return 0x10000 <= word < 0x80000000 and word % 4 == 0


def _probe_base(session: AttachSession, base: int, label: str) -> None:
    out = session.summary
    pair = session.read(base + 0x518)
    if not pair or len(pair) < 2 or pair[0] == 0:
        out.append(f"probe {label} base={base:#x} bank/player={pair} skip")
        return
    bank, player = pair[0], pair[1]
    sel_vals = session.read(bank + 0x134)
    sel = sel_vals[0] if sel_vals else None
    page = None
    if player:
        page_vals = session.read(player + 0x160)
        page = page_vals[1] if page_vals and len(page_vals) >= 2 else None
    consistent = sel is not None and page is not None and page > 0 \
        and sel == page - 1
    out.append(f"probe {label} base={base:#x} bank={bank:#x} "
               f"player={player:#x} sel={sel} page={page} "
               f"{'CANDIDATE-CONSISTENT' if consistent else 'candidate'}")


def tutorial_scan_cycle(session: AttachSession) -> bool:
    """Exploratory chain hunt (attempt 2): the pinned tutorial chain
    read bank/player (0,0) with the tutorial screen up and its guard
    passed, so [P+0xf6c] is not the tutorial state object (or not
    only it). Dump the state neighbourhood and the P+0xf50 slot
    array, then probe every pointer-shaped word's +0x518 bank pair
    in the same stop. Returns True when any candidate is consistent.
    """
    out = session.summary
    p_vals = session.read(0x762B44)
    P = p_vals[0] if p_vals else None
    out.append(f"[0x762b44] P={P:#x}" if P else "[0x762b44] parse FAILED")
    if not P:
        return False
    s_vals = session.read(P + 0xF6C)
    S = s_vals[0] if s_vals else None
    out.append(f"[P+0xf6c] state={S:#x}" if S else "[P+0xf6c] parse FAILED")
    if not S:
        return False
    _probe_base(session, S, "state+0xf6c")
    state_dump = session.read(S + 0x500, count_words=24)
    out.append(f"x/24x state+0x500={state_dump}")
    slot_dump = session.read(P + 0xF50, count_words=24)
    out.append(f"x/24x P+0xf50={slot_dump}")
    candidates: list[int] = []
    for source in (state_dump or [], slot_dump or []):
        for word in source:
            if _ptr_like(word) and word not in candidates:
                candidates.append(word)
    q_vals = session.read(S + 0x230)
    if q_vals and _ptr_like(q_vals[0]) and q_vals[0] not in candidates:
        candidates.append(q_vals[0])
        out.append(f"[state+0x230] follow={q_vals[0]:#x}")
    found = False
    for base in candidates[:24]:
        before = len(out)
        _probe_base(session, base, "cand")
        if any("CANDIDATE-CONSISTENT" in line for line in out[before:]):
            found = True
    out.append(f"VERDICT {'SCAN-FOUND' if found else 'SCAN-NONE'} "
               f"candidates={[hex(c) for c in candidates[:24]]}")
    return found


def _as_float(word: int) -> float:
    return struct.unpack("<f", struct.pack("<I", word & 0xFFFFFFFF))[0]


def bp_cycle(session: AttachSession) -> bool:
    """Wider 0x77ee50 cluster plus the right mirror; True if parsed."""
    out = session.summary
    cluster = session.read(0x77EE50, count_words=8)
    out.append(f"cluster x/8x 0x77ee50 words(50..6c)={cluster}")
    bp_l = cluster[7] if cluster and len(cluster) >= 8 else None
    direct = session.read(0x77EE6C)
    direct_word = direct[0] if direct else None
    out.append(f"BP_L 0x77ee6c direct={direct_word:#x} "
               f"cluster_word7={bp_l:#x} match={direct_word == bp_l}"
               if direct_word is not None and bp_l is not None
               else f"BP_L direct={direct} cluster={cluster}")
    if bp_l is not None:
        out.append(f"BP_L u32={bp_l} f32={_as_float(bp_l):.6g}")
    right = session.read(0x791C7C)
    bp_r = right[0] if right else None
    out.append(f"BP_R 0x791c7c={right} u32={bp_r} "
               f"f32={_as_float(bp_r):.6g}" if bp_r is not None
               else f"BP_R 0x791c7c={right}")
    # The BP transition witness is a nonzero BP word itself (left
    # 0x77ee6c or right 0x791c7c), cross-checked direct-vs-cluster.
    # Other cluster words move for unrelated reasons (0x77ee50 tracks
    # the life value during Playing), so they are reported, not
    # counted as a BP transition.
    cluster_nonzero = [(hex(0x77EE50 + 4 * i), w)
                       for i, w in enumerate(cluster or []) if w != 0]
    bp_nonzero = bool(bp_l) or bool(bp_r)
    out.append(f"VERDICT {'BP-NONZERO' if bp_nonzero else 'BP-ZERO'} "
               f"bp_l={bp_l} bp_r={bp_r} "
               f"cluster_nonzero={cluster_nonzero}")
    return cluster is not None and direct is not None and right is not None


def clock_cycle(session: AttachSession, label: str) -> bool:
    """Song-start word chain for one stopped cycle.

    Chain (statics, docs/di-interposer.md latch trace plus the
    2026-12-12 clock-compare pulls): the handoff FUN_004db6e0 in
    NORMAL mode calls the song starter with ECX = [state+0x620];
    that object's embedded subobject at +0x134 is the dispatcher
    object G, whose +0xa14 sink and +0x824 back-pointer the
    starter installs and whose +0x834 word the starter stamps
    with timeGetTime() (dispatcher FUN_00575d70 re-latches it
    2000 ms later, clearing the +0x840 lead-in flag). Returns
    True when every read parsed; the phase verdict is reported
    either way (a Waiting cycle is expected PRESTART).
    """
    out = session.summary

    def first(addr: int, name: str) -> int | None:
        vals = session.read(addr)
        node = vals[0] if vals else None
        out.append(f"{label} {name} [{addr:#x}] = {node:#x}"
                   if node is not None
                   else f"{label} {name} [{addr:#x}] parse FAILED")
        return node

    P = first(0x762B44, "[0x762b44] P")
    if not P:
        out.append(f"{label} VERDICT CLOCK-INVALID reason=P zero")
        return False
    S = first(P + 0xF6C, "[P+0xf6c] state")
    if not S:
        out.append(f"{label} VERDICT CLOCK-INVALID reason=state zero")
        return False
    o_vals = session.read(S + 0x620)
    O = o_vals[0] if o_vals else None
    o2_vals = session.read(S + 0x6D8)
    O2 = o2_vals[0] if o2_vals else None
    out.append(f"{label} [S+0x620] O={O:#x} [S+0x6d8] cand2={O2:#x}"
               if O is not None and O2 is not None
               else f"{label} O reads O={o_vals} cand2={o2_vals}")
    if not O:
        out.append(f"{label} VERDICT CLOCK-INVALID reason=O zero")
        return False
    G = O + 0x134
    cluster = session.read(G + 0x820, count_words=12)
    sink_vals = session.read(G + 0xA14)
    if not cluster or len(cluster) < 12 or not sink_vals:
        out.append(f"{label} VERDICT CLOCK-INVALID reason=cluster "
                   f"parse FAILED cluster={cluster} sink={sink_vals}")
        return False
    backptr, play, start, lead = (cluster[1], cluster[2],
                                  cluster[5], cluster[8])
    match = backptr == O
    sink = sink_vals[0]
    out.append(f"{label} G={G:#x} backptr[G+0x824]={backptr:#x} "
               f"match={match} sink[G+0xa14]={sink:#x} "
               f"play[G+0x828]={play} start[G+0x834]={start}({start:#x}) "
               f"lead[G+0x840]={lead}")
    if play == 2 and lead != 0:
        phase = "STARTER"  # +0x834 is the starter stamp, not yet latched
    elif play == 2:
        phase = "LATCHED"  # +0x834 is the latched reading
    else:
        phase = "PRESTART"
    out.append(f"{label} VERDICT CLOCK-{phase} "
               f"chain={'MATCH' if match else 'MISMATCH'} start834={start}")
    return True


def _clock_attach(args: argparse.Namespace, env: dict, wpid: int,
                  label: str) -> bool:
    log_path = args.out_dir / f"stopped-reads-clock-{label}.log"
    print(f"controller: clock cycle {label} mono_ns="
          f"{time.monotonic_ns()}", flush=True)
    with AttachSession(wpid, log_path, env) as session:
        done = clock_cycle(session, label) if session.ok else False
        summary = "\n".join(session.summary)
    print(summary, flush=True)
    reads_log = args.out_dir / "stopped-reads.log"
    with open(reads_log, "a", encoding="utf-8") as handle:
        handle.write(f"cycle label={label} mode=clock "
                     f"mono_ns={time.monotonic_ns()}\n{summary}\n\n")
    return bool(session.ok and done)


def queue_cycle(session: AttachSession) -> bool:
    """Send-queue words at the first 4014 (virtual-send statics).

    Session global [0x76835c] (sole writer the CNetHandler ctor);
    manager = session+8 is the embedded JNetTCPManager whose
    vtable at +0 must be 0x64cf8c and whose socket-object word at
    +0xc binds session+0x4110 (the embedded JTCPSocket; flush
    FUN_00554fa0 sends through its slot +0xc, error 10035
    (0x2733) keeps the remainder with no retry in the call).
    Remaining bytes live at manager+0x8c, the sent offset at
    +0x90 (zeroed when a message is dequeued, then accumulated
    by each send in that flush; a fully sent message therefore
    reads remaining 0 with sent == its length). The send queue
    is embedded at manager+0x1c: the flush passes ECX =
    manager+0x1c by address arithmetic to the queue helpers
    (empty test FUN_00553070, dequeue FUN_00553180), and the
    ring push increments the count word at queue+0x10, i.e. at
    manager+0x2c. That word is read directly; the word stored
    at manager+0x1c itself is queue word 0, never a pointer to
    dereference (the queue1 boot read [word0+0x10] and got exe
    bytes; see docs/captures/783596-rig-legs.md queue follow-up).
    Verdicts: QUEUE-REMAINDER (remaining nonzero: a flush sent
    only an old remainder and queued bytes wait for the next
    flush / FD_WRITE wake), QUEUE-EMPTY (remaining and count
    zero: no deferral at this stop), QUEUE-QUEUED (no remainder
    in flight but messages still queued), QUEUE-INVALID (parse
    or validator failure; the raw words are still reported).
    A best-effort clock-anchor chain read follows in the same
    stop; it prices this boot's starter gap offline and never
    changes the queue verdict or the return value.
    """
    out = session.summary

    def first(addr: int, label: str) -> int | None:
        vals = session.read(addr)
        node = vals[0] if vals else None
        out.append(f"{label} [{addr:#x}] = {node:#x} words={vals}"
                   if node is not None
                   else f"{label} [{addr:#x}] parse FAILED vals={vals}")
        return node

    sess = first(0x76835C, "session [0x76835c]")
    if not sess:
        out.append("VERDICT QUEUE-INVALID reason=session zero")
        return False
    manager = sess + 8
    vtable = first(manager, "manager vtable *(session+8)")
    sock_obj = first(manager + 0xC, "[manager+0xc] socket object")
    pair = session.read(manager + 0x8C)
    remaining = pair[0] if pair and len(pair) >= 1 else None
    sent = pair[1] if pair and len(pair) >= 2 else None
    out.append(f"manager={manager:#x} remaining[manager+0x8c]="
               f"{remaining} sent[manager+0x90]={sent} pair={pair}")
    # Embedded queue: base = manager+0x1c by address, count at
    # base+0x10 = manager+0x2c. Do not dereference [manager+0x1c].
    queue_base = manager + 0x1C
    first(queue_base, "queue word0 [manager+0x1c] (not a pointer)")
    count_vals = session.read(queue_base + 0x10)
    count = count_vals[0] if count_vals else None
    out.append(f"queue_base={queue_base:#x} embedded at manager+0x1c "
               f"count[manager+0x2c]={count} words={count_vals}")
    vtable_ok = vtable == 0x64CF8C
    sock_ok = sock_obj == sess + 0x4110
    out.append(f"validators vtable={vtable:#x} expect=0x64cf8c "
               f"ok={vtable_ok} socket_obj={sock_obj:#x} "
               f"expect={sess + 0x4110:#x} ok={sock_ok}"
               if vtable is not None and sock_obj is not None
               else f"validators vtable={vtable} socket_obj={sock_obj}")
    # Best-effort starter anchor in the same stop (pure reads);
    # reported only, never folded into the queue return value.
    clock_cycle(session, "first4014-anchor")
    parsed = remaining is not None and sent is not None \
        and count is not None
    if not parsed:
        out.append(f"VERDICT QUEUE-INVALID reason=parse FAILED "
                   f"remaining={remaining} sent={sent} count={count}")
        return False
    if not vtable_ok or not sock_ok:
        out.append(f"VERDICT QUEUE-INVALID reason=validator "
                   f"vtable_ok={vtable_ok} socket_ok={sock_ok} "
                   f"remaining={remaining} sent={sent} count={count}")
        return False
    if remaining != 0:
        verdict = "QUEUE-REMAINDER"
    elif count == 0:
        verdict = "QUEUE-EMPTY"
    else:
        verdict = "QUEUE-QUEUED"
    out.append(f"VERDICT {verdict} remaining={remaining} "
               f"sent={sent} count={count}")
    return True


def _byte_at(word: int, addr: int) -> int:
    """Byte of a little-endian dword at an absolute byte address."""
    return (word >> (8 * (addr & 3))) & 0xFF


def arms_cycle(session: AttachSession) -> bool:
    """Consumer forward arms at the first 4014 (discard-branch statics).

    Gate bytes (consumer FUN_004e15f0, file 0xe15f0): a press
    (kind 1) reaches the forward FUN_005714b0 only when the byte
    at 0x77cd33 is 5 or 6 and (byte 0x7789e6 == 0, or byte
    0x7789e6 == 1 with byte 0x77ee86 != 3); a release forwards
    unconditionally. Each gate byte is read through the aligned
    dword holding it (0x77cd30 / 0x7789e4 / 0x77ee84) and every
    byte of those dwords is reported. The forward loads ECX =
    [state+0x620] and adds 0x134 before the ring producer, so
    the ring lives on G = O+0x134: slots at G+0 (8 bytes each),
    head at G+0x400, tail at G+0x404, edge flags as u16 at
    G+0x408 + lane*2 (init 1; a key-down consumes toward 0, a
    key-up toward 1). The input device object D is
    [manager+0x58] with manager = [0x768124] (the CInputManager
    ctor stores its this there; vtable 0x64cd40 validator);
    its mode word at D+0x30 is set to 6 by the manager init
    (FUN_00545dd0 -> setter FUN_00542770), its runtime flags
    at D+0x7c take 0x8300 in Playing, and its scancode table
    sits at D+0x344. Verdicts: ARMS-ON (press forwardable,
    input mode 6, every edge flag 1), ARMS-OFF (any sub-arm
    off, named), ARMS-INVALID (parse/validator failure).
    """
    out = session.summary

    def first(addr: int, label: str) -> int | None:
        vals = session.read(addr)
        node = vals[0] if vals else None
        out.append(f"{label} [{addr:#x}] = {node:#x} words={vals}"
                   if node is not None
                   else f"{label} [{addr:#x}] parse FAILED vals={vals}")
        return node

    def word(addr: int, label: str) -> int | None:
        vals = session.read(addr)
        node = vals[0] if vals else None
        out.append(f"{label} [{addr:#x}] = {node:#010x} words={vals}"
                   if node is not None
                   else f"{label} [{addr:#x}] parse FAILED vals={vals}")
        return node

    # Gate bytes through their aligned dwords.
    mode_word = word(0x77CD30, "consumer mode dword (byte 0x77cd33)")
    arm_word = word(0x7789E4, "arm dword (byte 0x7789e6)")
    ee_word = word(0x77EE84, "mode-arm dword (byte 0x77ee86)")
    mode_byte = _byte_at(mode_word, 0x77CD33) if mode_word is not None else None
    arm_e6 = _byte_at(arm_word, 0x7789E6) if arm_word is not None else None
    arm_ee86 = _byte_at(ee_word, 0x77EE86) if ee_word is not None else None
    if arm_word is not None:
        out.append("arm bytes 0x7789e4..e7="
                   + ",".join(f"{_byte_at(arm_word, 0x7789E4 + i)}"
                               for i in range(4)))
    if ee_word is not None:
        out.append("ee bytes 0x77ee84..87="
                   + ",".join(f"{_byte_at(ee_word, 0x77EE84 + i)}"
                              for i in range(4)))
    out.append(f"gate_bytes mode33={mode_byte} arm_e6={arm_e6} "
               f"arm_ee86={arm_ee86}")

    # Dispatcher chain (clock validators) and the ring on G.
    P = first(0x762B44, "[0x762b44] P")
    S = first(P + 0xF6C, "[P+0xf6c] state S") if P else None
    O = first(S + 0x620, "[S+0x620] song object O") if S else None
    cluster = sink = None
    G = O + 0x134 if O else None
    if G:
        cluster = session.read(G + 0x820, count_words=12)
        sink_vals = session.read(G + 0xA14)
        sink = sink_vals[0] if sink_vals else None
    ring = session.read(G + 0x400, count_words=8) if G else None
    slots = session.read(G, count_words=4) if G else None
    head = tail = None
    lanes: list[int] | None = None
    if ring and len(ring) >= 8:
        head, tail = ring[0], ring[1]
        lanes = [((ring[2 + i // 2] >> (16 * (i % 2))) & 0xFFFF)
                 for i in range(7)]
    out.append(f"G={G:#x} cluster[G+0x820..]={cluster} sink[G+0xa14]="
               f"{sink:#x}" if sink is not None else
               f"G={G} cluster={cluster} sink={sink}")
    out.append(f"ring[G+0x400] head={head} tail={tail} "
               f"edge_u16_lanes={lanes} words={ring}")
    out.append(f"ring slots[G+0] first2={slots}")
    backptr = cluster[1] if cluster and len(cluster) >= 12 else None
    play = cluster[2] if cluster and len(cluster) >= 12 else None
    start834 = cluster[5] if cluster and len(cluster) >= 12 else None
    lead = cluster[8] if cluster and len(cluster) >= 12 else None
    out.append(f"clock chain backptr={backptr:#x} match={backptr == O} "
               f"play={play} start834={start834} lead={lead}"
               if backptr is not None else
               f"clock chain cluster={cluster}")

    # Consumer queue count (supplementary; loop head is [S+0x34]).
    queue_count = None
    if S:
        Q = first(S + 0x34, "consumer queue [S+0x34]")
        if Q:
            queue_count = first(Q + 0xC, "queue count [Q+0xc]")
    out.append(f"consumer_queue_count={queue_count}")

    # Input manager / device object and its +0x30 mode word.
    mgr_vtable = dev_mode = dev_flags = dev_map = None
    dev_table: list[int] | None = None
    M = first(0x768124, "input manager [0x768124]")
    D = first(M + 0x58, "input device [manager+0x58]") if M else None
    if M:
        mgr_vtable = first(M, "manager vtable *(manager)")
    if D:
        dev_head = session.read(D + 0x2C)
        dev_mode = dev_head[1] if dev_head and len(dev_head) >= 2 else None
        out.append(f"D={D:#x} [D+0x2c]={dev_head} mode[D+0x30]="
                   f"{dev_mode}")
        dev_flags_vals = session.read(D + 0x7C)
        dev_flags = dev_flags_vals[0] if dev_flags_vals else None
        dev_map = dev_flags_vals[2] if dev_flags_vals \
            and len(dev_flags_vals) >= 3 else None
        out.append(f"flags[D+0x7c]={dev_flags:#x} "
                   f"map[D+0x84]={dev_map:#x} words={dev_flags_vals}"
                   if dev_flags is not None and dev_map is not None
                   else f"flags/map reads={dev_flags_vals}")
        table_vals = session.read(D + 0x344)
        if table_vals:
            dev_table = [_byte_at(w, D + 0x344 + 4 * wi + bi)
                         for wi, w in enumerate(table_vals[:2])
                         for bi in range(4)]
        out.append(f"scancode table[D+0x344] bytes={dev_table} "
                   f"words={table_vals}")

    press_ok = mode_byte in (5, 6) and (
        arm_e6 == 0 or (arm_e6 == 1 and arm_ee86 != 3)) \
        if None not in (mode_byte, arm_e6, arm_ee86) else None
    input_ok = dev_mode == 6 if dev_mode is not None else None
    edges_ok = lanes is not None and all(v == 1 for v in lanes)
    parsed = None not in (mode_word, arm_word, ee_word, P, S, O,
                          cluster, sink, ring, slots, M, D, dev_mode,
                          dev_flags, dev_map) and lanes is not None
    chain_ok = backptr == O and sink == 0x56E170 and play == 2
    mgr_ok = mgr_vtable == 0x64CD40
    out.append(f"sub_arms press_forwardable={press_ok} "
               f"mode_byte={mode_byte} arm_e6={arm_e6} "
               f"arm_ee86={arm_ee86} input_mode6={input_ok} "
               f"edges_init1={edges_ok} lanes={lanes} "
               f"ring_empty={head == tail} head={head} tail={tail} "
               f"chain_ok={chain_ok} manager_vtable_ok={mgr_ok}")
    if not parsed:
        out.append(f"VERDICT ARMS-INVALID reason=parse FAILED "
                   f"mode_byte={mode_byte} arm_e6={arm_e6} "
                   f"arm_ee86={arm_ee86} dev_mode={dev_mode} "
                   f"lanes={lanes}")
        return False
    if not chain_ok or not mgr_ok:
        out.append(f"VERDICT ARMS-INVALID reason=validator "
                   f"chain_ok={chain_ok} manager_vtable_ok={mgr_ok} "
                   f"backptr={backptr} sink={sink} play={play} "
                   f"mgr_vtable={mgr_vtable}")
        return False
    verdict = "ARMS-ON" if (press_ok and input_ok and edges_ok) \
        else "ARMS-OFF"
    out.append(f"VERDICT {verdict} press_forwardable={press_ok} "
               f"input_mode6={input_ok} edges_init1={edges_ok} "
               f"mode_byte={mode_byte} arm_e6={arm_e6} "
               f"arm_ee86={arm_ee86} dev_mode={dev_mode} "
               f"lanes={lanes} head={head} tail={tail}")
    return True


def decode_ring_slots(words: list[int], start834: int) -> list[tuple[int, int, int, int]]:
    """Plausible ring events (index, lane, pressed, dt_ms) from slots.

    Ring producer FUN_00579b80 (file 0x179b80) writes 8-byte events
    {u16 lane, s16 pressed, u32 time} at G+slot*8 and advances tail
    at G+0x404; pop FUN_00579c90 reads at head G+0x400 and advances
    it. Slots keep their last written words after a pop, so decoded
    stamps (time - start834, unsigned) survive consumption. A slot
    counts as an event only with lane < 7, pressed in {0, 1} and a
    dt inside the song window; the pre-write filler pattern
    (0x29a7a7a7 words, arms2 boot) fails the lane test.
    """
    events: list[tuple[int, int, int, int]] = []
    for idx in range(min(128, len(words) // 2)):
        w0, w1 = words[2 * idx], words[2 * idx + 1]
        lane = w0 & 0xFFFF
        pressed = (w0 >> 16) & 0xFFFF
        if pressed >= 0x8000:
            pressed -= 0x10000
        dt = (w1 - start834) & 0xFFFFFFFF
        if lane < 7 and pressed in (0, 1) and dt < 120000:
            events.append((idx, lane, pressed, dt))
    return events


def judge_cycle(session: AttachSession) -> bool:
    """Judge-side words around the first chart heads (one stop).

    Chain as in arms_cycle (P -> S -> O, G = O+0x134, validators
    back-pointer == O, sink at G+0xa14 == 0x56e170). Reads the
    latched song-start word at G+0x834 with play at G+0x828 and
    lead-in at G+0x840 (cluster at G+0x820), the mode-0 judge
    selector at G+0xa18 (FUN_00575c20 calls the keydown judge
    FUN_00576540 only when it is 0), the armed-record pointers at
    G+0x864 + lane*4 (the judge fast arm for releases), gate bytes,
    ring head/tail/edge flags and all 128 slots decoded against
    +0x834, the consumer queue count at [[S+0x34]+0xc], the send
    queue count at manager+0x2c with remaining/sent at
    manager+0x8c/+0x90 (manager = [0x76835c] + 8), the input
    device mode word, the stats cluster at 0x77ee50 (word 2 is
    the Bonus/long-note word at 0x77ee58, word 4 the score word
    at 0x77ee60; 4014 builder FUN_004dd460 writes those globals
    as its trailing u32s), the combo-helper mode-byte candidate
    at G+0x3673 (score sub-object at G+0x1820 plus 0x1853: the
    +10 tick exemption gate of FUN_00541620, docs/gameplay.md
    B46) with the hold accumulator candidate at G+0x3978
    (sub-object +0x2158), and a same-stop map sub-read via
    map_cycle (reported only, never folded into the ring
    verdict, so a no-map-stop boot prices MAP-OK here instead
    of at the first 4014). Verdicts: JUDGE-RING-NEVER (no plausible
    event ever written), JUDGE-RING-QUEUED (events written, head
    behind tail at the stop), JUDGE-RING-CONSUMED (events written,
    head == tail), JUDGE-INVALID (parse/validator failure).
    """
    out = session.summary

    def first(addr: int, label: str) -> int | None:
        vals = session.read(addr)
        node = vals[0] if vals else None
        out.append(f"{label} [{addr:#x}] = {node:#x} words={vals}"
                   if node is not None
                   else f"{label} [{addr:#x}] parse FAILED vals={vals}")
        return node

    def word(addr: int, label: str) -> int | None:
        vals = session.read(addr)
        node = vals[0] if vals else None
        out.append(f"{label} [{addr:#x}] = {node:#010x} words={vals}"
                   if node is not None
                   else f"{label} [{addr:#x}] parse FAILED vals={vals}")
        return node

    mode_word = word(0x77CD30, "consumer mode dword (byte 0x77cd33)")
    arm_word = word(0x7789E4, "arm dword (byte 0x7789e6)")
    ee_word = word(0x77EE84, "mode-arm dword (byte 0x77ee86)")
    mode_byte = _byte_at(mode_word, 0x77CD33) if mode_word is not None else None
    arm_e6 = _byte_at(arm_word, 0x7789E6) if arm_word is not None else None
    arm_ee86 = _byte_at(ee_word, 0x77EE86) if ee_word is not None else None
    out.append(f"gate_bytes mode33={mode_byte} arm_e6={arm_e6} "
               f"arm_ee86={arm_ee86}")

    P = first(0x762B44, "[0x762b44] P")
    S = first(P + 0xF6C, "[P+0xf6c] state S") if P else None
    O = first(S + 0x620, "[S+0x620] song object O") if S else None
    cluster = sink = selector = armed = None
    G = O + 0x134 if O else None
    if G:
        cluster = session.read(G + 0x820, count_words=12)
        sink_vals = session.read(G + 0xA14)
        sink = sink_vals[0] if sink_vals else None
        sel_vals = session.read(G + 0xA18)
        selector = sel_vals[0] if sel_vals else None
        armed = session.read(G + 0x864, count_words=7)
    ring = session.read(G + 0x400, count_words=8) if G else None
    slot_words = session.read(G, count_words=256) if G else None
    head = tail = None
    lanes: list[int] | None = None
    if ring and len(ring) >= 8:
        head, tail = ring[0], ring[1]
        lanes = [((ring[2 + i // 2] >> (16 * (i % 2))) & 0xFFFF)
                 for i in range(7)]
    backptr = cluster[1] if cluster and len(cluster) >= 12 else None
    play = cluster[2] if cluster and len(cluster) >= 12 else None
    start834 = cluster[5] if cluster and len(cluster) >= 12 else None
    lead = cluster[8] if cluster and len(cluster) >= 12 else None
    out.append(f"G={G:#x} cluster[G+0x820..]={cluster} sink[G+0xa14]={sink} "
               f"judge_selector[G+0xa18]={selector} armed[G+0x864]={armed}"
               if sink is not None else
               f"G={G} cluster={cluster} sink={sink} selector={selector}")
    out.append(f"judge_side play[G+0x828]={play} start834[G+0x834]={start834} "
               f"({start834:#x})" if start834 is not None else
               f"judge_side play={play} start834={start834}")
    out.append(f"judge_side lead[G+0x840]={lead} "
               f"backptr[G+0x824]={backptr:#x} match={backptr == O}"
               if backptr is not None else
               f"judge_side lead={lead} backptr={backptr}")
    out.append(f"ring[G+0x400] head={head} tail={tail} "
               f"edge_u16_lanes={lanes} words={ring}")
    events = decode_ring_slots(slot_words, start834) \
        if slot_words and start834 is not None else []
    queued = []
    if head is not None and tail is not None and head != tail:
        queued = [(head + i) % 128 for i in range((tail - head) % 128)]
    out.append(f"ring_events plausible={len(events)} "
               f"events(idx,lane,pressed,dt)={events} queued_idx={queued}")

    queue_count = None
    if S:
        Q = first(S + 0x34, "consumer queue [S+0x34]")
        if Q:
            qc = session.read(Q + 0xC)
            queue_count = qc[0] if qc else None
            out.append(f"consumer_queue_count={queue_count} words={qc}")
    send_count = remaining = sent = None
    sess = first(0x76835C, "session [0x76835c]")
    if sess:
        manager = sess + 8
        pair = session.read(manager + 0x8C)
        remaining = pair[0] if pair and len(pair) >= 1 else None
        sent = pair[1] if pair and len(pair) >= 2 else None
        count_vals = session.read(manager + 0x2C)
        send_count = count_vals[0] if count_vals else None
        out.append(f"send_queue manager={manager:#x} "
                   f"remaining[manager+0x8c]={remaining} "
                   f"sent[manager+0x90]={sent} "
                   f"count[manager+0x2c]={send_count} pair={pair}")
    dev_mode = dev_flags = None
    M = first(0x768124, "input manager [0x768124]")
    D = first(M + 0x58, "input device [manager+0x58]") if M else None
    if D:
        dev_head = session.read(D + 0x2C)
        dev_mode = dev_head[1] if dev_head and len(dev_head) >= 2 else None
        flags_vals = session.read(D + 0x7C)
        dev_flags = flags_vals[0] if flags_vals else None
        out.append(f"input D={D:#x} mode[D+0x30]={dev_mode} "
                   f"flags[D+0x7c]={dev_flags} words={flags_vals}")
    # Stats cluster: the 4014 builder (FUN_004dd460) appends
    # DAT_0077ee80, DAT_0077ee60 (score), DAT_0077ee58 (long-note
    # Bonus) after kind/value/seq, so word 4 at 0x77ee60 is the
    # running score and word 2 at 0x77ee58 the Bonus. Reported
    # in the verdict line; a missing cluster reads as None.
    stats = session.read(0x77EE50, count_words=8)
    bonus = stats[2] if stats and len(stats) >= 3 else None
    score_word = stats[4] if stats and len(stats) >= 5 else None
    out.append(f"bonus_word[0x77ee58]={bonus} "
               f"score_word[0x77ee60]={score_word} "
               f"stats_cluster[0x77ee50]={stats}")
    # Combo-helper mode byte: FUN_00541620 runs on the score
    # sub-object at game+0x1820, adds +10 to the hold accumulator
    # (sub-object +0x2158) only when its mode byte at sub-object
    # +0x1853 is not 6 (files 0x14162a-0x141659), and always adds
    # +1 combo. Against this stop's game base G the byte sits at
    # G+0x3673 and the accumulator at G+0x3978. Best-effort like
    # the stats cluster: reported in the verdict line, never
    # folded into the ring verdict, so a zero Bonus with a real
    # hold separates a hold break from the mode-6 exemption.
    hold_mode = hold_acc = None
    if G:
        mode_vals = session.read(G + 0x3670)
        hold_mode = _byte_at(mode_vals[0], G + 0x3673) \
            if mode_vals else None
        acc_vals = session.read(G + 0x3978)
        hold_acc = acc_vals[0] if acc_vals else None
        out.append(f"hold_mode_byte[G+0x3673]={hold_mode} "
                   f"hold_acc[G+0x3978]={hold_acc} "
                   f"mode_word[G+0x3670]={mode_vals} acc={acc_vals}")
    # Same-stop map sub-read (map_cycle lines carry their own
    # MAP-OK/DROP/INVALID verdict). Best-effort only: a map
    # parse failure must not override the ring verdict.
    map_parsed = map_cycle(session)
    out.append(f"judge_map_subread parsed={map_parsed}")
    parsed = None not in (mode_word, arm_word, ee_word, P, S, O, cluster,
                          sink, selector, ring, slot_words, head, tail) \
        and lanes is not None and start834 is not None
    chain_ok = backptr == O and sink == 0x56E170 and play == 2
    if not parsed or not chain_ok:
        out.append(f"VERDICT JUDGE-INVALID parsed={parsed} "
                   f"chain_ok={chain_ok} backptr={backptr} sink={sink} "
                   f"play={play} start834={start834} head={head} tail={tail}")
        return False
    if not events:
        verdict = "JUDGE-RING-NEVER"
    elif head != tail:
        verdict = "JUDGE-RING-QUEUED"
    else:
        verdict = "JUDGE-RING-CONSUMED"
    out.append(f"VERDICT {verdict} judge_selector_a18={selector} "
               f"consumer_count={queue_count} send_count_manager2c={send_count} "
               f"remaining={remaining} sent={sent} dev_mode={dev_mode} "
               f"dev_flags={dev_flags} mode33={mode_byte} arm_e6={arm_e6} "
               f"arm_ee86={arm_ee86} play={play} lead={lead} start834={start834} "
               f"head={head} tail={tail} edges={lanes} "
               f"plausible={len(events)} events={events} queued_idx={queued} "
               f"bonus_word={bonus} score_word={score_word} armed={armed} "
               f"hold_mode_byte_3673={hold_mode} hold_acc_3978={hold_acc}")
    return True


LANE_DIKS = [0x1F, 0x20, 0x21, 0x39, 0x24, 0x25, 0x26]
MAP_BASE = 0x67EBB0


def _bytes_from(words: list[int], base: int, count: int) -> list[int]:
    out: list[int] = []
    for wi, w in enumerate(words):
        for bi in range(4):
            if len(out) < count:
                out.append(_byte_at(w, base + 4 * wi + bi))
    return out


def map_cycle(session: AttachSession) -> bool:
    """Map-table stopped read at the first 4014 (loader statics).

    Key loader FUN_00543290 (file 0x143290) zeroes the 0x25-byte
    table at device +0x344, fills slots 1-7 from Option.ini
    KEY_1..KEY_7 (defaults DIK 1f 20 21 39 24 25 26), writes the
    fixed tail slots and rebuilds the global 128-byte map at
    0x67ebb0: a DIK in slots 1-7 maps to its slot index, every
    other DIK maps to 0. The input thread FUN_00544ca0 (file
    0x144ca0) mapped branch drops a record whose map byte at
    [D+0x84]+dwOfs is 0 and edge-gates survivors on the dword at
    D+0x188 + idx*4 (press posts only from stored 0, release
    only from stored nonzero). Reads here: full table, the
    seven lane map bytes (plus every nonzero map entry), and
    the edge words for idx 1-7, with the manager vtable
    (0x64cd40), device mode word (+0x30, expect 6), flags
    (+0x7c, expect 0x8300 in Playing) and map pointer (+0x84,
    expect 0x67ebb0) as validators. At the first-4014 stop the
    feed epoch is still ahead, so the edge words are expected
    at their cleared zero value; they are reported, not gated.
    """
    out = session.summary

    def first(addr: int, label: str) -> int | None:
        vals = session.read(addr)
        node = vals[0] if vals else None
        out.append(f"{label} [{addr:#x}] = {node:#x} words={vals}"
                   if node is not None
                   else f"{label} [{addr:#x}] parse FAILED vals={vals}")
        return node

    M = first(0x768124, "input manager [0x768124]")
    D = first(M + 0x58, "input device [manager+0x58]") if M else None
    mgr_vtable = first(M, "manager vtable *(manager)") if M else None
    dev_mode = dev_flags = dev_map = None
    table: list[int] | None = None
    table_words: list[int] | None = None
    map_bytes: list[int] | None = None
    map_words: list[int] | None = None
    edges: list[int] | None = None
    if D:
        dev_head = session.read(D + 0x2C)
        dev_mode = dev_head[1] if dev_head and len(dev_head) >= 2 else None
        out.append(f"D={D:#x} [D+0x2c]={dev_head} mode[D+0x30]={dev_mode}")
        flags_vals = session.read(D + 0x7C)
        dev_flags = flags_vals[0] if flags_vals else None
        dev_map = flags_vals[2] if flags_vals and len(flags_vals) >= 3 else None
        out.append(f"flags[D+0x7c]={dev_flags:#x} "
                   f"map[D+0x84]={dev_map:#x} words={flags_vals}"
                   if dev_flags is not None and dev_map is not None
                   else f"flags/map reads={flags_vals}")
        table_words = session.read(D + 0x344, count_words=10)
        if table_words:
            table = _bytes_from(table_words, D + 0x344, 0x25)
        out.append(f"table[D+0x344] bytes0x25={table} words={table_words}")
        edge_words = session.read(D + 0x188, count_words=8)
        edges = edge_words[1:8] if edge_words and len(edge_words) >= 8 else None
        out.append(f"edge_state[D+0x188+idx*4] idx0..7={edge_words} "
                   f"idx1..7={edges}")
    # Free witness in the same stop: the global key-mode byte at
    # 0x7789e4 (the guest 3003 handler FUN_0055cad0 writes the wire
    # key byte there; song-load dispatch branches on it, 0 = 3-key
    # loader, 2 = 7-key loader). Reported only; the MAP verdict
    # stays keyed on the lane map bytes.
    key_mode_words = session.read(0x7789E4)
    key_mode_byte = (_byte_at(key_mode_words[0], 0x7789E4)
                     if key_mode_words else None)
    out.append(f"key_mode_byte [0x7789e4]={key_mode_byte} "
               f"words={key_mode_words}")
    map_words = session.read(MAP_BASE, count_words=16)
    if map_words:
        map_bytes = _bytes_from(map_words, MAP_BASE, 64)
    lane_map = [map_bytes[dik] if map_bytes and dik < len(map_bytes) else None
                for dik in LANE_DIKS]
    nonzero_map = [(i, b) for i, b in enumerate(map_bytes or []) if b]
    out.append(f"map[{MAP_BASE:#x}] lane_bytes="
               f"{list(zip([hex(d) for d in LANE_DIKS], lane_map))} "
               f"nonzero_first64={nonzero_map} words={map_words}")
    slots = table[1:8] if table and len(table) >= 8 else None
    table_matches_defaults = slots == LANE_DIKS if slots is not None else None
    map_mismatches = []
    if slots is not None and map_bytes is not None:
        for idx, dik in enumerate(slots, start=1):
            got = map_bytes[dik] if dik < len(map_bytes) else None
            if got != idx:
                map_mismatches.append((idx, dik, got))
    dropped = [dik for dik, b in zip(LANE_DIKS, lane_map) if b == 0]
    out.append(f"table_slots1_7={slots} defaults_match={table_matches_defaults} "
               f"map_vs_table_mismatches={map_mismatches} "
               f"dropped_diks={[hex(d) for d in dropped]}")
    parsed = None not in (M, D, mgr_vtable, dev_mode, dev_flags, dev_map) \
        and table is not None and len(table) >= 0x25 \
        and map_bytes is not None and edges is not None
    mgr_ok = mgr_vtable == 0x64CD40
    if not parsed:
        out.append(f"VERDICT MAP-INVALID reason=parse FAILED M={M} D={D} "
                   f"mode={dev_mode} flags={dev_flags} map_ptr={dev_map} "
                   f"table={table} edges={edges} lane_map={lane_map}")
        return False
    if not mgr_ok or dev_map != MAP_BASE:
        out.append(f"VERDICT MAP-INVALID reason=validator mgr_ok={mgr_ok} "
                   f"mgr_vtable={mgr_vtable} map_ptr={dev_map:#x} "
                   f"lane_map={lane_map}")
        return False
    verdict = "MAP-DROP-THREAD" if dropped else "MAP-OK"
    out.append(f"VERDICT {verdict} lane_map={lane_map} "
               f"dropped_diks={[hex(d) for d in dropped]} "
               f"table_slots1_7={slots} table_defaults_match="
               f"{table_matches_defaults} map_mismatches={map_mismatches} "
               f"edges1_7={edges} dev_mode={dev_mode} "
               f"dev_flags={dev_flags:#x} key_mode_0x7789e4={key_mode_byte}")
    return True


FEED_WROTE_RE = re.compile(
    r"inject di-feed wrote .*?epoch_ms=(\d+) epoch_source=(\S+)")


def parse_feed_epoch(text: str) -> tuple[int, str] | None:
    """(epoch_ms, source) from the drive's di-feed wrote line."""
    match = FEED_WROTE_RE.search(text)
    if match is None:
        return None
    return int(match.group(1)), match.group(2)


CLOCK_SECOND_MARKER = "wire mash first 4014"


def default_marker(mode: str) -> str:
    """Drive-log line that arms the first attach per mode."""
    if mode in ("tutorial", "tutorial-scan"):
        return "screen=tutorial"
    if mode == "clock":
        return "screen=waiting"
    if mode in ("queue", "arms", "map"):
        return "wire mash first 4014"
    if mode == "judge":
        return "inject di-feed wrote"
    return "wire mash first 4014"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--mode",
                    choices=["tutorial", "tutorial-scan", "bp", "clock",
                             "queue", "arms", "judge", "map"],
                    required=True)
    ap.add_argument("--out-dir", type=Path, required=True)
    ap.add_argument("--drive-log", type=Path, required=True)
    ap.add_argument("--marker", default="")
    ap.add_argument("--offsets", default="")
    ap.add_argument("--marker-timeout", type=float, default=600.0)
    args = ap.parse_args()

    marker = args.marker or default_marker(args.mode)
    if args.offsets:
        offsets = [float(v) for v in args.offsets.split(",") if v]
    elif args.mode in ("tutorial", "tutorial-scan"):
        offsets = [0.0, 31.0, 62.0]
    elif args.mode in ("queue", "arms", "map"):
        offsets = [0.0]
    elif args.mode == "judge":
        # Chart milliseconds from the feed epoch (planned latch),
        # not seconds from the marker: the wrote line carries
        # epoch_ms, so a deadline at chart 8300 lands just after
        # the 7200 and 8100 heads and their 80 ms releases.
        offsets = [8300.0]
    else:
        offsets = [16.0, 20.0]

    env = os.environ.copy()
    wpid = find_wpid(env)
    print(f"controller: OTwo.exe wpid={wpid} mono_ns={time.monotonic_ns()}",
          flush=True)
    if not wpid:
        print("controller: WPID NOT FOUND", flush=True)
        return 3
    if args.mode == "clock":
        # Two attaches, no offsets: Waiting first (a parse/chain
        # failure there is the expected PRESTART baseline and must
        # not abort the decisive first-4014 cycle), then the first
        # 4014 tick. --marker overrides the first marker only.
        if wait_marker(args.drive_log, marker,
                       args.marker_timeout) is None:
            print(f"controller: MARKER {marker!r} NOT SEEN", flush=True)
            return 4
        print(f"controller: marker {marker!r} seen "
              f"mono_ns={time.monotonic_ns()}", flush=True)
        waiting_ok = _clock_attach(args, env, wpid, "waiting")
        print(f"controller: waiting cycle parsed={waiting_ok}", flush=True)
        if wait_marker(args.drive_log, CLOCK_SECOND_MARKER,
                       args.marker_timeout) is None:
            print(f"controller: MARKER {CLOCK_SECOND_MARKER!r} NOT SEEN",
                  flush=True)
            return 4
        print(f"controller: marker {CLOCK_SECOND_MARKER!r} seen "
              f"mono_ns={time.monotonic_ns()}", flush=True)
        if not _clock_attach(args, env, wpid, "first4014"):
            print("controller: clock first4014 cycle failed", flush=True)
            return 5
        print("controller: all cycles done", flush=True)
        return 0
    if args.mode == "judge":
        # Epoch-anchored deadlines: poll the drive log for the
        # di-feed wrote line, then attach at epoch+offset on the
        # unix clock (converted to a monotonic deadline at the
        # detection instant). One attach per offset; each freeze
        # is a stopped-state read only (quit detaches).
        epoch = None
        deadline = time.monotonic() + args.marker_timeout
        while time.monotonic() < deadline:
            if args.drive_log.exists():
                epoch = parse_feed_epoch(
                    args.drive_log.read_text(errors="replace"))
            if epoch is not None:
                break
            time.sleep(0.02)
        if epoch is None:
            print(f"controller: FEED WROTE LINE NOT SEEN", flush=True)
            return 4
        epoch_ms, epoch_source = epoch
        mono0 = time.monotonic()
        unix0_ms = int(time.time() * 1000)
        print(f"controller: feed epoch_ms={epoch_ms} "
              f"epoch_source={epoch_source} mono_ns={time.monotonic_ns()}",
              flush=True)
        reads_log = args.out_dir / "stopped-reads.log"
        for index, chart_ms in enumerate(offsets, start=1):
            target_mono = mono0 + (epoch_ms + chart_ms - unix0_ms) / 1000.0
            wait_s = target_mono - time.monotonic()
            if wait_s > 0:
                time.sleep(wait_s)
            log_path = args.out_dir / f"stopped-reads-judge-cycle{index}.log"
            print(f"controller: judge cycle {index} at chart "
                  f"{chart_ms:.0f}ms mono_ns={time.monotonic_ns()} "
                  f"unix_ms={int(time.time() * 1000)}", flush=True)
            with AttachSession(wpid, log_path, env) as session:
                done = judge_cycle(session) if session.ok else False
                summary = "\n".join(session.summary)
            print(summary, flush=True)
            with open(reads_log, "a", encoding="utf-8") as handle:
                handle.write(f"cycle {index} mode=judge "
                             f"chart_ms={chart_ms:.0f} "
                             f"epoch_ms={epoch_ms} "
                             f"epoch_source={epoch_source} "
                             f"mono_ns={time.monotonic_ns()} "
                             f"unix_ms={int(time.time() * 1000)}\n{summary}\n\n")
            if not session.ok:
                print("controller: attach failed, stopping cycles", flush=True)
                return 5
            if not done:
                print("controller: judge parse/validity failed, "
                      "stopping cycles", flush=True)
                return 5
        print("controller: all cycles done", flush=True)
        return 0
    # Queue/arms reads are taken at the first 4014, so their
    # marker poll is tight; the other modes keep the 250 ms
    # precedent.
    t_mark = wait_marker(args.drive_log, marker, args.marker_timeout,
                         poll_s=0.02 if args.mode in ("queue", "arms", "map")
                         else 0.25)
    if t_mark is None:
        print(f"controller: MARKER {marker!r} NOT SEEN", flush=True)
        return 4
    print(f"controller: marker {marker!r} seen mono_ns={time.monotonic_ns()}",
          flush=True)

    reads_log = args.out_dir / "stopped-reads.log"
    for index, off in enumerate(offsets, start=1):
        wait_s = t_mark + off - time.monotonic()
        if wait_s > 0:
            time.sleep(wait_s)
        if args.mode in ("tutorial", "tutorial-scan"):
            log_path = args.out_dir / f"stopped-reads-cycle{index}.log"
        elif args.mode == "queue":
            log_path = args.out_dir / f"stopped-reads-queue-cycle{index}.log"
        elif args.mode == "arms":
            log_path = args.out_dir / f"stopped-reads-arms-cycle{index}.log"
        elif args.mode == "judge":
            log_path = args.out_dir / f"stopped-reads-judge-cycle{index}.log"
        elif args.mode == "map":
            log_path = args.out_dir / f"stopped-reads-map-cycle{index}.log"
        else:
            log_path = args.out_dir / f"stopped-reads-bp-cycle{index}.log"
        print(f"controller: cycle {index} at marker+{off:.0f}s "
              f"mono_ns={time.monotonic_ns()}", flush=True)
        with AttachSession(wpid, log_path, env) as session:
            if session.ok:
                if args.mode == "tutorial":
                    done = tutorial_cycle(session)
                elif args.mode == "tutorial-scan":
                    done = tutorial_scan_cycle(session)
                elif args.mode == "queue":
                    done = queue_cycle(session)
                elif args.mode == "arms":
                    done = arms_cycle(session)
                elif args.mode == "judge":
                    done = judge_cycle(session)
                elif args.mode == "map":
                    done = map_cycle(session)
                else:
                    done = bp_cycle(session)
            else:
                done = False
            summary = "\n".join(session.summary)
        print(summary, flush=True)
        with open(reads_log, "a", encoding="utf-8") as handle:
            handle.write(f"cycle {index} mode={args.mode} "
                         f"offset_s={off:.0f} "
                         f"mono_ns={time.monotonic_ns()}\n{summary}\n\n")
        if not session.ok:
            print("controller: attach failed, stopping cycles", flush=True)
            return 5
        if args.mode in ("bp", "queue", "arms", "judge", "map") and not done:
            print(f"controller: {args.mode} parse/validity failed, "
                  f"stopping cycles", flush=True)
            return 5
    print("controller: all cycles done", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
