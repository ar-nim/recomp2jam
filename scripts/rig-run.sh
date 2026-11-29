#!/usr/bin/env bash
# rig-run.sh — launch hygiene for Wine/X rig sessions (retro 2026-11-11, issue #61).
#
# Usage:
#   scripts/rig-run.sh run <display> <out-dir> -- <binary> [args...]
#   scripts/rig-run.sh run-auto <out-dir> -- <binary> [args...]
#   scripts/rig-run.sh stop <out-dir>
#   scripts/rig-run.sh status <out-dir>
#   scripts/rig-run.sh registry
#   scripts/rig-run.sh selftest
#
# run-auto allocates a display from the registry (a lock per display with
# owner PID + purpose), so two concurrent runs cannot share one display. The
# claim is released by `stop`; collisions are reported, never killed (#282).
#
# run: enforces the shared preflight (scripts/lib/rig-preflight.sh) — no
#     conflicting display/port/prefix claims, no occupied relay ports,
#     virtual/null audio sink present and selected (NEVER the speakers),
#     Memoryer up and answering (unless RIG_EXPECT_MEMORYER=0), install-root
#     readable — then opens the audio lane (scripts/rig-audio.sh: a per-run
#     owned sink plus a monitor-tap recorder into <out-dir>/audio/audio.wav),
#     starts Xvfb on <display> when absent, launches <binary> in the
#     background with sanitized env, asserts the client's streams landed on
#     the run sink (a stream on the system default sink aborts the run),
#     and records every PID it started in <out-dir>/pids and every claim it
#     owns in <out-dir>/claims.
# stop: kills only the PIDs recorded in <out-dir>/pids, verifying each
#     process still matches what was started. Never pattern-kills. Cleanup
#     failures are recorded in <out-dir>/cleanup-failures.log, the evidence
#     (pidfile, logs, claims) is kept, and stop exits 16.
#
# Refusals:
#   - malformed invocations exit 2 (usage errors)
#   - display conflicts exit 10 (:98 reserved; the caller's own DISPLAY;
#     a leaked Wayland environment; a display claimed by a live run;
#     no free display in the allocation range)
#   - port/audio/server/data/prefix rejections exit 11/12/13/14/15
#     (see scripts/lib/rig-preflight.sh)
#   - a timed-out live-lane lock exits 17 (only one client may boot)
set -euo pipefail

RIG_LIB="$(cd "$(dirname "$0")/lib" && pwd)/rig-preflight.sh"
# shellcheck source=lib/rig-preflight.sh
. "$RIG_LIB"
# Native Rust boots clear inherited Wayland/Wine state (#719); a Wine boot
# keeps its prefix. The one run-class query lives here; the display pin lives
# in play-local.sh. #745: run and identity consumers share that same query.
# shellcheck source=lib/rig-client-display.sh
. "$(cd "$(dirname "$0")/lib" && pwd)/rig-client-display.sh"
# The audio lane (monitor tap, probe, verifier) lives in one module and is
# sourced here so `run`/`stop` drive it and `scripts/rig-audio.sh` can be
# used standalone (#279).
# shellcheck source=rig-audio.sh
. "$(cd "$(dirname "$0")" && pwd)/rig-audio.sh"
# The X display stubs (`xdpyinfo` / `Xvfb`) are shared with the AFK runner's
# selftest, so both selftests stub the display from one home.
# shellcheck source=lib/rig-stub-display.sh
. "$(cd "$(dirname "$0")" && pwd)/lib/rig-stub-display.sh"
# One live client lane: the descriptor is inherited by the booted client,
# so the lane stays held after this launcher returns (#489).
# shellcheck source=lib/rig-live-lock.sh
. "$(cd "$(dirname "$0")" && pwd)/lib/rig-live-lock.sh"

die() { echo "rig-run: $*" >&2; exit 2; }

fail_with() { local code="$1"; shift; echo "rig-run: $*" >&2; exit "$code"; }

# --- environment capture (before any sanitizing) -------------------------
CALLER_DISPLAY="${DISPLAY:-}"
CALLER_WAYLAND="${WAYLAND_DISPLAY:-}"
# Explicit sink intent is captured before sanitizing so an agent's own
# virtual sink can be allocated without silently replacing a caller's choice.
CALLER_SINK="${PULSE_SINK:-}"

sanitize_env() {
  # The owner-path sink exception must never ride in from the owner's shell.
  unset WAYLAND_DISPLAY XDG_SESSION_TYPE QT_QPA_PLATFORM RIG_OWNER_PATH 2>/dev/null || true
  export WINIT_UNIX_BACKEND=x11
  # Containment default: automated audio never reaches the speakers. An
  # explicitly chosen sink still passes through the null-sink preflight.
  : "${PULSE_SINK:=wine_null}"
  export PULSE_SINK
  # #1176: OTwo.exe imports no .NET, but Wine 11.23 nags for wine-mono on a
  # fresh prefix and covers the client. The installer lane uses this override
  # too; set it before prefix setup and the client launch, not after either.
  export WINEDLLOVERRIDES="mscoree,mshtml="
}

refuse_leaked_wayland() {
  [ -n "$CALLER_WAYLAND" ] && fail_with "$RIG_E_DISPLAY" "WAYLAND_DISPLAY is set ('$CALLER_WAYLAND'); open a clean shell or unset it, then re-run (a Wayland leak once put the client window on the real desktop)"
  [ "${XDG_SESSION_TYPE:-}" = "wayland" ] && fail_with "$RIG_E_DISPLAY" "XDG_SESSION_TYPE=wayland; run from an X session or unset it before driving the rig"
  return 0
}

validate_display() {
  local d="${1:-}"
  [ -n "$d" ] || die "no display given (expected e.g. :99)"
  case "$d" in
    :98) fail_with "$RIG_E_DISPLAY" ":98 is refused; pick another display for this session" ;;
  esac
  if [ -n "$CALLER_DISPLAY" ] && [ "$d" = "$CALLER_DISPLAY" ]; then
    fail_with "$RIG_E_DISPLAY" "display $d is your real DISPLAY; the client must never open there"
  fi
  return 0
}

# xdpyinfo is not installed on every rig host; xprop asks the same display
# for its root window and fails for a dead or half-started server (#1178).
display_up() {
  if command -v xdpyinfo >/dev/null 2>&1; then
    xdpyinfo -display "$1" >/dev/null 2>&1
  else
    xprop -display "$1" -root >/dev/null 2>&1
  fi
}

