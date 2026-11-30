"""Scenario tests for the atomic issue-close wrapper (#1189).

The wrapper is a developer-workflow script with no boot caller chain, so the
seam is a fake `gh` on PATH: it records arguments and serves canned issue
JSON. No test touches the live tracker.
"""
from __future__ import annotations

import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parents[1]
ISSUE_CLOSE = SCRIPTS / "issue-close.sh"

CLOSE_COMMENT = """## State: Tooling

## Guards

(none -- docs: shell tooling has no Rust behaviour)

## Proof

The wrapper proves its own close order.
"""

STALE_COMMENT = """## State: Tooling

Stale commit 1111111111111111111111111111111111111111 must fail the gate.
"""

FAKE_GH = '''#!/usr/bin/env python3
"""Test double: logs gh calls and serves canned issue JSON from a file."""
import json
import os
import sys

argv = sys.argv[1:]
with open(os.environ["ISSUE_CLOSE_TEST_GH_LOG"], "a", encoding="utf-8") as log:
    log.write(json.dumps(argv) + "\\n")

state_path = os.environ["ISSUE_CLOSE_TEST_STATE"]
with open(state_path, encoding="utf-8") as state_file:
    state = json.load(state_file)

if argv[:2] == ["issue", "comment"]:
    body_file = argv[argv.index("--body-file") + 1]
    with open(body_file, encoding="utf-8") as body_source:
        state["comments"].append({"body": body_source.read()})
elif argv[:2] == ["issue", "close"]:
    if os.environ.get("ISSUE_CLOSE_TEST_NO_CLOSE") != "1":
        state["state"] = "CLOSED"
        state["stateReason"] = "COMPLETED"
elif argv[:2] == ["issue", "view"]:
    print(json.dumps(state))
else:
    sys.exit(2)

with open(state_path, "w", encoding="utf-8") as state_file:
    json.dump(state, state_file)
'''


class IssueCloseTests(unittest.TestCase):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        self.comment = self.directory / "close-comment.md"
        self.comment.write_text(CLOSE_COMMENT, encoding="utf-8")
        self.state = self.directory / "issue.json"
        self.gh_log = self.directory / "gh-calls.jsonl"
        self.reset_state()

        fake_bin = self.directory / "bin"
        fake_bin.mkdir()
        fake_gh = fake_bin / "gh"
        fake_gh.write_text(FAKE_GH, encoding="utf-8")
        fake_gh.chmod(0o755)

        self.env = os.environ.copy()
        self.env.pop("ISSUE_CLOSE_TEST_NO_CLOSE", None)
        self.env["PATH"] = f"{fake_bin}{os.pathsep}{self.env['PATH']}"
        self.env["ISSUE_CLOSE_TEST_GH_LOG"] = str(self.gh_log)
        self.env["ISSUE_CLOSE_TEST_STATE"] = str(self.state)

    def reset_state(self) -> None:
        self.state.write_text(
            json.dumps({"state": "OPEN", "stateReason": None, "comments": []}),
            encoding="utf-8",
        )

    def run_close(self) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [str(ISSUE_CLOSE), "1189", str(self.comment)],
            env=self.env,
            capture_output=True,
            text=True,
            check=False,
        )

    def gh_calls(self) -> list[list[str]]:
        if not self.gh_log.exists():
            return []
        return [
            json.loads(line)
            for line in self.gh_log.read_text(encoding="utf-8").splitlines()
        ]

    def test_a_gated_comment_is_verified_before_the_issue_closes(self) -> None:
        result = self.run_close()

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("state=CLOSED stateReason=COMPLETED", result.stdout)
        calls = self.gh_calls()
        self.assertEqual(
            [call[:2] for call in calls],
            [
                ["issue", "comment"],
                ["issue", "view"],
                ["issue", "close"],
                ["issue", "view"],
            ],
        )
        self.assertEqual(
            calls[2], ["issue", "close", "1189", "--reason", "completed"]
        )
        issue = json.loads(self.state.read_text(encoding="utf-8"))
        self.assertEqual(issue["comments"][-1]["body"], CLOSE_COMMENT)
        self.assertEqual(issue["state"], "CLOSED")

    def test_a_gate_failure_leaves_the_issue_open_with_no_gh_writes(self) -> None:
        self.comment.write_text(STALE_COMMENT, encoding="utf-8")

        result = self.run_close()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("GATE FAILED (cited hashes)", result.stderr)
        self.assertIn("#1189 is still OPEN (no close attempted)", result.stderr)
        self.assertEqual(self.gh_calls(), [])
        issue = json.loads(self.state.read_text(encoding="utf-8"))
        self.assertEqual(issue["state"], "OPEN")
        self.assertEqual(issue["comments"], [])

    def test_an_issue_that_stays_open_after_close_fails_loudly(self) -> None:
        self.env["ISSUE_CLOSE_TEST_NO_CLOSE"] = "1"

        result = self.run_close()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("state=OPEN stateReason=", result.stdout)
        self.assertIn("read back as 'OPEN', not CLOSED", result.stderr)
        issue = json.loads(self.state.read_text(encoding="utf-8"))
        self.assertEqual(issue["state"], "OPEN")


if __name__ == "__main__":
    unittest.main()
