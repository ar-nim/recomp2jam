# Parity backlog — the standing queue

This file is the single ordered list of what is not yet at exe parity. A row
leaves only when the EXE read, the port and a Guard that can fail on the thing
it names all exist, or when the row states the next evidence step.

Method: `docs/parity-method.md`. Denominators: `docs/parity/census.md` (1,302
controls), `docs/pins/control-census.md` (619 interactive),
`docs/pins/opcode-census.md` (82 wire ids), `docs/parity/coverage/*.md` (915
paint ids), `docs/playing-runtime-paint.md` (runtime ink).

## Execution rules (learned the hard way)

- One shared cargo target dir (`~/scratch/cargo-target-lanes`) and per-lane
  `--lib --bins` tests; the full suite runs **once per wave**. A landing takes
  ~30 s, not 50 minutes.
- A guard must be able to fail on the thing it names; prove it with
  `scripts/mutate.sh`, which restores with `git checkout`, touches and rebuilds.
- A port needs a caller that is not a test; `scripts/reachability-audit.py`
  fails on a new orphan.
- A quoted mutation is not proof until it runs; `scripts/t.sh` refuses a path
  that runs nothing.
- Generated docs are never hand-edited except a coverage file's reason cell.

## The queue

| # | surface | remaining | next action |
|---:|---|---:|---|
| 1 | Paint ids by reason | 273 OPEN, **P is 0** | N 0, **P 0** (102 had live painters and are now R naming their guards; 4 winner/challenger/arrow/gameover ids are X with creator+destructor proof). R 177, X 29, Z 40, B 27. Every remaining row is runtime ink with a painter, dead with proof, spriteless by design, or block-self. No unclassified id remains | `docs/parity/paint-inventory.md` |
| 2 | Rig-dependent stories | **0** | all 48 rescoped rows have a decompiled read, a port or an already-pinned guard, and one mutation proved per row: rows 1–30 in `rig-first-ten-statics.md`/`rig-second-ten-statics.md`/`rig-third-ten-statics.md`, rows 31–48 in `rig-final-statics.md`. Rows whose exe arm is still unproven stay explicitly OPEN there with their next evidence step | `docs/parity/rig-rescope.md` |
| 3 | `STATE_CHANNEL` | **0** | closed: spriteless by design (header `0x27 0X01`, bare `BOUND`, the only full state block so); reason Z with the opi citation | `docs/channel-fill.md` |
| 4 | Spec rows + interaction pool | **Census 2026-12-07:** spec trackers CLOSED: #287/#288/#289/#290/#294/#300/#301/#315 (+#299). Still open: #293 Playing 10 rows (all capture-gated), #750 Web 3 rows, #297/#298 on named evidence steps. **Interaction pool (#916):** 438 ids = 202 LIVE / 201 SEAM / 35 NONE (of the 35, ~33 are DEAD-verified: the exe never dispatches them, so nothing-happens IS parity). Waiting pool DONE (0 NONE). MYBAND + MyRoom 0x1520002F now VERIFIED DEAD by stopped-state reads; SETITEM_EX1/EX2 flipped LIVE (present at array slots 126..129). True gap left: MUSICINFO_CANCEL (friend store absent — capture-gated). 50 issues open. **#297/#298:** rows all ticked but ASSUMED/BLOCKED verdicts stay — Payment2 needs the billing session join (#944 class), Waiting join + Loading pixel signature are t240 OPEN arms; next evidence steps named in each. | closed: all **9** paired scenes pass the 0.99 bar — planet 0.9976, channel 0.9913, musicshop 0.9906, myroom 0.9911, music-select 0.9905, waiting-master 0.9905, itemshop-entry 0.9920, itemshop-cart 0.9921, room 0.9937 | `docs/parity/scene-pairs.md` |

| 5 | Rig stories blocked on #242 (owner) | 3 | #1152 and #1153 are RigKit pair-qualification stories gated on #242 (a live-seat pair qualification). The backlog rule says a row that cannot progress without the owner gets its exact question here: **does a second qualified live-seat pair exist, or should these stories be re-scoped to static-first with the rig run as a regression net?** Until answered they stay open with this note, not silently | #1152 #1153 #242 |

| 6 | Web surfaces | 2 done, rest open; story 9 request shape now pinned, Jamcard control statics read | `web-gameuser` pinned the music-shop URL and the four form keys (tier 0, guarded); `web-caller` added the Room-tab live caller and its tier-3 guard. `item-purchase-interop` pinned the item-purchase `payment_input.aspx?` POST body (`USER_INDEX_ID=` plus `tid`/`sid`/`aid` id+flag pairs), ported it and added a live purchase-reply guard; the runtime user-index string, bag flag source and `CStatePayment` vtable slot stay OPEN with hosts-redirect / stopped-state next steps. `favouritelist` is a **negative static result** (the page is not in the exe); #944 waits on a hosts-redirect capture. `gameUser_list.asp` full URL stays OPEN (hosts-redirect capture). The 15-URL page-content recovery (#944/#1149) is web research, not exe statics, and stays open with the audit's named next steps | `docs/web-request-shape.md` |

## Log

