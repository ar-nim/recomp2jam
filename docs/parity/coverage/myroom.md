# MyRoom

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| state entry: stages avatar at `0x15700012`; stages PC-room mark `0x1550006a` frame 1 only when pass word `DAT_00768b34` is exactly `1` or `0x800`; no else arm for any other word | `file 0xa3730` → `FUN_004a3730` | `DAT_00768b34`, control `0x1550006a`, `FUN_0048bcf0`, `FUN_0050dd90`, `FUN_0042f870` | `pinned` | `ev_ae3d439c2a756adaef6d8f428c9789a6c54ed292c898c625481855ef0602cc1c` |
| click dispatch has no case for `0x15500033` (Myroom_MybagSelect): the exe never stages the selection frame as a live control; its use as a selection stand-in is ours-by-design | `file 0xa3ee0` → `FUN_004a3ee0` | switch on `param_1`, cases listed; `0x15500033` absent | `pinned` | `ev_87fc0d4d6927aefa4047b8d9095f83d87dba573cdd365a7c9fc15291bf14f214` |
| WEBAVATAR control `0x15200058` posts UI effect `(0xd, 0)` only on a match; misattributed to Result in earlier scratch notes | `file 0xa3eb0` → `FUN_004a3eb0` (contains `0x4A3ED4`) | control id `0x15200058`, effect id `0xd` | `pinned` | `ev_be18041d0e6fb6d801815332799aab974ff014e9939f85e8f68a9d0f99c473e3` |

