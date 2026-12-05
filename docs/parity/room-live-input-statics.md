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
`0x13200019`/`0x1320001a` stay `DEAD`: no arm reads their codes, the
track/thumb arms among the remaining vtable slots (`0x489ee0`, `0x490950`,
`0x4905b0`, `0x490660`, `0x490680`, `0x48f3a0`, `0x491190`) are only
partly read here (slot 2's tooltips and slot 5's keys), and our client has
no drag capture on the room strip. Next evidence step: read the remaining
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
