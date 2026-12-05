# MyRoom live-input statics (#916 interaction pool)

Static-first spec for the non-DEAD MyRoom NONE ids with exe handlers.
Wave 1 covers BACK, GOSHOP and ITEMSELL; wave 2 covers the three board
chrome controls CONFERENCE, BAGSORT and MESSENGER; wave 3 covers the four
`DIALOG_GIFTVIEW` chrome ids, which need the sheet's 5018 mount first.
Target: `OTwo.exe`, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
5,029,888 bytes, REA 6.10.1 / Ghidra 12.2, image base `0x400000`, so
`VA = file offset + 0x400000`. No decompiled text or original bytes are
copied here; CP949 strings are named by their VA and meaning.

## Dispatcher site

`FUN_004a3ee0` (VA `0x4a3ee0`, file `0xa3ee0`) is the MyRoom control
dispatcher. The six codes below are separate early cases, not a
shared handler: BACK sits below `0x15200003`, GOSHOP is the first case
of the middle switch, ITEMSELL is its next case, and CONFERENCE,
BAGSORT and MESSENGER are three adjacent cases further down the same
switch. Evidence:
`ev_87fc0d4d6927aefa4047b8d9095f83d87dba573cdd365a7c9fc15291bf14f214`
(dispatcher batch), `ev_b3859ef1c1cceadd4c32d67493da87e1cc0d1a96757d005b551b9147b98647fd`
(fresh read back of the same function) and
`ev_ca9c824b263a4a7b8dd8a9c0f9c2c2e87e22622d3179afeedafdf225663fc7f9`
(wave-2 batch: the dispatcher plus the three callees read in one pass).

## BACK — `0x15200002` (`IDC_BUTTON_SMYROOM_BACK`)

Call order in the dispatcher case:

1. The one-shot UI emitter `FUN_00551870` (VA `0x551870`, file
   `0x151870`) receives slot `0x23` (35) and mode `0`. It rejects
   slots at or above `0x34`, stops an active sample only when a present
   slot is cached, selects the slot from the manager's record array at
   manager `+0x34150 + slot*4`, and starts it with the mode word. This
   is a sound call, **not** the navigation itself: the ferry into the
   next scene is the following state request. Evidence for the body and
   its call sites:
   `ev_a76cacbb9f3d1a0605dadc3557fa7e9a35399b267fc9098fbc491665a3098c62`,
   `ev_d8d903220cafeadf5c2f13107c4c53efdec53abeaf0c0f23aa84eeb74213c714`,
   and the fresh batch `ev_e9be1dc0a03f94c5096b17ae3ed6d9401beca9b3793dde25024db19abbe9a29c`
   (parent `ev_53550b4de5561e2bb6be980955a4ae7fd4710a4e005a476931765473f69fde3c`).
2. `FUN_00478c50` (VA `0x478c50`, file `0x78c50`) receives `2`. The
   helper writes a nonzero argument into the parent word `+0x54`, then
   copies parent `+0x50` into `+0x4c` and returns one; a zero argument
   instead copies `+0x50` into `+0x54`. The pending id is consumed by
   the state-install switch `FUN_00477990` (file `0x77990`). `2` is the
   lobby/Room state requested by this BACK arm. Evidence:
   `ev_a18e4237…` (cited in `docs/shop.md` and
   `docs/captures/static-play/pins.md`), fresh read
   `ev_ea8bd6f1abf7ff07e140425842a2dcffa114129d8f097b9181b12c6199a8db36`.
3. `FUN_004a4df0` receives `0x138f` (5007) with two zero words. That is
   the empty ExitShop request; the session bridge, not the shell, owns
   the frame. The same builder's other codes in this dispatcher are
   `0x139f` (5023, gift claim) and `0x13ae` (5038, bag sort).

So the player-visible arm is: play click cue 35, request state 2, send
one empty 5007. No item, bag or account field is read by the arm.

## GOSHOP — `0x15200003` (`IDC_BUTTON_SMYROOM_GOSHOP`)

