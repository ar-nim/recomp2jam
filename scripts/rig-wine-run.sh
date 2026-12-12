#!/usr/bin/env bash
# rig-wine-run.sh — one Wine-pair evidence pack, end to end (#240).
#
# Usage:
#   scripts/rig-wine-run.sh OUT_DIR [options]
#
# Options:
#   --display :N              private X display (default: first free in :160-:179)
#   --target SCENE            last scene the drive must reach (default loading)
#   --loading-tap KEY         tap x or escape with SendInput on the first
#                             judged Loading frame (#611)
#   --music-id ID             room music (default 757)
#   --join-mode MODE          dclick (qualified) or hover-press (#240 OPEN arm 1)
#   --row-repaint MODE        none or recreate (host-side 2005 repaint)
#   --repaint-delay S         seconds from room entry before the host rebuild
#   --row-dismiss MODE        auto clears the no-response modal; none keeps
#                             the session its OK button ends with FFF0
#   --wire-tap                log the exe's game-TCP frames pass-through
#   --observe-waiting-seconds S
#                             after a joined 0BBA, poll frames and wire for S
#                             seconds without claiming a Waiting scene
#                             (mint mirrors to :15012; hash the log in provenance)
#   --cue-discover-seconds S   after a proven Waiting capture, inventory controls,
#                             probe READY, then queue the host start command
#   --host-start-delay S      host's automatic start delay (default 20)
#   --playing-hold-seconds S  keep Playing running S after the capture
#                             (default 0; chart-time audio legs)
#   --playing-mash-key KEY    tap KEY during the hold, between
#   --playing-mash-start S    --playing-mash-start and --playing-mash-end
#   --playing-mash-end S      seconds after the Playing capture
#   --playing-wire-mash-key KEYS
#                             comma-separated lane keys tapped in one
#                             helper process starting on the first 4014
#                             wire tick (NOT behind the Playing pixel
#                             capture / Loading gate; Leg 2 pan arm)
#   --playing-wire-mash-delay-seconds S
#                             seconds after that tick before tapping
#   --playing-wire-mash-interval-ms N
#                             helper sleep between taps (default 210)
#   --playing-wire-mash-seconds S
#                             tap-train span (default 45)
#   --playing-wire-mash-hold-ms N
#                             key-down hold per tap (default 40)
#   --playing-wire-mash-scancode
#                             KEYEVENTF_SCANCODE taps (DirectInput lane
#                             judge; virtual-key taps may not register)
#   --playing-wire-mash-xtest
#                             XTEST fake-key taps on the run display
#                             (Wine DI driver reads X11 events)
#   --playing-wire-mash-xtest-focus
#                             XSetInputFocus the exe window before the
#                             XTEST taps (focus falsification arm)
#   --playing-wire-mash-di  write the rotation feed for the staged
#                             DirectInput interposer on the 4014 cue
#   --playing-wire-mash-di-chart PATH
#                             pinned note-head schedule instead of the
#                             rotation (implies --playing-wire-mash-di
#                             in the drive; generate with the Rust
#                             di-chart-schedule over the .ojn chart)
#   --di-interposer         build tools/di-interposer dinput.dll, stage
#                             it beside a COPY exe (RIG_WINE_EXE must not
#                             be the shared ~/scratch/run-full default),
#                             export DI_INTERPOSER_* env for the boot
#   --di-interposer-log     also export DI_INTERPOSER_LOG (the staged
#                             DLL's opt-in load log, off by default) at
#                             <OUT>/di-interposer/load.log; the log is
#                             packaged as an artifact when written. The
#                             staged DLL is removed at stop either way
#   --user-index-id N         guest account (default 1 = tester)
#   --host-user-index-id N    host account (default 3 = t207probe; 0 = no host)
#   --cross DIR               an A/B partner run dir; verify checks the two
#                             packs hold pairwise-distinct screenshots
#   --no-drive                boot and package only (diagnostics)
#
# Phases, each bounded and each a kit call (nothing hand-rolled):
#   1. mint     scripts/rig-mint-launch-argv.sh — the #265 blob builder
#               writes <OUT>/argv.txt (blob + 5 mirrors) from the running
#               Memoryer database, read-only.
#   2. boot     scripts/rig-run.sh run — shared preflight (owned sink,
#               Memoryer, install-root, prefix claim), audio lane, Xvfb,
#               then `scripts/rig-wine.sh launch <argv.txt>`. A flock on
#               scripts/lib/rig-live-lock.sh is inherited by the client and
#               held until it exits, so no second lane can boot (#489).
#   3. drive    scripts/wine-scene.py --attach — SendInput clicks at aims
#               that cite pinned evidence, one capture per scene, scene log.
#   4. stop     scripts/rig-run.sh stop — recorded PIDs only.
#   5. package  run-manifest.sh write + rig-provenance.sh emit (producer
#               kind exe, version 7.55, the exe's sha256 pinned).
#   6. verify   run-manifest.sh verify [+ cross-pair], rig-audio.sh verify.
#
# Exit: 0 when every check passes, 1 when a check fails, 2 on usage error.
# A failed pack is kept whole: nothing is deleted.
#
# Required environment:
#   WINEPREFIX   a Korean-locale Wine prefix (docs/wine-boot.md, Attempt 5)
# Optional:
#   RIG_WINE_EXE         the 7.55 client (default ~/scratch/run-full/OTwo.exe)
#   RIG_WINE_EXE_SHA256  pinned hash the run refuses to violate
#   RIG_WINE_BOOT_TIMEOUT (default 60), RIG_WINE_DRIVE_TIMEOUT (default 600),
#   RIG_WINE_STOP_TIMEOUT (default 120)
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
# shellcheck source=lib/rig-preflight.sh
. "$SCRIPT_DIR/lib/rig-preflight.sh"
# shellcheck source=lib/rig-live-lock.sh
. "$SCRIPT_DIR/lib/rig-live-lock.sh"

