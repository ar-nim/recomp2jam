# Judgement input path audit (#1320 item 2)

Audit of the strike → judgement chain in `crates/o2jam-shell/src/playing.rs`
(`LivePlay::strike_lane` / `release_lane` / `advance_to`) and
`crates/o2jam-game` (`TimingWindows`, `Score`) against the 7.55 exe statics.
Binary: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(fresh `binary_overview` `ev_2ae4aeeeaf75e475707feba85f65a05ff25d847632e0b2bc8a16df5f59958bfa`),
Ghidra 12.2 / REA 6.10.1. File offsets are VA − `0x400000`. Behavior is
described in prose; no disassembly or decompiled text is reproduced.

Fresh reads this lane:

| Function | VA | Evidence |
|---|---|---|
| mode-0 judge `FUN_00576540` | `0x576540` | `ev_9d2a86414d8c44eac0a4447128225a0d0a0bd53d81fab4a4627e0b2961fde11b` |
| window compare (key-up chain) | `0x576646` | `ev_8cacce34232ccf12da2f16bffea7fe3a1e25a46edb3085b8051af1bb0822d98a` |
| tail cursor read | `0x5765e4` | `ev_7c73360fc576b113019f295e5e50a995e5ad0c8d61b385569e40942ad4c6128a` |
| expiry scan `FUN_005772f0` | `0x5772f0` | `ev_27bf6378b3ec771f201f0d348785255503fceb2af60b2fe731b93d298467ced0`; grace add `ev_7f8d7ddeb81de783f5541977274d2dbcdab8630fd45cb131c82b17c94563bcfe` (`0x5773bf`) |
| dispatcher sink `FUN_0056e170` | `0x56e170` | `ev_8d12957b4dd9dbfc885335a496c71f49cff9f2b2b60bb6ee0a23cab5330b6b6f` |
| scorer `FUN_00570510` | `0x570510` | `ev_683e20901dfffe0b9e8ecfd49679b25a29d84e913c22f5cbf50c240215c29d2c` |
| tick `FUN_00575d70` + wrappers | `0x575d70` | `ev_9e77bebf579b3750f689c3d40e179c64539edf9d71c287297a63341736b87bb9`; `0x575c20` `ev_ed8b7623b67143c0449f8132ed225cdb21f5a48bb682e3cf0b9a57573cd994c6`; `0x575c70` `ev_6cecff15b4fd1e0a550bee2d528195f6f60fa73c169b5ef872e550923a6113f5` |
| pass scan `FUN_00577920` | `0x577920` | `ev_9bb159687b170b59d910b5e300267add827fbdb3abd636e3e6a360c2a2226155` |
| song-end scan `FUN_00577630` | `0x577630` | `ev_b5f7b4a5ec17b1b0d79338e82452bb1e418c95cb4f38614f9e4496b9cc0dd4b7` |

## Verdict table

