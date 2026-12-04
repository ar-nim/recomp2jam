# Item Shop cart: region-level diff behind the MESSAGE sheet (#886)

Static-first lane `itemshop-cart-catalog`. No exe was booted and no capture
was made here. Version pin: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`;
REA 6.10.1 / Ghidra 12.2, shared document `target-83a045418b62.exe`,
analysis digest `547bdf93bd6e607cbb88c4dbd6133b7dc54ce7ab567c389324768dbdb3e68c2c`.
All addresses below are VAs; file offset = VA − `0x400000`. Behaviour is
described in our own words; no decompiled text or copyrighted bytes are
copied here.

## Pair used for the region diff

The gate pair is the pinned v3 quiesced exe frame
`~/scratch/paired-shots-v3/states/itemshop-cart/exe.png` and the current
native shot `~/scratch/itemshop-entry-shots/base/shop-cart-native.png`
(generated from HEAD `1f7d83e4` with `recomp2jam shots --out-dir` and no
`CARGO_MANIFEST_DIR`/`O2JAM_INSTALL_ROOT`). Both sides are 800×600. The
checker's structural SSIM (Gaussian sigma 2) is **0.9921**, unchanged by
this lane. `~/scratch/paired-shots/states/itemshop-cart/` is the older v1
pair (0.76042 raw); it is not the gate frame and is not used for a verdict.

Region crops, diff heat maps and per-cell scores are in
`~/scratch/cart-catalog/`. The blurred-diff components outside the sheet,
in descending size, are at `(531,121)-(597,185)` (card-4 name/price),
`(393,480)-(421,551)` (cart delete cells), `(27,246)-(114,266)` (wallet
row), `(375,93)-(441,134)` (card-2 title), `(202,566)-(267,588)`
(BUYITEM/pager plate), `(404,68)-(439,116)` (card-2 figure),
`(653,220)-(715,232)` and `(653,67)-(715,81)` (card-4 detail/title).

| Cell | Box (native px) | Structural SSIM | What differs | Class |
|---|---|---:|---|---|
| C1 catalog tabs | `(200,10)-(790,49)` | 0.9929 | Sub-tab glyph raster only; same selected `스페셜샵` group and same six sub-tab cells | presentation (`e8d01`) |
| C2 card 1 | `(208,53)-(347,189)` | 0.9966 | Same `봄` title and figure pose; glyph/edge speckle | presentation |
| C3 card 2 | `(357,53)-(488,189)` | 0.9961 | Exe `투스`; ours `해적왕재림`. Figure phase differs | catalog content + capture-class pose |
| C4 card 3 | `(498,53)-(629,189)` | 0.9979 | Exe `해피`; ours `펠리`. Figure phase differs | catalog content + capture-class pose |
| C5 card 4 and price | `(639,53)-(772,246)` | 0.9873 | Exe `콘트루리`; ours `절대정령반지x50`, with an extra `판매가 3000 W` line | catalog content |
| C6 MESSAGE sheet | `(240,189)-(560,410)` | 0.9992 | Same CP949 caption, same rect and buttons; ink is brighter/bolder in ours | presentation (`e8d01`) |
| C7 identity and wallet | `(20,50)-(181,366)` | 0.9681 | `Lv.7:tester` raster, avatar pose, wallet digit raster; bare `G`/`W` in both | presentation + capture-class pose |
| C8 shopping bag | `(0,462)-(440,590)` | 0.9720 | One cart row in exe, five in ours; row names/prices/pager digits differ | cart wire state |

The largest diverging cells behind the sheet are C3, C4 and C5. C6 is the
sheet's own content, not catalog chrome.

## Exe sources, per cell

Fresh decompile batches: `ev_d31e2d531511dbeea2b53fc73bed841f01ab291028fbb4cd8cc679c6f5d7a44c`
(BUYITEM dispatcher, queue pump, tab dispatcher, featured-card refresh) and
`ev_a52a5773f041f639e5566938742e0b57dd7678a1eb98961a804c184b36d899fb`
(card writer, row-name writer, price writer, cart-row refresh). The session
document is `ev_696158c42763ef469cb735213401bf31c2ad2491166f43c4e42f3f17adba8e7d`.

- **C1 tabs.** `FUN_00498bc0` (VA `0x498bc0`, file `0x98bc0`) handles the five
  category codes `0x1420100a..0x1420100e`. It selects one of six sub-tab pairs
  from `DAT_00648530` (six rows of five cells), writes the state category byte
  `+0x58`, clears the sub-tab byte `+0x59` and the face words `+0x168`/`+0x144`,
  and sets each sub-menu frame through `FUN_0042f870(2*i+1, 2*i+2)`. Both legs
  show the same selected category; only the raster differs. Evidence:
  `ev_d31e2d531511dbeea2b53fc73bed841f01ab291028fbb4cd8cc679c6f5d7a44c`;
  prior pin `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e`.

- **C2–C5 card titles, figures and prices.** `FUN_0049e8d0` (VA `0x49e8d0`,
  file `0x49e8d0`) refreshes four `0x1401d088 + slot` parents from the selected
  goods at `+0x148 + slot*8`; it calls `FUN_00529230` (VA `0x529230`, file
  `0x529230`) for each non-empty good. That writer resolves the item record,
  inks its name word into child 2 through `FUN_0050f520`, formats the two
  bonus lines from record words `+0x24`/`+0x28` with the literals at
  VA `0x64c6cc`/`0x64c6b4`, and calls `FUN_0052b480` for the figure. It writes
  a 124×150 rect (`0x59,0x3c,0xd5,0xd2`) at control offset `+0x1fc` and an
  anchor from the figure write minus `0x5a`/`0x3c`; it writes **no price**.
  The eight grid names come from `FUN_0049ee90` (VA `0x49ee90`, file
  `0x9ee90`): it reads the catalog id vector at object `+0x68`/`+0x6c`, fills
  eight slots at `+0x7c + slot*8`, reads each item's name word at record
  `+0x1c`, and writes controls `0x1440002c + slot` and `0x14600035 + slot`.
  The price cells belong to `FUN_004a21a0` (VA `0x4a21a0`, file `0xa21a0`):
  with face word `+0x168 == 0` it writes the eight grid prices when `+0x144 == 0`
  and the four card prices when `+0x144 != 0`. So C3/C4/C5 are the catalog
  records and the card face gate, not a misplaced rect. Evidence:
  `ev_a52a5773f041f639e5566938742e0b57dd7678a1eb98961a804c184b36d899fb`;
  prior pins `ev_dfbca1e74791aeafa77d80727f86744a06321c27c02028f3f842e6bcffcae2cf`,
  `ev_bec61aed24fe4e55a65cb2e57e9f4c8a61931361797bbb581913823e28d3cf96`.
  The animation phase (eyes/arms) is a capture-class difference pinned to the
  66 ms/48-step phase counter in `docs/parity/coverage/item-shop.md`.

- **C6 MESSAGE sheet.** The BUYITEM arm of `FUN_00499760` (VA `0x499760`,
  file `0x99760`, shortfall site file `0x9f41`–`0x9f55`) posts queue event
  type 2, host `0x14200004` (CHARGEMONEY) and the caption at VA `0x648b38`
  (file `0x248b38`). `FUN_00478c90` packs the event word as
  `(type << 16) | (host & 0xfff)`; the pump `FUN_00476330` (file `0x76330`),
  type-2 arm at VA `0x476e6a`, constructs `CDQuestion1` from
  `Dialog_Question1.bnd` and calls its show method. `FUN_004346f0`
  (file `0x4346f0`) fetches the backdrop, OK and CANCEL controls and offsets
  them by `0xbc` through the position helper `FUN_0042ff30`. The caption is a
  local exe literal selected by a local balance check; it is **not** a wire
  field. Evidence: fresh batch `ev_d31e2d531511dbeea2b53fc73bed841f01ab291028fbb4cd8cc679c6f5d7a44c`
  plus the instruction walk `ev_8e533c73…`, byte scan `ev_87979b92…`, queue
  helper `ev_25d57d63…`, dialog constructor `ev_b7e8be0297c3…` and rect
  setup `ev_adfd8d48b7873606dacc7ac147577f5a12e6ca610087b73bbcda02c4a0b0ca72`.

- **C7 modal gate.** `FUN_00498ab0` (file `0x98ab0`) is the sole runtime writer
  of shop word `+0x25a0`: it sets the word while the modal queue has an entry
  and clears it when the queue drains. `FUN_004a21a0` skips both wallet digit
  calls while that word is set, leaving the baked `G`/`W` cells. Evidence:
  `ev_f2aff40b2c8f1520c957d526f940c937f10d6ad76a43d7c901978213a3466230`,
  `ev_8c9dfd4d88c3a368ccb70025ad823c19d58d2a2f1bd1ad7ee7479cce69ae7011`.

- **C8 cart rows and pager.** `FUN_004a1580` (VA `0x4a1580`, file `0xa1580`)
  stages five row panels from `page*5 + row` and blanks the rest;
  `FUN_005299b0` (file `0x5299b0`) reads a 0x118-byte cart record (kind at
  `+0`, currency byte at `+2`, won price `+0xc`, gem price `+0x10`, name
  `+0x14`). `FUN_004a1b10` (file `0xa1b10`) reads page index `+0x2338` and
  page count `+0x233c = ceil(cart_vector_len / 5)` for the four pager digits.
  Evidence: `ev_a52a5773f041f639e5566938742e0b57dd7678a1eb98961a804c184b36d899fb`,
  `ev_c0925f93e99421e7aa13d7ae9accb9bc8e7c18b141bd5baf1525d6a3b8dce901`,
  `ev_33f6650585562ca6e243218cb0c42c68412122c1461dee622e96cf020a1b9773`,
  `ev_74b3e1f71a2c3ddcce45f8fa567600025fe8bd935460380f5c299493a893ac7a`.

## Verdict and disposition

No staged-geometry fix is justified by this read. C1/C2/C6/C7 are presentation
or already-pinned modal behaviour under the owner's modern-rasterizer decision
(`e8d01`). C3/C4/C5/C8 are the catalog and cart vectors from the two legs;
painting over them would invent content. C6 is the sheet's own posted message:
its pixels must stay owned by the sheet painter, and the live guard
`live_boot_cart_row_buy_paints_the_native_message_sheet` already asserts that
the sheet covers the board beneath it. The new guard
`shortfall_sheet_inks_the_pinned_exe_message_body_not_a_catalog_name` pins the
caption body at the painted seam, with the expected bytes taken from the exe
literal rather than from production.

## Guard proof

```
scripts/mutate.sh --file crates/o2jam-shell/src/screens/side.rs \
  --from $'pub const SHOP_O2CASH_SHORTFALL_CP949: &[u8] = &[\n    0xb0, 0xe1, 0xc1, 0xa6,' \
  --to $'pub const SHOP_O2CASH_SHORTFALL_CP949: &[u8] = &[\n    0xb1, 0xe1, 0xc1, 0xa6,' \
  --test screens::paint::paint_tests::shortfall_sheet_inks_the_pinned_exe_message_body_not_a_catalog_name
