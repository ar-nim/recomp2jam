# Web-frame request statics — #750 stories 9, 20 and 22

Static-first read of the pinned 7.55 oracle `OTwo.exe`, 5,029,888 B,
SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA 6.10.1 / Ghidra 12.2; image base `0x400000`, so `VA = file offset +
0x400000`. Every address below is a VA unless marked `file`. No pixel or
captured page body is used as evidence here.

This lane takes the first three unchecked stories of #750: 9 (purchase
request lines), 20 (Jamcard purchase/check) and 22 (page-content recovery).
The existing statics for the SEARCH/CASHFILLUP arms live in
`docs/musicshop-search-cashfillup-statics.md`; the music-shop form body and
the item-purchase body live in `docs/web-request-shape.md`.

## Story 9 — what the exe hands to the browser, and what it does not

`FUN_0057de00` (`VA 0x57de00`, file `0x17de00`) is the shared navigation
arm. Batch read: `ev_5dbf9ab7fb424056a174555f840776eb9c7563ba4f7c11bde918be359b39557c`;
function text: `ev_359c5c06a5bccb35dcf06e2f8ac02524b06c53119e784163717ed70438b1e159`.

In order, it:

1. Rejects a null or empty URL, then converts the URL to wide characters and
   calls the browser object's `+0xd0` vtable arm. With an empty body it
   passes zero for both the body and the header variant.
2. With a non-empty body, builds a variant whose data is the body bytes
   (type word `0x2011`, byte length at the first size word) and a second
   variant holding the wide header string. The header literal is at
   `VA 0x64dd24` / file `0x24dd24`, 50 bytes including its trailing CRLF:
   `Content-Type: application/x-www-form-urlencoded\r\n`. Its only xref is
   instruction `0x57df90` in this function. Evidence:
   `ev_abf57196121977d7aaf31ed186062510710d610fc8c3e3ebf19011896f8652bc`
   (literal), `ev_a348e26ddc752246d2ce3db22bfc46baa3e52f771d53626a38126ce6e8f14e0d`
   (xref).
3. Calls that same `+0xd0` arm with both variants. A body-bearing navigation
   is a POST to the literal target; no explicit method string is stored. The
   optional `param_3 == 1` arm re-navigates after tearing down the browser
   object and is not read here.

There is **no HTTP request line in this function**: no protocol literal, no
`Host:` write and no socket. The only `HTTP/1.x` string in the provider's
string inventory is `HTTP/1.0` at `VA 0x64bb90` / file `0x24bb90`, referenced
at `0x501c20` inside `FUN_00501b80`, a different helper with one resolved
caller (`0x501ae0`). Evidence:
`ev_e79da8a52310fd97250c9559cffd5e14c606f000c234a120cf55f5feeda62e05`,
`ev_7ffcf9b0501947e45ba1ca7e308ea9c044f0fc08f30aedf798fb8d7e2984172c`,
`ev_d7e98998866dda765559922c949bea77d35aad5d9ffa5c3ecc2ef872af76c61e`,
`ev_6db4ad38b88d6aaa24705571fe144b62520d4c1b481cb9804628c73f407dbc6b`.

So story 9's request **shape** is pinned — POST, literal target, one header
with CRLF, form body in exe key order — but its exact request line is
browser-generated. Any HTTP version, header order, `Accept`/`User-Agent`
value or cookie on the wire stays **OPEN**. Next evidence step: the
hosts-redirect HTTP tap in `docs/web-surfaces.md`, on one qualified purchase
and one coupon/jamcard press, with the request bytes and the server log.

Port: `WebFormNavigation` in `crates/o2jam-net/src/shop.rs` carries the
method, target, the complete header and body. `ScreenGame` builds it on the
live Room MusicShop press and on the 5001 purchase reply; it writes no
socket and claims no request line. Tier-0 guards:
`web_form_navigation_from_music_shop_request_uses_the_exe_post_and_header_tier0`
and
`web_form_navigation_from_item_purchase_request_uses_the_exe_post_and_header_tier0`.
Live guards:
`live_music_shop_room_press_builds_the_exe_web_request_from_the_selection`
and `live_item_shop_purchase_reply_stages_the_exe_web_request_shape`.

