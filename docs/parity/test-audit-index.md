# Test-suite exe-parity audit — master index

Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first) and
`docs/live-path-reachability.md`. Every assigned test was re-derived from
fresh REA reads; existing docs and evidence comments were not used as the
oracle. Exe statics win over capture-pinned values; each slice went
through an independent DeepSeek QA pass that re-read the exe and could block.

Verdicts (same vocabulary in every ledger):

- `CONFIRMED` — the assertions encode the exe static rule, constants,
  order, conditions or edge behavior.
- `WRONG TEST` / `FIXED TEST` — the test contradicted the exe; rewritten to
  the exe rule and kept red-capable.
- `WRONG CODE` / `FIXED CODE` — production diverged from the exe; fixed at
  root cause and pinned by the test.
- `OPEN DEVIATION` — not statically traceable (capture-pinned, ADR-approved
  deviation, strict-parser/tool seam, or unimplemented). The comment above
  `#[test]` names the next evidence step and claims no parity.
- `NOT COMPILED` — rows for dead uncompiled copies (deleted after audit).

## Ledgers

| ledger | slice | confirmed | test fixes | code fixes | open |
|---|---|---:|---:|---:|---:|
| `playing-test-audit-live-1.md` | `playing.rs` live_play 1–79 | 48 | 6 | 8 | 17 |
| `playing-test-audit-live-2.md` | `playing.rs` live_play 80–157 | 49 | 0 | 6 | 23 |
| `playing-test-audit-highway.md` | highway, pinned image state, avatar scene | 38 | 0 | 17 | 4 |
| `playing-test-audit-game.md` | `o2jam-game` simulation | 137 | 4 | 35 | 6 |
| `playing-test-audit-screen.md` | screens `mod.rs` + `paint.rs` Playing | 48 | 1 | 6 | 24 |
| `playing-test-audit-legs.md` | `recomp2jam` live Playing legs | 66 | 4 | 1 | 13 |
| `playing-test-audit-art.md` | art, chrome, controls, clock, flow | 30 | 0 | 6 | 11 |
| `audit-waiting-shell.md` | Waiting + music-select shell | 165 | 4 | 9 | 52 |
| `audit-waiting-extra.md` | remaining Waiting paint/side/lobby tests | 91 | 0 | 8 | 58 |
| `audit-options-shell.md` | Options | 71 | 6 | 8 | 0 |
| `audit-room-shell.md` | Room + create-room (#1331) | 89 | 5 | 2 | 47 |
| `audit-result.md` | Result state | 67 | 1 | 19 | 32 |
| `audit-planet-channel-loading.md` | Planet, Channel, Loading | 243 | 0 | 10 | 91 |
| `audit-side-shop.md` | Shop, MusicShop, payment | 293 | 0 | 32 | 65 |
| `audit-side-social.md` | MyRoom, Lanking, Messenger | 178 | 12 | 19 | 63 |
| `audit-render-audio.md` | `o2jam-render` + `o2jam-audio` | 128 | 2 | 7 | 25 |
| `audit-file-input.md` | `o2jam-file` + `input-drive` | 90 | 5 | 34 | 119 |
| `audit-net-core.md` | `o2jam-net` protocol core | 316 | 1 | 15 | 58 |
| `audit-net-services.md` | `o2jam-net` services (+65 dead-copy rows) | 265 | 5 | 18 | 8 |
| `audit-residual-shell-a.md` | residual shell screens/paint | 126 | 1 | 24 | 45 |
| `audit-residual-shell-b.md` | residual shell core/game/avatar/staging/window | 341 | 4 | 2 | 30 |
| `audit-residual-recomp-a.md` | residual `session.rs`/connect/loading/main | 297 | 3 | 9 | 33 |
| `audit-residual-recomp-b.md` | residual shots, live legs, harness | 150 | 8 | 27 | 181 |
| `audit-residual-other.md` | residual di-interposer, o2jam-text, dump, harness | 18 | 2 | 1 | 57 |
| **total (24 slices)** | | **3,344** | **74** | **323** | **1,062** |

Playing OPEN burndown: `docs/parity/playing-open-burndown.md` settled 18
further Playing rows from fresh statics (JAM fill width, ring mapping).

## Notable exe-static corrections landed

- **Scoring/judgement**: pill-saved Bad runs the Cool scorer arm; max combo
  stores `combo - 1`; dead bar still moves combo; full scorer on tails;
  long-note helper +10/+1 (`+0x2152`/`+0x2158`); grade reference wraps
  32-bit below 26; Result scores wrap 32-bit; team ranks compare unsigned.
- **Tempo**: kind-0 tick length `ceil/floor` rules in double, single payload
  float, f32 tick accumulation with floor, BPM-change delta base, double
  tick-step computation, kind-1 slot walk.
- **Highway**: 480-row canvas bands with item-effect gate; ReverseDark mode 4
  passes; hold width floors; Random ring shuffles once, Panic per measure;
  Note_Click burst only on hold heads (bit 25) with 30 ms frames; judgement
  word armed for every tier with zero-colorkey alias.
- **Chrome**: per-seat `Map_Avatar` origins for level/nickname/rank/chat
  bubbles/animations; LifeGauge record 4 frame 1; peer gauges; XR per-lane
  rates; volume `/2.55` `%d％`; count grid table; TimeBar percent scale.
- **Screens**: splash three strict phases (4500 ms nominal); tutorial page
  hold `> 1000 ms`; MUSELECT `0x7ef` latch gate; CHECKALL dialog latch;
  Result speed labels with exe space; solo Result local speed; option tab
  cue 2 vs channel join cue 9; room OM icon catalog-miss frame 1; room
  lamps; quit caption and FREE (`튜토리얼`) labels; window close posts
  `(2, 0xffe)` and never exits directly on non-7/10 scenes.
- **Options**: sound knob 255/204 divisors with 51 floor and master word;
  per-section ini save; raw DIK lane map; Game-only runtime triplet copy;
  F8 cursor polarity; LongnoteMode load rewrite split from song setup.
- **Wire/codecs**: 4029 40-byte member record; 4015 selector routing with
  member `< 8` guard and last-write-wins duplicates; 4011 8-byte success;
  4018 variable rows/raw verdict; 5011 wire order; 5012 `0x8000` and send
  gate; 2012 NUL terminator; 2018 refusal/cyan delivery; 2023 member word;
  3001 room-info word; 3007 leave caption; 3009 raw kick line; 3010 `+0x8c`
  cause; room title `0x80` slot; equipment index table.
- **Formats**: OJM magic and 20-byte OMC header; OJN count-prefixed tables
  and patch tables 8/9; select header ceil/refusal polarity; extract name;
  installed-music range; BND trailing bytes.
- **Harness/rig**: `wine-scene.py` Playing classifier thresholds;
  `wine-room-host.py` `--arena/--difficulty/--speed`; rendered Playing
  reference frame restored (`docs/parity/rendered-oracle-status.md`).

## Residual and blocked

- 1,062 OPEN rows across the ledgers, each with a next evidence step
  (capture pixels, stopped-state watchpoints, owned-sink runs, or ADR
  rulings). Regenerated buckets in `docs/parity/open-deviation-split.md`:
  163 product gaps/stand-ins, 387 presentation/capture, 372 static proof,
  97 harness/self-tooling, 43 platform/ADR/policy.
- Recorded production follow-ups: `parse_omc` 20-byte header/count bound;
  gate-clear `Note_<tier>.ojs` judgement-word branch; relay/Room-entry
  trigger after channel login; `SyncMusicDownload` codec mask.
- Rendered oracle: Playing capture is kept outside the gate path pending a
  state-matched capture and owner-approved re-baseline; `paired-shots-v3` and
  the other `references-o2jam` scenes still need re-capture or owner-approved
  re-baseline (`docs/parity/rendered-oracle-status.md`).
