# Result-state test audit (7.55; static-first)

Oracle: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Method: `docs/parity-method.md`; exe decompiles through REA (Ghidra 12.2)
are the only spec. Addresses are VAs (file offset = VA − `0x400000`).

Fresh evidence batches used in this audit (all on the pinned exe):

| evidence id | functions |
|---|---|
| `ev_82c48cce5d0796e163b20717b57110f26e2846701623d243d83fe295cd1ad780` | enter `0x4c1b90`, builder `0x4c2390`, update `0x4c28e0`, input pump `0x4c2b20`, buttons `0x4c2cf0`, relay `0x4c2f00`, fill `0x4c3120` |
| `ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0` | keys `0x4c3850`, top painter `0x4c38a0`, row painter `0x4c3b40`, digit painters `0x4c44c0`/`0x4c4630`, enable `0x4c47a0`, team ranks `0x4c49a0`, grade chooser `0x4c4dd0` |
| `ev_c96b45fcac375a8c1b6e44e04163149941a4e06c44d6fe9557416d2ad6472d01` | max reference `0x4c22c0`, window msg `0x4c36e0`, scorer `0x570510`, 4016 builder `0x4dd460`, 4018 head `0x55fbe0`, 4018 reader `0x5411a0` |
| `ev_a687d4d042ebb83a40fb23b1e1fb8f066f35881020b84af130e12b804db77f8f` | `+0x30` setter `0x5400b0`, score setter `0x540810`, adder `0x540a50`, reset `0x53fd30`, flag setter `0x540110`, 4017 `0x55fba0`, 4040 `0x559a60` |
| `ev_c606a2f10795a37242b76e76ee961bcbbcd43911c80e7fd785e2eb30332f7427` | width wrapper `0x4c43d0`, grade setter `0x4c56a0`, notice `0x478c90`, cue `0x551870`, BGM `0x551820`, lookup `0x48bcf0` |
| `ev_7f1b8518f334a79d9d0b8e508bcbf101f2845eb7b151db30e8c136b67ebab1e5` | grade store `0x4c5810`, insert `0x4c5940`, find `0x4c6190`, copy `0x4c6290`, text width `0x48c970`, row select `0x4c2bc0` |
| `ev_97c7c36c76ca6d24867409291cf28135f7bd46b25d8ccd4b3100e1c40732bdfb` | seat/ready writers `0x559b50`, `0x55cad0`, `0x55d420`, `0x55d700`, `0x55d820`, `0x55e120`, START gate `0x4b5560`, room controls `0x4b22d0` |
| `ev_534eb4bc38eafc8523b8c16e7f8463f2d0ccccd02f3b95b0a4e9bac5bff1c351` | page clamp `0x42afd0`, draw `0x42f040`, slot attach `0x42fd50`, notice gate `0x50ce50`, scroll `0x50edb0` |
| `ev_d43a9e3e88bec8a554a4de99fab7ef5ffa6a2524311693b9c2cde76554f41293` | assembly `FUN_004c49a0` (unsigned `CMP`/`JC`) |
| `ev_48eb56fbf8ef10674388b13e0039a60272f84c2f8fb1317a7244a5b2d180e94c` | assembly `FUN_004c4dd0` (threshold chop, promotion, record store) |
| `ev_8ec14800b6f2167f9ff99a25f6e89ebf77f1dbfb21784e85c8a56053ba502710` | assembly `FUN_004c3b40` (columns, rank print, score add, speed table) |
| `ev_88b4773edd8eeb0af8933ae151d12a022f9ed8fccfd9e59bfb4866cabb8ce4fe` | `FUN_004c5700` grade vector insert |
| `ev_68e06c2096cfdeb43644a9646aee6100d1e783e1f5e22025b1b2d1d8e22069d8` | `FUN_005f7b40` floor used by 4016 life byte |
| `ev_763692f4637e041c565dbe93557506bb4d1fc4cc2495b3f6f59886adb43df610` | all `+0x217d` instructions (4040/4015 place store) |
| `ev_fb9d4fda1092ee8fb19765013587eb2447c5d090ad60e19c213b0ee43db77df6` | all `+0x21d2` instructions (four reads, all in `FUN_004c3120`) |
| `ev_fa1e525bb8196bfe4ae2389af10d14b5d94afc94107cfc7803ebfa4062da42b5` | all `+0x10d2c` instructions (writes in `FUN_004c49a0`, read in `FUN_004c3b40`) |
| `ev_aa2b2140bb63968dfaa0a84ffbf5f443201357dd7428687dfcb137966c274dbd` | all `+0x778a16` instructions (seat table) |
| `ev_b86e5b9c2b747cc5d44bca6756cbca57f7197f06efec89e716cc9599bde67286` | `FUN_0055fa20` 4015 handler (place loop) |
| `ev_c976a11b1b7228b6697d89a5af813fc12f42afd42be26c6105ac4170b0327b46` | string `hot_time.php` at `0x64a284` |
| `ev_73cc8e03ee53f8347c2a05563c87648ea18fb9fc7448f7db33402c6ee07b78be` | string `ticket_add.php?USER_INDEX_ID=` at `0x64a2d0` |
| `ev_90a42dce629f72e0569e0b17cc763a25adeeaf893d92e897d12a30893eb3b994`, `ev_f7d299d7ae384b74ce779b8d6438c95203f1958faa6cabefc40631a47f56c688`, `ev_7bcb43bb38dba619b1a5a09dd4b93ab9eb204029ff9b0c922b86deb52b3ffc42` | `0x778a50` active/finish member count writers (`0x55f630` inc, `0x55d820` dec, zero at `0x4b60ae`/`0x4c48c6`/`0x4c492d`); fresh decompile ev_a8cb2bf5… |
| `ev_ef6fa29731fc16fdbef1a62bcfea66ca4a6489518550c687c585bda2de14c21e`, `ev_57d669703067ef9f322a98cd4840abcb2457ea153b700d57dd1c5b379678f245`, `ev_d77d080ca7714b76c8cc2dc09847e86f628048e5e81e3fcfbe3d25f74d637488`, `ev_77a9603f04b1f9702279bab63ee323b8da97071f03d372eab4cd57a349af3f789` | `FUN_004c3120` fill `0x17100001` at `0x4c3171`; `0x17500004` only in `FUN_004c2bc0` at `0x4c2c8a` |
| `ev_1a98a560708b97bbd9611701aa683bcd426af8bd1f502f5f67628f217af83489`, `ev_dd45c76b35aa1a22f5b959598c06c92c8d8148d43122ebe823027b9b556554a5`, `ev_f73243513b4b30f8a1581b07b0bfa24c726c21c178630934cd06835159b8599c` | `FUN_004c1b90` selector: 16-bit load at `0x4c1f87`, `MOVZX` at `0x4c1f94`, `JLE` at `0x4c1f9d`; hot-time iff low 16-bit word is zero |
| `ev_7b9e464d755c1ee5c604d2ee93fd729a6ab4751423c67501d11f75667b4f69e0` | local member count condition in `FUN_0055f630` (`0x55f7fc`–`0x55f811` checks local `0x77ee30 == 0`, `0x55f820` sets it) |
| `ev_226fbcfd011c018bdd816da1bc7f33f97cbcd2876be66469920c933060cdea9e` | fresh batch: enter `0x4c1b90`, fill `0x4c3120`, top painter `0x4c38a0`, row painter `0x4c3b40`, team ranks `0x4c49a0`, buttons `0x4c2cf0`, relay `0x4c2f00`, window msg `0x4c36e0`, notice gate `0x50ce50` |
| `ev_98165f9a6d91ad5df674fafbef9b8d85c8b45584c40a72bffb835189f6b0a00a` | all four `+0x21d2` loads in `FUN_004c3120` (`0x4c31c7`/`0x4c3209`/`0x4c32fd`/`0x4c3340`) |
| `ev_dc377f8105f822dc3cb9992d569014a0c7016d436c96a260ea2584eba67dca6f` | fresh batch: 4018 reader `0x5411a0`, 4018 head `0x55fbe0`, 4040 `0x559a60`, 4015 `0x55fa20`, builder `0x4c2390`, bulk copy `0x4e92a0` |
| `ev_10a268ee744be856f4b1dc3896dce1de2c6d259ddffc4b7984e6e3fd5bc8f9ce` | assembly `FUN_005411a0` (result byte store at record `+0x2166`, `0x54126f`/`0x541279`) |
| `ev_c21d101e1196c040c36def9286875a04aee1aa0d40fed17ba51d8013f57c79d6` | assembly `FUN_0055fbe0` (local scratch copy `0x55fddf`, direct non-local `0x55fe66`) |
| `ev_082b7e539624af553adf242b8c0281fadce40984a270576a7fdf9d69eee07284` | `FUN_0055c0a0` 2016 notice handler calling `FUN_0050ce50` |
| `ev_1e9db86dc4c832071b12a201b6a03dd6fd84b4d533774c8a3698405012318a7d` | fresh batch: update `0x4c28e0`, pump `0x4c2b20`, enable `0x4c47a0`, `0x5a4b30`, `0x56ddf0` |
| `ev_47e931aec2454b914dfc87ef3d6b3c0e18224eb6dabb3e701df00fbdf6bc9c5c` | assembly `FUN_004c28e0` (10 ms count-up tick, `0x65` compare `0x4c2ab6`, settled `+0x10d28` at `0x4c2ac2`, 10,000 ms auto-BACK `0x4c2ae1` -> `0x17200005`) |
| `ev_d0cebf90702fc72da3edd02052e4354d943aecc9c442ab298ae124352d029fc8` | ctor `FUN_004c1730` (counter `+0x10d20` = 1 at `0x4c17e0`, stamp `+0x10d24`, settled `+0x10d28` = 0 at `0x4c17c9`) |
| `ev_b5b2bf4b96130a0c5c54d6d016224bd6de6353cbb38290959677c3d833a41de4` | `FUN_00411ea0` strict elapsed check, `0x4e8cf0`, `0x4e6e40` |
| `ev_421dcb4413fa19d390ca10accbefc2ee573dc7d4345509991471f8cfbcf52b20`, `ev_13e0398c2beaf0ecb25a55f31d77e9092b4285319cca6fb042a60c442b8c8936` | all `+0x10d20` / `+0x10d28` instructions |
| `ev_f57af130c9dda3b2a2985eb7c212e30c8c27549159b1ca77f14c4bc65f08fdba` | fresh `FUN_004c2cf0` (BACK/RETRY gated on settled `+0x10d28`) |
| `ev_d739eedf3a690f285440a91c44c1ab079f1bdd2f5998b5026a00e1cb55f1ac67` | fresh batch: chart loader `0x571d60`, song-end scan `0x577630`, song clock `0x575d70`, difficulty switch `0x570f90` |
| `ev_c008f77ee08d23644ab39734925f0f0c8f6710717a96cffb048a723b3c3e9c13` | fresh assembly `FUN_00571d60` (measure tuple list `+0x4f0`, tick step `0xc0`, final push `0x572b47`, tempo nodes `0x579db0`) |
| `ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e` | fresh assembly `FUN_00577630` (drain cursor `max(0, tick - +0x884)`, strict `CMP`/`JC` drain, exhausted `+0x828 = 4` + sink event 10, event 7 window) |
| `ev_37e02d82a642f10890faa5536842b798c48f0c003a0657247b08b975ad1f0333` | fresh assembly `FUN_0057a240` (tempo-map node interpolation; closing node with no successor returns float sentinel at VA `0x64dcdc`) |
| `ev_70fb2357952ce3dd3cc0dfe61e46a0d56ddc1833db3da904ef711ba11ea06e4a` | read bytes at VA `0x64dcdc`: `28 6b 6e 4e` = float `1.0e9` |
| `ev_b175249e849db61c10504a3a519936d6eea8b18c297049cd7f8184751fd706ba` | fresh batch: `0x5717c0` reset, `0x578020` scan-window setter, `0x56e170` sink dispatcher (case 10 `+0x3c = 4`), `0x4c1b90` Result entry |
| `ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89` | fresh assembly `FUN_005702b0` (song clock start: `+0x880 = window`, `+0x884 = 0` via `FUN_00578020`, sink `0x56e170` installed) |
| `ev_9adb723ea06452412b53adb7c4cf2f7e43ee8aed2ba4bfc2ef399d2d70483519` | fresh batch: game tick `0x4ea8b0`, `0x4eb0e0` (4016 + phase 7), state word getter `0x570a50`, state manager `0x477990` (state 6 builds `CStateResult` via `FUN_004c1730`) |
| `ev_dde2a3c73b761550def56447a5abe9b435b6b58f0ab212894764e135e819ee1a` | fresh batch: message builder `0x4dd460` (4016 case `0xfb0` 24-byte body; 4041 `0xfc9` and 4021 `0xfb5` header-only/empty), `0x4c2f00` empty 4021/4010/4042 wrapper, `0x4c2cf0` Result buttons |

