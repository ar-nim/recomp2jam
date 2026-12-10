#!/usr/bin/env bash
# land-lane.sh — land one lane branch in one command, in about a minute.
#
# Usage:
#   scripts/land-lane.sh <lane-branch>        # merge, verify, push, release
#   scripts/land-lane.sh --verify             # full batch verification
#
# What it does, in order:
#   1. refuses unless the main checkout is on main and clean, and the branch
#      is not already merged;
#   2. merges --no-ff; a conflict outside docs/ is a hard stop (a human or the
#      integrator resolves code conflicts, never a script);
#   3. for docs/ conflicts it resolves by UNION of the ledger files, which are
#      per-state by design (docs/parity/coverage/*), so a normal lane never
#      conflicts at all;
#   4. runs only the tests of the crates the lane touched (targeted), which is
#      seconds, and NOT the whole suite — the whole suite runs once per batch;
#   5. pushes and releases the worktree and branch.
#
# Why not the full suite here: measured 2026-12-01, `cargo test -p recomp2jam
# --bin recomp2jam` is 157 s and `cargo nextest` 176 s. Running that per lane
# was the bulk of the merge cost. Batch it: land lanes back to back, then run
# `scripts/land-lane.sh --verify` once.
set -euo pipefail
export TMPDIR="${TMPDIR:-$HOME/scratch/tmp}"
mkdir -p "$TMPDIR"

land_step_started=$(date +%s)
note_step() { echo "   [$(( $(date +%s) - land_step_started ))s] $1"; }

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

readonly MAIN_WORKTREE="$REPO_ROOT"

die() { echo "land-lane: $*" >&2; exit 1; }

verify_batch() {
    echo "== batch verification (the once-per-batch cost)"
    local start=$SECONDS
    cargo test -p recomp2jam --bin recomp2jam 2>&1 | grep -E '^test result' | tail -1 | sed 's/^/   suite: /'
    scripts/gate-check.sh --arm quick 2>&1 | tail -1 | sed 's/^/   gate: /'
    echo "== batch verified in $((SECONDS - start)) s"
}

lane="${1:-}"
[ "$lane" = "--verify" ] && { verify_batch; exit $?; }
[ -n "$lane" ] || die "usage: land-lane.sh <lane-branch> | --verify"

# 1. preconditions — the faults that cost us today
[ "$(git rev-parse --abbrev-ref HEAD)" = "main" ] \
    || die "the main checkout is on '$(git rev-parse --abbrev-ref HEAD)': a lane took it. Put it back on main first."
[ -z "$(git status --porcelain)" ] || die "the main checkout is dirty; commit or discard first"
git show-ref --verify --quiet "refs/heads/$lane" || die "no such branch: $lane"
git merge-base --is-ancestor "$lane" main && die "$lane is already merged"
git fetch -q origin main 2>/dev/null || true

# 2. merge, resolving docs by union when needed
touched_before=$(git rev-parse --short main)
if ! git merge --no-ff "$lane" -m "merge $lane" >/dev/null 2>&1; then
    conflicts=$(git diff --name-only --diff-filter=U)
    code_conflicts=$(echo "$conflicts" | grep -v '^docs/' || true)
    [ -z "$code_conflicts" ] || {
        echo "land-lane: code conflicts need a human:" >&2
        echo "$code_conflicts" >&2
        git merge --abort
        # A tail of this output once read as a landing (2026-12-02): the lane
        # sat unmerged for an hour while its numbers were reported as main's.
        echo "NOT LANDED: $lane (conflicts above); nothing merged, nothing pushed" >&2
        exit 1
    }
    # docs-only: keep both sides, drop the markers (append-only ledgers)
    for f in $conflicts; do
        python3 - "$f" <<'PY'
import re, sys
p = sys.argv[1]
s = open(p).read()
def union(m):
    ours, theirs = m.group(1), m.group(2)
    return ours if theirs.strip() in ours else ours.rstrip('\n') + '\n' + theirs.rstrip('\n') + '\n'
s = re.sub(r'<<<<<<< [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n', union, s, flags=re.S)
open(p, 'w').write(s)
PY
        git add "$f"
    done
    git commit -q --no-edit
fi
touched_after=$(git rev-parse --short main)

# Rollback discipline (ADR-0017): every red gate AFTER the merge resets
# main to the pre-merge commit before exiting. Without this, three failed
# landings left their merge commits on main and a rejected lane's code
# reached the shared history (2026-12-10).
rollback() { git reset --hard "$touched_before" >/dev/null 2>&1; }
# Airtight: ANY post-merge abort (set -e, signal, die) resets main
# unless LAND_OK is set right before the push. The explicit die paths
# above stay as the readable reason; the trap is the safety net.
LAND_OK=0
trap 'if [ "${LAND_OK:-0}" != 1 ] && [ "$(git rev-parse HEAD)" != "$touched_after" ]; then git reset --hard "$touched_before" >/dev/null 2>&1; fi' EXIT

