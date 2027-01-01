# Room enum consumers (7.55 static map)

Version pinned to 7.55 (`AngelO2Jam.exe` 5,029,888 B, sha256
`83a04541…72c823b`). Static analysis only over the local install-root
copy, read-only. VA = file offset + `0x400000`. Behavior described in
own words with file offsets plus local-static record ids (sha256 of the
record tag, truncated to 32 hex). Tools: `python3` byte scans plus
Capstone disassembly; no disassembly is reproduced.

## Room row table (client-side)

The 2003 `RoomList` handler (func file `0x15b780`) parses each row into
a 0xb4-byte record at `0x76fc9c + index * 0xb4` (count at `0x76fc98`).
Field map from the parse order, which matches the wire order in
`crates/o2jam-net/src/rooms.rs` (`ev_d9f9a8b4379d052778fad598817f60ba`,
observed):

| Row offset | Wire field | Writer site (file) |
|---|---|---|
| `+0x00` i32 | number | `0x15b7a7` (2003 row parser) |
| `+0x04` u8 | state | `0x15b7ba` (2003 row parser); `0x15c631` (2020 `RoomStateChanged` handler writes 1 byte to row `+0x04`) |
| `+0x05` 128 B | title | `0x15b7d2` (`0x555ea0` string read) |
| `+0x85` u8 | has_password | `0x15b7e3` |
| `+0x86` u16 | music_id (low 12 bits kept, high nibble shifted, stored i32 at `+0x88`) | `0x15b7f7` |
| `+0x8c`..`+0x93` u8 ×8 | difficulty, key_mode, game_mode, speed, capacity, user_count, min_level, max_level | `0x15b81c`..`0x15b8b5` (eight sequential 1-byte reads) |
| `+0x98` i32 list | skills | `0x15b93e` |
| `+0xa8` u16 | premium | `0x15b963` |
| `+0xb0` u8 | room_type | `0x15b97c` |

## Consumers by value

| Enum value | Consumer site (file) | How |
|---|---|---|
| RoomState 1 (Waiting) | `0x92405`, `0x924b2`, `0x92568` (room-list builder, func `0x92300`); `0x94b31` (sorted-list path, func `0x944c0`) | Loads the row `+0x04` byte, compares against 1, skips the row otherwise (`ev_575ba6dd8313da2a089810a5a6fb0b07`, observed; cite prefix unverified — see OPEN) |
| RoomState 0 (Unavailable) | `0x1268ae` (row fill, func `0x125240`): raw byte pushed as image frame, set at `0x1268b6` | Room_State.ojs (row child 12, id `0x1350002D`) frame = the state byte unmodified — frames 0/1/2 are the three icons (`ev_453c83b428119f26c6d5d8befcd48ea5`, `ev_c63d088a33a9ec1096e022c2a9a6453d`, observed; offsets re-pinned byte-exact, offset-only survey — see the band-table section below). Also `0x1251cc` (row bind, func `0x1251b0`): zero-test on the byte gates the level/Om display flag via `0x409bd0` (`ev_a0e29f0405d2f8088ee47d794228717d`, observed; `0x1251da` pins the paired `+0x88` vs `0x64` music-floor compare) |
| RoomState 2 (Playing) | `0x1268ae` (same icon site as value 0) | Frame 2 of Room_State.ojs (`ev_453c83b428119f26c6d5d8befcd48ea5`, observed) |
| Difficulty 0–3 (Ex/Nx/Hx/Rx) | `0x125c52`, `0x125db9`, `0x1261bd`, `0x1265ae` (row fill, one per title/level display state): byte read, then `u16 [music record + 2*byte + 0x14]` | The difficulty byte indexes the music record's level table (same `+0x14` triple as C34/S5); the level word maps through the band mapper `0x126cb0` (doc previously cited `0x96cb0` — cite prefix restored) onto the Room_Om.ojs pudding icon: levels 0–4 → frame 1, 5–8 → 2, 9–12 → 3, 13+ → 4 (`ev_748bbf68c76030c4856ecc817b0d8f2a`, `ev_5222041b7c82c3b37995b066845f3e46`, `ev_e8ed6c0becb4e7acfc6bcc5d7d539b3d`, `ev_e518468223d47d6523fe7899d0915f3a`, `ev_de514889a12f1207baef1be5651d3e12`, observed; boundaries re-pinned byte-exact — see the band-table section below). A fifth mapper call at `0x1266b9` passes constant level 1 (no-song display state → frame 1). Value 0 zero-test at `0x126610`: Ex level > 3 sets a `+0x30` extra in the *Room_Speed* frame term (`0x12664e`, reset at `0x12566c`, consumed at `0x126764`; `ev_850115f9467abbaadf41e71f4dba02d3`, `ev_1073f0293f0c773e75bdc3c586b60e19`, `ev_e4749a0cc840c1aaeeaedb52853bd99a`, observed). Numeric `byte*12` grid into the Room_Speed.ojs frame at `0x126751` (`ev_5d40cd1e52ffd67466b3558fe68dbf65`, observed) |
| GameSpeed 0 (X05) | `0xc4137` (`test`, equal) → pushes `X 0.5` at `0xc413b` | Label chain, func file `0xc3b40` (see below) |
| GameSpeed 1 (X10) | `0xc416a` → pushes `X 1` at `0xc416f` | Label chain |
| GameSpeed 2 (X15) | `0xc419e` → pushes `X 1.5` at `0xc41a3` | Label chain |
| GameSpeed 3 (X20) | `0xc41d2` → pushes `X 2` at `0xc41d7` | Label chain |
| GameSpeed 4 (X25) | `0xc4206` → pushes `X 2.5` at `0xc420b` | Label chain |
| GameSpeed 5 (X30) | `0xc423a` → pushes `X 3` at `0xc423f` | Label chain |
| GameSpeed 6 (X35) | `0xc426e` → pushes `X 3.5` at `0xc4273` | Label chain |
| GameSpeed 7 (X40) | `0xc42a2` → pushes `X 4` at `0xc42a7` | Label chain |
| GameSpeed 8 (X45) | `0xc42d6` → pushes `X 4.5` at `0xc42db` | Label chain |
| GameSpeed 9 (X50) | `0xc430a` → pushes `X 5` at `0xc430f` | Label chain |
| GameSpeed 10 (X60) | `0xc433b` → pushes `X 6` at `0xc4340` | Label chain |
| GameSpeed 11 (Xr) | `0xc436c` → pushes `X R` at `0xc4371` | Label chain |

