# Waiting second-wave guards — speed and first skill ring

Pool: interaction pool #916, non-DEAD Waiting NONE rows. This lane flips
four ids: `0x16200064`/`0x16200065` (speed arrows) and
`0x16200050`/`0x16200051` (first skill ring). The seat-zero whisper,
chat scroll and map-arrow rows from the earlier lane are untouched.

Version pin: `OTwo.exe`, 5,029,888 bytes, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4d2e9dd1def72c823b`.
Static reads: `docs/parity/waiting-interaction-statics.md`, batches
`ev_737b6e4c2d6067d1abe4ae15e2d3347d618c87b04460e314ffd8ad498bce2f48`
and
`ev_28ffe9c826537bd74ee0f71323ee210cc92bb526e7356e3912d33cb371cd353e`.

## Guards

| guard | ids | live chain |
|---|---|---|
| `tier3_live_waiting_speed_left_mirrors_and_repaints_the_lower_step_from_boot` | `0x16200064` | `main.rs::run_play` -> `connect::connect_and_login_with_transport` -> `boot_live_leg_with_prestaged_art` -> `dismiss_splash` -> `enter_room_by_clicks` -> `join_waiting_by_click` -> `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` -> `ScreenGame::step_waiting_speed` -> `paint_waiting_speed_art` |
| `tier3_live_waiting_speed_right_stays_at_the_eleven_ceiling_from_boot` | `0x16200065` | same chain, two staged RIGHT presses |
| `tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot` | `0x16200050`/`0x16200051` | `main.rs::run_play` -> `connect::connect_and_login_with_transport` -> `boot_live_leg_with_prestaged_art` -> `dismiss_splash` -> `enter_room_by_clicks` -> `join_waiting_by_click` -> `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` -> `ScreenGame::skill_step_at` -> `WaitingSkillSlots::cycle` -> `paint_waiting_skills` |

Every leg clicks an absolute centre read from the installed Waiting
`.bnd` placements and compares pixels from the session's own paint
call. The skill leg stages three owned item ids explicitly: the
server fill of that vector is OPEN (`docs/caption-sources.md`), so no
packet is invented. No leg emitted a SKIP line; the interface archive
was present for every green and red run.

## Red proof (commands run, assertion lines as printed)

Each command ran from the lane worktree. `scripts/mutate.sh` required
exactly one `--from` occurrence, verified that the mutant compiled,
then restored the file, touched it and rebuilt. Every exit was 101
with `MUTATION RED`, and each failure contains an assertion line — no
`error[` compile failure was counted as red.

| guard | mutation command | failing assertion |
|---|---|---|
| speed LEFT | `scripts/mutate.sh --file crates/o2jam-shell/src/screens/game/mod.rs --from 'Some(-1)' --to 'Some(1)' --test live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_speed_left_mirrors_and_repaints_the_lower_step_from_boot` | `assertion \`left == right\` failed: LEFT from the wired speed 1 steps the mirror down to 0` / `left: 2` / `right: 0` |
| speed RIGHT | `scripts/mutate.sh --file crates/o2jam-shell/src/screens/game/mod.rs --from '} else if staged_rect_hit(placements, "IDC_BUTTON_SWAIT_SPEED_RIGHT", x, y) {\\n            Some(1)' --to '} else if staged_rect_hit(placements, "IDC_BUTTON_SWAIT_SPEED_RIGHT", x, y) {\\n            Some(-1)' --test live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_speed_right_stays_at_the_eleven_ceiling_from_boot` | `assertion \`left == right\` failed: RIGHT from the wired speed 10 reaches the XR ceiling` / `left: 9` / `right: 11` |
| first skill ring | `scripts/mutate.sh --file crates/o2jam-shell/src/screens/game/mod.rs --from '("IDC_BUTTON_SWAIT_1SKILLLEFT", 0, WaitingSkillStep::Previous)' --to '("IDC_BUTTON_SWAIT_1SKILLLEFT", 0, WaitingSkillStep::Next)' --test live_waiting_input_legs::live_waiting_input_tests::tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot` | `assertion \`left == right\` failed: LEFT from the first item wraps to the last owned item` / `left: Some(222)` / `right: Some(333)` |

After each mutation: `RESTORE: git checkout -- ...`,
`REBUILD` and `TREE CLEAN: git status --porcelain is empty`.
