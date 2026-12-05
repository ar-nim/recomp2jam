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
| `tier3_live_itemshop_charge_plate_paints_the_b8_web_chrome_from_boot` | `crates/o2jam-shell/src/screens/game/mod.rs`: `ShopAction::OpenCashCharge` arm `if self.leave_side() { self.visit_side(SideScreen::Payment); }` -> `let _ = self.leave_side();` | `panicked ... live_itemshop_input_legs.rs:163:9: assertion left == right failed: the staged charge rect leaves the shop for the Cash Charge view`; `left: None / right: Some(Payment)`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_vacate_posts_the_type_two_notice_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: `Some(ShopChromeNotice::VacateItem(self.vacate_item_word))` -> `None` | `panicked ... live_itemshop_input_legs.rs:220:9: the vacate rect posts the ordinary item notice: None`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_cart_arrows_step_the_staged_pager_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: `self.shop_cart_page = (self.shop_cart_page + 1) % self.cart_pages();` -> `self.shop_cart_page = self.shop_cart_page;` | `panicked ... live_itemshop_input_legs.rs:279:9: assertion left == right failed: the staged RIGHT rect advances the cart page`; `left: 0 / right: 1`; `MUTATION RED`, exit 101 |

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

## Second wave: gift confirm, planet arrows, static BACK

Target and address rule are the same as above: 7.55 hash
`83a04541…72c823b`, REA/Ghidra 12.2, `VA = file offset + 0x400000`.
No decompiled text is copied; each statement below is a description of
the freshly read arm. Screenshots stay regression only.

### Fresh reads

- A fresh full decompile of the Item Shop dispatch `FUN_00499760`
  (VA `0x499760`, file `0x99760`), entered at the gift and planet case
  starts: `ev_2550261248a7b4f459ca62071be9d410cad0d3f659e686e99292572a882b810f`.
  The same read carries the static BACK branch and the GIRL/BOY
  branches; they are not separate functions.
- Jump-table boundaries and case-to-target mapping for the same
  dispatch: `ev_7f1ecd8563e211bcf8e47a8d91cf0088f2610d042ea461c213d37d1768bedc40`.
  It maps decimal `337641585` (`0x14200071`) to VA `0x49a018` / file
  `0x9a018`, and decimals `337641480`/`337641481` (`0x14200008`/`09`)
  to the shared start VA `0x49a5b0` / file `0x9a5b0`.
- Immediate-byte search inside the dispatch body:
  `ev_a31cee24ccfa3d2152c47b9c2a07d0d47856547d605c05547d6ef665eae7f7d5`
  finds `0x14200002` at VA `0x4997b8` / file `0x997b8` and again at
  `0x4997c4` / file `0x997c4`, the compare/bounded branch that selects
  the static BACK case before the jump table. The GIRL/BOY immediates
  are at VA `0x49981a`/`0x4998a4` (files `0x9981a`/`0x998a4`):
  `ev_2a1710dba0f3b455325d3dd0a293c47f3ad181fa873faf705c9098c95d58d899`
  and `ev_f4aeb1626c3f8df424b6aeedee13cbbda1699cff6f1703b829b5ca9670d0b41a`.
  Those two ids stay OPEN for a later wave; this wave does not flip their rows.
- Batch decompile of three helpers reached by the arms below:
  `ev_7fdaea5680707873b4d44ac381ca11c0f0dad4bdcae2771023db1a7faf101105`
  (`FUN_00551870` VA `0x551870`/file `0x151870`;
  `FUN_00478c50` VA `0x478c50`/file `0x78450`;
  `FUN_0053c010` VA `0x53c010`/file `0x13c010`).
  The web-gate helper is the one already read in wave 1 as
  `FUN_00556680` (VA `0x556680`/file `0x156680`, wave-1 evidence
  `ev_efc742ff2b9cfaedc95b5ded70623033f2efdc58e84d6999f248ecb44129028b`).

