# Two-member scenarios — static sort (7.55)

Static-first disposition of #623, #655, #657, #659, #672, #673 and #686.
Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Ghidra 12.2 via REA 6.10.1; VA = file offset + `0x400000`. No bytes,
pseudocode or decompiled text are reproduced here. Screenshots and rig legs
are a regression net, never the oracle (`docs/parity-method.md`).

Fresh reads in this lane:

| evidence id | what was read |
|---|---|
| `ev_55450be9cc1594de0c43fbd99324023891547542ffcf1a56ccff211f03397bb3` | batch decompile of the Result RETRY arm `FUN_004c2cf0` (`0x4c2cf0`/file `0xc2cf0`), the 4018 head `FUN_0055fbe0` (`0x55fbe0`/`0x15fbe0`), its row reader `FUN_005411a0` (`0x5411a0`/`0x1411a0`) and the row painter `FUN_004c3b40` (`0x4c3b40`/`0xc3b40`) |
| `ev_50326588ab152e397a4956953331742509e68c5ecaafafe3251803ff782c8ae9` | gateway dispatcher `FUN_00558080` (`0x558080`/file `0x158080`): explicit cases cover 4003/4005/4007/4009/4013/4015/4017/4018 and neighbours, but no `0xfb3` (4011) case |
| `ev_4a7c86baade5877fb22ee1d4179178ed2797fde52c0ae4a41c72f54cd3de8379`, `ev_a8792bb9b9377458e9b7247b1008f048c7721f74d8a9c0a4ff8c311cf8f48c06` | the dispatcher's opcode byte table at VA `0x558a68` (file `0x158a68`) and address table at `0x5589f4` (file `0x1589f4`): index `0x10` (4011 − `0xfa3`) maps to the default entry, not to a handler |
| `ev_47e2dd537956f41e8d62740d8dc8aa26de996889371432e59005e793fe0ded91` | whole-image sweep for a 4011 push-immediate: zero matches |
| `ev_64f4bb2ef1f4db8a3552d467eddf2cd1e7204626137829143abed7d935f47fe4` | waiting default arm `FUN_004b6620` (`0x4b6620`/file `0xb6620`): UI event `0x10000006` sends 4012 only when the pending-start word is set; its `0xfc7` arm writes a member's `+0xa4` progress word |
| `ev_b855d8cae3d095871e8ba1bb018dbd7d7425fc06d99c76f451632835c68298a8`, `ev_c10e0f5cd19c0ea6395da7107b67b371c042181def331c458a9b67404ab883f9` | the download-thread handler `FUN_00451070` (`0x451070`/`0x51070`) clears its `+0x630` word on `0x10000006`; the thread tail `FUN_004f8b80` (`0x4f8b80`/`0xf8b80`) posts that event |
| `ev_fc40c51979e138e8cfd82d0e23a4fb44d894f405280f0be12311198f7fba6101` | a second literal sweep hit (`0x4f6730`) resolves to an unrelated masked flag dispatch, not a 4011 handler |

Prior pins cited below stay in their own dossiers; this note sorts them, it
does not replace them.

## Sort

| ticket | sort | exe arm that owns the behavior | why |
|---|---|---|---|
| #623 | CAPTURE-GATED | START click `FUN_004b22d0` (VA `0x4b22d0`, file `0xb22d0`) and gate helper `FUN_004b5560` (`0x4b5560`/`0xb5560`); the peer badge write is `FUN_00559a10` (`0x559a10`/`0x159a10`) → `FUN_004b6620` `0xfc7` arm (file `0xb6620`); 4035/4037 arms `docs/music-availability.md` §4a | The verdicts (`-1` unready peer, `-2` missing song, `-3`/`-4` in-transfer) are static, and the native gate is guarded, but the story asks for a *missing-song member* and the badge-to-Loading frame with a peer seated. That is a two-client state; no single-client guard can invent the peer. Next: one two-exe transition with the missing-song member and hashed frames. |
| #655 | CAPTURE-GATED | No exe function is named by the story; the roster wire is pinned by 3004/3003/4009 codec reads (`docs/net-protocol.md` §4, `docs/parity/rig-first-ten-statics.md`) | The wire order is already pinned and guarded. The verify clause pairs that roster with **both clients'** Waiting and Playing frames in one trace; the frames, not the codec, are the missing evidence. |
| #657 | CAPTURE-GATED | Row gate `FUN_00493a50` (VA `0x493a50`, file `0x93a50`, `ev_92af29edd8615724d9797629142e7e4d7219fdf74459ae3b7cd4b52c6c3bf924`); caller `FUN_0048fd20` (`0x48fd20`/`0x8fd20`) posts `0xbba` only for a passing row (`ev_fc7dd4fc3ac17e12299fa43eb2d28e933ac98856ee57f7a13f2caf9d51e083e1`) | The send condition and our click→3002 path are pinned. "No `0BBA` attempt" is a fact about one *run*, and the verify clause asks for a repeat two-exe leg with hover press and a longer row settle. Static code cannot replace that observation. |
| #659 | CAPTURE-GATED | Song clock global `0x791d70` (file `0x391d70`), written by the float→int conversion at VA `0x56ea52` (file `0x16ea52`); our sample clock is the pinned ADR-0001 deviation (`docs/parity/playing.md`, B38 `efdaac19…`) | This story asks for a *measured deviation number* between two clients at one wall trace. The exe's timebase and our deliberate deviation are known; the number exists only in a paired capture. |
| #672 | CLOSEABLE-BY-STATICS | 4018 row reader `FUN_005411a0` (`0x5411a0`/`0x1411a0`) writes the tally words; head `FUN_0055fbe0` (`0x55fbe0`/`0x15fbe0`) writes `+0x30` from the announced master; row painter `FUN_004c3b40` (`0x4c3b40`/`0xc3b40`) uses one painter for every member id | No self-only arm exists: a peer's own row is the same record/path as the local row. The read side is pinned by `result_rows_read_the_two_staged_4018_member_records` and re-read here in `ev_55450be9…`. The peer frame in the story is a regression net, not a new evidence requirement. |
| #673 | CLOSEABLE-BY-STATICS (read side) | Same row reader/head; master flag writer `FUN_005400b0` (`0x5400b0`/`0x1400b0`, calls at files `0x15fc66`/`0x15fcc8`/`0x15fd11`) | Both sides' rows read the admitted 4018 records; `both_result_rows_use_the_pinned_4018_fields` pins the announced-master marker against row position. Still OPEN, and not silently resolved: the `+0x2130` member gate and rank-ordered fill (`docs/parity/result-rank-statics.md`), plus the two-frame manifest as regression net. |
| #686 | CLOSEABLE-BY-STATICS (native handoff) | Result RETRY control `0x17202006` → `FUN_004c2cf0` (`0x4c2cf0`/file `0xc2cf0`) sends empty `0xfaa` (4010) when no ready sibling holds it; 4011 has no case in `FUN_00558080` (`0x558080`/`0x158080`, index `0x10` → default) and no push-immediate sweep hit; the cover comes from the walked OJN image, not from a wire field (`docs/loading-type.md`, `docs/parity/result-rank-statics.md` story 21) | The exe's handoff reads no cover word, so the native side can be pinned from a synthetic second 4011 and the installed chart. The hashed two-client RETRY frame asked by the story stays a regression net. |

