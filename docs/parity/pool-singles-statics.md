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

### Citation resolved: the gate is at VA `0x48a134`

`docs/pins/control-screening.md` gave every container self row one `DEAD`
basis: "state-open gate file `0x148a134` drops zero `0xff0000` codes". The
number was wrong; the site is real. Read as a VA (`0x48a134`) it is the mask
inside the state-open stager `FUN_0048a060` (VA `0x48a060`, file `0x8a060`):
the instruction is `AND EDX,0xff0000`, 6 bytes `81 e2 00 00 ff 00`
(ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512), in a
299-byte body `0x48a060..0x48a18a`
(ev_b09e815db0baa6633ade1ce1e5b04f330676cd7c398210e0b16a73ccdfac3581).
That site's file offset is `0x8a134`
(ev_0ea9e0d0d2b876b42aff9edbd4cc7091bfa92264961720626a3afe9e35a8c051), so
the pin's `0x148a134` was `0x100000` too high.

Read instead as a *file offset* and raised by the base, the pin's number lands
in `FUN_00547db0` (VA `0x548134`, file `0x148134`;
ev_e4cab7add14be6f969aa4f4b64ae86591b663d1845996c72edc9cb2251f82242,
ev_bf4af342fabc28c253a59a2999dd22ae6abd48840e6b63350f3b4f44fc26f029), and
that site carries no `0xff0000` test at all — which is why the earlier pass
found no gate there. That reader is no stranger to this path: the stager
calls it as `FUN_00547db0(1, descriptor + 0x18)` to load the bind rect table,
allocating `count * 0x10` bytes; it is the reader whose asserts name
`.\Input\InputManager.cpp`, and the rect table it fills is the one the getter
below indexes
(ev_9f7cb4e7ab4530941f7d770154016bc5eb16c0f24da10325f8a283abd56b6246).

What the gate does, in our own words: the stager walks the block's entry array
(count at descriptor `+0x8`, array at `+0xc`, stride `0x11c`) and constructs a
control through `FUN_0048a620` only when `entry.code & 0xff0000` is non-zero.
A container self code is a state letter in the top byte with a zero middle
byte, so the mask is zero and the exe never constructs the control: the row is
absent, not merely rect-less. Ten state-open functions call this stager
(ev_b84f2e53c3e936860491c234ac467b893d6bd008cd8e63a787e8259ff22c53ee); the
other block appliers carry the same test (`FUN_004da630`
ev_eff3e07a577e81efcc68a464308def8494a5753fdc34cbbfe2f9933a729480f7,
`FUN_004e4ee0` ev_fa6ae645c0c72aaaeb304516abaaffa39c2b00a92cf38fd373d0f0b439f55d88,
`FUN_0048b2d0` ev_ffd57e0419f5cb8f275852acf420aa29ef2f42f94fcf1273c2d6ed85c2258d89),
while the Playing open `FUN_004f1140` builds single controls from literals and
never sees a container code
(ev_784e3d42d1aacf1f90ba1f0aecb71830d5d78e5031a44fff3f8c4b86cbe10b4e).