die() { echo "rig-wine-run: $*" >&2; exit 2; }

OUT_DIR="${1:-}"
[ -n "$OUT_DIR" ] || die "usage: rig-wine-run.sh OUT_DIR [options]"
shift

DISPLAY_NAME=""
TARGET="loading"
LOADING_TAP=""
MUSIC_ID=757
JOIN_MODE="dclick"
ROW_REPAINT="none"
REPAINT_DELAY=0
ROW_DISMISS="auto"
WIRE_TAP=0
OBSERVE_WAITING_SECONDS=0
CUE_DISCOVER_SECONDS=0
HOST_START_DELAY=20
PLAYING_HOLD_SECONDS=0
PLAYING_MASH_KEY=""
PLAYING_MASH_START=0
PLAYING_MASH_END=0
PLAYING_WIRE_MASH_KEY=""
PLAYING_WIRE_MASH_DELAY_SECONDS=0
PLAYING_WIRE_MASH_INTERVAL_MS=210
PLAYING_WIRE_MASH_SECONDS=45
PLAYING_WIRE_MASH_HOLD_MS=40
PLAYING_WIRE_MASH_SCANCODE=0
PLAYING_WIRE_MASH_XTEST=0
PLAYING_WIRE_MASH_XTEST_FOCUS=0
PLAYING_WIRE_MASH_DI=0
PLAYING_WIRE_MASH_DI_CHART=""
DI_INTERPOSER_BOOT=0
DI_INTERPOSER_LOG_BOOT=0
DI_SHA=off
WIRE_TAP_PORT="${RIG_WIRE_TAP_PORT:-15012}"
GATEWAY_UPSTREAM_PORT=15010
GATEWAY_PORT="$GATEWAY_UPSTREAM_PORT"
USER_INDEX_ID=1
HOST_USER_INDEX_ID=3
CROSS_DIR=""
NO_DRIVE=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --display) DISPLAY_NAME="$2"; shift 2 ;;
    --target) TARGET="$2"; shift 2 ;;
    --loading-tap) LOADING_TAP="$2"; shift 2 ;;
    --music-id) MUSIC_ID="$2"; shift 2 ;;
    --join-mode) JOIN_MODE="$2"; shift 2 ;;
    --row-repaint) ROW_REPAINT="$2"; shift 2 ;;
    --repaint-delay) REPAINT_DELAY="$2"; shift 2 ;;
    --row-dismiss) ROW_DISMISS="$2"; shift 2 ;;
    --wire-tap) WIRE_TAP=1; shift ;;
    --observe-waiting-seconds) OBSERVE_WAITING_SECONDS="$2"; shift 2 ;;
    --cue-discover-seconds) CUE_DISCOVER_SECONDS="$2"; shift 2 ;;
    --host-start-delay) HOST_START_DELAY="$2"; shift 2 ;;
    --playing-hold-seconds) PLAYING_HOLD_SECONDS="$2"; shift 2 ;;
    --playing-mash-key) PLAYING_MASH_KEY="$2"; shift 2 ;;
    --playing-mash-start) PLAYING_MASH_START="$2"; shift 2 ;;
    --playing-mash-end) PLAYING_MASH_END="$2"; shift 2 ;;
    --playing-wire-mash-key) PLAYING_WIRE_MASH_KEY="$2"; shift 2 ;;
    --playing-wire-mash-delay-seconds) PLAYING_WIRE_MASH_DELAY_SECONDS="$2"; shift 2 ;;
    --playing-wire-mash-interval-ms) PLAYING_WIRE_MASH_INTERVAL_MS="$2"; shift 2 ;;
    --playing-wire-mash-seconds) PLAYING_WIRE_MASH_SECONDS="$2"; shift 2 ;;
    --playing-wire-mash-hold-ms) PLAYING_WIRE_MASH_HOLD_MS="$2"; shift 2 ;;
    --playing-wire-mash-scancode) PLAYING_WIRE_MASH_SCANCODE=1; shift ;;
    --playing-wire-mash-xtest) PLAYING_WIRE_MASH_XTEST=1; shift ;;
    --playing-wire-mash-xtest-focus) PLAYING_WIRE_MASH_XTEST_FOCUS=1; shift ;;
    --playing-wire-mash-di) PLAYING_WIRE_MASH_DI=1; shift ;;
    --playing-wire-mash-di-chart) PLAYING_WIRE_MASH_DI_CHART="$2"; shift 2 ;;
    --di-interposer) DI_INTERPOSER_BOOT=1; shift ;;
    --di-interposer-log) DI_INTERPOSER_LOG_BOOT=1; shift ;;
    --user-index-id) USER_INDEX_ID="$2"; shift 2 ;;
    --host-user-index-id) HOST_USER_INDEX_ID="$2"; shift 2 ;;
    --cross) CROSS_DIR="$2"; shift 2 ;;
    --no-drive) NO_DRIVE=1; shift ;;
    *) die "unknown option: $1" ;;
  esac
