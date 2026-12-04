# EXE opcode census — game-TCP receive dispatch (7.55)

Version pin: `OTwo.exe` 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Provider: REA 6.10.1 / Ghidra 12.2, target opened from this worktree's
`install-root/O2Jam/OTwo.exe` (slot 3).

## Evidence and method

- Receive dispatcher: `FUN_00558080`, file `0x158080`, handler-call sites
  `0x5583e0`–`0x558934`; 82 distinct handler calls and four bounded switch
  tables (`0x55830b` base `0x7d3` bound `0x20`; `0x558336` base `0xbbb` bound
  `0xb`; `0x558385` base `0xfa3` bound `0x37`; `0x5583d4` base `0x138b` bound
  `0x24`; plus direct comparisons for `0x3e9`, `0x3eb`, `0x3ed`, `0x7d1`,
  `0xbb9`, `0x7e0`, `0xfa1`, `0x1389`, `0x1770`). The common miss path is
  `0x558937`. REA decompile_all:
  `ev_5ac7203c1be17003286557cf069f6ad722ccc1909db3ecb351aa2ce881a94ab8`;
  REA native dispatch metadata:
  `ev_185a2e0b7bfc908e140be2b5442d544f769e32ca813205a5be5fc99ebb1f2a56`
  (dispatch facet link `ev_41221c84f0369137fbe7811d1fe946ba46bd476b474f9c0eba8ee0477f7a820b`);
  REA assembly of the same function:
  `ev_7c531a19db37aac6f09d7a56a26b6d6c0cf6d951db8ffd1cce29bec72b55d433`.
  That assembly has 91 direct `CALL`s: seven to the shared assertion helper
  `0x5f1eca`, one to `0x5569e0`, one to `0x556b20`, and 82 to distinct wire
  handlers. The four bounds and the direct comparisons account for the same
  82 ids as the decompiled switch arms.
- This is the S→C receive dispatch only. C→S-only ids (for example 1000,
  2004, 5012) and relay TCP opcodes 1–11 are outside this table; they are
  send-side or a different opcode space.
- The dispatcher reads the id as a 16-bit word from the frame field at
  offset 2 (`docs/net-protocol.md` §3), compares it against fixed id values,
  and calls one handler with the frame object. There is no codec-body read in
  the dispatcher: the handler owns the wire body. Each row below names the
  handler VA, not a decoded body shape; body fields stay OPEN unless a
  separate pin exists.
- `codec` = a concrete message type in `crates/o2jam-net/src` declares that
  opcode (`WireMessage::COMMAND` / `EmptyMessage::COMMAND`, an empty-message
  macro, or a named `*_COMMAND` constant). Wire enums alone do not count.
- `status` is PINNED only when both a codec and an exe-side pin exist:
  a handler static pin in `docs/pins/net-b.md` or a named decoder in
  `docs/net-protocol.md` §4e. Every other row is OPEN with its next evidence
  step. Static handler pins are not player-visible closes (`docs/parity-method.md`).
- `scripts/data/exe-dispatch-ids.txt` is the CI-safe copy of this id/handler
  set. `scripts/tests/test_opcode_census.py` fails when an EXE id has neither
  a codec nor an OPEN row, and when a census row names an id the EXE does not
  dispatch.

## Totals

- EXE-dispatched ids: 82
- ids with a codec: 82 (2022 added from `ChannelLogoutResponse`; 3006,
  3010, 3014 and 4005 now declare literal `COMMAND` constants instead of
  macro-generated ones; 4024 and 4058 are declared by `skill_list_event!`
  with literal opcodes)
- ids without a codec: 0
- PINNED rows: 56
- Remaining codec gaps: none. The shop/cash answer family is closed: 5001,
  5014, 5035, 5037 and 5039 now have codecs; 5038 is a C2S empty send, not a
  dispatched receive id, and keeps its `RefreshBag` codec. For 4024/4058
  only the body widths and tolerance are pinned; the catalog byte lookup
  behind each item id and the per-seat value write stay OPEN (next read:
  `FUN_0052dba0`, file `0x152dba0`, and the seat setter at file `0x778a5c`).

## Field shapes pinned in this pass

