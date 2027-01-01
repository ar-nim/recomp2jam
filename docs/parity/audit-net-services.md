# o2jam-net services test audit (rooms, shop, gift, myroom, wallet, character, web)

Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first). Every verdict rests on
fresh REA decompiles of this binary, not on older docs or comments.

## Fresh evidence legend (this pass)

- `EV_MY` = `ev_585f45bea3b25ab39db5a35210579fe75220fdd841dfac3ff35afc7ee12a0173`
  — `FUN_00562e40` (5014), `FUN_00563a20` (5035), `FUN_00563a60` (5037),
  `FUN_00563b20` (5039), `FUN_00562e90` (5016), `FUN_005631b0` (5026),
  `FUN_00563900` (5029).
- `EV_RD` = `ev_e430ac517e1d121cd35cbc11c3a20a516d6cdb7be0d100817971c0e558a752f5`
  — `FUN_00555d20` (raw memcpy reader, no bounds check), `FUN_00555ea0`
  (NUL string reader), `FUN_00540090` (writes +0x2c), `FUN_00540d00`
  (writes +0x2128), `FUN_00537e90` (slot lookup), `FUN_00538240` (slot
  count add, cap 999).
- `EV_WEB` = `ev_462f549791f62a631720206ec5d61dcfdfb7c350423fc32a433140f96e35293b`
  — `FUN_00495710` (room roster), `FUN_004f4bd0` (jamcard/coupon),
  `FUN_0045e010` (cash-bill hosts), `FUN_004f38b0` (item purchase
  page), `FUN_0057de00` (GET vs form POST rule).
- `EV_WEB2` = `ev_7a7291f360dbfafdeb1b9834900dde493dbfdb82a3b42b1e146f5f3cb67a9ebb`
  — `FUN_0045ea60` (bingo), `FUN_0045f190` (1:1 Q&A), `FUN_004c1b90`
  (hot time / ticket), `FUN_0057f690`/`FUN_00580d70` (page suffix test,
  flag `in_ECX + 0x1020`), `FUN_005f7310` (case-sensitive `strstr`).
- `EV_WEB3` = `ev_ec978503503cd7378ab9f33d0afc614ed484f1ab53293c673fd5190df8420e63`
  — `FUN_0057fc50` (`ReloadConnUserList`), `FUN_0057dac0` etc.
- `EV_WEB4` = `ev_47aa84489d15e245cfe5db9dd24b89947b28e772b2c668bad1ec0ecffed654e8`
  — `FUN_004c1b90` body (hot time / ticket arms).
- `EV_ROOM` = `ev_e15b03e9e9d74bb28db583db669b8049b594e1a636e7463aba7da38567dc9417`
  — `FUN_0055b710` (2003), `FUN_0055b780` (2003 row), `FUN_0055bcb0`
  (2008), `FUN_0055bdf0` (2009), `FUN_0055bec0` (2011), `FUN_0055c600`
  (2020), `FUN_0055c790` (2023), `FUN_0055c940` (2025).
- `EV_OM` = `ev_11cbb0da2636edcd08b226b7e93f4322499883141fb1a3c00b4dc4a97f153990`
  — `FUN_00526cb0` (om icon band mapper).
- `EV_JOIN` = `ev_71680f7f8e25990031f92378182dece365d1865ecd2eab04a45d955491fd0f2d`
  — `FUN_0055e120` (3009), `FUN_0055d420` (3004), `FUN_0055d700` (3006).
- `EV_JOIN2` = `ev_9916966ed2bcb1a31f78bc970432eeaca8d31a6d6776cb7b074da0258cdccfa4`
  — `FUN_0055cad0` (3003).
- `EV_MEM` = `ev_9bc86373c0994a6e9546df3bdf79dd936ad87a93671167e032b86775b3ea35df`
  — per-member field readers `0x540bd0`..`0x541690`.
- `EV_CHAT` = `ev_7282858ea262c6a79cb3e3362930768ca7bcf0269be3f8ddf99f695892ae6559`
  — `FUN_0055bfa0` (2013), `FUN_0055c020` (2014), `FUN_0055c0a0` (2016),
  `FUN_0055c190` (2018), `FUN_0055c280` (2019), `FUN_0055e740` (3012),
  `FUN_0055eca0` (3013).
- `EV_RANK2` = `ev_f89c8f05634b67c802d3305dff851c45f84527e9bfa5862e103c01c680d2529e`
  — `FUN_0055d820` (3007), `FUN_0055ca00` (3001), `FUN_0055b230` (2028),
  `FUN_0055b4d0` (2029), `FUN_0055b590` (2031), `FUN_0055b640` (2033).
- `EV_CHAR` = `ev_ce4630fe5c6cd055e52af53770bd9ff35e9cd0a5c7470ec6983c254c78946fc4`
  — `FUN_0055a350` (2001).
- `EV_GIFT` = `ev_7bef309dcd7c6e12b785c367e6241bf1a416a4bdd15e3d6e6f3ce29b488669bb`
  — `FUN_00562eb0` (5018), `FUN_00563010` (5024), `FUN_00564390` (row insert).
- `EV_5011` = `ev_80702b1302be765ed040fac29dd217c05ce44f8e2b2f6c7f10d558e614332300`
  — `FUN_00560d70` (5011): five words, 4-byte count, `0x768b58`, rows.
- `EV_SEND` = `ev_688c010732981ee475d400eaa05624b75f2ce2690f6233415ff74c2f1d69e2a3`
  — `FUN_004a4df0` send switch: 5002 (0x138a), 5004 (0x138c),
  5007 (0x138f), 5010 (0x1392), 5023 (0x139f), 5030 (0x13a6), 5038 (0x13ae).
- `EV_SEND2` = `ev_981d370961995dab1f5799eeab526b9665aedb1d630fcba495eecba5e22a9591`
  — `FUN_00491190`: 5019 (0x139b) one 4-byte word.
- `EV_SEND3` = `ev_d4985c46c8d2adf1b0fc55996a601d8a95e15f8ce9e2dab009cf2660bf928e49`
  — `FUN_0045c330`: 5032 (0x13a8) header + string.
- `EV_SEND4` = `ev_95f40b1ce7685a82bb1ff59c48cfd65d991e7118f687acf9dd5c68b3c302ed9c`
  — `FUN_004f3f00`: 5000, 5010, 5025 bare header.
- `EV_SEND5` = `ev_09431adf6a0188dd59f0d262c2b4e0452beb52beb2ca868694016ca6a76c36f9`
  — `FUN_0049d560` event 0x1398 -> `FUN_0053d320(0|2, 3)`;
  `ev_b3c36e8432414f6742aea2bfa07f10e55728e2972e52e4e267dfb32081c16462` = `FUN_0053d320`.
- `EV_SHOP` = `ev_c1c1bf4a1a3ed45ea16b5eaae5e8eacf87b684db25d888c9e3ae007e523312cc`
  — `FUN_00560a40` (5001), `FUN_00560c80` (5003), `FUN_00560cf0` (5005),
  `FUN_00563950` (5031), `FUN_005639a0` (5033).
- `EV_SHOP2` = `ev_8f43d4ca59c2b668cbe7b2690c5934134fccc006f4552404159fb250ab7dbeb3`
  — `FUN_004d3170` (music-shop body), `FUN_0053d340` (item-purchase
  body), `FUN_004f3d60` (payment exit).
- `EV_SHOP3` = `ev_5033f05d9f3b751c6ff8f559bc534af382fe4e447c097af0b0b64f0b8547d290`
  — `FUN_0045e010` tail/arg order and `FUN_0057dac0` host creator.
