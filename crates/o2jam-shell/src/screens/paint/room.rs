//! Room-screen paint generation: staged panel rows, cloned number
//! digits, detail wells, row icons, hover chrome, and user panel.
//!
//! Kept behind re-exports in `super::paint`, so callers and the
//! existing scenario guards stay unchanged (#139 paint split).

use super::*;
use crate::screens::lobby_controls::ROOM_CHAT_THUMB_CODE;
use crate::screens::side::next_up_threshold;

/// One room row: `3 TITLE 5/8`, locked rooms suffixed `!`.
pub(crate) fn room_row_text(room: &RoomListEntry) -> String {
    let mut text = format!(
        "{} {} {}/{}",
        room.number, room.title, room.user_count, room.capacity
    );
    if room.has_password {
        text.push('!');
    }
    text
}

/// Control code of the row title cell (`IDC_TEXT_SROOM_ROOMNAME`,
/// `0x13400021` in the Interaction census).
pub(crate) const ROOM_TITLE_CELL_CODE: u32 = 0x1340_0021;

/// Stage one room-row cell from its stored value.
///
/// Seam: this pure staging predicate and its row cursor are shell
/// bookkeeping. The exe's row binder `FUN_00495a80` (VA `0x495a80` /
/// file `0x95a80`, `ev_75f1cc7c1814bb1f48095882253c30238b7d00165142c6195a024b3fe0855837`)
/// resolves the control id, requires the control and its `+0x58`
/// child pointer, copies the stored value through `FUN_0042fc70`, and
/// sets frame `param + 1`; it has no cursor write. A missing control,
/// a closed session, or a missing value stages nothing and leaves the
/// shell cursor alone.
#[must_use]
pub(crate) fn room_row_cell_text<'a>(
    control_code: u32,
    staged_codes: &[u32],
    stored: Option<&'a str>,
    session_open: bool,
    row_index: u32,
    cursor: &mut u32,
) -> Option<&'a str> {
    if !session_open || !staged_codes.contains(&control_code) {
        return None;
    }
    let text = stored?;
    *cursor = row_index.saturating_add(1);
    Some(text)
}

/// Room panel buttons in `ControlList_Interface.txt` file order:
/// `EXBUTTON1,2,3` then `5,4,6` — the file lists 5 before 4, so file
/// order reads the left column top-to-bottom then the right column
/// top-to-bottom. Ordinals `0x1B..0x20` pair `.bnd` rects 26..31
/// (`(26,82)-(314,173)` through `(317,272)-(605,363)`), the verified
/// 2-column x 3-row grid (left `x=26`, right `x=317`; rows `y=82`,
/// `177`, `272`).
pub(crate) const ROOM_PANEL_IDS: [&str; 6] = [
    "IDC_BUTTON_SROOM_EXBUTTON1",
    "IDC_BUTTON_SROOM_EXBUTTON2",
    "IDC_BUTTON_SROOM_EXBUTTON3",
    "IDC_BUTTON_SROOM_EXBUTTON5",
    "IDC_BUTTON_SROOM_EXBUTTON4",
    "IDC_BUTTON_SROOM_EXBUTTON6",
];

/// Control ids of the staged room panels that host the row
/// template, in row order (the `SET` clone instances the painter may
/// show; clones past the listed rooms stay hidden).
#[must_use]
pub(crate) fn room_panel_instances(placements: &[ScenePlacement]) -> Vec<&str> {
    placements
        .iter()
        .filter(|placed| placed.role == PlacementRole::Single)
        .filter(|placed| ROOM_PANEL_IDS.contains(&placed.id.as_str()))
        .map(|placed| placed.id.as_str())
        .collect()
}

/// Native origins of the staged room panels in file order (the
/// panel path positions fields panel-relatively; each field rect
/// scales to the frame on paint. Skips panels the staged art does
/// not name; empty while no staged art names any panel).
pub(crate) fn room_panel_origins(placements: &[ScenePlacement]) -> Vec<(i32, i32)> {
    ROOM_PANEL_IDS
        .iter()
        .filter_map(|id| {
            placements
                .iter()
                .find(|placed| placed.id == *id)
                .map(|placed| (placed.rect.x, placed.rect.y))
        })
        .collect()
}

/// Whether staged art binds any room panel (the panel path owns
/// layout while one is bound; otherwise the legacy row bands do).
#[must_use]
pub(crate) fn has_room_panels(placements: &[ScenePlacement]) -> bool {
    ROOM_PANEL_IDS
        .iter()
        .any(|id| placements.iter().any(|placed| placed.id == *id))
}

/// File-order index of the room panel whose staged `.bnd` rect
/// contains native pixel (`x`, `y`) (`None` while no bound panel
/// covers the point — stale panels past the list never hit).
#[must_use]
pub(crate) fn room_panel_hit(placements: &[ScenePlacement], x: i32, y: i32) -> Option<usize> {
    ROOM_PANEL_IDS
        .iter()
        .position(|id| staged_rect_hit(placements, id, x, y))
}

/// Room rows plus highlight cursor (no background fill: shared by
/// the flat fallback and the art scene). `None` art (or art binding
/// no panel) takes the legacy quarter-frame bands; staged panels
/// take the pinned per-panel fields.
pub(crate) fn paint_room_rows(
    frame: &mut Frame<'_>,
    rooms: &[RoomListEntry],
    highlight: usize,
    art: Option<&SceneArt>,
) {
    paint_room_rows_with_hover(frame, rooms, highlight, art, None);
}

/// Same row paint with the staged panel under the pointer, if any.
pub(crate) fn paint_room_rows_with_hover(
    frame: &mut Frame<'_>,
    rooms: &[RoomListEntry],
    highlight: usize,
    art: Option<&SceneArt>,
    hovered_panel: Option<usize>,
) {
    match art {
        Some(art) => {
            let origins = room_panel_origins(&art.placements);
            if origins.is_empty() {
                paint_room_fallback_rows(frame, rooms, highlight);
            } else {
                paint_room_panel_rows(frame, rooms, highlight, art, &origins, hovered_panel);
            }
        }
        None => paint_room_fallback_rows(frame, rooms, highlight),
    }
}

/// Exe-measured room row field origins (native px, panel-relative;
/// rig 2026-11-09 `t2-room-stage.png`,
/// `~/scratch/geom-open-close/findings.md` §2): the number plate at
/// panel +(12,12), the title at +(64,+11), the seat count at
/// +(194,+10). Title/count splits of the old combined row string ride
/// these instead of the photo-era single anchor (+34/+1,
/// `/tmp/aa-room.png` — retired as a misread).
///
/// Digit pitch of the number plate (native px): the pinned on-screen
/// digits sit 11 px apart (38/49/60 on panel 0), the `ROOMNO` place
/// width (`State_Room.bnd` r45..47).
pub(crate) const ROOM_ROW_DIGIT_PITCH: i32 = 11;
/// Place weights of the three room-number digit slots in control
/// ordinal order (ones, tens, hundreds).
pub(crate) const ROOM_ROW_DIGIT_WEIGHTS: [u32; 3] = [1, 10, 100];
/// Staged room-number digit font (the `ROOMNO` places' shared body,
/// `IDC_IMAGE_SROOM_ROOMNO1/10/100`).
pub(crate) const ROOM_NUMBER_SPRITE: &str = "Room_Number.ojs";
/// Panel-relative origin of the number plate (native px): panel
/// origin +12/+12 (rig pin above). Hundreds, tens, ones run
/// left-to-right at the digit pitch.
pub(crate) const ROOM_ROW_NUMBER_ORIGIN: (i32, i32) = (12, 12);
/// Panel-relative origin of the title field (native px): panel
/// origin +64/+11 (rig pin above; the `ROOMNAME` rect sits at +66 —
/// the 2 px run-in is the GDI left margin).
pub(crate) const ROOM_ROW_TITLE_ORIGIN: (i32, i32) = (64, 11);
/// Panel-relative origin of the seat-count field (native px): panel
/// origin +194/+10 (rig pin above — the count rides the row, not
/// the `ROOM_USER` rect, which the capture shows as background).
pub(crate) const ROOM_ROW_COUNT_ORIGIN: (i32, i32) = (194, 10);
/// Scale for room TEXT fields: the same fixed 6x12 GDI cell as the
/// other single-line callers. The field rect places and clips it;
/// a long room name overflows instead of shrinking.
#[must_use]
pub(crate) fn room_text_scale(frame_scale: f32) -> f32 {
    super::cp949_cell_scale(frame_scale)
}

/// Paint one room row string into its field rect (native, usually
/// panel-relative): the field origin is the pinned row offset and
/// the ink is one fixed GDI cell, not a rect-height fit. Bare ink,
/// no scrim.
pub(crate) fn paint_room_text_into_rect(
    frame: &mut Frame<'_>,
    native_rect: Rect,
    text: &str,
    ink: [u8; 4],
) {
    if frame.w == 0 || frame.h == 0 || native_rect.w == 0 || native_rect.h == 0 || text.is_empty() {
        return;
    }
    let rect = scale_rect_to_frame(&native_rect, frame.w, frame.h);
    if rect.w == 0 || rect.h == 0 {
        return;
    }
    let scale = room_text_scale(super::text_frame_scale(frame));
    if scale <= 0.0 {
        return;
    }
    let mut image = o2jam_text::Image::blank(rect.w, rect.h);
    o2jam_text::draw_text(
        &mut image,
        o2jam_text::system_font(),
        0,
        0,
        text,
        ink,
        scale,
    );
    composite_text_image(frame, &rect, &image);
}

/// Native rect of one staged template control (`None` while the
/// staged art names no such control — the row field then stays
/// unpainted, like the exe's untouched icons).
#[must_use]
pub(crate) fn staged_field_rect(placements: &[ScenePlacement], id: &str) -> Option<Rect> {
    placements
        .iter()
        .find(|placed| placed.id == id)
        .map(|placed| placed.rect)
}

/// Room number through the staged digit font: the row template's
/// number places are `SET 0x11` clones under the row panel, ordered by
/// control ordinal (ones, tens, hundreds — the authoring order
/// `ROOMNO1 0x1350002E`, `ROOMNO10 0x1350002F`, `ROOMNO100 0x13500030`),
/// each place painting the frame of its digit at its own clone rect.
/// GDI number text (sized to the title band) while no clone stages.
pub(crate) fn paint_room_row_number(
    frame: &mut Frame<'_>,
    art: &SceneArt,
    room: &RoomListEntry,
    panel_id: &str,
) {
    let value = u32::try_from(room.number.max(0)).unwrap_or(0);
    let mut places: Vec<&ScenePlacement> = art
        .placements
        .iter()
        .filter(|placed| placed.role == PlacementRole::Clone)
        .filter(|placed| placed.id == panel_id)
        .filter(|placed| placed.sprite.as_deref() == Some(ROOM_NUMBER_SPRITE))
        .collect();
    places.sort_by_key(|placed| placed.code & 0xFFF);
    if places.is_empty() {
        let Some(panel) = room_panel_origin(&art.placements, panel_id) else {
            return;
        };
        let band =
            staged_field_rect(&art.placements, ROOM_DETAIL_TITLE_ID).map_or(0, |rect| rect.h);
        paint_room_text_into_rect(
            frame,
            Rect {
                x: panel.0 + ROOM_ROW_NUMBER_ORIGIN.0,
                y: panel.1 + ROOM_ROW_NUMBER_ORIGIN.1,
                w: (u32::try_from(ROOM_ROW_DIGIT_PITCH).unwrap_or(0)).saturating_mul(3),
                h: band,
            },
            &value.to_string(),
            caption_ink(art_title_ink()),
        );
        return;
    }
    for (rank, place) in places.iter().enumerate() {
        let Some(weight) = ROOM_ROW_DIGIT_WEIGHTS.get(rank).copied() else {
            break;
        };
        let digit = (value / weight) % 10;
        paint_clone_digit(frame, &art.figures, place, digit);
    }
}

/// One clone body painted at its rect with the layer index `frame`
/// (digit frames are stored in digit order: layer *n* is glyph *n*,
/// `Room_Number.ojs` decodes ten 11x13 digit layers).
pub(crate) fn paint_clone_digit(
    frame: &mut Frame<'_>,
    figures: &HashMap<String, AvatarFigure>,
    place: &ScenePlacement,
    digit: u32,
) {
    let Some(sprite) = place.sprite.as_deref() else {
        return;
    };
    let Some(layer) = figures
        .get(sprite)
        .and_then(|figure| figure.layer(usize::try_from(digit).unwrap_or(usize::MAX)))
    else {
        return;
    };
    let dest = scale_rect_to_frame(&place.rect, frame.w, frame.h);
    blit_rgb555(
        frame,
        &layer.image.view(),
        dest.x + layer.dx,
        dest.y + layer.dy,
        Some(layer.colorkey),
    );
}

