# Playing rows 20–22 — static-first read

Scope: the next three unchecked stories of #293 after rows 9/17/18.
Method: `docs/parity-method.md`. The 7.55 `OTwo.exe` is the oracle:
5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2 through REA 6.10.1, document identity
`ev_696158c42763ef469cb735213401bf31c2ad2491166f43c4e42f3f17adba8e7d`.
File offset = VA − `0x400000`. Behavior is described in prose; no
decompiled text or copyrighted bytes are reproduced.

Every row keeps its player-visible verify clause open. The static half
is what this lane settles; no ticket is ticked, closed or commented here.

## Row 20 — each battle member's 4015 life/jam echo

### Handler read

`FUN_0055fa20`, VA `0x55fa20` / file `0x15fa20`; decompile
`ev_f5391cd3192dfca5a48e2442a0d68e1ca601a606bb720a92618202df8c338de4`,
containing-procedure resolution
`ev_5d2803dbfd3b8cdbf8c282169f5ca85a13f59241d3af95e3a92e798e6476c479`.
The packet reader `FUN_00555d20` (VA `0x555d20`, `ev_d4907dc627d526f7af2295d4e9669610d210ceb98b46f7b3fedfb731ddc107e1`)
memcpys a sized field from the packet cursor and advances it by that size.
The handler reads, in this order:

1. one byte: member slot; the whole handler returns unless it is below 8;
2. one `u16` selector: `0` (Life) or `1` (Jam) call their member setter
   and post `(0x12, selector, slot, 0)` into the UI queue; any other
   selector skips both;
3. **one more `u16` on the handled arms only**: each setter calls the
   same packet reader into member `+0x2150` (Life) or `+0x214e` (Jam),
   so the value word precedes the rank bytes;
4. eight bytes: one member id per place, in place order. For each byte,
   the handler scans the local member byte first and then all eight
   member records at stride `0x2190` onto the table base, stopping at
   the first match and writing the outer place to that member's
   `+0x217d` (`FUN_005414a0`, batch
   `ev_1365dfff3ddd8a76538c7f02fb50b72b65dbea2e237e118ccc204528eff7bde3`).

Therefore the handled arms carry a 13-byte body (`1+2+2+8`) and an
unhandled selector carries an 11-byte body (`1+2+8`). Both arms walk the
eight place bytes. The earlier "11-byte rank exchange with rank 0/1
selecting a helper" reading omitted the setter's value word; that
contradiction is now resolved by this decompiled read, not by a capture.

### Native side and port

`crates/o2jam-net/src/play.rs` already decodes the 13-byte
`GameStatsUpdate` in the exe field order; it now documents the handler
and exports its width. `RankExchange` is the 11-byte form and rejects
selectors 0/1, which the exe cannot read at that width.
`OnlineSession::apply_4015_frame` routes by width: 13 bytes go through
`ScreenGame::apply_stats_exchange` (value into the peer word, queue
forward, place seating), 11 bytes through `ScreenGame::apply_rank_exchange`
(no setter, no event, place seating), other widths drop with a trace.
The session mirror copies the painted `PeerBars` so wire and screen read
one transform. The rank loop stops at the first member match; repeated
member ids no longer move a member to a later place.

Guards (all ran green; both mutations ran red):

- `play::song_sync_tests::tier0_rank_exchange_rejects_a_handled_selector_without_its_value_word`
  — `--from 'if matches!(word_at(body, 1), 0 | 1) {' --to 'if false {'`
  failed with `left: Ok(RankExchange { …, rank: 1, … })`,
  `right: Err(InvalidField { … })`.
- `session::playing_wire_tests::wire_guards::tier2_4015_value_word_reaches_the_peer_jam_bar`
  — `--from '            update.value,' --to '            0,'` failed
  with `left: Some(0) / right: Some(42)`.
- `session::playing_wire_tests::wire_guards::tier2_11_byte_4015_with_a_handled_selector_is_not_applied`
  pins the rejected short form; the 11-byte rank-only guard pins seating
  without an event.

Still OPEN (not static): one qualified two-client leg with both sockets'
4015 bodies and the peer gauges/rank rows under the same epoch. The data
guard `live_4015_rank_exchange_seats_both_member_places_from_boot` now
stages a 13-byte body with the value word; without archives it prints a
named SKIP, so it is not a pass.

## Row 21 — Jam on Cool/Good tails via 4014 type 1

### Send arms

`FUN_0056e170`, VA `0x56e170` / file `0x16e170`; whole-function decompile
`ev_8d12957b4dd9dbfc885335a496c71f49cff9f2b2b60bb6ee0a23cab5330b6b6f`.
Both pinned send sites were read instruction-by-instruction: file
`0x16e660` (`ev_ed670f129c3027eea0f490cf6315b97e88a30b1a6dc2090f8e6d1befe4f4fea6`)
and file `0x16e7dd`
(`ev_b9b951331e6581090216f635fe5175e358e1eac3d9d54804b292b956945a94e0`);
the full instruction listing is `ev_7f24ee7dba7a6bfbd24a8297f5aaf958722a6ee47541259d3a3fe9efa18a35f2`.

