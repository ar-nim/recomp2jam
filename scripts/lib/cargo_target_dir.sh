#!/usr/bin/env bash
# cargo_target_dir.sh — one resolver for "where does cargo put the binary".
#
# worktree-setup.sh writes .cargo/config.toml with build.target-dir so lanes
# never share a target dir (#lane-isolation). Any launcher that hardcodes
# <repo>/target/<profile>/recomp2jam then checks — and worse, runs — a stale
# in-tree leftover while the real build lands elsewhere (owner report
# 2026-12-04: play-local refused a fresh build three times). Ask cargo for
# the target directory instead of assuming it.
#
# Live chain: scripts/play-local.sh (launcher entry) -> rig_cargo_target_dir
# -> BIN. Also sourced by rig-session.sh, ci-input-rig.sh, shop-batch.sh,
# wayland-loop-smoke.sh for their binary defaults. Hermetic coverage lives in
# scripts/lib/rig_binary_stale.sh selftest
# (play-local-follows-cargo-target-dir-override).
#
# A failed probe is an error, never a silent fallback to <repo>/target: a
# launcher must not boot a binary from a directory cargo does not use.
set -euo pipefail

rig_cargo_target_dir() {
  local repo_root="$1" output
  if ! output="$(cd "$repo_root" && cargo metadata --no-deps --format-version 1 2>&1)"; then
    printf 'cargo-target-dir: cannot resolve cargo target dir in %s: %s\n' \
      "$repo_root" "$output" >&2
    return 1
  fi
  if ! output="$(printf '%s' "$output" | python3 -c \
    'import json, sys; print(json.load(sys.stdin)["target_directory"])' 2>&1)"; then
    printf 'cargo-target-dir: cannot parse cargo metadata in %s: %s\n' \
      "$repo_root" "$output" >&2
    return 1
  fi
  printf '%s\n' "$output"
}
