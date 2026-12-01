#!/usr/bin/env python3
"""Scripts use only the tool baseline that is already installed.

Owner rule (2026-12-02): do not add dependencies. A script that needs
arithmetic uses `awk`; JSON is parsed with `python3` or `gh --jq`; CSV/TSV is
built with `paste`/`awk`. The tools below were each wanted once and are not on
this machine, so a reference to one is a latent failure — `bc` silently summed
to 0 and made a landing script refuse a clean suite of 1793 tests.

Baseline in use (all present): bash, coreutils (awk, sed, grep, mktemp,
realpath, timeout, flock, paste), python3, git, cargo, gh (with --jq), ffmpeg,
ImageMagick (convert, magick, import), shellcheck, node.
"""

import re
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPTS = REPO / "scripts"

# Tools that are referenced once by wish, not by need. Each is absent here.
FORBIDDEN = {
    "bc": "sum with awk: ... | awk '{s+=$1} END {print s+0}'",
    "yq": "parse with python3 or gh --jq",
    "pv": "pipe progress is not needed",
    "socat": "use the python proxy in ~/scratch or a socket in python3",
    "xmllint": "parse with python3",
    "xpath": "parse with python3",
    "xmlstarlet": "parse with python3",
    "jqp": "use gh --jq or python3",
}

# A mention inside prose or a comment is fine; a command position is not.
COMMAND_POSITION = re.compile(
    r"(?:^|[|;&(`]\s*|\$\()\s*(" + "|".join(FORBIDDEN) + r")\b", re.M
)


def script_files():
    """Every script except this audit, which names the forbidden tools."""
    out = []
    for pattern in ("*.sh", "*.py"):
        out.extend(SCRIPTS.rglob(pattern))
    me = Path(__file__).resolve()
    return sorted(p for p in out if p.resolve() != me)


def code_lines(path: Path):
    """Lines that are not comments or docstring prose."""
    for line in path.read_text(errors="ignore").splitlines():
        stripped = line.strip()
        if stripped.startswith("#"):
            continue
        yield line


class ScriptToolBaseline(unittest.TestCase):
    def test_no_script_calls_a_tool_outside_the_baseline(self):
        offenders = []
        for path in script_files():
            for line in code_lines(path):
                match = COMMAND_POSITION.search(line)
                if match:
                    tool = match.group(1)
                    offenders.append(
                        f"{path.relative_to(REPO)}: uses `{tool}` — {FORBIDDEN[tool]}"
                    )
        self.assertEqual(offenders, [], "\n".join(offenders))

    def test_the_rule_detects_a_real_violation(self):
        # prove the detector bites: a synthetic line in command position
        sample = "sum=$(echo 1 2 | paste -sd+ - | bc)"
        self.assertIsNotNone(
            COMMAND_POSITION.search(sample),
            "the detector must catch a pipeline into bc",
        )

    def test_prose_mention_is_allowed(self):
        # worktree-setup.sh explains why rsync/cp -a is used; prose is fine
        self.assertIsNone(COMMAND_POSITION.search("    # (cp -a, since rsync is absent)"))


if __name__ == "__main__":
    unittest.main()
