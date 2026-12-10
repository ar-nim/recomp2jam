#!/usr/bin/env python3
"""List shell production functions with no non-test caller (#1213).

A `#[cfg(test)]` caller is never production reachability. Ambiguous names are
resolved with file-local imports, impl owners and path qualifiers; an
unresolved bare name is NOT credited to a declaration in another module.

Explicit exclusions (printed on every run):
  * trait impls — the trait owns the dispatch, not a ported shell function;
  * `#[must_use] const fn` field accessors whose body only reads `self.field`;
  * items named in an explicit `pub use` — an exported cross-crate API.
Glob reexports are deliberately not an exclusion: they do not name the item.
"""
from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

EXCLUSIONS = (
    "trait impls; #[must_use] const fn self.field accessors; "
    "items named in an explicit pub use (cross-crate API)"
)
IDENT = r"[A-Za-z_][A-Za-z0-9_]*"
DECL_RE = re.compile(
    rf"\bpub(?:\s*\([^)]*\))?\s+(?:(?:default|const|async|unsafe)\s+)*fn\s+({IDENT})\b"
)
USE_RE = re.compile(r"\buse\s+([^;]+);")
PUB_USE_RE = re.compile(r"\bpub\s+use\s+([^;]+);")
IMPL_RE = re.compile(r"\bimpl\b([^{;]*)\{")
ATTR_RE = re.compile(r"#\[([^\[\]]*)\]")
ACCESSOR_BODY = re.compile(
    r"&?\*?self\.[A-Za-z_][A-Za-z0-9_]*(\.clone\(\)|\.to_owned\(\)|\.as_str\(\))?"
)
# Non-code tokens are blanked in one C-level pass; offsets stay intact.
TOKEN_RE = re.compile(
    r"(?P<line>//[^\n]*)"
    r"|(?P<block>/\*.*?\*/)"
    r"|(?P<raw>(?:b|c)?r#*\"[^\"]*\"#*)"
    r"|(?P<string>(?:b|c)?\"(?:\\.|[^\"\\])*\")"
    r"|(?P<character>b?'(?:\\.|[^'\\])')",
    re.DOTALL,
)


@dataclass(frozen=True)
class Span:
    start: int
    end: int


@dataclass(frozen=True)
class ImplBlock:
    span: Span
    owner: str | None
    is_trait: bool


@dataclass(frozen=True)
class Imports:
    names: frozenset[str]
    globs: tuple[tuple[str, ...], ...]


@dataclass(frozen=True)
class Source:
    path: Path
    code: str
    crate: str
    module: tuple[str, ...]
    impls: tuple[ImplBlock, ...]
    imports: Imports


@dataclass(frozen=True)
class Declaration:
    key: str
    name: str
    module: str
    file: str
    line: int
    offset: int
    owner: str | None
    is_method: bool
    exclusion: str | None


@dataclass(frozen=True)
class CallSite:
    name: str
    kind: str
    qualifiers: tuple[str, ...]
    source: Source
    offset: int = -1


def blank(text: str, start: int, end: int, output: list[str]) -> None:
    for index in range(start, end):
        if output[index] != "\n":
            output[index] = " "


def erase(match: re.Match[str]) -> str:
    return re.sub(r"[^\n]", " ", match.group(0))


def mask_comments_and_literals(text: str) -> str:
    """Replace comments and string/char bodies with spaces, keeping offsets."""
    return TOKEN_RE.sub(erase, text)


def matching_brace(code: str, start: int) -> int:
    depth = 0
    for index in range(start, len(code)):
        if code[index] == "{":
            depth += 1
        elif code[index] == "}":
            depth -= 1
            if depth == 0:
                return index + 1
    return len(code)


def item_end(code: str, start: int) -> int:
    """Find the end of an item body (or its semicolon) after its header."""
    brace = code.find("{", start)
    semicolon = code.find(";", start)
    if brace >= 0 and (semicolon < 0 or brace < semicolon):
        return matching_brace(code, brace)
    return len(code) if semicolon < 0 else semicolon + 1


def is_test_attribute(attribute: str) -> bool:
    """Count `test` only outside strings; `feature = "test-support"` is not it."""
    unquoted = re.sub(r'"[^"]*"', "", attribute)
    return bool(re.search(r"\btest\b", unquoted))


