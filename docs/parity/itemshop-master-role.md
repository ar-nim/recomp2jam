# Item Shop master-vs-guest role read (#396, #178 story 31)

Static-first read. The 7.55 `OTwo.exe` is the spec; no master-session frame
is needed to settle the question asked here. Target SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
5,029,888 B; REA 6.10.1 / Ghidra 12.2; image base `0x400000`, so
`VA = file offset + 0x400000`. No bytes or decompiled text are copied.

## The role gate is a Waiting gate, not a shop gate

`FUN_004ae350` (VA `0x4ae350`, file `0xae350`) tests the self master byte
`DAT_0077cd30` (VA `0x77cd30`, file `0x37cd30`; load at file `0xae38e`).
Its nonzero arm enables START `0x16202012`, MUSELECT `0x16200003`, the map
arrows `0x1620000c`/`0x1620000d`, seven skill-arrow cells `0x16200050..56`
and the three cover cells `0x1650001d..1f`; its zero arm arms READY
`0x16202013`, the alternate covers and the non-master faces. The controls
are the Waiting `0x16.../0x165...` family; the Item Shop's controls live in
the `0x142.../0x144.../0x145.../0x146...` family. Fresh decompile
`ev_aa74bced2e8264910180f80e1642cd4aa751dc3e64570b7ddb61ac7310b08663`;
the prior dossier is `ev_83890fdaf7a78e5e407a0ec988be21b436ae07be163e8fbbad1b0ec028c58ffd`
and the arm split is also pinned in `docs/parity/waiting-chrome-dossier.md`.
`DAT_0077cd30` is the local master/own-seat byte, not a readiness byte
(`docs/room-enums.md`, `docs/parity/rig-third-ten-statics.md`).

## What the Item Shop entry reads

`FUN_004984d0` (VA `0x4984d0`, file `0x984d0`) is the Item Shop state-open
writer. It copies the byte `DAT_0077cd28` (VA `0x77cd28`, file `0x37cd28`)
into state `+0x18` and selects one of `0x14202006`/`0x14202007`; it then
loads the four named font bodies and calls the tab, cart, catalog and promo
writers. That byte is the local gender byte: its other xrefs are at
`0x4986ad`, `0x498763`, `0x49aec2`, `0x49b669`, `0x49b7aa`, `0x49c474`
and `0x53c1f8`, and the try-on arm at `0x49aec2` compares a worn-slot value
against it (`docs/shop.md` §ITEMPRE). Fresh decompile
`ev_0c747ec3cce1c2538b069857d50517f9062980eb5a0e30235992f82e587c7285`;
gender xrefs `ev_b3e926f53c93228bf7583890396e0bc546d6a965a4019677d5fd357617b0c40e`.
No master byte is read.

Every region writer named by the 0.9920 entry pair was decompiled again:

| region writer | VA / file | what it reads | evidence |
|---|---|---|---|
| cards | `0x49e8d0` / `0x9e8d0` | featured count `+0x16c`, base `+0xcc`, item ids | `ev_f5a5731f208aa4fb892ff52bbbdc81d848747dc45e18c2ac39bcac64043a903a` |
| catalog filter | `0x49ead0` / `0x9ead0` | category table `DAT_00648530`, worn slot vs self gender `+0x60`, page reset `+0x78` | `ev_71f166ed851c74b73f9f9486e9981f002466040c1a7cb8f104a9984bc0626e56` |
| rows | `0x49ee90` / `0x9ee90` | goods vector `+0x68/+0x6c`, page `+0x78` | `ev_99a32c2bc0cba5c210b73d9e694ac67019829ead25334e0dc9d024a5a6281a71` |
| prices | `0x4a21a0` / `0xa21a0` | face flags `+0x144/+0x168`, record words `+0x10/+0x14`, cart count `+0x2334` | `ev_8c9dfd4d88c3a368ccb70025ad823c19d58d2a2f1bd1ad7ee7479cce69ae7011` |
| tab captions / identity | `0x4a0660` / `0xa0660` | `DAT_00648530`, level `DAT_0077cd20`, name `DAT_0077cd05` for `Lv.%d:%s` | `ev_87643ca57ac4700747e1f4979cd0dd7eb3e1b1eeea4ffb67c020165a254ca913` |
| cart enables | `0x4a1010` / `0xa1010` | cart count `+0x2334` | `ev_35f7917c4b5c0f9ce89367624d32042498d9f228dd8ef03cfe606da466998435` |
| cart rows | `0x4a1580` / `0xa1580` | page `+0x2338`, cart length | `ev_e366a742d253442275ab30e6f2989b47c4f65f4b1f68cdd79a533d8091dcfe56` |
| cart children | `0x5299b0` / `0x1299b0` | one cart record's child fields | `ev_85aac80549952201f2d90f704d3ac0d439f041600a8644c6364d886cd66bbacd` |

