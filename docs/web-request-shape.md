# 7.55 web request shape — music shop and `gameUser_list.asp` (#1151)

Scope: OTwo.exe SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
REA 6.10.1 / Ghidra 12.2. All function addresses below are VAs; file offsets
are VA minus `0x400000` and were checked with REA's address mapping.
Decompiled exports live under `~/scratch/web-gameuser/decomp/`.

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
each record, the exe tests fields at record offsets `+0x134`, `+0x148` and
`+0x14c`, and pushes the first word of the current record object into:

| key | selection read in the builder |
|---|---|
| `mids` | `+0x134 == 0` |
| `nid` | `+0x148 == 1` |
| `hid` | `+0x148 == 2` |
| `wid` | `+0x14c == 1` |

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

## `gameUser_list.asp`: suffix only, full URL OPEN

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

Therefore the **full URL for `gameUser_list.asp` is OPEN**: no exe builder,
host, path or query shape can be cited. Next evidence step is a hosts-redirect
capture of the embedded browser navigation to that suffix (the #749 rung),
plus the page body, to name the host and path; a static sweep of computed
string arguments to `FUN_005f27f0` is the fallback if a builder exists.
No full URL is invented in the port.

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