GameSpeed detail: func file `0xc3b40` (VA `0x4c3b40`) formats per-entry
records holding a speed byte at object offset `+0x2168` (copied to twelve
locals). Each block compares the byte against one value 0–11 and pushes
the matching `X …` label from the contiguous string table at VAs
`0x64a468`–`0x64a4a4` (`X 0.5`, `X 1`, `X 1.5`, `X 2`, `X 2.5`, `X 3`,
`X 3.5`, `X 4`, `X 4.5`, `X 5`, `X 6`, `X R`)
(`ev_f2fa3e808b206eb15716703d82970f78`, observed). The same ordinal order
drives the room-list speed icon: Room_Speed.ojs frame = `speed +
12*difficulty + extra + 1` (`0x12674a`–`0x12676f`, twelve icon cells per
difficulty row; the `extra` term is the difficulty-0 level test's `+0x30`,
`0x126764`), or `speed + 0x25` when the row `+0x88` word has its high
nibble flag set (`0x12671f`–`0x126738`, `ev_d8cb12a1b5d0a42e6e0f05b13706b51d`,
observed) — the icon grid corroborates the label chain order 0–11.

RoomState detail: the icon site above consumes all three values — the
raw `+0x04` byte becomes the Room_State.ojs frame, so 0 (unavailable),
1 (waiting), and 2 (playing) each render a distinct icon. Besides that,
the value-1 gates in the builder/filter stand as pinned before, and the
func-`0x944c0` filter compares row `+0x04` against two runtime filter
variables (files `0x94650`, `0x94665`; cite prefix unverified — see OPEN) and checks level gates (row
`+0x92`/`+0x93` against the byte at `0x77cd20`, files `0x946b5`/`0x946d8`),
the password flag (row `+0x85`, file `0x9467e`), and full rooms (row
`+0x91` against row `+0x90`, file `0x94743`). The row bind (`0x1251b0`)
also compares the row `+0x88` dword against `0x64` (file `0x1251da`,
`ev_b4d5ce890d00293ac5b67ad16a4e2445`, observed): only rows past that
music floor run the per-row fill.

## Room-list row icons (`Room_*.ojs` variant selection)

