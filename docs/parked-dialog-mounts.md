# Parked dialog sheets with real 7.55 mounts

Version pin: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Method: `docs/parity-method.md`. REA/Ghidra 12.2. Neither sheet is
exe-dead: both have a message-pump mount and an emitter.

## EXE read — the common pump and the two mounts

The scene pump `FUN_00476330` (file `0x76330`) reads the queued record's
high word as a message type and dispatches with a switch. Type `0xb`
allocates `CDEmotionView` through ctor `FUN_00459b30` (file `0x59b30`):
the ctor stamps its vftables and sets page count 2 and page index 0 at
object words `0x60`/`0x61`. Type `0xd` allocates `CDSkillInfo` through
`FUN_0045af90` (file `0x5af90`): it stamps its vftables, clears two
words, then reads a two-word item value into words `0x60`/`0x61`. Both
cases reach the sheet's writer through virtual slot `+0x68`. The primary
vftables put `FUN_00459c50` (file `0x59c50`) in that slot for Emotion and
`FUN_0045b180` (file `0x5b180`) for SkillInfo.

Evidence: decompile batch
`ev_ad9924754b714b697b668b106a35394c59779f426623c9b0e33e6cbdc956730f`;
vftable bytes
`ev_2f73d0dc92495813f2b9c2bb4fcf1ea55ab80ae9d3f6baeb54bd1f2c7d88a680`
and
`ev_12ee6ff826cc44d680699e8d18ec5dc4935c1cae888d7dc45f0aae2410963133`;
writer-pointer xrefs
`ev_ae63bdea1a2266aa45093d46d2c76e0a390e2137fb54329cbab0441a503e0443`
and
`ev_fd709bb19ea986965ad0370f7b3525ad60d6ef492b093c0320c79a0369f4f8c7`.
No original source is reproduced here.

## EXE read — emitters and host states

Emotion: the Waiting handler `FUN_004b81e0` (file `0x4b81e0`) case
`0x16200048` posts message type `0xb` with the control id as sender
(`docs/waiting-chrome.md`). Its row host is `STATE_WAITING`.

SkillInfo: the Shop handler `FUN_00499760` (file `0x499760`) posts type
`0xd` for ids `0x1460003d..0x14600046`, and the MyRoom handler
`FUN_004a3ee0` (file `0x4a3ee0`) for ids `0x15600023..0x1560002c`. Both
pass sender 0 and a text body; item type bytes `0x19`/`0x1a`/`0x1b` take
separate popup arms. The parked row host is `STATE_SHOP`; MyRoom is a
second emitter of the same mount. Evidence: the batch above plus the
inventory export
`ev_2aa31dbb76cc05f2c9501d12eba1c0098c38a6855deae19af6448ee1e5dfa8f0`.

## EXE read — writers and rect source

The Emotion writer resolves four image controls from `0x2b500005`
upward, then refreshes the five page controls `0x2b500005..0x2b500009`;
its close/pager arm `FUN_00459e60` (file `0x59e60`) compares
`0x2b200002..0x2b200004` and wraps the page at `+0x184` modulo the
count at `+0x180`. The SkillInfo writer resolves image `0x2d500006`,
text `0x2d400003`, count `0x2d400004`, name `0x2d400005`, and up to five
description ids from `0x2d400007`; the item record stride is `0x1c` and
the sheet's two item words are `+0x180`/`+0x184`. Its caption arm
`FUN_0045b410` (file `0x5b410`) resolves the `0x2d40…`/`0x2d50…` ids
against that record (`ev_c25d0cf3cb34038d8577f76ac7ae488ff597efb427f91ac0146951aaac6fc12e`).
Evidence: the pump batch above.

The shipped `ControlList_Interface.txt` blocks `DIALOG_EMOTION` and
`DIALOG_SKILLIINFO` pair those ids with `Dialog_EmotionHelp.bnd` (9
rects) and `Dialog_SkillInfo.bnd` (11 rects); the census in
`docs/file-formats/opi.md` records the counts.

