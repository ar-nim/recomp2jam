#!/usr/bin/env bash
#
# Single check script for recomp2jam: CI and the merge gate call the same
# arms (issue #741). All commands live here; no caller repeats a cargo
# command list. Arms run with one exit code and no pipes to `tail`:
#
#   --arm quick : fmt, clippy, guard-evidence audit, shell pattern audit,
#                 script tests, the cheap workspace suite, build (CI)
#   --arm hidden: the hidden install-root suite with a data probe (CI)
#   --arm full  : quick checks, sample, stale sweep, data-bearing present
#                 suite, hidden suite, guard-evidence audit, build,
#                 push + verify (senior gate)
#
# Per-ticket legs use `--arm quick [-- <crate...>]` (or the legacy
# `--quick [-- <crate...>]`): fmt, clippy and only the named crates'
# tests, without the build. Tiers live in docs/agents/triage-labels.md.
#
# worktree-setup.sh links install-root into this worktree's own pool slot.
# The hidden arm renames that symlink inside this checkout only; the slot
# and other worktrees are untouched. Both data arms export
# O2JAM_INSTALL_ROOT (scripts/lib/data-root.sh) so stale test binaries
# cannot borrow another worktree's archives. The full arm requires data
# and enforces it with GATE_REQUIRE_ARCHIVES=1 in its present suite: an
# archive-gated canary that only skips fails the suite (issue #923).
# The quick arm and hidden suite leave the variable unset, so CI stays
# green without game data. The 515-chart sweeps are skipped in the
# suite (issue #737) and run on a seven-day stamp; the real-window
# X11 proof is a rig-lane run (issue #738).
#
# Usage: scripts/gate-check.sh [--arm quick|hidden|full]
#                              [--no-push|--dry-run]
#                              [--quick [--] [crate...]] [--hidden]
#   GATE_CHECK_NO_PUSH=1 : same as --no-push, via environment.
set -euo pipefail
export TMPDIR="${TMPDIR:-$HOME/scratch/tmp}"
mkdir -p "$TMPDIR"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"
source "$REPO_ROOT/scripts/lib/data-root.sh"
source "$REPO_ROOT/scripts/lib/sweep-stamp.sh"
source "$REPO_ROOT/scripts/lib/sweep-sample.sh"

PRESENT_ROOT="$REPO_ROOT/install-root"
HIDDEN_ROOT="$REPO_ROOT/.install-root.gate-hidden"
UNREACHABLE_ROOT="$REPO_ROOT/.install-root.gate-unreachable"
SWEEP_STAMP="$REPO_ROOT/.gate-full-sweep-stamp"
SWEEP_SAMPLE="$REPO_ROOT/fixtures/full-pack-sample.sha256"
SUITE_SKIPS=(--skip real_ojn_covers_extract_and_decode
             --skip shipped_charts_set_bit26_only_on_tutorial_bgm_records
             --skip x11_arm_routes_click_through_real_game)
# Cargo captures stdout by default, so named SKIP lines from real-data
# tests never reach the official gate log (#914). Show it on both data
# arms without changing which tests run.
SUITE_OUTPUT_ARGS=(--show-output)

arm=full
per_ticket=0
no_push=0
extra_crates=()
while [ "$#" -gt 0 ]; do
    case "$1" in
        --arm) arm="$2"; shift 2; continue ;;
        --no-push|--dry-run) no_push=1 ;;
        --quick) arm=quick; per_ticket=1 ;;
        --hidden) arm=hidden ;;
        --) shift; break ;;
        *) echo "gate-check: unknown argument: $1" >&2; exit 2 ;;
    esac
    shift
done
for arg in "$@"; do extra_crates+=("$arg"); done
case "$arm" in
    quick|hidden|full) ;;
    *) echo "gate-check: unknown arm: $arm" >&2; exit 2 ;;
esac
if [ "${#extra_crates[@]}" -gt 0 ]; then
    [ "$arm" = quick ] || {
        echo "gate-check: crate names belong to the quick arm" >&2
        exit 2
    }
    per_ticket=1
fi
if [ "${GATE_CHECK_NO_PUSH:-0}" = "1" ]; then no_push=1; fi

