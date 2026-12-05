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
`0x8C01A003..06` still have no tier-2/3 leg in this lane.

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
`FUN_0048a060` / `FUN_0048a620`, `ev_9c996398…`). A click guard on
those ids would be tautological: the guard would have to invent the
rect it then asserts. They stay `NONE · DEAD`. Next evidence step, if
someone wants them live: one stopped-state hit-test read of a row
code over the staged board, to test the contradiction kept in
`docs/parity/interaction-gap-inventory.md` § Conflicts kept open.

The other live-looking rows left `NONE` by this lane —
`0x8C01A003..06`, `0x8C02100C`, `0x8C200002`, `0x8C20001B` and
`0x8C201015` — are not claimed here. The X/`INFO_CLOSE` surface is
already guarded by `live_channel_dialog_row_x_and_scroll_clicks_answer_from_boot`
at its pinned native point, but its `0x8C200002` id has no separate
exe arm evidence in this batch; it stays `NONE` pending that read.

## Tier-3 guard mapping

All four legs boot through `connect::connect_and_login_with_transport`
(`main.rs::run_play` path), dismiss the splash, click the staged
emblem to enter Channel, and read each family button's centre from the
`Dialog_ChannelInfo.bnd` placement staged by live boot. They assert
the family, the exact host/port pair, the cleared row view, painted
pixels in the row band and the absence of a premature wire frame on
the boot socket. Missing `install-root` skips each leg cleanly (CI has
no game data). Guard names are in
`crates/recomp2jam/src/live_channel_input_legs.rs`.
