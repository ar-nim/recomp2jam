# o2jam-net protocol-core test audit (7.55)

Scope: every `#[test]` in `crates/o2jam-net/src/{message,play,command,frame,reader,inflate,strings,connect_report,auth_parameters,gateway_flows,client,rows}.rs`,
`relay/{commands,routing,udp}.rs` — **390 tests** (95 + 87 + 108 + 18 + 8 +
9 + 7 + 10 + 3 + 4 + 1 + 7 + 18 + 3 + 12 = let the counts table below sum;
one new 4015 member-bound guard added in the QA pass).

Oracle: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). `VA = file offset + 0x400000`.
All exe claims below were re-read fresh through REA 7.2.0 / Ghidra 12.2 for this
pass; docs and old evidence comments were used only as pointers, not as oracle.
Method: `docs/parity-method.md`, `docs/live-path-reachability.md`.

Verdict vocabulary: `CONFIRMED` (assertions match the exe or a documented seam),
`WRONG TEST` (test rewritten to the exe rule), `WRONG CODE` (production fixed
at root cause and pinned), `OPEN DEVIATION` (not statically traceable:
capture/Memoryer-pinned, server-side unknown, or residual untraced; next
evidence step named). Pure port-only helpers with no exe counterpart are
`CONFIRMED` with `seam:` in the test comment.

## Fresh REA evidence

| tag | evidence id | sites read this pass (VA; file = VA − 0x400000) |
|---|---|---|
| EV_HDR | `ev_8882cfbfd9f5c3d74941fcd5ee3f781dfb0309520deb6f4a6b3e9382490a9456` | `0x5a0550` SetID, `0x5a05d0` GetID, `0x555d20` read cursor, `0x555ea0` string read, `0x559020` 1001, `0x559ff0` 1003, `0x55a110` 1005, `0x55c660` 2022 |
| EV_A | `ev_d2fdd79526736cbec45b2d16bbd0b855134aa86ba78bbcea5d8dfd24280ba358` | `0x55b9a0` 2005, `0x55bb40` 2006, `0x55bc60` 2007, `0x55ca00` 3001, `0x55cad0` 3003, `0x55d700` 3006, `0x55e2f0` 3010, `0x55f210` 3014 |
| EV_B | `ev_792c43bef714fd5fa413daa5ff972df6b070027212706775b9671472a5e469d6` | `0x55f2d0` 4001, `0x55f3c0` 4003, `0x55f3f0` 4005, `0x55f470` 4007, `0x55f5b0` 4009, `0x55f630` 4011, `0x55f950` 4013, `0x55fa20` 4015 |
| EV_C | `ev_23cfe671992056d9d30400fe59ecea40d630f407f927a1655481266c7eba343b` | `0x55fba0` 4017, `0x55fbe0` 4018, `0x5411a0` 15-field row reader, `0x559a60` 4040, `0x560960` 4026, `0x560a00` 4028, `0x55ff00` 4029, `0x5602a0` 4024 |
| EV_D | `ev_dbceb0c0070de93b3c9d4c8fab474e43188ebb5ab7d2c6e07931ef381e110251` | `0x560600` 4058, `0x560160` 4022, `0x55b6d0` 2035, `0x563880` 5027, `0x559990` 4037, `0x559a10` 4039, `0x5598b0` 4035, `0x5593b0` 4031 |
| EV_E | `ev_7bfcb2acca4b47ffa1298bbfb26ec0ca8316b6b15a1968844beeb7db3f621066` | `0x559b50` 4043, `0x563d70` 4045 dispatch, `0x563d90` 4047, `0x563db0` 4049, `0x563fe0` 4050, `0x563d10` 4052, `0x563d30` 4054, `0x563d50` 4056 |
| EV_F | `ev_85b5c26ecb4b0e3928d0e80a6266e7a4ae0a9771b6d86f8a1a052a65273dfa64` | member helpers `0x540bd0`/`0x540bf0`/`0x540c50`/`0x540c90`/`0x540cc0`/`0x540d40`/`0x540d70`/`0x540d20`/`0x540e40`/`0x540ce0`/`0x540db0`/`0x5415a0`/`0x541670`/`0x541690`/`0x541480`/`0x5414a0`/`0x541560`/`0x541580`/`0x541500`/`0x541520`/`0x541460`; `0x5410e0`/`0x5410c0`, `0x540790`/`0x5417b0`/`0x540890`/`0x540870`/`0x540810` |
| EV_G | `ev_e86933e51d17ae22e01caba0caf2fe9bb406e7c0965557256e8b2c575efd7a2c` | relay ctors `0x58e100`/`0x58ca60`/`0x58e1e0`/`0x58cc50`/`0x4ea4e0`/`0x56dfe0`/`0x56e080`; relay writers `0x4eb4f0`/`0x4eb530`/`0x4eb590`/`0x4eb5b0`/`0x58d240`; `0x5a03e0` reset |
| EV_H | `ev_2aa8fa320028f5297fb2d96d41dc8f5e4d74bceddd9041ffda006f08629c6abc` | `0x4dd460` launcher/packet builder (4016, 4014, 4048, 4055, 4021, 4041 cases), `0x4be690`/`0x4be808` music state compute, `0x56ddf0` combo dispatcher, `0x56df90`/`0x56e030`, `0x587870` relay send |
| EV_I | `ev_40876a97489da3639acad1452a1cb339bc4cc0092ecc01e87892cabf51836f` | `0x5a0760` SetSize, `0x5a07e0` Insert, `0x436360` create sheet dispatch, `0x559b50` 4043 |
| EV_J | `ev_5e38b19598745f35c76c9b3618c3a8d19b20e2acc2b342e397285bbc9b5fcadc` | `0x5a04e0` GetSize, `0x555d70` append bytes, `0x555e30` append NUL string |
| EV_K | `ev_0e364d33c5632b5192fa597f12e9ebf21a1f74153e45e1a56cf384588adf3689` | `0x55a9a0` 2026, `0x58d1c0`/`0x58d200`/`0x58d240` relay writers, `0x4ea3e0` relay parser, `0x53fe50` gender setter, `0x475260` channel join, `0x492980` 2024 builder, `0x540d90` spare reader |
| EV_L | `ev_785b765b6cc37b745568e8b2e9127ecb9e6efa376b2557679bc4f367c55ed65a` | `0x586470` 4049 row reader, `0x58cf50` 4045 peer list, `0x58e2d0` relay earn arm, `0x58c6c0` relay selector, `0x593650` adjunct setup |
| EV_M | `ev_11c85c6d17791aff5be17f9d4659750e8bb60360a281d0e01bc469f601b339fe` | `0x4eb4d0`/`0x4eb510`/`0x4eb550`/`0x4eb570` relay packet readers (`0x5a0b80`) |
| EV_LIFE | `ev_2f8f7669c8f4300bca4b291b37c44da1159eca67e4b9e4bece45d1001c0f115f` | bytes `0x4ddbb0..0x4ddbff`: FNSTCW + OR 0x0c00 (truncate) + FISTP + FLDCW |
| EV_2026 | `ev_947cc561339ddb114a4ea0bad28c8b31012b62c253b6c45b83c9786f5e29c0fc` | bytes `0x55ab50..0x55abaf`: 0x20 and 0x800 both jump 0x55acf5 |
| EV_FISTP | `ev_121371c53091ebe1a057677181b84cd2b38f575cfea36db4217b3f512b671492` | `0x4ddbdf` FISTP |
| EV_FNSTCW | `ev_4976d1cf3e08fd7073a80680368e229531b4207f252fb334c6a85e4a03770e17` | `0x4ddbc1` FNSTCW |
| EV_FLDCW | `ev_d49f46197afe8a070a16fcf39f0b0a6609f4e7cee46819780448a33555e96859` | `0x4ddbd9`/`0x4ddbe5` FLDCW |
| EV_EQUIP | `ev_4c715d4d81984da464af9d364c9172f7f4dc41f2d1dc1e593eb6fa9e36e6babe` | table at `0x64ca38` (17 dwords; max index 28) |
| EV_ID | `ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8` | binary overview: PE image base `0x400000`, sha256 match, 11,451 procedures, 7 segments |
| EV_QA | `ev_d1cd9c25f241e162bcd67ad23e2befd8dac56bf42b716d98dee5da0ec1ae3f80` | `0x55f630`/`0x55f703` 4011 success arm, `0x541440` second-word read, `0x58d580` 4046 sender, `0x5411a0` 40-byte row record, `0x55fa20` 4015 selector |
| EV_4046 | `ev_ff1f3e093f851b8afc5932e6a4b33cd975a44bb92530773602dde9f9ce72dbae` | bytes `0x58d890..0x58d8bf`: word `0x0fce` at `0x58d8a1` + length 4 at `0x58d8ac` |
| QA pins | `ev_97d67e06e195f1f29744a73826030f837926f2b07c173ef33ab77af52652462e`, `ev_a81a29b168f76adb9837610f361a678bba64b462fb17b3977f8116a753b5051d`, `ev_8eda35dccdbb82d1cff41fbf4d93b21ed2ff0854d178cf1bae1d531a4ddbddf3`, `ev_47a06c90aa01b33605a37ea0527911bf7fd210655c7d6f1f9fc69ea30058b301`, `ev_afd96fc7fa4ca48f4db1ccbcc75f9c0ac3a9362471a3c48842bd67840b645a4a`, `ev_0a8c265d2c07a219348186b8d574c9cec80fdf6552e404f0212934a1f37151e9`, `ev_450e20112ffd5ef701b562dd51d996130a00870a70121f9738d626592ff2255c`, `ev_b86f0cdfb91c844361735b124d78b588e99b3370dca98b75b8df644ecf67cf65`, `ev_498482f9910cf50d0893f3fc08773e11f0f20b9f948babee7f34857fcbda0203`, `ev_61db61bdaeaae5728b9c6b736b9b2b042414522be0244db53dddbd5063c10612`, `ev_40c6d8cf98eb714b7c9d63e1379016b8cb655774314561606634ffb8cbd6a422` | QA-supplied pins for 4029 record size, 4018 rows, 4015 selector, 4011 second word, 4046 sender, equipment table |

## Fresh code changes (WRONG CODE / WRONG TEST)