/// Code-mounted mouse-over outline (`Room_MOver.ojs`, 292x95 body).
/// The exe paints it over the hovered row template; the table names no
/// control for it, so the figure is hand-staged like the channel select
/// bar (`docs/hover.md` negative pin for the empty-list arm, live
/// positive pin in issue #368).
pub const ROOM_HOVER_SPRITE: &str = "Room_MOver.ojs";

/// Native origin of one staged room panel (`None` when the staged art
/// binds no such panel).
pub(crate) fn room_panel_origin(
    placements: &[ScenePlacement],
    panel_id: &str,
) -> Option<(i32, i32)> {
    placements
        .iter()
        .find(|placed| placed.id == panel_id)
        .map(|placed| (placed.rect.x, placed.rect.y))
}

/// Code-mounted mouse-over outline over one staged panel. The body
/// is two pixels larger than the `.bnd` panel on each side, so its
/// origin is the centered difference between the placed rect and the
/// decoded layer — geometry comes from the staged art, never a
/// painter literal. The outline paints last, above panel art and row
/// ink (live #368 pair: detail ink stays on the highlighted panel).
pub(crate) fn paint_room_panel_hover_outline(
    frame: &mut Frame<'_>,
    art: &SceneArt,
    panels: &[&str],
    hovered_panel: Option<usize>,
) {
    let Some(index) = hovered_panel else {
        return;
    };
    let Some(panel_id) = panels.get(index).copied() else {
        return;
    };
    let Some(placed) = art.placements.iter().find(|placed| placed.id == panel_id) else {
        return;
    };
    let Some(figure) = art
        .figures
        .get(ROOM_HOVER_SPRITE)
        .filter(|figure| !figure.is_empty())
    else {
        return;
    };
    let Some(layer) = figure.layer(0) else {
        return;
    };
    let (Ok(rect_w), Ok(rect_h), Ok(layer_w), Ok(layer_h)) = (
        i32::try_from(placed.rect.w),
        i32::try_from(placed.rect.h),
        i32::try_from(layer.image.w),
        i32::try_from(layer.image.h),
    ) else {
        return;
    };
    let origin_x = placed
        .rect
        .x
        .saturating_add(rect_w.saturating_sub(layer_w) / 2);
    let origin_y = placed
        .rect
        .y
        .saturating_add(rect_h.saturating_sub(layer_h) / 2);
    let (dx, dy) = anchor_in_frame(origin_x, origin_y, frame.w, frame.h);
    blit_rgb555(
        frame,
        &layer.image.view(),
        dx + layer.dx,
        dy + layer.dy,
        Some(layer.colorkey),
    );
}

/// Room rows at their staged `.bnd` panel origins, one live room per
/// panel: the number at its pinned plate origin, the title and the
/// seat count at theirs, each sized to its template rect — the live
/// splits (`findings.md` §2) replace the old combined string. Bare
/// on the panel art (no scrim: the panels carry their own chrome).
/// Rooms past the staged panels stay off-page (the Left/Right pager
/// is untraced); the highlight cursor rides the selected panel, while
/// the mouse-over outline rides the hovered panel.
pub(crate) fn paint_room_panel_rows(
    frame: &mut Frame<'_>,
    rooms: &[RoomListEntry],
    highlight: usize,
    art: &SceneArt,
    origins: &[(i32, i32)],
    hovered_panel: Option<usize>,
) {
    let ink = caption_ink(art_title_ink());
    let panels = room_panel_instances(&art.placements);
    let mut staged_codes: Vec<u32> = art.placements.iter().map(|placed| placed.code).collect();
    // The row title cell pairs to the ROOMNAME rect by control code;
    // art that stages that rect stages the cell even when its code is
    // not carried as a separate placement.
    let title_cell_code = art
        .placements
        .iter()
        .find(|placed| placed.id == ROOM_DETAIL_TITLE_ID)
        .map_or(ROOM_TITLE_CELL_CODE, |placed| placed.code);
    staged_codes.push(title_cell_code);
    let mut cell_cursor = 0u32;
    for (index, room) in rooms.iter().enumerate() {
        let Some((panel_x, panel_y)) = origins.get(index).copied() else {
            break;
        };
        let Some(panel_id) = panels.get(index).copied() else {
            break;
        };
        paint_room_row_number(frame, art, room, panel_id);
        let row_index = u32::try_from(index).unwrap_or(u32::MAX);
        let title_cell = room_row_cell_text(
            title_cell_code,
            &staged_codes,
            Some(&room.title),
            true,
            row_index,
            &mut cell_cursor,
        );
        if let (Some(title), Some(field)) = (
            title_cell,
            staged_field_rect(&art.placements, ROOM_DETAIL_TITLE_ID),
        ) {
            paint_room_text_into_rect(
                frame,
                Rect {
                    x: panel_x + ROOM_ROW_TITLE_ORIGIN.0,
                    y: panel_y + ROOM_ROW_TITLE_ORIGIN.1,
                    w: field.w,
                    h: field.h,
                },
                title,
                ink,
            );
        }
        if let Some(count) = staged_field_rect(&art.placements, ROOM_DETAIL_USERS_ID) {
            paint_room_text_into_rect(
                frame,
                Rect {
                    x: panel_x + ROOM_ROW_COUNT_ORIGIN.0,
                    y: panel_y + ROOM_ROW_COUNT_ORIGIN.1,
                    w: count.w,
                    h: count.h,
                },
                &room_capacity_label(room),
                ink,
            );
        }
        if index == highlight {
            let cursor = anchor_in_frame(
                panel_x + ROOM_ROW_NUMBER_ORIGIN.0,
                panel_y + ROOM_ROW_NUMBER_ORIGIN.1,
                frame.w,
                frame.h,
            );
            paint_cursor(frame, cursor.0, cursor.1);
        }
    }
    // The outline follows the hovered staged panel, not the title-cell
    // cursor: gating it on `cell_cursor` blanked the shot outline
    // (regression from 27a72e55, caught by the fixed land-lane tests).
    let _ = cell_cursor;
    paint_room_panel_hover_outline(frame, art, &panels, hovered_panel);
}

/// Room rows at the legacy quarter-frame anchor (flat fallback and
/// art-less staged scenes only; the staged path above owns layout
/// while panels are bound).
pub(crate) fn paint_room_fallback_rows(
    frame: &mut Frame<'_>,
    rooms: &[RoomListEntry],
    highlight: usize,
) {
    paint_list_scrim(frame, rooms.len());
    let w = frame.w as i32;
    let h = frame.h as i32;
    let text_x = w / 4;
    for (index, room) in rooms.iter().enumerate() {
        let row = index_as_row(index, h);
        draw_text(
            frame,
            text_x,
            row,
            &room_row_text(room),
            pack_xrgb(0xFF, 0xFF, 0xFF),
        );
        if index == highlight {
            paint_cursor(frame, text_x, row);
        }
    }
}

/// Title anchor of the highlighted-room panel (`SET 0x11` row
/// template in `STATE_ROOM`).
pub(crate) const ROOM_DETAIL_TITLE_ID: &str = "IDC_TEXT_SROOM_ROOMNAME";
/// Seat-count anchor (`ROOM_USER`).
pub(crate) const ROOM_DETAIL_USERS_ID: &str = "IDC_TEXT_SROOM_ROOM_USER";
/// Selected-song anchor (child 2; `FUN_00525240` writes the catalog
/// title, the random-room caption, or the unregistered notice here).
pub(crate) const ROOM_DETAIL_MUSIC_ID: &str = "IDC_TEXT_SROOM_MUSICTITLE";
/// Second music-title slot (child 3; cleared by every row fill on the
/// common arm and used only when `FUN_00526b10` finds the song in the
/// id vector at `0x7795d0..0x7795d8`).
pub(crate) const ROOM_DETAIL_DIFFICULTY_ID: &str = "IDC_TEXT_SROOM_MUSICTITLE2";
/// Scroll-speed icon anchor (`Room_Speed.ojs`, child 6).
pub(crate) const ROOM_DETAIL_SPEED_ID: &str = "IDC_IMAGE_SROOM_SPEED";
/// Key-mode icon anchor (`Room_Mode.ojs`, child 7).
pub(crate) const ROOM_DETAIL_MODE_ID: &str = "IDC_IMAGE_SROOM_MODE";
/// Song-level icon anchor (`Room_Om.ojs`, child 8).
pub(crate) const ROOM_DETAIL_KEY_ID: &str = "IDC_IMAGE_SROOM_OM";
/// Level-gate text anchor (child 10; the row fill never writes it).
pub(crate) const ROOM_DETAIL_LEVEL_ID: &str = "IDC_TEXT_SROOM_LEVEL_RANGE";
/// Lock-icon anchor (`Room_Password.ojs`, child 11).
pub(crate) const ROOM_DETAIL_LOCK_ID: &str = "IDC_IMAGE_SROOM_PASSWORD";

/// Detail lines per panel: title plus the eight entry fields.
pub(crate) const ROOM_DETAIL_LINES: usize = 9;

/// Unregistered-song notice written into `IDC_TEXT_SROOM_MUSICTITLE`
/// on a catalog miss (CP949 bytes at VA `0x64c618`, fresh read
/// `ev_81af92631dc5fbc79ba8ae58fbcbab1927c9574e95b8062c868336e0c1292bb5`).
const ROOM_MUSIC_MISSING: &str = "[정보]등록하지 않은 곡입니다.";

/// Random-room caption written into `IDC_TEXT_SROOM_MUSICTITLE` on a
/// catalog hit while the song word's high nibble stands (VA `0x64c638`,
/// push sites `0x525b0f`/`0x525e68`/`0x526259`, same read).
const ROOM_RANDOM_TITLE: &str = "<< Random Room >>";

/// CP949 byte length of `text`: ASCII is one byte, everything else in
/// the shipped titles is a two-byte code.
fn cp949_title_bytes(text: &str) -> usize {
    text.chars()
        .map(|character| usize::from(!character.is_ascii()) + 1)
        .sum()
}

/// Truncate one music title the way the common row-fill arm does
/// (`FUN_00525240` file `0x125240`: lengths below 24 bytes go whole,
/// else the first 20 bytes plus `..`). The branch-B flag arm uses `...`
/// (`0x52607a`, string VA `0x649d58`); the new-list gate is
/// `FUN_00526b10` at `0x5262a1`.
fn truncate_music_title(title: &str) -> String {
    if cp949_title_bytes(title) < 0x18 {
        return title.to_owned();
    }
    let mut kept = String::new();
    let mut used = 0usize;
    for character in title.chars() {
        let width = usize::from(!character.is_ascii()) + 1;
        if used + width > 0x14 {
            break;
        }
        used += width;
        kept.push(character);
    }
    kept.push_str("..");
    kept
}

/// Catalog-miss caption used by the Waiting song label (the song table
/// lives server-side outside the room row's catalog).
#[must_use]
pub(crate) fn room_music_label(music_id: u16) -> String {
    format!("M{music_id}")
}

/// Song-title text for `IDC_TEXT_SROOM_MUSICTITLE` (child 2) from the
/// exe row fill `FUN_00525240` (file `0x125240`, fresh read
/// `ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`).
/// The catalog lookup runs first: `None` is a lookup miss and writes the
/// unregistered notice (VA `0x64c618`, miss arm before any high-nibble
/// test, even on a random-flag word). `Some(title)` is a lookup hit: a
/// high nibble on the song word writes `<< Random Room >>` (VA `0x64c638`),
/// else the record title byte `+0x6c` is truncated on the common arm; an
/// empty hit title stays empty (bytes
/// `ev_81af92631dc5fbc79ba8ae58fbcbab1927c9574e95b8062c868336e0c1292bb5`).
#[must_use]
pub(crate) fn room_music_title(song_word: u32, catalog_title: Option<&str>) -> String {
    match catalog_title {
        None => ROOM_MUSIC_MISSING.to_owned(),
        Some(title) => {
            if song_word & !ROOM_SONG_WORD_MASK != 0 {
                ROOM_RANDOM_TITLE.to_owned()
            } else {
                truncate_music_title(title)
            }
        }
    }
}

/// Seat label `"(seated/capacity)"` from the row fill `FUN_00525240`
/// (file `0x125240`): `sprintf("(%d/%d)", row[+0x91], row[+0x90])`,
/// format string VA `0x64c64c` (xref `0x12552f`,
/// `ev_8025e3b3fe702aa6e27ce2c37ccac4bae63922badbb50d751f4efc0b2f764791`;
/// batch `ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`).
#[must_use]
pub(crate) fn room_capacity_label(room: &RoomListEntry) -> String {
    format!("({}/{})", room.user_count, room.capacity)
}