| Item | Exe rule (own words) | Our code before | Verdict |
|---|---|---|---|
| (a) window edges | Both judge chains (`FUN_00576540` key-up files `0x176646`–`0x17667a`, key-down `0x176b7f`–`0x176ba7`) tier the unsigned absolute offset with immediates 6/18/25, inclusive (branch when diff exceeds 7/19/26). No speed/BPM term enters the diff: song ms comes from the `FUN_0057a240` conversion and the record time word at `+8`. Key-up tiers ≥26 as Miss `0x80`; key-down tiers ≥26 as 0 (no rating). | `TimingWindows::default {6,18,25}`, inclusive `<=`. | **PARITY** |
| (b) empty press | No candidate, or candidate outside the Bad bound: the judge emits rating event 9 with tier 0 (four branches in `FUN_00576540`); dispatcher case 9 only stages the note-click effect/sample (`FUN_005703f0`). No judged word, score, life, combo, or jam write. | `strike_lane` flashes the lane, sounds the nearest unjudged sample, rates nothing. | **PARITY** on tallies; **OPEN** on the exact sample when the lane holds no unjudged record (payload comes from the walk's current node; next step: stopped-state read of `+0x480`/`+0x484` and the event-9 payload on an empty press — same OPEN as `docs/parity/playing-input-statics-dossier.md` §1). |
| (c) key-up, nothing armed | The key-up branch reads only `+0x864[lane]` (file `0x1765e4`). If the cursor is null, or its record's judged flags are already set, it does nothing: no rating, no sound, no walk — and the cursor clear (`0x176709`) sits inside the rated path only, so a stale cursor is retained. | Returned `None` with no rating (parity on reachable paths), but one release rated **every** armed tail in the lane through a per-note loop, where the exe cursor is one record per lane set by the latest Cool/Good head arm (file `0x176e60`). | **NON-PARITY (degenerate) → PORTED**: per-lane single cursor, latest arm wins, stale cursor retained. Unreachable through the live key path (the press-edge detector forces a release between same-lane presses); guarded at the API seam. |
| (d) score-before-feed | Scorer `FUN_00570510` per tier: count adder, life adder (delta fields `+0xe88`/`+0xe8c`/`+0xe90`/`+0xe94`), score adder reading the current jam word `+0x396e` (`200+10X` / `100+5X` / `+4` / `−10` floored), jam feed (`+2`/`+1`), then the strict-greater grant check against the `+0xb66` threshold table. The granting note scores at the old level. | `Score::apply` / `apply_rated_inner`: life, `add_tier_points` (pre-feed level), `jam.note`, grant inside `jam.note`; the pill branch also scores before `note_pill_saved`. | **PARITY** |
| (e) pass Miss timing | Expiry scan `FUN_005772f0`: per record, while `now > record_time + 0x19` (strict; grace add file `0x1773bf`) and the record is unjudged, OR `0x80` into its judged word and emit rating event 1; a bit-25 head additionally marks its paired bit-24 tail `0x180` and emits event 1 for it (files `0x17740f`–`0x1774e2`). The pass scan (`FUN_00577920`) and song-end scan (`FUN_00577630`) emit visual/end events only — no judgement. Landed cursor traces (`docs/gameplay.md` hold machine item 5) hold the scan unreachable on shipped cursors; that reachability question stays **OPEN** (next step: writer sweep for `+0x480`/`+0x484` beyond chart-load init and the scan's own save-back). | `advance_to` rated Miss when `at_ms + bad < now_ms` — the scan's rule and edge — for heads/taps, marked tails of missed heads judged **without** rating them, and never expired held tails. | **PARITY** on timing/rule; the tail-kill rating half is item (f). Reachability OPEN as above; no behaviour change beyond (f). |
| (f) combo break per tier | Two separate counters. Plain combo `+0x396a`: the scorer `FUN_00570510` bumps it on Cool/Good tiers 4/3 (including the pill-saved Bad tier-4 Cool path) and resets it on Bad tier 2 / Miss tier 1. Long-note counter `+0x3972`: the combo helper `FUN_00541620` adds `+1` to `+0x3972` and `+10` to `+0x3978` (ev_3dfd06babaf30f74fcd7af1221d2a74c02219ef4a6baebfa00cc12c37f933992); the judge hold-head Cool/Good arm posts it at VA `0x576d86` (ev_2fff63da2c800ed83181064147ce5ba9aaf28567d05e6b6718dbbef3711c3eca), and the sink Cool/Good tail arms post it too. Dispatcher `FUN_0056e170` case `0xe` zeroes ONLY `+0x3972` for tiers `0x40`/`0x80` (ev_14ac3e61185fab21bd045d66dac4d7af0e3680d18c03e811311083b74c94f084); it never touches plain combo `+0x396a`. The `0x180` tail-kill arm calls the scorer with tier 1 (Miss): counts, life, score, jam and the plain-combo reset all rate. | Heads/taps matched after the fix below. Earlier gaps: (1) the `0x180` kill was a silent mark on both the Bad-head and missed-head paths; (2) a pill-saved Bad froze instead of taking the scorer tier-4 Cool branch (Cool count + plain-combo `+1`); (3) tails used a combo-silent scorer variant and missed the Cool/Good helper `+10`/`+1`; (4) code `0xe` was treated as a plain-combo reset. | **NON-PARITY → PORTED** (below). |

## Ports (this lane)

All in `crates/o2jam-shell/src/playing.rs`, routing tails/kills through the
same settled arms the landed `o2jam-game::RatingSink` model encodes
(tail-kill test `tail_kill_scores_miss_without_relay_sound_or_jam`):

1. **Tail-kill rating** — `rate_tail_kill()` rates Miss through
   `apply_rated` (counts/life/score/jam, no streak note). Called after a
   Bad hold-head strike and after a missed-hold-head pass Miss in
   `advance_to`, in head-then-tail order.
2. **Bad hold-head bookkeeping** — after the head rating, the paired
   tail-kill `0x180` scorer Miss runs and resets the plain combo `+0x396a`.
   Code `0xe` touches only the long-note counter `+0x3972`, so no plain
   combo zero is issued for it; a pill-saved Bad head keeps its tier-4
   Cool count/combo until the tail-kill Miss resets the plain combo.
3. **Tail routing** — `rate_tail()`: `apply_rated` (the scorer's normal
   tier counts, life, score, jam and plain-combo bump/reset), then the
   helper equivalent on Cool/Good (`bonus.hold_tick()` = the `+10`
   `+0x3978` tick; the helper's `+1` `+0x3972` long-note counter is the
   separate counter). Streak/word/jam-flash arms shared via
   `finish_rating`. The judge hold-head Cool/Good arm also posts the
   helper tick at `0x576d86`.
4. **Single tail cursor** — `tail_cursor[lane]` armed latest-wins on
   Cool/Good hold heads, consumed one-shot on release, retained when
   stale; overwritten/cleared-by-remap tails are finish-gate orphans
   (`tail_orphaned`, no rating).

Guards (deterministic LivePlay strikes at exact ms, mutation-proof on
counts/points/life/combo/bonus):

- `bad_hold_head_rates_the_tail_kill_miss_through_the_scorer`
- `pill_saved_bad_hold_head_still_breaks_combo_and_kills_tail`
- `cool_tail_feeds_the_combo_helper_tick`
- `bad_tail_with_pill_spends_the_pill_and_scores_cool_path` (renamed from `..._but_breaks_combo`; fresh scorer read: tier 4 bumps Cool count and plain combo, 0xe resets only `+0x3972`)
- `release_without_armed_cursor_rates_nothing`
- `newest_same_lane_arm_overwrites_the_tail_cursor`
- `strike_tiers_at_the_exe_window_edges` (±6/±7/±18/±19/±25 strikes; pass
  edge at `at+25` no-Miss vs `at+26` Miss)

Updated pins: `bad_head_strike_kills_the_paired_tail`,
`hold_missing_head_kills_the_tail`, `hold_bonus_needs_an_armed_hold`,
`playing_tick_miss_fires_before_hold_bonus_at_edge` now expect the
tail-kill Miss count.

## Observations (no port)

- Tick order: the exe tick runs judge-then-expiry (`FUN_00575c20`:
  `FUN_00576540` then `FUN_005772f0`); ours runs `advance_to` (pass-miss)
  before the strike inside `strike_lane`/`release_lane`. Tallies net the
  same; the empty-press sample after a same-tick pass-miss can differ
  (exe sounds the just-missed candidate via event 9; ours sounds the next
  nearest unjudged). Left as-is: per-frame `advance_to` on the paint path
  makes the window unreachable in live play.
- The judge's Cool/Good hold-head arm calls the combo helper at strike
  time (`0x576d86`, ev_2fff63da... and ev_11194058...): one `+10` tick on
  `+0x3978` and `+1` on the long-note counter `+0x3972` (receiver is the
  score sub-object `game+0x1820`). `LivePlay::strike_record` now fires
  that tick; the plain combo still comes from the scorer tier-4/3 arm.
- Mode byte `6` pill exemption (dispatcher Bad arm neither spends nor
  scores when set) remains unmodeled, as before — landed TODO, not this
  lane.

## Checks

- `cargo test -p o2jam-shell --lib`: 2170 passed.
- `cargo test -p recomp2jam --bin recomp2jam live_`: 399 passed
  (install-root absent in this worktree — all 4 data slots claimed — so
  archive-gated legs skip cleanly; shots compare not run).
- `cargo fmt -p o2jam-shell -- --check`: clean.
