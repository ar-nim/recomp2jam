# Messenger frame states — rest, hover, active (spec #315 story 20)

Version pin: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(VA = file offset + `0x400000`; VAs cited for `FUN_00476330`). Art census:
`Interface1.opi` sha256
`d66541198965d622ff0177b306d916885ae4d64ae07b2c2264fcbdd850d50584`.

No qualified pack mounts a Messenger sheet or captures its hover/press pair
(`docs/captures/journey-audit/315-messenger.md:60`); the `N-FRAMES` and
`N-MOUNT` gaps stay OPEN. **Every sheet below has an OPEN exe rendered
frame-state pair**; the staged records alone are not a pin.

The **static per-control frame machine** is pinned from fresh 7.55 code:
kind setup `FUN_004f60c0`, style/frame helpers `FUN_0042f5a0`,
`FUN_0042f760`, `FUN_0042f7c0`, `FUN_0042f810`, `FUN_0042f850`,
`FUN_0042f870`, `FUN_0042f910`, `FUN_0042f9b0`, `FUN_0042f990`,
`FUN_0042f780`, `FUN_0042f400` (`FUN_0042f990`/`FUN_0042f780` read `+0x164`
and `+0x148`), event handlers `FUN_004f6a30` (called with `0` from
`FUN_004f69f0`), `FUN_004f6e20`, `FUN_004f6fd0`, `FUN_004f7130` (dispatched
by `FUN_004f6760` cases 1, 2, `0xb`, `0xc`), paint `FUN_0042fff0` and pump
`FUN_00476330`. Evidence IDs are listed at the end.

## Setup and per-control state

`FUN_0042fc10`/`FUN_0042fc70` seed cap `+0x148` from the body figure's
`u16` record count (`+0x11c` read by `FUN_0041e140` into `FUN_0042f760`).
`FUN_004f60c0` switches on `code & 0xf000`:

| Kind (`code & 0xf000`) | `FUN_0042f5a0` style `+0x154` | Setup `+0x168` / initial `+0x164` | Cap `+0x148` after setup (`N` records) |
| --- | --- | --- | --- |
| `0x0000`, `0x1000`, `0x6000`, `0x7000`, `0xa000` | 6 | `0` / `0` | `N - 1` (`0` when `N == 0`) |
| `0xb000` | 7 | `1` / `1` | `N - 1` (`0` when `N == 0`) |
| `0x2000` | 1, then `FUN_0042f910(1)` | `1` / **`0`** (`FUN_0042f910` writes only `+0x168`) | `N` |
| `0x3000`, `0x8000`, `0x9000` | 1 | `0` / `0` | `N` |
| `0x4000`, `0xc000` | 2 | `1` / `1` | `N` |
| `0x5000` | 4 | `0` / `0` | `N` |
| `0xd000`..`0xf000` (fallback) | no arm (`0` in the model) | unchanged (`0` / `0` in the model) | unchanged (`N`) |

Each control object owns its press word `+0x60` and current frame word
`+0x164` (plus cap `+0x148`, rest base `+0x168`, style `+0x154`). Because
several dialogs can stay open at once, state keys by `(sheet, code)` and
hover input is sheet-scoped `Option<(MessengerSheet, u32)>`.

Event transitions modeled for enabled controls (`+0x58 != 0`), all in the
exe handlers (not recomputed from `phase` at query time):