The dispatcher case contains one call: `FUN_00478c50` (VA `0x478c50`,
file `0x78c50`) receives `3`. By the helper above, the parent's pending
state word `+0x54` becomes `3` (the Item Shop state; `docs/shop.md`
pins that state 3 is constructed through `FUN_00497f60`), and `+0x4c`
takes the current state word from `+0x50`. There is no sound call and
no `FUN_004a4df0` call in this case: **the arm navigates without a wire
frame**. Evidence: dispatcher `ev_87fc0d4d…14f214`, helper
`ev_ea8bd6f1…8db36`, state-3 construction `ev_ea7f654…84229`
(cited in `docs/shop.md`).

## ITEMSELL — `0x15200004` (`IDC_BUTTON_SMYROOM_ITEMSELL`)

The case is gated on the lower-tab word `DAT_00779924` being zero (the
MY BAG face; the PRESENT BOX face ignores this press). It then calls
the selection reader `FUN_0045b040` (VA `0x45b040`, file `0x5b040`)
twice. The reader returns two words: with a valid cursor it reads the
entry at array base `+0xc`, stride `8`, indexed by the cursor at `+4`,
bounded by `+0x28`; with no cursor or a cursor past that bound it
returns the two globals at `DAT_0076844c`/`DAT_00768450` instead. Its
first result is an item id and its second a count. Evidence:
`ev_6de3b219f0661b002f5ae6fdb86c97cf0d94367ba5e6005af1f820b586fbf4c0`
and the fresh batch `ev_e9be1dc0…be9a29c`.

The dispatcher compares the pair to the default-item globals
`DAT_00779934`/`DAT_00779938`:

- Same pair: one-OK notice with the CP949 string at VA `0x6491c0`
  (file `0x2491c0`), "no item is selected". Evidence for the bytes:
  `ev_d0ca8ed18d87dafbdfea5dea18e05df8aff60c2fc7a24a8fb5e284fa93990a17`.
- Item id `0x23` or `0x24`: one-OK notice with the string at VA
  `0x648acc` (file `0x248acc`), "a default item cannot be deleted".
  Evidence: `ev_ff922d75b4e7bfd37a9d4c2d2fc9d875f566457ec5a275f90568b0d8af99ddae`.
- Any other nonzero id: the item name is fetched through
  `FUN_0052dba0` (name at record `+0x1c`), formatted into the string
  at VA `0x648a90` (file `0x248a90`), which asks whether to empty the
  item and warns that compensation may be lost. It is posted as a
  type-2 dialog carrying this control's own code `0x15200004`.
  Evidence: `ev_b8a9c6933d9c6919ff031589b0db18d056f3b5d0f5aafbb061789f520ec40c5d`.

So ITEMSELL **opens a notice or a confirmation** on the MY BAG face;
the case itself sends no frame and does not open a sell sheet. The OK
arm of the confirmation is a different dispatcher (`FUN_004a4c50`,
file `0xa4c50`); its dialog-0x04 branch builds the 5002 sell request,
pinned in `docs/equip.md` and `docs/myroom.md`. Our shell clears the
local worn slot on that OK and keeps the exe's send shape OPEN rather
than inventing a request.

## CONFERENCE — `0x1520006b` (`IDC_BUTTON_SMYROOM_CONFERENCE`)

The dispatcher case makes one call: the message poster `FUN_00478c90`
(VA `0x478c90`, file `0x78c90`) with type `0x14` (20) and three zero
arguments. The poster packs its first word as `type << 16 | (target &
0xfff)`, copies the target word and the fourth argument, copies a
0x100-byte string buffer only when the third argument is non-null, and
posts the record through `FUN_0047edf0` (VA `0x47edf0`, file `0x7edf0`).
With all three payload arguments zero the box is type 20 with no owner
control, no word and no text. The case plays no cue and calls neither
`FUN_00551870` nor `FUN_004a4df0`, so the arm is wire-quiet and changes
no state.