def mask_test_items(code: str) -> str:
    output = list(code)
    for match in re.finditer(r"#\[([^\[\]]*)\]", code):
        if not is_test_attribute(match.group(1)):
            continue
        if output[match.start()] == " ":
            continue
        remainder = code[match.end() :]
        header = re.match(
            r"\s*(?:#\[[^\[\]]*\]\s*)*"
            r"(?:(?:pub(?:\([^)]*\))?|default|const|async|unsafe)\s+)*"
            r"(fn|mod|struct|enum|trait|impl|type|static|use)\b",
            remainder,
        )
        end = match.end() + header.end() if header else match.end()
        end = item_end(code, end) if header else match.end()
        blank(code, match.start(), end, output)
    return "".join(output)


def impl_blocks(code: str) -> tuple[ImplBlock, ...]:
    blocks: list[ImplBlock] = []
    for match in IMPL_RE.finditer(code):
        header = match.group(1)
        is_trait = bool(re.search(r"\bfor\b", header))
        owner_match = re.search(IDENT, re.sub(r"<[^>]*>", " ", header))
        owner = owner_match.group(0) if owner_match and not is_trait else None
        start = match.end() - 1
        blocks.append(ImplBlock(Span(match.start(), matching_brace(code, start)), owner, is_trait))
    return tuple(blocks)


def use_items(text: str) -> list[tuple[str, ...]]:
    """Split one use statement into path segments, dropping alias keywords."""
    items: list[tuple[str, ...]] = []
    for part in re.split(r"[{}]", text):
        for branch in part.split(","):
            segments = tuple(re.findall(IDENT, branch))
            if segments:
                items.append(segments)
    return items


def normalize_path(segments: tuple[str, ...], crate: str, module: tuple[str, ...]) -> tuple[str, ...]:
    if not segments:
        return ()
    if segments[0] == "crate":
        return (crate, *segments[1:])
    if segments[0] == "self":
        return (*module, *segments[1:])
    if segments[0] == "super":
        return (*module[:-1], *segments[1:])
    return segments


def parse_imports(code: str, crate: str, module: tuple[str, ...]) -> Imports:
    names: set[str] = set()
    globs: list[tuple[str, ...]] = []
    for match in USE_RE.finditer(code):
        for segments in use_items(match.group(1)):
            path = normalize_path(segments, crate, module)
            if path and path[-1] == "*":
                globs.append(path[:-1])
            elif path:
                names.add(path[-1])
    return Imports(frozenset(names), tuple(globs))


def exported_names(code: str) -> set[str]:
    names: set[str] = set()
    for match in PUB_USE_RE.finditer(code):
        for segments in use_items(match.group(1)):
            if segments and segments[-1] != "*":
                names.add(segments[-1])
    return names


def crate_name(root: Path, crate_dir: Path) -> str:
    manifest = crate_dir / "Cargo.toml"
    if manifest.is_file():
        found = re.search(r'(?m)^name\s*=\s*"([^"]+)"', manifest.read_text(encoding="utf-8"))
        if found:
            return found.group(1).replace("-", "_")
    return crate_dir.name.replace("-", "_")


def module_path(root: Path, source_root: Path, path: Path, crate: str) -> tuple[str, ...]:
    relative = path.relative_to(source_root)
    parts = list(relative.parts)
    if parts[-1] in ("lib.rs", "main.rs"):
        parts = []
    elif parts[-1] == "mod.rs":
        parts.pop()
    else:
        parts[-1] = parts[-1][:-3]
    return (crate, *parts)


def load_sources(root: Path) -> tuple[list[Source], list[Source]]:
    all_sources: list[Source] = []
    shell_sources: list[Source] = []
    for crate_dir in sorted((root / "crates").iterdir()):
        source_root = crate_dir / "src"
        if not source_root.is_dir():
            continue
        crate = crate_name(root, crate_dir)
        for path in sorted(source_root.rglob("*.rs")):
            raw = path.read_text(encoding="utf-8")
            code = mask_test_items(mask_comments_and_literals(raw))
            source = Source(
                path=path,
                code=code,
                crate=crate,
                module=module_path(root, source_root, path, crate),
                impls=impl_blocks(code),
                imports=parse_imports(code, crate, module_path(root, source_root, path, crate)),
            )
            all_sources.append(source)
            if crate_dir.name == "o2jam-shell":
                shell_sources.append(source)
    return all_sources, shell_sources