- `EV_SHOP4` = `ev_a1fa03f82b6b036730cd943538216a5421a4060a6313c6d9cc9a8707585ced48`
  — `FUN_00560d70` (5011 spend/read head).
- `EV_STR_*` — literal byte reads: `gameUser_list.asp`
  (`ev_05f4638f6`), `ReloadConnUserList` (`ev_20823bcd5`), `&title=`
  (`ev_64331e2b4`), `USER_INDEX_ID=` (`ev_8f850eee4`), jamcard
  (`ev_f4e49035f`), coupon (`ev_c676f9e4c`), bingo (`ev_8dda75fea`),
  qna (`ev_3e3942b53`), hot time (`ev_d69e6dbe4`), ticket
  (`ev_370837fa8`), music shop (`ev_9f11eaf2738`), Content-Type
  (`ev_66e7e947358`), `&tid/&sid/&aid` (`ev_37835f973e4`,
  `ev_d1cf14a7afd`, `ev_15958f1dcec`).

## Scope

Assigned files and raw `#[test]` counts: `rooms/mod.rs` 99,
`rooms/chat.rs` 59, `rooms/join.rs` 6, `rooms/list.rs` 28, `shop.rs`
93, `gift.rs` 34, `myroom.rs` 12, `wallet.rs` 16, `character.rs` 8,
`web_pages.rs` 6. Total **361**.

**Dead files.** `rooms/chat.rs` and `rooms/join.rs` are not compiled:
`rooms/mod.rs` declares no `mod chat;` / `mod join;` (commit 9ede3af6
copied the split files without module declarations). Their code and
tests duplicate live copies in `rooms/mod.rs`; 8 `chat.rs` test bodies
differ from the live copies. `rooms/list.rs` is compiled through
`#[path = "rooms/list.rs"] pub mod room_wire;` in `message.rs`
(28 tests run as `message::room_wire`). The dead files were deleted
right after this audit merged (the 65 dead-copy rows below are kept as
the audit record, not runnable tests).

Seam rule used in this audit: the exe reader `FUN_00555d20` is a raw
`memcpy` with no bounds check (`EV_RD`), and the handler stops after
the fields listed; so rejecting a short body or trailing bytes is our
codec's safety contract, not an exe rule. Tests that pin only that
strictness or a round-trip are marked `seam` in the code comment.

## Counts

| verdict | count |
|---|---:|
| CONFIRMED | 265 |
| WRONG CODE (fixed, pinned) | 18 |
| WRONG TEST (rewritten to exe) | 5 |
| OPEN DEVIATION | 8 |
| NOT COMPILED (dead copy, no verdict) | 65 |
| **total** | **361** |

## FIXED CODE (WRONG CODE)

1. `rooms/mod.rs` 2013/2014 (`MainRoomUserMessage`/`AdminMessage`): the
   exe reads two NUL-terminated strings (`FUN_0055bfa0`/`0x55c020`,
   `EV_CHAT`); content now encodes with its own terminator and decode
   stops at it (was raw bytes to end of body). Tests updated.
2. `rooms/mod.rs` 3012/3013 (`WaitingUserMessage`/`AdminMessage`): the
   exe reads sender string, content string, then one seat byte
   (`FUN_0055e740`/`0x55eca0`, `EV_CHAT`); content terminator added
   before the seat byte. Tests updated.
3. `rooms/mod.rs` 2029 `RankNotification`: a nonzero invalid word reads
   no further field (`FUN_0055b4d0`, `EV_RANK2`); encode/decode stop at
   the word and the test expectations follow.
4. `rooms/mod.rs` 2033 `MusicMaxScoreAnswer`: a nonzero invalid word
   reads no score word (`FUN_0055b640`, `EV_RANK2`); encode/decode fixed
   and tests rewritten.
5. `character.rs` 2001 `CharacterInfo`: a nonzero result word reads no
   more field (`FUN_0055a350`, `EV_CHAR`); decode returns the default
   struct with `invalid = true` (test extended).
6. `gift.rs` 5018 `GetGiftMessageListResponse`: a nonzero flag reads no
   count/rows (`FUN_00562eb0`, `EV_GIFT`); encode/decode fixed.
7. `gift.rs` 5024 `ClaimGiftResponse`: the verdict byte is read only on
   a zero validity word (`FUN_00563010`, `EV_GIFT`); a nonzero word
   leaves `result_code = 0`. Tests updated.
8. `wallet.rs` 5026 `SyncFreePassResponse`: result 0 reads the seven
   words, duration string and expiry word; a nonzero result reads no
   tail field (`FUN_005631b0`, `EV_MY`). The comment claiming the handler
   reads no tail bytes was false and is corrected; tests updated.
   `gateway_flows.rs` 5026 fixture given a real tail so its round trip
   stays valid under the exe shape.
9. `shop.rs` 5031 `ChangeNameResponse`: result 0 reads one
   NUL-terminated string after the word (`FUN_00563950` calls
   `FUN_00540bf0`, `EV_SHOP`); added `name: Option<String>` and updated
   the four tests.
10. `rooms/mod.rs` and `rooms/list.rs` 2003 title: `ROOM_TITLE_LEN` was
    21 (Memoryer metadata). Exe `FUN_0055b780` reads the title through
    `FUN_00555ea0` into row `+5`; the next field is at `+0x85`, so the
    slot is `0x80` bytes (`EV_ROOM`). Constant, docs and tests now use
    `0x80`; a 40-char title survives and a 200-char title truncates to 127.
11. `shop.rs` 5011 `SyncMusicPurchaseResponse`: exe `FUN_00560d70`
    (`EV_5011`) reads five wallet words, a 4-byte music-list count, then
    the cash-point word `0x768b58`, then the rows. Encoder, decoder and
    the pinned-bytes test follow that order; count is `i32`.
12. `gift.rs` 5018 count: exe `FUN_00562eb0` reads a 2-byte unsigned
    count and loops unsigned (`EV_GIFT`); encoder/decoder use `u16` and
    the negative-count guard test is replaced by an unsigned-count test.

## OPEN DEVIATIONS (next evidence step)

- `matched_join_sends_the_exe_empty_password_padding` (rooms/mod.rs) and
  `join_request_round_trips` (rooms/list.rs): the 4-zero-byte pad is
  capture-pinned (2026-11-18 A/B). The 3002 send builder behind the
  virtual send at `0x4900ce` (`ev_d57f6ad7`) is not decompiled. Next:
  decompile that builder.
- `exit_waiting_encodes_the_normal_exit_word` (rooms/mod.rs): 3005 body
  shape is live-probe pinned; no 3005 send builder located. Next: locate
  the 3005 send case.
- `max_score_request_carries_music_and_note_count` (rooms/mod.rs): 2032
  send pushes only the opcode at the cited site; the two globals' wire
  transfer is unobserved. Next: trace the `+0x64` send slot body.
- `check_gift_free_pass_*` (4 tests, gift.rs): 5040/5041 are absent from
  the 7.55 dispatch; Memoryer interop shape only.

## Unverified claims (reported, not changed)

- rooms/list.rs and rooms/mod.rs comments cite difficulty level-table
  reads at files `0x125c52`/`0x125db9`/`0x1261bd`/`0x1265ae` and the
  `RoomState` gate at files `0x92405`/`0x924b2`/`0x92568`; this pass
  fresh-verified only the state byte read (`0x5268ae`) and the speed
  icon grid (`0x526751`).
- `KeyMode`/`GameMode` labels are from `message.rs` (other lane); the
  row byte positions (`+0x8d` key mode, `+0x8e` game mode) are fresh.
- `item_purchase_form_body_groups_tid_sid_aid_and_numbers_each_kind_tier0`:
  key prefixes, per-kind counters (start at 1) and record field offsets
  are fresh from `FUN_0053d340`; the final tid/sid/aid concatenation
  order comes from the cited builder doc.