# --- run ------------------------------------------------------------------
preflight_release() {
  local out_dir="$1"
  rig_release_sink "$out_dir" "$out_dir/cleanup-failures.log" 2>/dev/null || true
  rig_release_claims "$out_dir" 2>/dev/null || true
}

preflight_run_checks() {
  local display="$1" out_dir="$2" owner owner_out code sink repo_root
  repo_root="$(cd "$(dirname "$0")/.." && pwd)"
  RIG_INSTALL_ROOT="${RIG_INSTALL_ROOT:-$repo_root/install-root/O2Jam}"
  export RIG_INSTALL_ROOT
  # An allocating run already owns this claim. Any other live owner is a
  # collision: report it and stop, never touch the other run's X server.
  owner="$(rig_claimed_by display "$display" 2>/dev/null || true)"
  if [ -n "$owner" ]; then
    owner_out="$(rig_owner_field out "$owner")"
    if [ "$owner_out" != "$out_dir" ]; then
      rig_fail "$RIG_E_DISPLAY" "display-claim" "display $display already claimed by $owner"
      return "$RIG_E_DISPLAY"
    fi
    rig_note "display $display already claimed by this run"
  else
    rig_claim "display" "$display" "$out_dir" "$RIG_E_DISPLAY" "rig-run" || return "$?"
    if display_up "$display"; then
      rig_note "display $display already up with no live owner; adopting"
    fi
  fi
  rig_check_install_root || { code=$?; preflight_release "$out_dir"; return "$code"; }
  rig_check_memoryer || { code=$?; preflight_release "$out_dir"; return "$code"; }
  # #345: pin the server process behind the port before any leg runs, so a
  # silent restart between legs is visible in the packs' manifest params.
  rig_record_server_identity "$out_dir" || { code=$?; preflight_release "$out_dir"; return "$code"; }
  rig_check_relay_ports_free || { code=$?; preflight_release "$out_dir"; return "$code"; }
  if rig_audio_capturing && [ -z "${RIG_SINK_NAME:-}" ] && [ -z "$CALLER_SINK" ]; then
    # A capture run owns its sink: a shared sink would mix other runs (and
    # other agents) into this run's artifact, and stop could not tear it down.
    # The name keeps the preflight's null-sink policy word ("null"), so the
    # audio guard still proves this sink can never be the owner's speakers.
    # An explicit sink is kept so preflight can reject a default-sink target.
    RIG_SINK_NAME="rig_null_$$"
    export RIG_SINK_NAME
  fi
  sink="${RIG_SINK_NAME:-$PULSE_SINK}"
  export PULSE_SINK="$sink"
  # Two levers reach the sink, one per client family: PipeWire's pulse server
  # honors PULSE_SINK, and ALSA clients (cpal's Linux host, hence the native
  # client) reach PipeWire through the ALSA plugin, which honors PIPEWIRE_NODE
  # (docs/rig-runbook.md, audio capture).
  export PIPEWIRE_NODE="$sink"
  rig_check_audio_sink null "$sink" || { code=$?; preflight_release "$out_dir"; return "$code"; }
  rig_check_prefix "$out_dir" || { code=$?; preflight_release "$out_dir"; return "$code"; }
  rig_claim_listen_ports "$out_dir" || { code=$?; preflight_release "$out_dir"; return "$code"; }
  return 0
}

# `--no-sound` declares a containment-only run (the client plays nothing);
# any other argv shape declares game audio, which the lane must then carry.
audio_expectation() {
  local argument
  for argument in "$@"; do
    if [ "$argument" = "--no-sound" ]; then
      echo "silence"
      return 0
    fi
  done
  echo "sound"
}

client_basename() { printf '%s' "${1##*/}"; }

# A client stream on the system default sink is a containment breach: stop
# the run loudly instead of letting the owner path receive agent audio.
# An unbound Wine format test stream is only a probe; keep polling for the
# bound playback stream. Both `unseen` and `probe-only` stay provisional.
assert_audio_route() {
  local out_dir="$1" client="$2" attempt code route probes probe_seen=0
  local tries="${RIG_AUDIO_ROUTE_TRIES:-100}"
  for attempt in $(seq 1 "$tries"); do
    code=0
    rig_audio_assert_route "$out_dir" "$client" || code=$?
    [ "$code" -eq "$RIG_E_AUDIO" ] && return "$code"
    probes="$(rig_audio_field "$out_dir" probe_streams || echo 0)"
    if [ "${probes:-0}" -gt "$probe_seen" ]; then probe_seen="$probes"; fi
    route="$(rig_audio_field "$out_dir" route || echo unseen)"
    case "$route" in
      unseen | probe-only) sleep 0.1 ;;
      *) rig_audio_set_field "$out_dir" probe_streams_seen "$probe_seen"; return 0 ;;
    esac
  done
  rig_audio_set_field "$out_dir" probe_streams_seen "$probe_seen"
  rig_note "client '$client' opened no bound audio stream in the route check (declared: $(rig_audio_field "$out_dir" expect || echo unknown); probe streams $probe_seen); the level probe still judges the artifact"
  return 0
}

write_env_sh() {
  local display="$1" out_dir="$2"
  {
    echo "export DISPLAY='$display'"
    echo "export WINIT_UNIX_BACKEND=x11"
    # Drivers source this file; re-state the fence so an owner session that
    # surrounded the boot cannot leak back into a later child (#282).
    echo "unset WAYLAND_DISPLAY"
    echo "unset XDG_SESSION_TYPE"
    echo "unset QT_QPA_PLATFORM"
    echo "unset RIG_OWNER_PATH"
    echo "export PULSE_SINK='${PULSE_SINK:-wine_null}'"
    echo "export PIPEWIRE_NODE='${PIPEWIRE_NODE:-${PULSE_SINK:-wine_null}}'"
    # Drivers and later Wine helpers must see the same component suppression
    # the launcher inherited (#1176).
    echo "export WINEDLLOVERRIDES='${WINEDLLOVERRIDES:-mscoree,mshtml=}'"
    echo "export RIG_AUDIO_ARTIFACT='$(rig_audio_artifact "$out_dir")'"
    echo "export RIG_AUDIO_MANIFEST='$(rig_audio_sidecar "$out_dir")'"
  } > "$out_dir/env.sh"
}

