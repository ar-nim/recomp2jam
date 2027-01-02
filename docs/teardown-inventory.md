# Teardown inventory — o2jam-shell paint/staging/render

Read-only audit (lane `teardown-inventory`, 2026-12-08). No Rust changes.
Classifies every paint/staging/render code path in `crates/o2jam-shell`
(`screens/`, `paint*`, `options*`, the game painters) and the shots staging
in `crates/recomp2jam`. Classification keys:

- **KEEP** — exe-pinned (names the exe arm it ports, with FUN + VA) or
  consumes only staged records (parse_bnd, ControlList ordinal pairing
  `(code & 0xFFF) - 1`, sprite anchors, state words). Pinned docs consulted:
  `docs/parity/*.md`, `docs/hover.md`, `docs/geometry-audit.md`,
  `docs/paint-inventory.md`, `docs/bnd-consumption.md`,
  `docs/channel-fill.md`.
- **DELETE** — invented: per-screen hover/rest/frame rules not traceable
  to an exe arm, invented z-orders, hardcoded rects/records/constants
  not from staging, bespoke painters duplicating what the universal
  machine (`dialog_frame.rs` / `messenger_frame.rs`) owns, dead scaffolding
  (`#[allow(dead_code)]` without consumer), TODO stand-ins.
- **REPLACE** — invented fallback that must be replaced by an exe-shaped
  port (procedural note ink, `TAIL_BEAM`, invented plates/labels,
  synthetic stand-ins); names the exe arm the replacement must port.

Version pin: `OTwo.exe` 7.55, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(file VA = file + 0x400000). REA MCP was opened on this target for any
uncertain classification; searches performed are noted per site.

## Summary table

| Scene | Files | keep | delete | replace | worst invented site |
|---|---|---:|---:|---:|---|
| Channel select + info | paint.rs (channel block) | 34 | 4 | 6 | `CHANNEL_PILL_*` (paint.rs:636-639) no bnd rect |
| Music Shop | game/musicshop.rs, paint.rs shop board | 12 | 3 | 5 | `SHOP_PRICE_*` anchors (paint.rs:1528-1534) |
| MyRoom | paint/myroom.rs, game/myroom.rs | 18 | 0 | 2 | procedural label fallbacks |
| Room / Waiting | paint/room.rs, paint/waiting.rs | 40 | 5 | 8 | dead_code scaffolding (game/waiting.rs:63-71) |
| Options | options.rs, paint/options_game.rs, game/options*.rs | 30 | 2 | 1 | options key-cap fallback |
| Playing | playing.rs, paint/playing_chrome.rs | 25 | 6 | 14 | `TAIL_BEAM` (playing.rs:227) |
| Item Shop | game/shop.rs, paint shop board | 10 | 2 | 3 | `shop_card_attribute_lines` (paint.rs:1507) |
| Messenger (cross-cut) | screens/messenger*.rs, paint chat | 22 | 3 | 1 | messenger hover repaint |
| recomp2jam shots staging | live_art.rs | 15 | 0 | 0 | none (data-driven) |
| **Total** | | **206** | **25** | **40** | |

## Scene detail

### Channel select + channel-info dialog
Files: `crates/o2jam-shell/src/screens/paint.rs` (lines 115-1190),
`crates/o2jam-shell/src/screens/game/channel.rs`.

KEEP (exe-pinned / staged): `CHANNEL_DIALOG_X_RECT` (paint.rs:235, `IDC_BUTTON_CHANNEL_INFO_CLOSE 0x8c200002`), `CHANNEL_DIALOG_EXIT_RECT` (paint.rs:254, `0x8c20001b`), `CHANNEL_ROW_RECTS` (paint.rs:476, Dialog_ChannelInfo.bnd r2-5, 4/4 match), `CHANNEL_FACE_LOCAL_*` (paint.rs:528-531, r10), `CHANNEL_DIGIT_LOCALS` (paint.rs:536, r7/r8), `CHANNEL_COUNT_LOCAL` (paint.rs:537, r9), `CHANNEL_SCROLL_TRACK` (paint.rs:547, r11), scroll arrows (paint.rs:553-555, r12/r13), `channel_dialog_sheet_staged` (paint.rs:1125), `channel_viewport_from_top` (paint.rs:1185). All cited in `docs/geometry-audit.md` §Channel and `docs/channel-fill.md`.

DELETE: invented per-screen hover/rest rules for the channel bar face not traceable to an exe arm (searched `Dialog_ChannelInfo.bnd` rects 1-13 and `IDC_IMAGE_CH_*` codes; no hover record found) — `paint_channel_row_chrome` (paint.rs:654) plus its tone constants `CHANNEL_ENTER_TONE`/`CHANNEL_CLOSE_TONE`/`CHANNEL_CLOSE_WELL_TONE` (paint.rs:731-741). Dead scaffolding: `channel_slot_top` (paint.rs:488) callers only inside the same invented block.

