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
| 1 | Paint census truth | **0** | closed: print and strict share one stage context and the generator rebuilds the guard first; the 6/10 reading was a stale shared-target rlib (landed `73702155`) |
| 2 | Paint ids by reason | 273 OPEN, **all classified** | N **0**: the four CONFERENCE/EVENT ids are staged from their pinned pump mounts (`docs/parked-dialog-mounts.md`); their two block-self ids stay B by design. P 106 and R 75 are runtime ink with a pinned painter, X 25 dead with proof (emblems 24, SYNC_DISPLAY), Z 40 spriteless by design, B 27 block-self. **C is 0** (landed `f82a78be`). No unclassified paint id remains | `docs/parity/paint-inventory.md` |
| 3 | Rig-dependent stories | 18 | thirty rescoped rows done (`rig-first-ten-statics.md`, `rig-second-ten-statics.md`): 6 ported, 14 already pinned, each with its guard. Next ten in the same file | `docs/parity/rig-rescope.md` |
| 4 | **Scene parity below the bar** | 1 scene | Room staged and guarded at **0.9831** (notice banner, rank cell, row-4 outline, level-7 record, caret-off; landed `30c525b8`), one step from the bar. Lane scene-room-final on the last three regions (#113 rest colour, web-served banner/rank glyphs, avatar raster). PAIRS holds **7 states all passing**. Add the row only at 0.99 | `docs/parity/scene-pairs.md` |
| 3 | Rig-dependent stories | 28 | twenty rescoped rows done (`rig-first-ten-statics.md`, `rig-second-ten-statics.md`): 6 ported, 14 already pinned, each with its guard. Next ten in the same file | `docs/parity/rig-rescope.md` |
| 4 | **Scene parity below the bar** | **0** | Room reached **0.9937**: inactive `0x1320` chrome rests on the bound `State_Room.ojs` sheet (#113 state dispatch at file `0xf6a30`), the notice head uses the exe's 72 CP949 bytes at VA `0x648490`, and the rank well prints the fallback literal. PAIRS holds **8 states all passing** (Room joined). Residual avatar/chat scenario differences stay OPEN with next steps in `docs/parity/room.md` | `docs/parity/scene-pairs.md` |
| 2 | Paint ids by reason | 273 OPEN | N 0 (CONFERENCE/EVENT staged from pinned mounts; their two block-self ids stay B by design); all 57 C rows settled: 56 became R with a pinned painter (the last six are KEYDOWN/3KEYDOWN, NOTEJAM/NOTEJAMNUM, NOTE_LNCOMBO; SYNC_DISPLAY became X with a whole-image negative sweep). P 106, X 25, R 75, Z 40, B 27 are classified; evidence and guards in `docs/playing-runtime-paint.md` | `docs/parity/paint-inventory.md` |
| 3 | Rig-dependent stories | 48 listed, 10 picked | `docs/parity/rig-rescope.md` holds 48 story lines (6 subsystems) with READ / GUARD / NET / NEXT; the 10 highest-value rows are dated below. No issue was closed or reopened |
| 4 | **Scene parity below the bar** | 2 scenes | gate metric. **music-select 0.9905 — in PAIRS** (one-member scenario, Rand cards, MUSELECT rest, team cursor gated; open: Korean chat rows and nameplate bytes absent from the scenario). **Waiting 0.9726 -> 0.9904 — in PAIRS** as waiting-master (free-pass badge, master star, exp table). item-shop cart 0.9848 (pose phase), **Room 0.9667 -> 0.9831**: the native companion now emits from `capture_all` and stages the frame's notice, rank, row outline and caret-off instant; the inactive chrome rest colour (#113), the remaining banner/rank glyphs and the avatar raster keep it below 0.99, so no PAIRS row was added. PAIRS stays 7 states, all passing | `docs/parity/scene-pairs.md` |
| 5 | `STATE_CHANNEL` scene | **0** | closed: the block header is `0x27 0X01` with a bare `BOUND` and no stem, the only full state block so; the exe skips the rect getter without a bind (`FUN_0048a620`), so its 31 ids carry reason Z by design. Citation: `docs/channel-fill.md`; read again on 2026-12-02 from `Interface1.opi` |
| 4 | **Scene parity below the bar** | 2 scenes | measured with the gate metric (blurred grayscale SSIM). **item-shop entry 0.7804 -> 0.9918** (landed), cart 0.5939 -> 0.9848 via a separate staged `shop-cart-native.png` (still below the bar: pose phase and font raster). **music-select 0.4089 -> 0.9520** (landed): the pinned frame is a Waiting room with the dialog closed, so the shot now caches the dialog art instead of opening it; open there: header digits, second member and badges, X2 and skill counts, chat rows, mini cards. Tutorial 0.9875 near the bar. Details in `docs/parity/musicselect-native-scene.md` and `docs/parity/scene-pairs.md` | `docs/parity/scene-pairs.md` |
| 5 | `STATE_CHANNEL` scene | 31 ids | spriteless block, reason Z; confirm once that the exe never gives it geometry (bare `BOUND` read on 2026-12-02) and close the row with that citation |

## Static-first picks from row 3 (2026-12-04)

Counts per row: EXE reads / seam guards / rig frames (regression net only).
`OPEN` means the read is named but not yet specced or ported.

| date | issue | subsystem | reads | guards | rig frames | state | next evidence |
|---|---|---|---:|---:|---:|---|---|
| 2026-12-04 | #1156 | Room | 1 | 1 | 2 | pinned | `FUN_00491af0` file `0x91af0`; guard `room_next_up_prints_the_exe_level_threshold_not_the_experience` |
| 2026-12-04 | #625 | Playing | 4 | 1 | 1 | OPEN | files `0x1714b0`/`0x176c3b`/`0x176c42`/`0x176646..0x17667a` → branch guard |
| 2026-12-04 | #647 | Playing | 2 | 1 | 2 | OPEN | files `0x176e60`/`0x176646..0x176709` → hold/tail table guard |
| 2026-12-04 | #645 | Playing | 2 | 1 | 2 | OPEN | files `0x16e660`/`0x16e7dd` → 4014 type-1 field guard |
| 2026-12-04 | #643 | Playing | 1 | 1 | 2 | OPEN | file `0x15fa20` xref → 4015 member-slot write guard |
| 2026-12-04 | #640 | Result | 1 | 1 | 2 | OPEN | files `0x15fc66`/`0x15fcc8`/`0x15fd11` → master 4018 row guard |
| 2026-12-04 | #641 | Result | 1 | 1 | 2 | OPEN | 4018 `+0x2142..+0x2168`, `+0x30` → peer row guard |
| 2026-12-04 | #605 | Loading | 1 | 1 | 1 | OPEN | file `0x1718b0` ev `66e60d16…` → chart-gate guard |
| 2026-12-04 | #611 | Loading | 1 | 1 | 2 | OPEN | state-10 key handler xref → back-edge guard |
| 2026-12-04 | #672 | Result | 1 | 1 | 1 | OPEN | 4018 row reader → peer caption guard |

Closed on 2026-12-02: interactive controls **0** unported; wire codecs **82 of
82** (54 pinned); scene exceptions **0** (`myroom` 0.9907); `STATE_PLAYING`
runtime half complete (24 dead, 19 runtime ink, 172 painted and guarded).

## Log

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
