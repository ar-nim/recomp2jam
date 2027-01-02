# Result member rows and rank digits — static read (7.55)

Statics only. Version pin: `OTwo.exe`, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA 6.10.1 / Ghidra 12.2; every function below was pulled with the MCP
`batch_decompile`/`procedure_assembly` tools. Addresses are VAs; the
file offset is VA − `0x400000`. No bytes, pseudocode or decompiled
text are reproduced.

Fresh evidence:

| ids | functions read |
|---|---|
| `ev_0ce46b9f666df4ae7e4cd47626797c60a9d4149dbeac660c28ad8378316ee3ac` | `FUN_004c3b40` (VA `0x4c3b40`, file `0xc3b40`), `FUN_005411a0` (`0x5411a0`/`0x1411a0`), `FUN_0055fbe0` (`0x55fbe0`/`0x15fbe0`) |
| `ev_eb53afec72d19a4d0988b8f05b1b747a4f3405330185952a805f69d4f100b188` | `FUN_004c3120` (`0x4c3120`/`0xc3120`), `FUN_004e47a0` (`0x4e47a0`/`0xe47a0`) |
| `ev_50db704f71946264f2f81b402bbc9aa84203a3ed8aa33d4f7203cc29c9aa248e` | assembly of `FUN_004c3120` (row loop strides and call sites) |
| `ev_0acf6f9248b775af178d341caed16672a8488d97e6fda53929625b4dbe76536b` | `FUN_004c49a0` (`0x4c49a0`/`0xc49a0`, team-rank pass) |

## The record and its writer

`FUN_0055fbe0` reads the row count (4 bytes) and room-master slot
(1 byte), then one member byte and one active word per row. A member
at or above eight is drained but never committed; only an active
word equal to one commits. For the local member the head marks the
self record's `+0x30` master byte and clears the table mirror; for
every other member it marks the table copy's `+0x30`. The row reader
`FUN_005411a0` then reads the remaining fields in wire order into
fixed offsets: six `u16` at `+0x2142`, `+0x2144`, `+0x2146`,
`+0x2148`, `+0x215c`, `+0x214c`; a `u32` score via a local into
`+0x2160`; `u16` reward at `+0x2164`; `u32` level and experience at
`+0x20`/`+0x24`; a `u8` result at `+0x2166`; `u32` gem and cash at
`+0x2c`/`+0x2128`; a `u8` speed at `+0x2168`; a `u32` long-note word
at `+0x2158`. It never writes `+0x30`, a team byte, a rank byte, or
a nickname. The nickname and seat byte arrive from the separate 4043
`MemberInfo` table (`docs/relay.md` §10), which the shell does not
stage; that source stays OPEN.

Fresh read (`ev_10a268ee744be856f4b1dc3896dce1de2c6d259ddffc4b7984e6e3fd5bc8f9ce`,
`ev_c21d101e1196c040c36def9286875a04aee1aa0d40fed17ba51d8013f57c79d6`):
that `u8` result byte at record `+0x2166` is the Result verdict
win-flag. The builder copies the `0x77ee90` table to state `+0x6c`, so
state `+0x21d2` (`FUN_004c3120` reads at `0x4c31c7`/`0x4c3209`/`0x4c32fd`/
`0x4c3340`) is exactly record `+0x2166`; `FUN_0055fbe0` commits the
local row through the `0x77cd00` scratch copy (`0x55fddf`) and other
rows directly (`0x55fe66`). Value 1 selects frame 1, 2 selects frame 2,
anything else frame 3; no team-total comparison exists.

## Team-rank pass (`FUN_004c49a0`)

The pass keeps eight 32-byte buckets beginning at state `+0x10d34`.
It clears each bucket's presence word, rank byte, member count, four
member slots (initialized to `-1`) and total. For each member 0..7 it
reads the record copy's byte at `+0x9d` (copy base `+0x6c`, so record
`+0x31`, the 1-based 4043 seat byte) and skips a zero byte. The
bucket index is that byte minus one. It appends the member id into
the bucket's member array at bucket `+0xc + index*4`, and adds two
32-bit signed record words to the bucket total at bucket `+0x10d50`:
the copy's `+0x21c4` (record `+0x2158`, long note) and `+0x21cc`
(record `+0x2160`, score). The additions wrap in 32 bits; there is
no saturation and no per-member division.

It then starts every occupied bucket's rank byte (bucket `+0x10d38`)
at the count of occupied buckets and subtracts one for every *other*
occupied bucket whose total is not greater than this one's. Equal
totals therefore share a rank, and the next distinct total skips the
missing place. In solo rooms it copies each member's bucket rank to
state `+0x10d2c + member`; in battle rooms it writes `1` for a
first-place bucket, `2` for a second-place bucket, and `0` otherwise.

## Row painter and fill order (`FUN_004c3b40`, `FUN_004c3120`)

The row painter receives a record pointer, a display-row index, and
the member id. It draws the name from record `+5`, the combined
judgements from `+0x2142/44/46/48`, combos from `+0x215c` and
`+0x214c`, `%8d` of `+0x2160` **plus** the global at `0x77ee58`,
`+ %d` of `+0x2164`, and the speed label from `+0x2168`. The rank
`%d` at x=91 reads the per-member byte at `+0x10d2c + member` and
only draws when the player count exceeds one. The portrait object is
picked from `this+0x5c` by record `+0x31 - 1`; those slots are
image-less and what they render stays OPEN (`docs/cresult-anchors.md`).

