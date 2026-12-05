# Pool singles sweep: container selfs, SkillInfo OK, Music Info pair

Ticket #916. Target: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Method: `docs/parity-method.md` (static-first). REA/Ghidra 12.2, hash pin
`547bdf93bd6e607cbb88c4dbd6133b7dc54ce7ab567c389324768dbdb3e68c2c`.
`VA = file offset + 0x400000`. No bytes or decompiled text are reproduced
here; the behaviour is described in our own words.

Scope: the last non-`DEAD`-blocked `NONE` id of each small pool —
Music Select (`0x81200002`, `0x81200014`), Planet (`0x19000000`), Playing
(`0x2D200002`), Result (`0x17000000`). Three settled, two sharpened.

## 1. The two state container selfs (Planet, Result)

`IDC_STATE_PLANET` (`0x19000000`) and `IDC_STATE_RESULT` (`0x17000000`) are
the block-self row of their `ControlList` block: entry 0, the row whose code
names the state rather than a control instance.

The rect getter `FUN_00548640` (VA `0x548640`, file `0x548640`) takes the
control code as its second argument, computes the record ordinal as the
**unsigned** `(code & 0xfff) - 1`, and copies the 16-byte rect at
`rects + ordinal * 0x10` only when that ordinal is below the 16-bit rect
count at the bind record's `+0x10`; every other case, including a null rect
pointer at `+0xc`, is filled with sixteen zero bytes. A zero low word wraps
to `0xffffffff`, so it can never be below the count: the exe stores the
all-zero rect for every container self row.
Evidence: ev_a06221c3a7c4a669cde688aa36ea69c42d0d55914fc6ccc813fe8ab9a3c0a04d.

Our port keeps that shape in two places: `o2jam_file::resolve::rect_ordinal`
answers `None` for a zero low word (`pairing_maps_zero_low_word_to_the_all_zero_rect`),
and `avatar::entry_takes_rect` drops the row before any placement or click
test. So neither id can ever be a hit area, in the exe or in the client.

Guard (tier 0, install-data gated):
`state_container_self_rows_take_no_rect_beside_their_sibling_buttons`
in `crates/o2jam-shell/src/staging/tests.rs`. It reads the shipped
`ControlList_Interface.txt` through the same `read_control_list` the live
staging arm uses, asserts that each container row is present, that
`entry_takes_rect` refuses it while an emblem (`0x19201002`) and the Result
BACK button (`0x17200005`) of the same block keep their rects, and that the
staged Planet/Result art carries no placement for the container code.

Red proof (run, see the table below): `entry.code & 0xFFF != 0` →
`entry.code != 0` makes the container row a control, and the guard fails with
`0x19000000 carries a zero low word, so the exe stores the all-zero rect`.

### Contradiction kept open

`docs/pins/control-screening.md` gives every container self row the same
`DEAD` basis: "state-open gate file `0x148a134` drops zero `0xff0000` codes".
That site does not reproduce. VA `0x548134` (`0x148a134` + base) resolves
inside `FUN_00547db0`, the input-record reader: it pulls a `InputManager.cpp`
assert string, reads a 4-byte value, reads a 2-byte word at record `+0x10`,
allocates `word * 0x10` scratch, and copies the word into it. It masks no
`0xff0000`.
Evidence: ev_83e4f618f7397e4a926b73d0feb63273f4880475ec7b9c84c47e7b6a28c74c91.

The `DEAD` verdict still holds, on the rect-getter basis above. The screening
pin is generated, so this note records the mismatch instead of editing it. The
inventory repeats the record in its "Conflicts kept open" section.

## 2. SkillInfo OK (`0x2D200002`, Playing)

`FUN_0045b280` (VA `0x45b280`, file `0x5b280`) compares its control-word
argument with `0x2d200002`. On a match it plays cue 1 through `FUN_00551870`
(`1, 0` in the first two arguments) and then posts the close event
`(100, 0)` through `FUN_00478c90`. Every other code falls through with no
effect, so the whole arm is one control id.
Evidence: ev_479431affc4e76afd95da025e7fde1d1f8286906e625f314fb4733069fd8c3a3
(fresh read this lane; the port already cited
`ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86`).

The port is `crates/o2jam-shell/src/screens/sheet_controls/skill_info.rs`
(`OK_CODE`, `CLOSE_CUE = 1`, `CLOSE_EVENT = (100, 0)`), with the tier-0 guard
`skill_info_ok_chrome_plays_cue_one_then_closes_with_event_100`. `seam:` the
sheet has no live 7.55 mount in the pinned captures (ADR-0012,
`docs/parity/coverage/dialogs.md`), so the dispatch arm is the whole
behaviour and no click leg exists to drive. The coverage doc already listed
this row `pinned`; the interaction inventory still counted it `NONE` because
it never cited the guard. This lane re-read the arm and proved the guard red.

