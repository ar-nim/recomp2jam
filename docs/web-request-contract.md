# 7.55 web request contract

The request lines the 7.55 client builds for its page-backed surfaces, and
the page-identity test its web controls apply to a finished navigation. This
is the contract the native panel must reproduce; anything not pinned here is
labeled OPEN with its next evidence step.

Oracle: OTwo.exe 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(REA 6.10.1 / Ghidra 12.2). VA minus `0x400000` is the file offset. Port:
`crates/o2jam-net/src/web_pages.rs` (this contract) and
`crates/o2jam-net/src/shop.rs` (music-shop and item-purchase bodies).
The earlier music-shop read is `docs/web-request-shape.md`; it keeps the
per-function walkthrough, this file keeps the contract table.

## The lines, at a glance

```text
POST http://game1.o2jam.com/gamemusic/gamemusic.asp
  Content-Type: application/x-www-form-urlencoded
  mids=<ids>&nid=<ids>&hid=<ids>&wid=<ids>

GET  http://game1.o2jam.com/gamefind_new/gamefine_main.asp?USER_INDEX_ID=<index>&GiftOn=<T|F>
  (no form body, so no content type)

page http://game1.o2jam.com/client/jamcard.asp?USER_INDEX_ID=<index>
  (one query parameter; the exe passes no page parameter of its own, §4)

recognised, never requested: <any address containing "gameUser_list.asp">
```

`gameUser_list.asp` is not a request the exe builds. It is a page the exe
*recognises* after the server navigates to it; see §3.

## 1. Room friend list: `gamefine_main.asp`

`FUN_00495710` (VA `0x495710`, file `0x95710`) assembles one navigation
string and hands it to the friend-list control with a null second string, so
every value travels in the URL. Evidence:
`ev_506dd7ad84903af5ef843a27782ae03fc780016388a33259a602728de362d34d`.

| part | exe source | value |
|---|---|---|
| prefix | literal VA `0x648398` (file `0x248398`) | `http://game1.o2jam.com/gamefind_new/gamefine_main.asp?USER_INDEX_ID=` |
| account index | global buffer VA `0x7689c3` | the auth blob's field `5` text |
| gift arm | literals VA `0x64837c` / `0x648388` (files `0x24837c` / `0x248388`) | `&GiftOn=F` when the gift container is empty, else `&GiftOn=T` |

Value-source detail:

- The buffer at VA `0x7689c3` is a zero-filled `.data` buffer, not a
  literal, which is why it reads as zero bytes in a static dump. The
  auth-blob parser `FUN_005aa8b0` (VA `0x5aa8b0`, file `0x1aa8b0`) copies
  reply field `5` into it with `FUN_005f27f0` (VA `0x5f27f0`, file
  `0x1f27f0`), a plain string copy; the field getter is `FUN_00406030` (VA
  `0x406030`, file `0x6030`). The same parser maps field `0x12` to the
  publisher word `DAT_00768b7c` (`O2JAM` → 0, `PDBOX` → 1, `NATEON` → 2,
  `GAMEANGEL` → 3, `MONAWA` → 4, anything else → 5). Evidence:
  `ev_8feb687654315a658bfbf39707072e202da0c3a07d0e2428e206d79319f5328d`,
  `ev_80ca3c522d29586345d3472e2b1403603ae387b20913a9d561761982372fbe5e`,
  `ev_0b967e936dd5464bef31926fd157e56ea782a6e986008589d2dd2e3d249b351a`,
  `ev_eb7d1b50e84a6660a7e06ca41dccced959ccc068c7da0f1d77467d4c6eee0b74`.
  The 21 references to that buffer are the nine page builders of the
  audit's URL inventory plus this parser, so one value serves every page.
- The same field order is what `AuthParameters::parse` already pins as
  `user_index_id` (`crates/o2jam-net/src/auth_parameters.rs`), so the port
  needs no new wire decode.
- The gift arm is a container test, not a wire field: the exe divides the
  span of the container at `DAT_0076fc8c` by the record stride `0x24` and
  tests for zero. What fills that container stays OPEN.

Encoding: none. The two parts are concatenated with no `&`, `?` or
percent-escaping inserted, and the index text is appended exactly as the
auth blob carried it. A port that formatted the index as an integer, or
escaped it, would change the line.

## 2. Music shop: `gamemusic.asp` with a form body

