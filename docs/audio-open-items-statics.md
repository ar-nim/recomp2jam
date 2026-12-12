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

## Per-state cue arms batch — 2026-12-11 (#1109)

Fresh REA batch reads for this lane, same exe (5,029,888 B,
SHA-256 `83a04541…72c823b`, Ghidra 12.2). Behavior in our own
words; `VA = file offset + 0x400000`. The selector `0x551820`
forwards `(id, loop)` to the bank sub-object and the emitter
`0x551870` rejects slots `>= 0x34`, stopping the active one-shot
before starting the named slot with mode `0` (batch
`ev_0458ef68a6aeaab61a8c595a8a09717b9083aa43c4d61d343b3c4f5014b1cf66`).

### Fresh reads and corrections to the inventory

- **Result** `FUN_004c2cf0` (VA `0x4c2cf0`, file `0xc2cf0`,
  `ev_8bff9f07…cef80c8`): BACK `0x17200005` cues `0x23` (file
  `0xc2d34`) before the `4021` send; RETRY `0x17202006` cues
  `0x23` (file `0xc2e98`) only on its send arm — the eight-seat
  presence loop (`0x77cd04` local id skip, presence bytes at
  `0x778a16`, stride `1`) posts the `3000` ms notice with no cue.
  Both arms first test the word at `+0x10d28` (`in_ECX[0x434a]`);
  the shell reaches them only from the Result board, so no
  separate word model was added.
- **Room** `FUN_0048fd20` (VA `0x48fd20`, file `0x8fd20`,
  `ev_7173f7ab…40a10`): BACK `0x13200002` cues `0x23` (file
  `0x8ff45`) when the modal probe `FUN_00556680(0)` answers zero,
  before `2021`. The scene shortcuts `0x13200008` (state 3),
  `0x13200009` (state 4) and `0x13200037` (state 9) each cue
  `0x0a` (files `0x900ff`/`0x9015a`/`0x902f5`) before the state
  change and the `0x138e` (5006) send — slot `0x0a` is decimal
  `10`, mode-2 index 10 of `bgEffect.ojm`. Paging
  `0x1320000c`/`0d` cue `6` (files `0x901f0`/`0x9024e`) as the
  page word at `+0x70` steps by `-6`/`+6` with clamp-before-
  repaint. **Correction:** the inventory's "chat paging" slot-6
  rows are this room-list paging; the Waiting chat handler
  `FUN_004b7c60` contains no emitter call at all (instruction
  search, `ev_2f406613…cbb114a9`), so chat scrolling is silent.
- **Waiting** base handler `FUN_004b81e0` (VA `0x4b81e0`, file
  `0xb81e0`, `ev_4bfa2681…91d62b5c`): BACK `0x16200002` — when
  the seat word at `+0x504` (`in_ECX[0x141]`) is set it posts the
  type-1 `3000` ms notice and cues nothing; otherwise, with the
  modal probe zero, it cues `0x23` (file `0xb840c`) before
  `0xbbd` (3005). Map arrows `0x1620000c`/`0d` run the master
  map cycle (`FUN_004bb570(-1/+1)`, master byte `0x77cd30` and
  probe gated) and then cue `6` (files `0xb8344`/`0xb839b`)
  **unconditionally**, for either role.
- **Shop** `FUN_00498bc0` (VA `0x498bc0`, file `0x98bc0`,
  `ev_cc108a2c…397983f41bf`): category tabs `0x1420100a..0e` cue
  `0x0a` (decimal emitter arg `10`, file `0x98c8f`) unconditionally
  and write the category index to byte `+0x58` (clamped to `4`).
  Submenu tabs `0x14208012..17` cue `0x0a` (file `0x98f93`) only
  when the word at table VA `0x648530` plus category stride
  `0x18` plus slot stride `4` is not `-1`; the 5×6 table read is
  `ev_410c6d18…e7f80` (rows: `[1d 1c 1e 14 16 18]`,
  `[13 0d 0a 0e -1 -1]`, `[0b 08 09 07 0c -1]`,
  `[06 17 05 -1 -1 -1]`, `[10 12 0f 11 15 -1]`). Theme tabs
  `0x1420109b..a6` cue `0x1c` (file `0x9941e`) and write the
  theme word at `+0x5c` (`0xc` for the first code, `1..11` after).
  **Corrections:** slot `0x1c` is the theme-tab cue, not
  equip/gender (the gender arm in this dispatcher family cues
  nothing in this body); slots `0x13`/`0x14` are not buy/sell.