done

case "$LOADING_TAP" in
  ""|x|escape) ;;
  *) die "unknown --loading-tap '$LOADING_TAP' (want x|escape)" ;;
esac
case "$JOIN_MODE" in
  dclick|hover-press) ;;
  *) die "unknown --join-mode '$JOIN_MODE' (want dclick|hover-press)" ;;
esac
case "$ROW_REPAINT" in
  none|recreate) ;;
  *) die "unknown --row-repaint '$ROW_REPAINT' (want none|recreate)" ;;
esac
case "$ROW_DISMISS" in
  auto|none) ;;
  *) die "unknown --row-dismiss '$ROW_DISMISS' (want auto|none)" ;;
esac
if [ "$WIRE_TAP" -eq 1 ]; then
  GATEWAY_PORT="$WIRE_TAP_PORT"
fi

RIG_WINE_EXE="${RIG_WINE_EXE:-$HOME/scratch/run-full/OTwo.exe}"
RIG_WINE_EXE_SHA256="${RIG_WINE_EXE_SHA256:-83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b}"
RIG_WINE_INJECTOR_DIR="${RIG_WINE_INJECTOR_DIR:-$HOME/scratch/240-fix/injector}"
RIG_WINE_BOOT_TIMEOUT="${RIG_WINE_BOOT_TIMEOUT:-60}"
RIG_WINE_DRIVE_TIMEOUT="${RIG_WINE_DRIVE_TIMEOUT:-600}"
RIG_WINE_STOP_TIMEOUT="${RIG_WINE_STOP_TIMEOUT:-120}"
PAIR="wine-x11-sendinput"

[ -n "${WINEPREFIX:-}" ] || die "WINEPREFIX is required (the Wine leg never uses the default prefix)"
[ -d "$WINEPREFIX" ] || die "WINEPREFIX '$WINEPREFIX' is not a directory"
export WINEPREFIX RIG_WINE_EXE RIG_WINE_INJECTOR_DIR

mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"
# The relay-fastfail interposer appends its interception line here (the
# stderr copy lands in client.log either way); rig-wine.sh launch loads
# the .so through LD_PRELOAD, scoped to the Wine pair's own process tree.
RELAY_FASTFAIL_LOG="$OUT_DIR/relay-fastfail.log"
export RELAY_FASTFAIL_LOG
STATUS_FILE="$OUT_DIR/status"
REPORT_FILE="$OUT_DIR/report.md"
WIRE_LOG="$OUT_DIR/wire/room-stage.log"
WIRE_PID_FILE="$OUT_DIR/wire/tap.pid"
: > "$REPORT_FILE"
echo "FAILED" > "$STATUS_FILE"