Navigation arm `FUN_004d2ff0` (VA `0x4d2ff0`, file `0xd2ff0`) passes the
literal at VA `0x64a9e8` (file `0x24a9e8`) plus the body the scene entry
`FUN_004c6d70` (VA `0x4c6d70`, file `0xc6d70`, call at VA `0x4c6dc4`) and
the control arm `FUN_004caa20` (VA `0x4caa20`, case `0xf` at VA `0x4cb012`)
build with `FUN_004d3170` (VA `0x4d3170`, file `0xd3170`). A non-empty
second string makes the navigation a POST with
`Content-Type: application/x-www-form-urlencoded` (`FUN_0057de00`, VA
`0x57de00`, file `0x17de00`); the URL itself never receives a `?`.

Body grammar, in this order, with no trailing separator:

```text
mids=<id>[,<id>...]&nid=<ids>&hid=<ids>&wid=<ids>
```

- Each element is the record's first dword, rendered base-10 signed
  (`__itoa(..., 10)`); one comma (`","`, at VA `0x64aa30`) between elements
  of one list; an empty list leaves an empty value after its key.
- Each list is sorted ascending by `FUN_004d6d10` (VA `0x4d6d10`, file
  `0xd6d10`, an introsort: median-of-three partition, insertion sort for
  runs of 32 or fewer, heapsort fallback) with the comparator
  `FUN_004d0ee0` (VA `0x4d0ee0`, file `0xd0ee0`), which is `*a < *b` on
  signed words. No dedupe step exists between the sort and the
  serialization, so duplicates survive.
- Nothing is percent-encoded: keys, commas, minus signs and digits are
  appended verbatim.

**Record selection is exclusive, not four independent tests** (this
corrects the table in `docs/web-request-shape.md`): the builder walks one
iterator over `DAT_00779530` (`FUN_00454b90` sets it up, `FUN_00453800`
tests the end, `FUN_004537c0` returns the current record, `FUN_00454be0`
advances) and pushes a record's id into the first list that matches, in this
priority order:

| order | key | record word |
|---:|---|---|
| 1 | `mids` | `+0x134 == 0` |
| 2 | `nid` | `+0x148 == 1` |
| 3 | `hid` | `+0x148 == 2` |
| 4 | `wid` | `+0x14c == 1` |

A record whose `+0x134` is zero lands in `mids` even if it also satisfies a
later test. Evidence for the chain, the strides and the ordering:
`ev_6ffa5e3f768e9b04c2e38ba9621c6936a4f79a89187e0c1038cce962cc81a6b9`,
`ev_d7e78f466e828d8b1317a20b9ae430979dba0a01319d03dfdd758829587c7edd`.

What the three flag words *mean* (catalog state, ownership, event class) is
OPEN: the record type is shared by the whole shop and its producer is not
pinned. The port therefore takes the four lists from its caller and claims
only the serialization.

## 3. `gameUser_list.asp`: recognised, never requested

The literal at VA `0x64df20` (file `0x24df20`) is the bare page name; it has
no host, no path and no query, and it is the only occurrence of that page
name in the initialized image (a case-insensitive string search over the
whole inventory returns this one row). Its only code references are two
47-byte comparators:

- `FUN_0057f690` (VA `0x57f690`, file `0x17f690`), friend-list class;
- `FUN_00580d70` (VA `0x580d70`, file `0x180d70`), music-shop class.

Both run the case-sensitive substring helper `FUN_005f7310` (VA `0x5f7310`,
file `0x1f7310`) over the argument they receive and, on a match, write `1`
to control word `+0x1020`. The argument is a navigation address, not a
value the control builds: the comparators are the overrides of a "is this
address my page" virtual, called with the target of a navigation the page
itself started. The sibling comparator `FUN_0057f4e0` (VA `0x57f4e0`, file
`0x17f4e0`) has the identical shape for the exact literal
`http://game1.o2jam.com/billing/imsi/buttons.asp`, which proves the pattern:
the full address is compared only where the exe owns it.

Therefore the full `gameUser_list.asp` URL cannot be pinned from the exe.
No builder, host, path or query exists in `.text`, and the page name cannot
be reached by concatenation either (a joining builder would reference the
same literal). It arrives from the server. Labeled OPEN, next evidence step
the hosts-redirect navigation capture named in `docs/web-surfaces.md` and
#944; a Tier 2 request-line guard for this page is impossible without it.

What the exe does with the page once it loads is pinned:

1. On a completed navigation, `FUN_0057f6c0` (VA `0x57f6c0`, file
   `0x17f6c0`) compares the completed address at `this+0x1c` with the
   requested one at `this+0x81c`, case-insensitively, over the length of
   the completed address.