## Ledger — rooms/mod.rs (99, live)

Exe sites: `EV_ROOM` (2003/2023/2028-2033), `EV_JOIN` (3004/3009),
`EV_JOIN2` (3003), `EV_RANK2` (2028/2029/2031/2033/3007), `EV_CHAT`
(2013/2014/2016/2018/2019/3012/3013), `EV_OM` (om frames), `EV_RD`
(reader).

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| room_round_trips_through_frame | `FUN_0055b780`, EV_ROOM | CONFIRMED | module header ev added |
| room_names_all_mode_codes | `0x5268ae`, `0x526751`, EV_OM | CONFIRMED | seam enum names |
| room_state_names_each_wire_value | `0x5268ae`, EV_OM | CONFIRMED | seam enum values |
| difficulty_names_each_wire_value | `FUN_0055b780` row +0x8c, EV_ROOM | CONFIRMED | seam enum values |
| game_speed_names_each_wire_value | `0x526751`, EV_OM | CONFIRMED | seam enum values |
| game_speed_codes_round_trip | seam | CONFIRMED | enum round-trip |
| om_icon_frame_one_covers_levels_0_to_4 | `FUN_00526cb0`, EV_OM | CONFIRMED | seam mapper |
| om_icon_frame_two_starts_at_level_5 | `FUN_00526cb0`, EV_OM | CONFIRMED | seam mapper |
| om_icon_frame_three_starts_at_level_9 | `FUN_00526cb0`, EV_OM | CONFIRMED | seam mapper |
| om_icon_frame_four_starts_at_level_13 | `FUN_00526cb0`, EV_OM | CONFIRMED | seam mapper |
| title_truncates_to_cap | `FUN_0055b780`, EV_ROOM | WRONG CODE | cap changed 21 -> 0x80 (row title slot); test pins 40-char round trip and 127-char cap |
| empty_list_decodes | `FUN_0055b710`, EV_ROOM | CONFIRMED | seam codec |
| rejects_negative_room_count | `FUN_0055b710`, EV_ROOM | CONFIRMED | seam count guard |
| join_request_round_trips | seam | CONFIRMED | seam codec |
| matched_join_sends_the_exe_empty_password_padding | `0x4900ce`, `ev_d57f6ad7` | OPEN DEVIATION | comment: pad capture-pinned |
| join_names_all_results | `FUN_0055cad0`, EV_JOIN2 | CONFIRMED | seam enum |
| join_response_round_trips_with_mixed_slots | `FUN_0055cad0`, EV_JOIN2 | CONFIRMED | seam round-trip |
| join_failure_carries_no_room | `FUN_0055cad0` case -6, EV_JOIN2 | CONFIRMED | removed stale OPEN marker |
| join_response_rejects_short_body | `FUN_0055cad0`, EV_JOIN2 | CONFIRMED | seam strictness |
| rejects_bad_password_flag | `FUN_0055b780` +0x85, EV_ROOM | CONFIRMED | seam flag guard |
| user_message_matches_encore_vector | `FUN_0055e740`, EV_CHAT | WRONG CODE | content NUL terminator added to vector |
| admin_message_matches_encore_vector | `FUN_0055eca0`, EV_CHAT | WRONG CODE | content NUL terminator added to vector |
| empty_line_decodes_sender_plus_seat | `FUN_0055e740`, EV_CHAT | WRONG CODE | body 3 bytes (sender, content, seat) |
| rejects_line_without_seat_byte | `FUN_0055e740`, EV_CHAT | CONFIRMED | seam strictness |
| rejects_line_without_sender_terminator | `FUN_0055eca0`, EV_CHAT | CONFIRMED | seam strictness |
| send_carries_raw_bytes_verbatim (waiting) | seam | CONFIRMED | 3011 raw send |
| send_empty_body_is_an_empty_line (waiting) | seam | CONFIRMED | 3011 empty send |
| content_text_replaces_invalid_utf8 (waiting) | seam | CONFIRMED | lossy text helper |
| lock_encodes_index_then_action | `FUN_0055e120`, EV_JOIN | CONFIRMED | module header ev added |
| unlock_and_kick_name_their_actions | `FUN_0055e120`, EV_JOIN | CONFIRMED | action codes 0/2/3 |
| rejects_short_body (slot_update) | `FUN_0055e130`, EV_JOIN | CONFIRMED | seam strictness |
| rejects_trailing_bytes (slot_update) | `FUN_0055e141`, EV_JOIN | CONFIRMED | seam strictness |
| rejects_wide_index | `FUN_0055e153` cmp 8, EV_JOIN | CONFIRMED | seat guard < 8 |
| rejects_unknown_action | `FUN_0055e166`, EV_JOIN | CONFIRMED | action 1 drops |
| send_carries_raw_bytes_verbatim (main) | seam | CONFIRMED | 2012 raw send |
| send_empty_body_is_an_empty_line (main) | seam | CONFIRMED | 2012 empty send |
| user_message_carries_sender_plus_raw_content | `FUN_0055bfa0`, EV_CHAT | WRONG CODE | content NUL terminator added |
| admin_message_carries_sender_plus_raw_content | `FUN_0055c020`, EV_CHAT | WRONG CODE | content NUL terminator added |
| empty_line_decodes_sender_with_empty_content | `FUN_0055bfa0`, EV_CHAT | CONFIRMED | seam default |
| unterminated_sender_decodes_to_end_of_body | `FUN_00555ea0`, EV_RD | CONFIRMED | seam string rule |
| whisper_request_carries_two_terminated_strings | seam | CONFIRMED | 2017 two strings |
| unterminated_content_decodes_to_end_of_body | `FUN_00555ea0`, EV_RD | CONFIRMED | seam string rule |
| whisper_request_rejects_trailing_bytes | seam | CONFIRMED | seam strictness |
| whisper_answer_reports_invalid_without_content | `FUN_0055c190`, EV_CHAT | CONFIRMED | nonzero reads one string |
| whisper_answer_echoes_content_when_delivered | `FUN_0055c190`, EV_CHAT | CONFIRMED | zero reads two strings |
| whisper_answer_rejects_short_body | `FUN_0055c190`, EV_CHAT | CONFIRMED | seam strictness |
| receive_whisper_carries_sender_plus_text | `FUN_0055c280`, EV_CHAT | CONFIRMED | two strings |
| receive_whisper_defaults_missing_content_to_empty | `FUN_0055c280`, EV_CHAT | CONFIRMED | seam default |
| main_room_content_text_replaces_invalid_utf8 | seam | CONFIRMED | lossy text helper |
| announce_carries_one_terminated_string | seam | CONFIRMED | 2015 one string |
| announce_encodes_full_frame_bytes | seam | CONFIRMED | frame bytes |
| announce_empty_body_is_empty_notice | seam | CONFIRMED | empty default |
| announce_rejects_trailing_bytes | seam | CONFIRMED | seam strictness |
| announcement_matches_announce_layout | `FUN_0055c0a0`, EV_CHAT | CONFIRMED | 2016 one string |
| announcement_decodes_live_capture | `FUN_0055c0a0`, EV_CHAT | CONFIRMED | live capture kept |
| announcement_rejects_foreign_command | seam | CONFIRMED | command check |
| rank_notification_matches_wire_order | `FUN_0055b4d0`, EV_RANK2 | CONFIRMED | order pinned |
| rank_notification_reports_invalid_without_rank | `FUN_0055b4d0`, EV_RANK2 | WRONG CODE | nonzero word reads no field; test rewritten |
| rank_notification_treats_any_nonzero_word_as_invalid | `FUN_0055b4d0`, EV_RANK2 | CONFIRMED | nonzero gate |
| rank_notification_rejects_short_body | `FUN_0055b4d0`, EV_RANK2 | WRONG TEST | need 4 (invalid word first) |
| rank_notification_rejects_missing_rank | `FUN_0055b4d0`, EV_RANK2 | CONFIRMED | seam strictness |
| rank_notification_rejects_trailing_bytes | `FUN_0055b4d0`, EV_RANK2 | CONFIRMED | seam strictness |
| play_ranking_request_encodes_empty_frame | seam | CONFIRMED | 2027 empty |
| play_ranking_request_rejects_any_body | seam | CONFIRMED | seam strictness |
| play_ranking_answer_decodes_self_and_entries | `FUN_0055b230`, EV_RANK2 | CONFIRMED | row shape |
| play_ranking_answer_matches_wire_order | `FUN_0055b230`, EV_RANK2 | CONFIRMED | read order |
| play_ranking_answer_treats_rank_zero_as_default_row | `FUN_0055b230`, EV_RANK2 | CONFIRMED | rank 0 row |
| play_ranking_answer_reads_zero_count_as_empty_list | `FUN_0055b230`, EV_RANK2 | CONFIRMED | zero count |
| play_ranking_answer_reads_negative_count_as_empty | `FUN_0055b230`, EV_RANK2 | CONFIRMED | signed loop bound |
| play_ranking_answer_rejects_truncated_row | `FUN_0055b230`, EV_RANK2 | CONFIRMED | seam strictness |
| play_ranking_answer_rejects_bad_nickname_encoding | seam | CONFIRMED | UTF-8 guard |
| play_ranking_answer_rejects_bad_delta | seam | CONFIRMED | delta guard |
| play_ranking_answer_pins_self_row_then_counted_rows | `FUN_0055b230`, EV_RANK2 | CONFIRMED | widths pinned |
| play_ranking_answer_rejects_a_row_missing_its_last_word | `FUN_0055b230`, EV_RANK2 | CONFIRMED | seam strictness |
| score_list_request_encodes_empty_frame | seam | CONFIRMED | 2030 empty |
| score_list_request_rejects_any_body | seam | CONFIRMED | seam strictness |
| score_list_answer_decodes_rows | `FUN_0055b590`, EV_RANK2 | CONFIRMED | i32 result, u16 count, 6-byte rows |
| score_list_answer_pins_easy_normal_hard_byte_order | `FUN_0055b590`, EV_RANK2 | CONFIRMED | seam byte order |
| score_list_answer_treats_negative_result_as_empty | `FUN_0055b590`, EV_RANK2 | CONFIRMED | negative skips rows |
| score_list_answer_rejects_truncated_count | `FUN_0055b590`, EV_RANK2 | CONFIRMED | seam strictness |
| score_list_answer_rejects_truncated_row | `FUN_0055b590`, EV_RANK2 | CONFIRMED | seam strictness |
| max_score_request_carries_music_and_note_count | seam | OPEN DEVIATION | comment: send wire transfer unobserved |
| max_score_request_rejects_short_body | seam | CONFIRMED | seam strictness |
| max_score_request_rejects_trailing_bytes | seam | CONFIRMED | seam strictness |
| max_score_answer_decodes_score | `FUN_0055b640`, EV_RANK2 | CONFIRMED | zero reads score |
| max_score_answer_reports_invalid_without_score | `FUN_0055b640`, EV_RANK2 | WRONG CODE | nonzero reads no score |
| max_score_answer_rejects_short_body | `FUN_0055b640`, EV_RANK2 | WRONG TEST | need 4 (invalid word first) |
| max_score_answer_rejects_trailing_bytes | `FUN_0055b640`, EV_RANK2 | CONFIRMED | seam strictness |
| max_score_answer_pins_result_and_score_word_widths | `FUN_0055b640`, EV_RANK2 | WRONG TEST | rewritten: zero + score, nonzero 4 bytes |
| max_score_answer_rejects_a_body_without_the_score_word | `FUN_0055b640`, EV_RANK2 | CONFIRMED | seam strictness |
| user_joined_waiting_decodes_the_captured_wire_body | `FUN_0055d420`, EV_JOIN/EV_MEM | CONFIRMED | member setter order |
| user_joined_waiting_has_no_member_count_field_in_the_evidence_room_body | `FUN_0055d420`, EV_JOIN | CONFIRMED | removed stale OPEN marker |
| user_left_waiting_decodes_the_captured_wire_body | `FUN_0055d820`, EV_RANK2 | CONFIRMED | u8,u8,u16,i32 prefix |
| exit_waiting_encodes_the_normal_exit_word | seam | OPEN DEVIATION | comment: 3005 send shape capture-pinned |
| the_seat_table_is_eight_wide | `FUN_0055d420` guard <8, EV_JOIN | CONFIRMED | seam table width |
| a_join_seats_the_eighth_seat_the_answer_omitted | `FUN_0055d420`, EV_JOIN | CONFIRMED | seat 7 accepted |
| a_low_join_inserts_in_index_order | `FUN_0055d420`, EV_JOIN | CONFIRMED | seam ordering |
| a_seat_at_or_past_the_table_is_refused | `FUN_0055d420`, EV_JOIN | CONFIRMED | guard <8 |
| a_wide_3004_body_is_refused | `FUN_0055d420`, EV_JOIN | CONFIRMED | codec guard |