note() { echo "rig-wine-run: $*"; echo "- $*" >> "$REPORT_FILE"; }

# The dead-relay interposer is part of every room boot: without it the
# exe's synchronous connect to 203.238.136.52:7788 blocks the UI thread
# 35.785 s (issue #323). Auto-build once from the committed source, the
# same scratch home the SendInput injector uses. RIG_RELAY_FASTFAIL=0
# keeps the falsification arm (b6 vs b8, issue #324) reachable.
ensure_relay_fastfail() {
  local so="$RIG_WINE_INJECTOR_DIR/relay-fastfail.so"
  if [ "${RIG_RELAY_FASTFAIL:-1}" = "0" ]; then
    note "relay-fastfail: disabled (RIG_RELAY_FASTFAIL=0, falsification arm)"
    return 0
  fi
  if [ ! -f "$so" ]; then
    note "relay-fastfail: building $so from scripts/rig-relay-fastfail.c"
    bash "$SCRIPT_DIR/rig-wine.sh" build-relay-fastfail "$RIG_WINE_INJECTOR_DIR" >> "$REPORT_FILE" 2>&1 \
      || die "relay-fastfail build failed"
  fi
  note "relay-fastfail: $(sha256sum "$so" | cut -c1-12) preloaded, log $RELAY_FASTFAIL_LOG"
}

exe_sha256() { sha256sum "$RIG_WINE_EXE" | cut -d' ' -f1; }

# Stage the #699 DirectInput interposer for this boot only. The DLL is
# copied beside RIG_WINE_EXE, so the exe must be a writable copy, never
# the shared baseline (a leftover dinput.dll there would silently feed
# every later pack). The drive writes the feed on the first 4014 cue;
# the DLL's worker retries the load and signals the exe input thread
# (FUN_00544ca0) as entries come due.
prepare_di_interposer() {
  [ "$DI_INTERPOSER_BOOT" = 1 ] || return 0
  local default_exe="$HOME/scratch/run-full/OTwo.exe"
  if [ "$RIG_WINE_EXE" = "$default_exe" ]; then
    die "--di-interposer needs RIG_WINE_EXE pointing at a writable copy, not the shared $default_exe"
  fi
  local exe_dir
  exe_dir="$(dirname "$RIG_WINE_EXE")"
  [ -w "$exe_dir" ] || die "--di-interposer exe dir $exe_dir is not writable"
  mkdir -p "$OUT_DIR/di-feed"
  bash "$REPO_ROOT/tools/di-interposer/build.sh" "$OUT_DIR/di-interposer" >> "$REPORT_FILE" 2>&1 \
    || die "di-interposer build failed (see report)"
  cp "$OUT_DIR/di-interposer/dinput.dll" "$exe_dir/dinput.dll" \
    || die "di-interposer staging into $exe_dir failed"
  local feed_win build_win log_win="off"
  feed_win="$(winepath -w "$OUT_DIR/di-feed/feed.bin" 2>/dev/null || printf '%s' "$OUT_DIR/di-feed/feed.bin")"
  build_win="$(winepath -w "$OUT_DIR/di-interposer" 2>/dev/null || printf '%s' "$OUT_DIR/di-interposer")"
  export DI_INTERPOSER_SCHEDULE="$feed_win"
  export DI_INTERPOSER_MODE="both"
  export WINEDLLPATH="$build_win${WINEDLLPATH:+;$WINEDLLPATH}"
  if [ "$DI_INTERPOSER_LOG_BOOT" = 1 ]; then
    log_win="$(winepath -w "$OUT_DIR/di-interposer/load.log" 2>/dev/null || printf '%s' "$OUT_DIR/di-interposer/load.log")"
    export DI_INTERPOSER_LOG="$log_win"
  else
    unset DI_INTERPOSER_LOG
  fi
  DI_SHA="$(sha256sum "$OUT_DIR/di-interposer/dinput.dll" | cut -c1-12)"
  note "di-interposer: staged sha256 $DI_SHA beside $RIG_WINE_EXE schedule=$feed_win mode=both log=$log_win"
}

verify_pins() {
  [ -f "$RIG_WINE_EXE" ] || die "client exe not found: $RIG_WINE_EXE"
  local actual
  actual="$(exe_sha256)"
  [ "$actual" = "$RIG_WINE_EXE_SHA256" ] || \
    die "client exe sha256 $actual is not the pinned $RIG_WINE_EXE_SHA256"
  note "pins: exe $RIG_WINE_EXE sha256 $actual, wine $(wine --version 2>/dev/null || echo 'unknown')"
}

