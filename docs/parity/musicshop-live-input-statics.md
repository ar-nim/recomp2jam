# Music Shop live-input statics (#916)

Static-first read of the 7.55 oracle `OTwo.exe`, 5,029,888 bytes, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA 6.10.1 with Ghidra 12.2; image base `0x400000`, so `VA = file offset +
0x400000`. VAs below are live addresses; `file` labels original file offsets.
No screenshot or capture is an oracle in this note.

All four controls share one dispatch procedure, `FUN_004c7f70`
(`VA 0x4c7f70`, file `0xc7f70`). The complete function read is
`ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`.
The case-body addresses below come from that function's instruction read in
the same REA session; each is stated as an inclusive start/end range, and
the file offsets are those addresses minus the image base.

Supporting helper batch (cart lookup, transfer probe, owned-row count,
select-all writer, progress plate clear, cart writer, bag-row lookup):
`ev_bb2d1598f84fcc2ef32679f1b1ef5ec14b422466680aca56b9b7604b5ab88f53`.
Control lookup and web-entry helper reads:
`ev_0742dd011ad4814188dd7d5098b71f0a392d2f22cb95d2fb36629de4e87c253c`.

## `0x1A200003` — preview plate is a plate clear, not a web view

Case body `VA 0x4c8092..0xc8173` (file `0xc8092..0xc8173`; the final
`JMP` at `0x4c8173` returns to the common tail). The dispatch first compares
the pressed code with this literal at `VA 0x4c7f99` (file `0xc7f99`), then
branches to the case at `0x4c8092`.

In order, the arm resolves control `0x1A200003` through `FUN_0048bcf0`,
reads its selected state through `FUN_0050dd90`, and calls
`FUN_0042f560(0)` — so the plate is turned off, not opened. It repeats that
pair for plate `0x1A500002`, calling `FUN_0042f870(0,0)` when that second
plate was selected. It then walks the six codes `0x1A20007E..0x1A200083`,
turns each rank-header frame off through `FUN_0042f560(1)`, and rebuilds the
five row texts and page count with `FUN_004d3cc0` followed by
`FUN_004d4b10`. The arm never writes the page word `+0x27`, the search flag
`+0x88`, or the tier selector `+0x14e`; it does not send a wire frame.
`FUN_0048bcf0` (`VA 0x48bcf0`, file `0x8bcf0`) resolves a low enum by index
over a word array at the caller object's `+0x44/+0x48`, or compares a full
code against each control's virtual `+0xc` accessor; it returns `0` when no
element matches (`ev_0742dd011…`). The negative result is why a control
with no staged element is inert here.