Two facts stay OPEN and are not guessed here: what the exe's type-20
box paints (no caption string is passed, so no text is pinned) and
whether it owns the board's input. Our shell posts
`MyRoomNotice::Conference`, whose message vector is empty, and paints
the staged one-OK Information sheet over the board. Evidence for the
arm and the poster: `ev_ca9c824b263a4a7b8dd8a9c0f9c2c2e87e22622d3179afeedafdf225663fc7f9`. The same type `0x14` is pinned
for the Music Shop CONFERENCE arm (`FUN_004c7f70` case `0x1a200087`,
evidence `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`,
`ev_0c84d8fe81c9e40b836a922f43f303d90919f25bc748ae959563981cde400ae9`).

## BAGSORT — `0x1520006c` (`IDC_BUTTON_SMYROOM_BAGSORT`)

The case makes one call: the send builder `FUN_004a4df0` (VA
`0x4a4df0`, file `0xa4df0`) with `0x13ae` (5038) and two zero words.
The builder's `0x13ae` case writes the opcode word into a fresh header,
appends no body word, and posts the record through `FUN_00556270`. The
5007 case in the same switch differs only in that call's first argument
(`0` there, `1` here) while both append nothing, so that word is not a
body length; what it selects stays OPEN. The wire frame is therefore
header-only — an empty 5038 body — which is the shape
`o2jam_net::shop::RefreshBag` already encodes. The case reads no
lower-tab word, no bag field and no selection, so BAGSORT answers on
either MyRoom face.

Our chain: `MyRoomAction::BagSort` → `ScreenGame::apply_myroom_bag_sort`
→ `queue_myroom_send(5038, empty body)` →
`OnlineSession::flush_myroom_sends` → C2S 5038. The same builder case
serves the Item Shop BAGSORT arm (`0x142000b7`), pinned at
`ev_4053c76feea1b7385e8169d2bd5a4d8e4ce9d7fc4a4cf316ec77b8f76a5b163f` in
`crates/o2jam-net/src/shop.rs`. Evidence for this arm:
`ev_ca9c824b263a4a7b8dd8a9c0f9c2c2e87e22622d3179afeedafdf225663fc7f9`.

## MESSENGER — `0x1520006d` (`IDC_BUTTON_SMYROOM_MESSENGER`)

The case calls the plate helper `FUN_004a9990` (VA `0x4a9990`, file
`0xa9990`) with `0`, then posts exactly one message box chosen from the
messenger singleton `DAT_007684d8`. The helper stores `0` into its
parent word `+0x35c` and walks the two sub-controls `0x1550006e` and
`0x1550006f`: each is looked up through `FUN_0048bcf0`/`FUN_0050dd90`
and, for the zero argument, receives `FUN_0042f4f0` (a nonzero argument
instead reads the object's `+0x15c` and calls
`FUN_0042f400(0, 800, 0, 0)`). That is a two-plate UI refresh; it sends
no wire frame.

The branch reads the singleton's words `+8` and `+4`:

- `+8 == 0`, whatever `+4` holds: a type-2 box carrying the Room
  board's messenger control `0x13200048` and the CP949 text at VA
  `0x647dc0` (file `0x247dc0`) — "the messenger server is not
  connected; try to connect again?".
- `+8 != 0` and `+4 == 0`: a type-1 box with the text at VA `0x647e08`
  (file `0x247e08`) — "messenger information is loading; try again in
  a moment".
- both words nonzero: type `0x15` (21) with no owner, no word and no
  text.