The lobby shows six room rows as buttons `IDC_BUTTON_SROOM_EXBUTTON1..6`
(ids `0x1301201B`–`0x13012020`, Interface1.opi STATE_ROOM). Each row
button holds the `SET 0x11` child template; child index n is the order in
that block. The row fill (`0x125240`, `ev_3c091ee3aac5f3a81405907b567d92b5`,
observed) fetches child n via `0x50dd50`, its sprite via `0x50dd90`, and
sets the sprite frame through `0x2f870` (`ev_ed9d03f3ec539c4c0de02129ead16b38`,
observed: frame arg −1 means "restore count", the second arg resets the
count). Icon-per-child (file offsets within the fill):

| Child | Control / sprite | Variant driver (row byte) | Site (file) |
|---|---|---|---|
| 6 | `IDC_IMAGE_SROOM_SPEED` `0x13500027` Room_Speed.ojs | `+0x8f` speed (+ `12*+0x8c` difficulty + `0x30` Ex extra + 1; or `+0x8f + 0x25` on the `+0x88` nibble flag) | `0x12671f`, `0x12674a`–`0x12676f` |
| 7 | `IDC_IMAGE_SROOM_MODE` `0x13500028` **Room_Mode.ojs** | `+0x8d` key_mode: 0 → frame 1, 2 → frame 2, else untouched | `0x1267ad`–`0x1267e2` (`ev_9c3ee393db495f0b4475b38b6602d800`, observed) |
| 8 | `IDC_IMAGE_SROOM_OM` `0x13500029` Room_Om.ojs | level word indexed by `+0x8c`, banded 0–4/5–8/9–12/13+ → frames 1–4 via `0x126cb0` | `0x125c52` et al. |
| 9 | `IDC_IMAGE_SROOM_LEVEL` `0x1350002A` Room_LevelLimit.ojs | `+0x8e` game_mode: 1 → frame 1, else 0 | `0x126820`–`0x126841` (`ev_157564dc6c7d3e6a7df30c60a405dba9`, observed) |
| 11 | `IDC_IMAGE_SROOM_PASSWORD` `0x1350002C` Room_Password.ojs | `+0x85` has_password as frame | `0x126872`–`0x12687d` (`ev_a0eb629f2da7ae70e304e9040bbb855f`, observed) |
| 12 | `IDC_IMAGE_SROOM_STATE` `0x1350002D` Room_State.ojs | `+0x04` state as frame | `0x1268ae`–`0x1268b6` |
| 13–15 | `IDC_IMAGE_SROOM_ROOMNO1/10/100` `0x1350002E`–`0x13500030` Room_Number.ojs | room number digits, frame = digit + 1 | `0x1268e5`+ (`ev_fa04f51cde8f822abfd391ef0961bfb2`, observed) |

So `Room_Mode.ojs` — despite the name — is the **key-mode icon**: frame 1
= 3-key, frame 2 = 7-key, frame 0 unused; the battle/normal distinction
lives on child 9 (Room_LevelLimit.ojs frame from `+0x8e`) and in the
builder's `+0x8e` filter, not in Room_Mode.ojs. Separate path: the row
page callback (`0x95a80`, `ev_9250c806d0aa5f1fd3ee90296f1838da`, observed)
stages the row button's own image (`0x42fc70`, ui-draw.md step 2) and sets
frame = room_type (`+0xb0`) + 1 when room_type != 0, frame 1 otherwise
after a music-record lookup miss.

## Om icon band table (`0x126cb0`) — CLOSED

*(offset-only byte survey: python byte reads + Capstone 5.0.7; no dossier
filed. Exe pin per the header above; art bytes from the local
`Interface1.opi` copy, hash pinned in `docs/file-formats/opi.md`.)*

Earlier rows in this file cited the Om mapper as `0x96cb0` and the row-fill
icon sites as `0x95xxx`/`0x96xxx`; both had lost a `0x100000` prefix. The
real sites sit inside the row fill, file `0x125240`–`0x1269d1`
(VA `0x525240`–`0x5269d1`): the four per-display-state level reads at
`0x125c52`, `0x125db9`, `0x1261bd`, `0x1265ae` (each `movzx` of row `+0x8c`,
then `mov ax, word [music record + idx*2 + 0x14]`, push, call), one constant
level-1 call at `0x1266b9` (catalog-miss branch `0x526657`–`0x5266c2`
pushes constant level 1, so an unknown song level maps to frame 1,
`ev_6b6312975fd5ef9f06ad156623d20fd87d3ae7cef46db5897cfc0282b18f9868`),
and the frame setter
`0x42f870` on the child-8 sprite.

