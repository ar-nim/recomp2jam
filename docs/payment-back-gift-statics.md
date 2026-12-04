# Payment / Payment2: BACK, EXIT and the gift-page entry (7.55 statics)

Two sibling tickets share this read: #467 (a qualified BACK/dismissal arm) and
#469 (a separate gift-page entry arm). This is a static-first answer: the
7.55 executable is the behavior oracle, and no screenshot is cited as exe
evidence here. Neither ticket is closed by this note: the qualified frames
stay OPEN with the capture steps below.

## Version and method

`OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA 6.10.1 / Ghidra 12.2, target bound from the pinned worktree copy
(`ev_696158c42763ef469cb735213401bf31c2ad2491166f43c4e42f3f17adba8e7d`).
Ghidra base is `0x400000`; `file offset = VA - 0x400000` where the cited
address maps to file bytes (checked per site with `address_to_file_offset`).
Behavior is described in our own words: no original code or bytes are copied.

## #467 — what the control dispatch actually contains

### Payment (`STATE_PAYMENT`, state word `0xc`)

`FUN_004f3d60` (VA `0x4f3d60`, file `0xf3d60`) is the only handler with the
EXIT code `0x1d200004`. A byte sweep over all 5,251,072 initialized bytes
found that control literal exactly once, at VA `0x4f4348` inside
`FUN_004f4330` (`ev_01088247cc04fe44c30042463de006159be4dc6873986209e089ab06e4cfff28`).

The EXIT handler reads, in order (instructions `ev_e3861195cf067244d79596d431495e6f2f53fc0616ade037eeb1ae85e7839f6f`,
decompile `ev_c26c3ddfaf671c4ec826283992b54dec173a93c3445552c00863be2acf9951a3`):

1. Code compare at VA `0x4f3d6f`; every other code returns without action.
2. Web-busy gate `FUN_00556680(0)` at VA `0x4f3d8b`; nonzero returns with no
   message and no state change (`ev_8b3c51fb783ae243580832ef41fb2bf2996610c7230482bb3fafbc4967faa9f1`).
3. Payment-mode global `DAT_0067e318`, tested at VA `0x4f3d9c`:
   - mode `2` sends opcode `0x1392` (5010) with a zero payload at VA `0x4f3e0e`;
   - any mode other than `0` or `2` sends nothing;
   - mode `0` calls `FUN_0053bc00` at VA `0x4f3dab`, then sends `0x1392`
     when its result is `1` (VA `0x4f3def`), `0x1388` (5000) when the result
     is `0` or `3` (VA `0x4f3dd9`), and nothing for any other result.
   All three sends go through the host object's vtable slot `+0x5c`. The
   semantic source of the `FUN_0053bc00` result (a classification of short
   words in the cart container; it counts words `0`, `1` and `2`, `ev_8b3c…`)
   has no staged shell value, so this lane models the word as an input and
   does not invent a cart-derived rule.
4. After the message (or no message), the handler resolves `0x1d500006`
   (`IDC_IMAGE_SPAYMENT_LOADING`, VA `0x4f3e10`), reads the mounted web handle
   through `FUN_0050dd90`, and when it is non-zero calls `FUN_0042f5a0(3)` at
   VA `0x4f3e32` and `FUN_0042f400(2, 0x3c, 0, 0)` at VA `0x4f3e42`. The first
   helper writes `+0x168 = 1` and `+0x164 = 0`; the second writes `+0x150 = 2`,
   `+0x15c = 1`, `+0x140 = 0x3c` and advances `+0x164` with a clamp to `+0x148`
   (`ev_8b3c…`). No host-sink or packet-writer call appears in either helper;
   their deeper callees stay unpinned. "What state it returns to" is
   therefore the host sink's own transition, which this read does not own.

The separate `IDC_BACK_SPAYMENT` control `0x1d100001` is **not** a press arm:
its only occurrence is the presence test at VA `0x4f4347` inside entry helper
`FUN_004f4330` (VA `0x4f4330`, file `0xf4330`; instructions
`ev_28a686f35a7d4376391fe4479a66c01dcb187ef0f4aa01c6dbfa9c57b9130671`). If
the control is absent, the helper posts refusal `0x186` at VA `0x4f43ba` and
closes the stored web handle at VA `0x4f43cb`. If it is present and a web
handle is mounted, the mode global chooses `FUN_0042f870(1, 0)` for modes `0`
and `2` (VA `0x4f4391`) or `FUN_0042f870(2, 0)` for mode `1` (VA `0x4f439f`).
`FUN_0042f870` (VA `0x42f870`, file `0x2f870`) writes `+0x164`, clamps it to
`+0x148`, and calls `0x42fe40` / `0x41e0f0` with the value minus one. No send
call appears in this function; deeper callees stay unpinned
(`ev_038e43b662c18887e375371753f96103c6ebe1c179ee2c5e92f408941f3d8bb7`).
The old "BACK needs the state word" wording in `docs/parity/rig-final-statics.md`
row 43 is now settled: the cue is `1` for modes `0`/`2`, `2` for mode `1`,
and no cue when no web handle is mounted.

### Payment2 (`STATE_PAYMENT2`, state word `0xd`)

`FUN_004f5150` (VA `0x4f5150`, file `0xf5150`) is the sibling control dispatch.
Its instructions are pinned in `ev_03d06dad6b3634a6d52c6daf219698b76f37fcc435b54e9bce550ad368728d58`
and its decompile in `ev_ffa16bb2847d387a5c94a98d75903a7f9afd6f91f268cd84226bb45ed08e9566`:

- `0x1e200004` (`IDC_BUTTON_SPAYMENT2_EXIT`) sends `0x13a1` (5025) with data
  zero through vtable slot `+0x5c` at VA `0x4f51c1`. There is no web-busy
  gate, mode read, loading-control read or local hide call on this arm.
- `0x1e20200a` and `0x1e20200b` (FREEPASS / COUPON) call `FUN_004f4ac0` to
  select `client/jamcard.asp?` or `client/coupon2/coupon.phtml?`, then call
  `FUN_004f5070` with the *other* control code. `FUN_004f5070` walks both
  codes, shows the pressed one and hides the paired one, then calls
  `FUN_0042f870(1, 0)` or `FUN_0042f870(0, 0)` respectively
  (`ev_038e…`). These are jamcard/coupon arms, not the gift page.
- `0x1e100001` (`IDC_BACK_SPAYMENT2`) has **zero** literal matches in the
  whole pinned image (`ev_abb7373e65c17dfbdfa5233680f93276ff94b8768b99543ab7637961f9105cf2`).
  No static BACK control arm exists in this state.

State-2 entry `FUN_004f4740` (VA `0x4f4740`, file `0xf4740`) stages the
`0x1d400002/3/7/8/9` text rects, hides both `0x1e20200a/b` controls, then
calls `FUN_004f4bd0` (VA `0x4f4bd0`, file `0xf4bd0`), which appends
`USER_INDEX_ID=` and navigates to jamcard or coupon by global `0x76fc5c`.
That contradicts any note calling `0x4f4bd0` the gift opener; the correction
already lives in `docs/pins/payment.md`. Evidence: `ev_c26c…`.

### Window hub and close

The window hub `FUN_005a5190` (VA `0x5a5190`, file `0x1a5190`) has no
Payment/Payment2 key-down BACK arm. Its `WM_APP+0x232` branch calls
`FUN_004f3d00` for state `0xc` and `FUN_004f5020` for state `0xd`, both gated
by the stored web handle at `+0xf6c`
(`ev_bd9c9e53066ba181146c7f2c785bc88992b790f2f2d292b1f1abc39128139f53`).
Those two helpers send `WM_CLOSE` (`0x10`) to the stored browser window, clear
it, then re-navigate: `FUN_004f3d00` uses `FUN_004f3b30`, `FUN_004f5020` uses
`FUN_004f4bd0` (`ev_038e…`). Key-down goes to `FUN_005a50d0` and the OS close
goes to `FUN_005a5600`; both are generic and read no Payment state word for a
BACK action (`ev_bd9c…`). So the exe has three distinct arms: the X/EXIT
control message, the web rebuild on `WM_APP+0x232`, and the entry-time BACK
presence cue. No fourth "BACK key returns to lobby" arm was found.

OPEN (#467): the vtable sink behind slot `+0x5c` is not pinned, so "what state
it returns to" beyond the local helper writes is unknown. Next evidence step:
pin `CDPayment`'s vtable slot `+0x5c` receiver with REA, then capture one
qualified EXIT/BACK press with the host-board frame hash and a TCP tap that
shows whether the opcode actually reaches the socket.

## #469 — the gift-page entry is a mode-2 builder path, not a Payment2 control

`FUN_0049d560` (VA `0x49d560`, file `0x9d560`) handles confirm event `0x1398`.
It reads the shop object word at `+0x25a4` and calls the small setter
`FUN_0053d320`: value `1` writes global `DAT_0067e318 = 0` at VA `0x49dd9b`,
value `2` writes `DAT_0067e318 = 2` at VA `0x49ddb9`. Both arms then post UI
event `0xc` (calls at VAs `0x49dda8` and `0x49ddc6`); this arm does not post
`0xd`. That is consistent with the `docs/parity/backlog.md` row, which only
names the `0xc` post and the changed setter argument. Evidence: `ev_ffa16…`
(decompile),
`ev_a5bc30b60aa7b90ea90028b9a57a44d2de87975dae3b5c1df722906b8b6220b6`
(VA `0x49dd9b`), `ev_f5e59f462af5107aeef8ec3189141757dca314090763354cd3069e90a28ef15e`
(VA `0x49ddb9`), `ev_70731c8b8f1338db43377c0403830969ceb823ed0d9f7e2150d4a00abcfec6f2`
and `ev_0e3a1d5632ae94bbe53abd0baf1b3e27f1e72e0b593b229cf280a34a85bf78a4`
(the two `0xc` posts).

`FUN_004f38b0` (VA `0x4f38b0`, file `0xf38b0`) reads that same global and
selects the navigation literal:

- global `0` → `http://game1.o2jam.com/np/billing/payment/payment_input.aspx?`;
- global `2` → `http://game1.o2jam.com/np/billing/gift/gift_input.aspx?`,
  pushed at VA `0x4f3a11` (file `0xf3a11`,
  `ev_98d93691e6312fd0133a677a19ad817a33a36d7ccc53090d27c1b446a91836bb`,
  mapping `ev_8bcf44c8ba62f3788cb0bc0a138f3198d2e075bc2af86fc22e8f547b860b0ea7`).
  The literal bytes were read at VA `0x64b638` (file `0x24b638`,
  `ev_cf79068dff2353e1e3ea68b18cbf99940ba6fd3aef8824fbaeec59127740171a`).