- **Shop scroll** `FUN_0049c640`/`FUN_0049c840` (VA
  `0x49c640`/`0x49c840`, files `0x9c640`/`0x9c840`,
  `ev_aa89263d…56b2b516`): these are the goods-list scroll
  notify arms for control `0x14022047`. The forward arm (notify
  word `0x13`) cues `0x14` (file `0x9c653`) at entry, then steps
  the row offset at `+0x78` by `2 * delta` with the overshoot
  reset; the backward arm (word `0x14`) cues `0x13` (file
  `0x9c853`) and steps/clamps the same way. The cue is
  unconditional on entry to the arm; the shell reaches the arms
  only through a non-zero value delta (zero change posts no
  notify), which is where the cue was wired (arrow steps and
  drag motion, by delta sign).
- **MyRoom** `FUN_004a3ee0` (VA `0x4a3ee0`, file `0xa3ee0`,
  `ev_6fa17da3…00364`): BACK `0x15200002` cues `0x23` (file
  `0xa4057`) before the modal-2 post and `5007`. Gift cells
  `0x15600023..2c` cue `0x18` only when the face helper
  `FUN_004a77c0()` answers zero and the record identity differs
  from the staged own identity (`DAT_00779934/38` pair) — the
  shell models neither gate, so the gift-cell cue stays OPEN
  (next step: pin the face word `+0xa4` writer beside a gift-cell
  press). Worn-well presses in `FUN_004a49f0` (VA `0x4a49f0`,
  file `0xa49f0`, batch `ev_0458ef68…` above): codes
  `0x15600013..22`, face-gated the same way, cue `0x1f` (file
  `0xa4ab9`) only when the worn id at the well is non-zero,
  before the equip send or its `-1` refusal.
- **Planet/Channel, Playing, Loading:** unchanged by this batch.
  The Planet entry body `FUN_0048dd10` contains no emitter call
  (instruction search `ev_6e5fcd6b…d4448`); emblem/exit/quick
  cues were already wired. Playing song audio and the Loading
  silence negative stand as pinned in the inventory.

### Ports (this lane)

