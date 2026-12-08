#!/usr/bin/env bash
# state-commit.sh — commit ONLY the named state files, refusing when the
# tree carries anything else (retro S3, 2026-12-08: `git add -A` on a
# STATE.md commit swept a lane's stray patch into the commit and reded
# main for a tick).
#
# Usage: scripts/state-commit.sh <commit-message> [extra-named-file...]
# Stages STATE.md plus any extra NAMED files (paths as given, relative to
# the repo root). Aborts with the stray paths listed when any other
# tracked path is modified.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

msg="${1:?usage: state-commit.sh <commit-message> [extra-named-file...]}"
shift || true

allowed=("STATE.md" "$@")
strays=()
while IFS= read -r line; do
    path="${line:3}"
    keep=0
    for a in "${allowed[@]}"; do
        if [ "$path" = "$a" ]; then keep=1; break; fi
    done
    if [ "$keep" -eq 0 ]; then strays+=("$path"); fi
done < <(git status --porcelain --untracked-files=no)

if [ "${#strays[@]}" -gt 0 ]; then
    echo "state-commit: REFUSING — the tree carries changes outside the named files:" >&2
    printf '  %s\n' "${strays[@]}" >&2
    echo "commit or discard them first (or name them explicitly)." >&2
    exit 1
fi

git add -- "${allowed[@]}"
git commit -m "$msg"
echo "state-commit: committed ${#allowed[@]} file(s): ${allowed[*]}"