/// Ordered detail entries for one room: (`State_Room.bnd` control id,
/// text). Only child 0 (room name), child 1 (seat count), and child 2
/// (song title) carry text; the icon children and the unused child 10
/// level-range well stay empty (`FUN_00525240`, fresh
/// `ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`).
#[must_use]
pub(crate) fn room_detail_entries(
    room: &RoomListEntry,
) -> [(&'static str, String); ROOM_DETAIL_LINES] {
    room_detail_entries_for(room, u32::from(room.music_id), None)
}

/// Detail entries for a bound room with the live song word (high nibble
/// included) and the staged catalog title, when one names the song.
#[must_use]
pub(crate) fn room_detail_entries_for(
    room: &RoomListEntry,
    song_word: u32,
    catalog_title: Option<&str>,
) -> [(&'static str, String); ROOM_DETAIL_LINES] {
    [
        (ROOM_DETAIL_TITLE_ID, room.title.clone()),
        (ROOM_DETAIL_USERS_ID, room_capacity_label(room)),
        (
            ROOM_DETAIL_MUSIC_ID,
            room_music_title(song_word, catalog_title),
        ),
        (ROOM_DETAIL_DIFFICULTY_ID, String::new()),
        (ROOM_DETAIL_KEY_ID, String::new()),
        (ROOM_DETAIL_MODE_ID, String::new()),
        (ROOM_DETAIL_SPEED_ID, String::new()),
        (ROOM_DETAIL_LEVEL_ID, String::new()),
        (ROOM_DETAIL_LOCK_ID, String::new()),
    ]
}

/// Fallback origin of detail line `slot` without staged art: stacked
/// rows under the list so the list plus cursor keep their room.
pub(crate) fn room_detail_fallback_origin(
    slot: usize,
    row_count: usize,
    frame: &Frame<'_>,
) -> (i32, i32) {
    let rows = i32::try_from(row_count).unwrap_or(i32::MAX);
    let slot_offset = i32::try_from(slot).unwrap_or(i32::MAX);
    (
        frame.w as i32 / 4,
        frame.h as i32 / 4 + rows * CHANNEL_ROW_H + 4 + slot_offset * CHANNEL_ROW_H,
    )
}

/// One detail line: dark scrim plus ink (shared by the flat fallback
/// and the art scene).
pub(crate) fn paint_room_detail_line(frame: &mut Frame<'_>, x: i32, y: i32, text: &str, ink: u32) {
    let text_w = text_width(text) as i32;
    fill_rect(
        frame,
        &Rect {
            x: x - 4,
            y: y - 2,
            w: (text_w + 8).max(0) as u32,
            h: 9,
        },
        scrim_color(),
    );
    draw_text(frame, x, y, text, ink);
}

/// Padlock body of the row template (`IDC_IMAGE_SROOM_PASSWORD`,
/// `0x1350002C`): the real sprite has one 15x16 image, so frame 1
/// paints the padlock and flag 0 leaves the site untouched (exe row
/// fill `0x126872`–`0x12687d`, docs/room-enums.md).
pub const ROOM_PASSWORD_SPRITE: &str = "Room_Password.ojs";

/// Whether a staged password clone belongs to a locked live row. The
/// one-image body must not paint for flag 0; an unowned placement is
/// chrome and keeps its normal paint.
fn password_clone_is_locked(
    placed: &ScenePlacement,
    panels: &[&str],
    rooms: &[RoomListEntry],
) -> bool {
    if placed.role != PlacementRole::Clone || placed.sprite.as_deref() != Some(ROOM_PASSWORD_SPRITE)
    {
        return true;
    }
    let Some(index) = panels.iter().position(|panel| *panel == placed.id) else {
        return true;
    };
    rooms.get(index).is_some_and(|room| room.has_password)
}

/// Lobby row-state icon body (`SET 0x11` row template, child 12):
/// frame = the raw state byte (icon site `0x1268ae`), so frames 0/1/2
/// drive its images (docs/room-enums.md).
pub const ROOM_STATE_SPRITE: &str = "Room_State.ojs";
/// Lobby key-mode icon body (child 7): frame 1 = 3-key, frame 2 =
/// 7-key — the key-mode mark, not the battle mark (icon sites
/// `0x1267ad`–`0x1267e2`).
pub const ROOM_MODE_SPRITE: &str = "Room_Mode.ojs";
/// Lobby option-mode icon body (child 8): frames 1–4 depict 1–4
/// pudding mascots, banded by the selected song's level word (band
/// mapper `0x126cb0`).
pub const ROOM_OM_SPRITE: &str = "Room_Om.ojs";
/// Music floor a room row must pass to run the per-row fill (row
/// `+0x88` vs `0x64`, file `0x1251da`); below it the room shows the
/// no-song display state.
pub const ROOM_MUSIC_FLOOR: u16 = 0x64;

/// `Room_State.ojs` frame for one room: the state byte unmodified
/// (icon site `0x1268ae`, docs/room-enums.md).
#[must_use]
pub(crate) fn room_state_icon_frame(state_code: u8) -> u8 {
    state_code
}

/// `Room_Mode.ojs` frame for one room: key mode 0 → frame 1, 2 →
/// frame 2, anything else untouched (`None` — the exe leaves the
/// icon alone; icon sites `0x1267ad`–`0x1267e2`).
#[must_use]
pub(crate) fn room_key_icon_frame(key_mode: u8) -> Option<u8> {
    match KeyMode::from_u8(key_mode) {
        Ok(KeyMode::ThreeKeys) => Some(1),
        Ok(KeyMode::SevenKeys) => Some(2),
        _ => None,
    }
}

/// `Room_Om.ojs` frame for one room: the catalog-miss branch of
/// `FUN_00525240` (file `0x125240`, branch `0x526657`–`0x5266c2`, call
/// at `0x5266b9`) pushes constant level 1 into `FUN_00526cb0`, and the
/// mapper maps 0–4 to frame 1 (`ev_7e6fbdadd7362be903601ede9bdcea430f39815054b26735e22be26f96bc4801`,
/// `ev_fc46fc6b5da1b7d57b584e369bcdac19fc9460b7a3b48d3584cb2044a39f893f`,
/// `ev_6b6312975fd5ef9f06ad156623d20fd87d3ae7cef46db5897cfc0282b18f9868`).
/// The shell stages no song table (it lives server-side), so every
/// unknown-level row paints that exe catalog-miss frame 1. A known
/// level maps through the band mapper ([`om_icon_frame`], bands
/// 0–4/5–8/9–12/13+ → frames 1–4).
#[must_use]
pub(crate) fn room_om_icon_frame(_music_id: u16, level: Option<u16>) -> Option<u8> {
    Some(level.map_or(1, om_icon_frame))
}

/// Image index the exe sprite setter paints for frame value `frame`.
/// The setter `FUN_0042f870` (VA `0x42f870`, `ev_16b868e6c4eb4116d255204ff25e623084e9dc0d050cd67a6e792814dd4732c9`)
/// stores the frame, clamps it to the stored count at `+0x148`, and
/// passes `frame - 1` to the image index; the draw guard `FUN_0042f040`
/// (`ev_ff22d71df6560d8f90eaeb23b9f39fd248f30676f16ca5228a31d8a574705632`)
/// skips frame 0 (`+0x164 == 0`), so frame 0 paints nothing. Frame
/// `n >= 1` paints image `n - 1`, clamped to the last layer. `None`
/// for frame 0 or an empty body.
#[must_use]
pub(crate) fn icon_frame_layer(frame: u8, layers: usize) -> Option<usize> {
    if frame == 0 || layers == 0 {
        return None;
    }
    Some(usize::from(frame - 1).min(layers - 1))
}

/// Paint one frame of a staged row-template icon under one panel
/// instance: the `SET` clone owned by `panel_id` supplies the rect
/// (parent origin already added by staging), and the selected frame
/// blits 1:1 at that rect plus its record anchor (clones keep
/// template-local anchors, see [`PlacementRole::Clone`]). A missing
/// clone, figure, frame, or layer paints nothing — the exe leaves an
/// untouched icon exactly so.
pub(crate) fn paint_icon_frame(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
    sprite: &str,
    icon_frame: Option<u8>,
    panel_id: &str,
) {
    let Some(icon_frame) = icon_frame else {
        return;
    };
    let Some(placed) = placements.iter().find(|placed| {
        placed.id == panel_id
            && placed.role == PlacementRole::Clone
            && placed.sprite.as_deref() == Some(sprite)
    }) else {
        return;
    };
    let Some(figure) = figures.get(sprite) else {
        return;
    };
    let Some(layer_index) = icon_frame_layer(icon_frame, figure.len()) else {
        return;
    };
    let Some(layer) = figure.layer(layer_index) else {
        return;
    };
    let dest = scale_rect_to_frame(&placed.rect, frame.w, frame.h);
    blit_rgb555(
        frame,
        &layer.image.view(),
        dest.x + layer.dx,
        dest.y + layer.dy,
        Some(layer.colorkey),
    );
}

/// Row icons of every populated room: state, key mode, and Om
/// pudding count, painted from that row's wire fields into the
/// `SET 0x11` clone staged under its panel (`Room_State.ojs`
/// `(203,63)`, `Room_Mode.ojs` `(9,62)`, `Room_Om.ojs` `(56,62)` —
/// panel `(26,82)` + rect in the 7.55 room capture,
/// `/home/arnim/scratch/ac-room.png`). Panels past the list keep
/// their bare plate: the exe clones the template only for populated
/// rows. Missing art paints nothing; the detail text draws on top.
pub(crate) fn paint_room_row_icons(frame: &mut Frame<'_>, art: &SceneArt, rooms: &[RoomListEntry]) {
    let panel_ids = room_panel_instances(&art.placements);
    for (index, room) in rooms.iter().enumerate() {
        let Some(panel_id) = panel_ids.get(index) else {
            break;
        };
        paint_icon_frame(
            frame,
            &art.placements,
            &art.figures,
            ROOM_STATE_SPRITE,
            Some(room_state_icon_frame(room.state_code)),
            panel_id,
        );
        paint_icon_frame(
            frame,
            &art.placements,
            &art.figures,
            ROOM_MODE_SPRITE,
            room_key_icon_frame(room.key_mode),
            panel_id,
        );
        paint_icon_frame(
            frame,
            &art.placements,
            &art.figures,
            ROOM_OM_SPRITE,
            room_om_icon_frame(room.music_id, None),
            panel_id,
        );
    }
}

/// Icon body behind one icon-rect detail control (`None` for the
/// text-only fields). The row fill writes no text into these controls,
/// so a staged figure owns the rect and an unstaged one stays bare.
pub(crate) fn room_icon_sprite_for_detail(id: &str) -> Option<&'static str> {
    if id == ROOM_DETAIL_SPEED_ID {
        Some("Room_Speed.ojs")
    } else if id == ROOM_DETAIL_MODE_ID {
        Some(ROOM_MODE_SPRITE)
    } else if id == ROOM_DETAIL_KEY_ID {
        Some(ROOM_OM_SPRITE)
    } else if id == ROOM_DETAIL_LOCK_ID {
        Some(ROOM_PASSWORD_SPRITE)
    } else {
        None
    }
}

/// Details of the highlighted room: song, difficulty, key mode,
/// game mode, speed, level gate, lock — the template fields the row
/// string does not carry (number, title, and seat count ride the
/// pinned row fields instead; the count's `ROOM_USER` rect paints
/// background in the live capture). Staged details paint at the
/// highlighted panel's origin plus their `State_Room.bnd` rects, sized
/// to the rects at real sizes (the TEXT rects are 16-20 px tall; the
/// icon-rect labels ride the same fit); icon-rect labels stand down
/// while their icon figure stages (the icon pass owns the rect).
/// Without staged art the stacked fallback lines keep the list
/// readable. Nothing paints without a room, or without a staged
/// panel under the highlight.
pub(crate) fn paint_room_details(
    frame: &mut Frame<'_>,
    rooms: &[RoomListEntry],
    highlight: usize,
    art: Option<&SceneArt>,
) {
    let Some(room) = rooms.get(highlight) else {
        return;
    };
    let Some(art) = art else {
        for (slot, (_, text)) in room_detail_entries(room).iter().enumerate() {
            if text.is_empty() {
                continue;
            }
            let (x, y) = room_detail_fallback_origin(slot, rooms.len(), frame);
            paint_room_detail_line(frame, x, y, text, art_title_ink());
        }
        return;
    };
    let placements = &art.placements;
    let Some((panel_x, panel_y)) = room_panel_origins(placements).get(highlight).copied() else {
        return;
    };
    for (id, text) in room_detail_entries(room).iter() {
        // Number, title, and seat count ride the pinned row fields
        // instead of the template rects (the count's `ROOM_USER` rect
        // paints background in the live capture).
        if text.is_empty() || *id == ROOM_DETAIL_TITLE_ID || *id == ROOM_DETAIL_USERS_ID {
            continue;
        }
        // A staged icon figure owns its rect; no text label is painted
        // over an icon-rect control (`FUN_00525240` writes frames only).
        if room_icon_sprite_for_detail(id).is_some_and(|sprite| art.figures.contains_key(sprite)) {
            continue;
        }
        let Some(placement) = placements.iter().find(|entry| entry.id == *id) else {
            continue;
        };
        paint_room_text_into_rect(
            frame,
            Rect {
                x: placement.rect.x + panel_x,
                y: placement.rect.y + panel_y,
                w: placement.rect.w,
                h: placement.rect.h,
            },
            text,
            caption_ink(art_title_ink()),
        );
    }
}

/// Room top-band chrome the 7.55 client never shows (`ticket #169`):
/// `MYCAPSULE`/`EVENT`/`MYBAND` stage faithfully (the #135 census
/// pins every top-band rect) but the room-setup path clears each
/// control's draw-path words, so the identical rects never collide on
/// screen. Pinned: the three codes occur exactly once each in
/// `AngelO2Jam.exe` (file `0x8ee00`/`0x8ee27`/`0x8ee4e`, the three
/// pushes of the room-setup tail at files `0x8edff`/`0x8ee26`/`0x8ee4d`),
/// each followed by a `GetByCode 0x48bcf0` lookup (`ev_2398edc5…`) and
/// zeroing writes through the attribute setters `0x409bd0`/`0x409bf0`
/// (control words `+0x20`/`+0x24`, read by the control draw path —
/// `ev_890684f1…`); both arms of the enclosing conditional (file
/// `0x8ec9e`) converge on that tail, so the clear is unconditional,
/// and no other code in the binary names these controls (full-image
/// LE32 sweep: one hit per code, the pushes above). The reference
/// room capture (`~/scratch/ac-room.png`) shows none of the three.
/// Residual OPEN: cached-pointer writes cannot be excluded by a static
/// sweep — next step a stopped-state read of the three controls'
/// `+0x20`/`+0x24` words in a live room (the #113 method).
/// Staging stays frozen: this gates paint and dispatch only.
pub(crate) const ROOM_BUNDLED_CHROME_CODES: [u32; 3] = [0x1320_0038, 0x1320_0039, 0x1320_003A];

/// True while the staged room control `code` may paint and answer
/// input: everything stages, but the exe-hidden bundled chrome (see
/// [`ROOM_BUNDLED_CHROME_CODES`]) never reaches the screen.
pub(crate) fn room_chrome_visible(code: u32) -> bool {
    !ROOM_BUNDLED_CHROME_CODES.contains(&code)
}

/// Paint the online room list with a highlight cursor.
pub(crate) fn paint_room_list(frame: &mut Frame<'_>, rooms: &[RoomListEntry], highlight: usize) {
    fill_background(frame, Screen::Room);
    paint_title(frame, "ROOM");
    paint_room_rows(frame, rooms, highlight, None);
    paint_room_details(frame, rooms, highlight, None);
}

/// Paint staged lobby art with the live room list and cursor on top.
///
/// `hovered_code` is the staged chrome control under the pointer, if
/// any: the exe repaints that control at full body frame 0 while the
/// pointer sits on it (`docs/hover.md`). Row panels stay static — they
/// are not chrome controls, so the pointer over a panel repaints
/// nothing (negative evidence: 0 changed px on all six panels,
/// `Room_MOver.ojs` unmatched in either state).
pub fn paint_room_scene(
    frame: &mut Frame<'_>,
    rooms: &[RoomListEntry],
    highlight: usize,
    art: &SceneArt,
    hovered_code: Option<u32>,
) {
    paint_room_scene_with_hover(frame, rooms, highlight, art, hovered_code, None);
}

/// Same staged scene, with the room panel under the pointer named so
/// the code-mounted mouse-over art can follow it.
pub fn paint_room_scene_with_hover(
    frame: &mut Frame<'_>,
    rooms: &[RoomListEntry],
    highlight: usize,
    art: &SceneArt,
    hovered_code: Option<u32>,
    hovered_panel: Option<usize>,
) {
    paint_room_scene_with_selection(
        frame,
        rooms,
        highlight,
        art,
        RoomHover {
            code: hovered_code,
            panel: hovered_panel,
        },
        RoomTabSelection::default(),
        None,
        false,
        &|_| false,
    );
}

/// Same staged room board, with the selected mode tab pinned at body
/// frame 1 and the other two at frame 0. The exe's click arm marks the
/// pressed tab through `FUN_0048c810` and resets the others (REA
/// `ev_e9f783fce3671c057d37820439860dbf27036d606c2c75100eee35d4c61e0b23`);
/// `docs/hover.md` measures frame 1 on the active tab. Thus a mode
/// switch moves the frame with the selection (#290). `None` keeps the
/// older all-layers stack for callers that pin no tab.
///
/// `active_chat_tab_code` is the one of the four chat tabs (`0x1320100e`
/// upward) whose selected word the press arm set: the exe mounts that
/// tab's body and leaves its three siblings on the sheet-baked rest, so
/// the choice moves with the whisper mount.
/// Staged mode-filter tab codes, paired by `(code & 0xFFF) - 1` with
/// the `State_Room.bnd` entries (owner rule `0c6c3`).
pub(crate) const ROOM_MODE_TAB_CODES: [u32; 3] = [0x1320_1003, 0x1320_1004, 0x1320_1005];

/// One mode tab's frame: 1 when active, 0 when a sibling, `None` when
/// no selection was staged. The frame choice comes from the exe's
/// click arm (REA `ev_e9f783fce3671c057d37820439860dbf27036d606c2c75100eee35d4c61e0b23`).
fn selected_mode_tab_frame(active_tab_code: Option<u32>, placed: &ScenePlacement) -> Option<usize> {
    let active = active_tab_code?;
    (ROOM_MODE_TAB_CODES.contains(&placed.code) && placed.role == PlacementRole::Single)
        .then(|| usize::from(active == placed.code))
}

/// Control-code family of the Room chrome buttons (mode tabs, top
/// strip, chat tabs, pager, BACK/CREATE/QUICKJOIN, messenger). The
/// state machine at file `0xf6a30`/`FUN_004f6a30` switches on the
/// per-control state word's high nibble: the `0x6000` arm arms an
/// animation and passes zero as the body-mount argument, so an
/// inactive chrome body is never mounted. Its rest ink is the
/// `State_Room.ojs` sheet itself: a record-vs-frame comparison of the
/// pinned 7.55 frame matches the sheet within one level per channel
/// on all eighteen measured chrome rects (`docs/hover.md`), while the
/// full-colour body differs by 30-78 levels. The active tab keeps its
/// mounted frame 1; hover mounts frame 0 through `paint_room_hover`.
/// Evidence: `ev_bae8a9ea1d52c33e4cf784bdfb8684669c7e3b5fb21c020675b825995a5d0f35`
/// (state dispatchers), 7.55 sha256 `83a04541…72c823b`.
pub(crate) const ROOM_CHROME_CODE_PREFIX: u32 = 0x1320_0000;

/// The chat tab the exe lights at room entry: `FUN_0048e990` calls the
/// one-code writer `FUN_0048c890(0x1320100e, 1)` on the tab helper
/// (VA `0x48e990`/`0x48c890`, file `0x8e990`/`0x88c90`,
/// ev `ev_5556883844027b268c0b18f1b5ef428052cd89e4b28d2be5b693d5a2c2a0bf2c`),
/// so `ALL` is the only tab mounted at rest (`docs/hover.md`).
///
/// One of the four consecutive tabs from this code carries the selected
/// word at any time: the press arm `FUN_0048fb40` (file `0x8fb40`) runs
/// the four-wide helper `FUN_0048c810` (file `0x88c10`), which sets the
/// chosen code's word to one and clears the other three
/// (ev `ev_18d3c12884c29eb17d5a5e5decc1f725e0870648521e684772719cfe2e1e03e6`).
pub(crate) const ROOM_ACTIVE_CHAT_TAB_CODE: u32 = 0x1320_100E;

/// Which tab of each radio group the Room board shows selected.
///
/// The mode group is `0x13201003`..`0x13201005` and the chat group is
/// `0x1320100e`..`0x13201011`; the exe mounts exactly one frame-1 body
/// per group (`FUN_0048c810`, file `0x88c10`), and room entry lights the
/// first code of each (`FUN_0048e990`, file `0x8e990`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomTabSelection {
    /// Selected mode-filter tab code; `None` keeps the older
    /// all-layers stack for callers that pin no tab.
    pub mode: Option<u32>,
    /// Selected chat tab code, one of the four from `0x1320100e`.
    pub chat: u32,
}

