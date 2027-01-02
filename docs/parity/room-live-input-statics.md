# Room live-input statics (interaction pool #916)

Oracle: OTwo.exe 7.55, sha256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`, Ghidra 12.2 via REA MCP.
Virtual addresses are file offsets plus `0x400000`. All behaviour below is the exe's code, described in our own words; no disassembly or pseudocode is copied.
Batch evidence for the dispatch reads: `ev_f5993da83dc0951a58f543de6e2e000a68a03e7351b9fd6f587606ca2f75fa7f` (body parent `ev_6d416524ae3da8722ba194c04ca8b603f62ce68ee60d670179c687d887c25194`).
Second batch (row/chat helpers): `ev_152312f1bbdc7fea3c56065dd02e333cce97c7d9e96ea826c761a3c412eb1353` (parent `ev_6355b5751bcbdc977e7b166efe11d8770ed6a7ecc4687a95c72db58e88964f56`).

## Row pager: `IDC_BUTTON_SROOM_LEFT` `0x1320000C`, `IDC_BUTTON_SROOM_RIGHT` `0x1320000D`

Dispatch sits in `FUN_0048fd20` at file `0x8fd20`; the LEFT arm starts at VA `0x4901e6` / file `0x901e6`, the RIGHT arm at VA `0x490244` / file `0x90244` (instruction read `ev_0ce554a28692bb15abe0c900ceac0e631eb73cdb4f9857e75f294b3bb16fa37d`; decompiled view `ev_60fa8be9793c8c650157ff4d9837a7c8a8de1c08dfa44011bf6ff0b3ab8689b2`).

Both arms first call `FUN_00551870` with the pair `(6, 0)`. That helper (VA `0x551870`, file `0x151870`, view `ev_71ead70f7b8e632323c797bcf74cab3b7a7827b305bb62b8992537600f2f51c4`) checks the caller's table at `caller + 0x34150 + index*4`: an out-of-range index (`>= 0x34`) or a null slot ends the arm with no effect; otherwise it chooses a sound word from `caller + 0x3616c`, using the table base at `0x67ed60` for a negative index, the indexed word for `0..0xff`, and the literal at `0x67f15c` beyond that, then plays it through the helper at `0x54ccd0` and dispatches the second argument through `0x54cb00`. No wire send and no row field is read by the helper.

The pager proper edits the caller's word at offset `+0x70` (the row window start): LEFT subtracts `6` and clamps a negative result to zero; RIGHT adds `6` and, while the result is below the runtime list-size word at `DAT_0076fc98`, keeps it, otherwise clamps it to that size minus one. The size word is zero in the file image (read `ev_852fac01285f1d8d756d0cd7ad32fdab858002da1bc0890a6136911c76b20cf3`) and is written at runtime; its xrefs include `0x490271`/`0x490295` inside RIGHT and list writers around `0x4902xx` (`ev_6cb76b8ef6fd9790bcf6d8c2f6ddf7118651682f9fc7b54246c1d405efe3e385`). The clamp therefore admits a last page with fewer than six rows. LEFT only repaints when the clamped start is non-negative; RIGHT only repaints when the incremented start is still below the list size. The repaint is `FUN_00492300(0xff, start)` — the first argument is a sentinel, not a highlight index.

`FUN_00492300` (VA `0x492300`, file `0x92300`, view `ev_9d0a831dea6433a27cc297187dd285ae0b59c026dd576f493d32b0e9ccb43ca3`) clears the six row controls `0x1301201b + row` for `row = 0..5`, then walks the list from the new start up to the list size and assigns successive row panels while the family word at `+0x60` (`0` all, `1` normal, `2` battle) and the preferred flag byte at `0x76fca0 + index*0xb4` allow it. `0xff` is passed to the row binder as the armed-frame parameter, so the page press never selects a room; it only changes which records occupy the six panels. The stride `0xb4` and the family/filter words match the already-pinned room-list path in `docs/parity/coverage/room.md`.

Port: a six-row window over the filtered room list, start stepped by six, clamped at zero and at `list_len - 1`; a page turn rebinds the panel rows and clears the detail readout. The sound helper stays a named side effect in the spec; no audio cue is claimed on this leg because the exe's sound table values are not pinned here.

## Create-room button: `IDC_BUTTON_SROOM_CREATE` `0x13200007`

The arm starts at VA `0x48fdd7` / file `0x8fdd7` in `FUN_0048fd20` (entry 1 of the 67-case byte table; same dispatch evidence as above; full instruction listing `ev_82127e1c6a3204659978bcd65db3abcb240dc96c24b108282b7bbb7203b8965a`, decompiled view `ev_6cd1a0c49edb031afaf295c1ab2c78d7b552ce56efa9978bc7bcc464cada1ecc`). It first calls the no-modal gate `FUN_00556680(0)` (call VA `0x48fdeb`, file `0x8fdeb`) and only continues when that gate returns zero — the same gate that guards BACK, QUICKJOIN and the side chrome.

It then scans the **song** container, never the room list: the record count is `(end - base) / 0x1b4` over the pointers at `0x779530` / `0x77952c` (stride literal at file `0x8fe23`, divide VA `0x48fe28` / file `0x8fe28`), and a null base reads as zero records. Per record it loads the availability dword at `base + 0x15c + index*0x1b4` (load VA `0x48fea4`, file `0x8fea4`) and demands two bits in this order: bit `3` (`0x8`, the "chart file installed" bit of `docs/music-availability.md` §1, AND at file `0x8feab`), then the same word ANDed with the dword at VA `0x680724` (AND VA `0x48ff04`, file `0x8ff04`). That address is the first entry of the difficulty chart-bit table and holds `1` in the shipped image (read `ev_5b0d959f1569c17677435d86a006230bf2c210bcf0565f4b4f684afc1d9e606d`: `1`, `2`, `4` for Easy/Normal/Hard), and all twelve references to it are reads, so the image value is the pinned mask. A record carrying both bits ends the scan; the two bounds re-checks (files `0x8fe90`, `0x8fee9`) are the container's own `at()` guards, not a second filter.

Two local exits, no wire frame on either:

- **No record passes** → posts the one-OK Information sheet `FUN_00478c90(1, 0, <literal VA 0x647e58 / file 0x247e58>, 0)` (call VA `0x48ff31`, file `0x8ff31`) and plays no cue. The literal is 34 CP949 bytes (`ev_52f757c5a1c7f790d2c172f3fb7d7d994bd8fba2de3c7a07c2e9df075e577587`), “without a song you cannot play the game”.
- **A record passes** → plays the click cue `FUN_00551870(1, 0)` (call file `0x8ff45`) and posts `FUN_00478c90(4, 7, 0, 0)` (call file `0x8ff58`): message type `4` with arg `7`, the pump case that constructs `CDCreateRoom` (`docs/parked-dialog-mounts.md`).

Neither exit reads the typed title; the title belongs to the dialog's own OK arm, pinned below.

*Correction (wave 86).* The earlier text here and the coverage row in `docs/parity/coverage/room.md` had the two exits swapped and called the container “room records”. The scan covers the song table at stride `0x1b4` (the room list is `0xb4`), and the `0x647e58` notice is the **no-record** exit. The exe is the oracle here; both docs now follow the read above.

Port: `crates/o2jam-shell/src/screens/game/create_room_gate.rs` owns the scan constants (stride, flags offset, the installed bit, the chart mask) and the per-record test; the CREATE arm of `ScreenGame::click_room_control` posts `MyRoomNotice::CreateRoomWithoutSong` on the same staged Information sheet when no staged catalog record passes, and otherwise mounts the sheet (still behind the staged-art gate). No wire frame on the open press.

## Chat scroll: `IDC_SCROLL_SROOM_CHAT` `0x13021016`

The parent control's notify arms are `FUN_00490690` / `FUN_004906f0` at files `0x90690` / `0x906f0`; they pass notify codes `0x13` (up) and `0x14` (down) to the row-store cursor only when the parent lookup hits, and they step the `0x6a5c`-stride store at field `0x6a48` with lower bound `0x66`. This was already decompiled and pinned as `ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559` in `docs/parity/coverage/room.md`; the earlier decompiled views for the room parent lookup are `ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559` (builder) and the control-object lookup `FUN_0048bcf0` at VA `0x48bcf0` / file `0x8bcf0` (`ev_dbe5a6870b42e22b19960080c0de9446d490f87ad70b19e73900c743a49307a4`). The lookup resolves a control object by its code from the vector at `caller + 0x44` (`+0x48` is the end pointer); for codes in the low twelve bits it indexes the vector directly and bounds-checks `code - 1`. It does not itself move the viewport or send a wire frame. Our staged `IDC_BUTTON_SROOM_SCROLLUP/DOWN` arrows reach the same cursor helper on Room, so the live leg presses the staged arrow rect rather than inventing a wheel notify edge the headless input snapshot cannot carry.

## Create-room dialog: `IDC_BUTTON_DCROOM_CREATE` `0x24200002`, `IDC_BUTTON_DCROOM_CANCEL` `0x24200003`

The dialog's own dispatch is `FUN_00436360` (VA `0x436360`, file `0x36360`,
batch `ev_8f75b1f8b7f973223d253cf2b6d1b247703806e483decb26401c09b119e28b44`).
It is a wrapper: it installs a message object on the stack, switches on the
pressed code, and leaves through one shared epilogue.

CREATE (`0x24200002`) branches on the dialog's mode word at `+0x238`. In the
`7` branch it first runs the OK validator `FUN_00436ac0`, and only when that
returns non-zero does it build the create body: it copies the title buffer
into the message, writes the room-type byte `0x31` at `+0x1c5` when the
password flag `+0x205` is clear, then appends the family byte `+0x20e`, the
key byte `+0x20d`, the password flag, the two level bytes `+0x212`/`+0x213`
and the word at `+0x228`. The message header takes the request word `0x7d4`
(2004) and type `4`, and the record is queued; the arm then stores the two
mode bytes into the globals `0x7789e6`/`0x7789e4` and posts the close event
`100`. The `8` branch builds a **3000 body, not a 2004** (see the next
section): this note said "the same 2004 body" until wave 86; the two arms
differ in request word, title source and body tail, and the re-read below
settles it. Both branches queue exactly one request and then close the
sheet, so a player's OK produces one create frame and the board returns
before any answer.

The validator's refusals are visible in the same read: an untouched mode or
key word keeps the body from being built at all, which is why the leg below
presses both pairs before its OK press.

### The sheet word `8` arm: the 3000 body

Read from the same dispatch (VA `0x436360`, file `0x36360`; decompile
`ev_b95f966af83dc55b3b04bba38f73e9461237dccd303c2a69a7317786a8ece8b2`,
assembly `ev_4c2c1ace476d6df7d767bef1133565afe5c581d76c87896647023d6659a2cf25`).

**What selects `7` versus `8`.** The sheet mode word at `+0x238` has
exactly one writer besides the constructor: the open method
`FUN_004351e0` (VA `0x4351e0`, file `0x351e0`) stores its second argument
there (store at file `0x35241`), and the constructor `FUN_00434f10`
(VA `0x434f10`, file `0x34f10`) seeds `7` (store at file `0x34fe8`,
`ev_821aeb67fb411db36eb4eac3b07a13f58c27200214d4387bc31aa609dfbcac30`).
An immediate-store sweep over the object's displacement finds no site that
writes `8` (masked search over `c7`/`89` displacement stores
`ev_a42a29e363a41206f44cf09d4deba045ad8c89e2045cd080109114d86922b868`,
`ev_9eaf89f1da839564cb26b2ba34d9b4f548d97683d3ec0e208184e8d46b17ecb9`).
The mode therefore travels in the mounting UI message's second word, which
the scene pump `FUN_00476330` (VA `0x476330`, file `0x76330`) hands to the
sheet: the pump's type-`4` case allocates this class (ctor call at file
`0x76faa`) and calls the open slot `+0x58` of the class vtable at
`0x644c3c`, which is `FUN_004351e0` (vtable bytes
`ev_87ca4f8b18609690edb1bb572958b400d2dc40a4fdb0eb44c6ffeb847c5fd1a7`,
pump `ev_536553a5b38bc5c4808bd5957aaae0865de57c228e2c6da63e9087719d45ffb5`).

The three mounts in the image that reach it:

| mount | site | second word |
|---|---:|---:|
| Room board CREATE (`0x13200007`) | file `0x8ff4a` | `7` |
| Waiting `IDC_BUTTON_SWAIT_CHANGE_TITLE` (`0x16200047`), seated arm | file `0xb26c2` | `8` |
| the same press on the local arm | file `0xac4b6` | `8` |

The two `8` posts are the only `8` arguments in the image (masked byte
search `ev_98232d737e8fa057f8182765a6eb9e6ec0d7417990e8c58371f657f09938e6df`);
they are the Waiting board's change-title press, posted only while the
local player is the room master (master byte load at file `0xb26b0`, arms
`ev_3514eb4f98f7589c22bb65465cbd3ef9b63a6d68cfe349db63997437030f11e2`).
The `7` mount is the Room board's create press (bytes
`ev_1a1570d9ca55350e088cf7c3ee318aa3d775260cb1439bd2db9a9d106ed05a07`).

**What mode `8` opens with.** The open method seeds the whole form from
the room-info globals before the arm can run: mode byte `+0x20e` from
`0x7789e6`, key byte `+0x20d` from `0x7789e4`, title buffer `+0x185`
from `0x778954`, password buffer `+0x1c5` from `0x778994`, password flag
`+0x205` from `0x7789d4`, level bytes `+0x212`/`0x213` from
`0x7789d5`/`0x7789d6`, the byte at `+0x214` from `0x7789d7`, then it
writes the title into the edit and lights the matching mode and key
faces (`FUN_004351e0`, same read). Mode `7` instead seeds the two
sentinels (`+0x20e = 2`, `+0x20d = 3`).

**The `8` arm, in order.** When the key byte is `2` (seven keys) the arm
first refuses twice over: the level word `0x77cd20` below `4` posts the
caption at file `0x244cc0`; when that passes, the member scan
`FUN_00437460` (VA `0x437460`, file `0x37460`, assembly
`ev_d1bf6f692925911354d7b5fe329e52d4a2afcb78be621271ddaea360319dee60`)
returns `0` while any *other seated member* of the room has not reached
level `4`, and the arm then posts the caption at file `0x244e28`. Each
refusal posts the close event `(100, 0, 0, 0)` **first** and the
information sheet `(1, 0, caption, 0)` second, so a refused press closes
the sheet and leaves no form, no wire frame and unchanged room-info
words behind. Otherwise the shared validator runs, and
when it accepts the arm builds the body: the title text comes from the
title edit object at `+0x240` (not from the dialog's `+0x185` buffer),
then the key byte, the mode byte, the password flag, the password
string at `+0x1c5`, the level bytes `+0x212`/`+0x213`, and a **4-byte**
word copied from `0x7789d8`. The request word is `0xbb8` (3000) and the
queue call passes timeout `0`, where the `7` arm passes `0xbb8` as the
queue timeout. The arm then stores the previous key byte into `0x7789e5`
before overwriting `0x7789e6`/`0x7789e4`, and posts the close event
`100`.

**What the body carries, field by field** (`FUN_00436360`, same read; the
append helpers are `FUN_00555d70` for raw bytes and `FUN_00555e30` for a
string with its terminator, both at file `0x155d70`/`0x155e30`,
`ev_f5087747fed59b6ecda408de71f329378b433ff5de781c03bd761391b8c8f8e6`):

| order | field | source | size |
|---:|---|---|---:|
| 1 | room title | title edit text, NUL-terminated | variable |
| 2 | key byte | `+0x20d` | 1 |
| 3 | mode byte | `+0x20e` | 1 |
| 4 | password flag | `+0x205` | 1 |
| 5 | password | buffer at `+0x1c5` | variable |
| 6 | level pair | `+0x212`, then `+0x213` | 1 + 1 |
| 7 | room-info word | global `0x7789d8`, whole dword | 4 |

The `7` arm is the same shape with a 2-byte word from `+0x228` in place
of field 7 and the title taken from `+0x185`. That is the wire shape the
pinned 2004 body shows: title, key, mode, password flag, password, two
level bytes, tail.

**What the 4-byte word carries.** `0x7789d8` is the room-info word. Its
low part is the chosen song id: the select dialog's arm copies the first
dword of the chosen `0x238`-stride row into it (file `0x3f379`, bytes
`ev_dea055a2feb8455a31536330cb0028cb2e268cca127597dcd19676220f0547c5`;
`entry+0` is the song id per `docs/file-formats/ojn.md`). Its bits `28`..`31`
are filled by the 3001 answer, and the Waiting team-slot presses gate on
exactly that nibble (`FUN_004b2540`, file `0xb2540`).

**Where the answer lands.** The 3001 arm of the receive dispatcher
`FUN_00558080` (compare against `0xbb9` at file `0x1582cc`/`0x1582d6`,
bytes `ev_57342d8589f1d7868d8ca4a69eec0f6dd0f175f2d10529ce0831eb7914120db2`)
runs `FUN_0055ca00` (VA `0x55ca00`, file `0x15ca00`, caller
`ev_52c3260c902c541273a47cf4bf7b5a4920698de9c8bbda88425e00d6d759b2b6`): it
reads a title string into `0x778954`, a password string into `0x778994`,
three bytes into `0x7789d4`/`0x7789d5`/`0x7789d6`, a key byte into
`0x7789e4`, a mode byte into `0x7789e6`, and a 2-byte word whose high
nibble it moves to bits `28`..`31` and ORs into `0x7789d8`. It then posts
one 4-dword scene record `(0x12, 0xbb9, 0, 0)` through the second queue
feeder `FUN_00478d50` (VA `0x478d50`, file `0x78d50`, append
`FUN_0047eaf0`, file `0x7eaf0`). So the answer writes the words the next
mode-`8` open reads, and nothing reopens the sheet.

**Reachability in this tree — the arm is now mounted (wave 87).** The
Waiting change-title press is the mount that carries `8`:

- `FUN_004b2540` (VA `0x4b2540`, file `0xb2540`) matches the code at
  file `0xb25f8` and jumps to its arm at file `0xb26ac`, which loads the
  master byte `0x77cd30`, tests it, and only then posts `(4<<16)|8`
  (call at file `0xb26d0`). A non-master press posts nothing at all: the
  zero branch jumps straight to the function's epilogue — no notice, no
  cue, no sheet, no record. Reads: decompile
  `ev_f18d9b2f517d0a3b4fcb03cce16b2d6964a7233f7ee93daf4f08d0e48d9ec826`,
  assembly `ev_6adec2af4435698d00c5c06a3a0453471d6b4aca0dc8e9da49c0a15c2b9d9799`.
  The sibling router `FUN_004ac280` (VA `0x4ac280`, file `0xac280`,
  `ev_2ae2d0e97c2a3aabb619938bc817bd5bf8aca83dd6261f2dac8a020be45aa457`)
  carries the same post behind the room-role word `0x77ee86 == 2`
  instead; which of the two objects receives a given press is not
  settled by this read, and our client has no role-word analog, so the
  port mirrors the master byte and keeps the role word OPEN.
- The pump's type-`4` case opens `CDCreateRoom` with that word as the
  sheet mode, so `ScreenGame::open_change_title_sheet` re-opens the same
  create form pre-filled (`CreateRoomForm::for_change_title`) and the
  CREATE press takes the `commit_create_sheet` change arm
  (`CreateRoomForm::change_room_info`), queues `SetRoomParams` 3000 and
  leaves the board where it is.
- The room-info words our client reads are `RoomInfoWords`: seeded from
  the 3003 snapshot at room entry (title, key byte, mode byte, room song
  in the info dword), rewritten by the 3001 answer, and copied back by
  the sheet's own commits. The exe's own writer set is the same three:
  the 3001 handler, the create arm's copy-back (files `0x36431`-`0x36564`)
  and the Waiting refresh's title read (`FUN_004ab330` case `0xbb9`,
  VA `0x4ab330`, file `0xab330`,
  `ev_54255e88d3ca179881a7af003501eaa8e57160ab550c260331b2194c1eebc974`).

Tier-3 leg (from boot, master seat zero):
`tier3_live_waiting_change_title_commit_posts_one_3000_from_boot` —
Waiting -> staged change-title rect -> typed title -> CREATE -> exactly
one `C2S 3000` (title, key `0`, mode `0`, flag `0`, empty password, level
pair `0`/`0`, and a 4-byte tail carrying the room song id), no 2004, and
the board still Waiting. Tier-0 seams:
`change_title_press_mounts_the_create_sheet_prefilled_for_the_master`,
`change_title_sheet_commit_stages_the_3000_room_info_body`,
`change_title_form_maps_the_room_info_bytes_to_the_lit_faces`,
`change_room_info_body_carries_the_flag_byte_without_the_0x31_placeholder`,
`room_info_words_fold_the_3001_answer_over_the_song_id` and
`room_info_words_seed_from_the_joined_room`.

**The two seven-key pre-gates (wave 88).** Re-read as one batch
(`ev_e52574bca731029acce16171918d213f2f7da3b0a278f6cdbb34ebcf5572a78a`)
and ported in `crates/o2jam-shell/src/screens/game/change_title_gate.rs`;
the arm calls them from `ScreenGame::commit_create_sheet` before the
shared validator.

- Gate one, the local level word. The arm loads the dword at VA
  `0x77cd20` (file `0x36629`, an `MOV EAX,[0x77cd20]`, instruction
  `ev_01bbdb44aadae19d7ecebd7827496e931a48009f31ce8c893ebbf431cbf76b50`;
  the whole-image reference sweep for that address is
  `ev_709e3680546292810bdc7d5eb2114be246ef1d15e1d14289563412c35fc69801`)
  and branches when it is below the literal `4`. The word is the local
  player's level: the 2001 identity fills it, so an unstaged identity
  leaves it zero and refuses.
- Gate two, the room's member levels. `FUN_00437460` loops `slot` from
  `0` while its index is below the literal `8` (file `0x37482`), reads
  the seat's occupancy byte at `0x778a16 + slot` (file `0x3748b`) and
  skips any seat whose byte is not `1`, compares the slot against the
  local member byte `0x77cd04` (file `0x37497`, skip at file `0x374a3`)
  and reads the seated member's level dword at
  `slot * 0x2190 + 0x77ee90 + 0x20` (stride at file `0x374ab`, read at
  file `0x374b1`, the member-table field `+0x20` that
  `docs/relay.md` § MemberInfo maps). It returns `1` (accept) at file
  `0x374ce` when every other occupied seat is at level `4` or more, and
  `0` (refuse) at file `0x374c0` as soon as one is below the literal `4`
  (compare at file `0x374ba`, signed). **This is not a channel scan**:
  the earlier text here called `0x77eeb0 + slot*0x2190` a channel count
  and `0x778a16 + slot` a channel flag, but the array is the waiting
  room's seat-occupancy table (`docs/room-enums.md` § seat loop,
  `docs/playing-slot-chrome.md` § seat presence) and the stride is the
  member table, and the caption's own words settle it: another user in
  this room has not reached level four.
- The two captions. Gate one posts the 141 CP949 bytes at VA `0x644cc0`
  / file `0x244cc0` (push at file `0x3665b`; bytes read
  `ev_169fa94708927b93f72613c187d81c15604f3ba5e606884029f78945e8d06ca7`,
  the same literal the 7KEY toggle arm posts, reference sweep
  `ev_c06dfccb68f933644426d978dad88613922aa3ad46592f1e68da7cc8e4effe0b`).
  Gate two posts the 57 CP949 bytes at VA `0x644e28` / file `0x244e28`
  (push at file `0x366c1`; bytes
  `ev_41038eab1814359f3290005f72ae544b3cd00c68cdc3e2405c35184a63847872`,
  the only reference in the image:
  `ev_00168aaab24c4090c58db51d9f41bfd82a9b8ee273f03ef255358bca83d7b8fc`).
  The first caption is a fixed literal, not a format: the `sprintf` the
  decompiler shows has no `%` in its template, so no level is printed.
- What the gates are **not**. Neither the fresh create sheet (sheet word
  `7`) nor a three-key or five-key change-title sheet takes either gate:
  the arm's branch is `key byte == 2` inside `sheet word == 8` only. Our
  ported three-key 3000 leg proves the create path, and
  `only_the_seven_key_byte_is_gated` pins the byte rule at the seam.
- Port + guards. `change_title_gate::seven_key_refusal` returns the
  refusal in the arm's order; `ScreenGame::commit_create_sheet` closes
  the sheet and posts `MyRoomNotice::SevenKeyNeedsLevelFour` or
  `SevenKeyRoomMemberTooLow` instead of a body. Tier-3 legs from boot:
  `tier3_live_waiting_change_title_refuses_seven_keys_below_the_level_floor_from_boot`,
  `tier3_live_waiting_change_title_refuses_a_low_room_member_level_from_boot`,
  `tier3_live_waiting_change_title_seven_key_commit_posts_one_3000_from_boot`.
  Mutation proofs: `SEVEN_KEY_MIN_LEVEL` `4` -> `0` fails the first leg
  (`left: None`, `right: Some(SevenKeyNeedsLevelFour)`), and
  `ROOM_MEMBER_MIN_LEVEL` `4` -> `0` fails the second
  (`left: None`, `right: Some(SevenKeyRoomMemberTooLow)`).

**The password flag byte `+0x205` has no toggle.** Its writers are exactly
two sites in the image: the mode-8 open seeds it from `0x7789d4` (store
at file `0x35618`, found by the register-form sweep
`ev_6f39892dc2ed4bc6a3bdc5c3e55e9589b8ba3390dd347f107eb67d695f94b4fd`),
and the shared OK validator stamps it to `1` whenever the password edit
holds text (store at file `0x36be6`, the only immediate-form hit,
`ev_5f400cb7a714ad2a2d82617dbbb0da1a7756d3e81e85f3e42451e20a71ec054d`;
the validator's own read order is the assembly
`ev_6e5ba4d8e75cc752e7d17807a3a6f190d413d2f0a722502d2bf70e95af2f5fff`,
which shows the title edit at `+0x240` feeding `+0x185` and the password
edit at `+0x244` feeding `+0x1c5`). No staged create-sheet control owns
the byte: the sheet's control codes are the frame, CREATE, CANCEL, the
two mode faces, the two key faces and the two edits, and the mode/key
dispatch `FUN_00435aa0` writes `+0x20d`/`+0x20e` only. Nothing clears
the byte either, so a sheet that once carried a password keeps the flag.
Our form reads it through `CreateRoomForm::password_flag` (the seeded
byte or a non-empty password edit), which both commit arms now share.

**What the mode faces do on a mode-8 sheet (ported, #1222).** Both mode
arms of `FUN_00435aa0` read the sheet word `+0x238` before they write
anything, and on `8` neither writes `+0x20e` nor `+0x20d`:

- NORMAL (`0x2420b004`): compare at VA `0x435b40` / file `0x35b40`; the
  refusal runs from VA `0x435b3a` / file `0x35b3a`. It looks the pressed
  face up (`FUN_004337c0`, VA `0x4337c0`), toggles that face's own word
  `+0x60` back with `FUN_004f72b0(0)` (VA `0x4f72b0`: `+0x60 = (0+1)&1`,
  the raised value, then a repaint of that one face), and paints the
  caption through `FUN_0050c4b0(&0x644df4, 0, 0xffff)` (VA `0x50c4b0`)
  on the shared notice box `0x77acc8`. The click pair `FUN_00551870(9,0)`
  sits in the else branch only, so a refused press plays no cue, and the
  sibling face is never relit: unlike the word-`7` arm, no
  `FUN_00433af0` group walk runs.
- LIVE BATTLE (`0x2420b005`): the availability word `[0x768358]+0x10410`
  is tested first (VA `0x435cbf`); the sheet-word compare follows at VA
  `0x435d5d` / file `0x35d5d` and takes the same refusal (hint push VA
  `0x435d8f` / file `0x35d8f`).

The hint literal is 48 CP949 bytes at VA `0x644df4` / file `0x244df4`
(`ev_4ca49d1cea4251fff796d0693097b1be7a5a64ddc64be23b75af88088e3c45ed`),
`방설정 변경에서는 게임모드를 변경할 수 없습니다.` ("the game mode cannot be
changed in a room-settings change"). It holds no `%`, so it is fixed text,
not a format. Its only two references in the image are those two pushes
(sweep `ev_6e7ddb1e4fb422f62c5c4444ca73b258089fb79d1b75f7b5dd1aa74ae6925c34`;
the earlier pregates offsets `0x35b73`/`0x35d90` are the immediate bytes
of the same two pushes, one byte past the instruction starts read here, and
its batch `ev_3a364759e6363a71bbf178ec40aa32f2b97bf22580aeb186269c85baef25a197`
reaches the same two arms).
The arm read is `ev_4c1a9651000df02c91e9d4f6df61a9e856fc9ea12460c354996750d865bfaf67`
and its assembly `ev_5db013c7f2cd8e3f97be8f8e4fbb6bfa206e0a907eb75293e7594bf54706f0ae`.

Port + guards. `CreateSheetMode::refuses_mode_faces` carries the word rule
(`7` no, `8` yes); `ScreenGame::press_create_sheet_mode_face` refuses
instead of writing the form's mode and key words, and stages
`CreateSheetHint::ChangeTitleModeFixed`, whose bytes are
`side::CHANGE_TITLE_MODE_HINT` and whose caption paints through the
Information stand-in beside the create-sheet toggle layer — the change
sheet mounts over Waiting, and the exe's notice box `0x77acc8` has no held
sheet (its geometry and its hide stamp `+0x3bc` are OPEN; the stand-in is
the one the join refusal and the waiting wire sheets use). Guard:
`tier3_live_waiting_change_title_mode_face_press_paints_the_hint_and_keeps_the_seeded_mode_from_boot`
(tier 3, from boot), plus the seam pin
`change_sheet_refuses_mode_faces_and_pins_the_hint_bytes`. Mutation
proofs: `matches!(self, Self::ChangeTitle)` -> `Self::Create` fails the
tier-3 leg (`left: None`, `right: Some(ChangeTitleModeFixed)`); one caption
byte `0xB4` -> `0xB5` fails the seam pin; and silencing the caption paint
(`if let Some(hint) = self.create_sheet_hint()` -> `None::<CreateSheetHint>`)
fails the leg at *the caption inks over the sheet it refused on*. The caption's
owner is the mounted sheet: `ScreenGame::create_sheet_hint` reports the
caption only while `RoomDialog::CreateRoom` is mounted, so a screen change or
a dismissed layer hides it without a second cleanup rule.
Still OPEN: the notice box's own rects and hide timer, and the LIVE arm's
`[0x768358]+0x10410` refusal, which precedes this one — our client takes
the sheet-word refusal for LIVE every time.

Still OPEN. (b) The previous-key byte `0x7789e5` the arm
stores before it overwrites the key word has no reader in the `8` arm;
only the 3001 case `0xbb9` compares it. (c) Which of the two Waiting
objects (`FUN_004b2540` on the master byte, `FUN_004ac280` on the role
word) owns a real press stays OPEN; next evidence step is one
stopped-state read of `0x77ee86` on a master pressing change-title.
(d) The password *buffer* `+0x1c5` and the password *edit* are two words
in the exe: the validator copies the edit into the buffer only while the
edit is non-empty, so the wire body can carry the last non-empty text
after the player clears the field. Our form keeps one `password` field
(the edit), so the two diverge only on a cleared-after-typing password
in a sheet that still has the flag set; next evidence step is a capture
of that body, then a second field on the form.

CANCEL (`0x24200003`) posts the close event `FUN_00478c90(100,0,0,0)` and
then calls `FUN_0048ef00` (VA `0x48ef00`, file `0x8ef00`, batch
`ev_56d1c67c1310d62cb581288d7a236d3f80f09f005705d02467fa63eaeedf5a8c`).
That helper resolves the room chat edit `0x13300015` through the control
lookup, builds an edit caret at the control's rect with `y + 0x32`, sets the
caret range to `0x32` and focuses it (the `SetFocus` call on the room
window). So the cancelled sheet hands the keyboard back to the chat line;
neither helper posts a wire frame, and the CANCEL arm plays no sound.

Port: the form's commit is the 2004 body; the sheet closes on both arms; the
cancel arm leaves no sheet ink and the next typed char lands in the room
chat draft. Live legs (tier 3, from boot):
`tier3_live_room_create_sheet_commit_posts_one_2004_from_boot`,
`tier3_live_room_create_sheet_cancel_dismisses_and_gives_the_chat_edit_back_from_boot`.

## Create-room toggles: `IDC_BUTTON_DCROOM_NORMAL_MODE` `0x2420B004`, `LIVEBATTLE_MODE` `0x2420B005`, `3KEY_MODE` `0x2420B006`, `7KEY_MODE` `0x2420B007`

The toggle dispatch is `FUN_00435aa0` (VA `0x435aa0`, file `0x35aa0`, batch
`ev_4e91ba751bb41cfcaadfa6d8247720d45e4aa5dd82deb77c4e0372c106d3960d`);
each arm looks the pressed control up through `FUN_004337c0`, which walks the
dialog's control vector and returns the object whose virtual code getter
matches.

NORMAL writes the family byte `+0x20e = 0`, relights the two-wide mode radio
group whose first code is `0x2420b004` (so LIVE goes back to its base face),
plays the click sound pair `(9, 0)`, and — the part our port was missing —
writes the key sentinel `+0x20d = 3`, so any key face the player had picked
goes dark again. It then focuses the title edit at `+0x240` and marks that
object's word `0xcc = 1`. No wire frame. LIVEBATTLE is the mirror (`+0x20e =
1`) with one guard in front: when the global word at `[0x768358] + 0x10410`
reads `1` the arm posts the information sheet (type `1`, literal at file
`0x244d98`) and re-clears both key faces instead of switching the mode.
3KEY writes `+0x20d = 0` and relights the key radio group from `0x2420b006`,
leaving the mode byte alone. 7KEY writes `+0x20d = 2` unless the word
`0x76fc38` reads `4` or the player level `0x77cd20` is below `4`, in which
case it posts its own information sheet (literals at files `0x244d50` and
`0x244cc0`). So the two pairs are asymmetric by design: a mode press clears
the key word, a key press leaves the mode word.

Port: the mode arms now write `seven_key = None` beside `live_battle`; the key
arms only write `seven_key`. OPEN, not ported: the LIVEBATTLE channel-mode
refusal (`[0x768358] + 0x10410`) and the two 7KEY refusal sheets — our client
flips the words in every case. Next evidence step: read what writes
`[0x768358] + 0x10410` (the channel-mode word the list answer fills) and pin
the refusal sheet's caption, then gate the arm on it.

## Chat tab family: `IDC_BUTTON_SROOM_CHAT_ALL` `0x1320100E`, `_FRIEND` `0x1320100F`, `_GUILD` `0x13201010`, `_WHISPER` `0x13201011`

This is the second switch in `FUN_0048fb40` (VA `0x48fb40`, file `0x8fb40`,
batch `ev_8f75b1f8b7f973223d253cf2b6d1b247703806e483decb26401c09b119e28b44`).
The three mode tabs occupy the same function: each lights the three-wide mode
family from base `0x13201003`, resets the row-window start `+0x70` to zero,
writes the family byte `+0x60 = 0/1/2` and repaints the six panels from the
reset start. That arm is already ported as `RoomListFilter`.

ALL, FRIEND and GUILD all end in the same state. ALL passes its own code to
the four-wide tab helper `FUN_0048c810(code, 0x1320100e, 4)` and then zeroes
the chat cursor word `+0x78` through `FUN_00492940(0)`. FRIEND and GUILD call
the same helper with `0x1320100e` as the **chosen** code — the pressed code is
never passed — so the exe relights the ALL tab, clears the other three and
resets the same cursor. The ALL tab is the tab our painter keeps on body
frame 1 at rest, so those two presses cannot change any ink; they are recorded
negatives by construction, not missing ports.

WHISPER is the one chat tab with a consequence. It is the only arm that passes
its own code: it lights the WHISPER tab, zeroes the 256-byte draft at `+0xc0`,
and posts message type `9` with the control id and the literal at file
`0x247d70`. The scene pump turns type `9` into the `DIALOG_WHISPER` mount
(ctor `FUN_004571b0`, file `0x571b0`; writer `FUN_004572c0`, file `0x572c0`,
resolving `0x29400002`/`0x29300003`; `docs/parked-dialog-mounts.md`). No wire
frame is posted by the press itself. Our boot parks the `DIALOG_WHISPER` rects
and nothing opens them, so `0x13201011` stays `NONE`: the sheet mount is the
next port, and it should route the sheet's OK/CANCEL through the already
ported `messenger_controls::whisper::action_for` before a tier-3 leg names it.


### Negative controls (with an exe handler, but no live stage to guard)

- `IDC_BUTTON_SROOM_MYBAND` `0x1320003A`: the arm at VA `0x490323` / file `0x90323` calls `FUN_00478c90(1, 0, <literal at VA 0x647e40 / file 0x247e40>, 3000)` — a web/information sheet with a 3000 ms value. The shell holds this chrome button out of dispatch with `room_chrome_visible` because the exe clears its draw word at room setup; no staged rect can be pressed on the live Room board, so no tier-3 guard can legitimately name it. Keeping it `NONE` is the evidence-aligned outcome, not a missing port.
- `IDC_BUTTON_SROOM_CHAT_ALL` `0x1320100E`: the arm starts at VA `0x48fc36` / file `0x8fc36` in `FUN_0048fb40` (instruction read `ev_a03c8232240798c3b5d3e11d152faa7208a4b50a3ca1c361f424d3def6ad11e7`; decompiled view `ev_71c87cac4e0ec08a83efc2234f5c0294633ca204c315beb1c649c3a7a594e241`). It calls `FUN_0048c810(code, 0x1320100e, 4)` to light one of the four chat tabs and zero the chat cursor with `FUN_00492940(0)`; the mode helper (VA `0x48c810`, file `0x88c10`, view `ev_04ca7d6a5cdc86b8855865de1b01f0de91ed677dd7c2557a6a0b8ba7e29d8d80`) walks four consecutive codes, flips each tab's on/off word, and returns the selected index. `FUN_00492940` (VA `0x492940`, file `0x92940`, view `ev_c11d9083427c41ae643a60b2dee0c64e25d642687741c7a51dcace4ce550d1fb`) only writes `caller + 0x78 = 0`; it does not clear rows and sends no wire frame. The Room painter already keeps this tab on body frame 1 at rest (`ROOM_ACTIVE_CHAT_TAB_CODE`), so a painted diff on this press would be a tautology. It stays `NONE` until a capture names a second visible consequence of the cursor word.

Skipped as `DEAD` in the inventory (no exe handler to port): `0x13000000` `IDC_STATE_ROOM` (the state-open stager `FUN_0048a060` skips it at its `code & 0xff0000` test, VA `0x48a134`, because its middle byte is zero, its zero low word would take the all-zero rect from the getter, and no `.text` instruction carries the literal — ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512, ev_e4eb219fe49b1def739ff39888407ce7fb65bdac5b5d551cdf2503faa1f1c431, ev_97304983bca6c9d5ae333be81597af3d910b2e7ca3302929825180009aecb4a2); `0x13200038` `IDC_BUTTON_SROOM_MYCAPSULE`; `0x24300008`/`0x24300009` DCROOM title/password edits; `0x2A300003` CHANGETITLE edit; `0x2E300002` CHANGENICKNAME edit. A DEAD row has no decompiled arm and therefore no static spec or live guard.
  *Superseded for three entries*: `0x13200017`/`0x13200018` graduated in the third/fourth waves (the scrollbar control owns the rect) and `0x13200019`/`0x1320001A` in the seventh wave (wave 80-83 `room-scrollrange`); `0x85200003` `IDC_BUTTON_CONFERENCE_CLOSE` is `LIVE` since the fifth wave (wave 80-83 `unknown-handlers-3`), a class virtual arm. Both are corrected in `docs/interaction-census.md` and the screening pin.

Rows flipped to LIVE by the first wave: `0x1320000C`, `0x1320000D`, `0x13200007`, `0x13021016`. Rows kept `NONE` with the negative reason recorded above: `0x1320003A`, `0x1320100E`.

## Second wave (this lane)

Rows flipped to LIVE: `0x24200002` (create-sheet CREATE), `0x24200003`
(create-sheet CANCEL). Row flipped SEAM -> LIVE: `0x2420B004`
(create-sheet NORMAL mode). Rows kept `NONE` with a cited negative rather than
a guard: `0x1320100F` and `0x13201010` (the exe relights the ALL tab, so the
press cannot ink anything different), `0x13201011` (the exe mounts the whisper
sheet; the mount is the next port), `0x1320003A` and `0x1320100E` (first-wave
negatives, unchanged).

Run mutation proofs for the three legs, each on a clean tree with
`scripts/mutate.sh`:

- commit leg: `crates/o2jam-shell/src/screens/side.rs`, `key_mode: if
  self.seven_key == Some(true) {` -> `key_mode: if self.seven_key !=
  Some(true) {` fails `left: SevenKeys` at *the key press reaches the 2004 key
  byte*.
- cancel leg: `Some(CreateRoomAction::Cancel) => { self.room_dialog = None; }`
  -> `Some(CreateRoomAction::Cancel) => {}` fails `left: Some(CreateRoom)` at
  *the CANCEL press closes the sheet without a commit*.
- mode leg: drop `self.create_room_form.seven_key = None;` from the
  `NormalMode` arm and *the mode press resets the key word to the exe's
  untouched sentinel* fails with `left: Some(false)`.

## Third wave (this lane): the whisper mount and the scrollbar's own rects

Fresh reads for this lane, all on the same pinned oracle (sha256
`83a04541…c823b`, Ghidra 12.2 via REA). Evidence ids used below:

- `ev_26e63ef7ff1e1509238818e0f49aa60796fe0b4d89530079deaf935f6a9804af` —
  the whole `FUN_0048fb40` switch (VA `0x48fb40`, file `0x8fb40`).
- `ev_18d3c12884c29eb17d5a5e5decc1f725e0870648521e684772719cfe2e1e03e6` —
  tab helper `FUN_0048c810` (VA `0x48c810`, file `0x88c10`) and the
  one-code writer `FUN_0048c890` (VA `0x48c890`, file `0x88c90`).
- `ev_5556883844027b268c0b18f1b5ef428052cd89e4b28d2be5b693d5a2c2a0bf2c` —
  room entry `FUN_0048e990` (VA `0x48e990`, file `0x8e990`) and the cursor
  writer `FUN_00492940` (VA `0x492940`, file `0x92940`).
- `ev_2211eb8f41faed9254864e38faf192f8fdf2079d45e4168a0e66ad48a9b97457` —
  whisper ctor `FUN_004571b0` (VA `0x4571b0`, file `0x571b0`), writer
  `FUN_004572c0` (VA `0x4572c0`, file `0x572c0`), dispatch `FUN_00457970`
  (VA `0x457970`, file `0x57970`), name resolver `FUN_00457bc0`
  (VA `0x457bc0`, file `0x57bc0`).
- `ev_88d0375ffd28fe40687cc195e1618ef0f27cd60b5f8ca2d06965e031a76b04db` —
  the message queue helper `FUN_00478c90` (VA `0x478c90`, file `0x78c90`).
- `ev_c1d766381da2881a5f762ef844f8f71aa62781a6c46fe63cf696b863e215fd70` —
  the mount record's text literal at VA `0x647d70` (file `0x247d70`).
- `ev_32be928180795cee81f96581631bdcc701ea38c1d12aa8c9375b9f91dea133ea` —
  the two chat parent-notify methods `FUN_00490690`/`FUN_004906f0`.
- `ev_f3bd0871fe62b5a7b8008a20df1eba37f48f90be73cb4ede0c09d094ddb9da2e`
  and `ev_d1192d96069843f655effa2f3fd344611e0206ff5d7c8ad5b953427a36df5ea2` —
  the reference view and the raw bytes of the nine-slot vtable at
  VA `0x647c00` (file `0x247c00`).
- `ev_ed59380e6a2482b99f3db51956a47c039136e1663fd6f05feccbb7166347b0c7`,
  `ev_06ad433fbc13ce48568c230fd4b05c5eba71f5269ba380f5da50bfb6601de778`,
  `ev_e55b0c011abc3b83236f21c7a8c6e4294e413d91fdf9a456d19cfa5ea599c7ac`,
  `ev_d8aa127beb681008a0a2d6a5942f47fcdd74188f797729250b0d752fa0c4d4cb` —
  byte searches over the whole `.text` (`0x401000`-`0x63f000`) for the
  little-endian forms of `0x13200017`, `0x13200018`, `0x13200019` and
  `0x1320001a`: zero matches each.
- `ev_28a0d0d2d158614ae7870bdeff13cd09e7e91d32bae582f97e77590181eff70f` —
  the same search for `0x13021016`: seven sites (entry `0x48ec1d`, the
  chat-edit arm `0x48fa40`/`0x48fa64`/`0x48fa88`/`0x48faac`, and the
  notify gate `0x4906b7`).
- `ev_dbad68562687ad83eb20368a11e7dd2f87d5ab2322b043bebfd22071e4a56f04` —
  the chat edit's key arm `FUN_0048f3a0` (VA `0x48f3a0`, file `0x8f3a0`).

### The four chat tabs, arm by arm

`FUN_0048fb40` is a six-case switch, not one shared body:

- `0x13201003`/`04`/`05` (mode tabs): three-wide helper from base
  `0x13201003`, then `+0x70 = 0` (row window start), `+0x60 = 0/1/2`
  (family byte) and a six-panel repaint through `FUN_00492300(0xff, 0)`.
- `0x1320100e` (ALL): four-wide helper with its **own** code as the chosen
  one, then the cursor writer `FUN_00492940(0)`.
- `0x1320100f`/`0x13201010` (FRIEND/GUILD): the same helper called with
  `0x1320100e` as the chosen code — the pressed code is never passed — then
  the same cursor write. The two presses therefore cannot light anything
  but ALL.
- `0x13201011` (WHISPER): four-wide helper with its own code, a 256-byte
  `memset` at `+0xc0` (the room chat draft), then
  `FUN_00478c90(9, 0x13201011, <literal at file 0x247d70>, 0)`. It does
  **not** call `FUN_00492940`: the whisper press leaves the chat cursor
  word alone, unlike the other three.

The tab helper `FUN_0048c810(pressed, base, count)` walks `base .. base +
count`, reads each tab's selected word, sets the pressed one to one when it
is zero, clears every other one that is set, and returns `pressed - base`.
`FUN_0048c890(code, value)` is the one-code writer the room entry uses: at
entry `FUN_0048e990` calls `FUN_0048c890(0x1320100e, 1)`, so ALL is the tab
lit at rest and exactly one of the four carries the word afterwards.

The scrollbar's vtable slot 2 (`FUN_004905b0`, VA `0x4905b0`, file
`0x905b0`, ev `ev_0e8f4cf27508857ab9396173984cff7d4b2a946ea2598631e69c52ab35277109`)
gives each of the four chat tabs its own tooltip literal (files
`0x247ec4`, `0x247ea8`, `0x247e8c`, `0x247e7c` for ALL, FRIEND, GUILD,
WHISPER), so the four codes are distinct controls even though only WHISPER
changes ink.

### The record the press posts, and the mount

`FUN_00478c90(type, sender, text, extra)` builds one 0x108-byte record:
word 0 = `(type << 16) | (sender & 0xfff)`, word 1 = the sender word,
word 2 = `extra`, then a 256-byte text buffer copied from `text`. The
queue call is `FUN_0047edf0`. For the WHISPER arm the type is `9`, the
sender is the control word `0x13201011`, and the text is the CP949 prompt
at file `0x247d70` that asks the player for the nickname of the user to
whisper to.

The scene pump reads the record's high word as a message type; the type-`9`
case (pinned in `docs/parked-dialog-mounts.md`, pump batch
`ev_2f3361247351b2d408ebe2adf420643b4be490da331a34aa55cc3d26305d0d29`)
allocates `CDWhisper` with ctor `FUN_004571b0` and reaches writer
`FUN_004572c0` through vftable slot `+0x68`.

The ctor stamps two vftables and zeroes the words at `+0x180`, `+0x184`,
`+0x188`, the 16-bit `+0x18c` and `+0x190`. The writer then:

1. returns zero when a virtual call through object slot `+0x20` answers
   zero (the mount's own admission gate, remains OPEN below);
2. stores the record's sender word at `+0x10`;
3. resolves the list control `0x29400002` into `+0x184`, snaps its rect,
   and drops any previous object at `+0x180`;
4. resolves the recipient edit `0x29300003` into `+0x190`, builds its caret
   through `FUN_00514990` (`0xc` flags, `400` range), writes the byte limit
   `0x14` with `FUN_00517f00`, clears its word `+0x98` and focuses it;
5. builds the `0x170`-byte list object at `+0x188` on first use;
6. counts the queued records (`DAT_007795ec - DAT_007795e8`, stride
   `0x10c`) and, when at least one stands, selects the word from the global
   `0x7795f4` and stores it at the sheet's 16-bit `+0x18c`.

So the sheet opens with a focused nickname edit capped at 20 bytes, and the
list remembers the last peer the player chose across mounts.

### What the sheet's two buttons do

`FUN_00457970(pressed)` (the sheet's own dispatch) has two arms:

- OK `0x29200004`: reads the edit text, takes its length, and only when the
  length is non-zero **and** below `0x15` posts the close event
  `FUN_00478c90(100, 0, 0, 0)`, copies `0x40` dwords (0x100 bytes) of the
  edit buffer, resolves that name against the user list with
  `FUN_00457bc0`, and posts event code `0xf` with the sheet's sender word to
  the parent sink at object `+0x178`. An empty or 20-byte-or-longer
  nickname does nothing at all — the length gate wraps the close event too.
- CANCEL `0x29200005`: posts the same close event, copies the sheet's
  16-bit `+0x18c` into the global `0x7795f4`, and posts the same `0xf`
  event with subtype `0`.

Neither arm builds a wire frame. `FUN_00457bc0` walks a name vector at
`+0x11058`/`+0x1105c`, compares each entry with the typed text, and stores
the match index (a 16-bit word at `+0x11064`); when the vector ends without
a match it calls `FUN_00457f40` and stores that index instead.

**Contradiction, kept:** our ported
`crates/o2jam-shell/src/screens/messenger_controls/whisper.rs` said the OK
arm "copies 0x40 bytes and hands the pair to the whisper send path (2017)".
The fresh read shows `0x40` **dwords** and shows no 2017 anywhere in the
sheet's dispatch: the sheet is a peer picker. This lane fixed the copy
constant to `0x100` bytes and re-worded the module doc; the 2017 claim is
not repeated. Where the whisper frame really comes from is the room chat
edit's Enter arm (below), which reads the peer the sheet staged.

### The chat edit's Enter arm reads the staged peer

`FUN_0048f3a0` is the room chat edit's key handler (vtable slot 5 of the
same object family). Case `0xd` (Enter) reads the draft and:

- `/n ` (0x14 master notice), `/w <name>` and `/r ` (reply) and
  `/h`, `/help` each take their own arm; the `/w` arm copies the name,
  resolves it through the very same `FUN_00457bc0`, and refuses when the
  name equals the local nickname at `DAT_0077cd05`;
- the plain arm asks `FUN_00492960()` whether the current tab/mode word is
  `3`, and when it is, compares `FUN_00457600()` — the staged peer name —
  with the local nickname: equal names raise the notice
  (`FUN_00518000`), otherwise the line is sent through the state's send
  slot `+0x5c`.

So the whisper sheet's OK does not send; it stages the peer, and the next
plain chat line is the whisper. Our client already models that staged target
(`ChatState::room_whisper_target`, fed today by the web page's nickname
report-back), which is why the sheet's OK leaves the peer handoff OPEN here
rather than inventing a send.

The same handler's cases `0x21` (Page Up), `0x22` (Page Down), `0x26`
(Up) and `0x28` (Down) each post event `0xe` with the parent code
`0x13021016`; five of that function's instructions reference the parent
code, which is what the `.text` search above found.

### The four scroll-strip rects belong to the scrollbar control

The four codes `0x13200017` (SCROLLUP), `0x13200018` (SCROLLDOWN),
`0x13200019` (SCROLLBAR) and `0x1320001a` (SCROLLRANGE) do **not** appear
anywhere in the exe's `.text` as immediates (four complete byte searches,
ids above). A click on one of those rects therefore never reaches a scene
dispatch case: it lands on the chat scrollbar control object
(`0x13021016`), whose nine-slot vtable at VA `0x647c00` holds the two
parent-notify methods in slots 6 and 7 (`FUN_00490690` at `0x647c18`,
`FUN_004906f0` at `0x647c1c`) beside the tooltip arm in slot 2.

Those methods gate on the parent code `0x13021016` **and** on the notify
word (`0x13` = up in `FUN_00490690`, `0x14` = down in `FUN_004906f0`), and
only when the room chat list `0x13800014` resolves do they step the row
store through `FUN_0050fcc0`. That is the route the first-wave statics
pinned from the list side; the new byte searches settle the other half: the
strip has no dispatch arm because the control owns the click.

Consequence for the inventory: `0x13200017`/`0x13200018` are **handled**,
not dead. Our client already presses the staged arrow rects and steps the
staged list, and this lane added the UP half to the from-boot leg.
`0x13200019`/`0x1320001a` stayed `DEAD` in this wave: no arm reads their
codes, the track/thumb arms among the remaining vtable slots (`0x489ee0`,
`0x490950`, `0x4905b0`, `0x490660`, `0x490680`, `0x48f3a0`, `0x491190`) were
only partly read at that point, and our client had no drag capture on the
room strip.

> *Superseded* by the seventh wave (wave 80-83 `room-scrollrange`): both codes
> are `LIVE` there — one track pixel is one row — and the shipped rect sizes
> name `0x13200019` the **thumb** and `0x1320001A` the **track**. The rows in
> `docs/interaction-census.md` and the screening pin carry the settled verdict. Next evidence step: read the remaining
slots and name a page/track step before any guard claims a drag.

### Port and guards (this lane)

Port:

- `RoomDialog::Whisper` plus `ScreenGame::open_whisper_dialog` mount the
  already parked `Dialog_Whisper.bnd` rects. The mount stays shut when the
  boot staged no whisper sheet, like the create sheet.
- `RoomChatTab` (`All`, `Whisper`) is the tab selection the exe's word
  holds; the `0x13201011` row routes to
  `RoomControlAction::ChatTab(RoomChatTab::Whisper)`, which lights the tab,
  zeroes the room chat draft and mounts the sheet.
- The painter takes a `RoomTabSelection`, so the chat group moves with its
  selection: the chosen tab mounts its body and the other three stay on the
  sheet-baked rest (exactly the mode-group rule, applied to the second
  radio group).
- `messenger_controls::whisper::WhisperRecipient` is the focused nickname
  edit with the exe's 20-byte cap; `whisper_control_at` resolves the two
  button codes, because the sheet's own bodies are named
  `Dialog_Whisper_Ok.ojs`/`Dialog_Whisper_Cancel.ojs` and the generic
  resolver's `Dialog_`-prefix frame filter would drop them.
- OK and CANCEL route through the existing `whisper::action_for`; the OK
  arm closes only on a 1..20-byte nickname, matching the exe's gate around
  the close event.

Guards (tier 3, from boot, `crates/recomp2jam/src/live_room_input_legs.rs`):

- `tier3_live_room_whisper_tab_mounts_the_parked_sheet_from_boot` — boot,
  type three chars into the room chat draft, press the staged
  `0x13201011` rect: the tab selection moves, the sheet mounts, the
  recipient edit is empty, the draft is cleared, the sheet inks its staged
  backdrop, and no opcode is posted. CANCEL then closes it and the backdrop
  rect stops inking.
- `tier3_live_room_whisper_sheet_ok_needs_a_one_to_twenty_byte_nickname_from_boot`
  — OK on an empty nickname keeps the sheet mounted; four live key edges
  reach the sheet's edit; OK then closes it. Neither press posts a frame.
- the extended
  `tier3_live_room_chat_scroll_click_moves_the_staged_list_from_boot` now
  presses the staged `0x13200017` rect after `0x13200018` and asserts the
  viewport returns to row zero and re-inks the staged list.

Mutation proofs (each run on a clean tree with `scripts/mutate.sh`, each
showing an assertion failure, not a compile error):

- drop `self.chat.clear_lobby_draft(LobbyChat::Room);` from
  `select_room_chat_tab` → *the arm zeroes the 256-byte chat draft before it
  posts* fails with `left: "abc"`, `right: ""`.
- let the whisper click arm close on the refused OK (`None => self.room_dialog = None`)
  → *OK on an empty nickname leaves the sheet mounted* fails with
  `left: None`, `right: Some(Whisper)`.
- make the `Send` arm do nothing → *a one-to-twenty-byte nickname closes the
  sheet from OK* fails with `left: Some(Whisper)`, `right: None`.
- empty the `RoomControlAction::ChatTab` dispatch arm →
  *the press lights the WHISPER tab* fails with `left: All`,
  `right: Whisper`.
- make `chat_scroll_top`'s `ChatScroll::Up` arm return `current` →
  *UP steps the cursor back to the first row* fails with `left: 1`,
  `right: 0`.

### OPEN (sharper steps than before)

- The writer's admission gate (object slot `+0x20`) is unread: our mount
  assumes the sheet always opens. Next step: read the sheet's `+0x20`
  method and name the condition.
- The mount seeds the sheet's 16-bit `+0x18c` from the global `0x7795f4`
  when a record stands, and CANCEL writes it back. Our port drops that word
  because `+0x29400002`'s list rows are not staged. Next step: pin what
  fills the list (`FUN_00548640`, `FUN_0050dc90`) before porting the
  remembered peer.
- The peer handoff after OK (event `0xf`, subtype `1`, the sheet's sender)
  is unpinned at the consumer. Next step: read the parent sink at sheet
  `+0x178` and confirm it is the `FUN_00457600` compose structure the Enter
  arm reads; then wire the sheet's OK to
  `ChatState::room_whisper_target` and guard the follow-on 2017.
- `0x1320100e`/`0x1320100f`/`0x13201010` still stay `NONE`: their only
  effect is `FUN_00492940(0)`, the cursor word `+0x78`, and no reader of
  that word is pinned yet. Next step: find the reader of the room object's
  `+0x78` (the notify arms step a different field, `+0x6a48` in the row
  store) and show which painted row a zero lands on.

## Fourth wave (this lane): the interface table, the track/thumb press, and the chat mode word

Same pinned oracle (sha256 `83a04541…c823b`, Ghidra 12.2 via REA). Fresh evidence:

- `ev_7d5c1babd9e9f710d74a3053b22f09d9d8a9c6a6dce51f77b991485e4f8b34fb` —
  bytes at VA `0x647b80` (file `0x247b80`), 164 bytes: both
  `CStateRoom::vftable` tables and the tooltip literals that follow.
- `ev_3dc4643b554e3cc992efc0976b92839c97599890f10d816e628513777145d973` —
  bytes at VA `0x647c00` (file `0x247c00`), the nine dwords this lane's
  third wave called a table.
- `ev_ec347fa4c24051120fe5b32d485ac368f7945ee401f9002de14ba3bde9757b5a` —
  batch decompile of the five interface slots the third wave left unread:
  `FUN_00489ee0` (`0x489ee0`), `FUN_00490950` (`0x490950`),
  `FUN_00490660` (`0x490660`), `FUN_00490680` (`0x490680`),
  `FUN_00491190` (`0x491190`).
- `ev_cf0a6c35b2eafd0160f79074a7229f0aa3ea38efbd473acf698708a4d972c39f` —
  whole-region decompile of the Room code (`0x48b000`-`0x494800`, 93
  functions), used to read every `+0x78` access and the room entry.
- `ev_6e493335318fd4dd69f3d9c6a2dd7f3d58f6e8246bb70d3d55fe493f26a39799` —
  whole-region decompile of the scrollbar class (`0x50e000`-`0x511400`,
  45 functions).
- `ev_6693197bca7dec6f99e05fea332c86a4adc84912ed1001d372403ca8021b9464` —
  the readers of the mode word: `FUN_00492960` has exactly one caller.
- `ev_92700052edcc2cdd10da6cc4fb0a0c0b6cced2c360ce942ddba2b86e5b43eddb` —
  the writers of the mode word: `FUN_00492940` has three callers.
- `ev_e487691260eb8d808c0ad286528f1bf2d80bdc8bbfa8e20a5b223351d2f5bef6` —
  instruction listing of the chat edit's key handler `FUN_0048f3a0`
  (VA `0x48f3a0`, file `0x8f3a0`).
- `ev_ff53ee98319622fd372e0de3953358f87e53175f7b60c9039ee0f98892022c0f`,
  `ev_4a7d7ce13cbe7ed94c3e4c8c383d483e93835bb7a3a890c49e7fafb75bf305ea` —
  one search hit and the bytes around it: the scrollbar class vtable
  entry `FUN_0050e7c0` sits at VA `0x64c178`.
- `ev_cb995ed325ffa1e75e6df9d6f5775ddf705dfb60269c0d5689767b7d9615fddf`,
  `ev_fc9a3ee581abe5d8f376b1d4e27014314136814eca43c3cbaa3893e82d4f8df1` —
  the callers of the scrollbar's value setters, and the press helpers
  `FUN_00548940` (VA `0x548940`) and `FUN_00547cd0` (VA `0x547cd0`).
- `ev_b214d40af2e5a45ed56f0a9e83c2e52900c07beca5fb5012a3a5e33e292e1fc6`,
  `ev_6de40d19ed7b28c0ab4d8e93714522738a59fb4a10bbc7bf67667ceb799112d6` —
  the four `.text` sites that name the room message `0x1bbe`, and their
  decompiled bodies.

### Contradiction: the interface table is anchored at `0x647bc4`, not `0x647c00`

The third wave said the room chat scrollbar control owns "a nine-slot
vtable at VA `0x647c00`" whose slots 6 and 7 are the two parent-notify
methods. The bytes do not support that anchor. `FUN_0048e700` (VA
`0x48e700`, file `0x8e700`, the `CStateRoom` constructor) stamps two
vtable pointers, and Ghidra names both `CStateRoom::vftable`: VA
`0x647bb0` and VA `0x647bc4`. Two independent call sites settle which
is which:

- the frame method `FUN_0048f090` and the chat edit's Enter arm both send
  through `[this] + 0x5c`. From an anchor of `0x647bc4` that slot lands
  on `0x647c20` = `FUN_00491190`, the `CMsg` wire builder — the method
  the calls expect. From `0x647c00` the same offset would land past the
  table, inside the tooltip text.
- the chat edit's four paging keys call `[[this] + 0x3c] + 4`. That field
  holds the *other* stamped table, anchored `0x647bb0`, whose entry 1 is
  the message adapter `FUN_0048c130` (VA `0x48c130`, file `0x8c130`) —
  also what the calls expect. The adapter even recovers its object base
  as `this - 0x3c`, which is only correct for that anchor.

So the Room state object carries the 24-entry handler table at
`0x647bc4` (file `0x247bc4`, entries `+0x00`..`+0x5c`) and a three-entry
message-sink table at `0x647bb0` (entries `FUN_00497e90`,
`FUN_0048c130`, `FUN_0048c2f0`, then a null word). The nine dwords the
third wave read from `0x647c00` are entries `+0x3c`..`+0x5c` of the
first table: the two notify methods are slots 21 and 22 (`+0x54`,
`+0x58`), not 6 and 7. The inventory rows for `0x13200017`/`0x13200018`
are corrected below; the guards they cite are unaffected.

### The handler table, slot by slot

Read from the byte dump, in ascending order:

| slot | entry | what the body does |
|---|---|---|
| `+0x00` | `FUN_0048e7f0` | constructor half (stamps the class tables, builds the message buffer) |
| `+0x04` | `FUN_0048f030` | teardown: destroys the room window handle and the message buffer |
| `+0x08`, `+0x0c`, `+0x1c` | `FUN_004065a0`, `FUN_00409860`, `FUN_00409f30` | shared engine helpers |
| `+0x10` | `FUN_0048e990` | room entry: sends 2002, copies the six row rects, lights ALL, links the chat list to its scrollbar |
| `+0x14` | `FUN_0048f090` | per-frame: sends 2000 once, drains the chat queue into the room list with five colour codes |
| `+0x18` | `FUN_00491120` | room teardown half |
| `+0x20` | `FUN_00490870` | control notify: the chat-tab code `0x11` press lights WHISPER and writes the mode word `3`, its release lights ALL and writes `0` |
| `+0x24` | `FUN_0048f330` | mouse-cursor probe |
| `+0x28` | `FUN_0048fd20` | the board's main control press dispatch (pager, CREATE, BACK, …) |
| `+0x2c` | `FUN_0048fb40` | the display and chat tab dispatch |
| `+0x30`..`+0x3c` | `FUN_00489eb0`, `FUN_00489ec0`, `FUN_00489ed0`, `FUN_00489ee0` | small stubs; `FUN_00489ee0` returns zero |
| `+0x40` | `FUN_00490950` | the UI message handler (`0x7d1`, `0x7d3`, `0x7ed`, `0xbbb`, `0x1bbe`, …) |
| `+0x44` | `FUN_004905b0` | tooltip text per control code (the four chat tabs, files `0x247ec4`/`0x247ea8`/`0x247e8c`/`0x247e7c`) |
| `+0x48` | `FUN_00490660` | calls `FUN_005141c0(0)` and nothing else |
| `+0x4c` | `FUN_00490680` | empty |
| `+0x50` | `FUN_0048f3a0` | the room chat edit's key handler (Enter, the four paging keys, the mouse) |
| `+0x54` | `FUN_00490690` | parent notify, positive step: needs parent `0x13021016` and notify `0x13`, then steps the chat row store |
| `+0x58` | `FUN_004906f0` | parent notify, negative step: the same gate on notify `0x14` |
| `+0x5c` | `FUN_00491190` | the `CMsg` wire builder (2000, 2002, 2004, 2010, 2012 `0x7dc`, 2015 `0x7df`, 2017 `0x7e1`, 2021 `0x7e5`, 3002 `0xbba`, 5006 `0x138e`, …) |

The message adapter `FUN_0048c130` (with `FUN_0048c2f0` beside it) maps a
message kind onto those slots: kind 1 sub `10` -> `+0x2c`, kind 1 sub
`0x23` -> `+0x30`, kind 2 sub `10` -> `+0x28`, kind 2 sub `0x23` ->
`+0x34`, kind 3 -> `+0x4c`, kind 4 -> `+0x44`, kind 5 -> `+0x48`,
kind 6 -> `+0x38`, kind 7 -> `+0x3c`, kind `0xd` -> `+0x54`, kind `0xe`
-> `+0x58`, kind `0x12` -> `+0x40`, kind `0xf` -> the global queue.
So a scroll step is one kind, not a family of them: `0xd` carries the
positive direction word `0x13` and `0xe` the negative word `0x14`.

### The chat mode word `+0x78`: writers, and the one reader

Reset: `FUN_0048e8c0` (VA `0x48e8c0`, file `0x8e8c0`, called by the
constructor) writes `+0x78 = 0` beside `+0x60 = 3`, `+0x70 = 0`,
`+0x74 = 0` and the draft area.

Three writers reach the field through `FUN_00492940` (VA `0x492940`,
file `0x92940`, one store and a return):

- `FUN_0048fb40`'s four chat-tab arms. ALL passes its own code to
  `FUN_0048c810`; FRIEND and GUILD pass `0x1320100e`, so the helper
  relights ALL; every one of the three then writes `+0x78 = 0`.
- `FUN_00490750` (VA `0x490750`, file `0x90750`), reached from the UI
  message `0x1bbe` in `FUN_00490950`: it copies the reported nickname,
  resolves it through `FUN_00457bc0`, lights WHISPER with
  `FUN_0048c810(0x13201011, 0x1320100e, 4)` and writes `+0x78 = 3`.
  The four `.text` sites that name `0x1bbe` include two web-page event
  forwarders (`FUN_0057f770`, `FUN_00580e40`, both posting type `0x12`),
  so the peer that turns whisper mode on is the page's nickname
  report-back — the same arm our client already models as
  `ChatState::room_whisper_target`.
- `FUN_00490870` (VA `0x490870`, file `0x90870`, handler slot `+0x20`),
  the chat-tab control's own press notify: pressed it lights WHISPER and
  writes `3`, released it relights ALL and writes `0`.

The only reader is `FUN_00492960` (VA `0x492960`, file `0x92960`), a
one-field getter with a single caller, `FUN_0048f3a0`, the room chat
edit's Enter arm. The instruction listing shows the whole filter: the
plain-send path calls the getter, compares the answer against `3`, and
branches. On `3` it compares the staged peer `FUN_00457600()` with the
local nickname `0x77cd05`, raises the notice when they are equal, and
otherwise sends `0x7e1` (2017) through the `+0x5c` builder with the
staged peer; on any other value it sends `0x7dc` (2012). So `+0x78`
does not filter rows and paints nothing: it chooses whisper or public
sending for the player's next line, and the three ALL/FRIEND/GUILD
presses are what switch it back off.

The same handler's four paging keys (Page Up, Page Down, Up, Down) post
kind `0xe` with the parent code `0x13021016` and the notify word `1`
(amounts `-1`, `+1`, `-7`, `+7`). The two notify arms compare that word
against `0x13`/`0x14`, so the keys reach the adapter and stop there:
**the keyboard cannot scroll the Room chat list in 7.55**. Only the
scrollbar's own notify path carries `0x13`/`0x14`.

### The scrollbar class: what a track click and a thumb drag do

The chat scrollbar is a SCROLL control of one shared class. Its press
pump is `FUN_0050e8d0` (VA `0x50e8d0`, file `0x10e8d0`): message kind 1
is a mouse press, and inside it, a point in the track pair rect
(`+0xa8`..`+0xb0` horizontal, `+0xac`..`+0xb4` vertical) or in the
control rect at `+0x98` sets the capture word `+0xc4` through
`FUN_00547cd0` and presses the child face under the cursor with
`FUN_00548940`; two further sub-rects (`+0x78`, `+0x88`) step the value
by one unit through `FUN_0050ebf0(±1)`. Message kind 2 releases the
capture; kind 5 and kind `0xc` clear the pressed face.

While the capture word stands, the motion tick `FUN_0050e7c0` (VA
`0x50e7c0`, file `0x10e7c0`) clamps the cursor onto the track pair and
calls `FUN_0050ed00` with the cursor offset. That method, the ±1 step
wrapper and the absolute setter `FUN_0050ec20` (VA `0x50ec20`, file
`0x10ec20`) all land in `FUN_0050ee50` (VA `0x50ee50`, file `0x10ee50`):
it stores the new thumb position `+0xb8` clamped to `[0, +0xbc - +0xc0]`
(range minus page), lays the thumb rect out, and notifies the parent
with the delta — kind `0xd` with notify `0x13` for a positive step,
kind `0xe` with notify `0x14` for a negative one, and the scrollbar's
own control code (`+0x10`) as the parent-code gate.

So the track and thumb rects are **handled**, by the control, exactly as
the arrow rects are: none of the four strip codes ever reaches a scene
dispatch case, and every one of the four becomes a delta on
`FUN_00490690`/`FUN_004906f0`. `FUN_0050f030` (VA `0x50f030`, file
`0x10f030`) is what the room entry calls on the control with `(0, 0)` to
seed its range and page.

### Port and guards (this lane)

Port:

- `ScreenGame::select_room_chat_tab` now runs each arm's one effect:
  `RoomChatTab::All` clears the staged whisper target through the new
  `ChatState::clear_room_whisper_target`, `RoomChatTab::Whisper` keeps
  its zeroed draft and sheet mount. The three staged codes
  `0x1320100e`/`0f`/`10` all route to `RoomChatTab::All`, matching the
  exe's relight.
- `CHAT_TAB_STEP` and the three `unwired` rows are gone: every chat tab
  now carries an evidenced action.

Guards:

- tier 3, from boot,
  `tier3_live_room_chat_mode_tabs_clear_the_staged_whisper_from_boot`
  (`crates/recomp2jam/src/live_room_input_legs.rs`): boot, Room, stage
  the page report-back so the next line leaves as 2017 with that peer,
  then for each of `0x1320100e`, `0x1320100f` and `0x13201010` re-stage
  the peer, press the staged rect, assert the mode word is clear and the
  ALL tab stays lit, and assert the next Enter's **first** frame is 2012
  rather than 2017.
- tier 1, seam,
  `room_chat_all_friend_and_guild_presses_drop_the_staged_whisper_mode`
  (`crates/o2jam-shell/src/screens/game/mod.rs`): the same three presses
  at the input-snapshot seam, plus the two halves the exe does not do —
  the 256-byte draft survives and no sheet mounts.

Mutation proofs (each run on a clean tree with `scripts/mutate.sh`, each
an assertion failure, not a compile error):

- empty the `RoomChatTab::All` arm (`RoomChatTab::All => {}`) ->
  *0x1320100e zeroes the chat mode word the Enter arm reads* fails with
  `left: Some("WebPeer")`, `right: None` (tier-3 leg), and the tier-1
  guard fails the same way with `left: Some("Peer")`.
- make the staged target unusable for the whisper branch
  (`Some(target) if target.is_empty()`) -> *whisper mode sends the staged
  peer's 2017, never a public 2012* fails with `left: 2012`,
  `right: 2017`.

### OPEN (sharper steps than before)

- `0x13200019` (SCROLLBAR, the track) and `0x1320001a` (SCROLLRANGE, the
  thumb) stay `NONE` in this wave. They are no longer `DEAD`: the class handles the
  press and drives the thumb, but the parent delta is in **thumb pixels**
  (`+0xb8` is the thumb offset, `+0xbc` its limit, `+0xc0` its length)
  while our port keeps a row index, and `FUN_0050fcc0` adds the delta
  straight into the row store's byte field `+0x6a48` with the `0x66`
  floor. Next evidence step: pin the row store's paint side (the row
  height the list divides `+0x6a48` by) so one thumb pixel maps to a row,
  then port the capture word and the track press and guard "track bottom
  reaches the last page, track top returns to row zero" the way the
  Channel lane guards `0x8C02100C`.
  *Superseded* by the seventh wave (wave 80-83 `room-scrollrange`), which did
  exactly that: the rows are `LIVE`, and the rect sizes settle the roles —
  `0x13200019` is the thumb and `0x1320001A` the track, the reverse of the
  naming in this bullet.
- `FUN_00490950`'s `0x7e9` and `0x7db` arms (room-list refresh through a
  comparator and `FUN_00496cc0`) are unread beyond their call order; they
  are not needed by the five Room rows this lane touched.

## Fifth wave (unknown-handlers-3 lane): the scene switch table, the conference pair, and the two rows that stay `NONE`

Oracle and version pin are unchanged (`OTwo.exe` 7.55, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4d2e9dd1def72c823b`,
Ghidra 12.2 via REA MCP, VA = file offset + `0x400000`).

This wave answered three `NONE`/`SEAM` rows without a literal search, by
reading the room switch itself. It also records one refutation: the pin's
`docs/pins/control-screening.tsv` row for `0x85200003` read `none ·
UNKNOWN`, and `docs/pins/control-census.md` still reads "no arm; searched
`FUN_0048fd20`". The arm exists, in the **sheet class**, not in the scene
switch, so a search of the scene dispatcher could never find it.

### The room switch: key, byte table, dword table

`FUN_0048fd20` (VA `0x48fd20`, file `0x8fd20`, 478 instructions,
`ev_0ce554a28692bb15abe0c900ceac0e631eb73cdb4f9857e75f294b3bb16fa37d`)
is the Room control dispatcher. Its prologue compares the pressed word
against `0x13200002`, `0x1301201b`..`0x13012020` and `0x1320c04b`
directly, and for the band `0x13200006`..`0x1320c04b` it subtracts
`0x13200006`, bounds the result to `0x42`, maps it through the byte table
at VA `0x490560` (file `0x90560`) and jumps through the dword table at VA
`0x490524` (file `0x90524`): the indirect branch is
`JMP [EAX*4 + 0x490524]` at VA `0x48fdcb`
(`ev_27d220a74b746f2b217392bf3035759c888d3a63f3a62878dec4e1658c2d1f13`).
So a case is named by **table entry**, and a control code needs no literal
anywhere:

| control | key | byte | entry | arm (file) | what the arm does |
|---|---:|---:|---:|---|---|
| `0x13200006` QUICKJOIN | 0 | `0` | 0 | `0x902ab` | eligibility scan, one 3002 |
| `0x13200007` CREATE | 1 | `1` | 1 | `0x8fdd7` | record scan, information sheet |
| `0x1320000C`/`0D` pager | 6/7 | `6`/`7` | 6/7 | `0x901e6`/`0x90244` | `+0x70` start step by six |
| `0x13200039` EVENT | `0x33` | `0x0a` | 10 | `0x90341` | clears `0x67dfd4`, posts type `0x13` |
| `0x1320003A` MYBAND | `0x34` | `0x0b` | 11 | `0x90323` | posts information sheet `(1, 0, caption, 3000)` |
| `0x1320003D` CONFERENCE | `0x37` | `0x0c` | 12 | `0x90363` | clears `0x67dfd4`, posts type `0x14` |

Byte table `ev_742bbaee879fbd695d35d93cb2795840dcdc73690078aa06952aa3b003a6e39e`
(all 67 entries read: keys `0..7` map to entries `0..7`, key `0x2c`
FIRSTSTEP to entry 8, `0x31` MUSICSHOP to 9, `0x33` EVENT to 10, `0x34`
MYBAND to 11, `0x37` CONFERENCE to 12, `0x42` MESSENGER to 13, and `0x0e`
is the default arm at `0x490511`); dword table
`ev_5f3a3fe37cdcefc8ac8fe6d7b556f085b4c86bb13bdd3730e7490516bb238d1f`,
and the MYBAND entry confirmed a second way by a whole-image search for the
pointer `0x00490323`, which occurs once at `0x490550` = entry 11
(`ev_d2b253c7ffdedaa7a3a20a0c36a633c7af4160137ea55b1d6206a33bc8aa27f9`).
Both sheet-posting arms write the same global `0x67dfd4` to zero first;
the only references to that word in the image are the two writes, so it
has no reader we can name and no client counterpart
(`ev_32b9d0276dbe01eaa2649882ce76a4742194465c7b242fbbc4117b09ac439204`).

### `0x1320003D` `IDC_BUTTON_SROOM_CONFERENCE`: the press posts type `0x14`

The arm at file `0x90363` pushes `(0x14, 0, 0, 0)` into `FUN_00478c90` with
the scene manager in `ECX` and returns: one local sheet request, no wire
frame. The pump's type-`0x14` case constructs `CDConference` through
`FUN_0045ee30` (VA `0x45ee30`, file `0x5ee30`), whose ctor stamps the
primary vftable at `0x6468e4` and the secondary at `0x6468d0` and zeroes
`+0x180` (`ev_6683fe8360ed06504da9470c8390e929e90717f015913858cb06b175340a8497`);
the show arm `FUN_0045ef60` (file `0x5ef60`) gates on the class' own
readiness virtual `+0x20`, then runs the writer
`FUN_0045f5d0` (file `0x5f5d0`) (batch
`ev_4dad00e8fcd13157d83ad227e2c1015ae016dad7e1e8be94da1c0eb34f1b63a6`).

The writer resolves exactly three ids through the dialog's control lookup —
`0x85100001` the frame plate, `0x85500002` the web plate and `0x85200003`
the close chrome — sets each one's image, and then **moves the close
control**: it reads that control's rect through `FUN_00548640` (VA
`0x548640`, the ordinal `(code & 0xfff) - 1` getter), adds `0x32` to both
x edges, and writes the four dwords back through `FUN_005487b0` (VA
`0x5487b0`, the same ordinal into the same rect array). So the drawn and
hit-tested close rect is the bind rect shifted `+0x32` px in x, not the
bind rect (`ev_fbf02c89c3416455c36bd9ed434f9ddf9d04046685dd9c2791107d2d413301ba`).

