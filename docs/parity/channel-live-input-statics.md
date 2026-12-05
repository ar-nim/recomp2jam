# Channel live-input statics (interaction pool #916)

Oracle: `OTwo.exe` / `AngelO2Jam.exe`, 5,029,888 bytes, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4d2e9dd1def72c823b`,
Ghidra 12.2. Repo citations are file offsets; the sites below use
`VA = file offset + 0x400000`. Evidence is from live REA batch
decompiles of this exact file, not from a screenshot.

- `ev_88f325514f0b696a288d527f6d7f9bed60bd37cc73c100e5b3c786a34cf4b8ed`
  — the Channel dialog dispatch at VA `0x474630` (file `0x74630`,
  `FUN_00474630`) and its sibling extend-row arm at VA `0x474570`
  (file `0x74570`, `FUN_00474570`).
- `ev_6849e279e94ae133f4c0880417fd8cc75d30e039f18fa01491c7c336d6449135`
  — the reconnect helper at VA `0x58c6c0` (file `0x18c6c0`,
  `FUN_0058c6c0`). The other two addresses in that batch resolved to
  containing functions and are not used by this spec; no claim here
  rests on them.
- `ev_d4d3bc166f006d59236b2e3d871c76ed46590a3eab20f5c5453c0b8852191472`
  — batch decompile of the Channel extend arm at VA `0x474570` (file
  `0x74570`, `FUN_00474570`), its hit handler at VA `0x475260` (file
  `0x75260`, `FUN_00475260`), and the cursor getter at VA `0x5488f0`
  (file `0x1488f0`, `FUN_005488f0`). All three resolved to their exact
  entries; this evidence is the source for the second-wave spec below.

## Selection: the first controls a player meets after the emblem

The first Channel click is a row or the dialog X; both already have a
tier-3 leg (`live_channel_dialog_row_x_and_scroll_clicks_answer_from_boot`
in `live_planet_channel_legs.rs`). The next controls on the open
dialog are the five channel-family buttons. This lane takes the four
that cover every distinct exe host/port pair:

| id | control | family | staged hit area |
|---|---|---|---|
| `0x8C201011` | `IDC_BUTTON_CHANNEL_INFO_HARD` | host 0, low port | `Dialog_ChannelInfo.bnd` mode rect |
| `0x8C201012` | `IDC_BUTTON_CHANNEL_INFO_NORMAL` | host 1, high port | `Dialog_ChannelInfo.bnd` mode rect |
| `0x8C201013` | `IDC_BUTTON_CHANNEL_INFO_EASY` | host 1, low port | `Dialog_ChannelInfo.bnd` mode rect |
| `0x8C201014` | `IDC_BUTTON_CHANNEL_INFO_FREE` | host 2, high port | `Dialog_ChannelInfo.bnd` mode rect |

`0x8C201015` (`DRUM`, host 2 + low port) reuses a pair already covered
by EASY and FREE and stays `NONE`. The four scroll controls declared in
the same state are `DEAD` in the screening inventory, so they are not
candidates (negative below).

## Dispatch arm: `FUN_00474630`, VA `0x474630` / file `0x74630`

The arm admits codes strictly below `0x8c201016`. Codes below
`0x8c201011` take a different branch; that branch is the four extend
rows below, not the family buttons. For a family code the arm:

1. Calls the external gate `FUN_004f7a10()` and takes its return word.
   A value of `1` routes to the notice at global string
   `DAT_00647210` and no family, host, or list state is written. This
   is the boot's relay-down condition, not a property of any one mode.
2. Otherwise it asks `FUN_00433af0` to reduce the code against the
   base `0x8c201011` with a five-entry bound. It writes the offset to
   global `DAT_0076fc38`; the constant added to the code in the
   decompiled read is `0x73dfefef`, the two's-complement form of
   `-0x8c201011`, so the word is `code - 0x8c201011`. It resets global
   `DAT_0076fc50` to zero and enters the arm only while that offset is
   below five. The same gate means no other code in the declared
   block can select a family.
3. It clears the dialog's list word at `this+0x184` and the child
   list word at `*(this+0x208)+0xb8` before the reconnect. It calls
   `FUN_00551870(1,0)`, `FUN_0058c640` and then the reconnect helper
   `FUN_0058c6c0` with the whole code. Only a zero return from that
   helper would raise the relay string at `DAT_006471e8`.
4. It finishes with `FUN_0053fad0()`, `FUN_0050f030(10,0)` and
   `FUN_00475000(1)`.

What the arm does **not** read: a row number, a channel id, the room
list, a key code or any chart data. The only player input it consumes
is the control code. That is why the tier-3 legs can assert a staged
endpoint and a cleared row view without needing a server answer.

Sibling `FUN_00474570` (VA `0x474570` / file `0x74570`) accepts only
codes strictly between `0x8c01a002` and `0x8c01a007`, computes the
same style of offset against `DAT_00769e70`, reads the pointer from
`FUN_005488f0`, and hit-tests four rects at `this+0x188 + i*0x10`,
calling `FUN_00475260` on a hit. Its rect array begins sixteen bytes
before the family handler's `this+0x1c8 + i*0x10` array in
`FUN_00474630`; the two blocks are separate. The four extend ids
`0x8C01A003..06` are specced and guarded in the second-wave section below.

## Reconnect helper: `FUN_0058c6c0`, VA `0x58c6c0` / file `0x18c6c0`

The helper keeps a three-element host array in its own frame:
`203.238.136.183` (index 0), `203.238.136.182` (index 1),
`203.238.136.184` (index 2). Its switch has two shapes that agree on
the same five codes: the explicit cases for `0x8c201012..15` and a
second reduction of the code against the same base. Read together,
they select:

| code | family | host index | port word |
|---|---|---:|---|
| `0x8c201011` | HARD | 0 | `0x998f` |
| `0x8c201012` | NORMAL | 1 | `0x9990` |
| `0x8c201013` | EASY | 1 | `0x998f` |
| `0x8c201014` | FREE | 2 | `0x9990` |
| `0x8c201015` | DRUM | 2 | `0x998f` |

The port is packed into a dword with the high word carried from the
caller's `EDX`; the helper calls `FUN_005afaf0` with the host string
and that packed word, then runs its 50,000 ms / 10,000 ms timeout and
authorize/login sequence. It writes three descriptor words: `1` at
`this+0x103b0`, `1` at `this+0x10408`, and the result of
`FUN_00411e60()` at `this+0x103c0`. Every path returns `1`. The
relay-failure notice in the caller is therefore unreachable here;
this contradiction is kept open, not resolved (already documented in
`docs/parity/coverage/channel.md`).

The Rust port keeps the table in
`crates/o2jam-shell/src/screens/lobby_controls.rs`
(`CHANNEL_MODE_HOSTS`, `CHANNEL_PORT_LOW`, `CHANNEL_PORT_HIGH`,
`ChannelMode::{host_index, port, reconnect_target}`). The shell's
`ScreenGame::press_channel_mode` copies the dispatch order: gate
first, then mode/host staging, then row and scroll reset. The session
dials the staged endpoint on its next socket poll, so a guard must
read the endpoint before asking for a repaint — a live frame would
otherwise try the real host.

## Negative: the DEAD rows are not guard candidates

The eight `NONE` rows with `OPEN · DEAD` screening verdicts are
`0x12000000` (`IDC_STATE_CHANNEL`), `0x1220001B..1D` (CHOBO/JUNGSU/GOSU)
and `0x8C20000D..10` (SCROLLUP/SCROLLDOWN/SCROLLBAR/SCROLLRANGE).
`docs/pins/control-screening.md` records no hit area for them, and
`docs/parity/coverage/channel.md` records the bare `BOUND`
`STATE_CHANNEL` block as staged with zero rects (exe
`FUN_0048a060` / `FUN_0048a620`, `ev_9c996398…`). For the block self
`0x12000000` the basis gets sharper than "zero rect": the stager's entry loop
builds a control only when `code & 0xff0000` is non-zero (test at VA `0x48a134`
/ file `0x8a134`,
ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512), so a
state-letter code with a zero middle byte is never constructed, and no `.text`
instruction carries the literal
(ev_6fca6cae1a1027f96ac36b9f88445e59105ef7fbad2e5a4b232dc96d2bef74e3). The
other 17 codes the pin cites for this block (the ten `EXBUTTON` ids, the five
`BACK`/`RANK`/`CONTESTRANK`/`LEFT`/`RIGHT` ids and `CHOBO`/`JUNGSU`/`GOSU`)
likewise return zero byte matches in `.text`; each pin row carries its own
search id. A click
guard on
those ids would be tautological: the guard would have to invent the
rect it then asserts. They stay `NONE · DEAD`. Next evidence step, if
someone wants them live: one stopped-state hit-test read of a row
code over the staged board, to test the contradiction kept in
`docs/parity/interaction-gap-inventory.md` § Conflicts kept open.

The other live-looking rows left `NONE` after the first two waves —
`0x8C02100C`, `0x8C200002`, `0x8C20001B` and `0x8C201015` — are taken by
the third wave below. The four extend ids `0x8C01A003..06` were taken by
the second wave above.

## Second wave: the four row extend ids

The next controls after a family press are the four extend cells over the
channel list. The inventory now marks them `LIVE`; the exe gives each a
live arm and they are not in the eight `DEAD` rows.

| id | control | hit site | guard subject |
|---|---|---|---|
| `0x8C01A003` | `IDC_BUTTON_CHANNEL_INFO_EXTEND1` | extend rect index 0 | first visible row, channel id 3 in the staged list |
| `0x8C01A004` | `IDC_BUTTON_CHANNEL_INFO_EXTEND2` | extend rect index 1 | second row, channel id 4 |
| `0x8C01A005` | `IDC_BUTTON_CHANNEL_INFO_EXTEND3` | extend rect index 2 | third row, channel id 5 |
| `0x8C01A006` | `IDC_BUTTON_CHANNEL_INFO_EXTEND4` | extend rect index 3 | fourth row, channel id 6 |

### Extend dispatch: `FUN_00474570`, VA `0x474570` / file `0x74570`

The arm admits only codes strictly above `0x8c01a002` and strictly below
`0x8c01a007`, so exactly `0x8c01a003..06` enter it. It writes global
`DAT_00769e70` (VA `0x769e70` / file `0x369e70`) with the control code
plus `0x73fe5ffd` (the two's-complement form of `-0x8c01a003`) plus the
word at `this+0x184`. The result is the code's small offset from the
extend base added to a dialog-held list word; no row number comes from
a key event. It then calls `FUN_005488f0` for the cursor: that getter
reads `this+0x70` and `this+0x74`, so the hit test uses the live pointer,
not a child control's stored rect. Four `PtInRect` calls test
`this+0x188 + index*0x10` for index `0..3` and call `FUN_00475260` when
one contains the cursor. The rects are a different array from the
family buttons' `this+0x1c8 + index*0x10`; the two arms stay separate.

### Hit handler: `FUN_00475260`, VA `0x475260` / file `0x75260`

When `DAT_007685b0` (VA `0x7685b0` / file `0x3685b0`) is zero, the
handler takes a different branch through `FUN_005a8a70`,
`FUN_005a6ed0` and `FUN_005a6d10`, and posts a `1000` code on its
fallback path. In the normal channel-list branch it requires
`DAT_0076fc50` (file `0x36fc50`) to be zero and `FUN_00556680(0)` to
return the empty byte; then it cues UI effect 9, computes the quotient
of `DAT_00769e70` by `0x1e` into `DAT_00768ba4`, and forms
`DAT_0076fc34` (file `0x36fc34`) as `DAT_0076fc38 * 300 +
DAT_00769e70`. A zero byte in the 16-byte-stride array at
`DAT_00769e80` plus that index selects the notice at `DAT_00647334`
(file `0x247334`); otherwise the handler sends opcode `0x3ec` (1004)
with the channel word from the parallel array at `DAT_00769e76` plus
the same stride and index. What it does not read: a key code, a chat
draft, a chart, or a room row. That is why the tier-3 legs can assert
an exact 1004 pair from the staged list without a server-side fixture
beyond the boot gateway.

The Rust port does not stage these four ids as `.bnd` placements — the
dump of the live Channel scene has the five family buttons only. The
visible row faces come from the exe-pinned row rects in
`docs/channel-fill.md` (origins `224`, `275`, `324`, `375`; the enter
face sits `12` px below a row origin), and the session bridge sends
`ChannelLogin` 1004 from `begin_channel_login` on the next poll. The
guards therefore click those pinned face centres and read the 1004
body, which is the player-visible effect of the exe arm. They stage
six non-resident channel ids `3..8`: the boot resident channel replays
locally and sends no wire frame, so it is excluded from the extend
pool by design.

Evidence `ev_d4d3bc166f006d59236b2e3d871c76ed46590a3eab20f5c5453c0b8852191472`,
exe SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4d2e9dd1def72c823b`.