Assigned scope: every Result-state test in the files named by the brief:
`crates/o2jam-shell/src/screens/game/mod.rs`, `result_records.rs`,
`paint/result.rs`, `tests/real_art.rs`, `tests/scenes.rs`,
`crates/recomp2jam/src/live_result_legs.rs`, `live_result_input_legs.rs`,
`shots.rs` Result shot tests, and the session Result wire tests. Playing-only
tests (Playing key burst, chart clock, tutorial loading gate without a
Result-only assertion) are owned by the Playing audit and are not repeated.

Verdict counts (assigned tests only):

| verdict | count |
|---|---:|
| CONFIRMED | 67 |
| WRONG TEST | 1 |
| WRONG CODE | 1 |
| FIXED CODE | 18 |
| OPEN DEVIATION | 32 |
| **total** | **119** |

## crates/o2jam-shell/src/screens/game/mod.rs (55)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `result_rows_carry_the_peer_seat_byte_for_portrait_chips` | `FUN_004c3b40` slot pick 1-based `+0x31`; `FUN_004c49a0` bucket byte-1; `ev_8ec14800…`, `ev_56852ee4…` | OPEN DEVIATION | Comment above #[test]: raw room-team staging/local None stays OPEN; next step populated battle capture. |
| `result_screen_ignores_the_worn_figure_per_the_exe_convention` | `FUN_004c3b40` attaches constant slot object, no equipment read; `ev_8ec14800…` | CONFIRMED | Existing positive convention pin; chip art source stays OPEN in comment. |
| `chart_end_moves_to_result_with_score` | `FUN_004c3120` fill; queue-empty end prior pin; small frame GDI guard; `ev_82c48cce…` | CONFIRMED | Comment already names chain/ev; no assertion change. |
| `life_empty_ends_song_into_result` | `FUN_00570510` scorer freezes at zero; life-zero Result arm is OPEN; `ev_c96b45fc…` | OPEN DEVIATION | Comment keeps OPEN trigger and next stopped-state watch. |
| `click_retries_result_into_waiting` | `FUN_004c2cf0` RETRY `0x17202006`; `ev_82c48cce…` | CONFIRMED | Doc comment above #[test] added with ev + live chain. |
| `click_result_back_waits_for_the_4022_answer` | `FUN_004c2cf0` BACK `0x17200005`; `FUN_004c36e0` `0x1bbd`; `ev_226fbcfd…`, `ev_f57af130…` | CONFIRMED | Doc comment now states the 4022 answer (`FUN_00560160`) installs Waiting; the invented no-answer settle is removed and the 10,000 ms timer only re-dispatches BACK. Test drives the count-up so the settled mouse arm accepts the click. |
| `click_outside_result_buttons_keeps_result` | `FUN_004c2cf0` only two control codes; `ev_82c48cce…` | CONFIRMED | Comment with ev + live chain added. |
| `result_music_pane_uses_staged_opi_not_the_walked_ojn_cover` | `FUN_004c3120` fill `0x17100001` at `0x4c3171`, no `0x17500004`; `0x17500004` only in `FUN_004c2bc0` at `0x4c2c8a`; `ev_82c48cce…`, `ev_ef6fa297…`, `ev_57d66970…`, `ev_d77d080c…`, `ev_77a9603f…` | CONFIRMED | Fixed test/comment exe site: fill selects `0x17100001`; tab id only in `FUN_004c2bc0`; pane claim unchanged.
| `lifebar_zero_fail_stops_the_song_voice_from_the_playing_seam` | Playing exit into Result; `FUN_004c1b90` entry; `ev_82c48cce…` | OPEN DEVIATION | Existing OPEN life-zero trigger; Playing teardown owned by Playing audit; entry confirmed. |
| `give_up_from_playing_stops_the_song_voice` | Playing exit -> Result entry `FUN_004c1b90`; `ev_82c48cce…` | OPEN DEVIATION | Existing OPEN give-up host/body; next evidence step host/wire pin. |
| `retry_restages_the_song_music_with_the_notes` | RETRY reset `FUN_004c2cf0`/`0x53fd30`/`0x540110`; `ev_82c48cce…`, `ev_a687d4d0…` | CONFIRMED | Comment above #[test] expanded with fresh ev + live chain. |
| `result_back_and_retry_cue_slot_0x23` | `FUN_004c2cf0` cues `0x23` both arms via `0x551870`; `ev_82c48cce…`, `ev_c606a2f1…` | CONFIRMED | Existing doc has ev + chain; fresh slot confirmed. |
| `battle_retry_blocked_by_a_sibling_cues_no_effect` | `FUN_004c2cf0` seat scan `0x778a16`, no cue on blocked arm; `FUN_004b5560`; `ev_82c48cce…`, `ev_97c7c36c…`, `ev_aa2b2140…` | CONFIRMED | Existing doc has ev + chain; seat-presence (not ready) byte re-read fresh. |
| `finished_song_enters_result_and_cues_silence_until_its_bank_is_found` | `FUN_004c1b90` cues `0x13` once via `0x551820`; `ev_82c48cce…` | CONFIRMED | Existing ev/chain; bank fallback is capture-pinned shell data (noted). |
| `scene_art_backs_result_without_small_frame_digits` | `FUN_004c3120` staged background; small-frame GDI guard ADR-0003; `ev_82c48cce…` | CONFIRMED | Existing ev/chain; presentational small-frame guard noted. |
| `result_without_battle_claim_paints_no_verdict` | `FUN_004c3120` solo frame 4; retired caption negative is shell-side; `ev_82c48cce…` | OPEN DEVIATION | Existing OPEN negative assertion; next step #916 unchanged. |
| `result_settled_panel_auto_presses_back_after_10_seconds` | `FUN_004c28e0` count-up (>10 ms ticks, counter 1 -> 102 > `0x65`, settled at `0x4c2ac2`) then `>10,000 ms` auto-BACK `0x17200005`; ctor `FUN_004c1730`, helper `FUN_00411ea0`; `ev_47e931ae…`, `ev_d0cebf90…`, `ev_b5b2bf4b…` | FIXED CODE | Test asserts unsettled entry, 100 ticks still unsettled, tick 101 settles, strict >10,000 ms dispatch and reset. Red: old first-paint stamp fired early / old code had no timer (ran with temporary mutation). |
| `result_mouse_buttons_reject_clicks_before_the_count_up_settles` | `FUN_004c2cf0` checks settled state `+0x10d28` at `0x4c2d1d` (BACK) and `0x4c2e00` (RETRY); `ev_13e0398c…`, `ev_47e931ae…` | FIXED CODE | New guard: unsettled and 100-tick clicks at RETRY/BACK arm nothing; tick 101 (settled) arms BACK and RETRY. Red: old `click_result_button` armed both while unsettled. |
| `result_verdict_is_battle_only_in_team_play` | `FUN_004c3120` mode/role/player table; state `+0x21d2` = record `+0x2166` 4018 result byte (writer `FUN_005411a0` `0x54126f`/`0x541279`); `ev_226fbcfd…`, `ev_10a268ee…` | FIXED CODE | Test stages local 4018 result byte 1/2 and asserts Battle Win/Lose; no-record Live Spectator still Observer. Role word `0x77ee86` writer stays OPEN (shell stands in Challenger for an admitted local row). |
| `result_verdict_normal_mode_takes_battle_frames_from_two_seats` | `FUN_004c3120` mode0 `0x778a50 < 2` frame4, else state `+0x21d2` = record `+0x2166` (1→1, 2→2, else→3); writer `FUN_005411a0` `0x54126a`-`0x541279`, 4018 head `0x55fbe0`; `ev_226fbcfd…`, `ev_10a268ee…`, `ev_c21d101e…`, `ev_98165f9a…` | FIXED CODE | `result_verdict` reads the local admitted 4018 `result` byte instead of team totals; test stages Win/Lose/Draw and confirms frames 1/2/3 plus the playing_state count exclusions. Red: old team-total path gave Other vs Win; green passes. |
| `result_rows_carry_local_score_solo_without_rank_with_local_speed` | `FUN_004c3b40` rank gate/modifiers/speed label; `FUN_00570510` combo-1; `ev_56852ee4…`, `ev_8ec14800…`, `ev_c96b45fc…` | CONFIRMED | Existing doc has ev + chain; local row is shell fallback (noted). |
| `result_score_cells_add_the_local_long_note_to_every_seat` | `FUN_004c3b40` add record `+0x2160` + `0x77ee58`, reward `+0x2164`; `ev_56852ee4…`, `ev_8ec14800…` | CONFIRMED | Doc comment above #[test] added with fresh ev + chain. |
| `result_rows_name_peers_and_share_the_room_speed` | `FUN_004c3b40` reads name record `+5`, speed `+0x2168`; `ev_56852ee4…` | OPEN DEVIATION | Comment added; shell room-name/shared-speed sourcing labelled OPEN with next step. |
| `result_rows_leave_peer_numbers_unpainted` | `FUN_004c3b40` prints all numbers from admitted record; `ev_56852ee4…` | OPEN DEVIATION | Comment added; record-less peer fallback labelled OPEN with next step. |
| `result_rows_hide_ranks_until_a_broadcast_lands` | rank column `+0x10d2c` written only by `FUN_004c49a0` from 4043 seat bytes + 4018 totals; 4015 place bytes store record `+0x217d`; `ev_226fbcfd…`, `ev_dc377f81…`, `ev_fa1e525b…` | FIXED CODE | Removed PeerBars rank fallback from `result_rank_rows`; test stages a 4015 broadcast (old code gave Some(1)) and asserts None, then stages both 4018 records and reads the `FUN_004c49a0` ranks Some(2)/Some(1). Red: old Some(1) vs None. |
| `result_rows_show_scripted_ranks_after_a_staged_broadcast` | `FUN_004c49a0` rank pass over 4018 records; conflicting 4015 remap ignored; `ev_226fbcfd…`, `ev_fa1e525b…` | FIXED CODE | Test stages a broadcast claiming local 1/peer 2; first asserts records-less rows keep both ranks None (red on old PeerBars fallback 1/2), then stages 4018 records and asserts the exe rank pass gives Some(2)/Some(1). |
| `result_rows_skip_vacant_seats_and_cap_at_eight` | `FUN_004c49a0` eight member slots; `ev_56852ee4…` | CONFIRMED | Comment added with ev + seam note (row list staging noted). |
| `score_panel_paints_the_15527_gem_band_at_the_pinned_anchor` | `FUN_004c38a0` `%8d` of `DAT_0077cd2c` at (605,533); 4018 gem `+0x2c`; `ev_56852ee4…`, `ev_c96b45fc…` | CONFIRMED | Doc comment above #[test] added with fresh ev + chain. |
| `score_panel_paints_the_626_gem_band_at_the_pinned_anchor` | same | CONFIRMED | Doc comment added with fresh ev + chain. |
| `grade_runs_the_pinned_table_on_the_chart` | `FUN_004c22c0` unsigned wrap/reference; `FUN_004c4dd0` chooser; `ev_c96b45fc…`, `ev_48eb56fb…` | CONFIRMED | Existing doc has ev + chain; assertions match fresh read. |
| `grade_stays_below_the_lowest_threshold_on_a_miss` | `FUN_00570510` miss floor; `FUN_004c4dd0` frame 2; `ev_c96b45fc…`, `ev_48eb56fb…` | CONFIRMED | Existing doc has ev + chain; assertions match. |
| `grade_needs_a_chart` | `FUN_004c4dd0` only runs on Result with `0x778a00`; `FUN_004c22c0`; `ev_c96b45fc…`, `ev_48eb56fb…` | CONFIRMED | Doc comment added with ev + seam note. |
| `result_win_paints_no_invented_verdict_for_rank_one` | `FUN_004c3120` result byte 1 → frame 1; writer `FUN_005411a0` `0x54126a`-`0x541279`; `ev_226fbcfd…`, `ev_10a268ee…` | FIXED CODE | Two-seat Normal room with local 4018 result Win; asserts `result_verdict` Battle(Win), `winlose_frame` Some(1), retired amber caption absent. Red: old team-total path gave Battle(Other). |
| `result_lose_paints_no_invented_verdict_off_rank_one` | `FUN_004c3120` result byte 2 → frame 2; writer `FUN_005411a0` `0x54126a`-`0x541279`; `ev_226fbcfd…`, `ev_10a268ee…` | FIXED CODE | Two-seat Normal room with local 4018 result Lose; asserts Battle(Lose), frame 2, retired gray caption absent. Red: old path gave Battle(Other). |
| `result_scene_art_paints_without_the_invented_verdict` | `FUN_004c3120` staged art/selected frame; retired caption shell-side; `ev_82c48cce…` | OPEN DEVIATION | Comment added; negative retired-caption check labelled shell design + ADR small-frame. |
| `result_retry_resets_every_play_stat_not_just_the_life_bar` | `FUN_004c2cf0` RETRY reset `FUN_0053fd30(1)`/`FUN_00540110(0)` life 1000; `ev_82c48cce…`, `ev_a687d4d0…` | CONFIRMED | Existing doc has ev + chain; fresh reset read confirms. |
| `staged_retry_click_returns_to_waiting` | `FUN_004c2cf0` RETRY, `FUN_004dd460` empty 4010; `ev_82c48cce…`, `ev_c96b45fc…` | CONFIRMED | Doc comment added with fresh ev + chain. |
| `solo_result_retry_posts_a_second_start_game_with_exe_backdrop_pin` | RETRY 0xfaa static; manifest/frame hashes capture-pinned; `ev_82c48cce…` | OPEN DEVIATION | Comment expanded with ev + chain; capture-pinned backdrop labelled OPEN, next frame pack. |
| `solo_retry_with_a_present_sibling_still_sends_the_start` | `FUN_004c2cf0` gate only when `DAT_0077cd30 != 0`; `ev_82c48cce…` | CONFIRMED | Existing doc has ev + chain; mode skip confirmed. |
| `battle_retry_with_a_ready_sibling_posts_the_exe_notice` | `FUN_004c2cf0` blocked arm `FUN_00478c90(1,0,0x64a3a0,3000)`/seat byte; `ev_82c48cce…`, `ev_aa2b2140…` | CONFIRMED | Comment moved above #[test]; slot/notice claims confirmed fresh. |
| `staged_back_click_queues_4021_and_holds_result` | `FUN_004c2cf0` BACK 0xfb5; `FUN_004c36e0` 0x1bbd; `ev_82c48cce…`, `ev_c96b45fc…` | CONFIRMED | Doc comment added above #[test] with ev + chain. |
| `result_backspace_and_tab_take_the_settled_back_arm_and_confirm_is_idle` | `FUN_004c2b20` class-2 codes 8/9 settled -> BACK, Enter no arm; `ev_82c48cce…` | CONFIRMED | Existing doc has ev + chain; fresh key pump confirms. |
| `result_computed_badge_resolves_the_staged_control_and_inks_the_cursor_position` | `FUN_004c56a0` sets `0x17500007` frame; `FUN_004c4dd0`; `ev_c606a2f1…`, `ev_48eb56fb…` | CONFIRMED | Existing doc has ev + chain; fresh setter read confirms. |
| `result_retry_and_back_queue_the_pinned_relay_bodies` | `FUN_004c2cf0`/`FUN_004c2f00`/`FUN_004c2b20` empty 4010/4021, Enter idle; `ev_82c48cce…`, `ev_c96b45fc…` | CONFIRMED | Existing doc has ev + chain; fresh confirmation. |
| `result_web_arm_names_the_corrected_url_pin` | string VAs `0x64a284`/`0x64a2d0`; `FUN_004c1b90`; `ev_c976a11b…`, `ev_73cc8e03…`, `ev_82c48cce…` | CONFIRMED | Doc comment above #[test] added with fresh string evidence + chain. |
| `result_entry_stages_the_pinned_ticket_wire_call` | `FUN_004c3120` battle 0xfca; solo web strings; `ev_82c48cce…`, `ev_c976a11b…`, `ev_73cc8e03…` | OPEN DEVIATION | Comment added; selector/mode writers and web seam OPEN, next capture. |
| `populated_outbox_pins_the_observable_state_hash` | Result arms `0xfaa`/`0xfb5`/`0xfca`; `ev_82c48cce…`, `ev_c96b45fc…` | CONFIRMED | Doc comment added above #[test] with ev + live chain; seam hash characterization. |
| `result_retry_press_fires_on_down_and_queues_4010_once` | `FUN_004c2cf0` RETRY press, cue 0x23, 0xfaa; `ev_82c48cce…`, `ev_c606a2f1…` | OPEN DEVIATION | Comment added; press-split evidence planet-only (#111), Result press/release capture next. |
| `result_back_press_queues_once_and_holds_result_until_the_wire_answer` | `FUN_004c2cf0` BACK cue/send/hold; `ev_82c48cce…` | OPEN DEVIATION | Comment added; press-split evidence planet-only (#111), Result capture next. |
| `result_chrome_sweep_paints_no_hover_state` | no hover arm in `FUN_004c2cf0`/painters; `ev_82c48cce…`, `ev_56852ee4…` | OPEN DEVIATION | Existing OPEN hover negative; next SendInput sweep unchanged. |
| `result_rank_rows_are_not_chrome` | `FUN_004c2cf0` only BACK/RETRY codes; tap-field arm untraced; `ev_82c48cce…` | OPEN DEVIATION | Comment added; tap-field message arm OPEN, live click sweep next. |
| `result_solo_and_battle_chrome_agree` | `FUN_004c2cf0` mode-independent control codes; `ev_82c48cce…` | CONFIRMED | Doc comment added with ev + chain. |
| `fixed_clock_runs_a_loaded_song_to_result` | queue-empty code 10 prior pin; `FUN_004c1b90` entry; `ev_82c48cce…` | CONFIRMED | Existing doc has ev + chain; fixed clock is shell affordance, noted. |
| `result_entry_arms_only_the_selector_pinned_event_page` | `FUN_004c1b90` mode `0x77ee84 != 2`, low 16-bit selector `0x77ee50 == 0` hot-time (`0x4c1f87`/`0x4c1f94`/`0x4c1f9d`), any nonzero low word ticket; `ev_82c48cce…`, `ev_1a98a560…`, `ev_dd45c76b…`, `ev_f7324351…` | OPEN DEVIATION | Fixed to `(selector & 0xffff) == 0`; tests add 0x8000_0000 HotTime and 0x8000_0001 TicketAdd; mode/selector writer mapping OPEN.
| `result_entry_mounts_a_hidden_host_and_the_sheet_arm_shows_its_own` | `FUN_004c1b90` host creation; `FUN_004c36e0`; `ev_82c48cce…`, `ev_c96b45fc…` | CONFIRMED | Doc comment above #[test] extended with fresh ev + live chain. |

## crates/o2jam-shell/src/screens/game/result_records.rs (6)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `result_member_ranks_put_the_higher_team_first_and_skip_tied_places` | `FUN_004c49a0` start-at-N, decrement-on-not-greater; `ev_56852ee4…`, `ev_d43a9e3e…` | CONFIRMED | Doc comment above #[test] added with fresh ev + live chain. |
| `result_member_ranks_add_the_long_note_word_to_the_score` | `FUN_004c49a0` sums `+0x2158`+`+0x2160`; `ev_56852ee4…` | CONFIRMED | Doc comment added with fresh ev + live chain. |
| `result_member_ranks_order_totals_as_unsigned_words` | `0x4c4cb9` `CMP` / `0x4c4cc0` `JC` unsigned; `ev_d43a9e3e…` | WRONG CODE | Fixed `team_ranks` to compare total words unsigned; added this pin. |
| `battle_result_ranks_keep_only_the_top_two_places` | `FUN_004c49a0` writes 1/2/0; row painter prints `%d` without zero guard; `ev_56852ee4…`, `ev_8ec14800…` | OPEN DEVIATION | Comment rewritten: zero-hides claim refuted; lower places map to None until row-gate capture; next 3+ team capture. |
| `result_member_ranks_share_one_team_rank_across_its_members` | `FUN_004c49a0` bucket pass; `ev_56852ee4…` | CONFIRMED | Doc comment added with fresh ev + live chain. |
| `both_result_rows_use_the_pinned_4018_fields` | head `0x55fbe0`/setter `0x5400b0` `+0x30`; row reader `0x5411a0`; `ev_c96b45fc…`, `ev_a687d4d0…` | CONFIRMED | Test attribute moved below doc comment; fresh ev added. |

## crates/o2jam-shell/src/screens/paint/result.rs (11)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `grade_table_stages_six_byte_band_records` | grade vector `0x4c5810`/`0x4c5940`, chooser store `0x4c4dd0`; `ev_7f1b8518…`, `ev_48eb56fb…` | WRONG TEST | Rewrote to exercise production `SelectMusicSong::rank_record`/`set_rank` for the 6-byte key + `2 + difficulty` layout and write-if-higher rule; removed test-local closures; kept production band assertions. |
| `winflag_byte_selects_the_pinned_verdict_frame` | `FUN_004c3120` byte table 1/2/else3; state `+0x21d2` = record `+0x2166` writer `FUN_005411a0` `0x54126f`/`0x541279`, commit `FUN_0055fbe0`; `ev_226fbcfd…`, `ev_98165f9a…`, `ev_10a268ee…`, `ev_c21d101e…` | CONFIRMED | Doc comment updated with the pinned writer and state `+0x6c` table copy. Assertions unchanged. |
| `result_body_frame_clips_to_the_active_native_page` | `FUN_0042afd0` page rect clamp; `ev_534eb4bc…` | CONFIRMED | Doc comment swept above #[test] with fresh ev. |
| `result_backdrop_drops_art_authored_outside_the_page` | `FUN_0042afd0` clamp; `ev_534eb4bc…` | CONFIRMED | Doc comment swept above #[test] with fresh ev. |
| `result_caller_supplied_rect_skips_the_page_clamp` | `FUN_0042afd0`; retired chart-cover path has no live Result caller | OPEN DEVIATION | Doc comment rewritten to OPEN deviation/seam with ev; next live caller or retire. |
| `result_notice_gate_keeps_empty_text_off_the_fixed_rect` | `FUN_0050ce50` skips strlen 0, draws into `(0x15,0x37)-(0x9c,0x7b)` = `(21,55)-(156,123)`; caller `FUN_0055c0a0`; `ev_226fbcfd…`, `ev_082b7e53…` | FIXED CODE | `paint_information_message` fallback uses `INFORMATION_MESSAGE_FIXED_RECT`; test asserts the production rect `Rect{21,55,135,68}` (SetRect `0x15,0x37,0x9c,0x7b`), empty paints no ink and "NOTICE" inks bbox `[21,55,50,61]`. Red: old fallback at (200,200) had no ink in the exe window. |
| `result_rank_row_inks_the_member_speed_at_the_pinned_column` | `FUN_004c3b40` x=685 y=317+22row speed table; `ev_56852ee4…`, `ev_8ec14800…` | CONFIRMED | Doc comment updated above #[test] with fresh ev + chain. |
| `result_speed_labels_match_the_exe_table` | `FUN_004c3b40` 12-entry `X 0.5`..`X R` chain; `ev_56852ee4…` | CONFIRMED | Existing ev/chain; fresh table read confirms including unknown->empty. |
| `result_rank_row_inks_the_computed_digit_at_the_pinned_column` | `FUN_004c3b40` `%d` at x=91 y=317+22row; `ev_8ec14800…` | CONFIRMED | Doc comment updated above #[test] with fresh ev. |
| `result_scroll_clamps_at_the_window_and_zero` | `FUN_0050edb0` clamp `[0, max-page]` + signed delta; `ev_534eb4bc…` | CONFIRMED | Doc comment updated with fresh ev (clamp account corrected). |
| `result_seam_scene_paints_without_staged_art` | `FUN_004c56a0` control `0x17500007` selector; `ev_c606a2f1…` | CONFIRMED | Doc comment added above #[test] with ev + seam reason. |

## crates/o2jam-shell/tests (real_art.rs 1, scenes.rs 6)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `result_layers_digits_over_bound_result_art` | builder `FUN_004c2390` mounts 5 sprites, top painter `FUN_004c38a0` over art; `ev_82c48cce…`, `ev_56852ee4…` | CONFIRMED | Doc comment added above #[test] with fresh ev + live chain. |
| `finished_song_lands_on_result_without_invented_score_digits` | song end `FUN_00571d60` measure list -> `FUN_00575d70` clock -> `FUN_0057a240` 1.0e9 sentinel -> `FUN_00577630` drain -> `FUN_0056e170` case 10 `+0x3c=4` -> `FUN_004ea8b0`/`FUN_004eb0e0`/`FUN_00477990` CStateResult; entry `FUN_004c1b90` no score-digit writer; `ev_d739eedf…`, `ev_f4eaae0f…`, `ev_37e02d82…`, `ev_70fb2357…`, `ev_b175249e…`, `ev_4b65c383…`, `ev_9adb723e…` | FIXED CODE | Rewrote the guard to stage the loader-shaped measure list (measures 0..3 at 120 BPM, closing node ms 6000/tick 576) through `ScreenGame::set_chart_tempo` -> `LivePlay::set_song_timing`; 5999 ms stays Playing, closing-node ms 6000 lands on Result (old 7000 ms walk removed). Red: old `last + 1500` stayed Playing at 6000; green passes. Small-frame no-digit negative unchanged. |
| `menu_walks_full_session_to_results` | end-of-song scan `FUN_00577630` `+0x4f0` list drain -> sink event 10 -> `+0x3c` word 4 (`ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`, `ev_b175249e849db61c10504a3a519936d6eea8b18c297049cd7f8184751fd706ba`); Result entry/fill `FUN_004c1b90`/`FUN_004c38a0` (`ev_82c48cce…`, `ev_56852ee4…`, `ev_786be8d8…`) | OPEN DEVIATION | Unstaged walk calls `load_chart` without `set_chart_tempo`, so 7000 ms still rides the shell legacy `last + 1500` fallback (OPEN shell-only fallback); the list port itself is done. Next step: stage loader `measure_ticks` timing via `set_chart_tempo` on this walk and re-pin the paint ms to the closing node. |
| `result_retries_to_waiting_and_leaves_to_room` | BACK 0xfb5 / RETRY 0xfaa; `ev_82c48cce…` | OPEN DEVIATION | Comment moved above #[test] with fresh ev; local menu_key edges labelled OPEN vs 4022 wire. |
| `flow_rejects_jumps_the_client_never_makes` | flow table docs; Result entry `FUN_004c1b90`; `ev_82c48cce…` | OPEN DEVIATION | OPEN comment updated with fresh ev and next state-table read. |
| `flow_allows_every_documented_edge` | same | OPEN DEVIATION | OPEN comment updated with fresh ev and next state-table read. |
| `result_layers_staged_art_without_invented_digits` | fill `FUN_004c3120`, top `FUN_004c38a0`; `ev_82c48cce…`, `ev_56852ee4…` | OPEN DEVIATION | Doc comment added; retired anchor negative is shell presentational, next rendered compare. |

## crates/recomp2jam Result live legs and shots

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `live_result_paint_leg_inks_the_staged_panels_from_boot` | state controls `0x17100001`..`0x17500007`, fill `FUN_004c3120`; `ev_82c48cce…` | CONFIRMED | Doc comment expanded with ev; geometry archive-pinned. |
| `live_result_fill_body_ink_is_sampled_in_a_settled_result_frame` | fill `0x17100001`, grade `0x17500007`/`0x4c56a0`; `ev_82c48cce…`, `ev_c606a2f1…` | CONFIRMED | Doc comment expanded with ev; archive body data noted. |
| `live_result_keyboard_back_sends_4021_and_installs_waiting_from_boot` | key pump `FUN_004c2b20` Backspace/Tab settled; `ev_82c48cce…` | CONFIRMED | Doc comment expanded with ev; Enter negative confirmed. |
| `live_result_speed_from_4050_is_painted_from_boot` | row painter speed `+0x2168` x=685; `ev_56852ee4…` | CONFIRMED | Doc comment expanded with ev; 4050 wire prior pin noted. |
| `live_finished_song_then_waiting_then_tutorial_mount_does_not_panic` | entry/fill `0x4c1b90`/`0x4c3120`; life-fail arm capture-pinned; `ev_82c48cce…` | OPEN DEVIATION | Doc comment updated with ev + OPEN life-fail arm; next stopped-state watch. |
| `scripted_hold_keyup_spends_the_chart_into_result` | row score add `+0x2158`, bonus `+0x2164`; `ev_56852ee4…`, `ev_8ec14800…` | CONFIRMED | Doc comment expanded with fresh ev + live chain. |
| `result_shot_paints_the_pinned_digits` | top painter anchors/formats; `ev_56852ee4…` | CONFIRMED | Doc comment added above #[test] with fresh ev + chain. |
| `result_shot_paints_the_rank_table_rows` | `FUN_004c3b40` columns + `FUN_004c49a0` rank pass over staged 4018 records; `ev_226fbcfd…`, `ev_fa1e525b…` | FIXED CODE | Shot fixture stages both 4018 records (`stage_scripted_result_records`) so rank 1/2 come from the exe pass; test first asserts broadcast-only rows have no rank (red on old fallback), then paints peer numbers from its record. |
| `result_walk_names_the_duo_and_paints_scripted_ranks` | `FUN_004c3b40` prints record columns; `FUN_004c49a0` rank pass; `ev_226fbcfd…`, `ev_fa1e525b…` | FIXED CODE | Stages both 4018 records; first asserts the seeded 4015 broadcast alone leaves both ranks None (red on old fallback), then asserts record numbers ([5,4,3,2], (1,0), score 140, bonus 7) and exe-pass ranks 1/2. |
| `scripted_rank_fixture_maps_local_one_peer_two` | 4015 handler `FUN_0055fa20` loops 8 bytes × member table and stores place via `0x5414a0`; `ev_b86e5b9c…`, `ev_763692f4…` | OPEN DEVIATION | Doc comment added above #[test] with fresh evs + OPEN mismatch; next live 4015/4040 packet capture. |
| `result_walk_without_staged_ranks_hides_rank_cells` | rank column `+0x10d2c` from 4018 pass; `ev_fa1e525b…` | OPEN DEVIATION | Rank fallback removed; without 4018 records the exe pass has no records and the seam stays None. Next step: two-seat Result capture with only 4043 records to pin the zero-row path. |
| `result_shot_paints_the_battle_lose_frame` | `FUN_004c3120` state `+0x21d2` = record `+0x2166` result byte 2 → frame 2 → image 1; `ev_226fbcfd…`, `ev_98165f9a…`, `ev_10a268ee…` | FIXED CODE | Test stages the admitted local 4018 Lose row while the team mirror favours local; asserts Battle(Lose) and the LOSE banner pixels. Red: old team-total path gave Win. |
| `result_shot_paints_the_perfect_grade_plate` | `FUN_004c22c0` wrap + `FUN_004c4dd0` frame2; `ev_c96b45fc…`, `ev_48eb56fb…` | CONFIRMED | Doc comment added with fresh evs. |
| `solo_walk_builds_one_rank_free_row` | row painter rank gate/columns/add; `ev_56852ee4…`, `ev_8ec14800…` | CONFIRMED | Doc comment added with fresh evs. |
| `solo_shot_paints_the_solo_banner_frame` | solo frame4→image3; count writer `0x55f630`/`0x55d820`; `ev_82c48cce…`, `ev_90a42dce…`, `ev_f7d299d7…`, `ev_7bcb43bb…` | CONFIRMED | Doc comment updated: `0x778a50` is pinned active/finish member count, no longer OPEN; shell feeds that count. |
| `solo_shot_paints_the_single_row_without_rank` | rank print gated `0x778a50 > 1`; `ev_8ec14800…` | CONFIRMED | Doc comment added with fresh ev. |
| `solo_shot_paints_the_walked_grade_plate` | wrap below26 + chooser frame2; `ev_c96b45fc…`, `ev_48eb56fb…` | CONFIRMED | Doc comment added with fresh evs. |
| `walk_covers_all_scenes_plus_solo_result` | shot list contract; Result shots from `capture_all`; shell presentational | OPEN DEVIATION | Doc comment added above #[test] as OPEN presentational; next rendered oracle. |
| `native_shots_share_the_walked_source_frame` | downscale relation shell shot pipeline (ADR-0003) | OPEN DEVIATION | Doc comment added above #[test] as OPEN presentational; next rendered compare. |
| `writer_saves_eleven_scenes_and_keeps_avi` | shot writer contract; Result file names shell pipeline | OPEN DEVIATION | Doc comment added above #[test] as OPEN presentational; next rendered compare. |

## crates/recomp2jam session Result wire tests (20)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `decoded_4040_places_never_change_the_result_banner_frame` | 4040 handler `FUN_00559a60` stores `+0x217d`; verdict reads state `+0x21d2` = record `+0x2166` (writer 4018 row reader `0x54126f`/`0x541279`); `ev_dc377f8105f822dc3cb9992d569014a0c7016d436c96a260ea2584eba67dca6f`, `ev_226fbcfd…`, `ev_98165f9a…`, `ev_10a268ee…` | FIXED CODE | Moved to session tests; feeds decoded 4040 frames through `OnlineSession::apply_rank_update` (last_rank_places changes), asserts verdict/frame/painted banner unchanged, then flips the 4018 result byte Win→Lose and asserts frame 2 + pixels change. Red: old team-total path gave Battle(Other). |
| `result_retry_restages_the_walked_loading_cover_from_the_second_4011` | RETRY 4010 static; 4011 captured body; cover archive data; `ev_82c48cce…` | CONFIRMED | Doc comment expanded with ev; cover pixel archive-pinned. |
| `result_retry_restarts_with_a_full_life_bar_and_stays_in_playing` | RETRY reset `0x53fd30(1)` life1000, `0x540110(0)`; `ev_a687d4d0…` | CONFIRMED | Doc comment expanded with ev. |
| `result_entry_submits_live_tally_then_finalizes_and_exits` | 4016 `FUN_004dd460` cases 0xfb0/0xfc9/0xfb5 + floor life byte; `ev_c96b45fc…`, `ev_68e06c20…` | CONFIRMED | Doc comment added above #[test] with fresh evs + chain. |
| `chart_end_walk_reaches_result_and_posts_4016_without_a_fixed_clock` | 4016 body builder `FUN_004dd460` case `0xfb0` (24 bytes); 4041 `0xfc9`/4021 `0xfb5` header-only empty (`FUN_004c2f00` repeats); song end `FUN_00575d70` -> `FUN_0057a240` sentinel at closing node -> `FUN_00577630` list drain -> `FUN_0056e170` case 10 `+0x3c=4` -> `FUN_004ea8b0` -> `FUN_004eb0e0` (4016, phase 7) -> `FUN_00477990` CStateResult; `ev_d739eedf…`, `ev_f4eaae0f…`, `ev_37e02d82…`, `ev_70fb2357…`, `ev_b175249e…`, `ev_4b65c383…`, `ev_9adb723e…`, `ev_dde2a3c7…` | FIXED CODE | Staged a 240 BPM one-measure list closing at ms 1000/tick 192 on the joined session; wall-clock paint at 950 ms stays Playing and 1050 ms (below the retired 1502 ms floor) lands on Result and posts one 4016 with cool 3/miss 0. Red: old rule stayed Playing at 1050 ms; green passes. |
| `empty_life_arm_posts_the_pinned_game_over_tally_body` | 4016 layout static; life-zero Result trigger capture-pinned; `ev_c96b45fc…` | OPEN DEVIATION | Doc comment added; OPEN life-zero trigger with next stopped-state watch. |
| `two_scripted_clients_reach_chart_end_and_both_submit_4016` | 4016 once per client static; chart-end leg capture-pinned; `ev_c96b45fc…` | OPEN DEVIATION | Doc comment added; next qualified paired-client chart-end capture. |
| `result_ui_has_no_submitter_marker_from_4017` | 4017 forwards `<8` member slot; no Result consumer negative prior/OPEN | OPEN DEVIATION | Existing OPEN comment; next evidence step #916 unchanged. |
| `score_submission_traces_a_valid_submitter_and_drops_slot_eight_or_more` | `FUN_0055fba0` member `<8` guard; `ev_a687d4d0…` | CONFIRMED | Doc comment added above #[test] with fresh ev + chain. |
| `rank_update_traces_the_eight_place_bytes_from_the_gateway` | 4040 `FUN_00559a60` -> `0x5414a0` stores `+0x217d`; `ev_a687d4d0…`, `ev_763692f4…` | CONFIRMED | Doc comment added with fresh evs + chain. |
| `result_rank_column_ignores_the_4040_place_bytes` | 4040 writes `+0x217d`; rank column `+0x10d2c` from 4018 team pass; `ev_763692f4…`, `ev_fa1e525b…` | CONFIRMED | Doc comment moved above #[test] with fresh evs; exe two-member replay stays OPEN note. |
| `result_drain_folds_server_totals_into_battle_verdict` | 4018 result byte store record `+0x2166` (state `+0x21d2`) via `FUN_005411a0` `0x54126a`-`0x541279`, read by `FUN_004c3120` (`0x4c31c7`/`0x4c3209`/`0x4c32fd`/`0x4c3340`); `ev_226fbcfd…`, `ev_98165f9a…`, `ev_10a268ee…`, `ev_c21d101e…` | FIXED CODE | 4018 rows now stage local total 50000 ahead of peer 100 but local result byte Lose; asserts Battle(Lose)/frame 2. Red: old team-total path gave Battle(Win); green passes. |
| `result_drain_stages_4018_rows_into_exe_record_fields` | 4018 head `0x55fbe0`, row reader `0x5411a0`, `+0x30` setter `0x5400b0`; `ev_c96b45fc…`, `ev_a687d4d0…` | CONFIRMED | Doc comment updated with fresh evs. |
| `result_rows_read_the_two_staged_4018_member_records` | row painter columns/add; 4018 reader; `ev_56852ee4…`, `ev_c96b45fc…` | CONFIRMED | Doc comment updated with fresh evs. |
| `result_wire_replay_names_the_retry_back_and_battle_entry_shapes` | RETRY/BACK/battle entry empty 4010/4021/4042 bodies `FUN_004c2cf0`/`FUN_004c2f00`; `ev_82c48cce…`, `ev_c96b45fc…` | CONFIRMED | Doc comment updated with fresh ev + chain. |
| `result_back_press_sends_the_pinned_exit_playing_body` | BACK 0xfb5 + entry drain 4021 empty; `ev_82c48cce…` | CONFIRMED | Doc comment added above #[test] with fresh ev + chain. |
| `result_back_settles_in_waiting_without_a_second_4022` | BACK `0x17200005` → `0xfb5`; 4022 `FUN_00560160` installs state 5; count-up settle + 10,000 ms timer `FUN_004c28e0`/`FUN_004c1730`/`FUN_00411ea0`; `ev_226fbcfd…`, `ev_47e931ae…`, `ev_d0cebf90…`, `ev_b5b2bf4b…` | FIXED CODE | Legacy name (inverted): removed invented no-answer Waiting settle; test holds Result across 4 paints without 4022. Timer guard `result_settled_panel_auto_presses_back_after_10_seconds` pins the count-up (counter 1 -> 102 > `0x65`) and strict >10,000 ms auto-BACK. Red: old settle went Waiting; old timer fired before count-up. |
| `owner_flow_fail_then_waiting_then_tutorial_does_not_crash` | entry/fill static; life-fail trigger capture-pinned; `ev_82c48cce…` | OPEN DEVIATION | Doc comment expanded with ev; life-fail arm OPEN with next stopped-state watch. |
| `settled_solo_result_back_sends_4021_and_lands_in_waiting_after_4022` | BACK 0xfb5 / `0x1bbd` answer; state-5 install prior pin (`ev_e13ae152…`), test doc has evs | CONFIRMED | No change; existing live chain + evs retained (4022 state-5 pin not re-read this pass). |
| `guest_tally_stages_the_lose_result_byte_and_leaves_to_room` | `FUN_004c3120` reads local 4018 result byte (state `+0x21d2` = record `+0x2166`); writer `FUN_005411a0`; `ev_226fbcfd…`, `ev_10a268ee…` | FIXED CODE | Scripted gateway sends the guest's 4018 Lose row through `apply_score_completed`; asserts staged record is Lose and verdict is Battle(Lose)/frame 2 despite the local total leading. Red: old team-total path gave Battle(Win). Renamed from `guest_tally_stages_winning_teams_and_leaves_to_room`. |

## Code changes outside the row set

- `crates/o2jam-shell/src/screens/game/mod.rs`: `result_score_cell` now
  uses 32-bit wrapping add (exe `0x4c3ca9` add, `ev_8ec14800…`), and
  `saturate_rank_score` became `result_score_word` (low 32-bit word, exe
  32-bit field). This also fixes the row-score/long-note overflow path.
- `crates/o2jam-shell/src/screens/paint/result.rs`: `result_score_field`
  returns the low 32-bit word instead of saturating.
- `crates/o2jam-shell/src/screens/paint.rs`:
  `result_numbers_clamp_at_the_32_bit_field` was rewritten to pin the
  wrapping low-32 value (old assertion expected saturation).
- `crates/o2jam-shell/src/screens/game/result_records.rs`: unsigned team
  total comparison; added `result_member_ranks_order_totals_as_unsigned_words`.
- `crates/o2jam-shell/src/screens/game/mod.rs`: `result_verdict` now counts
  the pinned active/finish member count (local member only when its
  `playing_state == 0`, plus present non-local seats with `playing_state == 0`);
  test extended for both local and peer `playing_state` exclusions.
- `crates/o2jam-shell/src/screens/side.rs`: `SelectMusicSong::set_rank` now
  writes only a higher grade; added `rank_record`/`RANK_TABLE_RECORD_BYTES`
  production model used by the grade-table test.
- `crates/o2jam-shell/src/screens/messenger.rs`: `result_event_page` uses
  `(selector & 0xffff) == 0` for hot-time (16-bit load/MOVZX at `0x4c1f87`/`0x4c1f94`);
  tests add 0x8000_0000 HotTime and 0x8000_0001 TicketAdd.

## OPEN section and next evidence steps

1. **Verdict source (win-flag byte `+0x21d2`, role word `0x77ee86`,
   mode `0x7789e6`).** Fresh REA pins the writer: `FUN_004c3120` reads
   state `+0x21d2` (four loads `0x4c31c7`/`0x4c3209`/`0x4c32fd`/`0x4c3340`,
   `ev_98165f9a…`), which is member record `+0x2166` under the state
   `+0x6c` table base (`FUN_004c2390` copies `0x77ee90` there). The 4018
   row reader `FUN_005411a0` stores the wire result byte at record
   `+0x2166` (`0x54126a`–`0x541279`, `ev_10a268ee…`); the 4018 head
   `FUN_0055fbe0` commits it (`0x55fddf` local copy / `0x55fe66` direct,
   `ev_c21d101e…`). Value 1→frame 1, 2→frame 2, else→frame 3; no
   client-side team-total sort exists. `result_verdict` now reads the
   local admitted 4018 `result` byte. Remaining OPEN: the role word
   `0x77ee86` writer (whole-image scan finds only reads; shell stands in
   Challenger for an admitted local row), mode byte `0x7789e6` mapping,
   and a paired #378 Result frame. Next step: stopped-state read of
   `0x77ee86`/`0x7789e6` at Result and one paired frame.
2. **Battle rank zero visibility and row gate.** `FUN_004c49a0` writes
   1/2/0 for battle buckets; `FUN_004c3b40` prints the rank byte with `%d`
   at 2+ players with no zero test (`ev_8ec14800…`). Whether a zero row is
   reached depends on the OPEN fill member gate (`+0x219c`/`+0x2130`) and
   member-id selection. Next step: a 3+ team Result capture and a
   stopped-state read of member fill ids `+0x4350` and `+0x10d2c`.
3. **Peer row composition and rank column fallback.** Exe rank column is
   computed at `+0x10d2c` by `FUN_004c49a0` from 4018 records
   (`ev_fa1e525b…`); the shell PeerBars fallback is removed, and 4015
   place bytes (`+0x217d`, `ev_dc377f81…`) never reach the column.
   Record nickname is at `+5` and seat byte at `+0x31` from the 4043 table
   (not written by `FUN_005411a0`). Shell peer rows still use joined-room
   names/team bytes; the record-less number path stays OPEN. Next step:
   two 4018 rows + 4043 table capture; record painted rank digits and peer
   names in one two-client Result frame.
4. **4015 rank fixture semantics.** Fresh `FUN_0055fa20` (`ev_b86e5b9c…`)
   loops eight packet bytes × eight member slots and stores the outer place
   index via `0x5414a0` at `+0x217d`; the shell scripted fixture matches
   synthetic holder bytes and skips zero bytes. Next step: one logged live
   4015 (or 4040) packet with real seat ids from a two-client game.
5. **Web arm mode/selector writers.** `FUN_004c1b90` skips both arms at
   `0x77ee84 == 2`, chooses `hot_time.php` at selector 0 and
   `ticket_add.php?USER_INDEX_ID=` otherwise (`ev_82c48cce…`,
   `ev_c976a11b…`, `ev_73cc8e03…`); the writers of `0x77ee84`/`0x77ee50`
   and the shell Live->2 mapping stay OPEN. Next step: stopped-state read
   at Result entry in solo and battle, plus one ticket page request-line
   capture.
6. **Life-zero / early Result, give-up; wall-time chart end settled.**
   Wall-time chart end is now static: the chart loader builds the
   per-measure tuple list (`FUN_00571d60`), the song clock calls the
   tempo interpolation (`FUN_00575d70` -> `FUN_0057a240`, whose closing
   node returns the `1.0e9` sentinel), the scan `FUN_00577630` drains
   the list against `max(0, now_tick - +0x884)` and sets `+0x828 = 4` +
   sink event 10, and `FUN_0056e170` case 10 writes `+0x3c = 4` into
   the 4016/phase-7/CStateResult chain. The shell stages the same list
   and ends on the closing-node ms (with the legacy `last + 1500`
   fallback only for synthetic charts that never staged chart timing).
   Life-zero and give-up remain capture-pinned shell rules; no exe
   life-zero transition was found. The BACK no-answer settle is removed:
   Result holds until the 4022 answer, and the count-up + 10,000 ms
   auto-BACK timer is pinned from `FUN_004c28e0`. Next step: stopped-state
   watch on game `+0x3970`/`+0x3c`.
7. **Archive-pinned geometry and presentational guards.** Frame anchors,
   button rects and body ink come from shipped `.bnd`/`.ojs` data; the
   small-frame GDI rule and shot downscale companion are ADR-0003 shell
   presentation. Next step: one rendered compare against the exe reference
   (never a constant change from a screenshot alone).
8. **412/4018 record-less row and 4017 negative.** `result_ui_has_no_submitter
   _marker_from_4017` and the record-less peer rows keep their existing
   OPEN/#916 next-step notes.