## Ledger — rooms/list.rs (28, compiled as `message::room_wire`)

Note: 19 of these rows duplicate `rooms/mod.rs::room_list_tests` rows;
the 9 codec rows from `room_2003_row_*` to `room_2025_skill_change_*`
run only from this file.

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| room_round_trips_through_frame | `FUN_0055b780`, EV_ROOM | CONFIRMED | comment added |
| room_names_all_mode_codes | `0x5268ae`, `0x526751`, EV_OM | CONFIRMED | enum names |
| room_state_names_each_wire_value | `0x5268ae`, EV_OM | CONFIRMED | enum values |
| difficulty_names_each_wire_value | `FUN_0055b780`, EV_ROOM | CONFIRMED | enum values |
| game_speed_names_each_wire_value | `0x526751`, EV_OM | CONFIRMED | enum values |
| game_speed_codes_round_trip | seam | CONFIRMED | enum round-trip |
| om_icon_frame_one_covers_levels_0_to_4 | `FUN_00526cb0`, EV_OM | CONFIRMED | mapper |
| om_icon_frame_two_starts_at_level_5 | `FUN_00526cb0`, EV_OM | CONFIRMED | mapper |
| om_icon_frame_three_starts_at_level_9 | `FUN_00526cb0`, EV_OM | CONFIRMED | mapper |
| om_icon_frame_four_starts_at_level_13 | `FUN_00526cb0`, EV_OM | CONFIRMED | mapper |
| title_truncates_to_cap | `FUN_0055b780`, EV_ROOM | WRONG CODE | cap changed 21 -> 0x80 (row title slot); test pins 40-char round trip and 127-char cap |
| empty_list_decodes | `FUN_0055b710`, EV_ROOM | CONFIRMED | codec |
| rejects_negative_room_count | `FUN_0055b710`, EV_ROOM | CONFIRMED | count guard |
| join_request_round_trips | seam | OPEN DEVIATION | comment: 3002 pad capture-pinned |
| join_names_all_results | `FUN_0055cad0`, EV_JOIN2 | CONFIRMED | enum names |
| join_response_round_trips_with_mixed_slots | `FUN_0055cad0`, EV_JOIN2 | CONFIRMED | round-trip |
| join_failure_carries_no_room | `FUN_0055cad0` case -6 | CONFIRMED | removed stale OPEN marker |
| join_response_rejects_short_body | `FUN_0055cad0`, EV_JOIN2 | CONFIRMED | strictness |
| rejects_bad_password_flag | `FUN_0055b780`, EV_ROOM | CONFIRMED | flag guard |
| room_2003_row_stages_occupancy_limits_and_skills_in_exe_field_order | `FUN_0055b780`, EV_ROOM | CONFIRMED | read order |
| room_2008_descriptor_change_decodes_the_exe_field_sequence | `FUN_0055bcb0`, EV_ROOM | CONFIRMED | i32,s,3b,s,2b,i32 |
| room_2009_user_count_decodes_index_then_occupancy_fields | `FUN_0055bdf0`, EV_ROOM | CONFIRMED | i32,u8,u8,u16,u8 |
| room_2011_user_list_decodes_named_counted_rows | `FUN_0055bec0`, EV_ROOM | CONFIRMED | i32,s,s,i32 rows |
| room_2020_state_change_decodes_index_then_state_byte | `FUN_0055c600`, EV_ROOM | CONFIRMED | i32 + u8 |
| room_2023_parameter_change_decodes_word_and_two_bytes | `FUN_0055c790`, EV_ROOM | CONFIRMED | i32,u16,u8,u8 |
| room_parameter_changed_pins_slot_word_and_two_descriptor_bytes | `FUN_0055c790`, EV_ROOM | CONFIRMED | widths |
| room_parameter_changed_rejects_a_body_shorter_than_eight_bytes | `FUN_0055c790`, EV_ROOM | CONFIRMED | strictness |
| room_2025_skill_change_decodes_indexed_skill_ids | `FUN_0055c940`, EV_ROOM | CONFIRMED | i32,count,i32s |