Our shell stages `0x1A200003` as a preview-plate marker only (#814); no
live producer has been pinned. The port adds this code to the click dispatch
and reuses the existing plate-clear routine, so the guard seeds one plate at
the seam and proves the live click removes it together with the row-selection
art painted from a real earlier row press.

## `0x1A01B060` — first cart row toggles a checked song out of the cart

The dispatch admits the inclusive range `0x1A01B05F..0x1A01B064` at
`VA 0x4c7ff6..0x4c8016` (file `0xc7ff6..0xc8016`) and sends the pressed
code to the case at `VA 0x4c8663`, file `0xc8663`.

The case resolves the pressed control through `FUN_0048bcf0`. When the
lookup returns zero it does nothing. Otherwise it reads the resolved row's
two scalar fields through `FUN_00529c50` (word at `+0x68`) and
`FUN_00529c70` (16-bit word at `+0x64`), passes both to `FUN_0053b9b0`, and
refreshes the cart display with `FUN_004cf960`. `FUN_0053b9b0`
(`VA 0x53b9b0`, file `0x13b9b0`) builds a two-field record from those
values, finds it in the container at the caller's `+0x8/+0xc`, and only
calls `FUN_0053c050()` when the record was found in a different slot; its
return is ignored by the arm. There is no wire send, no price read, and no
wallet write on this press: the exe's only observable local result is the
cart refresh after the row lookup.

Our shell already maps the five codes `0x1A01B060..64` to a zero-based
cart-row removal. The live guard presses a real row to fill the cart, then
clicks the staged first cart rect and checks the cart list and its painted
row changed with no wire frame.

## `0x1A20000E` — DOWN_START arms the download face when no transfer stands

Case body `VA 0x4c8178..0x4c8240` (file `0xc8178..0xc8240`). The arm
returns immediately if the scene word at `+0x448` equals `1`, or if
`FUN_004f7a10` returns nonzero. `FUN_004f7a10` (`VA 0x4f7a10`,
file `0xf7a10`) is a small getter that returns the word at the caller's
`+0x58`: the download-manager "transfer active?" value.

When both gates pass, the arm computes the pending queue size from the
global download manager's vector at `+0x64` using the begin/current/end
words `+0x68/+0x6c`, with the empty case returning zero. It refuses to
start an empty queue. With at least one queued song it clears the scene
word `+0x4e8` to zero, calls `FUN_004cf610` (face refresh),
`FUN_004cef60` (both progress plates), and `FUN_004f9410`, then sets
`+0x448` back to one. `FUN_004cef60` (`VA 0x4cef60`, file `0xcef60`)
resolves progress plates `0x1A500022` and `0x1A500023`, turning each off
through `FUN_0042f5a0(2)`. `FUN_004f9410` (`VA 0x4f9410`, file `0xf9410`)
starts a worker thread on `FUN_004f8b80`, stores its handle at the caller's
`+0x60`, sets thread priority one on both sides of a `FUN_005a8960` choice,
and closes the handle. The exe does **not** read the wire here; the
transfer's source is the download manager, not a C2S opcode.

Our shell models the queue as `MusicDownload::requests()` and the `+0x448`
gate as `music_download_active`. The guard marks a real owned row, clicks
the staged DOWN_START rect, and checks the queue and painted progress face.

## `0x1A20000F` — DOWN_CANCEL asks once, while a transfer stands

Case body `VA 0x4c8240..0x4c8271` (file `0xc8240..0xc8271`). It calls
the same `FUN_004f7a10` getter and does nothing when it returns zero: the
confirmation cannot be raised when no transfer stands. With a transfer it
posts UI-event type `2` with this control code and the literal at
`VA 0x64a710` (file `0x24a710`) through `FUN_00478c90`; the empty fourth
argument means no extra text. The literal bytes are
`b4d9bfeeb7ceb5e5b8a620c3ebbcd2c7cfbdc3b0dabdc0b4cfb1ee3f00`, which CP949
decodes to `다운로드를 취소하시겠습니까?` (stored as
`MSHOP_DOWN_CANCEL_NOTICE`); read evidence
`ev_355e0e330d36b12b28e79b6a74fa4d65747d29fbc8607c97abf0bf8c2ad9a7e7`.

`FUN_00478c90` packs the type, a 12-bit control code and the copied text
into a UI record for `FUN_0047edf0` (shape pinned in
`docs/musicshop-search-cashfillup-statics.md`). The DOWN_CANCEL press itself
does not clear the queue: its second, confirmed press lives in the message
arm `FUN_004caa20`, whose `0xf` case builds the `gamemusic.asp` form body
when the message carries `param_3 == 1` (that runtime condition stays OPEN;
next evidence step is a qualified notice-answer tap). Our shell keeps the
confirmation as a two-press state machine and clears the staged queue on
the confirmed press; the guard pins the staged first and second presses
from boot, without inventing the missing exe message condition.

## Negative rows kept as DEAD

`0x1A000000` (`IDC_STATE_MSHOP`), `0x1A201010` (`MS_NEW`),
`0x1A502074` (`SHOWALL`) and `0x1A502075` (`SHOWNOTBUY`) are marked
`OPEN · DEAD` in `docs/parity/interaction-gap-inventory.md`: no exe handler
is listed for them. This note adds no handler and leaves them `NONE`. The
block self `0x1A000000` rests on three exe legs, re-read 2026-12-06: the
state-open stager builds a control only when `code & 0xff0000` is non-zero
(test VA `0x48a134` / file `0x8a134`,
ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512), so a
zero middle byte is skipped; the rect getter would answer the all-zero rect for
its zero low word
(ev_e4eb219fe49b1def739ff39888407ce7fb65bdac5b5d551cdf2503faa1f1c431); and no
`.text` instruction carries the literal
(ev_925e33d7573ba3ace1870b3b5434f92953945eea071944c66df18140451c84bb). The
`0x1A201011..15` tier codes and `0x1A20007C` SEARCH are already covered by
live guards in `live_input_legs.rs`; they are not part of this lane's flips.

## Port and guard map

| control | shell symbol | guard |
|---|---|---|
| `0x1A200003` | `MusicShopAction::ClearPreview` → `MusicShopState::apply_action` → `clear_page_plates` | `tier3_live_musicshop_openview_clears_the_painted_preview_plate_from_boot` |
| `0x1A01B060` | `MusicShopAction::CartRemove(0)` → `MusicShopState::apply_action` | `tier3_live_musicshop_cart_row_removes_the_picked_song_from_boot` |
| `0x1A20000E` / `0x1A20000F` | `MusicShopAction::DownStart` / `DownCancel` → `MusicShopState::apply_action` → `MusicDownload` | `tier3_live_musicshop_download_confirm_and_cancel_from_boot` |

The guard module is `crates/recomp2jam/src/live_musicshop_input_legs.rs`,
registered in `main.rs` like `live_music_select_input_legs.rs`. Each guard
boots through `connect::connect_and_login_with_transport`, walks Room →
Music Shop with pointer snapshots, clicks the staged `.bnd` rect, and
asserts a painted and/or wire outcome. Missing `install-root` skips cleanly.

## Red proofs

Every mutation ran from a clean tree with `scripts/mutate.sh`; each
exited `101` with `MUTATION RED`, an assertion failure, and no `error[`.
The `--from` text occurred exactly once in the named file, and every
`--to` compiled.

| mutation command (abridged `--file`/`--from`/`--to`/`--test`) | exact assertion line |
|---|---|
| `musicshop.rs`: clear-preview arm `self.clear_page_plates();` → removed | `assertion left == right failed: the staged preview plate must clear` (`left: Some(438304771)`, `right: None`) |
| `musicshop.rs`: `retain(|id| *id != song_id)` → `retain(|_| true)` | `the staged cart row must drop the picked song` |
| `game/mod.rs`: `for song_id in song_ids { self.begin_music_download(song_id); }` → `let _ = song_ids;` | `DOWN_START must arm the staged transfer` |
| `game/mod.rs`: `CancelDownloads => self.music_download.clear()` → `{}` | `the confirmed DOWN_CANCEL drops the staged queue` |

## Second wave: cart paging, gift checkout and mark-all (#916)

This wave reads four more non-DEAD rows from the Music Shop section of
`docs/parity/interaction-gap-inventory.md`: `0x1A20005E` (MYCART_LEFT),
`0x1A20005F` (MYCART_RIGHT), `0x1A200073` (GIFTITEM) and `0x1A200084`
(SELECTALL). Same version pin as above. All four are switch cases inside
`FUN_004c7f70` (`VA 0x4c7f70`, file `0xc7f70`). The complete dispatch read is
`ev_67f43f27f0146f1e2a73920fda8ab65de92271ed8be6bc949661a49709bd5e0c`; its
instruction read, used for the case-body ranges below, is
`ev_4d7ba6253a486178acf86fcc337897ebcecafbd2407ac175d8abea09e89afa1f`. Four
case bodies are disjoint: `VA 0x4ca29d..0x4ca2fc`, `0x4ca301..0x4ca375`,
`0x4c850f..0x4c865e` and `0x4ca37a..0x4ca52b`; their file offsets are those
addresses minus `0x400000` (`0xc829d..0xc82fc`, `0xc8301..0xc8375`,
`0xc850f..0xc865e`, `0xc837a..0xc852b`).

Helper reads for this wave: cart refresh/count
`ev_f9edc3afe35a61ba3fbd59ba7ada8d7721dc515a6b01ee8bbc6749be1f784011`,
mark-all/cash globals/bag totals
`ev_d07672950ea899fab68bc00bff9a60cad0a7f3ae2f4f4ac412eff74f052f2a56`. The
folded batch of the same four helper selectors is
`ev_3f61b47fb559fe5624009489c17ffa019f6870a37ad7c32f9084d239e6900e00`.

### `0x1A20005E` and `0x1A20005F` — the cart pager walks five-song pages

The LEFT arm (`VA 0x4ca29d..0x4ca2fc`, file `0xc829d..0xc82fc`) first reads
the current page word at state `+0x4ec` and the cart-face flag at `+0x4e8`.
Only a nonzero page with a nonzero face flag is stepped: the next index is
the current page plus the page count at `+0x4f0`, minus one, reduced modulo
that count; page zero is left unchanged. It always ends in `FUN_004cf960`, even when the gate refuses, so
the cart art is rebuilt on every press. RIGHT (`VA 0x4ca301..0x4ca375`,
file `0xc8301..0xc8375`) instead asks the bag helper `FUN_0053bbb0` for a
nonempty cart first. Its step is the current page plus one, but it happens
only while that sum is below the page count and the face flag is nonzero;
there is no wrap forward. Both use the same final refresh. No wire frame
rides either arm.

`FUN_004cf960` (`VA 0x4cf960`, file `0xcf960`) computes the page count by
integer division of the bag count by five, rounds up with one extra page when
a remainder exists, and pulls a nonzero page back by one when it equals the
count. It then walks the five cart codes `0x1a01b060..0x1a01b064`, fills each
existing slot with its one-based label through `FUN_0053bb50`/`FUN_005299b0`,
and blanks absent slots through `FUN_005298e0`. The count helper
`FUN_0053bbb0` (`VA 0x53bbb0`, file `0x13bbb0`) divides the vector gap at
`+0xc - +0x8` by the record stride `0x118`; an empty vector returns zero.
Our shell keeps the cart page in `music_shop_cart_page`, derives the count
from the cart length in five-song pages, wraps LEFT and clamps RIGHT, then
paints the staged cart rows and page digit. The guard uses a ten-song
synthetic cart so both directions have a real page to reach.

### `0x1A200073` — GIFTITEM is the same checkout ladder as BUYITEM, with mode 2

The arm (`VA 0x4c850f..0x4c865e`, file `0xc850f..0xc865e`) first asks
`FUN_00556680(0)` whether a sheet already owns the screen; a nonzero answer
ends the press. It then asks `FUN_0053bbb0` twice for a nonempty bag before
and after a cart refresh through `FUN_004cf960`. The comparison ladder reads
the same three globals as BUYITEM: the word at `+0x14` twice against
`DAT_00768b4c`/`DAT_00768b50` and then `DAT_00768b4c`/`DAT_00768b54`
(`FUN_0053c010`, `VA 0x53c010`, file `0x13c010`), and the word at `+0x18`
against `DAT_00768b44` (`FUN_0053c030`, `VA 0x53c030`, file `0x13c030`).
Two failed cash comparisons post the notice carried at VA `0x648b38` with
event code `0x1a200009`; a failed gem comparison posts the literal at VA
`0x64a66c` under the pressed code and clears the three bag totals through
`FUN_0053acd0` (`VA 0x53acd0`, file `0x13acd0`). On approval it writes `2`
to state byte `+0x534` — BUYITEM writes `1` in the neighbouring case — and
calls the state vtable slot `+0x5c` with `0x1397`, the empty 5015 send.
Our shell mirrors that mode word as `CheckoutMode::Gift`, shares the
buy/gift cash-and-gem decision, and queues the same empty 5015. The guard
reaches the arm from boot, stages a bag with a synthetic price and a funded
wallet, and checks both the mode and the wire frame. The exe's source for the
three comparison globals stays OPEN; the guard stages ours, it does not
claim their runtime values.

### `0x1A200084` — SELECTALL toggles both owned boards and clears the frames

The arm (`VA 0x4ca37a..0x4ca52b`, file `0xc837a..0xc852b`) is refused while
`+0x448` marks a running transfer. It reads the state byte at `+0x450`: zero
calls `FUN_004cd310(1)`, nonzero calls `FUN_004cd310(0)`. Afterwards it walks
the six owned-row codes `0x1a019047..0x1a019052` through `FUN_0048bcf0` and
turns each solved frame off with `FUN_00524210(0)`; the same walk runs for
the server-owned board branch too.

`FUN_004cd310` (`VA 0x4cd310`, file `0xcd310`) branches on
`DAT_0077a868 + 0x94`, which selects the marked-row board or the
server-owned board. On the marked board, argument `1` walks the marked rows
and writes their state word at `+0x450` through `FUN_004f87f0`, but only while
that word is at most four — a five-row cap; argument `0` clears the word
through `FUN_004f8860`. On the server board it writes the parallel word at
`+0x454` through `FUN_004fb9d0` (clear) or `FUN_004fb960` (mark), reading the
label word at `+0x354` on the mark path. Both paths skip records whose bit
`8` is set. Our shell holds twelve owned-row marks, toggles them all on the
first press and off on the next, and paints the changed marks over their
staged rects. Which raw state value the exe calls "all" is OPEN: the guard
names the observed toggle, not the word's semantic label.

### Port and guard map (second wave)

| control | shell symbol | guard |
|---|---|---|
| `0x1A20005E` / `0x1A20005F` | `MusicShopAction::CartPrev` / `CartNext` → `MusicShopState::apply_action` | `tier3_live_musicshop_cart_pager_holds_left_and_clamps_right_from_boot` |
| `0x1A200073` | `MusicShopAction::CartGift` → `ScreenGame::click_music_shop` → `run_music_shop_checkout` → `MusicShopState::approve_checkout` | `tier3_live_musicshop_gift_item_sends_one_5015_as_mode_two_from_boot` |
| `0x1A200084` | `MusicShopAction::SelectAll` → `MusicShopState::apply_action` | `tier3_live_musicshop_select_all_marks_then_clears_owned_rows_from_boot` |

### Red proofs (second wave)

All four ran from a clean tree with `scripts/mutate.sh`; each exited `101`
with `MUTATION RED`, an assertion failure, and zero `error[` lines. The
`--from` text occurred exactly once in the named file and every `--to`
compiled; the script restored and rebuilt the tree afterwards.

| mutation command (abridged `--file`/`--from`/`--to`/`--test`) | exact assertion line |
|---|---|
| `musicshop.rs`: LEFT assignment `self.music_shop_cart_page = (self.music_shop_cart_page + pages - 1) % pages;` → `self.music_shop_cart_page = self.music_shop_cart_page;` | `assertion left == right failed: LEFT must step back from the second cart page` |
| `musicshop.rs`: RIGHT assignment `self.music_shop_cart_page = self.music_shop_cart_page.saturating_add(1);` → `self.music_shop_cart_page = self.music_shop_cart_page;` | `assertion left == right failed: RIGHT must reach the second cart page` |
| `game/mod.rs`: `MusicShopAction::CartGift => Some(super::side::CheckoutMode::Gift),` → `MusicShopAction::CartGift => None,` | `assertion left == right failed: the staged GIFTITEM rect must write exe mode 2` |
| `musicshop.rs`: `self.music_shop_owned_marks = [select_all; MSHOP_OWNED_ROWS];` → `self.music_shop_owned_marks = [false; MSHOP_OWNED_ROWS];` | `no staged owned row survives unmarked` |

## Third wave: owned delete, two global notices, cart rows 2-5 (#916)

This wave reads four more non-DEAD rows from the Music Shop section of
`docs/parity/interaction-gap-inventory.md`: `0x1A20007A` (MUSICDELETE),
`0x1A200087` (CONFERENCE), `0x1A200088` (MESSENGER) and the four
remaining cart rows `0x1A01B061..0x1A01B064`. Version pin stays the
7.55 SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
All four are cases in the same dispatch procedure `FUN_004c7f70`
(`VA 0x4c7f70`, file `0xc7f70`). The complete function read is
`ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`;
this wave's instruction read of the dispatch front half is
`ev_9b2a0ff34598a25bd38f3c742f56aae3f56dae9d93186abbbb2815fcba00da22`
and its procedure inventory read is
`ev_84a112208423b267b97dadc9b10d6ef463f4ddac1d353de835ca0b2b294c77c4`.

The three chrome codes arrive through the second jump table. The
selector byte array at `VA 0x4ca728` (file `0xca728`) maps
`code - 0x1a200008` to a case index; the byte-array read is
`ev_9bacdf42152b52863be0c36e52d24e36537288ebe5893e3dfc45c027b73e3466`.
The case-vector entries at `VA 0x4ca70c..0x4ca727` (file
`0xca70c..0x4ca727`) are in
`ev_72054b1e4b684d219eb238b0bf7797be6dd5ebeee48dfaf2c9a5c8017bb3abed`
and `ev_4000979632c9d5a14ae2f81dfc222dea7457a272854d402686299d2a2543ea68`.
They send MUSICDELETE to `VA 0x4ca530`, CONFERENCE to `VA 0x4ca57a`
and MESSENGER to `VA 0x4ca592`; file offsets are those VAs minus
`0x400000` (`0xca530`, `0xca57a`, `0xca592`). The case-start instruction
reads are `ev_bbbeac4ae245e25f0c7cd4f9671d817bd68b2e4574e67bac73bebf6ceffb6ca1`,
`ev_5e61d7e5f9d9428062a86ffe625c4006d45cdb6eee4808c8b3562c78cb51f189`,
`ev_5b110be497fcf03087f065d04f3a2cf0fc1758743db8b3df5ba38b56b95ac272`
and `ev_131127acbdfa5898dc984ac8477bd80bd3baca94cd4b042ae268b691ca999e5b`.

### `0x1A20007A` — MUSICDELETE asks once, while a selection stands

Case body `VA 0x4ca530..0x4ca56f` (file `0xca530..0xca56f`). The arm
refuses the press while the scene word at `+0x448` is `1` (a transfer is
running). It then calls the vector-count helper `FUN_004fbd10`
(`VA 0x4fbd10`, file `0xfbd10`) and asks only when that count is not
zero. The helper reads the two words at `+0x88` and `+0x8c` as a
begin/end pair and divides their gap by the record stride `8`; an empty
begin word returns zero. On the asking path the arm posts UI-event type
`2` with the pressed code and the CP949 literal at `VA 0x64a5d4` (file
`0x24a5d4`) through `FUN_00478c90`, with no extra text. Those literal
bytes are
`bcb1c5c3c7d120c6c4c0cfc0bb20c1f6bfecb0dabdc0b4cfb1ee3f00`, which
decodes to `선택한 파일을 지우겠습니까?` (stored as
`MSHOP_MUSICDELETE_NOTICE`); read evidence
`ev_cfaeb4078970d65f5978837ae4b1d2475c24e07d5680b47fb452529844083afd`.
`FUN_00478c90` (`VA 0x478c90`, file `0x78c90`) packs the type in the
high word and the low 12 bits of the control code in the low word, copies
nonempty text, and hands the record to `FUN_0047edf0`.

The arm itself performs no deletion and sends no C2S frame. Its second,
confirmed press lives in a message arm that our tier-0 guard already
records; the runtime condition that approves it stays OPEN. Our shell
keeps the two-press notice state machine, clears the owned marks on the
confirmed press, and claims no file write. The live guard presses the
staged rect twice from boot and verifies both the notice and the mark
clear; it does not invent the exe's missing message condition.

The installed board stages `IDC_BUTTON_MSHOP_DOWN_START` (`0x1a20000e`)
and `IDC_BUTTON_MSHOP_MUSICDELETE` (`0x1a20007a`) on the same native
rect `(699,312,82,24)`. A first-hit-only pointer test always resolved
that rect to DOWN_START, so the player could not reach the delete arm.
`FUN_004c7d50` (`VA 0x4c7d50`, file `0xc7d50`) writes `0` to state
`+0x90` for tab `0x1a600076` and `1` for tab `0x1a600077`; read evidence
`ev_4899c84f8648d8535b71f8d95a46d73b9c9296dc7b6570bf8d4dd06414fd3d59`.
Our click path therefore resolves a DOWN_START first hit to MUSICDELETE
when the delete face is active and the staged delete rect covers the
point. Other faces and controls keep the first hit, so the earlier row,
pager and download guards stay unchanged. This is a shell disambiguation
of two staged codes on one rect, not a claim that the exe hit-tests that
way: the exe dispatches the code carried by its UI event.

### `0x1A200087` — CONFERENCE posts one id-only notice

Case body `VA 0x4ca57a..0x4ca591` (file `0xca57a..0x4ca591`). It calls
`FUN_00478c90(0x14, 0, 0, 0)`: type `0x14` with host `0`, no text and no
extra payload
(`ev_3e48dcd0e3a54ec8f5c4418b5caf72d3061f6f39216b3e17bcb8262181238811`).
There is no gate, no state read and no wire frame. The exe's source for
the id-`0x14` copy stays OPEN; our shell records the notice type with
host `0`. Host `0` is not a staged MusicShop rect, so the side pixels stay
unchanged. The live guard asserts the type and host `0`, so it fails if
the press stops posting the notice.

### `0x1A200088` — MESSENGER picks one of two notices after a lamp helper

Case body `VA 0x4ca592..0x4ca6c8` (file `0xca592..0x4ca6c8`). It first
calls `FUN_004d6890(0)` (`VA 0x4d6890`, file `0xd6890`), which writes `0`
to the state word at `+0x45c` and walks the two lamp codes
`0x1a500089`/`0x1a50008a`: for a solved lamp it turns the lamp off when
the argument was `0`, or frames it when the lamp's word at `+0x15c` is
zero. Then it reads two words at the global `DAT_007684d8 + 8` and
`DAT_007684d8 + 4`. When both are nonzero it posts id `0x15` with no
code or text. Otherwise it prefers the `+8` word: when that word is zero
it copies the literal at `VA 0x647dc0` (file `0x247dc0`) and posts type
`2` under control code `0x13200048`; when `+8` is nonzero but `+4` is
zero it copies the literal at `VA 0x647e08` (file `0x247e08`) and posts
type `1` with host `0`
(`ev_b39c081e19dc09e8f49620edcedb7bb1c120372dc1c391439f558f001b516531`).
The two byte reads are
`ev_b3d1f32dd1e4c4f954b756b011c8ae610e8f137f7d03381f39d3edba9344b5fa`
and `ev_b53bb18b626efd4db86767f63b39d3f7e841b8b81bf6f691e5359bd6ee48e71b`;
the first decodes to `메신져 서버와 연결이 되지 않았습니다.
 다시 연결을 시도하시겠습니까?`
(`MSHOP_MESSENGER_UNAVAILABLE_NOTICE`) and the second to
`메신져 정보를 로딩중 입니다.

잠시후 다시 시도해주세요.`
(`MSHOP_MESSENGER_LOADING_NOTICE`). The two global words are not pinned
to a live producer, so our shell stores the branch as an explicit
messenger state; the guard stages Disconnected and Loading and checks
both pinned strings and their hosts (`0x13200048` and `0`).

Helper reads for MUSICDELETE, MESSENGER and the UI-event packer are
`ev_0c84d8fe81c9e40b836a922f43f303d90919f25bc748ae959563981cde400ae9`.

### `0x1A01B061..0x1A01B064` — the other four cart rows use the same arm

The dispatch admits the inclusive range `0x1a01b05f..0x1a01b064` at
`VA 0x4c7ff6..0x4c8016` (file `0xc7ff6..0xc8016`) and sends every code
in that range to the case at `VA 0x4c8663` (file `0xc8663`). The case
resolves the pressed control through `FUN_0048bcf0`; a zero lookup does
nothing. Otherwise it reads the resolved row's word at `+0x68` and
16-bit word at `+0x64`, passes both to `FUN_0053b9b0`
(`VA 0x53b9b0`, file `0x13b9b0`), and refreshes with `FUN_004cf960`
(`VA 0x4cf960`, file `0xcf960`). `FUN_0053b9b0` builds a two-field
record from those values, finds it in the container at the caller's
`+0x8/+0xc`, and calls `FUN_0053c050()` only when the record sits in a
different slot; the return is ignored. `FUN_004cf960` computes five-song
pages from `FUN_0053bbb0`'s record count (`0x118` stride in the bag
helper), pulls an out-of-range page back by one, and labels the five
cart codes `0x1a01b060..0x1a01b064` with one-based slot numbers or blanks
them. Fresh helper reads: `ev_a4b3db522d21c4bccfc6c7a1ded1a29323a86dfe13316d0a5c4a337d7533ed3f`.
There is no price read, wallet write or wire frame on these presses.

