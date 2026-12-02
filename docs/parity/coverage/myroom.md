# MyRoom

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| state entry: stages avatar at `0x15700012`; stages PC-room mark `0x1550006a` frame 1 only when pass word `DAT_00768b34` is exactly `1` or `0x800`; no else arm for any other word | `file 0xa3730` → `FUN_004a3730` | `DAT_00768b34`, control `0x1550006a`, `FUN_0048bcf0`, `FUN_0050dd90`, `FUN_0042f870` | `pinned` | `ev_ae3d439c2a756adaef6d8f428c9789a6c54ed292c898c625481855ef0602cc1c` |
| click dispatch has no case for `0x15500033` (Myroom_MybagSelect): the exe never stages the selection frame as a live control; its use as a selection stand-in is ours-by-design | `file 0xa3ee0` → `FUN_004a3ee0` | switch on `param_1`, cases listed; `0x15500033` absent | `pinned` | `ev_87fc0d4d6927aefa4047b8d9095f83d87dba573cdd365a7c9fc15291bf14f214` |
| slot model: `FUN_004a3730` (file `0xa3730`) zeroes 17 slots (`+0x5c`, 0x44 bytes) then copies 0x1d (29) entries from `DAT_0077ed40` (8-byte stride, item id at +0) into slot `record+0x18` when that byte is < 0x11; a later entry naming the same slot overwrites | `file 0xa3730` → `FUN_004a3730` | `DAT_0077ed40`, `FUN_0052dba0`, `in_ECX+0x5c` | `pinned` | `ev_06d28098bd8062c77c64144115e1ca5dbd266bfea19aa7f2c387956a2872a355` |
| bag-cell click (0x15600023..2c): `FUN_004a3ee0` computes global bag index `cell + page*10` into `DAT_0077ccc0`, then if the item is not already selected sends 5004 (`0x138c`) with slot = type 5→11, types 0x0f..0x12→0, else record byte +0x18 (only if < 17), and item_id = global bag index; special types 0x19/0x1a/0x1b open a confirm sheet | `file 0xa3ee0` → `FUN_004a3ee0` case `0x15600023..2c` | `FUN_004a4df0` case `0x138c`, `DAT_0077ccc0`, `FUN_0052dba0`, `FUN_00537b80` | `pinned` | `ev_06d28098bd8062c77c64144115e1ca5dbd266bfea19aa7f2c387956a2872a355` |
| bag pager: `+0x354` current page, `+0x358` page count; previous clamps at 0, next clamps at count-1 (no wrap at either end). gift pager: `+0xac` current, `+0xb0` count; previous wraps via modulo only when current != 0, next clamps at count-1 and only moves when the gift row count (DAT_0076fc8c..90) is non-zero | `file 0xa3ee0` → `FUN_004a3ee0` cases `0x1520002d/2e/48/49` | `in_ECX+0x354`, `in_ECX+0x358`, `in_ECX+0xac`, `in_ECX+0xb0`, `DAT_0076fc8c` | `pinned` | `ev_06d28098bd8062c77c64144115e1ca5dbd266bfea19aa7f2c387956a2872a355` |
| WEBAVATAR control `0x15200058` posts UI effect `(0xd, 0)` only on a match; misattributed to Result in earlier scratch notes | `file 0xa3eb0` → `FUN_004a3eb0` (contains `0x4A3ED4`) | control id `0x15200058`, effect id `0xd` | `pinned` | `ev_be18041d0e6fb6d801815332799aab974ff014e9939f85e8f68a9d0f99c473e3` |

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves when its control code appears in a placement from the production stage call; otherwise it needs an OPEN row below with a reason and a next evidence step.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `STATE_MYROOM` | 83 | 83 | 0 |
