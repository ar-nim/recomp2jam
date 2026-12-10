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

## Sixth wave: the two skill-selector arms and the seat-8 row

Same version pin as the header. Three fresh read batches, all through the
MCP against the one bound 7.55 target:

| batch | functions read | evidence |
|---|---|---|
| G | `FUN_0051a4f0`, `FUN_004b2540`, `FUN_004f72e0`, `FUN_004f72b0` | `ev_605880d533f9cb55c2312b522c86aac04844421fce9ff6e1b8c74193b46f24bf` |
| H | `FUN_004b4d30` (from VA `0x4b4ff7`), `FUN_004bd460` (from VA `0x4bd559`) | `ev_4c13a9e62ac854f7dcd4e103d5102fef109d6a1ff671d4dec273a1425e641918` |
| I | `FUN_005602a0` (from VA `0x560387`), `FUN_0056f900` (from VA `0x56fc4d`) | `ev_5d7ebc41dd0415455842d5ec987abd73ccf4bf32a3c56bb38ab97c6fcb9ddcd4` |

Reference sweeps: `xrefs` at `0x779610` (`ev_4c87dde98cb46476ecc776601ff9ec320943752d53b4f1124f1f433fc2f6f2d2`,
40 hits), at `0x779608` (`ev_f57e586011466d5568e5379358e57b51cf9c773f544b68debbc6938542b8e27e`,
none), and at `0x778a30`
(`ev_5047722f4ee99a22829ba6ac136ca05f4d37ecb4d1ca82088bed2b270ef3c5fe`,
160 hits, including the wire range `0x560xxx` and `0x56fxxx`).

**No row flips in this wave, and no code was added.** Both skill-selector
codes stay `NONE`, `EXTEND8` stays `NONE`, and the interaction inventory
was read but not edited (its `Waiting` row and the total row are
unchanged). The reason is the same one the fifth wave named, now narrowed
to a single missing fact; it is recorded below with the next evidence step.

### The animation helpers are pinned

`FUN_004f72e0` (VA `0x4f72e0`, file `0xf72e0`) reads one word: the
control's frame word at `+0x60`. It reads nothing else and writes nothing.

`FUN_004f72b0` (VA `0x4f72b0`, file `0xf72b0`) writes that same word as
`(argument + 1) & 1` — it stores the **complement** of its argument — and
then applies the frame through `FUN_004f6a30` with the new word. So the
pair is a two-frame press animation: a getter and a setter whose argument
is inverted before the store. Because of that inversion, a caller that
reads the word and passes `word == 0` restores exactly the word it read;
that is how both the selector arm and the role refresh below cancel the
animation without a third helper.

The fifth wave left this semantics OPEN. It is now pinned; it was one of
the two blockers on the two selector codes.

### What the two selector arms do (`0x16202056` master, `0x16202057` guest)

`FUN_004b2540` (VA `0x4b2540`, file `0xb2540`, batch G) owns both codes.
Taken together, in our words:

- Both codes first ask two readiness lookups: the code's own animation id
  (`0xfb7` for the master's selector, `0xfd9` for the guest's) and the
  global zero lookup. If either reports busy, the arm does not open a
  selection: with the selector control's `+0xdb` word at zero it reads the
  frame word, stores it at `+0xda`, re-applies it through the setter
  (which restores it, see above), then clears `+0xdb`.
- Otherwise the selection word at control `+0x35c` indexes the owned-item
  vector (begin `0x779610`, end `0x779614`, record stride `0xc`); a
  selection at or past the count trips the out-of-range helper `0x5f1eca`.
- If the selected record's **first byte is `8`**, the readiness word at
  `0x778a5c` is nonzero and the control's `+0xda` word is zero, the arm
  posts a notice (text at `0x649a58`) and rests the animation. This branch
  has **no role test**, so it answers for either role.
- The master's code then needs the master byte `0x77cd30`; the guest's code
  does not, so any role arms it.
- On the armed path the arm refreshes (`0x4bc310`) and counts a second
  vector (`+0x151`/`+0x152`, stride 8). An empty vector rests the
  animation, clears `+0xd7`/`+0xd8`/`+0xd9` and refreshes. Otherwise, when
  the mode word `0x7789d8`'s high nibble is zero or the control's `+0xdd`
  word is zero, it stores the current frame word at `+0xda` and posts the
  role's animation id (`0xfb7` / `0xfd9`). The last branch posts a second
  notice (text at `0x649a18`), rests the animation, clears the three
  selection words and refreshes.
- Neither code writes a socket, so a selector press must leave the gateway
  quiet.

### The two callers that shape the same words

`FUN_004b4d30` (VA `0x4b4d30`, file `0xb4d30`, batch H) is the role
refresh the fourth wave already used for the armed-frame set. It adds the
detail that decides whether the guest selector exists at all: with the
readiness word `0x778a5c` at zero it scans the owned vector and stops
at the first record whose first byte is `8` (scan VA `0x4b4fc5` ..
`0x4b50b6`). Finding a kind-8 record arms
the guest's `0x16202057`, the seven `0x16200050..56` arrows and cover
frames 2/2/0; reaching the vector end without a kind-8 record instead
disables the selector and sets all
three cover frames to 1. Correction 2026-12-11: the loop condition
was read as the find predicate; the listing
`ev_3c07431c469a2cee76ffa3359bade88efe29c9b32958e866822318c97783e92d` shows
the scan stops at the first kind-8 record and finding one takes the 2 / 2 / 0
branch. The master arm disables the guest selector,
disables the seven arrows, and rests `0x16202056`; that is the same
role-pairing our painter already applies.

`FUN_004bd460` (VA `0x4bd460`, file `0xbd460`, batch H) is the selection
initializer. It clears four words (`+0x35c`, `+0x360`, `+0x364`, `+0x368`)
and then walks the **equipped** list (`0x778a30`/`0x778a34`, stride 8:
item id at `+0`, count as a 16-bit word at `+4`, a kind byte at `+7` and a
flag byte at `+6`). For kind `1`/`2`/`3` it searches the matching owned
vector (`0x779610`/`0x779620`/`0x779630`, stride `0xc`) for a record whose
id word at `+4` matches, stores that index in `+0x35c`/`+0x360`/`+0x364`,
and remembers whether any equipped count was nonzero. It ends with
`+0x368 = 1` and a setter call when such a record exists, which is how the
frame word reaches its other phase after a room snapshot.

