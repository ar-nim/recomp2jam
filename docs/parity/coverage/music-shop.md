# Music Shop

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| category tabs `0x1420100a..0e` (5) rebuild the goods list: state `+0x58` = tab index (clamped to 4), `+0x59` = submenu, `+0x5c` = genre filter; category table `DAT_00648530` has 6 words per tab | `file 0x98bc0` → `FUN_00498bc0` | `DAT_00648530`, state `+0x58/+0x59/+0x5c/+0x168/+0x144/+0x16c` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| shop rows: 5 per page (`MSHOP_SONG_ROWS`), 12 owned rows, 5 cart rows, 12 songs per pager page, 8 TOP100 header rects (`0x1A20007D..0x84`) | `docs/musicshop.md` + `FUN_00498bc0` | `MSHOP_*` constants | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves when its control code appears in a placement from the production stage call; otherwise it needs an OPEN row below with a reason and a next evidence step.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `STATE_MUSICSHOP` | 79 | 79 | 0 |
