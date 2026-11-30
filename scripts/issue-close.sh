#!/usr/bin/env bash
# issue-close.sh — post a gated close comment, verify it, then close (#1189).
#
# Usage: scripts/issue-close.sh <number> <comment-file>
#
# The old three-command sequence in docs/agents/issue-tracker.md#close was
# easy to invert: an issue could be closed while its close comment was still
# gate-failed. This wrapper owns the order. It does not call `gh issue close`
# until the gated post is verified as the last comment.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

usage() {
    echo "usage: $0 <number> <comment-file>" >&2
    exit 2
}

[ $# -eq 2 ] || usage
issue="$1"
comment_file="$2"
[[ "$issue" =~ ^[0-9]+$ ]] || { echo "issue must be a number: $issue" >&2; exit 2; }
[ -f "$comment_file" ] || { echo "no such comment file: $comment_file" >&2; exit 2; }

fail() {
    echo "issue-close: $*" >&2
    exit 1
}

issue_snapshot() {
    gh issue view "$issue" --json state,stateReason,comments
}

json_value() {
    printf '%s\n' "$1" | jq -r "$2"
}

post_gated_comment() {
    if ! scripts/issue-comment-gated.sh "$issue" "$comment_file" --close; then
        fail "GATE FAILED; #$issue is still OPEN (no close attempted)"
    fi
}

assert_comment_is_last() {
    local snapshot last_comment expected
    snapshot="$(issue_snapshot)"
    last_comment="$(json_value "$snapshot" '.comments[-1].body // ""')"
    expected="$(cat "$comment_file")"
    [ "$last_comment" = "$expected" ] ||
        fail "close comment is not the last comment on #$issue; issue left OPEN"
}

close_and_read_back() {
    local snapshot state reason
    gh issue close "$issue" --reason completed
    snapshot="$(issue_snapshot)"
    state="$(json_value "$snapshot" '.state // ""')"
    reason="$(json_value "$snapshot" '.stateReason // ""')"
    printf 'issue-close: #%s state=%s stateReason=%s\n' "$issue" "$state" "$reason"
    [ "$state" = "CLOSED" ] || fail "#$issue read back as '$state', not CLOSED"
}

post_gated_comment
assert_comment_is_last
close_and_read_back
