# Item Shop

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| row paint: eight ITEMNAME/ITEMWON/ITEMGEM cells per page from the staged goods vector at `FUN_0049ee90` (file `0x9ee90`), stride 8 (`local_24*8`), cell ids `0x1440002c+row`, `0x14600035+row`, page size 8 (`local_20 < page+8` and `local_24 < 8`) | `file 0x9ee90` → `FUN_0049ee90` | goods vector `+0x68/+0x6c`, page word `+0x78`, goods count `+0x16c` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| featured-card captions ADD to the rows at `FUN_0049e8d0` (file `0x9e8d0`): four `0x1401d088..8b` parents, `local_18` starts at goods count `+0x16c` and runs 4 iterations (`0xcc..+4`) | `file 0x9e8d0` → `FUN_0049e8d0` | featured goods count `+0x16c`, base index `+0xcc`, featured base `0x1401d088` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| tab/page input rebuilds the goods vector from the category byte via `FUN_0049ead0` (file `0x9ead0`); tab press resets the submenu word to zero and selects the first column of `DAT_00648530` | `file 0x98bc0` → `FUN_00498bc0` | `DAT_00648530` (6 categories × 5 tabs), state `+0x58/+0x59/+0x5c/+0x168/+0x144` | `specced` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves when its control code appears in a placement from the production stage call; otherwise it needs an OPEN row below with a reason and a next evidence step.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `DIALOG_SHOPPINGBAG_ADD` | 5 | 4 | 1 |
| `STATE_SHOP` | 106 | 106 | 0 |

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_DIALOG_SHOPPINGBAG_ADD` | `DIALOG_SHOPPINGBAG_ADD` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |

First unresolved id per block with OPEN ids:
- `DIALOG_SHOPPINGBAG_ADD`: `IDC_DIALOG_SHOPPINGBAG_ADD` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