The Cool arm (scorer tier 4) and Good arm (tier 3) each call the scorer
and capture its return. Only a nonzero return, with player-count global
`DAT_00778a50 != 1`, pushes opcode `0xfae` and channel `1` into the
session's vtable `+0x84` send. With the global equal to 1 the same
nonzero return posts a local UI event `(0x12, 1, local member, 0)`
through vtable `+0x40` instead. The Bad/Miss arms in this function never
reach a 4014 send. The body's remaining fields are assembled by the
vtable target; that writer stays OPEN, so the Memoryer field order in
`UpdateGameStats` remains corroboration, not an exe pin.

### Native side and port

`OnlineSession::maybe_send_tick` previously sent both channels on any
changed snapshot, including the first Cool and a Miss. It now tracks the
last sent jam level: Life still follows every moved snapshot, Jam only
follows a level rise, with one sequence step per sent channel. This
matches the verified `JamState` rule that a level needs progress strictly
past `(level+1)*50`; the first 25 Cools do not grant a level.

Guards (all green; one mutation ran red):

- `session::session_tests::tier2_jam_4014_fires_when_the_cool_streak_raises_the_level`
  (26 Cools: Jam value 1, score 5200, sequences 0/1);
- `session::session_tests::tier2_life_tick_carries_live_score_without_a_jam_level_up`;
- `session::session_tests::tier2_score_change_without_a_jam_level_up_stays_on_one_channel`;
- `session::session_tests::tier2_life_tick_after_a_miss_carries_no_jam_channel`.

Mutation `--from 'let jam_level_rose = snapshot.jam_level > self.last_jam_level;' --to 'let jam_level_rose = true;'`
made the last two named guards fail with `left: Jam / right: Life`.

Still OPEN: no qualified live 4014 type-1 body from a chart-timed
multi-client highway (#378). The local-vs-relay vtable write path and the
runtime value of `DAT_00778a50` also stay OPEN; next step is one paired
wire tap with both clients' strike logs.

## Row 22 — long-note hold on a peer's highway

### Static result

`FUN_00576540`, VA `0x576540` / file `0x176540`; fresh whole-function
decompile
`ev_9d2a86414d8c44eac0a4447128225a0d0a0bd53d81fab4a4627e0b2961fde11b`,
site resolution `ev_4adb2aff5caf64ba30f69d42d9ec03f8136cdb50998c46b6f7b906ff49b74a04`.
In prose: the key-up arm reads only the one-shot tail cursor at
`+0x864 + lane*4`; a head candidate must have `flags & 0xf0 == 0`; the
absolute release delta tiers at 6/18/25 ms; the cursor is then cleared.
The key-down arm walks `+0x480 + lane*8`, `+0x484 + lane*8` and
`+0x42c + lane*0xc`, skips bit-24 tails, rates the nearest unjudged
record, and arms the tail cursor only for a Cool/Good bit-25 head at
file `0x176e60`. The release rating chain is files
`0x176646`–`0x176709`; a bad hold head redispatches code `0xe`, and a
Cool/Good release feeds one combo increment. The function reads no
player-count, team, role or member-table field. So the hold machine is
seat-local: a battle peer runs the same head/tail masks and windows as a
solo player. Who writes the per-lane cursor and flag cells stays OPEN
with a stopped-state read as the next step.

### Native side and guard

No battle-specific hold branch exists in `LivePlay`, `HoldSpan` or the
shell painter; no production change was needed. New tier-0 guard
`playing::live_play_tests::tier0_battle_hold_uses_the_exe_bit_masks_for_every_seat`
pins the exe masks (`0x0300_0000`, `0x0200_0000`, `0x0100_0000`), plays
the same hold head/tail with and without seated rank/gauge state, asserts
identical judgements and `Score`, and compares two rendered frames over
time. Mutation of `HOLD_TAIL_TEST_MASK` from `0x0100_0000` to
`0x0200_0000` failed it with `left: 33554432 / right: 16777216`.

Still OPEN: a two-client, chart-timed hold capture on both highways
(#378). A static negative cannot prove what a qualified peer frame
shows; row 22 stays unchecked.

## Coverage rows

- `docs/parity/coverage/playing.md`: 4015 decode, jam send gate and hold
  routing are specced with evidence ids above; every verify clause that
  demands a two-client or live capture remains OPEN.
- No generated coverage file was hand-edited; no issue body, comment,
  close, merge or push was made by this lane.

## Verification status

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`scripts/gate-check.sh --arm quick -- o2jam-net o2jam-shell o2jam-game`
and `RUST_TEST_THREADS=16 cargo test --workspace --lib --bins` are green on
the rebased branch. The workspace run skips three named `shots` tests that
also fail on base with no install-root (`has_native_companion`,
`walk_covers_all_scenes_plus_solo_result`,
`staging_attempt_never_breaks_the_walk`); each was reproduced at base. The
hidden arm fails on those same three pre-existing tests. Full arm could not
run: all four data slots were claimed, so this lane has no isolated
`install-root`. `accept-lane.sh --base main` therefore reports one failure
in check 1 for those three tests; checks 2–4 are clean, including the
mutation that went red. Two further `live_input_legs` shop tests fail on
base when an install-root is supplied, so they are not charged to this lane.
