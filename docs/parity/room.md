## `STATE_ROOM` — multiplayer lobby (`CStateRoom`)

| Dimension | 7.55 expectation (evidence) | Shell status | Verdict |
|---|---|---|---|
| Composition | Decl `0x36`, 76 entries, `State_Room.bnd` (75 rects); mode filters, `Room_ButtonRoom.ojs` (lifecycle §7) | Soak binds 75 rects verbatim (`bind_verbatim_entries`: rect `i` → entry `i + 1`) under genuine panels. Ticket #13 (2026-11-11): rows split into the exe-measured fields — number at panel +(12,12) through the staged `Room_Number.ojs` digit font (hundreds/tens/ones at the 11 px digit pitch; GDI number text in the title band while the font stages no figure), title at +(64,+11) sized to the `ROOMNAME` rect, seat count at +(194,+10) sized to the `ROOM_USER` height — replacing the old combined string (rig `t2-room-stage.png`, `~/scratch/geom-open-close/findings.md` §2: digits "000" at 38/49/60 y 94, title "GEOJOIN" x≈90 core 94 y 93..108, count "(1/8)" x 220..264 y 91..115). Detail fields paint from their template rects at real sizes: the exe's GDI cap share fills 70% of the rect height (title ~11 px in 16 px, music ~14 px in 19 px — `TEXT_CAP_FRACTION`, same capture), panel-relative to the highlighted panel; icon-rect labels stand down while their icon figures stage (icon pass owns the rect), and number/title/count never double-paint (rows own them; the count's `ROOM_USER` rect paints background in the capture). Misplaced absolute detail ink in the top bar is gone — `room.png` now carries the fields inside the panels. Guards: `room_rows_split_number_title_and_count_to_pinned_offsets`, `room_details_anchor_to_bnd_rects`, `room_scene_paints_number_digits_at_the_pinned_plate_origin`, `bound_room_panels_paint_numbered_rows`, `room_rows_anchor_to_staged_panels_in_two_columns`, `room_icons_paint_their_frames_at_the_rect_origins`, `room_icons_skip_untouched_frames_and_missing_art`, `room_scene_layers_icons_under_the_detail_ink`, soak `room_layers_rows_over_bound_room_art`, shots `room.png` delta (only intended file). Still OPEN: the per-row template clone offset past the pins (digit places land within −4/−2 px panel-relative — next step: SendInput highlight sweep plus memory read of the row template clone per the `~/scratch/geom-open-close/` recipe); details for non-highlighted populated panels (the capture shows one populated panel — next step: gateway replay seating 2+ rooms plus a capture); digit reading order past "000" (symmetric — next step: 3-digit room number plus capture); `ROOM_USER` rect content (background in the capture — count rides the row field); exe key codes; the Left/Right pager (untraced) (ev: docs/claims.md A1, A4–A7, A11, A12, A27, A28, D12, D13 anchors; rig `~/scratch/geom-open-close/findings.md` §2 + `t2-room-stage.png`; shots `room.png`) | PASS (R+G, v: 9692d41) (row fields + template details; clone offset + pager + multi-room details OPEN with named next steps) |
| Input | Join/create room; `DIALOG_CREATEROOM`, password dialog | Confirm → Waiting, Back → Channel (menu-edge Back is ours-by-design after #735 statics: no exe Room scene key handler routes ESC to back; chrome `0x13200002` is the pinned control, wire 2021 empty -> 2022 result 0 pinned — `docs/back-navigation-735.md`, `click_staged_room_back_returns_to_channel`, `channel_logout_2022_nonzero_keeps_the_room_screen`); create/password forms wired (S5): `Dialog_CreateRoom`/`Dialog_Password` rects via code→action dispatch, `CreateRoomForm::commit` → `CreateRoom` 2004 (empty title gated; dialog opens on one of the eight pinned exe default titles, selected, ticket #271), `PasswordForm` → `JoinRoom` 3002. Live 2026-11-09: quiet server sends an all-`Number`-0 slot table, so the documented `set_rooms` empty-slot filter leaves blank panels (no rows to click — correct, painter proves rows with data). Wire completion rides the session seam: dialog commits stage the 2004/3002 bodies (`take_create_room`/`take_join`) in the same shape the session bridge exchanges on its host/guest paths — proven shell-side, ASSUMED wire-side. Guards: `create_room_commit_stages_the_typed_title`, `password_dialog_commits_join_and_enters_waiting`, `listed_rooms_keep_titled_zero_numbered_first_room`, `quiet_server_slot_table_leaves_no_rows_to_click`, `room_lobby_session_replays_like_its_twin`, `click_selects_room_row_and_enters_waiting`, `click_selects_staged_room_panel`, `create_dialog_paints_its_sheet_after_live_staging`, `live_staged_create_sheet_commits_a_title` (ticket #53: the live boot stages both dialog sheets, so CREATE paints and commits; ticket #58 gate `live_boot_stages_everything_paint_and_dispatch_consume`: one real boot — scripted gateway plus `assemble_online_session` — stages both dialog sheets, fetches `GetCharacterInfo` 2001 on channel login, and advances the splash on the wall clock; ev: guards `create_room_commit_stages_the_typed_title`…`click_selects_staged_room_panel`; 2004/3002 bodies staged by `take_create_room`/`take_join`; live lobby capture 2026-11-09) | PASS (R+G, v: 9692d41) (click path; wire send ASSUMED — next step: live gateway replay confirming 2004/3002 on the wire) / OPEN (exe key codes: Confirm/Back wired and tested but the exe dispatch stays unpinned — next step: SendInput sweep on the live lobby per the `~/scratch/planet-verify/` recipe) |
| Feedback (hover) | Chrome buttons repaint their body frame 0 at full colour under the pointer over a desaturated rest (chroma rises ~3-8x, luminance flat — colour restoration, not a brightness bump); the active filter/tab (`SHOW_ALLMODE`, `CHAT_ALL`) paints body frame 1 and never reacts to hover; the six row panels (`EXBUTTON1..6`) are static (0 changed px, `Room_MOver.ojs` not painted at the panel origins) (ev: `docs/hover.md` Wine sweep 2026-11-10, pinned hashes) | Ticket #116: the pointer is the shared hover source (`mouse_moved`), resolved through the same staged-rect hit test as clicks (`hovered_room_control` — parent-relative `.bnd` rects, per `docs/mouse-tracking.md` A46/A47); the hovered chrome control repaints its first frame over the rest stack and off-rect reverts by repaint; active chrome codes resolve to nothing (frame 1 must not take a frame-0 repaint); the empty-row panels resolve to nothing (EXE-static); hover hides behind an open dialog/modal/side screen, mirroring the click route. The rest-side look is settled statically in the final lane below (#113): inactive `0x1320` chrome keeps the sheet-baked rest art; no colour transform is invented. Guards: `hovered_room_control_resolves_the_staged_chrome_button`, `hovered_room_control_clears_off_the_room_scene`, `hovered_room_button_repaints_its_first_frame`, `active_room_control_ignores_hover`, `room_row_panels_stay_static_under_the_pointer`, `room_hover_hides_behind_the_open_dialog` (ev: `docs/hover.md`; guards) | PASS (R+G, v: 9692d41) (hover frame repaint + static panels + active no-change; rest now the sheet-baked art, see below) |
| Visibility (bundled chrome) | `MYCAPSULE`/`EVENT`/`MYBAND` (`0x13200038/39/3a`) stage faithfully (the #135 census: 0 top-band mismatches) but never show: the room-setup path clears each control's draw-path words (`+0x20`/`+0x24` via `0x409bd0`/`0x409bf0`), unconditionally on both arms of the setup conditional — the three codes occur exactly once each in `AngelO2Jam.exe` (file `0x8ee00`/`0x8ee27`/`0x8ee4e`, always-hidden verdict, ticket #169); the reference room capture (`~/scratch/ac-room.png`) shows none of the three | `room_chrome_visible` holds the three codes out of `paint_room_scene`, the room empty-list arm (`paint_lobby_backdrop_live`), and `room_control_at` (clicks + hover share the gate); staging frozen. Guards: `bundled_room_chrome_answers_no_click_or_hover`, `bundled_room_chrome_paints_no_pixels` (ev: offset-only LE32 sweep over the 7.55 binary + `ev_890684f1…` setter semantics + `ev_2398edc5…` lookup) | PASS (R+G) (always-hidden; cached-pointer writes stay OPEN — next step: stopped-state `+0x20`/`+0x24` reads in a live room, the #113 method) |
| Timing | None documented | n/a (ev: none — no timed dispatch documented) | N/A (R+G, v: 9692d41) (no timed behavior — no dispatch exists to guard; next step: none) |
| Transitions | `Room → Waiting`, `Room → Channel` | Implemented + tested (guards: `menu_walks_full_session_to_results`, `flow_allows_every_documented_edge`) (ev: guards `menu_walks_full_session_to_results`, `flow_allows_every_documented_edge`) | PASS (R, v: 9692d41) |

## Native room shot (2026-12-04, final lane)

The production `shots` walk emits `room-native.png` from
`capture_all` -> `paired_room_game` with the pinned frame's empty list,
level-7 account, staged notice and rank captions, row-4 outline and
caret-off instant. Gate metric (`check-scene-parity.py::structural`,
grayscale, 2 px blur) against
`~/scratch/paired-shots-v3/states/room/exe.png`: **0.9667 -> 0.9831 ->
0.9937**. Room now has a `PAIRS` row.

Exe reads (7.55 sha256 `83a04541…72c823b`): `FUN_00491af0` (file
`0x91af0`, EV `ev_50cbe6c76f66b702c0fec0f80bf5e422bc5fff2e832c78104e49fa26afcbb6d8`,
read-bytes EV `ev_b86afcdc263ca7985a3d10738c23ea8d3794c57781c7033881e26c262962bbc8`)
writes `MYRANK 0x13400036` from a web word in `1..=300000` with
`"%d위"` at VA `0x64815b` and the out-of-window literal `" 순위권외"`
at VA `0x648150` (corrected 2026-12-10: the earlier `0x648154`
`준비중...` pin overlaps the suffix bytes and was a misread —
`준비중..` at VA `0x648144` is the grade/band literal); `FUN_004925a0`/`FUN_00495a80` (files `0x4925a0`/`0x495a80`) arm one row
body through `0x1301201b + i`; `FUN_0048ef00` (file `0x48ef00`) creates
and focuses the chat edit, so the caret blinks.

**Inactive chrome rest (#113, settled statically).** The state dispatcher
at file `0xf6a30` / `FUN_004f6a30` (EV `ev_bae8a9e…`, batch
`ev_bae8a9ea1d52c33e4cf784bdfb8684669c7e3b5fb21c020675b825995a5d0f35`)
switches on the per-control state word's high nibble at `+0x10`; the
`0x6000` arm arms a zeroed animation and passes zero as the body-mount
argument instead of applying a colour transform. The matching hover and
drop dispatchers are files `0x6e20`/`0x6fd0`/`0x7130`. The frame settles
what that means: all eighteen measured `0x1320` chrome rects match the
baked `State_Room.ojs` sheet within one level per channel, while the
full-colour body differs by 30-78 levels (`docs/hover.md`). The painter
therefore omits inactive `0x1320` chrome from the rest stack; the active
mode tab (frame 1), the active chat tab and hover (frame 0) still mount
their bodies. This replaces the old OPEN claim that rest is a
background-coupled per-pixel colour mechanism.

**Notice bytes.** The top-strip text is web-served, but the client owns
the literal: the 72 CP949 bytes at VA `0x648490` (file `0x248490`, EV
`ev_a24725cea9d23cfba55861229cd14d83c78f4b9b834c339cd4309705e4d86a1d`)
decode to `오투잼 PC방에서 접속하셨습니다. 오투잼 전곡을 무료로 이용할 수
있습니다.`. The pinned frame shows the 21-character head in the
`NOTICE_TEXT` rect `(308,49)-(780,61)` with its ink at x 675..779, so the
shot stages that head and right-aligns it to the rect's right edge at a
10 px/em modern raster (owner ruling `e8d01`: glyph shape is
presentation, not gameplay). The frame's rank well shows the
out-of-rank literal, so the staged rank word is outside the writer's
window.

**Control-state rows (2026-12-10, rendered-compare cells).**
Per-rect pixel audit of the pinned frame against the sheet and each
body record names three rows the rest rule missed: the waiting-view
toggle (`0x1320c04b`, sheet plate blank) mounts body record 0
(`W 대기방`) pixel-exact at rest — records 3-5 carry the alternate
`A 모든방` label and the press toggle stays OPEN; the messenger
lamps (`0x13500049`/`0x1350004a`) paint nothing at rest (sheet
purple smiley, no popup bubble) and mount record 0 only while the
800 ms alert stands (`FUN_004c0690`, the Waiting twin's gate). The
DESC branch of `FUN_00491af0` is ported (`room_desc_caption`): the
pinned frame stands on the type-`1` literal at VA `0x64805c`
(`'오투잼 PC방 이용 중'` + free-play line, bytes EV
`ev_2ea1a878…`/`ev_5816a637…`), painted at the frame's ink layout
(2 px inset, 11 px pitch, 9 px em). Cells (`check-rendered-compare`):
`cell_1_2` 8.6425 -> 8.5050, `cell_3_0` 8.08 -> 7.9450, `cell_3_2`
6.3025 -> 3.6875, `cell_0_1`/`cell_1_1` -> 0. The suspects named
before pixel localization (mode/difficulty plates) do not appear in
this frame: the mode tabs already match at 0.0000.

Guards (all live-path named; red-proved with `scripts/mutate.sh`):
`room_native_shot_prints_the_pinned_level_seven_record`,
`room_native_shot_inks_the_staged_banner_and_rank` (now pins
`순위권외` ink),
`room_native_shot_paints_the_control_state_rows`,
`room_native_shot_inks_the_staged_desc_caption`,
`room_messenger_lamps_hide_at_rest_and_ink_only_on_an_alert`,
`room_desc_caption_uses_the_exe_type_branches`,
`room_native_shot_keeps_inactive_chrome_on_the_sheet_rest`,
`room_native_shot_marks_the_staged_row_outline`,
`room_native_shot_leaves_the_chat_caret_off`,
`room_notice_stages_the_exe_literal_head`,
`inactive_room_chrome_rests_on_the_bound_sheet`,
`room_notice_em_matches_the_pinned_frame_head` and
`room_rank_caption_uses_the_exe_window_and_suffix`. Mutation output:
rest predicate -> false failed both the unit pin and the shot guard;
visible-head 21 -> 17 failed the shot guard; rank word 0 -> 7 failed the
same guard with 17 bright px instead of 53. `scripts/reachability-audit.py`
reports NEW ORPHANS: 0.

Still OPEN: the avatar raster differs by figure/animation phase in the
right panel (next step: pin the breathing frame from a stopped-state
read or a phase-matched capture); the chat rows and the two bottom chat
buttons carry scenario text/art not named by this frame (next step: a
qualified capture with the same wire messages). Neither blocks the
0.99 gate.
