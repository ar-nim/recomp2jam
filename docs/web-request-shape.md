# 7.55 web request shape — music shop and `gameUser_list.asp` (#1151)

Scope: OTwo.exe SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
REA 6.10.1 / Ghidra 12.2. All function addresses below are VAs; file offsets
are VA minus `0x400000` and were checked with REA's address mapping.
Decompiled exports live under `~/scratch/web-gameuser/decomp/`.
The contract table for every page-backed request line, and what stays
OPEN, is `docs/web-request-contract.md`; this file keeps the
per-function walkthrough.

## Music-shop navigation: one URL, one POST body

`FUN_004d2ff0` (VA `0x4d2ff0`, file `0xd2ff0`) passes the literal at VA
`0x64a9e8` (file `0x24a9e8`) to `FUN_0057dac0` (VA `0x57dac0`, file
`0x17dac0`). The literal is exactly:

`http://game1.o2jam.com/gamemusic/gamemusic.asp`

The string inventory reports a neighbouring "@" at VA `0x64a9e7`; the call
site pushes `0x64a9e8`, so the navigation target starts at `h`. Evidence:
`ev_03a56736d38489e2fd76f231e75b8c01b2024cae06d58caea5f1c965cadebe1b`
(batch export), `ev_9e6e6b560da4b8018be1581a493cdf7b760e6d684f3ed3bbad3b64094e22c36c`
(instruction read), `ev_03b7cdf2fc709dd85ff01a0cbb0101ae2e9782cf325f765fc1a4698fd20225ce`
(literal), `ev_9b23e00b95c161554b592bfa6aecf325cf2297de35f1f30cb2bf08b7516bd696`
(file offset).

`FUN_0057dac0` copies that URL into one 2048-byte buffer and a second string
into the next 2048-byte buffer of the `WebCtrl32` creation parameters. On
`WM_CREATE`, `FUN_0057e240` (VA `0x57e240`, file `0x17e240`) forwards the two
buffers to `FUN_0057de00` (VA `0x57de00`, file `0x17de00`). The second string
is a **form POST body**, with the literal content type
`application/x-www-form-urlencoded`; when it is empty no body is passed. The
base URL is never joined to it with `?`, so the full request target is the
literal above and the four keys below travel in the body. This settles the
method and target page that were OPEN in `docs/web-url-archive-audit.md`.
Evidence: `ev_bdce8cdad1f9862334c4bd0971d861fd2126e1f2a2d42476dc8bad329925195c`,
`ev_e72174eb29ab06d9730a83e5ca07add99dd63163e9cdf7b14f392dd80b7231f4`,
`ev_0510bdcf15e9daf2e07258a78df06aec70993b54d6049af0e13517eac906dfef`.

## Form body: `mids` / `nid` / `hid` / `wid`

`FUN_004d3170` (VA `0x4d3170`, file `0xd3170`) builds the body in this exact
order and with no trailing separator:

`mids=<comma-separated decimal ids>&nid=<comma-separated decimal ids>&hid=<comma-separated decimal ids>&wid=<comma-separated decimal ids>`

Each element is a 32-bit word rendered with base-10 `itoa`; elements inside a
list are separated by one comma; an empty list leaves an empty value after
its key. Before serialization each list is sorted ascending with the
comparator at `FUN_004d0ee0` (VA `0x4d0ee0`, file `0xd0ee0`) via the sort
driver `FUN_004d6d10` (VA `0x4d6d10`, file `0x16d10`). No duplicate removal
is claimed from this read.

The four lists are gathered from the record iterator at `DAT_00779530`. For
each record the builder pushes the first word of the current record object
into the **first** list whose test matches; the tests are one `if` / `else
if` chain, so a record that satisfies several of them lands in the earliest
one:

| order | key | selection read in the builder |
|---:|---|---|
| 1 | `mids` | `+0x134 == 0` |
| 2 | `nid` | `+0x148 == 1` |
| 3 | `hid` | `+0x148 == 2` |
| 4 | `wid` | `+0x14c == 1` |

