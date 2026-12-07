# Playing art bindings — OPI records, rects and order (#1287)

Static-first spec, written before the Rust fix. Version pin: `OTwo.exe`
5,029,888 B, SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`;
`Playing1.opi` SHA-256 `8c1c7566…aed9eed40`. REA 6.10.1 / Ghidra 12.2.
VA = file offset + `0x400000`. All statements below come from the cited
decompiled reads; no pixels were used as the oracle.

## The generic binding chain

- `FUN_0048b2d0` (VA `0x48b2d0`) creates a control from a 0x11c-byte
  record: control code at `+0`, sprite name at `+4`. Image controls get
  the image-box constructor. Evidence
  `ev_74c5389097c7770645290ab4852fc8a56c2dd56946cebd00fca3e45e2289ca5a`.
- `FUN_00548640` (VA `0x548640`) pairs the record with `.bnd` rect
  `(code & 0xfff) - 1`; an out-of-range ordinal stores four zero words.
  Same evidence. So rects pair by ordinal, and entries 0–212 of
  `STATE_PLAYING` paint at their sprite record anchors.
- `FUN_004e7850` (VA `0x4e7850`, vtable ref `0x64ae50`) and
  `FUN_004ee600` (VA `0x4ee600`, vtable ref `0x64b410`) walk up to 41
  records at `state+0x50 -> +0xc + index*0x11c`, stage each body, and
  cache the pointer at `+0x53c + index*4` / `+0x6dc + index*4`
  (`ev_aad1a07807c3a2f2848d4a6f88ebc7735f8a0b582d7d78372f0329cd88622be5`,
  `ev_da8b7f5860c3cb94c43504f9a7811de9d9b90c3515cd8250be78306566ad41df`).
  Both take the stage word from global `0x7789dc` (high word set → low
  word). Underscore names are stripped and formatted by kind:
  `Note_Click` → `%s%d_%d.ojt`, `Note_LongCombo*` → bare `.ojt`,
  `.ojs` stems → `%s%d.ojs`, other extensions → `%s%d.%s`
  (`ev_742bf55386e4b9c732c46bfd5073fcd83857bb90d6ead37b6c366da5e6b005d2`).
  Names without `_` load verbatim from the `ControlList` record.

## HUD surfaces staged by Playing setup

`FUN_004f1140` (VA `0x4f1140`, vtable ref `0x64b504`; evidence
`ev_d3d257be0d14d286e8021ff0c2dc9ccc876fee0e3f8eeb77ff6e38a797f47392`)
stages, in this order:

| code | body | field | `.bnd` ordinal / rect |
|---|---|---|---|
| `0x1b200001` | `Playing_Exit.ojs` | `+0x3f0` | 1 = `(751,554,793,596)` |
| `0x1b500002` (network only) | `Playing_ChatWindow.oji` | `+0x3f8` | 2 = `(489,556,743,566)` |
| `0x1b500003` | `Normal_TimeBar.ojs` | `+0x3fc` | 3 = `(489,556,743,566)` |
| `0x1b500004` | `BpPoint_Left_bar.ojs` | `+0x400` | 4 = `(200,34,227,61)` |
| `0x1b500005` | ControlList `BpPoint_Right_bar.ojs` | `+0x404` | 5 = `(200,34,227,61)` |
| `0x1b500017` | `P2P_MaxCombo_Text.ojs` | `+0x818` | 23 absent → zero rect |

The rest of the declared surfaces (`BACK2 0x1b500072` `Note_BG.ojs`,
`BACK3 0x1b500073` `Playing_Menu.ojs`, `KEYEFFECT1..7 0x1b500074..7a`
`Keyeffect1..7.ojs`, `NOTE 0x1b50007c` `Note_Image.ojs`, HUD gauges,
digits and effects) come from `ControlList_Playing.txt` slot 632 and
load verbatim through the generic path. Z-order is that file order:
behind/backdrop entries first, the 17-rect bound tail last, then live
note/effect ink from the cached pointer arrays.

## BACK1 and the lane-beam kit — the mispairing

The applier's case 0 calls the setup arms with the arena stage as the
second argument and the wire key-mode byte as the first
(`FUN_004ee600`/`FUN_004e7850`, evidence above). `FUN_004dc750`
(VA `0x4dc750`, `ev_2853919f3c0fd76857097fe405ce90d6429395b5f4b3699662cd5a5a97a72243`):

- `variant = stage % 3`, zero replaced by 3;
- BACK1 `0x1b500071` = `Playing_NormalBG<variant>.ojs`, frame 2 for
  key mode 0, frame 1 for key mode 2;
- codes `0x1b500074+lane` = `KeyEffect_7Key<variant>_<lane+1>.ojs` or
  `KeyEffect_3Key<variant>_<lane+1>.ojs`, cached at
  `+0x548 + lane*4`.

`FUN_004dcab0` (VA `0x4dcab0`,
`ev_727977c554013c65ad6bd500e42caa603333d097f7aff321e71b22d40cbd7449`):

- `variant = stage % 2`, zero replaced by 2;
- BACK1 = `Playing_P2PBG<variant>.ojs` (both pointer arrays);
- codes `0x1b500074+lane` / `0x1b500112+lane` =
  `P2P_KeyEffect_{7,3}Key_Left<variant>_<lane+1>.ojs` at `+0x548+lane*4`
  and `...Right<variant>_<lane+1>.ojs` at `+0x6e8+lane*4`.

The old shell fed the chart difficulty (`StageContext::chart_slot`) to
the `%d` and hardcoded `KeyEffect_7Key1_<lane>`; both are wrong records
when the room's arena stage is not 1 (or differs from the difficulty)
and wrong families in team play. The fix threads the arena stage, key
mode and team flag from boot into both BACK1 staging and
`PlaySkin::from_archive_for_room`.

## Note layer

`FUN_0056f6a0` / `FUN_0056b290` zero 2 × 14 dword slots at byte
`+4..+0x74` (`ev_69a76ed45fbd32da7ed7a13bb0db9ae0ba344e0a4891f4bdf6c9512ac8c488dc`,
`ev_56ea375d2087ae23e0b844b9850595315f445f4acb92c5ebaa503f6c297d6669`).
Draws read `+0x40 + mode*0x38 + lane*8` and pass no colour
(`docs/parity/playing-note-ink.md`). `Note_Image.ojs` records
`3*lane..3*lane+2` are the lane heads; records `21+3*lane..` the long
columns. No change was needed here.

## Guards

- `playing::live_play_tests::rendered_lane_beam_comes_from_the_arena_stage_kit_record`
  — synthetic kit bodies, stage 2, asserts the painted record ink is
  `KeyEffect_7Key2` and not kit 1 or 3.
- `playing::live_play_tests::team_kit_stages_the_p2p_left_and_right_records`
  — team stage 2, asserts the Left/Right P2P records and no solo leak.
- `staging::staging_tests::playing_team_backdrop_uses_the_arena_stage_mod_two`
  — stage 4 still selects `Playing_P2PBG2.ojs`.

Both guards were red before the fix (assertion failures, exit 101);
mutation red is recorded in `~/scratch/bug-playing-layout-1287/findings.md`.
