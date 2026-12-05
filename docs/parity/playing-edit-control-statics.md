# Playing spec rows 57 and 70–79 — edit-control, room-caption and IME statics

Scope: the eleven unchecked rows of #293 named in the lane briefs (rows 57 and
70–79; row 79 is the second lane's addition). The oracle is
`OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2 through REA 6.10.1. File offset = VA − `0x400000`.

Fresh REA reads (all through the MCP, no CLI, one bound shared target):

| batch | functions read | evidence |
|---|---|---|
| A | `FUN_0042eba0`, `FUN_00495a80`, `FUN_00495c10` | `ev_aad4b0bf51e661d6e0ce5ed6bd08058f5ef88592af737c6b2067488d624e8765` |
| B | `FUN_00514990`, `FUN_00517dd0`, `FUN_00517f00` | `ev_5c7c478d337a11d16bac92cb43be227f52f04cffeca83e9644528cb95f07bf05` |
| C | `FUN_00518fa0`, `FUN_00519640`, `FUN_00519fe0`, `FUN_0051a080` | `ev_a5e497c780b5f8115e2e9872e6eb5285561aa4abce3603b322e5f120ff4bac1c` |
| D | `FUN_0051a470`, `FUN_0051b650`, `FUN_0042f4f0`, `FUN_0042f400`, `FUN_0042fc70`, `FUN_0042f870` | `ev_7ddaaa1d267ae4fe4222deeed7859eb057c19633d92781c8a9814c6c38b712f4` |
| E | `FUN_00415c80`, `FUN_00415ca0`, `FUN_00517d10`, `FUN_0051a4f0` | `ev_a60e6df91ab047a7b9673f3f41a262ffe5222a98c392b967e1640f997826cdbd` |
| F | `FUN_0051a4f0` (fresh read for row 79) | `ev_605880d533f9cb55c2312b522c86aac04844421fce9ff6e1b8c74193b46f24bf` |

Behaviour is described in our own words. No decompiled text or copyrighted
bytes are reproduced. Each row keeps its own verify clause: the Tier 0 guard
named by the row is delivered and mutation-proven; the Tier 3/4 capture stays
OPEN. **No box was ticked, closed, commented on, merged or pushed by this
lane.** The interaction inventory was read but not edited.

## Row 57 — image draw mode word selects the art branch

`FUN_0042eba0`, VA `0x42eba0` / file `0x2eba0`, analysis
`ev_ecd7.c85c.1d0e.7f0a.3c06.cae3.0d74.62f1.de57.a716.4a11.46e0.c914.
3f3d.92f1.6e77` (batch A). In our words: the function has one job — write the
supplied word into the control object at `+0x54`. It reads no sprite, rect or
flag other than that destination. The already-pinned consumers keep only a
4-mask of the word and branch on it; no other bit changes the choice.

**Port:** `control_image_draw_branch_from_mode_word` and
`ControlImageDrawBranch` in `crates/o2jam-render/src/lib.rs:1979-2023`
pre-date this lane; the fresh read confirms its mask and single write. No
new production code was needed.

**Guard (existing, re-proven):** `image_draw_mode_tests::
mode_word_four_mask_split_is_pinned_and_branch_names_are_assumed`. Tier 0
seam: the mask-to-branch word has no live caller in our client; the face names
are explicitly ASSUMED in that guard, and the mode-change capture is OPEN.

**Red proof:** `scripts/mutate.sh --file crates/o2jam-render/src/lib.rs
--from 'const IMAGE_MODE_FOUR_MASK: u32 = 0x0004;' --to 'const
IMAGE_MODE_FOUR_MASK: u32 = 0x0008;' --test
'image_draw_mode_tests::mode_word_four_mask_split_is_pinned_and_branch_names_are_assumed'`
— `assertion 'left == right' failed: wrong branch for mode word 0x0004`,
`left: 0`, `right: 4`; `GUARD FAILED AS INTENDED`, tree clean after restore.

## Row 70 — room row cell from the stored value

`FUN_00495a80`, VA `0x495a80` / file `0x95a80`, analysis
`ev_27d4.8d7c.cde0.1cc4.0304.15df.d4e6.4e62.bd13.241c.74eb.68c3.8572.
b8a2.4c78.b73a` (batch A). In our words: it resolves the supplied control id
through the shared lookup, then requires both that object and the session
helper to be present. On that path it reads the stored value twice, passes the
value and a second read's first word into the row text helper, and then moves
the shared cursor to one past the supplied row index. A missing object, a
missing session, or a missing value returns without touching the cursor.
Batch D confirms the cursor helper clamps `param_1 == -1` to its maximum and
uses `param_1 - 1` for the two staged calls; the row writer passes
`row_index + 1` and a zero second argument.

**Port:** `room_row_cell_text`, `ROOM_TITLE_CELL_CODE` in
`crates/o2jam-shell/src/screens/paint/room.rs`, called from
`paint_room_panel_rows` for the staged `ROOMNAME` cell. The title code
`0x13400021` comes from `docs/interaction-census.md` row 32.

**Guard:** `screens::paint::room::room_control_row_statics::
tier0_room_cell_stages_the_stored_value_and_advances_the_cursor`. Tier 0
seam: a pure stored-cell decision; the room board's live paint path calls the
same helper, but the guard pins the resolution/early-return words, not the
board walk. Tier 3 room-list capture remains OPEN.

**Red proof:** `scripts/mutate.sh --file
crates/o2jam-shell/src/screens/paint/room.rs --from '*cursor =
row_index.saturating_add(1);' --to '*cursor = row_index;' --test
'screens::paint::room::room_control_row_statics::tier0_room_cell_stages_the_stored_value_and_advances_the_cursor'`
— `assertion 'left == right' failed: the shared cursor moves one past the
row`, `left: 2`, `right: 3`.

## Row 71 — two room captions clear or take a default

`FUN_00495c10`, VA `0x495c10` / file `0x95c10`, analysis
`ev_7426.1dcb.6773.a582.f2e6.f776.fe4a.f4f7.bcb1.fa69.2089.1e72.88f3.
bba2.9306.325f` (batch A). In our words: it stores the mode word at `+0xb4`,
then visits exactly two controls with consecutive codes `0x13500049` and
`0x1350004a`. Each visit needs the session helper. With mode zero it clears
the control; otherwise it writes the default value only when a stored word on
the session object at `+0x15c` is still zero. Batch D shows the clear arm
resets the value word and may route the mode through the image-mode setter;
the default arm writes the supplied `(0, 800, 0, 0)` words, where the zero
fourth argument selects the increment/wrap path and `800` fills the otherwise
zero size word.

**Port:** `room_caption_for_mode`, `ROOM_CAPTION_CODES`,
`ROOM_CAPTION_DEFAULT_MODE` and
`paint_room_user_panel_with_rank_and_caption_mode` in
`crates/o2jam-shell/src/screens/paint/room.rs`. The existing wrapper keeps
mode 1, so the grade/band wells still ink the pinned placeholder.

**Guard:** `screens::paint::room::room_control_row_statics::
tier0_room_caption_modes_clear_or_default_two_controls`. Tier 0 seam: the
mode table is pure; the shell has no live room-dispatch mode source, so the
zero arm is only reachable at this seam. Tier 3 room-dispatch leg stays OPEN.

**Red proof:** `scripts/mutate.sh --file
crates/o2jam-shell/src/screens/paint/room.rs --from 'pub(crate) const
ROOM_CAPTION_CODES: [u32; 2] = [0x1350_0049, 0x1350_004a];' --to
'pub(crate) const ROOM_CAPTION_CODES: [u32; 2] = [0x1350_0049,
0x1350_004b];' --test
'screens::paint::room::room_control_row_statics::tier0_room_caption_modes_clear_or_default_two_controls'`
— `assertion 'left == right' failed`, `left: [324010057, 324010059]`,
`right: [324010057, 324010058]`.

## Row 72 — open the edit with font, bounds and caret

`FUN_00514990`, VA `0x514990` / file `0x114990`, analysis
`ev_32d2.cddf.6e07.196a.e546.8444.e48e.8420.1921.5b68.9361.5572.a163.
2fa1.1fee.0015` (batch B). In our words: it stores an identity word, asks the
IME setter for conversion on and sets the composition byte to zero, copies
three supplied bounds words plus a fixed all-ones word, and asks the font
helper for a font from three metrics. Zero return from that helper ends the
open. On success it clamps the text rectangle, sets lines with fallback zero,
primes the caret to `0x2a` when bit `0x100` of the bounds word is set, and
runs the final opener helper. Batch E shows the font helper keeps the average
character width and height from text metrics; the screen extent is read from
caller state, so no desktop size is invented.

**Port:** `open_edit_control`, `EditOpenState` in
`crates/o2jam-shell/src/screens/paint/chat.rs`, called by
`paint_room_chat_from_top_with_caret`. Modern font rasterization remains the
owner's presentation decision; only the control words are ported.

**Guard:** `screens::paint::chat::edit_open_statics::
tier0_edit_open_pins_bounds_metrics_and_caret_word`. Tier 0 seam: pure
word-and-bounds calculation; the shell opens the chat edit with fixed
one-cell metrics and no real font handle. Tier 3 typing capture OPEN.

**Red proof:** `scripts/mutate.sh --file
crates/o2jam-shell/src/screens/paint/chat.rs --from 'const
EDIT_CARET_INIT_WORD: usize = 0x2a;' --to 'const EDIT_CARET_INIT_WORD: usize
= 0x2b;' --test
'screens::paint::chat::edit_open_statics::tier0_edit_open_pins_bounds_metrics_and_caret_word'`
— `assertion 'left == right' failed`, `left: 43`, `right: 42`.

## Row 73 — clamp the edit rectangle

`FUN_00517dd0`, VA `0x517dd0` / file `0x117dd0`, analysis
`ev_7b11.9d44.8ec3.0328.67a3.7a31.2c55.a3cc.2dc9.9aee.ead1.cb62.ce7c.
c933.3ae4.40b8` (batch B). In our words: it copies four bounds, raises the
right edge to at least `left + 4 + average character width` and the bottom
edge to at least `top + 4 + character height`, then disables the box when
either origin is negative or either expanded edge passes the caller's screen
extent. Batch E shows those extents are two words read from the object.

**Port:** `clamp_edit_rect` and `EDIT_TEXT_PADDING` in
`crates/o2jam-shell/src/screens/paint/chat.rs`.

**Guard:** `screens::paint::chat::edit_open_statics::
tier0_edit_rect_expands_by_four_and_disables_offscreen`. Tier 0 seam: pure
rectangle arithmetic with caller-supplied screen size. Tier 3 typing capture
OPEN.

**Red proof:** `scripts/mutate.sh --file
crates/o2jam-shell/src/screens/paint/chat.rs --from 'const EDIT_TEXT_PADDING:
i32 = 4;' --to 'const EDIT_TEXT_PADDING: i32 = 3;' --test
'screens::paint::chat::edit_open_statics::tier0_edit_rect_expands_by_four_and_disables_offscreen'`
— `assertion 'left == right' failed`, `left: (10, 20, 9, 15)`,
`right: (10, 20, 10, 16)`.

## Row 74 — visible line count

`FUN_00517f00`, VA `0x517f00` / file `0x117f00`, analysis
`ev_2021.efc5.2874.a258.5664.30aa.6b7f.ffa9.d4c8.2788.16a6.3d94.44b4.
355b.9d00.90b6` (batch B). In our words: it derives a count from the clamped
width minus four divided by the average character width. A negative stored
count or a stored count above the derived one is replaced by the derived
count; otherwise the caller's fallback word wins. The opener passes fallback
zero, so a fresh control with a positive stored count keeps zero until a
caller supplies a larger cap.

**Port:** `edit_line_count` in `crates/o2jam-shell/src/screens/paint/chat.rs`.

**Guard:** `screens::paint::chat::edit_open_statics::
tier0_edit_line_count_uses_derived_or_fallback`. Tier 0 seam: pure integer
branch, no runtime caller beyond the opener. Tier 3 typing capture OPEN.

**Red proof:** `scripts/mutate.sh --file
crates/o2jam-shell/src/screens/paint/chat.rs --from 'let derived =
(i64::from(rect.w) - i64::from(EDIT_TEXT_PADDING)) / i64::from(char_width);'
--to 'let derived = (i64::from(rect.w) - i64::from(3)) /
i64::from(char_width);' --test
'screens::paint::chat::edit_open_statics::tier0_edit_line_count_uses_derived_or_fallback'`
— `assertion 'left == right' failed: (99-4)/8`, `left: 12`, `right: 11`.

## Row 75 — caret to end on activation

`FUN_00518fa0`, VA `0x518fa0` / file `0x118fa0`, analysis
`ev_626f.7bca.33bd.0548.20a8.1b26.f8f9.af7c.f1fa.d2aa.a2a5.dcfc.94b3.
6cab.0da3.8d87` (batch C). In our words: it compares the global active-control
slot to the edit object. On equality it calls the two-word clamp helper with
zero and the object's text-end word. Otherwise it writes zero to the
selection start and copies the text-start word into the selection end; no
clamp helper runs.

**Port:** `EditCursor::activate` in
`crates/o2jam-shell/src/screens/game/chat.rs`, called from
`LobbyChatPanel::type_char`. The shell's active-control global has no live
equivalent, so typing supplies the active arm.

**Guard:** `screens::game::chat::edit_cursor_statics::
tier0_edit_activation_moves_the_caret_to_the_end_only_when_active`. Tier 0
seam: pure selection arithmetic. A live chain does reach typing
(`main.rs::run_online` → `GameLoop::ingest_snapshot` → `ScreenGame::text_input`
→ `push_lobby_char` → `ChatState::type_lobby_char` →
`LobbyChatPanel::type_char`), but this guard does not drive boot; the row's
Tier 3 key leg stays OPEN.

**Red proof:** `scripts/mutate.sh --file
crates/o2jam-shell/src/screens/game/chat.rs --from 'let end = if active {
text_len } else { 0 };' --to 'let end = if !active { text_len } else { 0 };'
--test 'screens::game::chat::edit_cursor_statics::tier0_edit_activation_moves_the_caret_to_the_end_only_when_active'`
— `assertion 'left == right' failed`, `left: (0, 0)`, `right: (0, 5)`.

## Row 76 — clamp caret and selection

`FUN_00519640`, VA `0x519640` / file `0x119640`, analysis
`ev_237f.3704.0cca.1aa9.aeb6.810b.b0bb.8495.3aa0.c05b.1658.387f.7a80.
4303.4882.0e4c` (batch C). In our words: it stores two supplied words, then
clamps each independently: a negative value becomes zero, and a value above
the stored maximum becomes that maximum. It returns without reading any other
state.

**Port:** `EditCursor::set_range` in
`crates/o2jam-shell/src/screens/game/chat.rs`.

**Guard:** `screens::game::chat::edit_cursor_statics::
tier0_edit_caret_and_selection_clamp_at_zero_and_the_maximum`. Tier 0 seam:
pure word clamp; same honest live-chain caveat as row 75. Tier 3 typing
capture OPEN.

**Red proof:** `scripts/mutate.sh --file
crates/o2jam-shell/src/screens/game/chat.rs --from 'let start =
i32::try_from(start).unwrap_or(i32::MAX).min(maximum);' --to 'let start =
i32::try_from(start).unwrap_or(i32::MAX).min(maximum.saturating_add(1));'
--test 'screens::game::chat::edit_cursor_statics::tier0_edit_caret_and_selection_clamp_at_zero_and_the_maximum'`
— `assertion 'left == right' failed`, `left: (13, 0)`, `right: (12, 0)`.

## Row 77 — cancel an IME composition on reset

`FUN_00519fe0`, VA `0x519fe0` / file `0x119fe0`, analysis
`ev_7e1b.49cc.7448.7def.7e21.1af8.0b05.ba26.6e61.82c0.724e.57e5.bdbf.
e705.2034.713d` (batch C). In our words: it asks for the input-method context
of the stored window; a null context makes the whole function return. With a
context it posts one cancel-composition notification and then releases that
same context. It never edits the text buffer itself.

**Port:** `EditCursor::cancel_composition`, `ImeCancelOutcome` in
`crates/o2jam-shell/src/screens/game/chat.rs`, called from
`LobbyChatPanel::clear_draft`. The cross-platform shell holds no IMM context,
so the live reset takes the null arm; the notification arm is pinned as a
seam for an IME-backed host. Row 79 (conversion status) stayed outside this
lane; the follow-up lane ported it (section below).

**Guard:** `screens::game::chat::edit_cursor_statics::
tier0_ime_composition_cancel_needs_a_context`. Tier 0 seam: pure context
branch and flag; Tier 3 IME key leg OPEN.

**Red proof:** `scripts/mutate.sh --file
crates/o2jam-shell/src/screens/game/chat.rs --from 'if !has_context {' --to
'if has_context {' --test
'screens::game::chat::edit_cursor_statics::tier0_ime_composition_cancel_needs_a_context'`
— `assertion 'left == right' failed`, `left: Cancelled`, `right: NoContext`.

## Row 78 — append typed characters to the buffer

`FUN_0051a080`, VA `0x51a080` / file `0x11a080`, analysis
`ev_6770.c7c4.b5a1.78a4.7bf8.dade.aa0e.2123.77cd.8ca1.5397.4de8.d934.
3ed7.664a.fb88` (batch C). In our words: it clears the scratch buffer, reads
the stored text pointer, measures the supplied string, appends exactly that
many bytes, then writes the measured byte count plus the original pointer
into the end word and copies the end word into the pointer word. Batch D
confirms the scratch helper equalizes both words to their minimum before the
append and that the byte-copy helper inserts the supplied length; the byte
count is the append amount, not a character count.

**Port:** `EditCursor::append_typed` in
`crates/o2jam-shell/src/screens/game/chat.rs`, called from
`LobbyChatPanel::type_char`; erasing and staged drafts move the same end
word.

**Guard:** `screens::game::chat::edit_cursor_statics::
tier0_typed_bytes_extend_the_edit_end_pointer`. Tier 0 seam: pure byte count
and pointer advance; the Tier 1 key-to-draft leg stays OPEN even though a
live typing chain exists (see row 75).

**Red proof:** `scripts/mutate.sh --file
crates/o2jam-shell/src/screens/game/chat.rs --from 'self.selection_end =
self.selection_end.saturating_add(byte_count);' --to 'self.selection_end =
self.selection_end.saturating_add(1);' --test
'screens::game::chat::edit_cursor_statics::tier0_typed_bytes_extend_the_edit_end_pointer'`
— `assertion 'left == right' failed`, `left: (1, 1)`, `right: (3, 3)`.

## Row 79 — conversion status follows the mode flag

`FUN_0051a4f0`, VA `0x51a4f0` / file `0x11a4f0`, fresh read batch
`ev_605880d533f9cb55c2312b522c86aac04844421fce9ff6e1b8c74193b46f24bf`
(batch F; the row's own analysis id `6c74.627d…c03d` covers the same
function). In our words: it asks the stored window for its input-method
context, reads that context's conversion word and sentence word, replaces
the conversion word with the supplied flag normalized to `0` or `1`, hands
the sentence word back untouched, and releases the context. Two details
that a port must keep:

- the flag is a **flag, not a word**: any nonzero value becomes `1`, so a
  caller can never store a value the exe does not store;
- there is **no null-context return** here. A missing context makes the
  read fail, so no word changes, but the release call still runs. That is
  the opposite of the composition cancel (row 77), which returns before
  its release when the context is missing. The two functions sit one
  caller apart, so the difference is deliberate.

**Port:** `ImeConversionStatus::switched`, `ImeConversionSwitch` and
`EDIT_OPEN_CONVERSION_FLAG` in
`crates/o2jam-shell/src/screens/paint/chat.rs`, run by
`open_edit_control` (the exe's only caller is the same opener). The shell
holds no input-method context, so every live open
(`main.rs::run_play` -> `ScreenGame::paint` ->
`paint_room_chat_from_top_with_caret` -> `open_edit_control`) takes the
null-context arm and stores no conversion word — the same arm the
composition reset takes.

**Guard:** `screens::paint::chat::ime_conversion_statics::
tier0_ime_conversion_follows_the_mode_flag_and_releases_the_context`.
Tier 0 seam, as the row's own verify clause asks: the context arm is pure
word arithmetic and has no live caller in a host without an IMM context,
so the guard pins both arms and says why. Tier 3 IME key leg remains OPEN.

**Red proof (three mutants, each ran):**

- `--from 'let written = u8::from(flag_word != 0);' --to 'let written =
  u8::try_from(flag_word).unwrap_or(1);'` — `assertion 'left == right'
  failed: any nonzero flag asks for conversion on`, `left: Some(5)`,
  `right: Some(1)`.
- `--from '                status: self,' --to '                status:
  ImeConversionStatus::default(),'` — `assertion 'left == right' failed:
  no context leaves both words as they were read`, `left:
  ImeConversionStatus { conversion: 0, sentence: 0 }`, `right:
  ImeConversionStatus { conversion: 0, sentence: 9 }`.
- `--from '                sentence: self.sentence,' --to '
  sentence: 0,'` — `assertion 'left == right' failed: the sentence word
  goes back unchanged`, `left: 0`, `right: 9`.

All three exited 101 with an assertion failure, no `error[` line and no
`SKIP` line, then printed `RESTORE`/`TREE CLEAN`. Logs:
`~/scratch/playing-spec-4-mutations/row79-{flag,nocontext,sentence}.log`.

### Row-79 lane checks

- `cargo fmt --check`: exit 0; `cargo clippy --workspace --all-targets -- -D
  warnings`: exit 0 (the two pre-existing `wl-smoke-compositor` manifest
  warnings are not denied).
- `cargo test -p recomp2jam --bin recomp2jam` at `RUST_TEST_THREADS=8`: exit
  0, `949 passed; 0 failed; 12 ignored`, no SKIP line.
- `cargo test --workspace --lib --bins` at 16 and at 8 threads: every lib
  suite green (`o2jam-shell` 1992 passed, 2 ignored); the recomp2jam binary
  suite went red on one test twice, `channel_mode_press_dials_each_staged_endpoint_and_refetches_from_it`
  (`channel_redial_attempts` 2 against 1 at `session.rs:8509`), and passed
  both alone (`scripts/t.sh`) and as its own suite. The machine carried a
  load average of 19 from another lane's link steps during those runs, so
  this is the known load-sensitive socket redial, not a chat path.
- `python3 scripts/reachability-audit.py --baseline
  scripts/reachability-baseline.txt`: `NEW ORPHANS: 0`, `PASS`.
- `bash scripts/check-guard-evidence.sh`: 326 inert guards, 0 without
  evidence.
- `scripts/accept-lane.sh --base origin/main --mutation "<the row-79 flag
  mutant>"`: `ACCEPT: 0 failure(s) in 59 s`, 2063 `o2jam-shell` tests green,
  pin-audit clean, one new `#[test]` fn, mutation red.

## Ready to tick / blocked

All eleven rows have a fresh decompiled read, a port (row 57's earlier port
re-confirmed), a named Tier 0 guard, and an executed assertion-red mutation.
**Ready to tick on the brief's criterion: 57, 70, 71, 72, 73, 74, 75, 76, 77,
78, 79. Blocked: none.** Each tick must still say that its Tier 3 capture (and
for row 78 the Tier 1 key leg) remains OPEN by the row's own text; a static
pin does not close a player-visible leg.

## Checks run

- `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D
  warnings`: exit 0 on the rebased branch (two pre-existing manifest
  `unused dependency` warnings in `wl-smoke-compositor` are not denied).
- `RUST_TEST_THREADS=16 cargo test --workspace --lib --bins`: exit 101 once
  before a wiring fix (two room tests failed), then exit 0 after the fix:
  `test result: ok. 1991 passed; 0 failed; 2 ignored` in `o2jam-shell`, all
  other crates green. No SKIP lines in the shell suite.
- `python3 scripts/reachability-audit.py --baseline
  scripts/reachability-baseline.txt`: `NEW ORPHANS: 0`, `PASS`.
- `scripts/accept-lane.sh --base origin/main --mutation "<row 78 mutate
  command>"`: `ACCEPT: 0 failure(s)`, with 2,062 o2jam-shell tests green,
  pin-audit clean, nine new `#[test]` fns, and the row-78 mutation red.
- Ten `scripts/mutate.sh` runs (rows 57 and 70–78), each exit 101 with an
  assertion failure and `TREE CLEAN` after restore; row 79's three mutants
  are logged separately below. Full logs:
  `~/scratch/playing-spec-3-mutations/row{57,70,71,72,73,74,75,76,77,78}.log`.
  During row 77 the tool call was interrupted after the mutation was applied;
  the file was restored with `git checkout --` and rebuilt with
  `cargo test --no-run` before the mutation was re-run.
- No changes to `docs/parity/interaction-gap-inventory.md`, the issue body,
  comments, labels, or git remote state.