The rect-getter basis above stands as the second, independent leg, so the
`DEAD` verdict survives even for a scene that mounted its block by another
applier. Both legs are now written into the pin rows: the verdict source
`docs/pins/control-screening.tsv` was edited and
`python3 scripts/gen-control-screening.py` regenerated
`docs/pins/control-screening.md` from it. The same pass corrected the same
mis-typed address in the 18 `STATE_CHANNEL` rows ("state-open file
`0x148a060`" → VA `0x48a060` / file `0x8a060`) and the 37 lanking rows that
cited the generic open at that offset.

#### Per-row literal search (`.text` `0x401000..0x63efff`)

A container self code would reach an arm only as a compared immediate, so each
row was searched alone. Eight codes have zero byte matches. The rows with `3`, `1` and
`2` hits carry operand straddles: the bytes appear across adjacent
instructions, and no instruction in the containing procedure's body carries the
literal (`FUN_005d3a10` ev_53e2319adcf69329bbce4a668cd871ec8e4077aae2f6ad63eb82a6960101859e,
`FUN_005e68d0` ev_831694d495ec062bff4d28bc48a57ded11ce85866192a52f2016aafa39354725,
`FUN_005d9db0` ev_68040409c888e6eeb07e256423790f6d69e5dbe42bc2d61602fdea092f6d64f1,
`FUN_00423390` ev_403905f851bede41fb3e228f58f44375316721c0266dfbccb387a2b21775688f,
`FUN_005e4d10` ev_cd5887062880146b29b809e9fb00a08447225e2d1e5eeee64220cbff4893925d).
Aligned image-wide occurrences of the same dwords sit inside float and resource
records, not a code table (samples: `0x660700`
ev_b4d094805f21b362eb444c5d506aab914d2b37f7ddb1331f798293ef00dcf876, `0x660dd0`
ev_9c1f4423d71fb0edd5a72197a32088cc278147e7cfb1d2559bfb1d98e25b6ec5, `0x648500`
ev_68cf40fb3a57c11b68c24d528dd03710a5b66b16b62e6bdb6bad0c5da346f2d5 — the last
holds the state-index dwords `0x1d`, `0x1c`, `0x1e`, not container codes).

| code | `.text` byte hits | literal as an instruction operand | search evidence |
|---|---:|---|---|
| `0x12000000` | 0 | none | ev_6fca6cae1a1027f96ac36b9f88445e59105ef7fbad2e5a4b232dc96d2bef74e3 |
| `0x13000000` | 3 | none (straddles) | ev_97304983bca6c9d5ae333be81597af3d910b2e7ca3302929825180009aecb4a2 |
| `0x14000000` | 0 | none | ev_6485e4bdf3b9bfde4dd430f7ec10dc54ebe550aec49cff0b401a1221f16a7fbf |
| `0x15000000` | 0 | none | ev_5e8eeefcfb24d29c239bb7c62ccdfe8a37dfde4372ce5d0b77012e94c27caaca |
| `0x16000000` | 1 | none (straddle) | ev_92f92e86668837e866755a2a3e88c63f2bbfb727216fe8272e3e49d8f08301ab |
| `0x17000000` | 0 | none | ev_8e5595856ec4800ad6643914607caf6aae50abdc5c574921643d6e7853d7d975 |
| `0x18000000` | 2 | none (straddles) | ev_0e0b5630d0a0d909fc7c727253a662d9bf883b98d1307af72dc518db49d0b4b5 |
| `0x19000000` | 0 | none | ev_3750854c23f5190339b9510ea6268b4bed778269ab9c1a32d8853d9399ec8f71 |
| `0x1A000000` | 0 | none | ev_925e33d7573ba3ace1870b3b5434f92953945eea071944c66df18140451c84bb |
| `0x1D000000` | 0 | none | ev_e4c485f82d6f896424b9af8d490d55664edcc857f9332a3a7daf46bfaf50412b |
| `0x1E000000` | 0 | none | ev_20afd44cab92d82e41239e9703c4cb32af6b439d0be83918f454f675e743544d |

No row flips: no dispatch arm, no rect, no literal. `0x18000000`, `0x1D000000`
and `0x1E000000` are pin-only rows (AVI and payment are outside the inventory's
ten scenes); they carry the same corrected basis.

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
| `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` | `crates/o2jam-shell/src/avatar.rs`: `entry_takes_rect`, `entry.code & 0xFFF != 0` → `entry.code != 0` | `panicked ... crates/o2jam-shell/src/staging/tests.rs:2910:9: 0x19000000 carries a zero low word, so the exe stores the all-zero rect`; `MUTATION RED`, exit 101 |
| `skill_info_ok_chrome_plays_cue_one_then_closes_with_event_100` | `crates/o2jam-shell/src/screens/sheet_controls/skill_info.rs`: `pub const CLOSE_CUE: u32 = 1;` → `= 2;` | `assertion left == right failed: left: Some(Close { cue: 2, ... }) right: Some(Close { cue: 1, ... })` at `skill_info.rs:49`; `MUTATION RED`, exit 101 |

The second proof re-runs a guard another lane wrote: this lane claims the
Playing row by citing it, so the guard had to be shown to bite.

## What stays OPEN

- The three `DEAD` container rows of the remaining eight scenes keep `NONE`:
  they need the same tier-0 citation, which is one row each and out of this
  sweep's pool.
- The container `DEAD` citation mismatch is closed above: the gate exists, the
  pin now names its real address, and no verdict moved.
- The Music Info mount (N-MOUNT) is unchanged and still needs a qualified
  frame; both Music Select rows ride on it.