## Ledger — rooms/chat.rs (59, NOT COMPILED dead copy)

All rows: not compiled, dead copy (no parity verdict). Live copies are
the `rooms/mod.rs` rows above; 8 bodies differ (`user_message_matches_encore_vector`,
`admin_message_matches_encore_vector`, `user_message_carries_sender_plus_raw_content`,
`admin_message_carries_sender_plus_raw_content`, `whisper_request_carries_two_terminated_strings`,
`whisper_answer_reports_invalid_without_content`, `receive_whisper_carries_sender_plus_text`,
`announce_empty_body_is_empty_notice`).

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| send_carries_raw_bytes_verbatim (waiting) | — | NOT COMPILED | dead copy |
| send_empty_body_is_an_empty_line (waiting) | — | NOT COMPILED | dead copy |
| user_message_matches_encore_vector | — | NOT COMPILED | dead copy, body differs from live |
| admin_message_matches_encore_vector | — | NOT COMPILED | dead copy, body differs from live |
| empty_line_decodes_sender_plus_seat | — | NOT COMPILED | dead copy |
| rejects_line_without_seat_byte | — | NOT COMPILED | dead copy |
| rejects_line_without_sender_terminator | — | NOT COMPILED | dead copy |
| content_text_replaces_invalid_utf8 (waiting) | — | NOT COMPILED | dead copy |
| send_carries_raw_bytes_verbatim (main) | — | NOT COMPILED | dead copy |
| send_empty_body_is_an_empty_line (main) | — | NOT COMPILED | dead copy |
| user_message_carries_sender_plus_raw_content | — | NOT COMPILED | dead copy, body differs from live |
| admin_message_carries_sender_plus_raw_content | — | NOT COMPILED | dead copy, body differs from live |
| empty_line_decodes_sender_with_empty_content | — | NOT COMPILED | dead copy |
| unterminated_sender_decodes_to_end_of_body | — | NOT COMPILED | dead copy |
| whisper_request_carries_two_terminated_strings | — | NOT COMPILED | dead copy, body differs from live |
| unterminated_content_decodes_to_end_of_body | — | NOT COMPILED | dead copy |
| whisper_request_rejects_trailing_bytes | — | NOT COMPILED | dead copy |
| whisper_answer_reports_invalid_without_content | — | NOT COMPILED | dead copy, body differs from live |
| whisper_answer_echoes_content_when_delivered | — | NOT COMPILED | dead copy |
| whisper_answer_rejects_short_body | — | NOT COMPILED | dead copy |
| receive_whisper_carries_sender_plus_text | — | NOT COMPILED | dead copy, body differs from live |
| receive_whisper_defaults_missing_content_to_empty | — | NOT COMPILED | dead copy |
| main_room_content_text_replaces_invalid_utf8 | — | NOT COMPILED | dead copy |
| announce_carries_one_terminated_string | — | NOT COMPILED | dead copy |
| announce_encodes_full_frame_bytes | — | NOT COMPILED | dead copy |
| announce_empty_body_is_empty_notice | — | NOT COMPILED | dead copy, body differs from live |
| announce_rejects_trailing_bytes | — | NOT COMPILED | dead copy |
| announcement_matches_announce_layout | — | NOT COMPILED | dead copy |
| announcement_decodes_live_capture | — | NOT COMPILED | dead copy |
| announcement_rejects_foreign_command | — | NOT COMPILED | dead copy |
| rank_notification_matches_wire_order | — | NOT COMPILED | dead copy |
| rank_notification_reports_invalid_without_rank | — | NOT COMPILED | dead copy |
| rank_notification_treats_any_nonzero_word_as_invalid | — | NOT COMPILED | dead copy |
| rank_notification_rejects_short_body | — | NOT COMPILED | dead copy |
| rank_notification_rejects_missing_rank | — | NOT COMPILED | dead copy |
| rank_notification_rejects_trailing_bytes | — | NOT COMPILED | dead copy |
| play_ranking_request_encodes_empty_frame | — | NOT COMPILED | dead copy |
| play_ranking_request_rejects_any_body | — | NOT COMPILED | dead copy |
| play_ranking_answer_decodes_self_and_entries | — | NOT COMPILED | dead copy |
| play_ranking_answer_matches_wire_order | — | NOT COMPILED | dead copy |
| play_ranking_answer_treats_rank_zero_as_default_row | — | NOT COMPILED | dead copy |
| play_ranking_answer_reads_zero_count_as_empty_list | — | NOT COMPILED | dead copy |
| play_ranking_answer_reads_negative_count_as_empty | — | NOT COMPILED | dead copy |
| play_ranking_answer_rejects_truncated_row | — | NOT COMPILED | dead copy |
| play_ranking_answer_rejects_bad_nickname_encoding | — | NOT COMPILED | dead copy |
| play_ranking_answer_rejects_bad_delta | — | NOT COMPILED | dead copy |
| score_list_request_encodes_empty_frame | — | NOT COMPILED | dead copy |
| score_list_request_rejects_any_body | — | NOT COMPILED | dead copy |
| score_list_answer_decodes_rows | — | NOT COMPILED | dead copy |
| score_list_answer_treats_negative_result_as_empty | — | NOT COMPILED | dead copy |
| score_list_answer_rejects_truncated_count | — | NOT COMPILED | dead copy |
| score_list_answer_rejects_truncated_row | — | NOT COMPILED | dead copy |
| max_score_request_carries_music_and_note_count | — | NOT COMPILED | dead copy |
| max_score_request_rejects_short_body | — | NOT COMPILED | dead copy |
| max_score_request_rejects_trailing_bytes | — | NOT COMPILED | dead copy |
| max_score_answer_decodes_score | — | NOT COMPILED | dead copy |
| max_score_answer_reports_invalid_without_score | — | NOT COMPILED | dead copy |
| max_score_answer_rejects_short_body | — | NOT COMPILED | dead copy |
| max_score_answer_rejects_trailing_bytes | — | NOT COMPILED | dead copy |