# Only the full arm's present suite may require archives (issue #923).
unset GATE_REQUIRE_ARCHIVES

HIDDEN_BACKUP=""

restore_hidden_root() {
    if [ -n "$HIDDEN_BACKUP" ] && [ -e "$HIDDEN_BACKUP" ]; then
        mv "$HIDDEN_BACKUP" "$PRESENT_ROOT"
    fi
}

cleanup_gate() {
    restore_hidden_root
    restore_dangling_data_links
}
trap cleanup_gate EXIT

present_root_existed=0
if [ -e "$PRESENT_ROOT" ]; then present_root_existed=1; fi
hide_dangling_data_links "$REPO_ROOT"

step() { printf '\n===== %s =====\n' "$1"; }

run_repo_clean() {
    step "repo root clean at gate start"
    local status diff
    status="$(git status --porcelain --untracked-files=no)" || {
        echo "gate-check: git status failed" >&2
        exit 1
    }
    diff="$(git diff HEAD --stat)" || {
        echo "gate-check: git diff failed" >&2
        exit 1
    }
    if [ -n "$status" ] || [ -n "$diff" ]; then
        echo "gate-check: repo root is not clean at gate start" >&2
        if [ -n "$status" ]; then
            echo "offending paths (git status --porcelain --untracked-files=no):" >&2
            printf '%s\n' "$status" >&2
        fi
        if [ -n "$diff" ]; then
            echo "offending diff (git diff HEAD --stat):" >&2
            printf '%s\n' "$diff" >&2
        fi
        exit 1
    fi
}

run_fmt_clippy() {
    step "cargo fmt --check"
    cargo fmt --check

    step "cargo clippy --workspace --all-targets -- -D warnings"
    cargo clippy --workspace --all-targets -- -D warnings
}

run_guard_evidence() {
    step "guard evidence audit"
    bash "$REPO_ROOT/scripts/check-guard-evidence.sh"
    step "self-comparing guard audit"
    bash "$REPO_ROOT/scripts/check-tautological-asserts.sh"
}

# Pin audit as a ratchet (owner ruling 2026-12-02): today's pin debt is
# baselined, and any NEW tautology, documentation-only pin or missing
# evidence fails. CI runs both arms, so this is enforced without game data.
run_pin_audit() {
    step "pin audit (new violations only)"
    if [ ! -x "$REPO_ROOT/scripts/pin-audit.sh" ] \
        || [ ! -f "$REPO_ROOT/scripts/pin-audit-baseline.txt" ]; then
        echo "SKIP pin audit: script or baseline absent in this checkout"
        return 0
    fi
    bash "$REPO_ROOT/scripts/pin-audit.sh" \
        --baseline "$REPO_ROOT/scripts/pin-audit-baseline.txt"
}

# The RE record must stay auditable where CI runs, which has no exe and no
# REA: every ledger row names its status and its evidence (ratcheted).
run_parity_ledger() {
    step "parity ledger evidence (new gaps only)"
    if [ ! -x "$REPO_ROOT/scripts/check-parity-ledger.sh" ] \
        || [ ! -f "$REPO_ROOT/scripts/parity-ledger-baseline.txt" ]; then
        echo "SKIP parity ledger: script or baseline absent in this checkout"
        return 0
    fi
    bash "$REPO_ROOT/scripts/check-parity-ledger.sh" \
        --baseline "$REPO_ROOT/scripts/parity-ledger-baseline.txt"
}

# A `pkill -f` pattern that matches its own command line kills the shell
# that runs it (docs/agents/agent-habits.md, three incidents in one
# campaign). Cheap, deterministic, and it belongs before the long suites.
run_shell_patterns() {
    step "shell pattern audit"
    bash "$REPO_ROOT/scripts/check-shell-patterns.sh"
}

