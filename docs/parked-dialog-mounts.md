# `DIALOG_EMOTION` and `DIALOG_SKILLIINFO`: two real 7.55 mounts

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