## Third wave: the sheet's close, its exit power button, the bar drag and DRUM

The second wave finished the four extend cells. Exactly four non-`DEAD`
ids were still `NONE` in the Channel block, and all four are controls on
the open sheet a player reaches without leaving it: the X, the power
button at the sheet's bottom-right corner, the scrollbar composite, and
the fifth family button. The other eight `NONE` ids stay `DEAD` (see the
negative above).

| id | control | bnd rect (`Dialog_ChannelInfo.bnd`) | exe site | guard subject |
|---|---|---|---|---|
| `0x8C200002` | `IDC_BUTTON_CHANNEL_INFO_CLOSE` | (541,151) 48x38 | `FUN_00474800` VA `0x474800` / file `0x74800` | the close rect answers only inside the record |
| `0x8C20001B` | `IDC_BUTTON_CHANNEL_INFO_EXIT` | (750,561) 38x38 | `FUN_00474800` VA `0x474800` / file `0x74800` | the quit question opens, captioned by the transfer flag |
| `0x8C02100C` | `IDC_SCROLL_CHANNEL_INFO` | (573,213) 21x216 | notify arms `FUN_004749a0`/`FUN_004749f0` VA `0x4749a0`/`0x4749f0`, file `0x749a0`/`0x749f0` | a bar drag absolute-sets the list top |
| `0x8C201015` | `IDC_BUTTON_CHANNEL_INFO_DRUM` | (510,32) 99x112 | `FUN_00474630` VA `0x474630` / file `0x74630` + `FUN_0058c6c0` VA `0x58c6c0` / file `0x18c6c0` | host index 2, port `0x998f` |