cmd_run() {
  local display="$1" out_dir="$2"; shift 2
  [ "${1:-}" = "--" ] && shift
  [ "$#" -ge 1 ] || die "run: no binary given after --"
  refuse_leaked_wayland
  validate_display "$display"
  sanitize_env
  # #719/#745: one class query decides the inherited-prefix policy. A Wine
  # boot owns its prefix; a native peer must not inherit the Wine master's
  # claim (exit 15). Caller chain: rig-run.sh cmd_run -> rig_run_class ->
  # rig-client-display.sh rig_clear_inherited_wine_prefix -> rig_check_prefix.
  local run_class
  run_class="$(rig_run_class "$1")"
  rig_clear_inherited_wine_prefix "$1" "$run_class"
  mkdir -p "$out_dir"
  [ -f "$out_dir/claims" ] || : > "$out_dir/claims"
  export RIG_CLAIMS_FILE="$out_dir/claims"
  preflight_run_checks "$display" "$out_dir" || exit "$?"

  : > "$out_dir/pids"
  local started_xvfb=0
  if ! display_up "$display"; then
    command -v Xvfb >/dev/null || die "Xvfb not found and $display is not up"
    Xvfb "$display" -screen 0 1024x768x24 >"$out_dir/xvfb.log" 2>&1 &
    echo "xvfb $! Xvfb" >> "$out_dir/pids"
    started_xvfb=1
    for _ in $(seq 1 50); do display_up "$display" && break; sleep 0.1; done
    display_up "$display" || die "Xvfb on $display did not come up (see $out_dir/xvfb.log)"
  fi

  # The lane opens before the client, so the first cue is in the artifact.
  local expect client
  expect="$(audio_expectation "$@")"
  client="$(client_basename "$1")"
  if ! rig_audio_capture_start "$out_dir" "${PULSE_SINK:-wine_null}" "$expect" "$client"; then
    preflight_release "$out_dir"
    exit "$RIG_E_AUDIO"
  fi
  rig_audio_set_field "$out_dir" client_display "$display"
  rig_audio_set_field "$out_dir" client_prefix "${WINEPREFIX:-}"
  rig_audio_record_route_baseline "$out_dir"
  if ! rig_audio_check_preboot_streams "$out_dir"; then
    preflight_release "$out_dir"
    exit "$RIG_E_AUDIO"
  fi

  # Acquire immediately before the boot: Xvfb, the audio tap, and the
  # preflight helpers are infrastructure, not the one live client lane.
  rig_live_lock_acquire "rig-run:$(client_basename "$1") display=$display out=$out_dir" \
    || fail_with "$RIG_LIVE_LOCK_DENIED" "live lane lock timed out; no client booted"
  rig_live_lock_install_release_trap
  local client_pid
  if command -v setsid >/dev/null 2>&1; then
    DISPLAY="$display" setsid "$@" >"$out_dir/client.log" 2>&1 &
  else
    DISPLAY="$display" "$@" >"$out_dir/client.log" 2>&1 &
  fi
  client_pid=$!
  echo "client $client_pid $*" >> "$out_dir/pids"
  rig_audio_set_field "$out_dir" client_pid "$client_pid"

  write_env_sh "$display" "$out_dir"

  echo "rig-run: started $1 on $display (pid $(tail -1 "$out_dir/pids" | cut -d' ' -f2))"
  if [ "$started_xvfb" = 1 ]; then
    echo "rig-run: started Xvfb for $display ($(head -1 "$out_dir/pids" | cut -d' ' -f2))"
  fi
  echo "rig-run: audio lane $(rig_audio_sidecar "$out_dir") (artifact $(rig_audio_artifact "$out_dir"))"

  if ! assert_audio_route "$out_dir" "$client"; then
    echo "rig-run: CONTAINMENT BREACH — stopping the run (see $(rig_audio_sidecar "$out_dir"))" >&2
    cmd_stop "$out_dir" || true
    exit "$RIG_E_AUDIO"
  fi
  echo "rig-run: driver env written to $out_dir/env.sh; stop with: scripts/rig-run.sh stop $out_dir"
  return 0
}


# Allocation and the claim happen in one rig-run process, so the registry
# entry has a live owner from boot until `stop`. The caller's own display and
# :98 stay reserved through rig_allocate_display.
cmd_run_auto() {
  local out_dir="$1" display
  shift
  [ "${1:-}" = "--" ] && shift
  [ "$#" -ge 1 ] || die "run-auto: no binary given after --"
  refuse_leaked_wayland
  sanitize_env
  mkdir -p "$out_dir"
  : > "$out_dir/claims"
  export RIG_CLAIMS_FILE="$out_dir/claims"
  display="$(rig_allocate_display "$out_dir" "rig-run")" ||
    fail_with "$RIG_E_DISPLAY" "no free display in ${RIG_DISPLAY_FIRST:-150}..${RIG_DISPLAY_LAST:-199} (each is up or claimed by a live run)"
  cmd_run "$display" "$out_dir" "$@"
}

cmd_registry() { rig_display_registry; }

cmd_run_wayland() {
  local socket="$1" out_dir="$2"; shift 2
  [ "${1:-}" = "--" ] && shift
  [ "$#" -ge 1 ] || die "wayland: no binary given after --"
  [ -n "$socket" ] || die "wayland: no socket given"
  rig_live_lock_acquire "rig-run-wayland:$(client_basename "$1") socket=$socket out=$out_dir" \
    || fail_with "$RIG_LIVE_LOCK_DENIED" "live lane lock timed out; no client booted"
  rig_live_lock_install_release_trap
  mkdir -p "$out_dir"
  : > "$out_dir/claims"
  export RIG_CLAIMS_FILE="$out_dir/claims"
  : > "$out_dir/pids"

  # Wayland mode: SET WAYLAND_DISPLAY, unset DISPLAY/WINIT_UNIX_BACKEND.
  export WAYLAND_DISPLAY="$socket"
  unset DISPLAY WINIT_UNIX_BACKEND
  : "${PULSE_SINK:=wine_null}"
  export PULSE_SINK

  if command -v setsid >/dev/null 2>&1; then
    WAYLAND_DISPLAY="$socket" setsid "$@" >"$out_dir/client.log" 2>&1 &
  else
    WAYLAND_DISPLAY="$socket" "$@" >"$out_dir/client.log" 2>&1 &
  fi
  echo "client $! $*" >> "$out_dir/pids"

  export PIPEWIRE_NODE="$PULSE_SINK"
  {
    echo "export WAYLAND_DISPLAY='$socket'"
    echo "unset DISPLAY WINIT_UNIX_BACKEND"
    echo "export PULSE_SINK='${PULSE_SINK:-wine_null}'"
    echo "export PIPEWIRE_NODE='${PIPEWIRE_NODE}'"
  } > "$out_dir/env.sh"

  echo "rig-run: started $1 on wayland socket $socket (pid $(tail -1 "$out_dir/pids" | cut -d' ' -f2))"
  echo "rig-run: driver env written to $out_dir/env.sh; stop with: scripts/rig-run.sh stop $out_dir"
  return 0
}

