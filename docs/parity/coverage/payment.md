# Payment

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves when its control code appears in a placement from the production stage call; otherwise it needs an OPEN row below with a reason and a next evidence step.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `DIALOG_CHARGECASH` | 3 | 2 | 1 |
| `STATE_PAYMENT` | 8 | 8 | 0 |
| `STATE_PAYMENT2` | 8 | 8 | 0 |

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_DIALOG_CHARGECASH` | `DIALOG_CHARGECASH` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |

First unresolved id per block with OPEN ids:
- `DIALOG_CHARGECASH`: `IDC_DIALOG_CHARGECASH` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