allocate_display() {
  local candidate
  for candidate in $(seq "${RIG_WINE_DISPLAY_FIRST:-160}" "${RIG_WINE_DISPLAY_LAST:-179}"); do
    if ! xdpyinfo -display ":$candidate" >/dev/null 2>&1; then
      echo ":$candidate"
      return 0
    fi
  done
  return 1
}

phase_mint() {
  note "phase mint (gateway port $GATEWAY_PORT)"
  bash "$SCRIPT_DIR/rig-mint-launch-argv.sh" \
    --user-index-id "$USER_INDEX_ID" --out "$OUT_DIR/argv.txt" \
    --gateway-port "$GATEWAY_PORT" >> "$REPORT_FILE" 2>&1 \
    || { note "mint FAILED"; return 1; }
  return 0
}

phase_wire_tap() {
  [ "$WIRE_TAP" -eq 1 ] || return 0
  note "phase wire-tap on 127.0.0.1:$WIRE_TAP_PORT -> $GATEWAY_UPSTREAM_PORT"
  mkdir -p "$OUT_DIR/wire"
  python3 "$SCRIPT_DIR/wine-room-host.py" --wire-tap \
    --out-dir "$OUT_DIR/wire" --wire-log "$WIRE_LOG" \
    --listen-port "$WIRE_TAP_PORT" --upstream-port "$GATEWAY_UPSTREAM_PORT" \
    > "$OUT_DIR/wire/tap.log" 2>&1 &
  echo "$!" > "$WIRE_PID_FILE"
  local tries=0
  while [ "$tries" -lt 50 ]; do
    if grep -q 'wire-tap listening' "$WIRE_LOG" 2>/dev/null; then
      note "wire-tap ready pid $(cat "$WIRE_PID_FILE") log $WIRE_LOG"
      return 0
    fi
    sleep 0.2
    tries=$((tries + 1))
  done
  note "wire-tap FAILED to become ready (see wire/tap.log)"
  return 1
}

# The join verdict belongs in the manifest, not only in drive.log. The
# wire log is the oracle: 0BBA is opcode 3002 decimal (0x0BBA on the wire).
join_outcome_fields() {
  local opcode=absent
  local press_count=0
  if [ -s "$WIRE_LOG" ] && grep -Eq 'opcode=(3002|0BBA) ' "$WIRE_LOG"; then
    opcode=present
  fi
  if [ -s "$OUT_DIR/drive.log" ]; then
    # Both join stimuli are pressures: hover-press sends one press, dclick
    # sends one double-click and logs that line instead of a press line.
    press_count="$(grep -Ec 'inject send-(press|double-click) ' "$OUT_DIR/drive.log" || true)"
  fi
  printf 'join_0BBA=%s join_press_count=%s' "$opcode" "$press_count"
}

# The first-4014 receipt verdict belongs in the manifest, not only in
# drive.log: the drive stamps the cue in unix ms (receipt_unix_ms=)
# beside mono_ns, and the pack carries that stamp so receipt vs the
# starter-implied unix and the feed origin_ms compare in one place.
first4014_receipt_field() {
  local receipt_ms=none
  if [ -s "$OUT_DIR/drive.log" ]; then
    receipt_ms="$(sed -n 's/.*wire mash first 4014 .*receipt_unix_ms=\([0-9][0-9]*\).*/\1/p' "$OUT_DIR/drive.log" | head -1)"
    [ -n "$receipt_ms" ] || receipt_ms=none
  fi
  printf 'wire_first4014_receipt_unix_ms=%s' "$receipt_ms"
}

stop_wire_tap() {
  [ -f "$WIRE_PID_FILE" ] || return 0
  local tap_pid
  tap_pid="$(cat "$WIRE_PID_FILE")"
  if kill -0 "$tap_pid" 2>/dev/null; then
    kill -TERM "$tap_pid"
  fi
  note "wire-tap stopped pid $tap_pid"
}

phase_boot() {
  note "phase boot on $DISPLAY_NAME"
  local boot_log="$OUT_DIR/phases-boot.log"
  if ! timeout "$RIG_WINE_BOOT_TIMEOUT" bash "$SCRIPT_DIR/lib/rig-boot-env.sh" exec \
      bash "$SCRIPT_DIR/rig-run.sh" run \
      "$DISPLAY_NAME" "$OUT_DIR" -- scripts/rig-wine.sh launch "$OUT_DIR/argv.txt" \
      > "$boot_log" 2>&1; then
    note "boot FAILED (see phases-boot.log); last lines:"
    tail -5 "$boot_log" >> "$REPORT_FILE" || true
    return 1
  fi
  note "boot ok: $(grep -c . "$boot_log") log lines, pidfile $(grep -c . "$OUT_DIR/pids") entries"
  return 0
}