## Ledger — rooms/join.rs (6, NOT COMPILED dead copy)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| lock_encodes_index_then_action | — | NOT COMPILED | dead copy (live: slot_update_tests) |
| unlock_and_kick_name_their_actions | — | NOT COMPILED | dead copy |
| rejects_short_body | — | NOT COMPILED | dead copy |
| rejects_trailing_bytes | — | NOT COMPILED | dead copy |
| rejects_wide_index | — | NOT COMPILED | dead copy |
| rejects_unknown_action | — | NOT COMPILED | dead copy |

## Ledger — myroom.rs (12)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| point_sync_reads_the_one_word_the_5014_handler_reads | `FUN_00562e40`, EV_MY | CONFIRMED | comment added above test |
| point_sync_rejects_a_body_shorter_than_one_word | `FUN_00562e40`, EV_MY | CONFIRMED | seam strictness |
| penalty_reset_reads_the_5035_code_word | `FUN_00563a20`, EV_MY | CONFIRMED | comment added |
| penalty_reset_rejects_an_empty_body | `FUN_00563a20`, EV_MY | CONFIRMED | seam strictness |
| bag_expansion_reads_the_success_count_and_skips_it_on_failure | `FUN_00563a60`, EV_MY | CONFIRMED | comment added |
| bag_expansion_rejects_a_success_without_its_count | `FUN_00563a60`, EV_MY | CONFIRMED | seam strictness |
| bag_sort_decodes_both_lists_from_the_5039_handler | `FUN_00563b20`, `FUN_00538240`, EV_MY/EV_RD | CONFIRMED | comment added; low word, cap 999 |
| bag_sort_reads_restock_even_when_the_verdict_fails | `FUN_00563b20`, EV_MY | CONFIRMED | comment added |
| bag_sort_treats_a_negative_bag_count_as_zero_slots | `FUN_00563b20`, EV_MY | CONFIRMED | signed loop bound |
| bag_sort_rejects_a_truncated_restock_pair | `FUN_00563b20`, EV_MY | CONFIRMED | seam strictness |
| myroom_codecs_declare_their_dispatched_ids | opcode census | CONFIRMED | seam constants |
| myroom_codecs_check_the_frame_command | seam | CONFIRMED | command check |

## Ledger — wallet.rs (16)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| free_pass_type_names_flag_values | `FUN_005631b0`, EV_MY | CONFIRMED | comment: Memoryer flags; exe switch cases |
| sync_free_pass_result_names_codes | `FUN_005631b0`, EV_MY | CONFIRMED | codes 0 and -0x5e |
| sync_free_pass_result_codes_round_trip | seam | CONFIRMED | enum round-trip |
| sync_free_pass_response_decodes_result_only | `FUN_005631b0`, EV_MY | WRONG TEST | rewritten: -0x5e has no tail; result 0 needs info |
| sync_free_pass_response_encodes_result_only_frame | `FUN_005631b0`, EV_MY | WRONG TEST | frame now carries -0x5e |
| sync_free_pass_response_round_trips_full_info | `FUN_005631b0`, EV_MY | CONFIRMED | info tail shape |
| sync_free_pass_response_rejects_short_info | `FUN_005631b0`, EV_MY | CONFIRMED | strictness |
| sync_free_pass_response_rejects_trailing_bytes | `FUN_005631b0`, EV_MY | CONFIRMED | seam strictness |
| sync_cash_point_response_encodes_two_words | `FUN_00563900`, EV_MY | CONFIRMED | two words |
| live_5029_body_decodes_gem_626_and_zero_cash_point | `FUN_00563900`, EV_MY | CONFIRMED | live body + handler read |
| jamcard_request_uses_the_pinned_parameter_shape | `FUN_004f4bd0`, EV_WEB | CONFIRMED | URL join |
| request_lines_use_the_pinned_url_fragments | `FUN_004f38b0`, EV_WEB; `FUN_0057f690`, EV_WEB2 | CONFIRMED | comment: flag slot is `+0x1020` |
| sync_cash_point_response_round_trips_through_frame | seam | CONFIRMED | round-trip |
| sync_cash_point_response_rejects_short_body | `FUN_00563900`, EV_MY | CONFIRMED | strictness |
| sync_cash_point_response_rejects_trailing_bytes | `FUN_00563900`, EV_MY | CONFIRMED | seam strictness |
| billing_request_lines_name_the_pinned_host_page_and_session_join_on_a_scripted_peer | `FUN_0045e010`, EV_WEB/EV_SHOP3 | CONFIRMED | comment: host switch recovered (0..4) |

## Ledger — character.rs (8)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| decodes_minimal_character | `FUN_0055a350`, EV_CHAR | CONFIRMED | comment added |
| round_trips_full_character | `FUN_0055a350`, EV_CHAR | CONFIRMED | round-trip |
| character_info_pins_result_string_gender_and_stat_prefix | `FUN_0055a350`, EV_CHAR/EV_MEM | CONFIRMED | prefix order |
| character_info_prefix_widths_reject_early_cuts | EV_CHAR/EV_RD | CONFIRMED | strictness |
| rejects_negative_inventory_count | `FUN_0055a350`, EV_CHAR | CONFIRMED | count guard |
| rejects_bad_admin_byte | `FUN_0055a350`, EV_CHAR | CONFIRMED | flag guard |
| rejects_unknown_gender_byte | `FUN_005540c90`, EV_MEM | CONFIRMED | gender guard |
| rejects_short_body | `FUN_0055a350`, EV_CHAR | CONFIRMED | extended: nonzero word ends body |

## Ledger — web_pages.rs (6)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| event_pages_join_the_index_the_way_each_exe_arm_does_tier0 | `FUN_0045ea60`, `0x45f190`, `0x4c1b90`, EV_WEB2/EV_WEB4 | CONFIRMED | tier 0 seam comment present |
| billing_page_request_splits_url_and_body_where_the_exe_splits_them_tier0 | `FUN_004f38b0`, `0x45e010`, `0x4f4bd0`, EV_WEB | CONFIRMED | split verified |
| room_roster_request_names_the_exe_page_and_account_index_tier0 | `FUN_00495710`, EV_WEB | CONFIRMED | prefix + stride 0x24 |
| jamcard_page_open_appends_the_shared_index_key_verbatim_tier0 | `FUN_004f4bd0`, EV_WEB | CONFIRMED | literal ends `?` |
| room_roster_gift_arm_follows_the_exe_record_count_tier0 | `FUN_00495710`, EV_WEB | CONFIRMED | count over 0x24 stride |
| game_user_list_page_identity_is_a_case_sensitive_substring_test_tier0 | `FUN_005f7310`, EV_WEB2 | CONFIRMED | case-sensitive strstr |