### `0x85200003` `IDC_BUTTON_CONFERENCE_CLOSE`: the class' one click arm

`FUN_0045f4e0` (VA `0x45f4e0`, file `0x5f4e0`) is the `CDConference`
command virtual: it takes the pressed code, compares it with `0x85200003`
(the decompiler renders it as the signed `-0x7adffffd`) and, on a match,
posts `FUN_00478c90(100, 0, 0, 0)`. There is no cue call, no text write and
no wire frame — the SkillInfo OK arm (`FUN_0045b280`) is the same shape
plus `FUN_00551870(1, 0)` and this one has no such call
(`ev_18a5bda1f4f02a7d4871975b6af1128f79370b0e8149cee4c874ef93121666c9`).
The literal occurs four times in the image, all in this sheet: once in the
arm and three times in the writer
(`ev_271ab0a0b5604178b6bcda0f8aaa94b0b694739de335ac83a20444da3b7e5e31`).
The arm has no direct caller (`ev_1494d65c7824b6ad349b9fad355d0258823da912cde491a93d593154b6966f34`);
its address is stored at `0x64690c`, which is slot 10 (offset `+0x28`) of
the primary vftable at `0x6468e4` (`ev_f2754061f58c93288ecc0f94f66d391adb0e14953cff31f525ae93e4f2c53ae0`),
so the control pump reaches it through the slot.