```

Run output: `MUTATION RED` / `MUTATION EXIT: 101`; the guard failed on the
first caption byte (`left: [177, 225, …]` versus `right: [176, 225, …]`).
`scripts/t.sh` reported `TEST PASSED ... (1 passed)` before the mutation and
the script restored the tree to clean. Log: `~/scratch/cart-catalog/mutation.log`.

`scripts/accept-lane.sh --base main --mutation "…"` exited 0: 2030 shell
tests passed, pin-audit clean, one new `#[test]`, mutation exit 101.

## Gate results

`scripts/gate-check.sh --arm quick --no-push` exited 0; scene parity measured
**itemshop-cart 0.9921** after the change, unchanged from the base frame.
`RUST_TEST_THREADS=16 cargo test --workspace --lib --bins` with the gate's
install-root and three suite skips exited 0. The hidden arm fails on three
pre-existing shot tests (`has_native_companion`, `staging_attempt_never_breaks_the_walk`,
`walk_covers_all_scenes_plus_solo_result`); `has_native_companion` was reproduced
at unmodified `origin/main` `1f7d83e4` with an unreachable install-root and
exit 101. The full arm inherits that hidden failure; neither is introduced by
this lane. Logs: `~/scratch/cart-catalog/gate-quick.log`, `gate-hidden.log`,
`test-lib-bins2.log`, `accept-lane.log`.

## OPEN

- The exact catalog ids in the v3 quiesced exe frame are not in a wire capture;
  next evidence step is one 5001/5029 answer tap logged beside the four card
  record words. No item-name fix is claimed until then.
- Card figure phase differs between entry and cart frames; next evidence step
  is one stopped-state read of the CAvatar phase counter (file `0x12b9b0`)
  at both capture moments.
- The cart vector length behind the one-row exe frame is not pinned by a wire
  log; next evidence step is a replay that logs the cart vector and the four
  pager digit rects on the same frame.
