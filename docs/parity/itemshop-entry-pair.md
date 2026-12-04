# Item Shop entry pair — region read (#877)

Static-first read of the Item Shop entry board. The executable is the
spec; the paired frames are only a regression net (`docs/parity-method.md`).
Version pin: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
All offsets below are file offsets; `VA = file offset + 0x400000`.
REA 6.10.1 / Ghidra 12.2. No bytes or decompiled text are copied here.

## Frames and measure

| frame | path | note |
|---|---|---|
| exe | `~/scratch/paired-shots-v3/states/itemshop-entry/exe.png` | `USABLE` in `docs/parity/scene-parity-gate.md`; four 4500-won cards, 코스튬 tab lit, empty bag, page `01/03` |
| old rust leg | `~/scratch/paired-shots/states/itemshop-entry/rust.png` | the 0.671 pair in the ticket; an old 2026-11-23 leg, not the current client |
| current rust | `~/scratch/itemshop-entry-shots/final/shop-native.png`, sha256 `58795850e018a6136d58c76a97d5bcad85b5ea339c98dc09466278a429ce40fd` | `recomp2jam shots` at this lane's base, `CARGO_MANIFEST_DIR`/`O2JAM_INSTALL_ROOT` unset, as `scripts/gate-check.sh::run_scene_parity` runs it |

The gate measure is `scripts/check-scene-parity.py::structural` (grayscale,
2 px Gaussian blur, `check-pair-ssim.py::ssim`), bar 0.99. `compare -metric
SSIM` was run only as a guide; ImageMagick reports distortion, so its
0.1596 / 0.0269 whole-frame numbers correspond to raw SSIM 0.8404 / 0.9731.
Region numbers below use the gate measure, not ImageMagick.

Same scenario on both sides: tester `Lv.7 tester`, gem `15533`, cash `0`,
four featured goods at `4500` won / `0` gem, MY BAG empty, page `01/03`.
No scenario delta is used to explain a region (`CODING_STANDARDS.md`).

## Regions: old pair → current pair

Boxes are inclusive canvas pixels. The old leg is named first; the current
shot is the second number. Regions not in this table (tab art other than the
highlight, price glyph cores, cart icon bodies) were checked inside the
same boxes.

| region | box | old structural | current structural | what diverged |
|---|---|---:|---:|---|
| goods grid | (203,52)-(781,382) | 0.4247 | 0.9918 | old leg stacked eight narrow raw rows over the four full-body cards and showed item icons in a left gutter; current leg stages four card parents and one frame per figure |
| price bands | (205,228)-(780,270) | 0.5416 | 0.9898 | old leg put row-price text on the blank strip; current leg inks the four card price rows with the exe's digit sprites |
| cart rows | (125,404)-(590,568) | 0.9900 | 0.9990 | icon strip (128,450)-(173,565), old 0.8834 → current 0.9999: the old leg painted cart type icons on empty rows |
| tab strip | (415,5)-(792,53) | 0.9238 | 0.9998 | highlight row (420,36)-(790,52), old 0.8844 → current 0.9998: old leg lit `첫번째` instead of the exe's `코스튬` submenu |
| promo / right pane | (590,385)-(797,599) | 0.7276 | 0.9999 | old leg left the shop-master pane empty; current leg mounts the baked mascot |
| left panel | (3,5)-(190,380) | 0.9716 | 0.9755 | wallet/level glyph shapes only; approved modern-font raster, not staged geometry |

Whole frame: old structural 0.6892 (legacy `metrics.json` raw SSIM
0.671388) → current structural **0.9920** (raw ImageMagick guide 0.9731).
The entry state therefore clears the 0.99 bar and joins `PAIRS`.

## Exe sources of each region

Evidence ids are this lane's REA batch and its per-procedure view. The
batch ids are `ev_0b29ba4181ffa3f526b9316ab294911e740dd44c7103ede12af69bc774419940`
(grid/cards/tab/open) and `ev_be9c750e31ac26aa04a3dc986e0e32fac5b92e21a82417de3154a5a421476620`
(price writers/vector/cart gate).

### Goods grid and cards