## Ledger — gift.rs (34)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| gift_type_names_wire_values | `FUN_00562eb0`, EV_GIFT | CONFIRMED | row type byte; Memoryer labels |
| gift_requests_encode_bare_frames | `FUN_00562e90`, EV_MY | CONFIRMED | empty sends |
| read_gift_message_encodes_single_word | `FUN_00491190` case 0x139b, `ev_981d3709` | CONFIRMED | 5019 send case: one 4-byte word |
| read_gift_message_round_trips_through_frame | seam | CONFIRMED | round-trip |
| read_gift_message_rejects_short_body | seam | CONFIRMED | strictness |
| read_gift_message_rejects_trailing_bytes | seam | CONFIRMED | strictness |
| read_gift_message_rejects_wrong_command | seam | CONFIRMED | command check |
| live_gift_claim_bodies_pin_success_and_unknown_error | `FUN_00563010`, EV_GIFT | CONFIRMED | live bodies + verdict |
| claim_gift_encodes_ten_byte_body | `FUN_004a4df0` case 0x139f, `ev_688c0107` | CONFIRMED | 5023 send case: byte, i32, i32, byte |
| claim_gift_round_trips_attributive_item | seam | CONFIRMED | round-trip |
| claim_gift_rejects_bad_gift_type | seam | CONFIRMED | guard |
| claim_gift_rejects_bad_flag_byte | seam | CONFIRMED | guard |
| claim_gift_rejects_short_body | seam | CONFIRMED | strictness |
| claim_gift_rejects_trailing_bytes | seam | CONFIRMED | strictness |
| check_gift_free_pass_round_trips_name | none (5040 absent) | OPEN DEVIATION | comment: Memoryer interop |
| check_gift_free_pass_encodes_terminated_name | none (5040 absent) | OPEN DEVIATION | comment: Memoryer interop |
| gift_list_response_decodes_empty_list | `FUN_00562eb0`, EV_GIFT | CONFIRMED | flag 0 + u16 count |
| gift_list_response_encodes_empty_frame | EV_GIFT | CONFIRMED | encode shape |
| gift_list_response_round_trips_one_entry | `FUN_00562eb0`, EV_GIFT | CONFIRMED | entry reads |
| gift_list_response_marks_invalid | `FUN_00562eb0`, EV_GIFT | WRONG CODE | nonzero flag reads no count; encode 4 bytes |
| gift_list_response_reads_an_unsigned_count | `FUN_00562eb0`, EV_GIFT | WRONG CODE | count is u16; negative-count guard removed, test rewritten |
| gift_list_response_rejects_bad_entry_type | EV_GIFT | CONFIRMED | type guard |
| gift_list_response_rejects_short_body | EV_GIFT | CONFIRMED | strictness |
| claim_gift_result_names_all_codes | `FUN_00563010`, EV_GIFT | CONFIRMED | verdict switch |
| claim_gift_response_encodes_flag_plus_verdict | EV_GIFT | CONFIRMED | encode shape |
| claim_gift_response_round_trips_through_frame | `FUN_00563010`, EV_GIFT | WRONG CODE | nonzero reads no verdict; test rewritten |
| claim_gift_response_rejects_short_body | EV_GIFT | CONFIRMED | strictness |
| claim_gift_response_rejects_trailing_bytes | EV_GIFT | CONFIRMED | strictness |
| claim_gift_response_preserves_verdict_bytes | `FUN_00563010`, EV_GIFT | CONFIRMED | zero-flag verdict |
| scripted_gift_completion_body_classifies_as_completed_claim | `FUN_00563010`, EV_GIFT | CONFIRMED | zero flag opens claim |
| scripted_gift_failure_body_classifies_as_rejected_claim | `FUN_00563010`, EV_GIFT | WRONG CODE | rejected verdict is 0; test rewritten |
| gift_claim_reply_rejects_short_and_trailing_bodies | EV_GIFT | CONFIRMED | strictness |
| check_gift_free_pass_response_round_trips | none (5041 absent) | OPEN DEVIATION | comment: Memoryer interop |
| check_gift_free_pass_response_marks_missing_user | none (5041 absent) | OPEN DEVIATION | comment: Memoryer interop |

## Ledger — shop.rs (93)

