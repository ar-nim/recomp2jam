# Item Shop

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| row paint: eight ITEMNAME/ITEMWON/ITEMGEM cells per page from the staged goods vector at `FUN_0049ee90` (file `0x9ee90`), stride 8 (`local_24*8`), cell ids `0x1440002c+row`, `0x14600035+row`, page size 8 (`local_20 < page+8` and `local_24 < 8`) | `file 0x9ee90` → `FUN_0049ee90` | goods vector `+0x68/+0x6c`, page word `+0x78`, goods count `+0x16c` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| item-scroll drag: a track press sets held word `+0xc4`, forwards the cursor to the manager's controls as `(x + 1, y)` and the composite's own tick grabs the value to that track pixel, so the press moves the rows; a thumb-only press (the staged overhang column) sets the held word and steps nothing; the motion tick rejects a cursor outside `+0xa8`..`+0xb0` on the horizontal style and stores `cursor - origin` as the value `+0xb8` under the clamps `0..+0xbc - +0xc0`; the notifier posts word `0x13`/`0x14` plus the delta and the two shop arms move row offset `+0x78` by `2 * delta` | `VA 0x50e8d0` → `FUN_0050e8d0`; `VA 0x548940` → `FUN_00548940`; `VA 0x5488f0` → `FUN_005488f0`; `VA 0x50e7c0` → `FUN_0050e7c0`; `VA 0x50ed00`/`VA 0x50edb0`/`VA 0x50ec20` → the setters; `VA 0x50ee50` → `FUN_0050ee50`; `VA 0x49c640`/`VA 0x49c840` → the two arms | composite `+0xa8`..`+0xb4` (track), `+0x98`..`+0xa4` (thumb), `+0xb8`, `+0xbc`, `+0xc0`, `+0xc4`, `+0x64` style; manager `0x768124` `+0x70`/`+0x74` cursor, `+0x40`/`+0x4c` control map; state `+0x78` | `pinned` | `ev_06b3a3c176d7db9345dc5de6c98da26617386a84f591a0cf9e70f0fffbed984e`, `ev_5eb3c20e46b78b96bad06d891e9226ff06dd43fd4ab0bcd4a92b8896be9e9674`, `ev_7509bf98d151d7ad19109a8f8a34b30af1022c5da57a6cf5735735628e1d002d`, `ev_d4c20129249868959c28e78ecce9a969e3eec5dba726b38b429448eef4dd515e`, `ev_7aea0466224dc20bb972a9d9649c9b8c3c3920f0a28623282aa1f11c25248dba` |
| scroll range words: the create method parses the ControlList comment into `+0xc0` then `+0xbc` (shipped `"O2_SBS_HORZ 4 20"`), and every catalog landing re-stages `+0xbc = count/2 + 1 + column` and the step double `+0xc8 = (track - thumb) / (+0xbc - +0xc0)`; the column word `+0x16c` is the `EXTMENU_ON` (`0x14200099`) state, zeroed by the shop constructor and toggled by that dispatch arm, and no wire or table field writes it | `VA 0x50e320` → `FUN_0050e320`; `VA 0x50f030` → `FUN_0050f030`; `VA 0x49ead0` → `FUN_0049ead0`; `VA 0x497f60` → `FUN_00497f60`; `VA 0x499760` → `FUN_00499760` | `+0xc0`, `+0xbc`, `+0xc8`, `+0x68..+0x74` rect words, state `+0x74`/`+0x16c` (dword index `0x5b`) | `pinned` | `ev_196e497e3fffbc7271198269ac27310bc124b60d76d28ffc896d42a66b634bf6`, `ev_f556733e26509655b98f39cc4a37acf28c3ef8ecea64d737ab166753691233fd`, `ev_414c7fa705bab607f33a767194d2f763796166d2b2e09090cf8366eae5962b6c` |
| featured-card captions ADD to the rows at `FUN_0049e8d0` (file `0x9e8d0`): four `0x1401d088..8b` parents, `local_18` starts at goods count `+0x16c` and runs 4 iterations (`0xcc..+4`) | `file 0x9e8d0` → `FUN_0049e8d0` | featured goods count `+0x16c`, base index `+0xcc`, featured base `0x1401d088` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| tab/page input rebuilds the goods vector from the category byte via `FUN_0049ead0` (file `0x9ead0`); tab press resets the submenu word to zero and selects the first column of `DAT_00648530` | `file 0x98bc0` → `FUN_00498bc0` | `DAT_00648530` (6 categories × 5 tabs), state `+0x58/+0x59/+0x5c/+0x168/+0x144` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e`; fresh batch `ev_1a0656ec224a913a24db79a0bac18c18325e0575fa3801faa2d183a748bcfd23` (tab arm stores `code - 0x1420100a` clamped to 4 at `+0x58`, zeroes `+0x59/+0x168/+0x144`, calls `FUN_0049ead0`; rebuild reads `DAT_00648530[submenu][category]` and zeroes row offset `+0x78`); guard `category_tab_filters_the_catalog_and_resets_the_offset` pins all five first-column bytes `[0x1d,0x13,0x0b,0x06,0x10]` and the submenu reset (seam: pure staged-catalog filter over the production `SelectCategory` action; live press chain is the tier-3 shop legs); mutation removing the submenu reset: `a tab press resets the submenu word +0x59 to zero` fails, exit 101 |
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
| cart arrows `0x14200072`/`0x14200073` page the five-row cart strip: LEFT updates `(page-1+pages)%pages` only while the page and cart flag are non-zero (page zero holds), RIGHT needs a nonempty cart and holds at the last page, then both repaint. Bag arrows `0x1420004c`/`0x1420004d` share the same non-zero-page gate on LEFT, clamp on RIGHT, and clear selection + refresh | `VA 0x49a16d` / `file 0x9a16d`, `VA 0x49a1d1` / `file 0x9a1d1` → `FUN_00499760` | cart flag `+0x8cd`, page `+0x8ce`, page count `+0x8cf`, cart count via `FUN_0053bbb0`, repaint via `FUN_004a1580` | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`, `ev_8dd5b97bab88be4db7c2fee04073c9e6270e8a5ba68f77456612c2e62a2cf168`, `ev_74881f8547be78c84a7a3ac42611e9751b2f5969b84bb3ac0bf7aaa9a9610303`, `ev_cce9620b94851a0d2473106dec4f6eb062f52eb24d180de57ed1d1cfcc1dd5ec` |
| static BACK `0x14200002` cues states `0x23`/`0x29`, writes state-request `+0x54 = 2` and copies `+0x50` to `+0x4c`, then sends virtual `0x138f` (5007) with a zero body; the cue words stay unpinned | `VA 0x4997b8` / `file 0x997b8` → `FUN_00499760` early branch; `VA 0x551870` → `FUN_00551870`; `VA 0x478c50` → `FUN_00478c50` | sound state table `+0x34150 + state*4`, `+0x54`, `+0x50`, `+0x4c`, virtual slot `+0x5c` | `pinned` | `ev_2550261248a7b4f459ca62071be9d410cad0d3f659e686e99292572a882b810f`, `ev_a31cee24ccfa3d2152c47b9c2a07d0d47856547d605c05547d6ef665eae7f7d5`, `ev_7fdaea5680707873b4d44ac381ca11c0f0dad4bdcae2771023db1a7faf101105` |
| GIFTITEM `0x14200071` passes the web gate and a nonempty cart, checks two cash pairs and a gem word, then writes mode `+0x969 = 2` and sends virtual `0x1397` (5015) with no body; shortfalls post the pinned `0x648b38` type-2 or `0x648b14` type-1 captions | `VA 0x49a018` / `file 0x9a018` → `FUN_00499760`; `VA 0x556680` → `FUN_00556680` | `FUN_0053bbb0`, `FUN_0053c010` word `+0x14` vs `0x768b4c`/`0x768b50`/`0x768b54`, `FUN_0053c030` vs `0x768b44`, mode word `+0x969` | `pinned` | `ev_2550261248a7b4f459ca62071be9d410cad0d3f659e686e99292572a882b810f`, `ev_7f1ecd8563e211bcf8e47a8d91cf0088f2610d042ea461c213d37d1768bedc40`, `ev_7fdaea5680707873b4d44ac381ca11c0f0dad4bdcae2771023db1a7faf101105` |
| planet arrows `0x14200008`/`0x14200009` hide the 12x3 grid, wrap theme `+0x17` as 1→12 on UP and 12→1 on DOWN, repaint through one of three context refreshes and reset the three layout words; no send | `VA 0x49a5b0` / `file 0x9a5b0` → `FUN_00499760` | grid pointer `+0x8d1`, theme word `+0x17`, caption control `0x1450002b`, camera via `FUN_0042f870`, reseed words `+0x8d2`/`+0x8d3`/`+0x8d4`/`+0x8d5`/`+0x8d6` | `pinned` | `ev_2550261248a7b4f459ca62071be9d410cad0d3f659e686e99292572a882b810f`, `ev_7f1ecd8563e211bcf8e47a8d91cf0088f2610d042ea461c213d37d1768bedc40` |

