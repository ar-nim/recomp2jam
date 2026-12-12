"""Seam guards for the wire-triggered lane-tap arm (Leg 2 pan).

The live drive fires taps on the first 4014 wire tick, not behind the
Playing pixel capture, whose Loading gate a badge-miss song never
passes (docs/captures/783596-rig-legs.md Leg 2). These guards feed a
fake wire tap / server log through the same WireMashArm the drive
uses, with the SendInput spawner replaced by a recorder; no Wine, X
server, Memoryer or game data is involved. The live-helper half of the
arm (the `keymash` SendInput loop) is proven by the pack that carries
it, never by this seam alone.
"""
from __future__ import annotations

import importlib.util
import sys
import tempfile
import time
import types
import unittest
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parents[1]


def load_wine_scene():
    spec = importlib.util.spec_from_file_location(
        "wine_scene_wire_mash", SCRIPTS_DIR / "wine-scene.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class StubLog:
    def __init__(self) -> None:
        self.lines: list[str] = []

    def event(self, message: str) -> None:
        self.lines.append(message)


class WireMashArmGuard(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.scene = load_wine_scene()

    def make_arm(self, tmp: Path, spawn, seconds: float = 45.0,
                 hold_ms: int = 40, scancode: bool = False):
        wire = tmp / "room-stage.log"
        server = tmp / "server.log"
        wire.write_bytes(b"")
        server.write_bytes(b"")
        log = StubLog()
        arm = self.scene.WireMashArm(
            wire, server, "tester", "k", 0.0, 210, seconds, log, spawn,
            cue_timeout_seconds=30.0, hold_ms=hold_ms,
            scancode=scancode)
        return arm, wire, server, log

    def test_parser_carries_the_wire_mash_options(self) -> None:
        args = self.scene.build_argument_parser().parse_args(
            ["--attach", "/tmp/x", "--display", ":299",
             "--playing-wire-mash-key", "k",
             "--playing-wire-mash-interval-ms", "210",
             "--playing-wire-mash-seconds", "45",
             "--playing-wire-mash-hold-ms", "150",
             "--playing-wire-mash-scancode"])
        self.assertEqual("k", args.playing_wire_mash_key)
        self.assertEqual(210, args.playing_wire_mash_interval_ms)
        self.assertEqual(45.0, args.playing_wire_mash_seconds)
        self.assertEqual(0.0, args.playing_wire_mash_delay_seconds)
        self.assertEqual(150, args.playing_wire_mash_hold_ms)
        self.assertTrue(args.playing_wire_mash_scancode)
        defaults = self.scene.build_argument_parser().parse_args(
            ["--attach", "/tmp/x", "--display", ":299"])
        self.assertEqual(40, defaults.playing_wire_mash_hold_ms)
        self.assertFalse(defaults.playing_wire_mash_scancode)

    def test_tap_count_matches_the_requested_span(self) -> None:
        # Period is interval + 40 ms hold: 45 s at 250 ms period = 180.
        with tempfile.TemporaryDirectory() as tmp:
            arm, _, _, _ = self.make_arm(Path(tmp), lambda *a: True)
            self.assertEqual(180, arm.tap_count)
        # A 150 ms registration-probe hold lengthens the period too:
        # 60 s at 50 + 150 ms period = 300 taps.
        with tempfile.TemporaryDirectory() as tmp:
            wire = Path(tmp) / "room-stage.log"
            server = Path(tmp) / "server.log"
            wire.write_bytes(b"")
            server.write_bytes(b"")
            arm = self.scene.WireMashArm(
                wire, server, "tester", "s,d,f,space,j,k,l", 0.0, 50,
                60.0, StubLog(), lambda *a: True, hold_ms=150,
                scancode=True)
            self.assertEqual(300, arm.tap_count)

    def test_arm_fires_once_on_the_first_wire_4014(self) -> None:
        calls: list[tuple[str, int, int, int, bool, bool]] = []

        def spawn(names: str, interval_ms: int, count: int, hold_ms: int,
                  scancode: bool, focus: bool = False) -> bool:
            calls.append((names, interval_ms, count, hold_ms, scancode,
                          focus))
            return True

        with tempfile.TemporaryDirectory() as tmp:
            arm, wire, _, log = self.make_arm(
                Path(tmp), spawn, hold_ms=150, scancode=True)
            arm.start()
            time.sleep(0.3)
            before_ms = int(time.time() * 1000)
            with wire.open("ab") as handle:
                handle.write(b"09:00:00 C2S opcode=4014 (0FAE) len=16\n")
            arm.join(timeout=10.0)
            after_ms = int(time.time() * 1000)
            self.assertFalse(arm.is_alive())
            self.assertTrue(arm.fired)
            self.assertEqual("wire:C2S:4014", arm.cue)
            # Receipt witness: the drive stamps the first-4014 cue in
            # unix ms at detection (alongside the feed trigger), so a
            # pack can compare receipt vs the starter-implied unix
            # and vs the feed origin_ms from the same boot.
            self.assertIsNotNone(arm.cue_unix_ms)
            self.assertGreaterEqual(arm.cue_unix_ms, before_ms)
            self.assertLessEqual(arm.cue_unix_ms, after_ms)
            self.assertTrue(any(
                f"receipt_unix_ms={arm.cue_unix_ms}" in line
                for line in log.lines))
            # 45 s at 210 + 150 ms period = 125 taps.
            self.assertEqual([("k", 210, 125, 150, True, False)], calls)
            self.assertTrue(any("wire mash first 4014" in line
                                and "scancode=1" in line
                                for line in log.lines))

    def test_arm_fires_on_the_server_log_cue_without_a_wire_tap(self) -> None:
        calls: list[tuple[str, int, int, int, bool, bool]] = []

        def spawn(names: str, interval_ms: int, count: int, hold_ms: int,
                  scancode: bool, focus: bool = False) -> bool:
            calls.append((names, interval_ms, count, hold_ms, scancode,
                          focus))
            return True

        with tempfile.TemporaryDirectory() as tmp:
            arm, _, server, _ = self.make_arm(Path(tmp), spawn)
            arm.start()
            time.sleep(0.3)
            with server.open("ab") as handle:
                handle.write(b"0FAE --- [ x ] [ tester ]: tick\n")
            arm.join(timeout=10.0)
            self.assertEqual("server:0FAE", arm.cue)
            self.assertEqual(1, len(calls))

    def test_arm_without_a_cue_never_spawns(self) -> None:
        calls: list[tuple[str, int, int, int, bool, bool]] = []

        def spawn(names: str, interval_ms: int, count: int, hold_ms: int,
                  scancode: bool, focus: bool = False) -> bool:
            calls.append((names, interval_ms, count, hold_ms, scancode,
                          focus))
            return True

        with tempfile.TemporaryDirectory() as tmp:
            arm, _, _, log = self.make_arm(Path(tmp), spawn)
            arm.start()
            time.sleep(0.2)
            arm.finish()
            self.assertEqual([], calls)
            self.assertTrue(any("wire mash FAILED" in line
                                for line in log.lines))

    def test_parser_carries_the_wire_mash_xtest_flag(self) -> None:
        args = self.scene.build_argument_parser().parse_args(
            ["--attach", "/tmp/x", "--display", ":299",
             "--playing-wire-mash-xtest"])
        self.assertTrue(args.playing_wire_mash_xtest)
        defaults = self.scene.build_argument_parser().parse_args(
            ["--attach", "/tmp/x", "--display", ":299"])
        self.assertFalse(defaults.playing_wire_mash_xtest)

    def test_parser_carries_the_wire_mash_xtest_focus_flag(self) -> None:
        args = self.scene.build_argument_parser().parse_args(
            ["--attach", "/tmp/x", "--display", ":299",
             "--playing-wire-mash-xtest", "--playing-wire-mash-xtest-focus"])
        self.assertTrue(args.playing_wire_mash_xtest_focus)
        defaults = self.scene.build_argument_parser().parse_args(
            ["--attach", "/tmp/x", "--display", ":299"])
        self.assertFalse(defaults.playing_wire_mash_xtest_focus)

    def test_pick_focus_window_prefers_the_exe_child(self) -> None:
        # Probe shape (cmd.exe under explorer /desktop=o2jam): root ->
        # 'o2jam - Wine Desktop' 800x600 shell -> program window. The
        # exe child must outrank the shell; the shell is only the
        # fallback, and 1x1 IME helpers never qualify.
        desktop = (0xA00007, "o2jam - Wine Desktop", 800, 600, 1)
        exe = (0xE00001, "C:\\game\\OTwo.exe", 800, 600, 2)
        ime = (0xE00002, "Default IME", 1, 1, 2)
        self.assertEqual(exe[0],
                         self.scene._pick_focus_window([desktop, exe, ime]))
        self.assertEqual(desktop[0],
                         self.scene._pick_focus_window([desktop, ime]))
        self.assertIsNone(self.scene._pick_focus_window([ime]))
        self.assertIsNone(self.scene._pick_focus_window([]))

    def test_xtest_spawner_presses_each_name_in_rotation(self) -> None:
        # Fake libX11/libXtst through a stubbed ctypes module: the
        # spawner must warp to the canvas centre, then fake-press and
        # fake-release each rotation key on the X display.
        import ctypes as real_ctypes

        events: list[tuple] = []
        keysyms = {b"s": 0x73, b"k": 0x6B}
        x11 = types.SimpleNamespace(
            XOpenDisplay=lambda _name: 424242,
            XDefaultRootWindow=lambda _d: 999,
            XWarpPointer=lambda *a: events.append(("warp", a[-2], a[-1])),
            XFlush=lambda _d: None,
            XCloseDisplay=lambda _d: None,
            XStringToKeysym=lambda name: keysyms[name],
            XKeysymToKeycode=lambda _d, ks: ks + 1000,
            XQueryTree=types.SimpleNamespace(),
            XFetchName=types.SimpleNamespace(),
            XGetGeometry=types.SimpleNamespace(),
            XSetInputFocus=types.SimpleNamespace(),
            XGetInputFocus=types.SimpleNamespace(),
            XFree=types.SimpleNamespace(),
        )
        xtst = types.SimpleNamespace(
            XTestFakeKeyEvent=lambda _d, code, press, _delay: events.append(
                (code, press)))
        stub = types.ModuleType("ctypes")
        stub.__dict__.update(real_ctypes.__dict__)
        stub.CDLL = lambda name: x11 if "X11" in name else xtst
        saved = sys.modules.get("ctypes")
        sys.modules["ctypes"] = stub
        try:
            injector = self.scene.Input(":299", {}, StubLog())
            self.assertTrue(injector.send_key_mash_xtest(
                "s,k", 0, 3, hold_ms=1))
        finally:
            if saved is None:
                sys.modules.pop("ctypes", None)
            else:
                sys.modules["ctypes"] = saved
        self.assertEqual(("warp", 400, 300), events[0])
        taps = events[1:]
        self.assertEqual([(0x73 + 1000, 1), (0x73 + 1000, 0),
                          (0x6B + 1000, 1), (0x6B + 1000, 0),
                          (0x73 + 1000, 1), (0x73 + 1000, 0)], taps)

    def test_xtest_spawner_focus_arm_runs_before_taps(self) -> None:
        # focus=True must resolve the exe window (module seam) after
        # the warp and before the first fake key; a finder miss must
        # fail loud with zero taps, never tap into the void.
        import ctypes as real_ctypes

        def run_spawner(found):
            events: list[tuple] = []
            x11 = types.SimpleNamespace(
                XOpenDisplay=lambda _name: 424242,
                XDefaultRootWindow=lambda _d: 999,
                XWarpPointer=lambda *a: events.append(
                    ("warp", a[-2], a[-1])),
                XFlush=lambda _d: None,
                XCloseDisplay=lambda _d: None,
                XStringToKeysym=lambda _name: 0x73,
                XKeysymToKeycode=lambda _d, ks: ks + 1000,
                XQueryTree=types.SimpleNamespace(),
                XFetchName=types.SimpleNamespace(),
                XGetGeometry=types.SimpleNamespace(),
                XSetInputFocus=types.SimpleNamespace(),
                XGetInputFocus=types.SimpleNamespace(),
                XFree=types.SimpleNamespace(),
            )
            xtst = types.SimpleNamespace(
                XTestFakeKeyEvent=lambda _d, code, press, _delay: events.append(
                    (code, press)))
            stub = types.ModuleType("ctypes")
            stub.__dict__.update(real_ctypes.__dict__)
            stub.CDLL = lambda name: x11 if "X11" in name else xtst
            saved = sys.modules.get("ctypes")
            saved_focus = self.scene._xtest_focus_window
            sys.modules["ctypes"] = stub

            def fake_focus(_x11, _disp):
                events.append(("focus",))
                return found

            self.scene._xtest_focus_window = fake_focus
            try:
                injector = self.scene.Input(":299", {}, StubLog())
                result = injector.send_key_mash_xtest(
                    "s", 0, 1, hold_ms=1, focus=True)
            finally:
                sys.modules["ctypes"] = saved
                self.scene._xtest_focus_window = saved_focus
            return result, events

        result, events = run_spawner((0x123, "window=0x123"))
        self.assertTrue(result)
        self.assertEqual(("warp", 400, 300), events[0])
        self.assertEqual(("focus",), events[1])
        self.assertEqual([(0x73 + 1000, 1), (0x73 + 1000, 0)], events[2:])
        result, events = run_spawner((None, "no-window"))
        self.assertFalse(result)
        self.assertEqual([("warp", 400, 300), ("focus",)], events)

    def test_di_feed_encoding_matches_the_rust_layout(self) -> None:
        # Byte-compatible with crates/di-interposer encode_feed: the
        # Rust fixture test pins this same first record (time
        # 1_002_400, code 0x11f) from the Rust side.
        data = self.scene.encode_di_feed([(1_002_400, 0x1F, True)])
        self.assertEqual(b"O2DI1701", data[0:8])
        self.assertEqual(bytes([1, 0, 0, 0, 1, 0, 0, 0]), data[8:16])
        self.assertEqual((1_002_400).to_bytes(8, "little"), data[16:24])
        self.assertEqual((0x11F).to_bytes(4, "little"), data[24:28])
        self.assertEqual(32, len(data))
        entries = self.scene.di_rotation_entries(
            "s,d", 50, 2, 150, 1_000_000)
        self.assertEqual([(1_000_000, 0x1F, True),
                          (1_000_150, 0x1F, False),
                          (1_000_200, 0x20, True),
                          (1_000_350, 0x20, False)], entries)

    def test_di_feed_spawner_writes_the_feed_atomically(self) -> None:
        import struct as _struct
        with tempfile.TemporaryDirectory() as tmp:
            log = StubLog()
            injector = self.scene.Input(":299", {}, log)
            spawn = self.scene._di_feed_spawner(injector, Path(tmp))
            self.assertTrue(spawn("s,k", 50, 2, 150, False, False))
            feed = Path(tmp) / "di-feed" / "feed.bin"
            data = feed.read_bytes()
            self.assertEqual(b"O2DI1701", data[0:8])
            version, count = _struct.unpack_from("<II", data, 8)
            self.assertEqual((1, 4), (version, count))
            self.assertFalse(Path(tmp, "di-feed", "feed.tmp").exists())
            self.assertTrue(any("di-feed wrote" in line
                                and "entries=4" in line
                                for line in log.lines))

    def test_di_chart_entries_land_on_exact_onsets_release_first(self) -> None:
        # Note-head feed: presses sit at epoch + chart ms, releases
        # one hold later, and a release precedes a press at the same
        # millisecond (the exe edge poster drops a press arriving
        # while the lane still reads pressed). The 150 ms spacing
        # mirrors the o2ma147 lane-5 run at 20700/20850/21000 ms.
        entries = self.scene.di_chart_entries(
            "20700:25\n20850:25,26\n21000:25\n", 1_000_000, 150)
        self.assertEqual(
            [(1_020_700, 0x25, True),
             (1_020_850, 0x25, False), (1_020_850, 0x25, True),
             (1_020_850, 0x26, True),
             (1_021_000, 0x25, False), (1_021_000, 0x26, False),
             (1_021_000, 0x25, True),
             (1_021_150, 0x25, False)],
            entries)
        # A repeated DIK in one group collapses to one press.
        self.assertEqual(
            [(1_000_000, 0x25, True), (1_000_080, 0x25, False)],
            self.scene.di_chart_entries("0:25,25\n", 1_000_000, 80))
        with self.assertRaises(ValueError):
            self.scene.di_chart_entries("soon:25\n", 0, 80)
        with self.assertRaises(ValueError):
            self.scene.di_chart_entries("\n# no groups\n", 0, 80)

    def test_di_chart_entries_hold_long_notes_to_their_tails(self) -> None:
        # Duration-aware feed: the lane-6 head at 3462 releases at
        # its tail onset 3462+5769=9231 (o2ma100 level 2's first
        # span), not after the 80 ms tap fallback; the bare tap at
        # 5538 keeps the fallback. Values mirror the Rust pin in
        # schedule_to_dik_feed.rs.
        entries = self.scene.di_chart_entries(
            "3462:26@5769\n5538:39\n", 1_000_000, 80)
        self.assertEqual(
            [(1_003_462, 0x26, True),
             (1_005_538, 0x39, True),
             (1_005_618, 0x39, False),
             (1_009_231, 0x26, False)],
            entries)
        with self.assertRaises(ValueError):
            self.scene.di_chart_entries("3462:26@soon\n", 0, 80)
        with self.assertRaises(ValueError):
            self.scene.di_chart_entries("3462:26@-1\n", 0, 80)

    def test_di_chart_spawner_writes_the_schedule_feed(self) -> None:
        import struct as _struct
        with tempfile.TemporaryDirectory() as tmp:
            schedule = Path(tmp) / "chart.txt"
            schedule.write_text("7200:1f,21\n8100:1f,21\n",
                                encoding="utf-8")
            log = StubLog()
            injector = self.scene.Input(":299", {}, log)
            spawn = self.scene._di_feed_spawner(injector, Path(tmp),
                                                schedule)
            # Rotation names/interval/count are ignored in chart
            # mode except for the hold; entries keep chart spacing.
            self.assertTrue(spawn("s,d,f,space,j,k,l", 50, 600, 80,
                                  False, False))
            data = (Path(tmp) / "di-feed" / "feed.bin").read_bytes()
            version, count = _struct.unpack_from("<II", data, 8)
            self.assertEqual((1, 8), (version, count))
            targets = [_struct.unpack_from("<Q", data, 16 + 16 * index)[0]
                       for index in range(count)]
            self.assertEqual(900, targets[4] - targets[0])
            self.assertTrue(any("source=chart:" in line
                                and "groups=2" in line
                                for line in log.lines))
            # A missing schedule fails the cue write, never feeds.
            missing = self.scene._di_feed_spawner(
                injector, Path(tmp), Path(tmp) / "absent.txt")
            self.assertFalse(missing("s", 50, 1, 80, False, False))
            self.assertTrue(any("di-feed FAILED" in line
                                for line in log.lines))

    def test_parser_carries_the_wire_mash_di_chart_flag(self) -> None:
        args = self.scene.build_argument_parser().parse_args(
            ["--attach", "/tmp/x", "--display", ":299",
             "--playing-wire-mash-di-chart", "/tmp/chart.txt"])
        self.assertEqual("/tmp/chart.txt",
                         args.playing_wire_mash_di_chart)
        defaults = self.scene.build_argument_parser().parse_args(
            ["--attach", "/tmp/x", "--display", ":299"])
        self.assertEqual("", defaults.playing_wire_mash_di_chart)
        # The runner forwards the flag and records it in params.
        text = (SCRIPTS_DIR / "rig-wine-run.sh").read_text(encoding="utf-8")
        self.assertIn("--playing-wire-mash-di-chart", text)
        self.assertIn('PLAYING_WIRE_MASH_DI_CHART="$2"', text)
        self.assertIn("wire_mash_di_chart=", text)

    def test_parser_carries_the_wire_mash_di_flag(self) -> None:
        args = self.scene.build_argument_parser().parse_args(
            ["--attach", "/tmp/x", "--display", ":299",
             "--playing-wire-mash-di"])
        self.assertTrue(args.playing_wire_mash_di)
        defaults = self.scene.build_argument_parser().parse_args(
            ["--attach", "/tmp/x", "--display", ":299"])
        self.assertFalse(defaults.playing_wire_mash_di)

    def test_runner_forwards_the_wire_mash_options(self) -> None:
        text = (SCRIPTS_DIR / "rig-wine-run.sh").read_text(encoding="utf-8")
        self.assertIn('--playing-wire-mash-key "${PLAYING_WIRE_MASH_KEY:-}"',
                      text)
        self.assertIn("wire_mash=${PLAYING_WIRE_MASH_KEY:-none}", text)
        self.assertIn('--playing-wire-mash-hold-ms', text)
        self.assertIn('--playing-wire-mash-scancode', text)
        self.assertIn("wire_mash_scancode=", text)
        self.assertIn('--playing-wire-mash-xtest', text)
        self.assertIn("wire_mash_xtest=", text)
        self.assertIn('--playing-wire-mash-xtest-focus', text)
        self.assertIn("wire_mash_xtest_focus=", text)
        self.assertIn('--playing-wire-mash-di', text)
        self.assertIn("wire_mash_di=", text)
        # The first-4014 receipt stamp rides the pack params so the
        # manifest carries it beside wire_mash_di/feed origin.
        self.assertIn("wire_first4014_receipt_unix_ms=", text)
        self.assertIn("receipt_unix_ms=", text)
        self.assertIn("prepare_di_interposer", text)
        self.assertIn("di_interposer=", text)

    def test_runner_forwards_the_di_interposer_log_flag(self) -> None:
        text = (SCRIPTS_DIR / "rig-wine-run.sh").read_text(encoding="utf-8")
        self.assertIn("--di-interposer-log", text)
        self.assertIn("DI_INTERPOSER_LOG_BOOT=1", text)
        self.assertIn('export DI_INTERPOSER_LOG=\"$log_win\"', text)
        self.assertIn("unset DI_INTERPOSER_LOG", text)
        self.assertIn("di_interposer_log=$DI_INTERPOSER_LOG_BOOT", text)
        self.assertIn("di-interposer/load.log", text)
        # The staged DLL never survives the pack: a later boot of the
        # same copy exe without --di-interposer must not feed silently.
        self.assertIn('rm -f "$(dirname "$RIG_WINE_EXE")/dinput.dll"', text)

    def test_di_interposer_carries_opt_in_load_logging(self) -> None:
        # Source pin for the live half: DI_INTERPOSER_LOG gates the
        # file (off by default), and the setup slots the exe calls
        # (FUN_00542ab0) plus the poll slots log their first calls.
        text = (SCRIPTS_DIR.parent / "tools" / "di-interposer"
                / "dinput-interposer.c").read_text(encoding="utf-8")
        self.assertIn('getenv("DI_INTERPOSER_LOG")', text)
        self.assertIn("di_log_enabled = di_log_file != NULL", text)
        self.assertIn('di_log("DllMain PROCESS_ATTACH', text)
        self.assertIn('di_log("DirectInputCreateA entry', text)
        self.assertIn("DirectInput.CreateDevice", text)
        self.assertIn("Device.SetDataFormat", text)
        self.assertIn("Device.SetCooperativeLevel", text)
        self.assertIn("Device.SetProperty", text)
        self.assertIn("Device.GetDeviceState poll=", text)
        self.assertIn("Device.GetDeviceData poll=", text)
        # DIPROP_* ids are MAKEDIPROP integers, not GUID structs: the
        # exe's buffer-size SetProperty passes (REFGUID)1, and the
        # formatter must print it without dereferencing (probe-proven).
        self.assertIn('sprintf(buffer, "diprop(%lu)"', text)
        self.assertIn("_NO_CRT_STDIO_INLINE", text)
        # Mouse state mirrors the host pointer (the drive's SendInput
        # clicks reach the exe only as DI mouse deltas/buttons; the
        # planet emblem activation keys off them), and buffered
        # keyboard records never drain into a mouse read.
        self.assertIn("GetCursorPos(&cursor)", text)
        self.assertIn("GetAsyncKeyState(VK_LBUTTON)", text)
        self.assertIn("fill_mouse_state", text)
        # Feed progress also drives from every GetDeviceState poll
        # (mouse polls run continuously in Playing; surv1's worker
        # never loaded the feed in the exe context), and the first
        # load failure logs once instead of failing silently.
        self.assertIn("feed load failed path=%s (retrying)", text)
        state_fn = text[text.index("get_device_state(ScriptedDevice"):
                        text.index("get_device_state(ScriptedDevice") + 1200]
        self.assertIn("load_feed_when_available()", state_fn)
        build = (SCRIPTS_DIR.parent / "tools" / "di-interposer"
                 / "build.sh").read_text(encoding="utf-8")
        self.assertIn("-luser32", build)
        self.assertIn("_GetCursorPos=_GetCursorPos@4", build)

    def test_di_reader_validation_accepts_press_release_pair(self) -> None:
        # Seam pin for the C reader half: both encoders write a release
        # as DIK with bit 8 clear (pressed<<8), so read_feed_entries
        # must not reject (code & 0x100) == 0. That term dropped every
        # release in surv-rerun1 (no feed loaded, no drain).
        text = (SCRIPTS_DIR.parent / "tools" / "di-interposer"
                / "dinput-interposer.c").read_text(encoding="utf-8")
        reader = text[text.index("read_feed_entries"):
                      text.index("signal_notification")]
        self.assertNotIn("(code & 0x100u) == 0", reader)
        self.assertIn("dik == 0", reader)
        self.assertIn("(dik & PRESSED_BIT) != 0", reader)
        self.assertIn("((code >> 8) & 1u)", reader)
        # The pair the reader must accept, from the Python encoder
        # (the Rust encoder pins the same codes in
        # encode_feed_writes_release_with_pressed_bit_clear).
        import struct as _struct
        data = self.scene.encode_di_feed(
            [(1_002_400, 0x1F, True), (1_002_480, 0x1F, False)])
        press_code = _struct.unpack_from("<I", data, 24)[0]
        release_code = _struct.unpack_from("<I", data, 40)[0]
        self.assertEqual((0x11F, 0x1F), (press_code, release_code))
        self.assertEqual(0, release_code & 0x100)

    def test_di_stamp_rides_multimedia_clock(self) -> None:
        # Seam pin for the C stamp half: the exe's Playing keydown
        # judge (FUN_00576540, file 0x176540) drops every ring event
        # stamped below its song-start value, a timeGetTime()
        # reading latched at chart start. Stamps counted from the
        # feed origin (target - origin_ms, near zero) drain live in
        # surv-fix2 yet never register a strike. The stamp must
        # anchor the scripted target offset on timeGetTime().
        text = (SCRIPTS_DIR.parent / "tools" / "di-interposer"
                / "dinput-interposer.c").read_text(encoding="utf-8")
        enqueue = text[text.index("enqueue_event(ScriptedFeed"):
                       text.index("apply_due_entries")]
        self.assertIn("timeGetTime()", enqueue)
        self.assertIn("entry->target_ms", enqueue)
        self.assertIn("now_ms", enqueue)
        self.assertNotIn("feed->origin_ms", enqueue)
        self.assertNotIn("elapsed_ms", text)

    def test_di_first_stamp_is_logged(self) -> None:
        # Clock-compare witness: the first enqueued stamp is logged
        # once with its scripted target and the unix now, so the
        # load log carries both clocks (unix prefix, multimedia
        # stamp) at one instant for the stopped-state +0x834 read.
        # Logging only; the stamp form above is unchanged.
        text = (SCRIPTS_DIR.parent / "tools" / "di-interposer"
                / "dinput-interposer.c").read_text(encoding="utf-8")
        enqueue = text[text.index("enqueue_event(ScriptedFeed"):
                       text.index("apply_due_entries")]
        self.assertIn("feed first stamp_ms=", enqueue)
        self.assertIn("first_stamp_logged", enqueue)
        self.assertIn("entry->target_ms", enqueue)
        self.assertIn("now_ms", enqueue)

    def test_di_feed_lead_in_matches_song_start_latch(self) -> None:
        # Seam pin for the epoch half: the exe's song starter
        # (FUN_005759e0, file 0x1759e0) stamps the song-start word
        # +0x834 with timeGetTime() in the same Playing tick whose
        # phase arm sends the first 4014, and the dispatcher
        # (FUN_00575d70, file 0x175d70) re-latches +0x834 at the
        # first frame whose elapsed reading reaches 2000 ms
        # (0x7d0 compare, file 0x175dad). The judge discards events
        # stamped below the latched word and warps the surplus
        # through the tempo map, so a feed epoch of cue + 2000 ms
        # lands a drained tap at its scripted chart offset; the
        # prior measured 5500 ms put every tap 3500 ms late in
        # judged time (surv-clock1: feed loaded, drained, no strike).
        # Live chain: WireMashArm cue -> this spawner's epoch_ms ->
        # stamped feed records -> GetDeviceData drain -> judge.
        self.assertEqual(2000, self.scene.DI_FEED_LEAD_IN_MS)

    def test_di_feed_epoch_makes_the_starter_arithmetic(self) -> None:
        # Starter-anchored epoch, clock1 numbers: starter stamp
        # 87977309, first-stamp line fixes offset 1796971148936,
        # so starter-implied unix is 1797059126245 and the epoch
        # (chart zero) is that plus the 2000 ms lead-in. The cue
        # receipt that boot sat 488 ms past the starter, so the
        # cue + 2000 fallback lands 488 ms later. Live chain:
        # WireMashArm cue -> spawner starter read -> epoch_ms ->
        # feed targets (the spawner guard below).
        clock1_log = (
            "[1797059126734] feed loaded count=600 "
            "origin_ms=1797059128733\n"
            "[1797059128733] feed first stamp_ms=87979797 "
            "target_ms=1797059128733 now_ms=1797059128733\n")
        offset = self.scene.parse_di_clock_offset_ms(clock1_log)
        self.assertEqual(1796971148936, offset)
        epoch, source = self.scene.di_feed_epoch_ms(
            1797059126733, 87977309, offset)
        self.assertEqual("starter", source)
        self.assertEqual(1797059128245, epoch)
        self.assertEqual(488, 1797059128733 - epoch)
        # Anchor pair (the boot-time form, same algebra on its
        # now/stamp): offset = now_ms - stamp_ms.
        anchor_log = ("[1797067745092] feed clock anchor "
                      "stamp_ms=96644030 now_ms=1797067793450\n")
        self.assertEqual(1796971149420,
                         self.scene.parse_di_clock_offset_ms(anchor_log))
        # The exact first-stamp form wins when both pairs exist:
        # anchor offset here is 9000, first-stamp offset is 8000.
        both = (anchor_log.replace("stamp_ms=96644030",
                                   "stamp_ms=1000").replace(
                                       "now_ms=1797067793450",
                                       "now_ms=10000")
                + "[10000] feed first stamp_ms=2000 "
                  "target_ms=10000 now_ms=10000\n")
        self.assertEqual(8000,
                         self.scene.parse_di_clock_offset_ms(both))
        # Fallback only when the starter read or offset is absent.
        epoch, source = self.scene.di_feed_epoch_ms(10000, None, 8000)
        self.assertEqual((12000, "cue-fallback"), (epoch, source))
        epoch, source = self.scene.di_feed_epoch_ms(10000, 2000, None)
        self.assertEqual((12000, "cue-fallback"), (epoch, source))
        self.assertIsNone(self.scene.parse_di_clock_offset_ms(""))
        # DLL side carries the anchor pair at CreateA entry.
        text = (SCRIPTS_DIR.parent / "tools" / "di-interposer"
                / "dinput-interposer.c").read_text(encoding="utf-8")
        create_a = text[text.index("DirectInputCreateA("):]
        self.assertIn("feed clock anchor stamp_ms=", create_a)
        self.assertIn("timeGetTime()", create_a)

    def test_di_feed_spawner_takes_the_starter_epoch(self) -> None:
        import struct as _struct
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "di-interposer").mkdir(parents=True)
            (Path(tmp) / "di-interposer" / "load.log").write_text(
                "[5] feed clock anchor stamp_ms=87970000 "
                "now_ms=1797059118936\n", encoding="utf-8")
            log = StubLog()
            injector = self.scene.Input(":299", {}, log)
            spawn = self.scene._di_feed_spawner(
                injector, Path(tmp), None,
                starter_reader=lambda: 87977309)
            self.assertTrue(spawn("s,k", 50, 2, 150, False, False))
            data = (Path(tmp) / "di-feed" / "feed.bin").read_bytes()
            first_target = _struct.unpack_from("<Q", data, 16)[0]
            # 87977309 + 1796971148936 + 2000.
            self.assertEqual(1797059128245, first_target)
            self.assertTrue(any("epoch_source=starter" in line
                                and "starter_stamp_ms=87977309" in line
                                and "clock_offset_ms=1796971148936" in line
                                for line in log.lines))
            # Attach-read failure keeps the cue fallback and logs it.
            spawn = self.scene._di_feed_spawner(
                injector, Path(tmp), None,
                starter_reader=lambda: None)
            before = int(time.time() * 1000)
            self.assertTrue(spawn("s,k", 50, 2, 150, False, False))
            after = int(time.time() * 1000)
            data = (Path(tmp) / "di-feed" / "feed.bin").read_bytes()
            first_target = _struct.unpack_from("<Q", data, 16)[0]
            self.assertGreaterEqual(first_target, before + 2000)
            self.assertLessEqual(first_target, after + 2000)
            self.assertTrue(any("epoch_source=cue-fallback" in line
                                for line in log.lines))

    def test_helper_carries_the_scancode_arm(self) -> None:
        # Source pin for the live half: KEYEVENTF_SCANCODE with wScan
        # set and wVk zero, the DIK lane codes, both arm names.
        text = (SCRIPTS_DIR / "sendinput-helper.c").read_text(
            encoding="utf-8")
        self.assertIn("KEYEVENTF_SCANCODE", text)
        self.assertIn("inp.ki.wScan = scan;", text)
        self.assertIn("inp.ki.wVk = 0;", text)
        self.assertIn('"keymashsc"', text)
        self.assertIn('"keytapsc"', text)
        for dik in ("0x1f", "0x20", "0x21", "0x39", "0x24", "0x25", "0x26"):
            self.assertIn(dik, text)


if __name__ == "__main__":
    unittest.main()