# --- stop / status ---------------------------------------------------------
# Each pidfile line: "<tag> <pid> <cmdline-fragment>". Before signalling we
# verify /proc/<pid>/cmdline still contains the fragment, so PID reuse can
# never make us kill a stranger. This is the fix for the pkill self-match.
process_gone() {
  local pid="$1" state
  kill -0 "$pid" 2>/dev/null || return 0
  state="$(awk '{print $3}' "/proc/$pid/stat" 2>/dev/null || true)"
  [ "$state" = "Z" ] || [ -z "$state" ]
}

# Helpers for process-group reaping (issue #219): the launcher pid may have
# exited while the game lives on in the same process group.
pgrp_alive() {
  local pgid="$1" p
  for p in /proc/[0-9]*; do
    [ -r "$p/stat" ] || continue
    [ "$p" = "/proc/$$" ] && continue
    awk -v g="$pgid" '{ if ($5 == g) exit 0; else exit 1 }' "$p/stat" 2>/dev/null && return 0
  done
  return 1
}

frag_pids() {
  # print pids whose cmdline contains $1 (excluding this shell + parent)
  local frag="$1" p pid
  [ -n "$frag" ] || return 0
  for p in /proc/[0-9]*; do
    pid="${p##*/}"
    [ "$pid" = "$$" ] && continue
    [ "$pid" = "$PPID" ] && continue
    [ -r "$p/cmdline" ] || continue
    if tr '\0' ' ' < "$p/cmdline" 2>/dev/null | grep -qF "$frag"; then
      echo "$pid"
    fi
  done
}

frag_alive() {
  local frag="$1"
  [ -n "$frag" ] || return 1
  [ -n "$(frag_pids "$frag")" ]
}

kill_process_group() {
  local pgid="$1" frag="$2" failures="$3" i pids
  # Signal whole process group first.
  kill -- "-$pgid" 2>/dev/null || true
  kill "$pgid" 2>/dev/null || true
  pids="$(frag_pids "$frag")"
  [ -n "$pids" ] && kill $pids 2>/dev/null || true
  for i in $(seq 1 50); do
    pgrp_alive "$pgid" || { frag_alive "$frag" || break; }
    # if pgrp gone but frag survivors remain, break out to escalate
    if ! pgrp_alive "$pgid" && ! frag_alive "$frag"; then break; fi
    sleep 0.1
  done
  if pgrp_alive "$pgid" || frag_alive "$frag"; then
    kill -9 -- "-$pgid" 2>/dev/null || true
    pids="$(frag_pids "$frag")"
    [ -n "$pids" ] && kill -9 $pids 2>/dev/null || true
    sleep 0.3
  fi
  if pgrp_alive "$pgid" || frag_alive "$frag"; then
    echo "process client (pgid $pgid) survived SIGKILL" >> "$failures"
    echo "rig-run: FAILED to stop client (pgid $pgid) — recorded, evidence kept"
    return 1
  fi
  echo "rig-run: stopped client (pgid $pgid)"
  return 0
}

kill_recorded() {
  local out_dir="$1" failures="$2" failed=0
  [ -f "$out_dir/pids" ] || die "no pidfile at $out_dir/pids"
  while read -r tag pid frag; do
    [ -n "${pid:-}" ] || continue
    if [ "$tag" = "client" ]; then
      if ! kill_process_group "$pid" "$frag" "$failures"; then failed=1; fi
      continue
    fi
    if [ -r "/proc/$pid/cmdline" ] && tr '\0' ' ' < "/proc/$pid/cmdline" | grep -qF "$frag"; then
      kill "$pid" 2>/dev/null || true
      for _ in $(seq 1 20); do process_gone "$pid" && break; sleep 0.1; done
      kill -9 "$pid" 2>/dev/null || true
      sleep 0.2
      if process_gone "$pid"; then
        echo "rig-run: stopped $tag (pid $pid)"
      else
        echo "process $tag (pid $pid) survived SIGKILL" >> "$failures"
        echo "rig-run: FAILED to stop $tag (pid $pid) — recorded, evidence kept"
        failed=1
      fi
    else
      echo "rig-run: skipped $tag (pid $pid no longer matches '$frag' — not signalling)"
    fi
  done < "$out_dir/pids"
  return "$failed"
}

cmd_stop() {
  local out_dir="$1" code=0
  local failures="$out_dir/.cleanup-failures.tmp"
  : > "$failures"
  if ! kill_recorded "$out_dir" "$failures"; then code="$RIG_E_CLEANUP"; fi
  # The lane closes after the client, so the artifact holds the last audio.
  rig_audio_capture_stop "$out_dir" || code="$RIG_E_AUDIO"
  rig_release_sink "$out_dir" "$failures"
  if [ -s "$failures" ]; then code="$RIG_E_CLEANUP"; fi
  if [ "$code" -ne 0 ]; then
    mv -f "$failures" "$out_dir/cleanup-failures.log"
    echo "rig-run: cleanup FAILED (exit $code); pidfile, logs, and claims kept in $out_dir" >&2
    return "$code"
  fi
  rm -f "$failures" "$out_dir/pids"
  rig_release_claims "$out_dir" || true
  return 0
}

cmd_status() {
  local out_dir="$1"
  [ -f "$out_dir/pids" ] || { echo "rig-run: no pidfile at $out_dir/pids"; return 1; }
  while read -r tag pid frag; do
    if [ -r "/proc/$pid/cmdline" ] && tr '\0' ' ' < "/proc/$pid/cmdline" | grep -qF "$frag"; then
      echo "$tag pid $pid: alive"
    else
      echo "$tag pid $pid: gone"
    fi
  done < "$out_dir/pids"
}