## Story 20 — Jamcard entry is a two-arm static shape, not a page

Batch read of the control arm, the state opener and the shared browser arm:
`ev_5dbf9ab7fb424056a174555f840776eb9c7563ba4f7c11bde918be359b39557c`.

`FUN_004f4ac0` (`VA 0x4f4ac0`, file `0xf4ac0`, body ends near
`VA 0x4f4bbc` / file `0xf4bbc`; text
`ev_2037693f298ad505fa81f4d827ae8aa7eb389ac2f2fb5a92c680370c127db437`)
dispatches two full control codes:

| control | literal | VA | file |
|---:|---|---|---|
| `0x1e20200a` | `http://game1.o2jam.com/client/jamcard.asp?` | `0x64b87c` | `0x24b87c` |
| `0x1e20200b` | `http://o2jam.nopp.co.kr/client/coupon2/coupon.phtml?` | `0x64b844` | `0x24b844` |

For either code it copies the literal into a 2048-byte stack buffer, copies
the second string from the calling object (inline when its length word is
below `0x10`, otherwise through the pointer at `+0x68`), then calls
`SendMessageA` with message `0x9093`, zero and a pointer to a zero word on
the stored host window `DAT_00791e68`. Unknown codes get no message at all.
No wire opcode and no page content are read on these arms.

`FUN_004f4bd0` (`VA 0x4f4bd0`, file `0xf4bd0`; text
`ev_c60ba41d872d77c2d4f10e75addf4028bd7785918c01ac8153882c8ce17ce4bb`)
is the state-13 rebuild arm. It reads `.\\Identifaction.ini`, zeroes a
259-byte edit buffer, reads control `0x1e500005`, appends the literal
`USER_INDEX_ID=` (`VA 0x6466c0` / file `0x2466c0`) and the runtime string at
`VA 0x7689c3`, and allocates a `0x101c`-byte object through
`FUN_00581dc0`. Global `DAT_0076fc5c` selects the host: zero is jamcard,
one is coupon; any other value leads to no navigation. The returned window
handle is stored at `DAT_00791e68`. On host-creation failure it releases the
control object and returns. Evidence already cross-checked in
`docs/pins/payment.md` and `docs/payment-back-gift-statics.md`.

A fresh complete initialized-memory sweep (5,251,072 bytes) found no
`ajax_buy.php` and no `ajax_id_check.php` bytes:
`ev_a837a04f574af52827af6083b32b2c9c378c6a4f06211947cff05e9b19003bf5`
and `ev_9c640e6d43a28ff8df3e7d30f24ffa130da18b573bd46260f62f2d054bca70ca`.
This is a negative static result, not proof that the dead page never called
them: a page script could build those names at runtime.

The native side already pins the two literal URLs and selector semantics
(`BillingWebPage::JamCard`, `BillingWebPage::Coupon`, `coupon_host_arm`),
and its stand-in names the missing page body. It has no payment2 control
dispatch for `0x1e20200a/b` and no Jamcard form; the free-pass/coupon buttons
are staged as unwired chrome. So #20's player-visible check is **not closed**
by this read. Next evidence step: one qualified Payment2 press frame naming
which of the two controls the player pressed, then a wired native check
surface behind that control with a labeled OPEN for the page body and ajax
parameters. A hosts-redirect capture can add the encrypted parameter shape,
but cannot invent it from the archived PHP error alone.

### Follow-up: the Jamcard control is wired, the selector latch is pinned

Lane `jamcard-750-row20` closed the "native side has no payment2 control
dispatch and no Jamcard form" gap above.

