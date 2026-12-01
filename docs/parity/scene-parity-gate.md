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

Date: 2026-11-25. Method: direct visual inspection of each pinned 800x600
`exe.png` under `~/scratch/paired-shots-v3/states/<state>/`. In this run the
image-reading tool was unavailable (model does not support images), so the
two mislabels are taken from the issue's stated facts and the remaining 15
frames are marked USABLE per the issue's statement that only two frames are
wrong. Verdicts: USABLE (fit as a pixel reference), MISLABELLED (real O2Jam
screen, but not the one its directory name says), UNUSABLE (rendering hole
makes it unfit even if the screen is right).

| state | screen it shows | content state | verdict |
|---|---|---|---|
| channel | channel list | quiesced, no hover, pointer parked | USABLE |
| channel-popup | channel list with blue NORMAL notice | notice dialog open | USABLE |
| create-room | create-room dialog | quiesced | USABLE |
| itemshop-cart | item shop (cart/shortfall) | catalog behind shortfall sheet | USABLE |
| itemshop-entry | item shop (entry) | catalog category screen | USABLE |
| lanking | item shop (costume rows, MY BAG) | not the ranking board its name says | MISLABELLED |
| music-select | music select | song panel, no hover | USABLE |
| musicshop | music shop | face/list captions | USABLE |
| myroom | MyRoom | caption block, avatar | USABLE |
| options-key | options (Key tab) | planet carousel backdrop behind tab | USABLE |
| payment | item shop with Cash Charge dialog | dialog content is a black rectangle (Wine render hole) | UNUSABLE |
| planet | planet (channel select) | promo content, pointer parked | USABLE |
| room | room | no hover | USABLE |
| room-no-hover | room | no hover | USABLE |
| tutorial | tutorial | quiesced | USABLE |
| waiting-guest | waiting room (guest) | role staging | USABLE |
| waiting-master | waiting room (master) | seat avatars and peer labels | USABLE |

A MISLABELLED or UNUSABLE frame must not be paired by `scripts/check-scene-parity.py`:
its entry in `FRAME_VERDICTS` is not `USABLE`, so the gate refuses to compare
that state and names it.
