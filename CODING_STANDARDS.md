# Coding standards (reviewer-side; read during review, not implementation)

Judgement calls only — mechanical patterns belong in checks
(`scripts/gate-check.sh`, `scripts/close-spec.sh`, clippy `-D warnings`),
not here.

## Guard tiers are part of the name (#921)

The ladder in `docs/live-path-reachability.md` is also a naming
convention. A new player-visible guard's name or its `## Guards` close
entry declares its tier as `tier 0` through `tier 4`. Existing guards are
grandfathered; the tier is required for NEW/changed guards
(`scripts/check-guard-evidence.sh --close-gate <file> --diff <base>`) and
for every guard named in a close comment. `docs/interaction-census.md`
consumes these declarations; OPEN debt stays in its OPEN rows (#919/#920).

One real guard per tier, all present in `crates/`:

| Tier | Name | What it drives |
|---|---|---|
| 0 seam | `parse_claim_rows_reads_id_level_anchor_and_cells` (`crates/recomp2jam/src/ledger_check.rs`) | parser math; `ScreenGame` never enters |
| 1 window-input seam | `live_room_messenger_press_mounts_the_one_ok_liveness_sheet_from_boot` (`crates/recomp2jam/src/live_input_legs.rs`) | extracted arm helper with a pointer snapshot, not the real window |
| 2 scripted gateway | `shop_buy_round_trips_through_scripted_gateway` (`crates/recomp2jam/src/session.rs`) | `connect`/`session` round trip; no real server or archives |
| 3 live path | `live_boot_default_stages_shop_catalog` (`crates/recomp2jam/src/live_boot_gate.rs`); also `session_walk::drive_walk` and `live_input_legs` guards | headless boot or walk through `main.rs::run_play` / `session.rs` production paths |
| 4 timing or capture | `solo_gate_pacing_holds_through_the_wall_trace_windows` (`crates/recomp2jam/src/loading.rs`) | wall-clock pacing; a screenshot alone cannot prove the timing |

A Tier 0 guard proves logic, never reachability. A player-visible close
listing only Tier 0 guards fails
`scripts/check-guard-evidence.sh --close-gate <close-comment-file>`; so
does a `seam:` reason that conflicts with a live caller named in the
guard's source. See `docs/agents/triage-labels.md` rule 7.

## Player-visible guards must assert painted output over time

A guard for a paint-path behavior must include a rendered-output
assertion (frame buffer diff, pixel ink in the region) or an
audio-backend assertion (cue/sample index) — not only state/return-value
asserts. A staging `Some(...)`, a queued cue, or a dispatched action
proves the seam, not the screen. Where the live caller chain is the
whole behavior, name it (per `docs/live-path-reachability.md`); where a
visual or audio assertion is possible, require it. Retro #870: the
tutorial shipped "no notes, looping speech" behind twenty green
seam-level stories; the owner found it by playing.

Reviewers: reject a diff whose new behavior guard asserts only internal
state when a painted/audio assertion was expressible.

## Negative-assertion guards need an exe pin

A guard that asserts inert behavior ("lands nowhere", "leaves X open",
"nothing happens", "no send") is a review finding unless its comment carries
an exe evidence pin (REA evidence id, a 7.55 offset, or a doc citation) or an
explicit `next evidence step:` that names #916 and the story ticket.
`scripts/check-guard-evidence.sh` enforces this rule in the gate.

When a guard and the owner's playtest disagree, the guard is not evidence.
Reopen the story, pin the behavior against the exe per #916, then flip the
guard to the pinned behavior. A green guard that certifies the wrong
behavior is a regression, not proof.

Prior art: `shop_unwired_browse_chrome_lands_nowhere` (#178),
`myroom_my_bag_tab_press_leaves_the_gift_panel_open` (#180),
`item_shop_go_myroom_leaves_without_an_exit_send` (#178), and
`settled_solo_result_back_click_posts_4021_and_takes_the_4022_answer`
(#294).

## Reviewer judgement calls (#1162, #1164)

No check makes these calls; each names the question a reviewer asks.

- **Independent expected side** (#1162 finding 6, #1214): a guard's expected
  side comes from a literal cited to the pin or a test-local constant
  production never reads. Ask of every `assert_eq!` "if I edit the production
  constant, does this guard fail?"; when it still passes, the expected side is
  re-pinned to our own output, so reject the guard and ask for an expected
  side production cannot read. `scripts/check-tautological-asserts.sh` fails on
  an assertion whose two sides are the same token and prints the remaining
  constant-expected assertions as review candidates.
- **Claimed conflict** (#1162 finding 6): read Y at its cited line and confirm
  it makes the claim before reporting that X conflicts with Y. The #1000 note
  blamed a pin row that makes no order claim.
- **Conflicting owner statements** (#1164 finding 6): when a safe default
  changes no rule and claims nothing false, take that default and report it.
  Describe a guard with no production caller and a scripted peer in its close
  with both limits stated, and give it no tier it lacks.
- **Attack-script output** (#1164 finding 7): an attack script prints the
  paths it found outside the allowed root. A count of 1 reported the allowed
  root's own mtime.
- **Whole behaviour or the visible part** (#1184): ask whether the fix
  rebuilds the whole behaviour or only the part that showed. The RETRY fix
  refilled the life bar and left the points, combo and judged counts of the
  finished chart in place; its guard was red-proven and still too small.
  When a state carries siblings, the guard asserts the siblings too.
- **Same scenario** (#1186): a parity verdict needs both captures in the
  same state, badges included. A two-member studio frame against a solo
  rooftop frame yields a number and no verdict; the lane that refused that
  claim was right. Ask what differed before believing a delta.
- **One rule or a copy** (#1186): when a fix repeats a mechanism that
  already exists for a sibling — an offset, a cancellation, a window — ask
  whether it should become one shared rule. The JAM shell blitted
  off-screen because its anchor cancellation was the third copy of a
  subtraction and the copy was missed.
- **Player-facing close** (#1297, #1299): a green gate is not the
  verdict for a player-facing close. The reviewer re-verifies at least one
  rendered claim themselves — opens the diff image or re-runs the compare —
  before the close stands. Guard green only proves the guard ran.
