## `STATE_PAYMENT` — billing views (`STATE_PAYMENT`/`STATE_PAYMENT2`; `CDPayment` web billing)

### b8 pin — `EV-B8-CASH-FRAME` (issue #362)

Exe 7.55 `OTwo.exe` sha256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`; qualified pack `~/scratch/side-scenes/b8-cash/` manifest sha256 `f9d4a6953c55b75b4f04db3c0ece198bd2032361ac65dc8275ce07ccb6aa3f8b`; `artifacts/screenshots/cash-charge.png` sha256 `27fd5435fbe64c96315fcb29f0947bfc02d794b318c8a3047dccf15d176be671`; host `artifacts/screenshots/itemshop.png` sha256 `0c561c6648fe29aaef1b64ca867de05baef9fae7ab12afbcd9c1a42652293ee8`. `artifacts/input.log` clicks the Item Shop charge plate at native `(92,355)`. Only rects and control codes are recorded here; no game bytes enter the repo.

`ControlList_Interface.txt:1688-1694` mounts `DIALOG_CHARGECASH` → `Dialog_ChargeCash.bnd`. Rects pair by code ordinal `(code & 0xFFF) - 1`; children are parent-relative to the frame origin:

| Control | Native rect (parent-relative → absolute) | Image check |
|---|---|---|
| `IDC_BACK_CHARGECASH` `0x83100001`, ordinal 1, `Dialog_ChargeCash.ojs` anchor `(171,3)` | `(171,3)-(648,595)` | titled frame with X, over the shop board |
| `IDC_IMAGE_CHARGECASH_WEB` `0x83500002`, ordinal 2 | `(19,55)-(459,561)` → `(190,58)-(630,564)` | `cash-charge.png` has exactly RGB `(25,24,25)` on x 190..629, y 58..563 (440x506); the exe RGB555 body decodes one step lower |
| `IDC_BUTTON_CHARGECASH_CLOSE` `0x83200003`, ordinal 3, `ChargeCash_Btn_Close.ojs` anchor `(400,2)` | `(400,2)-(448,38)` → `(571,5)-(619,41)` | black X at the frame's upper right |
| Host `IDC_BUTTON_SSHOP_CHARGEMONEY` `0x14200004`, `State_ItemShop.bnd` rect 4 | `(56,340)-(147,364)` | contains the b8 click `(92,355)`; host board is `State_ItemShop.bnd` rect 1 `(0,0)-(800,600)` |

### Client-side rect-to-page map (`STATE_PAYMENT`, #428)

This is a **chrome map from the declarations**, not a live mount frame.
Source: `ControlList_Interface.txt` `STATE_PAYMENT` (decl 9) paired with
`State_Payment.bnd` (9 rects) in `Interface1.opi` SHA-256
`d66541198965d622ff0177b306d916885ae4d64ae07b2c2264fcbdd850d50584`, with
exe 7.55 SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Rects are native corners; `code & 0xFFF − 1` selects the `.bnd` record. The
block-self row `IDC_STATE_PAYMENT` (`0x1D000000`) has no rect and is not a
placement: the state-open stager `FUN_0048a060` gates on `code & 0xff0000`
at VA `0x48a134` / file `0x8a134`
(`ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512`), so a
state-letter code with a zero middle byte is never built, and no `.text`
instruction carries the literal
(`ev_e4c485f82d6f896424b9af8d490d55664edcc857f9332a3a7daf46bfaf50412b`). `staging::stage_payment_pages` stages the sheet;
`staging::payment_page_placements` maps staged rects by the declaration's
`0x1D` code family, and the live boot stages through that seam.

| Control | Code | Rect |
|---|---|---|
| `IDC_BACK_SPAYMENT` | `0x1D100001` | (0,0)-(800,600) |
| `IDC_TEXT_SPAYMENT_MGMONEY` | `0x1D400002` | (82,513)-(177,526) |
| `IDC_TEXT_SPAYMENT_O2MONEY` | `0x1D400003` | (82,540)-(177,553) |
| `IDC_BUTTON_SPAYMENT_EXIT` | `0x1D200004` | (712,570)-(793,592) |
| `IDC_IMAGE_SPAYMENT_WEB` | `0x1D500005` | (26,61)-(773,481) |
| `IDC_IMAGE_SPAYMENT_LOADING` | `0x1D500006` | (619,529)-(738,552) |
| `IDC_TEXT_SPAYMENT_O2CASH` | `0x1D400007` | (259,513)-(333,525) |
| `IDC_TEXT_SPAYMENT_MUSICCASH` | `0x1D400008` | (259,535)-(333,547) |
| `IDC_TEXT_SPAYMENT_ITEMCASH` | `0x1D400009` | (259,557)-(333,569) |

`payment_input.aspx` is a lifecycle page label (`docs/web-surfaces.md`), not
a page our native sheet mounts or fills. OPEN: an REA xref of the
`STATE_PAYMENT` mount plus one qualified exe mount frame; next step: capture
that frame and xref before claiming which rect receives a live page notice.

### Client-side rect-to-page map (`STATE_PAYMENT2`, #470)

Same source and method as above, with `STATE_PAYMENT2` (decl 12) paired with
`State_Payment2.bnd` (12 rects). The block-self row `IDC_STATE_PAYMENT2`
(`0x1E000000`) has no rect, for the same stager-gate reason and with no
literal in `.text`
(`ev_20afd44cab92d82e41239e9703c4cb32af6b439d0be83918f454f675e743544d`). The declaration gives FREEPASS and COUPON the
same rect; the map keeps both rows rather than inventing a separation.

| Control | Code | Rect |
|---|---|---|
| `IDC_BACK_SPAYMENT2` | `0x1E100001` | (0,0)-(800,600) |
| `IDC_TEXT_SPAYMENT2_MGMONEY` | `0x1E400002` | (82,513)-(177,526) |
| `IDC_TEXT_SPAYMENT2_O2MONEY` | `0x1E400003` | (82,540)-(177,553) |
| `IDC_BUTTON_SPAYMENT2_EXIT` | `0x1E200004` | (712,570)-(793,592) |
| `IDC_IMAGE_SPAYMENT2_WEB` | `0x1E500005` | (26,61)-(773,481) |
| `IDC_IMAGE_SPAYMENT2_LOADING` | `0x1E500006` | (619,529)-(738,552) |
| `IDC_TEXT_SPAYMENT2_O2CASH` | `0x1E400007` | (259,513)-(333,525) |
| `IDC_TEXT_SPAYMENT2_MUSICCASH` | `0x1E400008` | (259,535)-(333,547) |
| `IDC_TEXT_SPAYMENT2_ITEMCASH` | `0x1E400009` | (259,557)-(333,569) |
| `IDC_BUTTON_SPAYMENT2_FREEPASS` | `0x1E20200A` | (653,9)-(775,41) |
| `IDC_BUTTON_SPAYMENT2_COUPON` | `0x1E20200B` | (653,9)-(775,41) |
| `IDC_BUTTON_SPAYMENT2_CASHCHARGE` | `0x1E20000C` | (71,560)-(170,590) |

`gift_input.aspx` is likewise a label, not a mounted page. OPEN: REA xref of
the `CStatePayment2`/`CDPayment` gift mount plus one qualified mount frame;
next step: capture that frame before claiming gift-page content or a
per-rect notice destination.

### Tier-4 live-click re-check (`EV-B8-CASH-FRAME`, reopened #362)

The reopened negative (`~/scratch/live-4/cash-rust-final/pack`, web-client MAE
114.065) was a capture-script artifact: the scratch driver copied its own
`itemshop-rust.png` into `cash-charge-rust.png` (latest mtime; no new frame
dump after the click), so the compared pixels were the **pre-click** shop
board. In the corrected live run `~/scratch/p362b-live/run2`, the root
capture `rootshots/cash-root.png` shows the pinned `Cash Charge` chrome over
the shop board after the same `(92,355)` click; its native crop
`artifacts/screenshots/cash-charge-rust-root.png` (sha256
`d04024813b799dbcde6c8c3c10c442d9b706ba86e1461f963ef480541389fbc9`) has MAE
2.042 in the frame `(171,3)-(648,595)` and 0.667 in the web client
`(190,58)-(630,564)` versus b8; title MAE stays 17.747 where the unwired
notice inks the title band. Both live packs record the same post-click
backbuffer content hash `e10aa2fdad5e8b0d`, which the headless live-path guard
reproduces exactly. No production remount change was needed: the click path
already mounts the shop host art and paints the staged dialog; the new
guard `live_boot_charge_plate_snapshot_click_paints_chrome`
drives the input snapshot through `OnlineSession` and fails when the dialog
paint is removed.

| Dimension | 7.55 expectation (evidence) | Shell status | Verdict |
|---|---|---|---|
| Composition | `CDPayment` web billing views; the Item Shop charge plate opens the `EV-B8-CASH-FRAME` chrome | (ev: `EV-B8-CASH-FRAME`) Live boot stages `Dialog_ChargeCash.bnd` with the Item Shop host board; the plate click leaves the shop and opens Payment, whose painter draws the staged frame and X close at the pinned rects. Both billing views (`STATE_PAYMENT` 9 rects, `STATE_PAYMENT2` 12) and the Cash Charge chrome (3 rects) stage from parsed binds; their embedded-IE client areas stay blank by owner pin (`docs/agents/environment.md`) — no notice, balance or success is invented. Guards: `billing_and_gift_web_sheets_stage_only_their_bound_chrome`, `payment_views_leave_the_embedded_web_client_blank`, `cash_charge_sheet_stages_the_b8_frame_client_and_close`, `itemshop_charge_plate_at_b8_click_opens_cash_charge`, `live_boot_itemshop_charge_plate_paints_cash_charge_chrome` (live chain boot → plate → Payment → painter), `live_boot_charge_plate_snapshot_click_paints_chrome` (live snapshot click → paint), `live_boot_charge_plate_close_press_returns_to_host_board` and `cash_charge_close_press_hits_the_b8_sprite_anchor` (boot-3 X press at `(590,23)` → parsed close sprite → host board), `payment_entry_queues_no_wire_call`, `payment_side_without_staged_rects_paints_nothing` (ADR-0003) | (R) PASS (v: cb2/dialogs-sheets) |
| Input | Billing entry and the web bridge | (ev: `EV-B8-CASH-FRAME`, docs/smoke/payment-tutorial-hand-session.md) Charge plate and Payment entry queue no wire call on any send seam (guards `payment_entry_queues_no_wire_call`, `live_boot_itemshop_charge_plate_paints_cash_charge_chrome`). The boot-3 X press is honored by the client through the staged close sprite (`live_boot_charge_plate_close_press_returns_to_host_board`); BACK stays unpinned (#467). The scripted-gateway gift arms (`payment2_completion_body_round_trip_proceeds_with_the_gift_claim`, `payment2_failure_body_posts_the_mcash_tone_notice_and_keeps_the_gift_box`) pin the 5023/5024 verdict body and its native surfacing on our side; they are not exe frames. OPEN: the live web bridge and gateway replay naming host/session join; next step: gateway replay through the billing endpoints | (R) OPEN (v: cb2/work-payment) |
| Timing | None documented | n/a | (R) N/A (no timed behavior — no dispatch exists to guard; next step: none) (v: 9692d41) |
| Transitions | Lobby ↔ Payment/Payment2 via the side visit | (ev: docs/smoke/payment-tutorial-hand-session.md) The hand session visits both billing views and returns (trace `fixtures/input-trace/payment-tutorial-hand-session.json`). Guards: `payment_tutorial_hand_session_visits_both_and_returns`, `flow_allows_every_documented_edge` | (R) PASS (v: 9692d41) |

### Payment2 completion/failure exchanges at the scripted gateway (#468)

**Version pin.** `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`;
`Interface1.opi` SHA-256
`d66541198965d622ff0177b306d916885ae4d64ae07b2c2264fcbdd850d50584`.
No boot was spent for this ticket: the qualified web-window pack remains
`~/scratch/side-scenes/b8-cash` (manifest `f9d4a6953c55b75b4f04db3c0ece198bd2032361ac65dc8275ce07ccb6aa3f8b`),
which never visits the gift page. The four `gift_step_01..04.asp` pages are
archived URL labels (`~/scratch/o2jam-research-findings.md`), not exe frames.

**Pins in hand.** The gift claim is `C2S 5023` (10 B: type, gift id,
resource id, attributive byte) → `S2C 5024` (`i32` validity + verdict byte).
The exe gates its success path on the validity word (file `0xa6135`) and
never reads the verdict byte (file `0xa6156`); Memoryer's live completion
body `0000000004` therefore completes the claim with verdict 4 (`0cca888`).
The purchase family pins a 2885-byte 5011 success body (#403) and a
length-based 5011 failure classification (`bb9b961`); both stay the precedent
for scripted-gateway bodies, not new Payment2 opcodes.

**Exchanges.** One fake-gateway session serves `5018` (empty gift list),
then asserts the exact 5023 request body `[0,7,0,0,0,1,0,0,0,0]` before
answering 5024:

| Arm | 5024 body | Classification | Result on our client |
|---|---|---|---|
| Completion | `0000000004` | valid → `GiftClaimReply::Completed` | the staged box row empties and the item enters the bag (`0cca888`); no refusal notice |
| Failure | `0100000004` | invalid → `GiftClaimReply::Rejected` | the box row stays, no item is minted, and the shared billing-refusal notice opens |

The failure body is the SCRIPTED-GATEWAY shape (Memoryer invalid-sell capture);
its verdict byte stays opaque. No new TCP opcode is invented: Payment2 entry
itself stays wire-quiet (`payment_entry_queues_no_wire_call`).

**Surfacing.** `OnlineSession::paint → flush_gift_claim → poll_gift_claim →
drain_gift_claim` drives both arms; `ScreenGame::post_payment2_failure_notice`
sets the one native billing-notice state already used by #405, painted by
`paint_billing_failure_notice` at `BILLING_FAILURE_NOTICE_RECT` with the flat
`#67BAF0` band and centered CP949 copy. This is an ASSUMED older-version
mcash presentation (owner decision `e8d01`), not a 7.55 notice pixel. Two
live-chain guards name the bodies and the painted pixels:
`payment2_completion_body_round_trip_proceeds_with_the_gift_claim` and
`payment2_failure_body_posts_the_mcash_tone_notice_and_keeps_the_gift_box`;
`payment2_failure_notice_uses_the_mcash_tone_band_without_a_wire` pins the
shell surface and its no-wire dismissal. Red proof: inverting the 5024
validity classification fails both live-chain guards; removing the notice
paint fails only the failure guard (scratch logs
`~/scratch/impl-468-red-proof*.txt`).

**OPEN arms (exe-side).** `E-PAYMENT2-5024`: the exe's 7.55 failure
presentation on `gift_input.aspx` is unpinned — next step, one qualified
executable capture of a rejected gift confirmation driven through the
scripted gateway (with its wire tap and page URL), never a boot into the dead
host for this ticket. The qualified exe mount frame for `STATE_PAYMENT2`
and the live HTTP request lines (host/session join) stay OPEN under #469/#427;
no pixel or request line is claimed here. `E-W-5011`'s genuine server failure
body also stays OPEN under #405; its 4-byte scripted fixture is only the
precedent for the failure classification.
