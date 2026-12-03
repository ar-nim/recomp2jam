# Playing slot chrome (7.55, static spec)

Target: `OTwo.exe` sha256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2, image base `0x400000`. All VAs below are file offsets plus
`0x400000` for `.text`. Own-words description only; no disassembly.

## The one gate

`FUN_004da630` (VA `0x4da630`, file `0xda630`, evidence
`ev_c1b3104fc3638a599479ff69acad23628251727cf30b922d85346deda1181815`)
builds every Playing seat object. It walks wire seats `0..8` and admits
a seat only when `DAT_00778a16[seat] == 1` **and** the member record at
`record_base + seat*0x11c` has a nonzero `0x00ff0000` word. This is a
per-seat presence plus worn-art test, never a scene-wide flag. It then
stores the returned object at `state + 0xf4 + seat*4`, and keeps a
separate `local_140` counter that advances only for admitted seats.

That counter is the packed, occupied-only ordinal. It selects the seat
base rect `Map_Avatar.bnd + ordinal*0x10` (first loop) and
`Avatar_Info.bnd + ordinal*0x10` (second loop). Each painter receives
the **wire** seat as its first argument and the base rect origin as
its next two, so painters translate a template rect by that origin.
Empty seats consume no ordinal: a peer in wire seat 4 can paint in
packed row 0.

The avatar body is staged first: control code `0x1b700001 + ordinal`
is passed to the loader (`FUN_0052b440`), and the `Map_Avatar.bnd`
rect is written into the avatar object at `+0x1e4`/`+0x1e8`. Evidence
`ev_c1b3104f…`; control ids come from `Playing1.opi`
(`IDC_IMAGE_SPLAY_AVATAR1..8`, `0x1B700001..8`).

## Family paint sites

All controls are reached through a copy of the 0x11c-byte control
record indexed by `(code & 0xfff) - 1`; painters pass that index, not
the full code.

| family | painter, file offset | control index → code | rect / placement | evidence |
|---|---|---|---|---|
| level (`TEXT_SPLAY_LEVEL*`, 7 census ids) | `FUN_004e01d0`, `0xe01d0` | `+0x10` → `0x1b400011` | `Avatar_Info.bnd` rect 0 (`+0x0`), text `Lv.%d` from self `0x77cd20` or peer base `+0x2190` | `ev_36c779bb79aa6b32c99d6b254c3bd5d6d7a1aec3c63950c449a7770c6b4eca6d` |
| nickname text (`TEXT_SPLAY_NICKNAME*`) | `FUN_004e0350`, `0xe0350` | `+0x18` → `0x1b400019` | rect 1 (`+0x10`), member string at record `+5`, colour from rank byte `+0x31 − 1` | `ev_36c779bb…` |
| nickname image (`IMAGE_SPLAY_NICKNAME*`) | `FUN_004e0490`, `0xe0490` | `+0x20` → `0x1b500021` | rect 2 (`+0x20`) plus lower life-art strip | `ev_3967fe71a2f78dfde4fb9e654246ca49cb149fe5f3d0160cf4215a745514dd3f` |
| sign (`IMAGE_SPLAY_SIGN*`) | same painter | `+0xc1` → `0x1b5000c2` | absolute x `template width + 500`, y `0xbe + wire_seat*0x28` | `ev_3967fe71…` |
| shadow (`IMAGE_SPLAY_SHADOW*`) | `FUN_004e00d0`, `0xe00d0` | `+8` → `0x1b500009` | rect 3 (`+0x30`) | `ev_c1b3104f…` |
| rank (`IMAGE_SPLAY_RANK*`) | `FUN_004e1470`, `0xe1470` | `+0x50` → `0x1b500051` | rect 9 (`+0x90`), text at `(left−0x30, top+0x1a)` | `ev_42f018c6f4e46bc980f1ac545d80b774e1d8cb91b7e4ad098b5923cccbe7ec66` |
| emblems (`EMBLEMLIFE*`, `EMBLEMDECISION*`, `EMBLEMEFFECT*`) | `FUN_004e08b0`, `0xe08b0` | `+0x58`/`+0x60`/`+0x68` → `0x1b500059`/`0x61`/`0x69` (first seat; `+seat` picks the other seven) | rects 10/11/12 (`+0xa0`/`+0xb0`/`+0xc0`) | `ev_2803f7ea94c0983adc8650a1fd45f1ed78592db434aad329d05c5d8118d532c7` |

### Emblem painter: what the EXE reads (2026-12-03)

