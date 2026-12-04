# Item-shop cart pose: the set-card frame index

Backlog row 4. Exe: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Ghidra 12.2 via REA 6.10.1. File offset = VA − `0x400000`.
Method: `docs/parity-method.md`. No exe was booted for this note.

## The exe's frame-index source

`FUN_0052b9b0` (VA `0x52b9b0`, file `0x12b9b0`) is CAvatar's paint.
It owns the phase counter at `+0x1ec`: when the object is enabled
(`+0x1e0`), it asks the timer helper at VA `0x411ea0` whether at least
`+0x1f0` ms elapsed, converts the elapsed span to integer steps with a
float remainder at `+0x1f8`, adds those steps, and wraps the counter
modulo `0x30` (a value above 48 is forced to 1). The constructor stores
`0x42` = 66 ms at `+0x1f0`. The draw-order walk then sets one image
frame per nonzero surface slot through the generic setter
`FUN_0041e0f0` (VA `0x41e0f0`, file `0x41e0f0`), which writes the
supplied index only when it is below that surface's frame count.
Evidence: `ev_4b2486be1ea63ce6b4f20cba39a97211ca102f6925fc49b4a37ad5d247f23df3`
(avatar paint region) and the earlier pin in `docs/equip.md` §Worn-figure
animation. So the card pose is a **phase-selected frame of the same
body**, not a different sprite: 66 ms per step, 48-step wrap.

`FUN_00529230` (VA `0x529230`, file `0x129230`) is the set-card writer
called from `FUN_0049e8d0` for each `0x1401d088 + slot` control. It
writes the card box, the two bonus strings, and calls `FUN_0052b480`
to restage the item bodies; it writes no fixed figure frame. The
visible frame therefore comes from the paint phase above, not from
this writer. Evidence:
`ev_1f398edd7afab2f9bee9a321fa1713118497d3bacff7bc3b5c2a8c3454bba8c6`.

`FUN_0052a2b0` (VA `0x52a2b0`, file `0x12a2b0`) is the equipment-slot
setter: it selects slot controls 0/4/5/3/6/7/8/9/10/11 and forwards
the equipment word to the frame setter. It does not choose the
card-figure animation frame; the phase above does. Same avatar-region
evidence as the paint read.

## Which phase the two pinned frames sampled

The v3 entry frame `060ab2af67929fa64d2f22d39ac6f1a74034bc87ac4bf3931827ec16cd1de680`
matches slot-2 sprite **frame 21** exactly on all four cards; that is
why `SHOP_FEATURED_FIGURE_FRAME` was 21. The v3 cart frame
`c2e056b84de2b04c393df55ec90323bb9e129aedb59fa876d97c8c632ed03e45`
samples **frame 9**: cards 3 (`SA0401.ojs`) and 4 (`SA0302.ojs`) are
not covered by the BUYITEM sheet and match frame 9 word-for-word at
5-bit precision. Cards 1 and 2 are occluded by that sheet. Each
candidate lands at the pinned parent origin plus the difference
between its own record anchor and frame 21's, matching the exe's
anchor-additive blit (`FUN_0052b9b0` passes `+0x1e4/+0x1e8`, not a
per-frame top-left).

This classifies a discrete frame from the pinned regression frame; it
does not tune a pixel constant. The exact wall-clock phase at the cart
capture is not recoverable from a still image, and is not claimed.
What is pinned is the frame index (9), the 66 ms/48-step source, and
the anchor rule that makes that frame land on the exe pixels.

## Port

`SHOP_FEATURED_FIGURE_FRAME` stays the entry reference (21). A second
named loader frame stages the cart sample (9). Featured figure anchors
are stored relative to the entry reference frame, so the painter can
keep one pinned parent origin for every phase. The cart shot restages
the figures after BUYITEM opens the sheet; the entry shot is untouched.