The mapper at file `0x126cb0` (VA `0x526cb0`) takes the level word as its
one stack argument and returns the 1-based Om frame:

- `cmp level, 12` + unsigned-above default → frame 4 (compare at
  `0x126cc7`, constant store `0x126cf9`),
- levels 0–12 read a 13-entry byte table at file `0x126d18`
  (VA `0x526d18`): `00 ×5, 01 ×4, 02 ×4`, indexing a 4-entry jump table at
  file `0x126d0c` (VA `0x526d0c`): slot 0 → `0x526cde` (frame 1), slot 1 →
  `0x526ce7` (frame 2), slot 2 → `0x526cf0` (frame 3); slot 3 is a
  never-produced `NULL`.

Bands: **levels 0–4 → frame 1, 5–8 → frame 2, 9–12 → frame 3, 13+ →
frame 4** (case constants at `0x126cde`/`0x126ce7`/`0x126cf0`/`0x126cf9`,
`ret 4` at `0x126d06`).

Art confirmation: `Room_Om.ojs` (Interface1.opi entry, 6168 B) is a
sprite-55 body, tag 0, colorkey `0x0000`, exactly four frames of 40×19 raw
RGB555 — frame 1 paints 1 pudding mascot (red cap), frame 2 paints 2 (red +
blue), frame 3 paints 3 (green + red + blue), frame 4 paints 4 (green + red
+ blue + red). The sprite setter (file `0x2f870`) stores the frame value
verbatim (`0x2f891`–`0x2f897`), clamps it against a stored count
(`0x2f8c7`–`0x2f8e1`), and subtracts 1 before the image lookup
(`0x2f8ea`–`0x2f8f7`) — so frame value *n* paints image *n−1*, and the
mapper's 1–4 output covers all four art frames exactly.

Rust mirror: `om_icon_frame` in `crates/o2jam-net/src/rooms.rs`, with a
test per band cut.

## Triage of the `cmp *,3` lead (`ev_746a8bbc4ebf9916302cedbeb0186058`)

31 `cmp ecx, 3` sites image-wide; none links to the room difficulty
byte:

- MemberRole Spectator gates (4): `0xaec3d`, `0xc33c2`, `0xe7a89`,
  `0xe841e` (word at `0x77ee86`; see `docs/relay.md` §11,
  `ev_7171acb574675febd157c2c4d68f1aac`).
- Item/type idiom (8): `0xdc215`, `0xdf24d`, `0xe0d91`, `0xe86a5`,
  `0xee56c`, `0xeed35`, `0xf292c`, `0xf3005` — all follow the same
  helper call returning a word in `ax`, then compare and push 2
  (`ev_372e89405be66cc0afc4794abbfdf790`). Different object domain.
- Global 0–3 setter (1): `0x213415` range-checks an argument, stores it
  to `0x795f6c`; all 8 callers pass constant 3.
- Chart/bitstream codec counters (3 confirmed): `0x1bec90`,
  `0x1bed1b`, `0x1bed75` operate on codec state fields
  (`+0x60`/`+0x74`/`+0x88`) in the frameless decoder around file
  `0x1bebe0`, same family as the `0x1c20xx` bit-packer.
- Unattributed, still OPEN (12): `0x2f830` (word `+0x14`), `0x36b3c`
  (byte `+0x20d`, sibling byte `+0x20e` vs 2, message boxes), `0x5d4e2`
  (global byte, paired with a vs-4 check), `0x93f06` (byte `+0x04`,
  message box), `0x9ab13`, `0x9b585` (byte `+0x0d`, `incorrect.` box),
  `0xaf271` (globals), `0xd58fc` (byte `+0x1b0`), `0x217a3d`,
  `0x218175` (sign-extended nibbles vs 1/3), `0x1e48a1`, `0x1e4972`
  (duplicated template, `jl`).
- Codec-region, presumed counters, still OPEN (3): `0x1bf027`,
  `0x1bf037`, `0x1c023b` (bit-mask idiom, same region as the confirmed
  codec sites above).

