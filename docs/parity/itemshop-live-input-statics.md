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
`0x14000000` (state self: the state-open stager `FUN_0048a060` skips it at its `code & 0xff0000` test, VA `0x48a134` /
file `0x8a134` because its middle byte is zero, the rect getter would answer
the all-zero rect for its zero low word, and no `.text` instruction carries the
literal — ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512,
ev_e4eb219fe49b1def739ff39888407ce7fb65bdac5b5d551cdf2503faa1f1c431,
ev_6485e4bdf3b9bfde4dd430f7ec10dc54ebe550aec49cff0b401a1221f16a7fbf),
`0x14200020..0x14200027`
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

*Corrected by the seventh wave, §18: the store is byte `+0x60`, not
`+0x18`, and the arms leave the **other** face clickable.*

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

## Fifth wave: the SETITEM_EX array, the add sheet's mount, the BOY resolver

Target and address rule stay the same: 7.55 hash `83a04541…72c823b`,
REA 6.10.1 with Ghidra 12.2, `VA = file offset + 0x400000`. No
decompiled text is copied below; each statement describes a freshly
read arm or table in our own words. Screenshots remain a regression
net, never the oracle.

This wave settles the fourth wave's three named blockers as far as the
statics reach and **flips no inventory row**: two of the three groups
stay `NONE` on a blocker that is now one function wide, and the third
stays `NONE` because the premise of its next step was wrong. What the
wave adds is the pin, the contradiction, and a next step a later lane
can execute in one sitting.

### Fresh reads

- Admission compares and the arm entry of the four `SETITEM_EX` codes
  inside the dispatch `FUN_00499760` (VA `0x499760`, file `0x99760`):
  a compare of the pressed code against `0x1401d08b` at VA `0x4997ce`
  / file `0x997ce` (`ev_ab77bfb0ce2d19dba2e44d2639b7ba435b5f78c2f3f0044a8fa4fea503c23887`),
  a compare against `0x1401d088` at VA `0x4997da` / file `0x997da`
  (`ev_b785b92b4789db87075129278b1a19fbd7bf64f4e02e99338ff7ab528b176b00`),
  the carry test that enters the arm at VA `0x4997e4` / file `0x997e4`
  (`ev_2b8fc6e86d40d42677c4927ab44812ba7d0f7f9b163545ec887c94da5e519490`),
  and the arm's first instruction at VA `0x49b1f7` / file `0x9b1f7`
  (`ev_c62e11ada97e5f341b93d9ee1f828b2ba5a895a92ce0bb066c36006f40ad453b`).
  The admitted run is those four codes inclusive; the higher bound
  falls through to the same default as every unnamed code.
- Full decompile of the card-array writer `FUN_0049e8d0` (VA
  `0x49e8d0`, file `0x9e8d0`):
  `ev_f5a5731f208aa4fb892ff52bbbdc81d848747dc45e18c2ac39bcac64043a903a`.
- Full decompile of the card-record writer `FUN_00529230` (VA
  `0x529230`, file `0x129230`):
  `ev_0e9cfe378fd2b4c9890d160b38eb8bbbf2f440aabe8b3e57c22ffe16a1543102`.
- Batch decompile of the record-add helper `FUN_0053ad10` (VA
  `0x53ad10`, file `0x13ad10`) and the catalog lookup `FUN_0049c130`
  (VA `0x49c130`, file `0x9c130`):
  `ev_68a0f76f00eb40e182eb558d91a285636e81599b3a60585aee2333c4784464d7`.
- Batch decompile of the record field getters `FUN_005296c0` (VA
  `0x5296c0`), `FUN_00529640` (VA `0x529640`) and `FUN_00529660` (VA
  `0x529660`) with the kind-0 counter `FUN_0053bd70` (VA `0x53bd70`,
  file `0x13bd70`):
  `ev_6c8e32b49fd58ec8d581aa60c7e218105bb6c81239b14b0589a08d5057d11ea6`.
- The ten-record ceiling compares, one instruction each: VA
  `0x49b4be` / file `0x9b4be` in the card path
  (`ev_dd1f3844accf4d74db1933cbfe92762a09b425bdbc5f0e4b14544a7525bb8442`)
  and VA `0x49ab9a` / file `0x9ab9a` in the row-buy arm
  (`ev_10db40d57ddbd4a04327d09f84a45d71e9ecd8fa8dc95c17189299c1f18c0553`).
- The two face words the arm gates on, and their writer: the
  sub-tab-1 branch of `FUN_00498bc0` clears `+0x168` at VA `0x49902b`
  / file `0x9902b`
  (`ev_4679b764b2b92f3f70b4ec3b7e907af9b872b2b1436d340b1b8af894b9a40013`)
  and sets `+0x144 = 1` at VA `0x499038` / file `0x99038`
  (`ev_1e77850faf35d871b09dbb1aac42761a842cb7d6d00e2bfc96616405e6031434`);
  the arm's own tests are VA `0x49b25e` / file `0x9b25e`
  (`ev_0fd347f5f63288c4da32883f3d584cc6fcd3f4f064f75a12eb171ac6c2196841`)
  and VA `0x49b413` / file `0x9b413`
  (`ev_5f92410eeb6c3bbc6c296b8c5429b845fbb79d23831d5bdeec26cd38143fc53a`).
- The cart-add path's array read and second face: VA `0x49b43b`
  (`ev_f2281c13ef20c91f094026fd7f52b0bf56e73250441836b10a4851d7da6143af`),
  the empty-card exit VA `0x49b46a`
  (`ev_5238114e6a1c5e5c584e178c5a93643f70bc070783bde78584bc16d551022215`),
  the cart-RIGHT sub-click VA `0x49b602`
  (`ev_f0f155f3baab623983223c2ef39b916a942f48c6cef7959e0255ba4b08b1f5e9`)
  and the failure-notice push VA `0x49b5d4`
  (`ev_6664d0f4c9fd7130ec3f82ee871c725abaadb2530567e6e4c3b1b6993ae7cfc8`).
- The row-buy array, for the shape comparison: arm start VA `0x49aa05`
  / file `0x9aa05`
  (`ev_515472cd84f3960e4a18de374ecb962aafd005dd3eeeb4f0ce1ca621ceab31a1`)
  and its stride-8 slot read VA `0x49aa20`
  (`ev_cb39f64e83410f29418430bff4692522491fd387a0f723badbc6fe2b41dec969`).
- Jump-table and dispatch metadata of the modal pump `FUN_00476330`
  (VA `0x476330`, file `0x76330`): the dispatch at VA `0x476701` reads
  a 100-entry byte table at `0x477928`; case 17 maps to VA `0x476d5c`
  (`ev_a74f34a10ff90cf40b10fff179e5d943efa0229fcc7e63368a7a82bf2ec3d75d`).
  The case's constructor call is VA `0x476d8e` / file `0x76d8e`
  (`ev_843026ee6319dccd567661cbd7f13a2b0691bd9ee75b80131f62dfc66cfb5826`).
- Full decompile of `FUN_0045d7c0` (VA `0x45d7c0`, file `0x5d7c0`,
  the `CDShoppingBagAdd` constructor):
  `ev_0c42796ad69a9d42913e5c68f09aa394e7e96a3d7ced1ffaa1b2e32b54978fbb`;
  of its control handler `FUN_0045da70` (VA `0x45da70`, file `0x5da70`):
  `ev_a4ca090237c9b0a9f99f4f2d920a2f3a0e6200786d457b585a20c3fbe23dfa58`;
  and of the dialog base constructor `FUN_00432230` (VA `0x432230`):
  `ev_6e6fe7e1b1abb8ba0e604e5827a6b98d303835d369f097fc064e61704aea2713`.
  The class vtable slice at VA `0x6465a0` is
  `ev_1b4cb04c253f3e96dc6568051b2591ad6326146f05a95a46146b62a8c52280de`
  and the RTTI type name `.?AVCDShoppingBagAdd@@` at `0x67da8c` is
  `ev_53ee455d1a08ffead807b2f070f8c8dc082259e7c5b7c3ca87e7a6af064feb76`.
- Byte scan for the notice helper's type-0x11 push pattern, which
  lists every type-0x11 poster inside the dispatch: two sites, VA
  `0x49ab47` / file `0x9ab47`
  (`ev_e8faf953fd234fabf0b8e7904fcc2b0e9f2d0052e4870698d3eed8162811eca8`)
  and VA `0x49b5b9` / file `0x9b5b9`
  (`ev_0ed5d2d4254f1539b28092c5bfb2d7d83594d7a5d5b24241032f61fe6f38a2db`),
  scan `ev_3714bea568458aae2a9180752a2ba9861a1fc307451dd7d8648610787a9f52c1`.
- Full decompile of the control resolver `FUN_0048bcf0` (VA
  `0x48bcf0`, file `0x8bcf0`):
  `ev_70be12d489fd9b78e091587c13bd5d6d057ee0b462716d6ffb8430473ae68c04`.

### 12. SETITEM_EX1..4 (`0x1401d088..0x1401d08b`): the array, the cap, the two arms

**The array is pinned now.** The four codes are admitted by the two
bounded compares above and land at the arm entry `0x49b1f7`. The arm
first resolves the pressed control through `FUN_0048bcf0`; a null
resolution ends it with no effect. It then reads three words of that
control: `+0x6c` (a "has data" flag, via `FUN_005296c0`), `+0x70` (a
mode, via `FUN_00529640`) and `+0x74` (the card's item word, via
`FUN_00529660`, which returns zero whenever `+0x6c` is zero).

The "indexed component array" the fourth wave could not place is the
card table at **object `+0x148`**: four entries, **stride 8**, two
dwords each. A displacement scan finds one writer, `FUN_0049e8d0`, and
two readers that index the same table with the same stride: the
`SETITEM_EX` arm below and the price writer `FUN_004a21a0` (empty-card
test at VA `0x4a25de`, `ev_d39136c3d5b6d9eda351a1b48365771e57f4778eafed8b873baec213f3943829`,
item-word load at VA `0x4a25f5`,
`ev_0387295f36dc844bfb7d390143d51663eebd29b19bebcb52d6fa89cdbd7e02f1`).
The writer is straightforward:

1. it derives a row limit from the category table at object `+0xdc`, at
   gender byte `+0x60` times `0x30` plus sub-tab byte `+0x5c` times four,
   and raises that limit by the featured count `+0x16c` when the count is
   nonzero and the derived word exceeds three;
2. it clears exactly `0x20` bytes at `+0x148`, so all four entries and
   both dwords start zeroed;
3. it walks goods indices from object `+0xcc` for `4 - featured_count`
   passes, and for the slot whose index is the featured count `+0x16c`
   plus the pass counter it stores the goods vector's dword (base
   pointer `+0x68`) when the goods index is below the row limit, and
   zero otherwise — an index at or past the vector's end is a debug
   assertion, not a silent zero;
4. it repaints that slot's card by resolving `0x1401d088 + slot`
   through `FUN_0048bcf0` and handing the slot's item word (or null) to
   `FUN_00529230`.

So the first dword of a slot is a catalog item word and `0` means an
empty card. **The second dword is never written by the writer** — it
stays zero, and the arm copies it to `+0x25b4` without ever reading it
back. The card writer `FUN_00529230` then stores the control's `+0x6c`
(1 for a real card, 0 for an empty one) and `+0x74` (the item word), and
paints the name, the two bonus lines and the figure. It does **not**
write `+0x70`.

*Contradiction with the fourth wave, recorded not resolved:* that note
said the arm copies the pair into object words `+0x96c`/`+0x96d`. The
fresh read shows `+0x25b0`/`+0x25b4` — store at VA `0x49b44f` / file
`0x9b44f`
(`ev_86d7bd59485b0646b242abeb35d24da41c231cabee4fa3798d8bda29bd0504a0`),
read-back at VA `0x49b461` / file `0x9b461`
(`ev_d0b774148c99cc3ffc623da46d67fe1038c10616facb2fe5887c4774be4e2820`).
The cited instructions decide it; the older `+0x96c` pair appears
nowhere in this arm.

**The ten-record ceiling is pinned.** `FUN_0053bd70` walks the cart
container and counts only the records whose first 16-bit word is zero —
the record kind, which the add helper writes from its first argument.
The card path compares that count against `0xa` at VA `0x49b4be`; the
row-buy arm uses the same helper and the same `0xa` at VA `0x49ab9a`.
That is the source of our `SHOP_KIND0_CART_LIMIT`, and the helper's
`0`-only counting is why a kind-2 set record does not consume the cap.

**What a press does depends on the control's mode word `+0x70`, and
that word's writer is not pinned.** With the mode equal to 1 the arm
takes one of two branches:

- `+0x168` nonzero: the set branch. It resolves the catalog record
  through `FUN_0049c130`, sums five record price words, compares them
  plus the gem total (`FUN_0053c030`) against global `0x768b44` and
  posts the type-1 shortfall literal `0x64897c`; asks `FUN_0053bf30`
  whether the cart already holds two or more set records and posts
  `0x6486d4` when it does; otherwise it sets object `+0x2334 = 1`,
  repaints through `FUN_0049fa10`/`FUN_004a1010`, erases the record of
  every child id the control lists (byte `+0x42` count, dword ids at
  `+0x4 + i*4`), and adds one kind-2 record through `FUN_0053ad10` with
  currency `0x47` when the control's byte `+0x4c` is set and `0x43`
  otherwise.
- `+0x168` zero and `+0x144` nonzero: the card branch. It reads the
  slot pair into `+0x25b0`/`+0x25b4`, ends silently on an empty card,
  resolves the catalog record, posts the ten-record ceiling literal
  `0x648940` when the kind-0 count has reached ten, otherwise sets
  `+0x2334 = 1`, repaints, and adds one kind-0 record with currency
  `0x43` or `0x47` picked by the record's byte `+0x4c` — except when
  the record's kind byte `+0xd` is 3, where it instead formats the
  item word with the literal `0x646550` and posts a **type-`0x11`
  notice with host `0x14200018`**. On a null add result it posts the
  type-1 literal `0x6486a4`; on success it repaints and then calls the
  object's own virtual slot with the cart-RIGHT code `0x14200073`,
  i.e. the card press pages the cart strip forward by itself.

With the mode equal to 2 the arm takes a third branch: it resolves the
`+0x74` item word, extracts the record's gender nibble (word `+6`
shifted right seven, masked `0xf`), and compares it with the character
gender byte `0x77cd28`; a mismatch that is not the unisex value 2 posts
the type-1 literal `0x648678`. That branch is the wear/try-on gate,
which is how we read mode 1 as the cart-add mode and mode 2 as the wear
mode.

**Why this still is not a guard.** A live press on one of the four
cards executes exactly one of those branches, and which one is decided
by `+0x70`, a word written neither by the card writer nor by any
immediate store the byte scan can find. The two face words do not help:
the entry face is pinned (`FUN_00498bc0` leaves `+0x168 = 0` and sets
`+0x144 = 1` when the sub-tab byte is 1, which is the sub-tab our entry
staging already selects), so the card branch is the live one *given*
mode 1 — but "given mode 1" is the unpinned part. Porting the card
branch now would pin an effect to a press whose exe branch is unknown,
so the four rows stay `NONE`.

Next evidence step, in order: (a) find the writer of a `SETITEM_EX`
control's `+0x70` — the byte scan excludes every immediate store to
that displacement, so the candidates are the `CControlList` record
loader (pairing step VA `0x548640`, `docs/bnd-semantics.md`) copying a
per-control action word, or a later state writer that copies it from a
sibling; (b) one stopped-state read of `+0x70` for the four cards at the
entry face to confirm the copied value; then the card branch ports and
guards from a live boot.