def attributes_before(code: str, offset: int) -> str:
    tail = code[max(0, offset - 400) : offset]
    found: list[str] = []
    for match in reversed(list(ATTR_RE.finditer(tail))):
        if tail[match.end() :].strip():
            break
        found.append(match.group(1))
    return " ".join(reversed(found))


def containing_impl(source: Source, offset: int) -> ImplBlock | None:
    for block in source.impls:
        if block.span.start <= offset < block.span.end:
            return block
    return None


def declaration_key(module: tuple[str, ...], owner: str | None, name: str) -> str:
    return "::".join((*module, *( (owner,) if owner else ()), name))


def is_field_accessor(signature: str, body: str, attributes: str) -> bool:
    if "must_use" not in attributes or "const" not in signature or "self" not in signature:
        return False
    compact = " ".join(body.split())
    return bool(ACCESSOR_BODY.fullmatch(compact))


def declarations(shell_sources: list[Source]) -> list[Declaration]:
    exported: set[str] = set()
    for source in shell_sources:
        exported |= exported_names(source.code)
    found: list[Declaration] = []
    for source in shell_sources:
        for match in DECL_RE.finditer(source.code):
            name = match.group(1)
            impl = containing_impl(source, match.start())
            if impl and impl.is_trait:
                exclusion = "trait impl"
            elif name in exported:
                exclusion = "reexported for another crate"
            else:
                exclusion = None
            brace = source.code.find("{", match.end())
            body_end = matching_brace(source.code, brace) if brace >= 0 else match.end()
            attributes = attributes_before(source.code, match.start())
            if exclusion is None and is_field_accessor(
                source.code[match.start() : brace], source.code[brace + 1 : body_end - 1], attributes
            ):
                exclusion = "must_use const field accessor"
            found.append(
                Declaration(
                    key=declaration_key(source.module, impl.owner if impl else None, name),
                    name=name,
                    module="::".join(source.module),
                    file=str(source.path),
                    line=source.code.count("\n", 0, match.start(1)) + 1,
                    offset=match.start(1),
                    owner=impl.owner if impl else None,
                    is_method=bool(impl),
                    exclusion=exclusion,
                )
            )
    return found


def find_calls(
    sources: list[Source], names: set[str], declaration_offsets: dict[str, set[int]]
) -> dict[str, list[CallSite]]:
    call_pattern = re.compile(rf"(?<![A-Za-z0-9_])({IDENT})\s*\(")
    # Fn-value references (`Type::name` passed as a callback, no parens)
    # are callers too — the call pattern above only matches invocations.
    value_pattern = re.compile(rf"({IDENT})\s*::\s*({IDENT})\b(?!\s*\()")
    sites: dict[str, list[CallSite]] = {name: [] for name in names}
    for source in sources:
        own_declarations = declaration_offsets.get(str(source.path), set())
        for match in call_pattern.finditer(source.code):
            name = match.group(1)
            if name not in sites or match.start(1) in own_declarations:
                continue
            prefix = source.code[: match.start()]
            if prefix.endswith("."):
                kind, qualifiers = "method", ()
            elif prefix.endswith("::"):
                kind, qualifiers = "path", qualifier_segments(prefix)
            else:
                kind, qualifiers = "bare", ()
            sites[name].append(CallSite(name, kind, qualifiers, source, match.start(1)))
        for match in value_pattern.finditer(source.code):
            name = match.group(2)
            if name not in sites or match.start(2) in own_declarations:
                continue
            owner = match.group(1)
            sites[name].append(
                CallSite(name, "path", (owner,), source, match.start(2))
            )
    return sites


def qualifier_segments(prefix: str) -> tuple[str, ...]:
    segments: list[str] = []
    remainder = prefix.rstrip()
    while True:
        match = re.search(rf"({IDENT})\s*::\s*$", remainder)
        if not match:
            break
        segments.insert(0, match.group(1))
        remainder = remainder[: match.start()]
    return tuple(segments)