impl Default for RoomTabSelection {
    fn default() -> Self {
        Self {
            mode: None,
            chat: ROOM_ACTIVE_CHAT_TAB_CODE,
        }
    }
}

/// Pointer state one Room paint carries: the staged chrome control under
/// the pointer and the room panel under it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RoomHover {
    /// Staged chrome control under the pointer; it repaints at full body
    /// frame 0 (`docs/hover.md`).
    pub code: Option<u32>,
    /// Room panel under the pointer, for the row mouse-over art.
    pub panel: Option<usize>,
}

/// The waiting-view toggle button (`IDC_BUTTON_SROOM_WATINGVIEW`,
/// code `0x1320c04b`): the `0xC0` nibble rides in its low word, so the
/// generic inactive-chrome rest rule must name it apart. Its sheet
/// bake is the blank plate (the label is toggle state), and the pinned
/// 7.55 frame mounts body record 0 (`W 대기방`) pixel-exact over that
/// plate while records 3-5 carry the alternate `A 모든방` label; the
/// press toggle stays OPEN (census HANDLED seam,
/// `docs/pins/control-census.md`, click dispatch `FUN_0048fd20`).
pub(crate) const ROOM_WATINGVIEW_CODE: u32 = 0x1320_C04B;

/// Frame index painted for one kept placement at rest: the
/// waiting-view toggle mounts record 0, mode tabs keep their
/// [`selected_mode_tab_frame`] choice, everything else stacks.
fn room_rest_frame_index(tabs: RoomTabSelection, placed: &ScenePlacement) -> Option<usize> {
    if placed.code == ROOM_WATINGVIEW_CODE && placed.role == PlacementRole::Single {
        return Some(0);
    }
    // A locked row's password padlock clone is mounted at record 0
    // by the row fill (`docs/room-enums.md`); unlocked clones are
    // withheld by `password_clone_is_locked`.
    if placed.role == PlacementRole::Clone && placed.sprite.as_deref() == Some(ROOM_PASSWORD_SPRITE)
    {
        return Some(0);
    }
    selected_mode_tab_frame(tabs.mode, placed)
}

/// Whether a placement mounts a body at rest. Row panels and text
/// wells are not chrome buttons; an inactive `0x1320` chrome control
/// keeps the sheet-baked rest instead of its full-colour body. The
/// selected mode tab and the selected chat tab are the two exceptions:
/// the exe mounts exactly one frame-1 body per radio group. The
/// waiting-view toggle is the third exception: its sheet plate is
/// blank, so the exe mounts its record 0 there (see
/// [`ROOM_WATINGVIEW_CODE`]).
#[must_use]
pub(crate) fn room_chrome_mounts_body_at_rest(
    placed: &ScenePlacement,
    tabs: RoomTabSelection,
) -> bool {
    if placed.role != PlacementRole::Single || placed.code >> 16 != ROOM_CHROME_CODE_PREFIX >> 16 {
        return true;
    }
    tabs.mode == Some(placed.code)
        || placed.code == tabs.chat
        || placed.code == ROOM_WATINGVIEW_CODE
}

/// The chat scrollbar's thumb is laid out by its control, not by the
/// sheet: while the caller pins a painted rect, the staged face must not
/// paint at its authored position too.
///
/// The sheet stages the thumb as a `SET` child, so it is a
/// [`PlacementRole::Clone`] and [`room_chrome_mounts_body_at_rest`] lets
/// its body paint; the exe instead moves that rect before every paint
/// (`FUN_0050ee50`, VA `0x50ee50`, file `0x10ee50`, ev
/// `ev_18b8c6b7fcf832e1e079afa6f5e3a32c1b5bf60813b98b4084cdd6d62d1521e6`).
#[must_use]
fn thumb_is_control_positioned(code: u32, painted_at: Option<Rect>) -> bool {
    painted_at.is_some() && code == ROOM_CHAT_THUMB_CODE
}

/// Paint the chat scrollbar's thumb where its control lays it: the
/// sheet's thumb body, moved to `rect`.
///
/// The exe sets the thumb rect from the track origin and binds that rect
/// to the control's frame word (`FUN_0050ee50`, file `0x10ee50`), so the
/// face paints at the derived position and not at the authored one. This
/// replaces the staged face the rest filter would otherwise mount
/// ([`thumb_is_control_positioned`]). The body frame stays 0:
/// the exe's frame index (`(... + 0x238) & 0xfff`) is not mapped, so
/// every thumb state paints the first record.
///
/// # Arguments
///
/// * `art` - the staged Room scene the thumb face and its body come from.
/// * `rect` - the painted thumb rect (see
///   `ScreenGame::chat_thumb_rect`).
fn paint_room_chat_thumb(frame: &mut Frame<'_>, art: &SceneArt, rect: Rect) {
    let Some(staged) = art
        .placements
        .iter()
        .find(|placed| placed.code == ROOM_CHAT_THUMB_CODE)
    else {
        return;
    };
    let shared = shared_sprite_names(&art.placements);
    let shares_body = staged
        .sprite
        .as_deref()
        .is_some_and(|sprite| shared.contains(sprite));
    let moved = ScenePlacement {
        rect,
        ..staged.clone()
    };
    paint_placement_layer(frame, &moved, &art.figures, 0, shares_body, None);
}