Evidence: `ev_f8e1b07890033adc4f4d4f66036e08f518b7c2f2e6861010446d257f09906bda`
(the close/exit dispatch, both scroll notify arms and the rect re-stage),
`ev_c011358ef9d08347ef8b35d32e45b942516088a6f6cd5766f99ae6213299eeb9`
(the download predicate, the drag tick and the bar position setter) and
`ev_ea1661756c1c44c91ab346a18305e08d4f797eac4edbf3b357917bc65b215853`
(the reconnect helper). All four rects are the sheet's own records: the
parsed sheet declares `0x8c200002` at rect 1, `0x8c02100c` at rect 11 and
`0x8c20001b` at the corner record, and the three scrollbar children
`0x8c20000d..10` nest inside the composite's track.

### Close and exit: `FUN_00474800`, VA `0x474800` / file `0x74800`

The function takes one control code and compares it against exactly two
words, `0x8c200002` and `0x8c20001b`. Every other code falls through.

- **Close.** It posts the client message with category `100`, subcode
  `0`, and no text, then calls the sheet's child window at vtable slot 2
  with message `0x0f` and its own control code. The sheet's own state,
  the list and the socket are untouched here: the screen step belongs to
  whoever owns that child.
- **Exit.** It plays UI effect slot `5` — the same slot the planet exit
  disc emits — then calls the sheet's own virtual at vtable `+0x28` with
  the CLOSE code, so the corner button reuses the X's close path. Then it
  posts the notice with subcode `0xffe`. The text comes from the download
  predicate `FUN_004f7a10` (VA `0x4f7a10` / file `0xf7a10`), which returns
  one dword read at `+0x58` of its object: while that word is `1` the
  caption is the two-line cancel-and-exit text at file `0x247278`
  (`다운로드 받고 있는 곡이 있습니다. 다운로드를 취소하고 게임을
  종료하시겠습니까?`), otherwise the plain quit text at file `0x247258`
  (`게임을 종료하시겠습니까?`).