# An observation leg refuses to claim the Waiting scene by design: the
# drive logs the stage it saw but leaves the scene unlabelled. That line,
# not a scene label, is the success condition for this leg only.
observation_only_waiting_reached() {
  [ "$OBSERVE_WAITING_SECONDS" -gt 0 ] &&
    [ "$TARGET" = "waiting" ] &&
    grep -qF 'stage waiting NOT claimed reason=observation-only' \
      "$OUT_DIR/drive.log" 2>/dev/null
}

phase_drive() {
  note "phase drive (target $TARGET)"
  local -a tap_args=()
  [ -z "${LOADING_TAP:-}" ] || tap_args=(--loading-tap "$LOADING_TAP")
  timeout "$RIG_WINE_DRIVE_TIMEOUT" python3 "$SCRIPT_DIR/wine-scene.py" \
    --attach "$OUT_DIR" --display "$DISPLAY_NAME" --target "$TARGET" \
    "${tap_args[@]}" \
    --music-id "$MUSIC_ID" --join-mode "$JOIN_MODE" \
    --row-repaint "$ROW_REPAINT" --repaint-delay "$REPAINT_DELAY" \
    --row-dismiss "$ROW_DISMISS" --wire-log "$WIRE_LOG" \
    --observe-waiting-seconds "$OBSERVE_WAITING_SECONDS" \
    --cue-discover-seconds "$CUE_DISCOVER_SECONDS" \
    --host-start-delay "$HOST_START_DELAY" --playing-hold-seconds "${PLAYING_HOLD_SECONDS:-0}" \
    --playing-mash-key "${PLAYING_MASH_KEY:-}" --playing-mash-start "${PLAYING_MASH_START:-0}" \
    --playing-mash-end "${PLAYING_MASH_END:-0}" \
    --playing-wire-mash-key "${PLAYING_WIRE_MASH_KEY:-}" --playing-wire-mash-delay-seconds "${PLAYING_WIRE_MASH_DELAY_SECONDS:-0}" \
    --playing-wire-mash-interval-ms "${PLAYING_WIRE_MASH_INTERVAL_MS:-210}" --playing-wire-mash-seconds "${PLAYING_WIRE_MASH_SECONDS:-45}" --playing-wire-mash-hold-ms "${PLAYING_WIRE_MASH_HOLD_MS:-40}" --playing-wire-mash-di-chart "${PLAYING_WIRE_MASH_DI_CHART:-}" $( [ "$PLAYING_WIRE_MASH_SCANCODE" = 1 ] && echo --playing-wire-mash-scancode ) $( [ "$PLAYING_WIRE_MASH_XTEST" = 1 ] && echo --playing-wire-mash-xtest ) $( [ "$PLAYING_WIRE_MASH_XTEST_FOCUS" = 1 ] && echo --playing-wire-mash-xtest-focus ) $( [ "$PLAYING_WIRE_MASH_DI" = 1 ] && echo --playing-wire-mash-di ) \
    --host-user-index-id "$HOST_USER_INDEX_ID" \
    --wineprefix "$WINEPREFIX" > "$OUT_DIR/phases-drive.log" 2>&1 || true
  local reached sequence
  reached="$(bash "$SCRIPT_DIR/scene-probe.sh" "$OUT_DIR/drive.log" 2>/dev/null || echo none)"
  sequence="$(bash "$SCRIPT_DIR/scene-probe.sh" "$OUT_DIR/drive.log" --sequence 2>/dev/null || echo none)"
  note "drive reached '$reached'"
  # Success is the target appearing in the labelled scene sequence, not
  # the last scene equalling it: the planet leg drives on into channel
  # (wine-scene.py captures channel before its room check), so a planet
  # capture that reached channel would otherwise report FAILED despite
  # planet being labelled (measured 2026-12-12, rig-setup probe pack).
  if printf '%s\n' "$sequence" | grep -qxF "$TARGET"; then
    return 0
  fi
  if observation_only_waiting_reached; then
    note "drive waiting observed but NOT claimed (observation-only)"
    return 0
  fi
  note "drive FAILED to reach '$TARGET' (see drive.log)"
  return 1
}

