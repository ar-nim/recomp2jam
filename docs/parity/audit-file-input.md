# `o2jam-file` + `input-drive` test audit (7.55; static-first)

Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). Method:
`docs/parity-method.md` (static-first) and
`docs/live-path-reachability.md`. Every assigned test was checked against
fresh REA reads; existing docs and evidence comments were not used as the
oracle. VA = file offset + `0x400000`.

Verdicts:

- `CONFIRMED` — assertions match the exe static rule, constant, order,
  condition, or file layout consumed by the exe.
- `WRONG TEST` — the test/comment contradicted the exe; test corrected and
  kept red-capable.
- `WRONG CODE` — production diverged from the exe; fixed at root cause and
  pinned by the test.
- `OPEN DEVIATION` — asserted behaviour is not statically traceable
  (harness/OS adapter, synthetic codec/fixture, strict parser rejection
  with no exe equivalent, or unimplemented). No OPEN row claims exe parity;
  the next evidence step is named in the row or the OPEN section below.

Assigned scope: every test under `crates/o2jam-file/src` (all files
including `tables/`) and `crates/input-drive/src` (`backend.rs`, `lib.rs`,
`log.rs`, `script.rs`, `x11.rs`). Enumerated: **248** tests — `o2jam-file`
222, `input-drive` 26.

## Fresh evidence index

- `E1` `ev_a5817cb713f962c1b1461a073ea3f4f17918c8b9867ecaa885c0e7384a0c3b26`
  — `FUN_0054e7c0` OJM magic/descriptor sniffer (M30/OMC/OJM; version
  float path).
- `E2` `ev_a45953a6bbf0f6042ba107783b935c5ebd06235f774f4fc817c08b1669dbfdc2`
  — `FUN_0054e930` OJM header/flag disk read (`0x14`/`0x1c`, counts
  `+0x16c/+0x16e`, flags `0x110` thresholds `0x20005/0x20006/0x20008`).
- `E3` `ev_92439b55fdcea23671b0a7c857fed430fe61224e509a91c340cf70eb7b1c532a`
  — `FUN_0054eca0` entry fetcher (`0x34`/`0x38`/`0x24` entries, counts,
  seek `+0x174`).
- `E4` `ev_6c74602ba70f5449b8ad001e3d406ab647cd2b1a2f0f510585dba11ea3917bbd`
  — `FUN_0054f580` sample dispatch (16/17-way, NOT, mirror, XOR; no swap).
- `E5` `ev_6399f0526df06d11d256a4ad00a89060852a8afe0fe4c93ff714338510e2e292`
  — `FUN_0054f860` 16-way de-interleave (row `size % 16`,
  `DAT_0067f1d0`).
- `E6` `ev_dbc6ab2ff2d940e86c97f63b988f452a2db38a19ce42844c2bd70a7b37635d88`
  — `FUN_0054f920` 17-way de-interleave (row `size % 17`,
  `DAT_0067f3d0`).
- `E7` `ev_4cc24d613efc4f3478c37167551ab1267b3a950bad10fdfffc7cf414844f1e93`
  — `FUN_0054f9e0` NOT cipher (key2 0..7, reset key1 from ciphertext).
- `E8` `ev_ba93f6b8155af5445962d904e6a82259f8e4dcc6806f8fae78f58556ad4982de`
  — `FUN_00412180` new-format OJN reverse/XOR decrypt.
- `E9` `ev_1a58ed8fb4d0a4740652880120e303acbbf623ea6805bd75e319354eb50a4f02`
  — `FUN_005718b0` select validator (length 300, tag +4, requested-id
  mask only, last measure `<0x12d`, FISTP version, key check, `0x6d`
  stride table).
- `E10` `ev_7777e70436d8587c8de7113fe7feb1063792ae6a3f8f2ad20282aafcb99cbfa3`
  + `ev_fa9db9dfba4f1b58a43a560108eecb593194f9b5975a5e98aeffa5d4f9c68f28`
  + `ev_2f008b1b84400994aeb98df7a9dfebbe77d3592a509e0646833eb25d0c76ac3e`
  — `FUN_005758e0` key check, its FISTP trunc assembly, and the
  `0x680104` 8-word table.
- `E11` `ev_984e0c048fa73a3be2576c81eb75d87179ed262a9114788c4efb2e8dbecf0899`
  — `FUN_005734e0` song-bank loader (entry `+0x2c` id, `+0x28` bit31,
  `+0x3e8`, `+0x20` presence).
- `E12` `ev_faa168c38351cb5b5dd8c7c34904694a769970060c3ce32d86128cc0e525b482`
  — `FUN_00548640` rect selector (`code & 0xfff - 1`, bounds, zero rect).
- `E13` `ev_7589dcf9c8d2d211c3d9b0c31ff52dd10f7d9dbbb09e24ce098ec5ffa61007ce`
  — `FUN_004e7850` `_` sprite applier (`strncpy` name+1 len strlen-5,
  `%s%d_%d.ojt`, `%s.ojt`, `%s%d.ojs`, `%s%d.%s`).
- `E14` `ev_aaf44b46f90c0bb0432ca1d99eb4287c3eaabb8c6e0b757c4f69663a6d065e50`
  — `FUN_0040a9c0` OPI entry lookup (`0x98` stride, name at +4, kind==1,
  `__stricmp`, first table match).