This corrects an earlier reading of the same function as four independent
tests (2026-12-06, evidence
`ev_6ffa5e3f768e9b04c2e38ba9621c6936a4f79a89187e0c1038cce962cc81a6b9`);
the chain, not the set, is what a port must reproduce. The ascending sort
is `FUN_004d6d10` with the comparator `FUN_004d0ee0` (`*a < *b` on signed
words), and no dedupe step sits between the sort and the serialization
(`ev_d7e78f466e828d8b1317a20b9ae430979dba0a01319d03dfdd758829587c7edd`).

What those ids mean on the server side, and which catalog row produces each
record, stay **OPEN**. Next evidence step: pin the record type constructed by
`FUN_00454b90` (VA `0x454b90`, file `0x54b90`) and trace the producer of
`DAT_00779530` into catalog staging; do not name the fields from the query
keys alone.

Evidence: `ev_f168e60ea11189e70d572607e63578ce8a3145ff495a11d96563d7ca66eca495`
(prior read), `ev_03a56736d38489e2fd76f231e75b8c01b2024cae06d58caea5f1c965cadebe1b`
(batch export), `ev_165c35fc50da88327ed97e5f77f5df6b3051e0d55fab97383a42886ecedd457e`
(`mids=` literal), `ev_c0a176c8accdb73142e512861ea1e862c26e97456be1dc48bdf77f61c37506ab`
(sort helpers), `ev_de14819bcd60d268d9573aaaa15e1906f38266180ef623a7d538024cfb7bb05e`
(record iterator).

## `gameUser_list.asp`: a page identity, never a request (2026-12-06)

The provider string inventory has one direct literal, `gameUser_list.asp` at
VA `0x64df20` (file `0x24df20`). Its two exact references are interior
instructions in `FUN_0057f690` (VA `0x57f690`, file `0x17f690`) and
`FUN_00580d70` (VA `0x580d70`, file `0x180d70`); both call the substring
helper `FUN_005f7310` and set object word `+0x1020` to one on a match.
Neither builds a URL, chooses a method, or supplies a query. The inventory
search for `user` plus the regex search for user/list page names found no
host or path fragment for this page. A complete initialized-memory byte sweep
for the ASCII page name found exactly one occurrence, at VA `0x64df20` (file
`0x24df20`); evidence `ev_32854bfc2840d064db5a28f43dfa209b01bca29592108e3e459f8531ac9c3696`.

The deeper read settles what the suffix is *for*, and it is not a builder.
The argument both comparators receive is a **navigation address**, and the
flag they set drives a navigation-complete arm: `FUN_0057f6c0` (VA
`0x57f6c0`, file `0x17f6c0`) compares the completed address with the
requested one and, when the user-list flag was set, calls
`FUN_0057fd60` → `FUN_0057fc50`, which invokes the page's own script
function `ReloadConnUserList` (literal at VA `0x64df5c`, file `0x24df5c`,
in the same `.rdata` cluster as the page name). The sibling comparator `FUN_0057f4e0` (VA `0x57f4e0`) has the
same shape for the exact `billing/imsi/buttons.asp` literal, which shows the
pattern: the exe compares a full address only where it owns that address.
The full read, the `CTuser_*` injector gated on the separate `+0x101c` flag
and the OPEN list are in `docs/web-request-contract.md` §3. Evidence:
`ev_1b69611d322857013d298016dbff8a96efcb0664a088bdaa771e00cb9521a61c`,
`ev_8f0c84b9ea7c41134c4a93b2d4d2da879ae810954d8003c2f2f505796bfbdeb8`,
`ev_925616b3ac56669a52c3ad1a5076970f3f40160db67524adedab636fc47f367c`,
`ev_5a9184b1fccffc42efb02faccd2691eac8749b5b47167ccaa496190df3c3a175`,
`ev_a7e4041684f3af7c67bd102f2ce157bc08b14550e2bfc7c6fcf441ec0bae7a0b`.

