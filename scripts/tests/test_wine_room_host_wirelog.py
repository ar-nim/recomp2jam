"""Seam guard for the tap relay unix-ms stamp in ``WireLog.frame``.

Live caller chain: ``scripts/rig-wine-run.sh --wire-tap`` launches
``scripts/wine-room-host.py --wire-tap``; ``serve_wire_tap`` ->
``relay_wire`` -> ``WireLog.frame`` writes ``wire/room-stage.log``;
``scripts/wine-scene.py`` polls that file for the ``C2S opcode=4014 ``
cue, so the prefix shape must survive while ``unix_ms=`` is appended.
Seam-level only: the one-boot rig pack prices the relay delta.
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


if __name__ == "__main__":
    unittest.main()
