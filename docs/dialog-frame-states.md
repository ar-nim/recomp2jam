# Dialog frame states — rest, hover, active (spec #316 story 17)

Version pin: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.

The exe's **button language** is pinned by the Wine sweep in
`docs/hover.md` for room and planet chrome: rest paints a desaturated
body frame 0, hover repaints body frame 0 at full colour, and an active
selection paints body frame 1 without reacting to hover. The qualified
story-matrix packs for dialogs carry **rest frames only**; the row
`docs/captures/journey-audit/316-app-wide-dialogs.md:60` is BLOCKED and
asks for a hover/press A/B pair (#245 class). The shell applies the
language as a labeled stand-in for two-record push-button bodies: rest
leaves the staged stack alone, pointer hover repaints record 0, and a
held press on a control whose modal stays open repaints record 1. No
sheet below has a rendered hover/press A/B capture yet. The generic
staged-dialog release-inside click model and the create-room three-record
toggle faces are instead pinned from exe code in
`docs/create-room-click-model.md` (evidence IDs
`ev_5b4a063dccf1583caaac964ab77bd6d70b62c3d8f11527c799c83d7c2c6da9a5`,
`ev_7979d537fac93f02030cee85883958544b3b8f74ed2779598f6846d1798319f3`,
`ev_9ff611c68b8344914d97677e70b4bf1466f8f16408f298f7a339c612b44e64c2`,
`ev_914c96e6ba504efb6721df45cd13af0168035a108d869be7978396a15214f043`);
that is a static code read, not a rendered comparison, Wine run, or rig
oracle.

| Dialog | States pinned by a pack? | Next evidence step |
| --- | --- | --- |
| `DIALOG_QUESTION1` (quit confirm; OK / CANCEL) | No — rest only | One qualified quit-confirm pack with off/on/pressed OK and CANCEL crops; confirm the held record indices (release-inside dispatch is statically pinned in `docs/create-room-click-model.md`) |
| `DIALOG_INFORMATION` (relay notice, refused enter, Room fuse, Messenger liveness; OK) | No — rest only | One qualified one-OK pack with pointer and held-press crops; name the OK record pair |
| `DIALOG_OPTION_KEY` / `DIALOG_OPTION_SOUND` / `DIALOG_OPTION_GAME` | No — `B3`/`B4` are rest frames (`docs/captures/journey-audit/314-options.md:63`) | Hover/press each tab, SAVE, EXIT and selection button in one boot; record which settings draw frame 1 |
| `DIALOG_CREATEROOM` / `DIALOG_INPUTPASSWORD` | No rendered pair — create-room toggle faces and release model are statically pinned in `docs/create-room-click-model.md` | Qualified hover/press pack on the OK and edit controls in Room |
| `DIALOG_CHARGECASH` (X close over the Item Shop board) | No — b8 pins geometry only (`docs/parity/payment.md`) | Boot-3 X hover plus held-down crop with the b8 frame behind it |
| `DIALOG_CHANNEL_INFO` | No — rest and hover **row bar** are pinned, not dialog button frames (`docs/parity/channel.md`) | Hover/press X, scroll arrows and enter faces in one qualified capture |
| `DIALOG_QUESTION2`, `DIALOG_WHISPER`, `DIALOG_EMOTION`, `DIALOG_CHANGETITLE`, `DIALOG_CHANGENICKNAME`, `DIALOG_MUSICINFO`, `DIALOG_SKILLIINFO`, `DIALOG_GIFTVIEW`, `DIALOG_SHOPPINGBAG_ADD` | No — these parks have no qualified mount frame (ADR-0012 census) | First pin a live exe mount per sheet, then capture rest/hover/press in that host |
| `DIALOG_EVENT`, `DIALOG_CONFERENCE` | No rest/hover/press frame; static pump mounts are pinned (`docs/parked-dialog-mounts.md`, files `0x5e710`/`0x5ee30`, emitter file `0x8fd20`) | Pin one qualified frame in the Room host that posts types `0x13`/`0x14`, then capture rest/hover/press of the close chrome |
| Six `DIALOG_MESSENGER_*` sheets | No — geometry-only parks (#622); census in `docs/messenger-frame-states.md` | Qualified mount capture, then the per-control A/B pair |

### Options sheets (spec #314 story 20)

The three option sheets inherit the same button language as the other
dialogs, but B3/B4 carry rest frames only. Each sheet stays unpinned;
no hover or press frame is claimed as exe-verified.

| Sheet | States pinned by a pack? | Next evidence step |
| --- | --- | --- |
| `DIALOG_OPTION_KEY` | No — rest only | Hover/press `KEY1..7`, `3KEY_1..4`, `3KEY`/`7KEY`, `KEYTEST`, `KEYSET`/`SOUNDSET`/`GAMESET`, `DEFAULT`/`SAVE`/`EXIT` in one boot; name each record pair |
| `DIALOG_OPTION_SOUND` | No — B3/B4 show only the four rest sliders and `DEFAULT`/`SAVE`/`EXIT` | Hover/press each Up/Down arm, the four knobs and the tab/footer buttons; name the rendered record pair (down/up dispatch is statically pinned in `docs/create-room-click-model.md`) |
| `DIALOG_OPTION_GAME` | No — rest only | Hover/press each NoteType/NoteTail/guide/EQ/Mode/Longnote/effect arm and the tab/footer buttons; name which settings draw frame 1 |

## Composition rules

- **The stand-in applies to push-button bodies only** (#1326). A
  placement is hover/press-repaintable when its staged figure is a
  button body: exactly two records at one anchor (the rest body and the
  pressed body) — `dialog_button_has_hover_face` in
  `crates/o2jam-shell/src/screens/paint.rs`. A backdrop is scenery; a
  state image control (mode face, slot frame, glyph atlas, lit key-test
  panel, check body, clipped volume bar, slider edge) carries records
  or a rest treatment chosen by the sheet's own painter, and repainting
  record 0/1 over that choice shows a wrong record and un-hides what
  the rest pass withheld. The Options Key sheet additionally routes
  through `key_sheet_control_is_button_body` (only `FrameChoice::All`
  under the Key sheet's own frame rule is a button). Before this rule
  the pass repainted record 0 of every non-backdrop placement: 7K
  captions and the 7K selector on a 3K sheet, the 3-key back band on a
  7K sheet, an unselected Game check and an unclipped Sound bar
  (`docs/options.md`, 2026-12-31).
- The shared pointer snapshot is the hover source. It resolves through
  staged `dialog_origin + .bnd rect` boxes, smallest rect first, so a
  button wins over its sheet backdrop. No pointer means rest.
- Press is armed on pointer-down for the open dialog and dropped on
  release. The host is part of the press key, so a stale press cannot
  light a later sheet that reuses the same control code. The one-OK and
  quit sheets close on release-inside, per the exe's face queue
  (`FUN_005474a0`, `FUN_004f6e20`; `docs/create-room-click-model.md` §3,
  `ev_736550db548962f38bd4dc2af6fdc0929c7316bcc8eeb4eca2c5a1345acc1ce7`,
  `ev_7979d537fac93f02030cee85883958544b3b8f74ed2779598f6846d1798319f3`).
  Their held face has no rendered capture, so the face art stays OPEN
  (next step above).
- An open options sheet keeps its held record until release-inside;
  the click then dispatches on the same staged control. The down/up
  dispatch is statically pinned (`FUN_005474a0`, `FUN_005468d0`,
  `FUN_00409c30`; `docs/create-room-click-model.md` §3,
  `ev_736550db548962f38bd4dc2af6fdc0929c7316bcc8eeb4eca2c5a1345acc1ce7`,
  `ev_9ff611c68b8344914d97677e70b4bf1466f8f16408f298f7a339c612b44e64c2`).
  Keeping the held record through release is a labeled frame-art
  stand-in: it keeps a tab switch from replacing the art under a held
  press, with no rendered A/B pack yet (next step above). A release
  outside the pressed control commits nothing; an unstaged sheet has
  no held code and keeps its fallback button on release.
- Room/planet chrome hover is unchanged: the board resolver returns
  `None` while a modal owns it (`docs/hover.md`), and the dialog arm
  paints only the modal's staged controls on top.
- Geometry is never hardcoded. Every repaint lands at the parsed
  placement origin; a missing sprite, figure, or record paints nothing
  (ADR-0003).

## Guards

- `dialog_frame` unit tests pin the pure state choice (rest, hover,
  active precedence, release, foreign-host press).
- `quit_confirm_ok_hover_restores_its_staged_first_frame` drives the
  live power-disc → modal → pointer-snapshot → painter chain on a
  synthetic two-record OK body. It is a composition guard, not an exe
  pixel match; the pack row above stays OPEN until A/B capture exists.
- `options_sheets_paint_rest_hover_and_active_frames` composes the same
  chain on all three options sheets; `options_tab_press_holds_its_active_frame_until_release`
  pins the held tab face through release. Both use synthetic two-record
  bodies; all three sheet rows above stay OPEN.
- Generic release-inside click model (`docs/create-room-click-model.md` §3,
  `ev_736550db548962f38bd4dc2af6fdc0929c7316bcc8eeb4eca2c5a1345acc1ce7`,
  `ev_7979d537fac93f02030cee85883958544b3b8f74ed2779598f6846d1798319f3`):
  `create_room_cancel_fires_on_release_inside_not_on_press`,
  `create_room_cancel_release_off_every_control_cancels_the_arm`,
  `quit_confirm_ok_holds_the_action_until_release_inside` and
  `two_record_dialog_button_holds_its_active_face_until_release_off`
  pin down/up dispatch on the live input snapshot (the last on synthetic
  two-record art), with no rendered oracle.
- Create-room three-record toggles and key arming
  (`docs/create-room-click-model.md` §1–3,
  `ev_7979d537fac93f02030cee85883958544b3b8f74ed2779598f6846d1798319f3`,
  `ev_4d60a17a1707e5feda077b8a7fe86eb727c9aec0a4c0f6bdc7883ea0d72c2df0`):
  `held_three_record_toggle_paints_the_third_record_and_release_off_leaves_no_selection`
  pins rest `1` / hover `2` / held `3`, while
  `fresh_open_key_click_selects_nothing_and_paints_no_held_face`,
  `normal_mode_press_arms_both_key_rest_faces`,
  `selecting_seven_key_then_normal_clears_the_key_selection` and
  `change_title_mode_refusal_keeps_restored_key_selection_and_key_clicks_work`
  pin the `+0x20`/`+0x24` key-group arming, sentinel resets and
  change-title refusal. No rendered comparison is claimed.

## Rest faces baked into the sheet (v3 2026-11-23)

The qualified rest packs pin one more composition rule for the
`DIALOG_INFORMATION` OK body and the Options mode/footer bodies: the
7.55 frame shows the plate baked into the parent sheet (gray OK /
DEFAULT / SAVE / EXIT, blue 3-key plate), not the record-0 body staged
from `Interface1.opi`. `paint_dialog_scene_filtered` therefore withholds
`Info_OK.ojs`, `OptionKey_Btn_3Key.ojs`, `OptionKey_Btn_7Key.ojs` and
`Option_Default/Save/Exit.ojs` at rest; `paint_dialog_frame_states`
still repaints record 0 on hover and record 1 on a held press. This is
a rest-face selection pin, not a new hover/active frame claim: the
per-sheet hover/press rows above stay OPEN. Guard:
`dialog_rest_leaves_baked_button_plates_visible` (red proof: blue body
over a red test plate). Exe pin: v3 quiesced channel-popup and
options-key frames (`~/scratch/paired-shots-v3/states/`, SHA pins in
`~/scratch/fix-chrome-a-findings.md`).