### 4. Static BACK (`0x14200002`)

The early branch reached at VA `0x4997b8` / file `0x997b8` is not part
of the primary jump table. It asks the sound helper `FUN_00551870` for
state cues `0x23` and `0x29` with a zero second argument. That helper
returns early when the state word at receiver `+0x34150 + state*4` is
zero or the state index is at least `0x34`; when the state is present
it selects a cue list from the table at `0x67ed60`, passes the zero
argument to `FUN_004cb00`, and returns one. The branch then calls
`FUN_00478c50(2)`, which writes `2` into receiver `+0x54` and copies
`+0x50` into `+0x4c`. Finally the object's virtual slot `+0x5c` sends
`0x138f` (decimal `5007`) with a zero body. There is no shop-state
paint in this arm. The empty `5007` our exit path queues is the same
number, not an invented opcode; the two cue words stay unpinned.

### 5. GIFTITEM (`0x14200071`)

The table target VA `0x49a018` / file `0x9a018` starts by asking the
shared web-gate helper for id zero; a zero return from that helper is
the only way past the first gate (a busy return ends the arm silent).
It then requires a nonempty cart (`FUN_0053bbb0`) and repaints the
cart strip. Two cash comparisons read the object's `+0x14` word through
`FUN_0053c010` against two globals each (`0x768b4c` with `0x768b50`,
then `0x768b4c` with `0x768b54`); a shortfall posts a type-2 message
with the caption literal at VA `0x648b38` / file `0x248b38` and host
`0x14200004`. A gem comparison through `FUN_0053c030` against global
`0x768b44` posts a type-1 message with the caption at VA `0x648b14` /
file `0x248b14`. When every gate passes, the arm writes mode word
`+0x969 = 2` and calls the same virtual slot `+0x5c` with `0x1397`
(decimal `5015`) and a zero body. The arm sends nothing else.

### 6. PLANET_UP / PLANET_DOWN (`0x14200008` / `0x14200009`)

The shared target VA `0x49a5b0` / file `0x9a5b0` first walks a 12 by 3
cell array through the pointer at receiver `+0x8d1`, calling
`FUN_0042f5a0(1)` once for every nonzero cell to hide the planet grid.
It cues UI sound state `0x1c`, then reads the theme index from state
`+0x17`. UP maps index 1 to 12 and every index 2..12 to one less;
DOWN maps 12 to 1 and every index 1..11 to one more. It resolves the
`0x1450002b` control, and only calls the camera setter
`FUN_0042f870(new_index, 0)` when `FUN_0050dd90` reports an armed
camera. The new index is written back to `+0x17`, then one of three
context refreshes runs according to flags `+0x5a` and `+0x51` and
whether the index is 12. It finishes with three `FUN_0042f5a0` calls
(arguments 2, 1 and 4), two values read through `FUN_00411e60` into
`+0x8d2`/`+0x8d3`, clears `+0x8d4`/`+0x8d5` and sets `+0x8d6 = 1`.
No opcode is sent. Our board models the hidden cell count, the wrap,
the caption argument when armed, two reseeds and the layout flags;
the camera and helper-state words stay OPEN (next step: one stopped-
state read of `+0x8d1` and the camera pointer at a qualified press).

### Port and guard map (second wave)

| control | shell symbol | guard |
|---|---|---|
| `0x14200002` | `ShopAction::BackToLobby` → `ScreenGame::click_shop` → `PendingOutbox::pending_exit_shop` | `tier3_live_itemshop_static_back_sends_the_empty_5007_from_boot` |
| `0x14200071` | `ShopAction::GiftCart` → `ScreenGame::run_checkout(CheckoutMode::Gift)` → `ShopState::checkout_ladder` | `tier3_live_itemshop_gift_confirm_sends_the_empty_5015_from_boot` |
| `0x14200008` / `0x14200009` | `ShopAction::PlanetUp` / `PlanetDown` → `ShopState::apply_action` → `shop_next_planet_index` | `tier3_live_itemshop_planet_arrows_step_the_staged_theme_from_boot` |

