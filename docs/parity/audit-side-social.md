# MyRoom / Lanking / Messenger side-screen test audit

Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first) and
`docs/live-path-reachability.md`. Every verdict rests on fresh REA
decompiles of this binary, not on older docs or comments.

## Fresh evidence legend

- `EV_MC_A` = `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`
  — `FUN_00461500`, `FUN_00460730`, `FUN_00460f50`, `FUN_00462670`,
  `FUN_00471430`, `FUN_00457970`.
- `EV_MC_B` = `ev_18d80274ae6f051ac3bc73b570646ce1e6f133a3abe7f977137f8f40e4dbe7e5`
  — `FUN_004572c0`, `FUN_00517fb0`, `FUN_00459e60`, `FUN_00459fb0`,
  `FUN_0045bd50`, `FUN_00402930`, `FUN_00402eb0`.
- `EV_MY_A` = `ev_90a2ae1e7e5e8fb8ed6e15e7dd14bd47131ff0c0dab458eb7877bd781a5cc891`
  — `FUN_004a3730`, `FUN_004a3ee0`, `FUN_004a49f0`, `FUN_004a4c50`,
  `FUN_004a4df0`, `FUN_004a7490`, `FUN_004a77c0`, `FUN_004a77e0`,
  `FUN_004a9050`, `FUN_004a9990`.
- `EV_MY_B` = `ev_dca831cfcf6db192b0af78e8528a98b5d597ffb6c4824b2082bef63411103cdc`
  — `FUN_0045a430`, `FUN_0045a620`, `FUN_0045a0d0`, `FUN_0045a210`,
  `FUN_0045ad30`, `FUN_00490950`, `FUN_004951e0`, `FUN_004953f0`,
  `FUN_00556680`, `FUN_00562e40`, `FUN_00563a20`, `FUN_00563a60`,
  `FUN_00563b20`, `FUN_0055b230`, `FUN_004a7010`, `FUN_004a8dc0`,
  `FUN_004a8ba0`.
- `EV_MY_C` = `ev_8c5e57f18c07dce930cbb8abd69dbc0f7ae8caee7fc1ae0cca5a21669cba663b`
  — `FUN_004a3eb0`, `FUN_004a4960`, `FUN_004951e0`, `FUN_004953f0`.
- `EV_MY_D` = `ev_e69412bf0fccd22b7c48e2a47bbd72746845e6d8029d58ee92a78d04e3905449`
  — `FUN_004a7a80`, `FUN_004a8010`, `FUN_004a9890`, `FUN_004a54e0`,
  `FUN_004c0690`, `FUN_00478c50`, `FUN_00537b80`, `FUN_00537dd0`,
  `FUN_0052dba0`, `FUN_004a3250`.
- `EV_MY_E` = `ev_f32d05291d0b31c67564906d8e376c486dfb8e513ebbce8c77a0cac4da276310`
  — `FUN_004a7800`, `FUN_004a7610`, `FUN_004a73b0`, `FUN_004a3560`, `FUN_004a7a60`.
- `EV_MY_F` = `ev_c1001054fb1cb9b28d65c8a6fb76b105f76040cfee0de887663b874cf2f16fab`
  — `FUN_004a3400`.
- `EV_FRAME` = `ev_560bbf0787657b5583f36d94bb1fe27229102e622b6249bc0c823598caf02b0e`
  — `FUN_0042f870`, `FUN_0042f4f0`, `FUN_0042f5a0`, `FUN_0042f400`,
  `FUN_0042ff10`, `FUN_0042f040`, `FUN_0042fff0`.
- `EV_FRAME2` = `ev_4409ec68b644d38b0cfa8769163a8d2fd3f2a94e7ae53c9c999154de0eee81e5`
  — `FUN_00430130`, `FUN_00430210`, `FUN_0042f560`, `FUN_0042fe90`,
  `FUN_0042fe40`, `FUN_004a94b0`, `FUN_004a9a30`.
- `EV_TAB` = `ev_40c9febc25d0b5f0865e018b1ff0613e135b84b7e03e699d787af6fb93103a61`
  — `FUN_004a8ba0` assembly.
- `EV_HOVER` = `ev_4cd5b8bcb434b1e3b695922136c6e4282873325dc4a07a6b78bd8de2f36db731`
  — `FUN_004f6fd0`, `FUN_004f7130`, `FUN_0042f850`, `FUN_0042f810`.
- `EV_CSTATE` = `ev_9c6a7f6691a4693089979079d8c465a67138f54b5fcb169b5176a14c26b20c0a`
  — RTTI string `.?AVCStateMyroom@@` at VA `0x67e030`.
- `EV_MESS` = `ev_6f3f06b7ca25a1d4c15616d33ba7f8e833b61eb796915e7e046089302bd525b4`
  — `FUN_005a5190`, `FUN_0045f480`, `FUN_0045f190`, `FUN_0057f5f0`,
  `FUN_00495710`, `FUN_0057dd20`, `FUN_005a3820`, `FUN_004f4bd0`, `FUN_005a8b20`.
- `EV_ROOMF` = `ev_43ab23e70ae4f291a1aef8bce0519796307261fd375ffb5203a90bb288689dcb`
  — `FUN_0057fc50` (`ReloadConnUserList`).
- `EV_ASM` = `ev_e846ca5f1d79950612f548a8f5f6d811e83feaf2015ff2d23c5aaa252a99b139`
  — `FUN_004a4df0` assembly (5030/5034/5036/5038 bodies).
- `EV_READ` = `ev_cdf44fbac27266921e6f1d0f0040c1ead3f67f986ed81c8daab78854f122f9bc`
  — 99-entry threshold table bytes at VA `0x64776c`.
- `EV_SRCH_C` = `ev_5a7b7453a0984670654caf2eb5e46ce30f3177dbaa9fe9a6ae4b8ecbee1f8fd4`
  — full-image search for `0x1540003c` literal (none).
- `EV_SRCH_59` = `ev_26a54f16b32b03a6d51aa40f63e533c69539fa9bae54871b854af49d2bf8aa49`
  — full-image search for `0x15400059` literal (none).
- `EV_SRCH_5A` = `ev_fc9fdf3a2c9b8d03ca0249b46ee1f7110e0f283bda51b4f376b12c9146661bbe`
  — full-image search for `0x1540005a` literal (none).
- `EV_ITEMSELL` = `ev_03feefa9f20b1786e61c5738613a97920b088ce18b009c9584c742213e198ad2`,
  `ev_661dd44e99cfae14127873ddac53e7c3675f189755b8a6839d0437d3f9d56b4d`
  — `FUN_004a4c50(2,4,1)` -> `FUN_004a4df0(0x138a,0,0)`; case `0x138a` builds a
  5002 body of `DAT_0077ccc0` + `FUN_004a3250` pair item id.
- `EV_EQUIP_JOIN` = `ev_4ae39bcf9579e7153c467209ca34f67cf6a531d687bc3f62dd1b13e65ce7d8e3`,
  `ev_283d26a304018e3c503052d803d6d09d7b518cd516d1b73592056b2daa5ddfd1`
  — `FUN_004a3730` scans equipment item records and stores each by record byte
  `+0x18` (<17) into a 17-slot array; no ordinal join.
- `EV_NOTE_OFF` = `ev_17ec889c1cc868834315c0aa956ff6cb352ae32df075297f6d8b10d97a497f32`,
  `ev_759285e67bdcf19805919d5d9855e1fc7e3c6775ecba75fc6e45562bea612160`
  — note-tab gate dword at byte `+0x510` (`CMP dword ptr [edx+0x510],1` at VA
  `0x461e60`), note page byte `+0x534`, note count byte `+0x538`.
- `EV_GIFT_PAGES` = `ev_66d684d8ebb6f8e7f949aee0c0750bd8040ff1ba0d1dc74daf77be678514d10f`
  — `FUN_004a8dc0` gift page count is zero for an empty run.

Scope: MyRoom, Lanking and Messenger tests in the files named by the
brief. `tests/real_art.rs` has no MyRoom/Lanking/Messenger test (its
`avatar_info_sheet_*`/`map_avatar_sheet_*` tests are Playing HUD
sheets, owned by the Playing audit). The Lanking shot/board tests are
listed because they exercise the Lanking board; `walk_covers_all_scenes_plus_solo_result`
and `writer_saves_eleven_scenes_and_keeps_avi` are already rowed in
`docs/parity/audit-result.md` and are not repeated. Shop/MusicShop/payment-only
tests in the same files are owned by their lane and are not rowed.

## Messenger control helper modules

