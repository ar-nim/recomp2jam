#!/usr/bin/env bash
# pin-audit.sh — catch the three pin defects that got past lanes this session.
#
# Usage:
#   scripts/pin-audit.sh            # audit the whole tree
#   scripts/pin-audit.sh --diff <base>
#
# Defect 1 (tautology): a #[test] that asserts `CONST == literal` where CONST is
# declared IN the test file and has no non-test consumer. The test proves its
# own copy, so production can be deleted and the test stays green.
# Defect 2 (documentation-only): a pin whose constant has no consumer outside
# its declaration and outside #[cfg(test)] blocks. It cannot pin behaviour.
# Defect 3 (no evidence): a pin with no exe citation nearby — an `ev_` id, a
# `0x` address with "file"/`FUN_`, or a docs/…md reference — in the 15 lines
# above the #[test].
#
# Exit 0 clean; 1 violations; 2 usage.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

PY="${PYTHON:-python3}"
"$PY" - "$@" <<'PY'
"""Static audit of pin tests: they must read production and cite evidence."""
import re
import subprocess
import sys
from pathlib import Path

args = sys.argv[1:]
base = None
baseline_path = None
if "--baseline" in args:
    i = args.index("--baseline")
    baseline_path = args[i + 1] if len(args) > i + 1 else None
    args = args[:i] + args[i + 2:]
if args and args[0] == "--update-baseline":
    update_baseline = True
    args = args[1:]
else:
    update_baseline = False

if args and args[0] == "--diff":
    base = args[1] if len(args) > 1 else "main"
    # CI checks out a single ref: a base that is not a commit here means the
    # comparison is impossible, not that nothing changed. Say so and audit
    # the whole tree instead of passing silently.
    probe = subprocess.run(["git", "rev-parse", "--verify", "--quiet", base + "^{commit}"],
                           capture_output=True, text=True)
    if probe.returncode != 0:
        print(f"pin-audit: base '{base}' is not a commit in this checkout; auditing the whole tree")
        base = None

TEST_FN = re.compile(r"#\[test\]\s*\n(?:\s*///[^\n]*\n|\s*//[^\n]*\n)*\s*fn\s+([a-z0-9_]+)\s*\(")
PIN = re.compile(r"assert(?:_eq|_ne)?!\(\s*([A-Z][A-Z0-9_]+)\s*(?:,|==)\s*([^)\n]+)")
CONST_DECL = re.compile(r"(?:pub(?:\(crate\))?\s+)?const\s+([A-Z][A-Z0-9_]+)\s*:")


def rust_files():
    out = subprocess.run(["git", "ls-files", "*.rs"], capture_output=True, text=True).stdout
    return [Path(p) for p in out.splitlines() if Path(p).exists()]


def changed_files():
    if not base:
        return None
    # three dots: compare against the MERGE BASE, so a lane whose branch
    # predates main is not credited with main's own newer files.
    out = subprocess.run(
        ["git", "diff", "--name-only", f"{base}...HEAD", "--", "*.rs"],
        capture_output=True, text=True,
    ).stdout
    return {Path(p) for p in out.splitlines() if p.endswith(".rs")}


def strip_test_modules(text):
    """Everything before the first column-0 #[cfg(test)] mod."""
    m = re.search(r"(?m)^#\[cfg\(test\)\]\s*\nmod\s+\w+\s*\{", text)
    return text[: m.start()] if m else text


def consumers(name, files, decl_file):
    """Count non-test, non-declaration references to a constant name."""
    pat = re.compile(r"\b" + re.escape(name) + r"\b")
    count = 0
    for path in files:
        text = path.read_text(errors="ignore")
        production = strip_test_modules(text)
        for line in production.splitlines():
            if pat.search(line) and not CONST_DECL.search(line):
                count += 1
    return count


def evidence_above(lines, idx):
    window = "\n".join(lines[max(0, idx - 15): idx + 1])
    return bool(
        re.search(r"ev_[0-9a-f]{8,}", window)
        or re.search(r"FUN_[0-9A-Fa-f]{6,}", window)
        or re.search(r"(file|VA)\s+`?0x[0-9a-fA-F]+", window)
        or re.search(r"docs/[\w./-]+\.md(:\d+)?", window)
    )


targets = rust_files()
subset = changed_files()

added_tests = set()
if base:
    diff = subprocess.run(
        ["git", "diff", "--unified=0", f"{base}...HEAD", "--", "*.rs"],
        capture_output=True, text=True,
    ).stdout
    for line in diff.splitlines():
        m = re.match(r"\+\s*fn\s+([a-z0-9_]+)\s*\(", line)
        if m:
            added_tests.add(m.group(1))
violations = []

for path in targets:
    if subset is not None and path not in subset:
        continue
    text = path.read_text(errors="ignore")
    lines = text.splitlines()
    local_consts = {m.group(1) for m in CONST_DECL.finditer(strip_test_modules(text))}
    test_consts = {
        m.group(1)
        for m in CONST_DECL.finditer(text[strip_test_modules(text).__len__():])
    }
    for m in TEST_FN.finditer(text):
        name = m.group(1)
        if added_tests and name not in added_tests:
            continue  # --diff: audit only tests this change adds
        start = text[: m.start()].count("\n")
        # the test body: from the fn line to the next "#[test]" or end
        rest = text[m.end():]
        nxt = rest.find("#[test]")
        body = rest if nxt == -1 else rest[:nxt]
        body_lines = body.splitlines()
        pins = list(PIN.finditer(body))
        if not pins:
            # not a pin test: rules do not apply
            continue
        if not evidence_above(lines, start):
            violations.append(f"{path}:{start + 1}: {name}: no exe evidence in the 15 lines above")
        for pin in pins:
            const, value = pin.group(1), pin.group(2).strip()
            declared_here = const in local_consts or const in test_consts
            uses = consumers(const, targets, path)
            if declared_here and uses == 0:
                violations.append(
                    f"{path}:{start + 1}: {name}: tautology — {const} is declared here, "
                    f"compared to {value}, and has no production consumer"
                )
            elif uses == 0 and not declared_here:
                violations.append(
                    f"{path}:{start + 1}: {name}: documentation-only — {const} has no consumer"
                )

def key(violation: str) -> str:
    """Baseline key: drop the line number, keep path, test name and reason."""
    return re.sub(r":\d+:", ":", violation)


if update_baseline:
    target = baseline_path or "scripts/pin-audit-baseline.txt"
    Path(target).write_text("".join(f"{key(v)}\n" for v in sorted(violations)))
    print(f"pin-audit: wrote {len(violations)} known violation(s) to {target}")
    sys.exit(0)

if baseline_path and Path(baseline_path).is_file():
    known = set(Path(baseline_path).read_text().splitlines())
    fresh = [v for v in violations if key(v) not in known]
    stale = [k for k in known if k and k not in {key(v) for v in violations}]
    for v in fresh:
        print("FAIL pin-audit (new):", v)
    if stale:
        print(f"pin-audit: {len(stale)} baseline entries are fixed — shrink the baseline")
    print(f"pin-audit: {len(fresh)} new violation(s), {len(violations)} total, {len(known)} baselined")
    sys.exit(1 if fresh else 0)

for v in violations:
    print("FAIL pin-audit:", v)
print(f"pin-audit: {len(violations)} violation(s)" + (f" over {len(subset)} changed file(s)" if subset else ""))
sys.exit(1 if violations else 0)
PY
