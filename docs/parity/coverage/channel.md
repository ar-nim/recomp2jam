# Channel

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| row rects: 4 visible rows at dialog+0x94 (216,224,572,275 etc.) | `docs/channel-fill.md` (live memory read) | `CHANNEL_ROW_RECTS` / `CHANNEL_VISIBLE_ROWS` | `pinned` | `channel_row_hit_mirrors_the_pinned_row_rects`, `channel_visible_rows_pin_the_exe_dialog_row_count` |
| channel digits paint `channel_id + 1` in two wells | `docs/channel-fill.md` (rig capture) | `channel_digit` | `ported` | rig #304 |


| confirm payload: `ChannelLogin` 1004 carries raw (zero-based) `channel_id` after `gateway_id` | `FUN_0048e280` file `0x8e280` → 1004 send; `ChannelLogin` body | `CHANNEL_LOGIN_COMMAND`, `ChannelLogin::encode_body` | `pinned` | `channel_login_encodes_gateway_then_raw_channel_id` |
| NORMAL-mode notice raised when emblem handler's `FUN_004f7a10()` (this+0x58) == 1 | `FUN_0048e280` file `0x8e280` | `FUN_004f7a10`, `+0x58` | `pinned` | `relay_down_for` (relay_gate) |
| emblem press: lit emblem button (`0x19201002..06`) sets family index and enters Channel | `FUN_0048e280` file `0x8e280` | `PlanetAction::Emblem { band: Some }`, `PlanetBoardState::apply_action` | `pinned` | `lit_emblem_press_sets_the_family_band_before_channel` |
| bare-BOUND `STATE_CHANNEL` declares 31 paint ids; the state-open gate creates one art-less control per class-coded record with an all-zero rect | `FUN_0048a060` file `0x8a060`; `FUN_0048a620` file `0x8a620` | control array `+0xc`, stride `0x11c`, `code & 0xff0000`, bind flag `+0x18` | `pinned` | `ev_9c996398c9028316ba60ddf5d8356f6cfafdef263afb6b7ea004985e5b6d766d`; `channel_bare_bound_entries_stage_as_artless_controls_with_zero_rects`; `live_channel_scene_stages_the_declared_control_codes` |

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves when its control code appears in a placement from the production stage call; otherwise it needs an OPEN row below with a reason and a next evidence step.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `STATE_CHANNEL` | 31 | 31 | 0 |

All 31 declared paint ids are class-coded records in the real
`STATE_CHANNEL` block (codes `0x12100001`–`0x12500031`). The live staging
chain (`main.rs::run_play -> assemble_online_session ->
session::OnlineSession::stage_live_art -> live_art::stage_live_scenes ->
stage_interface_scenes -> stage_state(State::Channel) ->
ScreenGame::load_scene`) stages each with its declared code and a
zero rect. The block's bare `BOUND` line selects no `.bnd`, so the exe
skips the rect getter (`FUN_0048a620` reads rects only when the bind
flag at descriptor `+0x18` is set). The dialog's visible rows still
come from `Dialog_ChannelInfo.bnd` and the code-mounted channel art,
not from this block.

### OPEN paint ids

None. The only unplaced record is the block-self row
`IDC_STATE_CHANNEL 0x12000000`: the state-open gate skips it because
`code & 0xff0000 == 0`, and it is not a `IDC_IMAGE_`/`IDC_TEXT_`/
`IDC_BACK`/`IDC_DIALOG` paint id, so the census does not count it.
A declared paint id with no rect would stay OPEN with reason B and
the next evidence step of finding its bind record; no such id exists
in this block.

### Ink, not codes

The `resolved` column counts declared codes that a staged placement carries.
It does **not** mean the id can ink. All 31 `STATE_CHANNEL` placements carry a
zero rect, because the block's bare `BOUND` selects no `.bnd` and
`FUN_0048a620` skips the rect getter without the bind flag, so the exe also
stages them without geometry. Ink for this scene comes from
`Dialog_ChannelInfo.bnd` and the code-mounted channel art, not from this block.

The guard counts codes today. A stricter rule (a placement with an empty rect
does not count as resolved, and each such id needs an OPEN row) is queued in
#1205: applying it now flags zero-rect placeholders across many blocks, so it
needs the rows generated per scene, not edited by hand.
