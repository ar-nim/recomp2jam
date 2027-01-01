# MyRoom live-input statics (#916 interaction pool)

Static-first spec for the non-DEAD MyRoom NONE ids with exe handlers.
Wave 1 covers BACK, GOSHOP and ITEMSELL; wave 2 covers the three board
chrome controls CONFERENCE, BAGSORT and MESSENGER; wave 3 covers the four
`DIALOG_GIFTVIEW` chrome ids, which need the sheet's 5018 mount first;
wave 4 re-reads the four remaining NONE ids (the board's container self
row and three commented scroll-bar tokens) and finds none of them
clickable.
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
file `0xa4c50`): `(2, 4, 1)` calls `FUN_004a4df0(0x138a, 0, 0)`, which
builds a 5002 body of two i32 words (4-byte selection + 4-byte item id;
evidence `ev_03feefa9f20b1786e61c5738613a97920b088ce18b009c9584c742213e198ad2`,
`ev_661dd44e99cfae14127873ddac53e7c3675f189755b8a6839d0437d3f9d56b4d`).
The shell queues that 5002 body on OK and leaves the worn slot unchanged
until the 5003 reply.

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

## Wave 4 — the four remaining NONE ids

Wave 3 left four MyRoom rows `NONE`. Wave 4 re-read each blocker against
the dispatcher, the state-open stager and the rect getter, and none of the
four has an exe input path: the container self row is never built, and the
three scroll-bar tokens are authored comments whose codes no instruction
carries. Nothing is ported. The container self row moves to `SEAM` under
the container-self guard (which pins the non-interactive verdict, not a
click leg); the three tokens keep `NONE` with a `REFUTED` basis.

Fresh reads behind this wave: the dispatcher decompile
`ev_a91d2bafdedbaac396701fbb5f0dedd1221b98f1e8edf03ec15794e92dcd6030`
and its two jump tables
`ev_e8c91223229f85d374d4f83f2f8eb015bb7ae05af2a32190275142a4e664c060`;
the bag refresh, bag highlight and dialog-OK neighbours in one batch
`ev_0283c49b9b15d19bb541492e61ada6fcde762545db49476a408a3598305cf7e4`;
the state-open gate instruction
`ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512`;
the rect getter
`ev_eb6aa2341f0d2217879c3b66b56d76ff6621348a98e193ec9d3c5ff70e5b18c0`;
and the bag page-number writer
`ev_f4a4d8d79069cda853fe8a315618d544a6aa499a7486c225987bf5d62710d06c`.

### Method note — the case set, not the literal

The dispatcher's two jumps (dispatch VAs `0x4a3fa9` and `0x4a3fdc`; case
tables at VAs `0x4a4894`/`0x4a48c0` and `0x4a492c`/`0x4a493c`) enumerate
exactly these case values: `0x15200003`, `0x15200004`, `0x1520002d`,
`0x1520002e`, `0x15200048`, `0x15200049`, `0x15200058`, `0x1520006b`,
`0x1520006c`, `0x1520006d`, `0x15600023..0x1560002c`, `0x15600045` and
`0x15600046`, beside the early arms `0x15200002`, the
`0x1501c04a..0x1501c04e` range and `0x15203034`
(`ev_e8c91223229f85d374d4f83f2f8eb015bb7ae05af2a32190275142a4e664c060`,
`ev_a91d2bafdedbaac396701fbb5f0dedd1221b98f1e8edf03ec15794e92dcd6030`).
None of the four wave-4 codes is among them.

A dword search alone cannot refute a *dispatched* control: the live cases
`0x1520006b`, `0x1520002d` and `0x1520002e` carry no such immediate
either, because the compiler subtracts a base and jumps through the case
table. The table read above is the proof; the literal searches below are
corroboration only. The dispatcher itself has no resolved direct caller
(`ev_76d3b31b8f147f3f6f3f89f6a7f669797cd4c431f913ad37e186fd5861295517`),
so the board reaches it through a slot, as the earlier waves assumed.

### `0x15000000` `IDC_STATE_MYROOM` — container self, `VERIFIED · DEAD`

1. The state-open stager `FUN_0048a060` (VA `0x48a060`, file `0x8a060`)
   builds a control only for a record whose middle byte is non-zero
   (`AND EDX,0xff0000` at VA `0x48a134`, file `0x8a134`,
   `ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512`).
   The code's middle byte is zero, so no control is built.
2. The rect getter `FUN_00548640` (VA `0x548640`, file `0x148640`) pairs a
   record by the unsigned `(code & 0xfff) - 1`; a zero low word wraps to
   `0xffffffff`, fails the rect-count bound and stores the all-zero rect
   (`ev_eb6aa2341f0d2217879c3b66b56d76ff6621348a98e193ec9d3c5ff70e5b18c0`).