What neither branch reads: a row number, a channel id, a key code, a
chart, or the room list. The only inputs are the control word and the
one transfer word, which is why a boot leg can assert the sheet and its
caption without a server-side fixture.

The same predicate gates the family arm: while a transfer stands, a mode
press raises the notice at file `0x247210` (`다운받고 있는 곡이
있습니다.` … move planet) instead of staging an endpoint. Our port models
that condition as a relay socket probe (`recomp2jam::relay_gate`),
while the exe reads a field; the contradiction is kept open. Next
evidence step: one stopped-state read of `+0x58` on the object passed to
`FUN_004f7a10`, or an xref walk of its writers, before renaming the port
rule.

### Scroll notify arms: `FUN_004749a0` / `FUN_004749f0`

Both arms sit on the sheet's notify path and take the same three
arguments (control code, notify id, delta). The up arm enters only for
notify id `0x13`, the down arm only for `0x14`, and both require the
control code `0x8c02100c`. The body is the same in the two: add the
delta to the dialog's list top at `this+0x184` and call the re-stage
`FUN_00475000(0)` (VA `0x475000` / file `0x75000`).

The re-stage is what makes a scroll visible. It composes the family
offset `DAT_0076fc38 * 300` with the list top, walks the four extend
slots, resolves each extend control by code `0x8c01a003 + slot`, and
copies that control's two rect pairs into the sheet's own arrays at
`this+0x188` and `this+0x1c8` — the extend hit areas and the family hit
areas. A row whose 16-byte-stride flag byte is clear zeroes both rects
instead. Nothing is painted here: the four visible cells take new hit
areas and the next paint follows them.

