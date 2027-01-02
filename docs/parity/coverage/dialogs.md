# Dialogs

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

## Interactive controls

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Question2 YES chrome (`0x23200002`): `FUN_00434bd0` (file `0x34bd0`) plays cue 1, calls the sheet's virtual method with event `0xf`, the object word at `+0x10` and answer 1, then posts close event `(100, 0)`. Guard `question2_yes_chrome_accepts_with_answer_one_then_closes` | `file 0x34bd0` → `FUN_00434bd0` | cue 1, event `0xf`, vtable slot `+8`, answer 1, `FUN_00478c90` | `pinned` | `ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86` |
| Question2 NO chrome (`0x23200003`): same arm with answer 0, but its own cue 2; the notification and close event still fire. Guard `question2_no_chrome_plays_cue_two_refuses_with_answer_zero_then_closes` | `file 0x34bd0` → `FUN_00434bd0` | cue 2, event `0xf`, answer 0, `FUN_00478c90` | `pinned` | `ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86` |
| MusicInfo CANCEL chrome (`0x81200002`): `FUN_0045d6b0` (file `0x5d6b0`) posts close event `(100, 0)` through `FUN_00478c90` and plays no cue, unlike the SkillInfo OK arm. Arm pinned, sheet mount OPEN, so no guard | `file 0x5d6b0` → `FUN_0045d6b0` | `0x81200002` (one literal site, VA `0x45d6c2`), close event 100, no cue call | `found` | `ev_479431affc4e76afd95da025e7fde1d1f8286906e625f314fb4733069fd8c3a3`, `ev_7676f61a1e5c94e50b82b64efc43a43e1491682ec65054cf37a35cf5f2345a38`, `docs/parity/pool-singles-statics.md` |
| ChangeTitle OK/CANCEL (`0x2A200004`/`0x2A200005`): OK refuses an empty or over-cap draft (the edit's computed `+0xc8` cap), the staged title, a banned-word hit and an all-space draft, then queues request `3000`, clears the edit, closes `(100, 0)` and notifies the parent with `(0xf, [+0x10])`; CANCEL closes and notifies with no request. The sheet is mounted only by pump type `10`, and **no code in the image posts type `10`**, so the arm is ported but unreachable | `file 0x59750` → `FUN_00459750` | request `3000` at file `0x59972`, notices `0x644f04`/`0x645ea8`/`0x644f1c`, edit object `+0x28c`, staged title `+0x18c`, parent event `0xf` | `found` | `ev_6994228c4b7ee0e0c51b113e6caf52202b77f538b70a8c1cea828339fbf10e0a`; `change_title_ok_posts_request_3000_then_closes_and_notifies_the_parent`, `change_title_cancel_closes_and_notifies_without_a_request`, `docs/parity/room-live-input-statics.md` § fifth wave |
| ChangeNickname OK/CANCEL (`0x2E200005`/`0x2E200006`): the sheet's OK re-enters the SEARCH arm `0x2E200004`, which gates forbidden bytes, the character class, the edit cap `+0xc8`, the staged name, two substring word lists and an unreachable all-space arm — each refusal rewriting the sheet's own label — and then queues `0x13a8` (5032 `CheckName`) and closes; CANCEL closes and notifies the parent with nothing sent. A 5033 answer `1`/`-99` mounts the sheet over Shop or MyRoom | `file 0x5bd50` → `FUN_0045bd50`; sender `FUN_0045c330` file `0x5c330`; emitter case `0x13a9` | request `0x13a8`, edit object `+0x388`, staged name `+0x188`, label `+0x38c`, answer words `0`/`1`/`-99`, parent event `0xf` | `pinned` | `ev_a0784c645e5640da271f0889e80c151752e68078226c81cc64984a83a7efa80a`; `change_nickname_ok_forwards_to_the_search_arm_and_posts_request_5032`, `change_nickname_cancel_closes_and_notifies_the_parent_without_a_request`, `tier3_live_change_nickname_sheet_ok_posts_5032_and_cancel_posts_nothing_from_boot` |
| MusicInfo QUESTION chrome (`0x81200014`): no arm anywhere — a complete dword search of the image finds no `0x81200014`, so the cell is inert even though the bind gives it a rect | none | complete search of 5,251,072 eligible bytes, zero matches | `found` | `ev_547a370fa50ef6db6142512cd0ee7b72b3d34c176564457947dd64233dc164f4`, `docs/parity/pool-singles-statics.md` |

Live mount of `DIALOG_QUESTION2` stays OPEN (ADR-0012): no qualified 7.55 frame mounts this two-choice sheet, so both arms are seam guards. Next evidence step: pin a frame naming its host, then press YES and NO from boot. The meaning of the `+0x10` word stays OPEN; the seam supplies it because its runtime source is not pinned.

`DIALOG_CHANGETITLE` is a mount gap with a hard answer, not a capture wait:
the pump's type-`10` case constructs `CDChangeTitle`, but a sweep of every
call site of the queue's two feeders (`FUN_00478c90` VA `0x478c90` file `0x78c90`,
`FUN_00478d50` VA `0x478d50` file `0x8d50`) across the full decompiled corpus finds no
type-`10` post, so nothing in 7.55 opens the sheet. Its OK/CANCEL arms are
ported as parked seams (`crates/o2jam-shell/src/screens/sheet_controls/change_title.rs`)
and its two inventory rows stay `SEAM`, not `LIVE`: more code cannot make
them reachable, only new evidence can (one qualified frame with the sheet up,
or a stopped-state read of the pump queue holding a type-`10` record).