**Live read 2026-12-06 (next step (b), done).** One Wine boot was stopped
inside the live Item Shop under `winedbg` (pack
`~/scratch/rig-stopped-state/shop3`, pair `wine-x11-sendinput`, manifest
sha256 `1b2bac418499…`, `run-manifest.sh verify` PASS, `rig-audio.sh verify`
PASS on the run's own sink). Object base derivation, all read while stopped:
`x/4x 0x762b44` → ControlList parent `0x0205bb38`; `x/24x P+0xF60` dword 3 →
current state `0x019a7cd0`, whose vtable `0x6485bc` carries the RTTI name
`.?AVCStateShop@@`; `x/8x S+0x40` → the control vector `02b328f0`/`02b32b80`
(the `+0x44`/`+0x48` pair `FUN_0048bcf0` walks); `x/164x` at that base gave
164 pointers, 84 non-null, each control then dumped with `x/32x`, so its code
(`+0x10`, getter VA `0x409860`) and its `+0x6c`/`+0x70`/`+0x74` words are in
`shop3/dbg.log` and `shop3/controls.json`. The state is the Item Shop by its
control inventory (`0x14700034` avatar, `0x142000b7` BAGSORT, `0x142000b8`
MESSENGER, `0x14200099` EXTMENU_ON, `0x1401b076..78` CART_EX1..3), not by a
label.

| control | code | object | vtable (RTTI) | `+0x6c` | **`+0x70`** | `+0x74` |
|---|---|---|---:|---:|---:|---:|
| `SETITEM_EX3` | `0x1401d08a` | `0x5710660` | `0x64c688` (`.?AVCCBtnSetItem@@`) | 1 | **0** | `0x603` |
| `SETITEM_EX4` | `0x1401d08b` | `0x57106f0` | `0x64c688` (`.?AVCCBtnSetItem@@`) | 1 | **0** | `0x601` |

`SETITEM_EX1`/`EX2` (`0x1401d088`/`89`) were reported **absent from the
control array** by this wave, on the theory that the card writer fills only
the slots above the featured count. **The tenth wave refutes that**: the
objects were in the vector the whole time and only their dumps were
missing, and the tenth wave's own read measured `+0x16c` = 0 with all four
cards filled. The published `ControlList_Interface.txt` names all four
(`IDC_BUTTON_SSHOP_SETITEM_EX1..4` `0X1401D088..08B`) and all four are
staged.

Reading: at the entry face the mode word is **0**, not 1 and not 2, so
neither the cart-add branch nor the wear branch of the `0x49b1f7` arm can
fire on a card press there — the cards carry data (`+0x6c` = 1, item words
`0x603`/`0x601`) but no mode. Next step for the writer is unchanged and now
narrower: find what raises `+0x70` to 1 (or 2) before a set-item buy/wear
face, and read it again in that face. RTTI pins:
`ev_7a390ef413b9df3c1fdb680338bcbd57de00d81e8ac87bd0d8fe1d6257a674a2`
(vtable-4 → locator), `ev_761dccfc2c81e8e721145989a613e4fa997ce05c147e4556ecf853b06cdeaeff`
(locator → type descriptor), `ev_827147a26cb87c5cca0bd6fa33a92bf2f90bf54ead326adcbcf51b5e31e90cd4`
(`.?AVCCBtnSetItem@@`), `ev_876ff8b7ddafd94667e422b9fff67dd2b2de1cefdf462d0cc28c8f1a89cfb6da` /
`ev_f141e2f2a30c8d37de598ee625fc8200835182b1ce22a357674d09c334b3a6c2`
(`.?AVCStateShop@@`), and the id getter `ev_33d8d662b5c6a76ded4d1df066919ca242a14952da93d502772205188fd0e8d5`.
Full transcript and method: `~/scratch/rig-stopped-state/findings.md`.

### 13. SHOPPINGBAG_ADD_GEM/CASH/CANCEL (`0x82200002..04`): the sheet does mount

`SHOPPINGBAG_ADD_NEXT_STEP` assumed no exe site mounts
`Dialog_Shopping_Add.bnd`. The statics say otherwise, and the mount is
reachable from the Item Shop:

1. The modal pump `FUN_00476330` (VA `0x476330`, file `0x76330`)
   dispatches on the queued notice type through the 100-entry byte table
   at `0x477928`. **Case 17 constructs the sheet's dialog**: it
   allocates `0x184` bytes, calls `FUN_0045d7c0` (VA `0x476d8e`) and
   hands the queued event to the new dialog's slot `0x68`. The class is
   `CDShoppingBagAdd` — its constructor installs the vtable at
   `0x6465a4`, and the RTTI name at `0x67da8c` says so.
2. Inside the dispatch `FUN_00499760` the type-`0x11` notice is posted
   in exactly two places, both with host `0x14200018` (`ITEMBUY1`) and
   the literal `0x646550`: VA `0x49b5b9` in the `SETITEM_EX` card
   branch above, and VA `0x49ab47` inside the `ITEMBUY1..8` row-buy arm
   (arm start VA `0x49aa05`). Both fire only for a catalog record whose
   kind byte `+0xd` is 3.
3. The three button codes are handled by `FUN_0045da70` (VA `0x45da70`,
   file `0x5da70`), the dialog's control handler: `0x82200002` (gem)
   posts a textless type-`0x64` notice and calls virtual slot 8 of the
   object at dialog `+0x178` with the arguments `0xf`, the dialog's own
   word `+0x10`, `2`, `0`; `0x82200003` (cash) the same with `3`;
   `0x82200004` (cancel) the same with `0`. So the three buttons differ
   only in that mode argument, and **the actual add is whatever
   implements slot 8 of dialog `+0x178`** — which is not pinned.

**Why the three rows still stay `NONE`.** Reachability is now known and
it is not the blocker: a kind-3 pick posts type `0x11` and the sheet
mounts. The blockers are (a) the add action itself — slot 8 of the
object at dialog `+0x178` is unidentified, so no opcode can be named;
and (b) the kind byte `+0xd` in *our* data path — our catalog parse
keeps the file row's type/price/params but no `+0xd`, and the loader
that builds the exe's in-memory record from `Itemdata_Korea.dat` is not
pinned, so our port cannot yet decide whether a parsed good is kind 3.

Next evidence step, in order: (a) read the object the dialog stores at
`+0x178` and its vtable slot 8 — that is the add, and it is exactly the
"5000/5001 body naming the added item" `SHOPPINGBAG_ADD_NEXT_STEP`
waits for; (b) pin the catalog loader's `+0xd` derivation from the
`Itemdata_Korea.dat` row, so a parsed good can be classified.

`docs/bnd-consumption.md`'s note that the sheet has "no exe mount" is
corrected by point 1 above; the port still mounts nothing and sends
nothing, so the constant's own gate is unchanged.

### 14. BOY (`0x14202007`): the resolver is not the discriminator

The named next step for BOY was "one stopped-state read of
`FUN_0048bcf0` for each code at a BOY press, or the two sprite anchors,
to learn how the exe separates the shared hit area". A full read of
`FUN_0048bcf0` settles that it **cannot** separate the two faces:

- for a code whose bits 12 and above are zero it treats the code as a
  one-based ordinal into the scene's control array and returns that
  entry;
- otherwise it walks the control array, asks each control for its id
  through its virtual slot `0xc`, and returns the first control whose id
  equals the argument, or zero when none matches.

It is a pure id resolver keyed by the code it is given; both
`0x14202006` and `0x14202007` resolve to their own controls whenever the
scene holds them. The separation therefore happens **before** the
dispatch: in whatever maps a press point to a control code. That walk
(order, and any visibility flag it honours) is the discriminator, and
the entry gender byte `+0x18` decides which of the two faces is
reachable at all — our staging leaves it `None` because no 7.55 writer
sets it at entry.

BOY stays `NONE`, and the corrected next step is: pin the shop scene's
press-point-to-control walk (does it skip a hidden control, and in what
order does it visit two controls that share a rect), then pin the entry
writer of object `+0x18`. The two sprite anchors stay a cross-check, not
the answer.

## What the fifth wave changes for the port

Nothing in `crates/`: no guard, no port and no inventory row moves this
wave, because each of the three groups still lacks one pinned word
before a press can be claimed. The wave's value is that each of the
three blockers is now a single named function or field:

| group | pinned this wave | still missing |
|---|---|---|
| `SETITEM_EX1..4` | array base/stride/count/empty rule and its writer; the ten-record ceiling and its kind-0 counter; both mode-1 arms, their literals, hosts, currency codes and the self-clicks | the writer of the `SETITEM_EX` control's `+0x70` mode word |
| `SHOPPINGBAG_ADD_*` | the mounting pump case (type `0x11` → `CDShoppingBagAdd`), both Item Shop posters, the three buttons' handler and their mode arguments | the slot-8 add implementation behind dialog `+0x178`; the catalog record's `+0xd` derivation |
| `BOY` | that `FUN_0048bcf0` is an id resolver, so it cannot separate the faces | the press-point-to-control walk and the entry `+0x18` writer |

## Sixth wave: the mode-0 default path and what `+0x74` feeds

Target and address rule stay the same: 7.55 hash `83a04541…72c823b`,
REA 6.10.1 with Ghidra 12.2, `VA = file offset + 0x400000`. No
decompiled text is copied below; each statement describes a freshly read
arm in our own words. This wave spends the read the fifth wave named (the
entry-face `+0x70` value, done by the rig lane) and **flips two inventory
rows**: the two cards the entry face really carries are now `LIVE` on
their default path.

### Fresh reads

- Whole-function decompile of the dispatch `FUN_00499760` (VA
  `0x499760`, file `0x99760`; 10,350 bytes over 395 blocks) exported for
  this lane: `ev_e45ca4d0fa03416f0000991176a9897e11345f6d2491725f9184b24cc18e6f77`.
- The arm's three control reads, one instruction each: the `+0x6c`
  data-flag call at VA `0x49b21b` / file `0x9b21b`
  (`ev_852d2fec33b81fd93e6539a90278b2dd4aaafe4489f1c6e3620ca6247ea0f49e`),
  the `+0x70` mode call at VA `0x49b22f` / file `0x9b22f`
  (`ev_384aa6b173367ed3652729048cc336e0b02fbf7bb9feba1411687c98b9054e90`)
  and the `+0x74` item-word call at VA `0x49b240` / file `0x9b240`
  (`ev_eb4c8a7ed8ea9a7872184314833494bc78dbd88142de70fb49c260d99d1a0c1e`).
  The arm entry itself is VA `0x49b1f7` / file `0x9b1f7`
  (`ev_c62e11ad…`, wave 5).
- The two mode dispatches: the `1` compare with its taken branch at VA
  `0x49b252` / file `0x9b252`
  (`ev_d3759a5eb49e1ee0fdf7ca865e51e7213917b59bd548dce84c1ba2d624e27584`),
  then the `2` compare at VA `0x49b61f` / file `0x9b61f`
  (`ev_45e864a20dd7eeb3b48140bcd1c910e88fb6dbd531bc60685b795d18effefed8`)
  and its taken branch at VA `0x49b626` / file `0x9b626`
  (`ev_ba81d9a53359d0300e547e6be97b7dc898d559fc22d8d99256f6cc97185c22cf`).
- The default exit: VA `0x49b866` / file `0x9b866`
  (`ev_6a170a12e463596208fee7616f5fab05740a9afc745f9b9ad194f03da04fafe4`)
  is an unconditional jump to VA `0x49bfc0`
  (`ev_86930ff54a8d2d4398c7a462fa10c654ffa28fbeac6276859ce2a3b2c87d7792`),
  the function's stack-cookie epilogue that returns to its caller.
- The slot derivation in the mode-1 card branch: VA `0x49b423` / file
  `0x9b423`
  (`ev_1e5e95a725780e93c34e19b32c234947740f7f8568d7f32d04af22963e23a0c8`)
  subtracts `0x1401d088` from the pressed code. That branch is reached
  only through the `+0x144` test at VA `0x49b413` / file `0x9b413`
  (wave 5), whose taken branch is VA `0x49b41a` / file `0x9b41a`
  (`ev_7677fad9fe32199836d5fb9565a5a7c24e48df902913ade3b19b998d8123245c`)
  into the mode-1 tail at VA `0x49b5cb` / file `0x9b5cb`
  (`ev_cdaa16e037870c722dfabd96100f60552ac13c882214bc3c22bbec49e85eb0e9`).
- The mode-2 face split and both of its sub-branches: the `+0x168` test
  at VA `0x49b632` / file `0x9b632`
  (`ev_79409dde53299bcd4c0f2c42234357468d9c4d3a9dda625dac16a3a860773060`);
  sub-branch A resolves the record through `FUN_0049c130` from the item
  word at VA `0x49b64b` / file `0x9b64b` (`ev_c321b094…`), reads record
  byte `+0x41` at VA `0x49b65c` / file `0x9b65c` (`ev_0e85e2f4…`) and the
  object pair at `+0x22b4` at VA `0x49b6bc` / file `0x9b6bc`
  (`ev_05e51629…`), calls `FUN_0049fd40` from the item word at VA
  `0x49b710` / file `0x9b710` (`ev_b4bf4667…`) and posts the formatted
  literal `0x648878` at VA `0x49b6df` / file `0x9b6df`
  (`ev_b954bc9c…`); sub-branch B gates on `+0x144` at VA `0x49b768` /
  file `0x9b768` (`ev_fe159d8c…`), resolves the record through
  `FUN_0052dba0` from the item word at VA `0x49b781` / file `0x9b781`
  (`ev_cd9b930b…`), reads record word `+6` at VA `0x49b792` / file
  `0x9b792` (`ev_fcdf367e…`) and shifts it at VA `0x49b79e` / file
  `0x9b79e` (`ev_ab6ba897…`), reads the `+0x148` slot pair at VA
  `0x49b7f8` / file `0x9b7f8` (`ev_2ba0fbc6…`) and calls `FUN_0049fba0`
  at VA `0x49b826` / file `0x9b826` (`ev_199b1688…`).

### 15. The default path: mode 0 changes nothing

The arm always runs the same three reads first. It resolves the pressed
code to its control through `FUN_0048bcf0`; a null resolution leaves the
function at the epilogue. It then asks the control for its `+0x6c` data
flag; zero leaves the function the same way. Only then does it read the
`+0x70` mode word and the `+0x74` item word.

Two compares follow, in this order: mode equals `1` branches into the
add face, and — reached only when the first compare fails — mode equals
`2` branches into the wear face. Everything else falls to the jump at VA
`0x49b866`, which lands on the function's epilogue at VA `0x49bfc0`.

So a press whose mode word is `0` has **no observable at all**:

- no store into the object: the `+0x25b0`/`+0x25b4` slot copy, the
  `+0x2334` cart flag and the record erase all live inside the two
  branches, not in the prologue;
- no notice: every `FUN_00478c90` call in this arm sits in a branch;
- no virtual send: the cart-RIGHT self-click at VA `0x49b602` belongs to
  the mode-1 add tail;
- no repaint: every strip repaint (`FUN_004a1580`) in this arm sits in
  a mode-1 tail.

What remains is three getter calls and the epilogue return. That is why
our port maps the press to a named action whose arm returns `false` and
does nothing else, and why the tier-3 guards below compare a whole shop
face plus the board's pixels at the same paint clock before and after the
press.

The mode-0 exit is the plain function epilogue at VA `0x49bfc0`: the
press ends the arm there and nothing else runs.

### 16. What `+0x74` feeds

The item word is read before the mode test, and the branches use it in
four different ways. That difference is the reason a port cannot treat
`+0x74` as "the item this card adds":

| mode | face words | what `+0x74` becomes |
|---|---|---|
| `1` | `+0x168` nonzero (set face) | the key of the record resolver `FUN_0049c130`, whose `+0x2c..+0x3c` words are the five price lines, `+0x4c` the currency pick and `+0x42` the child count; the same word then becomes the payload of the kind-2 add `FUN_0053ad10` with currency `0x47` or `0x43` |
| `1` | `+0x168` zero and `+0x144` nonzero (card face) | **read and then unused**: the arm copies the state's `+0x148` slot pair for the pressed code (index = code − `0x1401d088`) into `+0x25b0`/`+0x25b4`, and the record it resolves and adds is the slot word, not the control's item word |
| `2` | `+0x168` nonzero | the key of `FUN_0049c130`; the record's byte `+0x41` top two bits are the gender class, checked against the character gender byte `0x77cd28` with unisex `2`; on a pass the object pair at `+0x22b4`/`+0x22b8` picks between the wear call `FUN_0049fd40` followed by the restage `FUN_0052b480(object + 0x194)`, and the formatted type-1 notice `0x648878` |
| `2` | `+0x168` zero and `+0x144` nonzero | the key of the catalog lookup `FUN_0052dba0`; the record's gender nibble (word `+6` shifted right seven, masked `0xf`) is checked the same way, and the `+0x148` slot pair for the pressed code feeds `FUN_0049fba0` before the same restage call |
| `0` | either | nothing: it is stored in a stack local at VA `0x49b240` and never read again |

Two refinements to the fifth wave, recorded rather than resolved
silently:

- §12 described the mode-2 arm as one branch. The instructions decide
  that mode `2` splits on the same `+0x168` face word the mode-1 branch
  uses, and that only the `+0x168`-zero half is the gender-nibble path
  the fifth wave quoted (and it also requires `+0x144`). The other half
  reads a different record field (byte `+0x41`) and picks its notice from
  a different global pair. Both halves end in the same restage call.
- §12 recorded a contradiction with the fourth wave over `+0x96c`/
  `+0x96d` versus `+0x25b0`/`+0x25b4`. There is none: the decompiler
  prints the receiver as a dword array, so `in_ECX[0x96c]` *is* byte
  `+0x25b0`. The same arithmetic reconciles four more words the two
  waves named differently: `in_ECX[0x5a]` = `+0x168`, `in_ECX[0x51]` =
  `+0x144`, `in_ECX[0x8cd]` = `+0x2334` and `in_ECX[0x8ad]`/`[0x8ae]` =
  `+0x22b4`/`+0x22b8`. The instruction pins at `0x49b43b` and `0x49b44f`
  are the authority for the byte offsets; the earlier notes were right in
  both units.

### Port and guard map (sixth wave)

| control | shell symbol | guard |
|---|---|---|
| `0x1401d088` (`EX1`, card slot 0) | `ShopAction::SetItemCard(0)` → `shop_action_for_code` → `shop_setitem_card_slot` → `ShopState::apply_action` (mode-0 default path) | `tier3_live_itemshop_setitem_ex1_press_is_silent_from_boot` |
| `0x1401d089` (`EX2`, card slot 1) | the same chain with `SetItemCard(1)` | `tier3_live_itemshop_setitem_ex2_press_is_silent_from_boot` |
| `0x1401d08a` (`EX3`, card slot 2) | `ShopAction::SetItemCard(2)` → `shop_action_for_code` → `shop_setitem_card_slot` → `ShopState::apply_action` (mode-0 default path) | `tier3_live_itemshop_setitem_ex3_press_is_silent_from_boot` |
| `0x1401d08b` (`EX4`, card slot 3) | the same chain with `SetItemCard(3)` | `tier3_live_itemshop_setitem_ex4_press_is_silent_from_boot` |

Both legs live in `crates/recomp2jam/src/live_itemshop_input_legs.rs`,
boot through the recording gateway, fill two cart records first so a
wrong add or eviction would show, press a point the board's own hit test
maps to that card's slot, and skip cleanly without installed data. Each
leg compares a whole shop face (cart records, both totals, cart page and
page count, all three local notices, the mounted side) and the board's
pixels at one paint clock before and after the press.

`EX1`/`EX2` (`0x1401d088`/`0x1401d089`) stayed `NONE` in this wave, on a
basis the tenth wave refutes: the read below reported **no control** for
those two ids, but the objects were present in the vector and merely never
dumped (see the tenth wave). Both are `LIVE` now.

*Superseded port decision, kept for the record.* This wave admitted the
dispatch's whole code run but gated the press on
`SHOP_SETITEM_CARD_FIRST_LIVE_SLOT` = 2, so only two of the four staged
card rects answered, and recorded a "four staged rects, two exe controls"
divergence. The tenth wave deletes that gate: the exe carries four
controls, so the port carries four presses and the divergence is gone.

### Red proofs (sixth wave, run with installed data)

Both legs were green with no `SKIP` line via `scripts/t.sh <full path>`
and inside the `recomp2jam` binary suite. Each mutation then ran from a
clean tree with `scripts/mutate.sh`; each `--from` occurred exactly once,
each `--to` compiled, and both failures below are runtime assertion
panics, not `error[` or a refusal. The script restored the source and
rebuilt the binary after each run.

| guard | mutation command (file, `--from` → `--to`) | exact assertion line |
|---|---|---|
| `tier3_live_itemshop_setitem_ex3_press_is_silent_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: the `SetItemCard` body `false` → `self.remove_cart_row(0);` + `false` | `panicked ... live_itemshop_input_legs.rs:978:9: assertion left == right failed: the staged card 0x1401d08a is pressed at its mode-0 default path, which stores nothing`; `left: cart: [1540], money: 4500 …` / `right: cart: [1541, 1540], money: 9000 …`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_setitem_ex4_press_is_silent_from_boot` | `crates/o2jam-shell/src/screens/side.rs`: `then_some(ShopAction::SetItemCard(slot))` → `then_some(ShopAction::SetItemCard(slot.saturating_sub(1)))` | `panicked ... live_itemshop_input_legs.rs:727:32: no staged point of 0x1401d08b answers SetItemCard(3)`; `MUTATION RED`, exit 101 |
| `item_shop_setitem_cards_map_the_two_present_slots_and_no_other` (tier 0, the constant pin) | `crates/o2jam-shell/src/screens/side.rs`: `pub const SHOP_SETITEM_CARD_FIRST_LIVE_SLOT: usize = 2;` → `= 1;` | `panicked ... side.rs:12147:9: assertion left == right failed: the run adds exactly the slots the live state built`; `left: [None, Some(SetItemCard(1)), Some(SetItemCard(2)), Some(SetItemCard(3))] / right: [None, None, Some(SetItemCard(2)), Some(SetItemCard(3))]`; `MUTATION RED`, exit 101 |

The second mutation keeps the press inside the card faces but moves it to
the neighbouring slot, so the leg proves the card-to-slot identity and
not merely that some card press stays silent. The third pins the gate
constant itself, which is what keeps the press set equal to the exe's
control set; the same one-line seam test runs in CI without game data.

### What stays OPEN (sixth wave)

- The writer of the `+0x70` mode word, unchanged and now the only blocker
  on the add and wear faces: both mode-1 arms and both mode-2
  sub-branches are specced above, and none can be pressed until a face
  that raises the word to `1` or `2` is pinned. Next step: read `+0x70`
  at a set-item buy face (the same stopped-state method as the entry
  read).
- *(Refuted by the tenth wave: both are `LIVE` and the state carries all
  four controls.)* `EX1`/`EX2` (`0x1401d088`/`0x1401d089`) stayed `NONE`; the state carried
  no control for them at the entry face.
- The staged-rect count divergence above (four `.bnd` card rects, two exe
  controls) is recorded, not resolved; the press gate names the two
  slots the read measured, and modelling `+0x16c` is the next step.
- The sound cue on a card press belongs to the button base class, not to
  this arm, and stays out of the port.

### What the sixth wave changes for the port

| change | where |
|---|---|
| new `ShopAction::SetItemCard(usize)` and the code run `0x1401d088..0x1401d08b` → slot `code - base` (the `SHOP_SETITEM_CARD_FIRST_LIVE_SLOT` gate this wave added is deleted by the tenth wave) | `crates/o2jam-shell/src/screens/side.rs` |
| `ShopState::apply_action` arm for the mode-0 default path (returns `false`, touches nothing) | `crates/o2jam-shell/src/screens/game/shop.rs` |
| two tier-3 legs from boot | `crates/recomp2jam/src/live_itemshop_input_legs.rs` |
| `EX3`/`EX4` move `NONE` → `LIVE`; `EX1`/`EX2` keep `NONE` on the control-array basis | `docs/parity/interaction-gap-inventory.md`, `docs/parity/coverage/item-shop.md` |

## Seventh wave: the press-point walk, the gender byte `+0x60`, BOY live

Target and address rule stay the same: 7.55 hash `83a04541…72c823b`,
REA 6.10.1 with Ghidra 12.2, `VA = file offset + 0x400000`. No
decompiled text is copied below; each statement describes a freshly
read arm or table in our own words. Screenshots remain a regression
net, never the oracle.

This wave executes the fifth wave's corrected BOY next step and the
walk settles it: BOY does **not** share the GIRL arm's control. The two
faces are two controls at two rect slots, exactly one of which is
clickable at a time, and a press flips which one that is. The row moves
to LIVE on one tier-3 from-boot guard.

### Fresh reads

- The shop state's dispatch field and its class: `FUN_00499760`'s
  address appears once in the image, as a vtable slot of the class
  whose RTTI name is `.?AVCStateShop@@` at VA `0x67e004`
  (`ev_24728784fdc34d9b03c6e0c5b535dc11ddf46dd5ca119516585db5bd38fcb8ed`);
  the slot pointer sits at VA `0x6485e4` (vtable base `0x6485ac`, slot
  14, file `0x2485ac`), from the vtable byte slice `0x648580..0x648680`
  (`ev_a8b18ba0f44480d0b80768ef8976b3c81671eaca3611d7b7440ca49ea6a3933d`).
  The xref read to the dispatcher address returns that single data site
  and no code site (`ev_708cc225cab76af29430d46962f07900dc8380804ab178c7b22bdc0be9c3f502`),
  and `procedure_callers` returns none
  (`ev_79a532edb31f1177826547cbf94afa6a45ef3715420821d4942d1d0d1b9abd9c`):
  the dispatcher is reached only through the state vtable, which is why
  a caller walk from it is blind. The dispatcher takes the pressed code
  as its one stack argument (entry prologue reads `[ebp+0x8]` into the
  code local, VA `0x4997a9`).
- The shop state constructor `FUN_00497f60` (VA `0x497f60`, file
  `0x97f60`) and destructor `FUN_00498410` (VA `0x498410`, file
  `0x98410`), the only two installers of that vtable
  (`ev_d8d38a3c219bb48a73647e0ffee7f8cc03d5f5c7935bc0cc58e1b57ac36dac80`):
  full decompile batch
  `ev_d1d89ce944fa253ea6106baf16538cf8a47b51483fd6535ea40ef25ae44b298b`.
- The shop state's entry/apply function `FUN_004984d0` (VA `0x4984d0`,
  file `0x984d0`) with the channel and room entries it resembles
  (`FUN_0048dd10` VA `0x48dd10`, `FUN_0048e990` VA `0x48e990`):
  `ev_6ac5b3fdc349ae22285a9fe169167365584b7046a27a7ab263752642774303d2`.
