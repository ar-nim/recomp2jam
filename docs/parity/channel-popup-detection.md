# Channel popup detection — static spec and retro origin (#497)

Scope: the rig's NORMAL-mode popup detector, not a new client behavior. The
7.55 client's notice gate is the spec; the detector reads frames and licenses
the existing `fallback-ok` aim. The live Planet → Channel leg in
`scripts/wine-scene.py` keeps its bounded `03EA` retry and its refusal when the
cue never arrives. No new wire, server, or Memoryer path was added.

## Exe read (static-first)

Artifact: `OTwo.exe` 7.55, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
5,029,888 bytes. Ghidra 12.2; batch evidence
`ev_1e9f6e90e155ef89432414b07049f45146a910e4a1e6608882d9846bd60aa964`
and item reads `ev_6d5cb63a816ed5e7c1bc1f34c138dbdccdfb83a0e02674811d82622a155c3d42`
and `ev_0306f37d352884ce02413e2ff8509c1344fcc673b42a1a440082d1f521b842c7`.

- `FUN_0048e280` (VA `0x48e280`, file `0x8e280`) accepts only emblem codes
  strictly between `0x19201001` and `0x19201007`, that is the five codes
  `0x19201002..0x19201006`.
- It first calls `FUN_004f7a10` (VA `0x4f7a10`, file `0xf7a10`), which returns
  one dword read at the receiver's `+0x58`.
- When that dword is `1`, the handler calls the modal opener
  `FUN_00478c90(1, 0, &DAT_00647210, 0)` (string VA `0x647210`, file
  `0x247210`) and returns. It does **not** write the family index
  (`code - 0x19201002`), reset the two list words, redial, or post message
  `0x1b`. So the emblem press cannot produce `03EA` while the notice is up.
- When the dword is anything else, the handler takes the normal arm: lit
  emblem `0x19201002`, family index, list resets, reconnect helper
  `FUN_0058c6c0`, then message `0x1b`.

This is why the rig must read the modal from a fresh frame and dismiss it at
its own OK before it may click the canvas. The exe pins the *existence* of the
modal and the blocked press; the box, floor, and OK aim are rig capture pins,
not exe literals.

## Capture pins and the hardened rule

`docs/parity/scene-parity-gate.md` marks `channel-popup` USABLE: the same
Channel dialog with the blue notice and OK over the list. Measured on
`~/scratch/paired-shots-v3/states/channel-popup/exe.png` (800x600), with
`docs/captures/t240/findings.md` placing the OK at `(400,365)`:

| frame | blue share in box `(300,240)-(500,340)` | light-grey share in the 17x17 OK patch |
|---|---:|---:|
| captured notice | 0.986 | 0.474 |
| Channel list with no notice | 0.000 | 0.235 |

`scripts/lib/popup_state.py` now requires both: body score above its existing
`0.9` floor and a light-neutral face above `0.35` in the 17x17 patch centred
on the published OK aim. The face box is derived from the aim, never copied
into a drive script. When the face is missing, `query_popup` reports
`is_up=False` and zeroes `score`, so raw-score consumers
(`wine-scene.Frames.popup_fraction`, `rig-wave.LiveRig._popup_score`) cannot
blind-click a blue look-alike either. The NCC detector for `CHANNEL_DIALOG`
has no face requirement.

The blue predicate also widens numpy `uint8` channels before subtraction. A
red-dominant pixel used to wrap into a false blue match on the x11grab array
path; the widening is covered by the array adapter leg of
`scripts/tests/test-popup-state.sh`.

## Guards and retro origin

`crates/recomp2jam/tests/channel_popup_detection.rs` writes synthetic frames
from the measured colors; no game bytes, display, or server is read.

| guard | what it admits | retro #490 incident it prevents |
|---|---|---|
| `captured_notice_fixture_admits_the_ok_click_after_the_exe_notice_gate` | blue body plus its OK face → `up`, score `1.000` | `story-matrix-findings.md` boot 3: the blue box was up but the channel click still fired |
| `blue_promo_lookalike_fixture_refuses_the_ok_click_and_zeroes_the_score` | blue body with no OK face → `down`, score `0.000` | `story-planet-findings.md` boot 1 (no box, blind emblem click) and `story-result-findings.md` boot 2 (no `03EA`, then `1001 feffffff`) |

The live leg's bounded `03EA`/`03EC` retry and refusal still cover
`story-result-findings.md` boot 4 (no `03EC` in three tries); this lane does
not change that flow and claims no live re-run. The shell helpers
`scripts/tests/test-popup-state.sh` and `scripts/tests/test_planet_popup.py`
carry the same two arms over the PNG, winedbg-memory, and array adapters.

Both Rust guards were run red with `scripts/mutate.sh` (one occurrence,
compiling `--to`, full path from `--list`). Removing the face check
(`or adapter.confirmation_fraction(...) > ...` → `or True`) made the
look-alike guard fail `left: "up" / right: "down"` with no SKIP line (exit
101); making `is_light_grey_face` refuse every pixel made the captured-notice
guard fail `left: "down" / right: "up"` with no SKIP line (exit 101). Both
files were restored and rebuilt clean.

## Gates

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`RUST_TEST_THREADS=16 cargo test --workspace --lib --bins`, and the quick gate
arm are green. The hidden gate arm fails the three known no-data shot guards
(`has_native_companion`, `staging_attempt_never_breaks_the_walk`,
`walk_covers_all_scenes_plus_solo_result`); the same three fail at base
`7f846281` with the same messages (`missing native companion musicshop-native`,
`shop-cart-native paints a flat frame`). `scripts/reachability-audit.py`
reports `NEW ORPHANS: 0` and `scripts/pin-audit.sh --diff main` is clean. The
full gate arm is the integrator's push gate and was not run here.

The `--lib --bins` run needed a local `target/debug/recomp2jam` symlink to the
shared target-dir binary: the existing x11 test looks for the default target
path even when `.cargo/config.toml` redirects cargo. This is a worktree setup
artifact, not a repo change.

## OPEN

- No new live Planet → Channel leg was run. Next evidence step: one rig leg
  recording the probe value and the `03EA` cue that admitted the click, or a
  bounded refusal with its pack; the owner's seat grant governs that run.
- The OK-face patch floor (`0.35`) and radius (`8`) are capture-derived rig
  constants, not exe literals. Next evidence step: a second qualified
  `channel-popup` capture if a future palette change moves them.
