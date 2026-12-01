# Scene parity gate (#1187)

The gate could stay green while a scene was visibly wrong: nothing
compared our pixels with the exe's. `scripts/check-scene-parity.py` does,
inside `scripts/gate-check.sh` for the quick and full arms.

## What it compares

Each mapped state's pinned exe frame against our headless native shot,
800x600 against 800x600, through the pair-SSIM measure that
`scripts/check-pair-ssim.py` already implements: raw SSIM, and structural
SSIM (both frames gaussian-blurred first, which washes glyph detail and
keeps placement, elements and backgrounds).

The bar is the owner's, from 2026-11-23: **structural SSIM at or above
0.99**. Raw is printed nowhere; it waits on the font-convergence
decision, not on paint.

## The mapping

| exe state | our shot |
|---|---|
| `planet` | `planet-native.png` |
| `musicshop` | `musicshop-native.png` |
| `myroom` | `myroom-native.png` |

A state belongs here only once a native shot exists for it. Adding a row
is how coverage grows; the row is a claim the gate then holds you to.

## Known fails

A state below the bar is either a defect the gate should fail on, or a
gap with a ticket. The second kind is listed in the script with its
ticket and the value measured when it was added:

| state | ticket | structural when added |
|---|---|---|
| `myroom` | #1198 | 0.9867 |

Two rules make the list honest:

1. A state **not** listed must pass; below the bar is a gate failure.
2. A listed state that **reaches** the bar fails the gate until its entry
   is removed, so an exception cannot outlive the gap it names.

## When it skips

No exe frames (CI, a fresh checkout) or no shots directory: the script
prints a named SKIP. No debug binary: the gate step prints its own named
SKIP, because the quick arm builds before it runs.

## What it does not do

It is a regression guard, not a parity proof. It catches a scene that
moves away from the exe; it cannot certify one that was never close.
Field-for-field parity is still the pinned-capture work in
`docs/parity/`, and a different scenario on either side is not evidence
(`CODING_STANDARDS.md`, same-scenario rule).


## Reference frame provenance (issue #1202)

Date: 2026-12-01. Method: every pinned 800x600 `exe.png` under
`~/scratch/paired-shots-v3/states/<state>/` was opened and read by the main
agent, one frame at a time, after a lane could not (its model has no image
input and said so). Directory names were not trusted: two of them lie.

Verdicts: USABLE (fit as a pixel reference), MISLABELLED (a real O2Jam
screen, but not the one its directory name says), UNUSABLE (a rendering
hole makes it unfit even when the screen is right).

| state | screen it shows | content state | verdict |
|---|---|---|---|
| planet | Planet board: channel emblems H/M/G plus QUEST and TUTORIAL | promo panel under the emblems, pointer parked | USABLE |
| channel | Channel dialog (Ch.01-Ch.04, 입장) over the Planet board | four channels listed, Ch.03 highlighted, no notice | USABLE |
| channel-popup | the same Channel dialog with the blue NORMAL-mode notice and OK | notice open over the list | USABLE |
| room | channel room list (ALL/NORMAL/LIVE, six slots) | **empty** list, empty user panel, no hover | USABLE |
| room-no-hover | the same room list | differs from `room` in 2087 px: hover state, no dialog | USABLE |
| create-room | CREATE ROOM dialog over the room list | NORMAL/LIVE/GHOST offered, 3KEY DRUM and 7KEY MIX disabled, password empty | USABLE |
| waiting-master | Waiting room, two member seats | local seat is the master: READY, BPM 124, SPEED x1 | USABLE |
| waiting-guest | the same Waiting room from the guest seat | differs from `waiting-master` in 1197 px, almost all in the seat-1 label bar | USABLE |
| music-select | Waiting room with the song panel (곡선택) at the lower right | one member seated, song panel open, no list hover | USABLE |
| tutorial | Tutorial lesson page **1/13** | keyboard graphic, hands, opening text, highway on the left | USABLE |
| itemshop-entry | Item Shop entry face: four featured costume cards | cards at 4500, 코스튬 상점 rows, empty bag, page 01/03 | USABLE |
| itemshop-cart | Item Shop with SHOPPING BAG open plus the purchase confirmation | one cart item at 4500, totals G 0 / W 4500, MESSAGE dialog | USABLE |
| musicshop | Music shop side screen | list and face captions, no preview running | USABLE |
| myroom | MyRoom | bare mannequin, empty bag, page 01/03, no speech bubble | USABLE |
| options-key | Options dialog, Keyboard tab (키보드) | 7KEY selected, key preview visible, DEFAULT/SAVE/EXIT | USABLE |
| lanking | **Item Shop entry face**, the same screen as `itemshop-entry` | costume cards and MY BAG; **not** the ranking board | MISLABELLED |
| payment | Item Shop with the Cash Charge dialog | the dialog's content is a black rectangle: Wine could not render the embedded page | UNUSABLE |

Two consequences the gate now enforces: a MISLABELLED or UNUSABLE frame is
refused before any comparison, and `lanking`/`payment` cannot enter `PAIRS`
until they are re-captured. What each state needs staged on our side is a
separate question, tracked in the ticket, not decided here.
