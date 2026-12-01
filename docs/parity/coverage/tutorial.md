# Tutorial

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| page count 13 (page 0 entry + 12 deadlines) from setup loop `local_130 < 0xd` and update guard `0xc < page` | `file 0xf0d30` → `FUN_004f0d30`; `file 0xf19e0` → update | `TUTORIAL_PAGE_BEATS` (13 entries), `tutorial_page_deadline_ms` | `pinned` | `ev_02cea64f323acacf4a02be56ee7cf9bfbc85df3dac2fc926994c1632287ddd7d` |
| page deadlines: `192/(bpm*48/60)` scale + 1.4 s, BPM 100 from `Tutorial.ojn` header +16 | `file 0xf0d30` | `TUTORIAL_PAGE_BEATS`, `TUTORIAL_PAGE_LEAD_S`, `TUTORIAL_CHART_BPM` | `pinned` | `ev_02cea64f323acacf4a02be56ee7cf9bfbc85df3dac2fc926994c1632287ddd7d` |
| page advance: time-only, chart ms from `FUN_005711e0`; crosses deadline then cues mode-3 record N | `file 0xf19e0` → update, `FUN_0042f870` | `tutorial_page`, `tutorial_chart_ms` | `pinned` | `ev_7113d1205a2663448589386c137972a4a314f3c4dfe87e5f0bc3b58b581ebdc5`, `ev_5ce481b19cedfc77173eb562628599d0cb09e3dffe86654b272a3059f60e50d7` |
| entry cues `Tutorial.ojm` mode-3 record 1; page N cues mode-3 record N (OPEN-3 settled) | `file 0xf0950` → `FUN_004f0950` (bank load 0xf0a50, playback 0xf0ab0 region) | `TUTORIAL_OJM_BGM_RECORD` | `pinned` | `ev_02cea64f323acacf4a02be56ee7cf9bfbc85df3dac2fc926994c1632287ddd7d` |
| UI-effect cue set: no `0x551870` call in tick `FUN_004f19e0` (file `0xF19E0`) or its callees; tutorial has no one-shot UI cue | `file 0xf19e0` → `FUN_004f19e0` | whole callee set | `pinned (negative)` | `ev_5470ee667be2e9d124f509e5315805edd2bae2a1cc9facfca9a6b4ffb26a2657` |