2. On equality it clears the recognition flags and, when the user-list flag
   `+0x1020` was set, calls `FUN_0057fd60` (VA `0x57fd60`, file `0x17fd60`),
   which reaches `FUN_0057fc50` (VA `0x57fc50`, file `0x17fc50`). That
   function resolves the page's own script function `ReloadConnUserList` at
   VA `0x64df5c` (file `0x24df5c`) through the document script interface
   and calls it with no argument.
3. It then posts notice `0x12` / `0x1bbd` with the requested address — the
   same document-complete notify the billing page uses.

The button-page flag `+0x101c` selects a bigger arm, `FUN_0057fe10` (VA
`0x57fe10`, file `0x17fe10`): it builds one script text —
`var My_planet = "<DAT_0076fc38 + 1>";`, `var My_channel = "<DAT_00769e70 +
1>";`, then per member row `CTuser_id[i]` (the row id text),
`CTuser_index_id[i]` (row `+0x34`), `CTuser_nickname[i]` (row nickname text
with `"` escaped as `\"`) and `CTuser_level[i]` (row `+0x18`), closing with
`CTuser_count = n;` — pushes it through the document script interface, then
installs the `EventBridge` COM object (`FUN_0057f970`, VA `0x57f970`, file
`0x17f970`).

**Contradiction, recorded not resolved:** `docs/web-surfaces.md` describes
the Room friend-list page as the receiver of the `CTuser_*` script. The
injector above is gated on the *buttons* flag, and the relation between the
two flags is not pinned (no writer of `+0x101c` was read). Both pages are
served by the same 0x1028-byte control class, so an instance-level answer
needs a live capture, not more statics.

Evidence: `ev_1b69611d322857013d298016dbff8a96efcb0664a088bdaa771e00cb9521a61c`,
`ev_8f0c84b9ea7c41134c4a93b2d4d2da879ae810954d8003c2f2f505796bfbdeb8`,
`ev_925616b3ac56669a52c3ad1a5076970f3f40160db67524adedab636fc47f367c`,
`ev_5a9184b1fccffc42efb02faccd2691eac8749b5b47167ccaa496190df3c3a175`,
`ev_d656b59429956fb047e71bdf53931fd925925bd43aed26bd20c7a3a91a632eb3`,
`ev_dae4e45f38bd72f36596bc6ce917839ec3c94938b2cd5096f1d44d83c70b7c72`,
`ev_47dde1ab9967ed98d70c51fb14210de71c9faa6c5b795965b286a885b8701b98`,
`ev_9d0a312e7fc1ec27c5dfb9f15256c88802ad3978a55b7a052b98172a5c2774e0`,
`ev_a7e4041684f3af7c67bd102f2ce157bc08b14550e2bfc7c6fcf441ec0bae7a0b`,
`ev_fd660489aaaab606a846989f8e7cb207792e25b7f2c12dd1481e215e719553c9`,
`ev_2890aeeaad8ff7c47d09e57ba1ca278266e3325ca309e88499ebdf0c904bde9b`,
`ev_3503331f01ce508a9aec963f8bdf3a3f51e9d7a4016829198707a2ea50ba0da6`.

## 4. Jamcard page: `client/jamcard.asp`, one parameter

`FUN_004f4bd0` (VA `0x4f4bd0`, file `0xf4bd0`) is the state-13 opener. It
builds one navigation string and creates the web host with it. Evidence:
`ev_79057115f2299e415e8f37b31c99bde3c7be770faa08c83e468db729eade048b`,
`ev_1b9a175d82209b03aa973faa6b60d5026531df8d0267d55fa151a4358f4d288a`.

| part | exe source | value |
|---|---|---|
| prefix | literal VA `0x64b87c` (file `0x24b87c`) | `http://game1.o2jam.com/client/jamcard.asp?` |
| index key | literal VA `0x6466c0` (file `0x2466c0`) | `USER_INDEX_ID=` |
| account index | global buffer VA `0x7689c3` | the account index text, copied byte for byte |
| page selector | `.data` word `DAT_0076fc5c` | `0` = Jamcard, `1` = coupon; any other value opens no page |

Value-source detail:

- The literal ends in `?`, so the query is opened by the key, never by the
  literal. The exe appends the two parts with no separator and no
  percent-escaping, exactly as the Room roster arm does (§1).