### `src/screens/game/messenger_frame.rs` (12)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `messenger_rest_leaves_the_staged_stack_alone` | `FUN_0042f5a0` style 6/1 rest base `+0x168=0`, initial `+0x164=0`; kind `0x2000` `FUN_0042f910(1)` writes `+0x168` only; paint `FUN_0042fff0` -> `FUN_0041e0f0` ignores `-1` (`u32` compare `< u16(+0x11c)`), so `record` is `None` (`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`, `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`, `ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058`) | OPEN DEVIATION | Asserts initial `+0x164` and `None` record for kinds 0/`0x1000`/`0x2000`; includes sheet-scoped rest phase. OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |
| `messenger_hover_selects_the_first_record_when_the_sheet_carries_it` | `FUN_004f60c0` kind 0 -> style 6 (`+0x168=0`) and kind `0xb000` -> style 7 (`+0x168=1`); hover `FUN_004f6fd0` -> `FUN_0042f850` (`+0x164=+0x168+1`); leave `FUN_004f7130` -> `FUN_0042f810`; paint `FUN_0042fff0` -> `FUN_0041e0f0` record `+0x164-1` (`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`, `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`, `ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058`) | OPEN DEVIATION | Widened assertions to `frame_word` (`+0x164`), phase, rest record 0 for style 7, hover record 1 on 3-record style 7, and leave restore. OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |
| `messenger_held_press_selects_the_second_record_over_hover` | Press `FUN_004f6a30(0)` sets `+0x60=1` and calls `FUN_0042f7c0` (`+0x164=+0x148+1` for styles 5..=7); `+0x148` seeded from `u16` count `+0x11c` via `FUN_0042f760` and decremented once by style 6/7; paint `FUN_0042fff0` -> `FUN_0041e0f0` (`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`, `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`, `ev_ab12f721fcb15fc9ffcb859e786b1f07c130229797f48c99a3a0b2986b641fb8`, `ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058`) | OPEN DEVIATION | Widened to assert `frame_word` 2/3/3 and records 1/2/2 for kind 0 (2 records) and kinds `0x1000`/`0xb000` (3 records). OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |
| `messenger_release_returns_the_control_to_hover` | Release `FUN_004f6e20` clears kind-0 `+0x60` and calls `FUN_0042f850`; kinds `0x1000` and `0xb000` have no release arm so `+0x60` and `+0x164` persist; leave `FUN_004f7130` -> `FUN_0042f810` (`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850` for `FUN_004f6e20`/`FUN_004f7130`, `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`) | OPEN DEVIATION | Asserts kind 0 release returns hover record 0, leave restores no-repaint base, and kinds `0x1000`/`0xb000` stay Active with their press record after release (`0x1000` with `hovered=None`). Mutation `clear-1000-in-release` goes red. OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |
| `messenger_press_on_another_sheet_does_not_light_the_open_sheet` | Pump `FUN_00476330` (VA `0x476330`) zeroes stack local `[EBP-0x128]` per call (VA `0x47636d`), stores last command code at `this+0x178` (VA `0x4766c0`), appends constructed dialogs to vector `this+0xf70` (VA `0x4777bd`) and pops on command 100 (VAs `0x4774f2`-`0x47758d`): multiple dialogs coexist and each control owns `+0x60`/`+0x164` (`ev_cf34a7fa7a8130cd9d5e122d6acb9f02d9ac0897a6f599c94c2b895b553b6cd1`, `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`) | OPEN DEVIATION | Removed false one-active-dialog pointer claim. Replaced style-7 self-index checks with same-code cross-sheet press, release, `0x1000` latch and foreign vs own sheet-scoped hover non-interference. Mutations `drop-sheet-keying` and `unscoped-hover` go red. OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |
| `messenger_single_record_style_6_hover_and_press_select_record_zero` | Figure count `u16(+0x11c)=1` seeds `+0x148=1` via `FUN_0042f760`; style 6 decrements to 0; hover `FUN_0042f850` and press `FUN_0042f7c0` both write `+0x164=1` -> record 0 via `FUN_0042fff0` -> `FUN_0041e0f0` (`ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`, `ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058`, `ev_ab12f721fcb15fc9ffcb859e786b1f07c130229797f48c99a3a0b2986b641fb8`) | OPEN DEVIATION | Renamed from `messenger_single_record_control_has_no_active_frame` to match record-0 behavior; asserts initial `None`, hover record 0, press `+0x164=1` record 0 and release back to record 0. OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |
| `messenger_kind_2000_initial_paint_and_second_press_wrap` | Kind `0x2000` setup `FUN_0042f5a0(1)` + `FUN_0042f910(1)` leaves `+0x168=1`, initial `+0x164=0`; press `FUN_004f6a30(0)` steps `FUN_0042f9b0(1)` and toggles `+0x60`, calling `FUN_0042f870(3,0)` only when `+0x60!=0`; second press from `+0x164=3` wraps to `+0x168=1` (record 0); release arm acts only when `+0x60==0` (`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`, `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`) | OPEN DEVIATION | New counterexample guard: initial no-layer paint, hover record 1, first press record 2, release keeps `+0x60`, second press while hovered yields `+0x164=1` record 0 (not hover frame 2), leave/hover restore. Mutation `2000-wrap-to-rest` goes red. OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |
| `messenger_kind_3000_and_4000_keep_press_and_frame_across_release` | Kinds `0x3000`/`0x4000` press run `FUN_0042f9b0(1)` then toggle `+0x60`; `FUN_004f6e20` has no arm for them; kind `0x4000` style 2 starts at `+0x164=1` (`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`, `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`) | OPEN DEVIATION | New counterexample guard with codes labeled synthetic: `+0x60` and `+0x164` survive release (`0x3000` frame 1 record 0; `0x4000` frame 2 record 1); second press toggles `+0x60` off but `+0x164=2` still selects record 1. Mutation `3000-no-advance` goes red. OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |
| `messenger_press_set_flag_survives_release_for_flag_kinds` | Kinds `0x5000`/`0x6000`/`0x8000` press set `+0x60=1` when clear and `FUN_004f6e20` never clears `+0x60` (`0x6000` release arm requires `+0x60==0`); `0x5000` sets `+0x168=+0x148` then `FUN_0042f400` frame reset/advance, `0x6000` runs `FUN_0042f400` frame effect, `0x8000` runs `FUN_0042f9b0(1)` (`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`, `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`, `ev_d0555a43f9e2e0f737a8f8ad45553961512c50d9a80fba3e2a05bad290186fb3`) | OPEN DEVIATION | New counterexample guard with synthetic codes: after release with `hovered=None`, phase stays `Active` and frame words stay 4/1/1 (records 3/0/0); repeat press while set is a no-op. OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |
| `messenger_kind_7000_and_a000_toggle_and_release_rules` | Kinds `0x7000`/`0xa000` toggle `+0x60` on press (`FUN_0042f7c0` when set; `FUN_0042f870(0,1)` vs `FUN_0042f810` when clear); `FUN_004f6e20` never clears `+0x60` and calls `FUN_0042f850` when `+0x60==0` (`0xa000` also requires `+0x148!=0`) (`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`, `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`) | OPEN DEVIATION | New counterexample guard with synthetic codes: set latch and frame 4 survive release; second press clears `+0x60` (`0x7000` sets `+0x148=1` via `FUN_0042f870(0,1)`), release then writes hover frame 1 (record 0). OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |
| `messenger_kind_6000_and_c000_run_their_hover_and_cycle_arms` | Kind `0x6000` hover enter with clear `+0x60` calls `FUN_0042f7c0` and leave calls `FUN_0042f810`; kind `0xc000` press sets `+0x60=1`, steps and adjusts modulo 3 via `FUN_0042f870`; release clears `+0x60` and updates `+0x168` unless `+0x164==+0x148` (`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`, `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`) | OPEN DEVIATION | Added guard with synthetic codes for kind `0x6000` hover/leave and kind `0xc000` press (`+0x164=3`), release (`+0x164=4`, `+0x168=4`) and leave (`+0x164=4`). OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |
| `messenger_kind_mask_selects_the_exe_style_setup` | `FUN_004f60c0` kind table over `code & 0xf000` and `FUN_0042f5a0` setup (`+0x154`, `+0x168`, `+0x164`, `+0x148` styles 5..=7 decrement), kind `0x2000` `FUN_0042f910(1)`, fallback kinds `0xd000..0xf000` (`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`, `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`, `ev_ab12f721fcb15fc9ffcb859e786b1f07c130229797f48c99a3a0b2986b641fb8`) | OPEN DEVIATION | Asserts `style`, `+0x168`, initial `+0x164` and `+0x148` (for 4, 1 and 0 records) directly for all 13 kind arms plus 3 fallback kinds (`0x7000`/`0x8000`/`0x9000`/`0xa000` covered). Real codes for kinds 0/`0x1000`/`0x2000`/`0xb000`; all other codes explicitly labeled synthetic. Style mutations `(1,0)->(4,0)` and `(4,0)->(1,0)` go red. OPEN DEVIATION: static selector logic only. Neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller and no Messenger sheet is mounted (`N-MOUNT`), so seam-green does not close a live feature. Tests state the seam contract (`docs/messenger-frame-states.md`, ADR-0003). Next step: qualified mount pack, then wire selector into live Messenger input/paint and add a boot-chain guard from pointer snapshots |

Live reachability for every row above: no boot chain reaches these guards (`N-MOUNT`); each test comment states `seam: behavior defined entirely by a seam contract` citing `docs/messenger-frame-states.md` and ADR-0003 (`docs/live-path-reachability.md`).

### `src/screens/messenger_controls/emotion.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `emotion_close_posts_event_100_and_hides_the_sheet` | `FUN_00459e60` VA `0x459e60`; `EV_MC_B`; close 100 + hide `0xf` | CONFIRMED | Fresh ev + seam note above test. |
| `emotion_left_wraps_from_the_first_page_to_the_last` | `FUN_00459e60` `(page-1+count)%count`; `EV_MC_B` | CONFIRMED | Fresh ev + seam note above test. |
| `emotion_right_wraps_from_the_last_page_to_the_first` | `FUN_00459e60` `(page+1)%count`; `EV_MC_B` | CONFIRMED | Fresh ev + seam note above test. |
| `emotion_pager_requires_at_least_one_page` | `FUN_00459fb0` writes 5 labels (`EV_MC_B`); exe has no zero-count guard (div by `+0x180`) | OPEN DEVIATION | REFRESHED_LABELS=5 confirmed; shell None on zero is a defensive rule; comment says OPEN, next step confirm zero-page state. |

### `src/screens/messenger_controls/friend_rows.rs` (7)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `all_eleven_friend_rows_share_one_contiguous_dispatch_range` | `FUN_00460730` codes `0x86041003..0d`; `EV_MC_A` | CONFIRMED | Fresh ev in comment above test. |
| `friend_face_and_name_rect_arrays_have_sixteen_byte_rows` | `FUN_00460730` face 0x118 dword = byte 0x460, name 0xec dword = byte 0x3b0; `FUN_00460f50` chat 0x300, action 0x460; stride 0x10; `EV_MC_A` | WRONG TEST | Rewrote bases to exe byte offsets (0x460/0x3b0), fixed swapped face/name constants in `friend_rows.rs`, pinned exact values. |
| `face_hit_on_an_early_row_selects_its_chat_tab` | `FUN_00460730` matched index <4 -> page0/tab=index; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `face_hit_on_a_late_row_pages_the_chat_strip_and_keeps_the_last_tab` | `FUN_00460730` index>=4 -> page=index-3, tab=3; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `name_hit_toggles_that_rows_check_byte` | `FUN_00460f50` toggles dword flag `+0x104`; `EV_MC_A` | CONFIRMED | Fresh ev; comment says dword flag. |
| `row_action_emits_text_event_25_and_marks_only_the_pressed_row` | `FUN_00462670` event `0x19/0`, marks `+0x1a0`; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `face_hit_sends_invite_event_67_or_shows_the_refusal_notice` | `FUN_00460730` (VA `0x460730`, file `0x60730`, fresh `ev_aea8ab83b0b637315ff21c6db24eb9b153f8f8fe74c75f7ec92cd15bccaa68d1`): face-hit invite arms run only when row data byte `+0x48` is nonzero; zero is inert. With `+0x48` set, `+0x4b == 0` emits parent event `0x43` with the pressed code, else notice `0x1a` with text VA `0x646a30` | FIXED CODE | Added `FriendRowState::invite_allowed` (`+0x48`) and `INVITE_BLOCKED_TEXT_VA`; default gate returns `None`. Red: default face hit returned `Invite`, then green. |

### `src/screens/messenger_controls/main_chrome.rs` (9)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `main_close_copies_the_selected_friend_words_and_posts_event_100` | `FUN_00461500` assembly `ev_e89a9df5…` + batch `ev_aea8ab83…`: matched `chat_tab+friend_page` reads pointer at main byte `+0x52c`, copies its dwords `+0xb8`/`+0xbc` through `FUN_00511c70` (called with `ECX = *(main + 0x528)`) into `+0x6a50`/`+0x6a54` of `begin(+0x19c) + index(+0x1ac) * 0x6a5c`, then posts UI event 100 | FIXED CODE | `MainChromeAction::Close` carries `FriendWordCopy` (`+0x52c`/`+0x528` pointers, source/target offsets, stride, index); `MessengerControlInputs` wires words/index through `apply_inputs`; new dispatch test `main_close_copy_is_wired_through_dispatch_inputs` plus unit test. Red: compile failed on missing copy; dispatch mutation (drop input wiring) went RED. Writers of `+0x52c`/`+0x528` remain OPEN. |
| `main_close_posts_event_100_without_a_friend_when_no_row_is_selected` | `FUN_00461500` no matched index -> posts 100; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `note_page_left_steps_back_but_stops_on_the_first_page` | `FUN_00461500` note page byte `+0x534` (dword `+0x14d`) >0 decrement; `EV_NOTE_OFF`, `EV_MC_A` | CONFIRMED | Comment corrected to byte offsets; fresh ev in comment. |
| `note_page_right_steps_forward_but_stops_on_the_last_page` | `FUN_00461500` `page+1 < count` byte `+0x538` (dword `+0x14e`); `EV_NOTE_OFF`, `EV_MC_A` | CONFIRMED | Comment corrected to byte offsets; fresh ev in comment. |
| `note_send_and_friend_add_post_their_exe_event_pairs` | `FUN_00461500` `0x18/4`, `0x16/0`; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `chat_tap_up_and_down_step_one_friend_page_within_the_vector` | `FUN_00461500` up `page>0`, down `page+4 < vector record count`; `EV_MC_A` | CONFIRMED | Comment corrected to vector record count. |
| `chat_close_opens_the_friend_at_page_plus_tab` | `FUN_00461500` index `tab+page`, event `0x4f`; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `friend_and_note_tabs_select_their_main_panels` | `FUN_00461500` clears panel `+0x14f`; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `four_chat_tabs_map_to_indices_zero_through_three` | `FUN_00461500` `0x8620b027..2a` -> 0..3; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |

### `src/screens/messenger_controls/nickname.rs` (6)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `valid_lowercase_nickname_posts_search_event_5032_then_close` | `FUN_0045bd50` event `0x13a8` then close 100; `EV_MC_B` | CONFIRMED | Fresh batch verified; comment carries seam reason. |
| `forbidden_quote_space_and_ampersand_names_are_rejected_first` | `FUN_0045bd50` forbidden bytes `'" &` first; `EV_MC_B` | CONFIRMED | Fresh batch; no assertion change. |
| `korean_dbcs_pairs_pass_but_bad_or_truncated_pairs_fail` | `FUN_0045bd50` DBCS lead `b0..c8`, trail `a1..fe`; `EV_MC_B` | CONFIRMED | Fresh signed-compare read confirms bounds. |
| `empty_too_long_and_current_names_are_refused_after_character_validation` | `FUN_0045bd50` empty/over cap, current `+0x62`; `EV_MC_B` | CONFIRMED | Fresh batch; order confirmed. |
| `bad_word_and_reserved_word_lists_reject_in_exe_order` | `FUN_00402930` then `FUN_00402eb0`; `EV_MC_B` | CONFIRMED | Fresh batch; order confirmed. |
| `all_spaces_hit_the_forbidden_character_gate_not_the_dead_spaces_branch` | `FUN_0045bd50` space rejected first; later all-spaces branch dead; `EV_MC_B` | CONFIRMED | Fresh batch; dead-branch pin confirmed. |

### `src/screens/messenger_controls/note_dialog.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `note_close_and_search_post_events_100_and_9` | `FUN_00471430` cases CLOSE/CANCEL ->100, SEARCH ->9; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `note_reply_copies_the_stored_body_into_the_reply_draft` | `FUN_00471430` copies 0x34 bytes `+0x209`→`+0x191`; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `note_save_posts_event_57_and_closes_a_new_note` | `FUN_00471430` fresh `ev_aea8ab83…`: new-note SAVE posts parent event `0x39` and then `FUN_00478c90(100, 0, 0, 0)` closing the sheet; stored branch (`+0x352`) posts neither, shows 3000 ms notice | FIXED CODE | `NoteDialogAction::Save` now carries `close_event: Some(100/0)` on a new note; dispatch records it and closes the open sheet. Red: sheet stayed open after SAVE; green after fix. |
| `note_save_of_a_stored_note_shows_the_three_second_notice` | `FUN_00471430` `+0x352` stored branch posts no parent event, 3000 ms notice; `EV_MC_A` | WRONG TEST | Fixed production `action_for` (`event: None` on stored branch) and test expectation; fresh ev above test. |

