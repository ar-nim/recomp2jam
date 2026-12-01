# Room

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Room control dispatch: row panels `0x1301201b`..`0x13012020` (6 rows) enter Waiting on a single press when no modal is active, the room list is non-empty, the row gate returns >=0, and join mode is idle (`in_ECX[0x1d]==0`); posts opcode `0xbba` | `file 0x8fd20` → `FUN_0048fd20` | row id range, `in_ECX[0x1d]`, `DAT_0077cd05` strlen, `FUN_00493a50` | `pinned` | `ev_fc7dd4fc3ac17e12299fa43eb2d28e933ac98856ee57f7a13f2caf9d51e083e1` |
| row-press gate: refuses join for unregistered song, 7Key level-4 gate, full room, loading game-info, PT shortfall, level window, passworded room; started-room popup absent in this function | `file 0x93a50` → `FUN_00493a50` | row record + player record, `0x778950`, level bytes, `0x77cd20`, `0x77ee28`, `0x768b34` | `specced` | `ev_92af29edd8615724d9797629142e7e4d7219fdf74459ae3b7cd4b52c6c3bf924` |

