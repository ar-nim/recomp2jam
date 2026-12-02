#!/usr/bin/env bash
# Prove the paint census guard detects a deleted generated Z row.
# The script deletes one row in a temporary copy of channel.md, runs the
# strict guard, restores the file, and propagates the guard's RED status
# (accept-lane.sh requires a nonzero exit for a successful mutation).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DOC="$REPO_ROOT/docs/parity/coverage/channel.md"
ROW='| `IDC_BACK_SCHANNEL_1` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |'
BACKUP="$(mktemp)"
MUTATED="$BACKUP.mutated"

restore() {
    cp -- "$BACKUP" "$DOC"
    rm -f -- "$BACKUP" "$MUTATED"
}
trap restore EXIT

cp -- "$DOC" "$BACKUP"
grep -Fqx -- "$ROW" "$DOC" || {
    echo "mutation: target Z row absent from $DOC" >&2
    exit 2
}
grep -Fvx -- "$ROW" "$DOC" > "$MUTATED"
mv -- "$MUTATED" "$DOC"

cd "$REPO_ROOT"
set +e
cargo test -p o2jam-shell --test paint_id_census -- --nocapture
guard_status=$?
set -e
if [ "$guard_status" -eq 0 ]; then
    echo "mutation: guard stayed GREEN without the Z row" >&2
    exit 1
fi
echo "mutation: guard went RED without the Z row (exit $guard_status)"
exit "$guard_status"