### `src/screens/messenger_controls/note_rows.rs` (5)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `all_eight_note_rows_share_one_contiguous_dispatch_range` | `FUN_00461500` `0x86042012..19`; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `note_body_press_posts_parent_event_53_with_the_row_and_page_argument` | `FUN_00461500` parent event code `0x35`, data `row + note_page*8`; `EV_MC_A` | WRONG TEST | Rewrote production action (`argument`) and test; event code is 0x35 for every row, data carries row/page. |
| `note_name_and_date_presses_post_event_24_with_subtypes_four_and_six` | `FUN_00461500` event `0x18` subtypes 4/6; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `note_rows_have_no_arm_outside_the_note_tab` | `FUN_00461500` gate dword at byte `+0x510` (dword `+0x144`) ==1; `EV_NOTE_OFF`, `EV_MC_A` | CONFIRMED | Code comments corrected to byte offsets; fresh ev in comment. |
| `note_row_rect_arrays_have_sixteen_byte_rows` | `FUN_00461500` byte bases 0x280/0x180/0x200 (dwords `0xa0`/`0x60`/`0x80`); stride 0x10; `EV_MC_A` | WRONG TEST | Converted constants to exe byte offsets and pinned exact bases + stride. |

### `src/screens/messenger_controls/whisper.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `whisper_ok_selects_a_one_to_twenty_byte_recipient_peer_without_a_wire_frame` (legacy `whisper_ok_sends_a_one_to_twenty_byte_recipient_with_the_2017_codec`) | `FUN_00457970` gate `0<len<0x15`, close 100, 0x100-byte copy, `FUN_00457bc0` selects the peer in the `0x10c`-stride user-list vector (`+0x11064` index), parent `(0xf, 1)` -> `FUN_0048c2f0` task `0xf` -> `FUN_00490870(9, 0x11, 1)` lights WHISPER and writes mode 3; no 2017 frame; fresh `ev_223bf1…`, `ev_9c0a55…`, `ev_a2dd03…` | FIXED CODE | Renamed to match behavior; assertions corrected to `SelectPeer` (no 2017 opcode/content; dead content field removed) with close 100 and parent `(0xf,1)`. 2017 is emitted later by Room chat Enter using staged peer `FUN_00457600`. |
| `whisper_ok_rejects_an_empty_or_twenty_one_byte_recipient` | `FUN_00457970` length gate; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |
| `whisper_recipient_edit_stops_at_the_exe_byte_cap` | `FUN_004572c0` pushes cap `0x14`; `EV_MC_B` | CONFIRMED | Fresh batch; seam note above test. |
| `whisper_cancel_closes_the_sheet_and_saves_the_control_word` | `FUN_00457970` close 100 + 16-bit `+0x18c` -> `0x7795f4`; `EV_MC_A` | CONFIRMED | Fresh ev + seam note above test. |

### `src/screens/game/messenger_control_dispatch.rs` (1)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `main_close_copy_is_wired_through_dispatch_inputs` | `FUN_00461500` assembly `ev_e89a9df5…` + batch `ev_aea8ab83…`: close reads pointer at main `+0x52c`, copies dwords `+0xb8`/`+0xbc` through `FUN_00511c70` (`ECX = *(main + 0x528)`) into `+0x6a50`/`+0x6a54` of `begin(+0x19c)+index(+0x1ac)*0x6a5c`, posts event 100 | FIXED CODE | New dispatch guard: stages words/index in `MessengerControlInputs`, asserts `Close.copy`, `last_friend_copy()` and event 100; RED before input wiring; mutation RED when `apply_inputs` drops words (exit 101). |

