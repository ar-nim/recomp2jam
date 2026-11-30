#!/usr/bin/env bash
# check-shell-patterns.sh — fail a script whose pkill/pgrep -f pattern can
# match its own invocation.
#
# `pgrep -f` and `pkill -f` match the whole command line, and the shell
# running the command carries the pattern in its own command line. The
# documented incident: `pkill -f 'Xvfb :192'` killed the invoking shell
# mid-write three times in one campaign (docs/agents/agent-habits.md).
#
# Allowed: a pattern holding `[` (the bracket class that cannot match
# itself), or a variable (the pattern is decided at run time).
#
# Usage: scripts/check-shell-patterns.sh [file ...]   (default: tracked scripts)
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

list_targets() {
    if [ "$#" -gt 0 ]; then
        printf '%s\n' "$@"
        return
    fi
    git -C "$REPO_ROOT" ls-files '*.sh' | sed "s|^|$REPO_ROOT/|"
}

failures=0
while IFS= read -r file; do
    [ -f "$file" ] || continue
    while IFS=: read -r line_no text; do
        # Strip the comment tail so prose about the trap cannot trip it.
        code="${text%%#*}"
        # Quoted pattern first (it may hold spaces), then an unquoted word.
        pattern=$(printf '%s' "$code" | sed -nE "s/.*(pkill|pgrep)[[:space:]]+-f[[:space:]]*([\"'])([^\"']*)\2.*/\3/p")
        if [ -z "$pattern" ]; then
            pattern=$(printf '%s' "$code" | sed -nE "s/.*(pkill|pgrep)[[:space:]]+-f[[:space:]]+([^[:space:];]+).*/\2/p")
        fi
        [ -n "$pattern" ] || continue
        case "$pattern" in
            *'['*|*'$'*) continue ;;
        esac
        printf 'check-shell-patterns: %s:%s: %s -f pattern can match its own shell: %s\n' \
            "${file#"$REPO_ROOT"/}" "$line_no" "$(printf '%s' "$code" | grep -oE '(pkill|pgrep)' | head -1)" "$pattern" >&2
        failures=$((failures + 1))
    done < <(grep -nE '(pkill|pgrep)[[:space:]]+-f[[:space:]]' "$file" || true)
done < <(list_targets "$@")

if [ "$failures" -ne 0 ]; then
    printf 'check-shell-patterns: %d pattern(s) can match their own shell; use a bracket class, a variable, or a stop command\n' "$failures" >&2
    exit 1
fi
echo "check-shell-patterns: ok"