### Port and guards (this lane)

Port:

- `crates/o2jam-shell/src/screens/sheet_controls/conference.rs`: the close
  id, the close event `(100, 0)`, the `+0x32` show-time shift, the one-arm
  dispatch `action_for`, and `mounted_placements` (the parked bind rects
  with only the close control translated). The frame plate `0x85100001` and
  the web plate `0x85500002` stay prose in the module doc: they are paint
  targets with no arm, and a constant nothing consumes is a tautology pin
  (`pin-audit` rejected the first cut).
- `ScreenGame::open_conference_dialog` mounts the parked sheet;
  `RoomControlAction::ConferenceSheet` routes the staged
  `IDC_BUTTON_SROOM_CONFERENCE` press to it; `ScreenGame::click_room_dialog`
  runs `action_for` on the mounted placements and closes the sheet on the
  close code. `DialogHost::ConferenceSheet` carries the hover/press frame
  state. The frame and web plates stay inert, as in the exe.

Guards:

- tier 3, from boot,
  `tier3_live_room_conference_press_mounts_the_sheet_and_its_close_closes_it_from_boot`
  (`crates/recomp2jam/src/live_room_input_legs.rs`): boot, Room, press the
  staged `0x1320003D` rect, assert the sheet mounts with three writer ids
  and re-inks its frame plate, then press the **bind** centre of the close
  control and assert the sheet stays mounted (the exe's shifted rect is the
  hit area), then press the shifted centre and assert the sheet closes,
  stops inking, and posted no wire frame on either press.
