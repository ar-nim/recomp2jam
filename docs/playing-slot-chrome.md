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

### Avatar origin and shadow pad (VA `0x52b9b0` / `0x4e00d0`)

Target hex `83a04541…72c823b`, Ghidra 12.2. Own-words summary of
REA batch `ev_c4c9cde90b3890d46a316fae7e0cc380d81929dc3835d144a8ce4ccbea21b23c`
(paint, ctor, shadow painter, builder), assembly
`ev_f53e9fee0d0b3934c2a89b4e8b416b90dc49d7eabfeffbba52f100dc8cdeee9f`
(builder), wrapper batch `ev_fff8bed74211390d60ec7e3660205804a4ae09071ca9714787dce95f5dbe8a65`,
and draw-helper batch `ev_c1604201bf64fa5f644c629f65a8387f6f47ab16b1b5bbb750deaa17e2903a30`:

- **Ctor** `FUN_0052b180` (VA `0x52b180`, dword `0x7f` = byte
  `+0x1fc`): zeroes the stored origin words `+0x1e4`/`+0x1e8` and
  bottoms the control rect at `SetRect(0x59, 0x3c, 0xd4, 0xd2)`
  (89,60)-(212,210). The rect is not the paint origin; the builder
  overwrites the origin words per scene.
- **Builder first loop** (`FUN_004da630`, VA `0x4da630`): for each
  admitted seat it writes `Map_Avatar.bnd` rect `packed` left/top
  into the avatar object's `+0x1e4`/`+0x1e8` (assembly stores at
  VA `0x4da80f`/`0x4da821`). The packed start is the caller's
  argument: `FUN_004da630(0)` from the normal Playing setup
  (`FUN_004ed140`) and `FUN_004da630(6)` from the tutorial setup
  (`FUN_004f0d30`).
- **Paint** `FUN_0052b9b0` (CAvatar vtable slot): each part blits
  at `(+0x1e4 + 1, +0x1e8)` plus its surface record anchor; the
  draw helper `FUN_0041df80` adds the current frame's signed
  anchor shorts. No extent/visible-box centering exists in this
  path. So a figure stands with its authored canvas origin at
  the seat rect origin (+1 on x), feet at origin + feet anchor.
- **Shadow** `FUN_004e00d0` (VA `0xe00d0`): copies
  `Avatar_Info.bnd` record 3 (`+0x30`, shipped (121,194) 58x22),
  offsets it by the builder-supplied `(MapLeft - anchorX,
  MapTop - anchorY)`, stores the result as the shadow control's
  rect and draw position. The subtracted anchor is the current
  frame anchor of the surface at state `+0x53c` (BACK1 slot):
  `(0,0)` for the full-screen backdrop (`docs/parity/playing-paint-order.md`),
  so packed seat 0's pad lands at `(428,355)` native — under the
  feet. The stage-backplate `(204,0)` candidate for the same slot
  stays OPEN in that doc; the exe reference shadow sits at the
  `(0,0)` result, not 204 px left of it.
