#!/usr/bin/env bash
# Prove a bad verdict in the generated screening document goes RED.
#
# Run from a clean worktree with the generated doc committed. The mutation
# hand-edits one verdict in the markdown (the failure mode this lane prevents),
# then requires BOTH the --check gate step and the script test to fail. The
# restore uses git checkout plus touch, and rebuilds with cargo test --no-run,
# so the next caller cannot pick up a stale binary (docs/agents/agent-habits.md).
set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DOC_RELATIVE="docs/pins/control-screening.md"
DOC="$REPO_ROOT/$DOC_RELATIVE"
LOG="$(mktemp)"

restore() {
    git -C "$REPO_ROOT" checkout -- "$DOC_RELATIVE"
    touch "$DOC"
    echo "mutation: restored $DOC_RELATIVE with git checkout and a fresh mtime"
    if (cd "$REPO_ROOT" && cargo test --no-run >/dev/null 2>&1); then
        echo "mutation: cargo test --no-run rebuilt the restored tree"
    else
        echo "mutation: cargo test --no-run FAILED after restore" >&2
    fi
    rm -f "$LOG"
}
trap restore EXIT

cd "$REPO_ROOT"
python3 - "$DOC" <<'PY'
import sys
from pathlib import Path

path = Path(sys.argv[1])
lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
for index, line in enumerate(lines):
    if line.startswith("| 0x18000000 |") and line.count(" | DEAD | ") == 1:
        lines[index] = line.replace(" | DEAD | ", " | UNPORTED | ", 1)
        break
else:
    raise SystemExit("mutation: target DEAD row 0x18000000 not found")
path.write_text("".join(lines), encoding="utf-8")
PY
[ "$?" -eq 0 ] || exit 2
grep -Fq '| 0x18000000 | IDC_STATE_AVI | avi | UNKNOWN | UNPORTED |' "$DOC" || {
    echo "mutation: verdict edit did not land" >&2
    exit 2
}

set +e
python3 scripts/gen-control-screening.py --check >>"$LOG" 2>&1
check_status=$?
python3 scripts/tests/test_control_screening.py >>"$LOG" 2>&1
test_status=$?
set -e

if [ "$check_status" -eq 0 ] || [ "$test_status" -eq 0 ]; then
    echo "mutation: a bad verdict stayed GREEN (--check=$check_status, test=$test_status)" >&2
    head -20 "$LOG" >&2
    exit 1
fi
echo "mutation: bad verdict went RED (--check=$check_status, test=$test_status)"
grep -E '^(FAIL|ERROR):' "$LOG"
# accept-lane.sh requires a nonzero exit for a successful mutation.
exit 1
