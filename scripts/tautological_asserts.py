"""Find `assert_eq!` calls whose two sides are the same token (#1214)."""

from __future__ import annotations

import re
import sys
from pathlib import Path

MARK = "assert_eq!"
IDENTIFIER = re.compile(r"[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*")


def split_arguments(body: str) -> list[str]:
    """Split one call body at its top-level commas."""
    depth = 0
    parts: list[str] = []
    current: list[str] = []
    for char in body:
        if char in "([{":
            depth += 1
        elif char in ")]}":
            depth -= 1
        if char == "," and depth == 0:
            parts.append("".join(current).strip())
            current = []
            continue
        current.append(char)
    parts.append("".join(current).strip())
    return parts


def call_body(line: str, at: int) -> str | None:
    """Return the argument text of the call starting at `at`, or None."""
    open_paren = line.find("(", at)
    if open_paren < 0:
        return None
    depth = 0
    for offset in range(open_paren, len(line)):
        if line[offset] == "(":
            depth += 1
        elif line[offset] == ")":
            depth -= 1
            if depth == 0:
                return line[open_paren + 1 : offset]
    return None


def main(argv: list[str]) -> int:
    failures: list[tuple[str, int, str]] = []
    candidates: list[tuple[str, int, str]] = []
    for name in argv:
        path = Path(name)
        try:
            source = path.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError):
            continue
        for number, line in enumerate(source.splitlines(), start=1):
            at = line.find(MARK)
            if at < 0:
                continue
            body = call_body(line, at)
            if body is None:
                continue
            parts = split_arguments(body)
            if len(parts) < 2:
                continue
            left, right = parts[0], parts[1]
            if left == right:
                failures.append((str(path), number, line.strip()))
            elif IDENTIFIER.fullmatch(left) and right.isupper():
                candidates.append((str(path), number, line.strip()))

    for path, number, text in failures:
        print(f"FAIL {path}:{number}: same token on both sides: {text}")
    if failures:
        print(f"check-tautological-asserts: {len(failures)} guard(s) cannot fail on what they name")
        return 1
    if candidates:
        print(f"review candidates: {len(candidates)} assertion(s) take a production constant as expected side")
        for path, number, text in candidates[:10]:
            print(f"  {path}:{number}: {text}")
    print("check-tautological-asserts: no self-comparing guard found")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