- **Shadow ink PINNED (layer-3 half-average kernel)**: the shipped
  `Avatar_Shadow.oji` body stores ellipse-shaped row spans whose
  pixel words are all zero (byte walk of the Playing1.opi body:
  22 spans, every pixel word 0; re-walked 2026-12-10: slot 100,
  offset 36118596, tag 0, magic `0x0555`, count 1, colorkey 0,
  58x22 at anchor (0,0), 1087 covered pixels). The exe never
  alpha-uploads this body: the sprite loader `FUN_00420da0`
  (VA `0x420da0`, `DXSprite.cpp`, ev_4ae0b1eb…) walks the row
  groups in its 16bpp arm (555→565 expansion, group headers kept
  in the frame buffer) and the draw runs through
  `FUN_00422040` DrawClip (VA `0x422040`, ev_9043f8a8…), whose
  layer-word switch at sprite `+0x148` picks a locked-page CPU
  kernel per layer: 1/2 opaque span memcpy (`FUN_00421ed0`),
  3/4 masked half-average (`FUN_00421690`: `((src&M)>>1) +
  ((dst&M)>>1)`, M=`0xf7de` at 565 / `0x7bde` at 555), 5
  per-pixel alpha over the byte plane (`FUN_004219d0`, the
  `.oja` arm), 6 solid-colour alpha fill (`FUN_00421cf0`)
  (kernels ev_ee0f99f8…). This painter sets layer 3
  (`FUN_00430130(3)` → sprite SetLayer `FUN_00420d40` writes
  `+0x148`, ev_cf753a86…) on the Playing tick
  (`FUN_004efe70` → `FUN_004f03a0` → `FUN_004ed140` →
  `FUN_004da630` → `FUN_004e00d0`; ev_cebbd14d…, ev_ee6bb71b…,
  ev_da16b689…), so the stored zero words average against the
  venue: `(dst & M) >> 1` inside spans — the observed 50%
  ellipse falls out of the kernel directly. The
  `CCImageBox::Draw` `.oji` arm (`FUN_0050a890`, ev_d0751168…)
  stages layer 2 but draws no pixels, and the
  `FUN_00585500`/`FUN_005844a0` flags (`0x10`/`0x11` clipped
  bit into page slot `+0x1c`, ev_04af2273…) belong to the
  CDXSurface page path, not this sprite copy — `docs/ui-draw.md`
  step 7 stays OPEN for surfaces only. Port:
  `AvatarFigure::paint_shadow_average` over the span-coverage
  mask the prefixed decoder records (`FigureLayer::covered`),
  through `blend_half_average_565`/`blit_rgb555_half_average`
  in `o2jam-render`; the prefixed zero-key alias un-reverses
  for the average (the exe averages the stored zero words).
  Guards: `layer3_half_average_matches_the_exe_kernel`,
  `half_average_blit_inks_only_covered_pixels`,
  `deck_shadow_paints_at_the_exe_rect_under_the_figure`,
  `shadow_art_paints_at_map_plus_template_for_the_occupied_seat`
  (mutation-proven). Measured 2026-12-10: playing cell_2_1
  5.755 → 3.3325, zero regressions (the shots walk now mirrors
  the live by-name staging that carries the template rect).

Shell port: `AvatarFigure::paint_at_stored_origin` (solo deck in
`AvatarScene`, peers in `paint_playing_slot_chrome`) and the
shadow pad blitted from the staged `Avatar_Shadow.oji` body at
record 3 + Map origin through the layer-3 half-average kernel
(shadow ink section above; a missing body keeps the
flat pad fill in the peer chrome). The staged shadow placements at
`State_Playing.bnd` rects 8..15 (top-right strips) are retired:
they were never pads. Guards:
`figure_paints_at_the_stored_seat_origin`,
`deck_shadow_paints_at_the_exe_rect_under_the_figure`,
`avatar_paints_at_stored_origin_plus_one_plus_anchor`,
`shadow_art_paints_at_map_plus_template_for_the_occupied_seat`
(each reds under the old centered/fill placement). Waiting and
MyRoom seat figures still center their visible box: their
builder origin writes are not yet read (next evidence step:
the waiting seat builder's `+0x1e4` write; `FUN_004b2e30` only
sets frame args).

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
`.bnd` data through `BYNAME_TABLE`. The worn figure paints at its
stored Map origin plus anchor and the shadow pad paints its staged
art at record 3 + Map origin (origin section above); the solo deck
figure in `AvatarScene` follows the same stored-origin rule with
its pad under the feet.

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

## The eight popup controls: per-seat chat bubbles (2026-12-03)