- **4029 `WaitingMemberRows` shape** (EV_C `0x55ff00`, EV_QA `0x5411a0`): row
  is `u8` member + `i32` value (was `u8` value); in-range member with
  `value == 1` consumes a **40-byte** record (`FUN_005411a0`: 15 reads sum 40)
  **and** one state byte; an out-of-range member consumes the 40-byte record
  only; other rows end after the value word. Count is signed i32 (negative ->
  zero rows). Codec/record fixed to 40; test rewritten and now stages all
  three row forms: in-range value-1 seat row 46 B, in-range other row 5 B,
  and out-of-range member>=8 row 45 B.
- **1005 flag clamp** (EV_HDR `0x55a110`): second word is stored as false unless
  it equals 1; codec now clamps instead of rejecting. Test renamed/rewritten.
- **1003 active byte** (EV_HDR `0x559ff0`, EV_K `0x475260`): handler reads raw
  byte and join path tests nonzero, so codec maps any nonzero to active.
  Test renamed/rewritten.
- **2004 unlocked password placeholder** (EV_I `0x436360`, EV_J `0x555e30`):
  exe CREATE arm writes ASCII `1` into the password buffer when the lock flag
  is zero; encoder now emits `1\0`. The older creator-tap body with `00 00` is
  not exe-produced; test rewritten to the 18-byte exe shape.
- **4018 negative count and row shape** (EV_C `0x55fbe0`, EV_QA `0x5411a0`,
  JGE at `0x15fc83`/`0x15fce5`/`0x15fd2e`): negative count runs zero rows.
  Per-row member u8 + value i32 gates the 40-byte record: member < 8 reads
  the record only for value == 1; member >= 8 drains 40 bytes and commits
  nothing. The verdict byte at `+0x2166` is kept raw (0..2 get Draw/Win/Lose
  names, other bytes are `MatchResult::Raw`). Fixed decoder, encoder, and tests.
- **4015 selector routing and member bound** (EV_B `0x55fa20`, EV_QA
  `ev_d1cd9c25…`, QA pin `ev_47a06c90…`): the handler checks member < 8
  (0x55fa42-0x55fa49) then reads the u16 value only for selectors 0/1;
  other selectors are the 11-byte `RankExchange`. `GameStatsUpdate` rejects
  member >= 8 and unknown selectors; `OnlineSession::apply_4015_frame` and
  `connect::await_peer_bar` drop member >= 8 and route by selector; both
  recomp2jam unknown-channel tests send the 11-byte body and new session /
  connect guards reject member 8.
- **4011 success second word** (EV_QA `0x55f630`/`0x55f703`/`0x541440`): the
  result-0 success arm calls `FUN_00541440` and reads 4 bytes into slot
  `+0x2178`; success body is 8 bytes, refusal results 1..4 are 4 bytes.
  Codec/test fixed; a 4-byte result-0 body is truncated.
- **4046 punch frame** (EV_QA `0x58d580`, EV_4046 bytes): word `0x0fce` at
  `0x58d8a1` + length 4 at `0x58d8ac` forms `04 00 CE 0F` with an empty body;
  verdict is CONFIRMED.
- **4031 `MusicListAnswer` count** (EV_D `0x5593b0`): exe reads an unsigned
  `u16` count (ushort loop), not signed i16; codec/helper and test fixed.
- **2026 0x20 premium branch** (EV_K `0x55a9a0`, EV_2026 bytes): both `0x20`
  and `0x800` jump to the premium branch at VA `0x55acf5` (2 lines when
  premium off, 5 when on); function and test fixed.
- **Member equipment layout test** (EV_F `0x540e40`, EV_EQUIP table): first
  dword at `+0x2038`; 16 more at `0x2040 + table[i]*8` with the literal
  16-entry table `[6,11,12,9,19,13,7,8,10,14,5,20,21,22,23,28]` at
  `0x64ca38` (max 28 -> `0x2120`). Production doc/table constant updated; test
  pins `MEMBER_OFF_EQUIP_COUNT == 0x2038`, `MEMBER_OFF_EQUIPMENTS == 0x2040`,
  the literal table and offsets, stages all 17 dwords, and reads them back
  (WRONG TEST).

## Counts

| scope | assigned | CONFIRMED | WRONG TEST | WRONG CODE | OPEN DEVIATION |
|---|---:|---:|---:|---:|---:|
| message.rs | 95 | 79 | 0 | 5 | 11 |
| play.rs | 87 | 68 | 0 | 8 | 11 |
| relay/commands.rs | 108 | 88 | 1 | 1 | 18 |
| command.rs | 18 | 16 | 0 | 0 | 2 |
| frame.rs | 8 | 8 | 0 | 0 | 0 |
| reader.rs | 9 | 9 | 0 | 0 | 0 |
| inflate.rs | 7 | 7 | 0 | 0 | 0 |
| strings.rs | 10 | 6 | 0 | 0 | 4 |
| connect_report.rs | 3 | 3 | 0 | 0 | 0 |
| auth_parameters.rs | 4 | 3 | 0 | 0 | 1 |
| gateway_flows.rs | 1 | 1 | 0 | 0 | 0 |
| relay/routing.rs | 3 | 3 | 0 | 0 | 0 |
| relay/udp.rs | 12 | 1 | 0 | 0 | 11 |
| client.rs | 7 | 7 | 0 | 0 | 0 |
| rows.rs | 18 | 17 | 0 | 1 | 0 |
| **total** | **390** | **316** | **1** | **15** | **58** |

The totals sum to 390; each row's verdict in the tables above is the count
source.

