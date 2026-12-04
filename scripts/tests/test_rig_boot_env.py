"""Guards for the shared clean-env seam used by rig driver shells (#498).

A driver that boots through rig-run.sh must not carry the owner's Wayland
session into the child. These tests exercise the shipped helper with a
poisoned environment, check that rig-run.sh still refuses a direct leak, and
name the four driver recipes wired to the helper. No display, sound server,
Memoryer, or game data is touched.
"""
from __future__ import annotations

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parents[1]
BOOT_ENV_HELPER = SCRIPTS / "lib/rig-boot-env.sh"
RIG_RUN = SCRIPTS / "rig-run.sh"

POISONED_SESSION = {
    "WAYLAND_DISPLAY": "wayland-1",
    "XDG_SESSION_TYPE": "wayland",
    "QT_QPA_PLATFORM": "wayland",
    "WAYLAND_SOCKET": "/run/user/1000/wayland-1",
}
STRIPPED_NAMES = tuple(POISONED_SESSION)
DRIVER_RECIPES = (
    "planet-to-waiting.sh",
    "rig-wine-run.sh",
    "rig-afk.sh",
    "ci-input-rig.sh",
)


def poisoned_environment() -> dict[str, str]:
    """An owner session with two variables a boot must preserve."""
    environment = os.environ.copy()
    environment.update(POISONED_SESSION)
    environment["DISPLAY"] = ":99"
    environment["RIG_BOOT_ENV_PROBE"] = "kept"
    return environment


def boot_child_environment() -> dict[str, str]:
    """Ask the shipped helper what a boot child would inherit."""
    result = subprocess.run(
        ["bash", str(BOOT_ENV_HELPER), "probe"],
        capture_output=True,
        text=True,
        env=poisoned_environment(),
        check=False,
    )
    if result.returncode != 0:
        raise AssertionError(f"boot-env probe failed: {result.stderr}")
    return dict(
        line.split("=", 1)
        for line in result.stdout.splitlines()
        if "=" in line
    )


class RigBootEnvGuard(unittest.TestCase):
    def test_poisoned_owner_session_is_absent_from_the_boot_command(self) -> None:
        child = boot_child_environment()

        for name in STRIPPED_NAMES:
            self.assertNotIn(name, child, f"{name} reached the boot child")
        self.assertEqual(child.get("DISPLAY"), ":99")
        self.assertEqual(child.get("RIG_BOOT_ENV_PROBE"), "kept")

    def test_direct_rig_run_still_refuses_a_leaked_wayland_display(self) -> None:
        environment = poisoned_environment()
        environment.pop("DISPLAY", None)
        with tempfile.TemporaryDirectory() as out_dir:
            result = subprocess.run(
                ["bash", str(RIG_RUN), "run", ":99", out_dir, "--", "true"],
                capture_output=True,
                text=True,
                env=environment,
                check=False,
            )

        self.assertEqual(result.returncode, 10, result.stderr)
        self.assertIn("WAYLAND_DISPLAY is set", result.stderr)

    def test_boot_driver_recipes_use_the_shared_clean_env_entry_point(self) -> None:
        for recipe in DRIVER_RECIPES:
            source = (SCRIPTS / recipe).read_text(encoding="utf-8")
            self.assertIn("rig-boot-env.sh\" exec", source, f"{recipe} bypasses the helper")


if __name__ == "__main__":
    unittest.main()