## What the client does now

Both rows in `PARKED_DIALOG_TABLE` stage their own `.bnd` rects at boot,
alongside the other parked sheets. The generated census reads 7 declared
/ 6 resolved / 1 OPEN for Emotion and 11 / 10 / 1 for SkillInfo; the one
OPEN id per sheet is its block-self id with no `.bnd` rect. The guards
`emotion_sheet_stages_inking_rects_from_its_bind`,
`skill_info_sheet_stages_inking_rects_from_its_bind`,
`parked_dialog_rows_resolve_their_paint_ids` and
`live_boot_stages_everything_paint_and_dispatch_consume` pin the geometry
and the boot caller chain. No client path opens either sheet: our Waiting
button records message word `0x000B_0048` as
`WaitingAmbientRequest::Emotion`, but nothing consumes that request, and
no client arm posts type `0xd`. No player-visible frame is claimed.

## OPEN — input mount for each sheet

`N-MOUNT` (Emotion): the exe mount is pinned; the missing piece is the
host decision that opens the staged sheet on the recorded type-`0xb`
message. Next evidence step: name the consumer of
`WaitingAmbientRequest::Emotion`, then add a render-over-time guard that
paints the staged rects on that press and clears them on close.

`N-MOUNT` (SkillInfo): the exe mount is pinned in both Shop and MyRoom;
the client has no type-`0xd` post. Next evidence step: pin which live
item-skill button reaches those handlers, name its host state, then wire
that press to the staged slot.

## EXE read — four more sheets in the same pump (backlog row 2)

Version pin and method are the same as above. Decompile batch
`ev_2f3361247351b2d408ebe2adf420643b4be490da331a34aa55cc3d26305d0d29`
exported 11,103 of 11,451 procedures (one unrelated `_pow` failure);
pump assembly `ev_9264052a8ecedc72184bd8cef9643d69e5de0ed7799935727cff36eba945320e`.
The pump reads the queued record's high word as a message type, indexes
a 100-entry jump table at VA `0x477928` (file `0x77928`) by type minus
one, allocates through the case's ctor, then calls virtual slot `+0x68`.
The four mounted types and their ctors/writers are:

| block | type | ctor (file offset) | writer (file offset) | rect source |
|---|---:|---|---|---|
| `DIALOG_CHANGENICKNAME` | `0xe` | `FUN_0045b6e0` (`0x5b6e0`) | `FUN_0045b7e0` (`0x5b7e0`) | `Dialog_ChangeNickName.bnd`, 6 rects |
| `DIALOG_CHANGETITLE` | `0xa` | `FUN_00459210` (`0x59210`) | `FUN_00459310` (`0x59310`) | `Dialog_ChangeTitle.bnd`, 5 rects |
| `DIALOG_WHISPER` | `0x9` | `FUN_004571b0` (`0x571b0`) | `FUN_004572c0` (`0x572c0`) | `Dialog_Whisper.bnd`, 5 rects |
| `DIALOG_QUESTION2` | `0x3` | `FUN_004348c0` (`0x348c0`) | `FUN_00434d40` (`0x34d40`) | `Dialog_Question2.bnd`, 4 rects |

Ctor xrefs: `ev_28cb9cf96b718c36daaabde5a9013107250c3d6beedf98ef1cc3db45ed28cd9e`,
`ev_c0d82821e2352c56c395ab8a603c7cf406ea5f29165769117b1db2ec7901806b`,
`ev_edfc5194b9bd66aadbe9af55f355f2a2d6601ce95d64f231068eb6f66b39e66f`,
`ev_9d094f6f0ced10195a3a234612d4e897166e7818efbe503874ab48740cca1c86`.
Writer xrefs: `ev_c50c0320dff56b8f74e80941a37fc56c56b7aedf1d2e7a11b710763e5f11a603`,
`ev_2961310409bcbfac085bfdc750540b006aa4d5dc41511efbfe9561cfd253c5ef`,
`ev_ae66939849791654498b54eae35c57e5721f9fb60dec38f7a9dd9def4744af51`,
`ev_74109df1d394f8c71b555dfddd6acdf5a0d88beb984f60ae6c1687b254f42203`.
No original source is reproduced here.