## `crates/o2jam-net/src/message.rs` (95)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `room_stage_messages_match_their_opcodes` | EV_K `ev_0e364d33…` `0x492980`; EV_ID | CONFIRMED | seam consistency comment. |
| `command_ids_match_message_types` | EV_HDR `ev_8882cfbf…`, EV_A `ev_d2fdd795…`, EV_D `ev_dbceb0c0…`, EV_C `ev_23cfe671…` | CONFIRMED | seam consistency comment. |
| `send_music_list_encodes_the_exe_thirteen_id_body` | EV_K `ev_0e364d33…` `0x492980` | CONFIRMED | Fresh builder read: i32 count + u16 ids, high nibble flag. |
| `authorize_encodes_memoryer_field_order` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | Memoryer field order + live tap; builder call site OPEN; next step net-init builder. |
| `authorize_round_trips_through_frame` | EV_ID `ev_ae7bfbe6…` | CONFIRMED | seam round trip; shape source OPEN in sibling. |
| `gender_accepts_memoryer_spellings` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | Memoryer spellings; exe tap only `"1"`; next step exe gender codec. |
| `authorize_rejects_short_body` | EV_ID `ev_ae7bfbe6…` | CONFIRMED | seam strict min length comment. |
| `channel_login_encodes_little_endian_shorts` | EV_K `ev_0e364d33…` `0x475260` | OPEN DEVIATION | 1004 builder open; next step 0x3ec packet builder. |
| `channel_login_round_trips_negative_ids` | EV_ID `ev_ae7bfbe6…` | CONFIRMED | seam codec round trip; shape source OPEN. |
| `channel_login_rejects_wrong_command` | EV_ID `ev_ae7bfbe6…` | CONFIRMED | seam frame-id guard comment. |
| `channel_login_rejects_short_body` | EV_HDR `ev_8882cfbf…` | CONFIRMED | seam 4-byte guard comment. |
| `empty_messages_encode_bare_frames` | EV_HDR `ev_8882cfbf…`, EV_I `ev_40876a97…` | CONFIRMED | seam frame encoders comment. |
| `channel_login_response_decodes_success_without_flag` | EV_HDR `ev_8882cfbf…` `0x55a110` | OPEN DEVIATION | 4-byte success tolerance vs exe second-word read; next step 4-byte capture. |
| `channel_login_response_round_trips_restricted_flag` | EV_HDR `ev_8882cfbf…` `0x55a110` | CONFIRMED | 8-byte result-0 flag read confirmed. |
| `channel_logout_answer_reads_one_result_word` | EV_HDR `ev_8882cfbf…` `0x55c660` | CONFIRMED | one i32 result read confirmed. |
| `channel_logout_answer_keeps_bytes_after_the_result` | EV_HDR `ev_8882cfbf…` `0x55c660` | CONFIRMED | handler reads only result; tail opaque. |
| `channel_logout_answer_rejects_a_short_result_word` | EV_HDR `ev_8882cfbf…` | CONFIRMED | seam strict width comment. |
| `channel_login_response_names_all_result_codes` | EV_HDR `ev_8882cfbf…` `0x55a110` | CONFIRMED | switch arms 0/1/6/7; names Memoryer. |
| `channel_login_response_clamps_a_non_one_word_to_false` | EV_HDR `ev_8882cfbf…` `0x55a110` | WRONG CODE | Codec clamps like exe; test renamed/rewritten. |
| `channel_login_response_rejects_short_body` | EV_HDR `ev_8882cfbf…` | CONFIRMED | seam strict result-word guard. |
| `channel_login_response_rejects_partial_flag` | EV_HDR `ev_8882cfbf…` | CONFIRMED | seam strict 4/8 width comment. |
| `channel_login_response_pins_the_second_word_for_result_one` | EV_HDR `ev_8882cfbf…` `0x55a110` | CONFIRMED | result 0/1 second-word reads confirmed. |
| `channel_login_response_rejects_wrong_body_lengths` | EV_HDR `ev_8882cfbf…` | CONFIRMED | seam strict width comment. |
| `session_alerts_encode_bare_frames` | EV_ID `ev_ae7bfbe6…` | CONFIRMED | seam empty alert encoders comment. |
| `auth_response_decodes_success_without_tail` | EV_HDR `ev_8882cfbf…` `0x559020` | OPEN DEVIATION | exe success arm reads full pass tail; next step capture/name tail. |
| `auth_response_pins_the_result_word_and_opaque_tail` | EV_HDR `ev_8882cfbf…` `0x559020` | CONFIRMED | result i32 first for every arm. |
| `auth_response_rejects_a_short_result_word` | EV_HDR `ev_8882cfbf…` | CONFIRMED | seam strict result width. |
| `auth_response_names_failure_codes` | EV_HDR `ev_8882cfbf…` `0x559020` | CONFIRMED | switch results 0/-1..-6/-101 confirmed. |
| `auth_response_preserves_opaque_tail` | EV_HDR `ev_8882cfbf…` | CONFIRMED | seam opaque tail comment. |
| `auth_response_rejects_short_body` | EV_HDR `ev_8882cfbf…` | CONFIRMED | seam strict width comment. |
| `empty_message_rejects_payload` | EV_ID `ev_ae7bfbe6…` | CONFIRMED | seam frame-id guard comment. |
| `session_keys_decodes_fixed_layout` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | 1008 not in opcode census; next step locate handler/capture. |
| `session_keys_round_trips_through_frame` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | 1008 shape Memoryer-only; next step handler/capture. |
| `session_keys_rejects_short_body` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | strict width over untraced 1008 shape; next step handler read. |
| `channel_list_decodes_count_prefixed_rows` | EV_HDR `ev_8882cfbf…` `0x559ff0` | CONFIRMED | count + 13-byte row fields confirmed. |
| `channel_list_decodes_empty_list` | EV_HDR `ev_8882cfbf…` `0x559ff0` | CONFIRMED | zero count loop confirmed. |
| `channel_list_rejects_negative_count` | EV_HDR `ev_8882cfbf…` | CONFIRMED | seam strict policy; exe loop signed skip noted. |
| `channel_list_treats_any_nonzero_active_byte_as_active` | EV_HDR `ev_8882cfbf…`; EV_K `ev_0e364d33…` `0x475260` | WRONG CODE | Codec maps nonzero active; test renamed/rewritten. |
| `channel_joinability_keys_on_active_byte_not_capacity` | EV_K `ev_0e364d33…` `0x475260`; EV_HDR | CONFIRMED | capacity never read in join arm. |
| `channel_list_rejects_truncated_row` | EV_HDR `ev_8882cfbf…` | CONFIRMED | seam strict row plan. |
| `create_room_unlocked_body_matches_the_exe_capture` | EV_I `ev_40876a97…` `0x436360`; EV_J `ev_5e38b195…` | CONFIRMED | now asserts `1` placeholder; renamed from empty-password name. |
| `create_room_unlocked_encodes_the_exe_one_placeholder_password` | EV_I `ev_40876a97…`; EV_J `ev_5e38b195…` | WRONG CODE | Encoder emits `1\0` when unlocked; rewritten from creator tap. |
| `create_room_round_trips` | EV_I `ev_40876a97…`; EV_J `ev_5e38b195…` | CONFIRMED | exe body order/widths comment. |
| `create_room_truncates_long_title` | EV_J `ev_5e38b195…` | OPEN DEVIATION | Memoryer cap 21; exe writes uncapped; next step edit control limit. |
| `create_room_truncates_long_password` | EV_J `ev_5e38b195…` | OPEN DEVIATION | Memoryer cap 11; next step edit control limit. |
| `create_room_rejects_bad_key_mode` | EV_I `ev_40876a97…` | CONFIRMED | seam enum guard; exe copies raw. |
| `create_room_rejects_bad_game_mode` | EV_I `ev_40876a97…` | CONFIRMED | seam enum guard; exe copies raw. |
| `set_room_params_3000_body_ends_with_the_four_byte_room_info_word` | EV_I `ev_40876a97…` `0x436360` | CONFIRMED | change arm order + 4-byte room-info tail confirmed. |
| `set_room_params_3000_body_is_two_bytes_longer_than_the_2004_tail` | EV_I `ev_40876a97…` | CONFIRMED | 2-byte premium vs 4-byte info word. |
| `set_room_params_3000_round_trips_through_a_frame` | EV_I `ev_40876a97…` | CONFIRMED | body order confirmed. |
| `set_room_params_3000_rejects_a_short_room_info_word` | EV_I `ev_40876a97…` | CONFIRMED | seam strict 4-byte tail guard. |
| `set_room_params_3000_rejects_trailing_bytes` | EV_I `ev_40876a97…` | CONFIRMED | seam strict width guard. |
| `create_response_without_info_decodes` | EV_A `ev_d2fdd795…` `0x55bb40` | CONFIRMED | nonzero result reads no room fields. |
| `create_response_with_info_round_trips` | EV_A `ev_d2fdd795…` `0x55bb40` | CONFIRMED | room fields order/widths confirmed. |
| `create_response_rejects_bad_result` | EV_A `ev_d2fdd795…` | CONFIRMED | seam enum guard; exe only tests result == 0. |
| `room_removed_decodes_the_live_disband_broadcast` | EV_A `ev_d2fdd795…` `0x55bc60` | CONFIRMED | one i32 number read. |
| `room_created_uses_the_server_broadcast_opcode` | EV_A `ev_d2fdd795…` `0x55b9a0` | CONFIRMED | 2005 handler mapping comment. |
| `room_created_decodes_the_live_twenty_one_byte_broadcast` | EV_A `ev_d2fdd795…` `0x55b9a0` | CONFIRMED | field order confirmed by fresh handler read. |
| `room_created_round_trips` | EV_A `ev_d2fdd795…` `0x55b9a0` | CONFIRMED | order/width comment. |
| `room_created_rejects_trailing_bytes` | EV_A `ev_d2fdd795…` | CONFIRMED | seam strict width comment. |
| `channel_login_encodes_gateway_then_raw_channel_id` | EV_K `ev_0e364d33…` `0x475260` | OPEN DEVIATION | 0x48e280 raw id claim + 1004 builder not re-read; next step REA read. |
| `free_music_status_reads_the_level_cap_only_after_a_zero_result` | EV_D `ev_dbceb0c0…` `0x55b6d0` | CONFIRMED | result then cap on zero. |
| `free_music_status_with_a_nonzero_result_carries_no_cap_byte` | EV_D `ev_dbceb0c0…` | CONFIRMED | cap skipped on nonzero. |
| `free_music_status_rejects_a_cap_after_a_nonzero_result` | EV_D `ev_dbceb0c0…` | CONFIRMED | seam strict width comment. |
| `exit_waiting_answer_keeps_a_nonzero_result_without_clearing` | EV_A `ev_d2fdd795…` `0x55d700` | CONFIRMED | reset gated on zero. |
| `start_answer_accepts_the_live_eight_byte_success_body` | EV_QA `ev_d1cd9c25…` `0x55f630`/`0x541440`; EV_B | WRONG CODE | Result-0 arm reads second word into +0x2178; success body must be 8 bytes; 4-byte result-0 now truncated. |
| `start_answer_reads_the_live_four_byte_generic_error_body` | EV_B `ev_792c43be…` `0x55f630` | CONFIRMED | i32 result read; result 4 refusal caption. |
| `start_game_answer_decodes_each_pinned_refusal_code` | EV_B `ev_792c43be…` `0x55f630` | CONFIRMED | refusal arms 1..4 confirmed. |
| `room_closed_and_disappeared_events_carry_no_fields` | EV_A `ev_d2fdd795…` `0x55e2f0`/`0x55f210` | CONFIRMED | no packet read. |
| `room_closed_event_carries_an_invented_body` | EV_A `ev_d2fdd795…` | CONFIRMED | tail opaque comment. |
| `music_pick_echo_accepts_only_seats_below_eight` | EV_B `ev_792c43be…` `0x55f3f0` | CONFIRMED | seat guard <8 confirmed. |
| `music_loaded_pairs_a_seat_with_its_state_byte` | EV_B `ev_792c43be…` `0x55f950` | CONFIRMED | seat + state bytes confirmed. |
| `member_state_changed_guards_the_three_byte_state_body` | EV_C `ev_23cfe671…` `0x560960`; EV_F `ev_85b5c26e…` | CONFIRMED | member + two state bytes confirmed. |
| `exit_playing_answer_decodes_the_seat_byte_and_carries_the_tail` | EV_D `ev_dbceb0c0…` `0x560160` | CONFIRMED | seat byte + guard <8 confirmed. |
| `exit_waiting_answer_decodes_result_and_carries_tail` | EV_A `ev_d2fdd795…` `0x55d700` | CONFIRMED | i32 result only; tail opaque. |
| `room_closed_notice_carries_trailing_bytes` | EV_A `ev_d2fdd795…` | CONFIRMED | no body read. |
| `room_disappeared_notice_carries_trailing_bytes` | EV_A `ev_d2fdd795…` | CONFIRMED | no body read. |
| `set_room_music_echo_decodes_seat_and_carries_tail` | EV_B `ev_792c43be…` `0x55f3f0` | CONFIRMED | one seat byte + guard <8; tail opaque. |
| `waiting_value_member_event_decodes_and_carries_tail` | EV_C `ev_23cfe671…` `0x560a00` | CONFIRMED | 4-byte value + member byte; no guard. |
| `sync_member_music_list_splits_each_word_and_guards_the_seat` | EV_D `ev_dbceb0c0…` `0x563880`; EV_F `ev_85b5c26e…` `0x540db0` | CONFIRMED | count + u16 split confirmed; seat guard. |
| `counted_waiting_rows_read_the_record_and_state_only_on_value_one` | EV_C `ev_23cfe671…` `0x55ff00`; EV_QA `0x5411a0`; QA pins `ev_97d67e06…`/`ev_a81a29b1…` | WRONG CODE | Row = member u8 + value i32 + 40-byte record; in-range value-1 row 46 B + state, member>=8 row 45 B, other 5 B; test stages all three forms. |
| `waiting_value_member_event_keeps_an_unchecked_member_byte` | EV_C `ev_23cfe671…` `0x560a00` | CONFIRMED | no member range guard. |
| `skill_lists_round_trip_their_counted_ids_and_seat_value` | EV_C `ev_23cfe671…` `0x5602a0`/`0x560600` | CONFIRMED | u32 count/ids/value + u8 member confirmed. |
| `key_mode_descriptor_3001_round_trips_the_pinned_body_shape` | EV_A `ev_d2fdd795…` `0x55ca00` | CONFIRMED | two strings + five bytes + u16 confirmed. |
| `key_mode_descriptor_3001_rejects_a_truncated_flag_word` | EV_A `ev_d2fdd795…` | CONFIRMED | seam strict u16 guard. |
| `key_mode_descriptor_3001_rejects_trailing_bytes` | EV_A `ev_d2fdd795…` | CONFIRMED | seam strict width comment. |
| `key_mode_descriptor_3001_rejects_a_foreign_command` | EV_A `ev_d2fdd795…` | CONFIRMED | seam frame-id guard. |
| `join_response_3003_reads_a_result_word_before_the_room` | EV_A `ev_d2fdd795…` `0x55cad0` | CONFIRMED | i32 result first; nonzero reads no room. |
| `exit_waiting_3006_reads_one_result_word_and_tolerates_a_tail` | EV_A `ev_d2fdd795…` `0x55d700` | CONFIRMED | i32 result only. |
| `room_closed_3010_carries_bytes_the_handler_never_reads` | EV_A `ev_d2fdd795…` `0x55e2f0` | CONFIRMED | no packet read. |
| `room_disappeared_3014_carries_bytes_the_handler_never_reads` | EV_A `ev_d2fdd795…` `0x55f210` | CONFIRMED | no packet read. |
| `waiting_music_changed_4001_reads_id_difficulty_then_speed` | EV_B `ev_792c43be…` `0x55f2d0` | CONFIRMED | u16 id, u8 difficulty, u8 speed confirmed. |
| `room_music_echo_4005_reads_one_seat_byte_below_eight` | EV_B `ev_792c43be…` `0x55f3f0` | CONFIRMED | one byte + guard <8 confirmed. |
| `waiting_skill_4024_pins_counted_u32_ids_value_and_member` | EV_C `ev_23cfe671…` `0x5602a0` | CONFIRMED | u32 count/ids/value + u8 member confirmed. |
| `waiting_skill_4058_tolerates_bytes_after_the_member_byte` | EV_C `ev_23cfe671…` `0x560600` | CONFIRMED | same widths; stops after member. |

