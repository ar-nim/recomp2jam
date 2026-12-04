# Music Shop SEARCH and CASHFILLUP press statics (#528)

Static-first read of the pinned 7.55 oracle `OTwo.exe`, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA 6.10.1 / Ghidra 12.2; image base `0x400000`, so `VA = file offset +
0x400000`. Addresses below are VAs unless marked `file`. No pixels are used
as evidence here; this is the executable spec for the two press arms.

Batch read of the dispatch, helper, notice writer and both web callers:
`ev_730735812d14d3c1a63a0ac27f9d35ba91ebcc6f3782fa943f346a9a3ce5c8ce`.
Dispatch dossier: `ev_4b37a6185be95bbbac8b510792c9e61768f34b4b3099ca85f5d203177dda8ff0`.

## SEARCH (`0x1A20007C`) is a local list filter

`FUN_004c7f70` (`VA 0x4c7f70`, file `0xc7f70`) handles the control. Its
`0x1a20007c` case body starts at `VA 0x4c8ace` and ends at `0x4c8f33`. In
order, it:

1. Zeroes a 259-byte stack edit buffer (`PUSH 0x103` at `VA 0x4c8ad5`,
   file `0xc8ad5`; evidence
   `ev_b2d22868a365a4ec6d86edcc53fb1bc47064abc8514738c4e77d522299903b35`).
   It writes `1` to state word `+0x14f`, clears preview plates `0x1a200003`
   and `0x1a500002` through `FUN_0048bcf0`, and clears six rank-header
   frames `0x1a20007e..83`.
2. Reads the edit string with `FUN_00517fb0` (`VA 0x4c8c49`, file `0xc8c49`),
   compares it against the stored query at state `+0x95` through
   `FUN_005f1f70`/`FUN_005f1bc0` (`VA 0x4c8cbf..0x4c8cdc`), and on an empty
   or equal string formats the literal at `VA 0x64a654` (file `0x24a654`)
   into a type-`1` notice on the pressed control. That is the `검색어를
   입력해주세요!!` copy already pinned in `crates/o2jam-shell`.
3. Otherwise it walks the song vector at state `+0x1c0` with stride `0x1b4`,
   lowercases the needle and each record title, tests containment with
   `FUN_005f7310`, and marks matching records through `FUN_0047dd60`. The
   vector length is `(end - begin) / 0x1b4`, with the empty test at
   `VA 0x4c8c65..0x4c8c99`; the hit loop advances by `0x1b4` at
   `VA 0x4c8e54`.
4. With zero hits it formats the literal at `VA 0x64a628` (file `0x24a628`)
   as a type-`1` notice on the pressed control (`검색된 곡이 없습니다.`).
   With hits it writes `0` to page `+0x27`, `1` to search flag `+0x88`, and
   calls the paging/fill helpers `FUN_004d3cc0` (`VA 0x4c8f23`, evidence
   `ev_a06d17d02b1c8b91c54b44330e6a3d140c5703125032fb7c4e439de568159055`)
   and `FUN_004d4b10` (`VA 0x4c8f2e`).

There is **no vtable send, no wire opcode and no web navigation** on this
press: the case ends with `JMP` to the common return at `VA 0x4c8f33`. The
only send sites in this function are the BUYITEM/GIFTITEM ladder, which is a
different control family.

### The already-ported web body is not the SEARCH press

`FUN_004d3170` (`VA 0x4d3170`, file `0xd3170`) builds the `mids/nid/hid/wid`
form body for `gamemusic.asp`. Its two callers are:

- scene entry `FUN_004c6d70` (`VA 0x4c6d70`, file `0xc6d70`), call at
  `VA 0x4c6dc4` (file `0xcdc4`);
- `FUN_004caa20` (`VA 0x4caa20`, file `0xcaa20`), the `param_2 == 0xf` case,
  call at `VA 0x4cb012` (file `0xcb012`).

Evidence: `ev_a6808c6a97edd3e5e21ea970183b2a388d2987453b49b8f9fe7eb72614f4a8fe`
(callers), `ev_d97a8d35fe7039f507f352b3d8bca9f0d537cf3b7dec46f77706790a810fa29f`
(entry), `ev_b08f8cce2220d3d2b194f72d67bc9072896c3c3a9a481f9d96578114ab0dafbc`
(control arm); URL and body spec in `docs/web-request-shape.md`.

