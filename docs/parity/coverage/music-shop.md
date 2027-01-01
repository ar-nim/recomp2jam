# Music Shop

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| category tabs `0x1420100a..0e` (5) rebuild the goods list: state `+0x58` = tab index (clamped to 4), `+0x59` = submenu, `+0x5c` = genre filter; category table `DAT_00648530` has 6 words per tab | `file 0x98bc0` → `FUN_00498bc0` | `DAT_00648530`, state `+0x58/+0x59/+0x5c/+0x168/+0x144/+0x16c` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| shop rows: 5 per page (`MSHOP_SONG_ROWS`), 12 owned rows, 5 cart rows, 12 songs per pager page, 8 TOP100 header rects (`0x1A20007D..0x84`) | `docs/musicshop.md` + `FUN_00498bc0` | `MSHOP_*` constants | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| tier buttons `0x1A201011..15` (GOLD/BLACK/BLUE/RED/SILVER) select a labelled tier bucket: state `+0x14e` = code − base, `+0x27` = page 0, `+0x88` = search flag 0, six button frames via `FUN_0048c810(base,6)`, four box frames at tier + 1, and five rows from the selected 0x1b4-stride vector at `+0x1c4 + slot*0x10`; the same arm zeroes the six rank-header direction words at `+0x194`, so every header restarts ascending and the tier write replaces the rank table a header press recorded; the five floating-tooltip hints come from VA `0x64a7ac/78c/76c/748/730` | `file 0x4ca820` (`FUN_004ca820`), `file 0x4c7f70` (`FUN_004c7f70`), `FUN_004d3cc0`/`FUN_004d4b10`, `FUN_004cc980`, direction words `FUN_004d5720` | state `+0x14e/+0x27/+0x88`, six direction words at `+0x194 + index*4`, `DAT_0064a7ac..0x64a730`, catalog stride `0x1b4` | `pinned` | `ev_0d6126ab54dbc69aa451d9c4a3cc3bd26b845c5924842ad5ce80de6dfdd24d62`, `ev_1bc76d02750b2afcd26c43f61ddaef2e279cb7444d84fa6bca3cd245916fc500`, `ev_0f5b55c3c30f82f8490950e968242219c904faab3a4c48209ac78fa115320eb1`, `ev_59e04b55695b3882461dd4e57d46dab4e7e1ebde7af09184926734402c36c7eb` |
| MS_NEW `0x1A201010` is a tier press like its five siblings: the family branch admits the base code, wipes the six rank-header direction words at `+0x194`, stores `code - 0x1a201010` (so `0` = tier 0) at the tier word `+0x14e` (byte `+0x538`), zeroes the page word and the search flag, frames the four box plates at tier + 1 and rebuilds the rows; only the caption callback excludes it, so the plate paints no caption | `FUN_004c7f70` dispatch `VA 0x4c801b`/`0x4c8025`/`0x4c8027`/`0x4c8031` (files `0xc801b`, `0xc8025`, `0xc8027`, `0xc8031`), arm `VA 0x4c9f8f..0x4ca140` (file `0xc9f8f..0xca140`), caption callback `FUN_004ca820` (file `0xca820`) | state `+0x53c`, `+0x194`, `+0x538`, `+0x9c`, `+0x220`, `FUN_0048c810`, `FUN_0042f870`, `FUN_004d3cc0`, `FUN_004d4b10` | `pinned` | `ev_aecc73f71a2dd3608ffadab416ac3c9de00088909be5cde4ba9816416447dc7b`, `ev_06e6853785285226360ba1108eb067a937ceb39bf4ddaaa0fde19d48123a70e6`, `ev_ded20a06724b96e584e3f34befd8a2bfb3212be7318e8529216af7d56120b311`, `ev_09d3fa9dccb52830d6ff4ae74f6777874565f8789b58578ccc149824892c20c8`, `ev_b298c0f41338ca32807093d28cd7ec5b42c97a5a4bba279c376224ecb1c33d38`, `ev_0f5b55c3c30f82f8490950e968242219c904faab3a4c48209ac78fa115320eb1`, `ev_59e04b55695b3882461dd4e57d46dab4e7e1ebde7af09184926734402c36c7eb` |
| web control navigates to `http://game1.o2jam.com/gamemusic/gamemusic.asp` and receives a form POST body, never a `?`-joined URL | `file 0xd2ff0` → `FUN_004d2ff0`, literal `file 0x24a9e8` | VA `0x64a9e8` literal, `FUN_0057dac0` buffers, `FUN_0057de00` content type | `pinned` | `ev_9e6e6b560da4b8018be1581a493cdf7b760e6d684f3ed3bbad3b64094e22c36c`, `ev_0510bdcf15e9daf2e07258a78df06aec70993b54d6049af0e13517eac906dfef`, `docs/web-request-shape.md` |
| form body serializes `mids`/`nid`/`hid`/`wid` in that order from sorted base-10 32-bit id lists, commas inside a list, empty value for an empty list | `file 0xd3170` → `FUN_004d3170` | record fields `+0x134/+0x148/+0x14c`, `FUN_004d6d10` sort, `FUN_004d0ee0` comparator | `pinned` | `ev_03a56736d38489e2fd76f231e75b8c01b2024cae06d58caea5f1c965cadebe1b`, `ev_c0a176c8accdb73142e512861ea1e862c26e97456be1dc48bdf77f61c37506ab`, `docs/web-request-shape.md` |
| `gameUser_list.asp`: a page identity the two web controls recognise (case-sensitive substring, sets control word `+0x1020`), never a request; the full URL comes from the server and stays OPEN | `file 0x24df20` → comparators `FUN_0057f690`/`FUN_00580d70`; completion arm `FUN_0057f6c0` → `FUN_0057fd60` → `FUN_0057fc50` | `FUN_005f7310` substring test, `+0x1020`, script name `ReloadConnUserList` at `file 0x24df5c`; port `crates/o2jam-net/src/web_pages.rs` | `pinned` | `ev_f63378c65365e74c762c57fdde2dfc059cdb48a6152739e81439a237c01be0ad` (fresh batch: both comparators run the case-sensitive substring helper and set word `+0x1020` on a match; `FUN_0057fc50` resolves `ReloadConnUserList`); guard `game_user_list_page_identity_is_a_case_sensitive_substring_test_tier0` (tier-0 seam: the exe web host is dead in this client, so the identity function and its constants are the whole behaviour; the full server URL stays OPEN above — next step the hosts-redirect navigation capture named in `docs/web-surfaces.md` and #944); mutation making the test case-insensitive: `a full address carrying the page name must be recognised` fails, exit 101; `ev_52381b8650dd27228056f01446653508432d218f4b32715da662d07d47123e66`, `ev_fd660489aaaab606a846989f8e7cb207792e25b7f2c12dd1481e215e719553c9`, `ev_925616b3ac56669a52c3ad1a5076970f3f40160db67524adedab636fc47f367c`, `ev_5a9184b1fccffc42efb02faccd2691eac8749b5b47167ccaa496190df3c3a175`, `docs/web-request-contract.md` |
| preview plate `0x1A200003` clears its plate, the six rank frames and the row mark, then refills five rows | `FUN_004c7f70` case `VA 0x4c8092..0x4c8173` (file `0xc8092..0xc8173`) | control lookup `FUN_0048bcf0`, `FUN_0042f560(0/1)`, `FUN_004d3cc0`, `FUN_004d4b10` | `pinned` | `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`, `docs/parity/musicshop-live-input-statics.md` |
| first cart row `0x1A01B060` resolves a row, passes two scalar fields to the bag writer, then refreshes the cart without a wire frame | `FUN_004c7f70` case `VA 0x4c8663` (file `0xc8663`) | `FUN_0048bcf0`, row words `+0x68`/`+0x64`, `FUN_00529c50`, `FUN_00529c70`, `FUN_0053b9b0`, `FUN_004cf960` | `pinned` | `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`, `ev_bb2d1598f84fcc2ef32679f1b1ef5ec14b422466680aca56b9b7604b5ab88f53` |
| `0x1A20000E` DOWN_START gates on busy flag `+0x448` and the transfer getter, clears two progress plates and starts the worker; `0x1A20000F` DOWN_CANCEL posts type 2 with one CP949 confirm literal only while a transfer stands | `FUN_004c7f70` cases `VA 0x4c8178..0x4c8240` / `0x4c8240..0x4c8271` (file `0xc8178..0xc8271`) | `FUN_004f7a10` word `+0x58`, queue vector `+0x64/+0x68/+0x6c`, `FUN_004cef60`, `FUN_004f9410`, literal `VA 0x64a710` | `pinned` | `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`, `ev_355e0e330d36b12b28e79b6a74fa4d65747d29fbc8607c97abf0bf8c2ad9a7e7` |
| EXIT `0x1A200008` plays cue slot `0x23` mode `0`, requests state `2`, then sends one empty `0x138f` (5007) through vtable slot `+0x5c` — the slot BUYITEM uses for its `0x1397`; no bag, price, wallet or account field is read and no UI event is posted | `FUN_004c7f70` case `VA 0x4c8271..0x4c82a6` (file `0xc8271..0xc82a6`); selector byte `VA 0x4ca728`, case vector `VA 0x4ca6d8` | `FUN_00551870` cue cache `+0x34150 + id*4` on global `0x76832c`, `FUN_00478c50` words `+0x54`/`+0x50`/`+0x4c` on global `0x762b44`, vtable slot `+0x5c` | `pinned` | `ev_529b4b87ee887e5a0ac2e32965d1b7f69c4cd3e496c4b489ce15023ef768ad28`, `ev_e1951db6ccf5b1eaca6e409b8726c82b541577e4007acdd67b34ef5e2e894453`, `ev_5951a5a24e8c2307d89ba2fee031c472d0837ac58c7bd6a09f65011ba0f61aaa`, `ev_18573eb069b9cdf6536b737c692499067e53eaf8b2fe9f84c8d149a0dd28216e`, `docs/parity/musicshop-live-input-statics.md` |
| cart pager `0x1A20005E`/`0x1A20005F`: LEFT updates the page word `+0x4ec` to `(page-1+count)%count` only while the page is non-zero and the face flag `+0x4e8` is set (page zero holds); RIGHT first checks the bag count and clamps at the last page; both refresh five cart rows. MSALL `0x1A20000A`/`0x1A20000B` and MYALL `0x1A20000C`/`0x1A20000D` share the same non-zero-page LEFT gate and RIGHT clamp | `FUN_004c7f70` cases `VA 0x4ca29d..0x4ca2fc` / `0x4ca301..0x4ca375` (file `0xc829d..0xc82fc` / `0xc8301..0xc8375`) | `FUN_0053bbb0` stride `0x118`, `FUN_004cf960` five-row loop, no wire | `pinned` | `ev_67f43f27f0146f1e2a73920fda8ab65de92271ed8be6bc949661a49709bd5e0c`, `ev_f9edc3afe35a61ba3fbd59ba7ada8d7721dc515a6b01ee8bbc6749be1f784011` |
| gift button `0x1A200073` runs the BUYITEM bag comparisons, writes mode `2` at `+0x534` and sends empty `0x1397`; the three cash/gem globals behind those comparisons stay OPEN | `FUN_004c7f70` case `VA 0x4c850f..0x4c865e` (file `0xc850f..0xc865e`) | `FUN_00556680`, `FUN_0053bbb0`, `FUN_0053c010` `+0x14`, `FUN_0053c030` `+0x18`, `DAT_00768b4c/50/54/44`, vtable slot `+0x5c` | `pinned` | `ev_67f43f27f0146f1e2a73920fda8ab65de92271ed8be6bc949661a49709bd5e0c`, `ev_d07672950ea899fab68bc00bff9a60cad0a7f3ae2f4f4ac412eff74f052f2a56` |
| select-all `0x1A200084` flips state byte `+0x450`, calls `FUN_004cd310(1/0)` on both owned boards, and turns off six row frames; a five-row cap is read on the marked path. The cap branch posts notice type `1` with literal `0x64a7d8` and host `0` through `FUN_00478c90(1, 0, ...)`. TOP100 entry `FUN_004c6d70` finds control `0x1a20007d` and calls `FUN_00409bd0(0)` (clears the press property). Installed mark: `FUN_0047c510` scans `\music\*.ojn`, stores ids with bit `0x8000` via `FUN_00540150` (`FUN_00540130` count), and `FUN_0047ce40` compares the catalog list with `DAT_0077cd38` writing installed result to record `+0x12c`/`+0x130` | `FUN_004c7f70` case `VA 0x4ca37a..0x4ca52b` (file `0xc837a..0xc852b`), `FUN_004cd310` `VA 0x4cd310` (file `0xcd310`), `FUN_004cdca0`, `FUN_004c6d70`, `FUN_0047c510`, `FUN_0047ce40` | `DAT_0077a868 + 0x94`, mark words `+0x450/+0x454`, `FUN_004f87f0`/`FUN_004f8860`/`FUN_004fb9d0`/`FUN_004fb960`, row codes `0x1a019047..0x52`, control `0x1a20007d`, `DAT_0077cd38`, record `+0x12c`/`+0x130` | `pinned` | `ev_67f43f27f0146f1e2a73920fda8ab65de92271ed8be6bc949661a49709bd5e0c`, `ev_d07672950ea899fab68bc00bff9a60cad0a7f3ae2f4f4ac412eff74f052f2a56`, `ev_7d7568596d22eee7572a60b59480f6afc839a8704996fd49e8d90c439cbe545a`, `ev_7c45ae99f24b0e47ba8174ade1d2c2644094a398ab486c825be411f47509ae5a`, `ev_87b21e7a071de2db46e9a992c94d0643fcd9fcf47e4b7b960d18ba89023497f6`, `ev_600fbae7c2abdf151739de6a2d878db358f920a900a3093e7547dcd3726634a9` |
| MUSICDELETE `0x1A20007A` asks once when the transfer gate is clear and the eight-byte-stride count at `+0x88/+0x8c` is nonzero; no file write or wire frame is in the arm | `FUN_004c7f70` case `VA 0x4ca530..0x4ca56f` (file `0xca530..0x4ca56f`) | `+0x448`, `FUN_004fbd10`, literal `VA 0x64a5d4`, `FUN_00478c90`; face word `+0x90` from `FUN_004c7d50` | `pinned` | `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`, `ev_0c84d8fe81c9e40b836a922f43f303d90919f25bc748ae959563981cde400ae9`, `ev_cfaeb4078970d65f5978837ae4b1d2475c24e07d5680b47fb452529844083afd`, `ev_4899c84f8648d8535b71f8d95a46d73b9c9296dc7b6570bf8d4dd06414fd3d59` |
| CONFERENCE `0x1A200087` posts notice id `0x14` with host `0` and no text | `FUN_004c7f70` case `VA 0x4ca57a..0x4ca591` (file `0xca57a..0x4ca591`) | `FUN_00478c90(0x14,0,0,0)` | `pinned` | `ev_3e48dcd0e3a54ec8f5c4418b5caf72d3061f6f39216b3e17bcb8262181238811`, `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`, `ev_0c84d8fe81c9e40b836a922f43f303d90919f25bc748ae959563981cde400ae9` |
| MESSENGER `0x1A200088` runs `FUN_004d6890(0)` and reads `DAT_007684d8 + 8/+4`; it posts id `0x15` with host `0` when both are set, else VA `0x647dc0` as type `2` with host `0x13200048` or VA `0x647e08` as type `1` with host `0` | `FUN_004c7f70` case `VA 0x4ca592..0x4ca6c8` (file `0xca592..0x4ca6c8`) | `FUN_004d6890` words `+0x45c` and lamp codes `0x1a500089/8a`, literals `VA 0x647dc0`/`0x647e08` | `pinned` | `ev_b39c081e19dc09e8f49620edcedb7bb1c120372dc1c391439f558f001b516531`, `ev_3e48dcd0e3a54ec8f5c4418b5caf72d3061f6f39216b3e17bcb8262181238811`, `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`, `ev_0c84d8fe81c9e40b836a922f43f303d90919f25bc748ae959563981cde400ae9`, `ev_b3d1f32dd1e4c4f954b756b011c8ae610e8f137f7d03381f39d3edba9344b5fa`, `ev_b53bb18b626efd4db86767f63b39d3f7e841b8b81bf6f691e5359bd6ee48e71b` |
| cart rows 2-5 `0x1A01B061..64` share the first row's arm: control lookup, two scalar fields to `FUN_0053b9b0`, then `FUN_004cf960` refresh; no wire | range compare `VA 0x4c7ff6..0x4c8016`, case `VA 0x4c8663` (files `0xc7ff6..0xc8016`, `0xc8663`) | row words `+0x68/+0x64`, `FUN_0053b9b0`, `FUN_004cf960` five-row loop | `pinned` | `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`, `ev_a4b3db522d21c4bccfc6c7a1ded1a29323a86dfe13316d0a5c4a337d7533ed3f` |
| search edit `0x1A30007B` has no case of its own: the SEARCH arm loads the edit object from state byte `+0x1ac` and takes its text through `FUN_00517fb0` (inline buffer at `+0x64` while the word at `+0x78` stays below `0x10`, else the pointer there); no 32-bit literal for the code exists in mapped memory | `FUN_004c7f70` case `VA 0x4c8ace` (file `0xc8ace`), loads at `VA 0x4c8c3d`/`0x4c8c43`/`0x4c8c49` (files `0xc8c3d`/`0xc8c43`/`0xc8c49`), `FUN_00517fb0` (`file 0x117fb0`) | state byte `+0x1ac`, string field `+0x64`/`+0x78`, query at byte `+0x254` | `pinned` | `ev_0b03ec6294b0109bd01736d09da9408cdc69ed1c73e332016041391027f373fa`, `ev_320ff138ab27c588ea0cc8f46e75455c9f5a0806f972cae3eabf0c7f27b35f64`, `ev_bc93553aa825d3f87b275b5d98fa9ef2bf2f31ce842795143bf714541cb6c8b0`, `docs/parity/musicshop-live-input-statics.md` |
| SEARCH `0x1A20007C` is a local list filter: it clears plates and rank frames, compares the edit text with the stored query at byte `+0x254`, and on a query walks the `0x1b4`-stride catalog with a lowercased containment test, then sets page byte `0x9c` to 0 and the search flag at byte `0x220` to 1; no wire frame and no web sheet | `FUN_004c7f70` case `VA 0x4c8ace` (file `0xc8ace`), selector byte array `VA 0x4ca728` (file `0xca728`) | `FUN_00517fb0`, `FUN_005f1eca`, record title field, `FUN_0047dd60` mark helper | `pinned` | `ev_683abb24e2519f11fdceb8d5a24fd1bd6a69cd658865351f05ce39f09cee5763`, `docs/musicshop-search-cashfillup-statics.md` |
| CASHFILLUP `0x1A200009` asks the web-entry helper `FUN_00556680(0)` on the global object at `0x76835c` and posts notice id `0x12` only on a zero answer; no vtable send, bag read or purchase opcode | `FUN_004c7f70` case `VA 0x4c82f7..0x4c832f` (file `0xc82f7..0xc832f`) | `DAT_0076835c`, `FUN_00556680`, `FUN_00478c90` | `pinned` | `ev_5dd96bd6fc12c0622f2b62c7351a84ccb20377b1e6359a7d4536de7b2ce9f4b4`, `ev_683abb24e2519f11fdceb8d5a24fd1bd6a69cd658865351f05ce39f09cee5763`, `docs/musicshop-search-cashfillup-statics.md` |

### Fourth wave (#916)

The search edit `0x1A30007B` is now `LIVE`, together with the seven rows
that already had a tier-3 leg but were still listed `NONE` (SEARCH
`0x1A20007C`, CASHFILLUP `0x1A200009`, tier codes `0x1A201011..15`). One
new leg:

- `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot`
  — boots through `boot_music_shop`, presses a genre rect to leave the
  `NEW` entry face, types "al" through `route_raw_key` (the shared
  window/headless key route), checks the staged edit cell re-inks the
  draft over its pinned hint, then presses the staged SEARCH rect and
  checks that only `Alpha` is marked, that every visible row holds the
  query, that the first staged row re-inks, and that no wire frame rides
  either press.

Red proofs (`scripts/mutate.sh`, `MUTATION RED`, exit 101, assertion
failures, no `error[`): the char writer replaced with `let _ = typed;`
gave ``assertion `left == right` failed: both typed letters must reach
the staged search edit``; the hint/draft branch forced to always ink the
hint gave `the staged search edit must ink the typed draft over its
hint`. Three of the four `DEAD` rows stay `NONE` (`0x1A000000`,
`0x1A502074`, `0x1A502075`): no guard presses them. `0x1A201010`
(`MS_NEW`) has a click arm, and the sixth wave below presses it; what
staged code the object at state `+0x1ac` carries, and whether the exe's
edit needs focus before it takes a keystroke, stay OPEN. Full reads are in
`docs/parity/musicshop-live-input-statics.md`.

### Live-input legs (#916)

The four pressed controls above are now `LIVE` in
`docs/parity/interaction-gap-inventory.md`. Three tier-3 guards boot
through `connect::connect_and_login_with_transport`, walk Room → Music
Shop with pointer snapshots, click staged `.bnd` rects and assert paint
and wire outcomes. They live in
`crates/recomp2jam/src/live_musicshop_input_legs.rs`:

- `tier3_live_musicshop_openview_clears_the_painted_preview_plate_from_boot`
  — previews only clear; the producer for `0x1A200003` stays OPEN (#814).
- `tier3_live_musicshop_cart_row_removes_the_picked_song_from_boot`.
- `tier3_live_musicshop_download_confirm_and_cancel_from_boot` — the exe's
  confirmed message arm (`FUN_004caa20`, `param_3 == 1`) stays OPEN; our
  shell pins the two local presses without inventing that condition.

Red proofs (each `scripts/mutate.sh` run ended `MUTATION RED`, exit 101,
with an assertion failure rather than `error[`):

- `musicshop.rs`: clear-preview arm's `self.clear_page_plates();` removed →
  `assertion left == right failed: the staged preview plate must clear`.
- `musicshop.rs`: cart `retain` predicate changed to always true →
  `the staged cart row must drop the picked song`.
- `game/mod.rs`: the `StartDownloads` loop replaced with `let _ = song_ids;`
  → `DOWN_START must arm the staged transfer`.
- `game/mod.rs`: `CancelDownloads` clear replaced with an empty arm →
  `the confirmed DOWN_CANCEL drops the staged queue`.

Three of the four `DEAD` inventory rows (`0x1A000000`, `0x1A502074`,
`0x1A502075`) stay `NONE`: no guard presses them, and their exe basis
differs, so it must not be collapsed into "no handler".
`0x1A201010` (`MS_NEW`) has a click arm: the tier branch compares the
code with `0x1a201015` at VA `0x4c801b`, leaves the family on `JA` at
VA `0x4c8025`, compares with `0x1a201010` at VA `0x4c8027` and takes the
arm at VA `0x4c9f8f` on `JNC` at VA `0x4c8031`; only the caption callback
`FUN_004ca820` excludes it (`0x1a201010` below its lower compare at
VA `0x4ca842`, five cases `0x1a201011..15`). The earlier `DEAD` verdict
rested on the selector byte at VA `0x4ca728`, which is the default `0x13`
for this code, and the dispatch reaches that table only after the tier
branch (VA `0x4c8059`). The shipped `State_MShop.bnd` does give the
control rect ordinal 15 `(22,58)-(80,84)`. The sixth wave below ports the
press. The block self
`0x1A000000` additionally never becomes a control: the state-open stager
`FUN_0048a060` gates on `code & 0xff0000` at VA `0x48a134` / file
`0x8a134`
(`ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512`),
and no `.text` instruction carries the literal
(`ev_925e33d7573ba3ace1870b3b5434f92953945eea071944c66df18140451c84bb`).

### Second wave (#916)

Four more non-DEAD ids are now `LIVE`: cart left/right (`0x1A20005E`,
`0x1A20005F`), GIFTITEM (`0x1A200073`) and SELECTALL (`0x1A200084`).
Their tier-3 legs are in the same module:

- `tier3_live_musicshop_cart_pager_holds_left_and_clamps_right_from_boot` —
  a ten-song staged cart proves RIGHT reaches page 2 and clamps, LEFT steps
  back and holds at page zero, and the staged page digit and cart row re-ink wire-quiet.
- `tier3_live_musicshop_gift_item_sends_one_5015_as_mode_two_from_boot` —
  the live GIFTITEM rect writes mode 2 and sends one empty 5015, never 5010.
- `tier3_live_musicshop_select_all_marks_then_clears_owned_rows_from_boot` —
  the staged SELECTALL rect marks then clears the owned rows on two presses
  and re-inks the staged row cells without a wire frame.

The exe's three checkout comparison globals and the meaning of its raw
`+0x450` value stay OPEN; the guards stage ours and claim only the observed
toggle. Full reads are in `docs/parity/musicshop-live-input-statics.md`.

### Third wave (#916)

Four more non-DEAD ids are now `LIVE`: MUSICDELETE (`0x1A20007A`),
CONFERENCE (`0x1A200087`), MESSENGER (`0x1A200088`) and cart rows 2-5
(`0x1A01B061..64`). Their tier-3 legs are in the same module:

- `tier3_live_musicshop_music_delete_asks_then_clears_owned_marks_from_boot`
  — a real owned-row press stages the selection, the staged delete rect
  asks once and the second press clears the marks, wire-quiet.
- `tier3_live_musicshop_conference_posts_the_type_twenty_notice_from_boot`
  — the staged press posts notice id `0x14` with host `0`
  (`FUN_00478c90(0x14,0,0,0)`), so the side pixels do not change.
- `tier3_live_musicshop_messenger_posts_both_pinned_branch_notices_from_boot`
  — Disconnected posts the VA `0x647dc0` string under host
  `0x13200048` and Loading posts the VA `0x647e08` string under host
  `0`, with no wire frame.
- `tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot`
  — descending presses of cart codes 2-5 drop their songs and re-ink
  their rows, leaving the first-wave row intact.

The installed board stages DOWN_START and MUSICDELETE on one native
rect. `ScreenGame::music_shop_action_with_face` resolves that rect to
MUSICDELETE on the delete face, using the `+0x90` face word written by
`FUN_004c7d50` (`VA 0x4c7d50`, file `0xc7d50`). This is a shell
disambiguation of two staged codes, not an exe hit-test claim. The
exe's confirmed message arm for MUSICDELETE and the two messenger
globals stay OPEN; the guards stage ours and claim only the local
notices and marks. Full reads are in
`docs/parity/musicshop-live-input-statics.md`.

Third-wave red proofs (each `scripts/mutate.sh` run ended `MUTATION RED`,
exit 101, with an assertion failure and no `error[`):

- `game/mod.rs`: face gate `MusicShopFace::Cart` → `Download` →
  ``assertion `left == right` failed: the first MUSICDELETE press must ask``.
- `musicshop.rs`: `post_notice(DeleteFiles, …)` removed → the same
  assertion line.
- `musicshop.rs`: `post_notice(Conference, …)` removed →
  ``assertion `left == right` failed: the staged CONFERENCE rect must post the id-only notice``.
- `musicshop.rs`: `post_notice(notice, MESSENGER_CODE)` removed →
  ``assertion `left == right` failed: the default MESSENGER branch must post the connection-lost notice``.
- `musicshop.rs`: cart `retain` predicate always true →
  `cart row 4 must drop its staged song`.

Second-wave red proofs (each `scripts/mutate.sh` run ended `MUTATION RED`,
exit 101, with an assertion failure rather than `error[`):

- `musicshop.rs`: LEFT page assignment replaced with a no-op →
  `assertion left == right failed: LEFT must step back from the second cart page`.
- `musicshop.rs`: RIGHT page assignment replaced with a no-op →
  `assertion left == right failed: RIGHT must reach the second cart page`.
- `game/mod.rs`: `CartGift` mode changed to `None` →
  `assertion left == right failed: the staged GIFTITEM rect must write exe mode 2`.
- `musicshop.rs`: select-all mark writer changed to always false →
  `no staged owned row survives unmarked`.

### Tier selector (#1210)

Static read on 7.55 SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
The five codes arrive in two arms. `FUN_004ca820` compares the code against
the open interval `0x1a201010..0x1a201016`, formats one of five pinned CP949
tooltip hints (VA `0x64a7ac`, `0x64a78c`, `0x64a76c`, `0x64a748`, `0x64a730`;
these are the floating-tooltip strings of the `kind 4` message, not plate
captions, and RED/SILVER are byte-corrected in #1243; the
byte reads are `ev_8e7b77b1…`, `ev_60027967…`, `ev_9f4a5b42…`,
`ev_849ca3b5…`, `ev_c01ea994…`) and calls `FUN_00513c60` with color
`0xfff9` and font `0x11`. REA finds no resolved direct callers of
`FUN_004ca820`; its reachability is the vtable dispatch recorded in
`docs/pins/control-census.md`.

`FUN_004c7f70` is the list arm: it clears the preview plates, sets the six
tier button frames over the base `0x1a201010`, writes the tier index
(`code − 0x1a201010`, so 1..5 for these rows) at state `+0x14e`, zeroes the
page (`+0x27`) and search flag (`+0x88`), frames the four box-line controls
at `tier + 1`, then calls `FUN_004d3cc0` (page count) and `FUN_004d4b10`
(five row texts). Both list helpers index a family of 0x1b4-byte vectors
starting at state `+0x1c4`, with an 0x10-byte stride per tier; the page count
is the vector length divided by five, with one extra page when the remainder
is nonzero. `FUN_004cc980` builds GOLD..SILVER vectors by the record's
`+0x194` label word, which `docs/file-formats/ojn.md` pins as OJNList.dat
table 5 category 1..=5.

**Contradiction, updated 2026-12-06 (sixth wave).** This note used to say the
decompiled arm does **not** write the word at `+0x538`; the instruction at
VA `0x4ca0a2` (file `0xca0a2`) is `MOV [EAX+0x538], EDX` with
`EDX = code - 0x1a201010`
(`ev_09d3fa9dccb52830d6ff4ae74f6777874565f8789b58578ccc149824892c20c8`), so
the arm does write it, and the "+0x14e word" and "byte +0x538" labels name
**one** word (`0x14e * 4 = 0x538`). `docs/pins/control-screening.md`
first described this as "switches the music-shop rank table by tier". Which
label is right for readers downstream — the tier index or a rank-table
selector — stays OPEN; the fact that the arm writes the word no longer is.
The rank header buttons (#828) are a separate arm that latches a descending
word per sort key.

Our board stages table 5 into five id buckets at catalog staging
(`ScreenGame::set_song_catalog_with_labels` →
`MusicShopState::stage_tier_labels`), selects the bucket by the active tier in
`visible_rows`, and posts the pinned caption against the pressed staged rect.
The bucket's internal order is a shell seam (catalog order); the exe's own
vector order and any 5011-side producer stay OPEN. Guards:
`gold_tier_button_selects_the_gold_label_bucket`,
`black_tier_button_selects_the_black_label_bucket`,
`blue_tier_button_selects_the_blue_label_bucket`,
`red_tier_button_selects_the_red_label_bucket`,
`silver_tier_button_selects_the_silver_label_bucket` (Tier 0 seam, live chain
named on each guard), and Tier 3
`live_music_shop_tier_buttons_rebuild_the_rows_from_boot`, which boots through
the real pointer path, presses all five staged buttons, and checks the row
text repaint. The list re-sort is therefore **observed by a guard**, not only
by the arm.

### Sixth wave: the NEW plate (#916)

`0x1A201010` is the base of the same family, so it is a tier press with
tier `0`: the dispatch admits it before the jump table (see the row above),
the arm stores `0` at the tier word, and only `FUN_004ca820` refuses it a
caption. Our board already routed the code to `MusicShopGenreFilter::New`,
but its `Genre` arm posted `MusicShopNotice::TierCaption(New)` — an empty
caption — and the notice painter fills the pressed control's rect. So the
tier-0 plate carried a notice fill the exe never paints. The port posts the
caption only when `tier_caption().is_some()`, the pinned caption set of the
five labelled codes.

Guards: `new_tier_button_stores_tier_zero_and_keeps_the_plate_caption_free`
(Tier 0, live chain named on the guard) and
`tier3_live_musicshop_new_plate_selects_tier_zero_from_boot` (Tier 3), which
boots through `boot_music_shop`, presses the staged GOLD rect, then the
staged NEW rect by its parsed code, and asserts tier 0, the one-based box
frame, the untiered row rebuild, no caption, an unchanged tier-0 plate and no
wire frame. Run mutations, all `MUTATION RED` at exit `101`:

- tier store `self.music_shop_genre_filter = genre;` →
  `if genre != MusicShopGenreFilter::New { self.music_shop_genre_filter = genre; }`
  fails both guards at ``the staged NEW plate must store tier 0 at the tier
  word`` (`left: Gold`, `right: New`) and ``the NEW plate stores tier 0 at
  state +0x14e`` (same values);
- caption gate `if genre.tier_caption().is_some() {` →
  `if genre.tier_caption().is_some() || genre.index() == 0 {` fails both at
  ``the caption arm excludes NEW, so the press posts no caption``
  (`left: Some((TierCaption(New), 438308880))`, `right: None`).

The arm's other writes were `OPEN` in the sixth wave. The seventh wave
(`docs/parity/musicshop-live-input-statics.md` §Seventh wave) settles the
`+0x194` wipe: those `0x18` bytes are the six rank-header **direction words**
(`FUN_004d5720`, VA `0x4d5720`, reads `+0x194 + index*4` to choose its
comparator and flips it per press), so every tier press restarts all six
headers ascending and the tier write replaces the rank table a header press
recorded. Both are now ported, guarded at Tier 0 by
`tier_press_restarts_the_six_rank_header_directions_ascending` and at Tier 3
by `tier3_live_musicshop_tier_press_restarts_the_rank_headers_from_boot`, and
mutation-proven. Still OPEN: the per-control writes the arm makes through
`FUN_0042f560` (`+0x160` on the six headers, `VA 0x42f560`) and the tier
button radio flags (`FUN_0048c810`, control word `+0x60`); our shell paints
the six headers' baked face and keeps no per-button frame, so their next
evidence step is a reader of `+0x160` plus a captured pressed tier plate. The
`+0x53c` request is net zero inside the arm and has no counterpart in our
per-frame row painter (`docs/parity/musicshop-live-input-statics.md`).

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves only when its control code appears in a staged placement with `rect.w > 0 && rect.h > 0`; otherwise it needs an OPEN row below with a reason and a next evidence step. Generated by `scripts/gen-paint-census-open.py`; do not edit the tables by hand.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `STATE_MUSICSHOP` | 79 | 79 | 0 |