## `crates/o2jam-net/src/play.rs` (86)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `command_ids_match_song_types` | EV_H `ev_2aa8fa32…`, EV_B `ev_792c43be…`, EV_HDR | CONFIRMED | seam enum consistency comment. |
| `command_ids_match_tally_answers` | EV_C `ev_23cfe671…` | CONFIRMED | seam enum consistency comment. |
| `match_result_keeps_unknown_verdict_bytes_raw` (was `match_result_names_win_draw_lose`) | EV_C `ev_23cfe671…` `0x5411a0`; EV_QA `0x5411a0` | WRONG CODE | Raw verdict byte kept via MatchResult::Raw; renamed/rewritten. |
| `score_submission_round_trips_member_byte` | EV_C `ev_23cfe671…` `0x55fba0` | CONFIRMED | one-byte body + guard <8 confirmed. |
| `score_submission_rejects_empty_body` | EV_C `ev_23cfe671…` | CONFIRMED | seam strict one-byte guard. |
| `score_submission_rejects_trailing_bytes` | EV_C `ev_23cfe671…` | CONFIRMED | seam strict width comment. |
| `score_completed_decodes_live_capture` | EV_C `ev_23cfe671…` `0x55fbe0`/`0x5411a0`; EV_QA | CONFIRMED | 45-byte active row (5-byte gate + 40-byte record) field order confirmed. |
| `score_completed_negative_count_decodes_zero_rows` | EV_C `ev_23cfe671…` `0x55fbe0` | WRONG CODE | Negative count runs zero rows (signed JGE); renamed/rewritten. |
| `score_completed_decodes_empty_count` | EV_C `ev_23cfe671…` | CONFIRMED | count 0 + master byte confirmed. |
| `score_completed_decodes_more_than_eight_rows` | EV_C `ev_23cfe671…` | CONFIRMED | no count clamp confirmed. |
| `score_completed_reports_unfunded_count_without_capping` | EV_C `ev_23cfe671…`; EV_QA `0x5411a0` | WRONG CODE | Decoder walks rows; 9 active rows + count 100000 reports need next 5-byte row header (415/410); no cap. |
| `score_completed_rejects_truncated_row` | EV_C `ev_23cfe671…` | CONFIRMED | seam strict row plan. |
| `score_completed_rejects_trailing_bytes` | EV_C `ev_23cfe671…` | CONFIRMED | seam strict width comment. |
| `score_completed_keeps_a_raw_verdict_byte` (was `score_completed_rejects_bad_verdict`) | EV_C `ev_23cfe671…`; EV_QA `0x5411a0` | WRONG CODE | Verdict 9 decodes to MatchResult::Raw(9) and re-encodes unchanged; rewritten. |
| `score_completed_skips_inactive_and_out_of_range_rows` (was `score_completed_rejects_bad_active_flag`) | EV_C `ev_23cfe671…`; EV_QA `0x5411a0` | WRONG CODE | member<8 value!=1 consumes no record; member>=8 drains 40 bytes and commits nothing; rewritten. |
| `game_rank_update_round_trips_leader_places` | EV_C `ev_23cfe671…` `0x559a60`; EV_F `0x5414a0` | CONFIRMED | eight place bytes + writer confirmed. |
| `game_rank_update_rejects_short_body` | EV_C `ev_23cfe671…` | CONFIRMED | seam strict 8-byte guard. |
| `game_rank_update_rejects_trailing_bytes` | EV_C `ev_23cfe671…` | CONFIRMED | seam strict width comment. |
| `stat_kind_names_both_channels` | EV_H `ev_2aa8fa32…` `0x4dd460`; EV_B | CONFIRMED | kind 0/1 builder/setter branches confirmed. |
| `stat_kind_rejects_unknown_channel` | EV_B `ev_792c43be…` | CONFIRMED | seam strict enum guard. |
| `set_room_music_encodes_id_difficulty_speed` | EV_A `ev_d2fdd795…` | OPEN DEVIATION | 4000 shape Memoryer/capture; next step 4000 builder. |
| `set_room_music_rejects_speed_less_body` | EV_A `ev_d2fdd795…` | CONFIRMED | seam four-byte guard over 4001 order. |
| `set_room_arena_command_is_4002` | EV_B `ev_792c43be…`; EV_ID | CONFIRMED | opcode pairing + send-site comment. |
| `set_room_arena_encodes_stage_word` | EV_B `ev_792c43be…` `0x55f3c0` | CONFIRMED | 4-byte i32 stage word confirmed. |
| `set_room_arena_round_trips_high_word_flag` | EV_B `ev_792c43be…` | CONFIRMED | full i32 word including high flag. |
| `set_room_arena_applies_to_store` | EV_B `ev_792c43be…` | CONFIRMED | seam store helper comment. |
| `set_room_arena_rejects_short_body` | EV_B `ev_792c43be…` | CONFIRMED | seam strict 4-byte guard. |
| `set_room_arena_rejects_trailing_bytes` | EV_B `ev_792c43be…` | CONFIRMED | seam strict width comment. |
| `room_arena_echo_command_is_4003` | EV_B `ev_792c43be…` `0x55f3c0` | CONFIRMED | handler + dispatch case comment. |
| `room_arena_echo_encodes_plain_stage` | EV_B `ev_792c43be…` `0x55f3c0` | CONFIRMED | one word read/forward confirmed. |
| `room_arena_echo_round_trips_high_word_flag` | EV_B `ev_792c43be…` | CONFIRMED | full i32 word confirmed. |
| `room_arena_echo_shares_the_request_word` | EV_B `ev_792c43be…` | CONFIRMED | seam shared layout comment. |
| `room_arena_echo_applies_to_store` | EV_B `ev_792c43be…` | CONFIRMED | seam store mirror comment. |
| `room_arena_echo_rejects_short_body` | EV_B `ev_792c43be…` | CONFIRMED | seam strict 4-byte guard. |
| `room_arena_echo_rejects_trailing_bytes` | EV_B `ev_792c43be…` | CONFIRMED | seam strict width comment. |
| `room_arena_echo_rejects_foreign_frame` | EV_B `ev_792c43be…` | CONFIRMED | seam codec id guard. |
| `empty_song_requests_encode_bare_frames` | EV_H `ev_2aa8fa32…`; EV_ID | CONFIRMED | 4021/4041 builder cases empty; census comment. |
| `empty_song_requests_reject_payload` | EV_H `ev_2aa8fa32…` | CONFIRMED | seam empty-body guards. |
| `confirm_music_loaded_round_trips` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | 4012 shape Memoryer; next step 4012 send arm. |
| `confirm_music_loaded_rejects_short_body` | EV_ID `ev_ae7bfbe6…` | CONFIRMED | seam strict 5-byte guard. |
| `update_game_stats_encodes_documented_order` | EV_H `ev_2aa8fa32…` `0x4dd460` | CONFIRMED | case 0xfae order/widths confirmed. |
| `update_game_stats_round_trips_through_frame` | EV_H `ev_2aa8fa32…` | CONFIRMED | 16-byte order confirmed. |
| `update_game_stats_rejects_bad_channel` | EV_H `ev_2aa8fa32…` | CONFIRMED | seam strict enum guard. |
| `game_stats_update_decodes_peer_bar` | EV_B `ev_792c43be…` `0x55fa20` | CONFIRMED | 13-byte member/selector/value/ranks order confirmed. |
| `game_stats_update_decodes_live_capture` | EV_B `ev_792c43be…` `0x55fa20` | CONFIRMED | live 13-byte bodies match handler. |
| `game_stats_update_rejects_unknown_selector_in_the_thirteen_byte_form` (was `game_stats_update_keeps_unknown_channel_raw`) | EV_B `ev_792c43be…`; EV_QA `0x55fa20` | WRONG CODE | Unknown selector rejects the 13-byte form; pins 11-byte RankExchange; session/connect route by selector. |
| `game_stats_update_rejects_member_slot_at_bound` (new QA guard) | EV_QA `ev_d1cd9c25…` `0x55fa20`; QA pin `ev_47a06c90…` | WRONG CODE | Member >= 8 rejects before value/ranks; member 7 decodes. |
| `game_stats_update_rejects_short_body` | EV_B `ev_792c43be…` | CONFIRMED | seam strict 13-byte guard. |
| `rank_exchange_round_trips_the_pinned_handler_body` | EV_B `ev_792c43be…` `0x55fa20` | CONFIRMED | 11-byte form + live chain comment. |
| `tier0_rank_exchange_rejects_a_handled_selector_without_its_value_word` | EV_B `ev_792c43be…` `0x55fa20` | CONFIRMED | handled selector needs extra 2-byte value. |
| `rank_exchange_rejects_member_slot_outside_the_seat_table` | EV_B `ev_792c43be…` | CONFIRMED | member guard <8; live chain comment. |
| `rank_exchange_rejects_short_body` | EV_B `ev_792c43be…` | CONFIRMED | seam width guard; live chain comment. |
| `rank_exchange_rejects_trailing_bytes` | EV_B `ev_792c43be…` | CONFIRMED | seam width guard; live chain comment. |
| `rank_exchange_keeps_an_unhandled_rank_word_raw` | EV_B `ev_792c43be…` | CONFIRMED | selector other than 0/1 reads no value. |
| `stat_ticks_name_their_channel` | EV_H `ev_2aa8fa32…` | CONFIRMED | 4014 builder branches 0/1. |
| `stats_channel_types_the_peer_mirror_write` | EV_B `ev_792c43be…` | CONFIRMED | selector 0/1 value setter confirmed. |
| `stats_channel_stays_empty_on_unknown_kind` | EV_B `ev_792c43be…` | CONFIRMED | no setter for selector other than 0/1. |
| `submit_score_encodes_documented_order` | EV_H `ev_2aa8fa32…` `0x4dd460` | CONFIRMED | case 0xfb0 24-byte order confirmed. |
| `submit_score_round_trips_through_frame` | EV_H `ev_2aa8fa32…` | CONFIRMED | 24-byte order confirmed. |
| `submit_score_rejects_trailing_bytes` | EV_H `ev_2aa8fa32…` | CONFIRMED | seam strict 24-byte guard. |
| `submit_life_byte_truncates_the_scaled_word` | EV_H `ev_2aa8fa32…`; EV_LIFE, EV_FISTP, EV_FNSTCW, EV_FLDCW | CONFIRMED | x87 control word OR 0x0c00 sets truncation. |
| `sync_member_music_state_round_trips` | EV_D `ev_dbceb0c0…` | OPEN DEVIATION | 4036 send arm not read; next step locate. |
| `update_music_state_carries_one_state_byte` | EV_H `ev_2aa8fa32…` `0x4be690` | OPEN DEVIATION | states 0/1/2 pinned; state 4 writer open; next step find it. |
| `music_state_for_installed_follows_the_exe_two_way_answer` | EV_H `ev_2aa8fa32…` `0x4be690` | OPEN DEVIATION | exe uses room/table flags; next step map bit 8 to file presence. |
| `sync_member_music_state_event_reads_member_then_state` | EV_D `ev_dbceb0c0…` `0x559990` | CONFIRMED | member then state byte confirmed. |
| `acquire_music_counts_member_state_pairs` | EV_D `ev_dbceb0c0…` `0x5598b0` | CONFIRMED | u8 count + pairs confirmed. |
| `acquire_music_request_carries_no_body` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | gate send site 0xb23d2 not re-read; next step REA read. |
| `waiting_music_changed_reads_id_then_difficulty_then_speed` | EV_B `ev_792c43be…` `0x55f2d0` | CONFIRMED | u16/u8/u8 order confirmed. |
| `download_progress_changed_reads_percentage_then_member` | EV_D `ev_dbceb0c0…` `0x559a10` | CONFIRMED | percentage then member confirmed. |
| `sync_music_download_carries_the_song_id` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | 5012 send site open; next step promote-leg send. |
| `music_list_answer_round_trips` | EV_D `ev_dbceb0c0…` `0x5593b0` | CONFIRMED | u16 count + 8-byte rows + flag confirmed. |
| `music_list_answer_reads_count_then_flag` | EV_D `ev_dbceb0c0…` | CONFIRMED | count/rows/flag order confirmed. |
| `music_list_answer_reads_the_count_as_unsigned_u16` | EV_D `ev_dbceb0c0…` `0x5593b0` | WRONG CODE | Unsigned u16 count; rewritten from negative-reject. |
| `music_list_answer_rejects_truncated_row` | EV_D `ev_dbceb0c0…` | CONFIRMED | seam strict row plan. |
| `set_download_progress_encodes_progress_first` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | 4038 send arm not read; next step locate. |
| `set_room_team_round_trips_team_byte` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | 4004 builder width open; next step 0xfa4 builder dossier. |
| `set_room_team_rejects_wide_team` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | guard over open 4004 width; next step builder dossier. |
| `room_team_changed_round_trips_slot_and_key` | EV_B `ev_792c43be…` `0x55f470` | CONFIRMED | u8 slot + i32 key confirmed. |
| `room_team_changed_rejects_wide_slot` | EV_B `ev_792c43be…` | CONFIRMED | guard <8; codec rejects wide slots. |
| `ready_sends_an_empty_body` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | 4008 send sites not re-read; next step file 0xacebe. |
| `ready_rejects_payload` | EV_ID `ev_ae7bfbe6…` | CONFIRMED | seam empty-body guard. |
| `member_ready_state_changed_encodes_member_then_flag` | EV_B `ev_792c43be…` `0x55f5b0`; EV_F `0x540d70` | CONFIRMED | member then ready byte confirmed. |
| `member_ready_state_changed_decodes_cleared_flag` | EV_B, EV_F | CONFIRMED | zero clears ready byte. |
| `member_ready_state_changed_rejects_short_body` | EV_B `ev_792c43be…` | CONFIRMED | seam strict 2-byte guard. |
| `member_ready_state_changed_rejects_trailing_bytes` | EV_B `ev_792c43be…` | CONFIRMED | seam strict width comment. |
| `member_ready_state_changed_rejects_wide_member` | EV_B `ev_792c43be…` | CONFIRMED | control forwards only <8; codec rejects. |
| `member_ready_state_changed_rejects_bad_flag` | EV_F `ev_85b5c26e…` `0x540d70` | CONFIRMED | seam strict bool policy; exe stores raw. |