`FUN_004e08b0` (file `0xe08b0`, body `0xe08b0..0xe0af3`, same target hash
as the header) takes the wire seat and two base coordinates. Its control
array is the one at `state+0x50 -> +0xc`; it reads record
`(seat + family_ordinal) * 0x11c` for the three family ordinals, stores
the resulting image objects at `state+0x154/+0x174/+0x194 + seat*4`, and
draws each at the seat's own rect. The three families are, in call order:
life (ordinal `0x58`, ids `0x1b500059..60`, sprite
`Avatar_Info_EmblemLife.ojs`), decision (`0x60`, `0x1b500061..68`,
`Avatar_Info_EmblemDecision.ojs`) and effect (`0x68`, `0x1b500069..70`,
`Avatar_Info_EmblemEffect.ojs`); the code/id names come from the shipped
`Playing1.opi` control list, not from an REA symbol.

All three rects come from the sheet pointer at `state+0x36c`, which is
the `Avatar_Info.bnd` loaded by the seat builder (`FUN_004da630`, file
`0xda630`). They are the raw records at `+0xa0`, `+0xb0` and `+0xc0` —
indices 10, 11 and 12 — copied and shifted by the seat's base x/y, then
used as the sprite draw rect and as the text position with frame 2.
The shipped `Avatar_Info.bnd` (slot 454 in `Playing1.opi`, 166 bytes,
magic `0xffffffff`, count `10`, ten 16-byte records) ends at `+0xa0`:
all three emblem reads are past the 160-byte record array.

### Caller trace: no live chain

The Playing seat builder `FUN_004da630` is reached from VAs `0x4ed140`
and `0x4f0d30` (file `0xed140` / `0xf0d30`; REA callers
`ev_27437ea56c7e74100e22624ced79c537589522fe46b6816d1375cc29eb97419b`).
Its second loop calls ten painters: files `0xe00d0`, `0xe01d0`,
`0xe0350`, `0xe0490`, `0xe07b0`, `0xe0b00`, `0xe0bf0`, `0xe11d0`,
`0xe12a0`, `0xe1470`. `0xe08b0` is not in that list, nor in the
network-playing builder `FUN_004e4ee0` (file `0xe4ee0`), which calls
only `0xe01d0`, `0xe0350`, `0xe0490`. REA reports zero callers
(`ev_9402fefc8db1714948665ffa900eb1ff3cdc8558cf05ea8f1632223a0401ee79`,
`ev_f610400cfdb3d6da7a9a982ccb3d351bcd150faf758c6bf0b46186cd60f6a9ad`)
and zero xrefs (`ev_99fb54c0bdd39583f5c31f64e3b4119ad984309087c676fe94a82d3372818b3e`).
A full-image byte scan of the same sha256 found no relative call or jump
whose target is file `0xe08b0`, and no absolute pointer bytes for VA
`0x4e08b0`, file `0xe08b0`, or the three-byte `0x4e08b0` immediate
(`ev_59740ca90dfda231362c53e2fc5330b93ac5909ca779ad98d364ecb6767e02e9`,
`ev_96417f55b95d0a820744f48b4e30a0b3c280ec2a3573d5488c9af5c996894d23`,
`ev_85f90835d37059c3593f224acc9a86f9059e088cae7c570a8e1c71547b44f6f1`).
A computed call remains possible in principle; the static result is that
no player-visible chain reaches this painter.

The 24 emblem rows stay OPEN with no port: nothing reaches the painter,
and its only rect source is outside the shipped sheet. The seam guard
`unreferenced_emblem_templates_have_no_geometry_in_the_ten_record_sheet`
(`screens/paint/playing_chrome.rs`) only pins that an out-of-sheet template
cannot alias a rect the shell paints; it is not a live ink guard.
Next evidence step: watch VA `0x4e08b0` in a stopped-state 7.55 Playing
session with a full eight-seat room and all three emblem families; if it
never executes, close the row as dead code rather than invent geometry.

## What the shell paints now

`screens::paint::playing_chrome` stages one row per **4015-seen joined-room
seat** — the shell's form of the exe's presence + member gate — and
paints level, nickname text, nickname plate, sign, shadow, rank and
the occupied seat's staged worn figure. Every family reads the seat's
own packed `Avatar_Info.bnd`/`Map_Avatar.bnd` rect; nothing reads a
global on/off. Template indices and the sign/rank offsets above are
exe literals, documented here; all rect geometry comes from staged
`.bnd` data through `BYNAME_TABLE`.

The shell's rank place comes from the 4015 rank mirror, not the exe's
member `+0x31` byte; the rank *frame* table is not pinned. The sign
face is a two-way label from the member gender byte, not a pinned
`Loading_Sign.ojs` frame. Emblems paint nothing (OPEN above). These
are presentation differences, recorded rather than silently resolved.

Live chain:
`main.rs::run_play → OnlineSession::apply_echo →
ScreenGame::apply_peer_echo → paint_at → ScreenGame::paint_playing →
stage_playing_chrome → paint_playing_slot_chrome`. Guards:
`playing_slot_chrome_follows_live_4015_seat_echo` (live, per seat),
plus seven seam guards named `*_chrome_inks_only_the_occupied_seat`
and `avatar_chrome_uses_the_occupied_seats_map_rect`.