The eight `IDC_IMAGE_SPLAY_POPUP1..8` entries (`0x1B500031..38`) and
their 24 text lines (`0x1B400039..50`) are not a scene-wide notice.
They are one speech bubble per Playing seat, fed by in-song chat.
Evidence: REA batch
`ev_68769e8fdfe59c355d80b3ec45dce55fee6f191219060747fc8f2d07383eee3c`
(Ghidra 12.2, target SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`)
and the assembly read `ev_a935fed7f0d6ca041278f511952ded08083c06066f0c2c6346ae8547dd3fbbc7`.

**The array at `0x4da8b1` is not the popup writer.** That site is inside
`FUN_004da630`; it stores the eight avatar objects at `state+0xf4 + seat*4`
after reading the member record at `list_base + seat*0x11c` and testing
`& 0x00ff0000`. The seven-control hide loop at `FUN_004e2d60` reads
`state+0x50 + index*4` for indices `0x22..0x28`; those are the eight
nickname image controls (`0x1B500022..28`), not the popups.

**Frame writer.** `FUN_004da630` calls `FUN_004e11d0(seat, x, y)` and
`FUN_004e12a0(seat, x, y)` for each admitted seat. `FUN_004e11d0` takes
a copy of control block `(seat+0x30)*0x11c` — control code `0x1B500031+seat`
because the block array starts at code low `1` — stores it at
`state+0x27c + seat*4`, copies `Avatar_Info.bnd` record 5 (`+0x50`,
`(95,3)-(199,61)` in the shipped sheet), offsets it by `(-0x5a, 0)`
plus the seat base, and writes that rect into the control. `FUN_004e12a0`
does the same for records 6/7/8 (`+0x60/+0x70/+0x80`) with `(+10,+4)`
offsets; their blocks are `(seat+0x38/0x40/0x48)*0x11c`, codes
`0x1B400039/41/49+seat`. Callers: `ev_fdc10b39802980dc9c38bfe61e9cf213ab93bfcfe974cd647ece067c07691479`,
`ev_621f34927bfde7532847c5615d9e7048709dc29ad0a73bbb0ed2c42d9a0fa582`.
The frame sprite is `PopUp.ojs` (`Playing1.opi` slot 98, three frames
104×31, 104×44 and 104×58), the sprite named by all eight popup entries.

**Caption writer.** `FUN_004ec700` is a vtable arm of the Playing state:
its address sits at file `0x24b3dc` in the table that also names
`Normal_TimeBar.ojs`/`Playing_ChatWindow.oji` (`ev_39a89fc91c2c512dc587d4f208b26176ee2d31d438e409e54e2cc3e6ccbe1522`).
Its `param_2 == 0xbc4` arm copies the incoming content bytes, then
uses the copied byte length to choose one caption line: at most 12
bytes goes to line 1, 14..=24 to line 2, 13 or 25+ to line 3 (compares
at `0x4ed00a`/`0x4ed061`/`0x4ed06a`; the decompiler's else-if is
inverted). It writes that line into `state+0x29c/+0x2bc/+0x2dc + seat*4`,
records the line count at `state+0x300 + seat*8`, and raises the bubble
gate at `state+0x2fc + seat*8`. `FUN_0055e740` posts exactly this event
for wire 3012 when the current screen is Playing, using the trailing
seat byte and the content bytes only; the sender is not written into
the bubble. `FUN_004daba0` compares the three line counts strictly; the
largest wins, ties show nothing, and the chosen frame uses `PopUp.ojs`
frame 1/2/3 while the matching line is shown.

**Shell now.** `ScreenGame::push_playing_user_message` stages one bubble
per wire seat from 3012; `OnlineSession::drain_peer_echoes` folds the
frame while Playing; `paint_playing` calls
`paint_playing_chat_bubbles`, which reads the staged `Avatar_Info.bnd`
records and the staged `PopUp.ojs` figure. Guards:
`playing_chat_bubble_line_uses_the_exe_byte_length_arms` (constants),
`playing_chat_bubble_inks_only_the_speaking_seats_rects` (seam),
`playing_chat_caption_follows_a_live_3012_line_to_its_seat` (live wire
to staged state). The exact wrap-to-line-count value from
`FUN_00411e60` at global `0x768120+0x3c` stays OPEN: our shell writes
the length-selected line directly because the other two lines are
empty, so the strict comparison has one non-empty candidate. Next
evidence step: a stopped-state read of `0x768120+0x3c` during a real
three-line chat bubble if a bubble ever shows a different line.