`DIALOG_CHANGENICKNAME` is mounted, live and guarded: a 5033 answer `1` or
`-99` is the emitter (Shop `FUN_0049d560` file `0x9d560`, MyRoom
`FUN_004a54e0` file `0xa54e0`, case `0x13a9`), and the tier-3 leg presses OK
and CANCEL from boot over a scripted answer.

`DIALOG_MUSICINFO` is the same class of gap with a different cause: the arm exists (CANCEL) and the bind inks both button cells, but the sheet has no client mount, so neither id can be pressed from boot. A port of `FUN_0045d6b0` would be an orphan function until that mount exists; the blocker and its next evidence step are in `docs/music-info-sheet.md` and `docs/parity/pool-singles-statics.md` §3.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| App-wide Information sheet (type 1) mount/dismiss has no cue: the pump type-1 arm constructs `CDInformation` `FUN_00433ba0`, stores the record through vtable `+0x68` = `FUN_00433f20`, shows through `+0x58` = `FUN_00433c90`, and neither the pump nor the show path calls `FUN_00551870`; the OK arm `FUN_00433f50` (on `0x21200002`) posts close event `100` with no cue (down arm `FUN_00433f40` is empty). The Room fuse poster `FUN_00558b10` posts type-1 with no cue in two arms: its 15,000 ms arm posts `(1, 0xfff, 0x647cf4, 0)`, and its separate 20,000 ms node gate posts `(1, 0xffd, 0x64d02c, 0)` | `FUN_00476330` VA `0x476330`; `FUN_00433ba0` VA `0x433ba0`; `FUN_00433f20` VA `0x433f20`; `FUN_00433c90` VA `0x433c90`; `FUN_00433f40`/`FUN_00433f50` VA `0x433f40`/`0x433f50`; `FUN_00558b10` VA `0x558b10` | vtable `0x64499c` slots `+0x28`/`+0x58`/`+0x68`, close event `100`, no cue call | `pinned` | `ev_0ad10e31635e9b4c5bcf2a591f95487a3a546d9be5b369d61318158e8daeeed9`; `ev_1ddca37ec72fe8ad64377c33146c9b25ad7bb650bc8555c63a185164cc218173`; `ev_c77c86d49ba2d264a01a274cca14811d7f344203c2c2f63fb0e27ae11e4e1cbd`; `ev_0eb0b7369b8179cc3076ccaaf1c4ad045d9f074229d49356d780e4da322797db`; `ev_7b3c63654908c008dd60dcfd9942a90f4d613208414e226f196563220c591794`; `ev_8a4161ac77f18e0ae9e6a86067cf10a882fda01e1c8299bafdfca1eedad6502f`; `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`; `app_wide_information_sheet_mounts_and_dismisses_without_a_cue` |

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves only when its control code appears in a staged placement with `rect.w > 0 && rect.h > 0`; otherwise it needs an OPEN row below with a reason and a next evidence step. Generated by `scripts/gen-paint-census-open.py`; do not edit the tables by hand.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `DIALOG_CHANGENICKNAME` | 3 | 2 | 1 |
| `DIALOG_CHANGETITLE` | 3 | 2 | 1 |
| `DIALOG_CONFERENCE` | 3 | 2 | 1 |
| `DIALOG_EMOTION` | 7 | 6 | 1 |
| `DIALOG_EVENT` | 3 | 2 | 1 |
| `DIALOG_GIFTVIEW` | 16 | 15 | 1 |
| `DIALOG_MUSICINFO` | 21 | 20 | 1 |
| `DIALOG_QUESTION2` | 3 | 2 | 1 |
| `DIALOG_SKILLIINFO` | 11 | 10 | 1 |
| `DIALOG_WHISPER` | 3 | 2 | 1 |

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_DIALOG_CHANGENICKNAME` | `DIALOG_CHANGENICKNAME` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_CHANGETITLE` | `DIALOG_CHANGETITLE` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_CONFERENCE` | `DIALOG_CONFERENCE` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_EMOTION` | `DIALOG_EMOTION` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_EVENT` | `DIALOG_EVENT` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_GIFTVIEW` | `DIALOG_GIFTVIEW` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_MUSICINFO` | `DIALOG_MUSICINFO` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_QUESTION2` | `DIALOG_QUESTION2` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_SKILLINFO` | `DIALOG_SKILLIINFO` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_WHISPER` | `DIALOG_WHISPER` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |

First unresolved id per block with OPEN ids:
- `DIALOG_CHANGENICKNAME`: `IDC_DIALOG_CHANGENICKNAME` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_CHANGETITLE`: `IDC_DIALOG_CHANGETITLE` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_CONFERENCE`: `IDC_DIALOG_CONFERENCE` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_EMOTION`: `IDC_DIALOG_EMOTION` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_EVENT`: `IDC_DIALOG_EVENT` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_GIFTVIEW`: `IDC_DIALOG_GIFTVIEW` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_MUSICINFO`: `IDC_DIALOG_MUSICINFO` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_QUESTION2`: `IDC_DIALOG_QUESTION2` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_SKILLIINFO`: `IDC_DIALOG_SKILLINFO` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_WHISPER`: `IDC_DIALOG_WHISPER` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
