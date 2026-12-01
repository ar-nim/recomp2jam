# Waiting

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| seat grid: 8 seats (production `WAITING_SEATS`, used by `waiting_seats()`) | `crates/o2jam-shell/src/screens/paint/waiting.rs` | `WAITING_SEATS` | `pinned` | shell constant |
| seat stride `0x2190`, self ready byte `0x0077cd32`, seat ready byte at slot base + `0x32` | not yet located in the exe | — | `found` | pending REA pass |
| START condition: master only, all occupied peer seats ready; non-masters never start | `file 0xb237d`/`0xb5560` (cited in shell) | master flag, seat ready bytes | `ported` | shell `can_start_game` |

