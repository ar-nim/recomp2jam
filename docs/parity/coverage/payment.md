# Payment

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Payment2 EXIT chrome (`0x1E200004`): `FUN_004f5150` (file `0xf5150`) calls the billing host's message sink at vtable slot `+0x5c` with opcode `0x13a1` (5025 `SyncFreePass`, `docs/shop-buy.md`) and a zero payload word. Guard `payment2_exit_chrome_sends_sync_free_pass_with_a_zero_payload` | `file 0xf5150` → `FUN_004f5150` | virtual slot `+0x5c`, opcode `0x13a1`, data word 0 | `pinned` | `ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86`, `docs/shop-buy.md` |
| Gift-page entry: confirm event `0x1398` writes billing global `0` for shop word `1` and `2` for shop word `2`; the builder writes `gift_input.aspx?` for global `2`. Guards `approved_checkout_words_map_to_the_exe_billing_globals_tier0`, `mode_two_navigation_uses_the_gift_literal_tier0`, `gift_checkout_reply_stages_the_gift_navigation_literal` | `VA 0x49d560` calls at `0x49dd9b`/`0x49ddb9`; `VA 0x4f38b0` push at `0x4f3a11` | object word `+0x25a4`, global `0x67e318`, literal VA `0x64b638`, both arms post event `0xc` | `pinned` | `ev_ffa16bb2847d387a5c94a98d75903a7f9afd6f91f268cd84226bb45ed08e9566`, `ev_98d93691e6312fd0133a677a19ad817a33a36d7ccc53090d27c1b446a91836bb`, `ev_cf79068dff2353e1e3ea68b18cbf99940ba6fd3aef8824fbaeec59127740171a` |
| Payment EXIT (`0x1D200004`): web-busy gate first, then mode `2` sends `0x1392`; mode `0` sends `0x1392` at classification `1`, `0x1388` at `0` or `3`, and nothing otherwise; last calls set the loading-control words and advance the host's `+0x164` word. Guards `payment_exit_message_follows_the_exe_mode_and_classification_tier0`, `gift_checkout_exit_stages_the_exe_5010_host_message` | `VA 0x4f3d60` / file `0xf3d60`, calls at `0x4f3dd9`/`0x4f3def`/`0x4f3e0e`/`0x4f3e32`/`0x4f3e42` | code `0x1d200004`, gate `FUN_00556680(0)`, global `0x67e318`, `FUN_0053bc00` result, control `0x1d500006`, vtable slot `+0x5c` | `pinned` | `ev_e3861195cf067244d79596d431495e6f2f53fc0616ade037eeb1ae85e7839f6f`, `ev_c26c3ddfaf671c4ec826283992b54dec173a93c3445552c00863be2acf9951a3`, `ev_8b3c51fb783ae243580832ef41fb2bf2996610c7230482bb3fafbc4967faa9f1` |
| Entry-time BACK presence cue: control `0x1D100001` is tested at entry, not as a press arm; absent posts refusal `0x186` and closes the web handle, present with a mounted handle cues `FUN_0042f870(1,0)` for modes `0`/`2` and `(2,0)` for mode `1`. Not ported; the cue word has no shell caller yet | `VA 0x4f4330` / file `0xf4330`, compare at `0x4f4347`, calls at `0x4f4391`/`0x4f439f` | code `0x1d100001`, mounted handle `+0x58`, global `0x67e318`, cue helpers `0x42fe40`/`0x41e0f0` | `specced` | `ev_28a686f35a7d4376391fe4479a66c01dcb187ef0f4aa01c6dbfa9c57b9130671`, `ev_038e43b662c18887e375371753f96103c6ebe1c179ee2c5e92f408941f3d8bb7` |
| Jamcard page open (`#1147`): `FUN_004f4bd0` copies the `client/jamcard.asp?` literal (VA `0x64b87c`), then the shared key `USER_INDEX_ID=` (VA `0x6466c0`), then the account index text at VA `0x7689c3`, and creates the `WebCtrl32` host; the arm queues no game wire. Guards `jamcard_page_open_appends_the_shared_index_key_verbatim_tier0`, `jamcard_host_arm_stages_the_exe_page_line_and_queues_no_wire`, `tier_2_jamcard_page_arm_keeps_the_exe_parameter_shape_and_is_wire_quiet` | `VA 0x4f4bd0` / file `0xf4bd0` → `FUN_004f4bd0` | literals VA `0x64b87c` / `0x6466c0`, buffer VA `0x7689c3`, selector `DAT_0076fc5c`, host `FUN_0057dac0` | `pinned` | `ev_79057115f2299e415e8f37b31c99bde3c7be770faa08c83e468db729eade048b`, `ev_2bbbe0eb0c6c463b1d532b2a8bb1f2f447c9022d5c99e37618730af60596c2d9`, `docs/web-request-contract.md` |
| Payment2 page entries: `FUN_004f4ac0` maps control `0x1e20200a` (authored `IDC_BUTTON_SPAYMENT2_FREEPASS`, arm opens the Jamcard page) and `0x1e20200b` (`IDC_BUTTON_SPAYMENT2_COUPON`) to their literals, then re-navigates the stored host; an unlisted code sends nothing. The page selector `DAT_0076fc5c` is a zero-initialised latch whose only writer, coupon command `0x1320000a` in `FUN_0048fd20`, stores `1` after sending 5015. Guards `payment2_page_codes_name_the_jamcard_and_coupon_pages`, `payment2_jamcard_press_opens_the_native_surface_behind_its_control` | `VA 0x4f4ac0` / file `0xf4ac0` → `FUN_004f4ac0`; write at `VA 0x490314` in `FUN_0048fd20` | codes `0x1e20200a`/`0x1e20200b`, selector `DAT_0076fc5c`, 5015 case at `VA 0x491436` | `pinned` | `ev_79057115f2299e415e8f37b31c99bde3c7be770faa08c83e468db729eade048b`, `ev_79e0db5afb3c5787522e3317d8fb9dbe9f124bc1ae5156717b875eeefa382335`, `ev_78545610d8b7b897e754dfd11cc69b37c1692c1d44957967e61d1758fa5ff8ee` |
| Negative static result: no Payment2 BACK control arm. The literal `0x1E100001` has zero matches over all 5,251,072 initialized bytes; the hub's state-`0xd` action is a web rebuild, not a BACK press | complete image byte sweep; hub `FUN_005a5190` VA `0x5a5190` | code `0x1e100001` absent; `WM_APP+0x232` state `0xd` calls `FUN_004f5020` behind handle `+0xf6c` | `specced` | `ev_abb7373e65c17dfbdfa5233680f93276ff94b8768b99543ab7637961f9105cf2`, `ev_bd9c9e53066ba181146c7f2c785bc88992b790f2f2d292b1f1abc39128139f53` |

