#!/usr/bin/env bash
# mutate.sh — make one mutation, require a named guard to fail, restore.
#
# Usage: scripts/mutate.sh --file <path> --from <text> --to <text> \
#            --test <full::test::path> [--test <full::test::path> ...]
#
# Exit 101: MUTATION RED (every named test failed; non-zero for accept-lane).
# Exit 1: MUTATION NOT RED (a named guard stayed green).
# Exit 2: REFUSAL (usage, dirty tree, unknown file, or ambiguous --from).
# Exit 3: REFUSAL (a named test did not run).
# Exit 4: REFUSAL (restore or rebuild failed).
#
# The EXIT trap restores with git checkout, touches the file, and rebuilds
# with cargo test --no-run. Cargo uses mtime, so a plain mv restore leaves the
# mutant binary in place (docs/agents/agent-habits.md).
set -uo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

usage() {
    echo "usage: scripts/mutate.sh --file <path> --from <text> --to <text> --test <full::test::path> [--test ...]" >&2
    exit 2
}

refuse() {
    echo "REFUSAL: $*" >&2
    exit 2
}

file=""
from_text=""
to_text=""
tests=()
while [ "$#" -gt 0 ]; do
    case "$1" in
        --file) file="${2:-}"; shift 2 ;;
        --from) from_text="${2:-}"; shift 2 ;;
        --to) to_text="${2:-}"; shift 2 ;;
        --test) tests+=("${2:-}"); shift 2 ;;
        *) usage ;;
    esac
done

[ -n "$file" ] && [ -n "$from_text" ] && [ -n "$to_text" ] \
    && [ "${#tests[@]}" -gt 0 ] || usage
[ -f "$file" ] || refuse "file not found: $file"
for test_path in "${tests[@]}"; do
    [ -n "$test_path" ] || usage
done

file_absolute="$(realpath -- "$file")"
repo_root="$(git -C "$(dirname "$file_absolute")" rev-parse --show-toplevel 2>/dev/null)" \
    || refuse "file is not in a git worktree: $file"
file_relative="${file_absolute#"$repo_root"/}"
cd "$repo_root" || refuse "cannot enter $repo_root"

[ -z "$(git status --porcelain)" ] || {
    echo "REFUSAL: tree is dirty; commit or stash before mutating" >&2
    git status --short >&2
    exit 2
}
git ls-files --error-unmatch -- "$file_relative" >/dev/null 2>&1 \
    || refuse "file is not tracked: $file_relative"

occurrences="$(python3 - "$file_absolute" "$from_text" <<'PY'
from pathlib import Path
import sys

print(Path(sys.argv[1]).read_text().count(sys.argv[2]))
PY
)" || refuse "could not read $file_relative"
[ "$occurrences" = "1" ] \
    || refuse "expected exactly one occurrence of --from in $file_relative, found $occurrences"

mutation_applied=0
# Called by the EXIT trap, not by a direct statement.
# shellcheck disable=SC2329
restore_and_rebuild() {
    local caller_status=$?
    trap - EXIT
    [ "$mutation_applied" -eq 1 ] || exit "$caller_status"

    printf 'RESTORE: git checkout -- %s\n' "$file_relative"
    git checkout -- "$file_relative" || {
        echo "REFUSAL: git checkout failed for $file_relative" >&2
        exit 4
    }
    printf 'TOUCH: touch %s\n' "$file_relative"
    touch "$file_absolute" || {
        echo "REFUSAL: touch failed for $file_relative" >&2
        exit 4
    }
    echo "REBUILD: cargo test --no-run"
    cargo test --no-run || {
        echo "REFUSAL: cargo test --no-run failed after restore" >&2
        exit 4
    }
    [ -z "$(git status --porcelain)" ] || {
        echo "REFUSAL: tree left dirty after restore" >&2
        git status --short >&2
        exit 2
    }
    echo "TREE CLEAN: git status --porcelain is empty"
    exit "$caller_status"
}
trap restore_and_rebuild EXIT

# Arm the trap before the edit: even a failed write must not leave a stale
# binary behind. Restoring an unchanged file is harmless.
mutation_applied=1

python3 - "$file_absolute" "$from_text" "$to_text" <<'PY'
from pathlib import Path
import sys

path = Path(sys.argv[1])
source_text, before, after = path.read_text(), sys.argv[2], sys.argv[3]
if source_text.count(before) != 1:
    sys.exit("--from changed between the preflight check and the edit")
path.write_text(source_text.replace(before, after, 1))
PY
printf 'MUTATION APPLIED: %s\n' "$file_relative"

all_tests_failed=1
for test_path in "${tests[@]}"; do
    printf 'COMMAND: %s %s\n' "$script_dir/t.sh" "$test_path"
    test_output="$("$script_dir/t.sh" "$test_path" 2>&1)"
    test_status=$?
    printf '%s\n' "$test_output"

    case "$test_status" in
        0)
            echo "GUARD STAYED GREEN: $test_path"
            all_tests_failed=0
            ;;
        101)
            echo "GUARD FAILED AS INTENDED: $test_path"
            ;;
        2|3|4)
            echo "REFUSAL: $test_path did not run (exit $test_status)"
            echo "MUTATION NOT RED: the named test did not run"
            exit "$test_status"
            ;;
        *)
            echo "REFUSAL: unexpected test exit $test_status for $test_path"
            echo "MUTATION NOT RED: the named test did not report a failure"
            exit 4
            ;;
    esac
done

if [ "$all_tests_failed" -eq 0 ]; then
    echo "MUTATION NOT RED: at least one named guard stayed GREEN"
    exit 1
fi

echo "MUTATION RED: every named test failed under the mutation"
echo "MUTATION EXIT: 101 (intended guard failure, non-zero for accept-lane.sh)"
exit 101