Difficulty scan note (`ev_22f91d1e5626918ef23338dce4e316d5`, observed):
absolute-address xrefs to row `+0x8c` find only parser stores
(`0x15baee`, `0x15c84c` writes); an image-wide `movzx r32, byte
[reg+0x8c]` sweep finds no compare against 0–3 and no
`cmp byte [reg+0x8c], imm`. That scan was correct as far as it went —
but the consumer is *indexing*, not branching: the row fill reads the
byte with a `movzx` whose base register comes from the row pointer and
then uses it as the level-table index (sites above), which no
compare-shaped scan can see. Superseded by the Difficulty rows in
"Consumers by value".

## Rejected GameSpeed leads (`ev_fb8c4cdb702cde53e2c99b53d8b17dff`)

- `0x1c20f7` / `0x1c2189` (`cmp ecx, 11` after a load from
  `[eax+0x16bc]`): a bit-packer bit-cursor bound (buffer words at
  `+0x16b8`/`+0x14`, shifts/ors, `add ±9/±11`), not the speed enum
  (`ev_6a11c0f54473dc005bb00a972e2e3f34`, observed).
- `0x208e0f` (`cmp ecx, 0xb`): whitespace skip in a text-to-number
  loop (`ev_a23d74fe41a5ee1923af8c3d9e35b41b`, observed).
- `0x9af0e`, `0x9c4c0` (`cmp ecx, 11` on byte `[reg+4]`, paired with a
  vs-`0x16` check): different object, message-box validation.
- `0x12c718` (argument byte vs 6/`0x14`/11 to one target):
  multi-value gate, unattributed.
- `0xc436c` is the real value-11 site (see label chain), not a lead.
- `0x2129f4` etc. (`cmp ebx, 11` in a multi-value dispatch) and
  `0x217258` (`cmp edx, 11` on a shifted char code into a jump table):
  unrelated dispatchers.

## OPEN

- RoomState 0/1/2 and Difficulty 0–3 value sets are closed: every value
  has an exe consumer (icon frames for RoomState 0/2 at `0x1268ae`;
  indexed level-table reads plus the `*12` icon grid for Difficulty,
  sites above). Remaining unattributed `cmp *,3` sites (12 + 3 codec
  ones listed in the triage above) stay out of scope for D13.
- The Om level→frame band boundaries are closed (see the band-table
  section above): the 13-entry table plus the >12 default give
  0–4/5–8/9–12/13+ → frames 1–4, art-confirmed against the four
  pudding frames of `Room_Om.ojs`.
- Cite-prefix audit: this file's row-fill and row-bind byte sites had
  lost a `0x100000` prefix (e.g. `0x96cb0` → `0x126cb0`, `0x968ae` →
  `0x1268ae`, `0x951cc` → `0x1251cc`); all sites named in the
  Consumers table, the icon table, and the GameSpeed/RoomState detail
  paragraphs are now re-pinned byte-exact. Still unverified and
  suspect: the builder/filter cites (`0x92300`, `0x92405`, `0x924b2`,
  `0x92568`, `0x94b31`, `0x944c0`, `0x94650`, `0x94665`, `0x946b5`,
  `0x946d8`, `0x9467e`, `0x94743`) — probe reads near `0x192405`
  found no matching gate, so their true addresses are open. Re-verify
  before relying on them; the `relay_enum_value_tests` lock and the
  `rooms.rs` per-value tests do not depend on them.
- `relay_enum_value_tests` still locks the value sets on the Rust side;
  `rooms.rs` per-value tests below mirror them.

## Waiting master gate (7.55 static map)

Static only over the local install-root copy (read-only, VA = file +
`0x400000`); behavior described in own words with file offsets plus
local-static record ids (sha256 of the record tag, truncated to 32
hex). Tools: `python3` byte scans plus Capstone disassembly; no
disassembly is reproduced.

The local `+0x30` flag is the gate: the waiting dialog setup (func
file `0xae350`) reads byte `[0x77cd30]` at file `0xae38e` and
branches (`ev_4e9784550b1e5c943d601df12e9f0988`, observed). The
master arm enables `START 0x16202012` (fetch at file `0xae3b4`, arm
`1` at file `0xae3d3`) and disables `READY 0x16202013` (fetch at
file `0xae3e1`, arm `0` at file `0xae3ff` plus the frame reset through
`0x42f870`); the non-master arm at file `0xae805` sets the READY
frame and disables START (arm `0` at file `0xae859`). The
`MUSELECT 0x16200003` music-select button has no non-master setup
arm at all — and its click handler drops non-master clicks outright:
the dispatch case at file `0xb2622` reads `[0x77cd30]`, tests it, and
`je 0xb268d` skips the dialog open (master path calls the dialog
opener `0x4bd2e0` and forwards UI event 7 through `0x478c90`)
(`ev_451db8ca6908ca2f2e8a812bdb3080a8`, observed). So only the
master opens music selection; non-masters keep the staged `BPM`
caption (their speed picker) with no select control.