# --- selftest ---------------------------------------------------------------
cmd_selftest() {
  local tmp; tmp="$(mktemp -d)"
  local class_lib="$(dirname "$RIG_LIB")/rig-run-class.sh"
  local wine_class native_class
  wine_class="$(env -u RIG_RUN -u WAYLAND_DISPLAY -u RIG_WINEPREFIX \
    RIG_CLIENT_KIND=wine WINEPREFIX=/tmp/wine-leg DISPLAY=:181 \
    bash "$class_lib" classify scripts/rig-wine.sh)"
  [ "$wine_class" = "$RIG_RUN_CLASS_WINE" ] ||
    die "selftest: run-class-prefix-policy FAILED: wine boot is $wine_class"
  native_class="$(env -u RIG_RUN -u WAYLAND_DISPLAY -u WINEPREFIX \
    RIG_CLIENT_KIND=native RIG_WINEPREFIX=/tmp/wine-leg DISPLAY=:182 \
    bash "$class_lib" classify /usr/bin/recomp2jam)"
  [ "$native_class" = "$RIG_RUN_CLASS_X11" ] ||
    die "selftest: run-class-prefix-policy FAILED: native peer is $native_class"
  echo "selftest: leg run-class-prefix-policy PASS"
  # clean-env invocations: this helper refuses a leaked Wayland session, so
  # each sub-call below must present the sanitized env it wants to test.
  local clean=(env -u WAYLAND_DISPLAY -u DISPLAY XDG_SESSION_TYPE=)
  # refuse: :98
  if "${clean[@]}" bash "$0" run :98 "$tmp/o" -- true 2>"$tmp/e"; then
    die "selftest: :98 was not refused"
  fi
  grep -q ":98" "$tmp/e" || die "selftest: :98 refusal message missing"
  # refuse: caller's own display
  if "${clean[@]}" DISPLAY=:77 bash "$0" run :77 "$tmp/o" -- true 2>"$tmp/e"; then
    die "selftest: caller DISPLAY was not refused"
  fi
  # refuse: leaked wayland
  if WAYLAND_DISPLAY=wayland-0 DISPLAY= bash "$0" run :96 "$tmp/o" -- true 2>"$tmp/e"; then
    die "selftest: leaked WAYLAND_DISPLAY was not refused"
  fi
  # run + stop round-trip on a scratch display with a stand-in binary. The
  # whole leg runs on the stub display and sound server, so a selftest never
  # touches the real seat, the real audio state, or the owner's speakers.
  write_stubs "$tmp/stubbin" "$tmp/stubstate"
  mkdir -p "$tmp/fake-root"
  # Short poll only inside the hermetic selftest: each poll spawns stub
  # pactl processes, and no real client needs the production 10 s window.
  local hermes=(env -u WAYLAND_DISPLAY -u DISPLAY XDG_SESSION_TYPE=
    "PATH=$tmp/stubbin:/usr/bin:/bin" "STUBSTATE=$tmp/stubstate"
    "RIG_STATE_DIR=$tmp/rig-state" "RIG_INSTALL_ROOT=$tmp/fake-root"
    "RIG_RELAY_PORTS=59891 59892" "RIG_EXPECT_MEMORYER=0"
    "RIG_AUDIO_ROUTE_TRIES=5")
  "${hermes[@]}" bash "$0" run :96 "$tmp/rig" -- sleep 30 >/dev/null
  [ -f "$tmp/rig/pids" ] || die "selftest: pidfile not written"
  grep -q "client" "$tmp/rig/pids" || die "selftest: client pid not recorded"
  local st; st="$(cmd_status "$tmp/rig")"
  grep -q "alive" <<<"$st" || die "selftest: client not alive"
  "${hermes[@]}" bash "$0" stop "$tmp/rig" >/dev/null
  if cmd_status "$tmp/rig" 2>/dev/null; then
    die "selftest: pidfile still present after stop"
  fi
  # the pkill-fault re-run: stopping twice must be clean and kill nothing else
  bash "$0" stop "$tmp/rig-missing" 2>/dev/null && die "selftest: stop on missing pidfile should fail" || true
  preflight_legs "$tmp"
  # #282: the separation guard drives this same entry point with an armed
  # owner seat. It builds its own stub world and isolated claim root.
  "$(cd "$(dirname "$0")" && pwd)/rig-separation-guard.sh" ||
    die "selftest: separation guard failed"
  rm -rf "$tmp"
  echo "rig-run: selftest OK"
}

# --- #206 preflight legs -----------------------------------------------------
# Hermetic stubs under $1 (no real Xvfb/audio/server): each leg drives `run`
# with one bad fixture and asserts a distinct rejection exit code. These legs
# fail until run() calls the shared preflight (failing-first, TDD red).
attempt() {
  local errfile="$1"; shift
  ATTEMPT_EXIT=0
  "$@" 2>"$errfile" || ATTEMPT_EXIT=$?
  return 0
}

# stop_quiet stops with the hermetic stub env from preflight_legs (dynamic
# scope: senv is local to preflight_legs, the only caller; the pactl stub
# owns the sinks, so the real audio state is never touched).
stop_quiet() { "${senv[@]}" bash "$0" stop "$1" >/dev/null 2>&1 || true; }

assert_reject() {
  local leg="$1" want="$2" frag="$3" errfile="$4"
  if [ "$ATTEMPT_EXIT" -ne "$want" ]; then
    echo "selftest: leg $leg FAIL: exit $ATTEMPT_EXIT, want $want" >&2
    cat "$errfile" >&2
    return 1
  fi
  if ! grep -qF "$frag" "$errfile"; then
    echo "selftest: leg $leg FAIL: message missing '$frag'" >&2
    cat "$errfile" >&2
    return 1
  fi
  echo "selftest: leg $leg PASS (rejected exit $ATTEMPT_EXIT)"
  return 0
}

# Display stubs live in lib/rig-stub-display.sh (shared with the AFK runner's
# selftest); the sound-server stubs (pactl + parec) are the audio lane's, so
# every rig selftest models PipeWire from one home (rig-audio.sh).
write_stubs() {
  local stubbin="$1" stubstate="$2"
  rig_display_stub_tools "$stubbin" "$stubstate"
  rig_audio_stub_tools "$stubbin" "$stubstate"
}

