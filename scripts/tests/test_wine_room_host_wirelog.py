"""Seam guards for the tap relay unix-ms and first-bytes stamps.

Live caller chain: ``scripts/rig-wine-run.sh --wire-tap`` launches
``scripts/wine-room-host.py --wire-tap``; ``serve_wire_tap`` ->
``relay_wire`` -> ``WireLog.frame`` writes ``wire/room-stage.log``;
``scripts/wine-scene.py`` polls that file for the ``C2S opcode=4014 ``
cue, so the prefix shape must survive while ``unix_ms=`` is appended.
``relay_wire`` also stamps each frame's first recv (``first_bytes``)
spin: frame-complete minus first-bytes prices a trickled frame
against a whole frame arriving late. Seam-level only: the one-boot
rig pack prices the relay delta.
"""

from __future__ import annotations

import importlib.util
import struct
import sys
import tempfile
import time
import unittest
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS_DIR / "lib"))

from wire_frames import parse_tap_line  # noqa: E402


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


host = load_module("wine_room_host_wirelog", SCRIPTS_DIR / "wine-room-host.py")


class WireLogStampTests(unittest.TestCase):
    def test_frame_line_carries_unix_ms_and_keeps_parsable_prefix(self) -> None:
        body = bytes.fromhex("0000e803010000000000000000000000")
        data = struct.pack("<HH", 4 + len(body), 4014) + body
        before_ms = int(time.time() * 1000)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "room-stage.log"
            log = host.WireLog(path)
            try:
                log.frame("C2S", data)
            finally:
                log.handle.close()
            line = path.read_text(encoding="utf-8").strip()
        after_ms = int(time.time() * 1000)

        self.assertIn(" C2S opcode=4014 (0FAE) len=16 hex=", line)
        stamp = line.rsplit("unix_ms=", 1)[1]
        self.assertTrue(stamp.isdigit(), line)
        self.assertGreaterEqual(int(stamp), before_ms)
        self.assertLessEqual(int(stamp), after_ms)

        parsed = parse_tap_line(line)
        self.assertIsNotNone(parsed)
        assert parsed is not None
        self.assertEqual(parsed.frame.opcode, 4014)
        self.assertEqual(parsed.frame.body, body)
        self.assertIn(f"unix_ms={stamp}", parsed.detail)

    def test_frame_line_carries_first_bytes_and_trickle_when_supplied(self) -> None:
        body = bytes.fromhex("0000e803010000000000000000000000")
        data = struct.pack("<HH", 4 + len(body), 4014) + body
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "room-stage.log"
            log = host.WireLog(path)
            try:
                log.frame("C2S", data, first_bytes_unix_ms=1000)
            finally:
                log.handle.close()
            line = path.read_text(encoding="utf-8").strip()
        self.assertIn(" first_bytes_unix_ms=1000 ", line)
        complete = int(line.rsplit("unix_ms=", 1)[1])
        self.assertIn(f" frame_complete_unix_ms={complete} ", line)
        self.assertIn(f" trickle_ms={complete - 1000} ", line)
        parsed = parse_tap_line(line)
        self.assertIsNotNone(parsed)
        assert parsed is not None
        self.assertEqual(parsed.frame.body, body)

    def test_first_bytes_splitter_tracks_each_frames_first_recv(self) -> None:
        first_frame = host.frame(4014, b"\x01" * 16)
        second_frame = host.frame(4014, b"\x02" * 16)
        splitter = host.FirstBytesSplitter()
        # A trickled frame: first bytes at 1000, completion chunk at 1450
        # carrying the rest of frame 1 plus all of frame 2 and a stub
        # of frame 3.
        self.assertEqual([], splitter.feed(first_frame[:5], now_ms=1000))
        got = splitter.feed(
            first_frame[5:] + second_frame + b"\x14", now_ms=1450)
        self.assertEqual([(first_frame, 1000), (second_frame, 1450)], got)
        # The stub's first byte arrived in the 1450 chunk.
        third_frame = host.frame(4014, b"\x03" * 16)
        got = splitter.feed(b"\x00\xae\x0f" + third_frame[4:], now_ms=2000)
        self.assertEqual([(third_frame, 1450)], got)


if __name__ == "__main__":
    unittest.main()
