# Item Shop

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| row paint: eight ITEMNAME/ITEMWON/ITEMGEM cells per page from the staged goods vector at `FUN_0049ee90` (file `0x9ee90`), stride 8 (`local_24*8`), cell ids `0x1440002c+row`, `0x14600035+row`, page size 8 (`local_20 < page+8` and `local_24 < 8`) | `file 0x9ee90` → `FUN_0049ee90` | goods vector `+0x68/+0x6c`, page word `+0x78`, goods count `+0x16c` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| featured-card captions ADD to the rows at `FUN_0049e8d0` (file `0x9e8d0`): four `0x1401d088..8b` parents, `local_18` starts at goods count `+0x16c` and runs 4 iterations (`0xcc..+4`) | `file 0x9e8d0` → `FUN_0049e8d0` | featured goods count `+0x16c`, base index `+0xcc`, featured base `0x1401d088` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| tab/page input rebuilds the goods vector from the category byte via `FUN_0049ead0` (file `0x9ead0`); tab press resets the submenu word to zero and selects the first column of `DAT_00648530` | `file 0x98bc0` → `FUN_00498bc0` | `DAT_00648530` (6 categories × 5 tabs), state `+0x58/+0x59/+0x5c/+0x168/+0x144` | `specced` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| entry card price bands: `FUN_004a21a0` forks on face flag `+0x144`; its card arm calls `FUN_004a1eb0`/`FUN_004a2010` to split won/gem words into 8 px-pitch digit glyphs with prefix frames `0xb`/`0xa` | `VA 0x4a21a0` → `FUN_004a21a0`; `VA 0x4a1eb0` → `FUN_004a1eb0`; `VA 0x4a2010` → `FUN_004a2010` | card price `+0x249c+slot*0x10`, cloned `SET_PRICE` `0x14400094`, font bodies loaded by `FUN_004984d0` | `pinned` | `ev_3b14d2a9a38d3937cb278779f9f75513091590e0dc124fe8ecc3603d9e6035d4`, `ev_9b9342b9084ff30026d005f5deb62d36592ce4a868a5b2d8c82874f3a02c9765`, `ev_24291189e9c08e11620768b317f616f2d0288d65fb5b8298de7c8be8ac76fb54` |
| cart rows: `FUN_004a1580` loops five `0x1401b076+row` cells and takes the occupied arm only for `page*5+row` below cart length; `FUN_005299b0` writes children 0/2/3 and leaves 1/4 | `VA 0x4a1580` → `FUN_004a1580`; `VA 0x5299b0` → `FUN_005299b0`; `VA 0x4a1010` → `FUN_004a1010` | cart length `+0x2334`, page `+0x2338`, five-row stride, type icon `0x1450007c` | `pinned` | `ev_b5234914783a3f92717c623ebda94bf32db3d1c67ff04f417a5fe3ee6a6ef49b`, `ev_44c59b7fb4b84f03f10122a1bf5cc9fe588dd39c97da4fb0ac98d8274c371e02`, `ev_bab36ee586aa95187a524780c6906cd1ad1f6e93962e5ed32937b7c7f78bf8a6` |
| tab strip paint: `FUN_00498bc0` writes category `+0x58`, resets submenu `+0x59` and face flags, then `FUN_004a0660` sets one frame per `0x14208012+slot` from `DAT_00648530` | `VA 0x498bc0` → `FUN_00498bc0`; `VA 0x4a0660` → `FUN_004a0660` | `DAT_00648530[submenu][category]`, paired submenu frames `2*i+1`/`2*i+2`, state `+0x58/+0x59/+0x168/+0x144` | `pinned` | `ev_58bd9f94971d38003b649f9ac39d78973551ed5ba8422d481b14811bae24c29c`, `ev_c93a046193c45a68806de16db9b60a4a8ded8a5538f11b73864361a6c29f430a` |
| set-card figure frame comes from the CAvatar paint phase, not the card writer: 66 ms per step at `+0x1f0`, float remainder `+0x1f8`, wrap at `0x30` on `+0x1ec`, then one frame set per surface slot through `FUN_0041e0f0`; the cart capture samples frame 9 and the entry capture frame 21 | `file 0x12b9b0` → `FUN_0052b9b0` (writer `file 0x129230` → `FUN_00529230` sets no figure frame) | phase counter `+0x1ec`, step `+0x1f0 = 0x42`, remainder `+0x1f8`, wrap `0x30`, draw row `0x24` bytes | `pinned` | `ev_4b2486be1ea63ce6b4f20cba39a97211ca102f6925fc49b4a37ad5d247f23df3` |
| master and guest seats use one board, prices, cart strip and wallet: the role gate `FUN_004ae350` tests `DAT_0077cd30` only for Waiting START/READY; shop open `FUN_004984d0` reads the separate gender byte `DAT_0077cd28` and no xref to the master byte falls in the shop writer range; the port's `visit_side`/`paint_side` add no role gate | `VA 0x4ae350`/`file 0xae350` → `FUN_004ae350`; `VA 0x4984d0`/`file 0x984d0` → `FUN_004984d0`; shop writers `0x4984d0..0x4a2f60` | master byte `DAT_0077cd30`, gender byte `DAT_0077cd28`, state `+0x18`, shared wallet | `pinned` | `ev_aa74bced2e8264910180f80e1642cd4aa751dc3e64570b7ddb61ac7310b08663`, `ev_0c747ec3cce1c2538b069857d50517f9062980eb5a0e30235992f82e587c7285`, `ev_67d6011bfad52cee8dfd29916dd9b41ce24ebb21fba2565a959505846f902f56`, `docs/parity/itemshop-master-role.md` |