The nickname writer resolves `0x2e400003`/`0x2e300002` into object words
`+0xe3`/`+0xe2`; the title writer resolves `0x2a400002`
and `0x2a300003`; the whisper writer resolves `0x29400002` and
`0x29300003`; the two-choice writer resolves `0x23100001` and
`0x23400004`. Emitters: Shop `FUN_0049d560` (file `0x9d560`) and
MyRoom `FUN_004a54e0` (file `0xa54e0`) post type `0xe` on name answers;
Room's `FUN_0048fb40` (file `0x8fb40`) posts type `0x9` for chat button
`0x13201011`; Waiting's `FUN_004b8b90` (file `0xb8b90`) posts type `0x3`
for seat buttons `0x16015022..29` (`ev_330eb2369c465f863ac11a14cf02980d699019481ea758aea6e0fcff4ef5a9b2`).
Evidence for the other emitters: `ev_9c35f9ae6b3e2fd1932354370c0ba5155d3f337d78b2cd934403eee465e2650c`,
`ev_7f889700cfab4b72f2d5f2441a10bea25cf0e82772294a8cca4629acb01efeec`,
`ev_36a3a051cadb27d91c3d53342b4e313510cee01c0b88c7fa723f2c63c1bac90b`.

Contradiction kept open: Waiting's master-only change-title press posts
`(4<<16)|8` (`FUN_004b2540`, file `0xb2540`;
`ev_be2831fc409c0bd74ce5d076951b6d0b6a686aa276a0be0e70fbb1ae6cea3249`),
but the pump's type-4 case constructs `CDCreateRoom` (`FUN_00434f10`,
file `0x34f10`) and its writer resolves `0x243…` ids. The type-`0xa`
case does construct `CDChangeTitle`. Both observations come from the
same exe; this note does not silently pick one. The client records the
Waiting word without opening a sheet.

**Resolved (wave 86): the type-`4` word is the create sheet in its
change mode, and it is a real mount.** The pump's type-`4` case allocates
`CDCreateRoom` (ctor call at file `0x76faa`) and calls the class's open
slot `+0x58`, `FUN_004351e0` (vtable `0x644c3c`;
`ev_87ca4f8b18609690edb1bb572958b400d2dc40a4fdb0eb44c6ffeb847c5fd1a7`),
whose second argument is the sheet mode word at `+0x238` (store at file
`0x35241`, `ev_b26f31c9e2a36d96d9235585f314b914e99b2743bbbc64adde268cbba51df238`).
On `8` it seeds the whole create form from the room-info globals (mode,
key, title, password, flag and level bytes at `0x7789e6`, `0x7789e4`,
`0x778954`, `0x778994`, `0x7789d4`, `0x7789d5`, `0x7789d6`) and lights
the toggles to match, which is exactly what a change-my-room's-title
press needs; the dispatch then builds a `0xbb8` (3000) room-info body
(`docs/parity/room-live-input-statics.md` § the sheet word `8` arm). So
the Waiting press and the create sheet are the same object, and the
heavy `0x243…` id reads in the type-`4` writer are the create sheet's own
controls.

**Mounted (wave 87).** The client now opens that sheet from the press:
`ScreenGame::press_waiting_ambient` calls `open_change_title_sheet`, which
re-opens the create form in mode `8` pre-filled from the room-info words,
and the CREATE arm builds and sends the `C2S 3000` body. A non-master
press posts nothing, matching the `0x77cd30` gate in `FUN_004b2540`. Legs:
`tier3_live_waiting_change_title_commit_posts_one_3000_from_boot` and the
tier-0 seams listed in `docs/parity/room-live-input-statics.md` § the
sheet word `8` arm. The two seven-key refusals of the arm stay OPEN.