# Compare our native scene shots with the pinned exe frames (#1187). The
# gate could stay green while a scene was visibly wrong because nothing
# compared our pixels to the exe's. Skips cleanly when either side is
# absent (CI has no exe frames). Needs the debug binary, so it runs after
# the build; SCENE_PARITY_EXE_ROOT overrides the frame root so the step's
# failure path can be proved.
run_scene_parity() {
    step "scene parity against the pinned exe frames"
    # Resolve the target dir through cargo: worktrees use a per-checkout
    # target dir under ~/scratch/cargo-target-lanes (2026-12-02), so a hard
    # coded target/debug would read a stale binary from before the move.
    local target_dir
    # Fail soft: a test sandbox has no Cargo.toml and cargo prints nothing there.
    target_dir="$(cd "$REPO_ROOT" && cargo metadata --format-version 1 --no-deps \
        2>/dev/null | python3 -c 'import sys,json
try:
    print(json.load(sys.stdin)["target_directory"])
except (ValueError, KeyError):
    pass')"
    local binary="${target_dir:-$REPO_ROOT/target}/debug/recomp2jam"
    if [ ! -x "$binary" ]; then
        echo "SKIP scene parity: no debug binary (CI builds elsewhere)"
        return 0
    fi
    local shots
    shots="$(mktemp -d)"
    # Pin the data context against slot churn: lanes refresh the
    # shared install-root slot mid-gate (worktree-setup), which flipped
    # music-select between 0.9846 and 1.0 across runs (integrator find
    # 2026-12-10, #1319). A hardlink snapshot is instant and immune to
    # later slot refreshes (replacement breaks the link, not the inode).
    local data_snap
    data_snap="$(mktemp -d)"
    trap 'rm -rf "$shots" "$data_snap"' RETURN
    # Seed from the persistent gate snapshot (frozen 2026-12-10 in the
    # state matching the Nov-23 scene references); fall back to the live
    # slot only while the persistent snapshot is absent. The live slot
    # is racy: option tests and the F8 cursor arm write option.ini into
    # the shared install-root, which flipped music-select between 1.0
    # and 0.9846 across gate runs (#1319).
    local seed="$HOME/scratch/gate-data-snapshot"
    [ -d "$seed" ] || seed="$REPO_ROOT/install-root"
    cp -al "$seed/." "$data_snap/" 2>/dev/null || \
        cp -a "$seed/." "$data_snap/"
    ( cd "$REPO_ROOT" && env -u CARGO_MANIFEST_DIR \
        O2JAM_INSTALL_ROOT="$data_snap" \
        "$binary" shots --out-dir "$shots" >/dev/null )
    python3 "$REPO_ROOT/scripts/check-scene-parity.py" "$shots" \
        ${SCENE_PARITY_EXE_ROOT:+--exe-root "$SCENE_PARITY_EXE_ROOT"}
}

# Per-region rendered comparison against the exe reference captures
# (#1296). Skips cleanly when either side is absent (CI has no exe frames).
run_rendered_compare() {
    step "rendered compare against the exe reference captures"
    local target_dir
    target_dir="$(cd "$REPO_ROOT" && cargo metadata --format-version 1 --no-deps \
        2>/dev/null | python3 -c 'import sys,json
try:
    print(json.load(sys.stdin)["target_directory"])
except (ValueError, KeyError):
    pass')"
    local binary="${target_dir:-$REPO_ROOT/target}/debug/recomp2jam"
    if [ ! -x "$binary" ]; then
        echo "SKIP rendered compare: no debug binary (CI builds elsewhere)"
        return 0
    fi
    local shots
    shots="$(mktemp -d)"
    trap 'rm -rf "$shots"' RETURN
    ( cd "$REPO_ROOT" && env -u CARGO_MANIFEST_DIR -u O2JAM_INSTALL_ROOT \
        "$binary" shots --out-dir "$shots" >/dev/null )
    python3 "$REPO_ROOT/scripts/check-rendered-compare.py" "$shots" \
        ${RENDERED_COMPARE_REFERENCES_ROOT:+--references-root "$RENDERED_COMPARE_REFERENCES_ROOT"} \
        ${RENDERED_COMPARE_BASELINE:+--baseline "$RENDERED_COMPARE_BASELINE"}
}