# 2b. formatting: a lane's unformatted code must fail HERE, not in the next
# gate run (gp-timer landed unformatted and reddened the gate three runs).
if [ -n "$(git diff --name-only "$touched_before".."$touched_after" -- '*.rs')" ]; then
    if ! cargo fmt --all --check >/tmp/land-fmt.$$ 2>&1; then
        echo "land-lane: rustfmt would change this landing:" >&2
        head -20 /tmp/land-fmt.$$ >&2
        rm -f /tmp/land-fmt.$$
        rollback
        echo "NOT LANDED: $lane (rolled back to $touched_before)" >&2
        exit 1
    fi
    rm -f /tmp/land-fmt.$$
    echo "   fmt: clean"
    note_step "fmt"
fi

# 2b. A shared cargo target dir (perf change, 2026-12-02) lets a concurrent
# lane leave an artefact newer than this merge's source, and cargo then keeps a
# stale rlib: `cannot find function` for something that is plainly in the tree.
# Touching the merged sources forces the crates that consume them to rebuild.
git diff --name-only "$touched_before".."$touched_after" -- 'crates/*.rs' 'crates/*' \
    | { grep -E '\.rs$' || true; } | while IFS= read -r file; do [ -f "$file" ] && touch "$file"; done

# 3. targeted tests for the crates the lane touched
crates=$(git diff --name-only "$touched_before".."$touched_after" -- 'crates/*' \
    | cut -d/ -f2 | sort -u | tr '\n' ' ')
if [ -n "${crates// /}" ]; then
    for c in $crates; do
        log=$(mktemp)
        # Lib and bin targets only: integration tests belong to the once-per-wave
        # `--verify` gate. Running every target per lane was most of a landing's
        # wall time (measured 2026-12-02: ~2000 shell tests per lane, four lanes
        # at once, each compiling its own target dir).
        # `--lib --bins` ERRORS on a bin-only package (recomp2jam has no lib
        # target): fall back to `--bins`. Before this fallback the error was
        # swallowed and the grep below aborted the whole script silently, so
        # merges landed but pushes and worktree cleanup never ran (2026-12-06).
        if ! cargo test -p "$c" --lib --bins >"$log" 2>&1; then
            if grep -q 'no library targets found' "$log"; then
                cargo test -p "$c" --bins >"$log" 2>&1 || true
            fi
        fi
        # The `|| true` inside the substitution keeps a no-match grep from
        # aborting the script under pipefail before the die checks below can
        # print their reason.
        passed=$( { grep -oE '^test result: ok\. [0-9]+ passed' "$log" || true; } | grep -oE '[0-9]+' | awk '{s+=$1} END {print s+0}')
        failed=$( { grep -oE '[0-9]+ failed' "$log" || true; } | grep -oE '[0-9]+' | awk '{s+=$1} END {print s+0}')
        suites=$(grep -cE '^test result' "$log" || true)
        echo "   $c: $passed passed, $failed failed across $suites suite(s)"
        note_step "tests $c"
        # a run that matched zero tests is not a pass (git-notes lesson)
        [ "${failed:-0}" -eq 0 ] || { rm -f "$log"; rollback; die "$c has $failed failing test(s); rolled back to $touched_before"; }
        [ "${passed:-0}" -gt 0 ] || { rm -f "$log"; rollback; die "$c ran zero tests — that is not a pass; rolled back to $touched_before"; }
        rm -f "$log"
    done
else
    echo "   no crate changes (docs only) — targeted tests skipped"
fi

# 3b. pin audit on the landed diff: tautologies and documentation-only pins fail
if [ "$(git rev-parse --short main~1 2>/dev/null || echo none)" != "none" ]; then
    # the ratchet, not a whole-file scan: pre-existing debt stays baselined
    if ! scripts/pin-audit.sh --diff main~1 \
            --baseline scripts/pin-audit-baseline.txt > /tmp/pin-audit.$$ 2>&1; then
        echo "land-lane: pin audit failed on this landing:" >&2
        tail -20 /tmp/pin-audit.$$ >&2
        rm -f /tmp/pin-audit.$$
        rollback
        echo "NOT LANDED: $lane (rolled back to $touched_before)" >&2
        exit 1
    fi
    rm -f /tmp/pin-audit.$$
fi

# 4. push, then release the lane
LAND_OK=1
git push -q origin main
worktree=$(git worktree list | { grep -F "[$lane]" || true; } | awk '{print $1}' | head -1)
[ -n "$worktree" ] && [ "$worktree" != "$MAIN_WORKTREE" ] && {
    # The release script drops the slot claim; without it four stale landings
    # held all data slots and a fifth lane could not run the census check
    # (2026-12-02). Force the release, then remove the tree.
    ( cd "$worktree" && { [ -x scripts/worktree-release.sh ] && bash scripts/worktree-release.sh; } >/dev/null 2>&1 ) || true
    git worktree remove --force "$worktree" 2>/dev/null || true
}
git branch -d "$lane" >/dev/null 2>&1 || true
echo "LANDED: $lane as $touched_after (run --verify at the end of the batch)"
