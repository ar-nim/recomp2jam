# Audio OPEN items — static pass (#301/#1109 follow-up)

Static-first follow-up to `docs/audio-cue-entry-stop-statics.md`. Target is
the shipped 7.55 `OTwo.exe`, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
`VA = file offset + 0x400000`. Behavior is described in our own words; no
decompiled text or copyrighted bytes are copied here.

## OPEN-10 — dialog-open re-cue: closed as a static negative

The previous note left one unresolved call in the channel-dialog stager
`FUN_00432510` (VA `0x432510`, file `0x32510`). Re-reading it settles the
shape: the function stages one dialog control sheet. It computes the sheet
base from `DAT_00762b44 + 0x1fe8 + (id - 1) * 0x118`, allocates a result
array with stride `4`, builds records at stride `0x11c`, and makes one
computed call through the control's vtable slot `+0x20` after the array is
filled. No sound-manager call appears in the body. Evidence: decompile
`ev_ffdffad8e18de981a9e56daa39e35cc9f474691374f757ac6fd5ef9a3a178fc0`,
pseudocode page `ev_d4640612b69a939e02bb8edeace8f396879ca3ee598ff4c90e0225b5e6171eea`.

The computed call cannot be a sound-manager entry by identity. A full
initialized-memory sweep (5,251,072 B, no skipped or unloaded blocks)
finds zero stored occurrences of the little-endian entry addresses for
the selector `0x551820`, stop `0x551850`, and one-shot `0x551870`.
Evidence: `ev_ced9d85bbb3d7f14c84073363eb7aac6190dbd3c67d4a5ad2e7daf81100a48f6`,
`ev_909f7500046ab6efb15f21d4b052ec9bfd4bbc61ef8ce18ee830085335a9ae31`,
`ev_3925f60bb3c52ad54cf945fa76cb33a7a69696ea6ed2815e8c460c4cc7e8b963`.
So no vtable or other stored pointer in the shipped image routes to those
three calls; the unresolved call is a control method, not a hidden re-cue.

This agrees with the activation read already pinned in
`docs/audio-cue-entry-stop-statics.md`: `FUN_005a4b90` (VA `0x5a4b90`,
file `0x1a4b90`) calls stop `0x551850(0)` on deactivation, and the helper
`FUN_005a4b30` (VA `0x5a4b30`) only writes the activation word at `+0xC`.
Native verdict: no divergence. Planet and Channel keep record 9 running
across the emblem/dialog edge; the two existing guards carry the behavior:

- `screens::game::game_tests::planet_emblem_entry_cues_ui_effect_slot_one_and_no_bgm_push`
- `screens::game::game_tests::emblem_round_trip_keeps_the_shared_board_track_running`

The first guard was mutation-proved in this lane. Removing the one-shot cue
line in `ScreenGame::dispatch_planet_action` made it fail with
`left: None / right: Some(1)` (exit 101), and the script restored the tree
clean. If a future capture contradicts the static negative, the next
step is still one stopped-state watch on `soundmgr + 0x340C0` fields
`+0x80/+0x84` across a focus-out/focus-in pair, paired with an owned-sink
audio capture.

## OPEN-9 — preview id 0: ported silence on Sound-tab entry

`FUN_0043af70` (VA `0x43af70`, file `0x3af70`) is the sound-tab init virtual
on `CDOptionSound`: its only incoming reference is vtable slot `+0x58` of
the 30-entry table at VA `0x6452bc` (file `0x2452bc`); the class ctors are
`FUN_0043adb0` / `FUN_0043aeb0` (VA `0x43adb0`/`0x43aeb0`), and
`docs/options.md` pins the scene dispatcher's case `6` as the Sound tab.

Body order, from the decompiled read: a virtual readiness query, the four
volume writes, `0x551850(1)` (stop with the optional flag), then
`0x551820(0, 1)` (selector id `0`, loop set). After that it mounts controls
`0x26500013..16`, and for each one calls `FUN_0042f870(1, 0)` when
`FUN_0050dd90()` is nonzero. `FUN_0042f870` is the media-page helper, not
the `0x551870` one-shot emitter. Evidence:
`ev_af358ac88158f48745bdbda7eb7669a3ab6b976e7c8395a68d43aaa1a8ffa07e`,
pseudocode page `ev_b74b4e307590a086466cc0c4c4546353a9be8cc8c70fd3b1c8a9faddf8ab0b01`;
vtable inspection `ev_48f777a8977c3c4982d2db9813fe34158484b6b6302b972aa47083a3c449c1e9`;
vtable-pointer xref `ev_30364d5033b4b76ff41ef18508eff928edb7e0ab57232a58832291e44f3b77ad`;
vtable-base write sites `ev_4d68e81c7bbb473efb39ced91014b46cba8cdcf6e0d0363699775eda50974099`.