- The gender-face helper `FUN_0049ff10` (VA `0x49ff10`, file `0x9ff10`):
  `ev_4ee9f570dd3054b49a18b5212d455b240486a910b32cc1935b4861c3cb33eb88`.
- The press-point walk `FUN_00546bc0` (VA `0x546bc0`, file `0x146bc0`)
  in full: `ev_3a5bcefcd2989706e9fa77635031b5db84f7d9f41ba3152a22382c3ee9eb9ba3`.
- The control flag getters and setters the walk reads: `+0x20`
  (`FUN_00409b30`/`FUN_00409bd0`), `+0x24`
  (`FUN_00409b50`/`FUN_00409bf0`), `+0x2c` (`FUN_00409b90`), `+0x30`
  (`FUN_00409bb0`), and the pair setter `FUN_00409c30` that writes
  `+0x2c` and `+0x30` together with the input queues they own:
  `ev_8c6c59df475f20fc3e01580225f932a28ec85c383f438212d6673bde023dbb13`,
  `ev_4e9c8e54f019be454a3ed9fdc0bd9f0a260828618fc586e229813d968d26c288`,
  `ev_22160016a1e6cfd6fe67a5a057ffc1d7c01ec413386b154e35ae42da66adf074`.
  The walk's delivery step is `FUN_005474a0` (VA `0x5474a0`, file
  `0x1474a0`) inside the same batch; the queue push it uses is
  `FUN_00545910` (VA `0x545910`) with the field getter `FUN_00409b10`
  (`ev_d3e67910f005ad417c59e14b7eea72a9fc87ffe532571366c39a905e032755ba`).
- Who reads `+0x24`: six code sites, two of them the walk and the hover
  sweep (`ev_30007dc4f8f290dcf7b2af60227e910573bc2fcb9df073db95d38a3618b5e2fb`);
  who writes it: 45 sites, the shop's among them
  (`ev_3a3ae8ace1796b3886795ad6feb6f5a900ee27cefd5f1272c2f51e2dc6bf198e`).
  A representative non-shop pair shows what the flag means: the room
  entry `FUN_004b4d30` (VA `0x4b4d30`) shows a subgroup by setting
  `+0x24 = 1` on two of its controls and clears it on the four others
  (`ev_91ae8089667eabd5c105bcea55bbc2de58c36326e08477f8d10ff8dca74a0b50`).
- The member-record gender setter `FUN_0053fe50` (VA `0x53fe50`, file
  `0x13fe50`), which stores the wire byte raw at record `+0x28`:
  `ev_f55e946e3b0cbec6341a615f11e29666b97d6df4ed3ce03eb6bf81a34a824825`.

### 17. The press-point walk: ascending rect slots, one clickable control each