## `crates/o2jam-net/src/relay/commands.rs` (108)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `resolves_all_relay_command_ids` | EV_G `ev_e86933e5…` | OPEN DEVIATION | 1..7 ctors pinned; 10/11 ctor not found; next step locate. |
| `relay_command_ids_round_trip` | EV_G `ev_e86933e5…` | OPEN DEVIATION | 10/11 unverified; next step ctors. |
| `member_role_names_all_seats` | EV_G `ev_e86933e5…` | OPEN DEVIATION | role u16 pinned; 0..3 labels Memoryer; next step branch read. |
| `member_role_rejects_unknown_seat` | EV_G `ev_e86933e5…` | CONFIRMED | seam strict enum guard. |
| `peer_connected_encodes_session_keys` | EV_G `0x58e100`; EV_K `0x58d1c0` | OPEN DEVIATION | 32-byte widths pinned; routing interior Memoryer; next step serializer. |
| `peer_connected_rejects_short_body` | EV_G `ev_e86933e5…` | CONFIRMED | seam strict 32-byte guard. |
| `peer_confirm_encodes_both_endpoints` | EV_G `0x58ca60`; EV_K `0x58d1c0`/`0x58d200` | OPEN DEVIATION | 48-byte widths pinned; routing interior/endpoint names Memoryer; next step serializer. |
| `peer_endpoint_assigned_encodes_public_endpoint` | EV_G `0x58e1e0` | OPEN DEVIATION | 32-byte widths pinned; routing interior Memoryer; next step serializer. |
| `relay_ping_encodes_start_and_tick` | EV_G `0x58cc50`; EV_K `0x58d240` | OPEN DEVIATION | 32-byte widths pinned; routing interior Memoryer; next step serializer. |
| `relay_stats_encodes_full_tally` | EV_G `0x4ea4e0`; EV_K `0x58d1c0` | OPEN DEVIATION | 62-byte field widths/order pinned; routing interior Memoryer; next step serializer. |
| `relay_stats_round_trips_through_frame` | EV_G `0x4ea4e0` | CONFIRMED | 62-byte round trip; seam. |
| `relay_stats_rejects_unknown_role` | EV_G `ev_e86933e5…` | CONFIRMED | seam strict enum guard. |
| `relay_stats_rejects_trailing_bytes` | EV_G `ev_e86933e5…` | CONFIRMED | seam strict 62-byte guard. |
| `relay_op5_tcp_frame_pins_shared_header_shape` | EV_G `0x4ea4e0`; EV_HDR, EV_J | CONFIRMED | 66-byte frame header shape confirmed. |
| `relay_op5_tally_is_not_a_gateway_4014_echo` | EV_G `0x4ea4e0`; EV_H `0x4dd460` | CONFIRMED | 62 vs 20 byte sizes confirmed. |
| `hardcoded_relay_ports_are_the_udp_pair_only` | EV_L `0x58c6c0`/`0x593650` | CONFIRMED | ports 0x998f/0x9990 + adjunct 7788 confirmed. |
| `combo_broken_encodes_miss_pack` | EV_G `0x56dfe0` | OPEN DEVIATION | 30-byte widths/offsets pinned; routing interior Memoryer; next step serializer. |
| `combo_started_encodes_cool_pack` | EV_G `0x56e080` | OPEN DEVIATION | 30-byte widths/offsets pinned; routing interior Memoryer; next step serializer. |
| `combo_packs_reject_bad_autoplay_flag` | EV_I `0x56ddf0`; EV_G | CONFIRMED | seam strict 0/1 autoplay guard. |
| `combo_packs_reject_short_body` | EV_G `ev_e86933e5…` | CONFIRMED | seam strict 30-byte guard. |
| `combo_code_zero_sits_at_body_offset_0` | EV_G `ev_e86933e5…` | OPEN DEVIATION | routing code interior Memoryer; next step serializer. |
| `combo_autoplay_one_sits_at_body_offset_24` | EV_G `0x56dfe0`/`0x56e080` | CONFIRMED | u32 autoplay at body offset 24 confirmed. |
| `combo_role_sits_at_body_offset_28` | EV_G | CONFIRMED | u16 role at body offset 28 confirmed. |
| `combo_packs_reject_unknown_role` | EV_G | CONFIRMED | seam strict enum guard. |
| `create_session_encodes_key_pairs` | EV_G `ev_e86933e5…` | OPEN DEVIATION | op10 ctor not found; next step locate. |
| `delete_session_round_trips_empty_members` | EV_G `ev_e86933e5…` | OPEN DEVIATION | op11 ctor not found; next step locate. |
| `session_lists_reject_truncated_pair` | EV_G `ev_e86933e5…` | OPEN DEVIATION | strict pair guard over untraced op10/11; next step ctors. |
| `relay_frames_reject_foreign_command` | EV_G `ev_e86933e5…` | CONFIRMED | seam frame-id guard. |
| `role_sits_at_body_offset_24` | EV_G `0x4ea4e0` | CONFIRMED | op5 u16 role offset confirmed. |
| `cool_sits_at_body_offset_26` | EV_G `0x4ea4e0` | CONFIRMED | op5 u16 offset confirmed. |
| `good_sits_at_body_offset_28` | EV_G `0x4ea4e0` | CONFIRMED | op5 u16 offset confirmed. |
| `bad_sits_at_body_offset_30` | EV_G `0x4ea4e0` | CONFIRMED | op5 u16 offset confirmed. |
| `miss_sits_at_body_offset_32` | EV_G `0x4ea4e0` | CONFIRMED | op5 u16 offset confirmed. |
| `combo_sits_at_body_offset_34` | EV_G `0x4ea4e0` | CONFIRMED | op5 u16 offset confirmed. |
| `max_combo_sits_at_body_offset_36` | EV_G `0x4ea4e0` | CONFIRMED | op5 u16 offset confirmed. |
| `jam_combo_sits_at_body_offset_38` | EV_G `0x4ea4e0` | CONFIRMED | op5 u16 offset confirmed. |
| `total_jam_combo_sits_at_body_offset_40` | EV_G `0x4ea4e0` | CONFIRMED | op5 u16 offset confirmed. |
| `long_note_combo_sits_at_body_offset_42` | EV_G `0x4ea4e0` | CONFIRMED | op5 u16 offset confirmed. |
| `long_note_score_sits_at_body_offset_44` | EV_G `0x4ea4e0` | CONFIRMED | op5 u32 offset confirmed. |
| `life_sits_at_body_offset_48` | EV_G `0x4ea4e0` | CONFIRMED | op5 u16 offset confirmed. |
| `pill_buildup_sits_at_body_offset_50` | EV_G `0x4ea4e0` | CONFIRMED | op5 u32 offset confirmed. |
| `pill_count_sits_at_body_offset_54` | EV_G `0x4ea4e0` | CONFIRMED | op5 u32 offset confirmed. |
| `score_sits_at_body_offset_58` | EV_G `0x4ea4e0` | CONFIRMED | op5 u32 offset confirmed. |
| `relay_earn_stat_words_match_the_exe_setter_layout_tier_0` | EV_G; EV_L `0x58e2d0`; EV_K `0x4ea3e0` | CONFIRMED | body offsets pinned by ctor; earn arm/parser anchors noted. |
| `room_state_maps_all_lifecycle_codes` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | Memoryer names; next step exe room-list consumer. |
| `difficulty_maps_all_chart_codes` | EV_ID | OPEN DEVIATION | Memoryer names; next step chart-select consumer. |
| `game_speed_maps_all_scroll_codes` | EV_ID | OPEN DEVIATION | Memoryer names; next step speed consumer. |
| `punch_report_frames_exact_uhp_bytes` | EV_QA `0x58d580` `0x58d8a1`/`0x58d8ac`; EV_4046 bytes; EV_E `0x563d90`; EV_H | CONFIRMED | 4046 frame `04 00 CE 0F` empty body pinned; test assertion correct. |
| `punch_and_confirm_round_trip_empty` | EV_E `ev_7bfcb2ac…`; EV_H `ev_2aa8fa32…` | CONFIRMED | empty-body handlers/ builder confirmed; seam round trip. |
| `punch_and_confirm_reject_payload` | EV_E, EV_H | CONFIRMED | seam strict empty-body guards. |
| `punch_report_rejects_confirm_command` | EV_E `0x563d50` | CONFIRMED | seam frame-id guard. |
| `confirm_relay_rejects_shaped_bodies` | EV_H case 0xfd7 | CONFIRMED | seam empty 4055 decoder. |
| `live_requests_frame_exact_empty_bytes` | EV_ID `ev_ae7bfbe6…` | OPEN DEVIATION | 4042/4044 send arms not read; next step locate. |
| `live_requests_round_trip_empty` | EV_ID | CONFIRMED | seam empty round trip. |
| `live_requests_reject_payload` | EV_ID | CONFIRMED | seam strict empty guard. |
| `live_requests_reject_foreign_command` | EV_E `ev_7bfcb2ac…` | CONFIRMED | seam frame-id guard. |
| `p2p_list_encodes_two_peers` | EV_L `ev_785b765b…` `0x58cf50` | CONFIRMED | count/member/two 6-byte endpoints confirmed. |
| `p2p_list_round_trips_through_frame` | EV_L `0x58cf50` | CONFIRMED | peer row shape confirmed. |
| `p2p_list_decodes_empty_count` | EV_L `0x58cf50` | CONFIRMED | zero count loop confirmed. |
| `p2p_list_negative_count_decodes_empty` | EV_L `0x58cf50` | CONFIRMED | signed loop bound 0x18cfb7 yields zero peers. |
| `p2p_list_rejects_truncated_peer` | EV_L `ev_785b765b…` | CONFIRMED | seam strict 16-byte row plan. |
| `p2p_list_rejects_trailing_bytes` | EV_L `ev_785b765b…` | CONFIRMED | seam strict width policy. |
| `p2p_list_rejects_foreign_command` | EV_L `ev_785b765b…` | CONFIRMED | seam frame-id guard. |
| `p2p_fields_sit_at_expected_offsets` | EV_L `0x58cf50` | CONFIRMED | per-peer offsets confirmed. |
| `live_state_inactive_members_exact_bytes` | EV_E `ev_7bfcb2ac…` `0x559b50` | CONFIRMED | header + 8 active bytes confirmed. |
| `live_state_header_fields_sit_at_expected_offsets` | EV_E `0x559b50` | CONFIRMED | header order confirmed. |
| `live_state_active_member_exact_bytes` | EV_E `0x559b50`; EV_F | CONFIRMED | active member field order confirmed; live-extra value open noted. |
| `live_state_active_member_round_trips` | EV_E; EV_F | CONFIRMED | active member order confirmed. |
| `seat_bytes_follow_gem_in_wire_order` | EV_F `0x540cc0`/`0x540d40`/`0x540d70`/`0x541480` | CONFIRMED | gem/team/ready/music order confirmed. |
| `trailing_flag_is_room_master_not_administrator` | EV_F `0x541670`/`0x541690`/`0x540d20`/`0x541560`; EV_K `0x540d90` | CONFIRMED | trailing bytes order confirmed. |
| `two_consecutive_active_members_stay_aligned` | EV_E `0x559b50` | CONFIRMED | active-slot gate confirmed; seam round trip. |
| `live_state_non_one_active_byte_means_inactive` | EV_E `0x559b50` | CONFIRMED | only active == 1 reads tail confirmed. |
| `live_state_rejects_member_id_at_slot_bound` | EV_E `0x559b50` | CONFIRMED | exe skips >=8; seam rejection. |
| `live_state_rejects_short_header` | EV_E `ev_7bfcb2ac…` | CONFIRMED | seam strict header guard. |
| `live_state_rejects_trailing_bytes` | EV_E `ev_7bfcb2ac…` | CONFIRMED | seam strict width policy. |
| `live_state_negative_music_count_decodes_empty` | EV_F `0x540db0` | CONFIRMED | signed loop yields zero songs. |
| `live_state_rejects_foreign_command` | EV_E `0x559b50` | CONFIRMED | seam frame-id guard. |
| `slot_table_matches_exe_base_and_stride` | EV_E; EV_F | CONFIRMED | base 0x77ee90, stride 0x2190 confirmed. |
| `identity_fields_sit_at_low_offsets` | EV_F; EV_K `0x53fe50` | CONFIRMED | +4/+5/+0x20/+0x28/+0x2c confirmed. |
| `seat_bytes_sit_at_expected_offsets` | EV_F | CONFIRMED | +0x31/+0x32/+0x217c confirmed. |
| `match_index_follows_music_state_with_unset_sentinel` | EV_F `0x5414a0` | CONFIRMED | +0x217d writer confirmed; sentinel 0xFF noted old pin. |
| `equipment_words_sit_at_high_table` | EV_F `0x540e40`; EV_EQUIP `0x64ca38`; QA pin `ev_61db61bd…`/`ev_40c6d8cf…` | WRONG TEST | Pins offsets 0x2038/0x2040 and literal 16-entry table; stages 17 dwords at literal offsets and reads back. |
| `music_ids_follow_their_count_word` | EV_F `0x540db0` | CONFIRMED | count +0x34, ids +0x38 confirmed. |
| `trailing_state_orders_cash_then_flags_then_streak` | EV_F | CONFIRMED | offsets/order confirmed. |
| `win_streak_ends_exactly_at_slot_end` | EV_F `0x541560` | CONFIRMED | +0x218c i32 ends at 0x2190. |
| `slot_group_word_sits_before_streak` | EV_F `0x541520` | CONFIRMED | +0x2186 setter confirmed. |
| `slot_zero_marks_group_one_and_ready` | EV_E `0x559b50` | CONFIRMED | slot 0 marks (1,true). |
| `slot_three_marks_group_two_and_not_ready` | EV_E | CONFIRMED | slot 3 marks (2,false). |
| `other_slots_mark_group_three_and_ready` | EV_E | CONFIRMED | other slots (3,true). |
| `slot_address_steps_by_stride_per_slot` | EV_E; EV_F | CONFIRMED | seam address math. |
| `match_index_address_steps_by_stride_per_slot` | EV_E | CONFIRMED | seam address math. |
| `slot_address_rejects_slot_at_bound` | EV_E | CONFIRMED | seam bound guard. |
| `slot_address_rejects_offset_beyond_slot` | EV_E | CONFIRMED | seam offset guard. |
| `sibling_commands_bind_room_dispatcher_ids` | EV_A `0x55cad0`; EV_D `0x560160` | CONFIRMED | 3003/3007 ids confirmed. |
| `extra_dword_sits_after_live_extra` | EV_F `ev_85b5c26e…` | CONFIRMED | +0x2134 neighbor offsets noted; docs pin. |
| `extra_dword_address_steps_by_stride` | EV_E | CONFIRMED | seam address math. |
| `gender_byte_selects_the_paired_control_id` | EV_F `0x540c90`; EV_K `0x53fe50` | CONFIRMED | 0 -> 0x24, nonzero -> 0x23 confirmed. |
| `wire_team_byte_lands_with_the_exe_increment` | EV_F `0x540d40` | CONFIRMED | stored byte incremented by 1 confirmed. |
| `equipment_default_control_ids_follow_the_channel_id` | EV_F `0x540e40` | CONFIRMED | 0x2fd/0x2fe vs other sets confirmed. |
| `premium_time_rows_and_description_lines_keep_their_format` | EV_K `0x55a9a0` | CONFIRMED | count u32, rows u16+5 bytes, ink 2 confirmed. |
| `premium_rows_format_the_pinned_2026_bits` | EV_K `0x55a9a0`; EV_2026 | WRONG CODE | 0x20 and 0x800 both premium branch (2/5 lines); function/test fixed. |
| `playing_gate_4052_ignores_empty_and_padded_bodies` | EV_E `0x563d10` | CONFIRMED | no body read; event (0x12,4052,0,0). |
| `playing_forward_4054_stays_distinct_from_the_4052_gate_event` | EV_E `0x563d10`/`0x563d30` | CONFIRMED | two events distinct; no body read. |
| `relay_confirm_4056_echo_ignores_empty_and_padded_bodies` | EV_E `0x563d50` | CONFIRMED | no body read; event (0x12,4056,0,0). |
| `playing_speed_4050_stages_both_byte_writes_and_drains_the_tail` | EV_E `0x563fe0`; EV_F `0x541580` | CONFIRMED | two bytes + 4-byte tail read confirmed. |
| `latency_probe_4048_writes_five_words_in_exe_order` | EV_H `0x4dd460` case 0xfd0 | CONFIRMED | five dwords in exe order confirmed. |
| `latency_answer_4049_reads_exactly_five_words` | EV_E `0x563db0`; EV_L `0x586470` | CONFIRMED | 20-byte read confirmed. |
| `p2p_list_4045_two_peers_carry_member_and_both_six_byte_endpoints` | EV_E `0x563d70`; EV_L `0x58cf50` | CONFIRMED | signed count + i32 member + two 6-byte endpoints confirmed. |

