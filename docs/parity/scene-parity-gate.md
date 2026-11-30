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