preflight_legs() {
  local tmp="$1" stubbin="$tmp/stubbin" stubstate="$tmp/stubstate"
  write_stubs "$stubbin" "$stubstate"
  mkdir -p "$tmp/fake-root"
  local senv=(env -u WAYLAND_DISPLAY -u DISPLAY XDG_SESSION_TYPE=
    "PATH=$stubbin:/usr/bin:/bin" "STUBSTATE=$stubstate"
    "RIG_STATE_DIR=$tmp/rig-state" "RIG_INSTALL_ROOT=$tmp/fake-root"
    "RIG_RELAY_PORTS=59891 59892" "RIG_EXPECT_MEMORYER=0"
    "RIG_AUDIO_ROUTE_TRIES=5"
    "RIG_AUDIO_TEST_STREAM_PIDS=4242" "RIG_AUDIO_SKIP_STREAM_BASELINE=1")

  # Occupied relay port must reject with 11 (fixture: python listener).
  python3 - "$stubstate/relay-ready" 59891 <<'PYEOF' &
import socket, sys, time
ready, port = sys.argv[1], int(sys.argv[2])
sock = socket.socket()
sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
sock.bind(("127.0.0.1", port))
sock.listen(1)
open(ready, "w").write("ok")
time.sleep(30)
PYEOF
  local relay_pid=$!
  for _ in $(seq 1 50); do [ -f "$stubstate/relay-ready" ] && break; sleep 0.1; done
  [ -f "$stubstate/relay-ready" ] || die "selftest: relay stub did not start"
  attempt "$tmp/err-relay" "${senv[@]}" bash "$0" run :188 "$tmp/o-relay" -- sleep 30
  kill "$relay_pid" 2>/dev/null || true; wait "$relay_pid" 2>/dev/null || true
  stop_quiet "$tmp/o-relay"
  assert_reject "relay-occupied" 11 "relay port" "$tmp/err-relay"

  # Dead Memoryer must reject with 13 (nothing listens on 59998).
  attempt "$tmp/err-server" "${senv[@]}" RIG_EXPECT_MEMORYER=1 RIG_MEMORYER_PORT=59998 \
    bash "$0" run :187 "$tmp/o-server" -- sleep 30
  stop_quiet "$tmp/o-server"
  assert_reject "dead-server" 13 "Memoryer" "$tmp/err-server"

  # Missing null sink with creation off must reject with 12.
  attempt "$tmp/err-sink" "${senv[@]}" STUB_SINK_MISSING=1 RIG_CREATE_SINK=0 \
    bash "$0" run :186 "$tmp/o-sink" -- sleep 30
  stop_quiet "$tmp/o-sink"
  assert_reject "missing-sink" 12 "sink" "$tmp/err-sink"

  # Unreadable install-root must reject with 14.
  attempt "$tmp/err-data" "${senv[@]}" RIG_INSTALL_ROOT="$tmp/does-not-exist" \
    bash "$0" run :185 "$tmp/o-data" -- sleep 30
  stop_quiet "$tmp/o-data"
  assert_reject "bad-data" 14 "install-root" "$tmp/err-data"

  # Second run on a claimed display must reject with 10.
  attempt "$tmp/err-dsp-a" "${senv[@]}" bash "$0" run :192 "$tmp/o-dsp-a" -- sleep 30
  [ "$ATTEMPT_EXIT" -eq 0 ] || die "selftest: leg display-claim setup run failed"
  attempt "$tmp/err-dsp-b" "${senv[@]}" bash "$0" run :192 "$tmp/o-dsp-b" -- sleep 30
  stop_quiet "$tmp/o-dsp-a"
  stop_quiet "$tmp/o-dsp-b"
  assert_reject "display-claim" 10 "already claimed" "$tmp/err-dsp-b"

  # #489: one live client lane, even across different displays. The
  # second launch is refused before its client boots while the first
  # client is alive; the short timeout keeps the selftest bounded.
  attempt "$tmp/err-lock-a" "${senv[@]}" bash "$0" run :190 "$tmp/o-lock-a" -- sleep 30
  [ "$ATTEMPT_EXIT" -eq 0 ] || die "selftest: leg live-lane-lock setup run failed"
  attempt "$tmp/err-lock-b" "${senv[@]}" RIG_LIVE_LOCK_TIMEOUT=1 \
    bash "$0" run :191 "$tmp/o-lock-b" -- sleep 30
  stop_quiet "$tmp/o-lock-a"
  stop_quiet "$tmp/o-lock-b"
  assert_reject "live-lane-lock" 17 "live lane lock timed out" "$tmp/err-lock-b"
  grep -q "retrying" "$tmp/err-lock-b" ||
    die "selftest: leg live-lane-lock FAILED: no contention message"

  # Second run on a claimed Wine prefix must reject with 15.
  attempt "$tmp/err-pfx-a" "${senv[@]}" RIG_WINEPREFIX="$tmp/p1" \
    bash "$0" run :193 "$tmp/o-pfx-a" -- sleep 30
  [ "$ATTEMPT_EXIT" -eq 0 ] || die "selftest: leg prefix-claim setup run failed"
  attempt "$tmp/err-pfx-b" "${senv[@]}" RIG_WINEPREFIX="$tmp/p1" \
    bash "$0" run :194 "$tmp/o-pfx-b" -- sleep 30
  stop_quiet "$tmp/o-pfx-a"
  stop_quiet "$tmp/o-pfx-b"
  assert_reject "prefix-claim" 15 "already claimed" "$tmp/err-pfx-b"

  # #719/#745: the Wine master's prefix is claimed first; a native peer
  # inheriting it must still boot. Caller chain: rig-run.sh run -> cmd_run ->
  # rig_run_class -> rig_clear_inherited_wine_prefix -> preflight_run_checks ->
  # rig_check_prefix.
  attempt "$tmp/err-pfx-native-a" "${senv[@]}" RIG_WINEPREFIX="$tmp/p-native" \
    bash "$0" run :181 "$tmp/o-pfx-native-a" -- sleep 30
  [ "$ATTEMPT_EXIT" -eq 0 ] ||
    { cat "$tmp/err-pfx-native-a" >&2; die "selftest: leg native-prefix-inheritance setup run failed"; }
  attempt "$tmp/err-pfx-native-b" "${senv[@]}" RIG_WINEPREFIX="$tmp/p-native" \
    RIG_CLIENT_KIND=native bash "$0" run :182 "$tmp/o-pfx-native-b" -- sleep 30
  local native_code=$ATTEMPT_EXIT
  stop_quiet "$tmp/o-pfx-native-a"
  stop_quiet "$tmp/o-pfx-native-b"
  [ "$native_code" -eq 0 ] ||
    { cat "$tmp/err-pfx-native-b" >&2; die "selftest: leg native-prefix-inheritance FAILED: inherited prefix refused the native boot"; }
  [ -z "$(lane_field "$tmp/o-pfx-native-b" client_prefix)" ] ||
    die "selftest: leg native-prefix-inheritance FAILED: native client recorded a Wine prefix"
  echo "selftest: leg native-prefix-inheritance PASS (native boot ignored inherited prefix)"

  # Second run claiming the same listen port must reject with 11.
  attempt "$tmp/err-port-a" "${senv[@]}" RIG_LISTEN_PORTS=59401 \
    bash "$0" run :195 "$tmp/o-port-a" -- sleep 30
  [ "$ATTEMPT_EXIT" -eq 0 ] || die "selftest: leg port-claim setup run failed"
  attempt "$tmp/err-port-b" "${senv[@]}" RIG_LISTEN_PORTS=59401 \
    bash "$0" run :196 "$tmp/o-port-b" -- sleep 30
  stop_quiet "$tmp/o-port-a"
  stop_quiet "$tmp/o-port-b"
  assert_reject "port-claim" 11 "already claimed" "$tmp/err-port-b"

  # Owned per-run sink lifecycle: created on run, unloaded on stop.
  attempt "$tmp/err-lc" "${senv[@]}" STUB_SINK_MISSING=1 RIG_SINK_NAME=rig_null_197 \
    bash "$0" run :197 "$tmp/o-lc" -- sleep 30
  local lc_exit=$ATTEMPT_EXIT
  stop_quiet "$tmp/o-lc"
  [ "$lc_exit" -eq 0 ] || { cat "$tmp/err-lc" >&2; die "selftest: leg sink-create-unload setup run failed"; }
  grep -q "sinkmod" "$tmp/o-lc/claims" || die "selftest: leg sink-create-unload FAILED: no sinkmod claim"
  [ -f "$stubstate/unloaded-99" ] || die "selftest: leg sink-create-unload FAILED: owned sink not unloaded"
  echo "selftest: leg sink-create-unload PASS"

  # Cleanup failure must exit 16 and keep the evidence (pidfile + log).
  attempt "$tmp/err-cl-a" "${senv[@]}" STUB_SINK_MISSING=1 RIG_SINK_NAME=rig_null_198 \
    bash "$0" run :198 "$tmp/o-clean" -- sleep 30
  [ "$ATTEMPT_EXIT" -eq 0 ] || { cat "$tmp/err-cl-a" >&2; die "selftest: leg cleanup-failure setup run failed"; }
  attempt "$tmp/err-clean" "${senv[@]}" STUB_SINK_MISSING=1 STUB_UNLOAD_FAIL=1 \
    bash "$0" stop "$tmp/o-clean"
  local kept=0 logged=0
  [ -f "$tmp/o-clean/pids" ] && kept=1
  [ -f "$tmp/o-clean/cleanup-failures.log" ] && logged=1
  grep -q "unload" "$tmp/o-clean/cleanup-failures.log" 2>/dev/null || logged=0
  stop_quiet "$tmp/o-clean"
  [ "$kept" = 1 ] || die "selftest: leg cleanup-failure FAILED: pidfile deleted despite failure"
  [ "$logged" = 1 ] || die "selftest: leg cleanup-failure FAILED: no cleanup-failures.log"
  assert_reject "cleanup-failure" 16 "cleanup" "$tmp/err-clean"

  audio_lane_legs "$tmp" "${senv[@]}"
}