Our shell maps all five codes to `MusicShopAction::CartRemove(slot)` with
a zero-based slot; the first wave already guards slot `0`. This wave's
guard fills five cart cells, presses slots `1..4` through their staged
rects, and checks that each picked song drops and the cart row re-inks
wire-quiet.

### Port and guard map (third wave)

| control | shell symbol | guard |
|---|---|---|
| `0x1A20007A` | `ScreenGame::click_music_shop` → `music_shop_action_with_face` → `MusicShopState::apply_action(MusicDelete)` → `post_notice` | `tier3_live_musicshop_music_delete_asks_then_clears_owned_marks_from_boot` |
| `0x1A200087` | `MusicShopAction::Conference` → `MusicShopState::apply_action` → `post_notice` | `tier3_live_musicshop_conference_posts_the_type_twenty_notice_from_boot` |
| `0x1A200088` | `MusicShopAction::Messenger` → `MusicShopState::apply_action` → `post_notice` | `tier3_live_musicshop_messenger_posts_both_pinned_branch_notices_from_boot` |
| `0x1A01B061..64` | `MusicShopAction::CartRemove(1..4)` → `MusicShopState::apply_action` | `tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot` |

### Red proofs (third wave)

All five ran from a clean tree with `scripts/mutate.sh`; each exited `101`
with `MUTATION RED`, an assertion failure and zero `error[` lines. Every
`--from` occurred exactly once, each `--to` compiled, and the script
restored and rebuilt the tree after the run.

| mutation command (abridged `--file`/`--from`/`--to`/`--test`) | exact assertion line |
|---|---|
| `game/mod.rs`: `&& self.music_shop.face() == MusicShopFace::Cart` → `... == MusicShopFace::Download` | ``assertion `left == right` failed: the first MUSICDELETE press must ask`` (`left: None`, `right: Some((DeleteFiles, 438304890))`) |
| `musicshop.rs`: `post_notice(DeleteFiles, MUSICDELETE_CODE)` → `let _ = MusicShopNotice::DeleteFiles;` | ``assertion `left == right` failed: the first MUSICDELETE press must ask`` |
| `musicshop.rs`: `post_notice(Conference, CONFERENCE_CODE)` → `let _ = MusicShopNotice::Conference;` | ``assertion `left == right` failed: the staged CONFERENCE rect must post the id-only notice`` (`left: None`, `right: Some((Conference, 438304903))`) |
| `musicshop.rs`: `post_notice(notice, MESSENGER_CODE)` → `let _ = notice;` | ``assertion `left == right` failed: the default MESSENGER branch must post the connection-lost notice`` |
| `musicshop.rs`: `retain(|id| *id != song_id)` → `retain(|_| true)` | `cart row 4 must drop its staged song` |

The four `DEAD` rows stay `NONE`. This wave does not touch SEARCH,
CASHFILLUP or the five tier codes: those already have tier-3 guards in
`live_input_legs.rs` from #528/#1210.

## Fourth wave: the search edit and the four arms it feeds (#916)

Pool check first. The Music Shop section of
`docs/parity/interaction-gap-inventory.md` held 12 `NONE` rows. Four are
`DEAD` (`0x1A000000`, `0x1A201010`, `0x1A502074`, `0x1A502075`) and stay
`NONE`. Seven already had a tier-3 leg in
`crates/recomp2jam/src/live_input_legs.rs` from #528 and #1210 but their
rows had never been flipped: SEARCH `0x1A20007C`, CASHFILLUP
`0x1A200009`, and the five tier codes `0x1A201011..0x1A201015`. This wave
re-reads those arms to pin them here and flips the rows; the one non-DEAD
row with no guard at all, the search edit `0x1A30007B`, gets the new leg.
Version pin stays the 7.55 SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.

The whole dispatch read used for the arms below is
`ev_683abb24e2519f11fdceb8d5a24fd1bd6a69cd658865351f05ce39f09cee5763`
(`FUN_004c7f70`, `VA 0x4c7f70`, file `0xc7f70`). Its instruction listing
stops at `VA 0x4c890c` and resumes at `VA 0x4c9e5e`: the case blocks that
only the byte jump table reaches are outside the function body Ghidra
recovered, so this wave decoded the two instructions it needed one address
at a time and cites those reads separately.

### `0x1A30007B` — the search edit has no case; the SEARCH arm reads its text

An `EDIT` control never reaches the click dispatch, and no 32-bit literal
for this code exists in mapped memory: a byte search for `7b 00 30 1a`
over `.text`, `.rdata` and `.data` found nothing
(`ev_b9cfb806afdde5b4f4b53805d7dd40ebbf6b6f99ccdb523e804e5b55c7a76344`).
The edit object arrives through the `.bnd` bind path, which is how the exe
finds every other archive control.