Therefore the **full URL for `gameUser_list.asp` is OPEN**: it is not an exe
request at all. No exe builder, host, path or query shape can be cited, and
the page name cannot be assembled by concatenation either, because a
joining builder would reference the same single literal. Next evidence step
is a hosts-redirect capture of the embedded browser navigation to that
suffix (the #749 rung), which names the host, path and query the *server*
produced. No full URL is invented in the port; what the port does pin is the
page identity and the refresh consequence
(`crates/o2jam-net/src/web_pages.rs`).

Evidence: `ev_52381b8650dd27228056f01446653508432d218f4b32715da662d07d47123e66`
(string), `ev_fd660489aaaab606a846989f8e7cb207792e25b7f2c12dd1481e215e719553c9`
(xrefs), `ev_d8678b74be6dad67b14660edcc223fbd602fd08c40f80c9385d6ced517135868`
(batch export of both consumers), `ev_d8ef36337a1182d23fb478c4050a73f188e1158aeb87e9db751eb103452072f9`
(`user` inventory).

## Which exe arm feeds the navigation (#1151 live caller, 2026-12-05)

`FUN_004d2ff0` (VA `0x4d2ff0`, file `0xd2ff0`) is the navigation
arm itself: it sets a `SetRect` box to `(4,0)-(384,541)`, calls
`FUN_0057dac0` with the literal URL and a second string received
from its caller, and clears one state word when host creation
succeeds. Evidence: batch `ev_862f2fd8aff50ffaea938f33f74373408d2d2602b73efec531028ccb6b9e3f18`,
function read `ev_1306505e3b867842d007a53ee0886bfcfbcc8a87671a2dc91f3d25bea1baf161`.

The music-shop **scene entry** `FUN_004c6d70` (VA `0x4c6d70`, file
`0xc6d70`) calls the form builder `FUN_004d3170` at VA `0x4c6dc4`
(file `0xcdc4`) before eligibility, state setup, and the TOP100
property reset. The **control arm** `FUN_004caa20` (VA `0x4caa20`,
file `0xcaa20`) rebuilds the same body in its `0xf` case at VA
`0x4cb012` (file `0xcb012`) and clears state `+0x450`. These are the
two static callers of the builder (caller read
`ev_a6808c6a97edd3e5e21ea970183b2a388d2987453b49b8f9fe7eb72614f4a8fe`;
entry read `ev_d97a8d35fe7039f507f352b3d8bca9f0d537cf3b7dec46f77706790a810fa29f`;
control read `ev_b08f8cce2220d3d2b194f72d67bc9072896c3c3a9a481f9d96578114ab0dafbc`).

Which caller invokes `FUN_004d2ff0` is **OPEN**: Ghidra reports no
incoming call or data reference to that VA (`ev_88933a6ade6ff74715cb02442acc57e4b85144e762727fb47944874d0c5d850e`,
`ev_fe35769dcc66212dfc9b0a2cd94bb8e291c8763498763f586d93b26fb673e1bb`),
and a byte sweep found no stored address. The function is therefore
most likely reached through a runtime vtable; no slot is claimed.
Next evidence step: identify the `WebCtrl32` vtable slot used by
`FUN_004c6d70` and pin the dispatch site or catch the navigation in
a Wine trace.

Our live caller uses the room MusicShop tab press, which enters the
same side screen through `ScreenGame::enter_room_side_with_enter_shop`.
`ScreenGame::stage_music_shop_web_request` builds the query from the
current cart selection: only `mids` has a shell-side source, so
`nid`/`hid`/`wid` stay empty instead of inventing meanings for the
exe's record fields. Tier-3 guard:
`live_music_shop_room_press_builds_the_exe_web_request_from_the_selection`.

## Item-purchase web request (#1136, 2026-12-06)

This is the item-shop purchase arm, not the music-shop arm above. It is a
static-first read: REA 6.10.1 / Ghidra 12.2 on the pinned 7.55 oracle, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`. VA minus
`0x400000` is the file offset. All behavior below is described in our own
words; no decompiled listing or original bytes enter the repo.

### Confirm → payment selector

The purchase confirm reaches the UI event `0x1398` (5000). The dispatch arm
`FUN_0049d560` (VA `0x49d560`, file `0x9d560`) tests that id at VA `0x49d610`
(file `0x9d610`) and reads object word `+0x25a4`. Its `1` arm calls
`FUN_0053d320(0, 3)` at VA `0x49dd9b` (file `0x9dd9b`), then posts state `0xc`
at VA `0x49dda8`; its `2` arm passes `2` instead at VA `0x49ddb9`. The tiny
setter (VA `0x53d320`, file `0x13320`) writes its first argument to
`DAT_0067e318` and its second to `DAT_0067e31c`. So the item-purchase branch
selects payment mode `0`, while the gift branch selects `2`. Evidence:
`ev_1bffd6268b1a304857afc9096221be04886a4f66562abf82983a926a9ed40537`
(confirm assembly), `ev_35bb37249d809da911f1927a7b74ea5284033509f79fa07ad498f41ce9b570e5`
(confirm decompile), `ev_bcd8476435deb800075e9238a037da768b6a923797d3ceac08dd7ec75aaadca8`
(setter callers). The 5001 answer handler `FUN_00560d70` (VA `0x560d70`,
file `0x160d70`) later resets the selector to `0` and posts UI event `0x1393`;
this lane does not claim that handler is the only selector writer
(`ev_eaf4992fb1d80b390c26c09e2b9f7e891886cedba047937fee42cae1bb85b8e6`).

### The page builder and its navigation

`FUN_004f3590` (VA `0x4f3590`, file `0xf3590`) is the `STATE_PAYMENT` enter
arm. It calls `FUN_004f4330` at VA `0x4f381a`, the request builder
`FUN_004f38b0` at VA `0x4f3825`, and the host/navigation arm `FUN_004f3b30`
at VA `0x4f3830`. Evidence:
`ev_11e3237b1de1038f0eae2312a77037e6be07762cd9447dc045893184cf7ceb90`
(entry assembly), `ev_29c870adff532ea10fc364e68c8cbd07737e2488cf19cbedfa88e3339a842aa7`
(batch decompile of the three sites).

`FUN_004f38b0` (VA `0x4f38b0`, file `0xf38b0`) writes two separate strings on
the state object. The navigation target at `+0x68` receives the literal at VA
`0x64b670` (file `0x24b670`):

`http://game1.o2jam.com/np/billing/payment/payment_input.aspx?`

The trailing `?` is part of the pinned navigation literal. The form string at
`+0x84` receives `USER_INDEX_ID=` (VA `0x6466c0`, file `0x2466c0`), then the
string at VA `0x7689c3`, then the bag pairs built by `FUN_0053d340`.
Assembly: literal pushed at VAs `0x4f391b`/`0x4f393a` into `this+0x68`; key at
`0x4f3948`/`0x4f3973` into `this+0x84`; value at `0x4f3978`/`0x4f39a3`;
bag call at `0x4f39af`; append at `0x4f39e7`. The gift branch repeats the
same shape with its own URL at VAs `0x64b638` and calls at `0x4f3a11`–
`0x4f3add`. Evidence: `ev_869b49b7692e197c1ca821cbfdff3adc9e6946cee5700096fb2d6da7d6332b59`
(builder assembly), `ev_9223ec8f4e18b5f9e31dde1bac0d1d661afc8b86e210ee0c42458c4f05afd570`
(URL literal bytes), `ev_37ad50e79747a2cdd305172be461a9b208f05800e9f4e15b9b6e69adc7cd2a45`
(`USER_INDEX_ID=` and flag-prefix string inventory).

`FUN_004f3b30` (VA `0x4f3b30`, file `0xf3b30`) resolves control `0x1d500005`
(`IDC_IMAGE_SPAYMENT_WEB`, rect `(26,61)-(773,481)` from
`docs/parity/payment.md`) and passes the two CString bodies `+0x6c` (URL) and
`+0x88` (form string) to `FUN_0057dac0`. `FUN_0057de00` (VA `0x57de00`,
file `0x17de00`) sends a non-empty second string as a form POST with
`Content-Type: application/x-www-form-urlencoded`, so the `USER_INDEX_ID` and
bag keys travel in the body, not appended to the URL. Evidence:
`ev_29c870adff532ea10fc364e68c8cbd07737e2488cf19cbedfa88e3339a842aa7`
(host decompile), `ev_b0d4f8f86078d9af4ddc9ace84c08b5f6634fe9402c5f2845478c202efe68005`
(navigation writer).

### Bag pairs in the form body

`FUN_0053d340` (VA `0x53d340`, file `0x13340`) iterates the bag container
whose pointer the caller supplies in `ECX` (`DAT_0077cce8` at VA
`0x4f39af`). Each record has a kind word at `+0`, an id dword at `+4`, and a
flag byte at `+2`. For kind `0`, `1`, `2` it renders one decimal id pair and
one character flag pair, using the same per-kind counter that starts at `1`:

| record kind | id key | flag key | record fields |
|---:|---|---|---|
| `2` | `&tidN=<id>` | `&tflagN=<flag>` | word `+0 == 2`, id `+4`, byte `+2` |
| `1` | `&sidN=<id>` | `&sflagN=<flag>` | word `+0 == 1`, id `+4`, byte `+2` |
| `0` | `&aidN=<id>` | `&aflagN=<flag>` | word `+0 == 0`, id `+4`, byte `+2` |

Key prefixes are at VAs `0x64caf8` (`&tid`), `0x64cb00` (`&sid`), `0x64cb08`
(`&aid`), `0x64cae0` (`&tflag`), `0x64cae8` (`&sflag`) and `0x64caf0`
(`&aflag`). The two formats at VAs `0x64cad8` and `0x64cad0` put a decimal
id and a single character after `<prefix><counter>=`. Rendering happens at
VAs `0x53d543`/`0x53d552`, `0x53d646`/`0x53d652` and `0x53d79a`/`0x53d7fb`.
The three per-kind strings are concatenated kind `2`, then kind `1`, then
kind `0` at VAs `0x53d877`/`0x53d8b6` and `0x53d8e0`/`0x53d910` through
`FUN_00500860` (VA `0x500860`, file `0x100860`). Within one kind the bag
order is preserved; no sort is read on this arm. Evidence:
`ev_69cd99e372194121b3e7ae76a07429a771022b75e53325e33052c37e944f97a6`
(bag builder assembly), `ev_414b8d147a1ba74d5c8dd873d796da98fec2ff44ea2c918ab345b9c76769f6b2`
(bag builder and string-helper decompile), `ev_d3eadac3ec096d3da2d3eeabc868a26a56d32b6dc65f2d9aa5ba7bd790bcac20`
(key bytes), `ev_263588d8d13b00d3db96354fec8238b7afff60a592a612e088f6c94956da1a8a`
(format bytes), `ev_42392bdebfaeeac48f89aab80395848efe0f93e68bf2c312a8b05a65350edc5d`
(concatenation helper assembly).

### What this read does not settle

- The buffer at VA `0x7689c3` is now pinned, and it is a buffer, not a
  literal: a zero-filled `.data` region. The auth-blob parser `FUN_005aa8b0`
  (VA `0x5aa8b0`, file `0x1aa8b0`) copies reply field `5` into it with the
  string copy `FUN_005f27f0` (VA `0x5f27f0`, file `0x1f27f0`; field getter
  `FUN_00406030`, VA `0x406030`). Field `5` is the same `user_index_id` that
  `AuthParameters::parse` already decodes, so `USER_INDEX_ID=` carries the
  account index text verbatim, with no escaping. The source of the flag
  byte at bag record `+2` stays **OPEN**. Evidence:
  `ev_8feb687654315a658bfbf39707072e202da0c3a07d0e2428e206d79319f5328d`,
  `ev_80ca3c522d29586345d3472e2b1403603ae387b20913a9d561761982372fbe5e`,
  `ev_0b967e936dd5464bef31926fd157e56ea782a6e986008589d2dd2e3d249b351a`,
  `ev_eb7d1b50e84a6660a7e06ca41dccced959ccc068c7da0f1d77467d4c6eee0b74`;
  see `docs/web-request-contract.md` §1. No value is invented here.
- `FUN_004f3590` has no resolved static caller: Ghidra reports no direct
  incoming call (`ev_a656317716aeaca04100d76d4f54dd141d1bb180ace69439d04554e783e313bb`).
  The state enter is most likely vtable-dispatched; the slot stays OPEN.
  Next step: pin the `CStatePayment` vtable entry, or catch the navigation in
  a Wine trace. The builder and host sites above are pinned independently of
  that slot.
- No HTTP request line was captured for this arm. The port pins the request
  **shape** (target, content type, key order) only; it does not emit a live
  browser navigation.

### Port

`crates/o2jam-net/src/shop.rs` carries `ITEM_PURCHASE_URL`,
`ITEM_PURCHASE_CONTENT_TYPE`, `ItemPurchaseBagKind`, `ItemPurchaseBagEntry`,
`ItemPurchaseQuery` and `ItemPurchaseWebRequest`. `ScreenGame` stages the
request on the 5001 purchase reply, before the cart clears; no user-index or
bag value is invented on that path until the OPEN sources above are settled.
The tier-0 guards pin the URL, content type, `USER_INDEX_ID=` prefix, the six
key names and the `tid`/`sid`/`aid` group order. The live guard names the boot
→ Room → Item Shop → purchase reply → staging chain.

## Port and mutation proof

`crates/o2jam-net/src/shop.rs` carries `MUSIC_SHOP_URL`,
`MUSIC_SHOP_CONTENT_TYPE`, `MusicShopQuery` and `MusicShopWebRequest`. The
request builder is a Tier 0 seam: the native web host is dead, so no live
caller can mount the page; the guard names the pure builder math and its exe
site. `From<&MusicShopQuery>` and `Default` give the port non-test callers.
Guards: `music_shop_navigation_names_the_exe_host_and_path_tier0`,
`music_shop_request_posts_the_pinned_form_content_type_tier0`,
`music_shop_form_body_uses_the_four_exe_keys_in_order_tier0`,
`music_shop_form_body_sorts_ids_and_keeps_each_comma_tier0`,
`music_shop_form_body_has_empty_values_for_all_empty_lists_tier0`.

The named `favouritelist.asp` surface has **no exe builder**: an initialized-memory
byte sweep and the nine host-creator callers find no such page. No URL, method or
parameters are ported for it; full read and next evidence step in
[`docs/web-favouritelist.md`](web-favouritelist.md).

Run mutations (`scripts/mutate.sh`, one occurrence each, restoring and
rebuilding after each):

- `--from '"mids="' --to '"mids?"'`: both key guards failed with
  `left: "mids?7&nid=8&hid=9&wid=10"`,
  `right: "mids=7&nid=8&hid=9&wid=10"`; script exit `101`, tree clean.
- `--from 'sorted.sort_unstable();' --to 'sorted.sort_unstable_by(|a, b| b.cmp(a));'`:
  the sort guard failed with `left: "mids=9,3,3&nid=&hid=&wid="`,
  `right: "mids=3,3,9&nid=&hid=&wid="`; script exit `101`, tree clean.