- `E15` `ev_0d44ad693fdba79e678c89a360f5b01b8b54f8c8375798c890043c7596d0a383`,
  `ev_62b1d516e6c7c79b2a3c3916cc718ea2e76a5fb0f7108166f6a6f14fcd922ee9`
  — `FUN_004f8b80` staging format/prefix (`o2ma`, `MUSIC\Temp\`,
  `%s%d_%d`) and rodata strings.
- `E16` `ev_5fdebaf6c2c15c28d16d3f78df851f75ac6f0c509fed637fc443dcd75ed839dc`
  — `FUN_0054d460` codec header gate (channels 1/2, bits 8/16).
- `E17` `ev_5e57f6028e02e403629e5c4e5c62b2d2ec95ca996354a404a196af49d2f45910`
  — `FUN_0054db40` Vorbis decode (no post-decode channel gate seen).
- `E18` `ev_06489cc945921471d125cb0b362453d4dd1e28c1200ab79f6254eb2bbed62dc5`,
  `ev_f3168c3aeba653c28b0deebd614b3527a5e66611eeb922deef6f942e32480a5f`,
  `ev_db70117e04e0e96379af686e8ac0c4ff6174daf7091caf03b5590557f23573f0`,
  `ev_96ba577d4532d8ca00ee5927f545424fa5554e9dd45b97c9d08d3567e2c5a0bd`
  — `FUN_0047c510` music scan/range/`0x8000`, assembly, `FUN_00540130`
  count, `FUN_00540150` packed seat store.
- `E19` `ev_4f54f38f702e2253198acc6d8cfb4c19a7ebed82362abdcc223b1a6a40ee4e41`,
  `ev_349fd54e791d059a28af07e930a103aa62ca2e0913e9a154ae2bb92a363a8091`,
  `ev_60fab9f3923357051a15a66a11c300394aa60d9c85c60648b5fafd8c2a43e79b`,
  `ev_5275ebd1a0582e9856a3035b22a3b523bb8736210c787218c1d208ddf226cc1e`,
  `ev_f9dd7cb969eff11fc284c858c917234670d33bad56c5f38dd3852f59a7e95e25`,
  `ev_9dc6f65be096f30f0ac2f0068cb12d5c99153e767f2debdc72b5d20676e50344`,
  `ev_c4d3f92d998adcc5d0e3b4908385c1a0d2628283f01933d47ddddf64af8ee981`
  — `FUN_00479f90` OJNList loader (count + 300-byte records + nine
  tables), `FUN_00571d60` chart parser, `FUN_0047b370` date-row parser,
  and table-8 slot stores.
- `E20` `ev_1c6bdce33f724aa4b6c1f3ecc7beea4ad1113b0fbc39a77687cad50ccf6c471e`
  — `FUN_00548450` `.bnd` loader (magic `-1`, u16 count, count*16 bytes,
  trailing ignored).
- `E21` `ev_4e4873094ed7fccd25c2e68b6ec79dfd53e6512a6d27c24990489af3d99bfc29`
  — `FUN_00406360` CP949 conversion (`MultiByteToWideChar` codepage
  `0x3b5`).
- `E22` `ev_6466fb601611587ba8b115df68fa1343f365bc71255ce89615a2e8a312f73fbb`
  — `FUN_004441f0` select-entry builder (`0x238` entries, difficulty
  indexed read).
- `E23` `ev_5374ab22b0420b1dd7fe2528cb3c242fdbfc0c155fb9754fce61e4c60c2bd4d0`
  — `FUN_00529230` card renderer record `+0x24`/`+0x28`.
- `E24` `ev_ccac30908a70b5a494acffac6535cab517f350eaa5019ca7d0d2a57f77989df9`,
  `ev_f78a557d664acb358fc39204b34fb46cb4716935439d4f1b662df1c0a28c177c`
  — `FUN_0052cff0` Itemdata loader and its row-byte reads.
- `E25` `ev_7ee4ee0a48fc5b0723561c3aaf79a5706a9df3231dbb637db297819e32cdedd9`
  — `FUN_0053ad10` cart helper (record `+0x10`/`+0x14` price words).
- `E26` `ev_f979f55ea0049d90b5b84aefcce687180633d072a8681b54bbef3772b04ff77b`,
  `ev_aaf550a3cab0705b8ad4cfde6aa885b53e87d701c45bee817b178e2844ce1f9d`,
  `ev_99a076749051f4e443979790c2e0928bfa6413e7fb2bc7d4035895fbeb29fc2b`,
  `ev_2fefab06fbdb7bf1f57696f242a2ceae5a9ad56eed22da6248c2c0262cdb2447`,
  `ev_8cfcbd08d4dfca5e0808503498b9216ac23736abc3633abfa12eade4800fa0fb`,
  `ev_980475be9e4c2b1f64cfe1992060ab2544e004afe9b102c9a1d0318ff35fad6`,
  `ev_dfe975ea50130ffae55866a4d81124b36cd5111d85ef186e6a7e8c9d050f3b79`
  — key-name table bytes/pointers, indexed loads at `0x6454d8`/`0x645538`/
  `0x6455a0`/`0x6455bc`/`0x645524`, and the jamo/letter compare arms.
- `E27` `ev_8e391a2f9abb2a33109715f0dc53287a40456cfe74349474525c265d06c2c117`,
  `ev_052b85f61f781830d595330320d27d99ab2abd3d2a28ba8dc543c9610ba0bd96`,
  `ev_8511e9e0fc000eec8d132658068a2d6bfb588ac5f5c3eb74873952195296cc58`,
  `ev_d9616c344f06509f57d8c2a2a362a537ef43eef85c14917ee3f0fd553b71e981`,
  `ev_6abf3cd69822f54636e31e6bb0027f8c3abeccbcde5c5983f7c6e8803ac53979`,
  `ev_f8f099e731c9fc8004ca7c5be1441cbc6adaf8d13b1923d359578d5ea5c93c0a`,
  `ev_bf82b31e53ddb49e741906d62725bf7c5ac3a6ffd823633bacf3a4096371aab0`,
  `ev_2ee0cea429f9ed7fbe20db43e19a97072d951faad687801135ca46358baa69b0`
  — STEP button constants, 5/6/8-arm filter switches, sentinel stores
  `+0x6bc/+0x6c0/+0x6c4` = 5/6/8.
- `E28` `ev_54c2b6cbc87c9678d2c3b7ad0cd208d2f7325db6db6218a85c30df565c0eafa8`,
  `ev_fdbbf3a40c4e6304242d3e0d99d34efb2a908209bcbd3451d34d137d64957db6`
  — category-1..5 wheel dispatch and `0x238` inline-list count idiom.
- `E29` `ev_646d1105e4c7f3de7e0f8afa63ad136679319a7498ac742485154de201fb9495`,
  `ev_b27cbfa888f8611b7172f3413535cc2c78d2ea4ce36afcefadc12d4858a265ba`
  — `FUN_004249f0` sprite/OJA reader (`0x14` records, `0x0555`/`0x555a`
  compares).
- `E30` frame state getters/setters: `ev_1527e3773bbb6ea898eb666373d78851449cac6bafcfc6832e3fc987e4e5e9fc`
  (`+0x134` dword), `ev_3c47bbb6caeafc684d338aa2b91cb871788f2d6785f3415cb839d82ae3049e20`
  (`+0x11c` word), `ev_f03f603c1bb0fee0384bb02baac87c20ef76cf9ab1030f24bb24f1c9975902b3`
  (`+0x148` dword).
- `E31` `ev_f3dc1dde79128c88c5a83f975a0ef404c5abb0e3e4f99ca1b6a039213dd9f164`
  — `0x680724` chart-mask table `[1,2,4]`.
- `E32` `ev_db70117e…`/`ev_96ba577d…` — local music seat setters.
- `E33` QA follow-up evidence:
  `ev_da42825180d060f874c8decaff991535adcccc9419c525534d948fffd3a35daf`
  + `ev_4a6df93b24c8e0da4222953b1253d9e311c6b288553be109836748bbc1039a05`
  (`FUN_005f7b40` ceil), `ev_e2c240178e55eead1af96e0581c5794d4e5a608daf5e99c940e67a81d1df3d27`
  + `ev_f6c96b0e6651b0f30f0f383eb3660ed39829b44950d083b286484442fed391b6`
  (`FUN_005718b0` returns 1 on key-check pass; table walk is success),
  `ev_f64efff40199ba239222aaf004fb18ce3452e513f44870c0ee25a238ed372cf3`
  + `ev_8a60e75cd36c0a96ed3523aa1fca24f7009e1ffd2b5a83531273d6de94101374`
  (Itemdata loader ignores short-read count), `ev_0865e602b210b973843443a38b4dac0dc8034cc14dd8c09bef25b49bf52511e0`
  (date parser ignores tail), `ev_b08d678f2fa03695c44c8dce96ebb769e8a3e15b4abb4388121fed2d684355a6`
  (music scan strip-4 + `_atol`),
  `ev_869d40c04cd8efa9717b776d55a94d9617fe280129edd8a6947acc636cbe74c5`
  (OPI first name match must have kind 1).
- `E34` P1 format/text closure pass (fresh batch reads on the pinned
  exe): `ev_ee55b87364b5b18d6f0d4805e7eb855ef2ac30bd54adecb87612bcf2a5af9025`
  (`FUN_0054eca0` fetcher / `FUN_0054ebe0` / `FUN_005734e0` song loader /
  `FUN_00550db0` UI loader / `FUN_005703f0` strike / `FUN_0054e930` / `FUN_00551870` /
  `FUN_00551b20` play cache bound); `ev_d158b4875d29c7da6acba4ef4bfbf5a193f211ea1d6c30c8c371910dda3acd40`
  (boot bank table bytes at `0x67f728`); `ev_6b78c673b98a921aa59ad51054015ebfab84e371017103aa1293446d9e853d4d`
  (`FUN_004e7850` stage applier); `ev_7a686bdeb57cbe4f7eb5239afa21e117a15381af621dfb634c0721be3fe1e6a2`
  (`FUN_0040b380` / `FUN_0040b4d0` extension extract / `FUN_00415d40` archive flag /
  `FUN_0040a9c0` table lookup).

## Counts

| verdict | count |
|---|---:|
| CONFIRMED | 90 |
| WRONG TEST | 5 |
| WRONG CODE | 31 |
| FIXED CODE | 3 |
| OPEN DEVIATION | 119 |
| **total** | **248** |

## `crates/input-drive/src` (26 tests — all harness/OS adapter)

These tests exercise the dev-only input driver and X11/XTEST adapter, not
an exe behaviour; the exe uses `GetCursorPos`/window messages
(`docs/input-architecture-128.md`). All 26 are **OPEN DEVIATION** with
next step: gate the live legs against a captured exe-vs-Rust matched pair
and keep the adapter contract separate from parity claims.

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `backend::backend_tests::explicit_override_beats_both_env_vars` | none (harness priority) | OPEN DEVIATION | Next: CLI/env contract only. |
| `backend::backend_tests::wayland_display_selects_the_fixture_arm` | none (harness) | OPEN DEVIATION | Next: harness contract only. |
| `backend::backend_tests::display_alone_selects_the_x11_arm` | none (harness) | OPEN DEVIATION | Next: harness contract only. |
| `backend::backend_tests::empty_env_selects_no_arm` | none (harness) | OPEN DEVIATION | Existing OPEN note; next live matched pair. |
| `backend::backend_tests::auto_backend_ignores_ambient_wayland_display` | none (harness) | OPEN DEVIATION | Next: keep hermeticity fence out of parity claim. |
| `backend::backend_tests::backend_flags_round_trip` | none (CLI spelling) | OPEN DEVIATION | Next: harness contract only. |
| `drive_tests::driven_tap_delivers_both_edges_in_one_sweep` | none (script freeze/sweep) | OPEN DEVIATION | Next: harness freeze contract; exe polls per frame. |
| `drive_tests::driven_frames_arrive_in_script_order` | none (script order) | OPEN DEVIATION | Next: harness contract only. |
| `log::log_tests::press_line_parses_while_release_does_not_count` | none (`input.log` format) | OPEN DEVIATION | Next: log is our harness artifact. |
| `log::log_tests::content_hash_reads_the_newest_frame_for_the_screen` | none (`input.log` format) | OPEN DEVIATION | Next: log is our harness artifact. |
| `log::log_tests::condition_wait_returns_true_once_settled` | none (poll helper) | OPEN DEVIATION | Next: harness helper. |
| `log::log_tests::condition_wait_expires_quietly_on_deadline` | none (poll helper) | OPEN DEVIATION | Next: harness helper. |
| `log::log_tests::missing_log_reads_as_empty` | none (poll helper) | OPEN DEVIATION | Next: harness helper. |
| `script::script_tests::script_replays_frames_in_order_then_empties` | none (script source) | OPEN DEVIATION | Next: harness source contract. |
| `script::script_tests::probe_gesture_keeps_the_tap_inside_one_freeze` | none (probe script) | OPEN DEVIATION | Next: harness probe; exe has no snapshot freeze. |
| `script::script_tests::probe_control_motion_carries_no_edges` | none (probe script) | OPEN DEVIATION | Existing OPEN note; next live matched pair. |
| `x11::x11_tests::x11_game_args_never_opt_into_hardware_audio` | none (our CLI `--no-sound`) | OPEN DEVIATION | Next: adapter option, not 7.55 CLI. |
| `x11::x11_tests::x11_game_args_skip_the_relay_notice_gate` | none (our CLI) | OPEN DEVIATION | Next: adapter option, not 7.55 CLI. |
| `x11::x11_tests::x11_click_plan_encodes_motion_press_release_bytes` | none (XTEST plan) | OPEN DEVIATION | Next: XTEST protocol only; exe receives Windows messages. |
| `x11::x11_tests::x11_motion_plan_encodes_one_event_without_button_edges` | none (XTEST plan) | OPEN DEVIATION | Next: XTEST protocol only. |
| `x11::x11_tests::x11_click_plan_aims_every_event_at_the_same_root_and_point` | none (XTEST plan) | OPEN DEVIATION | Next: XTEST protocol only. |
| `x11::x11_tests::lock_path_names_the_display_lock` | none (X11 lock path) | OPEN DEVIATION | Next: OS adapter. |
| `x11::x11_tests::free_display_starts_at_the_floor_without_a_lock` | none (Xvfb display pick) | OPEN DEVIATION | Next: OS adapter. |
| `x11::x11_tests::fullscreen_window_maps_native_to_root_identity` | none (letterbox map) | OPEN DEVIATION | Next: adapter deviation from exe client-origin poll. |
| `x11::x11_tests::probe_gesture_survives_as_four_x11_frames` | none (XTEST frames) | OPEN DEVIATION | Next: harness script. |
| `x11::x11_tests::x11_arm_routes_click_through_real_game` | our input chain; exe poll differs | OPEN DEVIATION | Next: matched exe/Rust click pair on native display. |

## `crates/o2jam-file/src/data_root.rs` (18 tests)

All 18 **OPEN DEVIATION**: our checkout/runtime resolution policy
(#1174), not an exe rule. Next step: record the exe relative-path
resolution (`Image\...` under cwd/exe dir) and keep these as harness
routing guards.

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `explicit_override_wins_over_the_checkout_fallback` | none (our env rule) | OPEN DEVIATION | Next: harness routing; not exe. |
| `empty_override_falls_back_to_the_checkout_root` | none (our env rule) | OPEN DEVIATION | Next: harness routing; not exe. |
| `unset_override_falls_back_to_the_checkout_root` | none (our env rule) | OPEN DEVIATION | Next: harness routing; not exe. |
| `a_manifest_directory_names_its_checkout_root` | none (our route) | OPEN DEVIATION | Next: harness routing. |
| `a_binary_under_target_finds_its_own_checkout_root` | none (our route) | OPEN DEVIATION | Next: harness routing (#1174). |
| `this_checkout_is_found_from_its_target_directory` | none (our route) | OPEN DEVIATION | Next: harness routing. |
| `a_launched_client_without_a_manifest_dir_uses_its_executable` | none (our route) | OPEN DEVIATION | Next: harness routing. |
| `a_manifest_directory_still_wins_over_the_executable` | none (our route) | OPEN DEVIATION | Next: harness routing. |
| `a_working_dir_with_game_data_is_the_root_without_a_manifest_dir` | none (our route) | OPEN DEVIATION | Next: compare with exe cwd/relative open. |
| `an_executable_ancestor_with_game_data_is_the_root_without_a_manifest_dir` | none (our route) | OPEN DEVIATION | Next: compare with exe exe-dir open. |
| `a_manifest_dir_route_wins_over_a_working_dir_with_game_data` | none (our route) | OPEN DEVIATION | Next: harness routing. |
| `a_manifest_dir_without_game_data_is_not_rescued_by_the_data_routes` | none (our route) | OPEN DEVIATION | Next: harness routing. |
| `with_no_data_anywhere_the_fallback_names_the_working_dirs_install_root` | none (our rule) | OPEN DEVIATION | Existing OPEN note; next #916 policy. |
| `a_directory_outside_a_checkout_has_no_root` | none (our rule) | OPEN DEVIATION | Existing OPEN note; next #916 policy. |
| `lowercase_data_folder_is_recognised` | none (our route) | OPEN DEVIATION | Next: Windows-path data-folder case check. |
| `uppercase_data_folder_is_recognised` | none (our route) | OPEN DEVIATION | Next: Windows-path data-folder case check. |
| `root_without_a_data_folder_has_no_game_data` | none (our rule) | OPEN DEVIATION | Existing OPEN note; next #916 policy. |
| `roots_with_a_parent_component_compare_equal_when_present` | none (our compare) | OPEN DEVIATION | Next: harness path helper. |

## `crates/o2jam-file/src/jpeg.rs` (11 tests)

All 11 **OPEN DEVIATION**: JPEG decode is a pure library contract
(`zune-jpeg`) against the shipped IJG decoder; no fresh exe pixel rule
was extracted and no rendered diff is attached. Next step: one rendered
compare of album-art/cover decode against the exe panel.

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `grayscale_baseline_fixture_decodes_to_mid_gray` | JPEG standard; exe IJG link only | OPEN DEVIATION | Synthetic decoder contract; next rendered diff. |
| `color_444_fixture_decodes_to_neutral_gray` | JPEG standard | OPEN DEVIATION | Synthetic decoder contract. |
| `color_420_fixture_decodes_to_neutral_gray` | JPEG standard | OPEN DEVIATION | Synthetic decoder contract. |
| `progressive_fixture_decodes_to_neutral_gray` | JPEG SOF2 standard | OPEN DEVIATION | Synthetic decoder contract. |
| `decode_rejects_non_jpeg_and_truncated_bodies` | our sniff | OPEN DEVIATION | Strict parser rejection; next exe malformed probe. |
| `sof_walk_reports_baseline_and_progressive` | our scan-class helper | OPEN DEVIATION | Next: correlate with exe IJG scan log. |
| `ojn_cover_stream_decodes_without_the_eoi_marker` | our cover sniff | OPEN DEVIATION | Real 14 charts data; no exe static consumer read. |
| `ojn_cover_rejects_streams_without_the_soi_marker` | our cover sniff | OPEN DEVIATION | Strict parser seam. |
| `decoded_fixture_blits_into_frame` | render blit helper | OPEN DEVIATION | Next: rendered compare. |
| `real_ojn_covers_extract_and_decode` | real archive data | OPEN DEVIATION | Next: locate exe album-art consumer and render diff. |
| `real_album_art_bodies_decode_and_paint` | real archive data | OPEN DEVIATION | PIL-pinned corner; next exe render diff. |

## `crates/o2jam-file/src/lib.rs` (66 tests)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `rejects_empty_input` | `FUN_0054e7c0` E1 rejects <4 | CONFIRMED | Seam error type; no assertion change. |
| `sniffs_candidate_magics` | E1 (`strnicmp` M30/OMC/OJM); E9 tag at +4; E19 magic +8 | WRONG CODE | Removed M32 and offset-0 `ojn` branches; test updated. |
| `rejects_unknown_magic` | E1 returns no format | CONFIRMED | No change. |
| `m30_round_trip` | E2/E3/E11 (`0x1c` header, `0x34` entries, `+0x2c` id) | CONFIRMED | No change. |
| `m30_rejects_truncation_and_bad_magic` | E3 framing + Vorbis OggS | CONFIRMED | Body sniff is seam; framing pinned. |
| `m30_sample_id_reads_ref_word_only` | E11 `FUN_005734e0` reads u16 `+0x2c` | CONFIRMED | No change. |
| `omc_round_trip_with_blank_slots_skipped` | old-variant OMC walk; no fresh static arm | OPEN DEVIATION | Next: trace old-variant OMC entry/skip arm. |
| `ojn_list_round_trip` | E19 count + 300-byte records | WRONG CODE | Parser now count-bounded; fixture has count. |
| `ojn_list_full_fields_parse` | E19 record offsets (header map) | WRONG CODE | Removed bogus unknown0; third slice end pinned. |
| `ojn_list_is_song_filters_dead_slots` | E19 stops at count | WRONG CODE | Rewrote: table bytes no longer parse as dead slots. |
| `ojn_decrypt_round_trip` | E8 reverse + XOR keys/tail | WRONG TEST | Fixture magic moved to +4; crypto confirmed. |
| `ojn_header_fields_parse` | E9/E19c offsets; real Tutorial | CONFIRMED | No change. |
| `ojm_variant_parses_raw_tail` | E1/E3; OJM raw tail | WRONG TEST | Fixture magic moved to +4; parser unchanged. |
| `cross_kind_is_type_error` | E1 dispatch | CONFIRMED | No change. |
| `new_variant_entries_walk_chained_layout` | E2/E3 (`0x38`/`0x24`, counts/offsets) | CONFIRMED | No change. |
| `new_variant_entries_parse_stereo_wav_params` | E3 WAV offsets +32..46 | CONFIRMED | No change. |
| `new_variant_entries_reject_bad_input` | E2/E3 header/truncation | CONFIRMED | Strict parser errors consistent with short stream. |
| `strike_slot_map_uses_mode2_ordinals_and_mode3_high_bank` (was `order_slot_maps_mode2_then_mode3_with_high_bank_alias`) | E34 `ev_ee55b873…`: `FUN_0054eca0` writes fetch ordinal to entry `+0x2c`; `FUN_005734e0` registers mode-2 at ordinal and bit31 mode-3 at ordinal `+0x3e8`; `FUN_005703f0` strike adds `0x3e8` on bit26; `FUN_00551b20` bounds cache `<2000` | FIXED CODE | Root fix: removed flat-order/high-bank alias map; low slots name mode-2 ordinals, high bank names mode-3 ordinals, bound `0..2000`. Test rewritten and red-proved (`slot 2` no longer names `bgsplit-01`). |
| `entry_sample_bytes_bounds_checks` | E3 chunk size; slice helper | CONFIRMED | No change. |
| `recover_new_variant_sample_round_trips_both_lane_counts` | E4-E7 primitives; helper guesses lanes | OPEN DEVIATION | Next: drive lane choice from chart descriptor. |
| `descriptor_selects_lanes_and_not_from_version` | E1/E2 thresholds `0x20005/6/8` | CONFIRMED | No change. |
| `decode_new_variant_pcm_round_trips_synthetic_frames` | E2/E4-E7 pipeline | CONFIRMED | No change. |
| `decoded_odd_stripes_stay_unswapped` | E4 no swap arm | CONFIRMED | No change. |
| `recover_new_variant_sample_passes_raw_and_rejects_garbage` | E4-E7 + OGG CRC (recovery heuristic) | OPEN DEVIATION | Next: use chart descriptor rather than sniffing. |
| `not_decrypt_flips_flagged_bytes` | E7 `(key1<<key2)&0x80` | CONFIRMED | No change. |
| `not_decrypt_resets_key_schedule_every_eight_bytes` | E7 reset at key2>=7 | CONFIRMED | No change. |
| `opi_entries_list_named_files_with_offsets` | E14 (`0x98`, name +4, kind=1) | CONFIRMED | No change; size/offset fields from real walk. |
| `opi_entries_reject_bad_input` | E14 read failure | CONFIRMED | Strict parser rejection; no change. |
| `opi_slots_keep_free_slots_in_table_order` | E14 kind==1 check | CONFIRMED | No change. |
| `opi_slots_reject_stride_running_past_file` | reserved stride data fact; no exe check | OPEN DEVIATION | Next: probe archive loader with bad reserved. |
| `jpeg_body_needs_soi_marker_and_eoi_marker` | our JPEG sniff | OPEN DEVIATION | Next: exe IJG/body probe. |
| `sprite55_parses_chained_images_with_pixel_access` | E29 header/0x14 records | CONFIRMED | No change; strict chain/pad checks are seam. |
| `set_info_parses_rows_and_keeps_trailer` | no fresh SetInfo loader read | OPEN DEVIATION | Next: locate SetInfodata reader. |
| `set_info_stops_at_id_break` | no fresh SetInfo loader read | OPEN DEVIATION | Next: locate SetInfodata reader. |
| `avatar_items_parse_with_sprite_slots` | E24 row walk, 42 slots | CONFIRMED | No change. |
| `avatar_items_reject_count_mismatch` | E24 header count read | OPEN DEVIATION | Strict rows+1 check not exe-verified; next probe. |
| `avatar_items_reject_truncated_row` | E24/E33 loader ignores `FUN_004069b0` byte count | OPEN DEVIATION | Comment added: strict parser rejection, not exe; next exe truncated-row probe (#916). |
| `set_info_rejects_empty_table` | no fresh loader read | OPEN DEVIATION | Strict parser seam; next loader probe. |
| `sprite55_accepts_tag_zero_and_non_raw_sizes` | E29 tag/magic readers | CONFIRMED | No change. |
| `sprite55_rejects_broken_directories` | E29 reads records bulk; no pad/chain check | OPEN DEVIATION | Strict parser checks; next malformed sprite probe. |
| `sprite55_strided_slices_animation_frames` | E29 flat read (C8) | OPEN DEVIATION | Parse-side ×4 grouping; next consumer trace. |
| `rgb555_expands_primaries` | exact expansion not located | OPEN DEVIATION | Next: pixel compare vs exe surface. |
| `bnd_parses_frame_and_control_rects` | E20 magic/count/16B records | CONFIRMED | No change. |
| `bnd_rejects_bad_magic_and_short_records_ignores_trailing` (was `bnd_rejects_bad_magic_and_size_mismatch`) | E20 trailing ignored | WRONG CODE | Removed exact-length rejection; test rewritten. |
| `oja_parses_frame_table_without_slicing_data` | E29 0x555A + 0x14 records | CONFIRMED | No change. |
| `jam_thresholds_parse_even_u16_list` | no JamTable consumer in exe | OPEN DEVIATION | Next: locate numeric consumer. |
| `control_text_decodes_cp949_korean` | E21 codepage `0x3b5` | CONFIRMED | No change. |
| `control_text_rejects_broken_lead_byte` | E21 exe may substitute | OPEN DEVIATION | Strict decoder rejection; next bad-byte probe. |
| `control_list_parses_bound_and_set_sections` | exe string `NUMBER_OF_STATE` + file data | CONFIRMED | No change. |
| `control_list_rejects_malformed_input` | strict text parser | OPEN DEVIATION | Next: probe exe text scanner on bad block. |
| `control_list_parses_empty_bound_and_typo_header` | real file shapes | CONFIRMED | No change. |
| `control_list_parses_stub_and_trailing_comment` | real file shapes | CONFIRMED | No change. |
| `ojn_levels_split_three_slices_with_exact_walks` | E19c slice starts/counts | CONFIRMED | No change; end equality is seam strictness. |
| `ojn_levels_reject_count_mismatch` | E19c reads event count, no end check | OPEN DEVIATION | Our strict slice walk; next malformed chart probe. |
| `ojn_levels_reject_trailing_bytes` | E19c reads event count, no end check | OPEN DEVIATION | Our strict slice walk; next malformed chart probe. |
| `ojn_levels_reject_bad_input` | E8/E9/E19c short/bad magic | CONFIRMED | No change. |
| `ojn_levels_decrypt_new_format_containers` | E8 decrypt + E19c | CONFIRMED | No change. |
| `ojn_lane_of_kind_maps_lanes_two_to_eight` | E19c regular arm kinds 2..8 | CONFIRMED | No change. |
| `decode_note_value_splits_sample_plus_one_and_flags` | E19c raw word split; strike low-1 | CONFIRMED | No change. |
| `ojn_sub_position_places_sixteenths_on_twelve_tick_grid` | E19c `uVar4=192/count`, i*step | WRONG CODE | Replaced exact-divisibility rule; non-divisor pins 27/81. |
| `ojn_level_events_decode_measure_kind_and_values` | E19c event framing | CONFIRMED | No change. |
| `deinterleave_round_trips_synthetic_layouts` | E5/E6 scatter | CONFIRMED | No change. |
| `deinterleave_rejects_unknown_lane_counts` | E5/E6 only 16/17 | CONFIRMED | No change. |
| `exe_frame_index_word_reads_its_pinned_state_slot` | E30/E33 `+0x134` dword | WRONG TEST | Pins literal 0x134 and a >0xffff dword value; proves dword width. |
| `frame_count_word_reads_its_pinned_state_slot` | E30 `+0x11c` word | CONFIRMED | No change. |
| `control_count_word_reads_its_pinned_state_slot` | E30/E33 `+0x148` dword setter | WRONG TEST | Pins literal 0x148 and a >0xffff dword value; proves dword width. |

## `crates/o2jam-file/src/ojn.rs` (17 tests)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `header_fields_parse_from_their_own_slots` | E9/E19c header offsets, real data | CONFIRMED | No change. |
| `tutorial_real_header_values_parse` | real Tutorial header values | CONFIRMED | No change. |
| `ojn_list_korean_title_decodes_cp949` | E19 count + record title +108 | WRONG CODE | Fixture moved to exe count/record layout. |
| `difficulty_slots_read_low_high_and_hard_levels` | E22 `u16[difficulty]` over +20/+22/+24 | CONFIRMED | No change. |
| `tutorial_edge_maps_only_easy` | E22 same | CONFIRMED | No change. |
| `header_rejects_short_and_bad_magic` | E9/E19c | CONFIRMED | No change. |
| `old_format_levels_walk_with_exact_ranges` | E19c slice starts/counts | CONFIRMED | No change. |
| `event_kinds_cover_meter_tempo_lanes_and_backing` | E19c kinds/lanes | WRONG TEST | `ojn_sub_position(1,7)` now `Some(27)` per E19c. |
| `level_note_counts_split_lanes_from_backing` | E19c note classes | CONFIRMED | No change. |
| `level_note_counts_empty_stream_is_zero` | pure helper | CONFIRMED | No change. |
| `level_note_counts_match_tutorial_shaped_blob` | E19c | CONFIRMED | No change. |
| `cover_runs_from_the_last_slice_end_to_eof` | cover offset +296 not exe-traced | OPEN DEVIATION | Next: locate album-art consumer / render diff. |
| `cover_extracts_after_the_new_format_decrypt` | same | OPEN DEVIATION | Next: same; decrypt E8 confirmed. |
| `cover_rejects_offsets_outside_the_file` | our strict bounds | OPEN DEVIATION | Next: malformed chart probe. |
| `cover_rejects_an_offset_that_misses_the_soi` | our sniff | OPEN DEVIATION | Next: locate consumer. |
| `value_class_extraction_keeps_only_backing_kinds` | E19c `+0x504` kinds 9..33 | CONFIRMED | No change. |
| `effect_flag_table_marks_backing_slots_only` | E19c bit26 `(v&0xfff)-1` | CONFIRMED | No change. |

## `crates/o2jam-file/src/loading.rs` (10 tests)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `loading_refusal_comes_from_the_pinned_chart_gate` | E9/E10/E33 stored raw-id compare, ceil-derived word, key pass = refusal, table walk = only success | WRONG CODE | Fixed ceil, keyed-refusal semantics, ids; test updated (2.9/2.95 -> 0x1d; keyed -> Refused). |
| `validation_accepts_a_known_song_and_slot` | E9 table walk checks id/title/counts; our wrapper simplified | OPEN DEVIATION | Next: port full validator row check. |
| `validation_rejects_a_bad_difficulty_slot` | E19c parser range check (not validator) | OPEN DEVIATION | Next: move range gate to parser seam/caller. |
| `validation_rejects_an_unknown_song_id` | E9 table walk; our simplified catalog | OPEN DEVIATION | Next: full validator table walk. |
| `staging_formats_the_temp_extract_name` | E15 `MUSIC\Temp\o2ma{id}[_{v}]` | WRONG CODE | Fixed double-id/case; test pins 2 and level0. |
| `staging_dirs_nest_temp_under_music` | E15 `.\Music` + `.\Music\TEMP` | CONFIRMED | No change. |
| `open_parses_a_minimal_old_format_chart` | E8 decrypt; header/slice walk | CONFIRMED | No change. |
| `decoded_channels_accept_mono_and_stereo` | E16 header gate; E17 no post gate | OPEN DEVIATION | Comment added; next trace post-decode gate. |
| `codec_check_accepts_shipped_pcm_shapes` | E16 bits 8/16, channels 1/2 | CONFIRMED | No change. |
| `codec_check_rejects_surround_and_float_depths` | E16 same | CONFIRMED | No change. |

## `crates/o2jam-file/src/music.rs` (6 tests)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `scan_pattern_names_pack_the_installed_seat` | E18/E33 scan strip-4 + `_atol`, range args, `0x8000` | WRONG CODE | Removed hardcoded 100..887 constants; explicit range API; strip-4/atol pinned. |
| `non_chart_names_stay_out_of_the_seat` | E18 pattern `\music\*.ojn` | CONFIRMED | No change. |
| `variant_suffix_and_directory_prefix_keep_the_same_id` | E18 strtol leading digits; range gate | WRONG CODE | Fixtures moved in range. |
| `seat_holds_one_entry_per_file_and_masks_the_id_to_twelve_bits` | E18/E32 append duplicates; `0x4fff` mask | WRONG CODE | Out-of-range skipped; mask pinned directly. |
| `seat_lookup_answers_by_id_not_by_position` | E18/E32 seat find | CONFIRMED | No change. |
| `chart_mask_reads_the_three_difficulty_bits` | E31 table `[1,2,4]` | CONFIRMED | No change. |

## `crates/o2jam-file/src/ojm.rs` (1 test)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `mode2_ordinals_and_mode3_high_bank_are_distinct_strike_slots` (was `order_slot_fallback_keeps_distinct_slots_exe_collapses_to_zero`) | E34 `ev_ee55b873…`: MODE2 fetch ordinal at low slots; bit31 MODE3 at ordinal `+0x3e8`; play cache bound `2000` | FIXED CODE | Root fix: `OjmTables::resolve_strike_slot` replaces `resolve_order_slot`; red-proved on old map (`slot 2` resolved `bgsplit-01`, `slot 1000` resolved nothing). |

## `crates/o2jam-file/src/pe_resource.rs` (2 tests)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `binary_resource_reads_the_synthetic_payload` | PE resource format; exe `FindResourceA("BINARY",id)` | CONFIRMED | Synthetic PE contract; no change. |
| `binary_resource_rejects_wrong_id_and_truncation` | PE bounds | CONFIRMED | No change. |

## `crates/o2jam-file/src/resolve.rs` (23 tests)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `bound_resolves_from_block_stem_without_hardcoded_names` | E14 `__stricmp` table lookup | CONFIRMED | No change. |
| `bound_returns_none_for_bare_bound_line` | E14 no name | OPEN DEVIATION | Existing seam note. |
| `bound_returns_none_when_stem_has_no_entry` | E14 null lookup | OPEN DEVIATION | Existing note; next trace applier. |
| `pairing_selects_rects_by_code_low_word_minus_one` | E12 `code&0xfff-1` | CONFIRMED | No change. |
| `pairing_ignores_file_position_when_choosing_a_rect` | E12 code ordinal | CONFIRMED | No change. |
| `pairing_gives_missed_ordinals_the_all_zero_rect` | E12 zero rect on miss | CONFIRMED | No change. |
| `pairing_maps_zero_low_word_to_the_all_zero_rect` | E12 wrapped miss | CONFIRMED | No change. |
| `pairing_gives_entries_past_the_table_the_all_zero_rect` | E12 bounds | CONFIRMED | No change. |
| `lookup_matches_case_insensitively_in_archive_order` (was `lookup_prefers_exact_spelling_over_case_fallback`) | E14/E33 first-table `__stricmp`, kind must be 1 | WRONG CODE | Removed exact-first pass; first match with kind!=1 now fails; test updated. |
| `entry_without_sprite_draws_no_art` | no fresh static arm | OPEN DEVIATION | Existing OPEN note. |
| `scrollbar_params_never_hit_the_archive` | scrollbar name rule not static here | OPEN DEVIATION | Next: locate scrollbar-name consumer. |
| `underscore_prefix_defers_before_missing` | E13 `_` arm needs stage | OPEN DEVIATION | Next: wire stage/variant caller. |
| `stage_sprite_names_the_first_backdrop_for_stage_one` | E13/E34 `%s%d.ojs` stage 1 (`FUN_004e7850`, `ev_6b78c673…`) | CONFIRMED | Call updated to the variant-aware signature; assertion unchanged. |
| `stage_sprite_names_the_last_backdrop_for_stage_thirty_six` | E13/E34 stage 36 (`ev_6b78c673…`) | CONFIRMED | Call updated to the variant-aware signature; assertion unchanged. |
| `stage_sprite_formats_out_of_range_stages_without_clamping` (was `stage_sprite_clamps_out_of_range_stages_into_the_exe_range`) | E34 `FUN_004e7850` (`ev_6b78c673…`) formats the stage local verbatim; upstream picker 1..=36 / setter `0x4ad350` rejects low word `>0x24` | FIXED CODE | Root fix: removed resolver clamp; test now expects `Playing_BG0.ojs` / `Playing_BG37.ojs`; red-proved (old returned `Playing_BG1.ojs`). |
| `stage_sprite_keeps_non_ojs_extensions` | E13/E34 `%s%d.%s` + extension extraction `FUN_0040b4d0` (`ev_7a686bde…`); ojs arm is literal lower-case and case-insensitive | CONFIRMED | Call updated; added `_Playing_BG.OJS` → `Playing_BG2.ojs` and `_Note_Miss.OJT` → `Note_Miss2.OJT` asserts. |
| `stage_prefix_resolves_through_the_stage_number_instead_of_deferring` | E13/E14 numbered lookup | CONFIRMED | No change. |
| `stage_resolved_sprite_missing_reports_the_written_reference` | our error classification | OPEN DEVIATION | Next: shell error seam / live probe. |
| `stage_arm_stems_format_the_exe_variant_and_bare_names` (was `stage_arm_stems_needing_more_than_the_stage_stay_deferred`) | E34 `FUN_004e7850` (`ev_6b78c673…`): in-song `Note_Click` → `%s%d_%d.ojt` (variant = `rand()%2+1` with high half, else `DAT_007789e0+1`); `Note_LongCombo`/`Note_LongComboNum` → bare `%s.ojt`; extension `ojs` → `%s%d.ojs`, else `%s%d.%s`; staged `Note_Click` without a variant is `Missing` (no bare `.ojs` fallback) | OPEN DEVIATION | Formatter pinned and red-proved, and the bare-fallback removal is in production; the variant-aware helper/`note_click_variant` has no non-test caller yet. Next: wire the stage-word high-half/effect-toggle/random variant source into staging/PlaySkin. |
| `unshaped_underscore_reference_stays_deferred_even_with_a_stage` | E34 `FUN_004e7850` (`ev_6b78c673…`): `strlen(name)-5` underflows for `_Ab` (length 3) to a huge `strncpy` count; no defined exe format | OPEN DEVIATION | Safe deferral policy; no static outcome exists. Next: guard short `_` references upstream or ADR. |
| `named_sprite_resolves_case_insensitively` | E14 | CONFIRMED | No change. |
| `named_sprite_missing_reports_wanted_name` | our error classification | OPEN DEVIATION | Next: shell seam. |
| `body_slices_size_not_reserved_size` | body reader size use not freshly located | OPEN DEVIATION | Next: decompile archive body reader. |

## `crates/o2jam-file/src/sprites.rs` (13 tests)

All 13 **OPEN DEVIATION**: row-group (`.oji`) and compacted `.oja`
decoders are parse-side reconstructions; exe sprite reader `FUN_004249f0`
(E29) reads flat records and no prefixed/OJA plane codec was located.
Next step: locate the exe decoder or rendered diff for the shipped
bodies.

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `prefixed_walks_row_spans_in_stored_order` | E29 flat reader only | OPEN DEVIATION | Synthetic prefixed codec; next decoder trace. |
| `repeated_y_groups_accumulate_x_runs_on_one_row` | E29 flat reader only | OPEN DEVIATION | Synthetic prefixed codec. |
| `repeated_y_oji_bodies_walk_from_the_archives` | real `.oji` bodies; no exe codec | OPEN DEVIATION | Next: rendered/exe decoder diff. |
| `prefixed_rejects_every_other_layout` | strict parser seam | OPEN DEVIATION | Next: malformed/decode probe. |
| `oja55_walks_planes_and_slices_alpha` | `.oja` compacted codec unlocated | OPEN DEVIATION | Synthetic codec; next exe trace. |
| `oja55_scans_the_plane_base_past_a_leading_block` | same | OPEN DEVIATION | Synthetic codec. |
| `oja55_keeps_untabulated_trailing_bytes` | same | OPEN DEVIATION | Synthetic codec. |
| `oja55_decodes_recordless_trailing_frames` | same | OPEN DEVIATION | Synthetic codec. |
| `oja55_skips_mask_walks_that_stop_above_the_bottom_row` | same | OPEN DEVIATION | Synthetic codec. |
| `oja55_leaves_bottom_free_trailing_blocks_raw` | same | OPEN DEVIATION | Existing OPEN comment. |
| `oja55_rejects_broken_layouts` | strict parser seam | OPEN DEVIATION | Next: malformed/decode probe. |
| `oja_click_bodies_decode_from_the_archive` | real `.oja`; exe reader fixed-plane (C9) | OPEN DEVIATION | Next: locate compacted-frame reader. |
| `oja_jam_body_decodes_from_the_archive` | real `.oja`; exe reader fixed-plane | OPEN DEVIATION | Next: locate compacted-frame reader. |

## `crates/o2jam-file/src/tables/banners.rs` (6 tests)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `step1_banner_maps_each_button_to_its_name_row` | E26 base 0x645524=E19, E27 codes | CONFIRMED | No change. |
| `step1_banner_rejects_sentinel_and_beyond` | E27 sentinel 5, cases 0..4 | CONFIRMED | No change. |
| `step2_banner_maps_buttons_onto_the_seven_name_row` | E26 base 0x6455a0=E50, E27 codes | CONFIRMED | No change. |
| `step2_banner_rejects_sentinel_and_beyond` | E27 sentinel 6, cases 0..5 | CONFIRMED | No change. |
| `step3_banner_maps_each_button_to_its_genre_row` | E26 base 0x6455bc=E57, E27 codes | CONFIRMED | No change. |
| `step3_banner_rejects_sentinel_and_beyond` | E27 sentinel 8, cases 0..7 | CONFIRMED | No change. |

## `crates/o2jam-file/src/tables/keys.rs` (9 tests)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `key_names_decode_letters_and_keep_aliases` | E26 65 pointers, entries 19/50/57 alias | CONFIRMED | No change. |
| `key_names_decode_korean_entry` | E26 CP949 target `전체` | CONFIRMED | No change. |
| `key_names_reject_bad_table_length` | strict parser bound (exe fixed array) | OPEN DEVIATION | Next: probe malformed table. |
| `key_names_reject_bad_offsets` | strict parser bound | OPEN DEVIATION | Next: probe malformed table. |
| `filter_arms_index_the_chosung_entries` | E26 `0x6454d8[arm]` arms0..13 | CONFIRMED | No change. |
| `filter_arms_past_chosung_select_no_indexed_entry` | E26/E26b fixed arms do not index base | CONFIRMED | Fresh evidence replaces stale OPEN note; no assertion change. |
| `letter_search_maps_ascii_uppercase_onto_entries` | E26 `0x645538[ecx]` entries24..49 | CONFIRMED | No change. |
| `letter_search_rejects_non_uppercase_bytes` | E26 letter check (A..Z) | CONFIRMED | No change. |
| `key_names_reject_unterminated_name` | strict parser bound | OPEN DEVIATION | Next: probe malformed pool. |

## `crates/o2jam-file/src/tables/mid.rs` (25 tests)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `mid_table1_parses_ids_and_groups` | E19 t1 count+16B entries -> +0x144/148/14c | WRONG CODE | Count prefix added to parser/fixture. |
| `mid_table1_rejects_bad_group` | loader stores any group | OPEN DEVIATION | Strict domain check; next malformed table probe. |
| `mid_table1_rejects_nonzero_reserved` | loader does not validate reserved | OPEN DEVIATION | Strict parser check. |
| `mid_table1_rejects_short_and_long_input` | strict table length | OPEN DEVIATION | Strict parser check. |
| `mid_table2_parses_count_and_classes` | E19 t2 count+20B -> +0x16c..178 | CONFIRMED | No change. |
| `mid_table2_rejects_bad_count_and_classes` | loader trusts values | OPEN DEVIATION | Strict parser check. |
| `mid_table3_parses_params_and_anchor` | E19 t3 count+16B -> +0x150..158 | CONFIRMED | No change. |
| `mid_table3_rejects_bad_anchor` | loader stores anchor unchecked | OPEN DEVIATION | Strict parser check. |
| `mid_table4_parses_triples` | E19 t4 count+12B -> +0x184..18c | WRONG CODE | Count prefix added; old "triple0=120" was the count. |
| `mid_table4_rejects_short_and_long_input` | strict length | OPEN DEVIATION | Strict parser check. |
| `mid_table5_parses_ids_and_buckets` | E19 t5 count+8B -> +0x190/194 | WRONG CODE | Removed fake head word; count prefix only. |
| `mid_table5_rejects_bad_head_count_and_bucket` | loader trusts values | OPEN DEVIATION | Strict parser check; fixture updated. |
| `mid_table5_category_indexes_five_lists` | E28 5-arm dispatch; E19 t5 offset | WRONG CODE | Fixture updated to exe t5 shape. |
| `wheel_slot_maps_each_label_bucket_to_its_own_list` | E28 cases1..5 via category-1 | CONFIRMED | No change. |
| `wheel_slot_rejects_buckets_outside_one_to_five` | E28 range >4 | CONFIRMED | No change. |
| `inline_list_count_divides_span_by_entry_stride` | E28 `/0x238` idiom | CONFIRMED | No change. |
| `inline_list_count_clamps_inverted_span_to_zero` | defensive clamp | OPEN DEVIATION | Next: exe backward-span probe. |
| `search_arms_select_their_doubled_initials` | E26b jamo slots, E26c arm guards | CONFIRMED | No change. |
| `search_arms_without_doubled_form_select_none` | E26c no fixed partner | CONFIRMED | No change. |
| `ojn_list_params_split_the_whole_file_at_the_record_boundary` | E19 count+records offset 168604 | WRONG CODE | Fixture/offset updated to exe layout. |
| `ojn_list_groups_split_the_whole_file_at_the_record_boundary` | E19 same | WRONG CODE | Fixture/offset updated. |
| `ojn_list_labels_split_the_whole_file_at_the_record_boundary` | E19 same | WRONG CODE | Fixture/offset updated (168604). |
| `mid_region_parses_all_tables_and_footer` | E19 t1..t5; no footer | WRONG CODE | Removed fake footer; name kept historical. |
| `mid_region_rejects_bad_magic_and_footer` | strict count checks | OPEN DEVIATION | Fixture updated; count-check strictness OPEN. |
| `mid_region_rejects_short_and_long_input` | strict region length | OPEN DEVIATION | Strict parser check. |

## `crates/o2jam-file/src/tables/patch.rs` (10 tests)

Fresh REA of `FUN_00479f90` (E19) showed the old "patch index/patch
section" model was a 4-byte-shifted misread; tables 8 and 9 are 562-row
count-prefixed tables and table 9 is consumed by `FUN_0047b370`. Parser
and all 10 tests were rewritten to the exe layout.

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `patch_index_parses_markers_and_ids` | E19 t8 count+(song_id,marker), +0x1ac/+0x1b0 | WRONG CODE | Rewrote parser/test to count-prefixed song_id+marker rows. |
| `patch_index_keeps_unknown_marker_word` (was `patch_index_rejects_unknown_marker`) | E19/E32 no marker validation | WRONG CODE | Renamed; asserts unknown marker preserved, not rejected. |
| `patch_index_rejects_empty_and_partial_input` | E19 stream loop bound | WRONG CODE | Rewritten to count-prefixed table; strict empty/partial checks. |
| `patch_section_parses_id_date_and_tail_words` (was `patch_section_parses_header_records_and_truncated_tail`) | E19 t9 28B + date parser `FUN_0047b370` | WRONG CODE | Rewritten: id/date/tag/;HD/const per row. |
| `patch_section_requires_exact_count` (was `patch_section_counts_exact_records_without_tail`) | E19 t9 count | WRONG CODE | Renamed/rewritten to one count+record. |
| `patch_section_mirrors_real_record_shape` | E19 real t9 562×28B | WRONG CODE | Rewritten to 562 date records. |
| `patch_section_rejects_count_mismatch` | E19 count loop | WRONG CODE | Strict count/length check rewritten. |
| `patch_section_reads_tail_magic_and_const` (was `patch_section_rejects_bad_record_magic`) | E19; FUN_0047b370 ignores tail | WRONG CODE | Renamed; asserts preserved tail bytes. |
| `patch_section_preserves_non_constant_words` (was `patch_section_rejects_bad_const_word`) | E19/E33 date parser ignores tail | WRONG CODE | Rewritten to mutate tail to 0x1234_5678 and assert it parses/preserves. |
| `patch_section_preserves_date_and_tag_text` (was `patch_section_rejects_bad_date_and_tag`) | E19/E31 | WRONG CODE | Renamed; asserts raw date/tag preserved. |

## `crates/o2jam-file/src/tables/shop.rs` (5 tests)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `purchase_kind_reads_the_class_byte_and_never_guesses` | E24 loader row bytes; class consumer branch not located | OPEN DEVIATION | Next: find executable branch using catalog `+0xd` class. |
| `price_words_read_the_two_exe_record_offsets` | E24/E25 record `+0x10`/`+0x14` | CONFIRMED | No change. |
| `installed_purchase_kinds_pair_with_exactly_one_price_word` | data correlation; class semantics OPEN | OPEN DEVIATION | Next: same class-consumer trace. |
| `installed_new_arrival_rows_carry_the_exe_card_percentages` | E23 record `+0x24`/`+0x28`; real table | CONFIRMED | No change. |
| `costume_bonus_words_read_the_exe_pinned_prefix_offsets` | E23/E24 prefix bytes 22/26 | CONFIRMED | No change. |

## OPEN section — next evidence steps

1. **Input-drive/X11 adapter (26 tests)**: these are dev-only harness
   contracts; the exe polls `GetCursorPos`/window messages. Next: one
   matched exe-vs-Rust live input pair on the native rig and split adapter
   guards from parity claims (no exe parity claimed).
2. **Runtime data root (18 tests)**: our checkout/override resolution
   policy (#1174). Next: pin the exe's relative `Image\...` resolution
   against a launched-directory capture; keep these as harness guards.
3. **JPEG/albums (11 tests)**: decoder is `zune-jpeg`; exe uses its IJG
   build. Next: rendered cover/album diff against exe frames.
4. **Sprite `.oji`/`.oja` codecs (13 tests)**: prefixed row-group and
   compacted `.oja` plane decoders are parse-side reconstructions; exe
   `FUN_004249f0` reads the flat container only. Next: locate the exe
   row-group/compacted-frame decoder, or document a rendered deviation.
5. **Strict malformed-input parser rejections** (numeric/structural
   negatives in `lib.rs`, `keys.rs`, `mid.rs`, `patch.rs`, `ojn.rs`,
   `sprites.rs`, `jpeg.rs`, `control_list`): the exe stream readers often
   read a declared count/length and ignore or fail later rather than
   applying our exact-length/domain checks. Next: probe each parser with
   the same malformed seed through the exe loader (or keep as documented
   shell strictness).
6. **OJN album cover offset (4 tests)**: cover extraction from header
   `+296` is a real-file data walk; no exe consumer was read fresh.
   Next: locate the exe select/album cover reader and diff a rendered
   album panel.
7. **OJN slice exact-end checks (2 tests)** and **OJNList extra-field
   semantics** (`unknown1`, `const100`, `flag96`, param/anchor/table-4/6/
   7/8 meanings): exe parser reads event counts and ignores slice ends;
   extra fields remain stored/unconsumed. Next: malformed-chart probe and
   per-field consumer search.
8. **OJM recovery**: `resolve_strike_slot` now mirrors the exe
   low-bank mode-2 / high-bank mode-3 map (E34); `recover_new_variant_sample`
   remains a reconstruction helper for body decode (chart version
   descriptor still the next lane step).
9. **SetInfo table / Shop class byte / Scrollbar names / Jam thresholds /
   post-decode channel gate**: no fresh exe consumer arm located. Next:
   locate each reader (`SetInfodata`, catalog `+0xd` branch, scrollbar
   name rule, `JamTable` numeric consumer, `0x54d460` post-decode
   channel check).
10. **`validate_selection`**: simplified catalog lookup vs
    `FUN_005718b0`'s `0x6d`-word table walk (id, title, counts). Next:
    port the full table-row comparison.

## Changes landed by this audit

- `o2jam-file` `detect_kind`: removed M32 and offset-0 `ojn` acceptance;
  OJM family is case-insensitive three-byte M30/OMC/OJM (`E1`).
- `parse_ojn_list` / `OjnListEntry`: exe layout (`u32` count + 300-byte
  `.ojn`-header records) with legacy synthetic fallback; removed
  `unknown0`; added third slice end; `is_song` kept as filter (`E19`).
- `parse_ojn_levels` unchanged; `ojn_sub_position` now uses integer
  `192 / count` step (`E19`).
- `check_exe_select_header`: exe tag compare, requested-id-only mask,
  ceil version (`E33`), `FUN_005758e0` key checksum (`E9`, `E10`).
- `stage_extract_name`: `MUSIC\Temp\o2ma{id}[_{v}]` (`E15`).
- `installed_music`: removed hardcoded 100..887 constants; added
  `installed_music_in_song_range` and shell range from `OJNList.dat`
  min/max; exe stem strip-4 + `_atol` parsing (`E18`, `E33`).
- `loading` validator: ceil-derived version (not trunc), key-check pass
  returns refusal (not Current), table walk is the only success arm
  (`E33`).
- `find_opi_entry`: first table-order case-insensitive match; kind!=1
  fails without continuing (`E33`).
- State slot tests pin literal offsets 0x134/0x11c/0x148 and dword vs
  word width (`E30`).
- `parse_bnd`: trailing bytes ignored like `FUN_00548450` (`E20`).
- P1 format/text pass: `OjmTables::resolve_order_slot` replaced by
  `resolve_strike_slot` and `recomp2jam::loading::load_sound_bank` keys
  mode-2/mode-3 per the exe map (`E34`); `resolve_stage_sprite` no longer
  clamps the stage and formats the exe in-song `Note_Click` variant /
  bare LongCombo names; `resolve_sprite_entry_with_variant` and the
  archive loader variant path were added.
- `parse_ojn_mid_region`/tables: count-prefixed exe layout, no fake
  footer/head (`E19`); table 4/5 framing corrected.
- `tables/patch.rs`: rewritten to exe tables 8/9 (`E19`, `E32`).
- `state_dword_at` added for dword state slots (`+0x134`, `+0x148`);
  frame count stays u16 (`E30`).
- `docs/file-formats/ojn.md` and `completeness-matrix.md`: corrected
  OJNList layout/tables and non-dead date table.
- Dependent test fixture updates: `recomp2jam/src/loading.rs` extract
  name expectation; `o2jam-file/tests/malformed_corpus.rs` OJN magic at
  +4.

## Not verified / limits

- JPEG pixel decode was not compared against the shipped IJG path
  (library contract only).
- No rendered diff was run for the X11 input arm, album art, covers, or
  sprite/OJA codecs; current JPEG/OJA rows stay OPEN where the exe
  consumer was not located.
- OPI entry `+132/+136/+140` semantics were checked against the real
  archive data and `FUN_0040a9c0` (`0x98` stride/name/kind); a fresh
  decompile of the body-slice-by-`size` reader was not completed.
- Old-variant OMC blank-slot skip was not freshly traced in the exe;
  marked OPEN.