The type-`0xa` sheet stays `N-MOUNT`, and the reason is now sharper: no
code posts type `10`, and the sibling 3000 sender inside that sheet
(`FUN_00459750`, file `0x59750`;
`ev_b8766cd194657dbe9cc537a200b959aafe469c815a2bf668cec6170367a32927`)
builds a title-only body, so the 3000 family has two senders of which only
the create sheet's is reachable in 7.55. What that sheet's own state
should be is a separate census question; the row keeps `SEAM` until a
frame or a stopped-state read names it.

## What the client does now — four more rows

`PARKED_DIALOG_TABLE` now has six rows. The four new rows stage their
own `.bnd` rects at boot beside the other parked sheets. Guards:
`change_nickname_sheet_stages_inking_rects_from_its_bind`,
`change_title_sheet_stages_inking_rects_from_its_bind`,
`whisper_sheet_stages_inking_rects_from_its_bind`,
`question2_sheet_stages_inking_rects_from_its_bind` (rect count, positive
rects, inking codes), plus `parked_dialog_rows_resolve_their_paint_ids`
(host + census) and `live_boot_stages_everything_paint_and_dispatch_consume`
(boot chain). The generated census reads 3 declared / 2 resolved / 1 OPEN
per sheet; the only OPEN id is its block-self id with no `.bnd` rect.
No client path opens any of the four sheets.

## OPEN — four more input mounts

**Mounted (ChangeNickname).** The emitter is the **5033** nickname-check
answer, not a client control: Shop `FUN_0049d560` (file `0x9d560`) and MyRoom
`FUN_004a54e0` (file `0xa54e0`) post pump type `0xe` in their `0x13a9` arm
for the answer bytes `1` and `-99`, while answer `0` posts a type-`2` cell
notice to `0x1460003d` / `0x15600023`. The client now decodes 5033
(`OnlineSession::apply_payment_frame`), mounts the sheet over the side state
(`ScreenGame::open_change_nickname_sheet`), takes the typed draft, and sends
5032 `CheckName` on OK. Tier 3:
`tier3_live_change_nickname_sheet_ok_posts_5032_and_cancel_posts_nothing_from_boot`.
The sheet's opening caption is keyed by the answer word (`_atol` on the
record text, captions `0x6461a8`/`0x646168`/`0x646120`).

`N-MOUNT`, and it cannot close by code (ChangeTitle): the type-`0xa` case
exists in the pump, but **no code in the image posts type `10`**. The queue
has exactly two feeders (`FUN_00478c90` VA `0x478c90` file `0x78c90`, `FUN_00478d50`
VA `0x478d50` file `0x8d50`); a sweep of every call site in the full decompiled corpus
(11,103 functions) finds the first argument `1`..`9`, `0xb`..`0x1b`, `100`
and two forwarded values, never `10`. Waiting's type-`4` word builds
`CDCreateRoom` and stays the contradiction above. Its OK/CANCEL arms are
ported as parked seams; the two inventory rows stay `SEAM`. Next evidence
step: one qualified frame with `DIALOG_CHANGETITLE` up, or a stopped-state
read of the pump queue holding a type-`10` record — a code change cannot
make the sheet reachable.

`N-MOUNT` (Whisper): the Room chat button posts type `0x9` in the exe;
our client records no such dialog request. Next evidence step: wire the
live chat-tab press to the staged slot and guard a paint delta.

`N-MOUNT` (Question2): the Waiting seat row posts type `0x3` in the exe;
our client stages the YES/NO seam guards only. Next evidence step: press
a named seat from boot and pin one qualified two-choice frame.

## Last two sheets: `DIALOG_EVENT` and `DIALOG_CONFERENCE` (backlog row 2)

