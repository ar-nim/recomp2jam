# Item Shop live-input statics: charge, vacate, cart pager

Target: `OTwo.exe` == `AngelO2Jam.exe` 7.55, 5,029,888 bytes, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4d2e9dd1def72c823b`.
REA/Ghidra 12.2; `VA = file offset + 0x400000`. No bytes or decompiled
text are reproduced here: the statements below are a description of what
the decompiled arms read and do, with the addresses that locate them.
Static evidence is the spec; the Wine captures named in `docs/shop.md`
and `docs/parity/payment.md` are a regression net only.

## Fresh reads

- Full decompile of the Item Shop dispatch `FUN_00499760` (VA
  `0x499760`, file `0x99760`): `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`.
  Both text pages were read (`ev_736e04dfcfd54c205097340272ce7588788ee074769d78e05122d6872706d8cb`,
  `ev_7213c643ce4186106f01c06422e3d6b3ed61620c36cd75f9f912d220cd3d7bc8`).
- Jump-table boundaries and case targets for the same dispatch:
  `ev_7f1ecd8563e211bcf8e47a8d91cf0088f2610d042ea461c213d37d1768bedc40`.
  The indirect dispatch is at VA `0x49985f` / file `0x9985f`; the
  primary table is at VA `0x49bfd0` / file `0x9bfd0`.
- Entry instructions of the four arms: `ev_878fbadc34714ac76989528873e443da1537fdf0deedbfd566fc02f7368c2835`
  (charge, VA `0x499c2f` / file `0x99c2f`),
  `ev_678c18af64af2ee169d46e1ae70808262a6b1ff6f17c2b6a64deeca5f680082c`
  (vacate, VA `0x49a24a` / file `0x9a24a`),
  `ev_8dd5b97bab88be4db7c2fee04073c9e6270e8a5ba68f77456612c2e62a2cf168`
  (cart LEFT, VA `0x49a16d` / file `0x9a16d`),
  `ev_74881f8547be78c84a7a3ac42611e9751b2f5969b84bb3ac0bf7aaa9a9610303`
  (cart RIGHT, VA `0x49a1d1` / file `0x9a1d1`).
- Fresh decompile of the shared web-gate helper `FUN_00556680` (VA
  `0x556680`, file `0x156680`) and three neighbouring helpers:
  `ev_efc742ff2b9cfaedc95b5ded70623033f2efdc58e84d6999f248ecb44129028b`
  (batch), `ev_613677ce8db57855a36064341bb6bc37ee8310e3ef39bd96a828748822196a4a`
  (web-gate page).
- Immediate-byte searches confirming where the code constants occur in
  the dispatch body: `ev_291a7c5c2e7e07de6097cbb43ce667ae3fb92c7f51357f1399e5a71b49d27160`
  (`0x14200004`) and `ev_11d3d71be4fa9b3eb9d77daca1316734ed45e842fb20f89327259063a97864f2`
  (`0x14200073` as the arm's own call argument).

Older pins in `docs/parity/coverage/item-shop.md`, `docs/pins/control-census.md`,
`docs/pins/control-screening.md` and `docs/interaction-census.md` are
cross-checks only; nothing below rests on them alone.

## Selected ids and why

These are the first non-dead Item Shop controls a player reaches that
had no guard named in `docs/parity/interaction-gap-inventory.md`: the
wallet charge plate, the vacate button, and the two cart pager arrows.
The `DEAD` / `REFUTED` NONE rows were **not** selected and stay NONE:
`0x14000000` (state self, zero low word), `0x14200020..0x14200027`
(gift cells with no exe arm), `0x1420004E/4F/50` and `0x14023048`
(refuted bag pager), and `0x82200002..0x82200004` (elsewhere). No
guard is claimed for a control with no hit area or no dispatch arm.

## 1. Charge plate (`0x14200004`)

The jump table maps case value `0x14200004` (decimal 337641476) to VA
`0x499c2f` / file `0x99c2f`. The arm calls `FUN_00556680` with argument
zero and posts a type `0x12` notice, with no text and host zero, only
when that call returns zero.

`FUN_00556680` (VA `0x556680` / file `0x156680`) is a walk over the
shared menu/web list rooted at the receiver's dwords `+0x4348`,
`+0x434c` and `+0x4350`. It advances one entry at a time; on an entry
whose first word equals the argument it tries `FUN_00411ea0` on the
entry's tail and returns one when that succeeds, otherwise zero. It
returns one when the walk reaches its end. So the dispatch's notice is
the **busy-gate failure** arm, not the normal navigation. The arm does
not itself write a shop state word or send a shop opcode. The qualified
Wine pack (`docs/parity/payment.md`, `docs/shop.md`) shows the normal
press bringing up the `Cash Charge` chrome with a web client; the
static busy-note arm and the observed view are kept side by side, not
silently merged. The contradiction's next evidence step is a stopped-
state read of `FUN_00556680`'s argument and list at the moment of the
plate press.

Port and guard: `ScreenGame::click_shop` maps the staged code to
`ShopAction::OpenCashCharge`, leaves the shop side and mounts the
staged Payment board. The tier-3 guard boots through the gateway,
presses the `.bnd`-paired charge rect with an `InputSnapshot`, checks
that the Payment side is mounted and that the staged `Cash Charge`
client paints the pinned dark pixels, and checks that the press sends
no shop frame.

## 2. Vacate (`0x14200005`)

Case value `0x14200005` (decimal 337641477) maps to VA `0x49a24a` /
file `0x9a24a`. The arm first tests the cart-face word at receiver
dword `+0x8cd`: a non-zero value ends the arm with no notice. With the
face closed it reads an item pair through `FUN_0045b040`. If the pair's
two words match the globals at `DAT_0077991c` and `DAT_00779920`, it
posts a type-1 notice with the literal at VA `0x648af0` / file
`0x248af0`. Otherwise, when the pair's first word is `0x23` or `0x24`,
it posts a type-1 notice with the literal at VA `0x648acc` / file
`0x248acc`. In every other case it resolves the word through
`FUN_0052dba0`, formats that item word into the literal at VA
`0x648a90` / file `0x248a90`, and posts a type-2 notice with host
`0x14200005`. The arm writes no cart word and sends no opcode.

Port and guard: `ShopState::apply_action` selects
`ShopChromeNotice::VacateItem(..)` while `cart_face_open()` is false;
the notice type is 2. The tier-3 guard boots, presses the staged vacate
rect, and asserts that type-2 notice plus a wire-quiet frame after the
press. An unconfirmed ordinary item is the default staged state, so the
guard pins that first branch and not the confirmation or special-item
literals (those remain seam pins in `docs/parity/coverage/item-shop.md`).

## 3. Cart pager (`0x14200072`, `0x14200073`)

Case values `0x14200072` (decimal 337641586) and `0x14200073`
(decimal 337641587) map to VA `0x49a16d` / file `0x9a16d` and VA
`0x49a1d1` / file `0x9a1d1` respectively. The page number lives at
receiver dword `+0x8ce`, the page count at `+0x8cf`, and the cart-face
flag at `+0x8cd`.

LEFT subtracts one page when both the page word and the face flag are
non-zero, wrapping with the page count: `(page - 1 + pages) % pages`.
It then calls `FUN_004a1580` unconditionally to repaint the cart strip.
RIGHT first requires a non-empty cart (`FUN_0053bbb0`); with a non-
empty cart it advances only while `page + 1 < pages` and the face flag
is set, using `(page + 1) % pages`, then calls the same repaint. So
RIGHT is a guarded step, LEFT wraps, and neither arm sends a wire
frame. Cart rows are eight per browse page; the pager counts cart
records, not browse rows.

Port and guard: `ShopAction::CartPrev` / `CartNext` change
`ShopState`'s cart page and `paint_shop_cart` re-inks the staged pager
digits. The tier-3 guard boots, picks six cart rows with staged
ITEMBUY clicks so there are two cart pages, presses the staged LEFT and
RIGHT rects, and checks the page word both ways plus the changed
current-page digit pixels and no wire frame. The separate inventory
rows for both arrow ids are flipped to LIVE by the same guard.

## Red proofs (run, not reasoned)

All three guards were green with installed data and no `SKIP` line
(`scripts/t.sh <full path>`), then each was red-proved with
`scripts/mutate.sh`. Every `--from` occurred exactly once, every
`--to` compiled, and each failure below is an assertion failure, not
`error[` or a refusal path. The script restored the source and
rebuilt the test binary after each run.

| guard | mutation | observed failure |
|---|---|---|
| `tier3_live_itemshop_charge_plate_paints_the_b8_web_chrome_from_boot` | `crates/o2jam-shell/src/screens/game/mod.rs`: `ShopAction::OpenCashCharge` arm `if self.leave_side() { self.visit_side(SideScreen::Payment); }` -> `let _ = self.leave_side();` | `panicked ... live_itemshop_input_legs.rs:163:9: assertion `left == right` failed: the staged charge rect leaves the shop for the Cash Charge view`; `left: None / right: Some(Payment)`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_vacate_posts_the_type_two_notice_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: `Some(ShopChromeNotice::VacateItem(self.vacate_item_word))` -> `None` | `panicked ... live_itemshop_input_legs.rs:220:9: the vacate rect posts the ordinary item notice: None`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_cart_arrows_step_the_staged_pager_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: `self.shop_cart_page = (self.shop_cart_page + 1) % self.cart_pages();` -> `self.shop_cart_page = self.shop_cart_page;` | `panicked ... live_itemshop_input_legs.rs:279:9: assertion `left == right` failed: the staged RIGHT rect advances the cart page`; `left: 0 / right: 1`; `MUTATION RED`, exit 101 |

## What stays OPEN

- The CHARGEMONEY busy-gate notice at `0x499c2f` has no live press:
  next step is a stopped-state read of the web list at the press with
  a qualified busy-frame capture.
- The vacate confirmation pair and the `0x23`/`0x24` special-item
  notices stay seam-only; the live guard pins the ordinary type-2
  branch from a fresh boot.
- BAGSORT (`0x142000b7`) remains NONE in the inventory: its virtual
  send `0x13ae` is statically pinned in
  `docs/parity/coverage/item-shop.md`, but this lane did not add a
  live wire guard for it.
