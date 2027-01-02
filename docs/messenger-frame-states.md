# Messenger frame states — rest, hover, active (spec #315 story 20)

Version pin: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Art census: `Interface1.opi` sha256
`d66541198965d622ff0177b306d916885ae4d64ae07b2c2264fcbdd850d50584`.

The exe's **button language** is pinned by the Wine sweep in `docs/hover.md`
for room and planet chrome: rest paints a desaturated body frame 0, hover
repaints body frame 0 at full colour, and an active selection paints body
frame 1. No qualified pack mounts a Messenger sheet or captures its
hover/press pair (`docs/captures/journey-audit/315-messenger.md:60`); the
`N-FRAMES` row stays OPEN. The static record machine is pinned from fresh
7.55 code (`FUN_004f60c0`, `FUN_0042f5a0`, `FUN_0042f7c0`, `FUN_0042f850`,
`FUN_0042f810`, `FUN_004f6a30`, `FUN_004f6e20`, `FUN_004f6fd0`,
`FUN_004f7130`, paint `FUN_0042fff0`/`FUN_00416250`, pump `FUN_00476330`;
`ev_c0f1bd7b…`, `ev_300cbafd…`, `ev_3dd0998b…`, `ev_8f1dedd0…`): kind 0
(`code & 0xf000 == 0`) is style 6 with rest base `+0x168 = 0`, hover
`+0x164 = 1` (record 0), press `+0x148 + 1` (record 1 for a two-record
body), release back to `+0x168 + 1`; kind `0xb000` is style 7 with rest
base 1 (rest record 0, hover record 1, press last record); kind `0x2000`
clamps its active frame to `min(3, +0x148)`. The shell models that machine.
**Every sheet below has an OPEN exe rendered frame-state pair**; the staged
records alone are not a pin.