- tier 0, seam, in `conference.rs`:
  `conference_close_chrome_closes_the_sheet_with_event_100`,
  `conference_frame_and_web_plates_carry_no_click_arm`,
  `conference_close_event_is_the_pinned_event_word` and
  `conference_mount_shifts_only_the_close_control_in_x`.

Mutation proofs (each run with `scripts/mutate.sh` on a clean tree; each an
assertion failure, not a compile error; each named guard verified to run
before the mutation with `scripts/t.sh`):

- `CLOSE_CODE: u32 = 0x8520_0003` -> `0x8520_0004` in `conference.rs`:
  `conference_close_chrome_closes_the_sheet_with_event_100` fails
  `left: None / right: Some(Close { event: SheetEvent { code: 100, subtype: 0 } })`
  and `conference_close_event_is_the_pinned_event_word` fails
  `left: 2233466884 / right: 2233466883` (the decimal form of
  `0x8520_0004` against the pinned id).
- `CLOSE_RECT_X_SHIFT: i32 = 0x32` -> `0x0`:
  `conference_mount_shifts_only_the_close_control_in_x` fails on the moved
  placement (`x: 500` where the exe writes `x: 550`) and
  `conference_close_event_is_the_pinned_event_word` fails `left: 0 /
  right: 50`.
