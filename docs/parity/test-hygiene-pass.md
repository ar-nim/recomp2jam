# Test-hygiene pass — tautology candidates and stale comments

Oracle: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first) and
`docs/parity/playing-test-audit.md` verdict conventions. The local
`Interface1.opi` archive digest was re-checked as
`d66541198965d622ff0177b306d916885ae4d64ae07b2c2264fcbdd850d50584`.

## Candidate count

- Before: **17** review candidates, **0** self-comparing guards
  (`scripts/check-tautological-asserts.sh`).
- After: **17** review candidates, **0** self-comparing guards.
- No assertion in the 17 compared a production constant to itself or to a
  test-local closure/model. The scanner's `.isupper()` heuristic also
  matches string literals, Hangul text, literal arrays, and test-local
  constants, so the list is a permanent review queue for those forms. The
  real local self-check found beside the result candidates was removed
  (see "Additional fix").
- No production behaviour was weakened; the only production edit is an
  explanatory comment on the existing `debug_assert_eq!` shape invariant.

## The 17 review candidates

Line numbers are the lines at the start of this pass. Verdicts:
`legitimate` = independent literal/evidence pin, red-capable;
`seam` = expected side is an independent literal and the test's coverage
reason is a documented seam (no live host/caller); `fixed` = assertion
rewritten (none of the 17 needed this).

