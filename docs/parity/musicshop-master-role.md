# Music Shop master-vs-guest role read (#401, #179 story)

Static-first read. The 7.55 `OTwo.exe` is the spec. Target SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
5,029,888 B; REA 6.10.1 / Ghidra 12.2; image base `0x400000`, so
`VA = file offset + 0x400000`. No bytes or decompiled text are copied.

## The state-open writer stages one sheet and one catalog

`FUN_004c6d70` (VA `0x4c6d70`, file `0xc6d70`) is the Music Shop state
open. It cues scene 10, builds the scene object at state `+0x58`,
registers its tick arm, then calls the sheet and board writers in this
order: `FUN_004c72a0`, `FUN_004c7b80`, `FUN_004d6790`,
`FUN_004cc980(1)`, `FUN_004cfe10`, `FUN_004cf480`, `FUN_004cf610`,
`FUN_0048c890(0x1a201010, 1)`. It clears the TOP100 press by fetching
control `0x1a20007d` and calling the setter `FUN_00409bd0(0)`.

The only global the writer reads is the song-vector base
`DAT_0077a868` (at `+0x68/+0x6c/+0x9c`), used to compute five-row page
counts and call `FUN_004cbdd0` once per song. It reads no role byte:
not the self master byte, not the gender byte, not a seat array. The
sheet name is the single `BOUND "State_MShop.bnd"` header in the
pinned `ControlList_Interface.txt` block (`docs/musicshop.md`), with
138 rects paired by control ordinal. Fresh decompile of the open and
its five row/pager helpers:
`ev_79d0e709e8826e44c28a7595d5a53868e42418b21d3200ed772ae4312b2319d9`;
pseudocode page for the open:
`ev_1ef21df264236ce92931f8f57187f03feb0614de4ec882be974754f9c6e0cb79`.

## The master byte has no xref in the shop writer range

`DAT_0077cd30` (VA `0x77cd30`, file `0x37cd30`) is the local
master/own-seat byte. `FUN_004ae350` (VA `0x4ae350`, file `0xae350`)
tests it to switch Waiting between START and READY
(`docs/parity/itemshop-master-role.md`). A fresh xref read lists 50
code sites; none falls between the Music Shop open at `0x4c6d70` and
its last sheet helper `FUN_004d6890` at `0x4d6890`. The nearest lower
site is `0x4c4835` in `FUN_004c47a0`, a Result back/retry writer that
enables controls `0x17100001`/`0x17200005` and checks occupied peers;
the nearest higher site is `0x4dd575` in `FUN_004dd460`, the Loading /
Playing wire-send wrapper. The remaining sites are Waiting, Result,
Playing and lobby send paths, not Music Shop writers.

Evidence master-byte xrefs:
`ev_767d75e2a70846b2454af133ecc6381b2381a371e62d4db57f7e199a04fc442f`;
Result writer decompile:
`ev_10ffa56a917b40805ce23775b204c953fa0b0047fd2a6407e4899fead9b2f54c`
(batch view
`ev_3134bc94e6f4f57b807241f4dbb665f3ef40c9c18f85cec8ca590d834796ba89`).
The direct callee set of the open and of the control handler
`FUN_004c7f70` (VA `0x4c7f70`, file `0xc7f70`) contains none of those
50 xref sites. Their call targets are the shared control/frame setters,
the catalog readers, and vtable `+0x5c` sends; the handler's rank-select
word `+0x538` is set through `FUN_004d66b0`, and its rank rows are
paged by `FUN_004d3cc0`/`FUN_004d4b10`, which read state vectors at
`+0x1c0..0x24c` in `0x1b4` strides and page `+0x9c`. The five-row board
writer `FUN_004d4b10` reads the same vector base and page. No role
word enters any of them.

For contrast, the gender byte `DAT_0077cd28` has seven xrefs, all in
the Item Shop range `0x4986ad..0x53c1f8`, and none in the Music Shop
writer range (`ev_0727b482e09e90ba4a132cd8bb1d52f201658657649ae758f02044b0581db29d`).
So the role fork that changes Waiting chrome never reaches either
shop's board; the byte the Item Shop reads is gender and is not read
by the Music Shop at all.

## Verdict

The exe has **no master-only Music Shop sheet, catalog, rank vector or
TOP100 arm**. One bound sheet, one catalog vector and one shared set
of state words feed the board for either seat. The role-dependent
music-select and download gates live in Waiting
(`docs/room-enums.md`, `docs/music-availability.md`), before the side
visit; they decide which lobby controls the seat sees, not which
Music Shop pixels it paints.

The port already matches this. `ScreenGame::visit_side` and
`paint_side` in `crates/o2jam-shell/src/screens/game/mod.rs` apply no
role gate to `SideScreen::MusicShop`; `stage_music_shop_walk_board`
and the music-shop painter read staged placements, the same catalog
and the shared cart/flag state. No production fix was needed.

## Guard and mutation

New guard
`shots::tests::musicshop_walk_keeps_one_board_for_master_and_guest_roles`
walks a master and a guest seat from the same scripted boot to Waiting,
stages the same bound art and song catalog, opens the Music Shop from
the live `visit_side` path, rasterizes both with
`shoot_side_native` and compares their RGB buffers. With installed art
it runs with real catalog and art; without install-root it prints
`SKIP` and returns, so CI's hidden arm stays green. Its expected side
is the other seat's rendered frame; the 0.9906 scene pair pins one
seat to the exe frame (`docs/parity/scene-pairs.md`).

`scripts/mutate.sh` inserted a guest-only refusal into `visit_side` (one
occurrence, compiling `--to`). The guard panicked at `assertion failed:
guest.visit_side(SideScreen::MusicShop)` (exit 101); the script restored
the tree clean and the guard passed again with no SKIP line. Logs:
`~/scratch/musicshop-master-mutation.log`, `~/scratch/musicshop-master-green.log`.

## What remains OPEN

No qualified master-session exe Music Shop frame exists; the pinned
0.9906 pair is a guest-seat capture. That no longer blocks this
verdict: the code read settles role independence. A master frame would
be a regression net only, with the same next step as before (dismiss
the CREATE ROLE modal, then enter the shop from that seat). The
per-cell rank contents, 5011 rank source and config-sourced initial
sort direction stay OPEN in `docs/musicshop.md`; they are shared with
the guest pair, not master-vs-guest deltas.