- **Press** (`FUN_004f69f0` -> `FUN_004f6a30(0)`):
  - Kind 0 sets `+0x60 = 1` and calls `FUN_0042f7c0` (`+0x164 = +0x148 + 1`
    for styles 5..=7).
  - Kinds `0x1000`/`0xb000` set `+0x60 = 1` and call `FUN_0042f7c0` only
    when `+0x60` was clear; a repeat press returns 0 with no frame write.
  - Kind `0x2000` always runs `FUN_0042f9b0(1)` (advance `+0x164` by 1,
    wrapping to `+0x168` above `+0x148` when `+0x148 != 0`) and toggles
    `+0x60`; when `+0x60` becomes 1 it also runs `FUN_0042f870(3, 0)`
    (`+0x164 = 3` clamped to `+0x148`), and when `+0x60` becomes 0 it leaves
    the wrapped `+0x164` standing (for a 3-record body from `+0x164=3` that
    wraps to `+0x168=1`, record 0). Initial `+0x164=0` changes no layer.
  - Kinds `0x3000`/`0x4000` run `FUN_0042f9b0(1)` and toggle `+0x60` (no
    `FUN_0042f870` call), so the advanced `+0x164` stands either way.
  - Kinds `0x5000`/`0x6000`/`0x8000` set `+0x60 = 1` only when clear
    (no-op when already set): `0x5000` also sets `+0x168 = +0x148`
    (`FUN_0042f910(-1)`), then `FUN_0042f400` frame-word reset/advance; `0x6000`
    runs the `FUN_0042f400` frame-word reset/advance; `0x8000` runs
    `FUN_0042f9b0(1)`.
  - Kinds `0x7000` and `0xa000` toggle `+0x60`: when set they call
    `FUN_0042f7c0`; when clear `0x7000` calls `FUN_0042f870(0, 1)` (sets
    `+0x164=0`, then `+0x168=0` and `+0x148=1`) and `0xa000` calls
    `FUN_0042f810` (`+0x164 = +0x168`).
  - Kind `0xc000` sets `+0x60 = 1`, steps `FUN_0042f9b0(1)` and maps
    `+0x164 % 3` values 1 and 2 via `FUN_0042f870(+0x164 + 2, 0)` /
    `FUN_0042f870(+0x164 + 1, 0)`.
- **Release** (`FUN_004f6e20`, only the listed kind arms run):
  - Kind 0 clears `+0x60` and calls `FUN_0042f850` (`+0x164 = +0x168 + 1`).
  - Kinds `0x2000`/`0x7000` call `FUN_0042f850` only when `+0x60 == 0`.
  - Kind `0x6000` calls `FUN_0042f7c0` only when `+0x60 == 0` (so a set
    `+0x60` stays set with its frame).
  - Kind `0xa000` calls `FUN_0042f850` when `+0x60 == 0 && +0x148 != 0`.
  - Kind `0xc000` clears `+0x60`; when `+0x164 == +0x148` sets `+0x168 = 1`
    and `+0x164 = 1` (clamped), else steps `FUN_0042f9b0(1)` and writes the
    new `+0x164` into `+0x168` (`FUN_0042f910`).
  - Kinds `0x1000`, `0x3000`, `0x4000`, `0x5000`, `0x8000` and `0xb000`
    (and fallback kinds) have **no release arm**: neither `+0x60` nor
    `+0x164` changes on release. In particular release never clears a set
    `+0x60` for `0x5000`/`0x6000`/`0x8000`/`0x7000`/`0xa000`/`0x2000`.
- **Hover enter** (`FUN_004f6fd0`) and **hover leave** (`FUN_004f7130`):
  `FUN_0042f850` / `FUN_0042f810` run per the kind arms when `+0x60` is
  clear (unconditionally for kind 0 and `0xc000` on enter, kind 0 on leave;
  `0x6000` enter uses `FUN_0042f7c0`; `0xa000` enter also requires
  `+0x148 != 0`; `0xc000` leave with `+0x60 != 0` steps back one frame via
  `FUN_0042f870(+0x164 - 1, 0)`). Kinds `0x3000`/`0x4000`/`0x5000`/`0x8000`
  have no hover or leave arm, so their `+0x164` persists until an event
  writes it. `phase()` reports logical pointer/`+0x60` status; `record()`
  always reads the stored `+0x164`.

## Paint selection

`FUN_0042fff0` (class word `+0x14`) for classes 1/2 calls
`FUN_0041e0f0(frame_word - 1)` and then draws via `FUN_0041df80`.
`FUN_0041e0f0` writes image field `+0x134` only when unsigned
`frame_word - 1` is below the figure's `u16` record count (`+0x11c` via
`FUN_0041e140`); `FUN_0041df80` draws `+0x134` with the per-record anchor
shorts in table `+0x48` (stride `0x14`). Class 3 calls `FUN_0042eba0`
(stores frame word at `+0x54`) and `FUN_0042ebc0` (reads record `+0x54 - 1`).
Thus the selected record index is `+0x164 - 1` for both paths. `record()`
returns `None` when `+0x164 == 0` or that index is outside the staged figure,
so the selector never claims a repaint when the exe bounds check would keep
the previous image record.

## Dialog ownership (`FUN_00476330`, VA `0x476330`)

