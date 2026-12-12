#!/usr/bin/env bash
# memoryer-start.sh — start the one local Memoryer with managed crash dumps (#345).
#
# Usage: scripts/memoryer-start.sh [--check-only]
#
# Refuses to start when RIG_MEMORYER_PORT (default 15010) is already taken:
# the 14:05:36 SIGABRT was a second instance failing to bind that port. The
# wrapper never signals or restarts a server; it only starts one when the
# port is free. DOTNET_Dbg* make the next unhandled exception land a managed
# heap dump that dotnet-dump can read, unlike a kernel core from systemd.
#
# Two server layouts in $MEMORYER_DIR (default ~/memoryer-local):
#   legacy  bin/Memoryer.Encore.dll run through a dotnet host
#           (MEMORYER_DOTNET, default ~/.dotnet/dotnet);
#   release Memoryer.Encore, the self-contained linux-x64 apphost from the
#           pinned v7.2.0 release zip (scripts/rig-setup.sh installs it).
# The legacy layout wins when both are present, as before this dual-layout
# support (2026-12-12).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/rig-preflight.sh
. "$SCRIPT_DIR/lib/rig-preflight.sh"

CHECK_ONLY=0
case "${1:-}" in
  "") ;;
  --check-only) CHECK_ONLY=1 ;;
  *) echo "usage: memoryer-start.sh [--check-only]" >&2; exit 2 ;;
esac
[ "$#" -le 1 ] || { echo "usage: memoryer-start.sh [--check-only]" >&2; exit 2; }

PORT="${RIG_MEMORYER_PORT:-15010}"
MEMORYER_DIR="${MEMORYER_DIR:-$HOME/memoryer-local}"
DUMP_DIR="${MEMORYER_DUMP_DIR:-$HOME/scratch/memoryer-dumps}"
DOTNET_HOST="${MEMORYER_DOTNET:-$HOME/.dotnet/dotnet}"

# layout: echo legacy|release, empty when neither server is installed.
layout() {
  if [ -f "$MEMORYER_DIR/bin/Memoryer.Encore.dll" ]; then
    echo legacy
  elif [ -x "$MEMORYER_DIR/Memoryer.Encore" ]; then
    echo release
  fi
}

if rig_port_in_use "$PORT"; then
  identity="$(rig_server_identity "$PORT" 2>/dev/null || true)"
  echo "memoryer-start: port $PORT is taken; refusing a second instance (${identity:-identity unknown})" >&2
  exit "$RIG_E_SERVER"
fi

LAYOUT="$(layout)"

if [ "$CHECK_ONLY" -eq 1 ]; then
  if [ -z "$LAYOUT" ]; then
    echo "memoryer-start: port $PORT free but no server layout in $MEMORYER_DIR (run scripts/rig-setup.sh memoryer)" >&2
    exit "$RIG_E_DATA"
  fi
  echo "memoryer-start: port $PORT free; layout $LAYOUT in $MEMORYER_DIR; managed dumps would go to $DUMP_DIR"
  exit 0
fi

[ -n "$LAYOUT" ] || {
  echo "memoryer-start: no $MEMORYER_DIR/bin/Memoryer.Encore.dll and no $MEMORYER_DIR/Memoryer.Encore (set MEMORYER_DIR, or run scripts/rig-setup.sh memoryer)" >&2
  exit "$RIG_E_DATA"
}
mkdir -p "$DUMP_DIR"

cd "$MEMORYER_DIR"
if [ "$LAYOUT" = legacy ]; then
  [ -x "$DOTNET_HOST" ] || {
    echo "memoryer-start: dotnet host '$DOTNET_HOST' is not executable" >&2
    exit 2
  }
  setsid nohup env PATH="$(dirname "$DOTNET_HOST"):$PATH" \
    DOTNET_DbgEnableMiniDump=1 DOTNET_DbgMiniDumpType=2 \
    DOTNET_DbgMiniDumpName="$DUMP_DIR/coredump.%p.%t.dmp" \
    "$DOTNET_HOST" bin/Memoryer.Encore.dll >> server.log 2>&1 < /dev/null &
else
  setsid nohup env \
    DOTNET_DbgEnableMiniDump=1 DOTNET_DbgMiniDumpType=2 \
    DOTNET_DbgMiniDumpName="$DUMP_DIR/coredump.%p.%t.dmp" \
    "$MEMORYER_DIR/Memoryer.Encore" >> server.log 2>&1 < /dev/null &
fi
echo "memoryer-start: started Memoryer (pid $!, layout $LAYOUT) on :$PORT; managed dump path $DUMP_DIR/coredump.<pid>.<epoch>.dmp"