`FUN_004caa20` receives the low twelve bits of the control code in
`param_2`: its `0x9` case posts notice `0x12`, and its `0x7a` case is the
MUSICDELETE arm for control `0x1a20007a`. Therefore its `0xf` case is control
`0x1a20000f` (DOWN_CANCEL), **not** SEARCH (`0x7c`). The `0x53e` query path
already ported in the Rust client is reached from Room tab entry and this
DOWN_CANCEL message arm; no SEARCH click reaches it. OPEN: what the code-`0xf`
message's `param_3 == 1` condition means at runtime (a completed transfer is
checked through `FUN_004f7a10` immediately before the builder); the next
evidence step is one qualified DOWN_CANCEL leg with a wire/HTTP tap.

## CASHFILLUP (`0x1A200009`) claims a web entry, then posts notice `0x12`

The case body is `VA 0x4c82f7..0x4c832f` (file `0xc82f7..0xc832f`). It:

1. Calls `FUN_00556680(0)` at `VA 0x4c830b` (file `0xc830b`; evidence
   `ev_cf0bba844f328bb533b0d4150de0e675a6bf2d769e979528f6462c1f1db25ab4`).
2. If that call returns **zero**, calls `FUN_00478c90(0x12, 0, 0, 0)` at
   `VA 0x4c832a` (evidence
   `ev_5dd96bd6fc12c0622f2b62c7351a84ccb20377b1e6359a7d4536de7b2ce9f4b4`).
   A nonzero return leaves the press silent. No vtable send, bag read or
   purchase opcode is present in this case.

`FUN_00478c90` (`VA 0x478c90`, file `0x78c90`) packs the first argument as
the message type and the second as a 12-bit control code, copies a nonempty
third argument as text, and posts the record to the UI queue through
`FUN_0047edf0`. So this press posts **type `0x12`, control `0`, empty text**;
it does not carry the pressed control code or a caption. Evidence:
`ev_730735812d14d3c1a63a0ac27f9d35ba91ebcc6f3782fa943f346a9a3ce5c8ce`.

`FUN_00556680` (`VA 0x556680`, file `0x156680`; instruction read
`ev_4ea04703c29b6b6e5b1a78bfa7538c13f06bcae642388e68d16c3bcd5884ea02`)
walks a vector whose begin/current/end words sit on the caller object at
`+0x4348/+0x434c/+0x4350`. Each record is eight bytes: a code word at `+0`,
a length word at `+2`, and a payload pointer at `+4`. It skips records with
zero length (`VA 0x556799`), compares the code word with argument `0`
(`VA 0x5567c9..0x5567d2`), and checks that the payload fits the buffer whose
capacity comes from global `0x768120` via `FUN_00411ea0` (`VA 0x411ea0`,
file `0x11ea0`; instruction read
`ev_99063851f8fd8654c2aa12a1072084d4b102b7239197430b7b6a492294c12ea7`).
On a fit it copies the record into the active list through `FUN_005569e0`
and returns zero; with no match, no capacity, or a zero-length end marker it
returns one. Therefore notice `0x12` means **a code-0 web entry was claimed**,
not "the web helper found no path" (the old comment in `crates/o2jam-shell`
was wrong). The notice's own copy is OPEN: no literal is passed at this call.

### What the native side must do after the notice

The main-window message hub `FUN_005a5190` (`VA 0x5a5190`, file `0x1a5190`)
routes `WM_APP+0x32` UI-event type `0x12` to `FUN_0045e450` (`VA 0x45e450`,
file `0x5e450`). That body closes any stored web window with `WM_CLOSE`,
clears the global handle at `DAT_00791e6c`, and calls `FUN_0045e010`
(`VA 0x45e010`, file `0x5e010`). Evidence and the caller chain are already
pinned in `docs/pins/input-msg.md` §`0x45e450` (analysis
`ev_7eb6bbd9…`, dossier `ev_b45956d4…`, cash-bill opener `ev_19f3affc…`);
fresh batch read of both bodies: `ev_bbcfef426627b02210b9570a8b07f887a12d182070b5d1c7c53ed9901c1e0560`.

`FUN_0045e010` selects one of five hosts from global `DAT_00768b7c` (switch
cases `0..4`; no default), appends the literal `USER_INDEX_ID=` at
`VA 0x6466c0` and the runtime string at `VA 0x7689c3`, and passes the two
strings to `FUN_0057dac0`. It stores the returned window handle in
`DAT_00791e6c`, writes `1` to state `+0x180`, sets focus and shows the sheet
through `FUN_005a8b20`. In switch case order the host literals are:

| case | host literal | VA | file |
|---:|---|---|---|
| 0 | `http://o2jam.nopp.co.kr/client/cash_bill/index.phtml?` | `0x6467b8` | `0x2467b8` |
| 1 | `http://o2jam.pdbox.co.kr/client/cash_bill/index.phtml?` | `0x646780` | `0x246780` |
| 2 | `http://o2jam.gameon.nate.com/client/cash_bill/index.phtml?` | `0x646744` | `0x246744` |
| 3 | `http://o2jam.gameangel.com/client/cash_bill/index.phtml?` | `0x646708` | `0x246708` |
| 4 | `http://o2jam.monawa.com/client/cash_bill/index.phtml?` | `0x6466d0` | `0x2466d0` |

Evidence: batch decompile of `FUN_0045e010`
`ev_aee4b8c73755568b593f82b6eba01ac75b7eb32409f5508ff8fda4cf02260591`;
string inventory `ev_72a17f410a0e6a15ad16ecfc02d2e0954790f822bba79262001ae610f1ce5be6`;
xrefs to the `0x6466d0` host `ev_868acf91ae3923854c44b3bfcec031f432523538883c3b4903b5e04480abc0b3`.
The `FUN_0057dac0` form-body path is the same `application/x-www-form-urlencoded`
POST path already pinned for other web controls in `docs/web-request-shape.md`.

A literal search for `CWebPaymentCtrl` finds no procedure or string
(`ev_280fdb8751c43455c15785b421d59d543860229d49a10228171a2410954d2f55`).
The RTTI string `.?AVCDChargeCash@@` exists at `VA 0x67dab0`
(`ev_72a17f410a0e6a15ad16ecfc02d2e0954790f822bba79262001ae610f1ce5be6`) but
has no resolved xrefs (`ev_d04626ecd6dda796a9b56e5b893ca2f7f5b2dbac51efd30eb4865f3fa19dec32`).
So the class name behind the charge sheet stays OPEN. The separate
`payment_input.aspx?` page at `VA 0x64b670` belongs to the item-purchase
confirm arm (`docs/web-request-shape.md` §Item-purchase web request), not to
this CASHFILLUP press; the two must not be conflated.

## OPEN items and next evidence steps

- Who registers a code-0 web entry and what it carries. Next step: a stopped-
  state read of the global `0x768120` container and its producer, or a
  hosts-redirect capture of the press. No entry content is invented here.
- The runtime value at `VA 0x7689c3` and the source of `DAT_00768b7c`. Next
  step: hosts-redirect with an HTTP tap on one qualified charge press.
- The exe's copy for UI-event type `0x12`. Next step: a qualified press frame
  with the charge sheet suppressed, plus a stopped-state read of the notice
  queue record.
- Whether `FUN_0045ddf0` (the other `FUN_0045e010` caller, gated by vtable
  `+0x20`) is a second charge entry point. It has no resolved static caller
  (`ev_67b9a852470869ce9cf53c2e106ba0d2d60fecc4a7820c3d92f4eee898d5e9a7`);
  one qualified charge opening frame is the next step.

## Port rule for this lane

The shell keeps its own id-only notice for type `0x12` and now stages the
**shape** of the charge request (five known hosts, `USER_INDEX_ID=` prefix,
empty runtime value, no host selection until the OPEN globals are pinned).
No URL is opened and no runtime user index is invented. Guard names and
their tier labels are in the code: `cash_charge_*_tier0` in
`crates/o2jam-net/src/shop.rs`, `cashfillup_press_stages_the_exe_charge_request_shape_tier0`
and `music_shop_search_press_keeps_the_web_body_from_the_entry_arm_tier0`
in `crates/o2jam-shell/src/screens/game/mod.rs`, and
`live_music_shop_search_and_cashfillup_presses_follow_the_exe_arms_tier3`
in `crates/recomp2jam/src/live_input_legs.rs`.

Mutations were run with `scripts/mutate.sh` (one occurrence, compiling
`--to`), and every named guard went red (exit `101`):

- `CASH_CHARGE_FORM_KEY` `USER_INDEX_ID=` → `USER_ID=`: form-key guard
  `left: "USER_ID="`, `right: "USER_INDEX_ID="`; shell shape guard failed
  on the same literal.
- First `CASH_CHARGE_HOSTS` literal `nopp` → `monawa`: host-list guard
  showed the changed first URL; tree restored clean.
- `CASH_CHARGE_HOSTS.get(index)` → `% CASH_CHARGE_HOSTS.len()`: the
  out-of-range selector guard's `is_none()` assertion failed.
- `MSHOP_CASHFILLUP_NOTICE_ID` `0x12` → `0x13`: the live guard and the
  standing notice guard failed with `left: Some(19)`, `right: Some(18)`.
- `MSHOP_SEARCH_CODE => Some(Search)` → `None`: the search tier-0 guard
  failed with `left: 0`, `right: 7`; the live guard also failed.