| # | site (start line) | assertion | verdict | rationale / change |
|---:|---|---|---|---|
| 1 | `crates/o2jam-net/src/relay/commands.rs:3059` | `assert_eq!(MEMBER_OFF_MATCH_INDEX, MEMBER_OFF_MUSIC_STATE + 1)` | legitimate | Both absolute offsets are pinned beside it (`0x217d` and `0x217c`); editing either constant fails the test. Fresh REA `FUN_0053fad0` confirms the ctor defaults `+0x217c = 0` at file `0x13fcc1` and `+0x217d = 0xFF` at file `0x13fccb` (`ev_bf5c29da312cd52e9f1bcbaa7f4187e7038264b710d67c055c379458908af315`, `ev_39b881817f2af656d04d5712442f5c549c80aac9edbaef678fd0eba158e27159`, `ev_97fc73d9342f4993768743ab60192253bf88cc31a727a68304e0b7d08108fb0a`). Added the evidence doc comment above `#[test]`. |
| 2 | `crates/o2jam-net/src/shop.rs:1187` | `debug_assert_eq!(LIVE_REPLY_FIXED_LEN, SYNC_ITEM_PURCHASE_LIVE_REPLY_LEN)` | legitimate | Production invariant: the composed field widths equal the captured 152-byte live 5001 body (`docs/shop-buy.md`), whose literal length is independent of the sums. Not a test guard; comment added at the assert. |
| 3 | `crates/o2jam-shell/src/playing.rs:13230` | `assert_eq!(lines, ["COOL 1", "BAD 3", "GOOD 2", "MISS 4"])` | legitimate | Expected side is a literal array, not a production constant (scanner false positive). Seam comment with evidence IDs and fallback reason already sits above `#[test]`. |
| 4 | `crates/o2jam-shell/src/screens/messenger.rs:1971` | `assert_eq!(codes, ["KHCJR", "TRGDB", "TRKWJ", "TRIYG", "VILIV"])` | seam | Literal array pinned to the archived coupon contract (`docs/pins/payment.md`); no live host. Moved the seam comment from inside the test body to above `#[test]`. |
| 5 | `crates/o2jam-shell/src/screens/paint.rs:7856` | `assert_eq!(SHOP_O2CASH_SHORTFALL_CP949, EXE_SHORTFALL_CAPTION_CP949)` | legitimate | `EXE_SHORTFALL_CAPTION_CP949` is a test-local copy of the exe literal, not production. Fresh 96-byte REA read at VA `0x648b38` (`ev_8a0fb169d3f9afc659537aea0b728fd0b4bcd89fad3e9fb447ec672e2e3dc140`) has its first 74 bytes matching every byte of the literal (a fresh 74-byte read is `ev_c01434be8d9a068b03e908a478096259f40a96f0c4eb26b8ff3f865139207acd`). Fresh evidence ID added to the comment above `#[test]`. |
| 6 | `crates/o2jam-shell/src/screens/paint.rs:10927` | `assert_eq!(RESULT_RETRY_ID, "IDC_BUTTON_SRESULT_RETRY")` | legitimate | Expected side is a string literal (scanner false positive). Moved the table citation above `#[test]` and cited `State_Result.bnd` via `Interface1.opi` sha256 + `docs/cresult-anchors.md:296`. |
| 7 | `crates/o2jam-shell/src/screens/paint.rs:10928` | `assert_eq!(RESULT_BACK_ID, "IDC_BUTTON_SRESULT_BACK")` | legitimate | Same test/table as #6; literal pin kept. |
| 8 | `crates/o2jam-shell/src/screens/paint.rs:18016` | `assert_eq!(WAITING_MAPNAME_ID, "IDC_TEXT_SWAIT_MAPNAME")` | legitimate | Expected side is a string literal. Seam comment with exe codes/evidence already sits above `#[test]`. |
| 9 | `crates/o2jam-shell/src/screens/paint.rs:18017` | `assert_eq!(WAITING_BPM_ID, "IDC_TEXT_SWAIT_BPM")` | legitimate | Same test as #8; literal pin kept. |
| 10 | `crates/o2jam-shell/src/screens/side.rs:9639` | `assert_eq!(PAYMENT2_BLOCK, "STATE_PAYMENT2")` | seam | Pure staging-table literal (`CDPayment`, `State_Payment2.bnd`; `docs/parity/payment.md`, `EV_PAY`). Added seam comment with evidence above `#[test]`. |
| 11 | `crates/o2jam-shell/src/screens/side.rs:11712` | `assert_eq!(SELECT_MUSIC_DIALOG_BLOCK, "DAILOG_SELECTMUSIC")` | seam | Pure `ControlList` parser literal (`docs/file-formats/opi.md`); seam comment already sits above `#[test]`. |
| 12 | `crates/o2jam-shell/src/screens/side.rs:12535` | `assert_eq!(PLANET_FREE_LABEL, "FREE")` | seam | Shell free-pick caption literal; the exe `STATE_PLANET` FREE text is `튜토리얼` (`docs/planet.md:153`), so this is a documented shell label. Added seam comment above `#[test]`. |
| 13 | `crates/recomp2jam/src/live_input_legs.rs:2517` | `assert_eq!(badge_rect, STATUS_BADGE_RECT, ...)` | legitimate | `STATUS_BADGE_RECT` is a test-local literal constant from `docs/myroom.md`; `badge_rect` is read from the live staged `.bnd` path, so the pin fails if either drifts. Live-chain/evidence comment already above `#[test]`. |
| 14 | `crates/recomp2jam/src/live_input_legs.rs:2522` | `assert_eq!(plate_rect, STATUS_PLATE_RECT, ...)` | legitimate | Same as #13 (`STATUS_PLATE_RECT` test-local literal). |
| 15 | `crates/recomp2jam/src/live_myroom_legs.rs:140` | `assert_eq!(badge, STATUS_BADGE_RECT, ...)` | legitimate | Test-local literal rect versus live staged `.bnd` read; live-chain comment already above `#[test]`. |
| 16 | `crates/recomp2jam/src/live_myroom_legs.rs:145` | `assert_eq!(plate, STATUS_PLATE_RECT, ...)` | legitimate | Same as #15 (`STATUS_PLATE_RECT` test-local literal). |
| 17 | `crates/recomp2jam/src/shots.rs:6561` | `assert_eq!(visible, "오투잼 PC방에서 접속하셨습니다. 오투")` | legitimate | Expected side is a Hangul string literal (scanner false positive: uncased characters make Python `isupper()` true). Fresh 72-byte REA read at VA `0x648490` (`ev_ce6c3dfb86bd897b1fa08fee058584363441dd552f9c2afd7750ade87f97177c`) matches `PAIRED_ROOM_NOTICE_CP949`; evidence ID added above `#[test]`. |

## Additional fix (not caught by the scanner)