Mutation proof for the two new pins: `scripts/mutate.sh --file crates/o2jam-net/src/shop.rs --from '            2 => Some(Self::Gift),' --to '            2 => Some(Self::Payment),' --test shop::tests::approved_checkout_words_map_to_the_exe_billing_globals_tier0 --test screens::game::game_tests::gift_checkout_reply_stages_the_gift_navigation_literal --test screens::game::game_tests::gift_checkout_exit_stages_the_exe_5010_host_message` returned 101; all three named guards failed, and the script restored and rebuilt the tree. Full static read, contradictions and OPEN capture steps: `docs/payment-back-gift-statics.md`.

The web-window sink stays a stand-in: no live 7.55 capture drives this chrome, so the guards pin static message arms only. The qualified BACK/EXIT frame (#467) and gift mount frame (#469) remain OPEN; next step is one qualified capture with host frame hash, input log and wire tap. No ticket is closed here.

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves only when its control code appears in a staged placement with `rect.w > 0 && rect.h > 0`; otherwise it needs an OPEN row below with a reason and a next evidence step. Generated by `scripts/gen-paint-census-open.py`; do not edit the tables by hand.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `DIALOG_CHARGECASH` | 3 | 2 | 1 |
| `STATE_PAYMENT` | 8 | 8 | 0 |
| `STATE_PAYMENT2` | 8 | 8 | 0 |

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_DIALOG_CHARGECASH` | `DIALOG_CHARGECASH` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |

First unresolved id per block with OPEN ids:
- `DIALOG_CHARGECASH`: `IDC_DIALOG_CHARGECASH` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
