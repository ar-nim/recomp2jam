"""close-spec.sh must count every unchecked story row (issue audit 2026-12-30).

Spec bodies write story rows as bullets (``- [ ]``) or as numbered lines
(``12. [ ]``). The script read only the bullet form, so #178 and #179
reported closable while numbered rows were open. The test reads the
production pattern out of the script and applies it to fixture bodies, so a
future edit of the pattern is checked here and nowhere else.
"""

import re
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "close-spec.sh"


def production_regex() -> str:
    text = SCRIPT.read_text(encoding="utf-8")
    match = re.search(r"^readonly UNCHECKED_ROW_REGEX='(.+)'$", text, re.M)
    if match is None:
        raise AssertionError("close-spec.sh no longer defines UNCHECKED_ROW_REGEX")
    return match.group(1)


def unchecked_lines(body: str) -> list:
    pattern = re.compile(production_regex())
    return [line for line in body.splitlines() if pattern.search(line)]


class CloseSpecCountsEveryUncheckedRow(unittest.TestCase):
    def test_numbered_rows_count(self):
        body = "1. [x] done\n2. [ ] open\n12. [ ] also open\n"
        self.assertEqual(len(unchecked_lines(body)), 2)

    def test_bullet_rows_still_count(self):
        body = "- [x] done\n- [ ] open\n"
        self.assertEqual(len(unchecked_lines(body)), 1)

    def test_checked_and_indented_rows_do_not_count(self):
        body = "3. [x] done\n- [x] done\n  - [ ] nested\n"
        self.assertEqual(unchecked_lines(body), [])

    def test_178_and_179_shapes_are_caught(self):
        body = "31. [x] landed\n32. [x] landed\n33. [ ] one open row\n"
        self.assertEqual(len(unchecked_lines(body)), 1)


if __name__ == "__main__":
    unittest.main()