New `UiEffectId` variants in
`crates/o2jam-shell/src/screens/game/ui_effect.rs`:
`ResultBackRetry`, `RoomBack`, `WaitingBack`, `MyRoomBack` (all
slot `0x23`); `RoomSceneShortcut`, `ShopCategoryTab`,
`ShopSubmenuTab` (slot `0x0a`); `RoomPage`, `WaitingMapArrow`
(slot `6`); `ShopListScrollBackward` (`0x13`),
`ShopListScrollForward` (`0x14`); `ShopThemeTab` (`0x1c`);
`MyRoomWellPress` (`0x1f`). Wiring: Result BACK/RETRY arms in
`click_result_button`/`press_result_back_arm`; Room BACK,
shortcut and paging arms in `click_room_control`; Waiting BACK
and map-arrow arms in `click_waiting_button` (guest map presses
now cue `6` without cycling); Shop category/submenu/theme and
scroll-arrow arms in `click_shop`, drag motion in
`drag_shop_scroll` via `cue_shop_scroll_delta`; MyRoom BACK in
`click_myroom_side` and the worn-well cue in
`apply_myroom_well_press` (after the worn-`0` return, before the
inventory lookup, matching the exe's cue-before-refusal order).
The submenu gate table lives in `side.rs` as
`SHOP_SUBMENU_CUE_WORDS` with `shop_submenu_cue_kept`.

### Guards (this lane)

All run on the synthetic marker bank (`effect_cue_game`), no
install data, each naming its live chain in the test body:

| Guard | Session chain (short) | Pins |
|---|---|---|
| `result_back_and_retry_cue_slot_0x23` | snapshot -> `click_result_button` -> back/retry arms | `0x23` both arms |
| `battle_retry_blocked_by_a_sibling_cues_no_effect` | same, Live room + present sibling | blocked arm silent |
| `room_back_cues_slot_0x23_and_paging_cues_slot_6` | snapshot -> `click_room_row` -> `click_room_control` | `0x23`, `6` |
| `room_itemshop_shortcut_cues_slot_0x0a` | same, EnterShopSide arm | `0x0a` + side entered |
| `waiting_back_and_guest_map_arrow_cue_their_slots` | snapshot -> `click_waiting_button` | guest map `6` (no cycle), BACK `0x23` + `3005` |
| `shop_tab_presses_cue_their_pinned_slots` | `click_shop` tab arms | category `0x0a`, submenu kept `0x0a` / `-1` silent, theme `0x1c` |
| `shop_list_scroll_arrows_cue_by_spend_direction` | `click_shop` arrow arms -> scroll step | forward `0x14`, backward `0x13`, unmoved silent |
| `myroom_back_and_worn_well_press_cue_their_slots` | snapshot -> `click_myroom_side` | well `0x1f` + equip queued, BACK `0x23` |
| `ui_effect::tests::per_state_cue_arms_name_their_pinned_slots` | seam: slot table is the whole behavior | every new slot literal |

### OPEN after this batch

- Waiting BACK seat-word refusal (`+0x504`): **closed** in the
  chrome-gates wave below (shell source pinned beside a BACK
  press in a ready room).
- MyRoom bag-cell `0x18` and the `FUN_004a77c0` face gate on
  both MyRoom arms: **closed** in the chrome-gates wave below
  (face writer pinned beside the presses; the `0x15600023..2c`
  codes are the bag cells, not gift cells).
- Shop submenu press before any category press: **closed** in
  the chrome-gates wave below (constructor zeroes byte `+0x58`).
- Room QUICKJOIN (`0x13200006` calls `FUN_004944c0`; the scan arm
  at `0x13200007` cues `1` only when an eligible row exists):
  **closed** in the chrome-gates wave below — the cue belongs
  to CREATE's mount arm; `FUN_004944c0` has no emitter call.
- Team-arrow `0x21`: **closed** in the chrome-gates wave below
  (byte identities pinned; CP33 contradiction recorded).
  Tutorial record identity and the Playing pan step remain
  OPEN (fresh reads below).

### Verification (2026-12-11 batch)

- `cargo fmt --check` and
  `cargo clippy --workspace --all-targets -- -D warnings`: green.
- `cargo test --workspace`: one failure in the `recomp2jam` suite
  (`live_paced_guest_reaches_playing_without_scripted_loading_gate_arming`)
  under full parallel load; the same test passes alone (exit 0,
  124 s), matching the known parallel-load flake. The
  `o2jam-shell` suite is green in full (2276 passed in the
  acceptance run).
- Mutations (`scripts/mutate.sh`, both exit 101, tree restored):
  removing the ShopCategoryTab cue line failed
  `shop_tab_presses_cue_their_pinned_slots` with
  `left: [] / right: [10]`; changing the forward-scroll slot
  `0x14` to `0x13` failed both the scroll guard (`left: [19] /
  right: [20]`) and the slot-table pin.
- `scripts/accept-lane.sh --base main --mutation ...`: exit 0
  (pin-audit clean, 9 new `#[test]` functions).

## Chrome-gate wave — 2026-12-12

Fresh static-first pass over the five OPEN arms above, same exe
(5,029,888 B, SHA-256 `83a04541…72c823b`, Ghidra 12.2). Behavior
in our own words; `VA = file offset + 0x400000`.

- **Waiting BACK `+0x504` refusal — ported.** The BACK arm
  (`FUN_004b81e0`, file `0xb81e0`, compare VA `0x4b83ab`) tests
  the scene word first: set posts the type-1 notice at VA
  `0x649c90` with a `3000` ms hold and queues nothing; clear goes
  to cue `0x23` + `3005`. Writers: the two `4035` arms store `1`
  on any non-zero member music state (files `0xb1da4`, `0xabab4`);
  the scene reset stores `0` (file `0xb5ff5`). Evidence:
  `ev_9ffe393b…737dc5`, `ev_c41750fa…cfb14c`, notice bytes
  `ev_420db661…a4e2b6`. Shell source: `waiting_transfer_stands`
  (staged member states plus the local download queue). Guard
  `waiting_back_refused_while_a_transfer_stands` (ready room,
  transfer queued: no cue, no `3005`, refusal notice; drained:
  the `0x23` arm fires).
- **MyRoom face `+0xa4` + bag cue `0x18` — ported.** The badge
  case `0x15203034` writes the badge control's `+0x60` word into
  `+0xa4` (setter file `0xa77e0`) and rewrites the status
  captions from it; the getter (file `0xa77c0`) gates both the
  bag arm (evidenced cue `0x18` on a non-default record pair)
  and the well/send arm. Evidence `ev_9ffe393b…737dc5`,
  `ev_a8ab19dd…9c4196a`, pair getter `ev_b99f6a2c…3aad`. Shell
  source: `MyRoomPanel` (Inventory = zero). Guard
  `myroom_bag_and_well_presses_need_the_inventory_face`.
- **Shop submenu entry byte — pinned `0`.** The constructor
  `FUN_00497f60` zeroes byte `+0x58` (and `+0x59`, theme word
  `+0x5c` = `0xc`), so `shop_submenu_cue_kept(None, _)` reads
  category row 0. Evidence `ev_f7d0e7d1…415fc`. Guard
  `shop_submenu_press_before_any_category_cues_the_entry_row`.
- **Room CREATE/QUICKJOIN — split ported.** CREATE (`0x13200007`)
  cues slot `1` on its eligible-song mount arm only; QUICKJOIN
  (`0x13200006` → `FUN_004944c0`) contains no emitter call (its
  no-eligible arm posts the local notice box). Evidence
  `ev_a18677af…43bdafa`, `ev_f7d0e7d1…415fc`. Guard
  `room_create_mount_cues_slot_one_and_quickjoin_stays_silent`.
- **Team arrow `0x21` — ported.** `FUN_004b22d0` refuses the press
  (relight only) when the master byte `0x77cd30` is zero and the
  ready byte `0x77cd32` is set; otherwise it cues `0x21`, sends
  `4004`, and sends `4008` only when the master byte is set and
  the ready byte is zero. Shell sources: `is_room_master` /
  `local_member_ready`. Evidence `ev_a8ab19dd…9c4196a`. Kept
  contradiction: a CP33 wire-log note claims a bare guest toggle
  sent the pair; the decompiled arm is the oracle here, and the
  ignored two-client leg now drives `4004` + Confirm `4008`.
  Guards `waiting_team_press_gates_on_the_master_and_ready_bytes`
  and the updated pair/sweep tests.
- **Tutorial record — fresh read, OPEN narrowed.** Entry calls
  the mode setter with literal `1` (`FUN_00430130`, file
  `0x30130`): it stores the record word and lifts it to `2`
  without the bank call only when the player word at `+0x148`
  reads `2` (`FUN_00424170`); a freshly allocated player reads
  zero there until the count is stamped after, so entry selects
  record `1`. Evidence `ev_ec081fef…a5f131`, `ev_c5776816…1582b8`,
  `ev_b99f6a2c…3aad`. The page tick's record write
  (`FUN_0042f870` → frame−1 selected word) is unchanged. Still
  OPEN: which shipped PCM sounds — next step remains the
  owned-sink A/B capture. No code change.
- **Playing gain — fresh read, pan step OPEN.** The bit-24
  variant (`FUN_00551cd0`, file `0x151cd0`) applies no decibel
  terms and plays nothing; the shell already skips
  `flags & 0x0100` cues in both pumps. Evidence
  `ev_ec081fef…a5f131`. The `cue_gain` routing is the live
  consumer; the remaining OPEN half is the payload pan step
  (bits 16–19) with no backend pan arm — next step is an
  owned-sink capture of pan-stepped strikes. No code change.

Verification for this wave (fmt / clippy `-D warnings` / full
tests / run-red mutations / `accept-lane.sh`) is recorded in the
lane report; `docs/parity/coverage/playing.md` was not touched
(another lane owns it).

## Wave 3 audio remainder — pan ported, Tutorial identity seam-pinned

Fresh static-first pass, same exe (5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2). Behavior in our own words; `VA = file offset + 0x400000`.
Captures below are the regression net only; the decompiled reads are
the oracle. No Wine capture was run in this lane: the rig
prerequisites (Memoryer server, Wine prefix, exe copy under
`~/scratch/run-full`) are absent in this environment, so each
capture leg stays OPEN with its exact next step named.
`docs/parity/coverage/playing.md` was not touched (another lane
owns it).

Rig addendum (2026-12-12): the three prerequisites named above were
then configured on this host by `scripts/rig-setup.sh` (Memoryer 7.2.0
in `~/memoryer-local`, Korean prefix in `~/scratch/wine-prefix-ko`,
exe copy in `~/scratch/run-full`) and proven with one owned-sink
planet+channel pack; see `docs/rig-runbook.md` § Rig setup on a fresh
host. The capture legs below stay OPEN with the same next steps.

### Tutorial PCM identity — entry record pinned, page destinations OPEN

- **Entry chain.** `FUN_004f0950` (VA `0x4f0950`, file `0xf0950`)
  loads the tutorial music file and calls `FUN_0048bfd0`
  (VA `0x48bfd0`, file `0x8bfd0`) on the player slot at state
  `+0x51c` with the bank object at `+0x518` and the literal word
  `1`. `FUN_0048bfd0` allocates the `0x170`-byte player
  (`FUN_0042ee00`) only when the slot is null, then delegates to
  `FUN_0042fb30` (VA `0x42fb30`, file `0x2fb30`), which stores the
  bank at player `+4`, the kind word `1` at `+0x14`, and calls
  `FUN_00430130(1)` before stamping the bank count: the count
  reader `FUN_0041e140` (bank `+0x11c`, short) feeds
  `FUN_0042f760`, which writes player `+0x148`.
  Evidence batch
  `ev_7bda32e1b7699863e3f8922eae5ab415ec8ca87a3fb93c2c659fddc30a25e180`.
- **Fresh-player arm.** `FUN_00430130` (VA `0x430130`, file
  `0x30130`) stores its argument at `+0x16`. On the kind-`1` arm it
  reads the count word back through `FUN_00424170`
  (VA `0x424170`, file `0x24170`, player `+0x148` short): only the
  exact value `2` rewrites `+0x16` to `2` with no bank call; every
  other value dispatches the bank object's vtable slot `+0x1c`
  with the `+0x16` word. The player initializer `FUN_0042ee70`
  (VA `0x42ee70`, file `0x2ee70`) writes `+0x148 = 0` (with
  `+0x16 = 1` and the selected-record word `+0x134 = 0`), and
  `FUN_0042fb30` stamps the count only after `FUN_00430130`
  returns, so a fresh player takes the bank-dispatch arm with
  record word `1`. Evidence
  `ev_255a0317d508dbdf8cae25bcfaa9a1aa876b06abcf2553eb022985586f35db19`
  (initializer) plus the batch above.
- **Page advance.** The tick `FUN_004f19e0` (VA `0x4f19e0`, file
  `0xf19e0`) arms a `1000` ms hold (`FUN_00411ea0` with `1000`)
  when a page deadline passes, then calls
  `FUN_0042f870(page, 0)` (VA `0x42f870`, file `0x2f870`): the
  page word lands at `+0x164` clamped to the stamped count at
  `+0x148`, the bank selector `FUN_0042fe40` (kind `1` returns
  the `+4` bank) runs, and `FUN_0041e0f0(page - 1)`
  (VA `0x41e0f0`, file `0x1e0f0`) writes the zero-based
  `page - 1` at the bank's selected-record word `+0x134` only
  when it is below the bank count. So page `P` selects bank
  record index `P - 1`; the shell's one-based cue `P` is the
  same slot. Evidence
  `ev_03e2cbf76118d7c4c28eebcf657b875623acd1b6828e7b33953cfd1e5a613b17`.
- **Which shipped PCM sounds.** The prior owned-sink capture
  (#863, `docs/captures/863-tutorial-notes-audio.md`,
  `L-863-AUDIO`) fingerprints the entry voice as the first
  mode-3 record through tutorial +31 s, with a different sample
  family from +35 s; the page-2 deadline sits at about 32.6 s
  plus the tick's `1000` ms hold, matching the change. That
  capture pack is no longer present in this environment and no
  new Wine leg ran here, so the exact destination PCM for pages
  `2..12` stays OPEN (the records share voice and spectrum;
  #863 records the same limit). Next step, exact: one qualified
  rig run (`scripts/rig-wine-run.sh --target tutorial`) on a
  *copy* of the install data whose `Tutorial.ojm` mode-3 entries
  2 and 3 are swapped, fingerprinting the post-page-2 segment
  of `audio/audio.wav` against the decoded swapped entries,
  paired with stopped-state reads of the bank selected-record
  word (`+0x134`) at successive page deadlines (one stop per
  page, no `cont`).
- **Shell seam (this lane).** Guard
  `tutorial_swapped_records_sound_by_bank_slot_not_by_marker`:
  a synthetic bank with records 1/2 carrying markers `102`/`101`
  (swapped) pushed through boot -> Room -> FIRSTSTEP -> Tutorial
  paint at the owned-sink seam (`cue_log_backend`). Entry pushes
  `102` (record-1 slot PCM) and the page-2 deadline pushes `101`
  (record-2 slot PCM), so identity follows the bank slot the cue
  names. No production change was needed for the record map;
  the entry-record constant comment now cites this read.

### Playing pan step — ported from statics

- **Derivation.** `FUN_005703f0` (VA `0x5703f0`, file `0x1703f0`):
  with payload bit 26 clear it extracts the pan step from payload
  bits 16-19 (mask `0x0f0000`, default `8` when the field is
  zero) and the volume step from bits 20-23 (mask `0x0f00000`,
  default `0x10`), then calls `FUN_00551b20(id, volume_step,
  pan_step, channel)`. With bit 26 set it calls
  `FUN_00551b20(id, 0x10, 8, channel)` outright: both steps are
  forced, whatever the payload carries. With bit 24 set either
  arm calls the clear variant instead (no sample sounds).
  Evidence batch
  `ev_7bda32e1b7699863e3f8922eae5ab415ec8ca87a3fb93c2c659fddc30a25e180`.
- **Term and setters.** `FUN_00551b20` (VA `0x551b20`, file
  `0x151b20`) shapes the pan step as `(100 - step * 12.5) * -30`:
  the `12.5` double sits at VA `0x64c1e0`
  (`ev_6b831d443205de31c613a61f53110faf85c2f38f41c7b11d397bc0b8dc5abffd`),
  `100` at VA `0x644548`
  (`ev_6c88743720d6f701941957177c91f07163661b57a773372753ca1e413fa48347`),
  `-30` at VA `0x64ce40`
  (`ev_6bea48acfee1b3ddac5f44f9cfaaf1c67ba6f7d66e70e78aa28c0d0da641ca5d`).
  The floored, truncated integer result is pushed into
  `FUN_0054cd20` (VA `0x54cd20`, file `0x14cd20`), which calls
  the voice buffer's vtable slot `+0x40` (`SetPan`) and caches
  the value at voice `+8`; the volume twin (constants `255` at
  VA `0x644760`, `ev_cb801b78be115f37b917d610fc64055cadc1c2623c7142e3b893b40e3176e69e`,
  and `6.25` at VA `0x64ce48`,
  `ev_aba234e9ac2d0e722ad8597bb036d6572fb805c5148ad3c5adea4fff8945b3ba`;
  getters `FUN_00551580` below slot `1000`, `FUN_005516d0` at or
  above) goes to `FUN_0054ccd0` (file `0x14ccd0`, slot `+0x3c`,
  `SetVolume`). Assembly
  `ev_74bbaa2d21da1fd0bc8e6d9db9f206abd58b8ffe0ecbb6e706df68af4c52698a`
  shows both pushes into their setters in order. Step `8` (and
  the zero field) centers at `0`; step `1` is `-2625`, step `15`
  is `+2625`, in equal `375` steps.
- **Pan law.** `SetPan` values are hundredths of a decibel
  (Microsoft `IDirectSoundBuffer::SetPan`): `-10000` attenuates
  the right channel by 100 dB, `+10000` attenuates the left by
  100 dB, `0` leaves both at full volume, and at any other
  setting one channel stays full while the other is attenuated
  by the absolute value. The port applies exactly that law and
  stores the pan beside the gain; the shell gain itself carries
  no pan term.
- **Shipped-data survey.** A parser-independent sweep of the
  full-pack charts in this environment (515 `.ojn` files,
  2,590,956 note payloads, framing per
  `crates/o2jam-file/tests/ojn_bit26_sweep.rs`): the pan field
  is zero (centered default) on 2,573,791 payloads and nonzero
  on the rest (steps `1`/`2`/`3`/`4`/`5`/`6`/`7`/`9`/`10`/`11`/
  `12`/`13`/`14`/`15` all occur; step `8` never appears
  explicitly). Pan-stepped strikes therefore ship in the full
  pack, but no Wine capture was run here. Next step, exact:
  one owned-sink Playing capture of a chart with isolated
  pan-stepped strikes (for example `o2ma147.ojn` kind-7 payloads
  with raw word `0x000e000e`, pan step `14` = `+2250`), measuring
  per-strike left/right energy against centered strikes; the
  statics predict the left channel attenuated by `2250`
  hundredths of a decibel (factor about `0.075`).
- **Port (this lane).** `InSongMix::cue_pan_hundredths_db`
  (`crates/o2jam-shell/src/options.rs`) derives the pan value
  with the high-bank forcing; `cue_gain` now applies the same
  forcing to the volume step (a bit-26 cue ignored its payload
  volume field before this lane). `AudioBackend::
  play_key_panned` (`crates/o2jam-audio`) carries gain and pan
  as separate values: `pan_channel_gains` applies the law,
  `voice_frames_panned` converts per channel, `CpalBackend`
  mixes it at the playhead, and `SongMixer::add_voice_panned`
  is the offline twin. Both song pumps
  (`pump_sounds`, `pump_backing_sounds`) pass the pan beside
  the gain; UI effects and scene BGM keep the centered default.
  Guards: `cue_pan_reads_the_payload_pan_step_with_the_center_default`
  and `cue_gain_high_bank_forces_the_default_volume_step`
  (seams), `pan_stepped_strikes_reach_the_backend_beside_their_gain`
  (live chain: flagged chart load -> strikes / Playing paint
  -> pumps -> backend seam; the gain stays the volume term),
  `pan_channel_gains_follow_the_directsound_hundredths_law`,
  `panned_voice_frames_attenuate_only_the_opposite_channel`,
  `mixer_panned_voice_attenuates_only_the_opposite_channel`,
  and `null_backend_panned_key_counts_frames_like_play_key`
  (backend seams). The channel-slot mono-retrigger residual in
  `docs/audio-playing-cues-statics.md` is unchanged and stays
  OPEN there.

Verification for this wave: `cargo fmt --check` and
`cargo clippy --workspace --all-targets -- -D warnings` green;
`cargo test --workspace` exit 0 (4669 passed, 0 failed);
`scripts/accept-lane.sh --base main --mutation ...` exit 0
(`o2jam-audio` 55 passed, `o2jam-shell` 2296 passed, pin-audit
clean, 8 new `#[test]` functions). Run-red mutations
(`scripts/mutate.sh`, each exit 101, tree restored clean):

- Pan step `375 -> 374` in `cue_pan_hundredths_db`: the seam pin
  and the live-chain guard fail with `left: -2618 / right: -2625`.
- `TUTORIAL_OJM_BGM_RECORD 1 -> 2`: the swapped-record guard
  fails with `left: Some(2) / right: Some(1)`.
- High-bank volume-step forcing removed in `cue_gain`: the
  forcing pin fails (a bit-26 cue with volume step 8 no longer
  reads unity).
- Pan law denominator `2000 -> 1000` in `pan_channel_gains`:
  the law pin fails with `left: (1.0, 0.00237) / right: (1.0, 0.04869)`
  and the mixer pan guard fails with it.

## Rig captures 2026-12-12 (783596) — regression net only

One careful capture run per leg on this host (Wine 11.23, Memoryer
pid 808886); full record in `docs/captures/783596-rig-legs.md`.
The statics above stay the oracle; no spec claim moves on a capture.

- **OPEN-3 Tutorial:** swapped-copy capture confirms the slot rule
  at the page-2 boundary (post-page-2 audio matches the swapped-in
  slot-2 body at corr >0.99). The paired stopped-state
  `bank+0x134` reads stay OPEN (attach error 87 here; next step
  named in the capture note).
- **OPEN-6 pan:** two unattended `o2ma147` Playing captures contain
  no sounding pan strike (best slot-13 template corr 0.27/0.34,
  pre-song), consistent with NORMAL-mode miss silence. The pan law
  itself is unchanged (ported from statics); the wire-cue-timed
  press capture stays the next step (capture note Leg 2).
