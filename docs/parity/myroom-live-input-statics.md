# MyRoom live-input statics (#916 interaction pool)

Static-first spec for the three non-DEAD MyRoom NONE ids with exe handlers.
Target: `OTwo.exe`, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
5,029,888 bytes, REA 6.10.1 / Ghidra 12.2, image base `0x400000`, so
`VA = file offset + 0x400000`. No decompiled text or original bytes are
copied here; CP949 strings are named by their VA and meaning.

## Dispatcher site

`FUN_004a3ee0` (VA `0x4a3ee0`, file `0xa3ee0`) is the MyRoom control
dispatcher. The three codes below are separate early cases, not a
shared handler: BACK sits below `0x15200003`, GOSHOP is the first case
of the middle switch, ITEMSELL is its next case. Evidence:
`ev_87fc0d4d6927aefa4047b8d9095f83d87dba573cdd365a7c9fc15291bf14f214`
(dispatcher batch) and `ev_b3859ef1c1cceadd4c32d67493da87e1cc0d1a96757d005b551b9147b98647fd`
(fresh read back of the same function).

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

## Guard map

| Id | Live leg | Outcome pinned from boot |
|---|---|---|
| `0x15200002` | `tier3_live_myroom_back_click_leaves_the_side_and_sends_5007_from_boot` | side closes, Room board repaints, one empty C2S 5007 |
| `0x15200003` | `tier3_live_myroom_goshop_click_mounts_the_shop_board_without_a_send_from_boot` | staged Item Shop board paints, no wire |
| `0x15200004` | `tier3_live_myroom_itemsell_click_asks_then_clears_the_worn_slot_from_boot` | exe confirm opens, staged OK clears the worn slot and repaints, no wire |

## Limits

The exe's meaning of parent `+0x4c` and the writer of `DAT_00779924`
are not needed by these arms and stay OPEN. Whether the 5002 sell body
on confirm matches the shipped reply handler is pinned separately in
`docs/equip.md`; this lane only guards the click-to-confirm leg and the
local clear our client performs on OK.