## 3. Music Info CANCEL and QUESTION (Music Select)

`0x81200002` `IDC_BUTTON_MUSICINFO_CANCEL`:

- `FUN_0045d6b0` (VA `0x45d6b0`, file `0x5d6b0`) compares its control word
  with `0x81200002` and, on a match, posts the close event `(100, 0)`
  through `FUN_00478c90`. It plays **no** cue: the SkillInfo OK arm is the
  same shape plus the `FUN_00551870(1, 0)` cue call, and this arm has no such
  call. Every other code falls through.
  Evidence: ev_479431affc4e76afd95da025e7fde1d1f8286906e625f314fb4733069fd8c3a3.
- The literal `0x81200002` occurs exactly once in the whole image, at VA
  `0x45d6c2` (file offset 382,658), inside that compare. Complete search of
  all 5,251,072 eligible initialized bytes.
  Evidence: ev_7676f61a1e5c94e50b82b64efc43a43e1491682ec65054cf37a35cf5f2345a38.
- `FUN_0045d6b0` has zero resolved incoming call references, so the sheet
  reaches it indirectly through a dispatch table and its host is not pinned
  statically.
  Evidence: ev_d06c98c9c9b1f70d1f519942e2131bdc7b6a3b48265102ad39e8924aeb1b7fef.
- The shipped bind does give the id a hit area: the staged
  `Dialog_MusicInfo.bnd` inks `0x81200002` (guard
  `music_info_sheet_stages_inking_rects_from_its_bind`; this lane added the
  code to that guard's list, and the same for `0x81200014`).

Blocker: the mount, not the arm. `docs/music-info-sheet.md` records
`N-MOUNT`: no client input path posts the sheet's message type `0x17`, and
the only two exe emitters are messenger actions. Porting the arm alone would
put a `sheet_controls::music_info` dispatch in the tree with no non-test
caller, which `scripts/reachability-audit.py` counts as a new orphan.

Next evidence step: pin one qualified 7.55 frame with `DIALOG_MUSICINFO`
open (messenger pop-up action 05), name the host state and its friend
record, wire that one press to a type-`0x17` mount, then press the staged
CANCEL rect and require the close event with no cue.

`0x81200014` `IDC_BUTTON_MUSICINFO_QUESTION`:

- No code reads it. A complete dword search for `0x81200014` over all
  5,251,072 eligible initialized bytes returns zero matches.
  Evidence: ev_547a370fa50ef6db6142512cd0ee7b72b3d34c176564457947dd64233dc164f4.
  This confirms the earlier literal search `ev_02bea8bd…` independently, on
  the whole image rather than on a text segment.
- The bind still gives the cell a rect (same guard), so a player can click
  it; the exe does nothing and the client does nothing, so no divergence
  exists today. No port is possible and none is missing.
- Blocker: none on the exe side. The row stays `NONE` until the CANCEL mount
  exists; the guard then rides in that dispatch as one assertion
  (`action_for(0x81200014)` is `None`).

## Red proofs (run, not reasoned)

Both guards ran green with installed data and no `SKIP` line, then each was
red-proved with `scripts/mutate.sh` (one occurrence, compiling `--to`),
restored by the script and re-run green. The quoted lines are assertion
failures, not compile errors and not refusal paths.

| guard | mutation | observed failure |
|---|---|---|
| `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` | `crates/o2jam-shell/src/avatar.rs`: `entry_takes_rect`, `entry.code & 0xFFF != 0` → `entry.code != 0` | `panicked ... crates/o2jam-shell/src/staging/tests.rs:2902:9: 0x19000000 carries a zero low word, so the exe stores the all-zero rect`; `MUTATION RED`, exit 101 |
| `skill_info_ok_chrome_plays_cue_one_then_closes_with_event_100` | `crates/o2jam-shell/src/screens/sheet_controls/skill_info.rs`: `pub const CLOSE_CUE: u32 = 1;` → `= 2;` | `assertion left == right failed: left: Some(Close { cue: 2, ... }) right: Some(Close { cue: 1, ... })` at `skill_info.rs:49`; `MUTATION RED`, exit 101 |

The second proof re-runs a guard another lane wrote: this lane claims the
Playing row by citing it, so the guard had to be shown to bite.

## What stays OPEN

- The three `DEAD` container rows of the remaining eight scenes keep `NONE`:
  they need the same tier-0 citation, which is one row each and out of this
  sweep's pool.
- The container `DEAD` citation mismatch above needs a re-generation of
  `docs/pins/control-screening.md` with the rect-getter basis, or a fresh
  read that finds the `0xff0000` gate the current text names.
- The Music Info mount (N-MOUNT) is unchanged and still needs a qualified
  frame; both Music Select rows ride on it.