The level and name words are identity data, not the master byte. The
writer's own state fields and the stage catalog carry the rest. A fresh
xref read of `DAT_0077cd30` lists 50 code sites; none falls in the shop
writer range (`0x4984d0` through `0x4a2f60`). The first site above that
range is `0x4aad7a`, inside `FUN_004aac80` — a Waiting setup function, not
an Item Shop writer. Evidence: `ev_67d6011bfad52cee8dfd29916dd9b41ce24ebb21fba2565a959505846f902f56`
and `ev_2b136f7244f6f53262b28c3301ac47e77dc5fa028e4991df81d6f8bcf4271771`.

## Verdict

The exe has **no master-only Item Shop entry board, price band, cart strip
or wallet source**. The role fork that changes START/READY in Waiting never
reaches the Item Shop writers; the byte the shop does read is gender, which
selects a tab face and filters worn-slot records for either seat. So #178
story 31 reduces to the already-gated `itemshop-entry` pair at structural
**0.9920** (`docs/parity/itemshop-entry-pair.md`): one board, staged card
geometry, staged prices and the shared 5028/5029 wallet.

The port already matches this. `ScreenGame::visit_side` and `paint_side` in
`crates/o2jam-shell/src/screens/game/mod.rs` apply no role gate to
`SideScreen::Shop`, and `paint_shop_board` in `crates/o2jam-shell/src/screens/paint.rs`
reads only staged placements, goods, cart and the shared `WalletState`.
No production fix was needed.

## Guard and mutation

New guard `shots::tests::itemshop_walk_keeps_one_board_for_master_and_guest_roles`
walks master and guest seats through the same `capture_all` staging chain,
opens the shop from Waiting, rasterizes both at the native canvas and
compares their RGB buffers. With installed art it ran 1 test in 2.59 s;
with no install-root it prints `SKIP` and returns, so CI's hidden arm stays
green. Its expected side is the other seat's rendered frame; the gate's
0.9920 pair independently pins one seat to the exe frame.

`scripts/mutate.sh` inserted a guest-only refusal into `visit_side` (one
occurrence, compiling `--to`). The guard panicked at `shots.rs:5031` with
`assertion failed: guest.visit_side(SideScreen::Shop)` (exit 101), and the
script restored the tree clean. Log: `~/scratch/itemshop-master-mutation.log`.

## What remains OPEN

No qualified master-session exe shop frame exists yet; the earlier rig
attempts stopped at a CREATE ROOM modal (`docs/captures/journey-audit/178-item-shop-story-matrix.md`).
That fact no longer blocks the static verdict: the code read above settles
role independence. A captured master frame would be a **regression net**
only, with the same next step as before (dismiss the modal, then
MyRoom → Item Shop). The per-card blit offsets, goods-category join and
gem-price source remain OPEN in `docs/parity/itemshop-entry-pair.md`; they
are shared with the guest pair and are not master-vs-guest deltas.
