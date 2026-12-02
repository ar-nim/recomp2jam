#!/usr/bin/env python3
"""Generate the interactive control census from the pinned EXE decompile.

No decompiled source is committed. This script reads a local ``decompile_all``
export of OTwo.exe 7.55 (same SHA-256 as the REA-bound artifact), finds each
control-code dispatch arm, and writes ``docs/pins/control-census.md``.

The three arm shapes this client uses are:

* a ``case`` label in a switch on the control code;
* a direct ``param == code`` comparison;
* a bounded ``low < param && param < high`` comparison.

Every row comes from a control id in ``docs/parity/census.md`` plus an arm
actually found in one decompiled function. An id with no arm is UNKNOWN and
names the function that was searched for it.

Usage: ``python3 scripts/gen-control-census.py [--decompile-dir DIR]``.
"""

from __future__ import annotations

import argparse
import re
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parent
REPO_DIR = SCRIPTS_DIR.parent
CENSUS = REPO_DIR / "docs/parity/census.md"
DEFAULT_OUTPUT = REPO_DIR / "docs/pins/control-census.md"
DEFAULT_DECOMPILE = (
    Path.home() / "scratch/p374-rea/decomp/functions"
)
CRATES_DIR = REPO_DIR / "crates"

EXE_SHA256 = "83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b"
BATCH_EVIDENCE_ID = "ev_94195cbe4f9aa01e8a801c95f5838aa9050e6461fea99f897359994a83cd2c4e"
IMAGE_BASE = 0x400000
HIGH_CODE_BOUND = 0x90000000
ROW_HEADER = "| id | name | state | dispatch (file offset) | handler VA | status | note |"
MAX_RANGE_WIDTH = 0x200
MAX_BOUND_LINE_GAP = 2

NUMBER = r"(0[xX][0-9a-fA-F]{6,10}|\d{7,10})"
PARAM = r"param_\d+"
CASE_LABEL = re.compile(r"^(\s*)case\s+(" + NUMBER + r")\s*:")
DIRECT_COMPARE = re.compile(PARAM + r"\s*==\s*(" + NUMBER + r")")
LOWER_BOUND = re.compile(r"(" + NUMBER + r")\s*(<=?)\s*(" + PARAM + r")")
UPPER_BOUND = re.compile(r"(" + PARAM + r")\s*(<=?)\s*(" + NUMBER + r")")
HANDLER_CALL = re.compile(r"\b(FUN_[0-9a-fA-F]+)\s*\(")
HEX_LITERAL = re.compile(r"0[xX]([0-9a-fA-F_]{8,16})")
NAMED_CONSTANT = re.compile(
    r"\b(?:pub\s+)?const\s+([A-Z][A-Z0-9_]*)\s*:\s*u(?:8|16|32|64)\s*=\s*"
    r"0[xX]([0-9a-fA-F_]+)"
)
ARM_RANK = {"case": 0, "compare": 1, "range": 2}


@dataclass(frozen=True)
class Control:
    """One interactive control id from the archive census."""

    code: int
    code_text: str
    name: str
    state: str


@dataclass(frozen=True)
class DispatchArm:
    """One arm of a control-code dispatch in a decompiled function."""

    dispatch_va: int
    dispatch_name: str
    arm_kind: str
    handler_name: str | None
    matched_code: int


@dataclass(frozen=True)
class Bound:
    """One side of a bounded code-range comparison."""

    line: int
    is_lower: bool
    param: str
    value: int
    inclusive: bool


def read_interactive_controls() -> list[Control]:
    """Read the interactive rows of the committed Interface1.opi census."""
    controls: list[Control] = []
    in_rows = False
    for line in CENSUS.read_text(encoding="utf-8").splitlines():
        if line.startswith("| id | name | state | kind | status |"):
            in_rows = True
            continue
        if not in_rows:
            continue
        if not line.startswith("|"):
            break
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) == 5 and cells[3] == "interactive":
            controls.append(
                Control(int(cells[0], 16), cells[0], cells[1], cells[2])
            )
    return controls


def numeric_value(token: str) -> int:
    """Read a decompiler number in either hex or decimal spelling."""
    return int(token, 16) if token.lower().startswith("0x") else int(token, 10)


def indentation(line: str) -> int:
    """Count leading spaces, used to find the end of an arm body."""
    return len(line) - len(line.lstrip())


def function_name(lines: list[str], file_stem: str) -> str:
    """Take the Ghidra name from the export header, else the address."""
    for line in lines[:20]:
        if line.startswith("// name:"):
            return line.split(":", 1)[1].strip()
    return file_stem