- `DAT_0076fc5c` has exactly one writer in the image: the coupon command
  `0x1320000a` in `FUN_0048fd20` (VA `0x48fd20`, file `0x8fd20`, store at
  VA `0x490314`), which sends 5015 through `FUN_00491190` (case at VA
  `0x491436`) and then stores `1`. The word is zero-initialised `.data`, so
  Jamcard is the state-13 arm until a coupon press latches the other page.
  Nothing writes it back to zero. Evidence:
  `ev_79e0db5afb3c5787522e3317d8fb9dbe9f124bc1ae5156717b875eeefa382335`,
  `ev_45869e0c5e6601ec5f1ff0f52264894f6cad8283850998b8c46c52aeaf91449b`,
  `ev_78545610d8b7b897e754dfd11cc69b37c1692c1d44957967e61d1758fa5ff8ee`.
- The exe has no Jamcard purchase/check request to port. The `ajax` literal
  sweep returns nothing (`ev_2d109047831d6fea20d5b126b57c84dffcdd1f09f11cdfbfb611dc9f99cdfd74`)
  and the PE import table carries no `Crypt*` entry, so the
  `AES2DecryptString` parameter cannot come from a reply field. The two
  archived endpoints stay page-side, and their shape stays OPEN behind a
  hosts-redirect capture.
- Port: `JamcardPageView` / `JamcardPageOpen` (net contract),
  `window.rs::jamcard_host_arm` + selector, `Payment2Action::OpenPage`
  (control decode), `JamcardCheck` and `paint_jamcard_check_surface`
  (shell surface). `ScreenGame::open_payment2_native_page` connects the
  control press to the surface.
- Guards: tier 0 `jamcard_page_open_appends_the_shared_index_key_verbatim_tier0`,
  `jamcard_host_arm_opens_only_on_the_zero_selector_tier0`,
  `payment2_page_codes_name_the_jamcard_and_coupon_pages`,
  `jamcard_check_carries_the_exe_page_line_and_no_verdict`,
  `jamcard_host_arm_stages_the_exe_page_line_and_queues_no_wire`; tier 2
  `tier_2_jamcard_page_arm_keeps_the_exe_parameter_shape_and_is_wire_quiet`;
  tier 3
  `tier_3_jamcard_host_page_from_boot_inks_the_exe_page_line_and_stays_wire_quiet`.
- Still OPEN: the page body, the purchase/check parameter shape, and the
  request method (the second navigation argument is the calling object's
  `+0x68` member, whose writer is not pinned).
## Story 22 — page-content recovery stays OPEN