- 2026-12-09 (#916 Item Shop interaction pool, ninth wave, static-first): the three cart-add sheet buttons `0x82200002` (GEM), `0x82200003` (CASH) and `0x82200004` (CANCEL) move from `NONE` to `LIVE`; the last blocker was a missing feature, not evidence. Fresh REA read of the modal pump `FUN_00476330` (VA `0x476330`, file `0x76330`, `ev_9264052a…`) pins the mount trigger as a **two-step table** rather than a case number: the queued notice's type word minus one indexes the 100-byte case map at VA `0x477928` (`ev_08427f7b…`), whose value indexes the 4-byte case table at VA `0x4778b4` (`ev_ee51fc4d…`); type `0x11` maps to case **16** at VA `0x476d5c`, which allocates `0x184` bytes and calls the `CDShoppingBagAdd` constructor at VA `0x476d8e` (`ev_6f0dac4a…`). The eighth wave's "case 17" counted the notice type, not the case index; the case numbers do not follow address order (case 17 sits at VA `0x476bc7`). The pump dispatches only when the queued code differs from the mounted one at `manager + 0x178` (VA `0x4766a2`), so a second class-3 pick does not restack the sheet, and type `0x64` maps to case 27 at VA `0x47748f`, which drops the queued record and pops the top dialog. A fresh read of `FUN_0049c960`'s `(0x11, 0x18)` arm (`ev_13d4a69d…`) pins the two mode arms' order: mode 2 runs the gem-wallet gate (literal `0x64897c`) before the ten-record ceiling (literal `0x648940`), mode 3 runs only the ceiling, both then set `+0x8cd`, walk the kind-2 set components and call `FUN_0053ad10` with `'G'`/`'C'`; mode 0 matches neither and adds nothing. **Contradiction kept open:** the eighth wave's "a record whose selected-currency price is zero is not added" holds only in the helper's kind-1 arm — the kind-0 arm copies both catalog words and appends unconditionally. Port: `sheet_controls::shopping_bag_add` (button codes, modes, press resolver over the staged `Dialog_Shopping_Add.bnd` rects, the three text cell ids), `ShopState::pump_add_sheet` / `press_add_sheet`, the cart record's currency as an add-time field (`ShopCartEntry`, `CartRecord::from_good_in`), a paint arm for the sheet's figures and its three cells, and the session's per-frame pump call (`OnlineSession::paint` → `poll_wire` → `ScreenGame::pump_shop_add_sheet`). Four tier-3 guards boot to the Item Shop, page the browse list to a shipped class-3 row and press the staged sheet rects: `tier3_live_itemshop_class3_row_pick_mounts_the_add_sheet_from_boot`, `tier3_live_itemshop_add_sheet_gem_button_adds_a_gem_record_from_boot`, `tier3_live_itemshop_add_sheet_cash_button_adds_a_won_record_from_boot`, `tier3_live_itemshop_add_sheet_cancel_adds_nothing_from_boot`; each went RED under `scripts/mutate.sh` (pump call removed, gem→won, won→gem, cancel turned into an add) with the one named test matched and an assertion failure. `accept-lane.sh --base origin/main` green (o2jam-shell 2097, recomp2jam 1003, pin-audit clean, mutation red). Counts recomputed over all 438 rows after the final rebase: `438 / 194 / 200 / 44`. Full read: `docs/parity/itemshop-live-input-statics.md` §23-24. Note: `--arm hidden` fails the same three pre-existing no-data `shots` tests other lanes reproduced at base. No issue was edited, closed or commented.

- 2026-12-09 (#916 Music Shop interaction pool, fourth wave, static-first): the 12 Music Shop `NONE` rows resolved to 4 `DEAD`, 7 already guarded but never flipped, and one genuinely unguarded id. Fresh REA read: the search edit `0x1A30007B` has no dispatch case and no 32-bit literal anywhere in mapped memory (`ev_b9cfb806…`), because the object arrives from the `.bnd` bind path; the SEARCH case `0x1a20007c` loads it from state byte `+0x1ac` (`MOV ECX, [EDX + 0x1ac]` at VA `0x4c8c43`, file `0xc8c43`) and takes its text through `FUN_00517fb0` (VA `0x517fb0`, file `0x117fb0`; inline `+0x64` while the word at `+0x78` is below `0x10`), then compares it with the query at byte `+0x254` (`ev_0b03ec62…`, `ev_320ff138…`, `ev_bc93553a…`, `ev_4f3520ba…`). CASHFILLUP `0x1A200009` (case VA `0x4c82f7..0x4c832f`) asks `FUN_00556680(0)` on the global `0x76835c` and posts type `0x12` only on zero; the tier codes `0x1A201011..15` are bounded at VA `0x4c801b`, enter the arm at VA `0x4c9f8f`, and write `code - 0x1a201010` to byte `+0x538` at VA `0x4ca0a2` (`ev_683abb24…`, `ev_aecc73f7…`, `ev_1b9b8cd4…`). New tier-3 leg `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot` types through `route_raw_key`, checks the staged edit cell re-inks the draft over its hint, then checks the SEARCH press marks only `Alpha` and re-inks the first row wire-quiet; both mutations (char writer dropped; hint forced) went RED with `both typed letters must reach the staged search edit` and `the staged search edit must ink the typed draft over its hint`. Rows flipped to LIVE: `0x1A30007B`, `0x1A20007C`, `0x1A200009`, `0x1A201011..15`. **Contradiction kept open:** this read writes byte `+0x538`, which `docs/parity/coverage/music-shop.md` §Tier selector calls the rank-table selector and says the arm does not write; `+0x14e` there is the word index of the same byte, so one field carries two labels. OPEN: which code the object at `+0x1ac` carries, and whether the exe's edit needs focus. Quick gate and `accept-lane.sh --base origin/main` green; the hidden arm still fails the three pre-existing no-data `shots` tests (`has_native_companion`, `staging_attempt_never_breaks_the_walk`, `walk_covers_all_scenes_plus_solo_result`) that earlier lanes reproduced at base commits. Full read: `docs/parity/musicshop-live-input-statics.md`. No issue was edited, closed or commented.
- 2026-12-09 (#293 rows 20–22, static-first): fresh REA reads pin the 4015 handler `FUN_0055fa20` (VA `0x55fa20` / file `0x15fa20`, `ev_f5391cd3…`), the packet cursor `FUN_00555d20` (`ev_d4907dc6…`) and its three member setters (`ev_1365dfff…`). The handled Life/Jam selectors consume a `u16` value word before the eight place bytes, so an 11-byte frame can only carry an unhandled selector; the earlier 11-byte rank-exchange reading is corrected. Fresh 4014 read of `FUN_0056e170` (VA `0x56e170` / file `0x16e170`, `ev_8d12957…`, instruction ids `ev_ed670f12…`/`ev_b9b95133…`) pins Cool/Good-only sends gated on a nonzero scorer return and player count != 1. Fresh hold read of `FUN_00576540` (VA `0x576540` / file `0x176540`, `ev_9d2a8641…`) finds no team/player/member read: holds are seat-local. Ports: 4015 width routing and first-match rank seating in `o2jam-net`/`o2jam-shell`/`session`, and a jam-level rise gate in `OnlineSession::maybe_send_tick`. Guards `tier0_rank_exchange_rejects_a_handled_selector_without_its_value_word` (`left: Ok(RankExchange…rank: 1) / right: Err(InvalidField…)`), `tier2_4015_value_word_reaches_the_peer_jam_bar` (`left: Some(0) / right: Some(42)`), two jam-gate guards (`left: Jam / right: Life`) and `tier0_battle_hold_uses_the_exe_bit_masks_for_every_seat` (`left: 33554432 / right: 16777216`) all went RED under `scripts/mutate.sh`. Full read: `docs/parity/playing-battle-stats-hold-statics.md`. Rows stay unchecked: each verify clause needs a qualified two-client/live leg; the 4014 vtable body writer and the 4015 place-byte writer remain OPEN with stopped-state reads as the next step. No issue was edited, closed or commented.
- 2026-12-09 (#916 Waiting interaction pool, static-first): three inventory-NONE rows now have named guards and a fresh decompiled read. `FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`) accepts the inclusive first seat code `0x16015022` and `FUN_004b8b90` (VA `0x4b8b90`, file `0xb8b90`) subtracts that base, so slot 0 was wrongly dropped by our strict lower bound; `waiting_seat_index` is now inclusive. `FUN_004b9a10`/`0x4b9a60` (files `0xb9a10`/`0xb9a60`) pin parent `0x1602102a` with notify `0x13`/`0x14`, and `FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`) pins the master-gated map steps `-1`/`+1`. Fresh evidence `ev_777e2cb5655febab071cf74da248ce221d2bbb9dcb33ff77c10ad309596dea05` and `ev_ef0333c3955679df7c8ecda51d69be0746b54757cb7a2da50b1c0579a8633135`; full spec in `docs/parity/waiting-interaction-statics.md`. Guards `tier1_extend1_click_names_the_guest_seat_zero_whisper_target`, `tier1_waiting_chat_scroll_arrows_move_the_painted_rows` and `tier1_map_arrows_step_the_room_word_only_for_the_master` all assert painted output over a staged click and were mutation-proved red. Ready toggle and chat send already had live guards in the inventory and were left alone. Quick gate and `accept-lane.sh --base main` are green; the hidden arm still fails on three pre-existing no-data `shots` tests (`has_native_companion`, `staging_attempt_never_breaks_the_walk`, `walk_covers_all_scenes_plus_solo_result`), reproduced individually at base `6a8a23e5`. No issue was closed or commented.
- 2026-12-09 (#879 task-2 statics): static negative, no painter change.
  Fresh REA reads pin the 2028 row fill (`FUN_0055b230`, VA `0x55b230`,
  file `0x15b230`, `ev_759b16e0…`; instruction read `ev_901108e5…`):
  0x124-byte rows, self row, ten-blank fill on zero count, UI event
  `(0x12, 0x7ec, 0, 0)`. No Lanking paint path was found: every swept
  control code has zero literal refs across 5,251,072 initialized bytes,
  `0x7ec` has no consumer literal, the rank-vector xrefs stop at the
  handler and a Waiting clear, and the lone `//StateLanking` literal is
  a patch-section label in `FUN_00504a40`. Full spec with region-by-region
  staged-rect ownership and the sweep ids in `docs/parity/lanking-statics.md`.
  The mislabelled v3 pack still shows the Item Shop, so no SSIM or ink
  divergence can be claimed. No Rust was changed, so no guard or mutation
  is claimed; #879 stays OPEN for the rig re-capture half.
- 2026-12-08 (#294 first three unchecked stories, static-first): the Result
  rank-digit source is settled from `FUN_004c49a0` (VA `0x4c49a0`, file
  `0xc49a0`, `ev_0acf6f9248b775af178d341caed16672a8488d97e6fda53929625b4dbe76536b`)
  and the rank-ordered fill `FUN_004c3120` (VA `0x4c3120`, file `0xc3120`,
  `ev_50db704f71946264f2f81b402bbc9aa84203a3ed8aa33d4f7203cc29c9aa248e`).
  Eight 32-byte team buckets at `+0x10d34` sum record `+0x2158` + `+0x2160`;
  every other bucket with a total not greater removes one from the starting
  rank (ties share a place). Port: `result_member_ranks` in
  `result_records.rs`, wired from `ScreenGame::result_rank_rows`; three
  tier-0 guards plus the paint-at-x=91 guard, with two scripted-gateway
  Tier-2 guards re-pinned to the computed digits. Full read and story
  disposition in `docs/parity/result-rank-statics.md`. OPEN: the `+0x2130`
  member gate and rank-ordered row sequence (no staged 4043 `playing_state`),
  the joined-team↔4043-copy identity, and the two-client frame / replay cover
  capture named by stories 12/13/21. No ticket closed here.
- 2026-12-05 (#497 channel popup detection): static-first read of the notice
  gate — `FUN_0048e280` (VA `0x48e280`, file `0x8e280`) opens a modal through
  `FUN_00478c90` when `FUN_004f7a10` (VA `0x4f7a10`, file `0xf7a10`) reads `1`
  at receiver `+0x58`, and returns before the family index, redial, and
  message `0x1b`; batch `ev_1e9f6e90e155ef89432414b07049f45146a910e4a1e6608882d9846bd60aa964`.
  The rig query now requires the pinned OK face beside the blue body and
  zeroes its score when that face is absent, so a blue look-alike cannot
  license the OK click. Two deterministic Rust guards drive synthetic
  captured-notice and look-alike frames; both ran green with no SKIP line.
  Full spec, capture measurements, and the retro #490 incident mapping are in
  `docs/parity/channel-popup-detection.md`. The live `03EA`/`03EC` retry leg is
  unchanged; a live re-run stays OPEN with the owner's seat grant.
- 2026-12-09 (#750 stories 9/20/22, web-frame statics): fresh REA reads pin
  `FUN_0057de00` (VA `0x57de00`, file `0x17de00`) as the shared browser
  navigation arm: with a body it passes one `0x2011`-type body variant and a
  header variant holding the 50-byte literal at VA `0x64dd24` / file
  `0x24dd24` (`Content-Type: application/x-www-form-urlencoded\r\n`, sole
  xref `0x57df90`) through vtable `+0xd0`. No protocol or request-line literal
  is written on this arm; `HTTP/1.0` at VA `0x64bb90` belongs to
  `FUN_00501b80`. Port: `WebFormNavigation` in `crates/o2jam-net/src/shop.rs`,
  staged by the live Room MusicShop press and the 5001 purchase reply; two
  tier-0 guards and both live guards were extended and mutation-proved red.
  `FUN_004f4ac0` (VA `0x4f4ac0`, file `0xf4ac0`) maps controls `0x1e20200a/b`
  to the jamcard/coupon literals and sends message `0x9093` to handle
  `DAT_00791e68`; `FUN_004f4bd0` (VA `0x4f4bd0`) appends `USER_INDEX_ID=` from
  `Identifaction.ini` and selects by `DAT_0076fc5c`. Fresh byte sweeps found
  no `ajax_buy.php` or `ajax_id_check.php` literal in 5,251,072 initialized
  bytes. Full read in `docs/parity/web-frame-request-statics.md`. Story 9's
  exact request line stays OPEN for a hosts-redirect HTTP tap; story 20's
  payment2 control-to-native-check path stays OPEN with a qualified press
  frame as the next step; story 22 stays OPEN with the #944 recapture steps.
  No ticket closed here.
- 2026-12-08 (music-select control statics): fresh batch
  `ev_6ca02fe3…e5303a8f` re-read the sort arms (`FUN_0044e4d0`, VA
  `0x44e4d0`, file `0x4e4d0`) and CHECKALL (`FUN_0044ac50`, VA
  `0x44ac50`, file `0x4ac50`). The native CHECKALL port checked rows whose
  exe `+0x218` download flag is zero; it now gates the set arm on
  `song.installed`, and `tier1_check_all_marks_only_installed_result_rows`
  went red under `scripts/mutate.sh` (`extend(picks)` for
  `extend(installed_picks)`, exit 101) before restoring green. Full read in
  `docs/parity/music-select-control-statics.md`. Sort and the four random
  bit toggles matched the exe; the RANDOM ALL latch at `dialog+0x6e` stays
  OPEN with a focused switch-case instruction read as the next step. No
  issue was edited, closed or commented.
- 2026-12-08 (#315 three unchecked Messenger rows): static-first read
  of the Q&A opener, the Room friend-control builder and the BGM
  coexistence arms is in `docs/parity/messenger-open-statics.md`. Fresh
  decompiles `ev_c814a4e9…` (`FUN_0045f480` VA `0x45f480`/file
  `0x5f480`, `FUN_0045f190` VA `0x45f190`/file `0x5f190`), `ev_108d183e…`
  (`FUN_0057f5f0` VA `0x57f5f0`/file `0x17f5f0`, `FUN_00495710` VA
  `0x495710`/file `0x95710`) and `ev_daa69a56…` (three sheet openers
  plus `FUN_005a8b20`). The Q&A port now carries the exe's `0x32` deltas
  on both x and width (previously one scalar); tier-0 guard
  `tier0_qa_sheet_open_shifts_x_and_width_only_in_scene_two` and tier-3
  `tier3_live_qa_sheet_opens_with_the_exe_x_and_width_deltas_from_boot`
  pin them. New tier-3
  `tier3_live_room_messenger_sheet_keeps_the_host_scene_cue` covers M24
  with a contained null sink, a painted-sheet diff and an unchanged BGM
  call count; the existing
  `tier3_live_room_friend_sheet_carries_the_exe_trailing_flags` covers
  #1125. OPEN: scene-2 vs Playing wording, the Q&A URL content, the
  friend-sheet opener and page, and the owned-sink A/B (`N-AUDIO`).
- 2026-12-07 (#1125 Room friend-list sheet): the constructor pin
  (`FUN_0057f5f0` VA `0x57f5f0` / file `0x17f5f0`,
  `ev_b8a0bed98a19eb11ff6a69c3df8ec53338616cee1cc26a1c2b73f8b1`; builder
  `FUN_00495710` VA `0x495710` / file `0x95710`,
  `ev_b62e2c0bd60eb1f26551babcc1bd555d6c574f70a13eacb2eeceec6a471ac059`)
  now has a live-path guard:
  `tier3_live_room_friend_sheet_carries_the_exe_trailing_flags` boots through
  `boot_live_leg_with_prestaged_art`, enters Room by staged clicks, then mounts
  the sheet at the `ScreenGame::open_room_user_sheet` seam. It asserts the
  independent-literal flags `[1, 0, 0]`, vftable, page boundary and the whole
  builder shape, plus the tier-0 no-source well: bare before open, inked while
  mounted, bare again after close with the gift-on URL word refreshed. It
  passed with installed data and no SKIP line; mutation of the first flag from
  `1` to `0` in `ROOM_FRIEND_TRAILING_FLAGS` made it fail. The exe's opener and
  gift-byte source remain unpinned, so the sheet open is a named seam hand-off,
  not a player-triggered path; no `gamefine_main.asp` frame or wire capture is
  claimed (#405). Ticket not closed here.
- 2026-12-04 (#773 Waiting 4039): static-first read pins the wire handler
  `FUN_00559a10` (VA `0x559a10`, file `0x159a10`) as a two-byte read that
  posts `(0x12, 0xfc7, percentage, member)` with no seat or wire write.
  Both Waiting dispatchers (`FUN_004b0a50` normal, `FUN_004ab330` live)
  lack a `0xfc7` case and fall back to `FUN_004b6620` (VA `0x4b6620`,
  file `0xb6620`), whose arm writes the percentage at control `+0xa4` for
  control `0x16015022 + member`. The 4037 handler writes seat `+0x217c`
  through `FUN_00541460` and never touches `+0xa4`. Full read with
  evidence ids in `docs/parity/waiting-4039-statics.md`, plus rows in
  `docs/parity/coverage/waiting.md` and the `4039` row of
  `docs/pins/opcode-census.md`. Guards
  `download_progress_changed_reads_percentage_then_member` and
  `ready_state_clears_the_seats_download_progress_and_opens_start` both
  ran red under `scripts/mutate.sh` (exit 101; codec order
  `left: [5, 42] / right: [42, 5]`, Ready clear
  `left: Some(42) / right: None`) and were restored clean. No production
  change was needed: the codec and the mirror clear already implement the
  pinned behavior. OPEN: the paint consumer of control `+0xa4` (next step:
  read the resolved control class's draw method or watch that word in
  stopped state across one 4039 frame), and the exe's 4037 clear (the
  mirror clear is a client rule from the matched-wire capture, not an
  exe-static port). #773 itself stays OPEN for senior disposition and the
  separate #559 A/B.
- 2026-12-06 (#423 MyRoom master/guest): static negative like #396. The
  master byte `DAT_0077cd30` has no xref in VA `0x4a3730..0x4a998c`
  (MyRoom entry through `FUN_004a9890`'s body end); its first later site
  is `0x4aad7a`, Waiting. The gender byte `DAT_0077cd28` has none there
  either. Entry `FUN_004a3730` stages the player record `DAT_0077cd00`
  into `0x15700012` without a role arm. Selection splits across
  `FUN_004a3ee0` (bag cell -> `DAT_0077ccc0`, sound `0x18`, no wire) and
  `FUN_004a49f0` (5004 with derived slot and the same global bag index);
  neither reads a role byte. Evidence:
  `ev_239c3521…`, `ev_0ba2364e…`, `ev_499c0df0…`, `ev_a91d2baf…`,
  `ev_96564b19…`, full read in `docs/parity/myroom-master-role.md`.
  New guard
  `shots::tests::myroom_walk_keeps_one_face_and_selection_for_master_and_guest_roles`
  compares both seats' entry, STATUS and picked frames; it passes with
  data and no SKIP line. No production fix: #423 reduces to the already
  gated `myroom` pair at 0.9907 plus that two-seat guard. OPEN: which
  native gesture reaches the two vtable dispatchers and the writer of
  `state+0xa4` (next step: stopped-state vtable read plus a paired
  input-log capture); no qualified master-session exe frame exists, a
  regression-net gap only. Ticket not closed here.
- 2026-12-07 (#528 Music Shop SEARCH / CASHFILLUP statics): both press
  arms are pinned from `FUN_004c7f70` (`VA 0x4c7f70`, file `0xc7f70`):
  `0x1a20007c` filters the local 0x1b4-stride catalog with two pinned
  notices and sends no wire; the `mids/nid/hid/wid` body builder is
  called at scene entry (`VA 0x4c6dc4`) and from the `0xf`/DOWN_CANCEL
  message arm (`VA 0x4cb012`), never from SEARCH. `0x1a200009` calls
  `FUN_00556680(0)` (`VA 0x4c830b`) and posts UI-event type `0x12`
  only on a zero return (a code-0 web entry was claimed), after which
  `FUN_005a5190` routes to `FUN_0045e450` and `FUN_0045e010` opens one
  of five `cash_bill` hosts with `USER_INDEX_ID=`. Port stages that
  request shape; `payment_input.aspx` is the separate purchase arm.
  Full read in `docs/musicshop-search-cashfillup-statics.md`;
  evidence `ev_730735812d14d3c1a63a0ac27f9d35ba91ebcc6f3782fa943f346a9a3ce5c8ce`,
  `ev_cf0bba844f328bb533b0d4150de0e675a6bf2d769e979528f6462c1f1db25ab4`,
  `ev_aee4b8c73755568b593f82b6eba01ac75b7eb32409f5508ff8fda4cf02260591`.
  OPEN: code-0 registry producer, runtime host selector and user-index
  string, exe's id-`0x12` copy; next steps are a stopped-state read and
  a hosts-redirect press capture. Ticket not closed by this lane.
- 2026-12-07 (#401 master/guest Music Shop): static negative, sibling of
  #396. `FUN_004c6d70` (VA `0x4c6d70`, file `0xc6d70`) stages one
  `State_MShop.bnd` sheet, reads only the song vector `DAT_0077a868`
  and sends no role word; all 50 xrefs to the master byte
  `DAT_0077cd30` fall outside the shop writer range
  `0x4c6d70..0x4d6890` (nearest: Result `FUN_004c47a0` at `0x4c4835`,
  Loading send wrapper `FUN_004dd460` at `0x4dd575`). Evidence:
  `ev_767d75e2…`, `ev_79d0e709…`, `ev_10ffa56a…`. No master-only
  sheet, catalog, rank vector or TOP100 arm exists, so the story
  reduces to the gated `musicshop` pair at 0.9906. New guard
  `shots::tests::musicshop_walk_keeps_one_board_for_master_and_guest_roles`
  compares master and guest native shop frames from the same boot
  walk. Full read in `docs/parity/musicshop-master-role.md`. No
  production fix was needed; no ticket closed.
- 2026-12-06 (#467/#469 gift/BACK statics): the 7.55 control arms are
  pinned from `FUN_004f3d60` (Payment EXIT, mode `2` sends `0x1392`;
  mode `0` sends `0x1392` at classification `1` and `0x1388` at `0`/`3`),
  `FUN_004f5150` (Payment2 EXIT, `0x13a1` with zero data) and
  `FUN_004f4330` (entry-time `0x1d100001` presence cue, not a press).
  `0x1e100001` has zero image matches, and the hub's state-`0xd`
  action is a web rebuild. The separate gift page is the mode-2
  builder path: `FUN_0049d560` writes global `2`, and `FUN_004f38b0`
  selects the literal at VA `0x64b638`; `FUN_004f4bd0` is jamcard/
  coupon, not gift. Ports and three mutation-red guards live in
  `docs/parity/coverage/payment.md`; full read in
  `docs/payment-back-gift-statics.md`. OPEN: qualified BACK/EXIT and
  gift mount frames, and the `CDPayment` vtable `+0x5c` sink; next
  step is one qualified pack each with host hash, input log and wire
  tap. Neither ticket is closed here.
- 2026-12-04 (#396 master/guest Item Shop): static negative. `FUN_004ae350` (VA `0x4ae350`, file `0xae350`) tests the master byte `DAT_0077cd30` only for Waiting START/READY; shop open `FUN_004984d0` (VA `0x4984d0`, file `0x984d0`) reads the separate gender byte `DAT_0077cd28`, and none of the 50 xrefs to the master byte falls in the shop writer range `0x4984d0..0x4a2f60` (`ev_aa74bced…`, `ev_0c747ec3…`, `ev_67d6011b…`). No master-only board/price/cart/wallet delta exists, so #178 story 31 reduces to the gated `itemshop-entry` pair at 0.9920. New guard `shots::tests::itemshop_walk_keeps_one_board_for_master_and_guest_roles` compares both seats' native shop frames and went red (exit 101) when `visit_side` gained a guest refusal. Full read in `docs/parity/itemshop-master-role.md`. Quick gate and `accept-lane.sh --base main` green; the hidden arm still has three pre-existing no-data shot failures reproduced on base `b3efe4ca`.
- 2026-12-06 (#611 loading X/back): the window-close arm is settled
  statically. `FUN_005a5190` (VA `0x5a5190`, file `0x1a5190`) routes
  SC_CLOSE `0xf060` to `FUN_005a5600` (VA `0x5a5600`, file `0x1a5600`),
  which refuses quit captions for scene ids 7 and 10; Loading is scene
  10 (`FUN_00477990` case 10 -> `FUN_004e47a0` stores the id at state
  `+0x10`; `FUN_00478a00` reads it). So window X posts no dialog, sends
  no leave, and does not exit. Port: `exe_scene_close_disposition(scene_id)`
  in `crates/o2jam-shell/src/window.rs`, called by the winit
  `CloseRequested` arm; Tier 1 guard
  `tier1_loading_window_close_is_ignored_by_the_exe_scene_gate`. The
  canvas `Playing_Exit` control (`0x1b200001` -> command `0x67` ->
  4021/3005/popup) is specced in `docs/parity/loading-xback.md`, but its
  hit test over the Loading cover stays OPEN with a click-plus-wire
  frame as the next step. The key/back 3005 arm keeps its existing
  live guard. No ticket closed.
- 2026-12-04 (#601 4048/4049 rounds): static-first read pins the chain from the 4047-ready echo (`FUN_00563d90`, file `0x163d90`) through the mode-4 0xFD0 arm (`FUN_004eae40`, file `0xeae40`), the 20-byte send arm (case `0xfd0` of `FUN_004dd460`, file `0xde1f7`), the 4049 answer arm (`FUN_00563db0`, file `0x163db0`) and the index/average helpers (`0x186600`/`0x186590`). The compare literal `0xa` and P3 wire `574443b9…` give eleven C2S probes with only the last flagged. Port: `LatencyProbe` codec, `LatencyRounds` in `session.rs`, guards `rounds_after_4013_send_eleven_probes_and_flag_only_the_last_one` (tier 0), `eleven_4048_probes_after_the_local_4013_carry_the_final_flag` (tier 2) and `live_tier3_eleven_4048_rounds_follow_the_boot_4013_handoff` (tier 3, verified with install-root present). Two mutations went red: `LAST_ROUND 10→9` and the flag word `u32::from(self.round == LAST_ROUND)→0`. OPEN: the exe's extra 0xFD0 post after the eleventh answer does not appear as a twelfth C2S in P3 (suppression site not pinned), the relay-echo arm is not wired on the client, and the averaged word's runtime consumer in wall pacing is not ported. Full read in `docs/latency-rounds-statics.md`.
- 2026-12-04 (#877 itemshop entry): the 0.671 legacy pair diverged in four
  cells: goods grid 0.4247, price bands 0.5416, cart icon strip 0.8834 and
  tab highlight row 0.8844 (structural, gate measure), plus the shop-master
  pane 0.5270. A fresh `recomp2jam shots` frame against the same USABLE v3
  exe frame measures 0.9920 whole and 0.9918/0.9898/0.9999/0.9998 in those
  regions. Each region's exe writer and staged geometry are pinned in
  `docs/parity/itemshop-entry-pair.md` with this lane's REA batch ids
  `ev_0b29ba41…` and `ev_be9c750…`. The entry joined `PAIRS`; the Python
  pair guard `test_itemshop_entry_pair_uses_the_native_named_shot` fails if
  the row is dropped; the live walk guard
  `itemshop_entry_pair_names_the_native_walk_shot` and the tab-strip guard
  were both mutation-proved red with `scripts/mutate.sh` (exit 101). OPEN:
  per-card blit offsets have no exe literal, the
  data→goods category join is inferred, the gem-price source is unpinned.
- 2026-12-06 (#1151 row 24, web-request-contract): the `gameUser_list.asp` name is a page *identity* the exe never builds. The literal at `file 0x24df20` has exactly one occurrence in the image and only two code references, the 47-byte comparators `FUN_0057f690` (friend list) and `FUN_00580d70` (music shop), which run the case-sensitive substring helper `FUN_005f7310` over a *navigation address* and set control word `+0x1020`. The sibling comparator `FUN_0057f4e0` does the same for the exact `billing/imsi/buttons.asp` literal, which shows the pattern. The completion arm `FUN_0057f6c0` (VA `0x57f6c0`) then clears the flags and calls `FUN_0057fd60` → `FUN_0057fc50`, which invokes the page's own script `ReloadConnUserList` (`file 0x24df5c`), then posts notify `0x12`/`0x1bbd`; the separate `+0x101c` flag selects the `CTuser_*` script injector plus the `EventBridge` install in `FUN_0057fe10`. So the full URL comes from the server and stays OPEN for a #944 hosts-redirect capture. The exe *does* build the Room friend-list line: `FUN_00495710` = `http://game1.o2jam.com/gamefind_new/gamefine_main.asp?USER_INDEX_ID=` (`file 0x248398`) + the account index text + `&GiftOn=F|T` (`files 0x24837c`/`0x248388`, chosen by gift-record count over the `0x24` stride), with no form body. The long-OPEN value at VA `0x7689c3` is pinned: a zero-filled buffer the auth-blob parser `FUN_005aa8b0` (VA `0x5aa8b0`) fills with reply field `5` via the string copy `FUN_005f27f0`, i.e. the same `user_index_id` that `AuthParameters` decodes. The music-shop body read is corrected too: the four lists are one `if`/`else if` chain (`mids` then `nid` then `hid` then `wid`), not four independent tests. Port `crates/o2jam-net/src/web_pages.rs`; guards `web_pages::tests::room_roster_request_names_the_exe_page_and_account_index_tier0`, `room_roster_gift_arm_follows_the_exe_record_count_tier0`, `game_user_list_page_identity_is_a_case_sensitive_substring_test_tier0`, all mutation-proved red (exit 101, assertion failures). Contract table in `docs/web-request-contract.md`; `scripts/accept-lane.sh --base origin/main` exits 0. OPEN: the page's host/path/query, the record flag meanings, the `DAT_00779530` and gift container producers, and the writer of `+0x101c`.
- 2026-12-06 (#888 earn-packet statics): the relay earn arm is pinned from the exe, not a replay. `CRelayServerInfoMsg` handler `FUN_0058de60` routes frame id 5 to `FUN_0058e2d0` (VA `0x58e2d0`, file `0x18e2d0`); `FUN_004ea3e0` fills a 0x44-byte stat block from the 62-byte op-5 body with u16/u32 readers at `0x4eb550`/`0x4eb510`/`0x4eb570`. The five setter-fed words sit at block `+0x2a`/`+0x34`/`+0x38`/`+0x3c`/`+0x40` (body `0x26`/`0x30`/`0x32`/`0x36`/`0x3a`; the block pads two bytes at `+0x36`), written through setters `0x540790`/`0x5407b0`/`0x540890`/`0x540870`/`0x540810`; mode `2`, role `1` targets the self-member object `0x77cd00` that 5029's gem/cash pair also updates (handler VA `0x563900`). Evidence ids: `ev_233583726ed6f5f1429a7284c6efb04d9a107b7c54304884f7050c59d44052bf`, `ev_3871933d77f241c0ed97453859101f990b03a458d358b1fd59e18f9cfeb65383`, `ev_0d6f8718e351e5a9ef5cc50a27b1db8c0ee17a7b05f12d864cd83ff4ebddf5a8`, `ev_16146702f92c77733f4726f0f7cd87aee438cf0bafca787f6e361fc01bbea45b`. Full read in `docs/earn-packet-statics.md`; `docs/parity/shop.md` Gameplay now reads PASS for the static layout plus the Tier 3 5029 paint guard. OPEN: a live Memoryer earn replay (regression only), the runtime selector for mode `0x77ee84`, and any Rust relay receive path (none claimed).
- 2026-12-06 (#1136 purchase-interop): the item-purchase web arm is pinned from confirm to navigation. `FUN_0049d560` case `0x1398` selects payment mode `0` at VA `0x49dd9b`; `FUN_004f3590` calls the body builder `FUN_004f38b0` (VA `0x4f3825`) and the host arm `FUN_004f3b30` (VA `0x4f3830`). The builder writes `http://game1.o2jam.com/np/billing/payment/payment_input.aspx?` at VA `0x64b670`, then `USER_INDEX_ID=` and bag pairs into a separate POST body string. `FUN_0053d340` renders `&tidN`/`&tflagN`, `&sidN`/`&sflagN`, `&aidN`/`&aflagN`, in that group order. Port: `ItemPurchaseWebRequest` in `crates/o2jam-net/src/shop.rs`, staged by `ScreenGame::apply_shop_purchase_reply`; tier-0 key/order guards and tier-3 `live_item_shop_purchase_reply_stages_the_exe_web_request_shape`. OPEN: the runtime value at VA `0x7689c3`, the flag-byte source, the `CStatePayment` vtable slot, and a captured HTTP request line; next steps are the hosts-redirect/wire capture and a stopped-state vtable read.
- 2026-12-05 (#944 favouritelist lane, negative result): no `favouritelist.asp` literal, builder or parameter set exists in the pinned 7.55 exe. The case-insensitive string search and byte sweeps for `favouritelist`/`favoritelist` found zero matches over 5,251,072 initialized bytes; nine `.asp` names and all nine `FUN_0057dac0` callers contain no such page. The nearest list-shaped arm is the Room friend list at `FUN_00495710` (VA `0x495710`, file `0x95710`), whose `gamefine_main.asp` prefix, middle runtime buffer at VA `0x7689c3` and `GiftOn` suffix are a different surface. No request shape was ported, so no guard or mutation is claimed. Full read, evidence ids and hosts-redirect next step in `docs/web-favouritelist.md`.
- 2026-12-05 (#1151 web-caller): the exe's music-shop body builder is called from scene entry `FUN_004c6d70` (VA `0x4c6d70`, file `0xc6d70`, call at VA `0x4c6dc4`) and from control case `0xf` in `FUN_004caa20` (VA `0x4caa20`, call at VA `0x4cb012`); `FUN_004d2ff0` passes the pinned URL and body to `FUN_0057dac0`. No static caller of `FUN_004d2ff0` resolves, so the vtable site stays OPEN. Port: `ScreenGame::stage_music_shop_web_request` on the Room MusicShop press builds `MusicShopWebRequest` from the current cart selection; tier-3 guard `live_music_shop_room_press_builds_the_exe_web_request_from_the_selection` names the boot chain. Full read in `docs/web-request-shape.md`.
- 2026-12-04 (#1151 web-gameuser): the music-shop full URL is `http://game1.o2jam.com/gamemusic/gamemusic.asp` (VA `0x64a9e8`, file `0x24a9e8`), with `mids`/`nid`/`hid`/`wid` in a form POST body, not a URL query (`FUN_004d2ff0`/`0x4d3170`/`0x57de00`; `ev_9e6e6b56…`, `ev_03a56736…`, `ev_0510bdcf…`). The port and tier-0 guards are in `crates/o2jam-net/src/shop.rs`; spec in `docs/web-request-shape.md`. `gameUser_list.asp` still has no exe builder: only the suffix test is pinned, so its full URL stays OPEN with a hosts-redirect capture as the next step.
- 2026-12-04: the 106 reason-P rows are settled from the static seat-painter read (`ev_bc892c36…`, Ghidra 12.2): 102 already had live painters, so their generated reasons now say R with guard names; four verdict/arrow ids are X with creator-and-destructor proof in `docs/playing-runtime-paint.md`. The regenerated inventory reads P 0 / R 177 / X 29 / Z 40 / B 27, both generators pass `--check`, and the chat-bubble frame guard went red under `scripts/mutate.sh`. Four stopped-state watches stay OPEN as the next evidence step.
- 2026-12-04: Room joined PAIRS at 0.9937. The state dispatcher at file
  `0xf6a30` leaves inactive `0x1320` chrome unmounted, so the bound
  `State_Room.ojs` sheet supplies its rest pixels (all eighteen measured
  rects match within one level); the exe literal at VA `0x648490` pins
  the banner bytes and the rank well prints the fallback. Three guards
  were red-proved and the reachability audit reported 0 new orphans.
- 2026-12-04: Room's native shot was restored to the production walk and its pinned-frame scenario staged (notice, rank cell, transient outline, caret-off phase); gate SSIM 0.9667 -> 0.9831. The rest-dim mechanism stays OPEN (#113), so Room remains outside PAIRS. Four shot guards and the rank-format pin were mutation-proved.
- 2026-12-02: interactive 412 uncertain -> 0; paint counts ink (579 inking);
  wire closed; Playing runtime closed (#1215 #1216 #1217); the channel mode press
  dials the exe host/port; the close gate checks chain symbols (#1211); the
  screening table is generated; the reachability audit and the
  pin-owns-its-value check are in the gate (#1213 #1214); landings 30 s.
Generated from `docs/parity/coverage/*.md` at base `af0146ce` (before this lane).
Only one scene carries these reasons; every other coverage file is `Z`/`B` only:

| scene | `N` parked dialog | `P` runtime ink | detail |
|---|---:|---:|---|
| dialogs | 0 | 0 | CONFERENCE/EVENT staged on 2026-12-04; their block-self ids stay `B` |
| playing | 0 | 205 | 186 `Runtime:` + 19 `Pinned:`; all inside `STATE_PLAYING`, owned by row 1 |
| all others | 0 | 0 | `channel` 31 `Z`, `planet` 12 `B`, rest `B`/`Z` |

### Largest non-Playing family: `DIALOG_MUSICINFO` (`N`, 20 ids)

Done in this lane: the rect source is `Dialog_MusicInfo.bnd`, staged on
the live boot into a parked slot; the generated census now reads 21
declared / 20 resolved / 1 OPEN (block-self only). Guards:
`music_info_sheet_stages_inking_rects_from_its_bind` (staging) and
`live_boot_stages_everything_paint_and_dispatch_consume` (live chain to
the parked slot). The exe read is in `docs/music-info-sheet.md`.

Still OPEN (`N-MOUNT`): the mount trigger is a **messenger action** —
`FUN_00476330` (file `0x76330`) dispatches message type `0x17` to ctor
`FUN_0045c480` and writer `FUN_0045c560`; emitters are the messenger popup
case `0x8a200006` (file `0x73280`) and the friend-list arm (file `0x429c0`).
Our client has no messenger popup host and posts no type-`0x17` message.
Next evidence step: pin one qualified frame with the popup open and action
05 pressed, name its host and friend record, then wire that press from
boot into the staged rect. No player-visible `DIALOG_MUSICINFO` frame is
claimed until then.

### Next non-Playing family: `DIALOG_GIFTVIEW` (`N`, 15 ids)

Done in this lane: the exe mount is a 5018 answer (`FUN_00490950`,
file `0x90950`) that posts scene type `0xc` when the `0x168`-stride gift
run is non-empty; the pump at file `0x76330` constructs `CDGiftView` and
calls its `+0x68` show arm. The block's `Dialog_GiftView.bnd` rects are
staged at boot and the generated census reads 16 declared / 15 resolved /
1 OPEN (block-self only). The exe read is in `docs/gift-view-sheet.md`.
Guards: `gift_view_sheet_stages_inking_rects_from_its_bind` (staging)
and `live_boot_stages_everything_paint_and_dispatch_consume` (live chain
to the parked slot).

Still OPEN (`N-MOUNT`): our client has no 5018 answer that opens the
sheet, and no qualified 7.55 frame names the host. Next evidence step:
pin one frame with the gift list, name its host and rows, then wire that
answer from boot through the staged slot and connect the four chrome
arms. No player-visible `DIALOG_GIFTVIEW` frame is claimed until then.

## Standing rules for every row

- A guard must be able to fail on the thing it names. Prove it with
  `scripts/mutate.sh`, which restores, touches and rebuilds.
- A port needs a caller that is not a test. If nothing reaches it, say so and
  mark the row OPEN with the next evidence step.
- A quoted mutation command is not proof until it runs: three lanes this week
  quoted commands that could not reproduce (duplicated `--from`, a non-compiling
  `--to`, a wrong test path). `scripts/t.sh` refuses a path that runs nothing.
- Generated docs are never hand-edited: `docs/pins/control-screening.md`,
  `docs/parity/coverage/*.md`. Change the source (TSV or staging) and regenerate.
- The generator's print pass and the strict guard share one rebuilt
  guard binary and one `census_stage_context()`. A stale shared-target
  artefact must not write a ledger the strict pass rejects.

## Log

- 2026-12-04: the paint-census disagreement was a stale rlib in the
  shared cargo target dir, not a second census context. A print run made
  with another lane's emotion/skill-info staging compiled reported 7/6
  and 11/10; this base's strict guard saw no stage call and rejected
  `IDC_BACK_EMOTION`. `DIALOG_TABLE` has no row for either block and no
  parked stage target stages them, so 7/0 and 11/0 are the truth here.
  The generator now rebuilds from this checkout; print and strict use
  `census_stage_context()`. The other lane's bind staging and both
  `N-MOUNT` inputs stay OPEN until they land with non-test callers.

- 2026-12-03: the 15 `N` ids of `DIALOG_GIFTVIEW` now resolve from its
  `.bnd`; the static mount is a 5018 scene type-`0xc` message
  (`docs/gift-view-sheet.md`). The wire-to-sheet mount stays OPEN.
- 2026-12-03: row 3 closed — `FUN_004441f0` (file `0x441f0`) writes rank and raw date into the `0x238` row, `FUN_00479f90` (file `0x79f90`) files the table-1 group into catalog `+0x148`, and `FUN_0043cda0`/`FUN_0043ce30`/`FUN_004515a0` consume them. Ports: `stage_result_rank`, `select_rows_newest`, `select_new_row_matches`; three mutated guards went red. The shipped trailer never stamps dates, so that source stays OPEN with a qualified nonzero-date frame as the next step.
- 2026-12-03: row 5 closed — MyRoom's divergent region was the avatar portrait
  `0x15700012`, pixels `(101,153)-(143,270)`; the EXE always stages a figure
  there, so the shot now stacks the naked default kit. Structural 0.9889 →
  0.9907; the `KNOWN_FAIL` entry is gone (#1198).
- 2026-12-03: the 19 gauge/combo staging rows are runtime ink, not missing placements: `FUN_004e21c0` writes life digits from `+0x6d0`, `FUN_0049f620` computes `0x1401d088 + slot`, and no `.bnd` rect exists (decompile batch ev_4a50fd5c290fc44b1623def21d3897e7d0a78680249392c15c36e344b6e35c62). Their census reasons are now R, the staged counts stay 232/17/215, and `playing_runtime_ink_ids_are_unstaged_and_labelled_runtime_ink` fails if a rect appears.
- 2026-12-04: the last four N ids closed by static mount reads, not a negative sweep: `FUN_00476330` (file `0x76330`) cases `0x13`/`0x14` construct `CDEvent`/`CDConference`, and Room's `FUN_0048fd20` (file `0x8fd20`) posts both types. Both binds stage through `PARKED_DIALOG_TABLE`; two block-self ids stay B. N is 0; the generated inventory reads 273 OPEN rows.
- 2026-12-02: interactive residual 412 uncertain -> 3; paint axis counts ink
  (579 inking, 336 OPEN); wire 76 of 82 codec'd, 48 pinned; Playing wave 1
  pinned 92 of 203 reason-P ids; channel mode press now dials the exe host/port;
  close gate checks chain symbols; screening table generated.

- 2026-12-04 (#530 slot-filter static negative): both 7.55 MyRoom input
  arms are settled from the decompiled exe, not a rig guess. `FUN_004a3ee0`
  (VA `0x4a3ee0`, file `0xa3ee0`, EV
  `ev_87fc0d4d6927aefa4047b8d9095f83d87dba573cdd365a7c9fc15291bf14f214`)
  switches on the full control code and has no case in `0x15200005..0F`;
  the second arm `FUN_004a4c50` (VA `0x4a4c50`, file `0xa4c50`, EV
  `ev_2e144bc8d7d97f71e5903579834c2fe34a4902709c203fc77dda8496aa4a5db9`)
  switches on low codes `4/0x23/0x24/0x25/0x26/0x6d` only. The bag refresh
  `FUN_004a7490` (VA `0x4a7490`, file `0xa7490`, EV
  `ev_543f9040c3a9e6fbdbca65d41d856aad4c0257c076e64c0e02f3143fa22807a5`)
  indexes the inventory run by `state+0x354*10 + cell` and reads no slot,
  sort or page-reset input. So a slot press filters nothing; the ticket's
  premise is unsupported. Port: no filter was added; the live default keeps
  the cursor-only arm. New Tier 3 guard
  `tier3_live_myroom_slot_press_leaves_the_bag_rows_painted` boots through
  `connect::connect_and_login_with_transport` and pointer clicks, paints a
  picked cell, presses `MYROOM_SLOT_FIRST_CODE + 1`, and asserts the same
  pixels and no new wire frame. Mutation of `MyRoomState::record_slot_press`
  to clear the bag cell went red (exit 101, `left: None / right: Some(0)`),
  with no SKIP line; restored guard green. `docs/myroom.md` OPEN 1 and
  `docs/parity/coverage/myroom.md` carry the static read. #530 stays OPEN
  for senior disposition: close as a static negative or retarget the
  equip-target join. Nothing was pushed, merged or commented.

- 2026-12-06 (#750 row 9, remaining web request lines, static only): every
  page literal the exe can hand the browser is now specced with its builder,
  its join and its method. The correction that runs through the tables: five
  arms (five cash-charge hosts, bingo, 1:1 Q&A, payment, gift) put
  `USER_INDEX_ID=` and its value in the **form body** and leave the literal's
  own trailing `?` as an empty query, because they pass a non-empty second
  navigation string to `FUN_0057de00`; the Room roster, coupon, Jamcard and
  armed event-ticket arms put their values in the URL; the hot-time arm
  carries no parameter at all. Cash-charge host selection is pinned to the
  auth publisher word, and the `&title=` source is the selected shop record's
  `+0x6c` field. Port: `PageRequest`, `EventPage::request` and
  `billing_page_request` in `crates/o2jam-net/src/web_pages.rs`;
  `wallet::BillingWebPage::url` is deleted because it claimed a query for the
  three body arms. Guards: `event_pages_join_the_index_the_way_each_exe_arm_does_tier0`,
  `billing_page_request_splits_url_and_body_where_the_exe_splits_them_tier0`,
  the extended `result_event_selector_names_only_the_pinned_notice_pages`,
  and the tier-3 rebuild legs, which now assert target and body. Three
  mutations were run and quoted red (exit 101). Still OPEN: the byte-level
  request line (browser-written), page bodies for all but the coupon page,
  the two Result selector writers, and the bag container's producer.