| GIRL `0x14202006` writes the shop object's gender byte `+0x60 = 1` (VA `0x49a409`), cues slot `0x1b`, calls `FUN_0052f740(0)` (`+0x16a0`) and hands the BOY id to `FUN_0049ff10` (VA `0x49a3f3`), which makes the BOY face the clickable one and hides GIRL, then rebuilds goods through `FUN_0049ead0(theme==12)`; BOY `0x14202007` mirrors the byte `0` (VA `0x49a4f5`) and the GIRL id (VA `0x49a4df`), with the same three-way refresher branch on `+0x5a`/`+0x51`. The third wave's `+0x18` and its "hides the other button" sentence are corrected in §18 of the statics note | `VA 0x49981a`/`file 0x9981a`, `VA 0x4998a4`/`file 0x998a4` → `FUN_00499760` (`file 0x99760`); `FUN_0049ead0` `VA 0x49ead0`/`file 0x9ead0`, `FUN_0049e2d0` `VA 0x49e2d0`/`file 0x9e2d0`, `FUN_0049f0c0` `VA 0x49f0c0`/`file 0x9f0c0`, face pair `FUN_0049ff10` `VA 0x49ff10`/`file 0x9ff10` | gender byte `+0x60`, control flag `+0x24`, refresh word `+0x16a0`, caption table `DAT_00648530`, item-gender nibble word `+6 >> 7 & 0xf` | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`, `ev_c81631cfac28cfae8077d467e8afe1d198038203a2b815c416ada0e4395b9a7d`, `ev_ca470043d1e53211f0cb449d7749b54ad60d28db71f23388e0b5abba28c1d8ef`, `ev_4ee9f570dd3054b49a18b5212d455b240486a910b32cc1935b4861c3cb33eb88`, `ev_3e515c42ff637c0f86644bc0e39364d32b5767a0d3b6e5aa4836eede47463c9e` |
| press-point walk (`FUN_00546bc0`, the input manager's per-frame click pass): reads the polled cursor from its own `+0x70`/`+0x74`, walks the control group's placed rects in ascending slot order (`PtInRect` at VA `0x546e95`), forms the ordinal `slot + 1` (VA `0x546ea3`), matches it against a control id's low 12 bits with a nonzero high byte (VA `0x5470b5`/`0x5470bf`), requires control flags `+0x24` and `+0x30` nonzero (VA `0x5470fe`/`0x54710a`), and on either zero continues with the **next rect slot** instead of stopping; the surviving control goes to `FUN_005474a0` (VA `0x5471af`). Two controls that share a rect are therefore separated by state, never by geometry | `VA 0x546bc0` / `file 0x146bc0` → `FUN_00546bc0`; `FUN_005474a0` `VA 0x5474a0`; flag accessors `FUN_00409b50`/`FUN_00409bb0`/`FUN_00409bf0`, input-registration pair setter `FUN_00409c30` | cursor point `+0x70`/`+0x74`, group rect array `+0xc`/`+0x10` per group, control `+0x24` (visible), control `+0x30` (click registered) | `pinned` | `ev_3a5bcefcd2989706e9fa77635031b5db84f7d9f41ba3152a22382c3ee9eb9ba3`, `ev_8c6c59df475f20fc3e01580225f932a28ec85c383f438212d6673bde023dbb13`, `ev_4e9c8e54f019be454a3ed9fdc0bd9f0a260828618fc586e229813d968d26c288`, `ev_22160016a1e6cfd6fe67a5a057ffc1d7c01ec413386b154e35ae42da66adf074` |
| entry gender face: `FUN_004984d0` copies the self member record's gender byte `DAT_0077cd28` (record `+0x28`, stored raw by `FUN_0053fe50`) into object `+0x60` (VA `0x4986ad` load, `0x4986c4` store) and tests it once (VA `0x498778`): zero → `FUN_0049ff10(0x14202006)` leaves the GIRL face clickable (VA `0x498797`), any other value → `FUN_0049ff10(0x14202007)` leaves BOY (VA `0x498785`). The constructor clears the byte (`FUN_00497f60`) | `VA 0x4984d0` / `file 0x984d0` → `FUN_004984d0`; `VA 0x497f60` → `FUN_00497f60`; `VA 0x53fe50` → `FUN_0053fe50` | record byte `+0x28`, object byte `+0x60`, control flag `+0x24` | `pinned` | `ev_6ac5b3fdc349ae22285a9fe169167365584b7046a27a7ab263752642774303d2`, `ev_d1d89ce944fa253ea6106baf16538cf8a47b51483fd6535ea40ef25ae44b298b`, `ev_f55e946e3b0cbec6341a615f11e29666b97d6df4ed3ce03eb6bf81a34a824825`, `ev_4ee9f570dd3054b49a18b5212d455b240486a910b32cc1935b4861c3cb33eb88` |
| CONFERENCE `0x142000b6` posts a textless type-`0x14` notice through `FUN_00478c90(0x14,0,0,0)`; no state word, no opcode | `file 0x99760` → `FUN_00499760` case | notice type `0x14`, zero host/text | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`, `ev_7fdaea5680707873b4d44ac381ca11c0f0dad4bdcae2771023db1a7faf101105` |
| MESSENGER `0x142000b8` calls `FUN_004a3060(0)` then selects one notice from the two words of global `0x7684d8`: both zero → type 2 text, first nonzero/second zero → type 1 text, both nonzero → type `0x15` textless; no opcode | `file 0x99760` → `FUN_00499760` case | global `0x7684d8` words `+4`/`+8`, notice types `2`/`1`/`0x15` | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb` |
| BAGSORT `0x142000b7` calls virtual slot `+0x5c` with `0x13ae` (5038) and a zero body; no cart read and no notice | `file 0x99760` → `FUN_00499760` case | virtual slot `+0x5c`, opcode `0x13ae` | `pinned` | `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`, `ev_4053c76feea1b7385e8169d2bd5a4d8e4ce9d7fc4a4cf316ec77b8f76a5b163f` |
| ITEMPRE `0x14200064..0x6b`: `FUN_00499760` enters the try-on block only when record byte `+4` is `< 0x18` or `> 0x1b`; the inclusive `0x18..=0x1b` range jumps to the epilogue with no stage and no notice. In the block worn slot `(word +6 >> 7) & 0xf` must equal global `0x77cd28` or slot 2, an occupied object `+0x8ad` blocks categories other than `0x0b`/`0x16` with VA `0x648878`, and a slot mismatch posts VA `0x6488e4`; a passing good calls `FUN_0049fba0` then `FUN_0052b480` | `FUN_00499760` case `0x14200064..0x6b`, branch VA `0x49ae91..0x49aea2` | record byte `+4`, worn-slot word `+6`, global `0x77cd28`, object `+0x8ad`, call `FUN_0049fba0`/`FUN_0052b480` | `pinned` | `ev_c1e063a2e2a5eb5c72ae39f8553b514cb447193f39b54670bab76d7e707ed4a3` |
| cart rows `0x1401b076..0x1401b07a`: the press resolves the row control, reads its cached record key (`+0x64` 16-bit, `+0x68` 32-bit), erases the matching 0x118-byte cart record and resums the two totals from what is left, then repaints the five rows; no notice, no send | `VA 0x4997ea` / `file 0x997ea` and `VA 0x4997fa` / `file 0x997fa` → `FUN_00499760`; `FUN_0053b9b0` call at `VA 0x499ed3` / `file 0x99ed3`; `VA 0x53f170` find, `VA 0x53e100` erase, `VA 0x53c050` resum | row key `+0x64`/`+0x68`, record key `+0`/`+4`, kind byte `+2`, amounts `+0xc`/`+0x10`, totals `+0x14`/`+0x18`, five-row repaint | `pinned` | `ev_c0d239310f6ca5702d3a6eb259b06e9391f667a753f31fa6f570981975f7dc76`, `ev_e5a1b89d48925f88cc674a30d6bed36da145a7c03c9b9b48e15224c980433599`, `ev_61299a25f11e2566a0c85cc28ce17abdbf01233816c3fd9596acb1e2e0626edb`, `ev_f78cf17ddda910e46319ac98d10b6d997687e4077e8654beeb3727f489cdd8b8`, `ev_0004afe47c400a91bfa956de4d14a3ddc5bbfc781b42714f94e8a474bc238fd2`, `ev_3cbbffec6797781f578197a17d134afc62e08e504a6cfadb7ce0c6b12d48221b` |
| `SETITEM_EX` card table: four entries at object `+0x148`, stride 8, cleared (0x20 bytes) and filled by `FUN_0049e8d0` from the goods vector (pointer `+0x68`, first index `+0xcc`), slot index starting at the featured count `+0x16c`; the first dword is a catalog item word (0 = empty card) and the second dword is never written | `VA 0x49e8d0` / `file 0x9e8d0` → `FUN_0049e8d0`; card writer `VA 0x529230` / `file 0x129230` → `FUN_00529230` | state `+0x148`/`+0xcc`/`+0x16c`/`+0x68`/`+0x6c`, `DAT_00648530` row limit at `+0xdc`, control `+0x6c`/`+0x74` | `pinned` | `ev_f5a5731f208aa4fb892ff52bbbdc81d848747dc45e18c2ac39bcac64043a903a`, `ev_0e9cfe378fd2b4c9890d160b38eb8bbbf2f440aabe8b3e57c22ffe16a1543102` |
| `SETITEM_EX1..4` arm `0x1401d088..0x1401d08b`: the arm resolves the control, requires its `+0x6c` data flag, then reads mode `+0x70` and item word `+0x74`; mode `1` is the cart-add face (set half on `+0x168`, card half on `+0x168` zero and `+0x144` set, the card half copying the `+0x148` slot pair instead of the item word and capping kind-0 records at ten via `FUN_0053bd70`) and mode `2` the wear face (both halves gate on `+0x168` and check a record gender field against `0x77cd28`, then restage `FUN_0052b480`); **any other mode value, including 0, jumps to the epilogue at VA `0x49bfc0` with no store, notice, send or repaint**. The entry face measured mode `0` on both present cards | `VA 0x49b1f7` / `file 0x9b1f7` arm; mode call `VA 0x49b22f`, item-word call `VA 0x49b240`, mode-2 branch `VA 0x49b61f`/`0x49b626`, default jump `VA 0x49b866` / file `0x9b866` → epilogue `VA 0x49bfc0`, slot subtract `VA 0x49b423` / file `0x9b423` | `+0x6c`/`+0x70`/`+0x74` control words, `+0x144`/`+0x168`/`+0x2334`/`+0x22b4`/`+0x22b8` state words, `+0x148` slot pair (index = code − `0x1401d088`), `0x77cd28` gender byte | `pinned` | `ev_ab77bfb0ce2d19dba2e44d2639b7ba435b5f78c2f3f0044a8fa4fea503c23887`, `ev_c62e11ada97e5f341b93d9ee1f828b2ba5a895a92ce0bb066c36006f40ad453b`, `ev_384aa6b173367ed3652729048cc336e0b02fbf7bb9feba1411687c98b9054e90`, `ev_eb4c8a7ed8ea9a7872184314833494bc78dbd88142de70fb49c260d99d1a0c1e`, `ev_6a170a12e463596208fee7616f5fab05740a9afc745f9b9ad194f03da04fafe4`, `ev_1e5e95a725780e93c34e19b32c234947740f7f8568d7f32d04af22963e23a0c8` |
| shopping-bag-add sheet mount: the modal pump `FUN_00476330` builds `CDShoppingBagAdd` for a queued type-`0x11` notice, and the Item Shop posts those notices for a kind-3 catalog record in two places: the `SETITEM_EX` card branch and the `ITEMBUY1..8` row-buy arm. The dispatch is a two-step table: `(type - 1)` indexes the 100-byte case map at VA `0x477928`, whose value indexes the 4-byte case table at VA `0x4778b4`; type `0x11` maps to case **16** at VA `0x476d5c` (the older "case 17" wording counted the notice type, not the case index) | pump `VA 0x476330` / `file 0x76330`, case-16 ctor call `VA 0x476d8e` → `FUN_0045d7c0`, map `VA 0x477928`, case table `VA 0x4778b4`; posters `VA 0x49b5b9` / `file 0x9b5b9`, `VA 0x49ab47` / `file 0x9ab47` | notice type `0x11`, host `0x14200018`, literal `0x646550`, record kind byte `+0xd`, mounted code at `manager + 0x178` | `pinned` | `ev_a74f34a10ff90cf40b10fff179e5d943efa0229fcc7e63368a7a82bf2ec3d75d`; fresh batch `ev_fb05969a6008941644297c0317939b18e213d9f556d58bbc89b0176670ad18ab` (pump type-`0x11` case constructs `FUN_0045d7c0`), `ev_9264052a8ecedc72184bd8cef9643d69e5de0ed7799935727cff36eba945320e`, `ev_08427f7b400ad277d9586d7050843dcccb268a73e36e0901a035d824f2f0058a`, `ev_ee51fc4d7380e20be06273aaf3c2777198ed1b3be2f94dccd695681d71953287`, `ev_6f0dac4a91a5d0591d3294e609941eb9d7d972d0e204868dfea3fa3353fa0a5e`, `ev_ce0df505d9bce22934c9262017f59ae37c7df6f2c8392c7791cbb3576b47e203`; guards `tier3_live_itemshop_class3_row_pick_mounts_the_add_sheet_from_boot`, `add_sheet_mounts_once_per_notice_code_and_closes_on_the_next_press`; mutation replacing the mount assignment with `None`: `the sheet shows the item the notice carried` fails, exit 101 |
| shopping-bag-add buttons `0x82200002..04`: the dialog's handler posts a textless type-`0x64` notice (the close) and calls slot 2 (byte offset 8) of the object at dialog `+0x178` with modes 2 (gem), 3 (cash), 0 (cancel); the drained task adds a local cart record for modes 2/3 and nothing for mode 0 | `VA 0x45da70` / `file 0x5da70` → `FUN_0045da70`; task `VA 0x49c960` → `FUN_0049c960`; cart helper `VA 0x53ad10` | dialog `+0x10` word, dialog `+0x178` object, notice type `0x64`, mode arguments `2`/`3`/`0`, screen item word `+0x25b0` | `ported` | `ev_a4ca090237c9b0a9f99f4f2d920a2f3a0e6200786d457b585a20c3fbe23dfa58`, `ev_53ee455d1a08ffead807b2f070f8c8dc082259e7c5b7c3ca87e7a6af064feb76`, `ev_13d4a69d2ede31c45002cb4600194318472cdd5416fb22355c891a0bde900558`; guards `tier3_live_itemshop_add_sheet_gem_button_adds_a_gem_record_from_boot`, `tier3_live_itemshop_add_sheet_cash_button_adds_a_won_record_from_boot`, `tier3_live_itemshop_add_sheet_cancel_adds_nothing_from_boot` |
| dialog `+0x178` is the current screen's secondary interface: the modal pump stores `*(manager+0xf6c) + 0x3c` through `FUN_00433a20` (`VA 0x47770b` / `file 0x7770b`), and `CStateShop` installs its second slate `0x6485ac` at `+0x3c`; its entry at byte offset 8 is the command forwarder `FUN_0048c2f0`, which pushes the 16-byte task `{0xf, code, mode, 0}` onto the manager queue at `0x762b44` and sends nothing | pump `VA 0x476330`; setter `VA 0x433a20` / `file 0x33a20`; state ctor `VA 0x497f60` / `file 0x97f60`; forwarder `VA 0x48c2f0` / `file 0x8c2f0`; queue push `VA 0x478d50` | manager `+0xf6c`, dialog `+0x178`, slate words `0x6485bc`/`0x6485ac`, task id `0xf`, global `0x762b44` | `pinned` | `ev_5a56bd4c6cefe0c416c5e7d2a9f0bd0d3debef75b0f5235f8b4dbc93e9b5492d`, `ev_10d41781b07cc2378fb5e6af943447d33c0df463b9e3d4078d6a04244f38a6f3`, `ev_db25df0fee5da70edfa64c39c52374720e87c555452d27c73704db3059dedce4`, `ev_fa3218f27043c6ced76605a57722218c6fd870caa65f4bc6f3abd84b1365808e`, `ev_7323e65b7cd250dc6357e94e655c6414dc5879d888711725cf20750ebacc0ac1` |
| the task `0xf` drain calls the screen's primary slot `0x20` with `(code>>16, code&0xffff, mode, 0)`; for `CStateShop` that is `FUN_0049c960`, whose `(0x11,0x18)` arm adds a kind-0 cart record with currency `0x43` (cash) or `0x47` (gem) through `FUN_0053ad10`, gates the ten-record ceiling (`0xa`, literal `0x648940`) and the gem wallet (`0x768b44`, literal `0x64897c`), repaints, and self-clicks cart-RIGHT `0x14200073`; mode 0 (cancel) reaches `FUN_0048c360`, which returns at once — **the add sends no opcode** | drain `VA 0x477990` / `file 0x77990`; entry `VA 0x49c960` / `file 0x9c960`; cart helper `VA 0x53ad10` / `file 0x13ad10`; generic arm `VA 0x48c360` / `file 0x8c360` | task record `{0xf, 0x00110018, mode, 0}`, screen `+0x25b0` item word, `+0x2334`, cart helper currency byte, catalog `+0x10`/`+0x14` | `ported` | `ev_d6a8ea7f6a06fe7d34d824c0f31fe08613b76533442faa558c68ec7cf9d71c23`, `ev_6d206b69e014ac092c98df7ab39c13569e1c3efe13ddc7ab9b20781dc14daacc`, `ev_69e97f81ad5218f1d8c7e5a0056dcfd580bd127f4eb93eae6b06d4ff178e9f40`; guarded from the row pick, not the buttons |
| the sheet's two price cells: the show arm `FUN_0045d890` parses the queued notice text with `atol` into an item id, resolves it through `FUN_0052dba0`, and inks control `0x82400005` from record `+0x1c` (name), `0x82400006` from `+0x10` (gem word) and `0x82400007` from `+0x14` (won word) | `VA 0x45d890` / `file 0x5d890` → `FUN_0045d890` | notice text, catalog record `+0x10`/`+0x14`/`+0x1c`, controls `0x82400005..07` | `pinned` | `ev_ac5fbe1b6be08024ae9d5d40f91da0195a4bcf2f7aab1e02e71dd56736829845` |
| catalog purchase class `+0xd` (file row byte `+12`): the row-buy arm `0x49aa05` reads it at `VA 0x49ab0f`; class 3 posts the sheet notice and returns above the wallet and ceiling gates, class 2 adds currency `0x43`, class 1 currency `0x47`, and no add call exists for any other class; the shipped table pairs class 1 with a gem word only (351 rows), class 2 with a won word only (58), class 3 with both (1,038) and class 0 with neither (94) over all 1,541 rows | loader `VA 0x52cff0` / `file 0x12cff0` (class read `VA 0x52d249`); arm `VA 0x49aa05` / `file 0x9aa05` | descriptor `+0xd`, gem word `+0x10`, won word `+0x14`, catalog word `0x77b540`, wallet `0x768b44` | `ported` | `ev_575d9d19e827b0a79ce6fc76d0cbed39853de577019c9b5be512c2f43733c442`, `ev_68a0f76f00eb40e182eb558d91a285636e81599b3a60585aee2333c4784464d7`; guards `tier3_live_itemshop_row_pick_stages_the_class_currency_from_boot`, `row_pick_stages_the_cart_record_the_catalog_class_allows`, `installed_purchase_kinds_pair_with_exactly_one_price_word` |
| control resolver: `FUN_0048bcf0` returns a control by one-based ordinal for a code with zero high bits, else walks the control list comparing each control's virtual slot `0xc` id; it resolves by id only and never by point, so it cannot separate two controls that share a rect | `VA 0x48bcf0` / `file 0x8bcf0` → `FUN_0048bcf0` | control array `+0x44`/`+0x48`, virtual slot `0xc` | `pinned` | `ev_70be12d489fd9b78e091587c13bd5d6d057ee0b462716d6ffb8430473ae68c04` |
| SHOPMASTER `0x14600053` cues the NPC greeting voices: `FUN_00498bc0` calls `0x551870(DAT_0067e018 + 0x28, 0)`, then advances the global and wraps it to `4` once it passes `6`; the shipped value is `4`, so presses cycle slots `0x2c`/`0x2d`/`0x2e` (`O2PlanetNPC.ojm` mode-2 indices `4`/`5`/`6`, boot row 1 base `0x28`, one merged `0x34`-slot one-shot cache with `bgEffect.ojm`) | `VA 0x498bc0` / `file 0x98bc0` → `FUN_00498bc0`; emitter `VA 0x551870` → `FUN_00551870`; bank loader `VA 0x550db0` → `FUN_00550db0` | `DAT_0067e018` (initial `4`), boot-table row 1 mode-2 base `0x28`, cache `+0x34150 + slot*4`, flag `+0x2354` (`+0x8d5`) | `pinned` | `ev_b236b6fb27b6987b6621cf0a97a232115de11ddc0f7446331dec113f5f370044`, `ev_82458183e7edcc8adbc30fbac48beab4093200016fbec6e62f45ad26b5f316fe`, `ev_23e475341762311355b441470328949b7abfe0118c606639fb20ec5203fe78aa`, `ev_a9fb8aefefa70e2a45105090df82976fd44527a81a7029fd83d4f64e1a2bfd3e`; guards in `docs/audio-cue-inventory.md` §Shopmaster greeting guards |

## Tier-3 live-input guards (third wave)

`docs/parity/itemshop-live-input-statics.md` holds the fresh static
reads, the BOY shared-rect OPEN note and the run mutation proofs.
All four guards boot through the recording gateway, press staged
`.bnd` rects and skip cleanly when `install-root` is absent:

- `tier3_live_itemshop_girl_tab_writes_the_byte_from_boot`
  (`0x14202006`) — gender byte, BOY face left clickable, plain
  refresher, wire-quiet.
- `tier3_live_itemshop_conference_posts_the_type_20_notice_from_boot`
  (`0x142000b6`) — type-`0x14` notice, no wire.
- `tier3_live_itemshop_bagsort_sends_the_empty_5038_from_boot`
  (`0x142000b7`) — one empty 5038 on the game socket.
- `tier3_live_itemshop_messenger_posts_the_available_notice_from_boot`
  (`0x142000b8`) — staged available branch, type-`0x15` notice, no wire.

BOY (`0x14202007`) was left `NONE` by this wave on the older "the
arms hide the other button" reading. The sixth wave settles it (guard
section below): the arms make the *other* face clickable and the press
walk skips the zero-`+0x24` face, so the identical rects are not a
blocker.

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

The sixth wave adds the two featured cards the entry face really
carries, on the mode-0 default path the arm takes when the mode word is
not 1 or 2:

- `tier3_live_itemshop_setitem_ex3_press_is_silent_from_boot`
  (`0x1401d08a`, card slot 2) and
  `tier3_live_itemshop_setitem_ex4_press_is_silent_from_boot`
  (`0x1401d08b`, card slot 3) — each fills two cart records, presses a
  point the board's hit test maps to that card's own slot, and asserts
  the whole shop face plus the board's pixels at one paint clock are
  unchanged, with no wire frame.

The eighth wave adds the row pick's purchase-class gate and the path
behind the cart-add sheet's buttons:

- `tier3_live_itemshop_row_pick_stages_the_class_currency_from_boot`
  (`0x14200018` / `0x1420001f`) — the shipped featured board's gem-only
  row adds 9500 gem and its cash-only row 4500 won, with no wire frame;
  the seam companion
  `row_pick_stages_the_cart_record_the_catalog_class_allows` pins the
  class-3 sheet notice, the class-0 refusal and the ceiling order, and
  `installed_purchase_kinds_pair_with_exactly_one_price_word` pins the
  shipped class↔price pairing over all 1,541 rows.

Still `NONE` in this scene, each on one unpinned word or function
(the fifth to eighth waves pin the rest around them, see
`docs/parity/itemshop-live-input-statics.md` §12-22):

- *(no card row is `NONE` any more: the tenth wave moved `EX1`/`EX2` to
  `LIVE`.)* All four `SETITEM_EX` cards (`0x1401d088..0x1401d08b`) are
  `LIVE` on their mode-0 default path. The sixth wave's "the closed state
  carries no control for EX1/EX2" was a read artefact: the tenth wave's
  stopped-state read measured four `CCBtnSetItem` controls (array slots
  126..129) with the data flag set, four non-empty `+0x148` slots and the
  featured count `+0x16c` = 0. Guards
  `tier3_live_itemshop_setitem_ex1_press_is_silent_from_boot` …
  `..._ex4_...` and the tier-0 pin
  `item_shop_setitem_cards_map_all_four_staged_slots_and_no_other`
  (`docs/parity/itemshop-live-input-statics.md` § tenth wave). What stays
  open is the writer of `+0x70`: while it is 0, the mode-1 add face and
  the mode-2 wear face cannot be pressed from any live boot. Next step:
  read `+0x70` at a set-item buy face.
- `SHOPPINGBAG_ADD_GEM/CASH/CANCEL` (`0x82200002..04`) — evidence is
  done: the pump stores the screen's secondary interface at dialog
  `+0x178`, its entry at byte offset 8 is a command forwarder, the
  drained task runs `FUN_0049c960`, and the three buttons differ only in
  a mode word that picks a local cart record (currency `0x47` gem /
  `0x43` cash) or nothing (cancel). **No opcode exists on this path.**
  `SHOPPINGBAG_ADD_NEXT_STEP`'s 5000/5001 premise is refuted. The ninth
  wave landed the missing feature — the modal mount and the three
  buttons' click routing — so the rows are `LIVE` (guard section
  below). What remains open there is the ceiling and gem-wallet notice
  ink and the gem-wallet gate itself, which our client still defers to
  checkout.
- BOY (`0x14202007`) — moved to LIVE by the sixth wave (guard section
  below); the press walk and the entry gender byte `+0x60` are pinned.

## Tier-3 live-input guards (seventh wave)

`docs/parity/itemshop-live-input-statics.md` §17-20 holds the fresh
static reads (the press-point walk, the entry gender byte `+0x60`, the
face-flip rule) and the three run mutation proofs. Both guards boot
through the recording gateway, press the shared `.bnd` rect and skip
cleanly when `install-root` is absent:

- `tier3_live_itemshop_boy_face_takes_the_shared_rect_after_the_girl_press`
  (`0x14202007`) — the two faces pair to one rect; the first press runs
  the GIRL arm at the entry byte zero, the second press at the same
  pixel reaches the BOY arm, each flip repaints the rect, no wire frame.
- `tier3_live_itemshop_boy_face_is_live_for_a_male_record_from_boot`
  (`0x14202007`) — a staged male character record makes the BOY face the
  live one at entry, so the first press already runs the BOY arm.

Seam guards under them: `shop_gendered_press_at_the_shared_rect_flips_the_live_face`
and `shop_entry_seeds_the_gender_face_from_the_character_record_byte`
(`crates/o2jam-shell/src/screens/game/mod.rs`), plus the constant pins
`shop_gender_arms_keep_their_byte_and_hand_the_other_face_the_press` and
`shop_gender_filter_keeps_only_the_live_face`
(`crates/o2jam-shell/src/screens/side.rs`).

## Tier-3 live-input guards (eighth wave)

`docs/parity/itemshop-live-input-statics.md` §21-22 holds the fresh
static reads (the `+0x178` chain, the task drain, the purchase class)
and the four run mutation proofs:

- `tier3_live_itemshop_row_pick_stages_the_class_currency_from_boot`
  (`0x14200018` / `0x1420001f`) — on the shipped featured board the
  gem-only row adds 9500 gem and a cash-only row 4500 won, the two cart
  records ink the strip, and no wire frame leaves.
- Seam guards: `row_pick_stages_the_cart_record_the_catalog_class_allows`
  (class 3 posts the sheet notice above the ceiling, class 0 adds
  nothing, both currency words land in the right column) and
  `installed_purchase_kinds_pair_with_exactly_one_price_word` (the
  shipped table's class↔price pairing, all 1,541 rows; skips cleanly
  without `install-root`).

## Tier-3 live-input guards (ninth wave)

`docs/parity/itemshop-live-input-statics.md` §23-24 holds the fresh
static reads (the pump's case map and case table, the mount tail, the
type-`0x64` close, the task entry's mode order) and the recorded
contradictions. All four guards boot through the recording gateway,
page the browse list to a class-3 row, press the staged
`Dialog_Shopping_Add.bnd` rects and skip cleanly when `install-root` is
absent:

- `tier3_live_itemshop_class3_row_pick_mounts_the_add_sheet_from_boot`
  (`0x14200018` row) — the pick adds no record, the type-`0x11` notice
  mounts the sheet, the sheet inks the item name and the row's gem word
  over the board, no wire frame leaves.
- `tier3_live_itemshop_add_sheet_gem_button_adds_a_gem_record_from_boot`
  (`0x82200002`) — mode 2: one gem-currency record, the G total grows by
  the row's gem word, the strip repaints, the sheet closes, no wire.
- `tier3_live_itemshop_add_sheet_cash_button_adds_a_won_record_from_boot`
  (`0x82200003`) — mode 3: one won-currency record, the W total grows,
  sheet closed, no wire.
- `tier3_live_itemshop_add_sheet_cancel_adds_nothing_from_boot`
  (`0x82200004`) — mode 0: no record, both totals zero, the sheet closes
  and the board answers again, no wire.

Seam guards under them:
`add_sheet_mounts_once_per_notice_code_and_closes_on_the_next_press`,
`add_sheet_buttons_add_their_pinned_currency_and_cancel_adds_nothing`
(`crates/o2jam-shell/src/screens/game/shop.rs`),
`buttons_forward_the_pinned_modes_and_cancel_orders_none` and
`the_press_resolves_only_inside_a_staged_button_rect`
(`crates/o2jam-shell/src/screens/sheet_controls/shopping_bag_add.rs`),
plus `cart_totals_follow_the_add_time_currency_not_the_catalog_class`
(`crates/o2jam-shell/src/screens/side.rs`).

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