The six sheets stage from their `BOUND` blocks with parent-relative children
(#622, #624). `stage_at_parent_origin` adds the parsed `Dialog_*` frame origin
to each child rect, leaving the frame itself at its parsed origin. Sprite
records with nonzero anchors stay local to the frame: the Messenger record
painter adds the frame origin for those records, but paints a zero-anchor
bound body at its staged child rect. It never double-offsets a staged child.
The shared dialog painter always adds the origin and is not used for these
parks. A single-record style-6 body maps press to record 0, the same only
record hover paints; no second record is invented (ADR-0003).

| Sheet | Parsed rects / staged placements | Control records staged | States pinned by a pack? | Next evidence step |
| --- | --- | --- | --- | --- |
| `DIALOG_MESSENGER_MAIN` | 77 / 104 (`SET` clones) | Close, Friend/Note and four chat tabs, NoteSend, page arrows, Friend/Group ADD, Chat Up/Down, ChatRoomClose carry 2 records; chat tabs, alarms, Check and RemoveBox carry 3; OnOff carries 4 | No — geometry-only park (#622) | One qualified main-sheet mount with off/on/pressed crops per tab and send; name which of the 3/4-record bodies is the active face |
| `DIALOG_MESSENGER_FRIENDADD` | 6 / 6 | OK, CANCEL and SEARCH bodies carry 2 records | No — geometry-only park | Mount the sheet after a pinned nickname result; capture off/on/pressed OK, CANCEL and SEARCH |
| `DIALOG_MESSENGER_QUESTION` | 7 / 7 | Shared OK/CANCEL body carries 2 records | No — geometry-only park | Qualified QUESTION mount with the same body at both rects; capture off/on/pressed for each control |
| `DIALOG_MESSENGER_NOTE` | 13 / 13 | Close, Search, Send, Cancel, Reply and Save bodies carry 2 records | No — geometry-only park; NOTE SEND stays P0 until a wire pin (#664) | Mounted note compose/search sheet with off/on/pressed per button; keep the send opcode OPEN |
| `DIALOG_MESSENGER_POPUPMENU` | 6 / 6 | Five button bodies carry 2 records | No — the five actions are labeled no-ops (#669) | Mounted menu with one off/on/pressed crop per action; pair the action frame before any dispatch |
| `DIALOG_MESSENGER_INFORMATION` | 5 / 5 | OK body carries 2 records | No — the B8 MyRoom and W2 Room one-OK liveness sheets use `Dialog_Information` art; their Information-style origin cannot be transferred here (#345/#859) | Qualified Messenger INFORMATION mount with pointer and held OK crops; name the OK record pair |

## Composition rules

- The state selector is pure (`screens/game/messenger_frame.rs`) and follows
  the exe kind/style frame machine: `FUN_004f60c0` maps `code & 0xf000` to
  style 6/7/1/2/4, `FUN_0042f5a0` sets rest base `+0x168` and cap `+0x148`
  (styles 5/6/7 decrement the figure record count once), and paint uses
  `frame - 1` (`FUN_0042fff0`/`FUN_00416250`). State is keyed by sheet and
  code: a press armed on one sheet cannot light another that reuses the code
  (pump `FUN_00476330` keeps one active dialog, each dialog owns its
  controls' `+0x60` words). A held press/latch wins over hover.
- Kinds `0x1000` and `0xb000` latch `+0x60` on press and have no release
  reset in `FUN_004f6e20`; kind `0x2000` toggles `+0x60` on press and
  clamps to `min(3, +0x148)` (`FUN_0042f9b0(1)` / `FUN_0042f870(3, 0)`).
- `MessengerFrame::record` maps the frame word to record `frame - 1` and
  returns `None` when the word is zero or the staged figure lacks that
  layer. Style-6 rest base 0 does not repaint; style-7 rest base 1 paints
  record 0. No archive data is read by the selector.
- The painter consumes staged rects only (ADR-0003). A missing placement,
  figure, or record paints nothing; no literal sheet position is introduced.
- No Messenger sheet is mounted (`N-MOUNT`): the six parks stage for geometry
  and future frame work only. A live mount pin must land before a player can
  see these states; this document does not claim one.

## Guards

- `messenger_frame` unit tests pin rest, hover, active precedence, release
  and latching, kind/style setup and `+0x148` cap, foreign-sheet press and
  the single-record no-invented-record arm (`messenger_kind_mask_selects_the_exe_style_setup`
  guards the `FUN_004f60c0` kind table and `FUN_004f6fd0` hover arms).
- `messenger_hover_repaints_the_parent_relative_staged_record` composes the
  state selector with `paint_messenger_frame_record` on a synthetic
  parent-relative sheet: a zero-anchor cover and a locally anchored button
  both land once at the staged rect. It is a composition guard, not an exe
  pixel match; the table above stays OPEN until each A/B capture exists.
- `messenger_frame_states_stay_open_until_a_qualified_mount_pack` reads all
  six staged sheets through the live staging chain (skips without
  install-root), proves their control bodies carry records, and keeps every
  exe pin marker at `None`.

## Close verification: #626 against #675 (`ca857c4`)

| Acceptance part | Verdict | Evidence |
| --- | --- | --- |
| Rest, hover and active states exist and are visible on a staged control | MET | `messenger_rest_leaves_the_staged_stack_alone`, `messenger_hover_selects_the_first_record_when_the_sheet_carries_it`, `messenger_held_press_selects_the_second_record_over_hover`, `messenger_release_returns_the_control_to_hover`, `messenger_press_on_another_sheet_does_not_light_the_open_sheet`, `messenger_single_record_control_has_no_active_frame`; composition guard `messenger_hover_repaints_the_parent_relative_staged_record` paints both records at the staged child rect. |
| Parent-relative placement honors the parsed `Dialog_*` origin | MET | `messenger_hover_repaints_the_parent_relative_staged_record`; live chain `main.rs::run_play` -> `assemble_online_session` -> `session::OnlineSession::stage_live_art` -> `live_art::stage_live_scenes` -> `stage_messenger_sheets` -> `stage_messenger_sheet`. |
| The three states **match the exe** per sheet | OPEN — rendered pixels; static record machine pinned | No qualified mount capture names a rendered rest/hover/active record pair. `messenger_frame_states_stay_open_until_a_qualified_mount_pack` keeps every `messenger_frame_exe_pin` at `None`; the table above names the capture needed for each sheet. The selector now follows the fresh 7.55 statics (`ev_c0f1bd7b…`, `ev_300cbafd…`, `ev_3dd0998b…`, `ev_8f1dedd0…`), not the old stand-in. |

Red proof (this lane): temporarily mapping rest to record 0 failed
`messenger_rest_leaves_the_staged_stack_alone`; temporarily returning a fake
pin for the Main sheet failed
`messenger_frame_states_stay_open_until_a_qualified_mount_pack`. Both
guards passed again after the sabotage was reverted. The honest OPEN marker
is part of the close: #626's row is checked for the state machinery landed
by #675, with the exe frame pair still named as the next evidence step.

Statics re-pin red proof: all five P1 frame tests and the kind-mask guard
failed on the old stand-in selector (kind `0xb000` hover returned `Some(0)`
instead of `Some(1)`, 3-record style-6 press returned `Some(1)` instead of
`Some(2)`, kind `0x1000` release returned `Some(0)` instead of `Some(1)`,
style-7 foreign-sheet checks returned `Some(1)`/`None` instead of
`Some(2)`/`Some(0)`, single-record active was `None` instead of `Some(0)`,
kind `0x2000` hover returned `Some(0)` instead of `Some(1)`); all pass after
the kind/style/`+0x148` model landed.
