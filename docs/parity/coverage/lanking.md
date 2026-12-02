# Lanking

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves when its control code appears in a placement from the production stage call; otherwise it needs an OPEN row below with a reason and a next evidence step.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `STATE_LANKING` | 37 | 37 | 0 |