# The Python guards under scripts/tests used to rot unnoticed (#1197).
# Discovery runs every test_*.py file; unittest's exit status fails the
# quick arm when one of them breaks.
run_script_tests() {
    step "script tests (scripts/tests/test_*.py)"
    # Two styles live here: unittest TestCase modules, which discovery
    # finds, and plain-function modules with a __main__ runner, which
    # discovery silently skips (found 2026-11-30: three files, including
    # a brand-new one). Run both, or the step is partly decorative.
    python3 -m unittest discover -s "$REPO_ROOT/scripts/tests" -p 'test_*.py'
    local failed=0
    for test_file in "$REPO_ROOT"/scripts/tests/test_*.py; do
        if ! python3 "$test_file" >/dev/null 2>&1; then
            printf 'run_script_tests: failed: %s\n' "${test_file#"$REPO_ROOT"/}" >&2
            failed=1
        fi
    done
    [ "$failed" -eq 0 ]
}

# The screening markdown is generated from a TSV that several lanes edit.
# --check fails on a hand-edited, clobbered or stale generated file.
run_reachability_audit() {
    step "reachability audit (new orphans only)"
    if [ ! -x "$REPO_ROOT/scripts/reachability-audit.py" ] \
        || [ ! -f "$REPO_ROOT/scripts/reachability-baseline.txt" ]; then
        echo "SKIP reachability audit: script or baseline absent in this checkout"
        return 0
    fi
    python3 "$REPO_ROOT/scripts/reachability-audit.py" \
        --root "$REPO_ROOT" \
        --baseline "$REPO_ROOT/scripts/reachability-baseline.txt"
}

run_control_screening_check() {
    step "generated control screening agrees with its TSV"
    python3 "$REPO_ROOT/scripts/gen-control-screening.py" --check
}

# The interaction census is a second ledger with the same drift risk: a row that
# cites a guard no test declares, or that still says OPEN for an id the inventory
# already classes LIVE, means its close-time re-read never happened (#916).
run_census_consistency() {
    step "interaction census agrees with its guards and the inventory"
    python3 "$REPO_ROOT/scripts/check-census-consistency.py"
}

# Skip-budget canaries (retro #870 companion, 2026-11-22): archive-gated
# canary tests must RUN when install-root is present and SKIP cleanly
# when it is hidden. A canary that silently skips in the present arm
# means a data-less worktree reported false green and a semantic
# conflict can reach main (lesson 0a77d).
CANARY_PRESENT=(
    "live_art::live_art_tests::live_matches_declaration_on_walked_screens_when_archives_present"
)

assert_canaries() {
    local arm="$1" log="$2"
    local canary
    if [ "$arm" = present ]; then
        for canary in "${CANARY_PRESENT[@]}"; do
            if ! grep -qF "test $canary ... ok" "$log"; then
                echo "skip-budget: canary '$canary' did NOT run in the present arm" >&2
                echo "  (archive-gated tests silently skipping with data present = false green)" >&2
                exit 1
            fi
        done
        echo "skip-budget: ${#CANARY_PRESENT[@]} canary(ies) ran in the present arm"
    fi
}

run_workspace_suite() {
    step "cargo test --workspace (install-root present)"
    export O2JAM_INSTALL_ROOT="$PRESENT_ROOT"
    # Measurement, not a preference (#1204). After the fake-server read retries
    # `WouldBlock` and the poll deadlines grew to 30 s, the suite is green at
    # 16 threads 3/3 and at 32 threads 2/2; at 48 it still fails once in a
    # while on `empty_lane_paints_no_hit_effect_while_its_neighbour_flashes`,
    # a guard whose effect window is read on the wall clock. Pin 16 until that
    # guard drives an injected clock.
    export RUST_TEST_THREADS=16
    local log
    log="$(mktemp -t gate-present.XXXXXX.log)"
    if ! cargo test --workspace -- "${SUITE_SKIPS[@]}" \
        "${SUITE_OUTPUT_ARGS[@]}" 2>&1 | tee "$log"; then
        exit 1
    fi
    assert_canaries present "$log"
}

# The subshell keeps GATE_REQUIRE_ARCHIVES out of the later hidden suite.
run_present_suite_requiring_archives() (
    export GATE_REQUIRE_ARCHIVES=1
    run_workspace_suite
)