- global `1` writes neither URL here; that mode belongs to the jamcard/coupon
  opener above.

Both URL arms append `USER_INDEX_ID=` and the runtime string at VA `0x7689c3`,
then the bag pairs built by `FUN_0053d340`, and navigate through
`FUN_004f3b30` (`ev_ffa16…`). The gift entry is therefore a *re-entry of the
same billing state with mode word 2*, not a separate Payment2 button. The
"separate gift page" is a distinct URL and a distinct staged sheet
(`STATE_PAYMENT2`, 12 rects, `docs/parity/payment.md`), not a distinct control
handler.

OPEN (#469): no qualified 7.55 frame proves which pixels the gift page painted
or which session id its request carried. Next evidence step: one qualified
mount frame with the mode-2 URL visible in the browser host, an input log that
shows the GIFTITEM confirm, and a wire/hosts redirect log. This lane claims
only the static arm and its URL.

## Ported behavior and guards

`crates/o2jam-net/src/shop.rs` carries the two URL literals, the checkout-word
to billing-page map and the Payment EXIT message table. The shell stages the
page chosen by the approved checkout mode on the 5001 purchase reply, and
records the EXIT message on the close press without sending it: no vtable
sink or qualified frame exists to claim a live socket send. Guard names,
their VAs and mutation proof are in `docs/parity/coverage/payment.md`.