- The selector is a one-way latch. Only the coupon command `0x1320000a` in
  `FUN_0048fd20` (VA `0x48fd20`, file `0x8fd20`, store at VA `0x490314`)
  writes it, always `1`; the word is zero-initialised `.data`, so Jamcard is
  the state-13 arm until a coupon press latches the other page. The same
  command first sends `StartPayment` 5015 through the querying arm
  `FUN_00491190` (VA `0x491190`, case at VA `0x491436`), so the coupon press
  is the only one of the two that has a game wire. Evidence:
  `ev_79e0db5afb3c5787522e3317d8fb9dbe9f124bc1ae5156717b875eeefa382335`,
  `ev_45869e0c5e6601ec5f1ff0f52264894f6cad8283850998b8c46c52aeaf91449b`,
  `ev_78545610d8b7b897e754dfd11cc69b37c1692c1d44957967e61d1758fa5ff8ee`.
- The two Payment2 control codes that name the pages are `0x1e20200a` and
  `0x1e20200b` in `FUN_004f4ac0` (VA `0x4f4ac0`, file `0xf4ac0`), which
  re-navigates the stored host. The authored names disagree with the arms:
  the census names `0x1e20200a` `IDC_BUTTON_SPAYMENT2_FREEPASS` and its arm
  opens `client/jamcard.asp`, while `0x1e20200b` is
  `IDC_BUTTON_SPAYMENT2_COUPON` and opens the coupon page. The port follows
  the arm. An unlisted code sends no message. Evidence:
  `ev_79057115f2299e415e8f37b31c99bde3c7be770faa08c83e468db729eade048b`.
- The host creator `FUN_0057dac0` (VA `0x57dac0`, file `0x17dac0`) makes a
  `WebCtrl32` window from the control rectangle, this URL and a second
  string that is the calling object's own member at `+0x68`. `FUN_0057de00`
  (VA `0x57de00`, file `0x17de00`) turns a non-empty second string into a
  POST with `Content-Type: application/x-www-form-urlencoded`. No writer of
  that member is pinned, so this client builds the URL arm only: the
  request method and any body stay OPEN.

### Purchase/check stay page-side

The exe builds no Jamcard purchase or card-check request. A whole-image
string sweep finds no `ajax` literal, and the import table names no
`Crypt*` function (DDRAW, DINPUT, DSOUND, IMM32, WS2_32, WININET, SHLWAPI,
SHELL32, GDI32, ADVAPI32, USER32, WINMM, iphlpapi, VERSION, ole32, OLEAUT32,
KERNEL32), so the `AES2DecryptString` parameter the archived siblings expect
cannot come from any reply field either. Evidence for the negative: the
`ajax` sweep `ev_2d109047831d6fea20d5b126b57c84dffcdd1f09f11cdfbfb611dc9f99cdfd74`.

Therefore the native surface carries the pinned page line and labels the
purchase/check contract OPEN. Its own inputs are ours by design (#750: the
dialog is ours, the wires are the specification).

Contradiction note, recorded not resolved: the archived siblings live under
`popup/Layer_Jamcard/` on `o2jam.nopp.co.kr`, while the page literal names
`game1.o2jam.com`. The sibling adjacency is cross-host, so it is weak
evidence that `jamcard.asp` itself calls those two endpoints.

## Port and guards

`crates/o2jam-net/src/web_pages.rs`:

| item | pins |
|---|---|
| `ROOM_ROSTER_URL_PREFIX`, `ROOM_ROSTER_GIFT_OFF_SUFFIX`, `ROOM_ROSTER_GIFT_ON_SUFFIX` | §1 literals and their order |
| `ROOM_ROSTER_GIFT_ROW_BYTES` | the `0x24` stride of the gift container test |
| `RoomRosterView`, `RoomRosterWebRequest` | the assembled line, one arm per gift state, no body |
| `GAME_USER_LIST_PAGE_SUFFIX`, `is_game_user_list_page` | §3 case-sensitive page identity |
| `USER_LIST_REFRESH_SCRIPT` | the script name the completion arm calls (`file 0x24df5c`), carried into the shell's `RoomFriendConstruction` |
| `JAMCARD_PAGE_URL_PREFIX`, `USER_INDEX_ID_KEY` | §4 literals and their order |
| `JamcardPageView`, `JamcardPageOpen` | the Jamcard page line, one arm, no body |
| `JamcardCheck`, `JAMCARD_CHECK_RECT` | the shell surface: caption, page line, OPEN note |
| `jamcard_host_arm`, `JAMCARD_PAGE_SELECTOR`, `Payment2Action::OpenPage` | §4 selector decode and the two control codes |

Guards (Tier 0, `scripts/t.sh web_pages::tests::<name>`):