| 5001 purchase answer reads four `i32` wallet words, a `0x77cce4`-sized bag list, two wallet words, an `i32`-counted restock list and the free-pass tail; no verdict word exists in the body | `file 0x160a40` → `FUN_00560a40` | wallet words `+0..+0xc`, `DAT_0077cce4`, restock count and pairs, free-pass tail | `pinned` | `ev_7795c27746a7c77fbf91812e7bca075a75a13c1d0ea4e199b2f751a666a5966f` |
| BAGSORT virtual send 5038 carries no body: control `0x142000b7` pushes `0x13ae` inside `FUN_004b9dc0`; the receive dispatcher has no 5038 case | `file 0x9bfa8` → `FUN_004b9dc0` | virtual-send opcode `0x13ae`, no wire reads | `pinned` | `ev_4053c76feea1b7385e8169d2bd5a4d8e4ce9d7fc4a4cf316ec77b8f76a5b163f` |
| purchase confirm `0x1398` selects payment mode `0`, whose enter arm builds a form POST to `payment_input.aspx?` with `USER_INDEX_ID=` and `aid`/`sid`/`tid` id+flag pairs; bag group order `tid`, `sid`, `aid` | `file 0x9d560` → `FUN_0049d560` call at VA `0x49dd9b`; `file 0xf38b0` → `FUN_004f38b0`; `file 0x13340` → `FUN_0053d340` | object `+0x25a4`, selector `DAT_0067e318`, state strings `+0x68`/`+0x84`, bag record word `+0`, id `+4`, flag byte `+2`, key literals VAs `0x64caf8`–`0x64cb08` | `pinned` | `ev_1bffd6268b1a304857afc9096221be04886a4f66562abf82983a926a9ed40537`, `ev_869b49b7692e197c1ca821cbfdff3adc9e6946cee5700096fb2d6da7d6332b59`, `ev_69cd99e372194121b3e7ae76a07429a771022b75e53325e33052c37e944f97a6` |
| BUYITEM cash shortfall posts a type-2 MESSAGE event with host `0x14200004` and the caption literal at VA `0x648b38` / file `0x248b38`; the sheet's own body is a local message, not a catalog paint | `file 0x99760` → `FUN_00499760`; `file 0x76330` → `FUN_00476330` | wallet globals, event word `(type << 16) | (host & 0xfff)`, caption literal, `Dialog_Question1` controls | `pinned` | `ev_d31e2d531511dbeea2b53fc73bed841f01ab291028fbb4cd8cc679c6f5d7a44c`, `docs/parity/cart-catalog-regions.md` |
| modal queue gate `+0x25a0` hides both wallet digit writers while a MESSAGE sheet is up, leaving the baked `G`/`W` letters | `file 0x98ab0` → `FUN_00498ab0`; `file 0xa21a0` → `FUN_004a21a0` | modal queue at `+0xf70`, shop word `+0x25a0`, staged cell blocks `+0x235c`/`+0x236c` | `pinned` | `ev_f2aff40b2c8f1520c957d526f940c937f10d6ad76a43d7c901978213a3466230`, `ev_8c9dfd4d88c3a368ccb70025ad823c19d58d2a2f1bd1ad7ee7479cce69ae7011` |
| CHARGEMONEY `0x14200004` asks the shared web-gate helper for id zero and posts a textless type `0x12` notice only on its zero (busy) return; the observed press paints the staged b8 Cash Charge chrome | `VA 0x499c2f` / `file 0x99c2f` → `FUN_00499760`; `VA 0x556680` / `file 0x156680` → `FUN_00556680` | web list `+0x4348/+0x434c/+0x4350`, notice type `0x12`, no opcode | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`, `ev_7f1ecd8563e211bcf8e47a8d91cf0088f2610d042ea461c213d37d1768bedc40`, `ev_efc742ff2b9cfaedc95b5ded70623033f2efdc58e84d6999f248ecb44129028b` |
| ITEMVACATE `0x14200005` is gated by cart-face word `+0x8cd`; the ordinary item branch posts a type-2 notice with the item word, while the matching-global and `0x23`/`0x24` branches post type 1 | `VA 0x49a24a` / `file 0x9a24a` → `FUN_00499760` | globals `DAT_0077991c`/`DAT_00779920`, literals `VA 0x648af0`/`0x648acc`/`0x648a90`, no opcode | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`, `ev_678c18af64af2ee169d46e1ae70808262a6b1ff6f17c2b6a64deeca5f680082c` |
| cart arrows `0x14200072`/`0x14200073` page the five-row cart strip: LEFT wraps with `(page-1+pages)%pages`, RIGHT needs a nonempty cart and holds at the last page, then both repaint | `VA 0x49a16d` / `file 0x9a16d`, `VA 0x49a1d1` / `file 0x9a1d1` → `FUN_00499760` | cart flag `+0x8cd`, page `+0x8ce`, page count `+0x8cf`, cart count via `FUN_0053bbb0`, repaint via `FUN_004a1580` | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`, `ev_8dd5b97bab88be4db7c2fee04073c9e6270e8a5ba68f77456612c2e62a2cf168`, `ev_74881f8547be78c84a7a3ac42611e9751b2f5969b84bb3ac0bf7aaa9a9610303` |
| static BACK `0x14200002` cues states `0x23`/`0x29`, writes state-request `+0x54 = 2` and copies `+0x50` to `+0x4c`, then sends virtual `0x138f` (5007) with a zero body; the cue words stay unpinned | `VA 0x4997b8` / `file 0x997b8` → `FUN_00499760` early branch; `VA 0x551870` → `FUN_00551870`; `VA 0x478c50` → `FUN_00478c50` | sound state table `+0x34150 + state*4`, `+0x54`, `+0x50`, `+0x4c`, virtual slot `+0x5c` | `pinned` | `ev_2550261248a7b4f459ca62071be9d410cad0d3f659e686e99292572a882b810f`, `ev_a31cee24ccfa3d2152c47b9c2a07d0d47856547d605c05547d6ef665eae7f7d5`, `ev_7fdaea5680707873b4d44ac381ca11c0f0dad4bdcae2771023db1a7faf101105` |
| GIFTITEM `0x14200071` passes the web gate and a nonempty cart, checks two cash pairs and a gem word, then writes mode `+0x969 = 2` and sends virtual `0x1397` (5015) with no body; shortfalls post the pinned `0x648b38` type-2 or `0x648b14` type-1 captions | `VA 0x49a018` / `file 0x9a018` → `FUN_00499760`; `VA 0x556680` → `FUN_00556680` | `FUN_0053bbb0`, `FUN_0053c010` word `+0x14` vs `0x768b4c`/`0x768b50`/`0x768b54`, `FUN_0053c030` vs `0x768b44`, mode word `+0x969` | `pinned` | `ev_2550261248a7b4f459ca62071be9d410cad0d3f659e686e99292572a882b810f`, `ev_7f1ecd8563e211bcf8e47a8d91cf0088f2610d042ea461c213d37d1768bedc40`, `ev_7fdaea5680707873b4d44ac381ca11c0f0dad4bdcae2771023db1a7faf101105` |
| planet arrows `0x14200008`/`0x14200009` hide the 12x3 grid, wrap theme `+0x17` as 1→12 on UP and 12→1 on DOWN, repaint through one of three context refreshes and reset the three layout words; no send | `VA 0x49a5b0` / `file 0x9a5b0` → `FUN_00499760` | grid pointer `+0x8d1`, theme word `+0x17`, caption control `0x1450002b`, camera via `FUN_0042f870`, reseed words `+0x8d2`/`+0x8d3`/`+0x8d4`/`+0x8d5`/`+0x8d6` | `pinned` | `ev_2550261248a7b4f459ca62071be9d410cad0d3f659e686e99292572a882b810f`, `ev_7f1ecd8563e211bcf8e47a8d91cf0088f2610d042ea461c213d37d1768bedc40` |

| GIRL `0x14202006` writes gender byte `+0x18 = 1`, cues slot `0x1b`, calls `FUN_0052f740(0)` (`+0x16a0`) and `FUN_0049ff10(0x14202007)` to hide BOY, then rebuilds goods through `FUN_0049ead0(theme==12)`; BOY `0x14202007` mirrors the byte and the hidden code, with the same three-way refresher branch on `+0x5a`/`+0x51` | `VA 0x49981a`/`file 0x9981a`, `VA 0x4998a4`/`file 0x998a4` → `FUN_00499760` (`file 0x99760`); `FUN_0049ead0` `VA 0x49ead0`/`file 0x9ead0`, `FUN_0049e2d0` `VA 0x49e2d0`/`file 0x9e2d0`, `FUN_0049f0c0` `VA 0x49f0c0`/`file 0x9f0c0` | gender byte `+0x18`, refresh word `+0x16a0`, caption table `DAT_00648530`, item-gender nibble word `+6 >> 7 & 0xf` | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`, `ev_c81631cfac28cfae8077d467e8afe1d198038203a2b815c416ada0e4395b9a7d`, `ev_ca470043d1e53211f0cb449d7749b54ad60d28db71f23388e0b5abba28c1d8ef`, `ev_3e515c42ff637c0f86644bc0e39364d32b5767a0d3b6e5aa4836eede47463c9e` |
| CONFERENCE `0x142000b6` posts a textless type-`0x14` notice through `FUN_00478c90(0x14,0,0,0)`; no state word, no opcode | `file 0x99760` → `FUN_00499760` case | notice type `0x14`, zero host/text | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`, `ev_7fdaea5680707873b4d44ac381ca11c0f0dad4bdcae2771023db1a7faf101105` |
| MESSENGER `0x142000b8` calls `FUN_004a3060(0)` then selects one notice from the two words of global `0x7684d8`: both zero → type 2 text, first nonzero/second zero → type 1 text, both nonzero → type `0x15` textless; no opcode | `file 0x99760` → `FUN_00499760` case | global `0x7684d8` words `+4`/`+8`, notice types `2`/`1`/`0x15` | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb` |
| BAGSORT `0x142000b7` calls virtual slot `+0x5c` with `0x13ae` (5038) and a zero body; no cart read and no notice | `file 0x99760` → `FUN_00499760` case | virtual slot `+0x5c`, opcode `0x13ae` | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`, `ev_4053c76feea1b7385e8169d2bd5a4d8e4ce9d7fc4a4cf316ec77b8f76a5b163f` |
| cart rows `0x1401b076..0x1401b07a`: the press resolves the row control, reads its cached record key (`+0x64` 16-bit, `+0x68` 32-bit), erases the matching 0x118-byte cart record and resums the two totals from what is left, then repaints the five rows; no notice, no send | `VA 0x4997ea` / `file 0x997ea` and `VA 0x4997fa` / `file 0x997fa` → `FUN_00499760`; `FUN_0053b9b0` call at `VA 0x499ed3` / `file 0x99ed3`; `VA 0x53f170` find, `VA 0x53e100` erase, `VA 0x53c050` resum | row key `+0x64`/`+0x68`, record key `+0`/`+4`, kind byte `+2`, amounts `+0xc`/`+0x10`, totals `+0x14`/`+0x18`, five-row repaint | `pinned` | `ev_c0d239310f6ca5702d3a6eb259b06e9391f667a753f31fa6f570981975f7dc76`, `ev_e5a1b89d48925f88cc674a30d6bed36da145a7c03c9b9b48e15224c980433599`, `ev_61299a25f11e2566a0c85cc28ce17abdbf01233816c3fd9596acb1e2e0626edb`, `ev_f78cf17ddda910e46319ac98d10b6d997687e4077e8654beeb3727f489cdd8b8`, `ev_0004afe47c400a91bfa956de4d14a3ddc5bbfc781b42714f94e8a474bc238fd2`, `ev_3cbbffec6797781f578197a17d134afc62e08e504a6cfadb7ce0c6b12d48221b` |

## Tier-3 live-input guards (third wave)

`docs/parity/itemshop-live-input-statics.md` holds the fresh static
reads, the BOY shared-rect OPEN note and the run mutation proofs.
All four guards boot through the recording gateway, press staged
`.bnd` rects and skip cleanly when `install-root` is absent:

- `tier3_live_itemshop_girl_tab_writes_the_byte_from_boot`
  (`0x14202006`) — gender byte, hidden BOY code, plain refresher,
  wire-quiet.
- `tier3_live_itemshop_conference_posts_the_type_20_notice_from_boot`
  (`0x142000b6`) — type-`0x14` notice, no wire.
- `tier3_live_itemshop_bagsort_sends_the_empty_5038_from_boot`
  (`0x142000b7`) — one empty 5038 on the game socket.
- `tier3_live_itemshop_messenger_posts_the_available_notice_from_boot`
  (`0x142000b8`) — staged available branch, type-`0x15` notice, no wire.

BOY (`0x14202007`) stays `NONE`: the two staged button rects are
identical, so the live click path cannot select the BOY code without
a pinned visibility rule. Next evidence step: one stopped-state read
of the `FUN_0048bcf0` hit word for each code at a BOY press, or the
two sprite anchors.

## Tier-3 live-input guards (fourth wave)

`docs/parity/itemshop-live-input-statics.md` holds the fresh static
reads, the admittance compares, the OPEN notes and both run mutation
proofs. The five cart-strip codes are one inclusive admittance range in
`FUN_00499760`, so one wave covers the whole run:

- `tier3_live_itemshop_cart_rows_one_and_two_evict_their_records_from_boot`
  (`0x1401b076`, `0x1401b077`) — each press evicts exactly the record
  that row shows, at least one summed total shrinks, the staged strip
  repaints, no wire frame.
- `tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot`
  (`0x1401b078`, `0x1401b079`, `0x1401b07a`) — the same for rows three
  to five, plus a cleared fifth row evicting nothing.

Both boot through the recording gateway, pick goods with staged
`ITEMBUY` rects and press staged `.bnd` cart rows; they skip cleanly
when `install-root` is absent. The page-relative index
(`page * 5 + slot`) is pinned by the seam guard
`cart_row_press_erases_the_record_at_the_page_relative_slot` in
`crates/o2jam-shell/src/screens/game/shop.rs`.

Still `NONE` in this scene: `SETITEM_EX1..4` (`0x1401d088..0x1401d08b`,
their arm reads an indexed component array and a ten-record cart
ceiling that are not pinned yet) and `SHOPPINGBAG_ADD_GEM/CASH/CANCEL`
(`0x82200002..04`, whose sheet `SHOPPINGBAG_ADD_NEXT_STEP` keeps
parked). BOY (`0x14202007`) keeps its shared-rect OPEN note above.

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves only when its control code appears in a staged placement with `rect.w > 0 && rect.h > 0`; otherwise it needs an OPEN row below with a reason and a next evidence step. Generated by `scripts/gen-paint-census-open.py`; do not edit the tables by hand.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `DIALOG_SHOPPINGBAG_ADD` | 5 | 4 | 1 |
| `STATE_SHOP` | 106 | 106 | 0 |

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_DIALOG_SHOPPINGBAG_ADD` | `DIALOG_SHOPPINGBAG_ADD` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |

First unresolved id per block with OPEN ids:
- `DIALOG_SHOPPINGBAG_ADD`: `IDC_DIALOG_SHOPPINGBAG_ADD` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