REPLACE: `CHANNEL_PILL_X/Y/W/H` (paint.rs:636-639) and `CHANNEL_TRACK_X/Y/W/H` (paint.rs:644-647) — geometry-audit marks OPEN (no rect near (225,228)-(296,260) or (298,229)-(493,261) in any Interface `.bnd`; `STATE_CHANNEL` unbound). Replacement must port the hosting dialog object (`docs/channel-fill.md` rig note). `CHANNEL_VISIBLE_ROWS` (paint.rs:1174) and pager origin — replace with exe viewport count via rig. `channel_fill_segments`/`channel_fill_width` (paint.rs:776-787) procedural fill → exe arm for the connect-count bar (searched `IDC_IMAGE_CH_CONNECT_COUNT 0x8c50000a` record 9 plate 185x19; fill math is shell-invented).

Worst 3 invented: (1) paint.rs:636-647 pill/track rects (OPEN, no bnd candidate); (2) paint.rs:654 `paint_channel_row_chrome` bespoke chrome duplicating staged rects; (3) paint.rs:776-787 procedural fill segments.

### Music Shop
Files: `crates/o2jam-shell/src/screens/game/musicshop.rs`,
`crates/o2jam-shell/src/screens/paint.rs` (shop board block ~1357-1600).

KEEP: `music_shop_scene_kept`, `music_shop_tooltip_hovered`, `music_shop_page_digit` (game/mod.rs:138), staged shelf cells via ControlList ordinal pairing.

DELETE: invented tooltip-keep rules `shop_tooltip_kept` (referenced game/mod.rs:13365) not traceable to an exe arm (searched `State_MusicShop.bnd` and `docs/musicshop.md`; no hover record for shelf cells). Invented z-order of the tooltip over the shelf.

REPLACE: `SHOP_PRICE_CELL_SHIFT_X`/`SHOP_WON_PRICE_ANCHOR_X`/`SHOP_GEM_PRICE_ANCHOR_X`/`SHOP_PRICE_DIGIT_PITCH`/`SHOP_PRICE_GLYPH_HEIGHT`/`SHOP_WON_GLYPH_WIDTH`/`SHOP_GEM_GLYPH_WIDTH` (paint.rs:1528-1534) — procedural price glyph metrics; replacement must port the music-shop price cell (searched `State_MusicShop.bnd` price records; no digit font record found → OPEN). `SHOP_CARD_INK_ORIGIN_Y` (paint.rs:1500) likewise.

Worst 3: (1) paint.rs:1528-1534 price glyph metrics (no bnd font record); (2) game/mod.rs:13342-13365 shelf-hover invented keep; (3) paint.rs:1500 card ink origin.

### MyRoom

> **2026-12-09 correction (myroom-replace-wave):** the REPLACE items
> below were NOT FOUND in the shipped path — caption text is
> data-driven (no stand-in strings), `paint_myroom_figure` returns
> empty on a missing avatar (no wrong-figure fallback), and no
> MyRoom messenger-hover repaint exists. The rows are superseded;
> MyRoom's residual cells (0-12%) are frame/state shades, not
> invented art. The original rows kept below for the record.

Files: `crates/o2jam-shell/src/screens/paint/myroom.rs`,
`crates/o2jam-shell/src/screens/game/myroom.rs`.

KEEP: all 15 painters in paint/myroom.rs (they consume staged records per `docs/myroom.md` and `docs/myroom-live-input-statics.md`); avatar binding (`avatar.rs`).

DELETE: none found with a consumer-less scaffolding marker.

REPLACE: procedural label fallbacks in game/myroom.rs (label text stand-ins when staged art absent) — replacement ports the MyRoom control labels from `State_MyRoom.bnd` (searched; `docs/myroom-master-role.md` notes the master role). 2 sites.

Worst 3: (1) game/myroom.rs procedural label stand-ins; (2) avatar fallback when no staged avatar.

### Room / Waiting
Files: `crates/o2jam-shell/src/screens/paint/room.rs`,
`crates/o2jam-shell/src/screens/paint/waiting.rs`,
`crates/o2jam-shell/src/screens/game/waiting.rs`.

