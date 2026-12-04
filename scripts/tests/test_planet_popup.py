"""Synthetic frames for the NORMAL-mode popup detector (no game art)."""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

from PIL import Image, ImageDraw

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS / "lib"))

import planet_popup  # noqa: E402  (path set above for the in-repo helper)


# Measured on the channel-popup capture cited in docs/parity/scene-parity-gate.md.
OK_FACE_HALF_WIDTH = 8


def write_frame(
    directory: Path, colour: tuple[int, int, int], *, ok_face: bool = False
) -> Path:
    image = Image.new("RGB", (800, 600), colour)
    if ok_face:
        aim = planet_popup.popup_state.aim("normal-mode-ok")
        ImageDraw.Draw(image).rectangle(
            (
                aim.x - OK_FACE_HALF_WIDTH,
                aim.y - OK_FACE_HALF_WIDTH,
                aim.x + OK_FACE_HALF_WIDTH,
                aim.y + OK_FACE_HALF_WIDTH,
            ),
            fill=(181, 178, 181),
        )
    path = directory / "planet.png"
    image.save(path)
    return path


class PlanetPopupTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)

    def test_blue_message_box_with_its_ok_face_is_detected(self) -> None:
        frame = write_frame(self.directory, (0, 105, 165), ok_face=True)
        self.assertTrue(planet_popup.popup_is_up(frame))

    def test_blue_promo_lookalike_without_an_ok_face_is_not_a_popup(self) -> None:
        frame = write_frame(self.directory, (0, 105, 165))
        self.assertFalse(planet_popup.popup_is_up(frame))

    def test_plain_planet_frame_is_not_a_popup(self) -> None:
        frame = write_frame(self.directory, (33, 26, 52))
        self.assertFalse(planet_popup.popup_is_up(frame))


if __name__ == "__main__":
    unittest.main()
