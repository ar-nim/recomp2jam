#!/usr/bin/env bash
# check-parity-ledger.sh — the RE record stays auditable without REA.
#
# CI has no exe, no game data and no REA. What it CAN check is that every
# parity ledger row still names its evidence and its status, so a row cannot
# quietly lose the proof that justified it. Owner framing (2026-12-02):
# during the RE phase the exe is verified locally; CI verifies the guards and
# this ledger, which is what survives afterwards.
#
# A row is a table line under a "| behaviour |" header:
#   | behaviour | exe site | reads | status | evidence |
# It must carry a status from the ladder and an evidence cell naming an
# `ev_` id, a `FUN_`/`file 0x` site, or a cited doc.
#
# Usage: check-parity-ledger.sh [--baseline FILE] [--update-baseline]
set -uo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

exec python3 - "$@" <<'PY'
"""Row-level audit of docs/parity/coverage/*.md."""
import re
import sys
from pathlib import Path

args = sys.argv[1:]
baseline_path = None
update = False
if "--baseline" in args:
    i = args.index("--baseline")
    baseline_path = args[i + 1] if len(args) > i + 1 else None
if "--update-baseline" in args:
    update = True

STATUSES = {"found", "specced", "ported", "pinned"}
EVIDENCE = re.compile(r"(ev_[0-9a-f]{8,}|FUN_[0-9A-Fa-f]{6,}|file\s+`?0x[0-9a-fA-F]+|VA\s+`?0x[0-9a-fA-F]+|docs/[\w./-]+\.md)")

def cells(row: str):
    return [c.strip().strip("`") for c in row.strip().strip("|").split("|")]

problems = []
rows_seen = 0
for path in sorted(Path("docs/parity/coverage").glob("*.md")):
    for n, line in enumerate(path.read_text(errors="ignore").splitlines(), 1):
        if not line.startswith("|"):
            continue
        parts = cells(line)
        if len(parts) < 5:
            continue
        if parts[0].lower() == "behaviour" or set(parts[0]) <= set("-: "):
            continue  # header or separator
        rows_seen += 1
        status, evidence = parts[-2].lower().split(" ")[0], parts[-1]
        if status not in STATUSES:
            problems.append(f"{path}:{n}: status '{parts[-2]}' is not on the ladder")
        if not EVIDENCE.search(evidence):
            problems.append(f"{path}:{n}: no evidence (ev_ id, exe site or cited doc)")

if update:
    target = baseline_path or "scripts/parity-ledger-baseline.txt"
    Path(target).write_text("".join(p + "\n" for p in sorted(problems)))
    print(f"check-parity-ledger: wrote {len(problems)} known problem(s) to {target}")
    sys.exit(0)

if baseline_path and Path(baseline_path).is_file():
    known = set(Path(baseline_path).read_text().splitlines())
    fresh = [p for p in problems if p not in known]
    fix = [k for k in known if k and k not in set(problems)]
    for p in fresh:
        print("FAIL ledger (new):", p)
    if fix:
        print(f"check-parity-ledger: {len(fix)} baselined problems are fixed — shrink the baseline")
    print(f"check-parity-ledger: {len(fresh)} new, {len(problems)} total, {rows_seen} row(s) scanned")
    sys.exit(1 if fresh else 0)

for p in problems:
    print("FAIL ledger:", p)
print(f"check-parity-ledger: {len(problems)} problem(s), {rows_seen} row(s) scanned")
sys.exit(1 if problems else 0)
PY