- drop the shift from `mounted_placements` (`mounted.rect.x += 0`): the
  tier-3 leg fails at *the bind rect of a moved CLOSE control answers
  nothing* with `left: None / right: Some(Conference)` — without the shift
  the bind centre would close the sheet, so the leg also pins the move.
- make the sheet's click arm a no-op (`action_for(code).is_some() && false`
  in `click_room_dialog`): the same leg fails at *the written CLOSE rect
  closes the sheet* with `left: Some(Conference) / right: None`.


### `0x1320003A` `IDC_BUTTON_SROOM_MYBAND`: the case exists, the button does not

The case is table entry 11 (file `0x90323`): push `0xbb8` (3000), push the
caption literal at `0x647e40`, push `0`, push `1`, call `FUN_00478c90` —
an information sheet with a 3000 ms value and no wire (arm-site
instruction `ev_ac20da6e5d505109e59c42976c3471e9022209e8a9b839290172f33320b0b6ec`;
the entry mapping is the byte/dword table read above). The literal `0x1320003a` occurs once in the image, in the room
setup tail `FUN_0048e990` at VA `0x48ee4e`
(`ev_f79de85a39eb330447f5537921764b7fbc6a50f4ec9d58e7c133584f3490745a`):
the literal is pushed as the lookup argument, the scene's control lookup
`FUN_0048bcf0` returns that control in `EAX`, and the tail loads it into
`ECX` for two setter calls that zero its words `+0x20` and `+0x24`
(`ev_af286a07b21c30d600b82385f61a0991fe88fc443d4bbd551ceecef3feeab823`;
the two setters are one-store each, VA `0x409bd0`/`0x409bf0`,
`ev_e99237461e92daae7bc3add65995208505e910a33af69545269c12ab14bc799b`).
The same tail does this for `0x13200038` and `0x13200039`, and the three
triples sit after the setup's one `if/else`, so they run on both branches.

