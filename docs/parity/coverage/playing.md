# Playing

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| note scan: arm a note when its time has come, mark it, emit rating event code 1 with tier `0x10`, stamp lane bookkeeping | `file 0x1760dc` → `FUN_00575fa0` | note count `+0x82c`; lane record `+0x480 + lane*8` (time `+8`, flags `+0xe`); lane block `+0x42c + lane*0xc`; sink `+0xa14`; written stamps `+0x864`, `+0x988`, `+0x9a4`, `+0x9c0`, `+0x9dc`, `+0x9f8`; play time `+0x824` | `pinned` | `ev_2eeb8afc47b8cd4d8a05e02a2252d37542ec8d90e6053220b71f4c8b08d149da`, `ev_45b72a30ab70cca7134b241fac19be222556ba44437d3229d23e0030a6f13e29` |
| judge: window edges and tier fan-out (pinned to production by `windows_judge_verified_7_55_tiers`) | `file 0x1766c4`/`0x176c24`/`0x176e4a` → `FUN_00576540` | diff ms <7→`0x10`, <0x13(19)→`0x20`, <0x1a(26)→`0x40`, else `0x80`; paired-tail kill `0x180`; miss emits code 9 | `pinned` | `ev_45b72a30ab70cca7134b241fac19be222556ba44437d3229d23e0030a6f13e29` |
| miss path: life and score | same site (`FUN_00576540`) | Miss −10 score floored at 0; per-difficulty life delta (Easy −50, Normal −40, Hard −30); combo reset | `pinned` | `ev_45b72a30ab70cca7134b241fac19be222556ba44437d3229d23e0030a6f13e29` |
| song clock: song time from `timeGetTime` rebased on song start, gated on play state | `+0x834`, `0x575d7c`, call VA `0x575d98`, tick→ms `0x57a240` | — | `ported` (`ADR-0011`) | B38, `docs/claims.md` |
| note record layout and lane stride | as above | 8-byte lane stride, flags at `+0xe` | `ported` | same |


<!-- speed test scratch line -->

<!-- second timing pass -->