The SEARCH case `0x1a20007c` consumes it. `MOV EDX, dword ptr [EBP +
-0x718]` at `VA 0x4c8c3d` (file `0xc8c3d`) reloads the state pointer the
prologue saved, `MOV ECX, dword ptr [EDX + 0x1ac]` at `VA 0x4c8c43`
(file `0xc8c43`) loads the edit object out of state byte `+0x1ac`, and
`CALL 0x00517fb0` at `VA 0x4c8c49` (file `0xc8c49`) hands back its
character data into the stack slot at `EBP - 0x27c`. Evidence
`ev_0b03ec6294b0109bd01736d09da9408cdc69ed1c73e332016041391027f373fa`,
`ev_320ff138ab27c588ea0cc8f46e75455c9f5a0806f972cae3eabf0c7f27b35f64`,
`ev_bc93553aa825d3f87b275b5d98fa9ef2bf2f31ce842795143bf714541cb6c8b0`.

`FUN_00517fb0` (`VA 0x517fb0`, file `0x117fb0`) returns a pointer to the
object's text: when the word at `+0x78` is below `0x10` the characters
live inline at `+0x64` and that address is the answer, otherwise `+0x64`
holds the heap pointer and that is the answer. It first calls
`FUN_00519000` when the global `DAT_0077b4e4` equals the receiver. Read
`ev_4f3520ba794b143e07cab9deedb41b1c1a3dbc166ad5c25f654c97db2b96ab99`.

The case then compares that string with the query stored at byte `+0x254`
(`_strcmp`), and treats an empty edit as no query. With text it walks the
catalog vector with stride `0x1b4`, lowercases needle and title, tests
containment, and marks each match; on a hit it writes `0` to the page word
at byte `0x9c`, `1` to the search flag at byte `0x220` and rebuilds rows.
Nothing on the arm sends a wire frame or opens a web sheet.

Which staged code the object at `+0x1ac` carries stays OPEN (the bind path
is data-driven, not an immediate). So does the Windows focus question: the
exe's edit is a real control, and this read proves only that the SEARCH
press consumes its text. Our shell has no focus owner, so a character
typed while the board is open lands in the draft.

### `0x1A20007C` SEARCH — one case, two entry points

The code enters through the second jump table: `SUB ECX, 0x1a200008`
then a selector byte at `VA 0x4ca728` feeding `JMP [EAX*4 + 0x4ca6d8]`
(`VA 0x4c8037..0x4c8066`, file `0xc8037..0xc8066`). The case body starts
at `VA 0x4c8ace` (file `0xc8ace`) and is the read in the section above.
The port and its tier-3 leg predate this wave
(`live_music_shop_search_and_cashfillup_presses_follow_the_exe_arms_tier3`,
`docs/musicshop-search-cashfillup-statics.md`); the row is now `LIVE`, and
the edit leg below closes the last unguarded half of the same press pair.

### `0x1A200009` CASHFILLUP — one global lookup, then notice `0x12`

Case body `VA 0x4c82f7..0x4c832f` (file `0xc82f7..0xc832f`). It loads the
object at the global `0x76835c` (`VA 0x4c82f7`), calls `FUN_00556680(0)`
with that receiver at `VA 0x4c830b`, and only on a zero answer pushes
`0x12`, `0`, `0`, `0` into the UI-event writer `FUN_00478c90` at
`VA 0x4c832a` (evidence
`ev_5dd96bd6fc12c0622f2b62c7351a84ccb20377b1e6359a7d4536de7b2ce9f4b4`).
A nonzero answer leaves the press silent. There is no vtable send, no bag
read and no purchase opcode on this arm; the pinned charge-page shape our
shell stages is the message-hub path, not this press
(`docs/musicshop-search-cashfillup-statics.md`).

### `0x1A201011..0x1A201015` — the five tier codes write one selector byte

The dispatch bounds the family at `VA 0x4c801b` (file `0xc801b`, compare
against `0x1a201015`, above it the press leaves) and sends every code from
`0x1a201010` up to the arm at `VA 0x4c9f8f` (`JNC` at `VA 0x4c8027`). That
arm writes `1` to state byte `+0x53c`, zeroes `0x18` bytes at `+0x194`,
clears both preview plates and the six rank-header frames, then
`PUSH 0x6 / PUSH 0x1a201010 / PUSH code / CALL 0x0048c810`
(`VA 0x4ca073..0x4ca08e`) frames the six tier buttons. It writes
`code - 0x1a201010` — so `1..5` for these five rows — to state byte
`+0x538` at `VA 0x4ca0a2` (file `0xca0a2`), zeroes the page word at byte
`0x9c` at `VA 0x4ca0ae`, zeroes the search flag at byte `0x220` at
`VA 0x4ca0be`, frames the four box plates `0x1a500004..7` at tier `+ 1`,
and rebuilds the page count and five row texts through `FUN_004d3cc0` and
`FUN_004d4b10`. Evidence for the arm entry
`ev_1b9b8cd4ed67d2bcfdeca0f80cc221d1801b60bcf731e02d53b5bcaeef72d94f`, for
the upper bound `ev_aecc73f71a2dd3608ffadab416ac3c9de00088909be5cde4ba9816416447dc7b`.

The caption arm is separate: `FUN_004ca820` (`VA 0x4ca820`, file
`0xca820`) accepts the open interval `0x1a201010..0x1a201016`, formats one
of five literals — GOLD `VA 0x64a7ac`, BLACK `0x64a78c`, BLUE `0x64a76c`,
RED `0x64a748`, SILVER `0x64a730` (files `0x24a7ac`, `0x24a78c`,
`0x24a76c`, `0x24a748`, `0x24a730`) — and paints it through
`FUN_00513c60(text, 0, 0xfff9)`. Read
`ev_4f3520ba794b143e07cab9deedb41b1c1a3dbc166ad5c25f654c97db2b96ab99`.
**Superseded in part (#1225):** `FUN_00513c60` is the *floating tooltip*
painter, not a plate caption, so this function is the state's tooltip-text
slot (§ Seventh wave, `FUN_004ca820` is the tooltip-text slot). The guard
and the five literals below stand; only the word "caption" is wrong.

**Contradiction kept open.** This read shows the tier arm writing byte
`+0x538` (`VA 0x4ca0a2`). `docs/parity/coverage/music-shop.md`
§Tier selector calls `+0x538` the rank-table selector and says the arm
does not write it, while the same section calls the tier index `+0x14e`:
`0x14e` is the word index of byte `0x538`, so the two notes name one
field twice. Which label is right stays OPEN; this note does not silently
pick one.

### Port and guard map (fourth wave)

| control | shell symbol | guard |
|---|---|---|
| `0x1A30007B` | `o2jam_shell::route_key_event` → `ScreenGame::text_input` → `ScreenGame::push_music_shop_search_char` → `paint_music_shop_search` | `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot` |
| `0x1A20007C` | `MusicShopAction::Search` → `MusicShopState::apply_action` → `visible_rows` | `live_music_shop_search_and_cashfillup_presses_follow_the_exe_arms_tier3`, `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot` |
| `0x1A200009` | `MusicShopAction::CashFillup` → `MusicShopState::apply_action` → `post_cashfillup_notice` → `stage_cash_charge_web_request` | `live_music_shop_search_and_cashfillup_presses_follow_the_exe_arms_tier3` |
| `0x1A201011..15` | `MusicShopAction::Genre(_)` → `MusicShopState::apply_action` → `visible_rows` | `live_music_shop_tier_buttons_rebuild_the_rows_from_boot` |

The new leg boots through `boot_music_shop`, presses a genre rect to leave
the `NEW` entry face for the catalog face, types two letters through
`route_raw_key` (the shared window/headless key route), and asserts the
staged edit cell re-inks the draft over the pinned hint, that the SEARCH
press marks only the matching song, that the filtered board re-inks the
first staged row, and that no wire frame rides either press.

### Red proofs (fourth wave)

Both ran from a clean tree with `scripts/mutate.sh`; each exited `101`
with `MUTATION RED`, an assertion failure and zero `error[` lines. Each
`--from` occurred exactly once in the named file and each `--to`
compiled; the script restored the tree afterwards.

| mutation command (abridged `--file`/`--from`/`--to`/`--test`) | exact assertion line |
|---|---|
| `game/mod.rs`: `self.music_shop.push_search_char(typed);` → `let _ = typed;` | ``assertion `left == right` failed: both typed letters must reach the staged search edit`` |
| `paint.rs`: `let (text, ink) = if draft.is_empty() {` → `... if draft.is_empty() \|\| !draft.is_empty() {` | `the staged search edit must ink the typed draft over its hint` |

The four `DEAD` rows stay `NONE`. The seven rows this wave flipped were
already guarded; no second guard was written for them, so the statics
above are the pin those rows were missing, not a new port.

## Fifth wave: the EXIT plate's wire (#399)

The `OPEN` cell on `IDC_BUTTON_MSHOP_EXIT` (`0x1A200008`) said "no 5007
body pinned". A re-read of the arm settles it: the press sends one empty
`0x138f` (5007) and nothing else. Version pin unchanged.

### `0x1A200008` EXIT — cue, state request, one empty 5007

The code is the base of the second jump table. `SUB ECX, 0x1a200008`
leaves `0`, the selector byte at `VA 0x4ca728` (file `0xca728`) reads
`0`, and case vector entry `0` at `VA 0x4ca6d8` (file `0xca6d8`) is
`VA 0x4c8271` (file `0xc8271`). Selector bytes are
`ev_5951a5a24e8c2307d89ba2fee031c472d0837ac58c7bd6a09f65011ba0f61aaa`;
the case-vector dwords are
`ev_e1951db6ccf5b1eaca6e409b8726c82b541577e4007acdd67b34ef5e2e894453`;
the case bytes are
`ev_529b4b87ee887e5a0ac2e32965d1b7f69c4cd3e496c4b489ce15023ef768ad28`.

Case body `VA 0x4c8271..0x4c82a6` (file `0xc8271..0xc82a6`), in order:

1. It plays cue slot `0x23` with mode `0` through `FUN_00551870`
   (`VA 0x551870`, file `0x151870`) on the receiver held at the global
   `0x76832c`. The emitter answers `0` for any id at or above `0x34` and
   plays only a slot the `+0x34150 + id*4` cache holds; slot `0x23` is
   inside that `0x34`-entry table.
2. It asks for state `2` through `FUN_00478c50` (`VA 0x478c50`, file
   `0x78c50`) on the receiver at the global `0x762b44`. That helper
   stores its argument at `+0x54` and copies the current word `+0x50`
   into `+0x4c`; the My Room BACK plate and the item-shop BACK plate
   reach the same helper with the same argument.
3. It sends host message `0x138f` (5007) with a second argument of `0`
   through vtable slot `+0x5c` of the state object, then jumps to the
   shared epilogue at `VA 0x4ca6c8`. BUYITEM uses the same slot for its
   `0x1397` (5015) at `VA 0x4c84f4` (file `0xc84f4`,
   `ev_49aac664d63393f10d92e3cddf35bdb65b2747a6d57fa06e15736f56980fcbc5`),
   so the two shop exits share one send path.

Both callees were decompiled in one batch,
`ev_18573eb069b9cdf6536b737c692499067e53eaf8b2fe9f84c8d149a0dd28216e`.
The arm reads no bag, price, wallet or account field, and it posts no UI
event: the modal writer `FUN_00478c90` is not on this path.

### Port and guard

| control | shell symbol | guard |
|---|---|---|
| `0x1A200008` | `music_shop_action_at` → `MusicShopAction::BackToLobby` → `ScreenGame::click_music_shop` → `ScreenGame::leave_side` → `PendingOutbox::pending_exit_shop` → `OnlineSession::flush_exit_shop` → empty C2S 5007 | `tier3_live_musicshop_exit_sends_one_empty_5007_from_boot` (Tier 3), `music_shop_exit_cues_the_pinned_back_slot`, `music_shop_back_button_returns_and_queues_empty_5007` (Tier 0) |

`tier3_live_musicshop_exit_sends_one_empty_5007_from_boot` boots through
`boot_music_shop`, presses the staged EXIT rect through the pointer path,
asserts the side closed and the canvas repainted, then reads the frames
the recording gateway caught in one quiet window. It asserts the exact
sequence `[5007, 5028]` and both bodies empty. The `5028`
(`SyncCashPoint`) is our shell's own wallet refresh, the second send the
item-shop BACK row documents; the arm itself pins the 5007 only, and the
leg says so instead of crediting it to this case.

### Red proofs (fifth wave)

One run, from a clean tree with `scripts/mutate.sh`; it exited `101`
with `MUTATION RED`, an assertion failure and zero `error[` lines. The
`--from` occurred exactly once and the `--to` compiled.

| mutation command (abridged `--file`/`--from`/`--to`/`--test`) | exact assertion line |
|---|---|
| `game/mod.rs`: the music-shop BACK block's `self.outbox.pending_exit_shop = Some(o2jam_net::shop::ExitShop);` → `= None;` | `assertion left == right failed: the EXIT press must send its empty 5007, then the shell's wallet refresh` — `left: []`, `right: [5007, 5028]` |

## Sixth wave: the NEW plate is tier 0 (#916)

This wave reads the last `DEAD` row of the Music Shop section,
`0x1A201010` (`IDC_BUTTON_MSHOP_MS_NEW`). It is a switch case of the tier
family in `FUN_004c7f70` (`VA 0x4c7f70`, file `0xc7f70`), not an absent
arm; the earlier `DEAD` verdict rested on the second jump table, whose
byte for this code is the default `0x13`. Version pin stays the 7.55
SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.

### The dispatch admits `0x1a201010` before the jump table

In order, the dispatch compares the pressed code with the family's upper
bound `0x1a201015` at VA `0x4c801b` (file `0xc801b`,
ev_aecc73f71a2dd3608ffadab416ac3c9de00088909be5cde4ba9816416447dc7b);
a code above it leaves the family on `JA` at VA `0x4c8025`
(file `0xc8025`, ev_e6cd9623a82d3640fc29a5ae617cd3cd30580b33235cc7d8e70b01cb61d00261)
for `VA 0x4c806d`. It then compares the code with the family's base
`0x1a201010` at VA `0x4c8027` (file `0xc8027`,
ev_06e6853785285226360ba1108eb067a937ceb39bf4ddaaa0fde19d48123a70e6)
and takes the tier arm at VA `0x4c9f8f` (file `0xc9f8f`) on `JNC` at
VA `0x4c8031` (file `0xc8031`,
ev_ded20a06724b96e584e3f34befd8a2bfb3212be7318e8529216af7d56120b311).
The second jump table is only reached at VA `0x4c8059`, after that
branch (`SUB ECX,0x1a200008`, then `MOVZX EAX,[EDX+0x4ca728]`, then the
dword load from `0x4ca6d8`), so all six codes `0x1a201010..0x1a201015`
— NEW included — go to the one tier arm and never to a table case.

### The tier arm stores `code - 0x1a201010` at the tier word

The arm is `VA 0x4c9f8f..0x4ca140` (file `0xc9f8f..0xca140`), one body for
all six codes. In order:

1. It writes `1` to state byte `+0x53c` (VA `0x4c9f95`,
   ev_92f229d933643c8915fda41a7c9a2f795bb73956dc6c66b4742d7fa5dd1bef4b`).
