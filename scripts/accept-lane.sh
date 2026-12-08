#!/usr/bin/env bash
# accept-lane.sh — the acceptance a lane must pass BEFORE it reports back.
#
# Usage:
#   scripts/accept-lane.sh [--base <ref>] [--mutation "<command>"]
#                         [--notes <path>]
#
# --notes: path to the lane notes / close body the lane hands over. For
# Bug-type lanes (detected from that text) the notes MUST name at least one
# rendered-evidence artifact (an image path under ~/scratch or a shots/
# reference) and a claim list; the lane is refused otherwise.
#
# Run it inside the lane worktree. A lane that cannot make this exit 0 is not
# done, and must fix its branch rather than hand the reviewer a claim. Every
# rejection this session was a check in this script that nobody ran:
#
#   - a guard claimed but not written        -> check 3
#   - a mutation reasoned about, not run     -> check 4
#   - a tautology or documentation-only pin  -> check 2
#   - a behaviour changed with no test       -> check 3
#   - a zero-test run counted as a pass      -> check 1
#
# Exit 0 all clear; 1 a check failed; 2 usage.
set -uo pipefail

base="main"
mutation=""
notes=""
while [ $# -gt 0 ]; do
    case "$1" in
        --base) base="${2:?--base needs a ref}"; shift 2 ;;
        --mutation) mutation="${2:?--mutation needs a command}"; shift 2 ;;
        --notes) notes="${2:?--notes needs a path}"; shift 2 ;;
        *) echo "usage: accept-lane.sh [--base <ref>] [--mutation \"<cmd>\"] [--notes <path>]" >&2; exit 2 ;;
    esac
done

fail() { echo "ACCEPT FAIL: $*"; failures=$((failures + 1)); }
failures=0
start=$SECONDS

changed_rs=$(git diff --name-only "$base"...HEAD -- '*.rs' || true)
changed_prod=$(echo "$changed_rs" | tr '\n' ' ')

# 1. every touched crate passes, and no suite may be empty
# Only workspace crates are test targets. A fixture can contain its own
# `crates/` tree under scripts/tests; treating `tests` as a package fails.
crates=$(echo "$changed_rs" | grep -E '^crates/' | cut -d/ -f2 | sort -u | tr '\n' ' ')
if [ -n "${crates// /}" ]; then
    for c in $crates; do
        log=$(mktemp)
        # compile first: a mangled attribute (duplicate #[test], a test with
        # none) must fail HERE with the compiler's message, not be counted
        if ! cargo test -p "$c" --no-run >"$log" 2>&1; then
            grep -E '^error' "$log" | head -5
            fail "$c does not compile its tests"
            rm -f "$log"
            continue
        fi
        cargo test -p "$c" >"$log" 2>&1
        rc=$?
        passed=$(grep -oE '^test result: (ok|FAILED)\. [0-9]+ passed' "$log" | grep -oE '[0-9]+' | awk '{s+=$1} END {print s+0}')
        failed=$(grep -oE '[0-9]+ failed' "$log" | grep -oE '[0-9]+' | awk '{s+=$1} END {print s+0}')
        echo " 1. $c: ${passed:-0} passed, ${failed:-0} failed, exit $rc"
        [ "$rc" -eq 0 ] || { tail -20 "$log"; fail "$c tests failed"; }
        [ "${passed:-0}" -gt 0 ] || fail "$c ran zero tests — a zero-test run is not a pass"
        rm -f "$log"
    done
else
    echo " 1. no crate changes"
fi

# 2. pin audit on the lane's diff
if scripts/pin-audit.sh --diff "$base" > /tmp/accept-pins.$$ 2>&1; then
    echo " 2. pin-audit: clean"
else
    grep '^FAIL' /tmp/accept-pins.$$ | head -10
    fail "pin-audit reported violations (see above)"
fi
rm -f /tmp/accept-pins.$$

# 3. production code changed => a new or changed test must exist
if [ -n "${changed_prod// /}" ]; then
    new_tests=$(git diff "$base"...HEAD -- '*.rs' | grep -cE '^\+\s*#\[test\]' || true)
    echo " 3. production files touched, new #[test] fns: $new_tests"
    [ "${new_tests:-0}" -gt 0 ] || fail "production changed with no new test — a behaviour without a guard is not done"
else
    echo " 3. no production change"
fi

# 4. the mutation must be run and must FAIL (that is the whole point)
if [ -z "${changed_rs// /}" ]; then
    echo " 4. no Rust changed: mutation check does not apply"
elif [ -n "$mutation" ]; then
    log=$(mktemp)
    bash -c "$mutation" >"$log" 2>&1
    rc=$?
    if [ "$rc" -ne 0 ]; then
        echo " 4. mutation went red as required (exit $rc):"
        grep -E 'assertion|FAILED|panicked|left:|right:' "$log" | head -4 | sed 's/^/      /'
    else
        tail -5 "$log" | sed 's/^/      /'
        fail "the mutation stayed GREEN: this guard cannot detect the defect it claims to"
    fi
    rm -f "$log"
else
    echo " 4. no --mutation given: pass it, e.g. --mutation 'cargo test -p o2jam-shell --lib -- --exact my_guard'"
    fail "no mutation command supplied"
fi

# 5. Bug-type lanes must carry rendered evidence + a claim list
if [ -n "$notes" ]; then
    if [ ! -f "$notes" ]; then
        fail "notes file not found: $notes"
    else
        if grep -qiE 'type:[[:space:]]*bug|bug[ -]?type' "$notes"; then
            if ! grep -qE '(~/scratch|/scratch/|shots/)' "$notes"; then
                fail "Bug-type lane notes must name a rendered-evidence artifact (image under ~/scratch or shots/ reference)"
            fi
            if ! grep -qi 'claim' "$notes"; then
                fail "Bug-type lane notes must include a claim list"
            fi
            echo " 5. Bug-type lane evidence check done"
        else
            echo " 5. not a Bug-type lane (notes); evidence check skipped"
        fi
    fi
else
    echo " 5. no --notes given; Bug-type evidence check skipped"
fi

echo "ACCEPT: $failures failure(s) in $((SECONDS - start)) s"
[ "$failures" -eq 0 ] || exit 1
