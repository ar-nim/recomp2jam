# Options

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| slider step: volume word steps by 4, clamped 0..255; first knob setter writes `GameBGVolume` and `BGVolume` together | `file 0x143bf0`-family → `0x43bf30`, `0x551710(..., 1)` | `GameBGVolume`/`BGVolume`/`NoteBGVolume`/`NoteKeyVolume` | `pinned` | `ev_d3068d91…` |