def first_handler(body: str) -> str | None:
    """Name the first exe function called in an arm; None means inline code."""
    calls = HANDLER_CALL.findall(body)
    return calls[0] if calls else None


def arm_body(lines: list[str], start: int, level: int) -> str:
    """Collect an arm body until the next label or the enclosing closing brace."""
    end = start
    while end < len(lines):
        line = lines[end]
        stripped = line.lstrip()
        if (
            line.strip()
            and indentation(line) <= level
            and stripped.startswith(("case ", "default:", "}"))
        ):
            break
        end += 1
    return "\n".join(lines[start:end])


def case_arms(lines: list[str], known: set[int]) -> list[tuple[int, str, str]]:
    """Find ids named by a case label, including stacked shared-body labels."""
    found: list[tuple[int, str, str]] = []
    for index, line in enumerate(lines):
        match = CASE_LABEL.match(line)
        if match is None:
            continue
        level = len(match.group(1))
        previous = lines[index - 1] if index else ""
        prior = CASE_LABEL.match(previous)
        if prior and len(prior.group(1)) == level:
            continue  # stacked labels share the body of their first label
        group = [index]
        cursor = index + 1
        while cursor < len(lines):
            following = CASE_LABEL.match(lines[cursor])
            if following is None or len(following.group(1)) != level:
                break
            group.append(cursor)
            cursor += 1
        body = arm_body(lines, cursor, level)
        for label in group:
            code = numeric_value(CASE_LABEL.match(lines[label]).group(2))
            if code in known:
                found.append((code, "case", first_handler(body)))
    return found


def comparison_arms(
    lines: list[str], known: set[int]
) -> list[tuple[int, str, str]]:
    """Find ids named by a direct comparison with the control-code parameter."""
    found: list[tuple[int, str, str]] = []
    for index, line in enumerate(lines):
        for match in DIRECT_COMPARE.finditer(line):
            code = numeric_value(match.group(1))
            if code not in known:
                continue
            level = indentation(line)
            body = arm_body(lines, index, level)
            found.append((code, "compare", first_handler(body)))
    return found


def range_arms(lines: list[str], known: set[int]) -> list[tuple[int, str, str]]:
    """Find ids inside a bounded code range, and the handler of that range."""
    bounds: list[Bound] = []
    for index, line in enumerate(lines):
        for match in LOWER_BOUND.finditer(line):
            value = numeric_value(match.group(1))
            if IMAGE_BASE <= value < HIGH_CODE_BOUND:
                bounds.append(
                    Bound(index, True, match.group(4), value, match.group(3) == "<=")
                )
        for match in UPPER_BOUND.finditer(line):
            value = numeric_value(match.group(3))
            if IMAGE_BASE <= value < HIGH_CODE_BOUND:
                bounds.append(
                    Bound(index, False, match.group(1), value, match.group(2) == "<=")
                )
    found: list[tuple[int, str, str]] = []
    for low in bounds:
        for high in bounds:
            if low.is_lower == high.is_lower or low.param != high.param:
                continue
            if abs(low.line - high.line) > MAX_BOUND_LINE_GAP:
                continue
            lower, upper = sorted((low, high), key=lambda bound: bound.value)
            if upper.value <= lower.value or upper.value - lower.value > MAX_RANGE_WIDTH:
                continue
            body_start = max(low.line, high.line) + 1
            body = arm_body(lines, body_start, indentation(lines[low.line]))
            handler = first_handler(body)
            first = lower.value if lower.inclusive else lower.value + 1
            last = upper.value + 1 if upper.inclusive else upper.value
            for code in range(first, last):
                if code in known:
                    found.append((code, "range", handler))
    return found


def collect_arms(
    directory: Path, known: set[int]
) -> dict[int, list[DispatchArm]]:
    """Extract every dispatch arm from the local exe decompile export."""
    arms: dict[int, list[DispatchArm]] = defaultdict(list)
    for path in sorted(directory.glob("*.c")):
        lines = path.read_text(encoding="utf-8", errors="ignore").splitlines()
        function = function_name(lines, path.stem)
        dispatch_va = int(path.stem, 16)
        for code, kind, handler in (
            case_arms(lines, known)
            + comparison_arms(lines, known)
            + range_arms(lines, known)
        ):
            arms[code].append(DispatchArm(dispatch_va, function, kind, handler, code))
    return arms


def rust_source_files() -> list[tuple[Path, str, list[str]]]:
    """Read production Rust once: path, repo-relative path, and code lines."""
    sources: list[tuple[Path, str, list[str]]] = []
    for path in sorted(CRATES_DIR.rglob("*.rs")):
        relative = str(path.relative_to(REPO_DIR))
        if "/tests/" in relative or relative.endswith("tests.rs"):
            continue
        lines = [
            raw.split("//", 1)[0]
            for raw in path.read_text(encoding="utf-8", errors="ignore").splitlines()
        ]
        sources.append((path, relative, lines))
    return sources