Exe sites: EV_SHOP (5001/5003/5005/5031/5033), EV_SHOP2 (music-shop
body, item-purchase body, payment exit), EV_WEB/EV_WEB2 (form rule,
page literals), EV_SHOP4 (5011 head).

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| web_form_navigation_from_music_shop_request_uses_the_exe_post_and_header_tier0 | `FUN_0057de00`, EV_WEB | CONFIRMED | module header ev |
| web_form_navigation_from_item_purchase_request_uses_the_exe_post_and_header_tier0 | `FUN_0057de00`, EV_WEB | CONFIRMED | module header ev |
| music_shop_navigation_names_the_exe_host_and_path_tier0 | literal `ev_9f11eaf2` | CONFIRMED | URL literal |
| music_shop_request_posts_the_pinned_form_content_type_tier0 | `FUN_0057de00`, EV_WEB | CONFIRMED | content type |
| music_shop_url_is_the_pinned_exe_literal_tier0 | literal `ev_9f11eaf2` | CONFIRMED | URL literal |
| music_shop_form_body_uses_the_four_exe_keys_in_order_tier0 | `FUN_004d3170`, EV_SHOP2 | CONFIRMED | mids/nid/hid/wid order |
| music_shop_form_body_sorts_ids_and_keeps_each_comma_tier0 | `FUN_004d3170`, EV_SHOP2 | CONFIRMED | sort + comma |
| music_shop_form_body_has_empty_values_for_all_empty_lists_tier0 | `FUN_004d3170`, EV_SHOP2 | CONFIRMED | empty lists |
| cash_charge_page_pins_all_five_exe_publisher_hosts_tier0 | `FUN_0045e010`, EV_WEB/EV_SHOP3 | CONFIRMED | cases 0..4 |
| cash_charge_form_key_and_empty_runtime_value_are_pinned_tier0 | EV_WEB | CONFIRMED | key + empty value |
| cash_charge_host_selector_without_a_switch_case_has_no_url_tier0 | `FUN_0045e010`, EV_WEB | CONFIRMED | no default arm |
| item_purchase_navigation_names_the_exe_payment_page_tier0 | `FUN_004f38b0`, EV_WEB | CONFIRMED | literal |
| mode_two_navigation_uses_the_gift_literal_tier0 | `FUN_004f38b0`, EV_WEB | CONFIRMED | gift literal |
| approved_checkout_words_map_to_the_exe_billing_globals_tier0 | `FUN_0049d560` -> `FUN_0053d320`, EV_SEND5 | CONFIRMED | shop word 1 -> mode 0, 2 -> mode 2 |
| payment_exit_message_follows_the_exe_mode_and_classification_tier0 | `FUN_004f3d60`, EV_SHOP2 | CONFIRMED | mode/result switch |
| item_purchase_request_posts_the_pinned_form_content_type_tier0 | EV_WEB | CONFIRMED | content type |
| item_purchase_form_body_starts_with_the_user_index_key_tier0 | `FUN_004f38b0`, EV_WEB | CONFIRMED | key first |
| item_purchase_form_body_uses_the_exe_id_and_flag_keys_tier0 | `FUN_0053d340`, EV_SHOP2 | CONFIRMED | &aid/&sid/&tid + flags |
| item_purchase_form_body_groups_tid_sid_aid_and_numbers_each_kind_tier0 | `FUN_0053d340`, EV_SHOP2 | CONFIRMED | counters start 1; order per cited doc |
| live_uid2_purchase_reply_decodes_all_eight_fields | `FUN_00560a40`, EV_SHOP | CONFIRMED | live body + handler |
| purchase_reply_decodes_the_captured_5001_frame_as_a_codec | `FUN_00560a40`, EV_SHOP | CONFIRMED | 152-byte shape |
| purchase_reply_rejects_a_short_5001_frame | EV_SHOP | CONFIRMED | strictness |
| live_uid1_purchase_reply_decodes_zero_bag_and_wallet | `FUN_00560a40`, EV_SHOP | CONFIRMED | live body |
| low_gem_reply_has_only_the_wallet_prefix_change | `FUN_00560a40`, EV_SHOP | CONFIRMED | live body |
| purchase_reply_rejects_a_fabricated_failure_word | `FUN_00560a40`, EV_SHOP | CONFIRMED | no verdict word |
| purchase_reply_rejects_wrong_lengths_and_nonempty_lists | EV_SHOP | CONFIRMED | strictness |
| equip_item_encodes_slot_then_item | `FUN_004a4df0` case 0x138c, EV_SEND | CONFIRMED | two 4-byte words |
| equip_item_round_trips_through_frame | seam | CONFIRMED | round-trip |
| equip_item_rejects_short_body | seam | CONFIRMED | strictness |
| equip_item_rejects_trailing_bytes | seam | CONFIRMED | strictness |
| equip_item_rejects_wrong_command | seam | CONFIRMED | command check |
| equip_item_response_success_carries_four_word_tail | `FUN_00560cf0`, EV_SHOP | CONFIRMED | comment added |
| equip_item_response_names_forwarded_tail_words | `FUN_00560cf0`, EV_SHOP | CONFIRMED | args 1 and 3 |
| equip_item_response_error_decodes_result_only | `FUN_00560cf0`, EV_SHOP | CONFIRMED | nonzero reads 4 bytes |
| equip_item_response_rejects_tail_on_error | `FUN_00560cf0`, EV_SHOP | CONFIRMED | strictness |
| equip_item_response_rejects_trailing_success | `FUN_00560cf0`, EV_SHOP | CONFIRMED | strictness |
| equip_item_response_rejects_wrong_command | seam | CONFIRMED | command check |
| equip_item_response_rejects_short_success | `FUN_00560cf0`, EV_SHOP | CONFIRMED | strictness |
| sync_item_purchase_prefix_decodes_first_sixteen_bytes | `FUN_00560a40`, EV_SHOP | CONFIRMED | four words |
| sync_item_purchase_prefix_names_wallet_roles | `FUN_00560a40`, `0x540090`/`0x540d00`, EV_SHOP/EV_RD | CONFIRMED | gem/cash slots |
| sync_item_purchase_prefix_rejects_short_prefix | EV_SHOP | CONFIRMED | strictness |
| sync_item_purchase_prefix_encodes_named_wallets | EV_SHOP | CONFIRMED | encode shape |
| sync_item_purchase_wallets_decode_music_and_item_cash | `FUN_00560a40`, EV_SHOP | CONFIRMED | 2 words after bag list |
| sync_item_purchase_wallets_round_trip | EV_SHOP | CONFIRMED | round-trip |
| sync_item_purchase_wallets_reject_short_body | EV_SHOP | CONFIRMED | strictness |
| sync_item_purchase_tail_decodes_free_pass_days | `FUN_00560a40`, EV_SHOP | CONFIRMED | trailing i32 |
| sync_item_purchase_tail_round_trips_zero_refresh | EV_SHOP | CONFIRMED | round-trip |
| sync_item_purchase_tail_rejects_short_body | EV_SHOP | CONFIRMED | strictness |
| shop_restock_pair_decodes_attributive_item_and_count | `FUN_00560a40`, EV_SHOP | CONFIRMED | pair reads |
| shop_restock_pair_round_trips_pair_list | EV_SHOP | CONFIRMED | round-trip |
| shop_restock_pair_rejects_short_body | EV_SHOP | CONFIRMED | strictness |
| scripted_gateway_purchase_arms_round_trip_the_pinned_bodies | EV_SHOP | CONFIRMED | render seam |
| exit_shop_encodes_bare_frame | `FUN_004a4df0` case 0x138f, EV_SEND | CONFIRMED | bare header |
| bagsort_refresh_bag_encodes_the_static_empty_frame | `FUN_004a4df0` case 0x13ae, EV_SEND | CONFIRMED | bare header |
| live_sell_pair_pins_request_refund_and_failure | `FUN_00560c80`, EV_SHOP | CONFIRMED | handler + live bodies |
| sync_item_purchase_encodes_bare_frame | `FUN_004f3f00`, EV_SEND4 | CONFIRMED | bare header for 5000 |
| sync_item_purchase_round_trips_through_frame | seam | CONFIRMED | round-trip |
| sync_item_purchase_rejects_trailing_bytes | seam | CONFIRMED | strictness |
| sync_item_purchase_rejects_wrong_command | seam | CONFIRMED | command check |
| sync_music_purchase_encodes_bare_frame | `FUN_004f3f00`, EV_SEND4 | CONFIRMED | bare header for 5010 |
| sync_music_purchase_round_trips_through_frame | seam | CONFIRMED | round-trip |
| sync_music_purchase_rejects_trailing_bytes | seam | CONFIRMED | strictness |
| sync_music_purchase_rejects_wrong_command | seam | CONFIRMED | command check |
| sell_item_encodes_two_words | `FUN_004a4df0` case 0x138a, EV_SEND | CONFIRMED | selection word then entry word |
| sell_item_round_trips_through_frame | seam | CONFIRMED | round-trip |
| sell_item_rejects_short_body | seam | CONFIRMED | strictness |
| sell_item_rejects_trailing_bytes | seam | CONFIRMED | strictness |
| sell_item_rejects_wrong_command | seam | CONFIRMED | command check |
| sell_item_response_decodes_result_only | `FUN_00560c80`, EV_SHOP | CONFIRMED | nonzero reads word only |
| sell_item_response_success_carries_gem_word | `FUN_00560c80`, EV_SHOP | CONFIRMED | zero reads gem word |
| sell_item_response_rejects_gem_word_on_error | `FUN_00560c80`, EV_SHOP | CONFIRMED | strictness |
| sell_item_response_rejects_short_success | `FUN_00560c80`, EV_SHOP | CONFIRMED | strictness |
| change_name_encodes_string_plus_two_words | `FUN_004a4df0` case 0x13a6, EV_SEND | CONFIRMED | string + two 4-byte words |
| change_name_round_trips_through_frame | seam | CONFIRMED | round-trip |
| change_name_rejects_short_tail | seam | CONFIRMED | strictness |
| change_name_rejects_trailing_bytes | seam | CONFIRMED | strictness |
| change_name_rejects_wrong_command | seam | CONFIRMED | command check |
| change_name_response_encodes_single_word | `FUN_00563950`, EV_SHOP | WRONG CODE | nonzero reads no string; test updated |
| change_name_response_round_trips_through_frame | `FUN_00563950`, EV_SHOP | WRONG CODE | result 0 carries the name; test updated |
| change_name_response_rejects_short_body | EV_SHOP | CONFIRMED | strictness |
| change_name_response_rejects_trailing_bytes | EV_SHOP | WRONG CODE | trailing check keyed on nonzero result |
| check_name_response_encodes_word_plus_string | `FUN_005639a0`, EV_SHOP | CONFIRMED | word + string |
| check_name_response_round_trips_through_frame | `FUN_005639a0`, EV_SHOP | CONFIRMED | round-trip |
| check_name_response_rejects_short_body | EV_SHOP | CONFIRMED | strictness |
| check_name_response_rejects_trailing_bytes | EV_SHOP | CONFIRMED | strictness |
| check_name_encodes_terminated_name | `FUN_0045c330` case 0x13a8, EV_SEND3 | CONFIRMED | header + NUL-terminated string |
| check_name_round_trips_through_frame | seam | CONFIRMED | round-trip |
| check_name_rejects_trailing_bytes | seam | CONFIRMED | strictness |
| check_name_rejects_wrong_command | seam | CONFIRMED | command check |
| sync_music_purchase_5011_response_round_trips_two_entries_and_gifts | `FUN_00560d70`, EV_5011 | WRONG CODE | wire order now five words, i32 count, cash-point word, rows |
| scripted_failure_body_classifies_as_music_purchase_failure | seam | CONFIRMED | 4-byte classifier |
| pinned_success_body_family_classifies_as_completed_music_purchase | seam | CONFIRMED | classifier |
| sync_music_purchase_5011_response_decodes_pinned_wire_bytes | `FUN_00560d70`, EV_5011 | WRONG CODE | pinned bytes and decoder reordered; count is 4 bytes |