All three guards live in `crates/recomp2jam/src/live_itemshop_input_legs.rs`,
boot through the recording gateway, press staged `.bnd` rects and skip
cleanly without installed data. The three shop ids move to `LIVE` in
`docs/parity/interaction-gap-inventory.md`; the static BACK row moves
from `SEAM` to `LIVE` with its tier-0 guard kept as the logic pin.

### Red proofs (second wave, run with installed data)

Each guard was green with no `SKIP` line via `scripts/t.sh <full path>`.
Each mutation then ran from a clean tree with `scripts/mutate.sh`; every
`--from` occurred exactly once, every `--to` compiled, and each failure
below is an `assertion left == right failed`, not `error[` or a refusal.
The script restored the source and rebuilt the binary after each run.

| guard | mutation command (file, `--from` → `--to`) | exact assertion line |
|---|---|---|
| `tier3_live_itemshop_static_back_sends_the_empty_5007_from_boot` | `crates/o2jam-shell/src/screens/game/mod.rs`: the `ShopAction::BackToLobby` arm `if self.leave_side() { self.outbox.pending_exit_shop = Some(o2jam_net::shop::ExitShop); }` → `let _ = self.leave_side();` | `panicked ... live_itemshop_input_legs.rs:368:9: assertion left == right failed: Item Shop BACK sends an empty 5007`; `left: None / right: Some([])`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_gift_confirm_sends_the_empty_5015_from_boot` | `crates/o2jam-shell/src/screens/game/mod.rs`: `self.run_checkout(super::side::CheckoutMode::Gift, owned_len);` → `let _ = owned_len;` | `panicked ... live_itemshop_input_legs.rs:418:9: assertion left == right failed: the staged GIFTITEM rect takes the gift ladder`; `left: None / right: Some(Gift)`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_planet_arrows_step_the_staged_theme_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: `self.planet_index = shop_next_planet_index(self.planet_index(), action);` → `self.planet_index = self.planet_index;` | `panicked ... live_itemshop_input_legs.rs:461:9: assertion left == right failed: the staged UP rect wraps the first theme to the last`; `left: 1 / right: 12`; `MUTATION RED`, exit 101 |

## Third wave: GIRL, MESSENGER, CONFERENCE, BAGSORT

Target and address rule stay the same: 7.55 hash `83a04541…72c823b`,
REA/Ghidra 12.2, `VA = file offset + 0x400000`. No decompiled text is
copied below; each statement is a description of a freshly read arm.
Screenshots remain a regression net, never the oracle.

### Fresh reads

- A fresh full decompile of the Item Shop dispatch `FUN_00499760`
  (VA `0x499760`, file `0x99760`), entered through the section that
  contains the GIRL/BOY compares, the CONFERENCE and BAGSORT switch
  cases: `ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`.
  The same read covers the earlier waves' arms; no separate function
  owns these three cases.
- Jump-table boundaries and case targets for the same dispatch:
  `ev_7f1ecd8563e211bcf8e47a8d91cf0088f2610d042ea461c213d37d1768bedc40`.
  The indirect dispatch is VA `0x49985f` / file `0x9985f`, with tables
  at VA `0x49bfd0` / file `0x9bfd0` and VA `0x49c018` / file `0x9c018`.
  A separate boundary read of the parsed API is
  `ev_aa237e3175eb8c7eb2d1dc00e5cfd7985b9ee9b89a1ceb7a4dd82d130431485b`.
- Immediate-byte searches inside the dispatch body:
  `ev_c81631cfac28cfae8077d467e8afe1d198038203a2b815c416ada0e4395b9a7d`
  finds `0x14202006` at VA `0x49981a` and `0x499826` (files `0x9981a`,
  `0x99826`);
  `ev_ca470043d1e53211f0cb449d7749b54ad60d28db71f23388e0b5abba28c1d8ef`
  finds `0x14202007` at VA `0x4998a4` / file `0x998a4`. The CONFERENCE
  and BAGSORT cases have no standalone immediate in the searched range;
  their case labels come from the decompiled switch above (negative
  byte searches: `ev_d551ff89765a7e618b9689f92c5d8ec36f5e741ae8eac92de92d79232b1b4912`,
  `ev_a2c3252728f6e0f758e001d9e1fd0b6a8e3d73b72fcada84450cffb8bf52c337`).
- Batch decompile of five helpers reached by the gender arms:
  `ev_3e515c42ff637c0f86644bc0e39364d32b5767a0d3b6e5aa4836eede47463c9e`
  (`FUN_0052f740` VA `0x52f740`/file `0x12f740`;
  `FUN_0049ff10` VA `0x49ff10`/file `0x9ff10`;
  `FUN_0049ead0` VA `0x49ead0`/file `0x9ead0`;
  `FUN_0049e2d0` VA `0x49e2d0`/file `0x9e2d0`;
  `FUN_0049f0c0` VA `0x49f0c0`/file `0x9f0c0`).

### 7. GIRL (`0x14202006`) and BOY (`0x14202007`)

The two ids are checked by bounded compares before the primary jump
table, not by a table case. GIRL writes `1` into the object's byte at
`+0x18`; BOY writes `0`. Each then cues sound state `0x1b` with a zero
second argument, calls `FUN_0052f740` with `0` on GIRL and `1` on BOY,
and calls `FUN_0049ff10` with the *other* id as its argument.

`FUN_0052f740` writes its one argument into dword `+0x16a0`. That word
is part of the three-way refresh context: together with `+0x5a` and
`+0x51` it selects which goods-refresh helper the arm calls. The
decompiled sequence is exactly three branches: with `+0x5a == 0` and
`+0x51 == 0` it rebuilds the plain browse list through `FUN_0049ead0`;
with `+0x5a == 0` and `+0x51 != 0` it sets `+0x16a0 = 1` and rebuilds
through `FUN_0049e2d0`; otherwise it sets `+0x16a0 = 1` and rebuilds
through `FUN_0049f0c0`. Every helper receives `1` at planet index
`0xc` and `0` at any other index. All three rebuilders read the
four-byte caption-table word at `DAT_00648530 + submenu byte (+0x59)*4
+ category byte (+0x58)*0x18`, and keep only records whose item-gender
nibble (word `+6`, shifted right seven and masked with `0xf`) matches
the object byte `+0x60` or equals the unisex value `2`. Two of them
zero a count word (`+0x74` or `+0xcc`) and call a row writer
(`FUN_0049ee90` or `FUN_0049f620`). No opcode is sent by any of these
calls.

`FUN_0049ff10` walks both gender ids with `FUN_0048bcf0`. For the id
equal to its argument it shows that face (`FUN_00409bf0(1)`) and asks
the camera through `FUN_0050dd90` before setting theme `1`; for the
other id it hides the face (`FUN_00409bf0(0)`, `FUN_004f72b0(0)`) and
asks the camera before setting theme `0`. So a press hides the other
gender button and selects the matching theme, without sending a
frame.

Port and guard: `ShopAction::SelectGender(ShopGender::Girl|Boy)` writes
our gender byte, hides the other staged button through
`ShopGender::hidden_button`, and chooses a `ShopRefresh` from
`ShopRefreshContext` that mirrors the three exe branches. The tier-3
GIRL guard presses the staged rect from a live boot and asserts the
byte, the hidden code and the refresh, plus a wire-quiet frame. The
sound slot, camera calls and caption details stay seam/OPEN; the
guard does not claim them.

The BOY arm is specced above but stays `NONE` in the inventory. The
installed `.bnd` stages `Shop_Btn_Girl.ojs` and `Shop_Btn_Boy.ojs` at
the same rect `(363,16,40,27)`, so our first-match hit resolution
always returns the GIRL code; a live BOY click cannot be driven from
boot without inventing which face is visible. A guard that stages a
separate BOY rect would be tautological. Next evidence step: one
stopped-state read of `FUN_0048bcf0` for each code at a BOY press, or
the two sprite anchors, to learn how the exe separates the shared
hit area.

### 8. CONFERENCE (`0x142000b6`)

The switch case passes four words to the notice helper
`FUN_00478c90`: type `0x14`, zero host, zero text and zero final word.
The helper is the same local-message gate the other chrome notices
use; this arm writes no object state and sends no opcode. Our port maps
the code to `ShopAction::Conference` and then
`ShopChromeNotice::Conference`, whose `notice_type()` is `0x14`. The
tier-3 guard presses the staged rect and asserts that notice while the
shop board stays mounted and no wire frame appears.

### 9. MESSENGER (`0x142000b8`)

The switch case first calls `FUN_004a3060` with zero, then reads two
words of global `0x7684d8`. With both words zero it posts a type-2
notice with a text literal; with the second word zero and the first
nonzero it posts a different type-1 literal; with both nonzero it
posts a type `0x15` notice with no text. The writer of those global
words is not pinned, so the branch is a staged input. No opcode leaves
this arm. Our port maps the code to `ShopAction::OpenMessenger` and
`ShopMessengerNotice::Available`, whose `notice_type()` is `0x15`. The
tier-3 guard stages the available branch, presses the staged rect and
asserts that notice with no wire frame.

### 10. BAGSORT (`0x142000b7`)

The switch case calls the object's virtual slot at `+0x5c` with
`0x13ae` (decimal `5038`) and a zero body. It reads no cart words and
posts no notice. This is the same static send already pinned in
`docs/parity/coverage/item-shop.md` (`ev_4053c76f…`); the fresh read
confirms it lives in the dispatch arm, not in a helper. Our port maps
the code to `ShopAction::SortBag`, stages `PendingOutbox::pending_refresh_bag`,
and `OnlineSession::flush_refresh_bag` sends the empty `5038`. The
tier-3 guard clicks the staged rect from a live boot and waits for
that opcode with an empty body. The `5039` reply stays outside this
lane: Memoryer has no pinned answer body for the shop-side press.

### Port and guard map (third wave)

| control | shell symbol | guard |
|---|---|---|
| `0x14202006` | `ShopAction::SelectGender(Girl)` → `ShopState::apply_action` → `ShopRefreshContext::resolve` | `tier3_live_itemshop_girl_tab_writes_the_byte_from_boot` |
| `0x142000b8` | `ShopAction::OpenMessenger` → `ShopState::apply_action` → `ShopMessengerNotice::Available` | `tier3_live_itemshop_messenger_posts_the_available_notice_from_boot` |
| `0x142000b6` | `ShopAction::Conference` → `ShopState::apply_action` → `ShopChromeNotice::Conference` | `tier3_live_itemshop_conference_posts_the_type_20_notice_from_boot` |
| `0x142000b7` | `ShopAction::SortBag` → `PendingOutbox::pending_refresh_bag` → `OnlineSession::flush_refresh_bag` | `tier3_live_itemshop_bagsort_sends_the_empty_5038_from_boot` |

All four guards live in `crates/recomp2jam/src/live_itemshop_input_legs.rs`,
boot through the recording gateway, press staged `.bnd` rects and skip
cleanly without installed data. BOY stays OPEN for the shared-rect
reason above. No new production symbol was needed:
the arms above were already ported by earlier static lanes. This wave
adds the live caller proof and red proofs, then flips the four
inventory rows.

### Red proofs (third wave, run with installed data)

Each guard was green with no `SKIP` line via `scripts/t.sh <full path>`.
Each mutation then ran from a clean tree with `scripts/mutate.sh`; every
`--from` occurred exactly once, every `--to` compiled, and each failure
below is a runtime assertion panic, not `error[` or a refusal. The
script restored the source and rebuilt the binary after each run.

| guard | mutation command (file, `--from` → `--to`) | exact assertion line |
|---|---|---|
| `tier3_live_itemshop_girl_tab_writes_the_byte_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: `self.gender = Some(gender);` → `let _ = gender; self.gender = None;` | `panicked ... live_itemshop_input_legs.rs:519:9: assertion left == right failed: the staged GIRL tab writes the exe's +0x18 byte as one`; `left: None / right: Some(Girl)`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_messenger_posts_the_available_notice_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: the `ShopAction::OpenMessenger` arm's four-line `self.messenger_notice = Some(match self.messenger_state { ... });` → `self.messenger_notice = Some(ShopMessengerNotice::Disconnected);` | `panicked ... live_itemshop_input_legs.rs:578:9: assertion left == right failed: the staged MESSENGER rect posts the available-session notice`; `left: Some(Disconnected) / right: Some(Available)`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_conference_posts_the_type_20_notice_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: `self.chrome_notice = Some(ShopChromeNotice::Conference);` → `self.chrome_notice = None;` | `panicked ... live_itemshop_input_legs.rs:624:9: the staged CONFERENCE rect posts the local notice: None`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_bagsort_sends_the_empty_5038_from_boot` | `crates/o2jam-shell/src/screens/game/mod.rs`: `self.outbox.pending_refresh_bag = Some(RefreshBag);` → `self.outbox.pending_refresh_bag = None;` | `panicked ... live_itemshop_input_legs.rs:675:9: assertion left == right failed: the live BAGSORT press sends one empty 5038`; `left: None / right: Some([])`; `MUTATION RED`, exit 101 |

## Fourth wave: the five cart-strip rows

Target and address rule stay the same: 7.55 hash `83a04541…72c823b`,
REA 6.10.1 with Ghidra 12.2, `VA = file offset + 0x400000`. No
decompiled text is copied below; each statement describes a freshly
read arm in our own words. Screenshots remain a regression net, never
the oracle.

The brief asked for 3-4 ids. The five cart rows are **one** inclusive
admittance range in one dispatch, with one arm and one effect, so a
prefix of the run would have been an arbitrary split: this wave covers
all five (`0x1401b076..0x1401b07a`) with two guards.

### Fresh reads

- Batch decompile of the shared row helper and the gift/hint helper
  `FUN_0049c190` (VA `0x49c190`, file `0x9c190`, 355 bytes): the
  control census's "exe arm" column for the neighbouring `SETITEM_EX`
  codes names this function, and it is a hint-text helper, not a
  dispatch. Evidence
  `ev_c0d239310f6ca5702d3a6eb259b06e9391f667a753f31fa6f570981975f7dc76`
  (same batch: the full `FUN_00499760` body, which does own the cart
  rows).
- Admittance bounds, two immediate searches inside the dispatch body:
  the literal `0x1401b076` sits at VA `0x4997f0` / file `0x997f0`
  (`ev_e5a1b89d48925f88cc674a30d6bed36da145a7c03c9b9b48e15224c980433599`)
  and the literal `0x1401b07a` at VA `0x499800` / file `0x99800`
  (`ev_61299a25f11e2566a0c85cc28ce17abdbf01233816c3fd9596acb1e2e0626edb`).
- The two containing instructions, read one by one: a compare of the
  pressed code against `0x1401b076` at VA `0x4997ea` / file `0x997ea`
  (`ev_69422494da765037f3dfea7c192d7b383de8e17a898cfed2cde863bbfa97dbac`)
  and a compare against `0x1401b07a` at VA `0x4997fa` / file `0x997fa`
  (`ev_85409c66039568d2d60052d3987fc374325720ff0db84f15c41c5b14be974140`).
  So the accepted run is those five ids inclusive, not Ghidra's
  normalised `0x1401b075 < code < 0x1401b07b` reading of the compare
  pair.
- Batch decompile of the four helpers the arm calls:
  `ev_f78cf17ddda910e46319ac98d10b6d997687e4077e8654beeb3727f489cdd8b8`
  (`FUN_00529c50` VA `0x529c50`/file `0x129c50`;
  `FUN_00529c70` VA `0x529c70`/file `0x129c70`;
  `FUN_0053b9b0` VA `0x53b9b0`/file `0x13b9b0`;
  `FUN_0053c050` VA `0x53c050`/file `0x13c050`).
- Batch decompile of the three container helpers those reach:
  `ev_0004afe47c400a91bfa956de4d14a3ddc5bbfc781b42714f94e8a474bc238fd2`
  (`FUN_0053df90` begin VA `0x53df90`/file `0x13df90`;
  `FUN_0053f170` find VA `0x53f170`/file `0x13f170`;
  `FUN_0053e100` erase VA `0x53e100`/file `0x13e100`).
- Callers of the erase helper, to place the call inside the arm:
  `ev_3cbbffec6797781f578197a17d134afc62e08e504a6cfadb7ce0c6b12d48221b`
  lists VA `0x499ed3`, `0x49adf7`, `0x49b3b9` (all inside
  `FUN_00499760`) and VA `0x4c869f` (the Music Shop cart-row arm). The
  Item Shop cart-row call is therefore VA `0x499ed3` / file `0x99ed3`.
- The strip repaint `FUN_004a1580` (VA `0x4a1580`, file `0xa1580`) is
  the one already pinned in `docs/parity/coverage/item-shop.md`.

### 11. CART_EX1..5 (`0x1401b076..0x1401b07a`)

Two compares admit the run, both against the dispatch's code argument:
`0x1401b076` as the lower bound and `0x1401b07a` as the upper. The arm
that follows them is:

1. it resolves the pressed control through `FUN_0048bcf0` (VA
   `0x48bcf0`, file `0x8bcf0`); a zero lookup ends the arm with no
   other effect;
2. it reads the **resolved row control's** two cached record fields: a
   16-bit word at `+0x64` and a 32-bit word at `+0x68`. Those two are
   the key the row writer copied out of the cart record when it
   painted the row (inferred, below);
3. it passes that pair to `FUN_0053b9b0`. That helper builds the
   two-field key, finds the matching record in the cart container
   (`FUN_0053f170` walks a 0x118-byte record run and matches the 16-bit
   word at record `+0` and the 32-bit word at record `+4`), erases it
   with `FUN_0053e100` and then calls `FUN_0053c050`. Its Boolean
   return reports "a record matched", and the arm ignores it;
4. `FUN_0053c050` clears the two total words at `+0x14` and `+0x18` of
   the container and resums them from the records that remain: a
   record whose kind byte at `+2` is `C` adds its 32-bit amount at
   `+0xc` to the first total, a record whose kind byte is `G` adds its
   32-bit amount at `+0x10` to the second;
5. the arm ends with `FUN_004a1580`, the repaint of the five-row cart
   strip.

Why the pair is the record key: the neighbouring `BUYITEM` arm passes
the same helper the two fields it reads straight out of a cart record
(its 16-bit word at `+0` and its 32-bit word at `+4`), and the find
helper matches exactly those two fields. The store that fills the row
control's `+0x64`/`+0x68` is not pinned: the pinned row writer
`FUN_005299b0` (VA `0x5299b0`, file `0xa299b0`) is read for the row
text cells only. That gap stays OPEN.

The arm writes no page word (`+0x8ce`) and no page count (`+0x8cf`),
reads no wallet global, posts no notice and sends no opcode. A row
whose cached key the writer cleared matches no record, so such a press
only repaints. Our totals derive from the cart vector, so the erase
resums them by construction.

Port and guard map (fourth wave)

| control | shell symbol | guard |
|---|---|---|
| `0x1401b076` / `0x1401b077` | `ShopAction::RemoveCartRow(0/1)` → `shop_action_for_code` → `ShopState::apply_action` → `ShopState::remove_cart_row` | `tier3_live_itemshop_cart_rows_one_and_two_evict_their_records_from_boot` |
| `0x1401b078` / `0x1401b079` / `0x1401b07a` | `ShopAction::RemoveCartRow(2/3/4)` → the same chain | `tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot` |

Both guards live in
`crates/recomp2jam/src/live_itemshop_input_legs.rs`, boot through the
recording gateway, pick goods with staged `ITEMBUY` rects, press each
staged `.bnd` cart row at a point the board's own hit test maps to that
row's removal, and skip cleanly without installed data. The page-relative
index (`page * 5 + slot`) is pinned by the seam guard
`cart_row_press_erases_the_record_at_the_page_relative_slot` in
`crates/o2jam-shell/src/screens/game/shop.rs`.

### Red proofs (fourth wave, run with installed data)

Both guards were green with no `SKIP` line via `scripts/t.sh <full
path>` (and inside the full `recomp2jam` binary suite). Each mutation
then ran from a clean tree with `scripts/mutate.sh`; every `--from`
occurred exactly once, every `--to` compiled, and each failure below is
a runtime assertion panic, not `error[` or a refusal. The script
restored the source and rebuilt the binary after each run.

| guard | mutation command (file, `--from` → `--to`) | exact assertion line |
|---|---|---|
| `tier3_live_itemshop_cart_rows_one_and_two_evict_their_records_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: `self.shop_cart.remove(index);` → `let _ = index;` | `panicked ... live_itemshop_input_legs.rs:791:9: assertion left == right failed: the staged first cart row evicts only the record it shows`; `left: [1541, 1540, 1539] / right: [1540, 1539]`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: the page-relative index `.saturating_add(slot);` → `.saturating_add(0);` | `panicked ... live_itemshop_input_legs.rs:868:9: assertion left == right failed: the staged third cart row evicts the record that row shows`; `left: [1540, 1539, 1537, 1536] / right: [1541, 1540, 1537, 1536]`; `MUTATION RED`, exit 101 |

The second mutation keeps every press on the first row's record, so it
proves the row-to-record identity and not merely that some record left.

### What stays OPEN (fourth wave)

- The row-control store at `+0x64`/`+0x68` is not pinned (see above);
  next evidence step is one stopped-state read of those two words after
  a cart-row paint.
- The page count word `+0x8cf` writer is not pinned. Our
  `ShopState::refresh_cart_rows` clamps the page to the page count on
  the same path `CartBuy` uses to port `FUN_004a1580`, so an eviction
  that empties the last page cannot paint a page past the end. The exe
  half of that rule stays OPEN; next evidence step is one stopped-state
  read of `+0x8ce` / `+0x8cf` at a cart-row press that empties the last
  page.
- The per-record money amounts at `+0xc`/`+0x10` are read by
  `FUN_0053c050` from the record, not recomputed from a catalog price.
  Our totals sum catalog prices instead, which is the same number while
  a record keeps the price it was checked in with. A price refresh
  landing between check-in and eviction is not pinned and stays OPEN.
- `SETITEM_EX1..4` (`0x1401d088..0x1401d08b`) stay `NONE`. The same
  dispatch admits them, but their arm copies two words out of an
  indexed per-slot array into object words `+0x96c`/`+0x96d`, gates on a
  ten-record cart ceiling, and calls a per-kind helper with codes `0x43`
  and `0x47`. The array's owner, that helper's semantics and the third
  branch's set refresh are not pinned. Next evidence step: one full read
  of the arm's three branches with the indexed array's base.
- `SHOPPINGBAG_ADD_GEM/CASH/CANCEL` (`0x82200002..04`) stay `NONE`. The
  screening places their arm at file `0x45da70`, but
  `SHOPPINGBAG_ADD_NEXT_STEP` still forbids mounting that sheet without
  a qualified capture, so no live press can reach them yet.