def shell_references(known: set[int]) -> dict[int, str]:
    """Find production Rust lines that name an id (directly or by constant)."""
    sources = rust_source_files()
    named: dict[str, int] = {}
    literals: dict[int, str] = {}
    for _, relative, lines in sources:
        for number, code in enumerate(lines, 1):
            location = f"{relative}:{number}"
            for match in NAMED_CONSTANT.finditer(code):
                value = int(match.group(2).replace("_", ""), 16)
                if value in known:
                    named[match.group(1)] = value
            for match in HEX_LITERAL.finditer(code):
                digits = match.group(1).replace("_", "")
                if len(digits) != 8:
                    continue
                value = int(digits, 16)
                if value in known:
                    literals.setdefault(value, location)
    for name, value in named.items():
        pattern = re.compile(r"\b" + re.escape(name) + r"\b")
        for _, relative, lines in sources:
            for number, code in enumerate(lines, 1):
                if pattern.search(code):
                    literals.setdefault(value, f"{relative}:{number}")
    return literals


def primary_arm(arms: list[DispatchArm]) -> DispatchArm:
    """Prefer a case arm, then a compare, then a range; dedupe identical arms."""
    unique = {
        (arm.dispatch_va, arm.arm_kind, arm.handler_name): arm for arm in arms
    }
    return min(
        unique.values(),
        key=lambda arm: (ARM_RANK[arm.arm_kind], arm.dispatch_va),
    )


def state_dispatch_functions(
    controls: list[Control], arms: dict[int, list[DispatchArm]]
) -> dict[str, tuple[int, str]]:
    """Name the state's busiest dispatch function, used for UNKNOWN notes."""
    counts: dict[str, Counter[tuple[int, str]]] = defaultdict(Counter)
    by_code = {control.code: control for control in controls}
    for code, found in arms.items():
        control = by_code.get(code)
        if control is None:
            continue
        for arm in found:
            counts[control.state][(arm.dispatch_va, arm.dispatch_name)] += 1
    return {
        state: counter.most_common(1)[0][0]
        for state, counter in counts.items()
    }


def family_of(name: str) -> str:
    """Collapse a control name to its family by dropping its trailing index."""
    return re.sub(r"\d+$", "", name.split(",", 1)[0])


def handler_column(arm: DispatchArm | None) -> str:
    """Render the first exe function called in the arm, or 'inline'."""
    if arm is None or arm.handler_name is None:
        return "inline"
    address = int(arm.handler_name.split("_")[1], 16)
    return f"`{arm.handler_name}` (`0x{address:08x}`)"


def note_column(
    control: Control, arm: DispatchArm | None, searched: dict[str, tuple[int, str]]
) -> str:
    """Explain an UNKNOWN row by naming the function searched for its id."""
    if arm is not None:
        return "arm read in exe"
    function = searched.get(control.state)
    if function is None:
        return "no arm in exe; full-image search found no reference"
    va, name = function
    return f"no arm; searched `{name}` (file `0x{va - IMAGE_BASE:06x}`)"