- `room_roster_request_names_the_exe_page_and_account_index_tier0`
- `room_roster_gift_arm_follows_the_exe_record_count_tier0`
- `game_user_list_page_identity_is_a_case_sensitive_substring_test_tier0`
- `jamcard_page_open_appends_the_shared_index_key_verbatim_tier0`
- `jamcard_host_arm_opens_only_on_the_zero_selector_tier0` (`window::tests`)
- `payment2_page_codes_name_the_jamcard_and_coupon_pages` (`sheet_controls`)
- `jamcard_check_carries_the_exe_page_line_and_no_verdict` (`messenger::tests`)
- `jamcard_host_arm_stages_the_exe_page_line_and_queues_no_wire` (`game_tests`)
- Tier 2: `tier_2_jamcard_page_arm_keeps_the_exe_parameter_shape_and_is_wire_quiet`
- Tier 3: `tier_3_jamcard_host_page_from_boot_inks_the_exe_page_line_and_stays_wire_quiet`

Seam reason: the exe's web host is dead, so nothing in this client mounts
the page; the pinned builder math is the whole behavior, as for the
music-shop request in `docs/web-request-shape.md`.

Mutation proofs (`scripts/mutate.sh`, tree restored, each exited `101` on an
assertion failure, no `error[`):

- `--from 'pub const USER_INDEX_ID_KEY: &str = "USER_INDEX_ID=";' --to
  '"user_index_id="'` → `left: "...jamcard.asp?user_index_id=12345"`,
  `right: "...?USER_INDEX_ID=12345"`, message `the page literal, the shared
  key and the index text must join in that order`.
- `--from 'pub const JAMCARD_PAGE_SELECTOR: u32 = 0;' --to '= 1;'` → the
  coupon selector opened the Jamcard surface, message `the coupon selector
  must not open the Jamcard surface`.
- `--from 'self.jamcard_check = Some(JamcardCheck::new(user_index));' --to
  'self.jamcard_check = None;'` → `left: None`, `right:
  Some("http://game1.o2jam.com/client/jamcard.asp?USER_INDEX_ID=1147")`,
  message `the surface must carry the exe's page literal and its one
  parameter`.

- `--from '"&GiftOn=F"' --to '"&GiftOn=f"'` → `left: "...USER_INDEX_ID=12345&GiftOn=f"`,
  `right: "...&GiftOn=F"`, message `the navigation must be the pinned prefix,
  the index text and the gift arm, in that order`.
- `--from 'self.gift_rows != 0' --to 'self.gift_rows == 0'` → `left:
  "...USER_INDEX_ID=7&GiftOn=F"`, `right: "...&GiftOn=T"`, message `one gift
  record must select the gift-on arm and close the URL`.
- `--from 'GAME_USER_LIST_PAGE_SUFFIX: &str = "gameUser_list.asp"' --to
  '... = "GAMEUSER_LIST.ASP"'` → `the exe helper is case-sensitive, so the
  upper-case page name must not match`.
- `--from 'target.contains(GAME_USER_LIST_PAGE_SUFFIX)' --to
  'target.to_lowercase().contains(GAME_USER_LIST_PAGE_SUFFIX)'` → `a full
  address carrying the page name must be recognised`.

## OPEN, with next evidence steps

| item | why OPEN | next step |
|---|---|---|
| `gameUser_list.asp` host, path and query | the exe only recognises it (§3) | #944 hosts-redirect capture of the embedded navigation |
| record flag meanings `+0x134` / `+0x148` / `+0x14c` | shared shop record type, producer not pinned | pin the record constructor and its staging site, then the catalog field names |
| producer of the `DAT_00779530` container | 460+ recorded references, no single writer read | follow the shop entry `FUN_004c6d70` staging calls |
| producer of the gift container at `DAT_0076fc8c` | not read | follow the gift-list reply handler |
| writer of control flag `+0x101c` | not read; only its two clearers are pinned | vtable-slot read plus the hosts-redirect capture |
| exact HTTP request line (protocol version, extra headers) | the browser wrote it, not the exe | a capture; the exe pins method, target, body and one header only |
| Jamcard purchase/check request shape (`ajax_id_check.php`, `ajax_buy.php`) | the exe builds neither endpoint; no `ajax` literal, no `Crypt*` import | a hosts-redirect capture of the embedded navigation, or a surviving page script with the parameter names |
| Jamcard navigation method and body | the second argument is the calling object's `+0x68` member and no writer is pinned | vtable/ctor read of that class, then one qualified capture |
| who latches `DAT_0076fc5c` back to zero | no writer found; the coupon command writes `1` only | a capture across a coupon press and a later Jamcard press |

A note on the row's brief: `docs/web-pages.md` does not exist in this repo.
The page inventory is `docs/web-url-archive-audit.md` (16 URL templates on
six hosts, 12 path templates); no `103/103` classification table was found.
