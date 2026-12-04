# Music Shop

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| category tabs `0x1420100a..0e` (5) rebuild the goods list: state `+0x58` = tab index (clamped to 4), `+0x59` = submenu, `+0x5c` = genre filter; category table `DAT_00648530` has 6 words per tab | `file 0x98bc0` → `FUN_00498bc0` | `DAT_00648530`, state `+0x58/+0x59/+0x5c/+0x168/+0x144/+0x16c` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| shop rows: 5 per page (`MSHOP_SONG_ROWS`), 12 owned rows, 5 cart rows, 12 songs per pager page, 8 TOP100 header rects (`0x1A20007D..0x84`) | `docs/musicshop.md` + `FUN_00498bc0` | `MSHOP_*` constants | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| tier buttons `0x1A201011..15` (GOLD/BLACK/BLUE/RED/SILVER) select a labelled tier bucket: state `+0x14e` = code − base, `+0x27` = page 0, `+0x88` = search flag 0, six button frames via `FUN_0048c810(base,6)`, four box frames at tier + 1, and five rows from the selected 0x1b4-stride vector at `+0x1c4 + slot*0x10`; the five captions come from VA `0x64a7ac/78c/76c/748/730` | `file 0x4ca820` (`FUN_004ca820`), `file 0x4c7f70` (`FUN_004c7f70`), `FUN_004d3cc0`/`FUN_004d4b10`, `FUN_004cc980` | state `+0x14e/+0x27/+0x88`, `DAT_0064a7ac..0x64a730`, label word `+0x194`, catalog stride `0x1b4` | `pinned` | `ev_0d6126ab54dbc69aa451d9c4a3cc3bd26b845c5924842ad5ce80de6dfdd24d62`, `ev_1bc76d02750b2afcd26c43f61ddaef2e279cb7444d84fa6bca3cd245916fc500` |
| web control navigates to `http://game1.o2jam.com/gamemusic/gamemusic.asp` and receives a form POST body, never a `?`-joined URL | `file 0xd2ff0` → `FUN_004d2ff0`, literal `file 0x24a9e8` | VA `0x64a9e8` literal, `FUN_0057dac0` buffers, `FUN_0057de00` content type | `pinned` | `ev_9e6e6b560da4b8018be1581a493cdf7b760e6d684f3ed3bbad3b64094e22c36c`, `ev_0510bdcf15e9daf2e07258a78df06aec70993b54d6049af0e13517eac906dfef`, `docs/web-request-shape.md` |
| form body serializes `mids`/`nid`/`hid`/`wid` in that order from sorted base-10 32-bit id lists, commas inside a list, empty value for an empty list | `file 0xd3170` → `FUN_004d3170` | record fields `+0x134/+0x148/+0x14c`, `FUN_004d6d10` sort, `FUN_004d0ee0` comparator | `pinned` | `ev_03a56736d38489e2fd76f231e75b8c01b2024cae06d58caea5f1c965cadebe1b`, `ev_c0a176c8accdb73142e512861ea1e862c26e97456be1dc48bdf77f61c37506ab`, `docs/web-request-shape.md` |
| `gameUser_list.asp` full URL: only a bare suffix literal is pinned; host, path and query need a browser-navigation capture | `file 0x24df20` → consumers `FUN_0057f690`/`FUN_00580d70` | `FUN_005f7310` suffix test, object word `+0x1020` | `found` | `ev_52381b8650dd27228056f01446653508432d218f4b32715da662d07d47123e66`, `ev_fd660489aaaab606a846989f8e7cb207792e25b7f2c12dd1481e215e719553c9`, `docs/web-request-shape.md` |

### Tier selector (#1210)

Static read on 7.55 SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
The five codes arrive in two arms. `FUN_004ca820` compares the code against
the open interval `0x1a201010..0x1a201016`, formats one of five pinned CP949
captions (VA `0x64a7ac`, `0x64a78c`, `0x64a76c`, `0x64a748`, `0x64a730`; the
byte reads are `ev_8e7b77b1…`, `ev_60027967…`, `ev_9f4a5b42…`,
`ev_849ca3b5…`, `ev_c01ea994…`) and calls `FUN_00513c60` with color
`0xfff9` and font `0x11`. REA finds no resolved direct callers of
`FUN_004ca820`; its reachability is the vtable dispatch recorded in
`docs/pins/control-census.md`.

`FUN_004c7f70` is the list arm: it clears the preview plates, sets the six
tier button frames over the base `0x1a201010`, writes the tier index
(`code − 0x1a201010`, so 1..5 for these rows) at state `+0x14e`, zeroes the
page (`+0x27`) and search flag (`+0x88`), frames the four box-line controls
at `tier + 1`, then calls `FUN_004d3cc0` (page count) and `FUN_004d4b10`
(five row texts). Both list helpers index a family of 0x1b4-byte vectors
starting at state `+0x1c4`, with an 0x10-byte stride per tier; the page count
is the vector length divided by five, with one extra page when the remainder
is nonzero. `FUN_004cc980` builds GOLD..SILVER vectors by the record's
`+0x194` label word, which `docs/file-formats/ojn.md` pins as OJNList.dat
table 5 category 1..=5.

**Contradiction, not silently resolved:** `docs/pins/control-screening.md`
first described this as "switches the music-shop rank table by tier". The
decompiled arm does **not** write the rank-table selector at `+0x538`;
`FUN_004d3cc0` only *reads* that word. The tier switch is `+0x14e`, and the
rank-table selector is a different set of header buttons (#828).

Our board stages table 5 into five id buckets at catalog staging
(`ScreenGame::set_song_catalog_with_labels` →
`MusicShopState::stage_tier_labels`), selects the bucket by the active tier in
`visible_rows`, and posts the pinned caption against the pressed staged rect.
The bucket's internal order is a shell seam (catalog order); the exe's own
vector order and any 5011-side producer stay OPEN. Guards:
`gold_tier_button_selects_the_gold_label_bucket`,
`black_tier_button_selects_the_black_label_bucket`,
`blue_tier_button_selects_the_blue_label_bucket`,
`red_tier_button_selects_the_red_label_bucket`,
`silver_tier_button_selects_the_silver_label_bucket` (Tier 0 seam, live chain
named on each guard), and Tier 3
`live_music_shop_tier_buttons_rebuild_the_rows_from_boot`, which boots through
the real pointer path, presses all five staged buttons, and checks the row
text repaint. The list re-sort is therefore **observed by a guard**, not only
by the arm.

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves only when its control code appears in a staged placement with `rect.w > 0 && rect.h > 0`; otherwise it needs an OPEN row below with a reason and a next evidence step. Generated by `scripts/gen-paint-census-open.py`; do not edit the tables by hand.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `STATE_MUSICSHOP` | 79 | 79 | 0 |