Id `0` names no `BGM.ojm` record: the boot bank table gives `BGM.ojm`
mode-3 base `1`, so ids are one-based (`docs/audio-cue-inventory.md`,
`crates/recomp2jam/src/main.rs` `BOOT_MODE3_BANK_BASES`). The selector's
only defined outcome here is silence.

Native divergence found: switching the Planet options sheet to the Sound
tab left the lobby record playing. Port: `OPTION_SOUND_TAB_CUE` in
`crates/o2jam-shell/src/screens/game/mod.rs`, applied from
`ScreenGame::click_options_dialog` when `OptionsClick::switched_to` names
`PlanetOptionTab::Sound`. The dialog now reports its mounted tab; the
handler applies the pinned silence through the existing one BGM seam.

Guard: `screens::game::game_tests::sound_tab_entry_stops_the_lobby_track_before_the_sound_knobs`.
It boots to Planet, opens options on Sound, clicks Key, then clicks Sound
through staged `.bnd` rects. Expected side is the literal silent push
`-1` and the tab-switch effect `9`, not a value read from the production
cue constant. The mutation ran with `scripts/mutate.sh`, replacing the one production
call with `let _ = OPTION_SOUND_TAB_CUE;`. It failed with exit 101:
`assertion left == right failed: sound-tab entry replaces the lobby record
with silence`, `left: [8, 9]`, `right: [8, 9, -1]`; the script restored the
tree clean.

Residual, stated rather than silently assumed: the exe's optional flag
also touches the one-shot worker, while this client only stops the scene
voice (`set_scene_bgm(None, true)`). There is no backend stop API for an
active one-shot; that arm stays OPEN with the next step of pinning an
owned-sink capture of a Sound-tab entry while a one-shot plays.

## OPEN-3 — Tutorial record: static shape pinned, sample still OPEN

The entry helper `FUN_004f0950` (VA `0x4f0950`, file `0xf0950`; the cited
sites `0xf0a50`/`0xf0ab0` are interior instructions of the same body)
loads the literal `"Tutorial.ojm"` through `FUN_004dc390`, then calls
`FUN_0048bfd0` (VA `0x48bfd0`, file `0x8bfd0`) with that bank, two zeros,
mode word `1`, and a final zero. `FUN_0048bfd0` delegates to
`FUN_0042fb30` (VA `0x42fb30`, file `0x2fb30`), which stores the bank at
object `+4`, sets `+0x14 = 1`, writes the mode at `+0x16`, and calls
`FUN_00430130(1)`; no record literal is passed on this path. Evidence:
`ev_e00f5243783e3b1447a3c77f23831031ce7b98602a5a04d7ced713af427687a3`,
`ev_2af5b57a3c84f6cf4cc1c11b32bd806947c745827a10e3c8e4718fd8273f5125`,
`ev_17c33e97e9633387946498898f43aa5c26f0ebc59a93ed5a821106d86ef01ea5`,
mode helper `ev_ddded1134130931dd3b55d1b8c7039a06c09200ece5a79a4da87ef05b92e690b`.

The page tick `FUN_004f19e0` (VA `0x4f19e0`, file `0xf19e0`) reads the
page index at state `+0x233` and its deadline from `+0x226 + page`. On
advance it calls `FUN_0042f870(selected, 0)` (VA `0x42f870`, file
`0x2f870`), which clamps `+0x164`, calls `FUN_0042fe40(selected - 1)`
(VA `0x42fe40`, file `0x2fe40`) and `FUN_0041e0f0(selected - 1)` (VA
`0x41e0f0`, file `0x1e0f0`); the last one writes the selected record at
`state +0x134` only when it is below the bank record count. Evidence:
`ev_ba61a2eb21e49764e475f040a8d6b751af8b8467cf9b64f2a91063021addb2f1`
(pages `ev_ff8879cdb58bf19790f6a352623009352bfc8eb1b316d0835f565da9d57efef5`
and `ev_8a3fd77838bb37310ca3fcdfbea388c27df53434f85a33868d2a5b5f79939f01`),
`ev_c7aa541b09bae965c18f4890702c3c002ff208f29caac0b3557bada45daf4e0e`.