The same master arm also clears both inactive-dress overlays: it
fetches `READYBUTTEONINACTIVE 0x1650006e` at file `0xae796` and
`SPEEDBUTTEONINACTIVE 0x1650006f` at file `0xae7cb`, and resets each
frame through `0x42f870` (file `0xae7c6` and `0xae7fb`) before the arm
ends at file `0xae800`. The non-master arm never touches either id, so
a guest keeps whatever the state-driven update left. That update
near file `0xaebaf` sets the local state word `[ctrl + 0x534] = 1` and
resets both overlays (file `0xaebef`/`0xaec24`); one branch instead
shows both — the one that reads the word `[0x77ee86]` at file
`0xaec29` and acts only when it equals `3` (shows at file `0xaede1` and
`0xaee16`). The meaning of `[0x77ee86]` is OPEN (next evidence step: a
live capture of the guest waiting room in the two states). At rest
this model paints the inactive dress for a guest and never for the
master, which is what the shell mirrors.

The START click itself (dispatch compare at file `0xb2315`) runs the
all-ready check first: it calls the readiness function at file
`0xb5560` (`ev_de3fc543dcc420684f7bbdc6698ff87f`, observed), which
loops the 8 seats, skips our own (member id at `0x77cd04`), requires
each occupied seat (`[i + 0x778a16] == 1`) to carry a nonzero ready
byte (`[i * 0x2190 + 0x77eec2]` — slot base `0x77ee90` + `0x32`, the
`MEMBER_OFF_ROOM_MASTER`-family slot map in `docs/relay.md` §10),
and returns -1 while any occupied peer is unready. The click path
then emits an error instead of the start event: `> 0` → error `0xfaa`,
`-1` → start emit (`0x16202012` + `0x6497ec`), `-2` → error `0xfc2`,
`-5` → alternate emit (`0x6497bc`). The master starts only with
every peer ready; non-masters ready up (4008) instead of starting.

