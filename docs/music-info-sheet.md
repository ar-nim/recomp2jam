# `DIALOG_MUSICINFO`: a live exe mount, parked geometry in the client

Version pin: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Method: `docs/parity-method.md`. REA/Ghidra 12.2, hash pin
`547bdf93bd6e607cbb88c4dbd6133b7dc54ce7ab567c389324768dbdb3e68c2c`.

This note settles one part of backlog row 2: the largest parked-dialog
family in the generated census is `DIALOG_MUSICINFO` (20 `N` paint ids).
The exe **does** mount it. What the client still lacks is an input mount,
not a rect source or a writer.

## EXE read — the mount

The scene message pump at file `0x76330` (VA `0x476330`) walks records at
stride `0x110` in the manager queue at object `+0x168`. For the last
record it takes the high word of the first dword as a message type,
subtracts one, bounds it to `0..0x63`, maps it through the byte table at VA
`0x477928` (file `0x77928`) and jumps through the dword table at VA
`0x4778b4` (file `0x778b4`). Type `0x17` (23) selects byte index `0x16`
and the handler at VA `0x476cd9` (file `0x76cd9`). That handler allocates
`0x18c` bytes, calls constructor VA `0x45c480` (file `0x45c480`), then
calls the object's virtual slot `+0x68` with the queued record. The
constructor stamps the `CDMusicInfo` vftables at object offsets `0` and
`0x3c` and clears the word at `+0x180`. Evidence: batch decompile
`ev_3c644cbb0a7e70fd97be6ce9d6e15b6f27fe4e0fe119e191fec97b900e7e5ef8`,
pump instructions `ev_5b00ab1fd9be124ef2a357ed319958f981a2cc7bdb5ae32564050d3e8f7e946a`,
table bytes `ev_85d76d6a4ae86228449f4ee464ab51b2680a5a6e85148f9bfa540270b5f94c91`
and `ev_16f0a7da0b2f41416e9e9f8ccb5701c1ccea0b3ff7bf93429a57ae8164846cdc`,
handler call `ev_112d4c40745712276b32a1202cb0f6caec7a7491e0d947fff4d9d7ecda511b6f`,
handler bytes `ev_d96326220fe0154168ed73b76920ca8ca9340760810c6fb366a44f18f2c746f4`,
constructor caller `ev_6bb936dcf6b1fbcb39fd4d732bbdeb16c36feef806ba68ca36ea9a0a741d61f9`,
vftable xrefs `ev_f91689397b9c40b9bc3deee06dd11de10ebf7bbc7c8890144335b6700364fa64`.

Two emitters post that message type. The messenger popup arm at file
`0x73280` (VA `0x473280`), case control `0x8a200006`, posts type `0x17`
with sender `3` and a formatted text body. The friend-list arm at file
`0x429c0` (VA `0x4629c0`) posts type `0x17` with sender `2` when a roster
record's flag bytes at `+0x49`/`+0x4a` select a song. Both are messenger
actions, not a music-select button: a whole-image byte search for literal
`0x81200014` finds no use (only the declared control id), so the
`QUESTION` id in the sheet cannot be cited as a mount trigger. Evidence:
emitter decompiles in the batch above, batch projection
`ev_35b79004acbebfc76ee56de169fa787eef6c4c231795fc4fe69e92573dd6c941`,
callers of `0x4629c0`
`ev_ae6bddf070fdd2de0245f88b4c567d24e7718be81515f279cd11f255b867321b`,
byte search `ev_02bea8bd066bcc6b33210b29c96ede7d5565e9b13cced032199b7f712046ec77`.

## EXE read — the writer and the rect source

The class' show method at file `0x5c560` (VA `0x45c560`, `ret 0x110`)
stores the queued record at object `+0x10`, reads the global song vector
at `0x77952c`/`0x779530` at stride `0x1b4`, and resolves text/image
controls `0x81400004..0x81400016` and `0x81500003..0x81500011` through
the same control lookup used by the other dialogs. The shipped
`ControlList_Interface.txt` block `DIALOG_MUSICINFO` pairs those ids with
`Dialog_MusicInfo.bnd`; 20 paint ids have real rects, while the block-self
`IDC_DIALOG_MUSICINFO` has no low-word ordinal and no rect. Evidence:
writer instructions `ev_1b99b5a1ea1bc8681fa165e35d65e65613584fcfd657f8ae5e7b02b96ba444ec`,
vftable bytes `ev_f3993093b81d69bb557e1fcb1f63308fbb2589fd42b3fd05e1daef9f0bc0062e`,
control codes in `docs/interaction-census.md` and `docs/file-formats/opi.md`.

The cancel arm at file `0x5d6b0` (VA `0x45d6b0`) compares its control word
with `0x81200002` and posts close event `(100, 0)`. That arm is pinned but
it is not a mount. Evidence: `docs/pins/control-screening.md`.