### Where the equipped list and the readiness word come from

`FUN_005602a0` (VA `0x5602a0`, file `0x1602a0`, batch I) is the 4024
handler our session already names. It reads a count, then per item one
32-bit word: the high nibble is a flag (the record's count word is zero
when the nibble is nonzero) and the low 28 bits are the item id. It looks
each id up in the catalog (`FUN_0052dba0`) and takes the catalog bytes at
`+10`/`+11`, finds or appends the record in the equipped list at
`0x778a30`, and stores a 16-bit count at record `+4` that is `1` when the
word's high nibble is zero and `0` when it is set — the nibble is a flag,
not part of the id. It then reads a
four-byte readiness word into `0x778a5c` and a one-byte seat. A seat below
8 that matches the local member stores the word at `0x77ee34`, otherwise
the arm scans **eight** member records (`0x77ee94 + i*0x2190`) for the
seat byte and stores the word at `0x780fc4 + i*0x2190` and
`0x780fc8 + i*0x2190`. A seat of 8 or more clears all eight. So the
readiness word the selector arm tests, the equipped list it counts, and
the eight-entry member table are all filled from this one message.

`FUN_0056f900` (VA `0x56f900`, file `0x16f900`, batch I) is a second
reader of the same equipped list, not used by the Waiting board: it maps
the equipped kind byte at `+6` (values 5, 6, 7, 9, 10, `0xb`) to a slot
number 1, 2, 3, 4, 6, 5 and reads the count at `+4`. Recorded here so the
next wave does not re-read it.

### Blocker that keeps both selector codes NONE

The readiness branch tests the **first byte of the owned record** (`== 8`),
and the role refresh scans the same byte (the scan stops at the first record whose kind byte is 8, and finding one takes the 2 / 2 / 0 skill branch; correction of 2026-12-11, listing `ev_3c07431c469a2cee76ffa3359bade88efe29c9b32958e866822318c97783e92d`). Our client
stages only ids and counts: `OnlineSession::stage_skill_item_ids` builds
`WaitingSkillItem { id, count: 0 }` from 4024/4026 and the shell's item has
no type byte. The writer of the three owned vectors is still not located:
all 40 references to `0x779610` sit inside the Waiting dialog family
(`0x4b2a…`–`0x4bdd…`), none in the wire or session ranges, and the
neighbouring word `0x779608` has no reference at all, so the fill does not
arrive through a direct reference to those words.

**Next evidence step (one step, both codes):** find the routine that fills
`0x779610`/`0x779620`/`0x779630` — most likely a shared list-fill helper
that takes the vector object's address as a parameter, reached from the
owned-item list reply next to `FUN_005602a0` — and read the byte it stores
at record `+0`. Only then can the readiness and role branches be computed
from real data, and only then is a from-boot guard honest. A staged ring
with an invented type byte would pin a value the exe never sees.

### Blocker on `EXTEND8` (`0x16015029`)

The exe side is pinned: `FUN_004b7c60` accepts the whole
`0x16015022..0x16015029` range, and `FUN_004b8b90` subtracts `0x16015022`,
so `EXTEND8` names seat 7. Seat 7 exists in the exe's data: the member
record table has eight entries (`0x780fc1 + seat*0x2190`, `docs/claims.md`
B42; the 4015 handler gates `slot < 8`; `FUN_005602a0` loops eight
entries at the 4024 site).

Our room model cannot hold it. The 3003 body carries exactly seven seat
records (`docs/codec-body-widths.md`, decoder `0x15cad0`;
`crates/o2jam-net/src/rooms/join.rs` reads seven), and
`JoinedRoom::seat_member`/`clear_member` only ever update a slot that
already exists. A scripted 3003 answer therefore cannot stage a peer in
seat 7, and a 3004 join naming seat 7 is dropped today. The staged
`.bnd` rect press reaches `ScreenGame::waiting_seat_at`, which finds no
slot with `index == 7` and answers nothing.

**Next evidence step:** find which arm seats the eighth member record —
either a room whose 3003 answer carries eight records, or the join
broadcast (`0x55ca00` family) naming seat 7 — then extend the room model
to that count and stage the peer. Forcing an eighth slot into a synthetic
answer would pin a room shape the wire cannot deliver, so this wave stops
here.

### Checks run

No new Waiting guard was added and no Waiting production file changed in
this wave, so there is no new Waiting mutation to quote: the two remaining blockers are missing
evidence, not missing assertions. `scripts/mutate.sh` proofs quoted in the
earlier waves still hold. The row-79 lane that shares this branch ran its
own three mutants; they are recorded in
`docs/parity/playing-edit-control-statics.md`.

## Seventh wave: the owned-list writer, the skill-selector notice and the eighth seat

Same version pin as the header. Fresh read batches, all through the MCP
against the one bound 7.55 target:

| batch | functions read | evidence |
|---|---|---|
| J | `FUN_0055a350` (whole body + instructions), `FUN_004a9b60`, `FUN_0052dba0` | `ev_92deb3c524c55a5963b50f188fed61d9591a8e13bf404bb4ff1d25b665f9a1db`, `ev_979b89b020ef4914a413e88a86f09a7629434bd645270c56697662946101cce2`, `ev_906d58e9b2d5bcf6febfd657fc041657289d7cd8838753799dad1cba3a6b8c2b` |
| K | `FUN_004b2540` (whole body) | `ev_f18d9b2f517d0a3b4fcb03cce16b2d6964a7233f7ee93daf4f08d0e48d9ec826` |
| L | `FUN_0055cad0` (3003), `FUN_0055d420` (3004) | `ev_5336dbe5254d48f17d33ad7ed0b4fa0789916c58000848416bc3de2d0fc881f3`, `ev_04663b11f7a41a8b503e3e59fc372fe4e0b5c5614de36fa6bc92f17514b3e82c` |
| M | `FUN_0052cff0` (the `Itemdata_Korea.dat` loader) | `ev_575d9d19e827b0a79ce6fc76d0cbed39853de577019c9b5be512c2f43733c442` |