Only `client/coupon2/coupon.phtml` has exact captures; the other 15 direct
URL names have none (`docs/web-url-archive-audit.md`, #944/#1149). No exe
read can recover a dead page body. The exact next step is unchanged: for
each named URL, cite a recapture with timestamp, HTTP status, content type
and raw-body SHA-256, or keep the explicit OPEN cell in the inventory
matrix. Failed-navigation behavior is a separate statics item (#944 step 4),
not page-content evidence. This lane adds no port and no guard for story 22.

## Follow-up 2026-12-06: which arms pass a body, and what they put in it

The read above pins the *shape* of a form navigation. A second pass over
every page builder answers the question it left open: which arm passes a
non-empty second string, and what that string contains. The answer is
per-arm, and it is the reason `docs/web-request-contract.md` §5 exists.

| arm | builder | second string | line shape |
|---|---|---|---|
| Room friend list | `FUN_00495710` | null | GET, query in the URL |
| cash charge ×5 | `FUN_0045e010` | `USER_INDEX_ID=<index>` | POST, empty query |
| bingo | `FUN_0045ea60` | `USER_INDEX_ID=<index>` | POST, empty query |
| 1:1 Q&A | `FUN_0045f190` | `USER_INDEX_ID=<index>` | POST, empty query |
| hot-time | `FUN_004c1b90`, `FUN_004f5730` | null | GET, no query, no body |
| event ticket | `FUN_004c1b90` (armed) | null | GET, whole query in the URL |
| payment / gift | `FUN_004f38b0` | index plus bag pairs | POST, empty query |
| Jamcard / coupon | `FUN_004f4bd0` | calling object's `+0x68` | GET, query in the URL |
| music shop | `FUN_004d2ff0` | the `mids/nid/hid/wid` body | POST |

The window procedure `FUN_0057e240` (VA `0x57e240`, file `0x17e240`) is
what fixes the argument order: it reads the creation block as control
pointer, target buffer, second-string buffer, and calls `FUN_0057de00` with
the target first, on `WM_CREATE` and again on message `0x9093`. Evidence:
`ev_968fadaece81a1f01f13f2acb1cda8921ea3d44a03581b81ef56121b24e0b74f`,
`ev_742d04148acd8c5aa09af226bc6c763d47c0a618175c4f33a8f89493531d85a7`.

Port: `PageRequest` (target plus optional body, with `method()`),
`EventPage::request` and `billing_page_request` in
`crates/o2jam-net/src/web_pages.rs`; `wallet::BillingWebPage::url` is gone
because it claimed a query for three arms that keep their key in the body.
Guards: `event_pages_join_the_index_the_way_each_exe_arm_does_tier0`,
`billing_page_request_splits_url_and_body_where_the_exe_splits_them_tier0`,
`result_event_selector_names_only_the_pinned_notice_pages`, and the tier-3
rebuild legs now assert target **and** body. Mutations quoted in
`docs/web-request-contract.md` § Port and guards went red (exit `101`): the
hot-time arm gaining a query, the publisher word selecting another host,
and the payment key moving into the URL.

Still OPEN and unchanged: the browser writes the byte-level request line,
and the page bodies stay missing for every line but the coupon page.

## Coverage and mutation proof

Ledger rows: `FUN_0057de00` is `specced` and its extracted header/method are
`ported` + `pinned`; `FUN_004f4ac0` and `FUN_004f4bd0` are `specced`, with
their existing literal pins in `crates/o2jam-net/src/wallet.rs`. The Jamcard
control-to-form path stays OPEN as described above.

Mutations were run with `scripts/mutate.sh` (one occurrence, compiling
`--to`), and the named guards went red (exit `101`):

- `WEB_FORM_HEADER` CRLF header → `Content-Type: text/plain\r\n`: both
  tier-0 guards failed on `left: "Content-Type: text/plain\r\n"`,
  `right: "Content-Type: application/x-www-form-urlencoded\r\n"`.
- `WEB_FORM_METHOD` `POST` → `GET`: both tier-0 guards failed on
  `left: "GET"`, `right: "POST"`.

The tree was restored clean after each mutation. No issue body was edited,
and no push, merge or issue comment was made by this lane.

## #1282 — the Result event host is created hidden and never shown

Version pin and offset convention are the same as above. Evidence:
`ev_1faf2a79c0b20db1abfcc19868bc3381bea15df420ad850ab0a0e8951ebf65ff`
(Result entry and host creator), `ev_7a4e9611f12157e0900e9bcea4f73ad81ef523d215148cf557143466da00fc81`
(`CStateResult`'s UI-message slot), `ev_9a350a4e4c92ff8c87976de975d04a0e8c09b621588bed5e45e0ed70f606e3a9`
(activation handler) and
`ev_0dfbb60f75f1948d703b35dbfefa6c7bc431d7c9eb0f07709ed42f66b6ed0329`
(the show-both helper's callers).

### The page is created hidden

`FUN_004c1b90` (VA `0x4c1b90`, file `0xc1b90`) is `CStateResult::vftable`
(VA `0x64a224`) slot `+0x10`, the Result entry. After the result panels it
allocates a `0x101c`-byte `CWebHotTimeEventCtrl` (`FUN_00580ab0`) and calls
the one host creator `FUN_0057dac0` (file `0x17dac0`) with the hot-time or
ticket literal. The creator offsets the client rect to screen space and
calls `CreateWindowExA` with class `WebCtrl32` and style `0x80000000` —
`WS_POPUP` **without `WS_VISIBLE`**. The returned handle lands in the shared
slot `0x791e68`. So the page navigates while its window stays hidden; the
three qualified solo boots' GET of `hot_time.php` is that navigation.

### No arm shows it at Result

The window proc `FUN_0057e240` (file `0x17e240`) answers WM_CREATE, WM_DESTROY,
WM_SIZE, `0x9093`, `0x9094`, `0x9098` and sends everything else to
`DefWindowProcA`; showing is therefore a separate `ShowWindow(host, 5)` that
only a show arm performs. Every recorded show site is outside Result:

| site | function | arm |
|---|---|---|
| `0x491010` | `FUN_00490950` | Room `0x1bbd` |
| `0x4cb996` | `FUN_004cb2b0` | MShop `0x1bbd` |
| `0x4f5434` | `FUN_004f53e0` | Payment `0x1bbd` |
| `0x5a8b27` | `FUN_005a8b20` | show both stored handles |

`CStateResult`'s UI-message slot `+0x40` is `FUN_004c36e0` (file `0xc36e0`):
its `0x1bbd` arm stores the "page done" word `+0x10d18 = 1`, focuses the main
window and sets a flag — it never calls `ShowWindow`. The app activation
handler `FUN_005a4b90` (file `0x15a4b90`) shows the stored hosts through
`FUN_005a8b20`, but skips that arm for state ids 10, 7, 5, 3, 4 and 6, and
`STATE_RESULT` is `0x07`. The show-both helper's only callers are the bingo
`0x45ea60`, 1:1 Q&A `0x45f190` and cash-bill `0x45e010` host builders; the
Result arm is not one of them.

### What closes it

One host at a time. The close idiom is `SendMessageA(host, 0x10, 0, 0)`
followed by zeroing `0x791e68`, and `WM_CLOSE` reaches `DefWindowProcA`,
which destroys the window and runs the proc's WM_DESTROY arm. Sites:
`FUN_0048f030` (VA `0x48f030`, CStateRoom exit), `FUN_004c7240` (VA
`0x4c7240`, `CStateMShop` vtable `0x64a51c` slot `+0x04`, state exit),
`FUN_004f3d00` (VA `0x4f3d00`) and `FUN_004f5020` (VA `0x4f5020`), the two
close-then-rebuild billing wrappers
(`ev_42201c9c9bc49cee4070067ba980f5256c14e46eb972faf3ac230b0ef6b9d120`,
`ev_c5a548ff91963c902086239a1e634b6ea0a80c41eb98ac77bbf5f5983e4b626b`).

Contradiction recorded, not silently resolved: `CStateResult`'s exit
`FUN_004c1910` (vtable `+0x04`) and its destructor `FUN_004c1890` do not
name `0x791e68`, so the exe leaves the stale handle in the shared slot and a
later owner of the slot closes it. A single-window client cannot float that
window, so the port ends the mount with the Result scene instead
(`ScreenGame::release_result_event_notice`) and paints nothing while it is
staged (`NativeEventNotice::hidden`).

### Port and guards

`crates/o2jam-shell/src/screens/messenger.rs` carries `NativeEventNotice`
(page plus the visibility its arm gave it): `arm_result_event_notice` stages
it hidden, `stage_native_web_ui_event` stages the sheet pages shown, and
`paint_native_event_surface` inks only a shown host. Guards:

- tier 0 `result_entry_mounts_a_hidden_host_and_the_sheet_arm_shows_its_own`
- tier 3 `tier_3_result_event_host_stays_hidden_and_leaves_with_the_result_scene`
  (owner sequence: song end → Result → BACK at the staged rect 5 → Waiting)
- re-pinned `tier_3_result_zero_selector_pairs_the_tally_wire_with_the_hot_time_frame`
  now asserts the band stays un-inked while the page is still staged.

Mutation proof: `NativeEventNotice::hidden` → `NativeEventNotice::shown`
turns both guards red (assertion, exit `101`).
