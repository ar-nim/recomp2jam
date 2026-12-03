"""Keep the EXE opcode census complete and honest.

The oracle is the pinned id/handler list extracted from `FUN_00558080`
(file `0x158080`); its REA evidence ids are in the data file header. CI has
no exe and no REA, so the data file is the CI-safe copy of that static read.
A codec count is read from `crates/o2jam-net/src`: only concrete message
declarations count, never a wire enum variant alone. No install data is read.
"""

from __future__ import annotations

import re
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
ORACLE = REPO / "scripts/data/exe-dispatch-ids.txt"
CENSUS = REPO / "docs/pins/opcode-census.md"
NET_SOURCES = REPO / "crates/o2jam-net/src"

COMMAND_DECLARATION = re.compile(
    r"const COMMAND: u16\s*=\s*(0x[0-9a-fA-F]+|\d+)\s*;"
)
EMPTY_MESSAGE = re.compile(
    r"(?:empty_message|song_empty)!\(\s*[A-Za-z0-9_]+\s*,\s*(\d+)"
)
NAMED_COMMAND = re.compile(r"pub const [A-Z0-9_]*COMMAND: u16\s*=\s*(\d+)\s*;")
SKILL_LIST_EVENT = re.compile(r"skill_list_event!\(\s*[A-Za-z0-9_]+\s*,\s*(\d+)")

# Row cells: id, hex, handler VA, codec, status, next step.
CENSUS_CELL_COUNT = 6
EXPECTED_EXE_ID_COUNT = 82


def read_exe_dispatch() -> dict[int, str]:
    """Return the pinned EXE id -> handler VA map."""
    result: dict[int, str] = {}
    for line in ORACLE.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) != 3:
            raise ValueError(f"bad oracle row: {line!r}")
        opcode, _, handler = fields
        result[int(opcode)] = handler.strip("`")
    return result


def read_census_rows() -> dict[int, tuple[str, str]]:
    """Return census id -> (handler VA, status) from the markdown table."""
    result: dict[int, tuple[str, str]] = {}
    for line in CENSUS.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|"):
            continue
        cells = [cell.strip().strip("`") for cell in line.strip().strip("|").split("|")]
        if len(cells) != CENSUS_CELL_COUNT or not cells[0].isdigit():
            continue
        result[int(cells[0])] = (cells[2], cells[4])
    return result


def read_declared_codec_ids() -> set[int]:
    """Collect opcodes declared by concrete codec types in o2jam-net."""
    result: set[int] = set()
    for path in NET_SOURCES.rglob("*.rs"):
        source = path.read_text(encoding="utf-8")
        for match in SKILL_LIST_EVENT.finditer(source):
            result.add(int(match.group(1), 0))
        for line in source.splitlines():
            code = line.split("//")[0]
            match = COMMAND_DECLARATION.search(code)
            if match:
                result.add(int(match.group(1), 0))
            match = EMPTY_MESSAGE.search(code)
            if match:
                result.add(int(match.group(1), 0))
            match = NAMED_COMMAND.search(code)
            if match:
                result.add(int(match.group(1), 0))
    return result


def uncovered_ids(
    exe_ids: set[int],
    rows: dict[int, tuple[str, str]],
    codec_ids: set[int],
) -> list[int]:
    """List EXE ids with neither a codec nor a row marked OPEN."""
    return sorted(
        opcode
        for opcode in exe_ids
        if opcode not in codec_ids
        and rows.get(opcode, ("", ""))[1] != "OPEN"
    )


class OpcodeCensusTests(unittest.TestCase):
    def test_oracle_holds_the_full_static_dispatch_read(self) -> None:
        self.assertEqual(len(read_exe_dispatch()), EXPECTED_EXE_ID_COUNT)

    def test_every_dispatched_id_has_a_census_row(self) -> None:
        exe_ids = set(read_exe_dispatch())
        rows = read_census_rows()

        self.assertEqual(sorted(exe_ids - rows.keys()), [])

    def test_every_exe_id_has_a_codec_or_an_open_row(self) -> None:
        exe_ids = set(read_exe_dispatch())
        rows = read_census_rows()
        codec_ids = read_declared_codec_ids()

        self.assertEqual(uncovered_ids(exe_ids, rows, codec_ids), [])

    def test_census_rows_name_only_dispatched_ids(self) -> None:
        exe_ids = set(read_exe_dispatch())
        rows = read_census_rows()

        self.assertEqual(sorted(rows.keys() - exe_ids), [])

    def test_census_handler_vas_match_the_exe_oracle(self) -> None:
        mismatches = [
            opcode
            for opcode, handler in read_exe_dispatch().items()
            if read_census_rows().get(opcode, ("", ""))[0] != handler
        ]

        self.assertEqual(mismatches, [])

    def test_missing_open_row_is_detected(self) -> None:
        # Synthetic so the self-check does not depend on a real codec gap
        # surviving elsewhere in the census.
        opcode = 99999
        rows = {opcode: ("0x0", "PINNED")}

        self.assertEqual(
            uncovered_ids({opcode}, rows, set()),
            [opcode],
            "a codec-gap row not marked OPEN must fail the check",
        )
        rows[opcode] = ("0x0", "OPEN")
        self.assertEqual(
            uncovered_ids({opcode}, rows, set()),
            [],
            "the same row marked OPEN must pass the check",
        )


if __name__ == "__main__":
    unittest.main()