Shell mirror (`crates/o2jam-shell/src/screens/game/mod.rs`):
`is_room_master` (seat id 0, the creator — the 4043 header derives
`+0x30 = 1` exactly when the requesting member id is 0,
`docs/relay.md` §10), `all_peers_ready` (occupied non-self slots
ready), `can_start_game` (both). The select dialog art, structure, and OK
pill paint only for the master; the song rect carries different art
per role ("The waiting song rect" below). The control-role rule
itself lives in `waiting_control_armed_for_role`
(`crates/o2jam-shell/src/screens/paint.rs`): master keeps
START/MASTER_SKILLSEL, a guest keeps READY/SKILLSEL plus both
inactive-dress overlays and the song-rect art ("The waiting song
rect" below); `waiting_confirm_control_id` names the role's confirm id
for the two hit paths. #765 extends this single home to the full set
pinned by `FUN_004b4a00` (`ev_c5b7cdce…`) and `FUN_004b4d30`
(`ev_1365b919…`): map arrows `0x1620000C/0D` and the six skill
LEFT/RIGHT buttons `0x16200050..55` arm for the master only, while
the three skill-cover images `0x1650005B..5D` arm for guests only.
The guest's per-slot cover frame and owned-item fill stay OPEN
(`docs/caption-sources.md` OPEN 4). Waiting Confirm advances
to Loading only with no joined room (offline walk) or
`can_start_game`; a non-master or unready Confirm stays in Waiting.

## Waiting confirm press face (7.55 static map, ticket #284)

Static only over the read-only 7.55 copy (`OTwo.exe` sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
5,029,888 B; VA = file + `0x400000`). Tools: `python3` byte scans plus
Capstone 5.0.7; behavior described in own words, no disassembly
reproduced, no capture used.

Art: `Wait_Start.ojs` and `Wait_Ready.ojs` each hold 3 raw 142x37
RGB555 records (colorkey `0x0000`) at anchor (628,126); record 0 is the
dim face (mean luma 15.4 against 17.0 for records 1 and 2). The body
is one sprite object (frame count `+0x148`, current `+0x164`, rest
`+0x168`), and frames are 1-based, so frame 1 paints record 0, frame 2
record 1, frame 3 record 2.

State machine: the per-control press state word lives at `+0x60`. The
setter (VA `0x4f72b0`, file `0xf72b0`) stores `(arg + 1) & 1` there and
re-dispatches the stored value to the kind dispatcher `0x4f6a30`,
which switches on `[ctrl+0x10] & 0xf000`. The kind-`0x2000` arm (file
`0x4f6b7c`) advances the frame once, flips the state word again, and
sets absolute frame 3 while the result stays non-zero. Both START
(`0x16202012`) and READY (`0x16202013`) carry nibble `2`, so both take
that arm. Net for a pair of calls: **argument 1 = the armed face (frame
3, record 2), argument 0 = the rest state**, with the frame left at
rest+1 by the advance, which is why every clearing caller follows with
the rest-frame setter `0x42f810` (VA `0x42f810`; the hover arm `0x4f6e20`
uses `0x42f850` = current = rest + 1 = frame 2, record 1).

Who sets and clears it:

- The Waiting screen command handler (VA `0x4b22d0`) answers
  `0x16202012` (compare at file `0xb2315`) by playing the click sound,
  fetching the control through `0x48bcf0`, arming it with argument 1
  (file `0xb237d`), and then running the all-ready check `0x4b5560`.
  Its already-pending arm (gate `[screen+0x504]` at file `0xb2326`)
  re-arms only while the state word still reads zero (file `0xb242f`).
- No mouse edge clears it: an exhaustive scan of the setter's 94 call
  sites finds no down/up- or enter/leave-driven clearing call for these
  controls. Clearing happens in the screen's update function (VA
  `0x4b2540`: START at files `0xb27f2`/`0xb2947`, READY at
  `0xb2b0b`/`0xb2c47`) after the refusal warning, and in the seat-ready
  update (VA `0x4b5850`, files `0xb590b`-`0xb594f`; VA `0x4af1e0`,
  files `0xaf2d5`-`0xaf319`), which arms READY while the local ready
  byte stands and clears it, rest frame included, when it drops.
- The face is re-asserted from a cached copy (file `0xb29b0`-`0xb29e5`:
  read `0x4f72e0`, cache into `[screen+0x368]`, re-set the word from
  it), so it is a latch that follows room/seat state, not a mouse hold.

OPEN (next evidence step): the exact refusal set that drops the START
face before the scene changes — the `[screen+0x35c]`-indexed table byte
`8` test, `[0x778a5c]`, the empty `[screen+0x540]` list, and
`[0x7789d8] & 0xf0000000` with `[screen+0x374]`. Reading those four
conditions in one pass would let the shell clear the face mid-waiting
instead of only at the scene change.

Shell mirror: `ScreenGame::waiting_confirm_armed` is the single home
for the face (master: `waiting_start_armed`, set by
`OnlineSession::confirm_master_start` after the 4010 send and dropped
on any scene change; guest: the local seat's ready flag, the same word
`set_member_ready` folds from `confirm_guest_ready`),
`paint_waiting_scene` passes it to `paint_waiting_confirm_face`, which
paints exactly one record — layer 0 at rest, layer
`WAITING_CONFIRM_ARMED_RECORD` (2) while armed — and the confirm body
leaves the backdrop stack through `waiting_paints_one_record`.

## The waiting song rect (7.55, host vs peer)

`STATE_WAITING` authors three bodies onto one rect (`Interface1.opi`,
sha256 `d6654119…d50584`; layout `State_Waiting.bnd`):

| id | code | ordinal → rect | body |
|---|---|---|---|
| `IDC_BUTTON_SWAIT_MUSELECT` | `0x16200003` | 2 → `(540,493)-(594,542)` | `Wait_MusicSelect.ojs` |
| `IDC_IMAGE_SWAIT_COVERMUSIC` | `0x1650001d` | 28 → `(538,489)-(595,544)` | `Wait_Cover_Music.ojs` |
| `IDC_TEXT_SWAIT_BPM` | `0x16400069` | 104 → `(552,504)-(582,520)` | none (text) |
| `IDC_IMAGE_SWAIT_ALBUMMODE` | `0x1650001c` | 27 → `(533,441)-(601,551)` | `Wait_AlbumMode.ojs` |