The pump's dialog pointer local is stack slot `[EBP-0x128]`, zeroed at VA
`0x47636d` on every pump call; it is not a persistent dialog pointer.
`this+0x178` stores the last command code (VA `0x4766c0`). Each constructed
dialog is appended to the pointer vector at `this+0xf70` (vector append
`FUN_0047f110` called at VA `0x4777bd`); command 100 destroys and pops from
that vector (VAs `0x4774f2`-`0x47758d`, and non-last close records pop in
the queue walk at VA `0x4765a0`-`0x476619`). Several dialogs therefore stay
open at once. Ownership of `+0x60` and `+0x164` is **per control object**,
which is why `MessengerFrameState` keys by `(sheet, code)` and takes a
sheet-scoped hover rather than relying on a one-dialog rule.

## Staged geometry

The six sheets stage from their `BOUND` blocks with parent-relative children
(#622, #624). `stage_at_parent_origin` adds the parsed `Dialog_*` frame origin
to each child rect, leaving the frame itself at its parsed origin. Sprite
records with nonzero anchors stay local to the frame: the Messenger record
painter adds the frame origin for those records, but paints a zero-anchor
bound body at its staged child rect. It never double-offsets a staged child.
The shared dialog painter always adds the origin and is not used for these
parks. A single-record style-6 body maps hover and press to record 0 (`+0x148`
decrements to 0, `FUN_0042f7c0` writes `+0x164 = 1`); no second record is
invented (ADR-0003).

| Sheet | Parsed rects / staged placements | Control records staged | States pinned by a pack? | Next evidence step |
| --- | --- | --- | --- | --- |
| `DIALOG_MESSENGER_MAIN` | 77 / 104 (`SET` clones) | Close, Friend/Note and four chat tabs, NoteSend, page arrows, Friend/Group ADD, Chat Up/Down, ChatRoomClose carry 2 records; chat tabs, alarms, Check and RemoveBox carry 3; OnOff carries 4 | No — geometry-only park (#622) | One qualified main-sheet mount with off/on/pressed crops per tab and send; name which of the 3/4-record bodies is the active face |
| `DIALOG_MESSENGER_FRIENDADD` | 6 / 6 | OK, CANCEL and SEARCH bodies carry 2 records | No — geometry-only park | Mount the sheet after a pinned nickname result; capture off/on/pressed OK, CANCEL and SEARCH |
| `DIALOG_MESSENGER_QUESTION` | 7 / 7 | Shared OK/CANCEL body carries 2 records | No — geometry-only park | Qualified QUESTION mount with the same body at both rects; capture off/on/pressed for each control |
| `DIALOG_MESSENGER_NOTE` | 13 / 13 | Close, Search, Send, Cancel, Reply and Save bodies carry 2 records | No — geometry-only park; NOTE SEND stays P0 until a wire pin (#664) | Mounted note compose/search sheet with off/on/pressed per button; keep the send opcode OPEN |
| `DIALOG_MESSENGER_POPUPMENU` | 6 / 6 | Five button bodies carry 2 records | No — the five actions are labeled no-ops (#669) | Mounted menu with one off/on/pressed crop per action; pair the action frame before any dispatch |
| `DIALOG_MESSENGER_INFORMATION` | 5 / 5 | OK body carries 2 records | No — the B8 MyRoom and W2 Room one-OK liveness sheets use `Dialog_Information` art; their Information-style origin cannot be transferred here (#345/#859) | Qualified Messenger INFORMATION mount with pointer and held OK crops; name the OK record pair |

## Reachability and live closure (`N-MOUNT`)

`MessengerFrameState` and `paint_messenger_frame_record` have **zero
non-test callers**: no Messenger sheet is mounted live, and no live input
or paint code calls the selector. Per `docs/live-path-reachability.md`, seam
unit tests prove the state machine at the seam, not a live player feature.
The five P1 rows and the added selector guards therefore stay
`OPEN DEVIATION` in `docs/parity/audit-side-social.md` for live feature
closure. Next steps in order:

1. Capture one qualified mounted Messenger sheet pack per host (`N-MOUNT`),
   then wire `MessengerFrameState` into the live Messenger input and paint
   path (`hover_enter`/`hover_leave`/`arm_press`/`release` from pointer
   snapshots and `frame_for(...).record(...)` into
   `paint_messenger_frame_record`).
2. Add a live guard from a boot entry (pointer snapshots through
   `GameLoop::ingest_snapshot` to the mounted sheet painter) so cross-sheet
   hover/press non-interference is checked on a boot-reachable chain.
3. Compare rendered off/hover/press crops against the qualified exe pack.

## Guards

All selector guards below are tier-0 seam guards (`seam: behavior defined
entirely by a seam contract (docs/messenger-frame-states.md, ADR-0003)`; no
runtime caller while no Messenger sheet is mounted, `N-MOUNT`). Next step:
mount pack plus live selector/paint wiring with a boot-chain guard.

- `messenger_frame` unit tests (`screens/game/messenger_frame.rs`):
  - `messenger_rest_leaves_the_staged_stack_alone` — initial `+0x164=0`
    selects no record for style 6/1 kinds including kind `0x2000`.
  - `messenger_hover_selects_the_first_record_when_the_sheet_carries_it` —
    kind 0 and `0xb000` hover enter/leave frame words and records.
  - `messenger_held_press_selects_the_second_record_over_hover` — style 6/7
    press `+0x164 = +0x148 + 1` on 2- and 3-record bodies.
  - `messenger_release_returns_the_control_to_hover` — kind-0 release to
    hover, kind `0x1000`/`0xb000` latch persistence across release and
    hover-leave restore.
  - `messenger_press_on_another_sheet_does_not_light_the_open_sheet` —
    cross-sheet non-interference on shared codes for press, release,
    latch and foreign vs own sheet-scoped hover.
  - `messenger_single_record_style_6_hover_and_press_select_record_zero`
    — single-record body `+0x148=0` maps hover, press and release to
    record 0 and initial state to no repaint.
  - `messenger_kind_2000_initial_paint_and_second_press_wrap` — initial
    `+0x164=0` no-layer paint, hover frame 2, first press record 2, second
    press wrap to `+0x168=1` (record 0) while hovered, subsequent
    leave/hover arms.
  - `messenger_kind_3000_and_4000_keep_press_and_frame_across_release` —
    press advances and toggles `+0x60`; release leaves both unchanged;
    unlatched press still leaves advanced `+0x164` standing.
  - `messenger_press_set_flag_survives_release_for_flag_kinds` — kinds
    `0x5000`/`0x6000`/`0x8000` keep `+0x60` and `+0x164` across release and
    ignore repeat press while set.
  - `messenger_kind_7000_and_a000_toggle_and_release_rules` — kinds
    `0x7000`/`0xa000` toggle and their distinct release arms.
  - `messenger_kind_6000_and_c000_run_their_hover_and_cycle_arms` — kind
    `0x6000` press-frame hover and kind `0xc000` cycle/release/leave.
  - `messenger_kind_mask_selects_the_exe_style_setup` — asserts `style`
    (`+0x154`), `+0x168`, initial `+0x164` and `+0x148` for every `from_code`
    row including `0x7000`/`0x8000`/`0x9000`/`0xa000` and fallback kinds
    `0xd000`..`0xf000`; uses real codes for kinds 0/`0x1000`/`0x2000`/`0xb000`
    and labels the remaining codes explicitly as synthetic kind test codes.
- `messenger_hover_repaints_the_parent_relative_staged_record` composes the
  state selector with `paint_messenger_frame_record` on a synthetic
  parent-relative sheet (seam contract; `N-MOUNT`): a zero-anchor cover and a
  locally anchored button both land once at the staged rect. It is a
  composition guard, not an exe pixel match or a live chain.
- `messenger_frame_states_stay_open_until_a_qualified_mount_pack` reads all
  six staged sheets through the live staging chain (skips without
  install-root), proves their control bodies carry records, and keeps every
  exe pin marker at `None`.

## Close verification: #626 against #675 (`ca857c4`)

| Acceptance part | Verdict | Evidence |
| --- | --- | --- |
| Rest, hover and active states exist and are visible on a staged control | OPEN — selector modeled at seam only; live input/paint wiring and mount (`N-MOUNT`) OPEN | The selector unit tests pin frame words and records at the seam; neither `MessengerFrameState` nor `paint_messenger_frame_record` has a non-test caller from live input/paint. Next step is the `N-MOUNT` capture and live wiring above. |
| Parent-relative placement honors the parsed `Dialog_*` origin | MET | `messenger_hover_repaints_the_parent_relative_staged_record`; staging chain `main.rs::run_play` -> `assemble_online_session` -> `session::OnlineSession::stage_live_art` -> `live_art::stage_live_scenes` -> `stage_messenger_sheets` -> `stage_messenger_sheet` (geometry staging only; repaint is not called live). |
| The three states **match the exe** per sheet | OPEN — rendered pixels (`N-FRAMES`); static per-control machine pinned and mutation-red | No qualified mount capture names a rendered rest/hover/active record pair. `messenger_frame_states_stay_open_until_a_qualified_mount_pack` keeps every `messenger_frame_exe_pin` at `None`; the table above names the capture needed for each sheet. |

Parent-relative placement red proof (earlier lane): temporarily mapping rest
to record 0 failed `messenger_rest_leaves_the_staged_stack_alone`;
temporarily returning a fake pin for the Main sheet failed
`messenger_frame_states_stay_open_until_a_qualified_mount_pack`. Both
passed again after reverting.

QA-fix test-first red on `4abde49f` (new counterexample tests against the
landed code, assertion failures): `messenger_kind_2000_initial_paint_and_second_press_wrap`
failed `left: Some(0)` vs `right: None` on initial paint;
`messenger_kind_3000_and_4000_keep_press_and_frame_across_release` failed
`left: Rest` vs `right: Active` after release; and
`messenger_press_set_flag_survives_release_for_flag_kinds` failed `left: Rest` vs
`right: Active` after release.

Real source mutations of the fixed code run through
`scripts/accept-lane.sh --base main --mutation ...` all returned
`ACCEPT: 0 failure(s)` with mutated cargo tests exiting 101 and pin-audit
clean. Quotes (`left` mutated, `right` expected):
- Drop style 5..=7 cap decrement: `messenger_held_press_selects_the_second_record_over_hover`
  `left: 3` vs `right: 2` (`+0x164`).
- Drop sheet keying in control lookup: `messenger_press_on_another_sheet_does_not_light_the_open_sheet`
  `left: Active` vs `right: Rest`.
- Clear `0x1000` latch in release: `messenger_release_returns_the_control_to_hover`
  `left: Rest` vs `right: Active`.
- Kind-0 hover offset `rest_base+1 -> rest_base`:
  `messenger_hover_selects_the_first_record_when_the_sheet_carries_it` `left: 0` vs `right: 1`.
- Kind-0 press offset `cap+1 -> cap`:
  `messenger_held_press_selects_the_second_record_over_hover` `left: 1` vs `right: 2`.
- Unscoped hover code-only compare: cross-sheet test `left: Hover` vs `right: Rest`.
- Style row mutations `(1,0)->(4,0)` for `0x3000` and `(4,0)->(1,0)` for `0x5000`:
  `messenger_kind_mask_selects_the_exe_style_setup` failed `style for 0x86203002` with
  `left: 4` vs `right: 1` and `style for 0x86205002` with `left: 1` vs `right: 4`.
- Disable kind `0x2000` wrap to rest base: second press `+0x164` `left: 3` vs `right: 1`.

Full mutation log quotes and all nine cases are in
`docs/parity/audit-side-social.md` (`### Messenger frame QA-fix red proofs`).

Fresh evidence IDs (all on sha256 `83a04541…c823b`):
`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`
(`FUN_004f60c0`, `FUN_004f6a30`, `FUN_004f6e20`, `FUN_004f6fd0`,
`FUN_004f7130`, `FUN_00476330`),
`ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`
(`FUN_0042f5a0`, `FUN_0042f760`, `FUN_0042f7c0`, `FUN_0042f810`,
`FUN_0042f850`, `FUN_0042f870`, `FUN_0042f910`, `FUN_0042f9b0`,
`FUN_0042fff0`),
`ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058`
(`FUN_0041e0f0`, `FUN_0041df80`, `FUN_0042eba0`, `FUN_0042ebc0`,
`FUN_0047f110`),
`ev_d0555a43f9e2e0f737a8f8ad45553961512c50d9a80fba3e2a05bad290186fb3`
(`FUN_0042f990`, `FUN_0042f780`, `FUN_0042f400`, `FUN_004f69f0`,
`FUN_004f72b0`, `FUN_0041e140`),
`ev_ab12f721fcb15fc9ffcb859e786b1f07c130229797f48c99a3a0b2986b641fb8`
(`FUN_0042fc10`, `FUN_0042fc70` seeding `+0x148` from `+0x11c`),
`ev_c60ebcd20413b00af1774fa73a76f2d78b4ee483a9f926bd05e2f0ced6857cbb`
(`FUN_004f6760` event dispatch) and
`ev_cf34a7fa7a8130cd9d5e122d6acb9f02d9ac0897a6f599c94c2b895b553b6cd1`
(`FUN_00476330` assembly at VAs above).