Our shell stages the branch as `MyRoomMessengerState` and posts
`MessengerUnavailable`, `MessengerLoading` or `MessengerModal` for the
three cases, each carrying the same pinned bytes; the live boot leaves
the first branch, so a player with no messenger backend reads the
no-connection copy. Who writes the two singleton words stays OPEN (no
wire reader is pinned for either), and so does the difference between
the exe's type-1 and type-2 boxes: our painter draws every MyRoom notice
as the staged one-OK Information sheet. Evidence for the arm and its
callee: `ev_ca9c824b263a4a7b8dd8a9c0f9c2c2e87e22622d3179afeedafdf225663fc7f9`. The Music Shop MESSENGER arm reads the same
singleton and the same two strings (`FUN_004c7f70` case `0x1a200088`,
evidence `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`,
`ev_b53bb18b626efd4db86767f63b39d3f7e841b8b81bf6f691e5359bd6ee48e71b`),
which corroborates the branch words.

## GiftView mount — `0x2C200002..05` host

The four GiftView chrome ids answer only while `DIALOG_GIFTVIEW` is
mounted, and the sheet mounts from a 5018 gift-list answer. The chain, in
our own words:

1. **The answer's body is not read by the handler.** The message switch
   `FUN_00490950` (VA `0x490950`, file `0x90950`) reaches its `0x139a`
   case and derives a row count from the UI gift run: the byte distance
   between `DAT_0076fc7c` and `DAT_0076fc80` divided by the `0x168`
   record stride, or zero when the run base is null. A nonzero count
   posts scene message type `0xc` with three zero words through
   `FUN_00478c90` (VA `0x478c90`, file `0x78c90`), which packs
   `(type << 0x10) | (subtype & 0xfff)` into the queue record. So the
   carrier of the rows is the run the reader filled, never a field the
   handler reads; our client mounts from the decoded rows and invents no
   byte layout.
2. **The pump constructs the sheet.** `FUN_00476330` (VA `0x476330`,
   file `0x76330`) walks its scene queue at stride `0x110`, keeps the
   last record, dispatches only when its packed word differs from the
   word at `+0x178`, and on `0xc` constructs `CDGiftView` through
   `FUN_0045a0d0` (VA `0x45a0d0`, file `0x5a0d0`). The common tail then
   hands the record to the dialog's virtual `+0x58`, which the vftable
   holds as `FUN_00432330` (VA `0x432330`) — an empty base method — so
   that call is not the show. A high word of `100` pops the top dialog
   instead: that is the close event.
   Contradiction kept: the earlier note in `docs/gift-view-sheet.md` says
   the pump "invokes virtual slot `+0x68` with the record". The vftable
   bytes and the switch body say otherwise for `0xc`: `+0x68` holds the
   show `FUN_0045a210` (data ref VA `0x645fc4`) and the pump calls that
   slot for the other dialog families, not for `0xc`. Which caller
   invokes `+0x68` for `CDGiftView` stays OPEN; the constructor, the
   count/cursor words and the show body are read below.
3. **The constructor pins the page state.** `FUN_0045a0d0` stamps the two
   vftable words at `+0` and `+0x3c`, stores the `0x168`-stride run count
   at `+0x180`, and zeroes the cursor at `+0x184`.
4. **The show stages rows and plates.** `FUN_0045a210` (VA `0x45a210`,
   file `0x5a210`) checks virtual `+0x20`, stores its record argument at
   object `+4`, resolves the four page-plate ids `0x2c500010..0x2c500013`,
   then calls the row writer `FUN_0045a620` (file `0x5a620`) and the pager
   writer `FUN_0045ad30` (file `0x5ad30`).