`FUN_00546bc0` is the input manager's per-frame pass (it takes the
manager critical section at `+0x80`). On the click branch it reads the
polled cursor point from its own `+0x70`/`+0x74` (VA `0x546e7b`/`0x546e7f`)
and walks the current control group's placed rect array in **ascending
slot order** (index starts at zero at `0x546d64`, steps by one at
`0x546d6d`, stops at the group's `u16` count):

1. `PtInRect(slot, cursor)` on the slot's `0x10`-stride rect at
   `0x546e95` (IAT `0x63f448`). A miss steps to the next slot.
2. On a hit it forms the **ordinal** `slot + 1` (VA `0x546ea3`/`0x546ea9`)
   and scans the group's control list for the control whose virtual slot
   `0xc` id has `id & 0xfff == ordinal` **and** `id & 0xff000000 != 0`
   (mask and compare at VA `0x5470b5`/`0x5470ba`, high-byte test at
   `0x5470bf`). The control pointer is the list value's `+0x10`
   (VA `0x5470e8`).
3. It then requires the pointer to be nonzero and **two** control flags
   to be nonzero: `+0x24` through `FUN_00409b50` (call at VA `0x5470fe`)
   and `+0x30` through `FUN_00409bb0` (call at VA `0x54710a`). **If
   either is zero the walk jumps back to the next rect slot**
   (VA `0x5470f0`/`0x547121`), not out of the loop.
4. Only when both pass does it record the hit and leave the loop
   (VA `0x547113`), then deliver that control to `FUN_005474a0`
   (VA `0x5471a3` compare, call at `0x5471af`). With no hit, a
   previously pressed control at `+0x5c` takes the release path
   (VA `0x5471bf`).

So the two gender faces are separated **by state, not by geometry**: the
rect slot pairs to a control id by ordinal, and a control whose `+0x24`
is zero never takes the press even though its rect contains the point.
The flag setter `FUN_00409bf0(x)` writes `+0x24` and nothing else; the
paired setter `FUN_00409c30(a, b)` writes `+0x2c`/`+0x30` and owns the
hover and click event queues for each (it allocates a queue when the
flag turns nonzero and tears it down when it turns zero), so `+0x30` is
the click-registration flag every clickable control carries.

### 18. The entry gender face: byte `+0x60`, not `+0x18`

The shop state's own byte is `+0x60`; the fifth and third waves read the
decompiler's dword index `0x18` as a byte offset. The instructions
decide it:

- constructor `FUN_00497f60` clears it (`ev_d1d89ce…`);
- entry `FUN_004984d0` loads global `DAT_0077cd28` and stores it at
  `[state+0x60]` — load VA `0x4986ad` / file `0x986ad`, store VA
  `0x4986c4` / file `0x986c4`;
- the GIRL arm writes `1` there (VA `0x49a409` / file `0x9a409`) and the
  BOY arm writes `0` (VA `0x49a4f5` / file `0x9a4f5`).

`DAT_0077cd28` is the self member record's gender byte (`0x77cd00 +
0x28`), which `FUN_0053fe50` stores raw from the wire (`ev_f55e946…`).
The entry then picks the clickable face with one zero/nonzero test of
that byte (VA `0x498776`/`0x498778`) and calls `FUN_0049ff10`:

- byte **zero** → `FUN_0049ff10(0x14202006)` (VA `0x49878c` push,
  call `0x498797`): the **GIRL** control's `+0x24` becomes 1 and the BOY
  control's becomes 0;
- byte **nonzero** → `FUN_0049ff10(0x14202007)` (VA `0x49877a` push,
  call `0x498785`): the **BOY** control's `+0x24` becomes 1.

`FUN_0049ff10` walks the pair in the order BOY then GIRL, resolves each
through the id resolver `FUN_0048bcf0`, sets `+0x24 = 1` and the camera
call on the id equal to its argument, and sets `+0x24 = 0` plus
`FUN_004f72b0(0)` on the other. Both arms end symmetrically: the GIRL
arm calls `FUN_0049ff10(0x14202007)` (VA `0x49a3f3` push, call
`0x49a3fe`) and the BOY arm calls `FUN_0049ff10(0x14202006)`
(VA `0x49a4df` push, call `0x49a4ea`).

**The rule, with no free word left:** the clickable face is the one the
*other* arm writes. While the byte is zero the GIRL control is
clickable; while it is nonzero the BOY control is. A press always flips
it.

*Contradiction with the third wave, recorded not resolved:* §7 and the
inventory row said the arms write `+0x18` and that a press "hides the
other gender button". The byte is `+0x60`, and the arms make the *other*
button clickable while the pressed button stops answering. The
`ShopGender::hidden_button` mapping in `crates/o2jam-shell` was built
from the older sentence and was inverted; this wave flips it and the
GIRL guard's assertion with it. The third wave's BOY blocker ("first
match always returns GIRL, so a live BOY click cannot be driven") fell
out of that inversion: with both faces eligible, the ascending walk does
return GIRL forever.

*Same class of correction, one line only (not this lane's port):* the
LUCKYBAG arm (`0x14600086`, case at VA `0x4999a8`) writes dword
`+0x5c = 0xc` (VA `0x4999ae`) and **byte `+0x58 = 0`** (VA `0x4999bb`),
so the `lucky_gender_byte` note's "object byte `+0x16`" is the same
dword-index reading and names the category byte.

### 19. What the byte values mean in the catalog (supporting, not load-bearing)

The entry copies the record byte, so the byte the arms write is also the
goods filter: the three refreshers keep records whose item-gender nibble
(`word +6 >> 7 & 0xf`) equals the byte, or is the unisex value `2`. A
local parse of the shipped `Itemdata_Korea.dat` (inside `avatar.opa`,
SHA-256 `ced3ed1e…4b29c16`; 1541 rows, nibble counts `0:466`, `1:442`,
`2:633`) shows the coding in the names: nibble `0` carries the female
hairstyles (`단발 머리`, `공주 머리`), nibble `1` the male ones
(`스포츠 머리`, `쿨 가이즈 썬`), `2` the unisex bodies and instruments.
The wire gender byte shares that coding (`0` female, `1` male), so a
female character enters on nibble `0` and the GIRL control is clickable
there. Nothing in this lane's port depends on the sex naming: it ports
the numeric rule only, and the catalog filter stays where it already is.

### 20. BOY (`0x14202007`) rows: LIVE

BOY is not a second meaning of GIRL's arm; it is its own control, own
rect slot (ordinal 7, GIRL is 6), own `+0x24` flag, and own dispatch case
(compare VA `0x49989e`, case VA `0x49a4c4`, byte store VA `0x49a4f5`,
face flip VA `0x49a4df`). A live press reaches it whenever the byte is
nonzero at entry, and whenever the player presses GIRL first: the walk
then skips the now-ineligible GIRL control and the identical BOY rect
takes the press at the same pixel.

Guard: `tier3_live_itemshop_boy_face_takes_the_shared_rect_after_the_girl_press`
in `crates/recomp2jam/src/live_itemshop_input_legs.rs` boots through the
recording gateway, presses the shared `.bnd` rect twice, and requires
GIRL then BOY, with the eligibility word flipping each time and no wire
frame on either press.

### Pixel-net check (not an oracle, one run)

The paint filter changes what the shared rect shows, so it was measured
on the scene-pair net: `itemshop-entry` structural score **0.9912 with
the gate and 0.9912 without it** (bar 0.99), same run, same tree
(`scripts/check-scene-parity.py`). The filter therefore moves no pixel
the net reads; the fifth wave's 0.9920 row predates later landings.
Still OPEN: the pinned reference frame was captured on the rig tester
account (blob gender `"1"`), so a like-for-like entry comparison needs
the shots walk to stage that record gender.

### What the seventh wave changes for the port

- `ShopGender` gains the pinned rule: `button()` (the control whose
  press writes this byte), `eligible_button()` (the control that takes
  the next press) and `for_record_gender_byte(record_gender_byte)`, replacing the
  inverted `hidden_button()`.
- `shop_action_at_on_board` and the shop painter share one filter,
  `shop_gender_kept`, so the ineligible face neither takes the press nor
  paints over its twin.
- Shop entry seeds the byte from the staged character record
  (`ScreenGame::myroom_character().gender`), zero when no character is
  staged — the constructor's own value.
- Still OPEN, and not needed for this row: the `+0x30`
  click-registration writer's call sites on the shop board (every live
  shop press already proves registration is on) and the paint-path read
  of `+0x24` (the pair's rects coincide, so the exe cannot draw both;
  the reader is not pinned, and our filter reuses the dispatch rule).

### Red proofs (seventh wave, run with installed data)

Mutations through `scripts/mutate.sh`, each restored by the script
(`TREE CLEAN` after every run):

1. `shop_gender_kept` answer forced to `true`
   (`crates/o2jam-shell/src/screens/side.rs`) — both faces answer again,
   the first staged face wins forever:
   `shop_gendered_press_at_the_shared_rect_flips_the_live_face` red
   (`left: Some(Girl)`, `right: Some(Boy)`) and
   `tier3_live_itemshop_boy_face_takes_the_shared_rect_after_the_girl_press`
   red. `MUTATION RED`.
2. Entry seed pinned to zero
   (`crates/o2jam-shell/src/screens/game/mod.rs`, `enter_side(0)`) —
   `shop_entry_seeds_the_gender_face_from_the_character_record_byte` red
   (`record gender Male seeds the entry byte`, left `Boy`) and
   `tier3_live_itemshop_boy_face_is_live_for_a_male_record_from_boot`
   red. `MUTATION RED`.
3. Paint gate removed (the `shop_gender_kept` term in the painter's
   `keep` closure) —
   `tier3_live_itemshop_boy_face_takes_the_shared_rect_after_the_girl_press`
   red on `the flip repaints the shared rect`. `MUTATION RED`.

### Lane checks

- `cargo fmt --all --check`: exit 0. `cargo clippy --workspace
  --all-targets -- -D warnings`: exit 0 (the two pre-existing
  `wl-smoke-compositor` manifest warnings are not denied).
- `cargo test --workspace`: exit 0, 46 suites green.
- `scripts/gate-check.sh --arm quick --no-push`: one red, the known
  load-sensitive socket redial
  `session::session_tests::channel_mode_press_dials_each_staged_endpoint_and_refetches_from_it`
  (`channel_redial_attempts` 2 against 1; recorded as a flake in
  `docs/parity/playing-edit-control-statics.md` § Row-79 lane checks).
  All nine scene pairs pass; `itemshop-entry` 0.9912.
- `python3 scripts/reachability-audit.py`: `NEW ORPHANS: 0`.
  `scripts/check-guard-evidence.sh`: 330 inert guards, 0 without
  evidence.

## Eighth wave: the slot-8 add is a local cart record, and `+0xd` is a purchase class

Target and address rule stay the same: 7.55 hash `83a04541…72c823b`,
REA 6.10.1 with Ghidra 12.2, `VA = file offset + 0x400000`. No
decompiled text is copied below; each statement describes a freshly
read arm, table or field in our own words. The instruction-level
statements are a walk of the bytes at the addresses given, also in our
own words.

This wave settles both of the fifth wave's `SHOPPINGBAG_ADD_*`
blockers. The add behind dialog `+0x178` is **not a wire opcode**: it
is a local cart record built by the same helper the row-buy arm uses.
The `+0xd` byte is the item's **purchase class**, and the shipped
table pairs it exactly with the two price words. One inventory row
group therefore stops being blocked on evidence; it is now blocked on
the modal mount alone. No inventory row flips, because the port still
mounts no sheet.

### Fresh reads

- Full decompile of the `Itemdata_Korea.dat` loader `FUN_0052cff0` (VA
  `0x52cff0`, file `0x12cff0`):
  `ev_575d9d19e827b0a79ce6fc76d0cbed39853de577019c9b5be512c2f43733c442`.
  Its per-row reads were read as instructions too, because the
  decompiler drops the read destinations: count-1 read into record
  `+0xd` at VA `0x52d247` / file `0x12d247` (destination computed at VA
  `0x52d249` / file `0x12d249`), the two 4-byte reads into `+0x10` and
  `+0x14` at VA `0x52d25b` / file `0x12d25b` and VA `0x52d26f` /
  file `0x12d26f`.
- The add sheet's control handler `FUN_0045da70` (VA `0x45da70`) and
  the `CDShoppingBagAdd` constructor `FUN_0045d7c0` (VA `0x45d7c0`):
  `ev_74509275ba43ec679c189fc4aa00e2b806f4b2c34ddb7928b3c0fefcfa95a338`.
- The dialog base constructor `FUN_00432230` (VA `0x432230`,
  `ev_6e6fe7e1b1abb8ba0e604e5827a6b98d303835d369f097fc064e61704aea2713`)
  and its tail `FUN_004324b0` (VA `0x4324b0`,
  `ev_a0496591e6685600430db97a6c26677f182507595e6714b3f6b2885e8645a0df`).
- `CDShoppingBagAdd`'s vtable slice at `0x6465a4` (slot `0x68` at
  `0x64660c`, slot `0x58` at `0x6465fc`) and its four slot bodies:
  `ev_ac5fbe1b6be08024ae9d5d40f91da0195a4bcf2f7aab1e02e71dd56736829845`
  (the init setter `FUN_0045dba0` at VA `0x45dba0`, the show arm
  `FUN_0045d890` at VA `0x45d890`, the destructor chain
  `FUN_0045dbc0`).
- The dialog's `+0x178` setter `FUN_00433a20` (VA `0x433a20`, file
  `0x33a20`; one call site, in the modal pump) with its single caller
  `0x476330`:
  `ev_5a56bd4c6cefe0c416c5e7d2a9f0bd0d3debef75b0f5235f8b4dbc93e9b5492d`.
- The state manager `FUN_00477990` (VA `0x477990`) that builds the
  current screen object at `+0xf6c` and drains the task queue:
  `ev_d6a8ea7f6a06fe7d34d824c0f31fe08613b76533442faa558c68ec7cf9d71c23`.
  The drain helpers `FUN_00478fd0` (queue size, VA `0x478fd0`) and
  `FUN_00478df0` (extract one record by id, VA `0x478df0`) with the
  notice queue pair `FUN_00478c90`/`FUN_0047edf0`:
  `ev_fb05c8d60f706d7c3db09fe7ba483ad19fe297f3c0eeeb0c536a94804cce67ae`.
- `CStateShop`'s constructor `FUN_00497f60` (VA `0x497f60`, file
  `0x97f60`):
  `ev_db25df0fee5da70edfa64c39c52374720e87c555452d27c73704db3059dedce4`.
  Its two vtable slates, read as bytes: primary `0x6485bc`
  (`ev_72f6011878c35bcfd2ca1cc65f5d31348fcf6e841178b38465808843aa35eac8`)
  and secondary `0x6485ac`
  (`ev_fa3218f27043c6ced76605a57722218c6fd870caa65f4bc6f3abd84b1365808e`).
- The secondary slot 2 body `FUN_0048c2f0` (VA `0x48c2f0`) and slot 1
  `FUN_0048c130` (VA `0x48c130`):
  `ev_7323e65b7cd250dc6357e94e655c6414dc5879d888711725cf20750ebacc0ac1`
  and `ev_787e48dcd16741447b71cf8d8a4fbd682bdc18e2a6fd527852126376e5982f55`.
- The command push `FUN_00478d50` (VA `0x478d50`) and the screen task
  entry `FUN_0049c960` (VA `0x49c960`, primary slot `0x20`):
  `ev_17a9e6ea600cb2bce975f2fc04f1cc5426dcc2165a9e35f659cc88f76fedca2a`
  and `ev_6d206b69e014ac092c98df7ab39c13569e1c3efe13ddc7ab9b20781dc14daacc`.
- The shared cart-record helper `FUN_0053ad10` (VA `0x53ad10`) and the
  screen's generic arm `FUN_0048c360` (VA `0x48c360`):
  `ev_69e97f81ad5218f1d8c7e5a0056dcfd580bd127f4eb93eae6b06d4ff178e9f40`.
- The board painter's price arm `FUN_004a21a0` (VA `0x4a21a0`):
  `ev_8c9dfd4d88c3a368ccb70025ad823c19d58d2a2f1bd1ad7ee7479cce69ae7011`.
- Byte scans for the two displacements the chain turns on: writers of
  `+0x178` (`89 ?? 78 01 00 00`,
  `ev_10d41781b07cc2378fb5e6af943447d33c0df463b9e3d4078d6a04244f38a6f3`)
  and writers of `+0xf6c` (`89 ?? 6c 0f 00 00`,
  `ev_df5ca2f6ffb3e4cc7b99e3e3f99ebabadae8b23ca983a5cbdb0b7fa0933b838f`).
- Data walk of the installed table (`avatar.opa` slot 7148,
  `Itemdata_Korea.dat`, 740,945 B, 1,541 rows): our own parser lands
  exactly at EOF on all 1,541 rows, so this is a corroboration of the
  static read, not the source of it.

### 21. `SHOPPINGBAG_ADD_GEM/CASH/CANCEL`: what slot 8 really is

The fifth wave left two words open here: the object at dialog `+0x178`
and what its slot 2 (byte offset 8) does. Both are pinned now, and the
answer is not an opcode.

1. **The pump writes `+0x178`.** In `FUN_00476330`, right after the
   case has built or found its dialog, the pump tests the state
   manager's screen pointer at `+0xf6c` (VA `0x4776d4` / file `0x776d4`)
   and stores **`*(manager + 0xf6c) + 0x3c`**, or zero, into the dialog
   through `FUN_00433a20` at VA `0x47770b` / file `0x7770b`. So dialog
   `+0x178` is the **current screen's secondary interface**, not a shop
   helper object.
2. **That interface is `CStateShop`'s secondary vtable.** The shop
   state constructor installs two slate pointers: `0x6485bc` at `+0`
   and `0x6485ac` at `+0x3c` (VA `0x497fa3` / file `0x97fa3`). The
   second slate has exactly three entries; entry at byte offset 8 is
   `FUN_0048c2f0` (VA `0x48c2f0`).
3. **Slot 8 is a command forwarder.** `FUN_0048c2f0(command, a, b, c)`
   handles command `0xf` by pushing `{0xf, a, b, c}` onto the manager's
   task queue and command `0x12` by calling the screen's primary slot
   `0x40`. The queue is the global object at `0x762b44`: the push sets
   `ECX = [0x762b44]` at VA `0x48c31d` / file `0x8c31d` and calls
   `FUN_00478d50`, which copies a 16-byte record and grows a vector of
   0x10-byte elements. Nothing on this path touches the socket.
4. **The queue drain calls the screen's task entry.** The manager
   `FUN_00477990` extracts the first record whose first dword is `0xf`
   (`FUN_00478df0`) and calls the **current screen's primary slot
   `0x20`** with `(record[1] >> 16, record[1] & 0xffff, record[2],
   record[3])`. For `CStateShop` that slot is `FUN_0049c960`
   (VA `0x49c960`).
5. **The record's code is `0x00110018`.** The sheet's show arm
   `FUN_0045d890` stores the queued notice's first dword at dialog
   `+0x10` and then formats-controls the item from the notice text with
   `atol`. `FUN_00478c90` builds that first dword as
   `(type << 16) | (host & 0xfff)`, so the type-`0x11` notice with host
   `0x14200018` yields exactly **`0x00110018`** — the pair
   `(0x11, 0x18)` that `FUN_0049c960` branches on.
6. **The add itself is a local cart record.** `FUN_0049c960` handles
   `(0x11, 0x18)` by mode: mode `3` (cash button) and mode `2` (gem
   button) both gate on the ten-record ceiling (`FUN_0053bd70` < `0xa`,
   literal `0x648940` on the miss), set object `+0x2334 = 1`, repaint
   twice, run the kind-2 set-component walk, and then call the cart
   helper `FUN_0053ad10(0, screen+0x25b0, 0x43)` for cash and
   `(0, screen+0x25b0, 0x47)` for gem. The gem arm additionally refuses
   the add when the gem wallet `0x768b44` cannot cover the cart's gem
   sum plus the item's gem word (literal `0x64897c`). Mode `0` (cancel)
   matches neither branch and falls into `FUN_0048c360`, which returns
   at once for a mode other than `1`: **cancel adds nothing**, and the
   only closing effect is the dialog handler's own textless type-`0x64`
   notice.
7. **`FUN_0053ad10` fills both price words.** For kind 0 it looks the
   item up in the catalog and, for currency `'C'`, writes the record's
   won word `+0xc` from catalog `+0x14` and the gem word `+0x10` from
   catalog `+0x10`; for `'G'` it swaps which word lands in which slot.
   A record whose selected-currency price is zero is not added.

So the sheet's three buttons differ only in that mode word, and the
whole effect is **local**: a 0x118-byte cart record, a repaint, and a
self-click of the cart-RIGHT code. `SHOPPINGBAG_ADD_NEXT_STEP`'s
original premise — "a 5000/5001 body naming the added item" — is
refuted: this path sends nothing, so no wire body exists to capture.

### 22. The catalog `+0xd` byte is a purchase class, and the data agrees

The loader copies file row byte `+12` into catalog record `+0xd`
(one-byte read, VA `0x52d249`). The row-buy arm `0x49aa05` reads that
byte at VA `0x49ab0f` / file `0x9ab0f` and takes four branches:

| class | arm | effect |
|---|---|---|
| `3` | VA `0x49ab16` / file `0x9ab16` | format the item word with literal `0x646550`, post type `0x11` with host `0x14200018`, return (mounts the add sheet) |
| `2` | VA `0x49ad10` / file `0x9ad10` | add one kind-0 cart record with currency `0x43` (cash) |
| `1` | VA `0x49ad40` / file `0x9ad40` | add one kind-0 cart record with currency `0x47` (gem) |
| other | falls to VA `0x49ad67` / file `0x9ad67` | **no add call exists on this path** |

Before those branches the arm also copies the slot pair from
`screen+0x7c + slot*8` into `screen+0x25b0`/`+0x25b4`, refuses an empty
slot, posts a type-1 notice for item words `0x23`/`0x24` (literal
`0x648a6c`) and for `0x5bc` (literal `0x6489a0`), gates the gem wallet
(literal `0x64897c`) and the ten-record ceiling (literal `0x648940`).
The class-3 return sits **above** the wallet gate (VA `0x49ab72` /
file `0x9ab72`) and the ceiling (VA `0x49ab9a` / file `0x9ab9a`), so a
full cart still opens the sheet; only a class-1/2 pick is capped.
The sheet reads the item from the same `+0x25b0` word, so a sheet add
and a direct add stage the same record.

*Recorded defect, not copied:* for a class the table never uses, and
for class `0`, the arm reaches the add-result test at VA `0x49ad67`
with the result word never written (only the class 1/2 arms set it at
VA `0x49ad31` and VA `0x49ad61`). The original therefore reads an
unwritten stack word and either posts the failure literal `0x64890c`
or repaints and self-clicks the cart pager. No add happens either way,
because both add calls sit inside the class 1/2 arms. Our port adds
nothing for class `0` and copies neither undefined outcome.

**The shipped table confirms the class against the prices.** Over all
1,541 rows of `Itemdata_Korea.dat` (740,945 B, `avatar.opa` slot 7148),
exactly one price word is set for a single-currency class and both (or
neither) otherwise:

| class | rows | gem word `+0x10` (file `+13`) | won word `+0x14` (file `+17`) |
|---|---:|---|---|
| `0` | 94 | `0` | `0` |
| `1` | 351 | nonzero | `0` |
| `2` | 58 | `0` | nonzero |
| `3` | 1,038 | nonzero | nonzero |

That is why the add sheet exists: only a class-3 row has two prices to
choose between. It is also the pin that names the two price words —
`+0x10` is the **gem** word and `+0x14` the **won** word, which
`FUN_0053ad10`'s currency arms and the board painter `FUN_004a21a0`
(grid face: `0x1440005c+slot` from `+0x10`, `0x14400054+slot` from
`+0x14`) agree on.

*Contradiction recorded, not resolved:* our `ShopGood::price` carries
file row `+13`, i.e. the catalog's **gem** word, while
`paint_shop_board` inks it into the `ITEMWON` cell (the won word's
cell). That inversion is ticket #395's; this wave names both words and
leaves the ink where it is, so no guard moves.

### What the eighth wave changes for the port

`crates/o2jam-file`: `ItemPurchaseKind` with
`AvatarItemRow::purchase_kind()`, `gem_price_word()` and
`won_price_word()`, each pinned to its file offset and loader VA.
`crates/o2jam-shell`: `ShopGood` carries the class and both record
words; `ShopChromeNotice::AddSheet(item)` is the type-`0x11` /
host-`0x14200018` notice; `ShopState::toggle_row` stages the record the
class allows (class 3 posts the notice and adds nothing, class 0 adds
nothing); `CartRecord::from_good` takes the currency and both words
from the class when the good is staged.

| group | pinned this wave | still missing |
|---|---|---|
| `SHOPPINGBAG_ADD_*` | the whole chain from the button to the cart record: pump `+0x178`, screen secondary slot 8, task `0xf`, screen slot `0x20`, both modes, cancel, and that it sends nothing; the record's two price words | the modal mount and its click routing (a feature, not evidence) |
| `ITEMBUY1..8` / catalog | the purchase class `+0xd`, its four arms, and the class↔price pairing over all 1,541 shipped rows | the class-0/unknown failure notice (undefined in the original) and the gem-wallet gate, which our pick still defers to checkout |

Guards: `tier3_live_itemshop_row_pick_stages_the_class_currency_from_boot`
(T3, boot), `row_pick_stages_the_cart_record_the_catalog_class_allows`
(T1 seam, with the class-3 mount reason stated) and
`installed_purchase_kinds_pair_with_exactly_one_price_word` (data-gated
on the shipped table). Each was proven red with `scripts/mutate.sh`:
currency `Gem`→`Won` on the gem-only arm, the class-0 refusal removed,
the class-3 notice replaced by a record add, and the class byte map
`1`→cash-only.

## Ninth wave: the modal pump's case table, and the add sheet mounts

Target and address rule stay the same: 7.55 hash `83a04541…72c823b`,
REA 6.10.1 with Ghidra 12.2, `VA = file offset + 0x400000`. No
decompiled text is copied below; each statement describes a freshly
read table, field or arm in our own words, and the instruction-level
statements are a walk of the bytes at the addresses given.

This wave closes the eighth wave's last blocker. The mount trigger is
**the notice itself**: a queued type-`0x11` notice is what the modal
pump turns into `CDShoppingBagAdd`, and the three buttons are the only
thing that closes it. Nothing else raises the sheet, and nothing on the
sheet's path touches the socket.

### Fresh reads

- The modal pump `FUN_00476330` (VA `0x476330`, file `0x76330`, body
  `0x476330..0x4778b0`, 242 basic blocks, 5,505 B):
  `ev_9264052a8ecedc72184bd8cef9643d69e5de0ed7799935727cff36eba945320e`
  (procedure assembly walk), `ev_1899c00f1b29caee0e98a7788d4fa5e088838cf5d3294a3c5cd3aa809693e890`
  (entry, extents, locals).
- The dispatch bytes at VA `0x4766c1`–`0x476704` (the current-code
  compare, the type extraction, the `−1` and its `0x63` bound, the case
  map read and the 4-byte case jump):
  `ev_7ba785f24d447aa99f4321c23e33163ca8a2ba703e8bbe892e6218862274fc6f`.
- The 100-byte case map at VA `0x477928` (file `0x77928`) and the
  29-entry 4-byte case table at VA `0x4778b4` (file `0x778b4`):
  `ev_08427f7b400ad277d9586d7050843dcccb268a73e36e0901a035d824f2f0058a`,
  `ev_ee51fc4d7380e20be06273aaf3c2777198ed1b3be2f94dccd695681d71953287`.
  The one reference that loads the case map is at VA `0x4766fd`
  (`ev_e1bdd623a765e892fe1cc4eb6de9410b86619af72cef66784d3e19016ec7220a`,
  the only match of the map's 4-byte address immediate in
  `0x460000..0x479000`).
- The type-`0x11` case block at VA `0x476d5c`–`0x476de3` (the `new`
  size, the constructor call at VA `0x476d8e`, the text-buffer push and
  the jump into the shared tail):
  `ev_6f0dac4a91a5d0591d3294e609941eb9d7d972d0e204868dfea3fa3353fa0a5e`.
- The sheet's constructor `FUN_0045d7c0` (VA `0x45d7c0`), its show arm
  `FUN_0045d890` (VA `0x45d890`) and its control handler `FUN_0045da70`
  (VA `0x45da70`): `ev_ce0df505d9bce22934c9262017f59ae37c7df6f2c8392c7791cbb3576b47e203`.
- The screen task entry `FUN_0049c960` (VA `0x49c960`, the
  `(0x11, 0x18)` arm), the cart-record helper `FUN_0053ad10`
  (VA `0x53ad10`) and the command forwarder `FUN_0048c2f0`
  (VA `0x48c2f0`): `ev_13d4a69d2ede31c45002cb4600194318472cdd5416fb22355c891a0bde900558`.
- The `.bnd` control rects for the seven declared ids, resolved from
  the installed Interface archive through the control-list ordinal
  pairing (`o2jam-dump rect`): gem `(41,207,127,38)`, cash
  `(171,207,127,38)`, cancel `(107,265,123,32)`).

### 23. The mount trigger: a queued notice, and how the pump picks a case

The pump walks the modal notice queue on the state manager, builds one
dialog per distinct queued code, and pops it on a close code. The whole
trigger chain is:

1. **The queue.** The queue object at `manager + 0x168` holds
   0x110-byte records; its element count is `(end - begin) / 0x110`
   (VA `0x4763bc`–`0x476412` for the walk's own count, and the same
   division at VA `0x4764c7`–`0x4764e1`). A record's first dword is
   `(type << 16) | (host & 0xfff)`.
2. **The close codes are consumed by the walk, not by the switch.** For
   each record the walk reads `code >> 16` and compares it with `0x64`
   (VA `0x47648e`–`0x476497`). A type-`0x64` record that is **not** the
   last queued one is erased and one dialog is popped (VA `0x4764fc`:
   fetch, erase, pop the top of `manager + 0xf70`, destroy it, clear
   dialog `+0x178`); a type-`0x64` record that **is** the last one is
   copied out to the walk's record buffer (VA `0x4764e7`–`0x4764f6`,
   then VA `0x476648`).
3. **One dialog per distinct code.** After the walk the pump compares
   the copied record's code with the mounted dialog's own code at
   `manager + 0x178` (VA `0x4766a2`–`0x4766ae`); equal means "already
   showing this" and the pump returns. A different code is stored at
   `+0x178` first, **before** any case body runs (VA `0x4766ba`–`0x4766c0`).
4. **The case is a two-step table.** The type word `(code >> 16)` is
   decremented by one (VA `0x4766cc`–`0x4766e1`) and bounded by `0x63`
   (VA `0x4766e7`); the bound failing jumps straight past every case.
   The bounded index is a **byte** into the 100-entry map at
   `0x477928`, whose value is the case number (VA `0x4766f4`–`0x476701`),
   and the case number indexes the 4-byte table at `0x4778b4`.
5. **The map's shape** (our own decode of the 100 bytes): type `t` maps
   to case `t` for `t = 1..=26`, to case **28** (the shared default) for
   `t = 27..=99`, and to case **27** for `t = 0x64`. Case 27 is
   therefore not dead code: it is the close case, reachable only by the
   notice type `0x64`.

The case numbers **do not** follow address order (case 16 sits at
`0x476d5c`, case 17 at `0x476bc7`), so the table is the only source of
truth for which body a notice type runs. Our own decode of the 29
entries:

| case | body | case | body |
|---:|---|---:|---|
| 0 | `0x476de3` | 15 | `0x476cd5` |
| 1 | `0x476e6a` | 16 | `0x476d5c` |
| 2 | `0x476ef1` | 17 | `0x476bc7` |
| 3 | `0x476f78` | 18 | `0x476b40` |
| 4 | `0x476fff` | 19 | `0x476ab9` |
| 5 | `0x47706c` | 20 | `0x476a32` |
| 6 | `0x4771cd` | 21 | `0x4769ab` |
| 7 | `0x477146` | 22 | `0x476924` |
| 8 | `0x47723a` | 23 | `0x47689d` |
| 9 | `0x4772c1` | 24 | `0x476816` |
| 10 | `0x477348` | 25 | `0x47678f` |
| 11 | `0x4773b5` | 26 | `0x476708` |
| 12 | `0x477422` | 27 | `0x47748f` (close) |
| 13 | `0x476c4e` | 28 | `0x4767c1` (default) |
| 14 | `0x4770d9` | | |

**Type `0x11` lands on case 16.** The case body allocates `0x184` bytes
(VA `0x476d65`), calls the `CDShoppingBagAdd` constructor at VA
`0x476d8e` (VA `0x476d88`–`0x476ddc` in the block read), calls the
dialog's virtual slot `+0x68` with the notice's text buffer, and jumps
into the shared mount tail at `0x4776c1`. The constructor
`FUN_0045d7c0` itself only calls the dialog base constructor and
installs two vtable pointers: the class's own at object `+0` and again
at `+0x3c` (the dialog's second interface).

**The shared tail is the mount.** For a freshly built dialog it:

1. stores the current screen's secondary interface, `*(manager + 0xf6c)
   + 0x3c` or zero, at dialog `+0x178` through `FUN_00433a20`
   (VA `0x4776ce`–`0x47770b`) — the eighth wave's pin, re-read here;
2. copies the queued 0x110-byte record to the stack and calls the
   dialog's virtual slot `+0x58` with it (VA `0x477710`–`0x477736`);
   that slot is the show arm `FUN_0045d890` (vtable `0x6465a4` slot
   `0x58` at `0x6465fc`);
3. on a **zero** return destroys the dialog and clears `+0x178`
   (VA `0x47773c`–`0x47778c`); on a **nonzero** return calls
   `FUN_00433ab0` with the tail's spare word (VA `0x477798`–`0x4777a5`);
4. pushes the dialog onto the dialog stack at `manager + 0xf70`
   (VA `0x4777aa`–`0x4777bd`).

**The show arm reads the item out of the notice text.**
`FUN_0045d890` first calls the dialog's virtual slot `+0x20`, which is
`FUN_0045d850` (vtable `0x6465a4` slot `0x20` at `0x6465a4 + 0x20`);
only a nonzero return continues. It then stores the record's code at
dialog `+0x10`, plays cue `0x304` through `FUN_005426d0`, calls
`FUN_00543e20`, registers the input pair with `FUN_00409c30(1, 0)`,
reads the item id from the stored text with `atol`, resolves the
catalog row with `FUN_0052dba0`, and inks the three text cells: the
name control `0x82400005` from row `+0x1c`, `0x82400006` from the gem
word `+0x10`, `0x82400007` from the won word `+0x14`.

**A second class-3 pick does not restack the sheet.** Two type-`0x11`
notices carry the same code `0x00110018`, so the step-3 compare holds
and the pump returns without building anything. The mounted sheet keeps
showing the first item until something closes it.

**Unmount is the notice type `0x64`.** Type `0x64` maps to case 27
(our decode above), whose body drops one record from the queue at
`manager + 0x168`, pops the top dialog from `manager + 0xf70` and calls
its virtual slot `+4` (the destructor), then re-points `+0x178` at the
new head record's code or clears it (VA `0x47748f`–`0x4776b7`). The same
type is what the walk's step 2 consumes for a record that is not last,
so the two paths agree: one type-`0x64` notice closes exactly one
sheet.

### 24. The three buttons inside the screen task entry

The handler `FUN_0045da70` is the eighth wave's pin and stays unchanged:
each of the three button codes posts a textless type-`0x64` notice and
then calls the screen's secondary slot at byte offset 8 with
`(0xf, dialog code, mode, 0)` where the mode is `2` (gem), `3` (cash)
and `0` (cancel). The forwarder `FUN_0048c2f0` pushes that as a
`{0xf, a, b, c}` record and sends nothing. The drain calls the screen's
primary slot `0x20` with `(a >> 16, a & 0xffff, b, c)`, which is
`FUN_0049c960` for `CStateShop`.

A fresh read of that function's `(0x11, 0x18)` arm, in its own order:

| step | cash (mode `3`) | gem (mode `2`) |
|---|---|---|
| 1 | — | resolve the row (`FUN_0052dba0`) and compare the gem wallet `DAT_00768b44` with the cart's gem sum (`FUN_0053c030`) plus the row's gem word `+0x10`; a shortfall posts `FUN_00478c90(1, 0x11, 0x64897c, 0)` and the arm ends |
| 2 | kind-0 record count `FUN_0053bd70() < 0xa`; at the cap formats `0x648940` with `10` and posts `FUN_00478c90(1, 0x11, text, 0)` | same cap, same literal, same notice |
| 3 | object `+0x8cd = 1` (the cart face), then two repaints `FUN_0049fa10` / `FUN_004a1010` | same |
| 4 | if the cart holds a kind-2 set (`FUN_0053bf30`), walk its records and refuse silently when the picked item is one of the set's components (`+4 + i*4`, count byte `+0x42`) | same |
| 5 | `FUN_0053ad10(0, item, 'C')`; a zero return posts `FUN_00478c90(1, 0, 0x64890c, 0)` and repaints, a nonzero return repaints and self-clicks `0x14200073` (cart RIGHT) | `FUN_0053ad10(0, item, 'G')`, same two outcomes |

Any other mode — cancel (`0`) included — matches neither branch, so the
arm only reaches the generic queue call `FUN_0048c360` at its end,
which returns at once for a mode other than `1`: **cancel adds
nothing**.

The item the arm adds is the screen's staged word at `+0x25b0` (dword
index `0x96c`), the same word the row-buy arm copies its slot pair
into. So a sheet add and a direct row add stage the same record.

`FUN_0053ad10`'s kind-0 arm fills the 0x118-byte record from the
catalog row and appends it: kind `0`, item id, currency byte (the
`'C'`/`'G'` argument), won word `+0xc` from row `+0x14`, gem word
`+0x10` from row `+0x10`, name from row `+0x1c`; then `FUN_0053dff0`
appends and `FUN_0053c050` resums. **Both price words are copied
whatever the currency is**; the currency byte decides which one the
totals sum.

*Contradiction recorded, not resolved:* the eighth wave wrote that "a
record whose selected-currency price is zero is not added". This read
finds that zero test only in the helper's **kind-1** arm (the
discount-price branch, `local_134 == 0 && 'C'` / `local_130 == 0 &&
'G'`). The kind-0 arm has no zero test; it refuses only when the
catalog row is missing. Our port keeps the eighth wave's behaviour for
hand-built kind-1 records and follows the kind-0 arm for catalog rows.

**Still missing after this wave:** the ceiling and gem-wallet notices
are posted to a message queue our port models only as `chrome_notice`,
and the gem-wallet gate itself is still deferred to checkout (the same
recorded gap the class-1 pick carries, `+0x768b44` being unread by our
wallet model). The set-component refusal is ported.

### What the ninth wave changes for the port

`crates/o2jam-shell`: a `sheet_controls::shopping_bag_add` module
(button codes, the mode word each button forwards, the press resolver
over the staged `Dialog_Shopping_Add.bnd` rects, the three text cell
ids), `ShopState::pump_add_sheet` (mount on a distinct staged notice
code), `ShopState::press_add_sheet` (unmount, then the mode's record),
the cart record's currency as an add-time field
(`ShopCartEntry`/`CartRecord::from_good_in`), and a paint arm that
shows the sheet's figures plus the three text cells.
`crates/recomp2jam`: the modal pump seam on the session's per-frame poll
(`OnlineSession::paint` → `poll_wire` → `pump_shop_add_sheet`), so the
mount has a live caller chain from boot.

| group | pinned this wave | still missing |
|---|---|---|
| `SHOPPINGBAG_ADD_GEM/CASH/CANCEL` | the mount trigger (a queued type-`0x11` notice → case 16 → constructor → show arm), the remount rule (equal code does not restack), the unmount (type `0x64` → case 27), each mode's gate order and its local record, and that the whole path sends nothing | the ceiling/gem-wallet notice ink (message-queue model), and the gem-wallet gate itself (deferred to checkout, recorded) |

Guards: `tier3_live_itemshop_class3_row_pick_mounts_the_add_sheet_from_boot`,
`tier3_live_itemshop_add_sheet_gem_button_adds_a_gem_record_from_boot`,
`tier3_live_itemshop_add_sheet_cash_button_adds_a_won_record_from_boot`,
`tier3_live_itemshop_add_sheet_cancel_adds_nothing_from_boot`, plus the
seam guard `add_sheet_buttons_forward_their_pinned_modes_and_cancel_adds_nothing`
and the pump guard `add_sheet_mounts_once_per_notice_code_and_closes_on_the_next_press`.

## Tenth wave (stopped-state): all four SetItem cards are live — the EX1/EX2 basis is refuted

Target and address rule stay the same: 7.55 hash `83a04541…72c823b`,
REA 6.10.1 with Ghidra 12.2, `VA = file offset + 0x400000`. No
decompiled text is copied below. This wave spends the sixth wave's
"next step: model `+0x16c`" and **refutes** the sixth wave's claim that
the entry face carries controls for card slots 2 and 3 only.

### What went wrong in the sixth wave

The sixth wave's `shop3` pack held the right memory: its 164-slot control
vector, at `0x2b32ae8`, reads `05710540 057105d0 05710660 057106f0`, so
control objects for EX1 (`0x1401d088`) and EX2 (`0x1401d089`) were there.
Its read loop dumped `x/32x` for only some of the pointers and its parser
assumed a whole dump on one line, so the two objects were never read and
the code scan could not see them. "No control for EX1/EX2" was a read
artefact.

### The read (pack `~/scratch/rig-stopped-state-2/room/shop-b`, 2026-12-06)

One Wine boot under `winedbg`, one `Ctrl-C` at the shop entry face, all
reads queued while stopped, the debuggee killed by PID before `quit`
(`docs/rig-runbook.md` § Stopped-state reads). Class identity is RTTI:
state vtable `0x6485bc` → `.?AVCStateShop@@`; block record index 2
(container `0x14000000`, 164 entries at `0x2df9e80`); control vector
`0x2b2eaa0..0x2b2ed30`, 164 slots, every slot non-null.

Block entry codes 126..129 are `0x1401D088`, `0x1401D089`, `0x1401D08A`
and `0x1401D08B` — the whole run is staged — and each slot holds a
`CCBtnSetItem` control (vtable `0x64c688`):

| slot | code | control | `+0x6c` | `+0x70` | `+0x74` | `+0x20` | `+0x24` | `+0x30` |
|---|---|---|---:|---:|---:|---:|---:|---:|
| 126 | `0x1401d088` EX1 | `0x57104b8` | 1 | 0 | `0x605` (1541) | 1 | 1 | 1 |
| 127 | `0x1401d089` EX2 | `0x5710548` | 1 | 0 | `0x604` (1540) | 1 | 1 | 1 |
| 128 | `0x1401d08a` EX3 | `0x57105d8` | 1 | 0 | `0x603` (1539) | 1 | 1 | 1 |
| 129 | `0x1401d08b` EX4 | `0x5710668` | 1 | 0 | `0x601` (1537) | 1 | 1 | 1 |

The card table `+0x148` holds `[1541, 0, 1540, 0, 1539, 0, 1537, 0]` and
the featured count `+0x16c` is **0**, so the writer's `4 - featured` loop
filled all four slots. Every card is clickable (`+0x24 = 1`,
`+0x30 = 1`) and every card's mode word is `0`.

### What this changes

- `EX1` and `EX2` (`0x1401d088`, `0x1401d089`) move `NONE` → `LIVE` on
  one tier-3 from-boot guard each. The press reaches the exe's arm
  exactly as the later two do, and ends at the mode-0 epilogue
  (`0x49bfc0`) with no store, notice, send or repaint.
- The `SHOP_SETITEM_CARD_FIRST_LIVE_SLOT` gate is deleted: our press set
  is now the exe's whole code run. The tier-0 pin becomes
  `item_shop_setitem_cards_map_all_four_staged_slots_and_no_other`.
- The featured-count modelling question is closed for this face: the
  count was `0`, not `2`, so no slot was ever skipped for being featured.

### Red proofs

Both legs were green with no `SKIP` line via `scripts/t.sh <full path>`
(1 passed each) before the mutations. Each mutation ran from a clean tree
with `scripts/mutate.sh`; each `--from` occurred exactly once, each `--to`
compiled, and both failures are runtime assertion panics. The script
restored the source and rebuilt after each run.

| guard | mutation (file, `--from` → `--to`) | exact assertion line |
|---|---|---|
| `item_shop_setitem_cards_map_all_four_staged_slots_and_no_other` (tier 0) | `crates/o2jam-shell/src/screens/side.rs`: `ShopAction::SetItemCard(slot)` → `ShopAction::SetItemCard(slot + 1)` | `panicked ... side.rs:12400:9: assertion left == right failed: the run adds every card slot the live state built`; `left: [Some(SetItemCard(1)), Some(SetItemCard(2)), Some(SetItemCard(3)), Some(SetItemCard(4))] / right: [Some(SetItemCard(0)), Some(SetItemCard(1)), Some(SetItemCard(2)), Some(SetItemCard(3))]`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_setitem_ex1_press_is_silent_from_boot` | `crates/o2jam-shell/src/screens/game/shop.rs`: the `SetItemCard` arm body `false` → `self.remove_cart_row(0);` + `false` | `panicked ... live_itemshop_input_legs.rs:1139:9: assertion left == right failed: the staged card 0x1401d088 is pressed at its mode-0 default path, which stores nothing`; `left: cart: [1540], money: 4500 … / right: cart: [1541, 1540], money: 9000 …`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_setitem_ex2_press_is_silent_from_boot` | `crates/o2jam-shell/src/screens/side.rs`: `SetItemCard(slot)` → `SetItemCard(slot.saturating_sub(1))` | `panicked ... live_itemshop_input_legs.rs:888:32: no staged point of 0x1401d089 answers SetItemCard(1)`; `MUTATION RED`, exit 101 |
| `staging::staging_tests::live_shop_bnd_stages_the_audit_visible_row_and_price_origin` (its closed-board assertion had to move with the port) | `crates/o2jam-shell/src/screens/side.rs`: `(slot < SHOP_SETITEM_CARDS)` → `(slot < SHOP_SETITEM_CARDS && slot > 0)` | `panicked ... staging/tests.rs:415:5: assertion left == right failed: the raw BND center falls through the hidden filters to the first carried card`; `left: None / right: Some(SetItemCard(0))`; `MUTATION RED`, exit 101 |

That staging guard's closed-board point `(260,195)` sits on the first card
column and asserted `None` while the gate existed. It now asserts
`Some(SetItemCard(0))`, which is what the measured control implies. A
first attempt to prove it with the ext-menu rule (`shop_extmenu_kept`'s
`return open` → `return true`) came back `MUTATION NOT RED`: a hidden tab
at that point has no action of its own, so the walk falls through to the
card either way. The assertion therefore pins the card's presence, not the
tab rule, and the mutation above is the one coupled to it. Recorded, not
smoothed over.

The `EX2` mutation keeps the press inside the card faces but moves it to
the neighbouring slot, so that leg proves the card-to-slot identity and
not merely that some card press stays silent.

### What stays OPEN (tenth wave)

- The writer of the `+0x70` mode word, unchanged: no face that raises the
  word to `1` or `2` is pinned, so both mode-1 arms and both mode-2
  sub-branches still cannot be pressed. The entry face measured `0` on
  all four cards.
- The exe's card **data** rule for a face with a nonzero `+0x16c` is now
  the only staging half left: this face measured `0`, so a face that
  hides the first `featured` slots is unobserved. Next step: one stop at
  a face whose featured strip is populated.
- Seam note, recorded: our port models the card press as a named no-op
  arm (`false`) and does not read a `+0x6c` data word, because our
  staging keeps no control-object flags. The exe's early exit for an
  empty card is therefore not reproduced as a separate branch; the
  observable (nothing changes) is identical, and the mapping is pinned
  instead.

## Eleventh wave: the scroll faces — thumb `0x1420004a` and track `0x1420004b`

Wave 86 left both faces `NONE` on one reason: no guard pressed them. This
wave adds that guard and re-reads the pump it answers to, because the
ported answer is a page step and the pump is a drag.

Same pin as the tenth wave: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`;
VA = file offset + `0x400000`.

### What the `.bnd` stages (measured from the live mount, not assumed)

The mounted Item Shop board carries all three scroll rects. Read through
`ScreenGame::staged_side_placements` after the from-boot press that
mounts the side:

| code | control | staged rect | frame |
|---|---|---|---|
| `0x14022047` | `IDC_SCROLL_SSHOP_ITEM` | `(221, 374, 545, 18)` | absolute canvas |
| `0x1420004A` | `SITEMBAR` (thumb) | `(239, 374, 63, 18)` | absolute canvas, inside the strip |
| `0x1420004B` | `SITEMRANGE` (track) | `(19, 0, 509, 18)` | **relative to the strip** |

The track child is the one staging that is not on the canvas: its 19 px
left inset is the LEFT arrow (18 px) plus one border, and
`19 + 509 + 18 = 546` against the strip's 545 px width. So the track
child's own rect cannot be pressed as it stands; the leg adds the strip
origin, and the two bare-track points it presses (a quarter and three
quarters of the child's width) land inside the strip and outside the
thumb. Both facts are asserted, so a staging change fails the leg loudly
instead of pressing a different face.

### The press pump, re-read in our own words

`FUN_0050e8d0` (VA `0x50e8d0`, file `0x10e8d0`;
ev_67c8b95d586d7e07f03f906dc209442de3bf649aecd16bca7791d32bf2bb5b9f) is
the composite's message loop. For each queued message it reads the
message id from the queue record and switches:

- **Left button down.** When the held word `+0xc4` is not already 1, it
  tests four rects in this order: the track (`+0xa8`, far corner
  `+0xb0`/`+0xb4`), the thumb (`+0x98`, far corner `+0xa0`/`+0xa4`), the
  left arrow (`+0x78`) and the right arrow (`+0x88`).
  - Track hit: set held `+0xc4 = 1`, call the helper at VA `0x547cd0`
    (it stores its argument into its **own** object's `+0x64`, so what it
    touches is not pinned from this read), then forward a cursor
    position of `(x + 1, y)` to the children (`FUN_00548940`, VA
    `0x548940`: it stores the point at `+0x70`/`+0x74` and walks the
    child vector at `+0x40`). No value change, no notify.
  - Thumb hit: set held `+0xc4 = 1` and call the same helper. No value
    change, no notify.
  - Left arrow hit: load the pressed word `+0x18` from the first of the
    two dwords the pointer at `+0x50` addresses, refresh, and step by
    `-1` (`FUN_0050ebf0`, VA `0x50ebf0`).
  - Right arrow hit: load `+0x18` from the second of those dwords, at
    `+0x54`, refresh, and step by `+1`.

  The helper set behind those branches is the second read of this wave,
  ev_cda2fc973aed0cc292cffcab8fc3cb65a3631b69e375f2d123bb8032f432c529
  (VA `0x548940`, `0x50ebf0`, `0x50ed00`, `0x50ec20`, `0x5f7260`,
  `0x547cd0`).
- **Left button up.** When the held word was set, the pump clears it to
  zero and calls the same helper with zero. No value change, no notify,
  so a click that never moved changes nothing.
- Two further cases only tidy state: one clears the pressed word `+0x18`
  and refreshes when it is set, the other calls one virtual method
  (a repaint) and touches no value.

Three consequences, and they are the whole point of this section:

1. **The press itself never steps a page.** The only branch that moves
   the value by a step is the arrow pair, and that branch tests rects the
   strip press never enters. A thumb press and a track press both only
   set the held word, so a click with no motion between press and release
   changes nothing at all.
2. **The track test comes first, and the thumb lies inside it.**
   `FUN_0050ee50` (VA `0x50ee50`, ev_67c8b95d…) rebuilds the thumb rect
   (`+0x98`) at the track origin (`+0xa8`/`+0xac`) with one coordinate
   replaced by the value converted to pixels (`FUN_005f7260`, rounding
   the value double to an int), keeping the thumb's size: the y word on
   the vertical style `+0x64 == 1`, the x word otherwise. The thumb
   therefore always sits inside the track's span, so a press on the thumb
   stops at the track branch. The exe does not separate a thumb press
   from a track press at the pump; the track branch just adds the child
   move forward.
3. **The value moves on motion, not on the press.** The tick
   `FUN_0050e7c0` (VA `0x50e7c0`, same evidence batch) returns early
   unless `+0xc4` is set, takes the cursor, rejects it outside
   `+0xa8`/`+0xb0` (horizontal; `+0xac`/`+0xb4` vertical), turns it into
   `cursor - origin` clamped to `0..+0xb0`, and hands it to the setter
   chain `FUN_0050ed00` (VA `0x50ed00`) / `FUN_0050ec20` (VA `0x50ec20`),
   which clamp the new value to `0..+0xbc - +0xc0` (the same evidence
   batch as the helpers above) and notify the parent
   (`0x14022047`) with the value change: word `0x13` forward, word `0x14`
   backward. The shop's two arms spend that as `2 * delta` on the row
   offset `+0x78`, as `docs/shop.md` already pins.

So the exe's model is: **a strip press starts a drag, motion moves the
thumb to the cursor and reports a delta, and the shop turns the delta into
a row offset.** There is no half-strip page step anywhere in the pump, and
`FUN_00499760` (VA `0x499760`, file `0x99760`;
ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb)
confirms the other half of the picture: its code switch carries no case
for `0x1420004A` or `0x1420004B`, so a press that reached the dispatcher
with either code would take the shared epilogue and do nothing.

### What we port, and the OPEN tail

The shell answers a press inside the staged strip under `SHOP_SCROLL_CODE`
(`crates/o2jam-shell/src/screens/side.rs` `shop_action_at_on_board`): left
half `ItemPrev`, right half `ItemNext`. That is what the new leg guards.
It is **not** what the exe does, and the difference is recorded here
rather than ported in this lane:

- A track press away from the thumb: exe starts a drag and reports
  nothing until the cursor moves; we step one page. With motion the exe
  offset would move by `2 * delta` rows, an arbitrary row offset, where
  we move a whole page of eight rows.
- A thumb press: exe takes the track branch (the thumb is inside the
  track) and starts the same drag; we step one page left. The exe does not
  distinguish the two faces, and we do not either, but neither of us
  matches the other's arithmetic.
- The drag itself (`+0xc4` held word, the cursor tick, the delta notify)
  has no port.

Next evidence step for the tail: one stopped-state read of the held word
`+0xc4`, the value `+0xb8` and the row offset `+0x78` around one staged
strip press with one recorded mouse move, so the delta the shop spends is
named rather than assumed. Until then `docs/shop.md` keeps the `delta = 4`
assumption OPEN.

### Port and guard map (eleventh wave)

| item | change |
|---|---|
| `SHOP_SCROLL_THUMB_CODE` / `SHOP_SCROLL_TRACK_CODE` | new `crates/o2jam-shell/src/screens/side.rs` constants naming the two `.bnd` faces; they carry no dispatch arm, which is the exe's shape too |
| `tier3_live_itemshop_scroll_thumb_and_track_press_step_the_goods_from_boot` | the one from-boot leg: it boots through `connect::connect_and_login_with_transport`, enters the shop through the staged Room ITEMSHOP tab, reads all three staged rects, presses the track's two quarters and the thumb's centre, and asserts each step, the goods vector, the repaint and no wire frame |

Live caller chain: `main.rs::run_play` ->
`connect::connect_and_login_with_transport` -> `assemble_online_session` ->
`boot_live_leg_with_art` -> `GameLoop::ingest_snapshot` (Room ITEMSHOP) ->
`visit_side(Shop)` -> `GameLoop::ingest_snapshot` (thumb, track) ->
`ScreenGame::click_shop` -> `shop_action_at_on_board` ->
`ShopAction::ItemPrev` / `ItemNext` -> `ShopState::apply_action` ->
`ScreenGame::paint_side` -> `paint_shop_board`.

### Red proofs (eleventh wave, run with installed data)

The leg ran green with no `SKIP` line through `scripts/t.sh <full path>`
(1 passed) before either mutation. Both mutations ran from a clean tree
with `scripts/mutate.sh`; each `--from` occurred once, each `--to`
compiled, both failures are runtime assertion panics, and the script
restored the source and rebuilt after each run.

| mutation (file, `--from` -> `--to`) | exact assertion line |
|---|---|
| `crates/o2jam-shell/src/screens/side.rs`: `Some(if x < midpoint {` -> `Some(if x >= midpoint {` | `panicked ... live_itemshop_input_legs.rs:1897:9: assertion left == right failed: the right half of the staged track steps the goods forward`; `left: 0 / right: 1`; `MUTATION RED`, exit 101 |
| `crates/o2jam-shell/src/screens/side.rs`: `placed.code == SHOP_SCROLL_CODE &&` -> `placed.code == SHOP_SCROLL_LEFT_CODE &&` (the strip fallback finds no control) | the same assertion, `left: 0 / right: 1`; `MUTATION RED`, exit 101 |

Recorded, not smoothed over: a red proof that fails **only** on the thumb
press is not available at this port shape. Both faces ride the one strip
fallback, so any defect in that fallback kills the track press first and
the track assertion is the one that fires. The half-flip mutation is the
one that pins the half semantics that make the thumb press a step back,
and the leg's last assertion pins the thumb face as the backward half
(a second press at page one clamps instead of stepping forward).

## Twelfth wave: the drag itself — the held word, the tick and the two arms

The eleventh wave read the pump, named the model, and left the port as a
half-strip page step with the drag OPEN. This wave ports the drag and the
arithmetic the shop spends it on, so the strip press no longer steps a
page. Same pin: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`;
VA = file offset + `0x400000`. Everything below describes freshly read
arms in our own words; no decompiled text is copied.

### 19. The composite's five words, read in one batch

Batch `ev_06b3a3c176d7db9345dc5de6c98da26617386a84f591a0cf9e70f0fffbed984e`
covers the pump, the tick, both setters, the notifier and the arrow step
helper (`FUN_0050e8d0`, `FUN_0050e7c0`, `FUN_0050ed00`,
`FUN_0050ec20`, `FUN_0050ee50`, `FUN_0050ebf0`, `FUN_00547cd0`).

- The pump (`0x50e8d0`) tests the track rect before the thumb and both
  before the two arrow rects; the track branch sets the held word
  `+0xc4 = 1`, calls a child helper and forwards the cursor point as
  `(x + 1, y)`. The release branch clears `+0xc4` and does nothing else.
  The only branches that move the value are the two arrow branches, and
  the strip press never reaches them.
- The tick (`0x50e7c0`) returns unless `+0xc4` is set, reads the cursor
  through `FUN_005488f0`, and tests **one coordinate** of it: the y word
  on the vertical style `+0x64 == 1`, the x word otherwise. Outside
  `+0xa8`..`+0xb0` (or `+0xac`..`+0xb4`) it returns without touching the
  value; inside, the value is `cursor - origin` clamped to `0..far`, then
  handed to the absolute setter. The other coordinate is never read.
- The absolute setter (`0x50ed00`, and `0x50edb0`, which it shares its
  body with) stores the truncated argument, then clamps: a value whose
  sum with `+0xc0` passes `+0xbc` stores `+0xbc - +0xc0`, and a negative
  store becomes zero. It then notifies with `new - old`.
- The relative setter (`0x50ec20`) does nothing to the value when the
  argument's magnitude is below the step double `+0xc8`, and otherwise
  adds the truncated argument under the same two clamps. It notifies with
  the same difference.
- The notifier (`0x50ee50`) rebuilds the thumb rect from the value and
  then, only when its notify flag is set, calls the parent's interface
  with word `0x13` and the delta for a positive change, word `0x14` for a
  negative one. A zero change posts nothing at all.

### 20. What the range words are, and where they come from

The create method `FUN_0050e320` (VA `0x50e320`, file `0x10e320`,
`ev_196e497e3fffbc7271198269ac27310bc124b60d76d28ffc896d42a66b634bf6`)
parses the ControlList comment with a three-field scan: the style token,
then two integers stored into `+0xc0` and `+0xbc`. The shipped comment for
`IDC_SCROLL_SSHOP_ITEM` reads `"O2_SBS_HORZ 4 20"`, so the composite
starts with span `+0xc0 = 4` and maximum `+0xbc = 20`, and stores style
`2` (`O2_SBS_HORZ`; it also insets `+0x68` by one and `+0x70` by one).

The shop overwrites the maximum on every catalog landing: the rebuild's
tail (`FUN_0049ead0`) calls the range setter `FUN_0050f030`
(`ev_f556733e…`) with `count/2 + 1 + column`, and that helper stores it,
recomputes the step double as `(track - thumb) / (+0xbc - +0xc0)` — or
zero when the span is not below the maximum — and then sets the value to
zero through the clamped setter. So the live value range is
`0..count/2 + 1 - 4` and the row offset can reach `count - 6` rows, never
the `count`-row overshoot the forward arm guards against.

Consequence, recorded rather than smoothed: with the authored span the
forward arm's `count/2 - 7` reset and the backward arm's `max(0)` clamp
are **unreachable from the board**. Both are ported verbatim because they
are what the arm does, and both are pinned at the seam
(`forward_arm_resets_an_offset_past_the_count_to_half_minus_seven`,
`backward_arm_clamps_the_offset_at_the_first_row`). The next evidence
step that would make them live is a table whose `+0x16c` column word is
non-zero *and* a control whose authored span is below 5.

### 21. What the port does now

| exe site | port |
|---|---|
| `FUN_0050e8d0` track/thumb branch (held `+0xc4`, no value) | `ScreenGame::arm_shop_scroll_drag` → `ShopState::arm_goods_drag`; a press with no motion between press and release changes nothing |
| `FUN_0050e7c0` (held check, one-coordinate reject, `cursor - origin`) | `ScreenGame::drag_shop_scroll` → `ShopFacesView::track_pixel` → `ShopState::drag_goods_to` |
| release branch (`+0xc4 = 0`) | `ScreenGame::end_shop_scroll_drag` on the release edge |
| `FUN_0050ed00` / `FUN_0050ec20` clamps | `GoodsScroll::set_value` (span from `+0xc0`, maximum from `+0xbc`) |
| `FUN_0050ee50` word `0x13`/`0x14` + delta | `GoodsScroll::spend` (sign picks the arm; `2 * delta` rows) |
| `FUN_0049c640` / `FUN_0049c840` | `GoodsScroll::spend`: forward arm resets an overshoot to `count/2 - 7`, backward arm clamps at zero, no notify at a zero delta |
| `FUN_0049ee90` eight rows from `+0x78` | `ShopState::visible_goods` windows `[offset, offset + 8)`; a negative offset inks no row |
| arrow step `FUN_0050ebf0` → `FUN_0050ec20` | `ShopAction::ItemPrev`/`ItemNext` → `GoodsScroll::step` |

The step size was still a stand-in after this wave: the exe's `+0xc8` is
`(track - thumb) / (count/2 + 1 - 4)`, which with the staged rects (track
509 px, thumb 63 px) is 63.71 for a 20-row board — read here as 63 value
units per press. The thirteenth wave refutes that reading (the relative
setter divides the amount by the same double again, so a press is one
unit; see §23) and replaces `SHOP_ARROW_STEP_VALUES` with the derivation.

**Superseded, kept for the record:** the wave-twelve note that one press
"reaches the end of a short list".

Also recorded, not ported: the pump forwards `(x + 1, y)` to the
composite's children, and nothing in this board reads a child cursor.

### Port and guard map (twelfth wave)

| item | change |
|---|---|
| `GoodsScroll` (new) | `crates/o2jam-shell/src/screens/game/shop.rs`: row offset `+0x78`, value `+0xb8`, held word `+0xc4`, the two setter clamps and the two notify arms |
| `SHOP_ROWS_PER_SCROLL_VALUE`, `SHOP_SCROLL_RANGE_LEAD`, `SHOP_SCROLL_AUTHORED_SPAN`, `SHOP_SCROLL_OVERSHOOT_TRAIL` (`SHOP_ARROW_STEP_VALUES` is deleted in wave thirteen) | `crates/o2jam-shell/src/screens/side.rs`: the four constants the port spends, each with its exe site |
| `ShopScrollSnapshot` + `ScreenGame::shop_scroll` | one read for the guards and the observable-state fold (it replaces the deleted `shop_page` fold) |
| `ShopScrollFaces` + `arm_shop_scroll_drag` / `drag_shop_scroll` / `end_shop_scroll_drag` | `crates/o2jam-shell/src/screens/game/mod.rs`: staged strip, thumb and track rects only, no literals |
| `OnlineSession::ingest_snapshot` | carries the freeze's held button into the filtered snapshot: the gates drop edges, never button state |
| `shop_action_at_on_board` | the strip fallback is gone; only the arrow children answer a click, which is the exe's dispatcher shape too |
| `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot` | replaces `tier3_live_itemshop_scroll_thumb_and_track_press_step_the_goods_from_boot`, which asserted the page step the exe refutes |

Live caller chain: `main.rs::run_play` →
`connect::connect_and_login_with_transport` → `assemble_online_session` →
`boot_live_leg_with_art` → `GameLoop::ingest_snapshot` (Room ITEMSHOP) →
`visit_side(Shop)` → `GameLoop::ingest_snapshot` (press, motion,
release) → `ScreenGame::arm_shop_scroll_drag` / `drag_shop_scroll` /
`end_shop_scroll_drag` → `ShopState::arm_goods_drag` / `drag_goods_to` /
`end_goods_drag` → `GoodsScroll::set_value` → `GoodsScroll::spend` →
`ScreenGame::paint_side` → `paint_shop_board`.

### Red proofs (twelfth wave, run with installed data)

Every guard ran green with no `SKIP` line before its mutation
(`scripts/t.sh <full path>`, 1 passed). Each mutation ran from a clean
tree with `scripts/mutate.sh`; each `--from` occurred once, each `--to`
compiled, every failure is a runtime assertion panic, and the script
restored the source and rebuilt after each run.

| mutation (file, `--from` -> `--to`) | exact assertion line |
|---|---|
| `shop.rs`: `fn arm ... self.held = true;` -> `self.held = false;` | unit: `assertion failed: board.scroll_snapshot().held`; leg: panic in `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot`; `MUTATION RED`, exit 101 |
| `side.rs`: `SHOP_ROWS_PER_SCROLL_VALUE: i32 = 2;` -> `= 1;` | unit: `assertion left == right failed: 2 * delta rows`, `left: 5 / right: 10`; exit 101 |
| `side.rs`: `SHOP_SCROLL_AUTHORED_SPAN: i32 = 4;` -> `= 5;` | unit `goods_scroll_constants_match_the_pinned_exe_arithmetic`: `assertion left == right failed`, `left: 5 / right: 4`; exit 101 |
| `shop.rs`: `if !self.held {` -> `if false {` (the tick's early return) | unit: `no drag, no motion`, `left: 10 / right: 0`; leg: `arming the drag moves no row`, `left: 762 / right: 0`; exit 101. Superseded by the thirteenth wave, whose leg asserts the press grab instead of the no-move arm |
| `shop.rs`: `self.row_offset.max(0)` -> `.max(-1)` (backward arm) | unit: `a negative offset stores zero`, `left: -1 / right: 0`; exit 101 |
| `shop.rs`: `rows / 2 - SHOP_SCROLL_OVERSHOOT_TRAIL` -> `rows / 2` (forward arm) | unit: `20/2 - 7 after 40 rows`, `left: 10 / right: 3`; exit 101 |
| `shop.rs`: `settled = maximum.saturating_sub(SHOP_SCROLL_AUTHORED_SPAN)` -> `settled = maximum` (range clamp) | leg: `the staged range stops the value at rows/2 + 1 - span`, `left: 479 / right: 475`; unit: `3 - 4 falls to zero`, `left: 3 / right: 0`; exit 101 |
| `mod.rs`: `(track.x..=right)` -> `(track.x..)` (tick's far reject) | leg: `a cursor right of the track moves nothing`, `left: 950 / right: 10`; exit 101 |
| `mod.rs`: `(track.x..=right)` -> `(0..=right)` (tick's near reject) | leg: `a cursor left of the track moves nothing`, `left: 0 / right: 10`; exit 101 |

What stays OPEN after this wave:

- ~~the step double's quotient (see above) — the arrow press is still one
  page~~: closed by the fourteenth wave below, which ports the derivation
  and corrects the page reading.
- ~~the column word `+0x16c` the range maximum adds~~ — settled by the
  thirteenth wave below: it is the `EXTMENU_ON` state and it does feed
  the staging;
- ~~the pump's child-cursor forward `(x + 1, y)`~~ — settled by the
  thirteenth wave below: it is live, and it grabs the thumb;
- a stopped-state read of `+0x78`/`+0xb8` around one real drag, which
  would confirm the two-coordinate reject rule on a live client.

## Thirteenth wave: the child-cursor forward and the column word

Tickets #1220 (this wave) settle the twelfth wave's last two OPEN items.
Same pin as the tenth to twelfth waves: `OTwo.exe` 7.55, 5,029,888 B,
SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`;
REA 6.10.1 over Ghidra 12.2; `VA = file offset + 0x400000`. Everything
below describes freshly read code in our own words; no decompiled text is
copied.

Two reads back this wave. The first is a list of five: the pump, the
child helper, the capture helper, the range setter and the create method
(`0x50e8d0`, `0x548940`, `0x547cd0`, `0x50f030`, `0x50e320`,
ev_d4c20129249868959c28e78ecce9a969e3eec5dba726b38b429448eef4dd515e),
with the pump and the child helper read again at instruction level
(ev_359b698622ccb0c7a3c209d4d7ae7a51bf8f5b565c5cdb5d275e2adef7773a2e,
ev_2526ba1a62ba5663087bc5fd2fffc644be72215c87e214a57d1bed7b9718b23c).
The second is the tick, the cursor getter, the child arrange, the value
clamp, the catalog landing and the list iterator
(ev_7aea0466224dc20bb972a9d9649c9b8c3c3920f0a28623282aa1f11c25248dba),
the tick at instruction level
(ev_f83fa3fe8a59a30d6fc9396386a2836b299efea0f9c256a2b0bef3027318476a).
The vtable bytes are ev_c689592cc62910557ae54f640e3e1d6923e1ab7538e3fce89f5f9dd396b0b93e
(the pump's own pointer at `0x64c180` is
ev_dc91837f842c8c3306814cd240469dc311ad2467e54edb730732edb271b098d4,
the tick's at `0x64c178` is
ev_49d111103b33b5906d91ef4941878332dec00b03445555508e6d2a48f7cd5dfa).
The create-time registration is
ev_36b67ac442480e6e9f2ca1f26832929e31831fbc1766bf3e2d87d8de8053136c
(create's body) plus
ev_4cb544a154f184df69cee7dcca30d253cf66e2af8ad7592736b4f335afd243ff
(the register helper and the callers of both) and
ev_0668093933052940d479c524edccbb1ed55f2eeaa06eb1a6a4c6987c2fffaeef
(the `+0x28` flag reader and the register helper's body).
The `+0x16c` reader and writer set is
ev_414c7fa705bab607f33a767194d2f763796166d2b2e09090cf8366eae5962b6c
(ten shop-state methods in one batch), and the image-wide inventory it
was filtered from is the full export of 11,103 functions,
ev_1e89425d2b12aad10846ea92f31e845e7aef54c9761713f3feb8a64676f194bf.

### 22. The forward goes to a global manager, not to the strip's own children

The twelfth wave read the track branch as "sets `+0xc4` and forwards
`(x + 1, y)` to the children". The instruction level read names the
receiver. Both helper calls load `ECX` from the same image global,
`0x768124` (pump VAs `0x50e9a9` and `0x50e9bf`), never from the pump's
own `this`:

1. `FUN_00547cd0` (VA `0x547cd0`, file `0x147cd0`) stores
   its argument into the **helper's** `+0x64`. The pump passes `this`,
   so the manager's `+0x64` holds the control that took the press.
2. `FUN_00548940` (`0x548940`, file `0x148940`) stores the two words at
   the manager's `+0x70`/`+0x74` first, then walks one entry of the
   manager's control map: the vector at manager `+0x40` (begin) /
   `+0x44` (end) is indexed by the word at `+0x4c`; the entry's tree at
   `+4` is iterated, each record's `+0x10` word is a control pointer, and
   the control's virtual slot `+0x14` is called when the control's
   `+0x28` word is not zero.
3. The control's create method registers itself: `FUN_00409c30(0, 1)`
   and `FUN_00409c10(1)` build its two message queues and set `+0x28 =
   1`, and the tail calls `FUN_005465d0(this)` with `ECX = [0x768124]`,
   which inserts the control into the map entry `+0x4c` under its own
   code (the control's `+0xc` slot). Its body takes the vector element at
   manager `+0x4c` as the map object and inserts the pair `(code,
   control)` there (call site VA `0x546674`,
   ev_d531980dcea008c4395850d690df7a507b2d40b63b368d4dacf57696b532bf03);
   the walk's `record+0x10` is that pair's value word, so it calls
   exactly the pointer the create registered. The scroll composite runs
   exactly this create method (`FUN_0050e320`, which also reads the
   manager to look up its staged rect).

So the forward goes to **every registered control of the manager's
current entry** — for the open shop board that is the shop's controls,
the scroll composite among them — and each receives its "cursor moved"
slot call. The composite's slot `+0x14` is `FUN_0050e7c0`, the motion
tick (composite vtable base `0x64c164`: slot `+0x00` = `0x50e2d0`, `+0x14`
= `0x50e7c0`, `+0x1c` = `0x50e8d0` the pump, `+0x20` = `0x50e4e0` the
arrange).

### 23. The observable: a track press grabs the thumb under the cursor

The tick's cursor is that same manager: `FUN_005488f0` returns
`[manager + 0x70]`/`[manager + 0x74]`, and the tick calls it with the
manager in `ECX` (VA `0x50e7d9`). The twelfth wave's "reads the cursor
through the pairing table" was a mislabel — `0x768124` is the manager
object itself, and its `+0x70`/`+0x74` is the cursor slot.

Put together, the press order is decisive:

- the pump sets the held word `+0xc4 = 1` (VA `0x50e99b`);
- then stores the captured control and the forwarded cursor `(x + 1, y)`
  in the manager;
- then walks the map and calls the composite's tick;
- the tick sees the held word set, takes the forwarded point (the +1 is
  VA `0x50e9bb`, `ADD EAX, 0x1`), and hands `x + 1 - track.left` to the
  absolute setter, which clamps it to `0..+0xbc - +0xc0` and notifies the
  parent with the delta.

Therefore a track press **moves the list at press time**: the thumb's
left edge lands on the press pixel (one pixel right of it) and the shop
spends `2 * delta` rows. A press on the thumb face is the same branch —
the thumb sits inside the track — so pressing the thumb centre jumps the
value forward by about half the thumb's width. The one column where the
thumb overhangs the track (the staged thumb starts at x 239, the track
child at strip 221 + 19 = 240) takes the pump's **thumb** branch instead:
held word set, no forward, no motion. The twelfth wave's "a click with no
motion between press and release changes nothing at all" is refuted for
the track branch and kept for that one overhang column.

### 24. The column word `+0x16c`: the `EXTMENU_ON` state, twice written

Offset `+0x16c` is dword index `0x5b`, which is why the census rows call
it "face word `+0x5B`" and the earlier waves called it a count. The
writer set is exactly two functions in the exported inventory:

| site | VA / file | write |
|---|---|---|
| shop-state constructor `FUN_00497f60` | `0x497f60` / `0x97f60` | zeroes the word (`in_ECX[0x5b] = 0`) |
| shop dispatch `FUN_00499760`, case `0x14200099` (`IDC_BUTTON_SSHOP_EXTMENU_ON`) | `0x499760` / `0x99760` | when the gate word `+0x17c` is set: clears the gate and flips the word to `1 - old` |

No wire body, file field or table row writes it: the field is client-local
shop state, and the "featured count" reading of earlier waves was this
flag, whose live value is 0 or 1. The dispatch's own arms and the catalog
landing read it; the reader set is:

| site | VA / file | use |
|---|---|---|
| catalog landing `FUN_0049ead0` | `0x49ead0` / `0x9ead0` | stages the range maximum `rows/2 + 1 + column` through `FUN_0050f030(…, 0)`, then stores value 0 through the clamped setter |
| grid rebuilds `FUN_0049e2d0`, `FUN_0049f0c0` | `0x49e2d0`, `0x49f0c0` | re-stage `category limit + column` after clearing `+0xcc`, then paint the cards |
| card writer `FUN_0049e8d0`, its twin `FUN_0049f620` | `0x49e8d0`, `0x49f620` | a nonzero column raises the row limit by one when the limit is above 3, and starts the four-card pass at slot `column` for `4 - column` passes |
| row paint `FUN_0049ee90` | `0x49ee90` / `0x9ee90` | starts the eight-cell window at `column * 2` and clears the two hidden cells |
| tab rebuild `FUN_00498bc0` | `0x498bc0` | hides or restores eight grid controls and the four cards |
| forward scroll arm `FUN_0049c640` | `0x49c640` | compares the offset against `category limit + column` |
| column slide `FUN_004a29c0` | `0x4a29c0` | animates the two column states and re-stages `category limit + column` at the end of the close slide |
| dispatch `FUN_00499760` open/close arms | `0x499760` | re-stage the range when the card face is armed (`+0xa17`) before repainting |

So the column word **does feed the scroll staging**, in two formulas: the
landing's `rows/2 + 1 + column` and the grid faces'
`category limit + column`. The backward arm `FUN_0049c840` does not read
it at all (it is absent from the batch's reader set).

Negative recorded, not smoothed: the grid faces' formula needs the
category limit word `[state + gender*0x30 + 0xdc + subtab*4]`, which this
port does not stage; the port models the landing formula only. A face
whose category limit differs from its row count would expose the
difference.

### 25. What the port does now

| exe site | port |
|---|---|
| pump track branch: held word, capture, forward `(x + 1, y)` | `ScreenGame::arm_shop_scroll_drag` forwards `press.x + SHOP_SCROLL_FORWARD_X_BIAS` through `ShopFacesView::track_pixel` and calls `ShopState::arm_goods_drag(Some(pixel))` |
| pump thumb branch: held word, no forward | same call with `None`; `track_holds` selects the branch, so the staged thumb's one-pixel overhang stays a no-move press |
| tick runs from the forward with the held word set | `GoodsScroll::arm` sets the held word and, when a pixel arrives, runs the same `set_value` the motion path uses |
| landing `+0xbc = rows/2 + 1 + column` | `GoodsScroll::stage(rows, column)` stores the maximum; `set_value` clamps against it instead of recomputing |
| `EXTMENU_ON` toggle re-stages | `ShopState::stage_goods_range` on the toggle's tail, with `ext_menu_open` as the column word |

Recorded residual: the exe reaches the landing from both toggle branches
only while the two cart-face words are clear; with a cart face up it
repaints the card face and re-stages the grid formula instead
(`FUN_00499760`, open/close arms, VA `0x499760`). This port has one range
formula and no cart-face branch in the toggle, so it stages the landing
formula on both branches. The observable matches whenever the cart face
is closed, which is the state every guard drives.

### Port and guard map (thirteenth wave)

| item | change |
|---|---|
| `SHOP_SCROLL_FORWARD_X_BIAS` | `crates/o2jam-shell/src/screens/side.rs`: the pump's `(x + 1, y)` bias |
| `GoodsScroll::maximum` + `stage(rows, column)` | `crates/o2jam-shell/src/screens/game/shop.rs`: the composite's `+0xbc`, staged on every landing |
| `GoodsScroll::arm(forwarded, rows)` | same file: the track grab and the thumb-only no-op |
| `ShopScrollFaces::track_holds` + the forward in `arm_shop_scroll_drag` | `crates/o2jam-shell/src/screens/game/mod.rs`: the track-first branch and the biased pixel |
| `ShopState::column_word` / `stage_goods_range` | same file as `GoodsScroll`: `ext_menu_open` is the `+0x16c` column word |
| guards | `a_track_press_grabs_the_value_to_the_forwarded_cursor_pixel`, `a_thumb_only_press_holds_the_drag_and_moves_nothing`, `the_ext_menu_column_widens_the_scroll_range_by_one_unit`, the extended `goods_scroll_constants_match_the_pinned_exe_arithmetic`, and the updated leg `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot` |

Live caller chain for the leg: `main.rs::run_play` ->
`connect::connect_and_login_with_transport` -> `assemble_online_session` ->
`boot_live_leg_with_art` -> `GameLoop::ingest_snapshot` (Room ITEMSHOP) ->
`visit_side(Shop)` -> `GameLoop::ingest_snapshot` (press, motion,
release) -> `ScreenGame::arm_shop_scroll_drag` / `drag_shop_scroll` /
`end_shop_scroll_drag` -> `ShopState::arm_goods_drag` / `drag_goods_to` /
`end_goods_drag` -> `GoodsScroll::arm` / `set_value` / `spend` ->
`ScreenGame::paint_side` -> `paint_shop_board`.

The three tier-0 guards are seam: `a_track_press…` and
`a_thumb_only_press…` are the two branches of one staged point and a pure
setter call, and the from-boot leg drives the same call through the real
boot; `the_ext_menu_column…` is landing arithmetic over a staged catalog,
and its live leg is the census `0x14200099` leg that already presses the
face from boot.

### Red proofs (thirteenth wave, run with installed data)

Every guard ran green with no `SKIP` line before its mutation
(`scripts/t.sh <full path>`, 1 passed for each name). Each mutation ran
from a clean tree with `scripts/mutate.sh`, each `--from` occurred once,
each `--to` compiled, every failure is a runtime assertion panic, and the
script restored the source and rebuilt after each run.

| guard | mutation (file, `--from` -> `--to`) | exact assertion line |
|---|---|---|
| `a_track_press_grabs_the_value_to_the_forwarded_cursor_pixel` | `shop.rs`: `if let Some(track_pixel) = forwarded {` -> `if let Some(track_pixel) = None::<i32> {` | `panicked ... shop.rs:1670:9: assertion left == right failed`, `left: 0 / right: 6`; `MUTATION RED`, exit 101 |
| `a_thumb_only_press_holds_the_drag_and_moves_nothing` | `shop.rs`: `self.held = true;` -> `self.held = false;` | `panicked ... shop.rs:1695:9: the press holds the drag`; `MUTATION RED`, exit 101 |
| `goods_scroll_constants_match_the_pinned_exe_arithmetic` (the `+1` pin) | `side.rs`: `SHOP_SCROLL_FORWARD_X_BIAS: i32 = 1;` -> `= 2;` | `panicked ... shop.rs:1648:9: assertion left == right failed`, `left: 2 / right: 1`; `MUTATION RED`, exit 101 |
| `the_ext_menu_column_widens_the_scroll_range_by_one_unit` | `shop.rs`: `half.saturating_add(SHOP_SCROLL_RANGE_LEAD)` + the next line `.saturating_add(column)` -> only the lead line | `panicked ... shop.rs:1714:9: assertion left == right failed: the widened range settles at 12 - 4`, `left: 7 / right: 8`; `MUTATION RED`, exit 101 |
| `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot` | `mod.rs`: `faces.track_pixel(x.saturating_add(SHOP_SCROLL_FORWARD_X_BIAS), y)` -> `faces.track_pixel(x, y)` | `panicked ... live_itemshop_input_legs.rs:1957:9: assertion left == right failed: a track press grabs the value to the forwarded pixel`, `left: 64 / right: 65`; `MUTATION RED`, exit 101 |

What stays OPEN after this wave:

- the grid faces' range formula (`category limit + column`) and the
  category-limit word it reads, which this port does not stage (the
  residual above);
- the manager's `+0x4c` entry index beyond "the entry the create method
  registered into": how the index moves between scenes is unpinned here;
- the thumb's painted position during the grab (the value changes, the
  painted thumb follows the notifier, and this port paints its own
  stand-in thumb rect).

## Fourteenth wave: the arrow step — the `+0xc8` double, and what cancels it

The twelfth wave ported the drag and left the arrow press as a four-unit
stand-in ("one eight-row page"), reading the step double `+0xc8` as 63
value units for a 20-row board and calling the quotient the press size.
This wave reads the two helpers that spend `+0xc8` at instruction level
and ports the number they actually produce. Same pin: `OTwo.exe` 7.55,
5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4d2e9dd1def72c823b`;
VA = file offset + `0x400000`. Own words below; no decompiled text is
copied.

### 26. Where the step double comes from

Fresh batch `ev_c02fad46bda8389059e84491c8f645cc3a5c54b8bd3070091eeac1b7dc1ae2f1`
covers the create method, the range setter and the truncating
conversion helper (`FUN_0050e320`, `FUN_0050f030`, `FUN_005f7260`).

- `FUN_0050e320` (VA `0x50e320`, file `0x10e320`) reads the control's
  comment text and stores its two integers into `+0xc0` then `+0xbc`,
  and zeroes the thumb value `+0xb8` and the style word `+0x64`
  (`1` for `O2_SBS_VERT`, `2` for `O2_SBS_HORZ`). It never writes
  `+0xc8`.
- `FUN_0050f030` (VA `0x50f030`, file `0x10f030`) takes a new maximum,
  stores it at `+0xbc` when it is not negative, then picks **one pair**
  of face widths from the style word: for `O2_SBS_VERT` the y pair
  (`+0xa4 - +0x9c` and `+0xb4 - +0xac`), otherwise the x pair
  (`+0xa0 - +0x98` and `+0xb0 - +0xa8`). The first difference is the
  thumb width and the second the track width — the same two rects the
  pump tests (`+0x98..+0xa4` thumb, `+0xa8..+0xb4` track, see wave
  eleven). When the span `+0xc0` is below the maximum `+0xbc` (an
  unsigned compare), `+0xc8` takes `(track - thumb) / (max - span)` as a
  double; otherwise it is stored as zero. The tail re-anchors the thumb
  rect and sets the value to zero through the clamped setter.
- `FUN_005f7260` (VA `0x5f7260`, file `0x1f7260`) is the CRT's
  double-to-integer conversion. Both of its branches land on a
  **truncation toward zero**: one converts the x87 stack value directly,
  the other rounds to nearest and then corrects the result back toward
  zero by one when the round went the wrong way. A step double under one
  unit therefore converts to zero, never to one.

A third read settles what the double means: the notifier
`FUN_0050ee50` (VA `0x50ee50`, file `0x10ee50`,
`ev_18b8c6b7fcf832e1e079afa6f5e3a32c1b5bf60813b98b4084cdd6d62d1521e6`)
places the thumb at the track origin **plus `value × +0xc8`** on the
style's own axis, before it re-anchors the thumb rect and posts word
`0x13`/`0x14` with the delta. So `+0xc8` is track pixels per value unit:
at a 475-unit value the thumb sits 446 px into the track, exactly its
travel. On the shipped board it is `(509 - 63) / (max - 4)`,
`446 / 7 = 63.71` for a 20-row vector and `446 / 475 = 0.939` for the
957-row entry vector the live state-3 landing stages.

### 27. What the arrow press does with it — the quotient cancels

Two instruction-level reads decide the press:

- `FUN_0050ebf0` (VA `0x50ebf0`, file `0x10ebf0`) loads its integer
  argument, multiplies it by the double `+0xc8`, and passes the product
  to the relative setter (`ev_548e35fa0a57b1346d1de68294838e16097d72326a5e0fbd3a7b0bb065a5b08b`).
  The pump's two arrow branches call it with `-1` and `+1`
  (`FUN_0050e8d0`, case 1).
- `FUN_0050ec20` (VA `0x50ec20`, file `0x10ec20`) takes that argument,
  skips the store when the argument's magnitude is below the double
  `+0xc8`, and otherwise **divides the argument by `+0xc8`** before
  truncating it and adding it to the value
  (`ev_7d2f10b2114032f9931338a877627f3d6a8270b8f553294eabe5c22e28de3a11`).
  It is the only caller of the conversion helper in this path, and
  `FUN_0050ebf0` is `FUN_0050ec20`'s only direct caller (`xrefs` at
  `0x50ec20` returns the single site `0x50ec0c`,
  `ev_25855f47e6f4ab1993521092b89114cd3883158092e151467e51b1744431b6ca`).

The wrapper multiplies by the double and the setter divides by it, so a
press lands on `trunc(±1)` — **exactly one value unit**, whatever the two
face widths are, and none when the double is zero (the division becomes
`0/0`; the conversion's result then moves nothing after the clamps). The
structural meaning is a unit conversion, not a page size: an amount given
in track pixels becomes value units. Its guard is the "less than one unit
moves nothing" rule.

**Correction to wave twelve**, recorded rather than smoothed: its 63-unit
reading multiplied without the later division. The exe's arrow does not
reach the end of a short list in one press; it moves one unit, which the
shop spends as `2 * delta` rows (`FUN_0049c640` / `FUN_0049c840`), i.e.
two rows. The stand-in's four units (eight rows) is refuted on both
edges: it ignores the setter's division and it doubles the row count.
Ticket #1219's brief ("the press moves the value by that quotient") is
refuted by the same read; the exe is the oracle, so the port follows the
exe and this paragraph carries the contradiction.

The count boundary worth knowing: one unit is spent while
`max - span > 0`, so an arrow press does nothing at all on a vector whose
range the authored span covers (`rows/2 + 1 <= 4`, i.e. up to six rows).

### 28. What the port does now

| exe site | port |
|---|---|
| `FUN_0050f030` face widths (`+0xa0 - +0x98`, `+0xb0 - +0xa8`) | `ShopScrollSpans` (`crates/o2jam-shell/src/screens/game/shop.rs`), threaded by `ScreenGame::stage_shop_scroll_spans` from the staged `SITEMBAR`/`SITEMRANGE` rects in `ScreenGame::visit_side` |
| `+0xc8` staging | `ShopScrollSpans::pixels_per_unit` (f64, zero when the span covers the range) |
| `FUN_0050ebf0` × `+0xc8`, `FUN_0050ec20` ÷ `+0xc8`, `FUN_005f7260` truncation | `ShopScrollSpans::arrow_units` — one unit while the double is non-zero |
| `GoodsScroll::step` | one `ItemNext`/`ItemPrev` press moves `direction * arrow_units`, then the same clamped setter |
| `ShopScrollSnapshot` | now also reads `track_span`/`thumb_span`, so a guard can see what the mount threaded |
| `SHOP_ARROW_STEP_VALUES` | deleted; no fixed step remains |

The spans are threaded on the same entry that mounts the strip, and the
derivation runs per press against the vector the board currently holds,
which is what the exe recomputes at every catalog landing from the rects
it already owns.

### 29. Guards and red proofs (fourteenth wave)

Every guard below ran green with installed data and no `SKIP` line
(`scripts/t.sh <full path>`), then each mutation ran from a clean tree
with `scripts/mutate.sh`.

| guard | what it pins |
|---|---|
| `screens::game::shop::tests::scroll_step_double_is_the_staged_travel_over_the_value_range` | `pixels_per_unit` literals: `63.714285714285715` for max 11, `446/475` for max 479, zero for max 4 and 3 and for unstaged faces |
| `screens::game::shop::tests::arrow_press_moves_one_value_unit_while_the_step_double_is_staged` | `arrow_units` = 1 at max 11 and max 479, 0 at max 4 and unstaged |
| `screens::game::shop::tests::arrow_presses_step_two_rows_and_the_range_holds_the_last_window` | board: one press = one unit = two rows, seven presses reach the range end, the eighth holds, the backward arm walks back to zero |
| `screens::game::shop::tests::arrow_press_without_staged_faces_moves_no_row` | the unstaged-composite case |
| `screens::game::game_tests::shop_side_threads_the_staged_scroll_faces_into_the_board` | `ScreenGame::visit_side(Shop)` → `ShopState::stage_scroll_spans`: the board's `track_span`/`thumb_span` equal the staged `.bnd` widths (509 / 63) |
| `screens::game::game_tests::shop_arrow_presses_step_the_offset_and_hold_at_both_range_ends` | the same step through the staged arrow click at both range ends |
| `live_input_legs::live_input_leg_tests::live_shop_pager_repaints_the_eight_goods_rows_from_boot` | tier 3 from boot: the arrow moves the row offset by the step derived from the staged widths and the live row count, and the name cells repaint |
| `live_itemshop_input_legs::live_itemshop_input_tests::tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot` | tier 3 from boot: the arrow press advances the value one unit and spends two rows on the live board, after the strip press has grabbed the thumb pixel |

Red proofs, run with installed data (each mutation applied once,
compiled, and restored by `scripts/mutate.sh`; every failure is a runtime
assertion, never a compile error):

| mutation (file, `--from` -> `--to`) | exact assertion line |
|---|---|
| `shop.rs`, `self.track.saturating_sub(self.thumb)` -> `self.thumb.saturating_sub(self.track)` | `scroll_step_double_is_the_staged_travel_over_the_value_range`: `446 px over 7 units for a 20-row board: -63.714285714285715`; exit 101 |
| `shop.rs`, `i32::from(self.pixels_per_unit(value_max) != 0.0)` -> `self.pixels_per_unit(value_max) as i32` (the quotient-as-step reading) | unit: `arrow_press_moves_one_value_unit_while_the_step_double_is_staged`, `left: 63 / right: 1`; board: `arrow_presses_step_two_rows_and_the_range_holds_the_last_window`, `one derived unit`, `left: 7 / right: 1`; tier 3: `live_shop_pager_repaints_the_eight_goods_rows_from_boot`, `the RIGHT arrow moves the derived step (2 rows)`, `left: 0 / right: 2`; exit 101 |
| `mod.rs`, `self.shop.stage_scroll_spans(faces.spans());` -> `let _ = faces.spans();` (the threading dropped) | `shop_side_threads_the_staged_scroll_faces_into_the_board`: `the staged track width`, `left: 0 / right: 509`; tier 3: `live_shop_pager_repaints_the_eight_goods_rows_from_boot`, the leg's face-width gate; exit 101 |

What stays OPEN after this wave:

- the column word `+0x16c` the range maximum adds (it widens the range,
  so it cannot change the one-unit press, only the zero-gate boundary);
- the pump's child-cursor forward `(x + 1, y)`;
- a stopped-state read of `+0x78`/`+0xb8` around one real arrow press and
  one real drag, which would confirm the two-coordinate reject rule and
  the one-unit step on a live client;
- whether any other control family calls the wrapper with a magnitude
  above one unit (`FUN_0050ebf0` has eleven incoming references; only the
  shop's two arrow branches are ported here).

## Fifteenth wave: the live words (#1221) — geometry and range confirmed, the grab not seen

Ticket #1221 is the stopped-state read the four earlier waves named as their
next evidence step: the three words `+0x78` (row offset), `+0xb8` (value)
and `+0xc4` (held) around one real drag in the Wine client. Method:
`docs/rig-runbook.md` § "Stopped-state reads under winedbg (2026-12-06)".
Target and address rule are the same as the tenth to fourteenth waves:
`OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4d2e9dd1def72c823b`;
VA = file offset + `0x400000`. No bytes or decompiled text are copied; the
raw transcripts and `reads.json` of every boot live in the git-ignored pack
`~/scratch/drag-rig-1221/` (findings file `findings.md` in the same pack).

### 30. A new anchor: the composite is `shop state + 0x285c`

The four earlier waves assumed the scroll composite could be found through
the state's control array. It cannot: the live entry frame's array at
`S+0x44`/`+0x48` holds 88 controls and none carries code `0x14022047`
(measured, boot `rest2`). The catalog landing names the real pointer: its
tail tests `state + 0x285c` and then loads that field into `ECX` for both
`FUN_0050f030` (range) and `FUN_0050efe0` (value 0), at VA `0x49ee0d`
..`0x49ee5e` (`ev_3155cdf069a31289e43704910d89bb8e88bff7aa067ee61bce3bbc39e2635725`
pseudo, `ev_643b20d0b35e37c63b80260742e02298ecd4c8da9bd2d4d1d8300c78a71414c2`
assembly). So the live chain is `[0x762b44]` → `P`, `[P+0xf6c]` → `S`,
`[S+0x285c]` → `C`, and `C+0x10 = 0x14022047` proves the object.

The pump's two helpers were re-read at instruction level and confirm the
manager path (`ev_359b698622ccb0c7a3c209d4d7ae7a51bf8f5b565c5cdb5d275e2adef7773a2e`
pump, `ev_2526ba1a62ba5663087bc5fd2fffc644be72215c87e214a57d1bed7b9718b23c`
child-cursor helper):

- both call sites load `ECX` from the global `0x768124` (VA `0x50e9a9` and
  `0x50e9bf`); the capture helper stores at manager `+0x64`, the child-cursor
  helper stores its two arguments at manager `+0x70`/`+0x74` in its first two
  instructions (VA `0x548964`, `0x54896d`) and then walks the vector at
  manager `+0x40`/`+0x44` (the vector object starts at `+0x3c`), calling each
  registered control's slot `+0x14`;
- `+0xc4 = 1` has exactly two writers in the whole `.text`: the pump's track
  branch (VA `0x50e99b`) and its thumb branch (VA `0x50e9fc`), found by a byte
  search `C7 ?? C4 00 00 00 01` over `0x401000`-`0x63efff`
  (`ev_475cfb7a8efd51bbc3b1ab671a5480f31b01da7b7e923293dde7668fc13534ed`).

### 31. What the live words say (boot `rest2`, entry face, no press)

| word | live value |
|---|---|
| `S` vtable | `0x6485bc` (`CStateShop`) |
| `C` | `0x19cfcd0`, `C+0x10 = 0x14022047` |
| `C+0x64` style | `2` (`O2_SBS_HORZ`) |
| `C+0x78` left arrow rect | `220,374 – 238,392` |
| `C+0xa8` track rect | **`239,374 – 748,392`** (509 px) |
| `C+0x98` thumb rect | **`239,374 – 302,392`** (63 px) |
| `C+0x88` right arrow rect | `747,374 – 765,392` |
| `C+0xb8` value | `0` |
| `C+0xbc` maximum | `6` |
| `C+0xc0` span | `4` |
| `C+0xc4` held | `0` |
| `C+0xc8` step double | **`223.0`** |
| `S+0x78` row offset | `0` |
| `S+0x74` row count | `6` |
| `S+0x144` card-face word | **`1`** |
| `S+0x168` second face word | `0` |
| `S+0xcc` card column | `0` |

Three facts this settles, and one that it corrects:

1. **The staged rect is one pixel off.** The `.bnd` track child stages at
   strip `221 + 19 = 240`; the live track starts at **239**, because the
   composite's create (`FUN_0050e320`) decrements its origin word and
   increments its far word for `O2_SBS_HORZ`. The value the tick subtracts
   from the cursor is 239, not 240. The thumb and the track start on the same
   pixel, so the thirteenth wave's one-pixel overhang column does not exist on
   this face.
2. **The value range is stale against the mounted vector.** `+0xbc = 6` is
   `count/2 + 1 + column` for a 10-row landing while the mounted goods vector
   holds 6 rows: the maximum is staged when the catalog lands, not when a face
   repaints. The live value range is `0..6-4 = 0..2` and the step double is
   `(748-239-63)/(6-4) = 223.0`, which is the ported
   `ShopScrollSpans::pixels_per_unit` formula on live numbers.
3. **The entry face has the card face armed** (`S+0x144 = 1`, `S+0x168 = 0`).
   That is the branch `FUN_0049c640` / `FUN_0049c840` take instead of the row
   offset: with `+0x144 != 0` a notify moves `+0xcc` by the delta, not
   `+0x78` by `2 * delta`. So on the live entry frame the row offset cannot
   move at all, whatever the drag does — the port's single range formula
   (the thirteenth wave's recorded residual) is the wrong branch for this
   frame.
4. **Correction to the eleventh to thirteenth waves' portrait of the press.**
   A delivered press sets the held word `+0xc4 = 1` and the manager's capture,
   and the release clears both (measured: `held = 1` after two presses,
   `held = 0` and capture `0` after press-move-release). The value `+0xb8`
   stayed `0` and the manager's cursor slot `+0x70`/`+0x74` was never written
   by the forward in any press boot, so the "a track press grabs the thumb
   under the cursor at press time" claim of the thirteenth wave was **not**
   observed on the live client.

### 32. The contradiction, with its static proof

Set against the assembly, the three live facts cannot all hold:

- only the pump's track and thumb branches write `+0xc4 = 1`
  (`ev_475cfb7a…3534ed`), and the observed triple (held set, capture written,
  no forward) is exactly the **thumb** branch's shape;
- the thumb branch needs `PtInRect(track) == 0`, and the live thumb
  (`239..302`) lies strictly inside the live track (`239..748`), so a press in
  the thumb is a track press;
- a track press must store `(x+1, y)` at manager `+0x70`/`+0x74` in the
  helper's first two instructions, and the shop boots without a press already
  hold `400,300` there, which is the value a press boot also reads.

Neither branch was seen to do what it must, so the port's grab is left
**unconfirmed** rather than refuted. The named candidates, each with its next
step, are:

1. **The track rect may be empty at the press instant.** An empty track
   (`+0xb0 <= +0xa8`) is the only shape that makes the thumb branch reachable
   and produces exactly the observed triple. Next step: read `C+0xa8..+0xb4`
   in the same stop as a press whose manager cursor slot is unwritten.
2. **The pump's `(x, y)` may not be canvas pixels** under Wine SendInput;
   a forwarded point already outside the track also leaves the value alone.
   Next step: read `C+0xa8..+0xb4`, `C+0xb8` and `M+0x70` in one stop while
   the press is held.
3. **The notify chain itself may be dead on this frame** (the card-face
   branch may not repaint). Next step: press the right arrow child
   (`747..765`) and read `C+0xb8` and `S+0xcc`; the arrow path never touches
   the manager cursor slot, so it separates the two dead ends.

Delivery is also a measured rig fact, not a hypothesis: 3 of 7 SendInput
presses on this canvas reached the composite at all (the ledger is in the
pack's `findings.md`). A repeat down is harmless (the pump's `+0xc4 == 1` gate
ignores it) and the later boots use it.

### 33. What the port does now, and what stays OPEN

No port change belongs to this wave: the live read confirms the geometry, the
value range and the step-double formula the fourteenth wave ported, and it
leaves the grab unconfirmed. Two gaps are now named with live evidence:

- `ShopState` has one range formula and no card-face branch, while the live
  entry frame has `+0x144 = 1` and would spend a drag's delta into `+0xcc`
  (the thirteenth wave recorded the same residual for the toggle's tail);
- the drag's press grab needs the tie-breaker read of §32 before it can be
  called live-confirmed; the ported unit guards
  (`a_track_press_grabs_the_value_to_the_forwarded_cursor_pixel` and the
  tier-3 leg `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot`)
  keep their standing as seam and synthetic-leg evidence, not as live proof.

The rig pack holds the raw winedbg transcripts (`dbg.log`), the per-boot
`reads.json`, and the frames; the pack is git-ignored (the run dir has the
copyrighted client and its pixels), so this section carries the values.

### 34. Tie-breaker reads (#1285, 2026-12-07)

Three stopped-state reads on slot5 (rest / press at (350,383) / arrow at
(756,383)) settle the contradiction of §32. Full ledger:
`~/scratch/drag-tiebreak-1285/findings.md`.

- Track rect live origin is **239** (staged .bnd said 240) — off-by-one, but
  the press at 350 lies inside the track under either origin, so it does not
  reroute the branch.
- Delivery is confirmed working: the right arrow moves the value by one unit
  (`+0xb8` 0→1), spends into `S+0xcc` (0→1), and moves the thumb
  (239..302 → 462..525).
- The delivered track press takes the **thumb-branch shape** (held=1,
  captured=composite, value stays 0, `S+0xcc` stays 0, thumb unchanged,
  manager cursor unwritten) despite being geometrically inside the track.

Verdict: candidates 1-3 of §32 are refuted; the ported grab is not observed
live. A corrected port ticket follows: do not write the forward cursor on a
delivered track press. The branch-selection reason stays OPEN (next step:
re-read `FUN_0050e8d0`'s rect tests with the pinned live values).