2. It zeroes `0x18` bytes at `+0x194` through `FUN_005f1ef0` (`memset`),
   the six rank-header frame words (VA `0x4c9f9f..0x4c9fb5`; the call at
   VA `0x4c9fb0`, file `0xc9fb0`,
   ev_f452d64a36828752ba005af7551f5b61725bf4ae495a284ab6ca984e5cc0174e).
3. It turns the preview plate `0x1a200003` off through `FUN_0048bcf0` /
   `FUN_0050dd90` / `FUN_0042f560(0)`, and plate `0x1a500002` off through
   `FUN_0042f870(0,0)` when that plate was selected
   (VA `0x4c9fc2..0x4ca01c`).
4. It walks the six rank-header codes `0x1a20007e..0x1a200083` and turns
   each frame off through `FUN_0042f560(1)` (VA `0x4ca021..0x4ca071`).
5. It frames the six tier buttons through `FUN_0048c810(state, pressed
   code, 0x1a201010, 6)` (VA `0x4ca073..0x4ca08e`,
   ev_4e32eadc747bbfa9cead8cb0205148bfcb90c3d1422c72797b929f950a967b25).
6. It stores `code - 0x1a201010` at state word `+0x14e` (byte `+0x538`)
   at VA `0x4ca0a2` (file `0xca0a2`,
   ev_09d3fa9dccb52830d6ff4ae74f6777874565f8789b58578ccc149824892c20c8),
   so NEW stores `0` and GOLD..SILVER store `1..5`.
7. It zeroes the page word `+0x9c` (VA `0x4ca0ae`,
   ev_f945ca101ea9cda8e25bce734d34d7a6d5365acf01992eaf872c6ca9f7035cc2)
   and the search flag `+0x220` (VA `0x4ca0be`,
   ev_32b4095720c5f96b07a2ed2835dd157c21e4cf246ab13dfc9c594ecbf641891f).
8. It walks the four box plates `0x1a500004..0x1a500007` and, when a
   plate was selected, frames it at `state+0x538 + 1` through
   `FUN_0042f870` (VA `0x4ca0d1..0x4ca128`; the tier re-read is
   ev_159147b0317d0e4c7dd12c5d5fac18884d2a37ad6d13192f6a49d9b13cc76117).
9. It rebuilds the page count and the five row texts through
   `FUN_004d3cc0` (VA `0x4ca12a`) and `FUN_004d4b10` (VA `0x4ca135`),
   then jumps to the shared epilogue at VA `0x4ca6c8`.

The arm reads no bag, price or wallet word and sends no wire frame. It
does not ask which code arrived: every input of the six produces the same
writes with a different tier word, so `0x1a201010` is a tier press like
its five siblings.

### The caption arm is separate and excludes the base code

`FUN_004ca820` (VA `0x4ca820`, file `0xca820`) is reached as a registered
callback, not from the dispatch: the only reference to its address is the
handler-table entry at VA `0x64a560` (file `0x24a560`,
ev_4a1d33fdac90e5aa61775f984081f31bf960b8fea2ceb3443a6047e3a46b73d4).
The dwords around it (byte read of VA `0x64a500..0x64a59f`,
ev_a3c50b26a45961217744dc9d7c395647cc7239ee62a079fbc00fdbee1d0008f9) hold
the click dispatch `0x4c7f70` at VA `0x64a53c`, the tab arm `0x4c7d50`
at `0x64a540`, the preview/sort helper `0x4d2660` at `0x64a524`, and
`0x4ca820` at `0x64a560` — one handler table for one state. Its front compares the code with `0x1a201011` at
VA `0x4ca842` (file `0xca842`,
ev_b298c0f41338ca32807093d28cd7ec5b42c97a5a4bba279c376224ecb1c33d38)
and jumps to its tail on `JC` at VA `0x4ca84c`
(ev_b49f30c9a93f8cf0da7e03c51ce62bbf59da5531eacf22d207b0db88455fb657),
then compares with `0x1a201015` at VA `0x4ca852`
(ev_82af386471b634527f04fb9cdd0b7fc7b895e5c24d9376a79c2cac48ab5e000d)
and takes a case only on `JBE` at VA `0x4ca85c`
(ev_357ad510bf7816e1b5c875ac6e93cbf7c56d5a8b826ec7e9995c38b92565510a).
The tail (VA `0x4ca996..0x4ca9a3`) is the plain epilogue: stack cookie,
`MOV ESP,EBP`, `POP EBP`, `RET 4`. So `0x1a201010` stores tier 0 and
paints no caption; the five labelled codes store `1..5` and paint their
literal through `FUN_00513c60`.

### Port and guard map (sixth wave)

| control | shell symbol | guard |
|---|---|---|
| `0x1A201010` | `music_shop_action_at` → `MusicShopAction::Genre(New)` → `MusicShopState::apply_action` → tier store, page and search clear, `visible_rows`; the caption posts only when `tier_caption().is_some()` | `tier3_live_musicshop_new_plate_selects_tier_zero_from_boot` (Tier 3), `new_tier_button_stores_tier_zero_and_keeps_the_plate_caption_free` (Tier 0) |

The board already routed the code to the sibling path; the one behaviour
it got wrong was the caption. Our `Genre` arm posted
`MusicShopNotice::TierCaption(New)` whose text is empty, and the notice
painter fills the pressed control's rect, so the tier-0 plate carried a
notice fill the exe never paints. The port gates the post on the pinned
caption set. The tier-3 leg boots through `boot_music_shop`, stages one
per-bucket catalog, presses the staged GOLD rect, then the staged NEW
rect by its parsed code, and asserts tier 0, the one-based box frame,
the untiered row rebuild, no caption, an unchanged tier-0 plate and no
wire frame.

### Red proofs (sixth wave)

Four runs from a clean tree with `scripts/mutate.sh`; each exited `101`
with `MUTATION RED`, an assertion failure and zero `error[` lines. Every
`--from` occurred exactly once and every `--to` compiled.

| mutation command (abridged `--file`/`--from`/`--to`/`--test`) | exact assertion line |
|---|---|
| `musicshop.rs`: tier store `self.music_shop_genre_filter = genre;` → `if genre != MusicShopGenreFilter::New { self.music_shop_genre_filter = genre; }` (`new_tier_button_…` T0) | ``assertion `left == right` failed: the NEW plate stores tier 0 at state +0x14e`` — `left: Gold`, `right: New` |
| the same tier-store mutation, Tier 3 leg | ``assertion `left == right` failed: the staged NEW plate must store tier 0 at the tier word`` — `left: Gold`, `right: New` |
| `musicshop.rs`: caption gate `if genre.tier_caption().is_some() {` → `if genre.tier_caption().is_some() \|\| genre.index() == 0 {` (Tier 3 leg) | ``assertion `left == right` failed: the caption arm excludes NEW, so the press posts no caption`` — `left: Some((TierCaption(New), 438308880))`, `right: None` |
| the same caption-gate mutation, `new_tier_button_…` T0 | ``assertion `left == right` failed: the caption arm excludes no caption`` — `left: Some((TierCaption(New), 438308880))`, `right: None` |