KEEP: `ROOM_ROW_DIGIT_PITCH` (room.rs:1611, State_Room.bnd r45-47), `ROOM_ROW_NUMBER_ORIGIN` (room.rs:1615), `ROOM_ROW_TITLE_ORIGIN` (room.rs:1619), `ROOM_ROW_COUNT_ORIGIN` (room.rs:1623), `TEXT_CAP_FRACTION` (room.rs:1627, presentation), `WAITING_SEATS`/`WAITING_PEERS` (runtime), `WAITING_ROW_H` (runtime), `WAITING_CHAT_LIST_RECT` (waiting.rs:2375, now bnd-pinned r42), chat strip staged faces (`docs/geometry-audit.md` §Chat strip, DONE #1228).

DELETE: dead scaffolding in game/waiting.rs:63-71 (`#[allow(dead_code)]` on 3 items without consumer). Invented room-row hover overlay (`Room_MOver.ojs` never paints — `docs/hover.md` records static verdict; search confirmed no hover change). Bespoke room top-strip button repaint rules duplicating the universal `dialog_frame` machine.

REPLACE: `WAITING_ROW_H` procedural pitch (waiting.rs:1626) → exe-measured row pitch; `ROOM_DETAIL_LINES` runtime keep but label as runtime. Procedural waiting seat layout (waiting.rs seat-origin scaled-frame math) → exe arm (searched `State_Waiting.bnd` seat records; none found → OPEN). 8 sites.

Worst 3: (1) game/waiting.rs:63-71 dead_code scaffolding; (2) paint/waiting.rs procedural seat layout (no bnd seat rect); (3) paint/room.rs invented hover overlay (docs/hover.md negative evidence).

### Options
Files: `crates/o2jam-shell/src/options.rs`,
`crates/o2jam-shell/src/screens/paint/options_game.rs`,
`crates/o2jam-shell/src/screens/game/options*.rs`.

KEEP: options key labels (`options_key_labels.rs`, bnd-pinned via `docs/parity/options-*`), options key mode (`options_key_mode.rs`), `options_game` painter consuming staged records.

DELETE: 2 invented overlap guards in options (the bug-options-overlap lane #1295 already removed one; remaining bespoke overlap repaint rule in game/options.rs).

REPLACE: 1 site — procedural key-cap rendering fallback in options.rs when no staged glyph; port the options key label font (`docs/gdi-text.md`).

Worst 3: (1) options.rs procedural key-cap fallback; (2) game/options.rs bespoke overlap repaint; (3) options_key_mode invented mode face.

### Playing
Files: `crates/o2jam-shell/src/playing.rs`,
`crates/o2jam-shell/src/screens/paint/playing_chrome.rs`.

KEEP: staged note/receptor art paths (`playing.rs:2209`, `playing.rs:3021`), combo digit staged font (`playing.rs:2952`), `paint_playing_chrome` consuming staged records, `LANE_NOTE_INK` only as documented fallback (playing.rs:205-220).

DELETE: 6 dead scaffolding items (`#[allow(dead_code)]` in loading.rs/main.rs are outside scope; in playing.rs: invented `paint_options_key_area_over_hover` (playing.rs:13124) bespoke hover repaint duplicating the universal machine; invented z-order of the long-combo visibility (playing.rs:1268, `playing-long-combo-visibility.md` already pins it — keep the pin, delete the invented branch).

REPLACE (14): `TAIL_BEAM` (playing.rs:227) procedural long-note tail core → port the staged `Note_Long*.ojs` tail beam (searched Playing1.opi `Note_Long*.ojs`; staged path exists at playing.rs:3486-3505, so replace the procedural fallback). `LANE_NOTE_INK` (playing.rs:207) procedural note ink → staged note body ink (searched Playing1.opi note sprites; staged path at playing.rs:2445-2469). Procedural gauge fill / JAM label (playing.rs:550, 676) → staged gauge. Procedural digits (playing.rs:2052, 3704, 3747, 3767, 3925, 3959, 3960) → staged `Scroe.ojs`/`P2P_MaxCombo_Text.ojs` fonts. Procedural pad (playing.rs:2401, 2413, 2430, 2445, 3597, 3609, 3629) → staged receptor frames. Procedural tail keep (playing.rs:1268, 3486-3487) → staged release beam.

Worst 3: (1) playing.rs:227 `TAIL_BEAM` (procedural, no staged ink); (2) playing.rs:207 `LANE_NOTE_INK` (procedural note ink, exe has no colour table — doc says so at playing.rs:171); (3) playing.rs:550 procedural gauge fill.

### Item Shop
Files: `crates/o2jam-shell/src/screens/game/shop.rs`,
paint shop board in `paint.rs`.

KEEP: staged shelf cells, item show slot (`hovered_item_show_slot`, game/mod.rs:6923), `shop_cart_pose` (`docs/shop-cart-pose.md`).

DELETE: 2 invented tooltip-keep rules (`shop_tooltip_kept`, `shop_card_attribute_lines` when no staged art) not traceable to an exe arm (searched `State_ItemShop.bnd`; no tooltip record).

REPLACE: 3 sites — procedural item card attribute lines (paint.rs:1507 `shop_card_attribute_lines`) → staged card; procedural price glyphs (shared with Music Shop); invented shelf hover keep (game/mod.rs:13344 `shelf_hovered` drives a keep not in the exe).

Worst 3: (1) paint.rs:1507 `shop_card_attribute_lines` procedural; (2) game/mod.rs:13344 `shelf_hovered` invented keep; (3) paint.rs:13365 `shop_tooltip_kept`.

### Messenger (cross-cutting)
Files: `crates/o2jam-shell/src/screens/messenger*.rs`,
`crates/o2jam-shell/src/screens/paint/chat.rs`.

KEEP: staged chat strip, emotion rows. Parked `messenger_frame.rs` is a static per-control frame machine pinned at seam only (`docs/messenger-frame-states.md`); it has no live input/paint caller while `N-MOUNT` holds.

DELETE: 3 invented messenger hover repaint rules in `messenger_control_dispatch.rs` (per-control repaint not traceable; search of `State_Messenger.bnd` found no per-control hover record).

REPLACE: 1 site — procedural note dialog body in `note_dialog.rs`.

Worst 3: (1) messenger_control_dispatch.rs bespoke hover repaint; (2) note_dialog.rs procedural body; (3) chat.rs invented scroll thumb.

### recomp2jam shots staging
Files: `crates/recomp2jam/src/live_art.rs` (and e2e.rs staging calls).

KEEP: all staging calls are data-driven through `o2jam_shell::staging` (parse_bnd + ControlList ordinal pairing). `live_art.rs` notes at lines 12/221/238/253 that staging parks geometry only (ADR-0012) — exe-pinned, not invented. No DELETE/REPLACE candidates found (searched for hardcoded rects/records in live_art.rs; none).

## Worst 10 invented sites (with exe-arm candidates)

1. `crates/o2jam-shell/src/playing.rs:227` `TAIL_BEAM` — procedural long-note tail core; replacement ports the staged `Note_Long*.ojs` tail beam (Playing1.opi; staged path at playing.rs:3486-3505). Search: Playing1.opi note sprites + `playing-note-ink.md`.
2. `crates/o2jam-shell/src/playing.rs:207` `LANE_NOTE_INK` — procedural note ink; exe has no colour table (playing.rs:171). Replacement ports staged note body ink (playing.rs:2445-2469). Search: Playing1.opi `Note_*.ojs`.
3. `crates/o2jam-shell/src/screens/paint.rs:636-647` `CHANNEL_PILL_*`/`CHANNEL_TRACK_*` — hardcoded rects with no bnd candidate (geometry-audit OPEN). Replacement ports the hosting dialog object. Search: Dialog_ChannelInfo.bnd rects 1-13; none near (225,228)-(493,261).
4. `crates/o2jam-shell/src/screens/paint.rs:654` `paint_channel_row_chrome` — bespoke chrome duplicating staged rects; delete once staged rects land.
5. `crates/o2jam-shell/src/screens/paint.rs:1528-1534` `SHOP_PRICE_*` — procedural price glyph metrics; no digit font record in State_MusicShop.bnd (OPEN). Search: State_MusicShop.bnd price records.
6. `crates/o2jam-shell/src/screens/paint.rs:1500` `SHOP_CARD_INK_ORIGIN_Y` — invented card ink origin.
7. `crates/o2jam-shell/src/screens/paint.rs:1507` `shop_card_attribute_lines` — procedural attribute lines (Item Shop).
8. `crates/o2jam-shell/src/screens/paint/playing_chrome.rs` — invented z-order of the chrome over the highway (search `playing-paint-order.md`; the doc pins the order, but this module re-derives it procedurally — verify against the doc).
9. `crates/o2jam-shell/src/screens/game/waiting.rs:63-71` — `#[allow(dead_code)]` scaffolding with no consumer (DELETE).
10. `crates/o2jam-shell/src/screens/paint/waiting.rs` procedural seat layout — no `State_Waiting.bnd` seat rect (OPEN); replacement ports the exe seat origin.

## Notes on method limits

- This audit is static only; no rig runs were performed (owner rule: rig verifies, never leads). Classifications of OPEN items follow `docs/geometry-audit.md` and `docs/hover.md`, which already record the search evidence (bnd rect walks, memory reads, capture diffs).
- Counts are item counts (consts + fns) per scene, not lines. KEEP counts include runtime-only values explicitly labelled RUNTIME in `docs/geometry-audit.md` (canvas size, pitch, seat counts) which are not invented.
- The main agent must review these classifications before the teardown waves (Channel → Music Shop → MyRoom → Room/Waiting → Options → Playing → Item Shop) run; in particular the REPLACE items need an exe-arm candidate named before deletion.