Native record `1` at entry and page deadlines is not contradicted by any
static read. The remaining question is which shipped PCM sounds: the exe
selects a player index at runtime and no decompiled literal names a mode-3
record. Next evidence step stays the owned-sink A/B capture with
`Tutorial.ojm` record swaps while the tutorial page advances; no new cue
claim is made here.

## OPEN-6 — Playing song bank and in-song gain: partial static read

`FUN_005703f0` (VA `0x5703f0`, file `0x1703f0`) is the chart-time strike
path. It refuses when state `+0xb54 == 1`; otherwise it takes the low
12 bits of the note value minus `1`, and adds `999` when bit `0x4000000`
is set. With bit `0x1000000` clear it takes the gain byte from bits
`0x0f0000` (default `8`) and the tier byte from bits `0xf00000` (default
`0x10`), then calls `FUN_00551b20(id, gain, tier, channel)`; with that bit
set it calls `FUN_00551cd0(id, channel)` instead. Evidence
`ev_81fe74a13f329043b9dd57a99061e5d1eb96cddc5070cd532c06735fa0953406`,
pseudocode page `ev_26f9c62314c447cb0c49b35bb32fad43928bff3fe9b7a9b7a565b347d784e785`.

`FUN_00551b20` (VA `0x551b20`, file `0x151b20`) reads the sample pointer
from `state + 0x34220 + id*4`, refuses `id > 1999` or a null pointer, and
applies two dB terms: `(100 - tier*12.5) * -30`, plus a volume term. For
`id < 1000` the volume comes from `FUN_00515800`, otherwise from
`FUN_00516d0`; both use `(100 - volume*gain/255*6.25) * -30`. A channel
in `0..=0x21` is then passed to `FUN_0052590(sample, channel)`. Evidence
`ev_fcaab3a558f5002270c45919eec4faa436e89321ec482bcc3f775a26934dcb17`,
pseudocode page `ev_b066fb8c66edc75453cfa0f927c90d3f93876f0d8515ac621faf6e9abac42341`.

This pins the note-to-sample id arithmetic and the two gain sources.

**Both open halves closed (2026-12-05 and 2026-12-06).** The `0x34220` writer
is `FUN_005734e0` → `FUN_00551250` (bank directory from the chart path, ids
from the entry plus the `+1000` group). `+0xb54` is a word of the song object
`[state+0x620]`: a live stopped read in a NORMAL-mode song gives **0**
(`~/scratch/rig-stopped-state/play9`), and the only `+0xb54` displacement
store in the image belongs to a libvorbis codebook state, so the song object's
word has no reachable writer and this refusal branch is dead in practice. `InSongMix::song_bgm_gain`
in our client still has no song-PCM consumer (`docs/options.md` keeps that
application OPEN), and no port is claimed here. Details:
`docs/audio-cue-inventory.md` §OPEN-6.

## Team-arrow slot `0x21` host — unchanged OPEN

The exe branch that suppresses the arrow cue is the master-byte test at
`DAT_0077cd30 == 0 && DAT_0077cd32 != 0` in `FUN_004b22d0` (VA
`0x4b22d0`, file `0xb22d0`, `ev_6ce32520…`). Our `ScreenGame::select_team`
gates on absence of a joined room, not on those two bytes, so wiring slot
`0x21` at that arm would be a guess. Next step remains one stopped-state
read of the two bytes beside a paired team-arrow click capture, then a
cue log from the matched arm. No team cue is claimed here.

## Verification (this lane)

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `RUST_TEST_THREADS=16 cargo test --workspace --lib --bins`: green.
- `scripts/gate-check.sh --arm quick`: green on rerun; the first run was
  killed after 30 minutes in the known parallel-load live-test flake, and
  the single rerun finished green.
- `scripts/gate-check.sh --arm hidden`: the suite completes with the three
  known no-data shot failures (`has_native_companion`,
  `walk_covers_all_scenes_plus_solo_result`,
  `staging_attempt_never_breaks_the_walk`). All three fail identically on
  base `7aa72ae8` with the hidden root: `missing native companion
  musicshop-native` and `shop-cart-native paints a flat frame`. No new
  hidden failure is introduced by this lane.
- `scripts/reachability-audit.py`: `NEW ORPHANS: 0`.
- `scripts/pin-audit.sh --baseline ...`: 0 new violations.
- `scripts/check-parity-ledger.sh --baseline ...`: 0 new rows.
- `scripts/accept-lane.sh --base main --mutation ...`: exit 0, with the
  new guard's mutation red (exit 101).