All reads use the fixed-size reader `FUN_00555d20` (file `0x155d20`);
REA 6.10.1 / Ghidra 12.2 batch
`ev_2fe45dc9545ad3c897a2c8cf7cb355febc4ded0c1a51ce82bf28209ecaa1912e`
(5001 batch `ev_7795c27746a7c77fbf91812e7bca075a75a13c1d0ea4e199b2f751a666a5966f`).
The codecs decode only the words the handler reads and reject a short
body; trailing bytes beyond the last read are tolerated.

| id | handler file | body reads (offset, width) | guard / what it does not read |
|---:|---|---|---|
| 5001 | `0x160a40` | four `i32` wallet words `+0`–`+0xc`; `0x77cce4`-sized bag `i32` list; two `i32` wallets; `i32` restock count + pairs; `i32` free-pass tail | no verdict word; list count is the global `0x77cce4` (the 152-byte live shape is the pinned decoder) |
| 5014 | `0x162e40` | one `i32` point word at `+0` into `0x768b4c` | UI post also needs session flag `0x762b44`; no second word |
| 5035 | `0x163a20` | one `i32` result at `+0` | no other field; short body rejects |
| 5037 | `0x163a60` | `i32` result `+0`; on zero, `i32` bag count `+4` | failure body has no second word; 30 slots come from global `0x77cce4`, not the wire |
| 5039 | `0x163b20` | `i32` verdict `+0`; on zero, signed `i32` bag count + that many `i32` ids; then unsigned `u32` restock count + that many (`i32` id, `i32` quantity) pairs | restock list is read even on failure; quantity forwards only low 16 bits (`0x163bd8`); no trailing word |
| 5038 | send file `0x9bfa8` | no body: virtual send `0x13ae` from BAGSORT `0x142000b7` | no receive handler in the dispatch table; existing `RefreshBag` codec stays empty |

## Field shapes pinned in the opcode pass

Seven receive handlers were decompiled from the pinned 7.55 image with
REA 6.10.1 / Ghidra 12.2. Batch read:
`ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`;
full export: `ev_13f8ed31bb63b5db01f01e6653a591e840b1eb4f00564099ce4851c92575ee8c`.
The 2001 field helpers were read in the batch
`ev_36fe317386a4aebec0b6109d6bd48e4503919c1751100db84c88e26b784b85e5`.
Sized reads go through `FUN_00555d20` (file `0x155d20`); strings go
through `FUN_00555ea0` (file `0x155ea0`, content plus terminator). File
offsets are VA minus `0x400000`.

| id | handler file | body reads, in wire order | guard / what stays OPEN |
|---:|---|---|---|
| 2022 | `0x15c660` | one `i32` result `+0` | zero clears the UI stage and may post 1002; nonzero reads no more words; tail is opaque |
| 2033 | `0x15b640` | `i32` verdict `+0`; on zero, `u32` score `+4` into `0x7797c8` | nonzero skips the score word; no further read |
| 2023 | `0x15c790` | `i32` slot `+0`, `u16` parameter `+4`, `u8` `+6`, `u8` `+7` | slot is bounded by global `0x76fc98`; stored word keeps low 12 bits plus high nibble shifted 16; no further read |
| 1005 | `0x15a110` | `i32` result `+0`; results 0 and 1 each read one `i32` `+4`, other results read none | result 0 stores a restriction flag, result 1 uses the same word as a reason code; no third word |
| 2028 | `0x15b230` | `i32` self rank; if nonzero, string nickname + three `i32` + `u8` delta + `i32`; `i32` row count; that many rows of the same shape (rank zero = four bytes only) | count-driven but each field width is fixed; zero count paints ten blank UI rows with no wire bytes |
| 1001 | `0x159020` | `i32` result; on zero, `i32`, string, `i32`, `u16`, optional string when the `u16` is nonzero, `i32`, string | negative results read nothing; pass-info tail words are kept opaque, not named |
| 2001 | `0x15a350` | `i32` result; on zero, string (`0x140bf0`), `u8` gender (`0x140c90`), eight `i32`, `u8`, 17 `i32` equipment (`0x140e40`), `i32` inventory count + ids, `i32`, `u16` item-gift count + rows (`i32`, `i32`, string), `u16` music-gift count + rows, three `i32`, `i32` stack count + pairs, two `u16` | nonzero reads nothing; the post-inventory `i32` into `0x768b74` is not reconciled with the codec's stat order yet |

