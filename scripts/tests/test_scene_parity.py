"""Guards for scripts/check-scene-parity.py (#1187).

The checker compares our native shots with the pinned exe frames. These
tests drive it with synthetic 800x600 images, so no game data and no exe
capture are needed: one clean pass, one below-bar failure, one known-fail
that has been fixed, one wrong-sized frame, and the named skip when the
material is absent.
"""
from __future__ import annotations

import contextlib
import importlib.util
import io
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from PIL import Image, ImageDraw

CHECKER = Path(__file__).resolve().parents[1] / "check-scene-parity.py"


def frame(path: Path, *, shade: int = 200, block: bool = False) -> None:
    image = Image.new("RGB", (800, 600), (shade, shade, shade))
    if block:
        ImageDraw.Draw(image).rectangle((40, 40, 400, 300), fill=(20, 20, 20))
    image.save(path)


def build(tmp: Path, *, myroom_same: bool = False) -> tuple[Path, Path]:
    exe_root = tmp / "exe"
    shots = tmp / "ours"
    exe_root.mkdir(parents=True)
    shots.mkdir(parents=True)
    for state in ("planet", "room", "channel", "musicshop", "myroom", "music-select", "waiting-master", "itemshop-entry", "itemshop-cart"):
        (exe_root / state).mkdir()
        frame(exe_root / state / "exe.png")
    # planet and musicshop pass; myroom stays below the bar unless asked.
    frame(shots / "planet-native.png")
    frame(shots / "room-native.png")
    frame(shots / "channel-native.png")
    frame(shots / "musicshop-native.png")
    frame(shots / "myroom-native.png", block=not myroom_same)
    frame(shots / "musicselect-native.png")
    frame(shots / "waiting-master-native.png")
    frame(shots / "shop-native.png")
    frame(shots / "shop-cart-native.png")
    return exe_root, shots


def run(exe_root: Path, shots: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["python3", str(CHECKER), str(shots), "--exe-root", str(exe_root)],
        capture_output=True,
        text=True,
        check=False,
    )


class SceneParityTest(unittest.TestCase):
    def test_a_clean_run_passes_without_an_exception(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            exe_root, shots = build(Path(tmp), myroom_same=True)
            result = run(exe_root, shots)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("PASS: 9 state(s)", result.stdout)
            self.assertNotIn("KNOWN-FAIL", result.stdout)

    def test_a_state_below_the_bar_fails_and_is_named(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            exe_root, shots = build(Path(tmp))
            frame(shots / "planet-native.png", block=True)
            result = run(exe_root, shots)
            self.assertEqual(result.returncode, 1, result.stdout)
            self.assertIn("planet", result.stdout)
            self.assertIn("below", result.stdout)

    def test_a_fixed_known_fail_must_be_removed(self) -> None:
        # The production exception list is empty after #1198. Inject the
        # old entry in-process so the checker's "exception outlived its
        # gap" rule stays guarded without a real below-bar state.
        with tempfile.TemporaryDirectory() as tmp:
            exe_root, shots = build(Path(tmp), myroom_same=True)
            spec = importlib.util.spec_from_file_location(
                "check_scene_parity_mod", CHECKER
            )
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            module.KNOWN_FAIL = {"myroom": ("#1198", 0.9867)}
            old_argv = sys.argv
            sys.argv = [
                "check-scene-parity.py", str(shots), "--exe-root", str(exe_root)
            ]
            buf = io.StringIO()
            try:
                with contextlib.redirect_stdout(buf):
                    rc = module.main()
            finally:
                sys.argv = old_argv
            self.assertEqual(rc, 1, buf.getvalue())
            self.assertIn("remove it from KNOWN_FAIL (#1198)", buf.getvalue())

    def test_a_wrong_sized_frame_fails_with_its_size(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            exe_root, shots = build(Path(tmp))
            Image.new("RGB", (400, 300), (200, 200, 200)).save(
                shots / "planet-native.png"
            )
            result = run(exe_root, shots)
            self.assertEqual(result.returncode, 1, result.stdout)
            self.assertIn("400x300", result.stdout)

    def test_absent_material_prints_a_named_skip(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            shots = Path(tmp) / "ours"
            shots.mkdir()
            result = run(Path(tmp) / "no-exe", shots)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("SKIP check-scene-parity", result.stdout)


    def test_itemshop_entry_pair_uses_the_native_named_shot(self) -> None:
        # The entry frame reached 0.9920 against `shop-native.png`;
        # this guard fails if the pair is dropped or pointed at the
        # cart shot again, which is a different Item Shop face.
        spec = importlib.util.spec_from_file_location(
            "check_scene_parity_pair_guard", CHECKER
        )
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.assertEqual(module.PAIRS.get("itemshop-entry"), "shop")
        self.assertEqual(module.FRAME_VERDICTS.get("itemshop-entry"), "USABLE")


class SceneParityProvenanceTest(unittest.TestCase):
    def _run_with_verdict(self, verdict: str) -> subprocess.CompletedProcess[str]:
        # Drive the checker in-process so the module-level verdict table can be
        # flipped without touching the real file. Synthetic identical frames
        # guarantee the SSIM would pass; only the verdict may fail the run.
        with tempfile.TemporaryDirectory() as tmp:
            exe_root, shots = build(Path(tmp))
            # make every frame identical so SSIM is ~1.0
            for state in ("planet", "channel", "musicshop", "myroom"):
                frame(shots / f"{state}-native.png")
            spec = importlib.util.spec_from_file_location(
                "check_scene_parity_mod", CHECKER
            )
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            module.FRAME_VERDICTS = {s: ("USABLE" if s != "planet" else verdict)
                                    for s in ("planet", "channel", "musicshop", "myroom")}
            old_argv = sys.argv
            sys.argv = ["check-scene-parity.py", str(shots), "--exe-root", str(exe_root)]
            buf = io.StringIO()
            try:
                with contextlib.redirect_stdout(buf):
                    rc = module.main()
            finally:
                sys.argv = old_argv
            return rc, buf.getvalue()

    def test_a_mislabelled_frame_fails_even_when_ssim_passes(self) -> None:
        rc, out = self._run_with_verdict("MISLABELLED")
        self.assertEqual(rc, 1, out)
        self.assertIn("planet", out)
        self.assertIn("MISLABELLED", out)

    def test_an_unusable_frame_fails_even_when_ssim_passes(self) -> None:
        rc, out = self._run_with_verdict("UNUSABLE")
        self.assertEqual(rc, 1, out)
        self.assertIn("planet", out)
        self.assertIn("UNUSABLE", out)


if __name__ == "__main__":
    unittest.main()