/// Messenger alarm lamp codes (`IDC_IMAGE_SROOM_MESSENGER_ALRAM` /
/// `..._ALRAM1`, `0x13500049`/`0x1350004a`): image controls whose
/// bodies are the alert lamp and its popup bubble. Like their Waiting
/// twins (`paint_waiting_messenger_lamps`), the exe animates them only
/// while the alert word stands (`FUN_004c0690`, file `0xc0690`); at
/// rest the sheet's purple messenger body shows and no popup paints.
pub(crate) const ROOM_MESSENGER_LAMP_CODES: [u32; 2] = [0x1350_0049, 0x1350_004A];

/// Whether a staged control is one of the Room messenger lamps.
#[must_use]
fn room_is_messenger_lamp(code: u32) -> bool {
    ROOM_MESSENGER_LAMP_CODES.contains(&code)
}

/// Paint the two Room messenger lamps at record 0 while the alert
/// stands; the caller holds them out of the rest stack entirely.
fn paint_room_messenger_lamps(frame: &mut Frame<'_>, art: &SceneArt) {
    let shared = shared_sprite_names(&art.placements);
    for code in ROOM_MESSENGER_LAMP_CODES {
        let Some(placed) = art.placements.iter().find(|placed| placed.code == code) else {
            continue;
        };
        let shares_body = placed
            .sprite
            .as_deref()
            .is_some_and(|sprite| shared.contains(sprite));
        paint_placement_layer(frame, placed, &art.figures, 0, shares_body, None);
    }
}

/// Mask the row binder applies to the record song word `+0x88`
/// before it scans the catalog vector (`FUN_004925a0`, VA `0x4925a0` /
/// file `0x925a0`, REA `ev_da620e3b75744c06f377a96ad9a9894cd80f8844421f746881d112330592351e`
/// and assembly `ev_c5e10c900a3cbe79b03af619ffcbcb5420652141c152530a697a7210fe22a4f6`;
/// exe sha256 `83a04541…72c823b`).
pub(crate) const ROOM_SONG_WORD_MASK: u32 = 0x0fff_ffff;

/// Painted panel-body layer for one admitted row, per the row binder
/// `FUN_004925a0` (VA `0x4925a0` / file `0x925a0`): the record byte
/// at record `+0xb0` (records at `0x76fc9c + index*0xb4`; the byte
/// reads at `0x76fd4c + index*0xb4`) nonzero mounts frame byte+1
/// through `FUN_00495a80` (VA `0x495a80` / file `0x95a80`); zero
/// mounts frame 1 only when the record song word at `+0x88`
/// (`0x76fd24 + index*0xb4`, masked by [`ROOM_SONG_WORD_MASK`])
/// appears in the catalog vector (`0x77952c`..`0x779530`, stride
/// `0x1b4`), and otherwise makes no frame call. The mount call
/// passes `param + 1` to the frame setter `FUN_0042f870` (VA
/// `0x42f870` / file `0x2f870`, REA
/// `ev_0a3ca53cf23df10cc9a2c6c1dadde5525246e364cf217788ff9920223fbe3ef1`),
/// which stores that frame and selects image frame-1, so the
/// painted layer is the room type itself on the nonzero arm and
/// layer 0 on the catalog-hit arm. `None` is the no-call arm: the
/// panel keeps its rest paint, exactly as the exe leaves a panel
/// whose binder made no mount call. The repaint
/// `FUN_00492300` (VA `0x492300` / file `0x92300`) clears all six
/// panels first (`FUN_005251b0(0)`) and calls the binder
/// `(1, 1, start, …)` per admitted row; our `rooms` slice is the
/// page window `refresh_visible_rooms` already cut from the same
/// start, so panel index and row index coincide here.
#[must_use]
pub(crate) fn room_row_body_layer(room: &RoomListEntry, song_in_catalog: bool) -> Option<usize> {
    if room.room_type != 0 {
        return Some(usize::from(room.room_type));
    }
    song_in_catalog.then_some(0)
}