Byte sweeps (Ghidra does not type these accesses, so the sweep is the
reference census): `0x77960c` (`ev_9e67e9a125bd77c7595c20861e5f1731335cfe8e72efe4ef048235b689347b35`,
16 hits), `0x77961c` (`ev_3d3d73b4a1f381da263dfa1df83c82a2b2b65f0a3578f391a681bdab9a4e0cb1`,
8 hits, two inside `FUN_0055a350`), `0x77962c`
(`ev_59ec24d29293e165559e3d08e9e74d5e7f86d4144e3839c3c7e814a40d2e4d8f`, 8 hits,
two inside `FUN_0055a350`).

### The owned-list writer is the 2001 handler, and the type byte is the catalog's

The three owned vectors are not one object each; they are entries of a
**four**-vector set whose objects start at `0x7795fc` and step `0x10`
(`begin` at object `+4`, `end` at `+8`). Waiters name a vector by
`0x7795fc + i * 0x10`, so `0x779610` is `i = 1`, `0x779620` is `2` and
`0x779630` is `3`. That is why a direct-reference search for `0x779610`
found only readers: the *writer* materialises the base.

The writer is `FUN_0055a350` (VA `0x55a350`, file `0x15a350`, batch J),
reached from the room dispatcher `FUN_00558080` (VA `0x558080`, file
`0x158080`) as the **2001** case (`cmp 0x7d1` at file `0x15828f`, block
`file 0x158424`). Its body, in our words:

- It reads the character record: gem/point/cash words, five stat words
  and one admin byte, then a count and that many 4-byte ids passed to
  `FUN_00537c10(i, id, 0)`.
- Two 16-bit-count sections of `0x24`-byte records (a kind word `0` then
  `1`) feed the gift list at `0x76fc88`.
- Three 4-byte words land at `0x768b50`/`54`/`58`.
- **Then the owned set:** a `0xc`-byte record is zeroed, its byte `+1`
  set to `0xff`, and for `i` in `0..4` the vector at `0x7795fc + i*0x10`
  is cleared (`FUN_00486980` with the same base) and given that blank
  record. With `0x768b80` nonzero it adds three records of type `2`
  (ids from the table at `0x6478f8`) and six of type `3` (table
  `0x647904`), each with count word `0x3e7`.
- **Last**, a 4-byte count and one `(4-byte id, 4-byte word)` pair per
  entry: the id is looked up in the item table (`FUN_00537e90` on
  `0x77ccbc`, `0xff` = unknown, pair skipped), the low halfword of the
  second word is the count (`FUN_00538240`), and the catalog record from
  `FUN_0052dba0` on `0x77b540` supplies **byte `+0xa` → record `+0`**
  and **byte `+0xb` → `shl 4` + `0x7795fc`, the destination vector**.
- The body ends with two 16-bit words at `0x76fc64`/`0x76fc66`.

`FUN_004a9b60` (VA `0x4a9b60`, file `0xa9b60`) is the shared
push-back: `this` in `ECX` is the vector object, the argument points at a
`0xc`-byte element, and it appends with stride `0xc` (slow path through
`FUN_004a9c70`).

`FUN_0052dba0` (VA `0x52dba0`, file `0x12dba0`) is the bounds-checked
index into the table at `0x77b540` with element stride **`0x184`**; the
loader `FUN_0052cff0` (file `0x12cff0`, batch M) fills each element by
reading the file row field by field — bytes `+4`, `+5`, then words
`+6`/`+8`, then bytes `+10`/`+11`, byte `+13`… — into the element at
`+4`, `+5`, `+6`, `+8`, `+10`, `+11`, `+13`, `+0x10`, `+0x14`, `+0x18`,
`+0x24`, `+0x28`, then the name/description strings and the 42 sprite
slots, before `rep movsd` copies the finished 388-byte element into the
vector.

So the join is pinned for the two bytes this lane needs: element
`+0xa`/`+0xb` are file-row bytes `+10`/`+11`, which our parser keeps
inside `AvatarItemRow::params[0]` (`read_u32le(bytes, row + 8)`).

The shipped `Itemdata_Korea.dat` (740 945 B) corroborates that join
without any binary: across all 1541 rows, `params[0] >> 24` takes only
`0..3` — exactly the four vector slots — and `params[0] >> 16` takes
`0..11`, with `0` for the 1487 non-ring rows. Category `1..3` holds only
54 ring rows (6 / 18 / 30), kind `8` only `절대잼짱반지x10/30/50/∞` (ids
1531..1534).

**Consequence for this repo:** the owned-ring lists arrive with the
**2001** answer's attributive item list, filtered through the local
catalog. They never arrive on 4024/4058. That is a model divergence
recorded below, not a wire question.

### The two selector codes' readiness branch (pinned) and what it posts

`FUN_004b2540` (VA `0x4b2540`, file `0xb2540`, batch K) owns
`0x16202056` (master) and `0x16202057` (guest); any other code falls
through to `FUN_004b81e0`. Read directly, per code:

1. Two readiness lookups (`FUN_00556680(0xfb7)`/`(0)` for the master,
   `0xfd9`/`0` for the guest). Either one nonzero rests the control
   (`+0xda`/`+0xdb` frame words) and drops the press.
2. Otherwise the control's `+0x35c` word indexes the **first** owned
   vector (`0x779610`/`0x779614`, stride `0xc`), bounds-checked through
   `FUN_005f1eca`.
3. `record[0] == 8` **and** `0x778a5c != 0` **and** `+0xda == 0` posts
   the notice at `0x649a58` and rests the animation. This test has no
   role gate, so it answers for either code.
4. Else the master code needs `0x77cd30`, then refreshes, counts the
   vector at `+0x544`/`+0x548` (stride 8) and either rests (empty) or
   arms: it stores the frame word at `+0x368` and posts animation
   `0xfb7`. With `0x7789d8 & 0xf0000000` set and `+0x374` nonzero it
   posts the second notice at `0x649a18` instead.
5. No socket write on any arm.

The two notice texts, decoded from the shipped bytes (CP949):

- `0x649a58`: `이미 슈퍼방장이 적용된 상태에서는 슈퍼방장 아이템을 사용할 수 없습니다..`
  ("a super-manager item is already applied, so it cannot be used again").
- `0x649a18`: `랜덤 곡 선택 시에는 프리미엄 스킬을 사용 할 수 없습니다.`
  ("a premium skill cannot be used while a random song is selected").

