#!/usr/bin/env bash
# check-tautological-asserts.sh — refuse a guard that cannot fail on the thing
# it names (#1214, rule in CODING_STANDARDS.md "Independent expected side").
#
# Usage:
#   scripts/check-tautological-asserts.sh                  # scan crates/
#   scripts/check-tautological-asserts.sh --diff <base>    # only changed files
#
# Fails on an `assert_eq!` whose two sides are the same token: that assertion
# is true whatever the production code does.
#
# Prints, without failing, a review list: an assertion whose expected side is a
# production constant is a candidate for the rule, because the reader must ask
# "does editing the production constant fail this guard?".
set -euo pipefail

cd "$(dirname "$0")/.."

scan_root="crates"
if [ "${1:-}" = "--diff" ]; then
    base="${2:?--diff needs a base commit}"
    if ! git rev-parse --verify --quiet "$base" >/dev/null; then
        echo "check-tautological-asserts: unknown base $base" >&2
        exit 2
    fi
    mapfile -t files < <(git diff --name-only --diff-filter=AM "$base"...HEAD -- "$scan_root" \
        | grep -E '\.rs$' || true)
else
    mapfile -t files < <(find "$scan_root" -type f -name '*.rs' | sort)
fi

[ "${#files[@]}" -gt 0 ] || { echo "check-tautological-asserts: no files scanned"; exit 0; }

python3 "$(dirname "$0")/tautological_asserts.py" "${files[@]}"
