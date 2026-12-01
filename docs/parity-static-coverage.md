# Static coverage ledger

Every state's player-visible behaviour, and how far each function is from a
ported, pinned implementation. Method: `docs/parity-method.md`.

Status ladder per function:

| status | meaning |
|---|---|
| `found` | located in the exe (VA or file offset known), nothing written yet |
| `specced` | described in our words with offsets, strides, constants and an evidence id |
| `ported` | encoded in Rust, constants named |
| `pinned` | unit test reads the PRODUCTION item and fails if it drifts (`mutation run, not reasoned`) |

A constant no code consumes is documentation, not parity: it may be recorded here, but it cannot lift a row to `pinned` on its own.

Coverage is the count of `pinned` rows over the total rows a state needs.
Frames and rig runs are a regression net and never raise a row's status.

## Playing

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| note scan: arm a note when its time has come, mark it, emit rating event code 1 with tier `0x10`, stamp lane bookkeeping | `file 0x1760dc` → `FUN_00575fa0` | note count `+0x82c`; lane record `+0x480 + lane*8` (time `+8`, flags `+0xe`); lane block `+0x42c + lane*0xc`; sink `+0xa14`; written stamps `+0x864`, `+0x988`, `+0x9a4`, `+0x9c0`, `+0x9dc`, `+0x9f8`; play time `+0x824` | `pinned` | `ev_2eeb8afc47b8cd4d8a05e02a2252d37542ec8d90e6053220b71f4c8b08d149da`, `ev_45b72a30ab70cca7134b241fac19be222556ba44437d3229d23e0030a6f13e29` |
| judge: window edges and tier fan-out (pinned to production by `windows_judge_verified_7_55_tiers`) | `file 0x1766c4`/`0x176c24`/`0x176e4a` → `FUN_00576540` | diff ms <7→`0x10`, <0x13(19)→`0x20`, <0x1a(26)→`0x40`, else `0x80`; paired-tail kill `0x180`; miss emits code 9 | `pinned` | `ev_45b72a30ab70cca7134b241fac19be222556ba44437d3229d23e0030a6f13e29` |
| miss path: life and score | same site (`FUN_00576540`) | Miss −10 score floored at 0; per-difficulty life delta (Easy −50, Normal −40, Hard −30); combo reset | `pinned` | `ev_45b72a30ab70cca7134b241fac19be222556ba44437d3229d23e0030a6f13e29` |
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
