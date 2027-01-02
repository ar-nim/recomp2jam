# Dialog frame states — rest, hover, active (spec #316 story 17)

Version pin: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.

The exe's **button language** is pinned by the Wine sweep in
`docs/hover.md` for room and planet chrome: rest paints a desaturated
body frame 0, hover repaints body frame 0 at full colour, and an active
selection paints body frame 1 without reacting to hover. The qualified
story-matrix packs for dialogs carry **rest frames only**; the row
`docs/captures/journey-audit/316-app-wide-dialogs.md:60` is BLOCKED and
asks for a hover/press A/B pair (#245 class). The dialog control frame
machine is statically pinned from exe code (`FUN_004f60c0`,
`FUN_004f6a30`, `FUN_004f6e20`, `FUN_004f6fd0`, `FUN_004f7130`,
`FUN_0042f5a0(6)`, `FUN_0042f7c0`, `FUN_0042f810`): kind 0 push buttons
repaint record 0 on hover and record 1 while held; kind `0xa000`
toggles a per-control `+0x60` latch; kind `0x1000` radios latch record
1 until the owner clears the sibling; and dialog close destroys the
controls (`FUN_00476330`), clearing every latch. The shell applies that
static rule to two-record push-button bodies. No sheet below has a
rendered hover/press A/B capture yet, so the rendered pixel pairs stay
OPEN. The dialog owner dispatch timing is also pinned per control from
exe code in
`docs/create-room-click-model.md` §6: `FUN_00433840` routes event
1/code 10 to the owner's primary vtable `+0x24` on pointer-down and
event 2/code 10 to `+0x28` on release-inside. `CDCreateRoom` has
`+0x24 = FUN_00435aa0` (NORMAL/LIVE/3KEY/7KEY act on DOWN) and
`+0x28 = FUN_00436360` (CREATE/CANCEL release-inside); `CDChannelInfo`
has `+0x24 = FUN_00474630` (entry/mode down) and `+0x28 = FUN_00474800`
(X/exit release-inside); `CDQuestion1` has `+0x24 = FUN_00434570` (empty) and
`+0x28 = FUN_00434580` (OK/CANCEL); `CDInformation` has
`+0x24 = FUN_00433f40` (empty) and `+0x28 = FUN_00433f50` (OK).
`CDConference` (`0x6468e4`: `+0x24 = FUN_0045f4d0` empty, `+0x28 =
FUN_0045f4e0` close), `CDInputPassword` (`0x645cf4`: `+0x24 = FUN_00456ed0`
empty, `+0x28 = FUN_00456ee0` OK/CANCEL), `CDWhisper` (`0x645d8c`:
`+0x24 = FUN_00457960` empty, `+0x28 = FUN_00457970` send/cancel) and
`CDChangeNickName` (`0x64609c`: `+0x24 = FUN_0045bd40` empty, `+0x28 =
FUN_0045bd50` SEARCH `0x2e200004` / OK `0x2e200005` re-enters SEARCH /
CANCEL `0x2e200006`) also stay release-inside. The create-room
three-record toggle faces are pinned in the same note.
Evidence IDs:
`ev_25e1766ad83b95d887667b84c3a8e404650d13c2c1021a4a386d5f7ea6400410`,
`ev_8e3790e202ae4dc04d0497b2c00e0e842c1fb66f979d02977c5ce7339eaee1ed`,
`ev_e8d44eb9da79f557db480a2f7c91b2188e5d13f416b00282bc1dee01ac1c4795`,
`ev_34fd2ff2c2b79275b5d647945471f3dc10dfb68ed26dffc6b63c02d7e535dff0`,
`ev_0fc23cf2a59b383047b37371478d8040ca98a95150d3e35b58c36ca7fc5a1d0f`,
`ev_b43a557c57ae84fda90c6e4b199192c6adfe563d44432b41b50173f65516b7c9`,
`ev_e81733792be544dee08e7ce2413965c3d8dc7f165a9caa44389238841f2c3488`,
`ev_6fb3d31a581b13de07659f6608b1d4e646b38905b5bdd4356e6d023b31682a0f`,
`ev_8495b56ffbad0b20529dab415559e35b09f73ba423be84d8dd4e29da80295d4e`,
`ev_b25e9f8cf889bcec8bbd8fafa02561f65bc728f6f0982f583b92023088d3ff59`,
`ev_41e558f725d08f0a14fa72813cca87a888bd9112f0975a9688bf20de14163469`,
`ev_3d80eb305173b9e0b61f3cdfec4de76638bbf69ac683ab9502d7a63124da2549`,
`ev_a17f810ffdbf1bfeb77891b724638a667b77b8c9650d43f7fe072b27ead84418`,
`ev_428dabc4e96951fc0c25824f133cce4735abfbca4ccf00e7ca529cf7d986ac83`,
`ev_2e204d58904a6d3d369e08af1493793bbe2c5283d0fc24e0e6c90fc3e6a804a3`,
`ev_baf8e98d97394c9a4a3e0804da1a00cab2815ba3ba4ae390c113c31709f3e0b8`,
`ev_f0173a9a1bb183a2710bfa1dd0d15950aedae1747667952c973fe801ffcb9f61`,
`ev_b8e0a2c235a53f324c033d6b3eb0632acdab53fc066ab6abd04cfbd9300410dc`,
`ev_34fc07f0c23f3c373c050c0727ec87a0e0c113727dfe5e4db0e48c273d04fc75`,
`ev_408f4949bbe9191e0878dfca196903e300339a3cc2622f427eff52863e420213`,
`ev_bd47f7d3b83266bb4161d655b3c3d7fc2a858c26899df017143be09c8cd07538`,
`ev_8718b1032a325d05cbc1029d6fcf7338927e2693ecb1be7f94b9e255ff4db8b3`,
`ev_29a1ea8b6ec2fe95a0925efecd3c99cd0592320d29de96b4f69cfa26d1ab2326`,
`ev_1d167c3bdd3d9aafd8f5f2e713616a88f493769c680dccae7182988bf6a91e94`,
`ev_5b4a063dccf1583caaac964ab77bd6d70b62c3d8f11527c799c83d7c2c6da9a5`,
`ev_7979d537fac93f02030cee85883958544b3b8f74ed2779598f6846d1798319f3`,
`ev_9ff611c68b8344914d97677e70b4bf1466f8f16408f298f7a339c612b44e64c2`,
`ev_914c96e6ba504efb6721df45cd13af0168035a108d869be7978396a15214f043`;
that is a static code read, not a rendered comparison, Wine run, or rig
oracle.

| Dialog | States pinned by a pack? | Next evidence step |
| --- | --- | --- |
| `DIALOG_QUESTION1` (quit confirm; OK / CANCEL) | No — rest only | One qualified quit-confirm pack with off/on/pressed OK and CANCEL crops; confirm the held record indices. Owner timing is pinned release-inside (`CDQuestion1` `+0x24 = FUN_00434570` empty, `+0x28 = FUN_00434580` OK/CANCEL, `docs/create-room-click-model.md` §6) |
| `DIALOG_INFORMATION` (relay notice, refused enter, Room fuse, Messenger liveness; OK) | No — rest only | One qualified one-OK pack with pointer and held-press crops; name the OK record pair. Owner timing is pinned release-inside (`CDInformation` `+0x24 = FUN_00433f40` empty, `+0x28 = FUN_00433f50` OK) |
| `DIALOG_OPTION_KEY` / `DIALOG_OPTION_SOUND` / `DIALOG_OPTION_GAME` | No — `B3`/`B4` are rest frames (`docs/captures/journey-audit/314-options.md:63`) | Hover/press each tab, SAVE, EXIT and selection button in one boot; record which settings draw frame 1 |
| `DIALOG_CREATEROOM` / `DIALOG_INPUTPASSWORD` | No rendered pair — create-room toggle faces and per-control timing are statically pinned in `docs/create-room-click-model.md` (`NORMAL`/`LIVE`/`3KEY`/`7KEY` act on DOWN; CREATE/CANCEL release-inside; password OK/CANCEL release-inside; create-room edit-focus edge stays OPEN) | Qualified hover/press pack on the OK and edit controls in Room |
| `DIALOG_CHARGECASH` (X close over the Item Shop board) | No — b8 pins geometry only (`docs/parity/payment.md`) | Boot-3 X hover plus held-down crop with the b8 frame behind it |
| `DIALOG_CHANNEL_INFO` | No — rest and hover **row bar** are pinned, not dialog button frames (`docs/parity/channel.md`) | Hover/press X, scroll arrows and enter faces in one qualified capture. Entry is pinned on DOWN (`CDChannelInfo +0x24 = FUN_00474630`); X/Exit are release-inside on `+0x28 = FUN_00474800` with release-off cancellation |
| `DIALOG_QUESTION2`, `DIALOG_WHISPER`, `DIALOG_EMOTION`, `DIALOG_CHANGETITLE`, `DIALOG_CHANGENICKNAME`, `DIALOG_MUSICINFO`, `DIALOG_SKILLIINFO`, `DIALOG_GIFTVIEW`, `DIALOG_SHOPPINGBAG_ADD` | No — these parks have no qualified mount frame (ADR-0012 census) | First pin a live exe mount per sheet, then capture rest/hover/press in that host |
| `DIALOG_EVENT`, `DIALOG_CONFERENCE` | No rest/hover/press frame; static pump mounts are pinned (`docs/parked-dialog-mounts.md`, files `0x5e710`/`0x5ee30`, emitter file `0x8fd20`) | Pin one qualified frame in the Room host that posts types `0x13`/`0x14`, then capture rest/hover/press of the close chrome |
| Six `DIALOG_MESSENGER_*` sheets | No — geometry-only parks (#622); census in `docs/messenger-frame-states.md` | Qualified mount capture, then the per-control A/B pair |

### Options sheets (spec #314 story 20)

The three option sheets inherit the same statically pinned button
language as the other dialogs (`FUN_004f60c0`, `FUN_004f6a30`,
`FUN_004f6e20`, `FUN_0042f5a0(6)`), but B3/B4 carry rest frames only.
No qualified rendered hover or press frame is claimed as exe-verified;
the rendered A/B pairs stay OPEN.

| Sheet | States pinned by a pack? | Next evidence step |
| --- | --- | --- |
| `DIALOG_OPTION_KEY` | No — rest only | Hover/press `KEY1..7`, `3KEY_1..4`, `3KEY`/`7KEY`, `KEYTEST`, `KEYSET`/`SOUNDSET`/`GAMESET`, `DEFAULT`/`SAVE`/`EXIT` in one boot; name each record pair |
| `DIALOG_OPTION_SOUND` | No — B3/B4 show only the four rest sliders and `DEFAULT`/`SAVE`/`EXIT` | Hover/press each Up/Down arm, the four knobs and the tab/footer buttons; name the rendered record pair (release-inside timing and the static record machine are pinned; the rendered pair stays OPEN) |
| `DIALOG_OPTION_GAME` | No — rest only | Hover/press each NoteType/NoteTail/guide/EQ/Mode/Longnote/effect arm and the tab/footer buttons; name which settings draw frame 1 |

## Composition rules

- **Static record machine (fresh 7.55 reads).** `FUN_004f60c0` maps
  control kind 0, `0x1000`, and `0xa000` to style 6 (`FUN_0042f5a0(6)`),
  whose rest base `+0x168` is 0: rest paints no record, hover
  `FUN_004f6fd0` -> `FUN_0042f850` paints record 0, press
  `FUN_004f6a30(0)` -> `FUN_0042f7c0` paints record 1 (two-record body),
  and kind-0 release `FUN_004f6e20` -> `FUN_0042f850` returns to hover.
  Kind `0xa000` (KEYTEST) toggles the latch on press and keeps record 1
  across release/hover-leave until the second press clears it; kind
  `0x1000` (3KEY/7KEY) latches record 1 until `FUN_00433af0` /
  `FUN_004f72b0(0)` clears the unselected radio, or a key-test refusal
  clears only the pressed radio's own latch (`FUN_004383d0`: 7KEY always,
  3KEY only in 7K mode). A fresh `CDOption` ctor (`FUN_00437e80`) zeroes
  key-test `+0x1c8` and mode `+0x1cc`; show (`FUN_00438080`) resets
  KEYTEST latch and dispatches 3KEY (3K, 3Key reload, slot 1, 3KEY latch).
  Evidence
  `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`,
  `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5`,
  `ev_82a4be5f7b4e00e107f266735aa634915b985cc2d3c21c0d17bcd0a0685e89b3`,
  `ev_d73a1c116c8a1d2280b957ddf2bb20f759f7e672a1b9d22ef1d1f04ba0e1b5fa`.
  This settles the code records; rendered A/B captures remain OPEN.
- **The static frame pass applies to push-button bodies only** (#1326). A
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
  light a later sheet that reuses the same control code. Owner timing
  is per control: `FUN_00433840` routes event 1/code 10 to the owner
  primary vtable `+0x24` on DOWN and event 2/code 10 to `+0x28` on
  release-inside (`docs/create-room-click-model.md` §6,
  `ev_25e1766ad83b95d887667b84c3a8e404650d13c2c1021a4a386d5f7ea6400410`,
  `ev_8e3790e202ae4dc04d0497b2c00e0e842c1fb66f979d02977c5ce7339eaee1ed`).
  The one-OK and quit sheets close on release-inside because their
  `CDQuestion1`/`CDInformation` `+0x24` arm is empty and `+0x28`
  handles OK/CANCEL (`ev_b43a557c57ae84fda90c6e4b199192c6adfe563d44432b41b50173f65516b7c9`,
  `ev_b25e9f8cf889bcec8bbd8fafa02561f65bc728f6f0982f583b92023088d3ff59`,
  `ev_2e204d58904a6d3d369e08af1493793bbe2c5283d0fc24e0e6c90fc3e6a804a3`).
  Their held face has no rendered capture, so the face art stays OPEN
  (next step above).
- Create-room mode toggles dispatch on pointer-down
  (`CDCreateRoom +0x24 = FUN_00435aa0`) while the third-record held
  face still paints; their release only clears the held face.
  CREATE/CANCEL stay release-inside (`+0x28 = FUN_00436360`) and
  release-off cancels. `ConferenceSheet`, `RoomPassword`, `WhisperSheet`
  and `ChangeNickname` are pinned release-inside too (all four have an
  empty `+0x24` and their command at `+0x28`; evidence IDs in the intro
  and `docs/create-room-click-model.md` §6). Create-room edit-focus
  controls keep their old down arm and stay OPEN until pinned. Channel
  X and Exit hold on press and run on release-inside through
  `ChannelScene`; release off cancels, and channel entry stays down.
- An open options sheet holds its active record on press and commits
  the click on release-inside; release outside cancels. This timing is
  statically pinned (`CDOption` primary vtable `0x644fc4`
  `+0x24 = FUN_004383c0` empty, `+0x28 = FUN_004383d0`;
  `CDOptionSound` `0x6452bc` `+0x24 = FUN_0043b230` sliders,
  `+0x28 = FUN_0043b2b0` commands; `FUN_00433840` routes event 1/code
  10 down and event 2/code 10 release; `FUN_005474a0`, `FUN_005468d0`,
  `FUN_00409c30`;
  `ev_736550db548962f38bd4dc2af6fdc0929c7316bcc8eeb4eca2c5a1345acc1ce7`,
  `ev_9ff611c68b8344914d97677e70b4bf1466f8f16408f298f7a339c612b44e64c2`).
  The held-record face mapping and release hold are pinned by the
  static record machine; the rendered A/B pack remains OPEN (next step
  above). Per-control latches follow `FUN_004f6a30`, and dialog
  close/open clears them (`FUN_00476330`). A release outside the
  pressed control commits nothing; an unstaged sheet has no held code
  and keeps its fallback button on release.
- Room/planet chrome hover is unchanged: the board resolver returns
  `None` while a modal owns it (`docs/hover.md`), and the dialog arm
  paints only the modal's staged controls on top.
- Geometry is never hardcoded. Every repaint lands at the parsed
  placement origin; a missing sprite, figure, or record paints nothing
  (ADR-0003).

## Guards

- `dialog_frame` unit tests pin the pure state choice (rest, hover,
  active precedence, release, foreign-host press, per-control latches,
  clear on dialog close).
- `quit_confirm_ok_hover_restores_its_staged_first_frame` drives the
  live power-disc → modal → pointer-snapshot → painter chain on a
  synthetic two-record OK body. It is a composition guard, not an exe
  pixel match; the pack row above stays OPEN until A/B capture exists.
- `options_sheets_paint_rest_hover_and_active_frames` composes the same
  chain on all three options sheets; `options_tab_press_holds_its_active_frame_until_release`
  pins the held tab face through release. Both use synthetic two-record
  bodies and pin the static record mapping; the three rendered sheet
  rows above stay OPEN until a qualified A/B pack exists.
- Release-inside owner controls (`docs/create-room-click-model.md` §6,
  `ev_25e1766ad83b95d887667b84c3a8e404650d13c2c1021a4a386d5f7ea6400410`,
  `ev_b43a557c57ae84fda90c6e4b199192c6adfe563d44432b41b50173f65516b7c9`,
  `ev_b25e9f8cf889bcec8bbd8fafa02561f65bc728f6f0982f583b92023088d3ff59`,
  `ev_2e204d58904a6d3d369e08af1493793bbe2c5283d0fc24e0e6c90fc3e6a804a3`,
  `ev_1d167c3bdd3d9aafd8f5f2e713616a88f493769c680dccae7182988bf6a91e94`):
  `create_room_cancel_fires_on_release_inside_not_on_press`,
  `create_room_cancel_release_off_every_control_cancels_the_arm`,
  `quit_confirm_ok_holds_the_action_until_release_inside`,
  `information_ok_holds_until_release_inside_and_release_off_cancels`,
  `password_dialog_holds_ok_until_release_inside_and_cancel_releases_off`,
  `conference_close_holds_until_release_inside_and_release_off_cancels` and
  `two_record_dialog_button_holds_its_active_face_until_release_off`
  pin down/up dispatch on the live input snapshot (the last on synthetic
  two-record art), with no rendered oracle.
- Down-timed owners and channel release arm
  (`docs/create-room-click-model.md` §6):
  `create_room_mode_toggles_fire_on_down_and_up_only_clears_the_held_face`,
  `held_three_record_toggle_paints_the_third_record_while_mode_and_key_act_on_down`,
  `channel_enter_face_enters_room_on_down_and_release_dispatches_nothing_more`,
  `channel_x_holds_until_release_inside_and_release_off_cancels` and
  `channel_exit_holds_until_release_inside_and_release_off_cancels`
  (plus `recomp2jam::session`
  `channel_face_press_logs_in_and_stages_character`) pin per-control
  down timing and release-off cancellation.
- Create-room three-record toggles and key arming
  (`docs/create-room-click-model.md` §1–3,
  `ev_7979d537fac93f02030cee85883958544b3b8f74ed2779598f6846d1798319f3`,
  `ev_4d60a17a1707e5feda077b8a7fe86eb727c9aec0a4c0f6bdc7883ea0d72c2df0`):
  `held_three_record_toggle_paints_the_third_record_while_mode_and_key_act_on_down`
  pins rest `1` / hover `2` / held `3` while the mode and key faces act
  on DOWN, while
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