## `crates/o2jam-net/src/command.rs` (18)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `resolves_known_request_ids` | EV_HDR, EV_ID | CONFIRMED | seam enum consistency comment. |
| `rejects_unknown_request_id` | EV_ID | CONFIRMED | seam reject guard comment. |
| `request_ids_round_trip` | EV_HDR, EV_ID | CONFIRMED | seam round trip comment. |
| `resolves_song_request_ids` | EV_B | CONFIRMED | seam enum consistency comment. |
| `resolves_keepalive_ids` | EV_ID | CONFIRMED | seam enum consistency comment. |
| `resolves_known_response_ids` | EV_HDR, EV_A, EV_B | CONFIRMED | seam enum consistency comment. |
| `response_ids_round_trip` | EV_HDR, EV_A | CONFIRMED | seam round trip comment. |
| `event_ids_round_trip` | EV_A, EV_C | CONFIRMED | seam round trip comment. |
| `resolves_room_ids` | EV_A | CONFIRMED | seam enum consistency comment. |
| `resolves_game_stats_update_event` | EV_B | CONFIRMED | seam 4015 enum comment. |
| `resolves_tally_answer_events` | EV_C | CONFIRMED | seam tally enum comment. |
| `resolves_music_state_family_ids` | EV_D, EV_H `0x4be690` | CONFIRMED | seam enum consistency comment. |
| `music_shop_has_no_visitor_request_in_the_shop_family` | EV_ID | OPEN DEVIATION | negative enum claim; next step fresh dispatcher decompile and 5042/5043 search. |
| `item_shop_has_no_visitor_request_in_the_shop_family` | EV_ID | OPEN DEVIATION | negative enum claim; next step dispatcher + 5041/5044 search. |
| `resolves_the_start_gate_family_ids` | EV_B | CONFIRMED | seam enum consistency comment. |
| `resolves_ranking_ids` | EV_ID | CONFIRMED | seam enum consistency comment. |
| `resolves_character_info_id` | EV_ID | CONFIRMED | seam enum consistency comment. |
| `resolves_session_alert_ids` | EV_ID | CONFIRMED | seam enum consistency comment. |

