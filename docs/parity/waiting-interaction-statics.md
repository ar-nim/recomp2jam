# Waiting interaction statics — seat, chat scroll, map arrows, speed and skill ring

Version pin: `OTwo.exe` 5,029,888 bytes, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4d2e9dd1def72c823b`.
Ghidra 12.2, `VA = file offset + 0x400000`. Fresh decompile batches:

- `ev_777e2cb5655febab071cf74da248ce221d2bbb9dcb33ff77c10ad309596dea05`
  — `FUN_004b7c60`, `FUN_004b8b90`, `FUN_004b81e0`, `FUN_0048bcf0`,
  `FUN_004bb760`.
- `ev_ef0333c3955679df7c8ecda51d69be0746b54757cb7a2da50b1c0579a8633135`
  — `FUN_004b9a10`, `FUN_004b9a60`, `FUN_0050fcc0`.
- `ev_737b6e4c2d6067d1abe4ae15e2d3347d618c87b04460e314ffd8ad498bce2f48`
  — `FUN_004b7c60`, `FUN_004bb760`, `FUN_004bbb30`, `FUN_004bbf20`,
  `FUN_004b81e0` (speed and skill-ring arms, second wave).
- `ev_28ffe9c826537bd74ee0f71323ee210cc92bb526e7356e3912d33cb371cd353e`
  — `FUN_004b2540`, `FUN_004ac280`, `FUN_004c0690` (skill-select,
  MUSELECT and messenger dispatch context, second wave).
- `ev_9546963f212658f83fc751eabcfd81b8b87ccddb514157f850d9b8f12f1f4771`
  — `FUN_004b7c60`, `FUN_004b8b90`, `FUN_004b81e0` (fresh read of the
  seat and messenger dispatch path, fourth wave).
- `ev_603e29eda7157eaf770862522f7e0e175eb7c370282b824133315ca119152a26`
  — `FUN_004b2540`, `FUN_004c0690`, `FUN_004ac280` (fresh read of the
  MUSELECT and messenger arms, fourth wave).
- `ev_2cabcbfa9f61c5325104a29f71274ffbf732ba64afa17446656660adff8d8e21`
  — `FUN_004b7c60`, `FUN_004b8b90` (fresh read of the seat range and
  seat-number arithmetic, fifth wave).
- `ev_cf0c26de85c725eaed0d78b7041ccfe9c6b87aa962e29a71febc11c8b5b28be1`
  — `FUN_004b2540` (fresh read of the two skill-select arms, fifth
  wave; both stay OPEN).

This lane ports no new arm logic. It pins three inventory-NONE rows against
those reads and fixes one inclusive-bound defect the guards exposed.

## Seat rows `0x16015022..0x16015029`

`FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`, batch above) accepts a control
code strictly above `0x16015021` and strictly below `0x1601502a`, so all eight
`EXTEND1..EXTEND8` codes answer, including the first one. On an accepted code
the arm calls the shared control lookup, takes at most `0x14` bytes of the
row's name, and treats an empty name or one equal to the global name at
`DAT_0077cd05` as no target; a non-empty, non-self name is copied into the
whisper-compose structure and passed to `FUN_00457bc0`.

`FUN_004b8b90` (VA `0x4b8b90`, file `0xb8b90`) is the second seat arm. It
requires the master byte `DAT_0077cd30` to be nonzero and `FUN_00556680(0)` to
return zero. It subtracts `0x16015022` from the code (the literal
`0xe9feafde` is the wrapped negation of that base), so `EXTEND1` names slot 0.
It rejects a seat equal to the local member index `DAT_0077cd04`, then reads
the occupied/name words at `slot * 0x2190` from the `DAT_00780fc1` record and
names or refuses a whisper target by the two notice arms.

Our `waiting_seat_index` used `code > WAITING_SEAT_FIRST_CODE`, which dropped
slot 0. A guest whose local seat is elsewhere could not whisper a peer in the
first row. The lower bound is now inclusive; `WAITING_SEAT_CODE_END` remains
exclusive (`0x1601502a`) and the name cap stays `0x14`. Guard
`tier1_extend1_click_names_the_guest_seat_zero_whisper_target` drives a staged
`EXTEND1` rect through `InputSnapshot`, so it names the live caller chain and
fails when the lower bound is restored. The existing `waiting_extend3..8`
guards pin the upper part of the range.

## Chat scroll `0x1602102A`

`FUN_004b9a10` (VA `0x4b9a10`, file `0xb9a10`) fires only when the parent code
is `0x1602102a` and the notify word is `0x13`; `FUN_004b9a60` (VA `0x4b9a60`,
file `0xb9a60`) uses notify `0x14`. Both first require the list lookup at
`0x1680002b` to hit. `FUN_0050fcc0` (VA `0x50fcc0`, file `0x10fcc0`) adds the
notify delta to the field at `row * 0x6a5c + 0x6a48`, then clamps against the
neighbour fields at `+0x6a44`/`+0x6a4c`, the viewport floor `-0x66`, zero, and
the control's `+0xbc` extent.

Our `WAITING_CHAT_UP/DOWN_NOTIFY` constants and `chat_scroll_top` carry those
numbers. Guard `tier1_waiting_chat_scroll_arrows_move_the_painted_rows` stages
the parent, list and both arrow rects, pushes eight distinct rows, clicks DOWN
then UP, and compares the painted list region. It fails when a notify word is
changed or when the upper arrow no longer moves the viewport.

## Map arrows `0x1620000C`/`0x1620000D`

`FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`) calls `FUN_004bb570(-1)` for
`MAPLEFT` and `FUN_004bb570(1)` for `MAPRIGHT`, each followed by sound
`FUN_00551870(6, 0)`. Both cycle arms sit behind the master byte
`DAT_0077cd30` and the `FUN_00556680(0)` idle check. The step helpers and the
four skipped stage words are already pinned in `docs/parity/coverage/waiting.md`
(`ev_c9d69d84…`, `ev_df240aa2…`).

Guard `tier1_map_arrows_step_the_room_word_only_for_the_master` stages both
arrows plus `TEXT_SWAIT_MAPNAME`, checks the painted caption moves on LEFT and
returns on RIGHT for a master, then checks a guest click leaves both the room
word and the caption unchanged. Removing the role filter makes it fail.

## Second wave: speed arrows `0x16200064`/`0x16200065`

`FUN_004ac280` (VA `0x4ac280`, file `0xac280`, batch
`ev_28ffe9c8…`) forwards codes it does not own to `FUN_004b81e0`; the
Waiting dispatcher `FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`,
batch `ev_737b6e4c…`) in turn leaves the two speed codes to the first
arm `FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`, same batch).

`FUN_004b7c60` answers code `0x16200064` only while the global speed
word at `0x779808` is nonzero: it subtracts one, copies the result to
the second speed word `0x7789e9`, and rebuilds the LEVEL caption word
at `0x768570` as `0x7789e7 * 0xc + 1 + speed` (the `& 0xff` form on the
first write). When the high nibble mask of the mode word `0x7789d8`
is set, the caption instead uses `speed + 0x25`. Code `0x16200065`
answers only while the same global is below `0xb`; it adds one and
repeats the mirror. The arm ends after the caption refresh: it writes
no outgoing packet, which is why a speed press must leave the wire
quiet. Our `step_waiting_speed` uses `0..=11`, mirrors the room speed
and any staged pick, and never queues a send.

`FUN_0048bcf0`/`FUN_0050dd90` lookups in this arm only refresh control
art; no room field or socket write follows them. The guard presses the
two staged `.bnd` rects, then reads the mirrored room byte and the
repainted `IDC_IMAGE_SWAIT_SPEED_NUM` region.

## Second wave: first skill ring `0x16200050`/`0x16200051`

In `FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`, batch
`ev_737b6e4c…`) the pair `0x16200050`/`0x16200051` reaches
`FUN_004bb760` only when both the control word at `+0xda` and the
global at `0x778a5c` are zero; the second and third pairs go to
`FUN_004bbb30` (VA `0x4bbb30`, file `0xbbb30`) and `FUN_004bbf20`
(VA `0x4bbf20`, file `0xbbf20`) under the same control-word check.
The two globals gate skill-readiness notices, not the ring selection
itself.

`FUN_004bb760` (VA `0x4bb760`, file `0xbb760`, batch
`ev_737b6e4c…`) holds the selection word at control `+0x35c`. The
owned-item vector runs from `0x779610` to `0x779614` with a `0xc`
stride: the item id is the word at `+4` and the count is the 16-bit
word at `+8`. LEFT (`0x16200050`) decrements and wraps to `count - 1`
when the word goes negative; RIGHT (`0x16200051`) increments and wraps
to zero once the word reaches `count`. The selection then drives ring
control `0x16500058` and the count caption `0x1640005e`, whose digits
are padded to three characters; zero count prints the all-blank form.
Slots two and three use the same rule at control words `+0x360` and
`+0x364`, vectors `0x779620..0x779624` and `0x779630..0x779634`, and
captions `0x1640005f`/`0x16400060`; both rewrite a `999` caption with
a fixed format. None of these arms sends a packet.

`FUN_004b2540` (VA `0x4b2540`, file `0xb2540`, batch
`ev_28ffe9c8…`) owns the two skill-select codes `0x16202056` and
`0x16202057` separately: it reads the first byte of the item vector,
checks readiness and role words (`0x778a5c`, `0x77cd30`), and posts
animation ids `0xfb7`/`0xfd9`. That pair stays NONE in this lane: the
server fill of the item vector is still OPEN, so no from-boot guard
would pin an exe-owned item selection.

`FUN_004c0690` (VA `0x4c0690`, file `0xc0690`, batch
`ev_28ffe9c8…`) is the messenger arm for `0x1620006a`: it stores the
argument at control `+0x50c`, refreshes the two badge figures, then
the dispatcher posts one of its notice branches from the words at
`0x7684d8 + 4`/`+8`. That row also stays NONE here.

## Third wave: second and third skill rings `0x16200052..0x16200055`

Fresh REA batch
`ev_f07c9022d989b1d5b2511bbc657c548bf4b5769f88a4b39deb39f91d2cef94ff`
read `FUN_004bbb30` (VA `0x4bbb30`, file `0xbbb30`), `FUN_004bbf20`
(VA `0x4bbf20`, file `0xbbf20`) and their dispatcher `FUN_004b81e0`
(VA `0x4b81e0`, file `0xb81e0`) from the pinned 7.55 artifact.

The dispatcher splits the six skill codes at `0x16200052`: the first
pair reaches the arm already specced above, the second pair reaches
`FUN_004bbb30`, and the third pair reaches `FUN_004bbf20`. Both later
arms run only when the control word at `+0xda` is zero. Unlike the
first pair, these two branches do not test the readiness global at
`0x778a5c` before calling the arm; that global gates a different
notice path in the earlier branch of the dispatcher.

`FUN_004bbb30` owns `0x16200052` (LEFT) and `0x16200053` (RIGHT).
Its selection word lives at the control's `+0x360`. LEFT subtracts
one and, once the word goes negative, reloads `count - 1`; RIGHT adds
one and resets to zero when the word reaches `count`. The count comes
from the owned-item vector whose begin and end words are `0x779620`
and `0x779624`, divided by the `0xc` record stride. Each record holds
the item id in the word at `+4` and the count in the halfword at
`+8`. The chosen record drives ring control `0x16500059`; its count
text is written at caption `0x1640005f`, decimal, padded to three
characters. A zero count selects the no-skill art instead; the
all-nines caption is rewritten with the fixed rdata format.

`FUN_004bbf20` repeats the same pair rule for `0x16200054` (LEFT)
and `0x16200055` (RIGHT). Its selection word is `+0x364`, its vector
bounds are `0x779630`/`0x779634` with the same `0xc` stride, its ring
control is `0x1650005a`, and its caption is `0x16400060`. Both arms
end after the art and caption refresh. Neither reads a socket, queues
a packet, or writes an outgoing 4000 body, so a press is wire-quiet.

The in-repo `ScreenGame::skill_step_at` already maps the four codes
to slots 1 and 2 with `Previous`/`Next`; `WaitingSkillSlots::cycle`
uses the same decrement-wrap and increment-reset rule. This lane adds
no production port change: it pins that mapping through two tier-3
from-boot guards that stage the owned vectors explicitly, because the
server fill of those vectors stays OPEN (`docs/caption-sources.md`).

## Fourth wave: seat rows `0x16015023`/`0x16015027`, MUSELECT and MESSENGER

The fourth wave reads the remaining early NONE ids again from the pinned
executable: `EXTEND2` and `EXTEND6` in the seat grid, `MUSELECT`, and the
Waiting `MESSENGER` button. It ports no new arm behavior; the shell's seat
lookup, role-gated song dialog and lamp reset already hold these branches.
The guards pin those paths from boot with real staged rects.

Fresh batch `ev_9546963…` re-read `FUN_004b7c60` (VA `0x4b7c60`, file
`0xb7c60`), `FUN_004b8b90` (VA `0x4b8b90`, file `0xb8b90`) and their
dispatcher `FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`). The first arm
accepts every code in `0x16015022..0x16015029`; the second turns a code into
a zero-based seat by subtracting `0x16015022`, so `EXTEND2` names seat 1
and `EXTEND6` names seat 5. Acceptance needs an occupied row, a name of at
most `0x14` bytes and a name different from the local player's; a target
then goes to the whisper compose path. Neither arm writes a socket. This
is the same range already pinned in the seat section above; the fresh read
confirms the two endpoints the new guards exercise.

Fresh batch `ev_603e29…` re-read `FUN_004ac280` (VA `0x4ac280`, file
`0xac280`) and `FUN_004b2540` (VA `0x4b2540`, file `0xb2540`; the MUSELECT
case sits at file `0xb2622`, inside this procedure). The first dispatch
checks the local-role word at `0x77cd32`: a value of
`1` posts a refusal through `FUN_00478c90` with control code `0x16200003`;
otherwise it refreshes the two song controls `0x16500070`/`0x16500074`,
stops a running lamp animation through the `+0x15c` field, clears the local
field `+0x14d`, and, when the room-role word `0x77ee86` is `2`, posts the
scene-type-7 song dialog through the same UI router (with sound `0x22` and
the ranking notice when latch `0x779964` is set). It then sets `+0x14f` and
posts UI event `0xfd3`. The seated-in-room dispatch in `FUN_004b2540`
checks master byte `0x77cd30`; with the ranking latch clear it posts UI
event `0x7ee`, and with a loaded latch it calls the ranking helper, sound
`0x22` and the same type-7 dialog post. Both paths end at the UI router;
neither opens a socket or queues a wire body, which is why a MUSELECT press
must leave the gateway quiet.

The same batch re-read `FUN_004c0690` (VA `0x4c0690`, file `0xc0690`),
the arm the dispatcher calls for `0x1620006a`. It stores its argument at
control `+0x50c`, then loops over the two lamp controls `0x1650006b` and
`0x1650006c`. An argument of zero calls the animation stopper
`FUN_0042f4f0`; a nonzero argument starts an `800` ms animation through
`FUN_0042f400` only while the control field `+0x15c` is zero. There is no
socket read or write in this arm; the MESSENGER button resets the lamps
locally (earlier wave pin for the dispatcher case at file `0xb81e0`).

## Red proof (run, not reasoned)

Each `scripts/mutate.sh` mutation touched one production occurrence, failed an
assertion under `scripts/t.sh`, and was restored with a clean tree. No SKIP
line appeared in any run.

| guard | mutation | failing assertion |
|---|---|---|
| `tier1_extend1_click_names_the_guest_seat_zero_whisper_target` | seat range start moved to `WAITING_SEAT_FIRST_CODE + 1` | `left: None / right: Some((0, "SeatZero"))` |
| `tier1_waiting_chat_scroll_arrows_move_the_painted_rows` | `ChatScroll::Down => (current + 1).min(limit)` to `ChatScroll::Down => current` | DOWN top `left: 0 / right: 1` |
| `tier1_map_arrows_step_the_room_word_only_for_the_master` | drop the `is_room_master` filter on `map_step` | guest arena `left: Some(6) / right: Some(7)` |

| `tier3_live_waiting_speed_left_mirrors_and_repaints_the_lower_step_from_boot` | `Some(-1)` -> `Some(1)` on the staged LEFT rect | `LEFT from the wired speed 1 steps the mirror down to 0` (`left: 2`, `right: 0`) |
| `tier3_live_waiting_speed_right_stays_at_the_eleven_ceiling_from_boot` | RIGHT branch `Some(1)` -> `Some(-1)` | `RIGHT from the wired speed 10 reaches the XR ceiling` (`left: 9`, `right: 11`) |
| `tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot` | `1SKILLLEFT` step `Previous` -> `Next` | `LEFT from the first item wraps to the last owned item` (`left: Some(222)`, `right: Some(333)`) |
| `tier3_live_waiting_second_skill_arrows_wrap_the_staged_ring_from_boot` | `2SKILLLEFT` step `Previous` -> `Next` | `LEFT from the second-ring first item wraps to the last owned item` (`left: Some(555)`, `right: Some(666)`) |
| `tier3_live_waiting_third_skill_arrows_wrap_the_staged_ring_from_boot` | `3SKILLRIGHT` step `Next` -> `Previous` | `RIGHT from the third-ring last item wraps to the first owned item` (`left: Some(888)`, `right: Some(777)`) |

Exact commands and full lines for the speed/first-ring mutants:
`docs/parity/waiting-second-wave-guards.md`. The two third-wave commands
ran from the lane worktree with the pinned installed archive:

- `scripts/mutate.sh --file crates/o2jam-shell/src/screens/game/mod.rs --from '("IDC_BUTTON_SWAIT_2SKILLLEFT", 1, WaitingSkillStep::Previous)' --to '("IDC_BUTTON_SWAIT_2SKILLLEFT", 1, WaitingSkillStep::Next)' --test live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_second_skill_arrows_wrap_the_staged_ring_from_boot`
- `scripts/mutate.sh --file crates/o2jam-shell/src/screens/game/mod.rs --from '("IDC_BUTTON_SWAIT_3SKILLRIGHT", 2, WaitingSkillStep::Next)' --to '("IDC_BUTTON_SWAIT_3SKILLRIGHT", 2, WaitingSkillStep::Previous)' --test live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_third_skill_arrows_wrap_the_staged_ring_from_boot`

Both third-wave mutants exited 101 (`MUTATION RED`) with an assertion
failure (no `error[` line and no `SKIP` line); then `RESTORE`/`TOUCH`/
`REBUILD` and `TREE CLEAN` completed. The earlier three mutants also exited
101 with `TREE CLEAN`.

The fourth-wave mutants ran from the lane worktree with the pinned installed
archive. Each exited 101 with `MUTATION RED`, an assertion failure, no
`error[` line and no `SKIP` line; `RESTORE`/`TOUCH`/`REBUILD` and `TREE CLEAN`
completed after each.

| guard | mutation | failing assertion |
|---|---|---|
| `tier3_live_waiting_extend2_whispers_the_second_seat_from_boot` | `code - WAITING_SEAT_FIRST_CODE` -> `code - WAITING_SEAT_FIRST_CODE - 1` | assertion `left == right` failed: EXTEND2 must name the peer in seat one (`left: None`, `right: Some((1, "peer"))`) |
| `tier3_live_waiting_extend6_whispers_the_sixth_seat_from_boot` | `WAITING_SEAT_CODE_END = 0x1601_502A` -> `0x1601_5027` | assertion `left == right` failed: EXTEND6 must name the peer in seat five (`left: None`, `right: Some((5, "peer"))`) |
| `tier3_live_waiting_muselect_opens_the_song_dialog_for_the_master_from_boot` | `if mu_select && self.is_room_master()` -> `if mu_select && !self.is_room_master()` | `the master's staged MUSELECT rect mounts the song dialog` |
| `tier3_live_waiting_messenger_clears_the_lit_lamps_from_boot` | `self.chat.clear_messenger_lamp()` -> `self.chat.pulse_messenger_lamp(u64::MAX)` | `the MESSENGER press must clear the alert` |

Exact fourth-wave commands, each with one
`--test live_waiting_input_legs::live_waiting_input_tests::<guard name>`:

- `scripts/mutate.sh --file crates/o2jam-shell/src/screens/lobby_controls.rs --from 'usize::try_from(code - WAITING_SEAT_FIRST_CODE)' --to 'usize::try_from(code - WAITING_SEAT_FIRST_CODE - 1)' --test ...`
- `scripts/mutate.sh --file crates/o2jam-shell/src/screens/lobby_controls.rs --from 'pub const WAITING_SEAT_CODE_END: u32 = 0x1601_502A;' --to 'pub const WAITING_SEAT_CODE_END: u32 = 0x1601_5027;' --test ...`
- `scripts/mutate.sh --file crates/o2jam-shell/src/screens/game/mod.rs --from 'if mu_select && self.is_room_master() {' --to 'if mu_select && !self.is_room_master() {' --test ...`
- `scripts/mutate.sh --file crates/o2jam-shell/src/screens/game/mod.rs --from '            self.chat.clear_messenger_lamp();' --to '            self.chat.pulse_messenger_lamp(u64::MAX);' --test ...`

## Fifth wave: remaining early seat rows `0x16015024`/`25`/`26`/`28`

Fresh REA batch `ev_2cabcbfa9f61c5325104a29f71274ffbf732ba64afa17446656660adff8d8e21`
re-read `FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`) and
`FUN_004b8b90` (VA `0x4b8b90`, file `0xb8b90`) from the pinned 7.55
artifact. The first arm accepts a code strictly above `0x16015021`
and strictly below `0x1601502a`, so `EXTEND3` (`0x16015024`),
`EXTEND4` (`0x16015025`), `EXTEND5` (`0x16015026`) and `EXTEND7`
(`0x16015028`) all reach the whisper path. It copies at most `0x14`
bytes of the row name, discards an empty name or one equal to the
global nickname word at `0x77cd05`, and hands a surviving name to
the compose helper at `0x457bc0`.

The second arm requires the master byte `0x77cd30` and an idle
`FUN_00556680(0)`. It forms the seat by adding the wrapped constant
`0xe9feafde` to the code and taking the low byte, which is the
subtraction of `0x16015022`: `EXTEND3` names slot 2, `EXTEND4` slot 3,
`EXTEND5` slot 4 and `EXTEND7` slot 6. A seat record at stride
`0x2190` from `0x780fc1` must be occupied and carry a name other than
the local member's; otherwise the arm posts a notice instead. Neither
arm opens a socket, so these four presses leave the gateway quiet.

Our `waiting_seat_index` already has the inclusive lower bound and
the exclusive `0x1601_502a` end; `waiting_seat_at` derives the code
from the staged seat-parent ordinal. This wave ports no new arm
logic. It adds four tier-3 from-boot guards that drive the staged
`.bnd` rects and a scripted 3003 snapshot whose single peer sits in
the named seat. This pins the four remaining early rows that a
player reaches before the room's lower controls.

The two other non-DEAD NONE ids stay OPEN here. Fresh batch
`ev_cf0c26de85c725eaed0d78b7041ccfe9c6b87aa962e29a71febc11c8b5b28be1`
re-read `FUN_004b2540` (VA `0x4b2540`, file `0xb2540`). Its
`0x16202056` case uses animation id `0xfb7`, checks the local master
byte `0x77cd30` and the owned-vector count at `0x779610`/`0x779614`,
and posts the animation only when the control's ready word `+0xda`
is clear. The `0x16202057` case uses animation id `0xfd9` with the
same vector bounds but no master-byte test. Both cases read control
words `+0xd7`/`+0xdb`/`+0xdd` and call the animation helpers
`FUN_004f72e0`/`FUN_004f72b0`; neither writes a socket. The helper
frame semantics and the server fill of the owned vector are still
OPEN (`docs/caption-sources.md`), so no from-boot guard would pin
an exe-owned press. Next evidence step: decompile the two animation
helpers and capture a master/guest press pair against a staged
owned item before porting these two codes.

### Fifth-wave red proof (run, not reasoned)

Each command ran from the lane worktree with the pinned installed
archive. Every mutant compiled, failed one named guard with an
assertion, and was restored to a clean tree. No `error[` line and no
`SKIP` line appeared in any run.

| guard | mutation | failing assertion |
|---|---|---|
| `tier3_live_waiting_extend3_whispers_the_third_seat_from_boot` | `WAITING_SEAT_CODE_END` `0x1601_502A` -> `0x1601_5024` | ``assertion `left == right` failed: IDC_BUTTON_SWAIT_EXTEND3 must name the peer in seat two`` (`left: None`, `right: Some((2, "peer"))`) |
| `tier3_live_waiting_extend4_whispers_the_fourth_seat_from_boot` | staged seat code `+ ordinal as u32` -> `+ ordinal as u32 + 1` | ``assertion `left == right` failed: IDC_BUTTON_SWAIT_EXTEND4 must name the peer in seat three`` (`left: None`, `right: Some((3, "peer"))`) |
| `tier3_live_waiting_extend5_whispers_the_fifth_seat_from_boot` | `code - WAITING_SEAT_FIRST_CODE` -> `code - WAITING_SEAT_FIRST_CODE + 1` | ``assertion `left == right` failed: IDC_BUTTON_SWAIT_EXTEND5 must name the peer in seat four`` (`left: None`, `right: Some((4, "peer"))`) |
| `tier3_live_waiting_extend7_whispers_the_seventh_seat_from_boot` | `WAITING_SEAT_CODE_END` `0x1601_502A` -> `0x1601_5028` | ``assertion `left == right` failed: IDC_BUTTON_SWAIT_EXTEND7 must name the peer in seat six`` (`left: None`, `right: Some((6, "peer"))`) |

Exact commands (`<guard>` is the row's guard name):

- `scripts/mutate.sh --file crates/o2jam-shell/src/screens/lobby_controls.rs --from 'pub const WAITING_SEAT_CODE_END: u32 = 0x1601_502A;' --to 'pub const WAITING_SEAT_CODE_END: u32 = 0x1601_5024;' --test live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_extend3_whispers_the_third_seat_from_boot`
- `scripts/mutate.sh --file crates/o2jam-shell/src/screens/game/mod.rs --from 'let code = super::lobby_controls::WAITING_SEAT_FIRST_CODE + ordinal as u32;' --to 'let code = super::lobby_controls::WAITING_SEAT_FIRST_CODE + ordinal as u32 + 1;' --test live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_extend4_whispers_the_fourth_seat_from_boot`
- `scripts/mutate.sh --file crates/o2jam-shell/src/screens/lobby_controls.rs --from 'usize::try_from(code - WAITING_SEAT_FIRST_CODE)' --to 'usize::try_from(code - WAITING_SEAT_FIRST_CODE + 1)' --test live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_extend5_whispers_the_fifth_seat_from_boot`
- `scripts/mutate.sh --file crates/o2jam-shell/src/screens/lobby_controls.rs --from 'pub const WAITING_SEAT_CODE_END: u32 = 0x1601_502A;' --to 'pub const WAITING_SEAT_CODE_END: u32 = 0x1601_5028;' --test live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_extend7_whispers_the_seventh_seat_from_boot`

All four exited 101 (`MUTATION RED`), then printed `RESTORE`, `TOUCH`,
`REBUILD`, and `TREE CLEAN`.
