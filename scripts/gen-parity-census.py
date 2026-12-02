#!/usr/bin/env python3
"""Generate the Interface1.opi parity census from archive data and the scene TSV.

The subject-to-scene map lives in ``scripts/parity-census-scenes.tsv``; this
script reads it on every run. A subject absent from that file, mapped to the
reserved ``unknown`` scene, or mapped to more than one scene is reported as
UNKNOWN instead of being guessed.

Run: ``python3 scripts/gen-parity-census.py``. Use ``--output`` to render to a
different file (the committed-file guard does this in a temporary directory).
"""

from __future__ import annotations

import argparse
import hashlib
import os
import re
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parent
REPO_DIR = SCRIPTS_DIR.parent
SCENES_TSV = SCRIPTS_DIR / "parity-census-scenes.tsv"
DEFAULT_OUTPUT = REPO_DIR / "docs/parity/census.md"
ARCHIVE_RELATIVE_PATH = Path("O2Jam/Image/Interface1.opi")
UNKNOWN = "UNKNOWN"
NO_SUBJECT = "NOSUBJECT"
INTERACTIVE_KINDS = frozenset(
    {"BUTTON", "BUTTON2", "EDIT", "SCROLL", "LIST", "STATE"}
)
DEFINITION_LINE = re.compile(
    r"^\s*(?://\s*)?(IDC_[A-Za-z0-9_]+)\s+0[xX]([0-9A-Fa-f]+)\b"
)


@dataclass(frozen=True)
class Definition:
    """One ``IDC_*`` declaration found in the archive text."""

    name: str
    code: int
    is_comment: bool


@dataclass(frozen=True)
class CensusRow:
    """The single committed census row for one distinct control id."""

    code: int
    names: tuple[str, ...]
    subject: str
    state: str
    kind: str


@dataclass(frozen=True)
class SceneMap:
    """Subject-to-scene authority, with contradictions held out."""

    by_subject: dict[str, str]
    conflicts: dict[str, tuple[str, ...]]


def archive_path() -> Path:
    """Resolve the pinned archive; an explicit empty root has no archive."""
    override = os.environ.get("O2JAM_INSTALL_ROOT")
    if override is not None:
        root = Path(override) if override else REPO_DIR / ".empty-install-root"
    else:
        root = Path(os.environ.get("CARGO_MANIFEST_DIR", REPO_DIR)) / "install-root"
    return root / ARCHIVE_RELATIVE_PATH


def load_scene_map(path: Path) -> SceneMap:
    """Read the TSV; subjects with contradicting scenes stay unresolved."""
    scenes: dict[str, set[str]] = defaultdict(set)
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        columns = line.split("\t")
        if len(columns) < 2:
            raise ValueError(f"{path}:{number}: expected subject and scene columns")
        subject = columns[0].strip().upper()
        scene = columns[1].strip()
        if subject:
            scenes[subject].add(scene)

    by_subject = {
        subject: next(iter(found))
        for subject, found in scenes.items()
        if len(found) == 1
    }
    conflicts = {
        subject: tuple(sorted(found))
        for subject, found in scenes.items()
        if len(found) > 1
    }
    return SceneMap(by_subject=by_subject, conflicts=conflicts)


def parse_definitions(text: str) -> list[Definition]:
    """Keep live and full-line commented declarations; both are definitions."""
    definitions = []
    for line in text.splitlines():
        match = DEFINITION_LINE.match(line)
        if match is None:
            continue
        definitions.append(
            Definition(
                name=match.group(1),
                code=int(match.group(2), 16),
                is_comment=line.lstrip().startswith("//"),
            )
        )
    return definitions


def name_details(name: str) -> tuple[str, str]:
    """Split ``IDC_KIND_SUBJECT_TAIL`` into its kind and subject tokens."""
    tokens = name.split("_")
    kind = tokens[1] if len(tokens) > 1 else ""
    subject = tokens[2] if len(tokens) > 2 else NO_SUBJECT
    # `DIALOG` is a namespace word in names like IDC_BACK_DIALOG_MUSICINFO,
    # where the subject is the token after it. Skipping it here keeps the
    # subject extraction one rule instead of a special case per family.
    if subject == "DIALOG" and len(tokens) > 3:
        subject = tokens[3]
    return kind, subject


def resolve_state(subject: str, scene_map: SceneMap) -> str:
    """Map a subject through the TSV; never infer a scene from a name."""
    if subject in scene_map.conflicts:
        return UNKNOWN
    scene = scene_map.by_subject.get(subject)
    if scene is None or scene.upper() == UNKNOWN:
        return UNKNOWN
    return scene