**The input half is settled (2026-12-06, stopped-state read).** The press
walk `FUN_00546bc0` (VA `0x546bc0`) requires **two** control flags to be
nonzero before a hit rect may deliver: `+0x24` through the getter at VA
`0x409b50` (call site VA `0x5470fe`,
`ev_505aae1ab4ffa8002c54b573e9d48c252464e53619c5a37dcafac9304329ad41`)
and `+0x30` through the getter at VA `0x409bb0` (call site VA `0x54710a`,
`ev_9a50bff8772ffd7901b62936830bfa0de22b6c3efafd7d3eb4e8d66368536cda`).
Either zero jumps back to the next rect slot, so such a control never
takes a press even when its rect contains the point.

One Wine boot stopped in the live room list (`STATE_ROOM`, state vtable
`0x647bc4` → `.?AVCStateRoom@@`, control vector 54 slots) measured the
three tail-zeroed buttons against live chrome
(`~/scratch/rig-stopped-state-2/findings.md`, pack `room/room-c`):

| slot | code | object | `+0x20` | `+0x24` | `+0x30` |
|---|---|---|---:|---:|---:|
| 34 | `0x13200038` MYCAPSULE | `0x580a698` | 0 | **0** | 1 |
| 35 | `0x13200039` EVENT | `0x580a718` | 0 | **0** | 1 |
| **36** | **`0x1320003A` MYBAND** | **`0x580a798`** | **0** | **0** | **1** |
| 1 | `0x13200002` BACK | `0x19c7f20` | 1 | 1 | 1 |
| 8 | `0x13200009` MYROOM | `0x19c82a0` | 1 | 1 | 1 |
| 39 | `0x1320003D` CONFERENCE | `0x580a918` | 1 | 1 | 1 |

MYBAND is staged (room block entry 36 carries `0x1320003A`), so the object
exists and only its press word is zero. A press inside its `.bnd` rect
`(411,1)-(482,33)` therefore reaches no control: the row is `NONE` on an
**exe-verified dead** basis — "the walk skips it" — not merely on "the
button never draws". The paint side stays pinned elsewhere
(`room_chrome_visible`, ticket `#169`). A port is still not justified: no
non-test caller can exist for an arm no delivered press reaches.

### What stays OPEN

- The close chrome's rest/hover/press faces: `docs/dialog-frame-states.md`
  still has no qualified `DIALOG_CONFERENCE` frame. The frame-state record
  this lane added is the labelled stand-in the other room sheets use.
- The `0x67dfd4` write the two sheet arms perform has no reader in the
  image and no client counterpart; a stopped-state read of the word while a
  sheet is mounted is the next evidence step if it ever matters.
- `docs/pins/control-census.md` still lists `0x85200003` as `UNKNOWN / no
  arm`; that row is generated from a decompile export that does not include
  `FUN_0045f4e0`, and this lane did not regenerate it. The contradiction is
  recorded here and in the inventory row.

## Sixth wave (dialog-ok-cancel lane): the two identity sheets, and a dead mount

The four OK/CANCEL ids of `DIALOG_CHANGETITLE` and `DIALOG_CHANGENICKNAME`
had handler names and no statics. Both handlers are now read in full, one
sheet each has a single home in `crates/o2jam-shell/src/screens/sheet_controls/`,
and the nickname sheet runs from a tier-3 live leg. The title sheet does not:
whether any 7.55 code opens it is answered below.

Evidence: assembly `ev_6994228c4b7ee0e0c51b113e6caf52202b77f538b70a8c1cea828339fbf10e0a`
(title handler), `ev_a0784c645e5640da271f0889e80c151752e68078226c81cc64984a83a7efa80a`
(nickname handler), sender `ev_1e483f3b8ac3842dc5144c263c091209ab43ecf5daa55733b3b55fe0783887d5`,
pump `ev_2f3361247351b2d408ebe2adf420643b4be490da331a34aa55cc3d26305d0d29`,
mounts `ev_e930f38a15f147cf43666033d9456e2257ee6117e842e17a8f734e7e88419508`,
batch `ev_cb3d20402f34bb31cb416c3ed6d6ce1ebaaff6ddfb42056609ed51643433606e`.
Version pin: `OTwo.exe` SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
`VA = file offset + 0x400000`.

### `0x2A200004` / `0x2A200005` — change title (`FUN_00459750`, file `0x59750`)

The dispatcher compares the pressed code at file `0x597cf` and `0x597db`.

**OK (`0x2A200004`)** reads the title edit through the object at `+0x28c`
(`FUN_00517fb0`, file `0x117fb0`) and runs four gates in this order:

1. file `0x5980d`/`0x5982e`: the draft is empty, or longer than the edit's own
   character cap at `+0xc8` — one notice, text VA `0x644f04`;
2. file `0x59870`: the draft equals the title staged at `+0x18c` (`strcmp`,
   `FUN_005f1f70`) — text VA `0x645ea8`;
3. file `0x598af`: the banned-word scan (`FUN_00402930`, file `0x402930`) hit
   — text VA `0x644f1c`;
4. file `0x59949`: every byte of the draft is a space — back to the first
   notice (`0x644f04`).

The accepted arm writes request `3000` (`MOV word ptr [..], 0xbb8`, file
`0x59972`), appends the draft with its terminator (`FUN_00555e30`, file
`0x155e30`), clears the edit (`FUN_00518000(0)`), queues the message on the
send object `0x76835c` (`FUN_00556270`, VA `0x556270`, file `0x156270`), posts the close
event `(100, 0)` through `FUN_00478c90` (VA `0x478c90`, file `0x78c90`) and finally calls
the parent virtual `+8` with `(0xf, [+0x10], 0, 0)`.

The message record is the exe's `CMsg`: a vtable, a pointer to the word `4`,
a pointer to the opcode word, a body pointer and a write cursor. The **opcode
is the word at `+8`** — the one `FUN_00556270` (VA `0x556270`, file `0x156270`)
reads as its queue key, dedupes against the set at `+0x4348` and hands to the
transport virtual `+0x24`. The word `4` at `+4` is written by both sheets and
by the nickname sender, and its role is not pinned (OPEN).

**CANCEL (`0x2A200005`, arm at file `0x59a26`)** posts the same close event
and the same parent call. It never reads the draft and posts no request.

The cap is not a constant: `+0xc8` is recomputed by `FUN_00517f00` (file
`0x117f00`) from the control's rectangle (`+0xa8`..`+0xb0`) divided by its
character advance (`+0xa0`), so its number depends on the staged `.bnd` rect
and the font. Our port takes it as an input and never invents it.

### `0x2E200004` / `0x2E200005` / `0x2E200006` — change nickname (`FUN_0045bd50`, file `0x5bd50`)

The dispatcher compares three codes at files `0x5bdcf`, `0x5bddb` and
`0x5bdeb`.

- `0x2E200004` is `IDC_BUTTON_SEARCHNICKNAME`, the messenger's search button,
  and carries the whole lookup.
- `0x2E200005` — the sheet's OK — **re-enters that same arm** through the
  object's control virtual (`+0x28`) with `0x2e200004` (files
  `0x5c225..0x5c23d`). It has no body of its own.
- `0x2E200006` — CANCEL — posts the close event and the parent call
  `(0xf, [+0x10], 0, 0)` (files `0x5c23f..0x5c281`).

The lookup gates, in order (files in brackets): the four forbidden bytes
`'`, `"`, space, `&` on the uppercased draft [`0x5be00`..`0x5bedd`]; the
character class — A-Z or 0-9, or a double-byte pair with lead `0xb0..=0xc8`
and trail `0xa1..=0xfe` [`0x5bf10`..`0x5c02d`]; empty or longer than the
edit's `+0xc8` cap [`0x5c062`]; equal to the staged nickname at `+0x188`
[`0x5c0a6`]; word list A [`0x5c0eb`, text `0x646228`]; word list B
[`0x5c127`, text `0x6461f4`]; an all-space draft [`0x5c163`]. Each gate
rewrites the sheet's **own label** (`FUN_0050f520` on the object at
`+0x38c`), it does not open a popup. The trailing all-space gate is
unreachable: the space byte is already refused by gate one.

The accepted arm queues request `0x13a8` (5032 `CheckName`) through
`FUN_0045c330` (file `0x5c330`), which copies the raw draft and sends it;
then it posts the close event. Unlike the title arm it does **not** clear the
edit and does **not** call the parent virtual.

Both word scans are substring tests, not equality: `FUN_005f1d0a` (VA `0x5f1d0a`, file
`0x1f1d0a`) is a wide `wcsstr`-shaped walk of the table entry inside the
draft, and the tables live in the shared object `0x762b40` (vector at `+8`..
`+0xc` for `FUN_00402930`, `+0x1c`..`+0x20` for `FUN_00402eb0`, stride
`0x1c`, entry string at `+4` with its reserve word at `+0x18`). The table
contents are data-side; no local copy ships.

### The mount: 5033 carries it, and 0xa has no emitter

The dialog pump `FUN_00476330` (file `0x76330`) reads a queued record's high
word as a message type and constructs one dialog per case; case `0xe` builds
`CDChangeNickName` (`FUN_0045b6e0`, file `0x5b6e0`, writer `FUN_0045b7e0`,
file `0x5b7e0`) and case `0xa` builds `CDChangeTitle` (`FUN_00459210`, file
`0x59210`, writer `FUN_00459310`, file `0x59310`).

- **Nickname**: Shop `FUN_0049d560` (file `0x9d560`) and MyRoom `FUN_004a54e0`
  (file `0xa54e0`) post type `0xe` in their `0x13a9` arm — the **5033**
  nickname-check answer — for the answer bytes `1` and `-99` (sign-extended),
  while answer `0` posts a type-`2` cell notice to `0x1460003d` / `0x15600023`.
  The record's text is the answer as a string (`"1"`, `"-99"`), which the
  writer parses with `_atol` to pick one of three opening captions
  (`0x6461a8`, `0x646168`, `0x646120`).
- **Title**: **no code in the image posts pump type `10`.** The queue has
  exactly two feeders, `FUN_00478c90` (VA `0x478c90`, file `0x78c90`) and
  `FUN_00478d50` (VA `0x478d50`, file `0x8d50`), and a sweep of every call site in the full decompiled
  corpus (11,103 functions, target SHA-256 as above) finds first arguments
  1, 2, 3, 4, 5, 6, 7, 8, 9, `0xb`, `0xc`, `0xd`, `0xe`, `0xf`, `0x10`,
  `0x11`, `0x12`, `0x13`, `0x14`, `0x15`, `0x16`, `0x17`, `0x18`, `0x19`,
  `0x1a`, `0x1b`, `100` and two forwarded values — and never `10`. The
  type-`10` case therefore exists in the pump and constructs a sheet nothing
  can open: **the change-title sheet is unreachable in 7.55**, and the
  Waiting master's type-`4` word is a different contradiction, kept OPEN in
  `docs/parked-dialog-mounts.md`.

### Port and guards (this lane)

- `crates/o2jam-shell/src/screens/sheet_controls/change_title.rs` — codes,
  request `3000`, parent event `0xf`, close event `(100, 0)`, the three
  notice text addresses, and the gate order. Guards
  `change_title_ok_posts_request_3000_then_closes_and_notifies_the_parent`,
  `change_title_refuses_an_empty_or_over_cap_draft_with_one_notice`,
  `change_title_gate_order_is_unchanged_then_banned_word_then_spaces`,
  `change_title_refuses_an_all_space_draft_with_the_empty_notice`,
  `change_title_cancel_closes_and_notifies_without_a_request`.
- `crates/o2jam-shell/src/screens/sheet_controls/change_nickname.rs` —
  the three codes, request `0x13a8`, the sheet state (draft prefilled with
  the staged nickname, label caption), the answer-word preludes, the CP949
  text of the five captions it paints, and `control_at`, which the shared
  dialog hit test cannot supply because this block frames its buttons with
  `Dialog_*` sprites. Guards
  `change_nickname_ok_forwards_to_the_search_arm_and_posts_request_5032`,
  `change_nickname_ok_refusals_keep_the_sheet_and_name_their_gate`,
  `change_nickname_cancel_closes_and_notifies_the_parent_without_a_request`,
  `change_nickname_preludes_are_keyed_by_the_answer_word`.
- `crates/o2jam-shell/src/screens/messenger_controls/nickname.rs` keeps the
  single home of the lookup gates and gains `notice_address` (one text
  address per gate) and the `0xc8` lead bound pin.