3. No `.text` instruction carries the code: the complete 2,351,104-byte
   search returns zero matches
   (`ev_364ab5a8388cb49979e4538053aab2e7bcaead927b03cef1b734f55636e9b7d6`).

So the row is a container body with no hit area, and `avatar::entry_takes_rect`
drops it before any placement or click test, exactly as it drops the PLANET
and RESULT self rows. The tier-0 guard
`state_container_self_rows_take_no_rect_beside_their_sibling_buttons` now
lists all three (`crates/o2jam-shell/src/staging/tests.rs`). Mutation proof:
making `avatar::entry_takes_rect` admit only `0x15000000` fails the guard at
`0x15000000 carries a zero low word, so the exe stores the all-zero rect`
while the other two rows stay green — the assertion is row-specific.

### `0x1502102C`, `0x1520002F`, `0x15200030` — commented tokens, `REFUTED · DEAD`

The three codes are the MyRoom MY BAG scroll-bar family: the scroll control
`IDC_SCROLL_SMYROOM_MYBAG` (`0x1502102C`, authored `O2_SBS_HORZ 5 15`) and
two `SET` children `IDC_BUTTON_SMYROOM_SMYBAGBAR` / `SMYBAGRANGE`
(`0x1520002F` / `0x15200030`). Four facts settle them:

1. **Authored as comments.** In the pinned 1,979-line
   `ControlList_Interface.txt` body the five scroll-bar tokens sit on
   `//`-prefixed lines (498 and 503–506); the entries that follow on lines
   508–513 are live and carry different ids for two of the same codes. Our
   parser therefore never builds these three, and the click mapping has no
   arm for them.
2. **Their ordinals are already consumed.** The rect is chosen by
   `(code & 0xfff) - 1`, so the commented aliases would land on live
   records: ordinal 43 (`0x1502102C`) is the live bag cell `0x1560002C`
   (`IDC_IMAGE_SMYROOM_MYBAGITEM10`), ordinal 46 (`0x1520002F`) is the live
   page-number image `0x1550002F` (`LPAGECNT_10`) and ordinal 47
   (`0x15200030`) is `0x15500030` (`LPAGECNT_1`).
3. **The exe reads those two ordinals as the page number.** The bag
   page-number writer `FUN_004a9050` (VA `0x4a9050`, file `0xa9050`) reads
   the page word `+0x354` and the page count `+0x358` and stamps one sprite
   frame on each of the four live digits `0x1550002F`, `0x15500030` (current
   page: frame `page + 1`, split into tens and ones) and `0x15500031`,
   `0x15500032` (page count: frame `count + 1`), hiding the tens digit to
   frame 1 while the value is below 10. `FUN_004a7490` (VA `0x4a7490`, file
   `0xa7490`) calls it at the end of every row rebuild
   (`ev_0283c49b9b15d19bb541492e61ada6fcde762545db49476a408a3598305cf7e4`,
   `ev_f4a4d8d79069cda853fe8a315618d544a6aa499a7486c225987bf5d62710d06c`).
   Our shell already selects those frames from the same two words
   (`myroom_bag_page_digit`, guard
   `myroom_bag_pager_frames_spell_the_exe_01_of_03`); this read supplies the
   static pin that guard's comment was missing, and the exe's own formula
   matches ours (`tens = value / 10`, `ones = value % 10`, layer =
   frame `- 1`). The exe does not clamp the digit; our `.min(9)` covers a
   page count the 30-slot bag cannot reach (3 pages).
4. **No code can match them.** A complete search of all 5,251,072 eligible
   initialized bytes returns zero matches for each of `0x1520002f`
   (`ev_d715bc742b422fe650493ec59d9597acaf24dee5782f9b6994de464c3a922f54`),
   `0x15200030`
   (`ev_54eee1f4e4e7956fb91f343536b821a6bd9c642c214d629aa78157af13850cc0`)
   and `0x1502102c`
   (`ev_d79a6f52ed137ce12d2ceb28bcbaa2b7839821659e718b898e3da7a9945f3129`),
   and the dispatcher's case set has no arm for any of the three. The page
   word `+0x354` is written in exactly three places: the entry clears it
   (`FUN_004a3560`, VA `0x4a3560`, file `0xa3560`, store at VA `0x4a3637`,
   file `0xa3637`,
   `ev_65e94886db9477077530ada2229015f8f83743495704239bd8d0ddffda4301b8`)
   and the two pager arms move it; every other MyRoom touch of the offset
   reads it. A complete `.text` displacement search for `+0x354` returns 38
   sites, all inside those functions or outside the MyRoom region
   (`ev_504e55b51b2d56117cc9c5cb50688812d92de7106431b21caed221b392cdb351`),
   so no scroll path can move the bag page.

