#!/usr/bin/env bash
# t.sh — run exactly one named Rust test and refuse a zero-test run.
#
# Usage: scripts/t.sh <full::test::path>
#
# Exit 0: the named test ran and passed.
# Exit 3: no test ran ("ok. 0 passed" is never a pass).
# Exit 4: cargo failed without a test result (compile or harness error).
# Exit 101: the named test ran and failed.
set -uo pipefail

usage() {
    echo "usage: scripts/t.sh <full::test::path>" >&2
    exit 2
}

[ "$#" -eq 1 ] || usage
test_path="$1"
[ -n "$test_path" ] || usage

repo_root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
    echo "REFUSAL: t.sh must run inside a git worktree" >&2
    exit 2
}
cd "$repo_root" || {
    echo "REFUSAL: cannot enter $repo_root" >&2
    exit 2
}

# Sum a libtest summary field across all cargo test targets. A filter that
# misses produces several "0 passed" lines; one that hits produces one line.
sum_result_metric() {
    local log="$1" label="$2"
    grep '^test result: ' "$log" \
        | grep -oE "[0-9]+ $label" \
        | grep -oE '^[0-9]+' \
        | awk '{total += $1} END {print total + 0}'
}

cargo_command=(cargo test --workspace --all-targets -- --exact "$test_path" --nocapture)
printf 'COMMAND: %s\n' "${cargo_command[*]}"

log="$(mktemp)"
trap 'rm -f "$log"' EXIT
"${cargo_command[@]}" 2>&1 | tee "$log"
cargo_status=${PIPESTATUS[0]}

passed="$(sum_result_metric "$log" passed)"
failed="$(sum_result_metric "$log" failed)"
ran=$((passed + failed))
[ "$ran" -gt 0 ] || {
    echo "REFUSAL: no test ran for '$test_path' (0 passed, 0 failed)" >&2
    echo "REFUSAL: 'ok. 0 passed' is never a pass" >&2
    exit 3
}

if [ "$cargo_status" -ne 0 ] && [ "$failed" -eq 0 ]; then
    echo "REFUSAL: cargo exited $cargo_status without a failing test result" >&2
    exit 4
fi

if [ "$failed" -gt 0 ]; then
    echo "TEST FAILED: $test_path ($failed failed, $passed passed)"
    exit 101
fi

echo "TEST PASSED: $test_path ($passed passed)"
exit 0