So the record kind the ring arms key on is the **super-manager ring**,
and the `0x778a5c` word is the "already applied" state, which the 4024
handler `FUN_005602a0` writes.

**Ported this wave:** the kind byte on `WaitingSkillItem`, the catalog
accessors `AvatarItemRow::ring_kind()`/`ring_category()`, the catalog
join `ScreenGame::stage_owned_ring_items` (called from
`main.rs::stage_online_identity` with the 2001 attributive pairs), the
`0x778a5c` word (`ScreenGame::set_waiting_skill_word`, written by the
4024 arm), and the branch-3 notice
(`waiting_skill_press_notices` + `WaitingWireCaption::SuperManagerSkillInUse`).
The press is resolved the way the dispatcher resolves it: by the role's
control code (`0x16202056` for the master, `0x16202057` otherwise), not
by a rect id. Branch 4 stays OPEN: it needs the `+0xda` frame word, the
`+0x544` vector and the animation consumer of `0xfb7`/`0xfd9`, and this
client has no ring-select dialog to arm.

### The eighth seat: seven records, eight seats, and the 3004 arm

`FUN_0055cad0` (VA `0x55cad0`, file `0x15cad0`, batch L) is the 3003
handler. On success it reads one byte, the room title, a 16-bit mode
word (masked `0xfff`, the high nibble shifted into `0x7789d8`), three
speed/mode bytes, one byte and the `0x778a5c` word; it marks the local
seat taken (`(&0x778a16)[DAT_0077cd04] = 1`), skips a 4-byte count, and
then loops **exactly seven** times reading a seat byte and a 4-byte
state word, refusing a seat byte above 7 (`0xbbd` notice). A state of 1
reads the full member record and stores its tail at
`0x780fc4 + seat*0x2190`. After the seats it reads the room's ring id
list (catalog bytes `+0xa`/`+0xb`, then `FUN_004c0730`) and two
trailing words.

`FUN_0055d420` (VA `0x55d420`, file `0x15d420`, batch L) is the 3004
join. It reads **one seat byte**, accepts any value below 8, writes the
state byte at `0x77eec3 + seat*0x2190` (clearing an `8` state and its
playing count first), reads the whole member record into the row, and
posts `(0x12, 0xbbc, seat)`. There is **no precondition on the seat
already existing**.

Two facts follow, and both are now ported:

- A 3003 answer carries seven seat records because the local member's
  own seat is marked separately from the client's own member index; the
  table it fills spans eight seats (`docs/claims.md` B42).
- A peer who joins a seat the answer never listed — seat 7 when you
  joined a room where nobody sat there — is seeded by the 3004 arm.

`JoinedRoom::seat_member` now adds an absent seat in index order and
refuses a seat at or past `WAITING_SEAT_COUNT = 8`; the 3004 decoder
refuses that width too (the exe drops it, so no clamping into another
row). Guard
`tier3_live_waiting_extend8_whispers_the_eighth_seat_from_boot` boots,
lets the gateway broadcast one 3004 join at seat 7 right after the 3003
answer, then presses the staged `EXTEND8` rect.

### Contradiction: our 4024/4058 staging of ring rows

`OnlineSession::stage_skill_item_ids` stages the 4024/4058 id lists into
the ring slots and two tier-2 guards pin that
(`skill_list_stages_the_wire_item_ids_in_the_first_slot`,
`extended_skill_list_stages_the_wire_item_ids_in_the_second_slot`). The
exe does not: `FUN_005602a0` writes the equipped list at `0x778a30` and
the `0x778a5c` word, and every write to the owned set comes from the
2001 handler this wave pinned. The rows staged from the wire therefore
carry the catalog's ordinary-item kind `0`, so they can never reach the
super-manager branch; the divergence itself stays recorded here rather
than silently removed, because re-sourcing the ring rows means reworking
the two tier-2 guards and the room's own `skills` field in the same
change.

### Guards added this wave, with mutations run

| guard | mutation | failing assertion |
|---|---|---|
| `tier3_live_waiting_extend8_whispers_the_eighth_seat_from_boot` | `JoinedRoom::seat_member` keeps its "seat must exist" early return | ``assertion `left == right` failed: EXTEND8 must name the peer in seat seven`` (`left: None`, `right: Some((7, "eighth"))`) |
| `tier3_live_waiting_master_skillsel_posts_the_super_manager_notice_from_boot` | `WAITING_SUPER_MANAGER_SKILL_KIND` `8` -> `7` | ``assertion `left == right` failed: the master selector must post the pinned 0x649a58 notice`` (`left: None`, `right: Some("이미 슈퍼방장이 적용된 상태에서는 슈퍼방장 아이템을 사용할 수 없습니다..")`) |

Exact commands:

- `scripts/mutate.sh --file crates/o2jam-net/src/rooms/mod.rs --from '<seat lookup with insert>' --to '<seat lookup only>' --test live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_extend8_whispers_the_eighth_seat_from_boot`
- `scripts/mutate.sh --file crates/o2jam-shell/src/screens/lobby_controls.rs --from 'pub const WAITING_SUPER_MANAGER_SKILL_KIND: u8 = 8;' --to 'pub const WAITING_SUPER_MANAGER_SKILL_KIND: u8 = 7;' --test live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_master_skillsel_posts_the_super_manager_notice_from_boot`

Both printed `MUTATION RED` and exited 101, then restored a clean tree.
Unit pins beside them: `o2jam-net` `seat_table_tests` (five rows) and
`o2jam-shell` `skill_selector_tests`.

### What still stays OPEN

- Branch 4 of the selector arm: the `+0xda` frame word, the `+0x544`
  vector and the animation consumer of `0xfb7`/`0xfd9`. Next step: follow
  the posted animation id to the dialog it mounts, then port the ring
  selection dialog before the armed half can be staged.
- The catalog tail alignment: `FUN_0052cff0` reads file byte `+21` alone
  and 4-byte words at `+22` and `+26`, while `parse_avatar_item_table`
  reads `params[2]` at `+21` and `params[3]` at `+25` with `flag_b` at
  `+29`. Both cover bytes `21..29`; only the `+8..+12` window this wave
  uses is unambiguous. `myroom_record_slot` (`params[2] >> 24`, i.e. file
  byte `+24`) and `costume_bonus_percent` ride the unverified half.
  Next step: re-read the loader's writes at those offsets and re-pin the
  row tail.

