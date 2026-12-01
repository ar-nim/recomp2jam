# Static coverage ledger

Every state's player-visible behaviour, and how far each function is from a
ported, pinned implementation. Method: `docs/parity-method.md`.

Status ladder per function:

| status | meaning |
|---|---|
| `found` | located in the exe (VA or file offset known), nothing written yet |
| `specced` | described in our words with offsets, strides, constants and an evidence id |
| `ported` | encoded in Rust, constants named |
| `pinned` | unit test fails if a constant or branch drifts (`mutation run, not reasoned`) |

Coverage is the count of `pinned` rows over the total rows a state needs.
Frames and rig runs are a regression net and never raise a row's status.

## Playing

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| note scan: arm a note when its time has come, mark it, emit rating event code 1 with tier `0x10`, stamp lane bookkeeping | `file 0x1760dc` → `FUN_00575fa0` | note count `+0x82c`; lane record `+0x480 + lane*8` (time `+8`, flags `+0xe`); lane block `+0x42c + lane*0xc`; sink `+0xa14`; written stamps `+0x864`, `+0x988`, `+0x9a4`, `+0x9c0`, `+0x9dc`, `+0x9f8`; play time `+0x824` | `specced` | `ev_2eeb8afc47b8cd4d8a05e02a2252d37542ec8d90e6053220b71f4c8b08d149da` |
| song clock: song time from `timeGetTime` rebased on song start, gated on play state | `+0x834`, `0x575d7c`, call VA `0x575d98`, tick→ms `0x57a240` | — | `ported` (`ADR-0011`) | B38, `docs/claims.md` |
| note record layout and lane stride | as above | 8-byte lane stride, flags at `+0xe` | `ported` | same |

## Planet, Channel, Room, Waiting, Loading, Result, MyRoom, Item Shop, Music Shop, Options, Tutorial

Rows to fill. For each: the paint function, the update/input function, the
one-shot cues, and the state transitions — each with file offset, the fields it
reads, and an evidence id.

## How to add a row

1. Pull the function with the REA MCP (`batch_decompile`), never the CLI.
2. Write the behaviour in your own words; no pasted pseudocode.
3. Fill `exe site`, `reads`, `evidence`.
4. Port it and pin the constants, then change the status. The status only moves
   when the work it names is done.

## Room

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Room control dispatch: row panels `0x1301201b`..`0x13012020` (6 rows) enter Waiting on a single press when no modal is active, the room list is non-empty, the row gate returns >=0, and join mode is idle (`in_ECX[0x1d]==0`); posts opcode `0xbba` | `file 0x8fd20` → `FUN_0048fd20` | row id range, `in_ECX[0x1d]`, `DAT_0077cd05` strlen, `FUN_00493a50` | `pinned` | `ev_fc7dd4fc3ac17e12299fa43eb2d28e933ac98856ee57f7a13f2caf9d51e083e1` |
| row-press gate: refuses join for unregistered song, 7Key level-4 gate, full room, loading game-info, PT shortfall, level window, passworded room; started-room popup absent in this function | `file 0x93a50` → `FUN_00493a50` | row record + player record, `0x778950`, level bytes, `0x77cd20`, `0x77ee28`, `0x768b34` | `specced` | `ev_92af29edd8615724d9797629142e7e4d7219fdf74459ae3b7cd4b52c6c3bf924` |

## Waiting

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| seat grid: 8 seats, stride `0x2190` bytes per slot; self ready byte at `0x0077cd32`; seat ready byte at slot base `0x77ee90` + `0x32` | `file 0xb5e80` → `FUN_004b5e80`; `all_peers_ready` at `0xb5560` | `0x77cd00`/`0x77cd32`, `0x77ee90`+`0x32`, `0x778a16` | `pinned` | `ev_5cbb35bf2bc58e28648ca4b5a78863ab0a99d8b212e51141d35a56f80a268e2e` |
| START condition: master only, all occupied peer seats ready; non-masters never start | `file 0xb237d`/`0xb5560` (cited in shell) | master flag, seat ready bytes | `ported` | shell `can_start_game` |
