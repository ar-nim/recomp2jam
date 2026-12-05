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

The arm starts at VA `0x48fdd7` / file `0x8fdd7` in `FUN_0048fd20` (same instruction evidence as above). It first calls `FUN_00556680(0)` and only continues when that gate returns zero — the same no-modal gate that guards BACK, QUICKJOIN and the side chrome. It computes the room-record count by dividing `DAT_00779530 - DAT_0077952c` by the record stride `0x1b4`. It then walks records at `DAT_0077952c + 0x15c + index*0x1b4`, reading the flag bit `8` and a second mask from `DAT_00680724`.

With no matching record, it calls the information-sheet helper `FUN_00478c90(1, 0, <literal at VA 0x647e58 / file 0x247e58>, 0)`: the create sheet mounts locally and no opcode is posted. With a matching record, it plays sound `(1, 0)` and calls the same helper with `(4, 7, 0, 0)` — a local refusal notice, still no wire frame. Neither branch reads the typed title; the title belongs to the dialog's OK arm, already pinned elsewhere. The literal's decoded caption is not needed to settle this behaviour and stays OPEN.

Port: the staged CREATE rect opens the create-room dialog when no modal owns input and the staged dialog art exists; no wire frame is queued on the open press.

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
`100`. The `8` branch (a 7-key room context) gates on the key byte
`+0x20d == 2`: a web level word `0x77cd20` below `4` formats a refusal
caption and posts the information sheet (type `1`) after the close event;
otherwise the same validator runs and the same 2004 body is built. Both
branches post exactly one 2004 and then close the sheet, so a player's OK
produces one create request and the board returns before any answer.

The validator's refusals are visible in the same read: an untouched mode or
key word keeps the body from being built at all, which is why the leg below
presses both pairs before its OK press.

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

Skipped as `DEAD` in the inventory (no exe handler to port): `0x13000000` `IDC_STATE_ROOM`; `0x13200017`..`0x1320001A` `SCROLLUP`/`SCROLLDOWN`/`SCROLLBAR`/`SCROLLRANGE`; `0x13200038` `IDC_BUTTON_SROOM_MYCAPSULE`; `0x24300008`/`0x24300009` DCROOM title/password edits; `0x2A300003` CHANGETITLE edit; `0x2E300002` CHANGENICKNAME edit. A DEAD row has no decompiled arm and therefore no static spec or live guard; `0x85200003` `IDC_BUTTON_CONFERENCE_CLOSE` stays `OPEN · ELSEWHERE`, outside the Room board.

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
