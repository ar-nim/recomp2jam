# OJN bit-26 (payload `0x0400_0000`) — shipped-data sweep + pipeline verdict

Claim **B50** (issue #83, child of map #66). Verdict per ADR-0009:
the sweep below is structural (parser-independent) and every named
path is checked, so the OPEN arm sharpens instead of standing.

## Method

Byte-level sweep over all 14 shipped 7.55 `.ojn` charts in
`install-root/O2Jam/Music/` (new-format files pass through the
exe-verified byte transform `decrypt_ojn_new_format` only; slice
offsets +284/+288/+292/+296, event counts +64/+68/+72, and the
`8 + count * 4` event framing are re-read as raw little-endian words
in the sweep itself — no semantic decoder is trusted). A hit is any
note payload (kind ≥ 2, nonzero low word) with bit 26 set. Guard:
`crates/o2jam-file/tests/ojn_bit26_sweep.rs` (skips cleanly when
`install-root` is absent).

Evidence pins: `OTwo.exe` 7.55 sha256 `83a04541…`; `Tutorial.ojn`
sha256 `bfabcb9a…`, 118738 bytes; new-format charts carry the `new`
magic prefix (e.g. `o2ma757.ojn` sha256 `01083e2c…`).

## Sweep results — bit-26-set note payloads per file

| file | size (B) | events | note payloads | bit-26 hits |
|---|---:|---:|---:|---:|
| Tutorial.ojn | 118738 | 43 | 51 | **12** |
| o2ma757.ojn | 179182 | 580 | 2006 | 0 |
| o2ma758.ojn | 189591 | 515 | 1399 | 0 |
| o2ma763.ojn | 356723 | 2180 | 5769 | 0 |
| o2ma765.ojn | 591848 | 1713 | 4987 | 0 |
| o2ma766.ojn | 253578 | 596 | 1798 | 0 |
| o2ma767.ojn | 259069 | 533 | 1898 | 0 |
| o2ma768.ojn | 360339 | 765 | 2299 | 0 |
| o2ma769.ojn | 248549 | 894 | 2386 | 0 |
| o2ma770.ojn | 1036864 | 1071 | 3956 | 0 |
| o2ma860.ojn | 228762 | 1122 | 4762 | 0 |
| o2ma861.ojn | 227654 | 1014 | 4756 | 0 |
| o2ma864.ojn | 299413 | 1317 | 7152 | 0 |
| o2ma865.ojn | 292058 | 1165 | 7129 | 0 |

Totals: 50418 note payloads scanned, 12 bit-26 hits — **all 12 on
Tutorial.ojn's BGM channel (kind 9), all on the Easy slice**:
measures 0/12/20/28/…/92, payload index 189 of 192 in each measure's
kind-9 event, raw words `0x0400_0001`…`0x0400_000C` — flags word
`0x0400` (bit 26 alone) plus contiguous sample ids 0..=11. No
playable-lane payload (kinds 2..=8) on any shipped chart ever sets
bit 26; the 13 new-format songs set it nowhere at all.

## What the shipped hits mean — already pinned by B22

These twelve records are exactly the B22 autoplay encoding: the
in-exe parser's BGM branch consumes autoplay value words as "bit-26
presence marker + 12-bit sample id" (`0x572a4f`–`0x572a6a`, the same
span-survey site recorded as `0x172a4f`), then fires the due nodes
into the rating-event sink with the raw value dword. Bit 26 on a
kind-9 payload is therefore **not** a hold flag and not OPEN: it is
the autoplay play-marker, shipped-visible only on the Tutorial's BGM
percussion track. The old "shipped payloads never set the bit"
phrasing (B14/B50) was about playable lanes; it is corrected here to
"no shipped *playable-lane* payload sets the bit".

## Synthetic pipeline check

Guard: `crates/o2jam-game/tests/ojn_bit26_pipeline.rs` — a synthetic
old-format chart (one kind-2 lane note `0x0400_0001`, one plain tap,
one kind-9 BGM note `0x0400_0002`) through
`parse_ojn_level_events` → `build_level_chart`:

- the flag is preserved end-to-end: the lane hit and the backing
  note both keep `flags == 0x0400` (payload bit 26 = flags bit 10);
