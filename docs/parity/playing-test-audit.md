# Playing-state test audit — master index

Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first) and
`docs/live-path-reachability.md`. Every assigned test was re-derived from
fresh REA reads; existing docs and evidence comments were not used as the
oracle.

Verdicts used by every slice ledger:

- `CONFIRMED` — assertions encode the exe static rule, constants, order,
  conditions, or edge behavior.
- `FIXED CODE` — production diverged from the exe; fixed at root cause and
  pinned by the test.
- `FIXED TEST` — the test contradicted the exe; rewritten to the exe rule and
  kept red-capable.
- `OPEN DEVIATION` — the asserted behaviour is not statically traceable
  (capture-pinned, ADR-approved deviation, unimplemented) and the test or
  comment says so with the next evidence step. No OPEN row claims exe parity.

Exe statics win over capture-pinned shell values. Each slice went through an
independent DeepSeek QA pass that re-read the exe with REA and could block.

## Slices

| slice | ledger | assigned | rows | CONFIRMED | FIXED TEST | FIXED CODE | OPEN |
|---|---|---:|---:|---:|---:|---:|---:|
| `playing.rs` `live_play_tests` 1–79 | `docs/parity/playing-test-audit-live-1.md` | 79 | 79 | 48 | 6 | 6 | 19 |
| `playing.rs` `live_play_tests` 80–157 | `docs/parity/playing-test-audit-live-2.md` | 78 | 78 | 49 | 0 | 6 | 23 |
| `playing.rs` highway, pinned image state, avatar scene | `docs/parity/playing-test-audit-highway.md` | 59 | 59 | 38 | 0 | 17 | 4 |
| `o2jam-game` simulation | `docs/parity/playing-test-audit-game.md` | 175 | 182 | 137 | 4 | 35 | 6 |
| screens `mod.rs` + `paint.rs` Playing tests | `docs/parity/playing-test-audit-screen.md` | 79 | 79 | 48 | 1 | 6 | 24 |
| `recomp2jam` live Playing legs | `docs/parity/playing-test-audit-legs.md` | 84 | 84 | 67 | 4 | 1 | 12 |
| art, chrome, controls, clock, flow | `docs/parity/playing-test-audit-art.md` | 47 | 47 | 30 | 0 | 5 | 12 |
| **total** | | **601** | **608** | **417** | **15** | **76** | **100** |

The `o2jam-game` ledger has 7 added regression tests beyond the 175 assigned.

## Main exe-static corrections landed by the audit

- Judgement word arms for every rating tier (1–4), not only Cool/Good; mode-4
  word lifetime loop is `max(1, frames-1)` ticks.
- Hold-art width floors (no rounding); hold-run flagged measure extends by one
  measure before regrouping; Random ring rebuilds each plain measure;
  narrow shuffle divides by width with no zero guard; per-lane setup map.
- Scorer: pill-saved Bad runs the Cool tier (Cool count, Cool life delta,
  points, jam feed, +1 plain combo); max combo word stores `combo - 1`; dead
  bar still moves combo while counts, life, score, jam and max combo freeze;
  jam max level snapshots only on Bad/Miss reset; full scorer runs on tails;
  `FUN_00541620` helper +10/+1 moves the long-note combo/bonus (`+0x2152`/
  `+0x2158`, not plain combo); code 14 clears `+0x3972`; tail-kill resets the
  streak when the bar is alive; grade reference subtracts 26 and wraps
  32-bit below 26.
- Tempo: kind-0 tick length computed in double (`value * 192 + 0.5`) and
  floored, with low-16 store, exact-bits zero rule, single payload float;
  kind-1 slot walk; f32 tick accumulation and floor; measure base after BPM
  change uses the accumulated f32 tick-time delta; tick step computed in
  double from f32 BPM with one f32 store.
- Curtain: Hidden/Sudden/Dark use the 480-row canvas bands from
  `FUN_0056eca0` with the item-effect gate and `FUN_0056f900` mode mapping;
  lane-column clipping is a shell deviation (no exe clip found).
- Playing chrome: per-seat painters offset `Avatar_Info.bnd` templates by the
  packed `Map_Avatar.bnd` seat origin; LifeGauge record 4 frame 1 geometry
  `(392,216,46,8)` and colour `0x7ec2`; per-seat peer gauges; XR per-lane
  rates `{2,3,4,5,6}` arm; volume raw `/2.55` truncated as `%d％`; count grid
  from table `0x67e120`; TimeBar scale by `percent/100` with FISTP truncation;
  escaping seat origin for captions; mode-2 switch stores 2 with no face arm;
  manual frame step wraps unsigned; rest frame sentinel is 32-bit `-1`.
- Input/results: Result speed labels carry the exe space (`X 0.5` … `X R`);
  solo Result prints the local staged speed; tutorial selects the next page
  only after `> 1000 ms` past the deadline; Note_Click burst is gated to
  Cool/Good hold heads (payload bit 25 set, bit 24 clear) with a 30 ms frame
  step; long-note count paints `word - 1`; 5011 rebuild drops orphaned ids.
- Recorded shell deviations/OPEN: capture-pinned HUD offsets and fallback
  ink, ADR-0011 sample-clock audio probes, peer gauge green bar stand-in,
  lane-column clip, XR/ring data-side mapping, mode 4/6/5 effect sub-object,
  loading pacing, and other untraced arms — each slice ledger lists the next
  evidence step.

## OPEN burndown

See `docs/parity/playing-open-burndown.md` for the 2026-12-11 triage of
every OPEN row: 18 rows settled (15 reopened/settled as CONFIRMED, 2
production fixes, 1 test-order fix) and 104 rows kept OPEN with exact
next evidence steps. Production fixes: JAM gauge fill width/orientation
and its `% 50` exact-threshold wrap; ring catalog mapping (`Itemdata_Korea.dat`
row byte `+10`) and `SkillRing::all()` catalog order.

## Post-merge drift

After the slices merged, `docs/parity/playing-test-audit.md` was followed by a
cleanup commit that re-pinned stale expectations caused by the sequential
merges: tick-446 scroll tests moved to the exact 4645 ms boundary, one-Cool
max combo words updated to 0 and the observable state hash re-pinned to
`0x24CB_6692_C3F2_7118` (max-combo field only), and stale Result bonus/score/
speed text updated to the exe head+tail helper and spaced speed rules. The
live transformed-TimeBar leg now checks the bound rect verbatim and the model
shell inside it (the old +4 offset leaked staged sprite rows); its
sprite-transform pixels stay OPEN.