run_hidden_suite() {
    step "hidden-arm data probe (archives must be unreachable)"
    if [ "$present_root_existed" -eq 1 ]; then
        # Slot symlink: this rename stays inside $REPO_ROOT.
        HIDDEN_BACKUP="$HIDDEN_ROOT"
        mv "$PRESENT_ROOT" "$HIDDEN_BACKUP"
    fi
    export O2JAM_INSTALL_ROOT="$UNREACHABLE_ROOT"
    assert_hidden_data_unreachable "$UNREACHABLE_ROOT" "$PRESENT_ROOT"

    step "cargo test --workspace (install-root hidden)"
    cargo test --workspace -- "${SUITE_SKIPS[@]}" "${SUITE_OUTPUT_ARGS[@]}"
    restore_hidden_root
    HIDDEN_BACKUP=""
}

run_build() {
    step "cargo build --workspace"
    cargo build --workspace
}

# The full sweep is a data arm: no archives means nothing to sweep and no
# stamp to write, so the next data-bearing gate still pays the evidence cost.
run_full_pack_sweep_if_stale() {
    if ! data_root_has_archives "$PRESENT_ROOT"; then
        printf 'gate-check: full-pack sweep skipped (no archives)\n'
        return 0
    fi
    if ! sweep_stamp_is_stale "$SWEEP_STAMP"; then
        printf 'gate-check: full-pack sweep skipped (stamp is fresh)\n'
        return 0
    fi
    step "full-pack sweep (stamp absent or older than seven days)"
    cargo test -p o2jam-file real_ojn_covers_extract_and_decode -- --exact
    cargo test -p o2jam-file --test ojn_bit26_sweep -- \
        --exact shipped_charts_set_bit26_only_on_tutorial_bgm_records
    date +%s > "$SWEEP_STAMP"
}

run_per_ticket_tests() {
    local crates=("${extra_crates[@]}")
    if [ "${#crates[@]}" -eq 0 ]; then
        mapfile -t crates < <(git diff --name-only origin/main...HEAD 2>/dev/null | sed -n 's|^crates/\([^/]*\)/.*|\1|p' | sort -u)
    fi
    if [ "${#crates[@]}" -eq 0 ]; then
        echo "gate-check --quick: no crate changes on this branch; steps done"
        exit 0
    fi
    step "cargo test -p ${crates[*]} (--quick)"
    # cargo test needs one -p per crate; bare positionals become name
    # filters (found by the arch-adapter lane, 2026-11-21).
    p_args=()
    for crate in "${crates[@]}"; do p_args+=( -p "$crate" ); done
    cargo test "${p_args[@]}" -- "${SUITE_SKIPS[@]}"
}

run_push_verify() {
    if [ "$no_push" -eq 1 ]; then
        step "push + verify (SKIPPED: no-push)"
        echo "gate-check: push step skipped"
        return 0
    fi
    step "git push origin main"
    git push origin main

    step "git rev-parse equality"
    git fetch origin main
    local_sha="$(git rev-parse main)"
    remote_sha="$(git rev-parse origin/main)"
    echo "main        = $local_sha"
    echo "origin/main = $remote_sha"
    [ "$local_sha" = "$remote_sha" ] || { echo "gate-check: SHA mismatch" >&2; exit 1; }
    echo "gate-check: all gates green"
}

case "$arm" in
    quick)
        run_repo_clean
        run_fmt_clippy
        run_guard_evidence
        run_shell_patterns
        run_script_tests
        run_reachability_audit
        run_control_screening_check
        run_census_consistency
        run_pin_audit
        run_parity_ledger
        if [ "$per_ticket" -eq 1 ]; then
            run_per_ticket_tests
            exit 0
        fi
        run_workspace_suite
        run_build
        run_scene_parity
        run_rendered_compare
        ;;
    hidden)
        run_hidden_suite
        run_script_tests
        run_pin_audit
        run_parity_ledger
        ;;
    full)
        run_repo_clean
        run_fmt_clippy
        run_present_suite_requiring_archives
        step "hash-pinned sample of the shipped chart pack"
        verify_sweep_sample "$PRESENT_ROOT" "$SWEEP_SAMPLE"
        run_full_pack_sweep_if_stale
        run_hidden_suite
        run_guard_evidence
        run_shell_patterns
        run_control_screening_check
        run_census_consistency
        run_build
        run_scene_parity
        run_rendered_compare
        run_push_verify
        ;;
esac
