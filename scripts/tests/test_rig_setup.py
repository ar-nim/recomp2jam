"""Rig setup seams (2026-12-12): rig-setup.sh and the release layout.

Hermetic only: stub server binaries, temp dirs, and free ports. No
Memoryer, Wine boot, or game bytes are touched. The live proof (server
answers, Wine launches, owned-sink capture) is the rig run recorded in
docs/rig-runbook.md, never this file.
"""
from __future__ import annotations

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parents[1]
RIG_SETUP = SCRIPTS_DIR / "rig-setup.sh"
MEMORYER_START = SCRIPTS_DIR / "memoryer-start.sh"


def run(script: Path, args: list[str], env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["bash", str(script), *args],
        capture_output=True,
        text=True,
        env=env,
        timeout=60,
    )


class RigSetupUsageTest(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.env = dict(os.environ)
        self.env.update(
            {
                "MEMORYER_DIR": str(self.root / "memoryer"),
                "MEMORYER_CACHE_DIR": str(self.root / "cache"),
                "RIG_RUN_FULL_DIR": str(self.root / "run-full"),
                "RIG_SETUP_PREFIX": str(self.root / "wine-prefix-ko"),
                "RIG_WINE_INJECTOR_DIR": str(self.root / "injector"),
                "RIG_MEMORYER_PORT": "59995",
                "HOME": str(self.root / "home"),
            }
        )

    def test_unknown_phase_is_a_usage_error(self) -> None:
        result = run(RIG_SETUP, ["bogus"], self.env)
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertIn("usage:", result.stderr)

    def test_probe_fails_loud_when_nothing_is_installed(self) -> None:
        result = run(RIG_SETUP, ["probe"], self.env)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("probe FAIL memoryer-answers", result.stdout)
        self.assertIn("probe FAIL exe-copy", result.stdout)
        self.assertIn("probe FAIL wine-prefix", result.stdout)

    def test_exe_copy_refuses_to_overwrite_a_differing_copy(self) -> None:
        client = self.root / "client"
        client.mkdir()
        (client / "OTwo.exe").write_bytes(b"stub-client-not-the-pinned-exe")
        run_full = Path(self.env["RIG_RUN_FULL_DIR"])
        run_full.mkdir(parents=True)
        sentinel = b"operator-copy-do-not-clobber"
        (run_full / "OTwo.exe").write_bytes(sentinel)
        self.env["RIG_SETUP_CLIENT_DIR"] = str(client)
        result = run(RIG_SETUP, ["exe-copy"], self.env)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("refusing to overwrite", result.stdout + result.stderr)
        self.assertEqual((run_full / "OTwo.exe").read_bytes(), sentinel)

    def test_pinned_hashes_and_relay_rule_are_in_the_script(self) -> None:
        source = RIG_SETUP.read_text(encoding="utf-8")
        # Memoryer 7.2.0 release zip and the 7.55 exe, by sha256.
        self.assertIn("500eb64e0a8826f01fe8352bd7dcc05d239677b5fc604b8b5523f1b56edec3ee", source)
        self.assertIn("83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b", source)
        # Local Memoryer runs with the relay disabled (preflight fact).
        self.assertIn('[Relay] Enabled=false', source.replace("\\s*", ""))
        # Authorize output (the token) is redirected, never printed.
        self.assertIn("authorize-$name.log", source)
        # Probe prints token hashes only.
        self.assertIn("token_sha256_12", source)


class MemoryerStartLayoutTest(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.server = self.root / "server"
        self.server.mkdir()
        self.env = dict(os.environ)
        self.env.update(
            {
                "MEMORYER_DIR": str(self.server),
                "MEMORYER_DUMP_DIR": str(self.root / "dumps"),
                "RIG_MEMORYER_PORT": "59996",
            }
        )

    def test_check_only_without_a_layout_is_a_data_error(self) -> None:
        result = run(MEMORYER_START, ["--check-only"], self.env)
        self.assertEqual(result.returncode, 14, result.stderr)  # RIG_E_DATA
        self.assertIn("rig-setup.sh memoryer", result.stderr)

    def test_check_only_reports_the_release_layout(self) -> None:
        stub = self.server / "Memoryer.Encore"
        stub.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
        stub.chmod(0o755)
        result = run(MEMORYER_START, ["--check-only"], self.env)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("layout release", result.stdout)

    def test_release_layout_launches_the_apphost_with_dump_env(self) -> None:
        observed = self.root / "observed-env.txt"
        stub = self.server / "Memoryer.Encore"
        stub.write_text(
            f"#!/bin/sh\nenv | grep '^DOTNET_Dbg' > '{observed}'\n",
            encoding="utf-8",
        )
        stub.chmod(0o755)
        result = run(MEMORYER_START, [], self.env)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("layout release", result.stdout)
        for _ in range(40):
            if observed.exists():
                break
            import time

            time.sleep(0.1)
        self.assertTrue(observed.exists(), "the start wrapper never ran the apphost")
        written = observed.read_text(encoding="utf-8")
        self.assertIn("DOTNET_DbgEnableMiniDump=1", written)
        self.assertIn("DOTNET_DbgMiniDumpType=2", written)
        self.assertIn("DOTNET_DbgMiniDumpName=", written)


if __name__ == "__main__":
    unittest.main()
