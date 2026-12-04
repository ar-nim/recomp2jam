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

| 5001 purchase answer reads four `i32` wallet words, a `0x77cce4`-sized bag list, two wallet words, an `i32`-counted restock list and the free-pass tail; no verdict word exists in the body | `file 0x160a40` → `FUN_00560a40` | wallet words `+0..+0xc`, `DAT_0077cce4`, restock count and pairs, free-pass tail | `pinned` | `ev_7795c27746a7c77fbf91812e7bca075a75a13c1d0ea4e199b2f751a666a5966f` |
| BAGSORT virtual send 5038 carries no body: control `0x142000b7` pushes `0x13ae` inside `FUN_004b9dc0`; the receive dispatcher has no 5038 case | `file 0x9bfa8` → `FUN_004b9dc0` | virtual-send opcode `0x13ae`, no wire reads | `pinned` | `ev_4053c76feea1b7385e8169d2bd5a4d8e4ce9d7fc4a4cf316ec77b8f76a5b163f` |
| purchase confirm `0x1398` selects payment mode `0`, whose enter arm builds a form POST to `payment_input.aspx?` with `USER_INDEX_ID=` and `aid`/`sid`/`tid` id+flag pairs; bag group order `tid`, `sid`, `aid` | `file 0x9d560` → `FUN_0049d560` call at VA `0x49dd9b`; `file 0xf38b0` → `FUN_004f38b0`; `file 0x13340` → `FUN_0053d340` | object `+0x25a4`, selector `DAT_0067e318`, state strings `+0x68`/`+0x84`, bag record word `+0`, id `+4`, flag byte `+2`, key literals VAs `0x64caf8`–`0x64cb08` | `pinned` | `ev_1bffd6268b1a304857afc9096221be04886a4f66562abf82983a926a9ed40537`, `ev_869b49b7692e197c1ca821cbfdff3adc9e6946cee5700096fb2d6da7d6332b59`, `ev_69cd99e372194121b3e7ae76a07429a771022b75e53325e33052c37e944f97a6` |
| BUYITEM cash shortfall posts a type-2 MESSAGE event with host `0x14200004` and the caption literal at VA `0x648b38` / file `0x248b38`; the sheet's own body is a local message, not a catalog paint | `file 0x99760` → `FUN_00499760`; `file 0x76330` → `FUN_00476330` | wallet globals, event word `(type << 16) | (host & 0xfff)`, caption literal, `Dialog_Question1` controls | `pinned` | `ev_d31e2d531511dbeea2b53fc73bed841f01ab291028fbb4cd8cc679c6f5d7a44c`, `docs/parity/cart-catalog-regions.md` |
| modal queue gate `+0x25a0` hides both wallet digit writers while a MESSAGE sheet is up, leaving the baked `G`/`W` letters | `file 0x98ab0` → `FUN_00498ab0`; `file 0xa21a0` → `FUN_004a21a0` | modal queue at `+0xf70`, shop word `+0x25a0`, staged cell blocks `+0x235c`/`+0x236c` | `pinned` | `ev_f2aff40b2c8f1520c957d526f940c937f10d6ad76a43d7c901978213a3466230`, `ev_8c9dfd4d88c3a368ccb70025ad823c19d58d2a2f1bd1ad7ee7479cce69ae7011` |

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