`crates/o2jam-shell/src/screens/paint.rs` in
`result_fallback_rects_equal_the_state_result_bind_rects` built a local
`plate = Rect { x: 395, y: 531, w: 79, h: 41 }` and asserted
`(plate.x, plate.y) == (395, 531)`. That test-local self-check could not
fail and touched no production value. It was removed; the grade plate's
`(395,531)` anchor is already pixel-pinned by
`grade_plate_paints_the_selected_frame_at_its_pinned_anchor`.

## Stale-comment fixes (exe format `Lv:%2d %s`)

Fresh REA read of the literal at VA `0x64c764` (file `0x24c764`) returns
`Lv:%2d %s` (`ev_21d0c45520340d5dcf389ee92d1b4d25408fe796e3cfca1ab8bca8079a9c7201`).
The current-format text in these places was corrected:

- `crates/o2jam-shell/src/screens/paint.rs` (`waiting_cover_names_...`
  failure message): `Lv.<n>:<name>` → `Lv:%2d %s`.
- `crates/o2jam-shell/src/screens/paint.rs`
  (`waiting_scene_generation_pins_...` golden-test comment):
  `Lv.<n>:<name>` → `Lv:%2d %s`.
- `crates/o2jam-shell/src/screens/paint.rs` capture-bearing comment above
  `waiting_cover_names_...`: the old capture reading `Lv.1:t207probe` is
  now labelled as the old capture reading, and the static format `Lv:%2d %s`
  is cited with the fresh evidence ID.
- `docs/waiting-chrome.md:188`: the `Lv.<level>:<nickname>` sentence is now
  marked as a **superseded capture record for the text format**; the bullet
  records the current static `Lv:%2d %s` (`Lv: 1 t207probe`) and the fresh
  evidence ID, while keeping the geometry/bearing record.
- `crates/recomp2jam/src/shots.rs` (`PAIRED_WAITING_MASTER` doc comment):
  `Lv.1:t207probe` → `Lv: 1 t207probe` (exe `Lv:%2d %s`).

## Guard-evidence comment placement

- Added/moved evidence or seam doc comments **above** `#[test]` for:
  `match_index_follows_music_state_with_unset_sentinel`,
  `coupon_select_table_pins_the_five_archived_values`,
  `result_fallback_rects_equal_the_state_result_bind_rects`,
  `payment_covers_both_billing_views`,
  `planet_bands_cover_every_level_slot`.
- `scripts/check-guard-evidence.sh`: 351 inert guards scanned, 0 without
  evidence (exit 0).

## Checks run

- `cargo fmt --all -- --check` — pass.
- `scripts/check-tautological-asserts.sh` — exit 0; 17 review candidates
  before, 17 after; 0 self-comparing guards.
- `scripts/check-guard-evidence.sh` — exit 0; 351 inert guards scanned,
  0 without evidence.
- Focused tests:
  - `o2jam-net`: `member_slot_tests` (19 passed), `shop::tests` (93 passed).
  - `o2jam-shell --lib`: `coupon_select_table_pins_the_five_archived_values`,
    `payment_covers_both_billing_views`,
    `select_music_dialog_names_entries_in_block_order`,
    `planet_bands_cover_every_level_slot`,
    `shortfall_sheet_inks_the_pinned_exe_message_body_not_a_catalog_name`,
    `result_fallback_rects_equal_the_state_result_bind_rects`,
    `waiting_cover_names_ink_the_template_text_cell`,
    `waiting_seat_caption_prints_level_and_name_only`,
    `waiting_scene_generation_pins_captions_faces_and_painted_pixels`,
    `waiting_caption_ids_name_the_pinned_controls` — 1 passed each.
  - `recomp2jam --bin recomp2jam`: `room_notice_stages_the_exe_literal_head`
    — 1 passed.
- `cargo clippy --workspace --all-targets -- -D warnings` — pass.

## Not settled / not run

- The two live-leg files (`live_input_legs.rs`, `live_myroom_legs.rs`) were
  read only and not changed; their live-leg tests were not run (they also
  skip without `install-root` archives in this worktree).
- No candidate assertion was weakened or removed; all 17 remain legitimate
  literals/invariants or documented seams.