## Seventh wave: the tier arm's rank-header wipe (#916 follow-up)

The sixth wave left one write of the same arm `OPEN`: the tier codes clear
"the six rank-header frame words at `+0x194`", and the note did not say which
word the rank header shares with the tier rebuild. This wave settles it: the
`0x18`-byte wipe is the **six rank-header direction words**, so every tier
press restarts all six headers ascending. Version pin unchanged: 7.55
SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
REA 6.10.1 with Ghidra 12.2, image base `0x400000`.

### The whole dispatch in one read

`FUN_004c7f70` (`VA 0x4c7f70`, file `0xc7f70`) came back complete as
`ev_0f5b55c3c30f82f8490950e968242219c904faab3a4c48209ac78fa115320eb1`, which
is the source of every case range below. The tier arm is the `else` branch
that the `JNC` at `VA 0x4c8031` reaches, `VA 0x4c9f8f..0x4ca140`
(file `0xc9f8f..0xca140`), one body for all six codes
`0x1a201010..0x1a201015`. In its own order it: writes `1` to the state byte
`+0x53c` (word `+0x14f`); memset `0x18` bytes at `+0x194` (dword index
`0x65`); turns the preview plate `0x1a200003` off; frames plate
`0x1a500002` at `0` when it resolved; walks `0x1a20007e..83` and writes `1`
to each header control's `+0x160`; frames the six tier buttons as a radio
group; writes `code - 0x1a201010` at the tier word `+0x14e` (byte `+0x538`);
zeroes the page word `+0x9c` and the search flag `+0x220`; frames the four
box plates `0x1a500004..7` at `tier + 1`; rebuilds through `FUN_004d3cc0`
and `FUN_004d4b10`.

### `+0x194` holds the six direction words, not frames

`FUN_004d5720` (`VA 0x4d5720`), reached from every header press through
`FUN_004d66b0` (`VA 0x4d66b0`, which picks one of the six vectors at
`+0x1c0 + tier word*0x10`), reads `*(state + 0x194 + index*4)` to choose its
comparator pair: a zero word sorts with one helper (`FUN_004d0f00`,
`FUN_004d08c0`, `FUN_004d09c0`, `FUN_004d11d0`, `FUN_004d12f0`), a nonzero
word with its partner (`FUN_004d1000`, `FUN_004d0870`, `FUN_004d0910`,
`FUN_004d11a0`, `FUN_004d12a0`). It then flips that word between `0` and `1`
and rebuilds the five rows through `FUN_004d4b10`. So the array is a
direction word per header, exactly the field our shell already keeps as
`music_shop_rank_sort_descending`, and the arm's wipe resets it.
Evidence `ev_59e04b55695b3882461dd4e57d46dab4e7e1ebde7af09184926734402c36c7eb`
(same batch as the two rebuilds and `FUN_004d6930`).

The two header presses also settle the selector: for the 3KEY header the same
routine writes `6` to the tier word and works on the vector at `+0x234`;
for 7KEY it writes `7` and uses `+0x244`; TITLE/DIFF/BPM/PRICE keep the tier
word and use the vector `FUN_004d66b0` chose from it. In other words the tier
word is the row-view selector itself, so the tier arm's write of
`code - 0x1a201010` replaces whatever rank table a header press recorded.
Our `music_shop_rank_key` mirrors that selector and must drop with it.

**Contradiction kept open.** The sixth wave called `+0x194` "the six
rank-header frame words", and `docs/musicshop.md` §sort calls the same array
"rank words at `+0x194 + index*4`". This read supports the second: the values
steer a sort comparator and the frames are separate per-control words at
`+0x160` (`FUN_0042f560`, `VA 0x42f560`, a plain setter). The sixth-wave
phrase is superseded by this read, not silently: the frame claim needs a
reader of `+0x160` that this lane did not decompile.

### `+0x53c` is a transient, cleared inside the same rebuild

`FUN_004d4b10` (`VA 0x4d4b10`) passes `*(state + 0x53c)` as the second
argument of `FUN_00521350` (`VA 0x521350`) for each of the five row texts,
and after the fifth slot it stores `0` there. With a nonzero argument,
`FUN_00521350` first walks the row panel's whole item list through
`FUN_00522760` (`VA 0x522760`) before it refills the `0x15` cells. So the
byte is a one-shot "reset the row panel" request, consumed and cleared by
the rebuild the arm calls. Our painter derives the row cells on every frame
and keeps no row-panel item list, so the transient has no counterpart here:
the tier arm's write is net zero by the end of the same press, and no
observable exists for it in our staging. A dead constant would not pin it
(`scripts/pin-audit.sh` defect 2), so this note records the negative instead.
The pager arms (`0x1a20000a`/`0x1a20000b`) and SEARCH (`0x1a20007c`) write
the same byte before their own rebuild; their read above is the same.

### Which effects our port already had, and which it skipped

| exe effect (tier arm) | our port before this wave |
|---|---|
| `1` at `+0x53c` | skipped — no observable, net zero (above) |
| memset `0x18` at `+0x194` | **skipped** — the six direction words were kept |
| preview plate `0x1a200003` off, `0x1a500002` framed at `0` | ported (`clear_page_plates`, #814; the second plate has no staged element) |
| `1` at each header control's `+0x160` | skipped — no per-control frame state; the six headers paint their baked face (`MUSIC_SHOP_BAKED_CHROME_CODES`) |
| six tier buttons as a radio group (`FUN_0048c810`, `VA 0x48c810`, one flag per button through `FUN_004f72b0`/`FUN_004f72e0` on control word `+0x60`) | partial — the pressed selector is ported, the per-button flag is not modelled |
| tier word `code - 0x1a201010` at `+0x14e` | ported (`music_shop_genre_filter`) |
| page `+0x9c` and search flag `+0x220` zeroed | ported |
| four box plates framed at `tier + 1` | ported (`music_shop_frame_index`) |
| row rebuild (`FUN_004d3cc0`, `FUN_004d4b10`) | ported (`visible_rows`, `list_pages`) |

This wave ports the one row our port got wrong: the direction-word wipe, plus
the rank-key drop the tier write implies. The control-level writes
(`+0x160`, `+0x60`) stay OPEN with the rest of the baked-chrome presentation
gap; their next evidence step is a reader of `+0x160` and a captured pressed
tier plate.

### Port and guard map (seventh wave)

| effect | shell symbol | guard |
|---|---|---|
| memset `+0x194` | `MusicShopState::clear_rank_header_directions` → `music_shop_rank_sort_descending` → `visible_rows` | `tier_press_restarts_the_six_rank_header_directions_ascending` (Tier 0), `tier3_live_musicshop_tier_press_restarts_the_rank_headers_from_boot` (Tier 3) |
| tier write replaces the rank selector | `MusicShopState::apply_action(Genre)` → `music_shop_rank_key` | same two guards |

The Tier 3 leg boots through `boot_music_shop`, stages a two-song GOLD
bucket, presses the staged TITLE header (the live producer of a flipped
direction word), then presses the staged GOLD plate again. It asserts the
rank key dropped, all six words back to zero, the bucket re-ordered
ascending, and the staged first row re-inked at three frame times; no wire
frame rides either press.

### Red proofs (seventh wave)

Three runs from a clean tree with `scripts/mutate.sh`; each exited `101`
with `MUTATION RED`, an assertion failure and zero `error[` lines. Every
`--from` occurred exactly once and every `--to` compiled.

| mutation command (abridged `--file`/`--from`/`--to`/`--test`) | exact assertion line |
|---|---|
| `musicshop.rs`: `self.clear_rank_header_directions();` → `let _ = MSHOP_RANK_HEADER_COUNT;` (Tier 0) | ``the tier arm wipes state +0x194, so header 0x1a200080 restarts ascending`` |
| the same wipe mutation, Tier 3 leg | ``the tier arm wipes state +0x194, so header 0x1a200080 restarts ascending`` |
| `musicshop.rs`: the rank-key drop `self.music_shop_rank_key = None;` → `let _ = ();` (Tier 0) | ``assertion `left == right` failed: the tier word write drops the rank table selector`` — `left: Some(438304899)`, `right: None` |
| the same rank-key mutation, Tier 3 leg | ``assertion `left == right` failed: the tier word write drops the rank table selector`` — `left: Some(438304896)`, `right: None` |
| `side.rs`: `MSHOP_RANK_HEADER_COUNT: usize = 6` → `= 5` (Tier 0) | ``the PRICE header press flips the sixth direction word`` |

### `FUN_004ca820` is the tooltip-text slot, not a plate caption (#1225)

The sixth wave left one word wrong: it called `FUN_004ca820` a *caption* arm
and its paint surface a case plate. The caller chain says otherwise. The
function is vtable entry `+0x44` of `CStateMShop::vftable` (VA `0x64a51c`,
file `0x24a51c`), the class's **tooltip-text method**, and the surface it
paints is the floating tooltip window, not a shop plate.

#### The table is the class vtable, and its base is `0x64a51c`

`FUN_004c6760` (VA `0x4c6760`) is the state constructor. It stamps
`CStateMShop::vftable` at the object's first word and again at `+0x3c` (the
sub-object the message adapter recovers as `this - 0x3c`), then runs twelve
member constructions through `FUN_00452d70`. The immediate resolves to `0x64a51c`
(`0x1ca56400`, two hits: `VA 0x4c67a8` in the constructor and `VA 0x4c6a46`
in the destructor half `FUN_004c6a10`), and `address_name` at that address
returns `CStateMShop::vftable`. Evidence
`ev_f24d9b7174171cee99c2016b9d3f971699ae94faf0ee0a71c2b24f171373bc93`
(dossier), `ev_b8d1806e3e4ad6fcab6314a449f17fb2e4f9b803f1a4b34980716492f3e8c0fe`
(the two stamp sites). One caller reaches the constructor,
`FUN_00477990` (`ev_63ba03df04d4cc7115b7a56f4d7862d665398804875538e4cb53869b0aecf7bf`).

The 176 bytes at `VA 0x64a4e0` (file `0x24a4e0`,
`ev_d1e512d0b845434f62ead5c81cc25e69056a9981d55d48f149e65b38f2e87ae9`) read
as five doubles `0.95/0.9/0.8/0.7/0.3` (the grade thresholds, closing at
`0x64a507`), then the five words `0x6674c4`, `0x4d87f0`, `0x48c130`,
`0x48c2f0`, `0x66746c` at `0x64a508..0x64a51b` — the shared message adapter
and its sibling sit in that run, the same pair the Room's sink table carries —
and then the vtable:

| slot | VA | entry | what it is |
|---|---|---|---|
| `+0x00` | `0x64a51c` | `FUN_004c69e0` | scalar destructor (`FUN_004c6a10`, then `free` on flag bit 0) |
| `+0x04` | `0x64a520` | `FUN_004c7240` | not read in this lane |
| `+0x08`, `+0x0c`, `+0x18`, `+0x1c` | `0x64a524`.. | `FUN_004065a0`, `FUN_00409860`, `FUN_00409f20`, `FUN_00409f30` | the four shared helper entries the Room table carries at the same slots; not read here |
| `+0x10` | `0x64a52c` | `FUN_004c6d70` | shop entry: catalog gate `FUN_0048a060`, `#-6000004` on refusal, plate and row build |
| `+0x14` | `0x64a530` | `FUN_004ca9e0` | per-frame: one 1000 ms timer on `+0x444`, then `FUN_004ceb70` |
| `+0x20` | `0x64a53c` | `FUN_004caa20` | control-notify dispatch (`kind 2`, sub-codes `9`, `0xf`, `0x7a`, `0x88`), then the base handler `FUN_0048c360` |
| `+0x24` | `0x64a540` | `FUN_0048c570` | not read in this lane |
| `+0x28` | `0x64a544` | `FUN_004c7f70` | the click dispatch |
| `+0x2c` | `0x64a548` | `FUN_004c7d50` | the tab/face dispatch |
| `+0x30`..`+0x3c` | `0x64a54c`.. | `FUN_00489eb0`, `FUN_00489ec0`, `FUN_00489ed0`, `FUN_00489ee0` | the shared stubs the Room table carries at the same slots |
| `+0x40` | `0x64a55c` | `FUN_004cb2b0` | UI message handler (`0x10000004..8`, `0x1bbd`, `0x1bbe`, `0x7ed`, `0x1398`, `0x20000001..5`) |
| `+0x44` | `0x64a560` | `FUN_004ca820` | **tooltip text for a control code** |
| `+0x48` | `0x64a564` | `FUN_004ca800` | tooltip clear: `FUN_005141c0(0)` |
| `+0x4c`, `+0x50` | `0x64a568`.. | `FUN_004ca7f0`, `FUN_004ca9c0` | empty |
| `+0x54`, `+0x58` | `0x64a570`.. | `FUN_00489f40`, `FUN_00489f50` | not read in this lane |
| `+0x5c` | `0x64a578` | `FUN_004cb140` | the `CMsg` wire builder (empty `0x138f` / `0x1397`) |

Two of these entries are confirmed from bodies rather than from a
neighbour's shape. The UI message handler sends `0x1a20005f` through
`*(*state + 0x28)`, and `+0x28` is `0x4c7f70` at `0x64a544`
(`ev_86657bea500a957ae1f5c278e28d472ab0fd3dff833db386291133b397f9fabc`).
The entry body and the UI message handler both write the per-code word array
at `+0x370` (word index `+0xdc`), so the two slots serve one object.

Three of the sixth-wave entry offsets are 8 bytes low: that read put the
click dispatch at `0x64a53c`, where the word is `0x4caa20` (the
control-notify slot); the tab arm at `0x64a540`, where it is `0x48c570`; and
`0x4d2660` at `0x64a524`, where it is `0x4065a0`. Its `0x4ca820` at
`0x64a560` was right. This read supersedes those three offsets; the behaviour
named for them does not change.

#### The slot runs on the tooltip-text message, never on the press

`FUN_0048c130` (VA `0x48c130`) is the shared state-message adapter: it takes
`(kind, arg, arg, sub)` and forwards onto the state's vtable, recomputing the
object base as `this - 0x3c`. Its `kind 4` arm calls `*(vtbl + 0x44)` with the
single argument, and its `kind 5` arm calls `*(vtbl + 0x48)` with the same
single argument. `kind 4` is the tooltip-text request and `kind 5` its clear;
the other arms are the click (`0x28`), tab (`0x2c`), UI-message (`0x40`),
scroll (`0x54`/`0x58`) and misc slots. Evidence
`ev_da70d016b81407f52a0a708d4c2cf99c88349c4f870b747a4adff6a738040ddb`.

A fixed-offset call of `+0x44` exists nowhere in the image: the searches for
`FF 51 58`/`FF 50 58`/`FF 52 58`/`FF 53 58`/`FF 56 58`/`FF 57 58`/`FF 55 58`
and for the disp32 forms at `+0x44` return no site in `.text` other than one
unrelated `[eax+0x58]` load. So the slot is reached only through the adapter
(`ev_c78cbbfd115a711ac99ceaee4d5d39ecbbf0c0791222d51ac04a201812226d86`,
`ev_d98548639c4e15c132cb40d3f006a9093535cde0342ae56fca76b9487debaea0`), and
the adapter itself has no direct caller — it is stored in a table
(`ev_ef41245d52472646642595117f3c425838e16a955455e53f83b9555e869cf8a5`).

#### The surface is the floating tooltip, not a plate

`FUN_00513c60` (VA `0x513c60`) is the painter the slot calls, with the tooltip
object in `ECX` — the global at `0x7683e4`, not the shop state. In its own
order it: measures the text (6 px per printable byte, `0xc` px per pair of
non-ASCII bytes) into width word `+0x390` and line height `0x11` at `+0x394`;
wraps past `0xbe` px and re-flows the width over an 8-bit class mask; clamps
the box against the 800x600 surface (`799`, `0x244`, `0xbe`, `599`; pull-ins
`-0x32`, `-100`, `-200`); moves it to the cursor read from `+0x3a4`/`+0x3a8`
and offsets it by (10, 0x1e), or by (0x20, 0x34) when the app reports its
two-part cursor state; fills the box rect through `FUN_0042ccb0`, inks the
text through `FUN_00430430` and outlines it through `FUN_004305a0`; and
re-packs the ink word when `FUN_00415cc0` reports app mode `0xf`. Evidence
`ev_c2ff9316bcaa5f3ff5d0ac2ef2f3bffaab37eab2db8d35ae1041b9a1fbbdfefc`;
the tooltip global's readers and writers
`ev_fb2a18be4b0e28684aa626eba7761d67398c647bcb1a673fb406270c92b663c0`.

Three reads put the slot's meaning beyond doubt:

- the same painter's five direct callers are `0x43e110`, `0x4905b0`,
  `0x4a4960`, `0x4b8a80` and `0x4ca820`; `0x4905b0` is the Room's `+0x44`
  slot, so the painter serves one tooltip-text slot after another, and the
  other three carry the same shape
  (`ev_ef993df924b61415322112c88d4c5a84402f01a0e671537b63713a1d1212a11e`);
- the Room's slot `FUN_004905b0` has the identical shape — switch on the
  control code, then one painter call per literal at ink `0xfff9` — for its
  four chat tabs, which nobody calls captions;
- the tooltip clear `FUN_005141c0(0)` has 13 callers, among them the music
  shop's `+0x48` (`0x4ca800`), the Room's (`0x490660`) and the neighbours
  `0x4a7680`/`0x4b8b70` that sit beside their states' tooltip slots
  (`ev_c2ff9316bcaa5f3ff5d0ac2ef2f3bffaab37eab2db8d35ae1041b9a1fbbdfefc`).

`FUN_004ca820` itself never touches the shop state: the `this` it receives is
spilled and never read, so its only effect is the painter call. The five
literals are genre-bucket hints (CP949, one phrase each), not tier names:

| code | literal VA (file) | gist of the phrase |
|---|---|---|
| `0x1a201011` | `0x64a7ac` (`0x24a7ac`) | "every genre, only the top-level O2Jam songs, hand-picked" |
| `0x1a201012` | `0x64a78c` (`0x24a78c`) | "songs for the true O2Jam maniac" |
| `0x1a201013` | `0x64a76c` (`0x24a76c`) | "a best collection of popular songs" |
| `0x1a201014` | `0x64a748` (`0x24a748`) | "pop-style self-made songs produced in O2Jam" |
| `0x1a201015` | `0x64a730` (`0x24a730`) | "songs of assorted other genres" |

Evidence for the five literals:
`ev_c9f3b042b6e52845729a62c7519090298a9ed5f2e04a77d4fe0a191408e8b6d1`,
`ev_46105259336d6a3dd1a4dafa654d834b70ad8c29f9481893f97b78ac03010a10`,
`ev_16df6707479fcf8fe98de5d44c95f13e4d92033985d267e13237c5295f8a57fd`,
`ev_8a851bdaedad6520f7a814f0febb07490391b028bfd5286b7f70b0249b9225c9`,
`ev_0acfeb7137641e2c8a4063a808bf08fa9839626b810c19ad78c76d83f8d3cf0e`.
Two of our constants differ from the exe text by their last word: RED carries
`…가요풍의 자작곡` at `0x64a748` where `MSHOP_RED_TIER_CAPTION` says
`…가요풍의 곡들`, and SILVER ends `…장르의 곡` at `0x64a730` where
`MSHOP_SILVER_TIER_CAPTION` appends `들 입니다`. Recorded, not changed here
(no behaviour rides them while the slot is unpainted).

#### Verdict: NEW never paints a caption

`FUN_004ca820` keeps the base code out twice over, so nothing can print for
`0x1a201010` even if the guard were bypassed:

1. the front compares the code against `0x1a201011` (VA `0x4ca842`) and jumps
   to the tail at `VA 0x4ca996` while it is below (VA `0x4ca84c`), then
   against `0x1a201015` (VA `0x4ca852`) and leaves above it;
2. past that guard it subtracts `0x1a201010` and then one more
   (VA `0x4ca866`, `VA 0x4ca884`), keeps the result only while it is at most
   `4` (VA `0x4ca88d`) and indexes a five-entry jump table. The base code
   leaves `-1`, which misses the table. The family holds **five** literals,
   one per labelled tier, and none for the base code.

Evidence for the whole body, guard arithmetic included:
`ev_4d25122a506e4772fe46c42d56791a98c413e9d2ae170db1598c437fd338cca2`.

**Answer to #1225: NEW never paints a caption, from this path or any other.
The only reference to `FUN_004ca820` in the image is the vtable word at
`0x64a560` (`ev_4a1d33fdac90e5aa61775f984081f31bf960b8fea2ceb3443a6047e3a46b73d4`,
`ev_132242fa114e23c7450bffad22d64fc0005b8e7e0fd1964dfbdbc9e0e014fc53`), so
there is no second route. The question is closed, and no port ticket is cut
for a NEW caption.**

#### What this changes for the port

Our `Genre` arm already gates the post so `NEW` sends nothing
(`tier_caption().is_some()`). Under this read the remaining five codes paint
nothing on the *press* either: the exe's surface is the floating tooltip on a
`kind 4` request, and the tooltip is not part of the press arm. Our shell
instead posts `MusicShopNotice::TierCaption(genre)` and the notice painter
fills the pressed control's rect — a behaviour no exe path backs. The literals
themselves are right, so the fix is the surface, not the strings.

OPEN here, with the next evidence step: which code posts the `kind 4`
tooltip-text request for a hovered control (the poster was not decompiled in
this lane; next step: xrefs of the queue writer that carries a control code
with kind `4`, or one live hover read of the tooltip object's text at
`0x7683e4`). Until that lands the tooltip is not modelled and the notice post
for the five labelled tiers stays as it is; the guard for `NEW` needs no
change.