- `FUN_0049ee90` (VA `0x49ee90`, file `0x9ee90`; view
  `ev_99e6f472aadc532d8f8767e59c28ca97bdce8330787802d592299064f30a24f3`).
  It derives a count from the staged vector at `+0x68`/`+0x6c`, reads the
  page word `+0x78`, and fills eight slots at `+0x7c + slot*8` while the
  page window and slot count both hold. Each slot writes its name from
  `FUN_0052dba0(id)+0x1c` into `0x1440002c+slot` and its figure from
  `FUN_0052e730(id,1)` into `0x14600035+slot`. The routine writes no
  price cell.
- `FUN_0049ead0` (VA `0x49ead0`, file `0x9ead0`; view
  `ev_2dbd055a2fcf6bcc7c92ad6851cf2748fd369baa57b2deb517e30bbeb9bf077d`)
  rebuilds that vector from `DAT_00648530[submenu][category]`, keeps only
  records whose worn slot equals the gender word or is `2`, and resets
  `+0x78` to zero.
- `FUN_0049e8d0` (VA `0x49e8d0`, file `0x9e8d0`; view
  `ev_57aa8b1e278724448c70bd72c889a92850601ad513d98d209379b2343b4678bd`)
  adds four featured goods from `+0xcc` plus the count `+0x16c`, resolving
  controls `0x1401d088+slot` and calling `FUN_00529230` (VA `0x529230`,
  view `ev_b42cb859d5cee639d9f4eaf446d71c7053afaf56aa6670d6953a8ab08e024c4b`)
  for each. That writer fills the card's child cells; its figure box is
  not the card blit origin (the contradiction is recorded in `docs/shop.md`).

Staging: `State_ItemShop.bnd` (slot 1463, data offset 65475546, 186 rects,
code-ordinal pairing) supplies the four parent rects; `SHOP_SET_CARD_PARENT_IDS`
and `SHOP_SET_CARD_CHILD_CODES` in `crates/o2jam-shell/src/screens/side.rs`
name the cloned children. `SHOP_FEATURED_FIGURE_BLIT_OFFSETS` in
`paint.rs` holds the parent-to-figure offsets measured against the entry
frame. Guard: `itemshop_entry_inks_featured_card_titles_at_the_staged_set_children`.

### Price bands

- `FUN_004a21a0` (VA `0x4a21a0`, file `0xa21a0`; view
  `ev_3b14d2a9a38d3937cb278779f9f75513091590e0dc124fe8ecc3603d9e6035d4`)
  forks on the face flag `+0x144`. Its flat-grid arm writes eight
  `ITEMWON`/`ITEMGEM` cells (`0x14400054+slot` / `0x1440005c+slot`) from
  record words `+0x10`/`+0x14`. Its card arm writes the four card prices.
- `FUN_004a1eb0` (VA `0x4a1eb0`, view
  `ev_9b9342b9084ff30026d005f5deb62d36592ce4a868a5b2d8c82874f3a02c9765`)
  and `FUN_004a2010` (VA `0x4a2010`, view
  `ev_24291189e9c08e11620768b317f616f2d0288d65fb5b8298de7c8be8ac76fb54`)
  split won and gem words into decimal digits on an 8 px pitch, then add
  prefix frame `0xb` (won) and `0xa` (gem). `FUN_004984d0` (VA `0x4984d0`,
  view `ev_f1b713146aa08eddb8ea3c71363280f41b9179facf6783b6415d8f53945b8ae9`)
  loads the two font bodies by name at state open.

Staging: the cloned `SET_PRICE` cell `0x14400094` under each parent comes
from the parsed bind; `stage_shop_price_fonts` publishes the two archive
bodies by literal name because `ControlList` gives them no code.
`paint_shop_board` calls the row-price writer only when the face flag is
flat, so the featured face no longer inks the old blank strip. Guard:
`itemshop_entry_price_tags_match_the_exe_ink_blocks`.

### Cart rows

- `FUN_004a1580` (VA `0x4a1580`, file `0xa1580`; view
  `ev_b5234914783a3f92717c623ebda94bf32db3d1c67ff04f417a5fe3ee6a6ef49b`)
  loops five `0x1401b076+row` cells and computes `page*5+row`; only an
  index below the cart length takes the occupied arm.