Verdict: `REFUTED · DEAD` — declared in the raw text, never staged, no
consumer. The rows stay `NONE` because a refuted row claims no guard, the
same disposition the Item Shop gave its five tokens in #178 T7
(`docs/parity/itemshop-live-input-statics.md` § Selected ids and why).

Contradiction kept, not resolved: the census labels `0x1520002F`/`0x15200030`
as scrollbar children and `0x1502102C` as the scroll control, while the same
list's live lines consume ordinal 46 and 47 as the page-number digits and
ordinal 43 as a bag cell. Both names are authored for one ordinal; only the
page-number ids appear in code.

CLOSED 2026-12-06: the exe's own text reader drops `//`-prefixed lines, so
the exe stages exactly what our parser stages.

- The one line reader the ControlList loader uses is `FUN_0040ab40` (VA
  `0x40ab40`, file `0xab40`; whole function
  `ev_29656755effdb0b947b8658b7dee0c77a8a0195f7d7940dd007f81960d01ab0f`).
  It appends one byte at a time and counts `/` bytes (`0x2F` compare at VA
  `0x40ac1c`); the **second** slash (`0x40ac2e`) blanks the two bytes it
  just wrote, subtracts two from the line length (`0x40ac67`) and consumes
  the rest of that physical line without appending anything. So a line is
  truncated at its first `//` and the comment tail never reaches a reader.
- A truncated line of one byte or less is skipped rather than returned:
  the blank-line test `FUN_0040ad10` (VA `0x40ad10`,
  `ev_da37fb186b08fc71833d78fe75c5cab479e401c844565ddc2bb357a014eaa601`)
  clears a short buffer and answers `1`, and the reader turns that into
  "read the next line".
- The entry reader `FUN_004115f0` (VA `0x4115f0`,
  `ev_77c4d8f76493e6d4151b1b968d175b4282a476e6557e844cff342779be2c157c`)
  and the block reader `FUN_00411310` (VA `0x411310`,
  `ev_4eb0df39dc5de3e7ba18cf312c66444910c65385178290bfa037621d159c57f0`)
  therefore never see a commented member; their formats sit at `0x643f58`
  (`%s%x`), `0x643f60` (`%s%s`), `0x643f68` (`%s%x%x`), `0x643f70`
  (`SET`) and `0x643f74` (`%s%x%s`, `ev_687bad4076444351ed7d8e7b33814a8c13ea6010390a9da2266eda7243c1fd93`).

The runtime leg agrees. One Wine boot stopped in the live MyRoom (state
vtable `0x649154` → `.?AVCStateMyroom@@`, block record 3, 106 entries,
control vector 106 slots) carries entry 43 = `0x1560002C`
(`MYBAGITEM10`), entry 46 = `0x1550002F` and entry 47 = `0x15500030` (the
two page-number digits, `+0x30 = 0`), and **no** entry and **no** control
with `0x1520002F`, `0x15200030` or `0x1502102C`. The live `SET` children of
the same authored block, `0x1520002D`/`0x1520002E`, are staged
(`+0x30 = 1`), which is the contrast that makes the absence meaningful:
the reader dropped the commented lines, not the family
(`~/scratch/rig-stopped-state-2/findings.md`, pack `room/myroom-a`).

## Guard map

| Id | Live leg | Outcome pinned from boot |
|---|---|---|
| `0x15200002` | `tier3_live_myroom_back_click_leaves_the_side_and_sends_5007_from_boot` | side closes, Room board repaints, one empty C2S 5007 |
| `0x15200003` | `tier3_live_myroom_goshop_click_mounts_the_shop_board_without_a_send_from_boot` | staged Item Shop board paints, no wire |
| `0x15200004` | `tier3_live_myroom_itemsell_click_asks_then_queues_5002_from_boot` | exe confirm opens, staged OK closes it and sends one 5002 body (selection + item id), worn slot waits for 5003 |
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

Wave 4 added two OPEN items: the exe control-list reader's treatment of
`//`-prefixed lines (closed in the section above: the reader truncates at
`//` and skips what is left), and the arithmetic-derivation escape for
those codes — a handler could only name them through a base-plus-delta
computation, which no read function shows. Wave 3 (GiftView) mounts the sheet and keeps four
things OPEN:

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