def caller_reaches(decl: Declaration, call: CallSite) -> bool:
    if call.kind == "method":
        return decl.is_method
    if call.kind == "path":
        # `Self::name(` is a production call when it sits inside the impl
        # block of the type that declares `name`, in the same file. The
        # textual index keys on paths, so without this a constructor that a
        # sibling method builds through Self:: read as an orphan (2026-12-02,
        # AvatarFigure::from_sprite55_frame inside from_sprite55_frame_relative_to).
        if call.qualifiers == ("Self",) and decl.owner and decl.file == str(call.source.path):
            for block in call.source.impls:
                if block.owner == decl.owner and block.span.start <= call.offset < block.span.end:
                    return True
        if decl.owner and decl.owner in call.qualifiers:
            return True
        # Path-qualified method reference used as a fn value
        # (`WaitingSkillSlots::first_slot_has_non_super_manager_item`):
        # the owner type in the qualifiers names the defining impl.
        if (
            decl.is_method
            and decl.owner
            and call.qualifiers
            and call.qualifiers[-1] == decl.owner
        ):
            return True
        parts = decl.key.split("::")
        # A `crate::`-prefixed call names the caller's own crate: drop
        # the leading segment before matching (2026-12-09:
        # `crate::avatar::paint_strip_placement(` read as an orphan).
        qualifiers = call.qualifiers
        if qualifiers and qualifiers[0] == "crate":
            qualifiers = qualifiers[1:]
            if not qualifiers:
                return True
        return (
            tuple(parts[: len(qualifiers)]) == qualifiers
            or tuple(parts[-len(qualifiers) :]) == qualifiers
            # `avatar::name(` / `crate::avatar::name(`: the qualifiers
            # are the MODULE tail of the key (everything before the fn
            # name), not a slice that includes the fn name.
            or tuple(parts[: -1][-len(qualifiers) :]) == qualifiers
        )
    source = call.source
    if decl.file == str(source.path) or decl.name in source.imports.names:
        return True
    parts = decl.key.split("::")
    return any(tuple(parts[: len(prefix)]) == prefix for prefix in source.imports.globs)


def read_baseline(path: Path) -> set[str]:
    return {
        line.strip()
        for line in path.read_text(encoding="utf-8").splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    }


def report(declared: list[Declaration], sites: dict[str, list[CallSite]], baseline: set[str]) -> int:
    orphans = [
        decl
        for decl in declared
        if decl.exclusion is None
        and not any(caller_reaches(decl, call) for call in sites[decl.name])
    ]
    keys = {decl.key for decl in orphans}
    by_module: dict[str, list[Declaration]] = {}
    for decl in sorted(orphans, key=lambda item: (item.module, item.name)):
        by_module.setdefault(decl.module, []).append(decl)
    print("REACHABILITY AUDIT (#1213): production pub fn with no non-test caller")
    print(f"EXCLUSIONS: {EXCLUSIONS}")
    print("MODULE (COUNT)")
    for module, items in sorted(by_module.items()):
        print(f"{module} ({len(items)})")
        for decl in items:
            print(f"  {decl.key} (line {decl.line})")
    print(f"TOTAL ORPHANS: {len(orphans)}")
    for key in sorted(baseline - keys):
        print(f"RESOLVED: {key}")
    new_orphans = sorted(keys - baseline)
    print(f"NEW ORPHANS: {len(new_orphans)}")
    for key in new_orphans:
        print(f"NEW ORPHAN: {key}")
    if new_orphans:
        print("FAIL: a new port has no non-test caller; mark it OPEN with a next evidence step")
        return 1
    print("PASS: no new orphan; baselined rows stay OPEN until a live caller exists")
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, help="workspace root (default: repo root)")
    parser.add_argument("--baseline", type=Path, help="baseline of known OPEN orphans")
    args = parser.parse_args(argv)
    repo = Path(__file__).resolve().parents[1]
    root = (args.root or repo).resolve()
    baseline_path = (args.baseline or root / "scripts" / "reachability-baseline.txt").resolve()
    all_sources, shell_sources = load_sources(root)
    declared = declarations(shell_sources)
    offsets: dict[str, set[int]] = {}
    for decl in declared:
        offsets.setdefault(decl.file, set()).add(decl.offset)
    sites = find_calls(all_sources, {decl.name for decl in declared}, offsets)
    baseline = read_baseline(baseline_path) if baseline_path.is_file() else set()
    return report(declared, sites, baseline)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