- Shell wiring: `ScreenGame::open_change_nickname_sheet`, the click arm at
  the head of `click_dispatch` (a mounted sheet owns input ahead of every
  state handler, like the exe's pump), the keyboard funnels
  (`push_lobby_char` / `delete_lobby_char`), the paint layer beside the
  one-OK sheets and in `paint_side`, `DialogHost::ChangeNickname`, and the
  `5032` outbox (`GameOutbox::pending_check_name` → `OnlineSession::flush_check_name`).
  Session side: `apply_payment_frame` decodes 5033 and mounts the sheet for
  answers `1` and `-99`, posting the availability notice for `0`; `5033`
  also joins the scene-agnostic `5016 | 5018` lobby arm so it lands in
  MyRoom.
- Guards at the shell seam:
  `the_mounted_nickname_sheet_refuses_its_own_prefilled_name` and
  `nickname_sheet_ok_queues_one_check_name_and_cancel_queues_none`.
- Tier 3,
  `tier3_live_change_nickname_sheet_ok_posts_5032_and_cancel_posts_nothing_from_boot`
  (`crates/recomp2jam/src/live_myroom_input_legs.rs`): boot → Room → staged
  MYROOM tab → a scripted 5033 answer `1` mounts the sheet (label rect
  re-inks) → OK on the prefilled draft is refused (label rewrites, no frame)
  → typing `peer` and OK closes the sheet and sends one `5032` whose body
  decodes to `CheckName { name: "peer" }` → a second answer `-99` remounts it
  and CANCEL closes it with nothing sent.

Mutation proofs, each run on a clean tree with `scripts/mutate.sh`, each an
assertion failure (never a compile error):

| mutation | guard that failed |
|---|---|
| `DBCS_LEAD_MAX` `0xc8` → `0xd8` | `korean_dbcs_pairs_pass_but_bad_or_truncated_pairs_fail` |
| title cap test `length > cap` → `length > cap + 1` | `change_title_refuses_an_empty_or_over_cap_draft_with_one_notice` |
| `REQUEST_ID` `3_000` → `3_001` | `change_title_ok_posts_request_3000_then_closes_and_notifies_the_parent` |
| `CANCEL_CODE` `0x2a200005` → `0x2a200006` | `change_title_cancel_closes_and_notifies_without_a_request` |
| `all(...)` → `any(...)` in the all-space gate | `change_title_refuses_an_all_space_draft_with_the_empty_notice` |
| swap the unchanged and banned-word gates | `change_title_gate_order_is_unchanged_then_banned_word_then_spaces` |
| `NOTICE_FORBIDDEN_CHARACTER` `0x6462cc` → `0x6462c0` | `change_nickname_ok_refusals_keep_the_sheet_and_name_their_gate` |
| drop the `5032` queue on accept | the tier-3 leg |
| CANCEL arm `=> self.change_nickname = None` → `=> {}` | the tier-3 leg |
| drop the edit prefill (`draft: String::new()`) | `the_mounted_nickname_sheet_refuses_its_own_prefilled_name` |

### OPEN (sharper steps than before)

- `0x2A200004` / `0x2A200005` are **SEAM, not LIVE, and cannot become LIVE by
  more code**: no emitter posts pump type `10`. A live leg needs evidence
  that some 7.55 path opens the sheet — a qualified frame with
  `DIALOG_CHANGETITLE` up, or a stopped-state read of the pump queue holding
  a type-`10` record. Until then the ported arm is a parked seam and the
  inventory says so.
- The sheet's edit cap (`+0xc8`) is a computed value, not a constant. Next
  evidence step: a stopped-state read of `[edit+0xc8]` with either sheet
  open, so the port can take the number the writer computed instead of
  `usize::MAX`.
- The staged `Dialog_ChangeNickName.bnd` rects are stored dialog-relative and
  the label/id rects sit far right of the frame once the dialog origin is
  added (label at `origin + (298, 259)`). Whether that is the exe's own
  layout or our ordinal pairing is not settled here: next evidence step is
  one qualified frame of the sheet.
- The nickname sheet's parent-notification word at `+0x10` has no pinned
  writer, so the port passes `0`; the CANCEL notification therefore carries
  zero.

## Seventh wave (room-scrollrange lane): the Room chat's writer, its page, and the track press

Same version pin. Both scenes turn out to share one chat list; the Room
strip's two lower faces move from `NONE` to `LIVE`. Fresh read batches:

| batch | functions read | evidence |
|---|---|---|
| N | `FUN_0048e990` (Room scene entry), `FUN_0048f090` (room poll loop) | `ev_c533a44256617ff3bc0e13dfc4e5e0efdfe64919e02235d1e4e0ebd0c61294c1` |
| O | `FUN_0048f360` (Room chat append), `FUN_0050f030` (range seed), `FUN_00511ce0` (list reset) | `ev_a3cd9a8e173444fdb94d08afe0ff936a027c82e07c8ed2a02a8759a1e0d118e6` |
| P | `FUN_00510730` (append one row), `FUN_00512080` (append a group) | `ev_087c881e66ebd650c363252230df1b7ffdc9d1d4ca303572c51939296a28f08f` |
| Q | `FUN_0050fcc0` (row store) | `ev_df1699b928149e7bf458f1102f9e0cf72763cefe04d4a4f8269e0da7e4ea8436` |
| R | `FUN_0050f990` (paint the rows), `FUN_00513190` | `ev_6bf35d16afd77f8f8d879e77ecbaeadb81daadc2741f30e7e741e1527db01131` |
| S | `FUN_00460480`, `FUN_00511da0` (group ctor and copy ctor) | `ev_bc1a365abfc35b5d778512cb0566b83ba13ea4ea97ebd0b625fb14b850dd8b2d` |
| T | `FUN_00462440` (field-wise copy), `FUN_00408810` | `ev_59d11e4c966c47147b536c58933939b0ef1f435d4a1a7a2b9433d972d977a1fb` |
| U | `FUN_00490690`/`FUN_004906f0` (the two notify arms, re-read) | `ev_32be928180795cee81f96581631bdcc701ea38c1d12aa8c9375b9f91dea133ea` |
| V | byte sweep of the visible-rows word `+0x6a4c` over `.text` | `ev_b2530ba195c10aaeea73028dd05961a39e3f362434c23ab0152710f5db2c2892` |

Shipped-data reads (no exe bytes; `o2jam-dump rect` against
`Interface1.opi` sha256
`d66541198965d622ff0177b306d916885ae4d64ae07b2c2264fcbdd850d50584`):

| control | block | rect | authored value |
|---|---|---|---|
| `IDC_SCROLL_SROOM_CHAT` `0x13021016` | `STATE_ROOM` | 20x127 at (591,428) | `"O2_SBS_VERT 7 100"` (file `0x46fe93a`) |
| `IDC_LIST_SROOM_CHAT` `0x13800014` | `STATE_ROOM` | 412x119 at (171,432) | — |
| `IDC_BUTTON_SROOM_SCROLLUP` `0x13200017` | `STATE_ROOM` | 18x18 at (1,1) | — |
| `IDC_BUTTON_SROOM_SCROLLDOWN` `0x13200018` | `STATE_ROOM` | 18x18 at (1,108) | — |
| `IDC_BUTTON_SROOM_SCROLLBAR` `0x13200019` | `STATE_ROOM` | 18x18 at (1,19) | — |
| `IDC_BUTTON_SROOM_SCROLLRANGE` `0x1320001A` | `STATE_ROOM` | 18x89 at (1,19) | — |

### The Room chat has no writer of its own: both scenes call `FUN_00510730`

`FUN_0048f090` (VA `0x48f090`, file `0x8f090`, batch N) drains the room
poll queue and hands every message to `FUN_0048f360` with a colour word
(`0xdedede` for a peer line, `0x129fc9` for a system line, `0x71e6` for an
admin line, `0xffc800` and `0xffff` for the two notice kinds; the peer and
admin words match `docs/channel-fill.md`).

`FUN_0048f360` (VA `0x48f360`, file `0x8f360`, batch O) does exactly two
things: it looks up control `0x13800014`, and when that lookup hits it
calls **`FUN_00510730`** — the same append routine `State_Waiting` uses
(`docs/parity/waiting-interaction-statics.md` § ninth wave). So the
"Room analogue of `FUN_00510730`" the fourth wave left OPEN does not
exist: the third wave's list reset and the fourth wave's notify arms
already share one class with Waiting, and the append shares it too.
Everything that `FUN_00510730` does therefore holds for the Room list
unchanged:

- the message word and the row text live in 100-slot rings indexed by the
  row count modulo 100;
- the row counter at group `+0x6a44` rises by one per appended row, and so
  does the second counter at `+0x6a54`;
- while the control's range `+0xbc` is below 100 the append seeds it with
  `range + 1` through `FUN_0050f030`, which also recomputes the
  pixels-per-row double `+0xc8` and repositions the thumb to the word the
  call carries (`+0xb8`);
- past 100 rows the append instead nudges the offset by one row and then
  pins `rows - offset` to exactly 100, which is the same ring bound the
  store floor `-0x66` expresses from the other side.

### The Room entry seeds the same zero range, and links the same pair

`FUN_0048e990` (VA `0x48e990`, file `0x8e990`, batch N) is the Room scene
entry. After the shared base entry it looks up `0x13021016` and, when that
hits, calls `FUN_0050f030(0, 0)`; then it looks up `0x13800014` and, when
that hits, resets the list through `FUN_00511ce0(0)` and stores the scroll
control's address in the list's `+0x1a8` word. That is the Waiting entry's
own pair, code for code (`FUN_004ba6c0` seeds `FUN_0050f030(0,0)` and
links `+0x1a8`).

`FUN_0050f030` (VA `0x50f030`, file `0x10f030`, batch O) takes the range
and the thumb pixel. It stores the range at `+0xbc`, computes the
pixels-per-row double as `(track length - thumb length) / (range - page)`
when the page is below the range and zero otherwise, then repositions the
thumb and repaints. The vertical branch reads the thumb length from
`+0x9c`/`+0xa4` and the track length from `+0xac`/`+0xb4`, the two rects
the child arrange copied there.

So for the Room chat, with the shipped numbers:

> page = 7 (authored), range = rows (capped at 100), travel = 89 - 18 = 71,
> and the scale at `+0xc8` is `71 / (rows - 7)` pixels per row.

An arrow press spends `trunc(scale)` rows, exactly as the ninth wave
pinned for Waiting:

| rows | scale `71 / (rows - 7)` | rows per arrow press |
|---:|---:|---:|
| 7 or fewer | 0 (range not above page) | 0 |
| 8 | 71 | 71, clamped to the last page |
| 12 | 14.2 | 14 |
| 20 | 5.46 | 5 |
| 78 | 1.0 | 1 |
| 79 or more | below 1 | 0 |

The old Room arm stepped one row because the port had no scale; the
chapter below is why the step only became reachable once the viewport
model was corrected.

### The visible-rows word, and the one static contradiction it carries

The group's visible word `+0x6a4c` bounds the paint loop
(`FUN_0050f990`, VA `0x50f990`, file `0x10f990`, batch R: it inks rows
from `offset % 100` while `start + visible > row`), bounds the store's
ceiling (`FUN_0050fcc0`: `field > rows - visible` is clamped to
`rows - visible`), and sets the append's follow threshold
(`(rows - visible) - 2 < offset`).

The reset `FUN_00511ce0` (VA `0x511ce0`, file `0x111ce0`, batch O)
divides the list's own rect — top `+0x40`, bottom `+0x48` — by `0x11` and
hands that count to the ring reset, and the byte sweep (batch V) finds
only 11 accesses to the word anywhere in `.text`: two inside the copy
constructor `FUN_00460480`, two in `FUN_00462440`, one read in the paint,
two reads in the store, three reads in the append, and the zero store in
the group constructor `FUN_00511da0`. **No instruction stores a computed
value there**, so the reset's count reaches the group through the copied
temporary and cannot be traced field by field with the code we have.

The shipped numbers settle it without that trace: `119 / 17 = 7` for the
Room list and `98 / 17 = 5` for the Waiting list, and both equal the
page each scroll control authors (7 and 5). Our port reads the same 7 and
5 from the list heights — the Room constant was `6`, a paint-seam
literal, and is corrected here to 7; the Room painter already derived its
own seven rows from the same rect, so the store and the paint agree now.

### The store offset is the first visible row, and our field was its mirror

The fourth wave left the track press OPEN because "the parent delta is in
thumb pixels while our port keeps a row index". The gate is not a row
height; it is a sign.

`FUN_0050fcc0` adds the notify delta to `+0x6a48`, then clamps it three
ways: to `rows - visible` from above, to `rows - 0x66` from below, and to
zero; finally it lifts the offset to `rows - range` (the control's own
range word) and re-derives the thumb as `range - (rows - offset)` without
a notify. Together with the append's follow branch and the paint's
`offset % 100` start, that fixes the meaning: **`+0x6a48` is the index of
the first visible row**, `0` is the oldest row the ring still holds, and
the following state is `rows - visible`. A twelve-row chat therefore sits
on offset 7 from the moment the eighth line arrives.

Our viewport fields count the other way (`top` = rows hidden below the
newest line, the unit both painters index with), yet both gestures fed
them straight into the offset arithmetic — the arrows through
`chat_scroll_top` and the track through `ChatScrollTrack::thumb_for_top`.
The result was a mirrored list: the down arrow walked back into the
history and the up arrow could not move, and a track press measured its
delta from a thumb that sat at the top of the track while the exe's sat
at the bottom.

Both screens now convert at the boundary
(`chat_offset_from_hidden` / `chat_hidden_from_offset` in
`crates/o2jam-shell/src/screens/lobby_controls.rs`), so the exe's
arithmetic stays in the exe's unit and the painters keep theirs:

- a twelve-row Room chat opens on offset 5 (hidden 0);
- the down arrow holds, the up arrow steps 14 rows back to the oldest;
- the track top reaches the oldest row, and a pixel above the track
  bottom returns the newest window.

Two further facts stay pinned but **unported**, and both are named in
OPEN below: after its `rows - 0x66` floor the store also lifts the offset
to `rows - range`, which is the tighter bound once the range saturates at
100 (so the ring bound is really `rows - 100`), and the append's follow
branch (`(rows - visible) - 2 < offset`) is not modelled — our field stays
`N` rows behind the newest line, so a reader who scrolled back keeps
trailing the log instead of freezing where the exe freezes.

### The two notify arms are identical apart from their word

Re-read (batch U) rather than trusting the earlier paraphrase:
`FUN_00490690` fires on notify `0x13` and `FUN_004906f0` on notify
`0x14`; both require parent `0x13021016` and the list lookup
`0x13800014`, then pass **the caller's delta** to `FUN_0050fcc0`. Neither
arm adds a constant, so the direction lives entirely in the sign the
control sends. `0x13` carries the positive step (bottom arrow, slot
`+0x88`) and `0x14` the negative one (top arrow, `+0x78`), the ninth
wave's reading.

This contradicts the sentence at the head of this file that called `0x13`
"up" and `0x14` "down". That naming came from the third wave, which never
compared the two arms' literals with the step signs; the arms are
symmetric, so nothing in them supports it. The ninth wave's slot table is
the oracle here: `0x13` is **down**, `0x14` is **up**, which is what our
constants already say (`CHAT_SCROLL_UP_NOTIFY = 0x14`).

### Port and guards (this lane)

Port (`crates/o2jam-shell/src/screens/lobby_controls.rs`):

- `ChatScrollFaces` with `ROOM` and `WAITING` constants: parent, list,
  thumb, track and visible rows per scene, so no code in the shell names
  a scroll code as a literal.
- `ROOM_CHAT_THUMB_CODE` (`0x13200019`), `ROOM_CHAT_TRACK_CODE`
  (`0x1320001A`), and `ROOM_CHAT_VISIBLE_ROWS = 7`.
- `chat_hidden_from_offset` / `chat_offset_from_hidden`.

Port (`crates/o2jam-shell/src/screens/game/mod.rs`):

- `chat_scroll_track(screen, rows)` replaces the Waiting-only builder: the
  spec comes from the parent's staged parameter string, the travel from
  the staged track and thumb lengths.
- `press_chat_track(screen, y)` replaces `press_waiting_chat_track`; it is
  the control's press pump plus motion tick, in the store's unit.
- `press_chat_scroll` loses the Room one-row special case and reads its
  faces from `ChatScrollFaces`.
- `RoomControlAction::ChatScrollTrack`, routed from `0x1320001A` and
  `0x13200019` (track first, the order the pump tests them).

Guards:

| guard | file | mutation run (assertion, not a compile error) |
|---|---|---|
| `scroll_spec_parses_the_room_chat_parameter_string` | `lobby_controls.rs` | swap the two field reads -> `left: 100`, `right: 7` |
| `chat_visible_rows_match_the_staged_list_heights` | `lobby_controls.rs` | `ROOM_CHAT_VISIBLE_ROWS = 6` -> `left: 7`, `right: 6` |
| `chat_hidden_and_offset_are_inverses_over_the_store_window` | `lobby_controls.rs` | `chat_offset_from_hidden` returns `hidden` -> `left: 0`, `right: 13` |
| `room_chat_track_press_maps_pixels_to_rows` | `game/mod.rs` | ignore the press pixel (`track_press_rows(0, offset)`) -> `left: 13`, `right: 9` |
| `room_chat_arrow_press_steps_the_staged_list_viewport` | `game/mod.rs` | step one row instead of `line_step()` -> `left: 1`, `right: 5`; drop the hidden-to-offset conversion -> `left: 13`, `right: 5` |
| `tier1_waiting_chat_scroll_arrows_move_the_painted_rows` | `game/mod.rs` | swap the two arrow codes -> `left: 3`, `right: 0` |
| `tier3_live_room_chat_scroll_click_moves_the_staged_list_from_boot` | `live_room_input_legs.rs` | (tier 3, real archives) |
| `tier3_live_room_chat_scroll_track_press_maps_pixels_to_rows_from_boot` | `live_room_input_legs.rs` | (tier 3, real archives) |

A note on what each guard can and cannot catch, because a track press is
an **absolute** thumb set: with `range == rows` the target pixel decides
the new offset on its own, so the hidden/offset mirror cancels out of a
track press and only the arrow guards can pin the conversion. The track
guards pin the pixel-to-row mapping, the clamp at the thumb limit and the
paint move.

### OPEN

- **The append's follow branch above the history cap.** The branch is
  ported for the reachable range (eighth wave below), but with 79 to 99
  rows the range branch's step is `trunc(pixels per row)` pixels: the
  `+0xc8` double falls below one pixel, `FUN_0050ec20` adds nothing, the
  parent receives no notify (its zero delta has no sign arm) and the
  offset stays put — there the exe stops following. From 100 rows on the
  ring branch increments the offset in place and follows again. The
  history bound now holds the exe's 100-row ring
  (`MAX_MAIN_ROOM_CHAT_ROWS = 100`), so the 79-99 row zero-step is
  reachable and not yet modelled in `chat_offset_after_append`; next
  evidence step: replay a 79-plus-row list and model the zero-pixel step.
  The ring branch (`range >= 100`, the `rows - 100` pin, the
  `FUN_0050efe0` thumb lift) stays OPEN below.
- **The Waiting list runs the same append but keeps the Room model.**
  `FUN_00510730` serves both lists with the same band; the port wires
  only `ChatScrollFaces::ROOM` because the Waiting variant (visible `5`)
  is #1229. Until that lands a Waiting reader who scrolled back still
  trails the log.
- **The strip's faces are staged template-local.** `(1,19)-(19,108)` is
  the composite's own frame; the absolute screen position of the strip is
  still a geometry-audit row, and every leg clicks the staged frame. The
  `SET`-expanded thumb does carry the composite offset (`592,447`) while
  the sprite-less track keeps the template-local rect; the ninth wave
  below reads that split for both the paint and the press.
- **The thumb's painted position** is ported in the ninth wave below: the
  store's lift plus the control's `trunc(pixel * +0xc8)` travel, painted
  through the sheet's own thumb body.
- **The ring above 100 rows** is still unexercised by any capture; the
  store's `rows - range` lift is ported (ninth wave) but no reachable
  state has 100 rows, and the list paint's `offset % 100` ring start is
  identity below that bound.

## Eighth wave (room-append-follow lane): the append's follow band

Same version pin. Fresh reads of the append, the clamp and the three
helpers its follow branch calls:

| batch | functions read | evidence |
|---|---|---|
| W | `FUN_00510730` (append), `FUN_0050fcc0` (row store), pseudocode | `ev_4242c52d6b9b1499fbb8056cb44b985134251f7f4bbdbc1c66050d6f4682a977` |
| X | `FUN_00510730` assembly (the band compare and the increment order) | `ev_3b653e56d70b994a5eed699e8a6d8dc2e24562e9c75ac36fc481a9318442ec8f` |
| Y | `FUN_0050ebf0` (line step), `FUN_0050ec20` (thumb move + notify), `FUN_0050ee50` (notify), `FUN_0050efe0` (thumb lift) | `ev_fcc655b09c0bb7a7cc292e552eb37821149dfbd6b60b49325b141539519aa381` |
| Z | `FUN_005f7260` (double to integer, truncation) | `ev_ecfc0bab134a8ddfa453a2dba5ae543457a4cfb4f910a6fd61abae77dd223f2a` |

### What the append does to the offset, in order

`FUN_00510730` (VA `0x510730`, file `0x110730`) is entered with the row
text and the message word. It looks up the group (ring base `+0x19c`,
end `+0x1a0`, stride `0x6a5c`, index word `+0x1ac`), writes the word and
the text into the 100-slot rings at `rows % 100`, then **counts the row**:
`+0x6a44` and `+0x6a54` each rise by one before anything else looks at
them (increments at `0x510b3c`-`0x510b45` and `0x510bc1`-`0x510bd2`).
Only then does it read the scroll control word `+0x1a8`:

- **no control** — return, nothing else happens;
- **range `+0xbc` below `100`** — seed the range to `range + 1` through
  `FUN_0050f030`, which also re-derives the pixels-per-row double `+0xc8`
  from the new range and the staged lengths, then run the band test;
- **range at `100`** — run the band test, and on the freeze side pin the
  offset to `rows - 100` and lift the thumb through `FUN_0050efe0`.

### The band test, and why only the tail follows

The test, in the store's own unit, is
`(rows - visible) - 2 < offset` (the `-2` is the `SUB ECX, 0x2` at
`0x510d9e` in the ring branch and at `0x511719` in the range branch;
the compare follows at `0x510da4`/`0x511722`). When it holds the append
steps the offset one row: the range branch calls `FUN_0050ebf0(1)` —
`FUN_0050ec20(1.0 * +0xc8)` — which adds `trunc(pixels per row)` pixels
to the thumb, clamps it to `[0, range - page]`, and notifies the parent
with the pixel delta (`0x13` positive), and the room arm hands that
delta to `FUN_0050fcc0`, whose ceiling `rows - visible` lands the offset
on the newest window on top of the one-row thumb delta. The ring branch
needs no control round trip: it adds one to the offset in place
(`0x510e49`).

Because the row is counted **before** the test, the reachable state that
passes it is only the old bottom: with `rows` already the grown count, an
offset of `rows - 1 - visible` (the old ceiling) satisfies the test, and
one row further back (`rows - 2 - visible`) does not. In our hidden-row
unit that means: a reader pinned to the tail keeps following (hidden
stays `0`), and a reader one row back freezes — the first visible row
stays put, so one more row ends up hidden below the window. The seventh
wave's "within two rows of the bottom" was loose at the edge; the exact
statement is this one.

### Port and guards (this lane)

Port (`crates/o2jam-shell/src/screens/lobby_controls.rs`):

- `CHAT_FOLLOW_BAND_ROWS` (`2`, the `-2`);
- `chat_offset_after_append(offset, rows, visible)` — the append's step on
  the store offset, clamped through the existing store clamp
  `chat_scroll_offset`. The `rows` argument already counts the new row.

Port (`crates/o2jam-shell/src/screens/game/mod.rs`):

- `follow_chat_tail(screen)` runs the branch. Our field counts rows hidden
  below the newest line, which follows the list length by construction, so
  the offset is converted against the list as it stood **before** the row
  (`rows - 1`), stepped against the list as it stands now, and converted
  back through `chat_hidden_from_offset`;
- `after_lobby_row(chat, staged)` calls it for `LobbyChat::Room` from
  `push_lobby_user_message`, `push_lobby_admin_message`,
  `push_lobby_whisper`, `push_lobby_announcement`,
  `push_lobby_rank_notification` and `push_send_whisper_response`. Every
  one of those append arms reports whether it staged a row. The rank arm
  declines an invalid rank. The announcement arm is unconditional: fresh
  REA shows `FUN_0048f360` only checks control `0x13800014` and calls
  `FUN_00510730` (`0x510730`), and `0x510730` has no empty-string check
  (`ev_a49826d4`); an empty 2016 notice appends a row and moves the window.
  The old `room_chat_declined_append_leaves_the_viewport_alone` guard was
  retired after that contradiction.

Guards:

| guard | file | mutation run (assertion, not a compile error) |
|---|---|---|
| `chat_append_follow_band_is_two_rows_below_the_ceiling` | `lobby_controls.rs` | `CHAT_FOLLOW_BAND_ROWS = 3` -> `left: 3`, `right: 2` |
| `chat_append_steps_the_store_offset_only_inside_the_follow_band` | `lobby_controls.rs` | `CHAT_FOLLOW_BAND_ROWS = 3` -> `left: 5`, `right: 4`; `= 1` -> `left: 5`, `right: 6`; drop the store clamp -> `left: 7`, `right: 6` |
| `chat_append_keeps_the_offset_of_a_page_that_fills_the_list` | `lobby_controls.rs` | (pins the zero-step page) |
| `chat_append_freezes_the_window_outside_the_band_and_follows_at_the_tail` | `lobby_controls.rs` | (hidden-row unit: `2 -> 3` frozen, `0 -> 0` followed) |
| `room_chat_empty_announcement_appends_and_follows_the_tail` | `game/mod.rs` | replacement guard for the retired declined-append row; fresh REA `ev_a49826d4` shows no empty-string check; asserts the empty notice appends and follows the tail (mutation run not re-run this round) |
| `room_chat_append_follows_the_tail_only_inside_the_band` | `game/mod.rs` | drop `after_lobby_row` from `push_lobby_user_message` -> `left: 1`, `right: 2`; convert against the grown list -> `left: 0`, `right: 2` |
| `tier3_live_room_chat_append_follows_the_tail_only_inside_the_band_from_boot` | `live_room_input_legs.rs` | `CHAT_FOLLOW_BAND_ROWS = 3` -> `left: 1`, `right: 2`; drop `after_lobby_row` from `push_lobby_user_message` -> `left: 1`, `right: 2` |

The live leg sends its line from the Room chat edit, so the gateway's
2013 echo is what appends the row; the leg never stages the row itself.

## Ninth wave (room-thumb lane): the store's lift and the painted thumb

Same version pin. Fresh reads of the clamp's tail, the two setters it calls
and the paint/layout arm that spends the lift:

| batch | functions read | evidence |
|---|---|---|
| A2 | `FUN_0050fcc0` (row store, complete), `FUN_0050f990` (paint the rows, complete), `FUN_0050efe0` (thumb lift) | `ev_e5315bfabefc02c4b089467b96df7a9a7f1d34e61c8a3adbda98ab5b94729fb4` |
| B2 | `FUN_0050edb0` (absolute set), `FUN_0050ec20` (relative set), `FUN_0050ebf0` (line step) | `ev_b104981cdd13f218677640807fb6e0fb48005d6cec140d99b708a2aa7e5d0ed6` |
| C2 | `FUN_0050ee50` (apply, lay the thumb rect, notify) — complete, plus its full assembly | `ev_cabe426b0f7fe5e3499d4f7040df63eca6db12991d3f1d91c1552c305526529b`, `ev_18b8c6b7fcf832e1e079afa6f5e3a32c1b5bf60813b98b4084cdd6d62d1521e6` |

### The store's tail, in the order the exe runs it

`FUN_0050fcc0` (VA `0x50fcc0`, file `0x10fcc0`) adds the notify delta to
the first-visible-row word `+0x6a48` and then clamps it four ways before it
leaves the function:

1. **ceiling** — while `rows - visible <= offset` the word becomes
   `rows - visible` (`+0x6a44` minus `+0x6a4c`);
2. **ring floor** — while `offset <= rows - 0x66` it becomes
   `rows - 0x66`, the oldest row the 100-slot ring still holds;
3. **zero floor** — a negative word becomes `0`;
4. **lift** — it reads the scroll control's range word (`+0x1a8` → `+0xbc`)
   and, while `range < rows - offset`, pins the word to `rows - range`.
   The lift value `range - (rows - offset)` is then handed to
   `FUN_0050efe0` with the notify word off.

Steps 1-4 are the ones the port already spent through
`chat_scroll_offset`; the lift value itself was pinned but never painted.

### The lift ends in a thumb rect, not a number

`FUN_0050efe0` (VA `0x50efe0`, file `0x10efe0`) clamps its argument to
`[0, range]` and calls `FUN_0050edb0` (VA `0x50edb0`, file `0x10edb0`),
which stores the word at the control's thumb field `+0xb8`, clamps it again
to `[0, range - page]` (the page is `+0xc0`) and floors it at zero. Both
setters then call `FUN_0050ee50` (VA `0x50ee50`, file `0x10ee50`). Because
`range - page <= range`, the second clamp is the binding one, so one clamp
to the thumb limit models both.

`FUN_0050ee50` does two things. It **lays the thumb rect out**: the track
pair's origin (`+0xa8`, `+0xac` — the same rect the press pump bounds the
cursor with) becomes the rect origin, and on the scrolling axis the
vertical style flag (`+0x64 == 1`) replaces that origin with
`trunc(origin + thumb * +0xc8)`; the rect size stays the one the sheet
arranged at `+0x98`..`+0xa4`. It then binds the new rect to the control's
frame word (`FUN_005487b0`, the `+0x238 & 0xfff` selector) and only
afterwards, when the notify word is set, calls the parent with kind `0xd`
and notify `0x13` for a positive delta or kind `0xe` and notify `0x14` for
a negative one. The store's arm passes the notify word as zero, so a store
clamp moves the thumb and tells nobody — the delta it just applied came
from the parent in the first place.