5. **The row writer reads one record per page.** It recomputes the count
   into `+0x180` and steps the cursor back by one when it equals the count
   (a step our client has no reachable state for: every construct opens at
   cursor `0` and a page step never lands on the count, so it is recorded
   here without a port), then
   writes record `+0x1d` (the run's second string, the sender) into
   `0x2c400006` and record `+5` (the run's first string, the write date)
   into `0x2c400007` — the wire record order is id, type byte, date,
   sender, and the census's `IDC_TEXT_GIFT_SEND_NICKNAME` /
   `IDC_TEXT_GIFT_SEND_DATETIME` names agree. It splits record `+0x35` into the line run
   `0x2c400008..` and record `+0x65` into `0x2c40000a..`, then queues one
   `(0x12, 0xc, 0x2c200004, id)` control message whose payload is the
   shown record's message id.
6. **The handler remembers that id.** `FUN_00490950` case `0xc` switches
   on the payload control code; the `0x2c200004`/`0x2c200005` arm calls
   `FUN_004951e0` (VA `0x4951e0`, file `0x951e0`), which appends the id
   to the int vector at `+0xa0` of the game object when the vector does
   not already hold it (`FUN_0047d8b0`, VA `0x47d8b0`, file `0x47d8b0`).
7. **OK and GO_TO_GIFTBOX read that vector out.** The OK arm posts the
   close event `(100, 0)` and queues `(0x12, 0xc, 0x2c200002, 0)`; the
   handler's OK case posts the close again and, while `FUN_00556680(0)`
   reports no open gift box, calls `FUN_004953f0` (VA `0x4953f0`, file
   `0x953f0`). That function sends `0x139b` (5019) with one `i32` id per
   vector entry through the send slot `+0x5c`, erases each matching
   record from the run, and returns the remaining count, which the
   handler stores in `DAT_00768b74`. The GO case runs the same read-out,
   then requests pending state `4` through `FUN_00478c50` (VA `0x478c50`,
   file `0x78c50`: `+0x54 = id`, `+0x4c = +0x50`, the helper the BACK arm
   calls with `2` and GOSHOP with `3`, so `4` is the MyRoom board in that
   mapping), plays cue slot `10` through `FUN_00551870`, sends `0x138e`
   (5006, empty), sets `DAT_00779924`, and posts message type `4`. The
   exe's state table itself is not read here: the state-to-side mapping is
   the client's, and our port keeps the side it is on and models only the
   empty `5006`.
8. **LEFT and RIGHT step the cursor.** LEFT writes
   `(cursor - 1 + count) % count` only while the cursor is not zero;
   RIGHT requires a non-empty run and writes `(cursor + 1) % count`.
   Both then rerun the row and pager writers. The pager writer branches
   at a count below `10` and a cursor below `9`, and writes
   `FUN_0042f870` sprite frames where frame `1` is the empty plate.

Evidence:
`ev_5794f2e44f2959c2e1d28f884a3c4bd40aba2397f6a48be64c5c95777288492f`
(message switch and its `0x139a`, `0xc` cases),
`ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`
(pump and chrome arm),
`ev_f15edf3413448c2293992ed852f8f1470e367b1d2c6239a9c432571931f87398`
(`FUN_00478c90` posting, `FUN_00478d50` control-message queueing, show),
`ev_5e92f4ad6c4af8458f746116ad25584d5599ff9c4c150dc998e52b41ba2840d4`
(constructor and row writer),
`ev_2706b79fc8917d60e01c95e9c769f6597a3ddc451ff25765799ce4aa73cb1d0f`
(pager writer),
`ev_97cf9f79bb526c400061e97f305d73c572a2c54b4fdfe7e5d8243a81131cf2fd`
(id vector append, read-out, already-open gate),
`ev_88a99874dd05cf7ff2d094f663d879dd7617518db09bc83cf986a1a0216ca4dd`
(pending-state helper), `ev_39b354a88d1139dae00b52309dcc9869d0b21f3975ecdd075568ed882cbb6f5`
(`CDGiftView` vftable bytes: `+0x38` = the chrome arm `FUN_0045a430`,
`+0x58` = the empty base method), `ev_9e5a7805bee1ca1e31cc959b528b93bbc6da79df281633d5ea45a2abf8a8957a`
(the empty base method), `ev_36664341bafb87b0fe9c4813709249c57cec6bdfcb0194d67dd6b57f25bc3228`
(the show's only reference is the vftable slot `+0x68`), and the cue
emitter `FUN_00551870` from the BACK section's evidence.

Contradiction kept: the earlier seam note in
`docs/parity/coverage/myroom.md` reads LEFT as a wrap "by
`(current - 1 + count) % count`". The exe writes that value only inside
the cursor-not-zero guard, so on the first page LEFT holds the cursor
instead of wrapping to the last page. The exe wins; the seam test
`gift_view_left_chrome_on_the_first_page_keeps_the_cursor` and the
tier-3 page leg pin the held cursor.

## Guard map

| Id | Live leg | Outcome pinned from boot |
|---|---|---|
| `0x15200002` | `tier3_live_myroom_back_click_leaves_the_side_and_sends_5007_from_boot` | side closes, Room board repaints, one empty C2S 5007 |
| `0x15200003` | `tier3_live_myroom_goshop_click_mounts_the_shop_board_without_a_send_from_boot` | staged Item Shop board paints, no wire |
| `0x15200004` | `tier3_live_myroom_itemsell_click_asks_then_clears_the_worn_slot_from_boot` | exe confirm opens, staged OK clears the worn slot and repaints, no wire |
| `0x1520006B` | `tier3_live_myroom_conference_click_posts_the_type_20_sheet_from_boot` | type-20 box (no text, no owner, no wire) inks the one-OK sheet, OK clears it, board kept |
| `0x1520006C` | `tier3_live_myroom_bagsort_click_sends_the_empty_5038_from_boot` | one empty C2S 5038, board kept, no second frame |
| `0x1520006D` | `tier3_live_myroom_messenger_click_posts_the_no_connection_sheet_from_boot` | default branch's no-connection copy inks the one-OK sheet, OK clears it, no wire |
| `0x2C200002` (GiftView OK) | `tier3_live_gift_view_ok_press_reads_the_shown_message_from_boot` | sheet closes, board repaints, one C2S 5019 carrying each seen message id as one `i32`, those records leave the staged run |
| `0x2C200003` (GiftView GO TO GIFT BOX) | `tier3_live_gift_view_go_to_box_press_reenters_myroom_with_5006_from_boot` | sheet closes, MyRoom stays, one empty C2S 5006 plus the same 5019 read-out |
| `0x2C200004` (GiftView LEFT) | `tier3_live_gift_view_page_presses_step_and_hold_the_cursor_from_boot` | one page back, held at the first page (never wraps), date and plate rects re-ink, no wire |
| `0x2C200005` (GiftView RIGHT) | `tier3_live_gift_view_page_presses_step_and_hold_the_cursor_from_boot` | one page forward, wraps past the last row, date and plate rects re-ink, no wire |
| mount (all four) | `tier3_live_gift_view_5018_answer_mounts_the_sheet_from_boot` | a non-empty 5018 answer mounts the sheet on page 0, the four staged chrome rects and the row cells ink, no wire |

## Limits

The exe's meaning of parent `+0x4c` and the writer of `DAT_00779924`
are not needed by these arms and stay OPEN. Whether the 5002 sell body
on confirm matches the shipped reply handler is pinned separately in
`docs/equip.md`; this lane only guards the click-to-confirm leg and the
local clear our client performs on OK.

Wave 2 leaves three things OPEN on purpose: the caption of the exe's
type-20 CONFERENCE box, the writer of the messenger singleton's `+4`
and `+8` words, and the difference between its type-1 and type-2
message boxes (owner code and button set). Each guard below pins only
what the decompiled case states: the branch taken, the pinned bytes,
the staged paint, and the wire quiet.

Wave 3 (GiftView) mounts the sheet and keeps four things OPEN:

- which word makes `FUN_00556680(0)` (VA `0x556680`) report an open gift
  box. No client path opens a gift-box sheet, so the gate never holds
  here; the seam still pins the open-box arm.
- the reader of `DAT_00768b74`, where the read-out stores the remaining
  row count.
- the line split the row writer applies to the title (`+0x35`) and body
  (`+0x65`) runs: our client inks one control per field, which is
  presentation, not a gameplay value.
- a 5018 answer that arrives while another side is open: the exe mounts
  its scene dialog anywhere, our client paints the mounted sheet over
  whatever board is up and leaves the host rules unread.