def build_rows(definitions: list[Definition], scene_map: SceneMap) -> list[CensusRow]:
    """One row per id; active names come first, then commented spellings."""
    by_code: dict[int, list[Definition]] = defaultdict(list)
    for definition in definitions:
        by_code[definition.code].append(definition)

    rows = []
    for code in sorted(by_code):
        entries = sorted(by_code[code], key=lambda entry: entry.is_comment)
        names = tuple(dict.fromkeys(entry.name for entry in entries))
        subjects = {name_details(name)[1] for name in names}
        subject = next(iter(subjects)) if len(subjects) == 1 else NO_SUBJECT
        primary_kind, _ = name_details(entries[0].name)
        kind = "interactive" if primary_kind in INTERACTIVE_KINDS else "paint"
        rows.append(
            CensusRow(
                code=code,
                names=names,
                subject=subject,
                state=resolve_state(subject, scene_map),
                kind=kind,
            )
        )
    return rows


def sha256_of(path: Path) -> str:
    """Hash the archive without loading all 75 MB into one bytes object."""
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def count_summary(counter: Counter[str]) -> str:
    """Render counts in a stable order, with UNKNOWN last."""
    ordered = sorted(counter.items(), key=lambda item: (item[0] == UNKNOWN, item[0]))
    return ", ".join(f"{label} {count}" for label, count in ordered)


def unknown_summary(rows: list[CensusRow]) -> str:
    """Always print the UNKNOWN bucket, including when it is empty."""
    subjects = Counter(row.subject for row in rows if row.state == UNKNOWN)
    if not subjects:
        return "UNKNOWN: 0 ids across 0 subjects: (none)."
    return (
        f"UNKNOWN: {sum(subjects.values())} ids across {len(subjects)} subjects: "
        + count_summary(subjects)
        + "."
    )


def totals_line(rows: list[CensusRow]) -> str:
    """The stable line the ledger can cite."""
    interactive = sum(row.kind == "interactive" for row in rows)
    states = len({row.state for row in rows if row.state != UNKNOWN})
    return (
        f"TOTALS: ids={len(rows)} interactive={interactive} "
        f"paint={len(rows) - interactive} states={states}"
    )


def render_census(
    rows: list[CensusRow], scene_map: SceneMap, archive: Path
) -> str:
    """Render the committed Markdown file from resolved rows only."""
    state_counts = Counter(row.state for row in rows)
    kind_counts = Counter(row.kind for row in rows)
    lines = [
        "# Parity census — Interface1.opi controls",
        "",
        f"Source: `{archive.name}` (SHA-256 `{sha256_of(archive)}`).",
        "Scene map: `scripts/parity-census-scenes.tsv`. Generated by",
        "`scripts/gen-parity-census.py`; do not edit this file by hand.",
        "",
        "Rules: every `IDC_*` declaration counts, including full-line `//`",
        "comments. One row per distinct id: all spellings of an id share that",
        "row, with the active spelling first. The subject is the token after",
        "the kind; only the TSV maps it to a state. A missing, reserved-`unknown`,",
        "or conflicted subject is UNKNOWN. Interactive kinds are `BUTTON`,",
        "`BUTTON2`, `EDIT`, `SCROLL`, `LIST`, `STATE`; every other kind paints.",
        "",
        totals_line(rows),
        "",
        "## Scene counts",
        "",
        "| scene | ids |",
        "|---|---:|",
    ]
    for scene, count in sorted(
        state_counts.items(), key=lambda item: (item[0] == UNKNOWN, item[0])
    ):
        lines.append(f"| {scene} | {count} |")

    lines += ["", "## Kind counts", "", "| kind | ids |", "|---|---:|"]
    for kind in ("interactive", "paint"):
        lines.append(f"| {kind} | {kind_counts[kind]} |")

    lines += ["", "## UNKNOWN", "", unknown_summary(rows)]
    for subject, scenes in sorted(scene_map.conflicts.items()):
        lines.append(f"- TSV conflict: `{subject}` -> {', '.join(scenes)} (UNKNOWN).")

    lines += [
        "",
        "## Rows (state, then id)",
        "",
        "| id | name | state | kind | status |",
        "|---:|---|---|---|---|",
    ]
    for row in sorted(rows, key=lambda item: (item.state, item.code)):
        names = ", ".join(row.names)
        lines.append(
            f"| 0x{row.code:08X} | {names} | {row.state} | {row.kind} | OPEN |"
        )
    return "\n".join(lines) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--output", type=Path, default=DEFAULT_OUTPUT, help="Markdown output path"
    )
    args = parser.parse_args()

    archive = archive_path()
    if not archive.is_file():
        raise SystemExit(f"archive missing: {archive} (set O2JAM_INSTALL_ROOT)")
    if not SCENES_TSV.is_file():
        raise SystemExit(f"scene map missing: {SCENES_TSV}")

    scene_map = load_scene_map(SCENES_TSV)
    definitions = parse_definitions(
        archive.read_bytes().decode("cp949", errors="replace")
    )
    rows = build_rows(definitions, scene_map)

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(render_census(rows, scene_map, archive), encoding="utf-8")

    print(f"archive: {archive.stat().st_size} bytes, {len(definitions)} definitions")
    print(f"scene counts: {count_summary(Counter(row.state for row in rows))}")
    print(f"kind counts: {count_summary(Counter(row.kind for row in rows))}")
    print(unknown_summary(rows))
    print(totals_line(rows))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