The painted travel is therefore `trunc(pixel * (travel / (range - page)))`
where the pixel is the lift, the travel is the track length minus the
thumb length, and the truncation is `FUN_005f7260` (toward zero). With the
shipped Room numbers — page `7`, track `89` px, thumb `18` px — the scale
is `71 / (rows - 7)` and the tail (`offset = rows - 7`, lift `rows - 7`)
paints on `71`: the thumb's bottom edge meets the track's.

### The row paint's ring start

The list's own paint arm (`FUN_0050f990`, VA `0x50f990`, file `0x10f990`)
starts its row loop at `offset % 100` and inks at most `visible` rows from
there, stepping the pen `0x11` px per row that exists. That `% 100` is the
ring, not a thumb offset: it is the only place the paint reads
`+0x6a48`, and it agrees with the store because the ring holds the rows
`offset .. offset + 100`. Our painter indexes the same first-visible row
from the hidden-row conversion. The shell history keeps the newest 100
rows (the exe ring capacity), so the ring start is identity over that
window; absolute row numbering above 100 rows stays OPEN with the ring.

### What our staging hands the arithmetic

Probed against the shipped sheet (`Interface1.opi`, `state_state(Room)`):

| control | staged id, sprite | rect | role |
|---|---|---|---|
| `0x13021016` | `IDC_SCROLL_SROOM_CHAT`, `"O2_SBS_VERT 7 100"` | `(591,428)` `20x127` | single |
| `0x13800014` | `IDC_LIST_SROOM_CHAT` | `(171,432)` `412x119` | single |
| `0x1320001A` | `IDC_BUTTON_SROOM_SCROLLRANGE`, no sprite | `(1,19)` `18x89` | `SET` clone |
| `0x13200019` | `IDC_BUTTON_SROOM_SCROLLBAR`, `Room_Scroll_Bar.ojs` | `(1,19)` `18x18` | `SET` clone |

Both children are authored on the composite's own `(1,19)`, and the exe
writes the composite origin into every `SET` child (`docs/ui-loader.md`
step 8, write-back helper `0x5487B0`, ev_3a869bb7…). Staging did that for
the sprite-bearing thumb only, so the ninth wave took the thumb's own
staged origin as the layout origin and a track press still measured the
cursor from the template-local track rect — the geometry-audit OPEN.

The tenth wave (#1228) closed it: `staging::stage_chat_strip_faces` writes
the parsed composite origin into both faces, so the staged table is now
`(592,447)` `18x18` thumb and `(592,447)` `18x89` track (plus the arrows
`(592,429)` / `(592,536)`), and the paint, the press origin and the hit
test all read that one rect. **What moved:** a track press used to measure
`cursorY - 19` and now measures `cursorY - 447`; the same for Waiting
(`496,469`). That is the fix, not a regression — before it a press on the
visible strip was off by the composite offset.

### Port and guards (this lane)

Port (`crates/o2jam-shell/src/screens/lobby_controls.rs`):

- `ChatScrollTrack::painted_thumb_travel(offset)` — the lift times the
  `+0xc8` double, truncated;
- `ChatScrollTrack::thumb_for_top` keeps the lift itself, now documented
  with its two setters and spent by the painter.

Port (`crates/o2jam-shell/src/screens/game/mod.rs`):

- `StagedChatStrip` — the unit chain plus the staged track and thumb rects
  and the authored style;
- `StagedChatStrip::painted_thumb_rect(offset)` — the thumb origin plus the
  travel on the scrolling axis;
- `ScreenGame::chat_thumb_rect(screen)` — the painted rect of one scene's
  thumb (the model is parameterized, so #1229 only has to paint it).

Port (`crates/o2jam-shell/src/screens/paint/room.rs`):

- `RoomHover` bundles the pointer state so the painter keeps seven
  arguments;
- `paint_room_scene_with_selection` takes the thumb's painted rect, keeps
  the staged face out of the rest paint (`thumb_is_control_positioned`)
  and paints the body there through `paint_room_chat_thumb`.

Guards:

| guard | file | mutation run (assertion, not a compile error) |
|---|---|---|
| `chat_store_lift_pins_the_thumb_pixel_of_a_row_offset` | `lobby_controls.rs` | `self.range() - (self.rows - top)` -> `self.range() - top` -> `left: 5`, `right: 3` ("one row back is one pixel up") |
| `chat_thumb_paints_the_truncated_row_travel` | `lobby_controls.rs` | `.trunc()` -> `.round()` -> `left: 57`, `right: 56` ("trunc(4 * 14.2 = 56.8)") |
| `tier1_room_chat_thumb_paints_at_the_store_lift` | `game/mod.rs` | drop the travel (`self.thumb_rect.y`) -> `left: Some(Rect { x: 300, y: 409, .. })`, `right: Some(Rect { x: 300, y: 480, .. })`; stop skipping the staged face (`false && …`) -> ink `Some((409, 36))` vs `Some((480, 18))` |
| `chat_thumb_lays_out_from_the_track_pair_not_the_thumb_face` | `game/mod.rs` | lay out from the thumb face (`self.thumb_rect.y.saturating_add(travel)`) -> `left: Some(Rect { x: 100, y: 331, .. })`, `right: Some(Rect { x: 100, y: 271, .. })` |
| `chat_strip_faces_stage_at_their_composite_origin` | `staging/tests.rs` | drop the write-back (`rect: template.rect`) -> `left: Rect { x: 1, y: 19, w: 18, h: 89 }`, `right: Rect { x: 592, y: 447, w: 18, h: 89 }` |
| `room_chat_thumb_lifts_from_the_staged_sheet` | `tests/real_art.rs` | (archive-gated: pins `(592,447)` empty and `(592,518)` at twelve rows) |

The paint leg drives the boot paint chain (`GameLoop::paint` ->
`ScreenGame::paint_at` -> `paint_room` -> `chat_thumb_rect` ->
`paint_room_chat_thumb`), so the seam covers the whole path; the real-art
leg is the regression net for the staged geometry.

### OPEN

- **The thumb body's frame index.** `FUN_0050ee50` binds the rect to
  `(... + 0x238) & 0xfff`; no read yet maps that word to a record index, so
  the port paints record 0 in every state. Next evidence step: a
  stopped-state read of the parent's `+0x54`/`+0xc` chain while a chat has
  scrolled, or a capture comparing the thumb's records.
- **The track's template-local rect** — CLOSED by the tenth wave (#1228):
  both faces now carry the composite origin (`592,447`), so the press
  origin and the painted thumb are one rect (`docs/geometry-audit.md`
  chat strip row).
- **The Waiting strip keeps the staged face.** The model and
  `chat_thumb_rect` are parameterized for it, but no Waiting painter
  passes the rect yet (#1229).