phase_stop() {
  # Remove the staged interposer so the copy exe never feeds a later
  # pack booted without --di-interposer (the load log stays in OUT_DIR).
  if [ "$DI_INTERPOSER_BOOT" = 1 ]; then
    rm -f "$(dirname "$RIG_WINE_EXE")/dinput.dll"
    note "di-interposer: unstaged $(dirname "$RIG_WINE_EXE")/dinput.dll"
  fi
  note "phase stop"
  # A clean stop removes the pidfile; keep the record of what ran.
  [ -f "$OUT_DIR/pids" ] && cp -f "$OUT_DIR/pids" "$OUT_DIR/pids.txt"
  timeout "$RIG_WINE_STOP_TIMEOUT" bash "$SCRIPT_DIR/rig-run.sh" stop "$OUT_DIR" \
    >> "$REPORT_FILE" 2>&1 || note "stop reported a problem (evidence kept)"
  stop_wire_tap
  return 0
}

phase_package() {
  note "phase package"
  # A --no-drive diagnostic boot has no drive.log. Omitting --input-log
  # keeps the manifest honest: the pack declares no input log rather than
  # inventing one.
  local -a input_log_args=()
  if [ "$NO_DRIVE" -eq 0 ]; then
    input_log_args=(--input-log "$OUT_DIR/drive.log")
  fi
  local relay_sha=off
  if [ "${RIG_RELAY_FASTFAIL:-1}" != "0" ] && [ -f "$RIG_WINE_INJECTOR_DIR/relay-fastfail.so" ]; then
    relay_sha="$(sha256sum "$RIG_WINE_INJECTOR_DIR/relay-fastfail.so" | cut -c1-12)"
  fi
  bash "$SCRIPT_DIR/run-manifest.sh" write "$OUT_DIR" \
    --pair "$PAIR" \
    --build "$(git -C "$REPO_ROOT" rev-parse HEAD)" \
    --script "scripts/wine-scene.py (target $TARGET, music $MUSIC_ID, join $JOIN_MODE, repaint $ROW_REPAINT, dismiss $ROW_DISMISS)" \
    --params "display=$DISPLAY_NAME sink=$(sed -n "s/^export PULSE_SINK='\([^']*\)'$/\1/p" "$OUT_DIR/env.sh" | head -1) exe_sha256=$RIG_WINE_EXE_SHA256 wire_tap=$WIRE_TAP loading_tap=${LOADING_TAP:-none} wire_mash=${PLAYING_WIRE_MASH_KEY:-none} wire_mash_delay_s=${PLAYING_WIRE_MASH_DELAY_SECONDS:-0} wire_mash_interval_ms=${PLAYING_WIRE_MASH_INTERVAL_MS:-210} wire_mash_seconds=${PLAYING_WIRE_MASH_SECONDS:-45} wire_mash_hold_ms=${PLAYING_WIRE_MASH_HOLD_MS:-40} wire_mash_scancode=${PLAYING_WIRE_MASH_SCANCODE:-0} wire_mash_xtest=${PLAYING_WIRE_MASH_XTEST:-0} wire_mash_xtest_focus=${PLAYING_WIRE_MASH_XTEST_FOCUS:-0} wire_mash_di=${PLAYING_WIRE_MASH_DI:-0} wire_mash_di_chart=${PLAYING_WIRE_MASH_DI_CHART:-none} $(first4014_receipt_field) di_interposer=$DI_SHA di_interposer_log=$DI_INTERPOSER_LOG_BOOT gateway_port=$GATEWAY_PORT relay_fastfail=$relay_sha $(join_outcome_fields) $(rig_server_identity_params "$OUT_DIR")" \
    "${input_log_args[@]}" >> "$REPORT_FILE" 2>&1 \
    || { note "manifest write FAILED"; return 1; }
  local injector="$RIG_WINE_INJECTOR_DIR/sendinput-helper.exe.so"
  local -a injector_args=()
  [ -f "$injector" ] && injector_args=(--injector "$injector")
  local -a wire_args=()
  if [ "$WIRE_TAP" -eq 1 ]; then
    [ -s "$WIRE_LOG" ] || { note "wire log missing or empty: $WIRE_LOG"; return 1; }
    wire_args=(--artifact wire/room-stage.log)
  fi
  local -a relay_args=()
  [ -s "$OUT_DIR/relay-fastfail.log" ] && relay_args=(--artifact relay-fastfail.log)
  local -a di_log_args=()
  [ -s "$OUT_DIR/di-interposer/load.log" ] && di_log_args=(--artifact di-interposer/load.log)
  local -a timing_args=()
  [ -s "$OUT_DIR/artifacts/loading-gate-timing.tsv" ] && \
    timing_args=(--artifact artifacts/loading-gate-timing.tsv)
  bash "$SCRIPT_DIR/rig-provenance.sh" emit "$OUT_DIR" \
    --producer "$RIG_WINE_EXE" --producer-kind exe --producer-version 7.55 \
    --expect-producer-sha256 "$RIG_WINE_EXE_SHA256" \
    --capture-tool ffmpeg --pair "$PAIR" \
    --command "scripts/rig-wine.sh launch $OUT_DIR/argv.txt (wine explorer /desktop=o2jam,800x600 $RIG_WINE_EXE, argv = AuthParameters blob + 5 |test|??|addr|port mirrors from argv.txt)" \
    --artifact argv.txt --artifact argv.txt.fields \
    --artifact audio/route-snapshot.txt \
    --artifact audio/route-baseline.txt \
    "${wire_args[@]}" \
    "${relay_args[@]}" \
    "${di_log_args[@]}" \
    "${timing_args[@]}" \
    "${injector_args[@]}" >> "$REPORT_FILE" 2>&1 \
    || { note "provenance emit FAILED"; return 1; }
  return 0
}