The fill walks ranks 1..8, then the eight team buckets (stride
`0x20`), then each bucket's member array. A bucket is considered
only when its rank byte equals the rank being painted. Each member
is further gated by the byte at `state + member*0x2190 + 0x219c`,
which is the copied record's `+0x2130` (the 4043 `playing_state`
byte) and must equal one. The record pointer passed to the painter
is `state + 0x6c + member*0x2190`. The display-row counter increments
for each painted member in solo rooms; in battle rooms it increments
only for members zero and three (the team representatives). Thus
rows appear in rank order, not member-id order.

Our client does not stage record `+0x2130`, so it cannot reproduce
the member gate or the rank-ordered row sequence without inventing
a value. **Row order and the +0x2130 gate stay OPEN.** Next evidence
step: pin a two-member 4018/4043 record pair with a nonzero
`playing_state` byte in a stopped-state read, then stage that byte
and port the rank-ordered fill. The rank digit itself needs no such
gate and is ported here.

## Port and pins

- `ResultRankSeat` and `result_member_ranks` in
  `crates/o2jam-shell/src/screens/game/result_records.rs` mirror the
  bucket pass: team index is the joined room's 0-based team (the
  exe's `byte - 1` bucket), total is `long_note_score + score`, ties
  share a rank, and ranks are indexed by member id. `result_battle_ranks`
  applies the exe's battle-only reduction to places 1 and 2, with
  every lower place written as zero and therefore unpainted. The
  joined-room team standing in for the 4043 byte is a modeling seam,
  not a claim that the result copy's 1-based byte is staged; the
  populated battle-row capture above is the next step that can settle it.
- `ScreenGame::result_rank_rows` uses the computed rank only when
  every displayed seat has a distinct member id and a staged 4018
  record. The former 4015 rank mirror fallback is removed: exe
  `+0x10d2c` is written only by `FUN_004c49a0` and 4015 place bytes land
  at record `+0x217d` (`FUN_0055fa20`, `0x5414a0`,
  `ev_dc377f8105f822dc3cb9992d569014a0c7016d436c96a260ea2584eba67dca6f`),
  so without record-backed seats no rank digit is invented.
- `result_member_ranks_put_the_higher_team_first_and_skip_tied_places`,
  `result_member_ranks_add_the_long_note_word_to_the_score`,
  `result_member_ranks_share_one_team_rank_across_its_members` and
  `battle_result_ranks_keep_only_the_top_two_places` pin the
  comparison, the two-word sum, the bucket grouping and the battle
  reduction. The
  long-note guard went red under `scripts/mutate.sh` when the
  `wrapping_add` of `long_note_score` was replaced by the score word
  alone: `scripts/mutate.sh --file crates/o2jam-shell/src/screens/game/result_records.rs --from 'score_word.wrapping_add(seat.long_note_score)' --to 'score_word' --test screens::game::result_records::tests::result_member_ranks_add_the_long_note_word_to_the_score`
  exited 101 with `left: Some(1)` / `right: Some(2)`, then restored a
  clean tree.
- `screens::paint::result::result_page_and_band_tests::result_rank_row_inks_the_computed_digit_at_the_pinned_column`
  samples the frame at x=91 and proves an unpainted rank leaves no
  ink while rank 2 inks the digit.
- `session::session_tests::result_rank_column_ignores_the_4040_place_bytes`
  and `session::session_tests::result_ui_has_no_submitter_marker_from_4017`
  drive the scripted gateway from Waiting to Result and read the
  computed digits back through the live caller chain
  (`main.rs::run_play` → `OnlineSession::paint` → `poll_tally` →
  `apply_score_completed` → `stage_result_records` →
  `ScreenGame::result_rank_rows` → `paint_result_rank_rows`). The
  first guard stages conflicting 4040 places and still reads 2/1
  from the 4018 scores, so it pins independence from that wire field.

## Story disposition (#294)

- **Story 12 (peer own row).** The exe uses one row painter for
  every member, addressed by the 4018 member id; there is no
  self-only arm. The existing Tier-2 guard
  `result_rows_read_the_two_staged_4018_member_records` already
  stages and reads a peer row from its own admitted record. The exe
  side is closed statically; the qualified two-client frame named by
  the story is still a regression-net gap, not a new evidence
  requirement for the port. Next capture: `S294-RESULT-MULTI-02`,
  peer frame plus its parsed 4018 row in one manifest.
- **Story 13 (both sides' rows).** The four tally cells ride the
  admitted records (existing guard above). This read closes the
  rank-digit source against the exe and pins it with a mutation.
  Row order, the `+0x2130` gate, and the two-client frame stay OPEN
  with the stopped-state/battle-row next steps above.
- **Story 21 (cover on the replay path).** No new static evidence
  was claimed here; the Loading init at `FUN_004e47a0` walks the
  song table and stages `MusicLoading.ojs`, while the cover image
  has no literal in the init (`ev_eb53afec…`). Next evidence step
  stays the story's own `Result → RETRY → Loading` capture with a
  hashed cover frame in one qualified manifest.
