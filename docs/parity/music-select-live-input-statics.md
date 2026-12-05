# Music Select live-input statics: row, level tab, OK

Target: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA/Ghidra 12.2; `VA = file offset + 0x400000`. No bytes or decompiled
text are reproduced here. This is a static spec for the three controls
converted to live-input guards in ticket #916; screenshots and rig runs
stay a regression net, never the oracle (`docs/parity-method.md`).

Fresh reads:

- dispatch instruction walk `FUN_0043e9b0` (VA `0x43e9b0`, file
  `0x3e9b0`): `ev_42853cff726013de76a069551b091742983dfcc554bdd48392faf9db715e519f`.
  Key sites: `ev_f93c09ebcee6b377988172ce5f5286f7ff41c2ce4c01dfd6fce497f244bb8cb6`
  (OK compare, VA `0x43ea27`/file `0x3ea27`),
  `ev_1b0827d340af3c9077a807eae00fd101aadc8f8bfa340eebcb9f9859f8f6c5d6`
  (OK arm, VA `0x43eb6c`/file `0x3eb6c`),
  `ev_cdf39a6f0b19ab910f5a7ef3db3c16ac6bcf507556f99650bd29f62ed18b20fb`
  (OK helper call, VA `0x43ec29`/file `0x3ec29`),
  `ev_19dffa64bea019352e2853498b4daa2c0bd5df458c50c4d22e6dbf204f76b20e`
  (row arm entry, VA `0x4408c5`/file `0x408c5`),
  `ev_ff3d90d74e172b8269ae99a3239d2a34de4c194e8e6000a0dcefaa268927659c`
  (level-tab arm entry, VA `0x43f5e1`/file `0x3f5e1`),
  `ev_7de52fdf0dbb83f4974cd42572073c3e1e81bf2e4fcf66521cc4b754b930e213`
  (filter-chain call site, VA `0x43f65e`/file `0x3f65e`).
- batch decompile of the dispatch, level store and band filter:
  `ev_051b61af3081d9cac39e3ad33f59fd1fe9441733b044511e687912a176fa7842`
  (`FUN_0043e9b0`, `FUN_00446950` VA `0x446950`/file `0x46950`).
- batch decompile of the row-pick and OK helpers:
  `ev_31184524955abadc03a972d3bdf69e083e270e4890892d1795746fbc773ec211`
  (`FUN_004492d0` VA `0x4492d0`/file `0x492d0`;
  `FUN_0044c4b0` VA `0x44c4b0`/file `0x4c4b0`;
  `FUN_00452bd0` VA `0x452bd0`/file `0x52bd0`;
  `FUN_004533f0` VA `0x4533f0`/file `0x533f0`).
- single fresh decompile of the OK helper:
  `ev_d2971ec9ce389a265b60843e69a735e873fdf1faa72bb16746e1cabb3c42063f`.

Earlier pins used for cross-check only, not as a substitute for the reads
above: `docs/select-chrome.md`, `docs/select-filters.md`,
`docs/pins/control-census.md`, `docs/pins/control-screening.md`.

## 1. Song row pick (`IDC_BUTTON_DSMUSIC_EXTEND1..10`)

The dispatcher compares the incoming code against the inclusive band
`0x27017004..0x2701700d` at VAs `0x43ea43`/`0x43ea53` (files
`0x3ea43`/`0x3ea53`) and branches to the row arm at VA `0x4408c5`
(file `0x408c5`). The arm first runs the shared button-state helper
`FUN_005488f0`, then walks ten row cells. It hit-tests four staged
rectangle arrays on the dialog object: the result-panel pair at dialog
dword `+0x6f` and `+0x137` (the latter also gated by the master word
at `+0x61`), and the other panel's pair at `+0x97`/`+0x137`. A hit on
the result band reaches `FUN_004492d0` (VA `0x4492d0`, file
`0x492d0`); the parallel panel arm stores the pressed code in dialog
dword `+0x1ac`, derives the row from the code's low twelve bits, calls
`FUN_0042f870` with row index plus one and writes the page-relative
global at `DAT_00779800`.

With ten cells the code-to-row map is ordinal: adding `n` to
`0x27017004` addresses row `n`, and the visible row index is
`page * 10 + n`. The row record stride in both staged vectors is
`0x238`. The client's `select_row_hit` keeps the same ten bands; the
live guard reads the ordinal from the staged control code, not from an
authoring label.

Port and guard: `ScreenGame::click_select_music` ->
`ScreenGame::pick_select_music_row` commits the row's song id and
difficulty slot to `selected_music` and queues the 4000 body in
`PendingOutbox`. Tier-3 guard
`tier3_live_music_select_row_pick_commits_the_song_from_boot` boots to
Waiting, opens MUSELECT, presses the staged `EXTEND` rect, and checks
the catalog-owned id, slot, queued send and re-inked row pixels.

## 2. Difficulty tab (`IDC_BUTTON_DSMUSIC_STEP1_*`)

The dispatcher compares the code against `0x2720101c..0x27201020` at
VAs `0x43ea74`/`0x43ea7e` (files `0x3ea74`/`0x3ea7e`) and branches to
VA `0x43f5e1` (file `0x3f5e1`). That arm stores `code - 0x2720101c`
in dialog dword `+0x1af` (byte `+0x6bc`), clears the selected row and
search state, reruns the filter chain through `FUN_00446950` at VA
`0x43f65e` (file `0x3f65e`), lights the radio group through
`FUN_00433af0`, and repaints the result list.