## `src/screens/messenger.rs` (32)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `note_send_stays_a_labeled_noop_without_an_exe_send_pin` | no mounted sheet/wire pin (`N-WIRE`/`N-P0`) | OPEN DEVIATION | Existing OPEN comment; next step mount/wire capture. |
| `popup_menu_buttons_stay_labeled_noops_off_the_pinned_sheet` | no action frame pinned | OPEN DEVIATION | Seam no-op contract; next step mount capture. |
| `messenger_p0_noops_stay_unpinned_and_answer_nothing` | no exe mount/wire (`N-MOUNT`/`N-WIRE`) | OPEN DEVIATION | Existing OPEN comment; next step mount pin. |
| `messenger_scroll_clamps_stay_na_without_a_mounted_list` | no qualified list mount | OPEN DEVIATION | NA label seam; next step mount frame. |
| `live_billing_url_reads_the_pinned_host_page_and_session_join` | web request contract `docs/web-request-contract.md`; not re-read in this slice | CONFIRMED | Seam contract; listed under unverified-in-this-slice claims. |
| `cash_bill_sheet_closes_the_prior_web_handle_before_it_shows` | `FUN_005a5190` WM_APP+0x32 routes `0x12` to cash-bill opener; `EV_MESS`; host close-first is shell seam | CONFIRMED | Fresh hub read confirms route; seam reason above test. |
| `both_global_web_sheets_hide_on_the_app_event` | `FUN_005a5190` hub app-event route; Win32 has no winit counterpart | CONFIRMED | Seam contract; existing hub evidence plus `EV_MESS`. |
| `tier0_qa_sheet_open_shifts_x_and_width_only_in_scene_two` | `FUN_0045f190` scene==2 adds `0x32` to dwords 0 and 2; `EV_MESS` | CONFIRMED | Fresh batch confirms; scene-label conflict kept. |
| `playing_qa_arm_stages_the_pinned_rect_shift_on_screen_game` | `FUN_0045f480` -> `FUN_0045f190`; `EV_MESS` | CONFIRMED | Fresh batch confirms shift 50 in scene 2. |
| `ui_event_codes_name_the_three_web_sheet_hosts` | `FUN_005a5190` `0x12`/`0x13`/`0x14` branches; `EV_MESS` | CONFIRMED | Fresh hub read confirms table. |
| `coupon_select_table_pins_the_five_archived_values` | archived coupon body hash contract | CONFIRMED | Seam: archived form contract, no live host. |
| `coupon_number_key_uppercases_each_typed_character` | archived form contract | CONFIRMED | Seam. |
| `coupon_number_accepts_the_eleven_character_pattern` | archived form contract | CONFIRMED | Seam. |
| `coupon_number_accepts_the_seventeen_character_pattern` | archived form contract | CONFIRMED | Seam. |
| `coupon_number_rejects_a_value_without_a_hyphen` | archived form contract | CONFIRMED | Seam. |
| `coupon_number_rejects_an_eleven_character_value_with_bad_groups` | archived form contract | CONFIRMED | Seam. |
| `coupon_number_rejects_a_length_outside_eleven_or_seventeen` | archived form contract | CONFIRMED | Seam. |
| `coupon_number_stops_accepting_characters_at_the_archived_cap` | archived form maxlength | CONFIRMED | Seam. |
| `coupon_submit_reports_the_pinned_fields_to_the_local_notice_seam` | archived form contract | CONFIRMED | Seam. |
| `coupon_submit_rejects_an_invalid_number_without_a_notice` | archived form contract | CONFIRMED | Seam. |
| `coupon_report_back_never_claims_the_dead_host_accepted_it` | local report-back label | CONFIRMED | Seam. |
| `jamcard_check_carries_the_exe_page_line_and_no_verdict` | `FUN_004f4bd0` user-index URL builder; `EV_MESS`; page body OPEN | CONFIRMED | Fresh builder confirms page literal/param; body OPEN noted. |
| `coupon_form_cites_the_archived_body_hash` | archived coupon body hash | CONFIRMED | Seam: hash pin. |
| `uhp_start_reports_4046_with_both_pinned_captions` | UHP Start relay contract; existing pin not re-read | CONFIRMED | Seam; listed under unverified claims. |
| `uhp_start_walks_all_three_staged_peer_tables` | UHP peer table contract | CONFIRMED | Seam; listed under unverified claims. |
| `uhp_start_polls_readiness_in_300_ms_steps_before_the_success_report` | UHP poll script seam | CONFIRMED | Seam; listed under unverified claims. |
| `uhp_start_posts_the_pinned_failure_caption_when_readiness_never_passes` | UHP failure caption seam | CONFIRMED | Seam; listed under unverified claims. |
| `direct_draw_codes_resolve_to_their_pinned_text` | `FUN_005a3820` code-to-text table; `EV_MESS` | CONFIRMED | Fresh table confirms tested codes and fallback. |
| `result_event_selector_names_only_the_pinned_notice_pages` | Result selector pinned in `docs/parity/audit-result.md` (`FUN_004c1b90` etc); not re-read here | CONFIRMED | Seam/Result evidence; listed under unverified claims. |
| `every_native_web_surface_carries_a_labelled_stand_in` | page hosts dead; labelled stand-in inventory | OPEN DEVIATION | Presentation stand-ins; next step page-body parity (OPEN by #948). |
| `room_friend_host_constructor_installs_the_pinned_vftable_and_flags` | `FUN_0057f5f0` writes `CWebFriendCtrl::vftable` and trailing `[1,0,0]`; `EV_MESS` | CONFIRMED | Fresh constructor confirms. |
| `room_friend_construction_matches_the_exe_builder_shape` | `FUN_00495710` code 0x13500047, margins ±7, URL prefix, gift suffix by count, heap 0x1028; `FUN_0057fc50` script; `FUN_0057dd20` buffers 0x800; `EV_MESS`, `EV_ROOMF` | CONFIRMED | Fresh batch confirms all fields; seam reason above test. |

## Paint tests for these surfaces

### `src/screens/paint/myroom.rs` (3)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `myroom_button_hover_frame_selects_record_zero_only_for_multi_frame_bodies` | `FUN_004f6fd0` -> `FUN_0042f850` sets frame word rest+1, `FUN_0042fff0` paints record word-1; `EV_HOVER`, `EV_FRAME` | CONFIRMED | Fresh batch confirms selector; seam: pure frame selector. |
| `myroom_wallet_digits_ink_height_and_first_row_match_the_exe` | exe paired-shot crop `(738,420)-(782,435)`; no static text metric | OPEN DEVIATION | Capture-pinned glyph metrics; next step static GDI text-metric read; doc comment above test added as OPEN. |
| `wallet_values_right_align_and_zero_cash_cells_stay_blank` | v3 exe pair cell alignment / blank zero cash | OPEN DEVIATION | Capture-pinned alignment; next step exe text layout capture/static; doc comment above test added as OPEN. |

### `src/screens/paint.rs` (3)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `myroom_staged_art_paints_at_anchor` | pure scene painter over synthetic staged art | CONFIRMED | Seam: painter seam with synthetic figure; no exe geometry value claimed. |
| `lanking_staged_art_paints_at_anchor` | pure scene painter over synthetic staged art | CONFIRMED | Seam: painter seam with synthetic figure; Lanking entry stays OPEN. |
| `messenger_lamps_hide_at_rest_and_ink_only_on_an_alert` | `FUN_004c0690` stops lamps with `FUN_0042f4f0` on zero, starts `FUN_0042f400(0,800,0,0)` when idle; `EV_MY_D`, `EV_FRAME` | CONFIRMED | Fresh batch confirms 800 ms animation and hide/start branch. |

## `src/screens/side.rs` (36)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `myroom_maps_to_avatar_room_block` | RTTI `.?AVCStateMyroom@@` at `0x67e030` (`EV_CSTATE`) + `FUN_004a3560` vftable (`EV_MY_E`) | WRONG TEST | Fixed production `state_class` to `Some("CStateMyroom")` and test; fresh ev above test. |
| `side_bgm_cues_follow_the_pinned_table` | `FUN_004a3730` calls `FUN_00551820(5,1)`; `EV_MY_A`; full side table existing pin | CONFIRMED | MyRoom cue 5 loop fresh-confirmed; other rows existing pin. |
| `lanking_is_display_only_without_state_class` | no `CStateLanking` class; `EV_MY_B` row handler only | CONFIRMED | Fresh evidence note above test. |
| `my_room_equipment_joins_by_record_slot_byte` | `FUN_004a3730` stores each item by record byte `+0x18` (<17), last wins; `EV_EQUIP_JOIN` | WRONG CODE | Rewrote `my_room_equipment`/`my_room_equipment_from_character` to record-byte slot join and rewrote test (renamed from `my_room_resolves_equipment_skipping_gaps`). |
| `my_room_reads_fetched_character_equipment` | same record-byte slot join; `EV_EQUIP_JOIN` | WRONG CODE | Rewrote test to non-ordinal equipment words and slot-order output. |
| `my_room_character_without_gear_wears_nothing` | `FUN_004a3730` skips zero/unknown ids; `EV_EQUIP_JOIN` | CONFIRMED | Rewrote OPEN marker to static seam comment with fresh ev. |
| `myroom_slot_codes_cover_eleven_buttons_in_order` | authored `0x15200005..0F` code run; no exe click case (`EV_MY_A`) | CONFIRMED | Seam mapping; no exe handler claim. |
| `myroom_dispatch_names_bag_gift_and_chrome_codes` | `FUN_004a3ee0` cases for tabs/pagers/status/vacate/back/goshop; `EV_MY_A` | CONFIRMED | Fresh batch confirms cases. |
| `myroom_action_hit_rides_staged_rects` | staged-rect hit filter (ADR-0003); pure seam | CONFIRMED | Seam: shell hit test over parsed rects. |
| `myroom_equip_slot_follows_the_exe_derivation` | `FUN_004a49f0` type 5->slot 11, type range->0, slot byte <17; `EV_MY_A` | CONFIRMED | Fresh batch confirms derivation. |
| `myroom_record_slot_reads_file_byte_0x18` | file byte +0x18 join ASSUMED; exe reads record +0x18 (`EV_MY_A`) | OPEN DEVIATION | Comment above test states OPEN join; next step loader trace. |
| `myroom_selection_starts_cleared_and_clamps` | pure page clamp (bag pager `FUN_004a3ee0` cases 2d/2e); `EV_MY_A` | CONFIRMED | Seam: pure state clamp. |
| `myroom_bag_cells_read_fixed_inventory_slots` | `FUN_004a7490` page*10+cell indexing; `EV_MY_A` | WRONG TEST | Rewrote for fixed cell slots (sparse gaps stay blank), added `myroom_bag_cell_row`; fresh ev above test. |
| `bag_pager_over_twelve_rows_clamps_both_ends_and_keeps_page_digits` | `FUN_004a3ee0` 2d/2e clamp; `+0x358` count capacity/10; `FUN_004a9050` digits; `EV_MY_A` | WRONG TEST | Updated page count to capacity/10=3 and fixed-cell row expectation; fresh ev in comment. |
| `slot_filter_narrows_the_bag_by_the_record_slot_byte` | ours-by-design filter; no exe filter (`EV_MY_A` bag refresh has none) | OPEN DEVIATION | Seam explicitly labelled ours-by-design; next step keep unclaimed. |
| `myroom_gift_views_resolve_names_and_senders` | 2001 handler `FUN_0055a350` reads item-gift list (type 0) then music-gift list (type 1) and appends `0x24`-stride rows via `FUN_005647e0`; `FUN_004a8dc0` pages 5 per page; `FUN_0051ef30`/`FUN_0051f1a0` resolve item name from table `+0x1c` and song title from catalog `+0x6c`; fresh `ev_8a6a88…`, `ev_fefecb…`, `ev_98c800…`, `ev_003f31…`, `ev_bfa8ca…` | CONFIRMED | Item-first then music order matches the 2001 parser; test doc now cites source. (5018 `FUN_00562eb0` fills the separate 0x168 GiftView message run in wire order.) |
| `myroom_gift_pager_holds_left_clamps_right_and_clears_selection` | `FUN_004a3ee0` cases 48/49; LEFT holds at 0, RIGHT clamps; `EV_MY_A` | WRONG CODE | Fixed `turn_gift_page` LEFT to hold and rewrote test; fresh ev above test. |
| `myroom_identity_captions_carry_character_fields` | formats `FUN_004a7a80`; `EV_MY_D` | CONFIRMED | Fresh batch confirms `" %d"` fields; cash stays out. |
| `player_info_starts_with_exe_cleared_defaults` | constructor clear seam; field map OPEN | OPEN DEVIATION | Existing OPEN note; next step field map from 0x53f9e0. |
| `myroom_status_next_up_prints_the_level_threshold_not_the_experience` | `FUN_004a7a80` table[level] <99; `EV_MY_D`, `EV_READ` | CONFIRMED | Fresh table read confirms 884/1819/…/5667783. |
| `myroom_status_prints_the_exe_number_and_penalty_formats` | `FUN_004a7a80` `" %d"`, `"Lv %d"`; `EV_MY_D` | CONFIRMED | Fresh batch confirms formats. |
| `myroom_status_prints_the_web_served_rank_with_the_exe_format` | `FUN_004a7a80` `" %d 등"` nonzero rank; `EV_MY_D` | CONFIRMED | Fresh format; feed writer OPEN noted. |
| `myroom_cash_point_caption_reads_the_character_cash_point` | `FUN_004a7a80` `"%d PT"`; `EV_MY_D` | CONFIRMED | Fresh batch confirms format. |
| `lanking_live_rows_follow_broadcast_order_skipping_seats` | no exe Lanking consumer; `EV_MY_B` 2028 handler only | OPEN DEVIATION | Shell row filter; next step live board capture. |
| `lanking_live_rows_stay_empty_without_broadcast` | same shell filter | OPEN DEVIATION | Next step live board capture. |
| `lanking_positions_follow_catalog_order` | no exe Lanking painter/handler | OPEN DEVIATION | Next step live board capture. |
| `lanking_row_for_song_resolves_catalog_position` | no exe Lanking lookup handler | OPEN DEVIATION | Next step live board capture. |
| `lanking_row_for_song_misses_dead_slots_and_unknown_ids` | no exe Lanking lookup handler | OPEN DEVIATION | Next step live board capture. |
| `lanking_caption_counts_rows` | shell caption format | OPEN DEVIATION | Next step live board capture. |
| `lanking_clicks_answer_the_exe_named_sort_and_pager_codes` | authored codes; zero exe refs (`docs/parity/lanking-statics.md`) | OPEN DEVIATION | Comment rewritten as shell-side; next step live entry/sweep. |
| `lanking_row_picks_answer_the_left_hit_areas` | authored hit areas; no exe handler | OPEN DEVIATION | Comment rewritten as shell-side; next step live sweep. |
| `lanking_songs_read_catalog_fields_and_sort_keys` | shell sort design; no exe sort arm | OPEN DEVIATION | Next step live board capture. |
| `lanking_rank_cells_render_fetched_lines_and_blank_fill` | 2028 rows pinned (`FUN_0055b230`, `EV_MY_B`), cell mapping shell | OPEN DEVIATION | Next step live board capture. |
| `myroom_bag_pager_frames_spell_the_exe_01_of_03` | `FUN_004a9050` four digit frames from `+0x354/+0x358`; `EV_MY_A` | CONFIRMED | Fresh ev; page count capacity/10 matches. |
| `myroom_wallet_captions_read_the_wallet` | MGAME/O2JAM from `FUN_004a3400` (`EV_MY_F`); no literal writer for `59..5B` (`EV_SRCH_59`, `EV_SRCH_5A`) | OPEN DEVIATION | Comment marks unmapped cash captions; next step computed-ref sweep/capture. |
| `myroom_cluster_pins_observable_outputs_hash` | shell generation hash only; no exe value claim | CONFIRMED | Seam: module-move generation guard. |

## `src/screens/side/myroom.rs` and sibling side modules (13)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `myroom_bag_page_clamps_at_both_ends` | `FUN_004a3ee0` 2d/2e; `EV_MY_A` | CONFIRMED | Fresh ev above test. |
| `myroom_equip_slot_type_range_override` | `FUN_004a49f0`; `EV_MY_A` | CONFIRMED | Fresh ev above test. |
| `gift_row_art_stays_hidden_on_the_my_bag_face` | `FUN_004a8ba0`; `EV_TAB` | CONFIRMED | Fresh assembly enables gift family only on nonzero tab; comment updated. |
| `myroom_well_codes_skip_equipment_slot_eleven` | `FUN_004a49f0`/`FUN_004a73b0` skip slot 11; `EV_MY_A`, `EV_MY_E` | CONFIRMED | Added helper/test; fixed well-code mapping and 17-slot array. |
| `picroom_pass_inks_its_pinned_two_lines` | `FUN_004a8010` word 1 two fixed literals no date; `EV_MY_D` | WRONG CODE | Removed bogus date suffix; rewritten and pinned fresh ev. |
| `long_pass_adds_the_date_line_and_four_skill_rows` | `FUN_004a8010` word 0x100 FREEINFO1/2 + skills at 0x43; `EV_MY_D` | WRONG CODE | Fixed formats and code layout; test rewritten. |
| `long_pass_without_skill_rows_keeps_its_extra_date_line` | same 0x100 branch, FREEINFO2 date; `EV_MY_D` | WRONG CODE | Fixed code line and expectation. |
| `unstaged_and_unknown_pass_words_leave_the_cells_blank` | `FUN_004a8010` unknown word falls through; `EV_MY_D` | CONFIRMED | Fresh batch confirms blank path. |
| `skill_rows_never_exceed_the_exe_four_record_loop` | `FUN_004a8010` loops parsed vector, no literal 4 cap; `EV_MY_D` | OPEN DEVIATION | Fixed output overwrite code base; cap 4 remains staged-input bound, marked OPEN above test. |
| `the_seven_key_refusals_carry_the_exe_literals` | file `0x244cc0` 141 bytes, `0x244e28` 57 bytes | CONFIRMED | Fresh byte read lengths/prefix/suffix confirmed. |
| `bag_expanded_message_substitutes_the_before_and_after_slot_counts` | file `0x248f08` `(%d …) -> (%d …)` | CONFIRMED | Fresh byte read confirms both substitutions. |
| `threshold_table_starts_with_the_pinned_first_three_values` | file `0x24776c` table first values; `EV_READ` | CONFIRMED | Fresh table read 884/1819/2839. |
| `threshold_is_present_for_level_zero_but_absent_at_the_table_end` | table 99 entries, last 5 667 783; `EV_MY_D`, `EV_READ` | CONFIRMED | Fresh table: level 0 Some(884), 98 Some(5667783), 99 None. |

## `src/screens/game/mod.rs` (75)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `room_messenger_hover_repaints_the_pinned_body_frame` | `FUN_004f6fd0` -> `FUN_0042f850` frame word rest+1, paints record 0; `EV_HOVER`, `EV_FRAME` | CONFIRMED | Fresh hover mechanism confirms frame-0 mount. |
| `note_save_posts_event_57_and_closes_the_open_sheet` | `FUN_00471430` fresh `ev_aea8ab83…`: new-note SAVE posts `0x39` then `FUN_00478c90(100,0,0,0)` closing the sheet; dispatch records `last_close_event` and `press_messenger_control_code` clears the open sheet | FIXED CODE | New guard added with the note-save fix: first press returns `Some`, records `(0x39,0)` and close `(100,0)`, second press returns `None`; RED before fix (sheet stayed open), mutation RED (`close_event: None`), GREEN after. |
| `messenger_lamp_alert_fades_and_the_messenger_button_resets_it` | `FUN_004c0690` stores arg, stops/starts lamps with 800 ms `FUN_0042f400`; `EV_MY_D`, `EV_FRAME` | CONFIRMED | Fresh batch confirms 800 ms and zero-arg stop. |
| `myroom_entry_paints_inventory_panel_not_status_plate` | default face from capture pack; badge flag writer OPEN | OPEN DEVIATION | Next step watch control `+0x60` writer; comment already notes. |
| `myroom_status_face_restores_the_plate_and_inventory_button` | panel seam / staged face filter | CONFIRMED | Seam: both staged faces through state seam. |
| `myroom_rest_paints_the_baked_plates_and_hover_mounts_frame_zero` | exe pair pixel samples + hover mechanism | OPEN DEVIATION | Capture-pinned rest pixels; hover mechanism fresh; next step static/GDI rest art. |
| `myroom_inventory_face_paints_the_staged_selection_frame_without_amber` | synthetic frame body over staged rect; click path | CONFIRMED | Seam: synthetic selection art; click/paint chain. |
| `myroom_empty_bag_cell_paints_no_selection_frame` | exe2 pack empty-bag negative; capture-pinned | OPEN DEVIATION | Existing OPEN note; next step static guard/capture. |
| `myroom_status_face_paints_the_staged_selection_frame_without_amber` | synthetic staged frame survives face filter | CONFIRMED | Seam: synthetic paint. |
| `myroom_gift_tab_switches_the_enabled_controls_and_page_frame` | `FUN_004a8ba0` tab enable; `FUN_004a94b0` digit frames; `EV_TAB`, `EV_FRAME2` | WRONG TEST | Replaced tab-layer frame helper with page/count digit selector; updated expectation to record 0; live pixel pair remains OPEN. |
| `myroom_present_box_tab_switches_the_lower_panel_to_gift_rows` | `FUN_004a3ee0` tab words 0/1; `EV_MY_A` | CONFIRMED | Fresh dispatcher confirms tab switch; synthetic paint seam. |
| `my_bag_press_closes_the_present_box_and_restores_the_bag_grid_from_boot` | `FUN_004a3ee0` cases 0x15600045/46; `EV_MY_A` | CONFIRMED | Fresh dispatcher matches; no wire. |
| `myroom_hair_slot_press_keeps_the_bag_rows_and_selection_frame` | capture pack hair press; no exe slot case | OPEN DEVIATION | Capture-pinned; next step per-slot sweep. |
| `myroom_slot_presses_leave_the_bag_and_gift_state_untouched` | `FUN_004a3ee0` no slot case; `FUN_004a7490` unfiltered; `EV_MY_A` | OPEN DEVIATION | Existing OPEN grade; static negative confirmed, live sweep OPEN. |
| `myroom_slot_and_gift_picks_keep_staged_frames_without_amber` | frame body ours/capture; no frame on slot press | OPEN DEVIATION | Next step capture for gift highlight; comment notes OPEN 8. |
| `myroom_slot_click_selects_through_staged_rect` | staged-rect click seam | CONFIRMED | Seam: pure staged-rect dispatch. |
| `myroom_bag_pager_turns_over_staged_inventory` | `FUN_004a3ee0` 2d/2e count `+0x358`=capacity/10; `EV_MY_A` | WRONG TEST | Updated to 3-page clamp (capacity/10), fresh ev in comment. |
| `myroom_bag_cell_pick_queues_5004_with_the_exe_bag_index` | `FUN_004a3ee0` records index + cue; `FUN_004a49f0` sends 5004 slot+index; `EV_MY_A` | CONFIRMED | Fresh batch confirms; cell slot/index path. |
| `myroom_equip_queues_5004_with_derived_slot` | apply control `0x15203035` is ours-by-design; slot derivation `FUN_004a49f0`; 5004 body | OPEN DEVIATION | Exe has no apply case in `FUN_004a3ee0`; real gesture is the bag-cell press (already pinned by `myroom_bag_cell_pick_queues_5004_with_the_exe_bag_index`). Next evidence step: rig walk of the equip gesture; apply control stays unclaimed. |
| `myroom_bag_pages_probed_inventory_in_server_order` | `FUN_004a7490` direct page*10+cell; `EV_MY_A` | WRONG TEST | Rewrote to fixed cells 0/2/4, blank cells leave cursor, pager 3 pages. |
| `myroom_vacate_ok_queues_5002_with_selected_slot_and_item` | `FUN_004a4c50(2,4,1)` -> `FUN_004a4df0(0x138a,0,0)` 5002 body (4-byte selection + 4-byte item id); `EV_ITEMSELL` | WRONG CODE | Fixed `confirm_myroom_action` to queue 5002 and stop local clear/restage; rewrote test (renamed). |
| `myroom_vacate_refuses_empty_and_default_items_before_confirming` | `FUN_004a3ee0` ITEMSELL texts files 0x2491c0/0x248acc/0x248a90 (`EV_MY_A`); OK 5002 (`EV_ITEMSELL`) | WRONG CODE | OK now asserts 5002 body and slot stays worn until 5003 reply. |
| `myroom_vacate_ok_queues_the_exe_5002_body` | exe press opens confirm; OK `FUN_004a4c50(2,4,1)` builds 5002 two-word body; `EV_ITEMSELL` | WRONG CODE | Rewrote weak no-wire test to drive OK and pin one 5002 send/body (renamed). |
| `myroom_apply_restages_the_room_avatar` | restage hook shell post-apply; apply control ours; exe 5005 reply `FUN_004a54e0` case `0x138d` folds worn slot via `FUN_004a3c80`/`FUN_004a3dc0` and repaints wells/bag via `FUN_004a73b0`/`FUN_004a7490` (fresh `ev_ac3306…`, `ev_111246…`), no explicit restage call; reply tail roles OPEN | OPEN DEVIATION | Apply control `0x15203035` has no exe case and its local mirror is ours-by-design. Next evidence step: rig capture of the real equip gesture and 5005 fold. |
| `myroom_5024_reply_inks_item_and_music_outcomes` | `FUN_004a54e0` 5024 wait/follow-up 0x1392, notices; `EV_MY_D` | CONFIRMED | Fresh batch confirms follow-up and notice arms; exact byte tables existing pin. |
| `myroom_gift_cell_press_queues_5023_for_that_record` | `FUN_004a3ee0` gift-cell branch calls 0x139f; `EV_MY_A` | CONFIRMED | Fresh dispatcher branch confirms 5023 queue. |
| `myroom_special_bag_items_open_the_exe_confirm_texts` | `FUN_004a3ee0` types 0x19/1a/1b confirm texts at files 0x2487f8/8788/8718; `EV_MY_A` | CONFIRMED | Fresh branch confirms texts; count-word branch OPEN noted. |
| `myroom_special_item_confirm_ok_queues_the_exe_request` | `FUN_004a4c50` + `FUN_004a4df0` 0x13a6/13aa/13ac bodies; `EV_ASM` | OPEN DEVIATION | 5036 body fixed to 8 bytes (two words); 5030 new-name source stays OPEN; comment added. |
| `myroom_bagsort_press_queues_5038_and_5039_reply_repaints` | `FUN_004a4df0` 0x13ae empty + `FUN_004a54e0` 0x13af/notice; `EV_MY_A`, `EV_MY_D` | CONFIRMED | Fresh batch confirms; failure notice 0x248f40. |
| `myroom_worn_well_press_requeues_5004_with_the_worn_bag_index` | `FUN_004a49f0` well branch cue 0x1f then 5004 slot+selector; `EV_MY_A` | CONFIRMED | Fresh branch branch confirmed for slot 0; well map gap fixed. |
| `myroom_worn_well_press_without_an_owned_id_opens_the_notice` | `FUN_004a49f0` selector -1 -> notice 0x6491f4; `EV_MY_A` | CONFIRMED | Fresh notice literal/branch confirms. |
| `myroom_gift_claim_queues_5023_for_the_picked_cell` | `FUN_004a3ee0` gift-cell branch `0x1501c04a..4e` (fresh `ev_98c80087…`): `FUN_00556680(0)==0`, `FUN_0051f810`/`FUN_0051f180` resolve row, stores index at `+0xb4`, calls `FUN_004a4df0(0x139f, ...)` immediately; MOVE `0x15500053` has no dispatcher case | CONFIRMED | Production already queued 5023 on cell press; test restored MOVE click and asserts a single claim after MOVE (fallback no-double-queue guard). MOVE remains labeled ours-by-design in code. |
| `myroom_entry_queues_no_wire_call` | `FUN_004a3730` no send + `FUN_004a4df0` no 5017/5018; `EV_MY_A` | CONFIRMED | Rewrote stale OPEN marker as static negative. |
| `myroom_captions_paint_into_their_bnd_rects` | staged TEXT rect paint seam | CONFIRMED | Seam: synthetic rect paint, no exe value claim. |
| `myroom_bag_source_lands_with_avatar_source` | shell staging path | CONFIRMED | Seam: production boot staging chain; synthetic table. |
| `myroom_side_entry_paints_equipped_figure` | staged figure paint path | CONFIRMED | Seam: synthetic archive and figure stack. |
| `myroom_worn_item_inks_its_staged_equipment_well` | `FUN_004a3730` record-byte join `EV_MY_A`; synthetic portrait | CONFIRMED | Fresh join + seam paint. |
| `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | `FUN_004a3730` stores by record byte `+0x18` <17; `EV_MY_A` | CONFIRMED | Fresh entry read confirms; fixed 17-slot array/well mapping. |
| `myroom_figure_breathes_on_the_paint_clock` | avatar animation clock existing pin; synthetic figure | CONFIRMED | Seam: pure avatar paint clock. |
| `myroom_money_captions_read_the_single_wallet` | MGAME/O2JAM `FUN_004a3400` (`EV_MY_F`); `59..5B` no writer literal (`EV_SRCH_59`, `EV_SRCH_5A`) | OPEN DEVIATION | Comment marks unmapped cash captions; next step computed-ref/capture. |
| `myroom_screen_cluster_pins_clicks_captions_and_painted_pixels` | shell generation hash / staged paint | CONFIRMED | Seam: synthetic state/paint generation guard; hash unchanged. |
| `myroom_info_plate_paints_win_rate_from_staged_battles` | `FUN_004a7a80` writes no `0x1540003c`; full-image literal search zero; `EV_MY_D`, `EV_SRCH_C` | OPEN DEVIATION | Comment marks shell formula OPEN; next step computed-ref/capture. |
| `myroom_info_plate_paints_next_up_exp_from_the_level_threshold` | `FUN_004a7a80` table[level]<99; `EV_MY_D`, `EV_READ` | CONFIRMED | Fresh table read; comment fixed with real ev. |
| `myroom_status_inks_the_staged_rank_word_in_its_bnd_rect` | `FUN_004a7a80` rank format; feed word writer OPEN; `EV_MY_D` | CONFIRMED | Fresh batch confirms format/paint; feed OPEN noted. |
| `myroom_pc_room_mark_stages_frame_one_only_for_the_exe_pass_words` | `FUN_004a3730` calls `FUN_0042f870(1,0)`; `FUN_0042fff0` record=frame-1; `EV_MY_A`, `EV_FRAME` | WRONG TEST | Fixed production to select record 0 and rewrote pixel expectations. |
| `myroom_status_fits_a_long_nickname_inside_121_pixels` | `FUN_004a7a80`; `EV_MY_D` | CONFIRMED | Fresh batch confirms 121-pixel fit; modern rasterizer presentation. |
| `myroom_info_plate_leaves_unpinned_money_rank_guild_skills_notice_blank` | identity caption boundary OPEN | OPEN DEVIATION | Existing OPEN; next step source pins; win-rate is not in this list. |
| `myroom_gift_claim_lands_item_in_staged_bag` | 5024 success fold (existing doc pin; full 5024 arm not re-read) | OPEN DEVIATION | Next step full 5024 success-arm static read. |
| `myroom_staged_notice_text_inks_its_bnd_rect` | `FUN_004a9890` text draw on 0x15500068; `EV_MY_D` | CONFIRMED | Fresh batch confirms draw; content source staged OPEN. |
| `myroom_notice_board_selects_initial_record_zero` | `FUN_004a9890` `FUN_0042f5a0(2)` -> frame word 1 -> record 0; `EV_MY_D`, `EV_FRAME` | WRONG TEST | Renamed and rewrote test; fixed frame selector to record 0. |
| `myroom_staged_pass_inks_the_pinned_freeinfo_lines` | `FUN_004a8010` word1 text; `EV_MY_D` | CONFIRMED | Fixed freeinfo output; render test still valid. |
| `myroom_gift_left_click_holds_the_first_staged_page` | `FUN_004a3ee0` 0x15200048 holds page 0; `EV_MY_A` | WRONG CODE | Fixed `turn_gift_page` and renamed/rewrote test; fresh ev above test. |
| `myroom_webavatar_posts_the_exe_register_notice_without_a_browser_claim` | `FUN_004a3eb0` cue 13, `FUN_004a4960` notice `0x2491e0`, `FUN_004a7010` upload form; `EV_MY_C`, `EV_MY_B` | OPEN DEVIATION | Comment marks helper/browser result OPEN; next step live press capture. |
| `myroom_conference_and_messenger_branches_post_their_pinned_sheets` | `FUN_004a3ee0` cases 0x6b/0x6d + branches; `EV_MY_A`, `EV_MY_B` | CONFIRMED | Fresh dispatcher branch tree confirmed; text literals existing pinned. |
| `myroom_special_reply_folds_nickname_and_penalty_then_posts_its_notice` | `FUN_004a54e0` 0x13a7/0x13ab fold arms; `EV_MY_D` | CONFIRMED | Fresh batch covers fold path; seam sheet dismissal. |
| `myroom_special_reply_inks_the_exe_copy_in_the_one_ok_sheet` | literal prefix bytes; existing byte pins | CONFIRMED | Seam: byte-string formatter. |
| `myroom_messenger_press_opens_the_pinned_liveness_sheet_and_ok_clears_it` | `FUN_004a3ee0` 0x6d -> one type-2 box (0x647dc0) on default; `EV_MY_A`, `EV_MY_B` | CONFIRMED | Fresh branch + B8 pack; one-OK dismissal seam. |
| `messenger_host_press_paths_name_the_pinned_arm_and_the_open_arms` | five host control codes from ControlList; B8/W2 packs; `EV_MESS` | CONFIRMED | Fresh host table; unpinned three stay N-HOST. |
| `myroom_p0_controls_answer_nothing_and_queue_no_wire` | `FUN_004a3ee0` cases + no alarm/notice image cases; `EV_MY_A` | CONFIRMED | Updated stale OPEN marker; outbox emptiness seam. |
| `myroom_hand_session_walks_slots_bag_and_gifts` | mixed shell session: slot selector `0x15200005..0F` has no `FUN_004a3ee0` case (cursor-only shell state) and MOVE `0x15500053` has no exe case; equip/gift sends ride the exe bag-cell/gift-cell branches (`FUN_004a3ee0`/`FUN_004a49f0`, `ev_98c80087…`) | OPEN DEVIATION | Next evidence step: rig hand session with exe captures; slot-selector/MOVE shell state stays unclaimed. |
| `myroom_back_click_returns_to_the_lobby` | `FUN_004a3ee0` 0x15200002 -> state 2 + empty 0x138f; `EV_MY_A` | CONFIRMED | Fresh dispatch confirms empty 5007 and exit. |
| `messenger_hover_repaints_the_parent_relative_staged_record` | no Messenger mount capture (`N-MOUNT`) | OPEN DEVIATION | Comment marks OPEN; next step mount pack. |
| `messenger_sheet_keeps_the_host_bgm_while_it_blocks_host_clicks` | BGM coexistence resolved-call negative only (`N-AUDIO`) | OPEN DEVIATION | Comment marks OPEN; next step owned-sink capture. |
| `lanking_sort_click_resorts_the_staged_board` | no exe Lanking handler/painter | OPEN DEVIATION | Comment marks OPEN; next step live board. |
| `lanking_sort_title_orders_out_of_sequence_catalogs` | no exe Lanking sort | OPEN DEVIATION | Comment marks OPEN; next step live board. |
| `lanking_pager_turns_five_row_pages` | no exe Lanking pager | OPEN DEVIATION | Comment marks OPEN; next step live board. |
| `lanking_row_pick_names_the_musicname_caption` | no exe Lanking painter | OPEN DEVIATION | Comment marks OPEN; next step live board. |
| `lanking_rview_renders_the_staged_2028_board` | 2028 fill `FUN_0055b230` (`EV_MY_B`); no exe cell painter | OPEN DEVIATION | Comment marks OPEN; next step live board. |
| `lanking_hand_session_sorts_pages_picks_and_renders` | shell-only Lanking session | OPEN DEVIATION | Comment marks OPEN; next step live board. |
| `lanking_board_stages_songs_from_catalog` | shell catalog list | OPEN DEVIATION | Comment marks OPEN; next step live board. |
| `myroom_back_and_worn_well_press_cue_their_slots` | `FUN_004a3ee0` BACK cue 0x23; `FUN_004a49f0` well cue 0x1f; `EV_MY_A` | CONFIRMED | Fresh batch confirms cues and 5004/5007. |
| `myroom_bag_and_well_presses_need_the_inventory_face` | `FUN_004a77c0` zero gate + setter `FUN_004a77e0`; bag cue 0x18, well cue 0x1f; `EV_MY_A` | CONFIRMED | Fresh functions confirm gate and cues. |
| `lanking_unstaged_clicks_land_nowhere` | no Lanking exe handler; empty placement seam | OPEN DEVIATION | Comment marks OPEN; next step live board. |
| `lanking_chrome_sweep_presses_every_staged_control` | shell sweep; zero exe refs | OPEN DEVIATION | Comment marks OPEN; next step live sweep. |
| `myroom_chrome_sweep_presses_every_staged_control` | mixed MyRoom dispatch over exe cases (`EV_MY_A`); empty-slot ITEMSELL notice, no wire | CONFIRMED | Updated pager to 3 pages; comment no longer claims local-clear OPEN; ITEMSELL OK body pinned by `EV_ITEMSELL`. |

## Tier 3 legs and shots

### `crates/recomp2jam/src/live_myroom_input_legs.rs` (11)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `tier3_live_myroom_back_click_leaves_the_side_and_sends_5007_from_boot` | `FUN_004a3ee0` BACK state 2 + empty 0x138f; `EV_MY_A` | CONFIRMED | Fresh dispatch confirms; live chain named. |
| `tier3_live_myroom_goshop_click_mounts_the_shop_board_without_a_send_from_boot` | `FUN_004a3ee0` 0x15200003 calls `FUN_00478c50(3)` only; `EV_MY_A`, `EV_MY_D` | CONFIRMED | Fresh state-request helper confirms no wire. |
| `tier3_live_myroom_itemsell_click_asks_then_queues_5002_from_boot` | `FUN_004a3ee0` ITEMSELL confirm; OK `FUN_004a4c50(2,4,1)` -> `FUN_004a4df0(0x138a,0,0)` 5002; `EV_ITEMSELL` | WRONG CODE | Rewrote boot leg to expect the 5002 frame (selection 0, worn item id), slot unchanged until 5003. |
| `tier3_live_myroom_conference_click_posts_the_type_20_sheet_from_boot` | `FUN_004a3ee0` 0x6b -> `FUN_00478c90(0x14,0,0,0)`; `EV_MY_A` | CONFIRMED | Fresh branch confirms empty caption/no wire; one-OK paint is shell stand-in. |
| `tier3_live_myroom_bagsort_click_sends_the_empty_5038_from_boot` | `FUN_004a3ee0` 0x6c -> `FUN_004a4df0(0x13ae,0,0)` empty header; `EV_MY_A`, `EV_ASM` | CONFIRMED | Fresh builder confirms empty body. |
| `tier3_live_myroom_messenger_click_posts_the_no_connection_sheet_from_boot` | `FUN_004a3ee0` 0x6d branch + text bytes; `EV_MY_A`, `EV_MY_B` | CONFIRMED | Fresh branch tree confirms default; text existing pinned. |
| `tier3_live_gift_view_5018_answer_mounts_the_sheet_from_boot` | `FUN_00490950` 0x139a count -> 0xc; `FUN_0045a0d0`/`45a210`; `EV_MY_B` | CONFIRMED | Fresh handler/constructor/show confirm mount. |
| `tier3_live_gift_view_ok_press_reads_the_shown_message_from_boot` | `FUN_0045a430` OK + `FUN_004953f0` 5019 read-out; `EV_MY_B` | CONFIRMED | Fresh batch confirms read-out and erase. |
| `tier3_live_gift_view_page_presses_step_and_hold_the_cursor_from_boot` | `FUN_0045a430` LEFT holds at 0, RIGHT wraps; `EV_MY_B` | CONFIRMED | Fresh travel arms match; pager writer confirmed. |
| `tier3_live_gift_view_go_to_box_press_reenters_myroom_with_5006_from_boot` | `FUN_0045a430` GO gate; `FUN_00490950` case `0xc` read-out + 5006 + state 4; `EV_MY_B` | CONFIRMED | Fresh handler confirms empty 5006 and read-out. |
| `tier3_live_change_nickname_sheet_ok_posts_5032_and_cancel_posts_nothing_from_boot` | `FUN_0045bd50` 0x2e200005 re-enters search, 0x2e200006 closes; `EV_MC_B`; 5033 mount existing pin | CONFIRMED | Fresh handler confirms OK/CANCEL; mount path existing evidence. |

### `crates/recomp2jam/src/live_myroom_legs.rs` (3)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `live_master_role_myroom_toggles_faces_and_keeps_selection_local` | no master-session exe frame (`E-M`); our boot path | OPEN DEVIATION | Existing RIG OPEN comment; next step qualified master-session frame. |
| `tier3_live_myroom_slot_press_leaves_the_bag_rows_painted` | `FUN_004a3ee0`/`FUN_004a4c50` no slot case; `FUN_004a7490` unfiltered; `EV_MY_A` | CONFIRMED | Fresh negative confirmed; live chain named. |
| `live_myroom_boot_keeps_cleared_player_info_defaults_on_the_status_plate` | `FUN_004a7a80` formats (`EV_MY_D`); win-rate `0x1540003c` has no writer literal (`EV_SRCH_C`) | OPEN DEVIATION | Comment marks win-rate caption source OPEN; other defaults fresh-confirmed. |

### `crates/recomp2jam/src/live_messenger_legs.rs` (20)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `live_messenger_sheet_keeps_the_boot_scene_cue_on_the_null_backend` | audio coexistence shell invariant; `N-AUDIO` | OPEN DEVIATION | Next step owned-sink capture. |
| `tier3_live_room_messenger_sheet_keeps_the_host_scene_cue` | `FUN_005a5190` hub has no BGM selector calls (`EV_MESS`); synthetic null sink | OPEN DEVIATION | Fresh hub callee list supports negative; next step owned sink. |
| `live_display_mode_change_plans_the_native_rebuild_from_boot` | window hub seam; existing pin | CONFIRMED | Seam: window-mode seam contract. |
| `live_cash_bill_and_bingo_ui_events_open_one_sheet_after_the_prior_closes` | `FUN_005a5190` routes 0x12/0x13; `EV_MESS` | CONFIRMED | Fresh hub routes confirm. |
| `live_qa_ui_event_uses_the_exe_scene_two_rect_shift` | `FUN_0045f190` scene 2 adds 0x32 x/width; `EV_MESS` | CONFIRMED | Fresh batch confirms. |
| `live_both_global_web_sheets_show_then_hide_on_the_app_event` | `FUN_005a5190`/`FUN_005a8b20`; `EV_MESS` | CONFIRMED | Fresh show helper confirms. |
| `live_uhp_start_names_the_success_caption_and_4046_frame` | UHP relay seam; existing pin | CONFIRMED | Seam contract; listed unverified. |
| `live_error_popup_accepts_supplied_text_and_mapped_codes` | `FUN_005a3820` error text table; `EV_MESS`; popup host seam | CONFIRMED | Fresh table; window seam. |
| `live_supplied_error_paints_a_popup_over_the_boot_frame` | error popup paint seam | CONFIRMED | Seam: window/popup layer. |
| `live_mapped_error_code_paints_the_pinned_text_over_the_boot_frame` | `FUN_005a3820` table text; `EV_MESS` | CONFIRMED | Fresh text table. |
| `live_zero_error_code_leaves_the_boot_frame_unchanged` | | CONFIRMED | Seam: no popup on no error. |
| `live_cursor_request_applies_the_persisted_mode_to_the_pointer_arm` | window cursor seam | CONFIRMED | Seam: winit pointer contract. |
| `live_window_close_takes_the_boot_session_to_the_exit_decision` | window close seam | CONFIRMED | Seam: window close contract. |
| `live_messenger_control_main_chrome_tab_switch_from_boot` | `FUN_00461500` chat tabs; `EV_MC_A` | CONFIRMED | Seam opener + fresh handler; live pointer path. |
| `live_messenger_control_friend_row_select_from_boot` | `FUN_00460730`; `EV_MC_A` | CONFIRMED | Fresh handler; seam opener. |
| `live_messenger_control_note_row_event_from_boot` | `FUN_00461500` event 0x35 argument `row+page*8`; `EV_MC_A` | WRONG CODE | Fixed dispatch/state argument and assertions (code 0x35, arg 2); fresh ev. |
| `live_messenger_control_note_dialog_close_from_boot` | `FUN_00471430` close 100; `EV_MC_A` | CONFIRMED | Fresh handler. |
| `live_messenger_control_whisper_ok_stages_the_room_target_without_a_wire_frame_from_boot` (legacy `live_messenger_control_whisper_send_on_loopback_from_boot`) | `FUN_00457970` fresh `ev_223bf108…` closes 100, selects peer via `FUN_00457bc0`, posts parent `(0xf,1)`; forwarder/handler `FUN_0048c2f0`/`FUN_00490870` fresh `ev_9c0a5522…` lights WHISPER tab and sets mode 3; no 2017 frame (`FUN_00457600` peer getter + `FUN_00492960` mode getter fresh `ev_a2dd0382…`) | FIXED CODE | Renamed to match behavior; removed direct 2017 queue from `press_messenger_control_code`; OK now stages `room_whisper_target`, sets `RoomChatTab::Whisper`, posts parent `(0xf,1)`, and closes the sheet. Red: old code had no target and left sheet open; green after; mutation RED (parent subtype 0). |
| `live_messenger_control_emotion_page_wrap_from_boot` | `FUN_00459e60` modulo; `EV_MC_B` | CONFIRMED | Fresh handler. |
| `live_messenger_control_nickname_post_from_boot` | `FUN_0045bd50` event 0x13a8; `EV_MC_B` | CONFIRMED | Fresh handler. |

### `crates/recomp2jam/src/shots.rs` (5)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `myroom_shot_scenario_replaces_the_worn_figure_with_the_naked_kit` | exe naked-kit capture pack (#243/#375); synthetic/shots | OPEN DEVIATION | Capture-pinned shot staging; next step static/default body record pin. |
| `myroom_shot_scenario_stages_the_exe_pass_word` | shot scenario stages pass word 1; word 1 semantics `FUN_004a3730` (`EV_MY_A`) | OPEN DEVIATION | Shot scenario choice is shell presentation; next step shot pack provenance. |
| `myroom_walk_keeps_one_face_and_selection_for_master_and_guest_roles` | `FUN_004a3730`..`0x4a998c` role-byte range negative; `EV_MY_A` + existing range pin | CONFIRMED | Fresh entry confirms no role read at start; existing range pin. |
| `present_archives_stage_key_scenes` | staged bound archives include MyRoom/Lanking (archive parse; no exe value) | CONFIRMED | Seam: archive staging contract. |
| `side_shot_paints_staged_placements_for_every_screen` | side paint/leave round trip includes MyRoom/Lanking; synthetic art | CONFIRMED | Seam: staged paint/lobby restore. |

### Session and gateway tests

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `myroom_entry_sends_no_gift_list_fetch_on_the_scripted_gateway` | `FUN_004a3730` no send; `FUN_004a4df0` no 5017/5018; `EV_MY_A` | CONFIRMED | Fresh entry/dispatcher negative; tier 2 chain named. |
| `myroom_equip_sends_5004_through_scripted_gateway` | apply control ours; 5004 body `FUN_004a4df0` case 0x138c; `EV_ASM` | OPEN DEVIATION | Exe has no apply button; this gateway leg drives `0x15203035`. Real 5004 gesture is the bag-cell press (pinned). Next evidence step: live gateway rig of the bag-cell gesture; apply leg stays unclaimed. |
| `myroom_gift_claim_round_trips_and_lands_in_bag_through_scripted_gateway` | 0x139f builder + 5024 fold; `EV_MY_B`, existing 5024 pin | CONFIRMED | Request shape fresh-confirmed; 5024 success fold existing doc pin. |
| `myroom_bagsort_sends_5038_and_5039_reply_through_scripted_gateway` | `FUN_004a4df0` 0x13ae empty; `FUN_00563b20` 5039 reply; `EV_MY_A`, `EV_MY_B` | CONFIRMED | Fresh builder/reply confirm. |
| `flush_whisper_sends_pending_draft_as_2017` | 2017 wire codec contract (docs/net-protocol); exe arm no frame | CONFIRMED | Seam: codec contract. |
| `flush_whisper_sends_nothing_without_draft_or_recipient` | codec seam | CONFIRMED | Seam. |
| `channel_slash_whisper_sends_parsed_text_as_2017` | slash chat codec seam | CONFIRMED | Seam. |
| `waiting_slash_whisper_sends_parsed_text_as_2017` | slash chat codec seam | CONFIRMED | Seam. |
| `slash_reply_answers_the_last_whisper_sender` | slash reply seam | CONFIRMED | Seam. |
| `incoming_whisper_drains_into_history` | inbound whisper row seam | CONFIRMED | Seam. |
| `point_sync_5014_word_repaints_the_wallet_only_with_a_live_session_flag` | `FUN_00562e40` reads i32 + queue notice iff flag; `EV_MY_B` | CONFIRMED | Fresh handler confirms one word/flag gate. |
| `point_sync_5014_word_is_consumed_without_a_live_session_flag` | `FUN_00562e40`; `EV_MY_B` | CONFIRMED | Fresh handler confirms no notice without flag. |
| `gift_list_5018_zero_flag_rows_stage_the_present_box` | parser `FUN_00562eb0` (VA `0x562eb0`, file `0x162eb0`, fresh `ev_33f3411f…`): i32 validity nonzero returns before `FUN_00478d50` (no rows, no notice); zero reads u16 count + per-row i32 id, u8 type, four strings into `0x168` run through `FUN_00564390` (fresh `ev_d2a31ae8…`) then posts `(0x139a,0,0)` | CONFIRMED | Comment corrected: nonzero validity does not post the list notice; zero-flag rows stage in wire order. |
| `zero_validity_5024_with_verdict_four_posts_the_gift_success_caption` | `FUN_004a54e0` 5024 success notice 0x649218/0x649240; `EV_MY_D` | CONFIRMED | Fresh batch notice arms; zero-invalid branch existing pin. |
| `nonzero_validity_5024_with_verdict_four_posts_the_gift_failure_caption` | `FUN_004a54e0` 5024 failure notice; `EV_MY_D` | CONFIRMED | Fresh batch notice arms. |
| `penalty_reset_5035_code_opens_the_pinned_one_ok_sheet` | `FUN_00563a20` queues 0x13ab; `FUN_004a54e0` case 0x13ab; `EV_MY_B`, `EV_MY_D` | CONFIRMED | Fresh handler/reply notice. |
| `bag_expansion_5037_success_grows_the_bag_and_inks_the_caption` | `FUN_00563a60` reads count + clears 30 slots from global; `FUN_004a54e0` 0x13ad; `EV_MY_B`, `EV_MY_D` | CONFIRMED | Fresh handlers confirm count/global and notice. |
| `bag_sort_5039_reply_repaints_the_staged_bag_and_drops_the_cell_cursor` | `FUN_00563b20` reply parse + 0x13af repaint; `EV_MY_B`, `EV_MY_D` | CONFIRMED | Fresh reader/handler confirm. |
| `staged_bag_slot_words_drive_the_myroom_paint` | staged bag paint seam | CONFIRMED | Seam: synthetic slot words. |
| `scripted_2018_whisper_answer_stages_a_double_angle_delivery_row` | 2018 whisper answer seam | CONFIRMED | Seam: codec/history contract. |
| `scripted_2019_whisper_formats_the_sender_and_keeps_the_reply_peer` | `FUN_0055c280` (`ev_082c5e90dd44aafd998122cad8f3b040cf35e05494654c1600f1673d12486404`) | CONFIRMED | FIXED CODE/TEST: row runs `[%12s] >> %s` from wire sender/content and keeps sender for `/r`; renamed from recipient-column seam. |
| `scripted_2019_whisper_keeps_the_wire_sender_not_the_user_sheet_name` | `FUN_0055c280` (`ev_082c5e90dd44aafd998122cad8f3b040cf35e05494654c1600f1673d12486404`) | CONFIRMED | FIXED CODE/TEST: sheet display-name lookup removed; wire sender is rendered while the user sheet stays separate. |
| `scripted_2028_answer_stages_the_native_top100_rows_from_the_gateway` | `FUN_0055b230` row fill/event `0x7ec`; `EV_MY_B` | CONFIRMED | Fresh 2028 handler confirms row fields; Lanking paint OPEN noted. |
| `absent_2028_answer_leaves_the_native_top100_rows_unstaged` | no answer -> empty rows seam | CONFIRMED | Seam: empty input. |
| `flow_rejects_jumps_the_client_never_makes` | transition table from `docs/lifecycle.md`; not re-derived | OPEN DEVIATION | Includes MyRoom/Lanking edges; next step trace state-change call sites. |

## OPEN section (next evidence steps)

- **MyRoom entry default face and badge flag**: capture-pinned face + writer of badge
  control `+0x60` not read. Next: stopped-state watch on writes to that control in
  7.55 MyRoom (`myroom_entry_paints_inventory_panel_not_status_plate`,
  `live_master_role_myroom_toggles_faces_and_keeps_selection_local`).
- **MyRoom 5003 reply**: ITEMSELL OK now queues the exe 5002 body; the 5003 reply
  update path is not read yet (the slot stays worn until that reply). Next: read
  `FUN_004a54e0` 5003 arm and fold the reply.
- **MyRoom special item 5030 new-name body**: `FUN_004a4df0` 0x13a6 appends the object
  name buffer (`in_ECX+0xb8`) plus two dwords; shell sends empty ChangeName 9 bytes.
  Next: live nickname-item OK + tap to pin name bytes.
- **MyRoom MOVE control / apply control**: `0x15500053` MOVE and apply control
  `0x15203035` are ours-by-design; no exe click/site. Next: rig walk of claim/apply
  gesture.
- **MyRoom win-rate and O2/MUSIC/ITEM cash captions**: `FUN_004a7a80` writes no
  `0x1540003c`; no literal writer for `0x15400059..5B` (`EV_SRCH_C`, `EV_SRCH_59`,
  `EV_SRCH_5A`). Next: computed-reference sweep + live capture.
- **MyRoom FREEINFO word 0 and 0x20/0x800 branches**: extra globals `DAT_007795bc`,
  `DAT_00768b80`, `DAT_00768b84`, `DAT_0077959c` are not staged; four-skill cap is a
  staged-input bound, not an exe literal. Next: stage globals / decode parse input.
- **MyRoom record-slot file-to-record join**: file-to-memory layout assumed. Next: REA
  trace of item-table loader.
- **MyRoom gift row order / 5018 parser, GiftView line split, `FUN_00556680` open-box
  word, `DAT_00768b74` reader**: the 2001 run order and name resolution are now pinned
  (`FUN_0055a350`, `FUN_005647e0`, `FUN_004a8dc0`, `FUN_0051ef30`, `FUN_0051f1a0`), and
  the 5018 parser `FUN_00562eb0` is read (`i32` validity; zero then `u16` count and per
  row `i32` id + `u8` type + four strings appended through `FUN_00564390` at stride
  `0x168`, wire order). GiftView line split, the open-box sheet word and the
  `DAT_00768b74` reader stay OPEN; next: inspect one mounted gift-view frame.
- **MyRoom capture-pinned presentation**: rest pixels, wallet digit metrics/alignment,
  empty-cell selection pack, slot/gift highlight frames, hair slot press frame. Next:
  static GDI/text layout reads or qualified captures.
- **MyRoom 5024 success fold** full arm not re-read in this slice. Next: complete
  0x4a54e0 5024 read.
- **Lanking**: static negative — no exe painter, control handler, state class, or entry
  path (`docs/parity/lanking-statics.md`). All Lanking assertions are shell design.
  `Lanking_Btn_Black.ojs` two-anchor default face stays OPEN: the control has zero code
  refs and `FUN_004a9890`/no owner sets a frame; `exe_setup_frame` yields current frame
  0 (nothing painted) for its class/style. Next: live Lanking entry path capture (or
  prove none exists dynamically).
- **Messenger sheets**: the parked selector `MessengerFrameState` models per-control `+0x60`/`+0x148`/`+0x168`/`+0x164`/`+0x154` transitions for all `FUN_004f60c0` kind rows (`FUN_004f6a30`/`FUN_004f6e20`/`FUN_004f6fd0`/`FUN_004f7130` via `FUN_004f6760`; paint `FUN_0042fff0` -> `FUN_0041e0f0`/`FUN_0041df80` for classes 1/2 and `FUN_0042eba0`/`FUN_0042ebc0` for class 3). Pump `FUN_00476330` appends dialogs to vector `this+0xf70` so several coexist; `[EBP-0x128]` is a per-call stack local and `this+0x178` is last command code. Ownership is per control (`+0x60`), keyed by `(sheet, code)` with sheet-scoped hover. Static machine is pinned by mutation-red unit tests; all 12 selector rows stay OPEN DEVIATION for live feature closure (`N-MOUNT`, zero non-test callers). Next: pin one mount pack per sheet, wire selector into live Messenger input/paint and add a boot-chain guard (`docs/messenger-frame-states.md`).
- **Messenger friend invite gate**: `+0x48`/`+0x4b` handler gate is now modeled and
  closed; the control data writer is still the real peer-data source (no live friend
  row staged). Next: pin one real friend row frame when the sheet mounts.
- **Messenger main close word copy**: closed; assembly
  `ev_e89a9df5…` names pointer `+0x52c` (source dwords `+0xb8`/`+0xbc`) and target object
  pointer `+0x528` passed to `FUN_00511c70` (`begin(+0x19c)+index(+0x1ac)*0x6a5c`),
  writing `+0x6a50`/`+0x6a54`; the words and index are wired through
  `MessengerControlInputs` and dispatch test `main_close_copy_is_wired_through_dispatch_inputs`.
- **Messenger note dialog close side effect**: closed; new-note SAVE posts `0x39` then
  close 100, shell records `close_event` and closes the sheet. Note offsets (gate byte
  `+0x510`, page byte `+0x534`, count byte `+0x538`) stay abstract counters.
- **Messenger whisper OK wire**: closed; the picker selects the peer via
  `FUN_00457bc0` and posts parent `(0xf,1)` -> task `0xf` -> Room handler
  `FUN_00490870(9,0x11,1)` lights WHISPER and sets mode 3; CANCEL posts `(0xf,0)`
  (ALL, mode 0); neither arm builds a 2017 frame. 2017 comes later from the Room chat
  Enter arm using `FUN_00492960` mode and `FUN_00457600` peer.
- **Messenger emotion zero-page guard**: exe has no zero-count guard; shell defensive.
  Next: confirm zero-page sheet unreachable.
- **Messenger audio coexistence (`N-AUDIO`)**: resolved-call negative only. Next:
  owned-sink A/B capture.
- **Web page bodies / UHP / coupon**: page bodies and UHP relay text remain
  archive/document pinned; stand-ins labelled OPEN. Next: parity per page flow.

## Claims not freshly re-read in this slice

These rows are CONFIRMED on existing pinned evidence/seam contracts, not new REA
reads here: `live_billing_url_reads_the_pinned_host_page_and_session_join`,
`uhp_start_*` (4), `result_event_selector_names_only_the_pinned_notice_pages`,
`both_global_web_sheets_hide_on_the_app_event` (hub fresh, app-event helper existing),
`side_bgm_cues_follow_the_pinned_table` (MyRoom cue fresh, other rows existing),
coupon body/hash/validation tests (archived form contract), session whisper codec
tests, and the side staging/shot seams. No claim was made from the code under test as
its own oracle.

## Changes made by this audit

- `friend_rows.rs`: face/name base constants corrected to exe byte offsets
  (`0x460`/`0x3b0`), swapped labels fixed, rect test rewritten; invite `+0x48` gate
  marked OPEN.
- `note_rows.rs` + dispatch: body press event code `0x35` with `row + note_page*8`
  argument; rect offsets converted to byte offsets; tests/live leg rewritten.
- `note_dialog.rs` + dispatch: stored-note SAVE no longer posts parent event 57
  (`event: Option`); test rewritten.
- `paint/myroom.rs`: notice board and PC-room mark select record 0 (1-based frame word
  1 minus one); gift page digits now use `FUN_004a94b0` page/count selector; tests
  rewritten. `myroom_button_hover_frame` verified by `EV_HOVER`.
- `side/myroom.rs`: gift pager LEFT holds at page 0; bag cells map directly to
  `page*10+cell` (`myroom_bag_cell_row`); bag pager count is capacity/10; well codes
  skip equipment slot 11 and the worn array covers 17 slots; gift page digit helper
  added; freeinfo arm formats/layout corrected; tests updated.
- `side.rs`: `SideScreen::MyRoom.state_class` is `Some("CStateMyroom")`; side tests
  updated and Lanking tests marked OPEN.
- `game/mod.rs` + session code: fixed ITEMSELL/confirm 5036 body to two 4-byte words
  (8 bytes), updated bag pager/cell tests, notice/mark/freeinfo/gift tests, added OPEN
  comments where static behavior is not modelled.

## P1 follow-up closures (fresh 7.55 statics)

- Fresh evidence: `ev_aea8ab83…` (`FUN_00460730`, `FUN_00461500`, `FUN_00471430`,
  `FUN_00511c70`), `ev_e89a9df5…` (`FUN_00461500` assembly: `+0x52c`/`+0x528`),
  `ev_223bf108…` (`FUN_00457970`, `FUN_00457bc0`),
  `ev_9c0a5522…` (`FUN_0048c2f0`, `FUN_00490870`), `ev_a2dd0382…` (`FUN_00457600`,
  `FUN_00492960`), `ev_33f3411f…`/`ev_d2a31ae8…` (5018 parser `FUN_00562eb0` and append
  `FUN_00564390`), `ev_c7f0d828…` and `ev_72b4ff8c…` (dialog frame machine/paint),
  `ev_8a6a8800…`/`ev_fefecb64…`/`ev_98c80087…`/`ev_003f31c0…`/`ev_bfa8ca83…`
  (2001 gift table, gift-cell press). Fresh Messenger frame QA-fix reads:
  `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850` (`FUN_004f60c0`, `FUN_004f6a30`, `FUN_004f6e20`, `FUN_004f6fd0`,
  `FUN_004f7130`, `FUN_00476330`),
  `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4` (`FUN_0042f5a0`, `FUN_0042f760`, `FUN_0042f7c0`, `FUN_0042f810`,
  `FUN_0042f850`, `FUN_0042f870`, `FUN_0042f910`, `FUN_0042f9b0`, `FUN_0042fff0`),
  `ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058` (`FUN_0041e0f0`, `FUN_0041df80`, `FUN_0042eba0`, `FUN_0042ebc0`,
  `FUN_0047f110`),
  `ev_d0555a43f9e2e0f737a8f8ad45553961512c50d9a80fba3e2a05bad290186fb3` (`FUN_0042f990`, `FUN_0042f780`, `FUN_0042f400`, `FUN_004f69f0`,
  `FUN_004f72b0`, `FUN_0041e140`),
  `ev_ab12f721fcb15fc9ffcb859e786b1f07c130229797f48c99a3a0b2986b641fb8` (`FUN_0042fc10`/`FUN_0042fc70` cap seeding), `ev_c60ebcd20413b00af1774fa73a76f2d78b4ee483a9f926bd05e2f0ced6857cbb`
  (`FUN_004f6760` event dispatch) and `ev_cf34a7fa7a8130cd9d5e122d6acb9f02d9ac0897a6f599c94c2b895b553b6cd1` (`FUN_00476330` assembly).
- Closed rows: `face_hit_sends_invite_event_67_or_shows_the_refusal_notice` (FIXED CODE),
  `main_close_copies_the_selected_friend_words_and_posts_event_100` (FIXED CODE;
  dispatch guard `main_close_copy_is_wired_through_dispatch_inputs`),
  `note_save_posts_event_57_and_closes_a_new_note` (FIXED CODE; new sheet guard
  `note_save_posts_event_57_and_closes_the_open_sheet`), `gift_list_5018_zero_flag_rows_stage_the_present_box`
  (CONFIRMED), `whisper_ok_selects_a_one_to_twenty_byte_recipient_peer_without_a_wire_frame`
  (legacy `whisper_ok_sends_a_one_to_twenty_byte_recipient_with_the_2017_codec`; FIXED CODE),
  `live_messenger_control_whisper_ok_stages_the_room_target_without_a_wire_frame_from_boot`
  (legacy `live_messenger_control_whisper_send_on_loopback_from_boot`; FIXED CODE),
  `myroom_gift_views_resolve_names_and_senders` (CONFIRMED),
  `myroom_gift_claim_queues_5023_for_the_picked_cell` (CONFIRMED). The five P1
  `messenger_*` frame rows stay OPEN DEVIATION (live `N-MOUNT` reachability unwired);
  selector guards live in `messenger_frame.rs` as tier-0 seam contracts.
- Red proofs run: friend gate default returned `Invite` instead of `None`; note SAVE
  left the sheet open; whisper OK left target `None` (and old code left the sheet open);
  main-close copy test failed to compile before the copy model and dispatch mutation
  (drop `apply_inputs` word wiring) failed; note SAVE and whisper mutations failed on
  assertions.

### Messenger frame QA-fix red proofs (mutations of landed code)

Test-first red on `4abde49f` before the machine rewrite (new counterexample tests
using only the landed API; three failed on assertions while eight passed):
`messenger_kind_2000_initial_paint_and_second_press_wrap` (`left: Some(0)`,
`right: None` on initial paint), `messenger_kind_3000_and_4000_keep_press_and_frame_across_release`
(`left: Rest`, `right: Active` after release) and
`messenger_press_set_flag_survives_release_for_flag_kinds` (`left: Rest`,
`right: Active` after release).

On the fixed code, `scripts/accept-lane.sh --base main --mutation ...` was run
with real source mutations of `messenger_frame.rs`:

- `drop-cap-decrement` (`if records != 0 && matches!(self.style, 5..=7)` ->
  `if false`): `accept-lane` exit 0 (`ACCEPT: 0 failure(s)`, 2387 unmutated package tests
  passed, pin-audit clean; mutated cargo test exit 101, 7 failed tests):
  `messenger_held_press_selects_the_second_record_over_hover` `left: 3` vs `right: 2`
  (`+0x164`), `messenger_kind_mask_selects_the_exe_style_setup` `left: 4` vs `right: 3`
  (`+0x148`).
- `drop-sheet-keying` (`.position(|c| c.sheet == sheet && c.code == code)` ->
  `.position(|c| c.code == code)`): `accept-lane` exit 0 (`ACCEPT: 0 failure(s)` in 30 s,
  pin-audit clean; mutated test exit 101):
  `messenger_press_on_another_sheet_does_not_light_the_open_sheet` `left: Active` vs
  `right: Rest` (foreign sheet lit by shared code).
- `clear-1000-in-release` (kind-0 release arm widened to `0x0000 | 0x1000`):
  `accept-lane` exit 0 (`ACCEPT: 0 failure(s)` in 31 s; mutated exit 101):
  `messenger_release_returns_the_control_to_hover` `left: Rest` vs `right: Active`.
- `kind0-hover-offset` (`select_hover_frame` `rest_base.wrapping_add(1)` -> `rest_base`):
  `accept-lane` exit 0 (`ACCEPT: 0 failure(s)` in 45 s; mutated exit 101, 6 failed tests):
  `messenger_hover_selects_the_first_record_when_the_sheet_carries_it` `left: 0` vs
  `right: 1` (`+0x164`), `messenger_kind_2000_initial_paint_and_second_press_wrap`
  `left: Some(0)` vs `right: Some(1)`.
- `kind0-press-offset` (`set_press_frame` `cap.wrapping_add(1)` -> `cap`):
  `accept-lane` exit 0 (`ACCEPT: 0 failure(s)` in 33 s; mutated exit 101, 6 failed tests):
  `messenger_held_press_selects_the_second_record_over_hover` `left: 1` vs `right: 2`
  (`+0x164`), `messenger_kind_6000_and_c000_run_their_hover_and_cycle_arms`
  `left: Some(3)` vs `right: Some(4)`.
- `unscoped-hover` (`hovered == Some((sheet, code))` -> code-only compare):
  `accept-lane` exit 0 (`ACCEPT: 0 failure(s)` in 28 s; mutated exit 101):
  `messenger_press_on_another_sheet_does_not_light_the_open_sheet` `left: Hover` vs
  `right: Rest`.
- `style-3000-to-4` (kind `0x3000` row `(1, 0, 0)` -> `(4, 0, 0)`, style `(1,0)->(4,0)`):
  `accept-lane` exit 0 (`ACCEPT: 0 failure(s)` in 28 s; mutated exit 101):
  `messenger_kind_mask_selects_the_exe_style_setup` `left: 4` vs `right: 1` with
  `style for 0x86203002`.
- `style-5000-to-1` (kind `0x5000` row `(4, 0, 0)` -> `(1, 0, 0)`, style `(4,0)->(1,0)`):
  `accept-lane` exit 0 (`ACCEPT: 0 failure(s)` in 27 s; mutated exit 101):
  `messenger_kind_mask_selects_the_exe_style_setup` `left: 1` vs `right: 4` with
  `style for 0x86205002`.
- `2000-no-wrap` (`FUN_0042f9b0` wrap target `rest_base` -> `cap`):
  `accept-lane` exit 0 (`ACCEPT: 0 failure(s)` in 26 s; mutated exit 101):
  `messenger_kind_2000_initial_paint_and_second_press_wrap` `left: 3` vs `right: 1`
  (`+0x164` after second press).

All source mutations were reverted in a `finally` block after each test run; the final
tree passes 13 selector/open-pin tests and full `o2jam-shell` tests (2387 package tests).


- Remaining P1 rows stay OPEN with concrete next steps: Messenger frame selector live
  wiring and mount (`N-MOUNT`, plus rendered `N-FRAMES` pairs), MyRoom apply/equip controls
  (`0x15203035` has no exe case, real bag-cell 5004 gesture already pinned), MOVE
  fallback, slot-filter ours-by-design, capture-pinned slot/gift frames, shot
  pass-word scenario, hand session, Lanking shell-only board, web stand-ins, and Shop
  capture/stand-in chrome rows.

## Counts

(Counted from the rows above; see the verdict table.)

| verdict | count |
|---|---:|
| CONFIRMED | 178 |
| WRONG TEST | 12 |
| WRONG CODE | 12 |
| FIXED CODE | 7 |
| FIXED TEST | 0 |
| OPEN DEVIATION | 69 |
| **total** | **278** |

Baseline assigned names: 268 of 269 unchanged, plus 1 renamed baseline row
(`messenger_single_record_control_has_no_active_frame` ->
`messenger_single_record_style_6_hover_and_press_select_record_zero`). Nine added guard
rows sit in the tables above (278 rows total): three from the earlier slice
(`myroom_well_codes_skip_equipment_slot_eleven`,
`note_save_posts_event_57_and_closes_the_open_sheet`,
`main_close_copy_is_wired_through_dispatch_inputs`) and six new selector guards
(`messenger_kind_mask_selects_the_exe_style_setup`,
`messenger_kind_2000_initial_paint_and_second_press_wrap`,
`messenger_kind_3000_and_4000_keep_press_and_frame_across_release`,
`messenger_press_set_flag_survives_release_for_flag_kinds`,
`messenger_kind_7000_and_a000_toggle_and_release_rules`,
`messenger_kind_6000_and_c000_run_their_hover_and_cycle_arms`).