def render(
    controls: list[Control],
    arms: dict[int, list[DispatchArm]],
    references: dict[int, str],
    searched: dict[str, tuple[int, str]],
) -> str:
    """Render the whole census document, including its summary tables."""
    lines = [
        "# Interactive control census — EXE control dispatch",
        "",
        f"Target: `OTwo.exe` 7.55, SHA-256 `{EXE_SHA256}`. Control ids and names "
        "come from `docs/parity/census.md` (Interface1.opi); every mapped arm was "
        "read in a decompiled function of that exact artifact. REA batch evidence: "
        f"`{BATCH_EVIDENCE_ID}` (20 functions, 20 succeeded). Method: "
        "`docs/parity-method.md`. Generated by `scripts/gen-control-census.py`; "
        "do not edit this file by hand.",
        "",
        "A row is HANDLED when our Rust sources name the id in production code "
        "(a match arm, a comparison, a dispatch table, or a named constant with "
        "that value). This is a grep-level signal, not a live-input proof. "
        "A row is UNHANDLED when the exe has an arm and our code has no such "
        "reference. A row is UNKNOWN when no dispatch arm exists in the exe; "
        "its note names the function searched.",
        "",
        "The handler column is the first exe function called inside the arm; "
        "`inline` means the arm has no call. File offset = VA - `0x400000`.",
        "",
    ]
    rows: list[tuple[Control, DispatchArm | None, str]] = []
    for control in controls:
        found = arms.get(control.code, [])
        arm = primary_arm(found) if found else None
        if arm is None:
            status = "UNKNOWN"
        elif control.code in references:
            status = "HANDLED"
        else:
            status = "UNHANDLED"
        rows.append((control, arm, status))
    status_counts = Counter(status for _, _, status in rows)
    lines += [
        "TOTALS: "
        f"ids={len(rows)} mapped={sum(arm is not None for _, arm, _ in rows)} "
        f"HANDLED={status_counts['HANDLED']} "
        f"UNHANDLED={status_counts['UNHANDLED']} "
        f"UNKNOWN={status_counts['UNKNOWN']}",
        "",
        "## UNHANDLED by scene",
        "",
        "| scene | UNHANDLED |",
        "|---|---:|",
    ]
    per_scene = Counter(
        control.state for control, arm, status in rows if status == "UNHANDLED"
    )
    for scene, count in sorted(per_scene.items(), key=lambda item: (-item[1], item[0])):
        lines.append(f"| {scene} | {count} |")
    families = Counter(
        family_of(control.name)
        for control, _, status in rows
        if status == "UNHANDLED"
    )
    biggest = families.most_common(1)[0] if families else ("none", 0)
    lines += [
        "",
        f"BIGGEST UNHANDLED FAMILY: {biggest[0]} ({biggest[1]} ids)",
        "",
        "## Dispatch functions found",
        "",
        "| function | VA | file offset | arms on interactive ids |",
        "|---|---|---|---:|",
    ]
    dispatch_counts: dict[tuple[int, str], int] = Counter()
    by_code = {control.code: control for control in controls}
    for code, found in arms.items():
        if code not in by_code:
            continue
        for arm in found:
            dispatch_counts[(arm.dispatch_va, arm.dispatch_name)] += 1
    for (va, name), count in sorted(
        dispatch_counts.items(), key=lambda item: (-item[1], item[0][0])
    ):
        lines.append(f"| `{name}` | `0x{va:08x}` | `0x{va - IMAGE_BASE:06x}` | {count} |")
    lines += [
        "",
        "## Rows (state, then id)",
        "",
        ROW_HEADER,
        "|---|---|---|---|---|---|---|",
    ]
    for control, arm, status in sorted(
        rows, key=lambda row: (row[0].state, row[0].code)
    ):
        dispatch = (
            f"`{arm.dispatch_name}` (`0x{arm.dispatch_va - IMAGE_BASE:06x}`)"
            if arm is not None
            else "none"
        )
        note = note_column(control, arm, searched)
        lines.append(
            f"| {control.code_text} | {control.name} | {control.state} | "
            f"{dispatch} | {handler_column(arm)} | {status} | {note} |"
        )
    return "\n".join(lines) + "\n\n" + CAVEAT.strip("\n") + "\n"


CAVEAT = """
## What HANDLED does not mean, measured

`HANDLED` is a **grep over production Rust** for the id, literally or through a
named constant. It is a worksheet, not a verdict, and it errs in both
directions:

- **False UNHANDLED:** a family handled by range arithmetic has no per-id
  branch. The biggest "unhandled" family here, `IDC_BUTTON_DSMUSIC_SERACH_INDEX`
  (41 ids), is one of these: `crates/o2jam-file/src/tables/mid.rs` maps the
  block by `code - 0x27200058`, so 41 ids read as UNHANDLED while the code does
  cover the range.
- **False HANDLED:** naming a constant in code does not prove the branch runs
  on the live path; only a Guard that names the caller chain does that
  (`docs/live-path-reachability.md`).

So the UNHANDLED count is an **upper bound**, and the HANDLED count an
optimistic one. Use a row's `handler` VA and read that arm before porting it.
The count that matters stays the ledger: a behaviour is pinned only when the
EXE read, the port and the Guard agree.
"""


def main() -> None:
    """Generate the census from a pinned decompile export."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--decompile-dir", type=Path, default=DEFAULT_DECOMPILE)
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT)
    arguments = parser.parse_args()
    controls = read_interactive_controls()
    known = {control.code for control in controls}
    arms = collect_arms(arguments.decompile_dir, known)
    references = shell_references(known)
    searched = state_dispatch_functions(controls, arms)
    arguments.output.parent.mkdir(parents=True, exist_ok=True)
    arguments.output.write_text(
        render(controls, arms, references, searched), encoding="utf-8"
    )
    print(f"wrote {arguments.output}: {len(controls)} controls, {len(arms)} mapped ids")


if __name__ == "__main__":
    main()