- `FUN_005299b0` (VA `0x5299b0`, view
  `ev_44c59b7fb4b84f03f10122a1bf5cc9fe588dd39c97da4fb0ac98d8274c371e02`)
  writes the occupied row's children 0/2/3 and leaves children 1/4 alone.
- `FUN_004a1010` (VA `0x4a1010`, view
  `ev_bab36ee586aa95187a524780c6906cd1ad1f6e93962e5ed32937b7c7f78bf8a6`)
  enables/disables cart controls from count `+0x2334`, including
  `0x142000b7` and the five row cells.

Staging: `SHOP_CART_TYPE_CODE` `0x1450007c` carries
`Shop_Cart_TypeImage.ojs`; `shop_cart_face_controls_kept` and
`cart_row_cells` read staged rects, and empty rows hide the icon body.
Guards: `cart_type_icons_hide_on_rows_without_a_cart_record`,
`cart_row_cells_follow_pinned_child_ordinals_and_record_offsets`, and
`shop_entry_hides_the_cart_face_until_a_row_pick_opens_it`.

### Tab strip

- `FUN_00498bc0` (VA `0x498bc0`, file `0x98bc0`; view
  `ev_58bd9f94971d38003b649f9ac39d78973551ed5ba8422d481b14811bae24c29c`)
  handles `0x1420100a..0e`, writes category `+0x58`, resets submenu
  `+0x59` and the two face flags `+0x168`/`+0x144`, and rebuilds the
  vector. `FUN_004a0660` (VA `0x4a0660`, view
  `ev_c93a046193c45a68806de16db9b60a4a8ded8a5538f11b73864361a6c29f430a`)
  resolves the six submenu captions from `DAT_00648530` and sets one
  frame on each `0x14208012+slot`.

Staging: `shop_shop_frame_for` selects one `[inactive, selected]` pair
per submenu cell from the staged `Shop_SubMenu*.ojs` bodies; no literal tab
coordinate is painted. Guard:
`entry_frame_selects_one_special_submenu_pair_and_the_dark_card_face`.
The mutation proof is quoted in the lane report.

### Promo / right pane

`FUN_004984d0` (same view as above) mounts the shop master on the
art-less `IDC_IMAGE_SSHOP_SHOPMASTER` (`0x14600053`). `stage_shop_master_mascot`
attaches `Shop_Master_main.ojs` to the parsed rect and the sprite's own
archive anchor `(654,446)` places it. No new geometry literal is used.

## Guards and red proofs

- `test_itemshop_entry_pair_uses_the_native_named_shot` (script test) fails
  when the `PAIRS` row is dropped or points at another shot. A mutant
  checker with that row removed fails the named test.
- `shots::tests::itemshop_entry_pair_names_the_native_walk_shot` names the
  live chain `main.rs::Command::Shots` → `shots::write_shots` →
  `shots::capture_all` → `side_native_shot_name(SideScreen::Shop)` → `shoot`.
  With `SideScreen::Shop => "shop-native"` mutated to `"shop-mutant"`,
  both this guard and `shots::tests::has_native_companion` failed under
  `scripts/mutate.sh` (exit 101, tree restored and rebuilt clean).
- Tab strip's `entry_frame_selects_one_special_submenu_pair_and_the_dark_card_face`
  was mutated the same way by dropping the selected-submenu increment; it
  failed with `left: Some(0), right: Some(1)` (exit 101).

No new production function was introduced: every fix named above was
already on this base from the earlier #877/#886 close-out lanes. This lane
reads and pins them, and closes the missing gate row.

## Still OPEN

- The four parent-to-figure blit offsets are pinned by frame alignment,
  not by an exe literal. Next step: one winedbg stopped-state read of the
  four image-control rects.
- The parsed `item_type` low byte → goods entry `+4` category join is
  inferred from shipped data, not a stopped-state record. Next step: read
  one exe goods record at `+4`/`+6` with its `Itemdata_Korea.dat` row.
- Per-item gem price source stays OPEN (record `+0x18` mapping); the
  observed `0` is the only inked word.
- The left-panel text delta is the approved modern rasterizer decision
  (`e8d01`), not a geometry claim. The card animation phase for the cart
  frame is a separate capture-class difference (`docs/parity/shop-cart-pose.md`).
