# Waiting

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| seat grid: 8 seats (production `WAITING_SEATS`, used by `waiting_seats()`) | `crates/o2jam-shell/src/screens/paint/waiting.rs` | `WAITING_SEATS` | `pinned` | shell constant |
| seat stride 0x2190 and per-seat ready byte at slot base +0x32 (`0x77eec2` = `0x77ee90 + 0x32`) | `file 0xb5560` → `FUN_004b5560` | loops 8 seats at stride `0x2190`, reads `(&DAT_0077eec2)[seat*0x2190]` | `pinned` | `ev_6fe8f4b1c5131cf580ce19801c7b0c21d3cdbe608cb883a59e0172fdab033683` |
| START condition: master only, all occupied peer seats ready; non-masters never start | `file 0xb237d`/`0xb5560` (cited in shell) | master flag, seat ready bytes | `ported` | shell `can_start_game` |

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves when its control code appears in a placement from the production stage call; otherwise it needs an OPEN row below with a reason and a next evidence step.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `DAILOG_SELECTMUSIC` | 31 | 30 | 1 |
| `STATE_WAITING` | 68 | 68 | 0 |

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_DIALOG_SELECTMUSIC` | `DAILOG_SELECTMUSIC` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |

First unresolved id per block with OPEN ids:
- `DAILOG_SELECTMUSIC`: `IDC_DIALOG_SELECTMUSIC` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
