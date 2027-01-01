# STATE_MUSICSHOP screen (7.55) — evidence log

Song shop (`CStateMShop`, `0x6B`; `jsBuyMusic` bridge, shared
`Payment` backends, album art). Read-only walks below; offsets are
file offsets unless marked VA. Version pin for all EXE rows:
`AngelO2Jam.exe` 5,029,888 B, SHA-256 `83a04541…72c823b`.

## Block walk (2026-11-09, `ControlList_Interface.txt`)

Slot 1595 (`Interface1.opi`, data offset 74438614, 90472 B, 1979
CP949 lines), lines 810–1007: header `STATE_MUSICSHOP 0X6B 0X03`,
`{`, `BOUND "State_MShop.bnd"`, then entries:

| Codes | Entries | Art |
|---|---|---|
| `0X1A000000` | `IDC_STATE_MSHOP` (self) | — |
| `0X1A100001` | `IDC_BACK_MSHP_1` | `State_MShop.ojs` |
| `0X1A500002` | FRONT_BG | `MShop_Front_BG.ojs` |
| `0X1A200003` | OPENVIEW (preview OPEN) | `MShop_Btn_OpenView.ojs` |
| `0X1A500004..07` | box-line frames | matching `.ojs` |
| `0X1A200008..09` | EXIT / CASHFILLUP | `MShop_Btn_Back/CashFillup.ojs` |
| `0X1A20000A..0D` | MSALL/MYALL pagers | matching `.ojs` |
| `0X1A20000E..0F` | DOWN_START/CANCEL | matching `.ojs` |
| `0X1A201010..15` | NEW/GOLD/BLACK/BLUE/RED/SILVER filters | matching `.ojs` |
| `0X1A200016..18` | TITLE/PLAYTIME/DOWNSTATUS sorts | matching `.ojs` |
| `0X1A400019..021` | money + download texts | — (captions OPEN) |
| `0X1A500022..024` | progress bars | matching `.ojs` |
| `0X1A500025..02C` | page numbers | `MShop_PageNumber.ojs` |
| `0X1A01802D..031` | song-row slots | — |
| `SET 0x15 0X00018000` | 21 shop rows: MusicBox, IMAGE (art-less), New, Color, TITLE/ISBUY/ARTIST/EDITOR/GENRE/BPM/DIFF, WON icons/arrows/prices, GEM_BUY/WON_BUY | `MShop_MS_MusicBox/New.ojs`, `MShop_Btn_MS_Color/Arrow/Won.ojs`, `MShop_Btn_MS_Gem_Buy/Won_Buy.ojs` |
| `0X1A019047..052` | owned-row slots | — |
| `SET 0x05 0X00019000` | 5 owned rows: CHECK/COLOR/TITLE/TIME/DOWNSTATUS | `MShop_Btn_MY_DN_Check.ojs`, `MShop_MMY_Color/DNStatus.ojs` |
| `0X1A600058..059` | cart/download positions | — |
| `0X1A50005A..05C` | cart back + money | `MShop_Cart_Back.ojs` |
| `0X1A20005D..05F` | BUYITEM + cart pagers | matching `.ojs` |
| `0X1A01B060..064` | cart slots | — |
| `SET 0X05 0X0001B000` | 5 cart rows: NUM/TYPE/ITEMNAME/PRICE/DELETE | `Shop_Cart_TypeImage.ojs`, `Shop_Btn_CartDelete.ojs` |
| `0X1A50006A..06D` | cart page numbers | `MShop_PageNumber.ojs` |
| `0X1A50006E..070` | lightboard/tooltip | — |
| `0X1A400071..072` | totals | — |
| `0X1A200073..075` | gift/show filters | `MShop_Btn_Cart_GiftItem.ojs` |
| `0X1A600076..07A` | delete tabs | `MShop_DeleteTab.ojs`, `MShop_Btn_MDelete*.ojs` |
| `0X1A30007B` / `0X1A20007C` | search edit / button | `MShop_Btn_Search.ojs` |
| `0X1A20007D..084` | TOP100 + key/title/diff/bpm/price + SELECTALL | matching `.ojs` |
| `0X1A500085..08A` | notice/messenger/alarm | `Lanking_NoticeBoard.oji`, `Btn_Conference/Messenger.ojs` |

CP949 comments: web-removal markers (`뮤직샾 웹제거`, "music-shop web removal") and `ADD MUSIC DELETE` — shop surface area shrank before 7.55; dead entries stay unimplemented.

## Bind file

