# Waiting

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| seat grid: 8 seats (production `WAITING_SEATS`, used by `waiting_seats()`) | `crates/o2jam-shell/src/screens/paint/waiting.rs` | `WAITING_SEATS` | `pinned` | shell constant |
| seat stride 0x2190 and per-seat ready byte at slot base +0x32 (`0x77eec2` = `0x77ee90 + 0x32`) | `file 0xb5560` → `FUN_004b5560` | loops 8 seats at stride `0x2190`, reads `(&DAT_0077eec2)[seat*0x2190]` | `pinned` | `ev_6fe8f4b1c5131cf580ce19801c7b0c21d3cdbe608cb883a59e0172fdab033683` |
| START condition: master only, all occupied peer seats ready; non-masters never start | `file 0xb237d`/`0xb5560` (cited in shell) | master flag, seat ready bytes | `ported` | shell `can_start_game` |

