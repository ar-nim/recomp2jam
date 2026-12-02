# Result

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Enter: build panels, BGM `0x13`, team ranks, grade plate frame 0, then verdict fill `FUN_004c3120`; outside battle fires event-ticket web call | `file 0xc1b90` → `FUN_004c1b90` | builder `FUN_004c2390`, `0x17100001`/`0x17200005`/`0x17202006`, `FUN_004c49a0`, `FUN_004c3120` | `specced` | `ev_67bb05a7cdb2dad14b04d8046fc38bb9ca25c2b1731d8bee0e7b55c554985833` |
| Update count-up into `+0x4349` (+10/tick); past 100 enables back/retry via `FUN_004c47a0`; back sends `0xfb5`, retry sends `0xfaa` and is blocked with the waiting-user message (`0x64a3a0`) while siblings ready | `file 0xc28e0` → `FUN_004c28e0`; button dispatch `file 0xc2cf0` → `FUN_004c2cf0` | `in_ECX[0x434a]`, `DAT_0077cd30`, seat ready bytes `0x778a16`, `0x77cd04` | `pinned` | `ev_67bb05a7cdb2dad14b04d8046fc38bb9ca25c2b1731d8bee0e7b55c554985833` |
| BACK button (`0x17200005`): sends net event `0xfb5` (`ExitPlaying`), queues the exit and waits for the answer (`0x1bbd`) | `file 0xc2cf0` → `FUN_004c2cf0`; `file 0xc36e0` → `FUN_004c36e0` | `0xfb5`, `0x1bbd`, `DAT_007798b8` | `pinned` | `ev_67bb05a7cdb2dad14b04d8046fc38bb9ca25c2b1731d8bee0e7b55c554985833` |
| RETRY button (`0x17202006`): sends net event `0xfaa` (`StartGame`) and resets play state; blocked with the waiting-user popup while a sibling is ready | `file 0xc2cf0` → `FUN_004c2cf0` | `0xfaa`, `DAT_0077cd30`, `0x778a16`, `0x64a3a0` | `pinned` | `ev_67bb05a7cdb2dad14b04d8046fc38bb9ca25c2b1731d8bee0e7b55c554985833` |
| Verdict draw: solo frame 4; battle win-flag byte `+0x21d2` → frames 1/2/3; role 3 frame 0 | `file 0xc3120` → `FUN_004c3120` | `0x778a50`, `0x7789e6`, `0x77ee86`, member `+0x21d2` | `specced` | `ev_38f32576…` |
| Grade chooser: score vs `this+0x10d14` × 0.30/0.50/0.70/0.80/0.90/0.95; max-combo == note-count−1 promotes 6→7; equal-to-max gives 8 | `file 0xc4dd0` → `FUN_004c4dd0` | `0x77ee60`, `0x77ee5c`, `0x778a00`, `0x10d14` | `pinned` | `ev_615e034c…` |
| Grade max reference (all-Cool jam-climb over `note_count − 26`, 25-note groups) | `file 0xc22c0` → `FUN_004c22c0` | `0x778a00`, `0x1a`, `0x19`, `0xc8` | `pinned` | `ev_615e034c…` |
| Grade numerator (per-judgement score: Cool `200+10X`, Good `100+5X`, Bad +4, Miss −10 floored) | `file 0x170510` → `FUN_00570510` | game `+0x3980`, sub `+0x2160` | `pinned` | `ev_615e034c…` |
| Button rects and codes (BACK/RETRY) | `crates/o2jam-shell/src/screens/paint/result.rs` | `RESULT_BACK_RECT`, `RESULT_RETRY_RECT`, `RESULT_BACK_CODE`, `RESULT_RETRY_CODE` | `pinned` | shell constant |
| per-member result tallies: two counters per difficulty slot, stride `0x20`, keyed by the seat's difficulty byte | `file 0xc49a0` → `FUN_004c49a0` | writes `+0x10d3c + (byte@+0x9d + seat*0x2190 - 1)*0x20` and `+0x10d50 + …`; per-seat blocks stride `0x2190` | `found` | `ev_f60dd09f3655ee25580443664fb3ad8dec9f99a005a965f7a4f256ffe6bea540` |

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves when its control code appears in a placement from the production stage call; otherwise it needs an OPEN row below with a reason and a next evidence step.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `STATE_RESULT` | 5 | 5 | 0 |
