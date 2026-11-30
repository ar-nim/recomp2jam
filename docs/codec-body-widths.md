# Codec body-width inventory (O2Jam 7.55)

Strict S2C/C2S decoders in `o2jam-net` that demand an exact body
width via `reader.finish()` (or `decode_empty`). Widths come from the
code; captured lengths come from the live Memoryer session replay
(`docs/captures/session-replay-1187.json`, `ReplayReport.lengths`).

| Opcode | Message | Source (line) | Demanded width | Captured lengths | Load-bearing? |
|---:|---|---|---|---|---|
| 2024 | `SendMusicList` | `crates/o2jam-net/src/message.rs:170` | 4 + 2*N (i32 count + N u16 ids) | none (C2S) | count-derived; tolerant prefix possible |
| 2035 | `FreeMusicStatusAnswer` | `crates/o2jam-net/src/message.rs:1200` | 4, or 5 when `result == 0` (+u8 level_cap) | none | load-bearing (optional field at end) |
| 3006 | `ExitWaitingAnswer` | `crates/o2jam-net/src/message.rs:1226` | 4 (i32 result) | none | load-bearing |
| 3010 | `RoomClosedNotice` | `crates/o2jam-net/src/message.rs:1326` | 0 (`decode_empty`) | none | load-bearing (empty body) |
| 3014 | `RoomDisappearedNotice` | `crates/o2jam-net/src/message.rs:1326` | 0 (`decode_empty`) | none | load-bearing (empty body) |
| 4005 | `SetRoomMusicEcho` | `crates/o2jam-net/src/message.rs:1371` | 1 (member byte, <8) | none | load-bearing |
| 5027 | `SyncMemberMusicList` | `crates/o2jam-net/src/message.rs:1444, 1469` | 1 + 4 + 2*N (member + i32 count + N u16 words) | none | count-derived; tolerant prefix possible |
| 4029 | `WaitingMemberRows` | `crates/o2jam-net/src/message.rs:1534, 1562` | 4 + 2/3 per row (u32 count + rows) | none | count-derived; tolerant prefix possible |
| 4028 | `WaitingValueMemberEvent` | `crates/o2jam-net/src/message.rs:1605` | 5 (u32 value + u8 member) | none | load-bearing |
| 3001 | `KeyModeDescriptorChanged` | `crates/o2jam-net/src/message.rs:1658` | 2 strings + 5 bytes + u16 | {19} (captured) | load-bearing (member_word_flag at end) |
| 2001 | `CharacterInfo` | `crates/o2jam-net/src/character.rs:236` | variable (counts + arrays + finish) | {269} (captured) | load-bearing (penalty_level at end) |

Notes:
- `StartGameAnswer` 4011 is deliberately lenient (4 or 8 bytes) and is
  not a strict site.
- `MusicLoaded` 4013 (2 bytes) and `MemberStateChanged` 4026 (3 bytes) are
  strict but were not in the strict-site list supplied for this pass; left
  for a follow-up.
- Where no captured length exists, the opcode did not appear in the single
  recorded Memoryer session (C2S or not exercised).