The bar drag reuses that notify through an absolute set. The motion tick
`FUN_0050e7c0` (VA `0x50e7c0` / file `0x10e7c0`) returns at once while
the captured flag at `this+0xc4` is clear; with capture it clamps the
cursor to the track pair (vertical: `+0xac`..`+0xb4`), takes the offset
and calls the position setter `FUN_0050ec20` (VA `0x50ec20` / file
`0x10ec20`). The setter clamps its position to `[0, max - page]`
(`+0xb8` against `+0xbc`/`+0xc0`) and notifies with the difference, so
the same two arms receive a drag step. Our port keeps the shell
arithmetic in `ChannelScene::drag_to` and the capture arm in
`ChannelScene::arm_drag`.

### DRUM: the fifth family code

The reconnect helper re-states the wave-one table for the last code: the
switch case `0x8c201015` stores port `0x998f` and host index `2`, which is
`203.238.136.184`, the same pair EASY and FREE take between them. The
family arm above admits it through the same five-entry range, so the
press has no branch of its own; it is the fifth value of one arm, and the
leg asserts the full staged pair rather than a new constant.

### Negative (revised)

The four ids this wave took were the only non-`DEAD` `NONE` rows in the
Channel block, so the block now holds only the eight `DEAD` rows as
`NONE`: `0x12000000`, `0x1220001B..1D` and `0x8C20000D..10`. A click guard
on those would invent the rect it then asserts (they stage a zero rect),
so they stay `NONE` with the next evidence step in the section above:
one stopped-state hit-test read of a row code over the staged board.

## Tier-3 guard mapping

All twelve legs boot through `connect::connect_and_login_with_transport`
(`main.rs::run_play` path), dismiss the splash, click the staged
emblem to enter Channel, and drive the pointer through
`GameLoop::ingest_snapshot`. The five family legs read each button's
centre from the `Dialog_ChannelInfo.bnd` placement staged by live boot
and assert the family, exact host/port pair, cleared row view, painted
pixels in the row band and no premature wire frame. The four extend
legs click the exe-pinned row face centres and assert the exact 1004
gateway/channel pair their rows stage. The three sheet legs read the X,
the bar track and the power button from the same parsed sheet (the live
scene stages the mode rects only), assert the one-pixel close boundary,
the drag's first/last page and the quit sheet with its transfer
caption. Missing `install-root` skips each leg cleanly (CI has no game
data). Guard names are in
`crates/recomp2jam/src/live_channel_input_legs.rs`.
