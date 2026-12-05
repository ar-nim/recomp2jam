# STATE — recomp2jam parity loop (read this first)

## Where the loop is
Static-first port of O2Jam 7.55 into Rust. Main is green at 06d3d2dd+
(pushed), gate `PASS: 9 state(s)`, reachability orphans 0. 54 issues stay
open. The spec census is complete: #287-#290, #299, #300, #315 fully ticked;
#293 has 18 rows left, #294 has 3, #301 has 1, #750 has 4; #297/#298 stay
open on named evidence steps (billing session join, t240 arms).
Interaction pool (#916): 438 ids = 78 LIVE / 205 SEAM / 155 NONE; Waiting
pool +3 LIVE this wave (seat-zero fix included), Music Select lane running.

## Just landed (this wave)
- two-member-statics: sort of 7 tickets; CLOSED #672/#673/#686 (Result rows
  read staged records; RETRY re-stages walked cover). #623/#655/#657/#659
  commented CAPTURE-GATED with two-client next steps.
- waiting-live-guards: 3 tier-1 guards + seat-zero fix. #916 commented.
- Close-gate lesson: a guard whose subject has a live caller must be
  declared with its live chain, not "tier 0 seam" — the gate refuses the
  ambiguity. Cite the tier-3 painter guard when one exists.
- Flake: stuck test binaries can deadlock a lane waiting on its own bash
  call; kill the binary (check %CPU first), the lane resumes on return.

## Running lanes (subagent names)
- music-select-live-guards: tier-2/3 guards for top Music Select controls.
- playing-spec-2: next 3 unchecked #293 rows (skipping 9/17/18).
Both were nudged after stuck binaries were killed; expect re-runs.

## Next tick
Land the two running lanes; verify guards + one mutation each. Then the
Room (15 NONE) and Result NONE pools from the interaction inventory, and
#293's remaining rows. OPEN follow-ups: random-mask ALL latch read
(`0x2720004e` in the sort handler), #293 row 18 verdict-byte writer,
`settle_payment` pump fix, #605 invalid-pick frame, lanking re-capture.