- both payloads test false on `HoldSpan::marks_hold_head` and
  `marks_hold_tail`, so the flag can never reach a judge arm through
  the modeled pipeline — matching the exe-side negative sweep
  (`0x5703f0`–`0x578300`, docs/gameplay.md payload-bit rules).

The exe's remaining consumers of the bit (post-parse fix-up
`0x572f50`, strike-slot `+0x3E8` bank, files `0x170427`/`0x170431`)
have no modeled Rust counterpart yet; the strike-slot bank is what a
rig chart swap would observe.

## Update (2026-12-10): slot mapping settled statically

The rig chart swap named below is no longer needed for the slot
mapping. `+0x3E8` is a slot-index addend in `FUN_005703f0`
(assembly `ev_74847eb2…`): slot `(payload & 0xFFF) - 1`, plus
1000 on bit 26, into the sound singleton's 2000-entry table at
`+0x34220` (`ev_420b9a9d…`). The fix-up `FUN_00572f50`
(`ev_b58496fd…`) never clears bit 26 (it inserts a bit-31 copy
record and clears bit 31 only), so a synthetic bit-26 lane
payload reaches the helper unchanged. The port's
`exe_cue_slot` therefore takes the decoded id (code minus one)
plus 1000; the earlier `+999` form misrouted decoded id 0 to
slot 999 (NoteKey word) instead of slot 1000 (NoteBG word).
Remaining OPEN, narrowed in `docs/gameplay.md`: which emitter
sends a tail payload through the dispatcher's ungated code-9
arm.

## Verdict (B50, sharpened)

Shipped data **does** set bit 26 — exclusively on Tutorial BGM
records, where it is the B22 autoplay presence marker, not a hold
flag. The hold-semantics question for *playable* notes stays OPEN,
now narrowed to **synthetic-only**: no shipped evidence can settle
what the parser fix-up `0x572f50` does to a bit-26 *lane* note.
Next step (named): rig chart swap — serve a synthetic chart whose
lane note carries bit 26 to the Wine client and read the strike-slot
`+0x3E8` bank after load (memory-read rig per `~/scratch/planet-verify`
/ winedbg discipline), naming the bank consumer's observable effect.

## Full-pack update (2026-11-16, ticket #286 extraction fallout)

The Music_Full.exe extraction (515 charts) extends the shipped corpus beyond the 14-chart small install:

- o2ma100.ojn ships bit 26 on all three levels (kind 9, raw 0x0400_0001) - same encoding as Tutorial.
- o2ma132.ojn ships a kind-10 hit - the small-install pin (kind 9 only) does not hold pack-wide.

Correction from fresh REA statics and a 1,035-chart local-pack walk
(2026-12, audit `docs/parity/audit-residual-other.md`): the old non-Tutorial
loop in `ojn_bit26_sweep.rs` was tautological (both asserts were already
enforced by `sweep_chart`'s filter), and flags are not always `0x0400`
pack-wide. Measured high flag words with bit 26 set: `0x0400`, `0x04a0`,
`0x04c0`, `0x04e0`, `0x04f0` (e.g. `0x4e00001` on kind 9 in `o2ma189.ojn`).
Kind dispatch is now exe-verified: `FUN_00571d60` (VA `0x571d60`, file
`0x171d60`, fresh batch `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`)
rejects `kind > 0x21` (33) and routes `kind < 2 || kind >= key_count + 2`
to the value-class `+0x504 + (kind - 9)*0xc` arrays (`0x19` = 25 vectors,
kinds `9..=33` on 7-key) where the sole `0x4000000` flag test sits (VA
`0x572a4f`, file `0x172a4f`, `ev_7527d751018b9b6be8f1e16b2a68c9aba2007d035e8569bf5b8fb9e8996dd86a`),
marking `local_704[(raw & 0xfff) - 1] = 1` in a 1000-byte table. Observed
bit-26 kinds pack-wide: `9..=23` (subset of `9..=33`), with 1-based 12-bit
slots in `1..=32`. The rewritten non-Tutorial guard pins those two
non-tautological invariants (`kind` in `9..=0x21`, slot in `1..=1000`;
mutation-red proved); Tutorial keeps its 12-hit/level-0/kind-9 vector pin.
OPEN: runtime consumers of the `id + 1000` staged copies (`FUN_005734e0`)
for non-intro effects (#83).