Version pin and method are the same as above. Batch decompile
`ev_bcfcc3ed1ca4f0bd3bea668d02863613ebb8f4942568e27180fea61817ae8dd9`
(pump, ctors, shows, writers, emitters) and jump-table
`ev_2065d8e19388c9cfb4cc7b3019df2b85590c06be4536341ea10480ca312721b6`
(VA `0x477928`, case values 1..27 and 100) settle the question: **both
sheets are mounted in 7.55**. No negative sweep is warranted, so their
four inking ids leave reason N by staging the bind, not by relabelling
them dead.

The pump at `FUN_00476330` (file `0x76330`) takes the queued record's high
word as the message type and indexes its 100-entry table by type minus
one. Case `0x13` constructs `CDEvent` through `FUN_0045e710` (file
`0x5e710`); primary vftable slot `+0x68` holds `FUN_0045e840` (file
`0x5e840`), whose show arm calls writer `FUN_0045ea60` (file `0x5ea60`).
That writer resolves `0x84500002` against the control lookup. Case `0x14`
constructs `CDConference` through `FUN_0045ee30` (file `0x5ee30`); its
show arm `FUN_0045ef60` (file `0x5ef60`) calls writer `FUN_0045f5d0`
(file `0x5f5d0`), which resolves `0x85100001`, `0x85500002` and
`0x85200003`. Vftable bytes:
`ev_d10c9f49648bbda9418db09d327d64377eb1956fae3f19d6d38e09462e3c7e78`
(Event) and
`ev_b88a6a5f90d5c5758da0e86fb6c3e72073c9ef44a1965d6993e6626e035689dd`
(Conference). Writer xrefs:
`ev_7c01af14b055333aef396d22d3f8d678e735f763856488a42086844c65834353`
and
`ev_6c6f7da1589d21c1e714913913441d65c496fda1ed231074d5a0c38e3f9cd38d`.

State entries: Room's handler `FUN_0048fd20` (file `0x8fd20`) posts type
`0x13` for `0x13200039` (`IDC_BUTTON_SROOM_EVENT`) and type `0x14` for
`0x1320003d` (`IDC_BUTTON_SROOM_CONFERENCE`). The same type-`0x14` post
appears in Shop `FUN_00499760` (file `0x99760`) for `0x142000b6`,
MyRoom `FUN_004a3ee0` (file `0xa3ee0`) for `0x1520006b`, and MusicShop
`FUN_004c7f70` (file `0xc7f70`) for `0x1a200087`. The shipped
`Interface1.opi` block `DIALOG_EVENT` declares `Dialog_Event.bnd` and
its `0x841…`/`0x845…`/`0x842…` ids; `DIALOG_CONFERENCE` declares
`Dialog_Conference.bnd` and the `0x851…`/`0x855…`/`0x852…` ids. Each
bind has three rects: frame, web plate and close button.

Both rows now sit in `PARKED_DIALOG_TABLE` with host `STATE_ROOM`. The
live boot stages their rects into parked `ScreenGame` slots. Guards:
`event_sheet_stages_inking_rects_from_its_bind`,
`conference_sheet_stages_inking_rects_from_its_bind`,
`parked_dialog_rows_resolve_their_paint_ids` and
`live_boot_stages_everything_paint_and_dispatch_consume`. The generated
census reads 3 declared / 2 resolved / 1 OPEN per block: the remaining
id is the block-self id (`0x84000000`/`0x85000000`), which the exe's
`entry_takes_rect` pairing (file `0x548640`, ev `3a869bb7…`) leaves
without a rect. Those two ids stay reason **B by design**.

Still OPEN (`N-MOUNT`): our client has no type-`0x13`/`0x14` post and no
writer for either sheet. Next evidence step: pin one qualified frame
naming the host for each sheet, then wire that button from boot into the
staged slot and connect the close chrome. No player-visible frame is
claimed here.