# --- #279 audio lane legs ----------------------------------------------------
# Hermetic: the stub parec writes a wav and the stub pactl models the graph,
# so these legs prove the lane is wired into `run`/`stop` without a sound
# server, a game, or the owner's speakers.

attempt_then() {
  local leg="$1" errfile="$2"; shift 2
  attempt "$errfile" "$@"
  if [ "$ATTEMPT_EXIT" -ne 0 ]; then
    cat "$errfile" >&2
    die "selftest: leg $leg setup failed (exit $ATTEMPT_EXIT)"
  fi
  return 0
}

lane_field() { rig_audio_field "$1" "$2" 2>/dev/null || true; }

assert_lane_field() {
  local leg="$1" out_dir="$2" key="$3" want="$4" got
  got="$(lane_field "$out_dir" "$key")"
  if [ "$got" != "$want" ]; then
    die "selftest: leg $leg FAILED: $key is '$got', want '$want'"
  fi
}

audio_lane_legs() {
  local tmp="$1"; shift
  local senv=("$@")

  # 1. A run that declares sound captures a measured artifact, and the
  #    verifier accepts it (live chain: rig-run.sh run -> cmd_run ->
  #    preflight_run_checks -> rig_audio_capture_start -> parec monitor tap).
  attempt_then "audio-lane" "$tmp/err-audio" "${senv[@]}" \
    bash "$0" run :199 "$tmp/o-audio" -- sleep 30
  assert_lane_field "audio-lane" "$tmp/o-audio" expect "sound"
  assert_lane_field "audio-lane" "$tmp/o-audio" state "capturing"
  assert_lane_field "audio-lane" "$tmp/o-audio" source_verified "yes"
  grep -q "PIPEWIRE_NODE=" "$tmp/o-audio/env.sh" ||
    die "selftest: leg audio-lane FAILED: env.sh carries no PIPEWIRE_NODE"
  grep -q "export WINEDLLOVERRIDES='mscoree,mshtml='" "$tmp/o-audio/env.sh" ||
    die "selftest: leg audio-lane FAILED: env.sh carries no wine component override"
  attempt_then "audio-lane" "$tmp/err-audio-stop" "${senv[@]}" bash "$0" stop "$tmp/o-audio"
  assert_lane_field "audio-lane" "$tmp/o-audio" state "captured"
  rig_audio_verify "$tmp/o-audio" >/dev/null ||
    die "selftest: leg audio-lane FAILED: verifier rejected the captured artifact"
  echo "selftest: leg audio-lane PASS (monitor tap, sidecar, verifier)"

  # 2. A silent artifact of a sound run must fail the verifier: a recording
  #    process that ran proves nothing (reference-capture rule).
  attempt_then "audio-silent-declared-sound" "$tmp/err-quiet" "${senv[@]}" \
    STUB_AUDIO_SILENT=1 bash "$0" run :200 "$tmp/o-quiet" -- sleep 30
  attempt_then "audio-silent-declared-sound" "$tmp/err-quiet-stop" "${senv[@]}" \
    bash "$0" stop "$tmp/o-quiet"
  if rig_audio_verify "$tmp/o-quiet" >/dev/null 2>&1; then
    die "selftest: leg audio-silent-declared-sound FAILED: verifier accepted a silent artifact of a sound run"
  fi
  echo "selftest: leg audio-silent-declared-sound PASS (silent artifact rejected)"

  # 3. `--no-sound` declares a containment-only run: silent artifact, pass.
  attempt_then "audio-declared-silence" "$tmp/err-ns" "${senv[@]}" \
    STUB_AUDIO_SILENT=1 bash "$0" run :201 "$tmp/o-ns" -- sleep 30 --no-sound
  assert_lane_field "audio-declared-silence" "$tmp/o-ns" expect "silence"
  attempt_then "audio-declared-silence" "$tmp/err-ns-stop" "${senv[@]}" \
    bash "$0" stop "$tmp/o-ns"
  rig_audio_verify "$tmp/o-ns" >/dev/null ||
    die "selftest: leg audio-declared-silence FAILED: verifier rejected a --no-sound run"
  echo "selftest: leg audio-declared-silence PASS (--no-sound run accepted)"

  # 4. A client stream on the run sink is contained.
  attempt_then "audio-route-run-sink" "$tmp/err-route-ok" "${senv[@]}" \
    RIG_SINK_NAME=rig_null_route_ok STUB_SINKINPUT_NAME=sleep STUB_SINKINPUT_SINK=rig_null_route_ok \
    bash "$0" run :202 "$tmp/o-route-ok" -- sleep 30
  assert_lane_field "audio-route-run-sink" "$tmp/o-route-ok" route "sink"
  attempt "$tmp/err-route-ok-stop" "${senv[@]}" bash "$0" stop "$tmp/o-route-ok"
  echo "selftest: leg audio-route-run-sink PASS (client observed on the run sink)"

  # 5. A client stream on the system default sink aborts the run.
  attempt "$tmp/err-route-bad" "${senv[@]}" \
    STUB_SINKINPUT_NAME=sleep STUB_SINKINPUT_SINK=alsa_output.default \
    bash "$0" run :203 "$tmp/o-route-bad" -- sleep 30
  assert_reject "audio-route-breach" 12 "CONTAINMENT BREACH" "$tmp/err-route-bad"
  assert_lane_field "audio-route-breach" "$tmp/o-route-bad" route "default-sink-breach"
  attempt "$tmp/err-route-bad-stop" "${senv[@]}" bash "$0" stop "$tmp/o-route-bad"

  # 6. An exe-named stream from ANOTHER process that predates the boot is a
  #    leftover. The baseline excludes it and an innocent run proceeds.
  attempt_then "audio-route-baseline" "$tmp/err-route-baseline" "${senv[@]}" \
    RIG_AUDIO_SKIP_STREAM_BASELINE=0 STUB_SINKINPUT_NAME=OTwo.exe \
    STUB_SINKINPUT_SINK=alsa_output.default STUB_SINKINPUT_PID=7777 \
    bash "$0" run :204 "$tmp/o-route-baseline" -- sleep 30
  assert_lane_field "audio-route-baseline" "$tmp/o-route-baseline" route "unseen"
  assert_lane_field "audio-route-baseline" "$tmp/o-route-baseline" baseline_streams "1"
  attempt "$tmp/err-route-baseline-stop" "${senv[@]}" bash "$0" stop "$tmp/o-route-baseline"
  echo "selftest: leg audio-route-baseline PASS (foreign pre-boot stream excluded)"

  # 7. A pre-boot exe stream of THIS run's prefix refuses the launch before
  #    the client can open a device (criterion 2).
  attempt "$tmp/err-preboot" "${senv[@]}" \
    RIG_AUDIO_SKIP_STREAM_BASELINE=0 STUB_SINKINPUT_NAME=OTwo.exe \
    STUB_SINKINPUT_SINK=alsa_output.default \
    bash "$0" run :205 "$tmp/o-preboot" -- sleep 30
  assert_reject "audio-preboot-stream-breach" 12 "before boot" "$tmp/err-preboot"
  assert_lane_field "audio-preboot-stream-breach" "$tmp/o-preboot" preboot_breach "1"
  if grep -q '^client ' "$tmp/o-preboot/pids" 2>/dev/null; then
    die "selftest: leg audio-preboot-stream-breach FAILED: client launched despite the breach"
  fi
  attempt "$tmp/err-preboot-stop" "${senv[@]}" bash "$0" stop "$tmp/o-preboot"
  echo "selftest: leg audio-preboot-stream-breach PASS (launch refused before exe opens a device)"

  # 8. Wine's corked, unbound format probe must not satisfy the route guard.
  #    Polling continues until the later playback stream binds to our sink.
  attempt_then "audio-route-probe-then-playback" "$tmp/err-probe" "${senv[@]}" \
    RIG_SINK_NAME=rig_null_probe_play STUB_SINKINPUT_NAME=OTwo.exe \
    STUB_SINKINPUT_SINK=rig_null_probe_play STUB_SINKINPUT_PROBE_TRANSITION=1 \
    bash "$0" run :206 "$tmp/o-probe" -- sleep 30
  assert_lane_field "audio-route-probe-then-playback" "$tmp/o-probe" route "sink"
  assert_lane_field "audio-route-probe-then-playback" "$tmp/o-probe" probe_streams_seen "1"
  [ -n "$(lane_field "$tmp/o-probe" run_sink_streams)" ] ||
    die "selftest: leg audio-route-probe-then-playback FAILED: run_sink_streams is empty"
  attempt "$tmp/err-probe-stop" "${senv[@]}" bash "$0" stop "$tmp/o-probe"
  echo "selftest: leg audio-route-probe-then-playback PASS (probe kept polling until playback)"
}

main() {
  local cmd="${1:-}"; shift || true
  case "$cmd" in
    run)    [ "$#" -ge 3 ] || die "run: expected <display> <out-dir> -- <binary> [args...]"; cmd_run "$@" ;;
    run-auto) [ "$#" -ge 2 ] || die "run-auto: expected <out-dir> -- <binary> [args...]"; cmd_run_auto "$@" ;;
    wayland) [ "$#" -ge 3 ] || die "wayland: expected <socket> <out-dir> -- <binary> [args...]"; cmd_run_wayland "$@" ;;
    stop)   [ "$#" -ge 1 ] || die "stop: expected <out-dir>"; cmd_stop "$1" ;;
    status) [ "$#" -ge 1 ] || die "status: expected <out-dir>"; cmd_status "$1" ;;
    registry) cmd_registry ;;
    selftest) cmd_selftest ;;
    *) die "usage: rig-run.sh {run <display> <out-dir> -- <binary> [args...] | run-auto <out-dir> -- <binary> [args...] | stop <out-dir> | status <out-dir> | registry | selftest}" ;;
  esac
}

main "$@"