phase_verify() {
  local ok=0
  note "phase verify"
  local shots
  shots="$(find "$OUT_DIR/artifacts/screenshots" -name '*.png' 2>/dev/null | wc -l)"
  note "screenshots: $shots captured, $(find "$OUT_DIR/artifacts/screenshots" -name '*.png' -exec md5sum {} \; 2>/dev/null | awk '{print $1}' | sort -u | wc -l) distinct"
  if [ -n "$CROSS_DIR" ]; then
    if bash "$SCRIPT_DIR/run-manifest.sh" verify "$OUT_DIR/manifest.json" "$CROSS_DIR/manifest.json" >> "$REPORT_FILE" 2>&1; then
      note "check manifest: PASS (A/B with $CROSS_DIR: no shared screenshot)"
    else
      note "check manifest: FAIL (A/B with $CROSS_DIR)"
      ok=1
    fi
  else
    if bash "$SCRIPT_DIR/run-manifest.sh" verify "$OUT_DIR/manifest.json" >> "$REPORT_FILE" 2>&1; then
      note "check manifest: PASS (artifact set, distinct screenshots, provenance, audio)"
    else
      note "check manifest: FAIL"
      ok=1
    fi
  fi
  if bash "$SCRIPT_DIR/rig-audio.sh" verify "$OUT_DIR" >> "$REPORT_FILE" 2>&1; then
    note "check audio: PASS ($(sed -n 's/^peak_dbfs=//p' "$OUT_DIR/audio/manifest" | head -1) dBFS peak, lane captured)"
  else
    note "check audio: FAIL"
    ok=1
  fi
  if bash "$SCRIPT_DIR/rig-provenance.sh" cite "$OUT_DIR" --claim exe >> "$OUT_DIR/citation.txt" 2>&1; then
    note "check cite: PASS (exe claim allowed; citation.txt written)"
  else
    note "check cite: FAIL (the pack may not be cited as exe evidence)"
    ok=1
  fi
  return "$ok"
}

main() {
  rig_live_lock_acquire "rig-wine-run:$OUT_DIR pid=$$" || {
    note "live lane lock unavailable; no client booted"
    return 1
  }
  rig_live_lock_install_release_trap
  verify_pins
  ensure_relay_fastfail
  prepare_di_interposer
  if [ -z "$DISPLAY_NAME" ]; then
    DISPLAY_NAME="$(allocate_display)" || die "no free display in :160-:179"
  fi
  note "run dir $OUT_DIR, display $DISPLAY_NAME, pair $PAIR"
  local failed=0 booted=0
  phase_mint || failed=1
  if [ "$failed" -eq 0 ]; then phase_wire_tap || failed=1; fi
  if [ "$failed" -eq 0 ]; then
    if phase_boot; then booted=1; else failed=1; fi
  fi
  if [ "$failed" -eq 0 ] && [ "$NO_DRIVE" -eq 0 ]; then phase_drive || failed=1; fi
  phase_stop || true
  # A drive that stopped short is still evidence: package and verify it so
  # the negative result carries a manifest instead of an unlabelled pack.
  if [ "$booted" -eq 1 ]; then
    phase_package || failed=1
    phase_verify || failed=1
  fi
  if [ "$failed" -eq 0 ]; then
    echo "PASS" > "$STATUS_FILE"
    note "status PASS"
    return 0
  fi
  note "status FAILED (pack kept: $OUT_DIR)"
  return 1
}

main