Decoded bodies: `Wait_MusicSelect.ojs` is the blue 곡선택
(song-select) button, 54x49; `Wait_Cover_Music.ojs` is the `BPM`
panel, 57x97 anchored at `(538,447)` (teal title over a dark value
box), authored exactly over the button; `Wait_AlbumMode.ojs` is the
`앨범정보`/`앨범 선택` album-mode panel.

**Current shell rule (owner decision 2026-11-16, ticket #278).** As
host, the client shows the blue `곡선택` song-select button on this
rect and no `BPM` cover; as a peer it shows the `BPM` cover and no
button; `Wait_AlbumMode.ojs` paints for no role. The owner made this
call after a shell rule that hid both bodies for the host left a bare
backdrop. This is a shell rule: it rests on the owner's decision, not
on exe evidence.

**OPEN — the exe display behavior is NOT pinned.** The pinned exe
binary is available locally (`OTwo.exe` sha256 `83a04541…72c823b`,
5,029,888 B), so byte scans are possible, but the offsets and
"local-static record" ids quoted in earlier drafts of this section
(`0xae45f`–`0xae499`, `0xb4b57`–`0xb4bb7`, `0xae9e5`–`0xaea03`,
`2ef6dffb…`, `cc65bb93…`, `9039f914…`, `2058ffa9…`, `4153008a…`)
exist only in an agent's scratch notes — no REA dossier in
`extracted/` backs them. Treat them as leads, not evidence: this
section does not read them as behavior.

Unpinned leads, never evidence: four PNGs in agent scratch
(`~/scratch/w8-wait.png`, `ad-wait.png`, `w10-wait.png`,
`w11-wait.png`) were once cited as "Wine exe captures". They carry no
capture manifest, no version/hash/offset pin, and no tool versions.
The Wine X11 + SendInput rig is **specified, proof pending (#240)**,
and the 2026-11-16 retro records a fabricated Wine A/B evidence
episode. We cannot invoke the exe oracle on unpinned captures.

What IS established:
- Data: the control table above from `Interface1.opi` and
  `State_Waiting.bnd` (codes, rects, bound bodies).
- Our client: the `BPM` cover is authored over the MUSELECT button
  and paints after it in file order, so a role filter alone decides
  which body reaches the screen.
- Pins for the rule: `waiting_song_rect_bodies_swap_with_the_role`
  (the arms), the shell seam `host_paints_the_select_button_while_
  peer_keeps_the_bpm_cover`, and the live-path guard
  `waiting_song_rect_shows_select_button_for_host_and_cover_for_peer`
  (references computed in-process from the same staged art, no
  capture pixel).
- Owner live observation: as host, the owner expected a blue
  song-select button at this rect and the client showed the `BPM`
  box.

**Next evidence step:** a qualified Wine/exe capture of the host
Waiting screen with provenance (version, hash, offsets, evidence IDs,
capture manifest), gated by #240. That capture settles the exe display
rule; until then the rule above stays the owner's decision.

Click routing is untouched by the art rule: the host still opens the
song dialog from this rect (dispatch case file `0xb2622`), which is
exe behavior, not a shell gap. The master/peer song-dialog click
guards (`waiting_mu_select_*`) are unchanged.

Shot-walk verdict (guest view, `docs/screenshots/waiting-guest.png`):
the shot walk replays the master waiting instant from seat 5 of the
same Live duo (same arena word, room song 757, captions, and
3012/3013 chat — `crates/recomp2jam/src/shots.rs` `guest_waiting_room` /
`seeded_guest_game`). The guest frame differs from the master
`waiting.png` in the seat plates and the song rect (the owner-decision
shell rule — "The waiting song rect" above) and differs from
`musicselect.png` in 330774 of 360300 raw bytes: no dialog art and no
structure (gate hides them even when staged), while the staged `BPM`
caption stays (catalog column present, never `-0-`).
Gate state on the walked guest: `is_room_master` false,
`all_peers_ready` true, `can_start_game` false, Confirm stays in
Waiting — the non-master arm (READY shown, START hidden;
`START 0x16202012` never armed for guests). Three shot tests pin it:
gate report, staged-select-hidden-but-BPM-sourced, and
capture equality vs `waiting.png` with inequality vs
`musicselect.png`.