`State_MShop.bnd`: slot 1419, offset 63271746, 2214 B body =
`4 + 2 + 138×16` exact → magic `FFFFFFFF` + u16 count + 138
rects of 16 B (`docs/file-formats/opi.md` envelope). Ordinal
pairing (`(code & 0xFFF) − 1`, memory `[0c6c3]`).

## Entry and exit evidence

Inbound `IDC_BUTTON_SROOM_MUSICSHOP 0X13200037`
(`Room_MusicShop.ojs`, STATE_ROOM): a Room button names the song
shop. EXIT/CASHFILLUP/TOP100/conference buttons on the shop side.
No transition claimed from buttons alone; dispatch calls unknown.
The visible BACK plate is bnd code `0x1A200008` at
`(711,569)-(794,593)` (same rect as the Room BACK plate). Its click
now leaves the side screen locally; no 5007 ExitShop body is sent
because no qualified BACK tap has pinned one (#399 wire arm OPEN).

## Screens (implemented)

Shell screen + paint + flow + live staging — DONE
   (`Screen::MusicShop` is the scene-art slot behind the side overlay;
   the flow transition map has no edge into `Screen::MusicShop`, so the
   flow paint arm is unreachable/dead and was removed (ticket #181).
   The canonical, live path is `SideScreen::MusicShop` — `visit_side`
   stages art and `paint_side` paints the board/cart; clicks route
   through `click_music_shop`. `MUSIC_SHOP_BIND_FILE` (side.rs) is the
   sole bind-file constant; the duplicate `MUSICSHOP_BIND_FILE`
   (avatar.rs) was unused and removed (ticket #181).)

## Ticket #21 (2026-11-12)

Five songs per page under the staged `MS_EX_1..5` hit areas
(`0x1A01802D..0x31`, 353x86 tiling the song box on the staged
dump). Row TITLE/ARTIST/EDITOR/GENRE/BPM cells ink the staged
`MMS` TEXT templates (`0x36`/`0x38..0x3B`, row-local, tiled over
the staged slots) from the parsed `OJNList.dat` catalog; the
ISBUY cell (`0x37`) names the fetched 4031 flags (`FREE` when the
server frees every song, `OWNED` when the server lists the song —
format ours-by-design, values DATA). GEM_PRICE/WON_PRICE cells
(`0x40`/`0x45`) and the DIFF cell (`0x3C`) stay blank: no price
or level→cell source is pinned (next step: gateway replay
pinning the price words plus a rig capture of the DIFF cell at a
known song). TITLE/DIFF/BPM sorts (`0x80..0x82`) reuse the
catalog sort keys; P1 pins a per-key direction word flipped on every
press (`+0x194 + index*4`), so repeated presses alternate the order.
The config-sourced initial value stays OPEN. The TOP100 arm (`0x7D..0x84`) stages its
chrome and records its pressed control (#408 below); ranking
contents stay OPEN. PRICE (`0x83`) semantics, 3KEY/7KEY filters,
MYALL owned-list pager, search, gift, and download stay
display-only OPEN (next step: SendInput sweep on the live board
per the `~/scratch/planet-verify/` recipe). Per-row GEM_BUY/
WON_BUY (`0x41`/`0x46`, row-local, tiled per slot) and the cart
BUYITEM (`0x5D`) do **not** queue a purchase frame: P2 pins one empty
5015 on the BUYITEM press, after the web-busy, bag-count, cash and gem
gates; the row-buy arm only stages the bag and invokes the BUYITEM
marker. The 5010 constants are a reply case and a separate web/event
queue (`ev_afd43052942e55fb28ba7a0f007464e2ca9544255c9b75ccc40f1b9cf88cf319`);
the 5011 answer shape stays untraced.

## Row-pick chrome (#526, 2026-11-20)

The `MS_EX` row slots (`0x1A01802D..31`) and their text templates are
already staged bound rects; a row pick stages the song in the cart
(commit `9f4721e`). The exe press frame is still OPEN (`E-T`), so the
visible feedback is explicitly ours-by-design: `MusicShopState` records
the last picked row, and `paint_music_shop_row_selection` draws a narrow
stripe inside that row's staged rect before the catalog text inks. A
sort or page turn clears the row; no wire send or ownership claim is
attached. Guard: `music_shop_row_pick_inks_the_staged_row_chrome` (red
before the painter was wired: no pixel delta in the picked row).

## TOP100 board chrome (#408, 2026-11-20)

The `0x1A20007D..0x84` arm stages eight `State_MShop.bnd` rects:
TOP100 `(248,0)-(347,37)`, 3KEY `(18,84)-(75,105)`, 7KEY
`(75,84)-(133,105)`, the four header sorts (TITLE/DIFF/BPM at
`0x80..0x82` keep their wired actions; PRICE `0x83` at
`(310,84)-(372,105)`), and SELECTALL `(436,31)-(488,51)`. A press on
the arm now hit-tests through `music_shop_action_at`; the three
sort codes keep their existing actions, and the other controls
record a client-only `Top100Chrome` press. `paint_music_shop_top100_chrome`
inks a narrow band inside the pressed staged rect. No ranking rows,
sort meanings, or wire source are invented: the qualified exe press
frame `5ddfd9d3…` shows only the pointer and web-banner caption,
so rank contents and a live shop capture remain OPEN (`E-W-5011`).
Guards: `music_shop_top100_arm_stages_eight_rects_and_answer_each_press`
(real `.bnd`, skips without install-root),
`music_shop_top100_button_answers_its_pinned_rect`,
`music_shop_top100_press_reaches_staged_chrome_without_a_wire`,
`music_shop_top100_press_inks_only_the_pressed_staged_rect`.

### TOP100 entry state (#827)

Entry `FUN_004c6d70` finds control `0x1A20007D` and calls
`FUN_00409bd0(0)`, clearing its press property
(`ev_7c45ae99f24b0e47ba8174ade1d2c2644094a398ab486c825be411f47509ae5a`).
`visit_side` records that entry through
`MusicShopState::enter_music_shop`, so a fresh shop carries no press and
no ranking-board ink. The guard
`music_shop_entry_clears_the_top100_press_and_stages_no_ranking_board`
compares the eight staged header rects before and after a leave/re-entry
and asserts no 5010. OPEN: ranking-board content and a 5011 rank-wire
source.

### TOP100 header rank keys (#828)

The six header keys `0x1A20007E..83` (3KEY/7KEY/TITLE/DIFF/BPM/PRICE)
clear the search flag and page and record one rank-table selector
(exe state `+0x538`, routed through `FUN_004d66b0`). TITLE/DIFF/BPM
keep their catalog sorts beside the selector; the vectors at state
`+0x1c0..0x210` are not staged. Guard:
`music_shop_rank_headers_select_their_table_and_clear_the_search`.
OPEN: vector contents, wire source, and a header press with the board
visible (#408 covers chrome only).

### CONFERENCE and MESSENGER notices (#829)

CONFERENCE (`0x1A200087`) calls `FUN_00478c90(0x14, 0, 0, 0)` and posts
notice id `0x14` with host `0`, no decoded copy
(`ev_3e48dcd0e3a54ec8f5c4418b5caf72d3061f6f39216b3e17bcb8262181238811`).
MESSENGER (`0x1A200088`) calls `FUN_004d6890` and posts either the
connection-lost string (VA `0x647dc0`) under host `0x13200048` or the
loading string (VA `0x647e08`) under host `0`
(`ev_b39c081e19dc09e8f49620edcedb7bb1c120372dc1c391439f558f001b516531`).
The branch comes from globals at `0x7684d8` and is staged at the seam; a
tapped press frame and messenger-state fixture stay OPEN. Guard:
`music_shop_conference_and_messenger_post_their_pinned_notices`.

### Row buy-rect → shopping bag (#833)

The two tiled row buy rect arrays (`0x41`/`0x46`) now index the catalog
by page `+0x27` × five plus row, add that song with the bag item code
for its won/gem price (`0x43`/`0x47`), and invoke the BUYITEM marker on
success with no purchase frame. A full ten-entry bag and a duplicate
song post the pinned VA `0x64a5f0` / `0x6486a4` words and buy nothing.
Guard: `music_shop_row_buy_adds_the_catalog_song_and_invokes_buyitem`.
Source conflict, not silently resolved: the ticket names the vtable BUYITEM
code `0x1A20005F`, while the block-walk table groups `0x1A20005D..5F`
as BUYITEM plus the cart pagers and our hit-tested cart BUYITEM remains
`0x5D`. The ticket code is recorded as a vtable-invocation marker only,
never as a hit-tested control. P2 pins that the row-buy arm invokes
`0x5F` (a cart pager) and sends no 5010; OPEN: one tapped row-buy leg
with a wire tap.

### BUYITEM/GIFTITEM checkout ladder (#834)

Exe pin: `FUN_004c7f70` file offset `0xc7f70` / VA `0x4c7f70`, `ev_26ac6479f93f777bfb153eb934528aa7402ad891416924b47151ebd69b7f7917`
(7.55, 5,029,888 B, sha256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`).
Cases `0x1A20005D` (cart BUYITEM) and `0x1A200073` (GIFTITEM) share a
web-busy gate (`FUN_00556680(0)`), a nonzero bag count (`FUN_0053bbb0`,
`ev_d57f3748610bfe89e92da468450013d52f4c723678b9babb72b74ffeb7d27d37`),
a cash comparison of bag `+0x14` (`FUN_0053c010`,
`ev_03b9f5cc0fa08e3ee260ad78758d1eb4ed3f77b492106f59377c7b6323ed2ab5`)
against globals `0x768B4C/50/54`, and a gem comparison of bag `+0x18`
(`FUN_0053c030`,
`ev_8ab0e3da33d7a249ea4197c6dbd00cd1080fd47f2a80c1b5e8fbe371365af952`)
against `0x768B44`. A shortfall posts `결제할 오투캐쉬(O2CASH)가 부족합니다.`
(VA `0x648B38`, `ev_334e0ed297f83886f1713c114ff70ac7c1066528514feeb2b8adbb8b15f4a957`;
host control `0x1A200009`) or `결제할 잼(GEM)이 부족합니다.`
(VA `0x64A66C`, hosted on the pressed control). Otherwise the arm writes
state `+0x14D` = 1/2 and sends opcode `0x1397` (5015) over vtable `+0x5C`.
Bag totals come from the stage-3 prices added in #833 (`FUN_0053ad10`,
`ev_a4b34e12badfb6148eb37e4989e196e7b9d3373d4c04939b36cf75735383cd46`):
code `0x43` adds the won price to cash, `0x47` the gem price. Discount
fields the exe reads there have no staged source, so no discount is
invented; an unstaged price makes the decision UNPINNED.

The two item-validity checks that precede the comparisons
(VA `0x648cc8` gender mismatch, `0x64a690` already-owned item) are not
modeled: both name item properties, not songs. The gem shortfall also
calls `FUN_0053acd0` to clear the exe bag; our bag stays intact so the
notice and its staged price source can be inspected. Both gaps stay OPEN.
CONTRADICTION preserved, not silently resolved: the qualified live
shop taps emitted no 5000-family opcode, while the statics pin an
explicit 5015 push on this click. The shell now sends one empty 5015
behind the ladder and keeps no 5010 click arm; the earlier live-tap
OPEN stays live until a qualified payment wire replay settles it.
P2 pins (7.55, `83a04541…72c823b`): indirect send at VA `0x4c8505` /
file `0xc8505` (`ev_916fda97f713efdb96d1196b49d9d8170b99bd65ba1e4eb0d809bb28e16850fe`,
`ev_8a435fbc980c19cd04440490ec5de55581e68fc7b6116bd529d25d48443995a2`);
push enumeration `ev_2a5436aa44d3088e9230d1ddd02bacb9e21300f93a72fcbce19d1ede93dbadaf`;
5010 is only the reply case at VA `0x490A50`/file `0x90A50`
(`ev_2f6c3231e1f15f28a72403c92b3179c5693d904dd4cf7033c164884b86b55989`)
or the web/event queue at VA `0x562FEA`/file `0x162FEA`
(`ev_17a9e6ea600cb2bce975f2fc04f1cc5426dcc2165a9e35f659cc88f76fedca2a`).

Guards:
`a_music_shop_buy_press_writes_mode_one_and_queues_the_5015`,
`a_music_shop_gift_press_writes_mode_two_and_queues_the_5015`,
`a_music_shop_gem_shortfall_posts_its_notice_and_queues_nothing`,
`a_music_shop_cash_shortfall_posts_its_notice_and_queues_nothing`,
`a_busy_web_gate_makes_the_music_shop_payment_silent`,
`music_shop_cash_needs_all_three_wallet_words_to_be_short`,
`an_unstaged_music_bag_price_keeps_the_checkout_unpinned`,
`an_empty_music_bag_makes_the_checkout_silent`,
`music_shop_row_pick_stages_the_cart_and_cart_buy_sends_one_empty_5015`,
`a_music_shop_cart_buy_sends_one_empty_5015_after_the_checkout_ladder`,
Tier 3 `live_music_shop_buy_sends_one_5015_and_sort_pager_stay_wire_quiet`
(boot → Room Music Shop tab → staged BUYITEM → one empty 5015 on the
recording gateway; sort/pager clicks stay wire-quiet). OPEN next step:
one qualified exe payment tap with the 5015 frame and 5011 answer; the
5011 verdict stays untraced.

## Tier selector (#1210, 2026-12-03)

The five remaining colour buttons `0x1A201011..15` (GOLD/BLACK/BLUE/RED/
SILVER) now change the visible song list, not just the chrome. Static
evidence: `FUN_004ca820` (file `0x4ca820`, `ev_0d6126ab54dbc…`) formats the
pinned caption for each code and calls `FUN_00513c60`; `FUN_004c7f70` (same
export) writes tier index `code - 0x1a201010` at state `+0x14e`, clears page
`+0x27` and search `+0x88`, frames `0x1a201010..15` and the four box lines,
then calls `FUN_004d3cc0` and `FUN_004d4b10` to page and fill five rows from
the 0x1b4-stride vector selected by that index. `FUN_004cc980` shows the
GOLD..SILVER vectors are buckets by the record's `+0x194` label word, which
is `OJNList.dat` table 5 category 1..=5. The screening note that called this
a rank-table switch was wrong: the tier arm never writes `+0x538`; the rank
headers own that word (#828).

Our shell stages table 5 through `ScreenGame::set_song_catalog_with_labels`,
keeps five id buckets in `MusicShopState::stage_tier_labels`, and selects the
active bucket in `visible_rows`. Captions use the existing staged notice
painter on the pressed button, not an invented balloon geometry. The exe's
vector-internal sort and any 5011-side producer remain OPEN; the shell bucket
keeps catalog order. Guards: five per-button guards named in
`docs/parity/coverage/music-shop.md` and Tier 3
`live_music_shop_tier_buttons_rebuild_the_rows_from_boot` (boot → Room tab →
five staged pointer presses → changed first-row pixels, wire quiet).

## OPEN

TOP100 ownership (ticket #181): the `0x1A20007D..0x84` arm (TOP100 + key/title/diff/bpm/price + SELECTALL) is music-shop chrome only; the item shop (`State_ItemShop.bnd`) has no TOP100 control (owner live check 2026-11-13). Corrected: docs/parity/shop.md, docs/shop.md (no TOP100 entry present), and the #178 story list (story 10 mis-scoped → music shop #179). The arm's staged chrome and press marker landed under #408; ranking contents remain OPEN (no source in the qualified press frame).

1. Rect contents → placements — DONE (138 rects, ordinal pairing).
2. Album-art source + GEM/WON buy semantics — PARTIAL: per-row
   and cart buys carry no 5010 wire; BUYITEM sends the pinned empty
   5015 (P2); `jsBuyMusic`/Payment web bridge unpinned.
3. Preview, download progress, select, cart, gift, delete flows —
   PARTIAL: `MS_EX` picks stage the cart, cart pagers step and
   hold; preview/download/gift/delete unevidenced.
4. Search/sort/filter/pager behavior — VERIFIED for P1 pins:
   TITLE/DIFF/BPM and the three owned headers flip their own
   direction word each press; MSALL/MYALL left wraps and right
   clamps with no wire. PRICE sort, filters, search and the initial
   config-sourced direction word stay OPEN.
   Caption/money sources: ISBUY from 4031 flags; bottom G/W money
   texts from the shared 5029 wallet and row GEM/WON prices from
   `OJNList.dat` table 3 (commit 9bbca9d).
5. Shell paint/flow/staging — DONE for rows + pagers + buys;
   entry/exit paths still OPEN.

## Privacy static sweep (#402)

The Music Shop is a local side screen: `visit_side(MusicShop)` stages
this seat's art and no control code or request in the 5000 shop family
names another seat's shop. Guard `music_shop_has_no_visitor_request_in_the_shop_family`
sweeps ids 5000..=5100 and pins 5012 as the only known request there.
This is a NA-DESIGN result, not a passed visitor cell: no executable
press or visitor wire frame exists to grade.

## Download controls (#410)

`MSHOP_DOWN_START_CODE` (`0x1A20000E`, bnd rect
`(699,312)-(781,336)`) and `MSHOP_DOWN_CANCEL_CODE` (`0x1A20000F`,
`(721,529)-(775,551)`) stage with the shop but dispatch nothing:
the shop-side 5012 send site is OPEN, so no request is guessed.
Guard `music_shop_download_controls_stay_inert_until_a_5012_send_is_pinned`
pins both rects as inert. The room-song FTP pump's 5012 completion
(`music_download.rs`) is a different state and is not claimed here.

## Search and CASHFILLUP (#413, statics #528)

The search edit/button (`0x1A30007B`/`0x1A20007C`) and CASHFILLUP
(`0x1A200009`) stage with the entry frame. A static read now pins both
arms; see `docs/musicshop-search-cashfillup-statics.md`. SEARCH
(`FUN_004c7f70`, VA `0x4c8ace..0x4c8f33`) is a local lowercased
substring filter with two pinned notices, page/search-flag writes and
no wire or web call: the `mids/nid/hid/wid` body builder is called at
scene entry and from the `0x1a20000f` DOWN_CANCEL message arm, never
from SEARCH. CASHFILLUP (`VA 0x4c82f7..0x4c832f`) calls
`FUN_00556680(0)` and posts UI-event type `0x12` only when that helper
returns zero (a code-0 web entry was claimed). The WndProc routes the
event to the native `cash_bill` charge page via `FUN_0045e450` and
`FUN_0045e010`; our shell stages that request shape and keeps an
id-only fallback notice, since no qualified press frame or runtime
host/user-index source exists (`E-T`). #362's charge plate belongs to
the Item Shop and is not a Music Shop pixel.

## Rank buttons (#411)

The right-panel buttons `0x1A200016..18` stage, but the one captured
곡명 press left the rank list and `01/47` readout unchanged; no pager
press frame exists. Guard `music_shop_rank_buttons_stay_inert_until_a_press_pairs_them`
pins that state. P1 pins both sort families: `FUN_004d2660` (VA `0x4d2660`,
file `0xd2660`) flips one of three owned words at `+0x370+index*4`
on every header press; `FUN_004d66b0`/`FUN_004d5720` flip one of six
rank words at `+0x194+index*4`. MSALL left wraps/right clamps;
MYALL does the same behind the `+0x112` download gate and owned-row
vector. Every tier press (`0x1A201010..15`) wipes those six words
(`0x18` bytes at `+0x194`), so all six headers restart ascending and
the tier write replaces the rank table a header press selected
(`docs/parity/musicshop-live-input-statics.md` §Seventh wave).
No wire frame rides these presses (negative sweep in P1).
Guards: `music_shop_my_title_sort_toggles_direction_on_the_second_press`,
`music_shop_owned_header_flips_the_new_keys_direction_word`,
`music_shop_rank_header_flips_its_direction_word_on_repeat`,
`music_shop_msall_left_wraps_and_right_clamps_without_a_wire`,
`music_shop_myall_left_wraps_and_right_clamps_across_owned_pages`,
`tier_press_restarts_the_six_rank_header_directions_ascending`,
`tier3_live_musicshop_tier_press_restarts_the_rank_headers_from_boot`.
OPEN: initial direction word per fresh profile (`FUN_004d6930(0)`
not decoded); no board-visible press frame pairs the rank rows.

## Row pick / cart buy (#412)

`music_shop_row_pick_feedback_stages_cart_without_a_buy_wire` pins
the client half of the loop through the routed click seam: an `MS_EX`
row stages the cart and queues no frame; `BUYITEM` with an empty
bag stops at the bag-count gate and queues no frame either. The
certifying guard `music_shop_row_pick_stages_the_cart_and_cart_buy_sends_one_empty_5015`
uses a staged bag entry and asserts one 5015 with no 5010. No exe
row-pick or BUYITEM press frame exists yet (the pinned BUYITEM rect
showed no visible button), so the exe feedback arm stays OPEN
(`E-T`/`E-W-5015`).

## Entry face and caption anchors (#878, 2026-11-23)

The quiesced v3 pair (`~/scratch/paired-shots-v3/states/musicshop`,
exe frame `4f6d9a2f…`) pins the shop-entry face: NEW filter with the
promo `MShop_Front_BG.ojs`, the Download panel, no catalog clones, no
cart backdrop, no TOP100 badge, and no messenger callout. The rust leg
had all layers painted at once; `music_shop_scene_kept` now gates each
staged figure on the same two face words, and the overlay painter
follows it. A color filter reveals the catalog clones (#813); the
other tab reveals the cart plate (#820). The TOP100 entry property is
zero (#827), so its art stays hidden; no nonzero writer is pinned.

The same frame pins the right panel's twelve titles and the `01/47`
pager. The titles join back to `OJNList.dat` ids
`887,886,885,884,879,836,809,806,880,869,837,832`; the selector word
that produces that order stays OPEN. `MShop_PageNumber.ojs` stores ten
digit frames; `music_shop_page_digit` selects one per control instead
of stacking them (which read `9/9/9/9`). The pager counts twelve
songs per page (562 ÷ 12 = 47) while the left board still tiles five
visible row slots. Idle progress bars paint no ink: the exe clip
writer (`FUN_004ce800`, VA `0x4ce800`, file `0xce800`,
`ev_10e41d56…`) scales each progress sprite's source width by its
value (empty at idle; style mode 2 per `FUN_004cef60`, VA
`0x4cef60`), so the panel groove under the staged rects — dark top
border rows over the flat `rgb(33,49,74)` interior — is the idle
face. The shell drops the two progress sprites at idle and its
progress painter inks nothing without a readout (guards
`idle_music_shop_progress_keeps_the_panel_groove_border`,
`idle_download_bars_paint_nothing_over_the_panel_groove`).

Captions follow the shared TEXT rule from `docs/gdi-text.md`: ink is
centered or right-aligned in the staged cell as the family requires,
with the +2 px GDI bearing (senior pin, commit `3701ddb`). The MY
title cell is left-anchored, the owner/status cell centered, and the
bottom wallet amounts right-aligned. Only the modern glyph outlines
remain different (owner decision `e8d01`).

The twelve rows' colour tags (`MShop_MMY_Color.ojs`, code
`0x1A500054` clones at `(443,93+18r,17,11)`) now take the face of
the song's table-5 tier slot instead of the stored gold face for
every row: `paint_side` selects the frame per clone from
`OwnedRow.label_slot`. Pixel proof: frames 0/2/4 match the exe
entry frame's gold/blue/silver label rects with zero differing
pixels (rendered-compare cells 2_0/2_1 drop by exactly the label
rects). The shots walk stages the catalog through
`set_song_catalog_with_labels` like live boot, so the buckets
survive to the paint.

Guards: `musicshop_entry_state_keeps_the_promo_and_download_faces_only`,
`musicshop_pager_frames_spell_the_exe_01_of_47`,
`musicshop_entry_panel_reads_the_exe_twelve_song_order`,
`caption_cell_ink_lands_two_pixels_below_the_exe_cell_top`,
`idle_download_bars_ink_the_exe_dark_face`,
`music_shop_bottom_wallet_inks_gem_and_won_from_the_shared_wallet`,
`room_stage_gateway_sends_exe_wire_sequence`.

## Entry chrome residual (ticket #878, v4 pair, 2026-11-24)

The v4 content-matched pair (`~/scratch/paired-shots-v4/states/musicshop`,
structural σ2 0.9888, target bar 0.99) has no content mismatch. Region
diff (100x100 cells, σ2) finds the largest gaps in the top-right
banner (0.9378), right list (0.9394/0.9465), and bottom pager band
(0.9500/0.9550). Two are paint-state claims:

- The 01/47 pager digit bodies (`0x1A500025..28`) are hidden on the
  NEW entry face; the v4 exe frame shows only the baked `/`
  separator. The digits paint once a color filter opens the
  catalog (`music_shop_scene_kept`).
- The lightboard (`0x1A50006E`) carries a magenta rest notice at
  rest, ink bbox (709,21)-(772,30), exact copy `바뀐 음악점수 확인`
  read from the v4 exe pixels. A hover replaces it with the pinned
  tooltip lines. The exe's notice writer is not in the static walk;
  the string's protocol source stays OPEN — the pixel pair pins
  only the rendered copy and the staged rect. (Superseded below:
  the writer is pinned in #1312.)

The right-panel sort buttons `0x1A200016..18` also have a dark rest
face baked into `State_MShop.ojs`; the staged bodies overpaint it
bright in the v4 rust leg. They join the baked-chrome gate (click
dispatch keeps the staged rects). The remaining right-list and
bottom-wallet cells are glyph raster under the owner's presentation
rule (`e8d01`); no element is missing.

## Tab-delete cluster and lightboard rest source (#1312, 2026-12-09)

Exe pin: `OTwo.exe` 5,029,888 B, SHA-256 `83a04541…72c823b`.

Tab press `FUN_004c7d50` (file `0xc7d50`, `ev_31423d6f…`) writes
state `+0x90` = 0 and the face word (global `+0x94`) 0 for
TABDOWN (`0x1A600076`) / 1 for TABDELETE (`0x1A600077`), then
calls `FUN_004cf480` (file `0xcf480`, `ev_f90d7180…`): TABDOWN
takes the face word at control `+0x24`, TABDELETE its inverse;
TABDELETE_BACK (`0x1A500078`, `MShop_DeleteTab.ojs`) and
MUSICDELETE_BASE (`0x1A500079`) take the face word at `+0x20`
(setter `FUN_00409bd0`) and pin view frame 0 through the
`+0x58` sub-object (`FUN_0050dd90` returns it; `FUN_0042f870(1,0)`
sets the 1-based current word to 1 and frame index 0 via
`FUN_0041e0f0`, `ev_5e1f6442…`); MUSICDELETE (`0x1A20007A`)
takes the face word at `+0x20`/`+0x24`; DOWN_START
(`0x1A20000E`) takes the inverse at both. Property setters:
`FUN_00409bf0` writes `+0x24`, `FUN_00409bd0` writes `+0x20`
(`ev_efff1250…`).

Pixel proof at the Download entry face: the exe pixels equal
the `State_MShop.ojs` backdrop exactly in the TABDELETE_BACK
rect (389,82,35x229) and the MUSICDELETE_BASE rect
(699,312,82x24) — 0 diff px — while the sheets differ by
5430/902 px. The protruding top plate is baked in the
backdrop; the sheets paint only on the Cart face.
`music_shop_scene_kept` gates the three cluster codes on
`face == Cart`; DOWN_START joins the baked-chrome codes (its
rect also equals the backdrop at entry; hover/press paint
OPEN). The type-6 tabs carry no sprite and paint nothing
visible at Download; the invented 2 px face band painter is
removed (Cart-face type-6 paint stays OPEN, no capture).

Lightboard rest writer `FUN_004c7b80` (file `0xc7b80`,
`ev_5577698d…`, called only from shop entry `FUN_004c6d70`):
looks up `0x1A50006E`, sets the text pen with font `굴림체`
(VA `0x64407c`, `ev_fd6fad73…`), align word 3; if the notice
list predicate (`FUN_00505130`, `ev_9112d254…`) returns 0 it
draws the string at VA `0x64a5bc` (`ev_a3da8646…`, CP949
`신나는 음악게임 오투잼` = `MSHOP_LIGHTBOARD_FALLBACK`), else
it draws each staged entry (`FUN_005051a0(0, vec)` then
`FUN_0050b990` per entry; ticker order OPEN). The rest painter
now takes the staged lines: empty inks the fallback (the
reference entry scenario), nonempty inks the first entry (the
v4 frame's `바뀐 음악점수 확인` was such an entry). Guards:
`lightboard_rest_notice_uses_the_fallback_when_no_line_is_staged`,
`lightboard_notice_cell_ink_height_and_first_row_match_the_exe`,
`music_shop_lightboard_rest_notice_yields_to_the_hover_tooltip`,
`musicshop_entry_state_keeps_the_promo_and_download_faces_only`.

## Bottom-bar baked chrome: OPENVIEW, CASHFILLUP, box-line bottom (cell 1_2, 2026-12-10)

Cell `1_2` (x200-400, y400-600) held no tab pixels (tabs sit in
cells `*_0`/`*_1`); its diff bands were the OPENVIEW button
(y477-509), the CASHFILLUP button and bottom box line (y558-586),
and the W wallet digit. Pixel proof at Download entry (tol 8):
the exe OPENVIEW rect (238,477)-(349,509) equals the
`MShop_Front_BG.ojs` bake exactly and the CASHFILLUP rect
(271,560)-(365,585) equals the `State_MShop.ojs` backdrop
exactly (0 diff px each), while both sheets' frame 0 differ
(2715/1545 px); the bottom box-line strip (x200-271, y558-587)
equals the backdrop (88 px = W-digit glyphs) under every
composited `MShop_LeftBoxLine_Bottom.ojs` frame 0-5
(806-809 px each). Ours painted sheet frame 0 over each bake.

Statics (`ev_1568167a…` `FUN_004cf480`, `ev_724d8c1d…`
`FUN_004cf610`, entry `FUN_004c6d70`): none of the three codes
has a resting writer; the cf480/cf610 writers cover only the
tab cluster, DOWN_START, download/cart rows. The OPENVIEW code
bytes occur only inside the press dispatcher `FUN_004c7f70`
(`ev_3136c69c…`); the bottom box-line code has no immediate
occurrence (`ev_1c4a4f2a…`, reached by the #813 base+offset
filter arm). So OPENVIEW + CASHFILLUP join the baked-chrome
codes (press paint OPEN, cf. DOWN_START) and the bottom box
line joins the `genre != New` gate beside the row art. The
LEFT/RIGHT/TOP lines keep painting frame 0 (pixel-identical to
the bake at entry, 0-68 px rounding). Guard:
`musicshop_entry_keeps_openview_cashfillup_and_boxline_bottom_baked`
(both mutations — baked codes removed, box-line gate removed —
fail it). Measured (check-rendered-compare, tol 8, baseline
not rewritten): cell_1_2 14.53 -> 0.715, cell_0_2 8.555 -> 4.48,
all other musicshop cells unchanged, PASS 120, zero REGRESSION.
Residual in 1_2: the y509 box-frame marker row (185 px,
own-by-design #813 presentation) and the W-digit glyphs
(101 px, `e8d01`).
