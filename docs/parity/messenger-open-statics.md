# Messenger open arms — static read (spec #315)

Static-first read of the three unchecked Messenger rows: in-game Q&A
(#1116), the Room friend-list control (#1125) and host BGM coexistence
(M24 / #1112). The decompiled 7.55 `OTwo.exe` is the spec. Screenshots
and rig frames are a regression net; none is claimed here.

Oracle: `OTwo.exe`, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA 6.10.1 / Ghidra 12.2, target bound to that hash. File offset =
VA − `0x400000`. Behavior below is paraphrase; no decompiled text is
reproduced.

## Story 49 (#1116) — Q&A sheet opens with the scene-2 rectangle

**Exe arm.** The window hub `FUN_005a5190` (VA `0x5a5190`, file
`0x1a5190`) handles `WM_APP+0x32` (`0x232`). It reads the posted UI-event
word through `FUN_00478a60`, checks the sheet-allowed word through
`FUN_00478ad0`, and calls `FUN_0045f480` when that word is `0x14`. The
same hub calls the cash-bill opener at `0x12` and the bingo opener at
`0x13`. Evidence: `ev_3a9eea7d0be2c1526d0d8b3f1dbbbcfb8317f6b546ff67585042d856ecafec74`
(callee list) and the decompiled hub in batch `ev_c814a4e9ecedbd8b8dceff29ae3db67f62a974862dafca5430c3864a02270411`.

`FUN_0045f480` (VA `0x45f480`, file `0x5f480`) first asks the shared
enable gate `FUN_00418d90`. If the gate is open and the stored web handle
at `DAT_00791e6c` is present, it sends `WM_CLOSE` (`0x10`) to that window
and clears the word. It then calls `FUN_0045f190` unconditionally — even
when no handle was closed. Evidence: batch
`ev_c814a4e9ecedbd8b8dceff29ae3db67f62a974862dafca5430c3864a02270411`;
earlier dossier `ev_286dc423cbdb57485c95d5c32cbc843bcf47a138f12fb237887289b873c54b98`.

`FUN_0045f190` (VA `0x45f190`, file `0x5f190`) reads the scene word from
`FUN_00478a00` and resolves control `0x85500002` through
`FUN_004337c0`. It copies four dwords from that record. When the scene
word equals `2`, it adds `0x32` (50) to dword 0 and to dword 2 — the x
and width fields — and leaves dwords 1 and 3 (y and height) alone. In
any other scene it copies the four dwords unchanged. It builds a form
body from the literal `USER_INDEX_ID=` followed by the global id at
`DAT_007689c3`, passes the rectangle, the Q&A URL literal
`http://o2jam.nopp.co.kr/client/mtm/ingame_1n1qna01.phtml?`, the body
and the resolved control object to `FUN_0057dac0`, and stores the
returned handle at `DAT_00791e6c`. On success it writes a sheet flag at
caller-relative `+0x180`, clears another word at `object + 0x1e8`, calls
`SetFocus`, then `FUN_005a8b20` to show and focus the two stored web
handles. A zero handle destroys the temporary control object through
its `+0xc` vtable slot and skips the flag/focus work. Evidence:
`ev_c814a4e9ecedbd8b8dceff29ae3db67f62a974862dafca5430c3864a02270411`;
resolved callee list `ev_925857c7bae406401bcf88c5477400fc2dda1ff0c8f8435c9d99fa1e576b2410`.

`FUN_005a8b20` (VA `0x5a8b20`, file `0x1a8b20`) shows each non-null
stored handle with `ShowWindow(...,5)`, updates it, and focuses it; it
returns `1`. Evidence: batch
`ev_daa69a56c9dd715ee9a0901eb5c977dfaa2a34b8b0dc3f09f41b1d3414a010db`.

**Port.** `qa_rect_delta_for_scene` and `QaRectDelta` in
`crates/o2jam-shell/src/screens/messenger.rs` carry the two `0x32`
deltas; `WebSheetHost::open` applies them only to `WebSheet::PlayingQa`
and records them on `WebSheetTransition`. The legacy scalar
`qa_rect_shift` is the x delta, so existing callers keep their value.
`ScreenGame::stage_native_web_ui_event` is the live shell arm. The URL
is a labeled blank stand-in (`NativeEventPage::InGameQa`), not embedded
web content (#948).

**Guards.** `screens::messenger::tests::tier0_qa_sheet_open_shifts_x_and_width_only_in_scene_two`
pins `(x, width) == (50, 50)` at scene 2 and `(0, 0)` elsewhere, using
test-local literals. `live_input_legs::live_input_leg_tests::tier3_live_qa_sheet_opens_with_the_exe_x_and_width_deltas_from_boot`
boots through the live gateway into Playing, then stages the `0x14`
event and asserts the same deltas on the transition produced by
production code. Content, questions and outbound links stay OPEN.

**Contradiction kept.** The exe tests scene `2`; this repo's options
table names `2` Room and `11` Playing. The port follows the exe and the
story's "Playing offset" wording stays an unresolved label, not a
silent scene rewrite.

## Story 58 (#1125) — Room friend-list control construction

**Exe arm.** `FUN_0057f5f0` (VA `0x57f5f0`, file `0x17f5f0`) calls the
base initializer `FUN_0057dd20`, installs the `CWebFriendCtrl` vftable
at object dword 0, and writes three trailing dwords at slots
`0x407`/`0x408`/`0x409` (byte offsets `0x101c`/`0x1020`/`0x1024`) with
values `1`, `0`, `0`. It returns the object pointer. Fresh decompile:
`ev_108d183e5c2a9f89b8787dec514636615b52ad301fa8933e61ffbf5bb665da30`;
earlier pin
`ev_b8a0bed98a19eb11ff6a69c3df8ec53338616cee1cc26a1c2b73f8b1`.

`FUN_00495710` (VA `0x495710`, file `0x95710`) is the Room-enter
builder. It resolves control `0x13500047` and widens its left and right
sides by seven each, writes the literal prefix
`http://game1.o2jam.com/gamefind_new/gamefine_main.asp?USER_INDEX_ID=`,
appends the global id at `DAT_007689c3`, then appends `&GiftOn=F` when
`(DAT_0076fc90 − DAT_0076fc8c) / 0x24` is zero and `&GiftOn=T`
otherwise. It calls `FUN_005f234b(0x1028)`; only a nonzero result leads
to the friend constructor. The builder passes the widened rectangle,
the body string, a zero argument and the constructed object to
`FUN_0057dac0`, stores the handle at `DAT_00791e68`, clears the
`object + 0x1e8` word when a handle exists, and destroys the object via
its `+0xc` slot on failure. Evidence:
`ev_108d183e5c2a9f89b8787dec514636615b52ad301fa8933e61ffbf5bb665da30`;
earlier builder pin
`ev_b62e2c0bd60eb1f26551babcc1bd555d6c574f70a13eacb2eeceec6a471ac059`.

**Port and guard.** `NativeRoomFriendHost::mount`,
`RoomFriendConstruction` and the `ROOM_FRIEND_*` constants in
`crates/o2jam-shell/src/screens/messenger.rs` carry the vftable name,
the `[1, 0, 0]` trailing flags, the control code, the URL boundary,
the gift suffixes, the seven-pixel rect margins and the object width.
`live_room_chat_legs::live_room_chat_leg_tests::tier3_live_room_friend_sheet_carries_the_exe_trailing_flags`
boots into Room, mounts at `ScreenGame::open_room_user_sheet`, asserts
the whole builder shape and checks the staged DESC well is bare before,
inked while mounted and bare again after close. The tier-3 leg names the
mount seam hand-off; the exe's opener trigger is still unpinned.

**OPEN.** No `gamefine_main.asp` render, no wire capture and no runtime
gift source; next step is #405 plus a qualified Room frame with the
user-list sheet mounted. No page content is claimed.

## M24 (#1112) — host BGM while a sheet is open

**Exe arm (static negative).** The same hub `FUN_005a5190` routes the
three web-sheet UI codes (`0x12`/`0x13`/`0x14`) to the three openers and
then, in a separate branch keyed on the scene word, to Room/Payment/
Payment2 chrome (`FUN_00495a30`, `FUN_004f3d00`, `FUN_004f5020`). Its
resolved callee list has 18 entries; neither scene-music selector
`FUN_00551820` (`0x551820`) nor UI one-shot `FUN_00551870` (`0x551870`)
appears. The Q&A opener and its body have no direct call to either
selector either. `FUN_005a8b20` only calls `ShowWindow`, `UpdateWindow`
and `SetFocus` on the two stored handles. Evidence:
`ev_3a9eea7d0be2c1526d0d8b3f1dbbbcfb8317f6b546ff67585042d856ecafec74`,
`ev_c814a4e9ecedbd8b8dceff29ae3db67f62a974862dafca5430c3864a02270411`,
`ev_daa69a56c9dd715ee9a0901eb5c977dfaa2a34b8b0dc3f09f41b1d3414a010db`,
`ev_925857c7bae406401bcf88c5477400fc2dda1ff0c8f8435c9d99fa1e576b2410`.

**Limit of the negative.** Ghidra records one unresolved computed call
at `0x5a54d7` in the hub and one at `0x45f434` in `FUN_0045f190`; their
targets are unknown, so this is a resolved-call negative, not a proof
about every indirect target. A before/after audio capture on an owned
sink remains the Tier 4 step (`N-AUDIO`).

**Port and guard.** Room's scene record is 3, looped
(`docs/audio-cue-inventory.md`). The new guard
`live_messenger_legs::live_messenger_leg_tests::tier3_live_room_messenger_sheet_keeps_the_host_scene_cue`
boots through the live gateway, enters Room, attaches a contained null
sink that counts `set_scene_bgm` calls, cues the synthetic room record,
presses the staged Room Messenger control, paints the mounted sheet and
then presses OK. It asserts painted pixels changed while both the
latched selection and the sink's BGM call count stay unchanged. No
default audio device is opened.

## Status summary

| Story | Exe read | Port | Guard | Verdict |
|---|---|---|---|---|
| 49 / #1116 | FUN_0045f480 + FUN_0045f190, scene-2 x/w `0x32` | `qa_rect_delta_for_scene`, `WebSheetHost::open` | tier-0 constant pin + tier-3 boot leg | closeable for the delta; URL content stays OPEN |
| 58 / #1125 | FUN_0057f5f0 + FUN_00495710, trailing flags and builder shape | `NativeRoomFriendHost::mount` | existing tier-3 Room leg | closeable for construction; opener/page stays OPEN |
| M24 / #1112 | resolved-call negative in 0x5a5190/0x45f480 plus 0x5a8b20 | synthetic room cue + null sink | new tier-3 Room press leg | client-side closeable; owned-sink A/B stays OPEN |

## Mutation proof (run, not reasoned)

All three mutations used `scripts/mutate.sh` with one occurrence each and
compiling `--to` values, then `scripts/t.sh` with a full path from `--list`.
No `SKIP` line appeared in any of these runs; the installed archives were
reachable in this worktree's data slot.

- Q&A delta: `width: QA_PLAYING_RECT_SHIFT` → `width: 0` in
  `crates/o2jam-shell/src/screens/messenger.rs`. Both the tier-0 and the
  tier-3 guard failed with `left: (50, 0)` / `right: (50, 50)`; exit 101,
  then restored clean.
- BGM coexistence: `post_myroom_notice` gained a call to
  `stop_bgm_for_focus_loss()` in
  `crates/o2jam-shell/src/screens/game/mod.rs`. The tier-3 Room guard
  failed with `left: None` /
  `right: Some(BgmSelection { record: 3, repeat: true })`; exit 101,
  then restored clean.
- Friend construction: `ROOM_FRIEND_TRAILING_FLAGS` `[1, 0, 0]` → `[0, 0, 0]`.
  `tier3_live_room_friend_sheet_carries_the_exe_trailing_flags` failed with
  `left: [0, 0, 0]` / `right: [1, 0, 0]`; exit 101, then restored clean.