**Superseded in part by the eighth wave:** the press-time notice post is gone
(#1243 — the arm's call list carries no notice writer), and the poster hunt
narrowed to a computed notify or the UI-event queue. The `NEW` verdict stands.

## Eighth wave: the press paints nothing, two literals fixed, the poster OPEN (#1243)

Three questions this wave, in ticket order: does the tier PRESS paint anything,
are the five hint literals byte-correct, and where is the `kind 4` poster.

### The tier press arm calls no text writer and no notice

Instruction scan of the family arm and its tail, `VA 0x4c9f80..0x4ca0df`
(file `0xc9f80..0xca0df`, evidence
`ev_8b1c0b245ef6bf9daa43683b4fc295ad0d861997eadb9a756ce65749c4c88260`) and
`VA 0x4ca0d0..0x4ca20f` (file `0xca0d0..0xca20f`, evidence
`ev_ebba050d3cf504f25b14b8f6d5a4911d594be41f925f12e263ae1c8bc67f4ac2`).
The arm's relative calls, in address order, resolve to:

| site (VA) | callee | what it does here |
|---|---|---|
| `0x4c9f85` | `FUN_004d3cc0` | page count / row rebuild, as the sixth wave recorded |
| `0x4c9fb0` | CRT `memset` | zeroes `0x18` bytes at `+0x194` |
| `0x4c9fcd`, `0x4c9ff7`, `0x4ca052`, `0x4ca0f0` | `FUN_0048bcf0` | control lookup by code |
| `0x4c9fd4`, `0x4c9ffe`, `0x4ca059`, `0x4ca0f7` | `FUN_0050dd90` | selected-state read |
| `0x4c9fe7`, `0x4ca06c` | `FUN_0042f560` | plate off |
| `0x4ca01c`, `0x4ca123` | `FUN_0042f870` | second plate |
| `0x4ca08e` | `FUN_0048c810` | frames the six tier buttons |
| `0x4ca130`, `0x4ca13b` | `FUN_004d3cc0`, `FUN_004d4b10` | rows and page texts |

There is no call to the UI-event writer `FUN_00478c90`, no message-sink call,
and no painter call anywhere in the range. So the tier press relights plates
and rebuilds rows: it paints no text on any plate and posts no notice. The
shell arm that posted `MusicShopNotice::TierCaption` had no exe path.

### The literals, byte for byte

| tier | code | VA (file) | CP949 bytes end | shell const |
|---|---|---|---|---|
| GOLD | `0x1a201011` | `0x64a7ac` (`0x24a7ac`) | `...곡만 엄선` | `MSHOP_GOLD_TIER_HINT` |
| BLACK | `0x1a201012` | `0x64a78c` (`0x24a78c`) | `...위한 곡` | `MSHOP_BLACK_TIER_HINT` |
| BLUE | `0x1a201013` | `0x64a76c` (`0x24a76c`) | `...베스트 콜랙션` | `MSHOP_BLUE_TIER_HINT` |
| RED | `0x1a201014` | `0x64a748` (`0x24a748`) | `가요풍의 자작곡` | `MSHOP_RED_TIER_HINT` |
| SILVER | `0x1a201015` | `0x64a730` (`0x24a730`) | `장르의 곡` | `MSHOP_SILVER_TIER_HINT` |

`0x64a730` read 32 bytes (evidence
`ev_c01ea9944e8eaef9e7943f8a955138511c6a498eb6b59a84b1b587e61499f329`), RED
36 bytes (`ev_b315e7260d72f259a027155190a41e10d49e367946b03879e75ee80e86ef9425`).
GOLD, BLACK and BLUE decode to the shell text unchanged; the wave-7
five-literal evidence (`ev_c9f3b042b6e52845729a62c7519090298a9ed5f2e04a77d4fe0a191408e8b6d1`,
`ev_46105259336d6a3dd1a4dafa654d834b70ad8c29f9481893f97b78ac03010a10`,
`ev_16df6707479fcf8fe98de5d44c95f13e4d92033985d267e13237c5295f8a57fd`) is
the pin for that half. The shell carried `곡들`
where RED ends `자작곡`, and `곡들 입니다` where SILVER ends `곡`; both are now
the exe text, and the five strings live in one order-pinned table
`MSHOP_TIER_HINTS` indexed by `MusicShopGenreFilter::tier_bucket`.

### Correction: `+0x3c` holds the sink table `0x64a50c`, not `0x64a51c`

The seventh wave read the constructor `FUN_004c6760`'s two stamps as one
immediate `0x64a51c` in both places. The bytes at `VA 0x4c67a0` (file
`0xc67a0`) say otherwise: the first store writes `0x64a51c` to `[obj]` and the
second writes `0x64a50c` to `[obj+0x3c]` (evidence
`ev_c746e3cdae308d163e23a353c5be13c97b4aa05ca4e387f21b28b2bf61c9f17e`). The
three-entry table at `0x64a508..0x64a51b` then reads, as words,
`0x6674c4`, `FUN_004d87f0`, `FUN_0048c130`, `FUN_0048c2f0`, `0x66746c`
(evidence `ev_cdbf6a44e70514132648a0e0a27401a0c92fc064f64a53aeac9455dbe55bed12`),
so the sink table is `0x64a50c..0x64a514` — `FUN_004d87f0`,
`FUN_0048c130`, `FUN_0048c2f0`, the same three-entry shape the Room carries at
`0x647bb0` — and the two statics beside it are neighbours, not entries. Entry
`+0x04` is the adapter, exactly as the Room's shape predicts.

### What a `kind 4` post must look like, and why no site has it

A post through the sink is `sink = [state+0x3c]`, then a call of `[sink+0x04]`
with `ECX = state+0x3c`; the adapter recovers the state as `this - 0x3c`. The
Room's own paging post at `VA 0x48fa55` is that shape. Searching `.text` for
the shape (`mov r,[r+0x3c]; mov r,[r+4]; call r`, and every `call [reg+4]`
form) returns nine sites in three functions only:

| site (VA) | function | what it posts |
|---|---|---|
| `0x48fa55`, `0x48fa9d` | `FUN_0048f3a0` | the room chat edit's paging keys, kinds `0xd`/`0xe` |
| `0x4b93bc`, `0x4b940a` | `FUN_004b8d00` | the same shape for four more keys |
| `0x5138b5` | `FUN_00513870` | the `CCToolTip` teardown helper |

Evidence `ev_bc14b230b8e6665080c7b977d038ed5ef6616fba7edddeea6eab802d7003e9a1`
(the nine sites). The direct `call [reg+4]` form does not occur in game code at
all: the sweeps for `ff 50 04` (`ev_6cccb113a86ead8dc982885349623111b41fcac939c0d11842b90d4659b2849c`,
9 sites), `ff 51 04` (`ev_ddb1ba7fac44449594006ed772b1d5c9666703f254ca87b4716fbee7114d9900`,
7), `ff 52 04` (`ev_20b6bc67c7648ed03ef92a6b77b05a063ec6f711a3047207876226c81ad76261`,
10) and `ff 56 04` (`ev_d0390a04caf4fbfe2471915d941cc06de29de0aeba5b5e29f361b72498755ad1`,
1) all land at `0x5d0000` or above, the CRT region. None of the nine sink sites
carries kind `4`, and none sits in a mouse or frame path, so no static site
posts the tooltip request.

Ghidra names the tooltip class `CCToolTip`: constructor `FUN_00513500` (VA
`0x513500`) stores itself into the global `0x7683e4`, destructor half
`FUN_00513590` clears that global after `FUN_00513870`. The class identity does
not name the trigger.

### Verdict: the poster is computed, so the trigger needs a live read

Two candidates survive, and both need one observation to settle:

1. **The UI-event queue.** `FUN_00478c90` (VA `0x478c90`) builds a 0x110-byte
   record whose first word is `type << 16 | argument & 0xfff` and whose second
   word keeps the full argument, then posts it through `FUN_0047edf0`. The
   CASHFILLUP arm's type `0x12` equals the sink sibling's `0x12` arm, so a
   queue type plausibly *is* a sink kind. No direct `push 4` site aims at that
   writer in game code, but a poster that materialises its arguments elsewhere
   is not excluded by that scan.
2. **A computed notify in the widget framework.** The adapter is reachable
   only through the per-class sink tables, which are data; a framework that
   calls entry `+0x04` through a pointer it computed loads no static callee,
   and neither the adapter's 17 data references nor the painter's five callers
   name a mouse path.

Next evidence step — one rig hour, not a port: hover a labelled tier in the
7.55 Wine client and read the tooltip object at `0x7683e4` (its size words at
`+0x390`/`+0x394` and the text behind `FUN_004089f0`), or read the tier plate's
rect before and after a move away. A non-empty tooltip text after a hover
settles candidate 1 or 2 by pointing at the queue record that carried the code.
Until then the hover tooltip stays **OPEN** and unmodelled (#1243).

### What the port does

- **Press:** the `Genre` arm posts nothing; `MusicShopNotice::TierCaption` is
  deleted. Guards: the five tier button guards (T0) and the live tier-3 leg,
  which asserts zero pixels of the pinned notice band tone
  (`MUSIC_SHOP_NOTICE_TONE`) inside the pressed plate's staged rect before and
  after the press, then asserts the board holds no notice.
- **Literals:** `MSHOP_TIER_HINTS` pinned by
  `tier_hints_match_the_exe_literals_byte_for_byte`.
- **Hover:** not ported; the poster is OPEN above.

### Red proofs (eighth wave)

Both ran from a clean tree with `scripts/mutate.sh`; each exited `101` with an
assertion failure and no `error[` line.

| mutation (abridged `--file`/`--from`/`--to`/`--test`) | exact assertion line |
|---|---|
| `side.rs`: `MSHOP_RED_TIER_HINT` `...자작곡` -> `...곡들` / `tier_hints_match_the_exe_literals_byte_for_byte` | ``assertion `left == right` failed: Red must carry the exe literal for its tier code`` — `left: "…가요풍의 곡들"`, `right: "…가요풍의 자작곡"` |
| `musicshop.rs`: the `Genre` arm's `MusicShopEffect::None` -> a `post_notice` on the pressed code / `gold_tier_button_…` and the live tier-3 leg | ``assertion `left == right` failed: tier 1: the exe paints these hints in a floating tooltip, so the pressed plate carries no caption fill`` — `left: 1235`, `right: 0`; T0: ``the tier press frames plates and rebuilds rows only…`` `left: Some((EmptySearch, 438308881))`, `right: None` |

## Rig batch 2 (2026-12-09) — tier-hint hover (#1284)

Stopped-state read not obtained this batch: no hover frame on a labelled
tier (GOLD..SILVER) was captured, so tooltip global 0x7683e4
(+0x390/+0x394) was not read. Verdict: OPEN. Statics already exclude the
press path (FUN_004c9f8f calls no text writer); a non-empty tooltip
after hover would settle hover delivery, but the read was not obtained.
Findings: ~/scratch/rig-batch2/findings.md.
