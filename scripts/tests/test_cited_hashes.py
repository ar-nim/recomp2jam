"""Guards for scripts/check-cited-hashes.sh (#1190).

The checker is a developer-workflow script with no boot caller chain, so the
seam is the whole surface: a comment file goes in, an exit status and a
citation report come out. Each scenario replays one shape that a close
comment cites in practice.
"""
from __future__ import annotations

import subprocess
import tempfile
from pathlib import Path

CHECKER = Path(__file__).resolve().parents[1] / "check-cited-hashes.sh"
KNOWN_COMMIT = "b41dde6"
STALE_COMMIT = "1111111111111111111111111111111111111111"


def run_on(body: str) -> subprocess.CompletedProcess[str]:
    with tempfile.TemporaryDirectory() as directory:
        comment = Path(directory) / "comment.md"
        comment.write_text(body, encoding="utf-8")
        return subprocess.run(
            ["bash", str(CHECKER), str(comment)],
            capture_output=True,
            text=True,
            check=False,
        )


def assert_passes(result: subprocess.CompletedProcess[str]) -> None:
    assert result.returncode == 0, result.stdout + result.stderr
    assert "0 stale" in result.stdout, result.stdout


def test_a_function_name_with_a_hex_suffix_is_not_a_commit() -> None:
    result = run_on("The handler is FUN_004441f0 in the 7.55 map.\n")

    assert_passes(result)
    assert "004441f0" not in result.stdout, result.stdout


def test_an_offset_prefixed_by_0x_is_not_a_commit() -> None:
    result = run_on("The function sits at 0x4dae7c, file 0x441f0.\n")

    assert_passes(result)
    assert "4dae7c" not in result.stdout, result.stdout


def test_a_captured_wire_body_is_not_a_commit() -> None:
    result = run_on(
        "S2C 4011 len=8 hex=0000000000000000\n"
        "S2C 4011 len=8 body=04000000\n"
    )

    assert_passes(result)
    assert "0000000000000000" not in result.stdout, result.stdout
    assert "04000000" not in result.stdout, result.stdout


def test_a_sixty_four_character_content_sha_is_not_a_commit() -> None:
    digest = "a" * 64

    result = run_on(f"Captured image content sha {digest}.\n")

    assert_passes(result)
    assert "aaaaaaaa" not in result.stdout, result.stdout


def test_a_sha256_labeled_short_digest_is_not_a_commit() -> None:
    result = run_on("Body hash sha256:004441f0 is a stamp, not a commit.\n")

    assert_passes(result)
    assert "004441f0" not in result.stdout, result.stdout


def test_a_stale_commit_sha_fails_with_line_and_surrounding_words() -> None:
    result = run_on(
        f"Resolved citation: `{KNOWN_COMMIT}`.\n"
        f"The stale commit {STALE_COMMIT} needs a rewrite here.\n"
    )

    assert result.returncode == 1, result.stdout + result.stderr
    assert f"RESOLVED {KNOWN_COMMIT}" in result.stdout, result.stdout
    assert f"STALE {STALE_COMMIT}" in result.stdout, result.stdout
    assert (
        f":2 context: The stale commit {STALE_COMMIT} needs a rewrite here."
        in result.stdout
    ), result.stdout


if __name__ == "__main__":
    test_a_function_name_with_a_hex_suffix_is_not_a_commit()
    test_an_offset_prefixed_by_0x_is_not_a_commit()
    test_a_captured_wire_body_is_not_a_commit()
    test_a_sixty_four_character_content_sha_is_not_a_commit()
    test_a_sha256_labeled_short_digest_is_not_a_commit()
    test_a_stale_commit_sha_fails_with_line_and_surrounding_words()
    print("OK: 6 scenarios passed")