## `crates/o2jam-net/src/frame.rs` (8)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `encodes_id_at_offset_two_little_endian` | EV_HDR `0x5a0550`; EV_I, EV_J | CONFIRMED | id offset 2 + length semantics confirmed. |
| `round_trips_empty_body` | EV_I `0x5a03e0`; EV_J | CONFIRMED | Reset size 4 + Insert append confirmed. |
| `rejects_truncated_header` | EV_HDR | CONFIRMED | seam strict framer guard. |
| `rejects_truncated_body` | EV_HDR | CONFIRMED | seam strict framer guard. |
| `rejects_length_without_command` | EV_HDR | CONFIRMED | seam strict framer guard. |
| `rejects_trailing_bytes` | EV_HDR | CONFIRMED | seam strict narrow decoder. |
| `splitter_holds_partial_frame` | EV_I `0x5a07e0` | CONFIRMED | seam splitter; length includes header. |
| `splitter_yields_multiple_frames_in_one_feed` | EV_I | CONFIRMED | seam splitter; length includes header. |

## `crates/o2jam-net/src/reader.rs` (9)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `reads_little_endian_scalars_in_order` | EV_HDR `0x555d20` | CONFIRMED | seam LE cursor comment. |
| `truncated_take_reports_need_and_have` | EV_HDR | CONFIRMED | seam port bounds check. |
| `flag_rejects_bytes_other_than_zero_or_one` | EV_HDR | CONFIRMED | seam strict flag policy. |
| `int_flag_rejects_words_other_than_zero_or_one` | EV_HDR | CONFIRMED | seam strict flag policy. |
| `short_flag_reads_zero_and_one_words` | EV_A | CONFIRMED | seam i16 bool reader. |
| `short_flag_rejects_words_other_than_zero_or_one` | EV_A | CONFIRMED | seam strict i16 bool policy. |
| `count_rejects_negative_prefix` | EV_HDR | CONFIRMED | seam strict count policy. |
| `finish_rejects_trailing_bytes` | EV_HDR | CONFIRMED | seam strict width policy. |
| `title_uses_room_title_cap` | EV_HDR | CONFIRMED | seam; cap Memoryer, exe uncapped noted. |

## `crates/o2jam-net/src/inflate.rs` (7)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `adler32_matches_reference_value` | EV_G | CONFIRMED | seam own RFC1950 helper. |
| `stored_encoder_emits_byte_aligned_blocks` | EV_G | CONFIRMED | seam Python zlib vector. |
| `stored_encoder_handles_empty_input` | EV_G | CONFIRMED | seam empty encoder. |
| `stored_decoder_rejects_complement_mismatch` | EV_G | CONFIRMED | seam inflate guard. |
| `decoder_rejects_bad_header_check_bits` | EV_G | CONFIRMED | seam zlib header guard. |
| `decoder_rejects_checksum_mismatch` | EV_G | CONFIRMED | seam checksum guard. |
| `decoder_rejects_truncated_stream` | EV_G | CONFIRMED | seam truncation guard. |

## `crates/o2jam-net/src/strings.rs` (10)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `encodes_ascii_with_terminator` | EV_J `0x555e30` | CONFIRMED | strlen+1 writer matches NUL terminator. |
| `encodes_multibyte_unchanged` | EV_J | CONFIRMED | seam UTF-8 bytes over exe writer. |
| `truncates_content_including_terminator` | EV_J | OPEN DEVIATION | Memoryer cap; exe uncapped; next step edit control limit. |
| `truncates_long_content_to_cap` | EV_J | OPEN DEVIATION | Memoryer title cap; next step edit limit. |
| `truncates_multibyte_on_char_boundaries` | EV_J | OPEN DEVIATION | UTF-8 boundary policy; next step CP949/UTF-8 conversion. |
| `decodes_through_terminator_and_reports_consumed` | EV_HDR `0x555ea0` | CONFIRMED | strlen+1 read confirmed. |
| `decodes_empty_body_as_empty` | EV_HDR | CONFIRMED | seam empty-buffer tolerance. |
| `decodes_cap_filling_body_without_terminator` | EV_HDR | CONFIRMED | seam cap-fill tolerance; exe stops at NUL. |
| `rejects_non_utf8_bytes` | EV_HDR | OPEN DEVIATION | UTF-8 strict; exe copies raw; next step non-ASCII capture/read. |
| `round_trips_client_id_shape` | EV_J | CONFIRMED | seam round trip; exe client-id constant note. |

## `crates/o2jam-net/src/connect_report.rs` (3)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `full_report_renders_the_golden_text` | EV_ID | CONFIRMED | seam CLI formatting. |
| `minimal_report_renders_the_golden_text` | EV_ID | CONFIRMED | seam CLI formatting. |
| `quiet_room_covers_the_fallback_lines` | EV_ID | CONFIRMED | seam CLI fallback lines. |

## `crates/o2jam-net/src/auth_parameters.rs` (4)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `launch_blob_yields_the_exe_account_fields_for_the_1000_frame` | EV_K `0x651400`; EV_ID | OPEN DEVIATION | blob parser not static; live tap only; next step exe argv/RSA parser. |
| `minted_account_blob_decodes_identity_when_cipher_yields_invalid_utf8` | EV_ID | CONFIRMED | seam lossy decode comment. |
| `minted_test_account_argv_round_trips_all_nineteen_fields` | EV_ID | CONFIRMED | seam pure codec comment. |
| `launch_blob_round_trips_through_rsa_cipher_and_carries_nineteen_fields` | EV_ID | CONFIRMED | seam pure codec/math comment. |

## `crates/o2jam-net/src/gateway_flows.rs` (1)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `every_named_flow_round_trips_through_the_scripted_gateway` | EV_HDR, EV_I, EV_A, EV_D, EV_B | CONFIRMED | tier-2 scripted-gateway comment with anchors. |

