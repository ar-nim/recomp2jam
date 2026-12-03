# `DIALOG_GIFTVIEW`: a wired mount, bound geometry parked in the client

Version pin: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Method: `docs/parity-method.md`. REA/Ghidra 12.2, hash pin
`547bdf93bd6e607cbb88c4dbd6133b7dc54ce7ab567c389324768dbdb3e68c2c`.

This note closes the 15 `N` paint rows of `DIALOG_GIFTVIEW` in the
generated census: the exe mount is identified statically and the rect
source is staged. No player-visible frame is claimed; the client has no
wire-to-sheet mount.

## EXE read — who opens the sheet

The wire-response handler `FUN_00490950` (VA `0x490950`, file `0x90950`)
tests message id `0x139a`, the 5018 `GetGiftMessageListResponse` of
`docs/gifts.md`. Its match arm derives a row count from the global run
`DAT_0076fc7c..DAT_0076fc80` at stride `0x168`; when that count is
non-zero it posts scene message type `0xc` with no payload through
`FUN_00478c90`. That poster packs the word as
`(type << 0x10) | (subtype & 0xfff)`.

The scene pump `FUN_00476330` (file `0x76330`) walks its queue at stride
`0x110` and switches on the high word of the last record. Case `0xc`
allocates `CDGiftView`, calls its constructor `FUN_0045a0d0` (file
`0x5a0d0`) and invokes virtual slot `+0x68` with the record. The
`CDGiftView` vftable at VA `0x645f5c` (file `0x245f5c`) stores
`FUN_0045a210` (file `0x5a210`) in that slot. The constructor stamps the
two vftable pointers at object offsets `0` and `0x3c` and derives the
page count from the same `0x168`-stride gift run.

Evidence: batch decompile
`ev_32480454696d958d6ad079e378150530837961df3c35a5334e81b4047fc51f4a`
(handler, pump, constructor, show, writer and chrome arms) and vftable
bytes `ev_231475f942fe2b12712666304b22795787a706a52d3325674adaab2b4b38dd57`.

## EXE read — the bind and its rects

The show method checks virtual `+0x20`, stores its record argument at
object `+4`, resolves the four page-plate ids `0x2c500010..0x2c500013`
and then calls the row writer `FUN_0045a620` (file `0x5a620`) and the
pager writer `FUN_0045ad30` (file `0x5ad30`). The row writer derives the
page count into `+0x180`, clamps the cursor at `+0x184`, resolves text
ids `0x2c400006..0x2c40000f` through `FUN_004337c0`, and reads each
gift record at offsets `+0x1d`, `+5`, `+0x35` and `+0x65` within its
`0x168` stride. The chrome arm `FUN_0045a430` (file `0x5a430`) maps
`0x2c200002..0x2c200005` to close, gift-box navigate, and page steps.
That is a static mount, not a captured frame.

The shipped `ControlList_Interface.txt` block `DIALOG_GIFTVIEW` declares
`BOUND "Dialog_GiftView.bnd"`: 20 entries and 19 rects. The loader pairs
a control with rect `(code & 0xfff) - 1` (`entry_takes_rect`, file
`0x548640`, ev `3a869bb7…`), so low word `1` is the frame at
`(256,122)-(542,477)` and the block-self id at low word `0` gets no
rect. The `.bnd` body sits at archive offset `0x3a96b6a`: the nickname
text (low word `6`) is `(96,75)-(246,86)`, contents 1 (low word `0xa`)
is `(97,147)-(246,158)`, and the first page plate (low word `0x10`) is
`(123,257)-(137,274)`. Children are parent-local; staged canvas rects
are `frame + child`.

## What the client does now

The live boot stages the block through
`live_art::stage_gift_view_sheet_parked` into a `ScreenGame` slot. No
5018 answer opens it, no writer fills its rows, and no input owns its
chrome. Guards:
`gift_view_sheet_stages_inking_rects_from_its_bind` (geometry and four
independent rect pins),
`live_boot_stages_everything_paint_and_dispatch_consume` (boot chain to
the parked slot), and
`paint_declared_ids_are_staged_or_documented_open` (15 of 16 ids ink;
the block-self id stays OPEN by design).

## OPEN — exact missing piece

`N-MOUNT`: the missing piece is the client's 5018-to-sheet mount, not a
rect source or a writer. Next evidence step: pin one qualified 7.55
frame with a non-empty gift list, name the host and its gift rows, then
wire a 5018 answer from boot through the staged slot and connect the
four chrome arms. Until then the staged sheet is geometry only
(ADR-0012).