The band filter reads the selected-entry chart level at `entry+0x212`
with stride `0x238`. Its five-arm table at VA `0x447038` (file
`0x47038`) uses these compare edges: ALL keeps every row; EASY keeps
`1..=7`; INTERMEDIATE `8..=18`; HIGH `19..=26`; HIGHEST (button index
4, code `0x27201020`) keeps `level >= 27` at VA `0x446cba`. A value
above four copies no rows. The chain order is master list -> level ->
label -> genre; a level click also resets the later two columns to
ALL (state writes at VAs `0x446d08..0x446d14`). The full boundary pin
is in `docs/select-filters.md`, now backed by batch `ev_051b61af…`.

Port and guard: `ScreenGame::click_select_filter` ->
`SelectMusicFilter::choose` stores `SelectLevelBand::Highest` and
`select_music_rows` re-filters the installed catalog. Tier-3 guard
`tier3_live_music_select_highest_tab_keeps_only_band_four_rows_from_boot`
presses the staged `0x27201020` rect and checks the count against a
test-local `level >= 27` predicate over the same catalog rows, plus
re-inked table pixels and no wire frame. `docs/pins/control-screening.md`
marks the family `RANGE` (no individual code immediate); the dispatch
range above is the reason, not an unported control.

## 3. OK / confirm (`IDC_BUTTON_DSMUSIC_OK`)

The dispatcher's first compare is code `0x27200002` at VA `0x43ea27`
(file `0x3ea27`), jumping to the OK arm at VA `0x43eb6c` (file
`0x3eb6c`). With the random-mode word at dialog dword `+0x630` set, the
arm posts the notice at VA `0x6459e8` and returns without a pick.
Otherwise it checks that both the staged-pick vector (`+0x6a0`,
bounds at `+0x6a4`/`+0x6a8`) and the checked-row vector (`+0x690`,
bounds at `+0x694`/`+0x698`) are non-empty; each row is `0x238` bytes.

The arm calls `FUN_00452bd0` (VA `0x452bd0`, file `0x52bd0`, call site
VA `0x43ec29`/file `0x3ec29`). That helper reads two counted ranges
from its receiver (`+4` begin, `+8` end), writes them into a small
choice record and calls `FUN_004533f0` (VA `0x4533f0`, file
`0x533f0`), which requires the first two words to agree and stores
the begin pointer and count. Back in the dispatcher, checked rows are
copied into the staged vectors, the random-mode byte from dialog
`+0x1b4` is ORed into the row word's high nibble, the chosen row word
is written to global `DAT_007789d8`, and the sheet closes with helper
`FUN_00551870(1, 0)`. CANCEL (`0x27200003`) passes `0` on the same
helper and does not run the commit, so the two exits differ only by
that argument and the staged-vector work.

Port and guard: `ScreenGame::click_select_music` closes the dialog
only when a row has queued a pick; `OnlineSession::poll_attempts` then
calls `flush_music_send` and writes `SetRoomMusic` 4000. Tier-3 guard
`tier3_live_music_select_ok_sends_the_staged_4000_from_boot` presses a
staged row, presses the staged OK rect, paints, and decodes the single
4000 body on the recording gateway; it asserts the dialog closed and
the body carries the staged song id and difficulty slot.

## Red proofs (run, not reasoned)

All three guards ran green with installed data and no `SKIP` line
(`scripts/t.sh <full path>`), then each was red-proved with
`scripts/mutate.sh` (one occurrence, compiling `--to`), restored and
run green again. The quoted failures are assertion failures, not
compile errors or refusal paths.

| guard | mutation | observed failure |
|---|---|---|
| `tier3_live_music_select_row_pick_commits_the_song_from_boot` | `crates/o2jam-shell/src/screens/game/mod.rs`: in `pick_select_music_row`, `self.outbox.pending_music_send = Some(pick)` -> `let _ = pick` | `panicked ... live_music_select_input_legs.rs:171:9: the pick must queue a 4000 body for the session bridge`; `MUTATION RED`, exit 101 |
| `tier3_live_music_select_highest_tab_keeps_only_band_four_rows_from_boot` | `crates/o2jam-shell/src/screens/side.rs`: `SelectFilterChoice::Level(band) => self.level = band` -> `self.level = SelectLevelBand::All` | `assertion left == right failed: the staged tab stores the exe's band-four choice`, `left: All / right: Highest`; `MUTATION RED`, exit 101 |
| `tier3_live_music_select_ok_sends_the_staged_4000_from_boot` | `crates/o2jam-shell/src/screens/game/mod.rs`: OK arm `&& self.has_pending_music_send()` -> `&& false` | `panicked ... live_music_select_input_legs.rs:300:9: OK must close the staged dialog with its pick queued`; `MUTATION RED`, exit 101 |

The inventory rows converted by these guards are marked `LIVE` in
`docs/parity/interaction-gap-inventory.md`; the remaining Music Select
rows keep their earlier `SEAM`/`NONE` status.

## What stays OPEN

- The random-mode refusal at `+0x630` and its notice literal are
  pinned statically but have no live press guard here; the next
  evidence step is a staged RANDOMSELECT press plus a captured notice
  frame (#916).
- The exact native gesture that reaches the row arm on the shipped
  client stays a static inference from the hit-test arrays; the live
  guard drives the same pointer path through our client and pins the
  outcome, not an exe capture.
- The music-info mount and the download-flag icon cells stay OPEN with
  their own tickets; no claim is made here.