## `crates/o2jam-net/src/relay/routing.rs` (3)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `adjunct_host_matches_documented_address` | EV_L `0x593650` | CONFIRMED | `.52` string call confirmed. |
| `adjunct_host_shares_relay_subnet_but_not_pool` | EV_L `0x58c6c0` | CONFIRMED | selector pool confirmed. |
| `adjunct_setup_number_matches_exe_immediate` | EV_L `0x593650` | CONFIRMED | 0x1e6c store confirmed; role open noted. |

## `crates/o2jam-net/src/relay/udp.rs` (12)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `relay_udp_ports_match_exe_selector_immediates` | EV_L `0x58c6c0` | CONFIRMED | 0x998f/0x9990 leaf stores confirmed. |
| `udp_packet_type_names_all_types` | EV_L | OPEN DEVIATION | Memoryer UDP types; next step exe UDP recv file 0x1b19cd. |
| `udp_packet_type_rejects_unknown_type` | EV_L | OPEN DEVIATION | Memoryer type set; next step exe UDP recv. |
| `ack_encodes_bare_four_bytes` | EV_L | OPEN DEVIATION | Memoryer ack shape; next step exe UDP send 0x1b1ad2. |
| `ack_decodes_without_zlib` | EV_L | OPEN DEVIATION | Memoryer ack decode; next step exe UDP recv. |
| `datagram_decodes_fixed_huffman_block` | EV_L | OPEN DEVIATION | Memoryer envelope; Python zlib vector; next step exe UDP recv. |
| `datagram_decodes_stored_block` | EV_L | OPEN DEVIATION | Memoryer envelope; next step exe UDP recv. |
| `datagram_decodes_dynamic_huffman_block` | EV_L | OPEN DEVIATION | Memoryer envelope; next step exe UDP recv. |
| `datagram_round_trips_through_stored_encoder` | EV_L | OPEN DEVIATION | Memoryer envelope; next step exe UDP send/recv. |
| `datagram_rejects_length_prefix_mismatch` | EV_L | OPEN DEVIATION | strict over Memoryer shape; next step exe UDP recv. |
| `datagram_rejects_bad_checksum` | EV_L | OPEN DEVIATION | own zlib check; next step exe UDP recv. |
| `datagram_rejects_tiny_input` | EV_L | OPEN DEVIATION | own short guard; next step exe UDP recv. |

## `crates/o2jam-net/src/client.rs` (7)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `delivers_server_frame_to_blocking_reader` | EV_HDR, EV_I | CONFIRMED | seam transport comment. |
| `round_trips_client_ping_through_loopback_server` | EV_HDR | CONFIRMED | seam loopback comment. |
| `reports_peer_close_instead_of_blocking_forever` | EV_HDR | CONFIRMED | seam transport close comment. |
| `exchange_returns_empty_channel_list_for_list_request` | EV_HDR | CONFIRMED | seam scripted exchange comment. |
| `await_response_skips_keepalive_ping_before_answer` | EV_HDR | CONFIRMED | seam keepalive skip comment. |
| `await_response_rejects_wrong_command_id` | EV_HDR | CONFIRMED | seam response-id check comment. |
| `surfaces_malformed_length_from_server` | EV_HDR, EV_I | CONFIRMED | seam framer error comment. |

## `crates/o2jam-net/src/rows.rs` (18)

| test | exe site + evidence ids | verdict | change note |
|---|---|---|---|
| `decodes_rows_in_wire_order` (reject_negative_exact) | EV_HDR `0x559ff0` | CONFIRMED | seam strict 1003 plan comment. |
| `negative_count_is_invalid_field` (reject_negative_exact) | EV_HDR | CONFIRMED | seam strict policy; exe signed loop noted. |
| `short_body_reports_full_row_need` (reject_negative_exact) | EV_HDR | CONFIRMED | seam truncation plan comment. |
| `head_only_reports_min_len` | EV_HDR | CONFIRMED | seam min guard comment. |
| `extra_byte_is_trailing` (reject_negative_exact) | EV_HDR | CONFIRMED | seam trailing policy comment. |
| `row_error_propagates` | EV_HDR | CONFIRMED | seam error propagation comment. |
| `huge_count_reports_full_row_need` | EV_C | CONFIRMED | seam checked length comment. |
| `absurd_row_len_overflows_to_invalid_field` | EV_ID | CONFIRMED | seam overflow guard comment. |
| `decodes_rows_and_allows_continuation_bytes` | EV_D `0x5593b0` | CONFIRMED | seam 4031 helper comment. |
| `max_u16_count_reports_full_need` | EV_D `0x5593b0` | WRONG CODE | Renamed from `negative_count_is_invalid_field` after unsigned u16 count fix. |
| `missing_tail_byte_reports_full_need` | EV_D | CONFIRMED | seam 4031 tail guard comment. |
| `truncated_rows_report_full_need` | EV_D | CONFIRMED | seam 4031 truncation shape comment. |
| `negative_count_decodes_zero_rows` | EV_L `0x58cf50` | CONFIRMED | 4045 signed loop comment. |
| `zero_count_decodes_empty` | EV_L | CONFIRMED | seam empty list comment. |
| `decodes_rows_in_wire_order` (zero_on_negative_exact) | EV_L | CONFIRMED | seam row order comment. |
| `extra_byte_is_trailing` (zero_on_negative_exact) | EV_L | CONFIRMED | seam trailing policy comment. |
| `overflowing_count_is_invalid_field` | EV_ID | CONFIRMED | seam overflow guard comment. |
| `short_body_reports_full_row_need` (zero_on_negative_exact) | EV_L | CONFIRMED | seam truncation plan comment. |

## OPEN deviations and next evidence steps

1. **1000 Authorize / launch blob (message.rs, auth_parameters.rs).** Field order
   is Memoryer `AuthRequest` corroborated by the 2026-11-18 live exe tap; no
   1000 builder call site statically named, and the exe blob/RSA parser was not
   located (no immediate P/Q/E/D scans hit). Next step: decompile the net-init
   builder for 1000 and the argv blob decrypt around `USER_INDEX_ID` VA
   `0x651400`.
2. **Gender spellings (message.rs).** `m`/`1`/`f`/`0` is Memoryer
   `AuthGenderCodec`; exe tap only shows `"1"` sent. Next step: locate exe
   gender decode/encode site.
3. **1004 ChannelLogin body (message.rs).** Exe channel-entry arm sends opcode
   `0x3ec` with the channel word (EV_K `0x475260`); gateway-id field/builder and
   the `0x48e280` raw-id claim need fresh reads. Next step: decompile the 0x3ec
   packet builder and `FUN_0048e280`.
4. **1005/1001 nullable-body tolerance (message.rs).** `ChannelLoginResponse`
   4-byte success and `AuthResponse` 4-byte success are Memoryer nullable-field
   tolerances; exe handlers read second pass words/fields. Next step: capture a
   4-byte success body from the live gateway and name the pass-info fields.
5. **1008 SessionKeys (message.rs).** 51-byte layout Memoryer-only; no 1008
   handler in the 82-id receive census. Next step: locate the 1008 handler or a
   live capture.
6. **CreateRoom/strings caps (message.rs, strings.rs).** Title 21-byte and
   password 11-byte caps, UTF-8 boundary truncation, and non-UTF-8 rejection are
   port/Memoryer policies; exe writer copies raw `strlen+1` bytes. Next step:
   read the sheet edit-control length limits and CP949/UTF-8 conversion.
7. **C2S shapes with no fresh builder read (play.rs):** 4000 SetRoomMusic,
   4012 ConfirmMusicLoaded, 4036 SyncMemberMusicState, 4025 MusicState state 4
   writer, installed→Ready mapping, 4034 AcquireMusicRequest send site, 5012
   SyncMusicDownload send site, 4038 SetDownloadProgress, 4004 SetRoomTeam,
   4008 Ready send sites. Next step: decompile each send arm listed in
   `docs/net-protocol.md` §4c and `docs/music-availability.md`.
8. **Relay body layouts (relay/commands.rs).** Ops 1–7 ctors pin body widths
   and post-routing field offsets; the 24-byte routing preface interior order,
   op 10/11 bodies, and MemberRole 0..3 labels are Memoryer/docs-corroborated.
   Next step: read the routing serializer/setters, CreateSession/DeleteSession
   ctors, and the `0x77ee86` role branch sites.
9. **Relay enum tables (relay/commands.rs).** RoomState/Difficulty/GameSpeed
   value names are Memoryer-corroborated; exe consumers not read this pass.
   Next step: read the room-list/chart-select/speed consumer arms.
10. **4042/4044 live requests (relay/commands.rs).** Empty bodies in the
    census/Memoryer; send arms not read this pass. Next step: locate the
    GetLiveState/GetP2PList send builders.
11. **UDP envelope (relay/udp.rs).** Ack type values and `[u16 len][zlib]`
    envelope are Memoryer-shaped; only the relay selector ports are exe-read.
    Next step: decompile exe UDP send/recv at files `0x1b1ad2`/`0x1b19cd`.
12. **Negative enum-space shop claims (command.rs).** No 5041..5044 visitor
    opcodes in the census, but the dispatcher was not freshly decompiled this
    pass. Next step: fresh FUN_00558080 decompile + image search.
13. **Member slot sentinel/extra dword docs (relay/commands.rs).** `0xFF`
    match-index sentinel and `+0x2134` extra dword come from docs pins; fresh
    helper reads only confirmed neighbor offsets. Next step: fresh read of slot
    ctor/reset (`0x13fcc8`) and the 3003 parse site `0x15d03c`.

## Claims not independently checked this pass

- The 82-opcode receive dispatcher `FUN_00558080` switch table was not
  re-decompiled fresh; handler enter addresses came from the pinned census and
  were verified by fresh handler reads.
- `docs/relay.md` §1 relay op 10/11 bodies and the routing preface interior
  were not re-derived beyond the ctor's 24-byte opaque copy and 8-byte/4-byte
  post-routing writes.
- `MEMBER_MATCH_INDEX_UNSET = 0xFF` and `MEMBER_OFF_EXTRA_DWORD = 0x2134`
  rely on existing docs pins (fresh neighbor reads only).
- Auth blob RSA constants and argv assembly are Memoryer/external-process
  contract; exe strings at `USER_INDEX_ID`/`IEFrame` were read, but no exe
  decrypt function was located.
