# Parity backlog — the standing queue

This file is the single ordered list of what is not yet at exe parity. It is
kept current as work lands, so progress never depends on anyone remembering a
playtest finding. A row leaves only when the EXE read, the port and a Guard that
can fail on the thing it names all exist, or when the row states the next
evidence step.

Method: `docs/parity-method.md`. Denominators: `docs/parity/census.md` (1,302
controls), `docs/pins/control-census.md` (619 interactive), `docs/pins/opcode-census.md`
(82 wire ids), `docs/parity/coverage/*.md` (915 paint ids), `docs/playing-runtime-paint.md`
(runtime ink).

## Order of attack

Work the top row first. A wave is up to four lanes; every lane is verified
before it lands (cited arm read by the integrator, guard run, one mutation run).

| # | surface | remaining | next action | tracking |
|---:|---|---:|---|---|
| 1 | `STATE_PLAYING` OPEN paint rows | 215 counted, runtime half **complete** | every family accounted for (#1215 #1216 #1217 closed 2026-12-02): 24 dead (X), 19 runtime ink (R), 172 painted and guarded (chrome 54, jam 24, OHM 16, gauge 9, combo 8, click/rings/beams 21, popups/captions 8, plus bubbles). The 215 stays in the generated count because it measures staging; `docs/playing-runtime-paint.md` is the runtime authority. Remaining: families not yet read | `docs/playing-runtime-paint.md` |
| 2 | Paint ids, all scenes | 336 | the reason tells the work: `P` runtime (see row 1), `N` parked dialog (needs a mount), `Z` spriteless (no geometry by design), `B/C` block-self and code-only. Generate the per-scene split and work the `N` and `P` rows first | `docs/parity/coverage/*.md` |
| 1 | Playing runtime ink, reason P | 111 | emblems (24): trace a caller/rect array for `FUN_004e08b0`; jam (24): find the Playing trigger for `FUN_004a29c0`; OHM (16): find the writer of `0x145000B5`; popups (8): xref the array at `file 0x4da8b1` stride `0x11c`; then the remainder by family | #1215 #1216 #1217 |
| 2 | Paint ids, all scenes | 316 | the reason tells the work: `P` runtime (see row 1), `N` parked dialog (needs an input mount), `Z` spriteless (no geometry by design), `B/C` block-self and code-only. Per-scene split and the first `N` family are below; the `P` rows are row 1 | `docs/parity/coverage/*.md`, `docs/music-info-sheet.md` |
| 3 | Interactive controls | 0 | closed: music-select rank `+0x21c`, date `+0x230..+0x232` and picked record `+0x52` writers ported and red-proved; the live date source is OPEN (`docs/ojnlist-trailer.md`) | #1207 |
| 4 | Wire ids without a codec | 0 | closed: 4024 `0x5602a0` and 4058 `0x560600` share a counted-u32-id body, u32 value and u8 member; tail after the member is opaque. All 82 have codecs. Still OPEN outside this row: catalog byte lookup (`FUN_0052dba0`, file `0x152dba0`) and the exe's per-seat value write | `docs/pins/opcode-census.md`, `docs/codec-body-widths.md` |
| 5 | Scene parity exceptions | **0** | closed 2026-12-02: `myroom` 0.9889 -> 0.9907 from the naked kit the exe composes; `KNOWN_FAIL` removed, all four states pass the 0.99 bar | #1198 |
| 4 | Wire ids without a codec | 0 | closed: six handler reads pinned, literal `COMMAND` codecs for 3006/3010/3014/4005, named decoder guards; remaining codec gaps 4024/4058 | `docs/pins/opcode-census.md`, `docs/codec-body-widths.md` |
| 6 | Environment checks the retros asked for | 2 | #1213 reachability audit (a port with no non-test caller), #1214 the pin-owns-its-expected-value rule | #1213 #1214 |
| 7 | Rig-dependent stories | ~45 | re-scope to static-first: each becomes an EXE read plus a seam guard, with the rig run as a regression net only | `docs/parity-static-coverage.md` |

## Row 2: per-scene split of `N` and `P` ids

Generated from `docs/parity/coverage/*.md` at base `af0146ce` (before this lane).
Only two scenes carry these reasons; every other coverage file is `Z`/`B` only:

| scene | `N` parked dialog | `P` runtime ink | detail |
|---|---:|---:|---|
| dialogs | 63 | 0 | `MUSICINFO` 20, `GIFTVIEW` 15, `SKILLIINFO` 10, `EMOTION` 6, eight other sheets 2 each |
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
- 2026-12-02: interactive residual 412 uncertain -> 3; paint axis counts ink
  (579 inking, 336 OPEN); wire 76 of 82 codec'd, 48 pinned; Playing wave 1
  pinned 92 of 203 reason-P ids; channel mode press now dials the exe host/port;
  close gate checks chain symbols; screening table generated.