## #686 static spec and port

The Result control arm reads the control code and the state word at
`+0x434a*4`. With a ready sibling it shows the VA `0x64a3a0` notice and sends
nothing; otherwise, when the room-master byte is zero, it plays event `0x23`,
sends an empty `0xfaa`, and clears the seat/score flags. On the receive side,
`FUN_00558080` subtracts `0xfa3` from the opcode and dispatches through the
byte/address tables at files `0x158a68`/`0x1589f4`. 4011 takes the default
entry; the explicit cases around it are 4009 (`0xfa9`), 4013 (`0xfab`), 4015
(`0xfaf`), 4017 (`0xfb1`) and 4018 (`0xfb2`). The whole-image immediate sweep
finds no 4011 push. The exe therefore carries no cover field on this edge.
Loading's own entry `FUN_004e47a0` (`0x4e47a0`/file `0xe47a0`) walks the song
table and stages `MusicLoading.ojs`; the artist/remix/pattern credits are
baked into the OJN cover JPEG (`docs/loading-type.md`, #360). This is why the
native gate stages the cover from the walked chart rather than from 4011.

Our client's chain is already production code:
`OnlineSession::flush_result_wire` → second `StartGame` 4010 →
`apply_start_game_answer` → `poll_start_at` → `stage_guest_room_song` →
`ScreenGame::set_selected_music` → `resolve_song_cover` →
`stage_loading_cover` → `paint_loading_cover`. The gap was a guard: no test
drove the *second* 4011 after RETRY and checked the cover on that gate.
New guard:
`session::session_tests::result_retry_restages_the_walked_loading_cover_from_the_second_4011`
(data-gated; with the install present it runs with no SKIP line).

## Pins and mutation proof

Commands were run from this worktree with `scripts/t.sh` (full path from
`--list`):

- `session::session_tests::result_retry_restages_the_walked_loading_cover_from_the_second_4011` — green with installed data; no SKIP line.
- `screens::game::result_records::tests::both_result_rows_use_the_pinned_4018_fields` — green (existing guard for #672/#673).

Mutation proofs (both ran; both restored a clean tree):

- #686 — `scripts/mutate.sh --file crates/o2jam-shell/src/screens/game/mod.rs --from '.insert(LOADING_COVER_SPRITE.to_owned(), figure);' --to '.insert("MUTANT_COVER_SPRITE".to_owned(), figure);' --test session::session_tests::result_retry_restages_the_walked_loading_cover_from_the_second_4011` exited 101 with the assertion message `the first guest gate stages the room song's cover`; `TREE CLEAN` after restore. The mutant compiled and the failure was an ASSERTION, not a build error.
- #672/#673 — `scripts/mutate.sh --file crates/o2jam-shell/src/screens/game/result_records.rs --from 'room_master: entry.member_id == room_master,' --to 'room_master: true,' --test screens::game::result_records::tests::both_result_rows_use_the_pinned_4018_fields` exited 101 with `assertion failed: !peer_view.room_master`; `TREE CLEAN` after restore.

## OPEN

- #623, #655, #657 and #659 keep their two-client next steps above: a
  missing-song transition, paired Waiting/Playing frames, a hover-press
  repeat with a longer row settle, and one wall-clock trace for both
  clients. No claim is made from statics about those captures.
- #673's rank-ordered row sequence and `+0x2130` gate stay OPEN with the
  stopped-state two-member record step in `docs/parity/result-rank-statics.md`.
- No issue body was edited, closed or commented; no push, merge or close was
  performed by this lane.