## Eighth wave: the scrollbar composite's four strip codes

The last five Waiting `NONE` rows of
`docs/parity/interaction-gap-inventory.md` are `IDC_STATE_WAIT`
(`0x16000000`) and the four strip children of the Waiting chat scrollbar:
`SCROLLUP` (`0x16200038`), `SCROLLDOWN` (`0x16200039`), `SCROLLBAR`
(`0x1620003A`) and `SCROLLRANGE` (`0x1620003B`). Fresh reads for this wave:

- `ev_bedf98f704177132924c3c775e29b9378d049839017e3bf7d97da6520957ef07`
  — `FUN_0050e8d0` (the scroll control's press pump).
- `ev_64ec28204401eab51185afa5c0e42870cfea278606249b716b84555acb95dd72`
  (the ±1 line wrapper), `ev_567e28ee3854bf77b2b58b7ece0147da2ea2f2a28bb5226acf471ad431cea0f2`
  (the absolute setter and motion tick), `ev_e3843f574f2edc7993deec3734a5948223e37f51afd7d48663d4c2b5db235145`
  (the apply-and-notify method), `ev_1e82df3e535cf7d2b696afd130c86b302fea05836e3be42688b0a18563990cfe`
  (the range/page seeding call).
- `ev_ef0333c3955679df7c8ecda51d69be0746b54757cb7a2da50b1c0579a8633135`
  — the two Waiting parent arms and the row store (fresh read).
- Four-byte `.text` searches for the strip codes:
  `ev_5dbee59b591dd23bdd32124bcb03873ff313c31c0c5ebdd539fbf81dbc28acfd`
  (`0x16200038`), `ev_a76d018edeaca92958baa1409e258eec5ca7c447e2bacd11adf730645e214734`
  (`0x16200039`), `ev_36137849ec7ecccf55528cd3b20836fcace4e679bd0090d80674e8973a877b99`
  (`0x1620003A`), `ev_f01e8c5b46ecf16048b4bc4dadc9d7081dd71546ba2d2637056683d059774c5e`
  (`0x1620003B`). Each is zero matches over the 2,351,104 bytes of
  `.text`, so none of the four is a dispatch case.

### The press pump handles the strip, and the parent arms carry the delta

`FUN_0050e8d0` (VA `0x50e8d0`, file `0x10e8d0`) drains the control's
message queue. On mouse message kind `1`, while the capture word
`+0xc4` is clear, it tests four rects in order (the decompiler spells that
field as `in_ECX[0x31]`):

| rect | field | hit effect |
|---|---|---|
| track pair | `+0xa8` | set capture `+0xc4`, `FUN_00547cd0`, press the child face under the cursor (`FUN_00548940`) |
| control | `+0x98` | set capture `+0xc4`, `FUN_00547cd0` |
| first arrow | `+0x78` | press face 0 (`+0x14` array), repaint, step `FUN_0050ebf0(-1)` |
| second arrow | `+0x88` | press face 1 (`+0x14 + 4`), repaint, step `FUN_0050ebf0(1)` |

Kind `2` clears the capture, and kinds `5`/`0xc` clear the pressed face.
The step wrapper `FUN_0050ebf0` (VA `0x50ebf0`, file `0x10ebf0`) calls
`FUN_0050ec20` (VA `0x50ec20`, file `0x10ec20`) with `n * ` the double
at `+0xc8`. The setter keeps the thumb `+0xb8` where it stands unless the
requested amount is at least one whole line wide, then adds the whole
pixel part of that amount, clamps the result to `[0, +0xbc - +0xc0]`
(range minus page) and notifies the difference through
`FUN_0050ee50(thumb_delta, 1)`. The double is seeded by
`FUN_0050f030(param_1 = range, param_2 = page)`: with `+0xbc > +0xc0` it
stores `(track length - thumb length) / (range - page)`, else `0`.

`FUN_0050ee50` (VA `0x50ee50`, file `0x10ee50`) is where the parent hears
about it. It lays the thumb rect from the track origin, and then, only
when its notify flag is set:

- delta > 0: parent virtual call `(0xd, own code at +0x10, 0x13, delta)`;
- delta < 0: parent virtual call `(0xe, own code at +0x10, 0x14, delta)`;
- delta = 0: no call.

The Waiting parent arms are the plain ones: `FUN_004b9a10` (VA `0x4b9a10`,
file `0xb9a10`) acts only when the word is `0x13`, the parent code is
`0x1602102a` **and** the lookup `FUN_0048bcf0(0x1680002b)` hits, then
calls `FUN_0050fcc0(delta)`; `FUN_004b9a60` is the same body for `0x14`.
The row store `FUN_0050fcc0` (VA `0x50fcc0`, file `0x10fcc0`) adds the
delta **as received** into `row * 0x6a5c + 0x6a48`, clamps it against
`+0x6a44`/`+0x6a4c` and the `-0x66` viewport floor, and repaints.

So the four strip codes are not dead input and not dispatch arms: the
composite consumes the press and turns it into a parent delta, exactly as
`docs/parity/room-live-input-statics.md` § the scrollbar class pinned for
Room. The screening pin's `DEAD` for these rows means "no per-id dispatch
arm" and stays true; its earlier reading as "no hit area" is what this
wave corrects.

### What this wave ports, guards and leaves OPEN

Rows `0x16200038`/`0x16200039` become `LIVE`. The port already carries the
parent half (`ScreenGame::press_chat_scroll`, reached from
`ScreenGame::click_waiting_button` for these two codes through
`chat_scroll_for`), so no new production code was needed; a tier-3 leg now
drives it from boot:

- `tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot`
  (`crates/recomp2jam/src/live_waiting_input_legs.rs`): boot, join
  Waiting, scripted `WaitingUserMessage` rows on the same socket, paint
  until twelve rows land, then click the staged `0x16200039` rect — the
  viewport goes to row 1 and the staged list rect re-inks — then the
  staged `0x16200038` rect, which returns the viewport to row 0 and
  restores the ink. No opcode is queued.
- Mutation run: `scripts/mutate.sh --file
  crates/o2jam-shell/src/screens/game/mod.rs --from '            (WAITING_CHAT_SCROLL_DOWN_CODE, ChatScroll::Down),'
  --to '            (WAITING_CHAT_SCROLL_DOWN_CODE, ChatScroll::Up),' --test
  live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot`
  -> `MUTATION RED` (exit 101), failing at
  ``assertion `left == right` failed: the staged DOWN arrow steps one row``
  with `left: 0`, `right: 1`. One test ran.

Row `0x16000000` becomes `SEAM · VERIFIED · DEAD`: the staging guard
`state_container_self_rows_take_no_rect_beside_their_sibling_buttons`
(`crates/o2jam-shell/src/staging/tests.rs`) now covers `IDC_STATE_WAIT`
beside `IDC_BUTTON_SWAIT_BACK`. Mutation run: `entry_takes_rect` returns
`true` unconditionally -> `MUTATION RED` (exit 101) at `0x19000000 carries
a zero low word, so the exe stores the all-zero rect`. A four-byte search
for `0x16000000` over `.text` matches once, inside
`FUN_005d9db0` at VA `0x5d9e85`, and the listing there is
`MOV dword ptr [ESI + 0x88],0x16`: the match is the small immediate
`0x16`, not the code (`ev_36c21057bdd57e4c0601203004f3d3538c9a135568c67293e57ffc5efe67e593`,
`ev_d40f93532c850e837a48f06dbe9848f0c6be783a57e8a5a251eeaf8a50553db9`).

`0x1620003A` (`SCROLLBAR`, the track) and `0x1620003B` (`SCROLLRANGE`,
the thumb) stay `NONE`, but their basis moves from `DEAD` to `HANDLED`
for the same reason Room's did: the pump's track branch sets the capture
word `+0xc4`, the motion tick `FUN_0050e7c0` (VA `0x50e7c0`, file
`0x10e7c0`) clamps the cursor onto the track pair and calls
`FUN_0050ed00(cursor - track origin, 1)`. What still blocks a port is the
unit mismatch Room already recorded: the class moves a **thumb in pixels**
(`+0xb8`, limit `+0xbc`, length `+0xc0`, one line = the `+0xc8` double),
while our port keeps a **row index**, and nothing yet pins the mapping
between one line of the waiting chat list and one pixel of the track.
Next evidence step (unchanged in kind, now with numbers): read the list
control's paint side — the row height it divides the `+0x6a48` field by —
so one track pixel becomes one row, then port the capture word and guard
"track bottom reaches the last page, track top returns to row zero" the
way the Channel lane guards `0x8C02100C`.

One contradiction stays open rather than resolved: our constants name
`0x13` the up arrow's word and `0x14` the down arrow's, while the pump
sends `0x13` with a **positive** step (second sub-rect, `+0x88`) and
`0x14` with a negative one (first sub-rect, `+0x78`), and the arms add
the delta unsigned-of-sign into `+0x6a48`. Which staged code owns the
`+0x78` slot is not pinned by anything we have read, so the port keys the
step on the staged strip code (which the `.bnd` geometry names up/down)
and not on the notify word. A capture that presses each staged arrow and
reads the wire/paint direction would settle it.

## Ninth wave: the chat scrollbar's pixel-to-row mapping

The eighth wave left two things OPEN: which strip code owns which child
slot, and how one thumb pixel becomes one list row. Both are settled
here, from the control's own arithmetic. Fresh reads for this wave:

- `ev_94f0a8597c5459cfcf196f7fccd13318bc0eb85f66bb3497698e766483a6a904`
  — the set/notify chain and the list store: `FUN_0050ec20` (relative
  set), `FUN_0050ed00` (absolute set), `FUN_0050e7c0` (motion tick),
  `FUN_0050e8d0` (press pump), `FUN_0050f030` (range seed),
  `FUN_0050ee50` (apply and notify), `FUN_0050fcc0` (row store).
- `ev_e82807b3e2cca01ab1cb2a2986ada201aa411a478ed3e7de44aec58ded578b0c`
  — the constructor, the spec parser and the child arrange:
  `FUN_0050e240`, `FUN_0050e320`, `FUN_0050e4e0`, `FUN_0050edb0`.
- `ev_2883021f52bca67c1a128035c7d519b631c90446b34eb924e6b1c107822ec0c7`
  — the chat store: `FUN_00510730` (append one row) and `FUN_0050f990`
  (paint the rows).
- `ev_f9a5b7c07c53b059e1dd75f4f8f0290a16aae36727fc786a704929cb847c0589`
  — `FUN_00511ce0` (list reset, which divides the list rect by `0x11`)
  and the Room arms `FUN_00490690`/`FUN_004906f0`.
- `ev_b89427bcdbdce26dae792120a75c4f497d4955ec5aa2c35c91eede2369518878`
  — `FUN_004ba6c0` (the Waiting scene entry).

### Which child owns which slot

`FUN_0050e4e0` (VA `0x50e4e0`, file `0x10e4e0`) walks the composite's
child table at stride `0x11c` and copies child `i`'s rect to
`+0x78 + i * 0x10`. The class then treats `+0x98` as a rect it **moves**
to the thumb position and `+0xa8` as the pair whose top `+0xac` and
bottom `+0xb4` bound the cursor. The staged sizes decide the order, and
they are unambiguous:

| staged code | name | rect in `State_Waiting.bnd` | slot |
|---|---|---|---|
| `0x16200038` | `SCROLLUP` | `(0,0)-(18,18)` | `+0x78`, steps `-1` |
| `0x16200039` | `SCROLLDOWN` | `(0,87)-(18,105)` | `+0x88`, steps `+1` |
| `0x1620003A` | `SCROLLBAR` | `(0,18)-(18,36)` | `+0x98`, the **thumb** (18 px) |
| `0x1620003B` | `SCROLLRANGE` | `(0,18)-(18,87)` | `+0xa8`, the **track** (69 px) |

So the census had the last two roles swapped: `SCROLLBAR` is the thumb
face and `SCROLLRANGE` the track. And the top arrow is the slot that
steps `-1`, which settles the eighth wave's contradiction: the negative
step notifies **`0x14`**, the positive step `0x13`. `0x14` is the up
word and `0x13` the down word, the reverse of what our constants named.

### The control's numbers are authored, then overwritten by the row count

`FUN_0050e320` (VA `0x50e320`, file `0x10e320`) parses the control's
quoted `ControlList` value as `style page range` and stores page at
`+0xc0`, range at `+0xbc`, and one means vertical when the style is
`O2_SBS_VERT`. `State_Waiting`'s `IDC_SCROLL_SWAIT_CHAT` carries
`"O2_SBS_VERT 5 35"` (`Interface1.opi` file `0x4704271`), so the class
is built with page `5`, range `35`, vertical.

The authored range does not survive the scene. The Waiting entry
`FUN_004ba6c0` (VA `0x4ba6c0`, file `0xba6c0`) looks the control up and
seeds range and thumb to zero, then links the list: list `+0x1a8` holds
the control. Every appended chat row (`FUN_00510730`, VA `0x510730`,
file `0x110730`) raises the range by one while it is below 100 and
recomputes the scale; the message word and the row text live in 100-slot
rings indexed by the row count modulo 100. So for a chat of any length
below the ring:

> range = rows, page = 5, and the scale at `+0xc8` is
> `(track - thumb) / (rows - 5)` pixels per row.

`FUN_00511ce0` (VA `0x511ce0`, file `0x111ce0`) resets the list, and the
row count it hands the ring reset is `(bottom - top) / 0x11` off the
list's own rect (`+0x40`/`+0x48`): for the `LIST_SWAIT_CHAT` rect that is
`98 / 17 = 5`, the page the store clamps against and the number of rows
the paint inks — which pins our `WAITING_CHAT_VISIBLE_ROWS` from statics
rather than from the rig.

### One arrow press moves trunc(pixels per row) rows

`FUN_0050ebf0(n)` (VA `0x50ebf0`, file `0x10ebf0`) multiplies `n` by the
`+0xc8` double; `FUN_0050ec20` (VA `0x50ec20`, file `0x10ec20`) adds the
whole pixel part of that product to the thumb and clamps it to
`[0, +0xbc - +0xc0]`; `FUN_0050ee50` notifies the parent with the pixel
difference. The parent arm adds that number **as rows** to the row
offset `+0x6a48`. There is no row height in this chain: the class never
divides by 17, and the paint never divides by anything (`FUN_0050f990`,
VA `0x50f990`, file `0x10f990`, starts at `offset % 100` and inks one
row per `0x11` step).

So for the tutorial-scale chat the rig and our port used to step one
row, the exe steps more:

| rows | scale `51 / (rows - 5)` | rows per arrow press |
|---:|---:|---:|
| 5 or fewer | 0 (range not above page) | 0 |
| 6 | 51 | 51, clamped to the last page |
| 12 | 7.28 | 7 |
| 20 | 3.4 | 3 |
| 35 | 1.7 | 1 |
| 56 | 1.0 | 1 |
| 57 or more | below 1 | 0 (the press adds no pixel) |

That is the exe's own unit slip — a thumb-pixel delta spent as rows —
recorded as the behaviour, not corrected.

### A track or thumb press maps one pixel to one row

`FUN_0050e8d0` tests the track pair `+0xa8` first and the thumb rect
`+0x98` second; the track rect contains the thumb, so a press on the
thumb takes the track branch, which additionally presses the child face
under the cursor (`FUN_00548940`). Both set the capture word `+0xc4`
and neither steps. While the capture stands, `FUN_0050e7c0` (VA
`0x50e7c0`, file `0x10e7c0`) returns untouched while the cursor is
outside `+0xac`..`+0xb4`, then passes `cursorY - +0xac` to the absolute
setter `FUN_0050ed00` (VA `0x50ed00`, file `0x10ed00`), which stores it
after the `[0, range - page]` clamp and notifies the difference.

Consequences, all of them player-visible:

- one track pixel is one row: a press four pixels below the thumb top
  adds four rows;
- a press at the track bottom saturates the thumb at `range - page` (7
  for a twelve-row chat) and adds that many rows, which the store then
  clamps to the last page;
- the thumb jumps to the cursor: there is no grab offset, and pressing
  the thumb face behaves exactly like pressing the track under it;
- the store re-derives the thumb from the row offset after every change
  (`FUN_0050fcc0` tail: `range - (rows - offset)`, notify off), so a
  clamped jump leaves the thumb in sync.

The store itself clamps to `offset <= rows - painted rows`, floors at
`rows - 0x66` (the ring: an offset that would name an overwritten row is
lifted), and never goes below zero.

### What this wave ports, guards and leaves OPEN

Port (`crates/o2jam-shell/src/screens/lobby_controls.rs`):
`ScrollSpec` + `parse_scroll_spec` (the authored `style page range`),
`ChatScrollTrack` (live range, thumb limit, the pixels-per-row double,
the truncated line step, the pressed-thumb row delta, the store's thumb
re-derivation), `chat_scroll_offset` (the store clamps) and
`chat_scroll_top` (one press through them). `ScreenGame` gains
`press_waiting_chat_track`, and `click_waiting_button` routes
`0x1620003B` then `0x1620003A` through it before the arrows.

Guards:

| guard | file | mutation run (assertion, not a compile error) |
|---|---|---|
| `scroll_spec_parses_the_waiting_chat_parameter_string` | `lobby_controls.rs` | swap the two field reads -> `left: 35`, `right: 5` |
| `chat_scroll_notify_words_follow_the_step_sign` | `lobby_controls.rs` | `CHAT_SCROLL_UP_NOTIFY = 0x13` -> `left: 19`, `right: 20` |
| `waiting_chat_line_step_is_the_pixels_per_row_double_truncated` | `lobby_controls.rs` | `line_step` returns a fixed `1` -> `left: 1`, `right: 7` |
| `waiting_chat_track_press_maps_pixels_to_rows` | `lobby_controls.rs` | drop the thumb-limit clamp -> `left: 68`, `right: 7` |
| `chat_store_clamps_the_scroll_offset` | `lobby_controls.rs` | drop the ring floor -> `left: 2`, `right: 98` |
| `tier1_waiting_chat_scroll_arrows_move_the_painted_rows` | `game/mod.rs` | (seam; stages the composite the `.bnd` carries) |
| `tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot` | `live_waiting_input_legs.rs` | hard-code a one-row step -> `left: 1`, `right: 7` |
| `tier3_live_waiting_chat_scroll_track_press_maps_pixels_to_rows_from_boot` | `live_waiting_input_legs.rs` | ignore the press pixel -> `left: 0`, `right: 7` |

The eighth wave's leg asserted one row for a twelve-row chat because the
port stepped one row; the exe steps 7. The expectation is corrected
here, and both mutations are recorded: hard-coding a one-row step gives
`left: 1`, `right: 7`, while the eighth wave's own direction swap
(`WAITING_CHAT_SCROLL_DOWN_CODE` -> `ChatScroll::Up`) still reddens the
leg with `left: 0`, `right: 7`.

OPEN:

- **Room keeps a one-row arrow step.** *Settled by the Room lane:*
  `FUN_0048f360` calls `FUN_00510730` itself, so there is no Room-only
  writer, and `FUN_0048e990` seeds the same `FUN_0050f030(0,0)` pair. The
  Room page is `7`, its travel `71` px and its list box `119 / 17 = 7`
  rows, so it steps `trunc(71 / (rows - 7))` rows. The same lane found
  that both scenes fed a first-visible-row offset into a field their
  painters read as rows-hidden-below-the-newest; the conversion now sits
  in `chat_offset_from_hidden`/`chat_hidden_from_offset`. Record:
  `docs/parity/room-live-input-statics.md` § fifth wave.
- **The ring bound above 100 rows** (`offset` lifted to `rows - 0x66`)
  is ported, but no capture has exercised a chat longer than 102 rows;
  the paint side of the ring (`offset % 100`) is not ported at all —
  our port keeps the whole history and indexes it directly.
- **The child faces carry the composite origin** (closed by #1228): the
  four strip rects arrive at the control's own frame — up `496,451`,
  thumb `496,469`, track `496,469` 18x69, down `496,538` — because
  staging writes the parsed composite origin into every `SET` child it
  expands, the sprite-less track included
  (`staging::stage_chat_strip_faces`; `docs/geometry-audit.md` chat
  strip row). Clicks, the press origin and the thumb layout all read
  that one rect.

## Waiting chat strip — visible=5 variant (#1229)

The Waiting strip is the same control class as the Room strip, entered
through the `FUN_0048e990` family (Room entry VA `0x48e990`, file
`0x8e990`, ev `ev_0e431606b0ada59cc46a396fc5951a56e093fce0ac374b396df3f0772aa56482`):
the State_Waiting entry uses scroll parent `0x1602102a` and list
`0x1680002b` in place of Room's `0x13021016`/`0x13800014`, resets the
parent with `FUN_0050f030(0,0)` and the list with `FUN_00511ce0(0)`, then
seeds the list's visible word `+0x6a4c` from
`(rect bottom - rect top) / 0x11` (`FUN_00511ce0`, VA `0x511ce0`, file
`0x111ce0`, ev `ev_a3cd9a8e173444fdb94d08afe0ff936a027c82e07c8ed2a02a8759a1e0d118e6`).
Room's `IDC_LIST_SROOM_CHAT` stages 119 px (119/17 = 7); Waiting's
`IDC_LIST_SWAIT_CHAT` stages 98 px (98/17 = 5), and the authored page
agrees (`"O2_SBS_VERT 7 100"` vs `"O2_SBS_VERT 5 35"`).

The visible count enters the model in three places, all consuming
`ChatScrollFaces::*.visible_rows` (Room 7, Waiting 5):

1. Follow band — `chat_offset_after_append`: steps the offset one row only
   while `(rows - visible) - CHAT_FOLLOW_BAND_ROWS(2) < offset`.
2. Clamp ceiling — `chat_scroll_offset`: `rows - visible`, floored at
   `rows - 0x66`.
3. Thumb travel — `ChatScrollTrack::thumb_for_top` / `painted_thumb_travel`:
   `range - (rows - top)` clamped to `[0, range - page]`, then truncated
   pixel travel.

Our model consumes the per-screen visible count (`ChatScrollFaces::WAITING.visible_rows`),
so the Waiting variant (5 visible rows) is verified against the Room variant
(7). No code change was needed for #1229; the strip was already wired through
the parameterized seam.

OPEN nit: our count is the pinned constant `WAITING_CHAT_VISIBLE_ROWS = 5`
rather than derived from the staged 98 px rect. The derivation is the owner
rule (`.bnd` controls, code parses) and is the named next step.

## 2026-12-09 — the waiting-guest capture spec (the seat-grid gap)

The matched guest capture (`~/scratch/references-o2jam/waiting-guest/exe.png`,
native 800x600) is the seat-grid spec, from direct inspection:

- Seat 0: a DRESSED avatar figure standing in the card (green hat,
  full body), a red READY banner across the card bottom, the name
  plate `PL※kim7867` (the master; the red banner means READY).
- Seat 1: a pale avatar figure, an orange plate (the second member).
- Seats 2-7: EMPTY — the plain dark plate only; NO placeholder card,
  NO banner, NO level text.

Our divergence (the oracle's biggest: cells 1_0 74.4%, 2_0 72.2%,
0_1 ~69%): the walk staged placeholder bear cards on ALL EIGHT slots
with READY banners on 0/1/5 — wrong on every seat. The fixture now
stages seat 0 occupied + READY (the capture's banner; cell_0_0
60.6→55.9); the composition port (member avatar figure in the card,
the name plate, the banner per ready state, empty = plate only) is
the waiting-seat-composition wave, with the exe seat-paint arm to be
cited from the 3003 seat fill + the seat control paint.

B2 note (owner: "blank at rest, text on hover"): every reference
state swept (room, room-no-hover, room-hover, waiting-master,
waiting-guest) is at parity — the blank control is in NONE of the
captures. The exact-control question is posted on #1295; do not
guess (a keep-filter attempt regressed all 12 room cells and was
reverted).

## Rig batch 2 (2026-12-09) — change-title owner (#1223)

Stopped-state read not obtained this batch: the rig did not reach a clean
stopped frame in a hosted room, so 0x77ee86 / 0x77cd30 were not read for
master or guest. Verdict: OPEN. Statics already pin 0x77cd30 as the
master byte and 0x77ee86 as the member/seat word; the live read that
settles which word owns the change-title press remains the next evidence
step. Findings: ~/scratch/rig-batch2/findings.md.
