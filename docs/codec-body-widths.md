# Codec body-width inventory (O2Jam 7.55)

Strict S2C/C2S decoders in `o2jam-net` that demand an exact body
width via `reader.finish()` (or `decode_empty`). Widths come from the
code; captured lengths come from the live Memoryer session replay
(`docs/captures/session-replay-1187.json`, `ReplayReport.lengths`).
The backlog-row-4 handlers are listed separately below: those handlers
stop after the fields they read and are deliberately tolerant, so they
are not strict sites.

| Opcode | Message | Source (line) | Demanded width | Captured lengths | Load-bearing? |
|---:|---|---|---|---|---|
| 2024 | `SendMusicList` | `crates/o2jam-net/src/message.rs:170` | 4 + 2*N (i32 count + N u16 ids) | none (C2S) | count-derived; tolerant prefix possible |
| 2035 | `FreeMusicStatusAnswer` | `crates/o2jam-net/src/message.rs:1200` | 4, or 5 when `result == 0` (+u8 level_cap) | none | load-bearing (optional field at end) |
| 5027 | `SyncMemberMusicList` | `crates/o2jam-net/src/message.rs:1444, 1469` | 1 + 4 + 2*N (member + i32 count + N u16 words) | none | count-derived; tolerant prefix possible |
| 4029 | `WaitingMemberRows` | `crates/o2jam-net/src/message.rs:1534, 1562` | 4 + per row (u8 member + i32 value; in-range value 1 adds a 40-byte record + u8 state; member >= 8 adds a 40-byte record only) | none | count-derived; exe FUN_0055ff00 / FUN_005411a0 (fresh EV_C, EV_QA `ev_d1cd9c25…`; file 0x15ff00) |
| 4028 | `WaitingValueMemberEvent` | `crates/o2jam-net/src/message.rs:1605` | 5 (u32 value + u8 member) | none | load-bearing |
| 3001 | `KeyModeDescriptorChanged` | `crates/o2jam-net/src/message.rs:1658` | 2 strings + 5 bytes + u16 | {19} (captured) | load-bearing (member_word_flag at end) |
| 2001 | `CharacterInfo` | `crates/o2jam-net/src/character.rs:236` | variable (counts + arrays + finish) | {269} (captured) | load-bearing (penalty_level at end) |

## Backlog row 4: handler reads, not invented widths

REA 6.10.1 / Ghidra 12.2 batch
`ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`
(pinned exe SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`).
Every handler entry is a file offset (VA minus `0x400000`). The packet
reader is `FUN_00555d20`, and `FUN_00555ea0` reads a NUL-terminated
string of `strlen + 1` bytes (`ev_44f16cfe44330b67a1ffb37562fcc8277e36ace70372cf8f0679c224d2d9993c`).

| Opcode | Handler entry | Body reads (offset, width) | Store target / use | Tolerance |
|---:|---|---|---|---|
| 3003 | `0x15cad0` | `+0` i32 result; on zero: `+4` u8 seat, `+5` NUL title, u16 music id, i32 arena, four u8 mode/speed fields, i32 super-manager word (read, not stored), i32 user count, 7 × (u8 seat + i32 state + occupied member), i32 skill count + i32 skills, i16 premium, optional u8 champion + i32 streak | result into local verdict; music id `0x7789d8`, arena `0x7789dc`, mode bytes `0x7789e4`/`0x7789e6`/`0x7789e7` plus one local, seats `0x778a16[seat]` and `0x780fc4 + seat*0x2190`, i32 `0x778a5c`, premium `0x778a3c` | failure result with no room is legal; `JoinRoomResponse` decodes only the result when no room body follows |
| 3006 | `0x15d700` | `+0` i32 result only | local result; zero clears Waiting seats and UI state | tail after `+4` opaque; short result rejected |
| 3010 | `0x15e2f0` | none | no packet read; globals select one of two captions | any length legal, carried as `tail` |
| 3014 | `0x15f210` | none | no packet read; one fixed caption after seat cleanup | any length legal, carried as `tail` |
| 4001 | `0x15f2d0` | `+0` u16 music id, `+2` u8 difficulty, `+3` u8 speed | id into `0x7789d8` (variant nibble lifted to bits 28–31), difficulty into `0x7789e7`, speed into the room music setter | tail after `+4` opaque; short body rejected |
| 4005 | `0x15f3f0` | `+0` u8 seat, guarded `< 8` | composed seat into the per-seat music setter and the UI event | tail after `+1` opaque; short body and seat ≥ 8 rejected |
| 4024 | `0x1602a0` | `+0` u32 id count; `+4` then `count` × u32 item id (top nibble is a flag bit, low 28 bits the catalog key); then u32 value, u8 member | ids staged in the first Waiting skill slot; value/member to globals `0x778a5c` and the seat array in the exe | tail after the member is opaque; short body rejected |
| 4058 | `0x160600` | same count, ids, value and member widths over the extended skill vector | same staging in the second slot; the exe's trailing UI event uses `0xfda` and the member byte | tail after the member is opaque; short body rejected |

Guards: `message::row_four_wire_codec_tests::*` (eight tests in
`crates/o2jam-net/src/message.rs`). The tolerant rows are codecs,
not strict width checks: they refuse only the bytes the handler needs.
The skill-list rows are fresh reads under REA
`ev_a084750239d3e36402e9c375f8a9e14dbeefb436116e401de0b2da2cacd943c7`;
their guards are `waiting_skill_4024_pins_counted_u32_ids_value_and_member`
and `waiting_skill_4058_tolerates_bytes_after_the_member_byte`.

Notes:
- `StartGameAnswer` 4011 is deliberately lenient (4 or 8 bytes) and is
  not a strict site.
- `MusicLoaded` 4013 (2 bytes) and `MemberStateChanged` 4026 (3 bytes) are
  strict but were not in the strict-site list supplied for this pass; left
  for a follow-up.
- Where no captured length exists, the opcode did not appear in the single
  recorded Memoryer session (C2S or not exercised).
- 3003, 3006, 3010, 3014, 4001 and 4005 now have named decoder guards in
  `docs/net-protocol.md` §4e; census rows carry their handler offsets and
  the REA batch id.
- 4024 and 4058 share the same field widths and the same tail tolerance.
  The catalog byte lookup (`FUN_0052dba0`, file `0x152dba0`) and the exe's
  per-seat value write stay OPEN: the codec keeps raw ids and does not
  invent catalog counts.