Fresh read of that arm (ticket #916, `pool-singles-sweep`): it is
`FUN_0045d6b0`, and it posts the close event through `FUN_00478c90` with no
cue call — the SkillInfo OK arm (`FUN_0045b280`) is the same shape plus
`FUN_00551870(1, 0)`, and this one has no such call. The literal
`0x81200002` occurs exactly once in the whole image, at VA `0x45d6c2` (file
offset 382,658), inside that compare; a complete search of all 5,251,072
eligible initialized bytes found no other site
(ev_7676f61a1e5c94e50b82b64efc43a43e1491682ec65054cf37a35cf5f2345a38,
arm read `ev_479431affc4e76afd95da025e7fde1d1f8286906e625f314fb4733069fd8c3a3`).
`FUN_0045d6b0` has no resolved incoming call reference, so even the exe
reaches this arm through the sheet's dispatch table, not by a named caller.
The bind does give the id a hit area: the staged `Dialog_MusicInfo.bnd` inks
`0x81200002`, and `0x81200014` too (guard
`music_info_sheet_stages_inking_rects_from_its_bind`). The QUESTION id stays
inert: a complete dword search for `0x81200014` returns zero matches
(ev_547a370fa50ef6db6142512cd0ee7b72b3d34c176564457947dd64233dc164f4).
The port of the cancel arm is ready (six instructions, no cue) but has no
non-test caller until this sheet mounts, so it waits on the mount below.
See `docs/parity/pool-singles-statics.md` §3.

## What the client does now

The `.bnd` rect source is staged at boot next to the other parked sheets,
and the 20 paint ids resolve in the generated census. No client input path
posts message type `0x17`, so no player-visible `DIALOG_MUSICINFO` frame is
claimed. The messenger PopUpMenu actions remain labeled no-ops.

## OPEN — exact missing piece

`N-MOUNT`: the missing piece is the **messenger popup host**, not a writer
or a rect source. Next evidence step: pin one qualified 7.55 frame with
`DIALOG_MESSENGER_POPUPMENU` open and action 05 pressed, name the host
state and its friend record, then wire that one press from boot through
the staged rect to a `type 0x17` mount. Until then the staged sheet is
geometry only (ADR-0012).

## Fresh read (2026-12-06, `unknown-handlers-3` lane): the arm is a class virtual, and the emitters are pinned to the byte

This pass re-read the two ends of the chain. It changes no verdict — the
row stays `NONE` — but it removes the last "capture-gated" phrasing and
names the exact missing port.

**The arm is a vtable slot, not a scene case.** `FUN_0045d6b0`
(VA `0x45d6b0`, file `0x5d6b0`) takes the pressed code, compares it with
`0x81200002` and posts `FUN_00478c90(100, 0, 0, 0)`. Its address is stored
at `0x6463b4`, which is slot 10 (offset `+0x28`) of the `CDMusicInfo`
primary vftable at `0x64638c`, the pair the constructor `FUN_0045c480`
stamps (`ev_f681a40ed16eb4fb355d80a3bf961b60e882c01d9ef64348efc1c3ae200f1a33`
for the constructor instructions,
`ev_5f5e73ff2f7650aacfb382b7748c475dbd32e33b0d8c687f3a838d295c2f2ab2`
for the data reference). `CDConference`'s close arm sits in the same slot
of its own class (`docs/parity/room-live-input-statics.md` § fifth wave),
so "the sheet dispatches it indirectly" is now a named mechanism: the
control pump hands the code to the sheet object's command virtual.

**The emitters post only after a failed friend scan.** The messenger
pop-up arm `FUN_00473280` (VA `0x473280`, file `0x73280`,
`ev_53c809b4fb95045b956e9986a759fe0d88fae4b7d0f3ad3d39560be9921cc274`)
routes five controls `0x8a200002`..`0x8a200006`. Each arm walks the
messenger record vector (element stride `0x6a88`, row stride `0x3c` at
element `+4`), compares a row's first byte with the object's `+0x62` and
the row's name with the CString at `+0x189`, and on a **hit** closes the
sheet (`100`) and posts type `0x1a` with its own literal. Only the miss
path mounts the music-info sheet: `0x8a200006` closes the sheet, formats
two object words into a buffer and posts type `0x17` with sender `3`.
So `IDC_BUTTON_MESSENGER_POPUPMENU05` (`0x8A200006`) is **not** an
"action unpinned" no-op: its action is a local sheet mount with no wire.
The friend-list arm `FUN_004629c0` (file `0x429c0`) posts the same type
with sender `2`.

**What this means for the row.** `0x81200002` stays `NONE`, and the
blocker is now the messenger module, not a capture: our client has the
friend-list and popup sheets only as stand-ins (`crates/o2jam-shell/src/screens/game/messenger_control_dispatch.rs`,
`crates/o2jam-shell/src/screens/messenger.rs`), keeps no messenger friend
record vector, and posts no type-`0x17` mount. Next evidence step, in
order: (1) pin the messenger record vector's live reader in our client
(the friend rows the pop-up scans), (2) post the type-`0x17` mount from
the popup press, (3) port `FUN_0045c560`'s writer text (song title,
artist, genre, level, note count from the global song vector at stride
`0x1b4`), and (4) let the CANCEL arm ride in that dispatch — its behaviour
is already fully read and needs no new evidence.
