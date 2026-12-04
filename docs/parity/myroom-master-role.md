# MyRoom master-vs-guest role read (#423, #180 story 26)

Static-first read. The 7.55 `OTwo.exe` is the spec; no master-session
frame is needed to settle the role question. Target SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
5,029,888 B; REA 6.10.1 / Ghidra 12.2; image base `0x400000`, so
`VA = file offset + 0x400000`. No bytes or decompiled text are copied
here.

## The role bytes are not read inside MyRoom

The local master byte is `DAT_0077cd30` (VA `0x77cd30`, file
`0x37cd30`, player record `+0x30`). Waiting's `FUN_004ae350`
(VA `0x4ae350`, file `0xae350`) tests it to split START/READY and
the master-only faces; that use is pinned in
`docs/parity/itemshop-master-role.md`. A fresh xref read lists 50
code sites, the first at VA `0x4aad7a` and none between
`0x4a3730` and `0x4a998c` (the body end of MyRoom's last named
writer `FUN_004a9890`, file `0xa9890`). Evidence:
`ev_239c3521ca334b7a4dc9970ca27f15794a54e816dfe1b4bbf734a8123589f3ef`
and `ev_0446ae7a25446f2cc15470bb444339d13d47ed305f18ea8ca0d40690fd0612e3`.

The local gender byte `DAT_0077cd28` (record `+0x28`) is the byte the
Item Shop entry reads for its tab face (`FUN_004984d0`, VA
`0x4984d0`, file `0x984d0`). Its xrefs are `0x4986ad`, `0x498763`,
`0x49aec2`, `0x49b669`, `0x49b7aa`, `0x49c474` and `0x53c1f8`; none
falls in the MyRoom writer range either. Evidence:
`ev_0ba2364ed54826031e680720fb6becb4330d19ccc5accc728189b0a1d9ee5e55`.

So neither the master flag nor the gender byte forks a MyRoom
writer. A guest and a master with the same staged character reach
the same faces, plate, pager and selection state. This is the same
negative result as #396: the role fork belongs to Waiting, not to a
side screen.

## What does drive the MyRoom faces and figures

`FUN_004a3730` (VA `0x4a3730`, file `0xa3730`) is the state entry.
It sets the player record at `DAT_0077cd00` as the source for the
avatar image control `0x15700012`, then checks only the pass word
`DAT_00768b34` for exactly `1` or `0x800` before staging frame 1 of
PCROOMMARK `0x1550006a`. There is no master or gender branch. The
same entry clears 17 worn slots at `state+0x5c`, then walks 29
records from `DAT_0077ed40` at 8-byte stride and files each item id
into `state+0x5c + record[+0x18]*4` when that byte is below `0x11`.
Evidence: `ev_499c0df09d1fcc41baececff4080d230e07548303438c085ec0c8b21298c525b`
and the earlier #1198 read
`ev_ae3d439c2a756adaef6d8f428c9789a6c54ed292c898c625481855ef0602cc1c`.

`FUN_004a7a80` (VA `0x4a7a80`, file `0xa7a80`) inks STATUS from
identity words in the same player record (nickname `0x77cd05`,
level `0x77cd20`, and the other words pinned in `docs/myroom.md`).
The two upper-right faces themselves are staged from the bound
`State_Myroom.bnd` rects for SLOTCOVER `0x15500035` and USERINFO
`0x15500036`; the click that swaps them is pinned by the live-4
capture in `docs/myroom.md`, not by a role byte. Static statics do
not name the face-selecting word, so that gesture stays labeled
capture-pinned with its own guard, never a role delta.

## What the click arms do

`FUN_004a3ee0` (VA `0x4a3ee0`, file `0xa3ee0`) is the control
dispatcher. Its bag-cell arm (`0x15600023..0x2c`) computes the
global index `cell + page*10` (the page lives at `state+0x354`),
writes it into `DAT_0077ccc0`, plays sound `0x18`, refreshes the
bag, and only posts a confirm sheet for special item types
`0x19`/`0x1a`/`0x1b`. It sends no frame. Its pager, gift-tab and
chrome arms likewise have no role byte. Evidence:
`ev_a91d2bafdedbaac396701fbb5f0dedd1221b98f1e8edf03ec15794e92dcd6030`.

`FUN_004a49f0` (VA `0x4a49f0`, file `0xa49f0`) is the equip dispatch
that carries the wire. For a worn well (`0x15600013..0x22`) it reads
the well ordinal from the table at `DAT_0064ca38`, finds an owned
bag index with `FUN_00537dd0`, plays sound `0x1f`, and sends 5004
(`0x138c`) with the derived slot and that bag index. For a bag cell
it computes the same global index, derives the slot from the item
record byte `+0x18` (type `5` forces `0xb`, types `0xf..0x12` force
`0`, other slots must be `< 0x11`), and sends 5004 with the global
bag index as the second word. Both arms are gated on `state+0xa4`
being zero. Neither reads a role byte. Evidence:
`ev_96564b1922353776e2abcf12e1f311d805c2b5763e321d04459ae4fafe88768f`;
the send builder and slot derivation are also pinned in
`docs/equip.md`.

Neither dispatcher has a resolved static caller; both are reached
through vtable slots (`procedure_callers` returned zero rows for
both, `ev_04848a58d8cc399684b53dcfaec3e03f449b3b286e5c8392c424e175421d36a9`
and `ev_7d312cf0afc1b95bda2858edd6fe3d622784682698b8a4ecbaf5fae13028df2b`).
Which native gesture invokes each slot stays OPEN; the next evidence
step is a stopped-state vtable read plus one paired capture with an
input log for a well press and a bag-cell press. That question is
about gesture routing, not master-vs-guest parity.

## Port and verdict

`ScreenGame::visit_side` and `paint_side` apply no role gate to
`SideScreen::MyRoom`. `click_myroom_side` in
`crates/o2jam-shell/src/screens/game/myroom.rs` reads staged rects
only; `apply_myroom_bag_pick` records the cell and queues the 5004
body with the global bag index, and `apply_myroom_well_press` sends
the well-ordinal arm. No production fix was needed for #423.

The role question therefore reduces to the already-gated `myroom`
scene pair at structural **0.9907** (`docs/parity/scene-pairs.md`)
plus one board/face for both seats. Guards for the close gate:

- `check_scene_parity.py` `PAIRS["myroom"]` against the USABLE
  `myroom-native.png` frame (0.9907).
- `shots::tests::myroom_walk_keeps_one_face_and_selection_for_master_and_guest_roles`
  — master and guest replay the same staged walk, toggle the face
  and pick a bag cell and slot, compare their native RGB buffers
  and their selection state. It is red under a master-only face
  toggle.
- `live_master_role_myroom_toggles_faces_and_keeps_selection_local`
  — boot-chain leg from the member-0 3003 answer through the staged
  Room tab; pins the toggle, its repaint and the absence of a wire
  send on the master seat.
- `myroom_bag_cell_pick_queues_5004_with_the_exe_bag_index`,
  `myroom_worn_well_press_requeues_5004_with_the_worn_bag_index`,
  `myroom_entry_paints_inventory_panel_not_status_plate`, and
  `myroom_status_face_restores_the_plate_and_inventory_button` —
  selection and both faces with their staged geometry.

Nothing in the read shows a master-only MyRoom face, board, bag,
pager or wire body. The missing qualified exe master frame (`E-M`)
is a regression-net gap only, as in #396. Gesture routing for the
two dispatchers and the writer of `state+0xa4` remain OPEN with the
vtable/capture step above; neither is a role delta.
