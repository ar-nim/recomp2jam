"""Guards for scripts/check-shell-patterns.sh.

A `pkill -f` pattern that can match its own command line kills the shell
that runs it (docs/agents/agent-habits.md). The checker must fail the
literal form and pass the two safe forms: a bracket class and a variable.
"""
from __future__ import annotations

import subprocess
import tempfile
from pathlib import Path

CHECKER = Path(__file__).resolve().parents[1] / "check-shell-patterns.sh"


def run_on(body: str) -> subprocess.CompletedProcess[str]:
    with tempfile.TemporaryDirectory() as directory:
        script = Path(directory) / "probe.sh"
        script.write_text("#!/usr/bin/env bash\n" + body)
        return subprocess.run(
            ["bash", str(CHECKER), str(script)],
            capture_output=True,
            text=True,
            check=False,
        )


def test_a_literal_pattern_fails_and_names_the_file() -> None:
    result = run_on("pkill -f 'Xvfb :192'\n")
    assert result.returncode == 1, result
    assert "probe.sh:2" in result.stderr, result.stderr
    assert "Xvfb :192" in result.stderr, result.stderr


def test_a_bracket_class_passes() -> None:
    result = run_on("pkill -f 'Xvfb :19[2]'\n")
    assert result.returncode == 0, result.stderr


def test_a_variable_pattern_passes() -> None:
    result = run_on('pkill -f "$PATTERN"\n')
    assert result.returncode == 0, result.stderr


def test_a_comment_about_the_trap_passes() -> None:
    result = run_on("# never write pkill -f 'Xvfb :192' here\n")
    assert result.returncode == 0, result.stderr


if __name__ == "__main__":
    test_a_literal_pattern_fails_and_names_the_file()
    test_a_bracket_class_passes()
    test_a_variable_pattern_passes()
    test_a_comment_about_the_trap_passes()
    print("OK")