/// Paint each admitted row's mounted panel body at its binder
/// layer (see [`room_row_body_layer`]). Panels the binder left
/// unmounted keep the backdrop rest paint; panels past the staged
/// list are never reached.
fn paint_room_panel_bodies(
    frame: &mut Frame<'_>,
    art: &SceneArt,
    panels: &[&str],
    rooms: &[RoomListEntry],
    song_in_catalog: &dyn Fn(&RoomListEntry) -> bool,
) {
    let shared = shared_sprite_names(&art.placements);
    for (index, room) in rooms.iter().enumerate() {
        let Some(layer) = room_row_body_layer(room, song_in_catalog(room)) else {
            continue;
        };
        let Some(panel_id) = panels.get(index).copied() else {
            break;
        };
        let Some(placed) = art.placements.iter().find(|placed| placed.id == panel_id) else {
            continue;
        };
        let shares_body = placed
            .sprite
            .as_deref()
            .is_some_and(|sprite| shared.contains(sprite));
        paint_placement_layer(frame, placed, &art.figures, layer, shares_body, None);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn paint_room_scene_with_selection(
    frame: &mut Frame<'_>,
    rooms: &[RoomListEntry],
    highlight: usize,
    art: &SceneArt,
    hover: RoomHover,
    tabs: RoomTabSelection,
    chat_thumb: Option<Rect>,
    messenger_lamp_lit: bool,
    song_in_catalog: &dyn Fn(&RoomListEntry) -> bool,
) {
    let panels = room_panel_instances(&art.placements);
    let mounted_body = |placed: &ScenePlacement| {
        panels
            .iter()
            .position(|panel| *panel == placed.id)
            .and_then(|index| rooms.get(index))
            .is_some_and(|room| room_row_body_layer(room, song_in_catalog(room)).is_some())
    };
    art.paint_backdrop_live_selected(
        frame,
        Screen::Room,
        |placed| {
            room_chrome_visible(placed.code)
                && room_chrome_mounts_body_at_rest(placed, tabs)
                && clone_instance_live(placed, &panels, rooms.len())
                && password_clone_is_locked(placed, &panels, rooms)
                && !thumb_is_control_positioned(placed.code, chat_thumb)
                && !room_is_messenger_lamp(placed.code)
                && !mounted_body(placed)
        },
        |placed| room_rest_frame_index(tabs, placed),
    );
    paint_room_panel_bodies(frame, art, &panels, rooms, song_in_catalog);
    if messenger_lamp_lit {
        paint_room_messenger_lamps(frame, art);
    }
    if let Some(rect) = chat_thumb {
        paint_room_chat_thumb(frame, art, rect);
    }
    paint_room_row_icons(frame, art, rooms);
    paint_room_details(frame, rooms, highlight, Some(art));
    // Rows paint last so the live list and highlight cursor stay
    // visible over the staged template bodies (UI ink on top): the
    // `SET 0x11` template rects are panel-relative while rows ride
    // per-panel rects, so the template art overlaps its own panel —
    // the exe's per-row template clone offsets stay OPEN past the
    // title/number/count pins (`findings.md` §2).
    paint_room_rows_with_hover(frame, rooms, highlight, Some(art), hover.panel);
    paint_room_hover(frame, art, hover.code);
}

/// Hover repaint for one staged room chrome button (`docs/hover.md`
/// 2026-11-10 rig sweep): the exe repaints the hovered control at
/// full body frame 0, so the shell repaints that frame alone over the
/// stacked rest paint. The rest-state desaturation transform is
/// measured but unexplained (rest matches neither body record), so the
/// rest paint keeps today's stacked look — labeled OPEN, next step a
/// stopped-state winedbg draw-state read per `docs/hover.md`. Active
/// filter/tab codes never reach this painter (the resolver holds them
/// at rest — EXE-pinned no-change), so every code here repaints layer
/// 0. Mode-filter tabs now rest at their selected frame 0/1 through
/// [`paint_room_scene_with_selection`]; their exact desaturated rest
/// blend stays OPEN with the same stop-state draw read as the next
/// step. A missing placement, sprite, or frame paints nothing.
pub(crate) fn paint_room_hover(frame: &mut Frame<'_>, art: &SceneArt, hovered_code: Option<u32>) {
    let Some(code) = hovered_code else {
        return;
    };
    let Some(placed) = art.placements.iter().find(|placed| placed.code == code) else {
        return;
    };
    let shared = shared_sprite_names(&art.placements);
    let shares_body = placed
        .sprite
        .as_deref()
        .is_some_and(|sprite| shared.contains(sprite));
    paint_placement_layer(frame, placed, &art.figures, 0, shares_body, None);
}

/// Room user-panel control ids (`STATE_ROOM` text/image wells; the
/// rects pair through the verified ordinal rule).
pub(crate) const ROOM_NICKNAME_ID: &str = "IDC_TEXT_SROOM_NICKNAME";
/// Top-strip notice caption (code `0x1350003b`).
pub(crate) const ROOM_NOTICE_ID: &str = "IDC_IMAGE_SROOM_NOTICE_TEXT";
/// Rank well (`정·직` row), written by the room's rank branch of
/// `FUN_00491af0` (file `0x91af0`, EV `ev_71c5651f…`).
pub(crate) const ROOM_PANEL_RANK_ID: &str = "IDC_TEXT_SROOM_MYRANK";
/// Level well (`Level` row).
pub(crate) const ROOM_PANEL_LEVEL_ID: &str = "IDC_TEXT_SROOM_MYLEVEL";
/// Experience well (`Exp.` row).
pub(crate) const ROOM_PANEL_EXP_ID: &str = "IDC_TEXT_SROOM_EXP";
/// Grade well (`정·직` row).
pub(crate) const ROOM_PANEL_GRADE_ID: &str = "IDC_TEXT_SROOM_WINLOSE";
/// Cash-point well (`Cash Point` row).
pub(crate) const ROOM_PANEL_CASH_ID: &str = "IDC_TEXT_SROOM_BONUSPOINT";
/// Next-up-exp well (`Next Up Exp.` row, code `0x13400042`, staged
/// `(720,377)-(777,388)`): the Room text writer formats the level
/// threshold, not the experience field. See [`room_next_up_exp_text`].
pub(crate) const ROOM_PANEL_NEXT_UP_EXP_ID: &str = "IDC_TEXT_SROOM_NEXTUPEXP";

/// Text the Room writer puts in the next-up well for one character.
///
/// `FUN_00491af0` (file `0x91af0`, ev
/// `ev_50cbe6c76f66b702c0fec0f80bf5e422bc5fff2e832c78104e49fa26afcbb6d8`)
/// reads the 99-entry table at file `0x24776c` by the level word and
/// formats it with `" %d"`; levels at or past the table end get the
/// writer's own `"?? Next EXP ??"` literal. The threshold table is
/// pinned in `crate::screens::side::NEXT_UP_THRESHOLDS`.
#[must_use]
pub(crate) fn room_next_up_exp_text(character: &CharacterInfo) -> String {
    next_up_threshold(character.level).map_or_else(
        || "?? Next EXP ??".to_owned(),
        |threshold| format!(" {threshold}"),
    )
}
/// Penalty-count well (`패널티횟수` row).
pub(crate) const ROOM_PANEL_PENALTY_COUNT_ID: &str = "IDC_TEXT_SROOM_PENALTYCOUNT";
/// Penalty-level well (`패널티레벨` row).
pub(crate) const ROOM_PANEL_PENALTY_LEVEL_ID: &str = "IDC_TEXT_SROOM_PENALTYLEVEL";
/// Band well (`나의밴드` row).
pub(crate) const ROOM_PANEL_BAND_ID: &str = "IDC_TEXT_SROOM_GUILD";
/// Worn-figure slot (`IDC_IMAGE_SROOM_AVATA`, code `0x13700013`).
pub(crate) const ROOM_AVATAR_ID: &str = "IDC_IMAGE_SROOM_AVATA";

/// Placeholder the exe paints in the grade and band wells: the 7.55
/// room capture (`/home/arnim/scratch/ac-room.png`, tester Lv 2) shows
/// `준비중..` in both, beside real values in the other wells.
pub(crate) const ROOM_PANEL_PLACEHOLDER: &str = "준비중..";

/// Rank-well ink layout in the pinned frame: ink starts 3 px below
/// the well top (`y=75` against rect `y=72`) and runs 21 px for the
/// out-of-rank literal (`x=717..737`), a ~9 px em like the DESC well.
pub(crate) const ROOM_RANK_TOP_INSET: i32 = 3;
/// Rank-well glyph em in native px (pinned frame above).
pub(crate) const ROOM_RANK_PX_SCALE: f32 = 9.0;

/// Paint the rank caption into its well at the pinned frame's ink
/// layout (the 12 px GDI cell the other wells ride overflows this
/// 11 px well; the exe's rank ink is the small face above).
fn paint_room_rank_caption(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    caption: &str,
    ink: [u8; 4],
) {
    let Some(staged) = staged_field_rect(placements, ROOM_PANEL_RANK_ID) else {
        return;
    };
    let rect = scale_rect_to_frame(&staged, frame.w, frame.h);
    if rect.w == 0 || rect.h == 0 {
        return;
    }
    let frame_scale = text_frame_scale(frame);
    let scale = ROOM_RANK_PX_SCALE * frame_scale;
    if scale <= 0.0 {
        return;
    }
    let inset = (ROOM_RANK_TOP_INSET as f32 * frame_scale).round() as i32;
    let dest = Rect {
        x: rect.x,
        y: rect.y.saturating_add(inset),
        w: rect.w,
        h: rect.h.saturating_sub(inset.max(0) as u32),
    };
    if dest.w == 0 || dest.h == 0 {
        return;
    }
    let mut image = o2jam_text::Image::blank(dest.w, dest.h);
    o2jam_text::draw_text(
        &mut image,
        o2jam_text::system_font(),
        0,
        0,
        caption,
        ink,
        scale,
    );
    composite_text_image(frame, &dest, &image);
}

/// Paint the room's user panel: the worn figure in its staged slot and
/// the identity readouts in their staged text wells.
///
/// Wells come from the parsed `.bnd` rects (owner rule `f38f3`); a well
/// the staged art does not name stays unpainted. Values ride
/// `GetCharacterInfo` 2001 (`CharacterInfo`) — the same record the
/// MyRoom scene reads — and the nickname line formats `Lv.%d:%s` as
/// `FUN_00491af0` writes control `0x13400012`
/// (`ev_ad4bf11eee9293e93e81bf0f9c98cbedb7b6b3b34ec9044406c897a7df1dbe19`).
///
/// `Next Up Exp.` prints `table[level]` for level < 99 and the
/// `?? Next EXP ??` literal otherwise; `FUN_00491af0` formats the
/// 99-entry table at file `0x24776c` with `" %d"` at VA `0x648140`
/// (`ev_53156d986e1ae7bef22fd77b46e4bb325aebc4f3fe93045b66172375a33ead77`,
/// `ev_ad4bf11eee9293e93e81bf0f9c98cbedb7b6b3b34ec9044406c897a7df1dbe19`).
///
/// `DESC` is driven by session words (`FUN_00491af0`, see
/// [`room_desc_caption`]); the shell paints the staged caption when a
/// caller stages the words' branch.
///
/// `NOTICE_TEXT` is web-served; the shell paints only what a caller
/// stages, never a guessed value.
///
/// Rank caption written into the staged `MYRANK` well. The exe's
/// rank branch of `FUN_00491af0` (file `0x91af0`,
/// `ev_ad4bf11eee9293e93e81bf0f9c98cbedb7b6b3b34ec9044406c897a7df1dbe19`)
/// accepts a word in `1..=300000`, renders `"%d등"` (format VA
/// `0x64815c`, bytes `25 64 b5 ee`, `ev_5b289ba094d4eeccbfa7d79d8a4cfc64fb0c7eb5f65a2b899677c1217367f18d`),
/// prefixes `(11 - byte_length) / 2` spaces, and prints the literal
/// `" 순위권외"` at VA `0x648150` for any other word. The word's web
/// writer is OPEN, so callers stage the value.
#[must_use]
pub fn room_rank_caption(rank_word: Option<i32>) -> Option<String> {
    let word = rank_word?;
    if !(1..=300_000).contains(&word) {
        return Some(" 순위권외".to_owned());
    }
    let digits = word.to_string();
    let pad = 11usize.saturating_sub(digits.len() + 2) / 2;
    Some(format!("{}{}등", " ".repeat(pad), digits))
}

/// Nickname caption written into the staged `NICKNAME` well:
/// `FUN_00491af0` formats `Lv.%d:%s` from the level word
/// `DAT_0077cd20` and the name at `0x77cd05` (VA `0x13400012`,
/// `ev_ad4bf11eee9293e93e81bf0f9c98cbedb7b6b3b34ec9044406c897a7df1dbe19`).
#[must_use]
pub(crate) fn room_nickname_caption(character: &CharacterInfo) -> String {
    format!("Lv.{}:{}", character.level, character.nickname)
}

/// DESC well caption (`IDC_TEXT_SROOM_DESC`, code `0x13400046`) for
/// one PC-room type word and the second session word, ported from
/// the DESC branch of `FUN_00491af0` (file `0x91af0`, ev
/// `ev_50cbe6c76f66b702c0fec0f80bf5e422bc5fff2e832c78104e49fa26afcbb6d8`):
/// type `0x20`/`0x800` prints the free-play pair (with the infinite
/// ring prefix while the second word stands), type `0` prints the
/// purchase or infinite-ring line, type `1` the PC-room line; every
/// other type leaves the cell empty. Literals at VA
/// `0x648008`/`0x648044`/`0x64805c`/`0x648098`/`0x6480d0` with the
/// shared tail at VA `0x648108` (bytes ev
/// `ev_2ea1a87882d4ab124ac730e1216c93c852a18747ffc9eefdf13bffda986a84d3`
/// and `ev_5816a6375252b7cee4465127f4a1772f17b973780689ed2b6a46900ce81c0463`).
/// The pinned Room frame stands on the type-`1` branch. The `%s` tail
/// at VA `0x648108` is `"모든 스킬반지를 사용 할 수 있습니다."`
/// (`ev_751e130aad4f2a466b5c511b8fe19f66365ea64b2eb2b2dcef1fc4b830f540e9`).
#[must_use]
pub fn room_desc_caption(pc_type_word: u32, second_word_nonzero: bool) -> Option<&'static str> {
    match pc_type_word {
        0x20 | 0x800 => Some(if second_word_nonzero {
            "'무한반지'+'전곡무료 이용중'\n오투잼 전곡을 플레이 및 모든 스킬반지를 사용 할 수 있습니다."
        } else {
            "'전곡 무료 이용중'\n오투잼 전곡을 플레이할 수 있습니다."
        }),
        0 => Some(if second_word_nonzero {
            "'무한반지 이용중'\n모든 스킬반지를 사용 할 수 있습니다."
        } else {
            "전곡이용권을 구입하시면 오투잼 전곡을 플레이할 수 있습니다."
        }),
        1 => Some("'오투잼 PC방 이용 중'\n오투잼 전곡을 플레이할 수 있습니다."),
        _ => None,
    }
}

/// DESC well control id (`IDC_TEXT_SROOM_DESC`, code `0x13400046`).
pub(crate) const ROOM_DESC_ID: &str = "IDC_TEXT_SROOM_DESC";

/// DESC ink layout in the pinned frame: the first line's ink starts
/// 2 px below the well's top edge (`y=470` against rect `y=468`) and
/// lines pitch 11 px (`y=470..477`, `481..488`), at a ~9 px em
/// (line 2 runs `x=646..745`). Frame-measured like the notice em.
pub(crate) const ROOM_DESC_TOP_INSET: i32 = 2;
/// DESC line pitch in native px (pinned frame above).
pub(crate) const ROOM_DESC_LINE_PITCH: i32 = 11;
/// DESC glyph em in native px (pinned frame above).
pub(crate) const ROOM_DESC_PX_SCALE: f32 = 9.0;

/// Paint the staged DESC caption into its `.bnd` well at the pinned
/// frame's ink layout. An unstaged caption leaves the sheet plate
/// bare, like the exe's untouched wells.
pub fn paint_room_desc_caption(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    caption: Option<&str>,
) {
    let Some(text) = caption.filter(|text| !text.is_empty()) else {
        return;
    };
    let Some(staged) = staged_field_rect(placements, ROOM_DESC_ID) else {
        return;
    };
    let rect = scale_rect_to_frame(&staged, frame.w, frame.h);
    if rect.w == 0 || rect.h == 0 {
        return;
    }
    let frame_scale = text_frame_scale(frame);
    let scale = ROOM_DESC_PX_SCALE * frame_scale;
    if scale <= 0.0 {
        return;
    }
    let inset = (ROOM_DESC_TOP_INSET as f32 * frame_scale).round() as i32;
    let pitch = (ROOM_DESC_LINE_PITCH as f32 * frame_scale).round().max(1.0) as i32;
    let mut image = o2jam_text::Image::blank(rect.w, rect.h);
    for (index, line) in text.lines().enumerate() {
        let y =
            inset.saturating_add(pitch.saturating_mul(i32::try_from(index).unwrap_or(i32::MAX)));
        if y >= rect.h as i32 {
            break;
        }
        o2jam_text::draw_text(
            &mut image,
            o2jam_text::system_font(),
            0,
            y.max(0),
            line,
            caption_ink(art_title_ink()),
            scale,
        );
    }
    composite_text_image(frame, &rect, &image);
}

/// Em size of the web-served notice strip at the pinned frame: its
/// ink run is 105 px wide for the frame's 21-character head at the
/// `NOTICE_TEXT` rect's right edge `x=780` (`State_Room.bnd` ordinal
/// `0x3b`, rect `(308,49)-(780,61)`). The caption is a modern raster
/// presentation of those bytes (owner ruling `e8d01`), so the em is
/// the width pin, not a claim about the web renderer's glyph faces.
pub(crate) const ROOM_NOTICE_PX_SCALE: f32 = 10.0;
/// Exe ink starts 3 px below the notice rect's top edge in the pinned
/// frame (`y=52` against rect `y=49`, glyph cores).
pub(crate) const ROOM_NOTICE_TOP_INSET: i32 = 3;

/// Pixel advance of one caption at the notice em, with the same
/// font/stand-in choice `draw_text` makes.
#[must_use]
pub(crate) fn room_notice_width(text: &str, scale: f32) -> usize {
    let advance = o2jam_text::system_font()
        .map_or_else(
            || o2jam_text::measure_text_stand_in(text, scale),
            |font| o2jam_text::measure_text(font, text, scale),
        )
        .ceil()
        .max(0.0);
    if advance >= usize::MAX as f32 {
        usize::MAX
    } else {
        advance as usize
    }
}

/// Paint one staged top-strip notice caption, right-aligned in the
/// `IDC_IMAGE_SROOM_NOTICE_TEXT` rect (code `0x1350003b` from the
/// staged `State_Room.bnd`). The exe's notice text is web-served; the
/// caller stages the bytes read from the 7.55 literal, and this painter
/// only pins the rect, em and right edge.
pub fn paint_room_notice_text(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    notice: Option<&str>,
) {
    let Some(text) = notice.filter(|text| !text.is_empty()) else {
        return;
    };
    let Some(staged) = staged_field_rect(placements, ROOM_NOTICE_ID) else {
        return;
    };
    let rect = scale_rect_to_frame(&staged, frame.w, frame.h);
    let scale = ROOM_NOTICE_PX_SCALE * text_frame_scale(frame);
    if scale <= 0.0 {
        return;
    }
    let width = room_notice_width(text, scale).min(usize::try_from(rect.w).unwrap_or(usize::MAX));
    let Ok(width_i32) = i32::try_from(width) else {
        return;
    };
    let top_inset = ROOM_NOTICE_TOP_INSET
        .saturating_mul(i32::try_from(frame.h).unwrap_or(i32::MAX))
        .saturating_div(600);
    let dest = Rect {
        x: rect
            .x
            .saturating_add(rect.w as i32)
            .saturating_sub(width_i32),
        y: rect.y.saturating_add(top_inset),
        w: width as u32,
        h: rect.h.saturating_sub(top_inset.max(0) as u32),
    };
    if dest.w == 0 || dest.h == 0 {
        return;
    }
    let mut image = o2jam_text::Image::blank(dest.w, dest.h);
    o2jam_text::draw_text(
        &mut image,
        o2jam_text::system_font(),
        0,
        0,
        text,
        [0x1e, 0xff, 0x46, 0xff],
        scale,
    );
    composite_text_image(frame, &dest, &image);
}

pub fn paint_room_user_panel(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    character: Option<&CharacterInfo>,
    figure: Option<&AvatarFigure>,
    now_ms: u64,
) {
    paint_room_user_panel_with_rank(frame, placements, character, figure, None, now_ms);
}

/// Same panel with the staged rank word, in the exe's default caption
/// mode; see [`room_rank_caption`].
pub fn paint_room_user_panel_with_rank(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    character: Option<&CharacterInfo>,
    figure: Option<&AvatarFigure>,
    rank_word: Option<i32>,
    now_ms: u64,
) {
    paint_room_user_panel_with_rank_and_caption_mode(
        frame, placements, character, figure, rank_word, 0, now_ms,
    )
}

/// Same panel with a legacy caption-mode word accepted for API
/// stability. The grade and band placeholders are written
/// unconditionally by `FUN_00491af0` (`FUN_0050f520(&DAT_00648144)`
/// to controls `0x13400040`/`0x13400045`); the old mode gate was the
/// messenger-lamp dispatcher `FUN_00495c10`, not a caption switch.
pub fn paint_room_user_panel_with_rank_and_caption_mode(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    character: Option<&CharacterInfo>,
    figure: Option<&AvatarFigure>,
    rank_word: Option<i32>,
    _caption_mode: u32,
    now_ms: u64,
) {
    if let (Some(figure), Some(slot)) = (figure, staged_field_rect(placements, ROOM_AVATAR_ID)) {
        // Exe setter `FUN_0048c8c0` (REA `ev_ed1f3298…`): the slot
        // rect minus (0x5A, 0x3C) is the CAvatar stored origin; the
        // paint adds its literal +1 and each record anchor.
        figure.paint_at_control_rect(frame, &slot, frame.w, frame.h, now_ms);
    }
    if let Some(character) = character {
        let ink = caption_ink(art_title_ink());
        if let Some(caption) = room_rank_caption(rank_word) {
            paint_room_rank_caption(frame, placements, &caption, ink);
        }
        let nickname = room_nickname_caption(character);
        paint_room_panel_value(frame, placements, ROOM_NICKNAME_ID, &nickname, ink);
        paint_room_panel_number(frame, placements, ROOM_PANEL_LEVEL_ID, character.level, ink);
        paint_room_panel_number(
            frame,
            placements,
            ROOM_PANEL_EXP_ID,
            character.experience,
            ink,
        );
        paint_room_panel_number(
            frame,
            placements,
            ROOM_PANEL_CASH_ID,
            character.bonus_point,
            ink,
        );
        paint_room_panel_value(
            frame,
            placements,
            ROOM_PANEL_NEXT_UP_EXP_ID,
            &room_next_up_exp_text(character),
            ink,
        );
        paint_room_panel_number(
            frame,
            placements,
            ROOM_PANEL_PENALTY_COUNT_ID,
            i32::from(character.penalty_count),
            ink,
        );
        paint_room_panel_number(
            frame,
            placements,
            ROOM_PANEL_PENALTY_LEVEL_ID,
            i32::from(character.penalty_level),
            ink,
        );
    }
    // The grade and band wells take the exe's placeholder literal
    // (`FUN_00491af0`: `FUN_0050f520(&DAT_00648144)` to controls
    // `0x13400040` and `0x13400045`, VA `0x648144`).
    let ink = caption_ink(art_title_ink());
    for id in [ROOM_PANEL_GRADE_ID, ROOM_PANEL_BAND_ID] {
        paint_room_panel_value(frame, placements, id, ROOM_PANEL_PLACEHOLDER, ink);
    }
}

/// Paint the first two default equipment control ids into the staged
/// MODE/OM button pair of the first room panel (#959). The ids come
/// from the codec's channel-keyed sets (`0x540e40`); without a staged
/// panel nothing is painted. Both labels are id readouts: no exe glyph
/// mapping for these ids is pinned, so the painter invents no art.
pub fn paint_channel_button_pair(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    ids: [u32; 5],
) {
    let ink = caption_ink(art_title_ink());
    for (id, control) in ids.iter().zip([
        "IDC_BUTTON_SROOM_SHOW_NORMALMODE",
        "IDC_BUTTON_SROOM_SHOW_BATTLEMODE",
    ]) {
        let Some(rect) = staged_field_rect(placements, control) else {
            continue;
        };
        paint_text_into_rect(frame, rect, &format!("{id:#x}"), ink);
    }
}

/// Paint the full 32-bit member word a 2023 event staged into the
/// selected-song well of the first room panel (#990). The low twelve
/// bits ride the normal music label; the shifted high nibble is shown
/// as the hex word so the OR is visible without inventing an exe
/// caption.
pub fn paint_room_member_word(frame: &mut Frame<'_>, placements: &[ScenePlacement], word: u32) {
    let Some(rect) = staged_field_rect(placements, ROOM_DETAIL_MUSIC_ID) else {
        return;
    };
    paint_text_into_rect(
        frame,
        rect,
        &format!("W{word:#x}"),
        caption_ink(art_title_ink()),
    );
}

/// One integer into its staged well.
pub(crate) fn paint_room_panel_number(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    id: &str,
    value: i32,
    ink: [u8; 4],
) {
    paint_room_panel_value(frame, placements, id, &value.to_string(), ink);
}

/// One value into its staged well: left-anchored, sized to the rect at
/// the exe's GDI cap share (the same fit the row fields use).
pub(crate) fn paint_room_panel_value(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    id: &str,
    text: &str,
    ink: [u8; 4],
) {
    let Some(rect) = staged_field_rect(placements, id) else {
        return;
    };
    paint_text_into_rect(frame, rect, text, ink);
}

#[cfg(test)]
mod static_room_panel_pin {
    use super::{
        room_chrome_mounts_body_at_rest, room_next_up_exp_text, room_notice_width,
        room_rank_caption, PlacementRole, Rect, RoomTabSelection, ScenePlacement,
        ROOM_ACTIVE_CHAT_TAB_CODE, ROOM_NOTICE_PX_SCALE, ROOM_PANEL_IDS,
    };
    use o2jam_net::CharacterInfo;

    /// Room dispatch allows ids 0x1301201b..0x13012020 (six rows) (FUN_0048fd20
    /// VA `0x48fd20`, `ev_8d36997dd16b2688159c06e3cedaeb62e2bc6e28ba394bca85b52f5e0833121e`:
    /// `0x1301201a < param < 0x13012021`).
    #[test]
    fn room_panel_count_is_six() {
        assert_eq!(ROOM_PANEL_IDS.len(), 6);
    }

    /// The rank branch of `FUN_00491af0` (file `0x91af0`,
    /// `ev_ad4bf11eee9293e93e81bf0f9c98cbedb7b6b3b34ec9044406c897a7df1dbe19`)
    /// accepts 1..=300000, renders `%d등` (format VA `0x64815c`, bytes
    /// `ev_5b289ba094d4eeccbfa7d79d8a4cfc64fb0c7eb5f65a2b899677c1217367f18d`),
    /// prefixes `(11 - byte_length) / 2` spaces, and prints `" 순위권외"` at
    /// VA `0x648150` for any other word. The word's web writer stays OPEN.
    #[test]
    fn room_rank_caption_uses_the_exe_window_and_suffix() {
        assert_eq!(room_rank_caption(None), None);
        assert_eq!(room_rank_caption(Some(0)).as_deref(), Some(" 순위권외"));
        assert_eq!(room_rank_caption(Some(7)).as_deref(), Some("    7등"));
        assert_eq!(
            room_rank_caption(Some(300_000)).as_deref(),
            Some(" 300000등")
        );
        assert_eq!(
            room_rank_caption(Some(300_001)).as_deref(),
            Some(" 순위권외")
        );
    }

    /// The DESC branch of `FUN_00491af0` (control `0x13400046`)
    /// selects its caption from the PC-room type word: `0x20`/`0x800`
    /// free-play pair, `0` purchase/infinite-ring, `1` PC-room line,
    /// anything else empty. Literals VA `0x648008`..`0x648108`, tail at
    /// `0x648108` (`ev_751e130aad4f2a466b5c511b8fe19f66365ea64b2eb2b2dcef1fc4b830f540e9`),
    /// `ev_dec446b7a47f2aeae6cc5f09fec8e376684157cd72f53e5035e00bb06e34e671`.
    #[test]
    fn room_desc_caption_uses_the_exe_type_branches() {
        use super::room_desc_caption;
        assert_eq!(
            room_desc_caption(1, false),
            Some("'오투잼 PC방 이용 중'\n오투잼 전곡을 플레이할 수 있습니다.")
        );
        assert_eq!(
            room_desc_caption(0x20, false),
            Some("'전곡 무료 이용중'\n오투잼 전곡을 플레이할 수 있습니다.")
        );
        assert_eq!(
            room_desc_caption(0x800, true),
            Some("'무한반지'+'전곡무료 이용중'\n오투잼 전곡을 플레이 및 모든 스킬반지를 사용 할 수 있습니다.")
        );
        assert_eq!(
            room_desc_caption(0, false),
            Some("전곡이용권을 구입하시면 오투잼 전곡을 플레이할 수 있습니다.")
        );
        assert_eq!(
            room_desc_caption(0, true),
            Some("'무한반지 이용중'\n모든 스킬반지를 사용 할 수 있습니다.")
        );
        assert_eq!(room_desc_caption(2, false), None);
    }

    /// Live caller chain: `ScreenGame::paint_room` → `paint_room_user_panel` →
    /// `room_next_up_exp_text` → `paint_room_panel_value` → staged
    /// `0x13400042`. `FUN_00491af0` formats `table[level]` for level < 99
    /// and the `?? Next EXP ??` literal otherwise; the 99-entry table is at
    /// file `0x24776c`, format `" %d"` at VA `0x648140`
    /// (`ev_53156d986e1ae7bef22fd77b46e4bb325aebc4f3fe93045b66172375a33ead77`,
    /// `ev_ad4bf11eee9293e93e81bf0f9c98cbedb7b6b3b34ec9044406c897a7df1dbe19`).
    #[test]
    fn room_next_up_prints_the_exe_level_threshold_not_the_experience() {
        // Live caller chain: ScreenGame::paint_room -> paint_room_user_panel
        // -> room_next_up_exp_text -> paint_room_panel_value -> staged
        // `0x13400042`. Static oracle: FUN_00491af0 (file `0x91af0`,
        // ev_ad4bf11eee9293e93e81bf0f9c98cbedb7b6b3b34ec9044406c897a7df1dbe19)
        // formats `table[level]` for level < 99 and the literal fallback
        // otherwise; the 99-entry table is at file `0x24776c`
        // (ev_53156d986e1ae7bef22fd77b46e4bb325aebc4f3fe93045b66172375a33ead77).
        let level_two = CharacterInfo {
            level: 2,
            experience: 2133,
            ..CharacterInfo::default()
        };
        assert_eq!(room_next_up_exp_text(&level_two), " 2839");
        let level_seven = CharacterInfo {
            level: 7,
            experience: 9946,
            ..CharacterInfo::default()
        };
        assert_eq!(room_next_up_exp_text(&level_seven), " 10404");
        let veteran = CharacterInfo {
            level: 99,
            ..CharacterInfo::default()
        };
        assert_eq!(room_next_up_exp_text(&veteran), "?? Next EXP ??");
    }

    /// OPEN DEVIATION (capture-pinned): the 7.55 notice bytes at VA
    /// `0x648490` (file `0x248490`, EV `ev_a24725cea9d23cfba55861229cd14d83c78f4b9b834c339cd4309705e4d86a1d`)
    /// and the pinned frame's 105 px ink run at the `NOTICE_TEXT` right
    /// edge (rect `(308,49)-(780,61)`) are measured from a capture, not
    /// a static text-origin read. Our rasterizer's matching advance is
    /// 111 px for the 21-character head at 10 px/em. Next evidence step:
    /// pin the exe web-text renderer or the qualified frame's text metrics.
    #[test]
    fn room_notice_em_matches_the_pinned_frame_head() {
        assert_eq!(ROOM_NOTICE_PX_SCALE, 10.0);
        assert_eq!(
            room_notice_width("오투잼 PC방에서 접속하셨습니다. 오투", ROOM_NOTICE_PX_SCALE),
            111
        );
    }

    /// OPEN DEVIATION (capture-pinned): the `0x6000` arm of the state
    /// dispatcher `FUN_004f6a30` (VA `0x4f6a30`,
    /// `ev_75f1cc7c1814bb1f48095882253c30238b7d00165142c6195a024b3fe0855837`)
    /// toggles an animation/body call, not the per-control rest choice.
    /// The eighteen `0x1320` rest rects matching the sheet are a paired
    /// capture pin; next evidence step: stopped-state read of the
    /// inactive control draw words.
    #[test]
    fn inactive_room_chrome_rests_on_the_bound_sheet() {
        let placement = |code: u32| ScenePlacement {
            id: String::new(),
            code,
            sprite: None,
            rect: Rect {
                x: 0,
                y: 0,
                w: 10,
                h: 10,
            },
            role: PlacementRole::Single,
        };
        let active_mode = 0x1320_1003;
        let whisper_tab = 0x1320_1011;
        let normal = RoomTabSelection {
            mode: Some(active_mode),
            chat: ROOM_ACTIVE_CHAT_TAB_CODE,
        };
        assert!(!room_chrome_mounts_body_at_rest(
            &placement(0x1320_1004),
            normal
        ));
        assert!(!room_chrome_mounts_body_at_rest(
            &placement(0x1320_0002),
            normal
        ));
        assert!(room_chrome_mounts_body_at_rest(
            &placement(active_mode),
            normal
        ));
        assert!(room_chrome_mounts_body_at_rest(
            &placement(ROOM_ACTIVE_CHAT_TAB_CODE),
            normal
        ));
        assert!(room_chrome_mounts_body_at_rest(
            &placement(0x1301_201B),
            normal
        ));
        // The chat group moves with its own selection: the WHISPER press
        // mounts that tab's body and sends ALL back to the baked rest.
        let whisper = RoomTabSelection {
            mode: Some(active_mode),
            chat: whisper_tab,
        };
        assert!(room_chrome_mounts_body_at_rest(
            &placement(whisper_tab),
            whisper
        ));
        assert!(!room_chrome_mounts_body_at_rest(
            &placement(ROOM_ACTIVE_CHAT_TAB_CODE),
            whisper
        ));
        // The waiting-view toggle mounts its record 0 at rest: the
        // sheet plate under it is blank (pinned 7.55 frame, layer 0
        // pixel-exact), unlike the sheet-baked chrome above.
        assert!(room_chrome_mounts_body_at_rest(
            &placement(0x1320_C04B),
            normal
        ));
        assert_eq!(
            super::room_rest_frame_index(normal, &placement(0x1320_C04B)),
            Some(0)
        );
    }
}

#[cfg(test)]
mod room_control_row_statics {
    use super::*;

    /// Tier 0 seam: the pure cell staging predicate is the shell side of
    /// the room title cell; its row cursor is shell bookkeeping.
    /// Exe: `FUN_00495a80` VA `0x495a80` / file `0x95a80`
    /// (`ev_75f1cc7c1814bb1f48095882253c30238b7d00165142c6195a024b3fe0855837`)
    /// resolves the control, requires its `+0x58` child pointer, copies
    /// the stored value through `FUN_0042fc70`, then sets frame `param + 1`;
    /// no exe cursor write exists.
    #[test]
    fn tier0_room_cell_stages_the_stored_value_and_advances_the_cursor() {
        let mut cursor = 0u32;
        let staged = [ROOM_TITLE_CELL_CODE, 0x1340_0022];
        assert_eq!(
            room_row_cell_text(
                ROOM_TITLE_CELL_CODE,
                &staged,
                Some("GEOJOIN"),
                true,
                2,
                &mut cursor,
            ),
            Some("GEOJOIN")
        );
        assert_eq!(cursor, 3, "the shared cursor moves one past the row");

        let mut untouched = 4u32;
        assert_eq!(
            room_row_cell_text(
                ROOM_TITLE_CELL_CODE,
                &staged,
                Some("GEOJOIN"),
                false,
                0,
                &mut untouched,
            ),
            None,
            "a closed session stages no cell"
        );
        assert_eq!(untouched, 4, "an early return leaves the cursor alone");
        assert_eq!(
            room_row_cell_text(0x1340_0099, &staged, Some("x"), true, 0, &mut untouched),
            None,
            "an unstaged control id resolves to nothing"
        );
    }

    /// Tier 0 seam: the grade/band wells paint the exe placeholder literal
    /// `준비중..` written by `FUN_00491af0` (`FUN_0050f520(&DAT_00648144)` to
    /// controls `0x13400040`/`0x13400045`, VA `0x648144`, bytes
    /// `c1 d8 ba f1 c1 df 2e 2e`, `ev_ad4bf11eee9293e93e81bf0f9c98cbedb7b6b3b34ec9044406c897a7df1dbe19`). Live chain: `ScreenGame::paint_room` →
    /// `paint_room_user_panel` → `paint_room_panel_value` → staged cells.
    /// (Old name `tier0_room_caption_modes_clear_or_default_two_controls`
    /// misread the Room messenger-lamp dispatcher `FUN_00495c10`, which
    /// toggles the two `0x13500049/4a` lamps.)
    #[test]
    fn tier0_room_grade_and_band_wells_ink_the_exe_placeholder() {
        assert_eq!(ROOM_PANEL_PLACEHOLDER, "준비중..");
        let placement = |id: &str, code: u32, x: i32| ScenePlacement {
            id: id.to_owned(),
            code,
            sprite: None,
            rect: Rect {
                x,
                y: 10,
                w: 60,
                h: 16,
            },
            role: PlacementRole::Single,
        };
        let placements = [
            placement(ROOM_PANEL_GRADE_ID, 0x1340_0040, 10),
            placement(ROOM_PANEL_BAND_ID, 0x1340_0045, 100),
        ];
        let mut buf = vec![0u32; 800 * 600];
        paint_room_user_panel(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &placements,
            None,
            None,
            0,
        );
        for placed in &placements {
            let x0 = placed.rect.x;
            let x1 = x0 + i32::try_from(placed.rect.w).unwrap();
            let ink = (10..26)
                .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                .filter(|&(x, y)| buf[y as usize * 800 + x as usize] != 0)
                .count();
            assert!(ink > 0, "{} must ink the placeholder", placed.id);
        }
    }

    /// Room messenger-lamp dispatcher: exe `FUN_00495c10` (VA `0x495c10`,
    /// file `0x95c10`) stores the live flag at `this+0xb4`, loops over
    /// `0x13500049`/`0x1350004a`, clears `+0x15c` through `FUN_0042f4f0`
    /// when the flag is 0, and sets `+0x15c=1` through `FUN_0042f400(0,0x320,0,0)`
    /// when nonzero. `FUN_0048fd20` case `0x13200048` calls
    /// `FUN_00495c10(0)`. (`ev_ee1f4de856b1a188999bb2fda43d727a6105b0402fa94de780d2491d6b5936a4`,
    /// `ev_958129783a5541965b7ef76656f64053ed48f76f11c0063aed82c3729e98ef0c`).
    /// Live path is `ScreenGame::paint_room` ->
    /// `paint_room_scene_with_selection` with `messenger_lamp_lit_at`.
    #[test]
    fn room_messenger_lamps_hide_at_rest_and_ink_only_on_an_alert() {
        fn solid_layer_figure(word: [u8; 2]) -> AvatarFigure {
            let mut pixels = vec![0u8; 20 * 10 * 2];
            for px in pixels.as_chunks_mut::<2>().0 {
                px.copy_from_slice(&word);
            }
            let mut figure = AvatarFigure::default();
            figure.push_layer(FigureLayer {
                image: Rgb555Image::decode(&pixels, 20, 10).unwrap(),
                dx: 0,
                dy: 0,
                colorkey: 0xFFFF,
                covered: Vec::new(),
            });
            figure
        }
        let lamp = |code: u32, sprite: &str, x: i32| ScenePlacement {
            id: String::new(),
            code,
            sprite: Some(sprite.to_owned()),
            rect: Rect {
                x,
                y: 10,
                w: 20,
                h: 10,
            },
            role: PlacementRole::Single,
        };
        let art = SceneArt {
            placements: vec![
                lamp(ROOM_MESSENGER_LAMP_CODES[0], "LampA.ojs", 10),
                lamp(ROOM_MESSENGER_LAMP_CODES[1], "LampB.ojs", 40),
            ],
            figures: HashMap::from([
                ("LampA.ojs".to_owned(), solid_layer_figure([0x00, 0x7C])),
                ("LampB.ojs".to_owned(), solid_layer_figure([0x1F, 0x00])),
            ]),
        };
        let paint_with = |lit: bool| {
            let mut buf = vec![0u32; 800 * 600];
            let mut frame = Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            };
            paint_room_scene_with_selection(
                &mut frame,
                &[],
                0,
                &art,
                RoomHover::default(),
                RoomTabSelection::default(),
                None,
                lit,
                &|_| false,
            );
            buf
        };
        let rest = paint_with(false);
        assert!(
            !rest.contains(&pack_xrgb(255, 0, 0)) && !rest.contains(&pack_xrgb(0, 0, 255)),
            "both lamps stay hidden without an alert"
        );
        let lit = paint_with(true);
        assert!(
            lit.contains(&pack_xrgb(255, 0, 0)),
            "alert lamp A inks while lit"
        );
        assert!(
            lit.contains(&pack_xrgb(0, 0, 255)),
            "alert lamp B inks while lit"
        );
    }

    fn binder_room(room_type: u8, music_id: u16) -> RoomListEntry {
        RoomListEntry {
            number: 0,
            state_code: 0,
            title: String::new(),
            has_password: false,
            music_id,
            difficulty: 0,
            key_mode: 0,
            game_mode: 0,
            speed: 0,
            capacity: 0,
            user_count: 0,
            min_level: 0,
            max_level: 0,
            skills: Vec::new(),
            premium: false,
            room_type,
        }
    }

    /// Binder arms (tier 0 seam for the pure layer choice; the
    /// painter guard below names the live chain). Exe:
    /// `FUN_004925a0` VA `0x4925a0` / file `0x925a0` with the mount
    /// `FUN_00495a80` VA `0x495a80` / file `0x95a80` and the setter
    /// `FUN_0042f870` VA `0x42f870` / file `0x2f870`
    /// (`ev_75f1cc7c1814bb1f48095882253c30238b7d00165142c6195a024b3fe0855837`,
    /// `ev_b941dbffe002f5ec12715b476e89bf26ff5de9a78b7c67288a7f13c773c472d5`).
    #[test]
    fn room_row_body_layer_pins_the_binder_frame_arms() {
        assert_eq!(
            room_row_body_layer(&binder_room(2, 0), false),
            Some(2),
            "nonzero room type mounts stored frame type+1 = layer type"
        );
        assert_eq!(
            room_row_body_layer(&binder_room(2, 757), true),
            Some(2),
            "the nonzero-byte arm never consults the catalog"
        );
        assert_eq!(
            room_row_body_layer(&binder_room(0, 757), true),
            Some(0),
            "zero type with a catalog song mounts stored frame 1 = layer 0"
        );
        assert_eq!(
            room_row_body_layer(&binder_room(0, 757), false),
            None,
            "zero type with no catalog song makes no frame call"
        );
        assert_eq!(ROOM_SONG_WORD_MASK, 0x0fff_ffff);
    }

    /// Live chain: `ScreenGame::paint_room` ->
    /// `paint_room_scene_with_selection` -> `paint_room_panel_bodies`
    /// (the page slice `refresh_visible_rooms` cut). Synthetic
    /// three-layer panel bodies: row 0 (type 1) must ink layer 1
    /// alone, row 1 (type 0, catalog song) layer 0 alone, and row 2
    /// (type 0, unknown song) keeps its rest frame (record 0) — the
    /// no-call arm stays untouched. Exe `FUN_004925a0`/
    /// `FUN_00495a80` (`ev_75f1cc7c1814bb1f48095882253c30238b7d00165142c6195a024b3fe0855837`).
    #[test]
    fn room_panel_bodies_paint_the_binder_layers_on_the_live_painter() {
        fn layer_figure(word: [u8; 2]) -> AvatarFigure {
            let mut pixels = vec![0u8; 20 * 10 * 2];
            for px in pixels.as_chunks_mut::<2>().0 {
                px.copy_from_slice(&word);
            }
            let mut figure = AvatarFigure::default();
            figure.push_layer(FigureLayer {
                image: Rgb555Image::decode(&pixels, 20, 10).unwrap(),
                dx: 0,
                dy: 0,
                colorkey: 0xFFFF,
                covered: Vec::new(),
            });
            figure
        }
        let mut body = AvatarFigure::default();
        for word in [[0x00, 0x7C], [0xE0, 0x03], [0x1F, 0x00]] {
            let layer = layer_figure(word);
            body.push_layer(layer.layer(0).unwrap().clone());
        }
        let panel = |index: usize, x: i32| ScenePlacement {
            id: ROOM_PANEL_IDS[index].to_owned(),
            code: 0x1301_201b + u32::try_from(index).unwrap_or(0),
            sprite: Some("PanelBody.ojs".to_owned()),
            rect: Rect {
                x,
                y: 10,
                w: 20,
                h: 10,
            },
            role: PlacementRole::Single,
        };
        let art = SceneArt {
            placements: vec![panel(0, 10), panel(1, 40), panel(2, 70)],
            figures: HashMap::from([("PanelBody.ojs".to_owned(), body)]),
        };
        let rooms = [binder_room(1, 0), binder_room(0, 757), binder_room(0, 999)];
        let mut buf = vec![0u32; 800 * 600];
        let mut frame = Frame {
            buf: &mut buf,
            w: 800,
            h: 600,
        };
        paint_room_scene_with_selection(
            &mut frame,
            &rooms,
            0,
            &art,
            RoomHover::default(),
            RoomTabSelection::default(),
            None,
            false,
            &|room: &RoomListEntry| room.music_id == 757,
        );
        let region_has = |x0: usize, color: u32| {
            (10..20).any(|y| (x0..x0 + 20).any(|x| buf[y * 800 + x] == color))
        };
        let red = pack_xrgb(255, 0, 0);
        let green = pack_xrgb(0, 255, 0);
        let blue = pack_xrgb(0, 0, 255);
        assert!(
            region_has(10, green) && !region_has(10, red) && !region_has(10, blue),
            "row 0 (room type 1) inks layer 1 alone"
        );
        assert!(
            region_has(40, red) && !region_has(40, green) && !region_has(40, blue),
            "row 1 (type 0, catalog song) inks layer 0 alone"
        );
        assert!(
            !region_has(70, red) && !region_has(70, green) && !region_has(70, blue),
            "row 2 (type 0, unknown song) makes no frame call and stays hidden"
        );
    }
}
