# Loading

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Enter: fonts Trebuchet MS 27×65 / Arial 7×14 / Gulimche 6×12 w400 at `+0x524/+0x528/+0x52c`; mounts `MusicLoading.ojs` only when the song row matches; copies the chart title (300-byte header, magic + id check) into `+0x101` | `file 0xe47a0` → `FUN_004e47a0` | `DAT_0077952c`, `DAT_007789d8`, `0x4dc390`, `0x4795a0`/`0x40d3d0`/`0x479750` | `pinned` | `ev_400c9e9585c5a92726a42d81fd2fc559533292c90a285c4398a43c03f88c5047` |
| Update tick: display-flag gate; mode 1 sends wire `0xFCC`, mode 2 runs preflight `0x4E57D0` then sends `0xFAC` (4012) on success, mode 4 sends `0xFD0`; mode 2 arms a 25 s timer (`FUN_00411ea0(state+0x14c, 25000, 1)`) that on expiry posts the loading-time-exceeded dialog and exit command `0x67` | `file 0xea8b0` → `FUN_004ea8b0`; `file 0xead50` → `FUN_004ead50` | `DAT_00768128+0x14/+0x1c`, `DAT_0077cd33`, `0x4e57d0`, `state+0x14c` | `pinned` | `ev_400c9e9585c5a92726a42d81fd2fc559533292c90a285c4398a43c03f88c5047` |
| Teardown releases Trebuchet at `+0x524` and Arial at `+0x528` twice (Gulimche at `+0x52c` is never released) | `file 0xe50b0` → `FUN_004e50b0` | `+0x524/+0x528/+0x52c`, `0x41cb20` | `pinned` | `ev_400c9e9585c5a92726a42d81fd2fc559533292c90a285c4398a43c03f88c5047` |
| Music/cue: no `0x551820`/`0x551870` call anywhere in the gate chain; silence stand-in is an exe-supported negative | `file 0xe47a0` → `FUN_004e47a0` + tick `0xea8b0` | whole `.text` scan | `pinned (negative)` | `ev_400c9e9585c5a92726a42d81fd2fc559533292c90a285c4398a43c03f88c5047` |
| AVI splash modal accept cue host: `FUN_004f5b30` (file `0xF5B30`) calls `0x551870(1,0)` then `0x478c90(100,0,0,0)` | `file 0xf5b30` → `FUN_004f5b30` | effect id 1, mode 0 | `pinned` | `ev_0fdcccc4ab291113ff06fecb968c6457a36ce08041247192f45962132c4a8998` |
| Gate predicate for handoff to Playing: no latched failure, phase walk complete, select validates, audio rig attached; 25 s timeout bounds the wait | `crates/o2jam-shell/src/screens/game/mod.rs` | `LOADING_GATE_PHASES`, `LOADING_GATE_TIMEOUT_MS`, `loading_gate_ready`, `loading_gate_timed_out`, `set_loading_gate_wall_elapsed`, `loading_gate_wall`, `validate_loading_select`, `audio` | `pinned` | shell constant + `loading_gate_ready`/`set_loading_gate_wall_elapsed`
<!-- landing script proof -->