The named decoder bar in `docs/net-protocol.md` §4e lists the guards that
read these widths. Static reads do not make a player-visible close.

## Field shapes pinned in the skill-list pass

REA 6.10.1 / Ghidra 12.2 export
`ev_a084750239d3e36402e9c375f8a9e14dbeefb436116e401de0b2da2cacd943c7`
(exe SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`)
covers both handlers. They read the same fields in the same order; only the
trailing UI event differs (4024 posts opcode `0xfb8` with two zero arguments,
4058 posts `0xfda` with the member byte).

| id | handler file | body reads, in wire order | tolerance / what stays OPEN |
|---:|---|---|---|
| 4024 | `0x1602a0` | u32 count, then `count` × u32 item id, u32 value, u8 member | byte after the member is never read, so the tail is opaque; short bodies reject; the high nibble flags a catalog lookup (`FUN_0052dba0`) whose two derived bytes stay OPEN |
| 4058 | `0x160600` | same widths over the extended skill vector | same tolerance; the per-seat value write at globals `0x778a5c` / `0x780fc4 + seat*0x2190` stays OPEN |

## Census

| id | hex | handler VA | codec in `o2jam-net` | status | next evidence step / pin source |
|---:|---|---|---|---|---|
| 1001 | `0x03e9` | `0x00559020` | AuthResponse (crates/o2jam-net/src/message.rs:588) | OPEN | handler file `0x159020`, REA `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`: result word pinned, pass tail opaque; next read `FUN_00555ea0` (file `0x155ea0`) string cap, then Memoryer `PassesInfo` names for the success tail |
| 1003 | `0x03eb` | `0x00559ff0` | ChannelList (crates/o2jam-net/src/message.rs:662) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 1005 | `0x03ed` | `0x0055a110` | ChannelLoginResponse (crates/o2jam-net/src/message.rs:443) | PINNED | handler file `0x15a110`, REA `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`; named decoder: `docs/net-protocol.md` §4e |
| 2001 | `0x07d1` | `0x0055a350` | CharacterInfo (crates/o2jam-net/src/character.rs:147) | OPEN | handler file `0x15a350`, REA `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`: prefix pinned, counts variable; next read `FUN_00537e90` (file `0x137e90`) and `FUN_00538240` (file `0x138240`) to name the post-inventory word and stack rows, then a proxy-rewritten live 2001 body |
| 2003 | `0x07d3` | `0x0055b710` | RoomList (crates/o2jam-net/src/rooms/list.rs:260) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2005 | `0x07d5` | `0x0055b9a0` | RoomCreated (crates/o2jam-net/src/message.rs:1069) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2006 | `0x07d6` | `0x0055bb40` | CreateRoomResponse (crates/o2jam-net/src/message.rs:1010) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2007 | `0x07d7` | `0x0055bc60` | RoomRemoved (crates/o2jam-net/src/message.rs:1148) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2008 | `0x07d8` | `0x0055bcb0` | RoomDescriptorChanged (crates/o2jam-net/src/rooms/list.rs:325) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2009 | `0x07d9` | `0x0055bdf0` | RoomUserCountChanged (crates/o2jam-net/src/rooms/list.rs:383) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2011 | `0x07db` | `0x0055bec0` | RoomUserList (crates/o2jam-net/src/rooms/list.rs:433) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2013 | `0x07dd` | `0x0055bfa0` | MainRoomUserMessage (crates/o2jam-net/src/rooms/chat.rs:125) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2014 | `0x07de` | `0x0055c020` | MainRoomAdminMessage (crates/o2jam-net/src/rooms/chat.rs:173) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2016 | `0x07e0` | `0x0055c0a0` | Announcement (crates/o2jam-net/src/rooms/chat.rs:401) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 2018 | `0x07e2` | `0x0055c190` | SendWhisperResponse (crates/o2jam-net/src/rooms/chat.rs:241) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2019 | `0x07e3` | `0x0055c280` | ReceiveWhisper (crates/o2jam-net/src/rooms/chat.rs:298) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2020 | `0x07e4` | `0x0055c600` | RoomStateChanged (crates/o2jam-net/src/rooms/list.rs:475) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2022 | `0x07e6` | `0x0055c660` | ChannelLogoutResponse (crates/o2jam-net/src/message.rs:506) | PINNED | handler file `0x15c660`, REA `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`; named decoder: `docs/net-protocol.md` §4e |
| 2023 | `0x07e7` | `0x0055c790` | RoomParameterChanged (crates/o2jam-net/src/rooms/list.rs:495) | PINNED | handler file `0x15c790`, REA `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`; named decoder: `docs/net-protocol.md` §4e |
| 2025 | `0x07e9` | `0x0055c940` | RoomSkillChanged (crates/o2jam-net/src/rooms/list.rs:543) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2026 | `0x07ea` | `0x0055a9a0` | PREMIUM_TIME_COMMAND (crates/o2jam-net/src/relay/commands.rs:1116) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 2028 | `0x07ec` | `0x0055b230` | MusicPlayRankingAnswer (crates/o2jam-net/src/rooms/mod.rs:1609) | PINNED | handler file `0x15b230`, REA `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`; named decoder: `docs/net-protocol.md` §4e |
| 2029 | `0x07ed` | `0x0055b4d0` | RankNotification (crates/o2jam-net/src/rooms/mod.rs:1402) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 2031 | `0x07ef` | `0x0055b590` | MusicScoreListAnswer (crates/o2jam-net/src/rooms/mod.rs:1741) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 2033 | `0x07f1` | `0x0055b640` | MusicMaxScoreAnswer (crates/o2jam-net/src/rooms/mod.rs:1874) | PINNED | handler file `0x15b640`, REA `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`; named decoder: `docs/net-protocol.md` §4e |
| 2035 | `0x07f3` | `0x0055b6d0` | FreeMusicStatusAnswer (crates/o2jam-net/src/message.rs:1182) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 3001 | `0x0bb9` | `0x0055ca00` | KeyModeChanged (crates/o2jam-net/src/rooms/mod.rs:897) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 3003 | `0x0bbb` | `0x0055cad0` | JoinRoomResponse (crates/o2jam-net/src/rooms/mod.rs:733) | PINNED | handler file `0x15cad0`, REA `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`; named decoder: `docs/net-protocol.md` §4e |
| 3004 | `0x0bbc` | `0x0055d420` | UserJoinedWaiting (crates/o2jam-net/src/rooms/mod.rs:827) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 3006 | `0x0bbe` | `0x0055d700` | ExitWaitingAnswer (crates/o2jam-net/src/message.rs:1249) | PINNED | handler file `0x15d700`, REA `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`; named decoder: `docs/net-protocol.md` §4e |
| 3007 | `0x0bbf` | `0x0055d820` | MEMBER_TRAIL_FLAG_COMMAND (crates/o2jam-net/src/relay/commands.rs:876) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 3009 | `0x0bc1` | `0x0055e120` | RoomSlotUpdate (crates/o2jam-net/src/rooms/join.rs:488) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 3010 | `0x0bc2` | `0x0055e2f0` | RoomClosedNotice (crates/o2jam-net/src/message.rs:1365) | PINNED | handler file `0x15e2f0`, REA `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`; named decoder: `docs/net-protocol.md` §4e |
| 3012 | `0x0bc4` | `0x0055e740` | WaitingUserMessage (crates/o2jam-net/src/rooms/chat.rs:551) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 3013 | `0x0bc5` | `0x0055eca0` | WaitingAdminMessage (crates/o2jam-net/src/rooms/chat.rs:609) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 3014 | `0x0bc6` | `0x0055f210` | RoomDisappearedNotice (crates/o2jam-net/src/message.rs:1390) | PINNED | handler file `0x15f210`, REA `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`; named decoder: `docs/net-protocol.md` §4e |
| 4001 | `0x0fa1` | `0x0055f2d0` | WaitingMusicChanged (crates/o2jam-net/src/play.rs:738) | PINNED | handler file `0x15f2d0`, REA `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`; named decoder: `docs/net-protocol.md` §4e |
| 4003 | `0x0fa3` | `0x0055f3c0` | RoomArenaEcho (crates/o2jam-net/src/play.rs:227) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 4005 | `0x0fa5` | `0x0055f3f0` | SetRoomMusicEcho (crates/o2jam-net/src/message.rs:1416) | PINNED | handler file `0x15f3f0`, REA `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`; named decoder: `docs/net-protocol.md` §4e |
| 4007 | `0x0fa7` | `0x0055f470` | RoomTeamChanged (crates/o2jam-net/src/play.rs:1168) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 4009 | `0x0fa9` | `0x0055f5b0` | MemberReadyStateChanged (crates/o2jam-net/src/play.rs:1236) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 4011 | `0x0fab` | `0x0055f630` | StartGameAnswer (crates/o2jam-net/src/message.rs:1267) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 4013 | `0x0fad` | `0x0055f950` | MusicLoaded (crates/o2jam-net/src/message.rs:1534) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 4015 | `0x0faf` | `0x0055fa20` | GameStatsUpdate (crates/o2jam-net/src/play.rs:412) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4017 | `0x0fb1` | `0x0055fba0` | ScoreSubmission (crates/o2jam-net/src/play.rs:1300) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 4018 | `0x0fb2` | `0x0055fbe0` | ScoreCompleted (crates/o2jam-net/src/play.rs:1546) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 4022 | `0x0fb6` | `0x00560160` | ExitPlayingAnswer (crates/o2jam-net/src/message.rs:1303) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4024 | `0x0fb8` | `0x005602a0` | WaitingSkillChanged (crates/o2jam-net/src/message.rs:1794) | PINNED | handler file `0x1602a0` (VA `0x5602a0`), REA `ev_a084750239d3e36402e9c375f8a9e14dbeefb436116e401de0b2da2cacd943c7`: u32 count, that many u32 ids, u32 value, u8 member; tail after the member is opaque; guard `message::row_four_wire_codec_tests::waiting_skill_4024_pins_counted_u32_ids_value_and_member` |
| 4026 | `0x0fba` | `0x00560960` | MemberStateChanged (crates/o2jam-net/src/message.rs:1435) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 4028 | `0x0fbc` | `0x00560a00` | WaitingValueMemberEvent (crates/o2jam-net/src/message.rs:1628) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 4029 | `0x0fbd` | `0x0055ff00` | WaitingMemberRows (crates/o2jam-net/src/message.rs:1575) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 4031 | `0x0fbf` | `0x005593b0` | MusicListAnswer (crates/o2jam-net/src/play.rs:990) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4035 | `0x0fc3` | `0x005598b0` | AcquireMusic (crates/o2jam-net/src/play.rs:807) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 4037 | `0x0fc5` | `0x00559990` | SyncMemberMusicStateEvent (crates/o2jam-net/src/play.rs:863) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4039 | `0x0fc7` | `0x00559a10` | DownloadProgressChanged (crates/o2jam-net/src/play.rs:901) | PINNED | handler file `0x159a10` reads two single bytes and posts `(0x12, 0xfc7, percentage, member)`; both Waiting dispatchers fall back to `FUN_004b6620`, whose `0xfc7` arm writes the percentage at control `+0xa4` for `0x16015022 + member`; REA `ev_58562cec6d68d9a07fd394b63c833306c550677be0a60ec4a1941e56cf533402`, `ev_2ba02070b7e0b800b7a3c871a4635d2070f1644552c27b363848b5a02608d85b`, `ev_64f4bb2ef1f4db8a3552d467eddf2cd1e7204626137829143abed7d935f47fe4`; `docs/parity/waiting-4039-statics.md`; paint consumer still OPEN |
| 4040 | `0x0fc8` | `0x00559a60` | GameRankUpdate (crates/o2jam-net/src/play.rs:1653) | PINNED | named decoder: `docs/net-protocol.md` §4e |
| 4043 | `0x0fcb` | `0x00559b50` | LiveStateResponse (crates/o2jam-net/src/relay/commands.rs:1462) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4045 | `0x0fcd` | `0x00563d70` | P2PListResponse (crates/o2jam-net/src/relay/commands.rs:1541) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4047 | `0x0fcf` | `0x00563d90` | ReportUdpPunchHoleAnswer (crates/o2jam-net/src/relay/commands.rs:688) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4049 | `0x0fd1` | `0x00563db0` | LatencyAnswer (crates/o2jam-net/src/relay/commands.rs:1705) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4050 | `0x0fd2` | `0x00563fe0` | PlayingSpeedEvent (crates/o2jam-net/src/relay/commands.rs:1674) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4052 | `0x0fd4` | `0x00563d10` | PlayingGateEvent (crates/o2jam-net/src/relay/commands.rs:1588) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4054 | `0x0fd6` | `0x00563d30` | PlayingForwardEvent (crates/o2jam-net/src/relay/commands.rs:1614) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4056 | `0x0fd8` | `0x00563d50` | ConfirmRelayAnswer (crates/o2jam-net/src/relay/commands.rs:753) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 4058 | `0x0fda` | `0x00560600` | WaitingSkillExChanged (crates/o2jam-net/src/message.rs:1799) | PINNED | handler file `0x160600` (VA `0x560600`), same REA batch: same field widths and tolerance, different trailing UI event; guard `message::row_four_wire_codec_tests::waiting_skill_4058_tolerates_bytes_after_the_member_byte` |
| 5001 | `0x1389` | `0x00560a40` | SyncItemPurchaseReply (crates/o2jam-net/src/shop.rs:720) | PINNED | handler static pin: `docs/shop-buy.md:196`; named decoder: `crates/o2jam-net/src/shop.rs` (REA `ev_7795c277…`) |
| 5003 | `0x138b` | `0x00560c80` | SellItemResponse (crates/o2jam-net/src/shop.rs:786) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 5005 | `0x138d` | `0x00560cf0` | EquipItemResponse (crates/o2jam-net/src/shop.rs:142) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 5011 | `0x1393` | `0x00560d70` | SyncMusicPurchaseResponse (crates/o2jam-net/src/shop.rs:262) | PINNED | handler static pin: `docs/pins/net-b.md` |
| 5014 | `0x1396` | `0x00562e40` | PointSyncResponse (crates/o2jam-net/src/myroom.rs:22) | PINNED | handler static pin: `docs/pins/net-c1.md` (`0x562e40`); named decoder: `crates/o2jam-net/src/myroom.rs` (REA `ev_2fe45dc9…`) |
| 5016 | `0x1398` | `0x00562e90` | StartPaymentResponse (crates/o2jam-net/src/wallet.rs:30) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 5018 | `0x139a` | `0x00562eb0` | GetGiftMessageListResponse (crates/o2jam-net/src/gift.rs:283) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 5024 | `0x13a0` | `0x00563010` | ClaimGiftResponse (crates/o2jam-net/src/gift.rs:377) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 5026 | `0x13a2` | `0x005631b0` | SyncFreePassResponse (crates/o2jam-net/src/wallet.rs:469) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 5027 | `0x13a3` | `0x00563880` | SyncMemberMusicList (crates/o2jam-net/src/message.rs:1484) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 5029 | `0x13a5` | `0x00563900` | SyncCashPointResponse (crates/o2jam-net/src/wallet.rs:529) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 5031 | `0x13a7` | `0x00563950` | ChangeNameResponse (crates/o2jam-net/src/shop.rs:903) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 5033 | `0x13a9` | `0x005639a0` | CheckNameResponse (crates/o2jam-net/src/shop.rs:979) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
| 5035 | `0x13ab` | `0x00563a20` | PenaltyResetResponse (crates/o2jam-net/src/myroom.rs:46) | PINNED | handler static pin: `docs/pins/net-c1.md` (`0x563a20`); named decoder: `crates/o2jam-net/src/myroom.rs` (REA `ev_2fe45dc9…`) |
| 5037 | `0x13ad` | `0x00563a60` | BagExpansionResponse (crates/o2jam-net/src/myroom.rs:71) | PINNED | handler static pin: `docs/pins/net-c1.md` (`0x563a60`); named decoder: `crates/o2jam-net/src/myroom.rs` (REA `ev_2fe45dc9…`) |
| 5039 | `0x13af` | `0x00563b20` | BagSortResponse (crates/o2jam-net/src/myroom.rs:129) | PINNED | handler static pin: `docs/pins/net-c1.md` (`0x563b20`); named decoder: `crates/o2jam-net/src/myroom.rs` (REA `ev_2fe45dc9…`) |
| 6000 | `0x1770` | `0x005630d0` | LegacyPing (crates/o2jam-net/src/message.rs:121) | OPEN | codec exists; pin its body fields to the handler at this VA with REA |
