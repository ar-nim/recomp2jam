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
| Team-rank pass: eight buckets at `+0x10d34 + team*0x20`, total = `+0x2158 + +0x2160`, rank = occupied count minus every other total not greater; solo writes rank to `+0x10d2c + member`, battle writes 1/2/0 | `file 0xc49a0` → `FUN_004c49a0`; row fill `file 0xc3120` → `FUN_004c3120` | record `+0x31` seat byte (zero skips), bucket arrays at `+0xc + index*4`, rank byte `+0x10d38`, total `+0x10d50`, member gate `+0x219c` | `pinned` | `ev_0acf6f9248b775af178d341caed16672a8488d97e6fda53929625b4dbe76536b`, `ev_50db704f71946264f2f81b402bbc9aa84203a3ed8aa33d4f7203cc29c9aa248e` |
| result row score cell: each admitted 4018 row prints record `+0x2160` plus the local long-note word `DAT_0077ee58` (self `+0x2158`), leaving reward `+0x2164` and speed `+0x2168` separate. Guard `result_score_cells_add_the_local_long_note_to_every_seat` | `file 0xc3b40` → `FUN_004c3b40`; write at VA `0x55fdba` → `FUN_0055fbe0` | record stride `0x2190`; score read at VA `0x4c3c97`; self row reader pointer `0x77cd00` | `pinned` | `ev_0e6b9fef80fe0b8dbbb19cb3a96353d4f7fd744efb4e15e61f4966b1d0a11c42`, `ev_bb3b552a181e1246422ca044d409ca0e28b8fca11440372c9fa51b3845bb7c92`, `docs/parity/playing-battle-result-statics.md` |
| battle verdict source: solo frame for <2 players, else local member byte `+0x21d2` selects frames 1/2/3; the writer of that byte is unresolved and the Rust verdict source stays a documented contradiction. Next step: paired #378 Result frames plus a stopped-state read at Result | `file 0xc3120` → `FUN_004c3120` | member stride `0x2190`; local id `0x77cd04`; only four `+0x21d2` references, all reads in the verdict arm | `found` | `ev_0e6b9fef80fe0b8dbbb19cb3a96353d4f7fd744efb4e15e61f4966b1d0a11c42`, `ev_b3425b56cd4d18cd73fe44e5fe704f9575478128e88b3249412859ffe6d335a0`, `docs/parity/playing-battle-result-statics.md` |
| state container self `0x17000000` (`IDC_STATE_RESULT`): block-self row, zero low word, so the rect getter stores the all-zero rect and never hit-tests it. Guard `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` | `file 0x548640` → `FUN_00548640` | `(code & 0xfff) - 1` as unsigned; rect count at bind `+0x10`; rect stride `0x10` | `pinned` | `ev_a06221c3a7c4a669cde688aa36ea69c42d0d55914fc6ccc813fe8ab9a3c0a04d`, `docs/parity/pool-singles-statics.md` |

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves only when its control code appears in a staged placement with `rect.w > 0 && rect.h > 0`; otherwise it needs an OPEN row below with a reason and a next evidence step. Generated by `scripts/gen-paint-census-open.py`; do not edit the tables by hand.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `STATE_RESULT` | 5 | 5 | 0 |
