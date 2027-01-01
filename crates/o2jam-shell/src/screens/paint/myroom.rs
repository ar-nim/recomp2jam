//! Avatar-room scene painters, moved out of the shared module (#139).
//!
//! Every painter reads staged `.bnd` rects and decoded figure bodies;
//! no fallback geometry or literal placement lives here.

use std::collections::HashMap;

use super::{
    paint_scene_figures_selected, paint_text_into_rect, paint_wallet_numeral_digits, SceneArt,
    CP949_INK,
};
use crate::avatar::{paint_placement_layer, AvatarFigure, ScenePlacement};
use crate::screen::Screen;
use crate::screens::sheet_controls::gift_view::{
    PageDigits, CONTENT_CODE, COUNT_ONES_CODE, COUNT_TENS_CODE, CURRENT_ONES_CODE,
    CURRENT_TENS_CODE, DATE_CODE, SENDER_CODE, TITLE_CODE,
};
use crate::screens::side::{
    myroom_action_for_code, MyRoomAction, MyRoomLowerTab, MyRoomState, MYROOM_AVATAR_CODE,
    MYROOM_BAG_FIRST_CODE, MYROOM_GIFT_FIRST_CODE, MYROOM_ITEMCASH_CODE, MYROOM_MGAME_MONEY_CODE,
    MYROOM_MUSICCASH_CODE, MYROOM_NOTICEBOARD_CODE, MYROOM_O2CASH_CODE, MYROOM_O2JAM_MONEY_CODE,
    MYROOM_PCROOMMARK_CODE, MYROOM_SELECT_CODE,
};
use o2jam_net::gift::GiftMessage;
use o2jam_render::{scale_rect_to_frame, Frame, Rect};

/// One `DIALOG_GIFTVIEW` page: the row the cursor shows and the four
/// pager frames the refresh writes. The sheet reads the row run itself,
/// so a page without a row inks no text (ADR-0003).
pub struct GiftViewPage<'a> {
    /// Row at `+0x184`, when the run carries it.
    pub row: Option<&'a GiftMessage>,
    /// Pager frames from `FUN_0045ad30`.
    pub digits: PageDigits,
}

/// Paint the mounted `DIALOG_GIFTVIEW` sheet over its host board.
///
/// The block stages through `stage_parked_sheet_with_frame`
/// (`stage_gift_view_sheet`), which rebases every child onto the parsed
/// frame origin, so these placements are already canvas-absolute and the
/// dialog-origin helpers do not apply here.
///
/// Row text lands in the controls the row writer resolves (file `0x5a620`):
/// sender `0x2c400006` (record `+0x1d`), write date `0x2c400007` (record
/// `+5`), title `0x2c400008` (record `+0x35`) and body `0x2c40000a`
/// (record `+0x65`). The exe splits the title and body runs into one control
/// per line; our client inks one control per field — line breaking is
/// presentation, not a gameplay value (`docs/gift-view-sheet.md`).
pub fn paint_gift_view_sheet(frame: &mut Frame<'_>, art: &SceneArt, page: &GiftViewPage<'_>) {
    if !art.has_figures() {
        return;
    }
    paint_scene_figures_selected(
        frame,
        &art.placements,
        &art.figures,
        |_| true,
        |placed| gift_view_plate_frame(placed.code, page.digits),
    );
    let Some(row) = page.row else {
        return;
    };
    for (code, text) in [
        (SENDER_CODE, row.sender.as_str()),
        (DATE_CODE, row.write_date.as_str()),
        (TITLE_CODE, row.title.as_str()),
        (CONTENT_CODE, row.content.as_str()),
    ] {
        if let Some(placed) = art.placements.iter().find(|placed| placed.code == code) {
            paint_text_into_rect(frame, placed.rect, text, CP949_INK);
        }
    }
}

/// Pager plate frames: `FUN_0045ad30` writes `FUN_0042f870` frames, and
/// frame 1 is the empty plate, so the staged record is the frame minus
/// one. `None` keeps the plate's own staged stack.
fn gift_view_plate_frame(code: u32, digits: PageDigits) -> Option<usize> {
    let frame = match code {
        COUNT_TENS_CODE => digits.page_tens,
        COUNT_ONES_CODE => digits.page_ones,
        CURRENT_TENS_CODE => digits.current_tens,
        CURRENT_ONES_CODE => digits.current_ones,
        _ => return None,
    };
    usize::try_from(frame.checked_sub(1)?).ok()
}

/// NOTICEBOARD record selected by the exe's notice writer
/// (`FUN_004a9890`, VA `0x4a9890`,
/// `ev_e69412bf0fccd22b7c48e2a47bbd72746845e6d8029d58ee92a78d04e3905449`):
/// it calls `FUN_0042f5a0(2)`, which sets current frame word 1
/// (`ev_560bbf0787657b5583f36d94bb1fe27229102e622b6249bc0c823598caf02b0e`),
/// and the draw path subtracts one (`FUN_0042fff0`, same batch), so
/// the image control paints record 0 only. None for other placements
/// or a body with no record 0.
#[must_use]
pub fn myroom_notice_board_frame(
    placed: &ScenePlacement,
    figures: &HashMap<String, AvatarFigure>,
) -> Option<usize> {
    if placed.code != MYROOM_NOTICEBOARD_CODE {
        return None;
    }
    let sprite = placed.sprite.as_deref()?;
    figures.get(sprite)?.layer(0).map(|_| 0)
}

/// PC-room mark liveness for one staged placement. `FUN_004a3730`
/// (VA `0x4a3730`, file `0xa3730`, EV
/// `ev_1b8cb1354f11145172bc8bdb441a1e311a2176cd19b4f64a09b67ab1df39c30f`)
/// looks up `0x1550006a` and stages its frame 1 only when the pass word
/// `0x768b34` is exactly `1` or `0x800`; every other word has no else
/// arm and paints no mark. Our client reads the same word from the
/// staged [`MyRoomPassInfo`](crate::screens::side::MyRoomPassInfo);
/// its wire writer stays OPEN.
#[must_use]
pub fn myroom_pc_room_mark_kept(placed: &ScenePlacement, pass_word: Option<u32>) -> bool {
    let is_pc_room = pass_word.is_some_and(|word| word == 1 || word == 0x800);
    placed.code != MYROOM_PCROOMMARK_CODE || is_pc_room
}

/// Frame the exe stages on the PC-room mark image control. `None`
/// leaves unrelated placements and unpainted bodies on their normal
/// staged stack; a mark without a second frame never claims pixels.
#[must_use]
pub fn myroom_pc_room_mark_frame(
    placed: &ScenePlacement,
    pass_word: Option<u32>,
    figures: &HashMap<String, AvatarFigure>,
) -> Option<usize> {
    // `FUN_0042f870(1, 0)` sets current frame word 1; the draw path
    // subtracts one (record 0). VA `0x4a3730` / `0x42f870`,
    // `ev_90a2ae1e7e5e8fb8ed6e15e7dd14bd47131ff0c0dab458eb7877bd781a5cc891`,
    // `ev_560bbf0787657b5583f36d94bb1fe27229102e622b6249bc0c823598caf02b0e`.
    const MARK_RECORD: usize = 0;
    if placed.code != MYROOM_PCROOMMARK_CODE || !myroom_pc_room_mark_kept(placed, pass_word) {
        return None;
    }
    let sprite = placed.sprite.as_deref()?;
    figures.get(sprite)?.layer(MARK_RECORD).map(|_| MARK_RECORD)
}

/// Hover face of a multi-frame MyRoom button body: record 0, the
/// full-colour body the exe mounts over the baked dim rest plate
/// while the pointer hovers the control (planet pin, `docs/hover.md`
/// #361; the room MYROOM button hover matches frame 0 at 100%).
/// Writer-confirmed mechanism (2026-12-09 audit): the generic
/// control hover-enter arm `FUN_004f6fd0` (VA `0x4f6fd0`, file
/// `0xf6fd0`; REA `ev_4cfcf075…`) writes the current frame word as
/// rest + 1 (`FUN_0042f850`, file `0x2f850`) for kind-0 controls
/// such as the MyRoom buttons, and the hover-leave arm
/// `FUN_004f7130` (file `0xf7130`) restores the rest word
/// (`FUN_0042f810`, file `0x2f810`); the rest word itself is set by
/// the mode setter `FUN_0042f5a0` (file `0x2f5a0`; REA
/// `ev_ba8b5f51…`). With rest 0, hover mounts frame arg 1 = layer
/// 0, which is this selector's return. The rest stack omits these
/// bodies entirely (see `myroom_button_body_code`), so this frame
/// only ever repaints on hover. `None` for single-frame bodies and
/// missing sprites.
#[must_use]
pub fn myroom_button_hover_frame(
    placed: &ScenePlacement,
    figures: &HashMap<String, AvatarFigure>,
) -> Option<usize> {
    let sprite = placed.sprite.as_deref()?;
    figures.get(sprite)?.len().gt(&1).then_some(0)
}

/// Avatar room: staged bound art, flat card fallback.
/// Slot images name no bodies and captions join nowhere, so figures
/// alone paint — no slot icons, captions, or selection state.
pub fn paint_myroom_scene(frame: &mut Frame<'_>, art: &SceneArt) {
    art.paint_backdrop(frame, Screen::Myroom);
}

/// Equipment wells over the staged `0X15600013..22` rects: each
/// worn 2001 word carries its item record byte `+0x18`, and that byte
/// names the well (state entry `FUN_004a3730`, EV `ev_004adf63…`,
/// file `0xa3730`). The earlier ordinal join in `ee8aa26` only holds
/// when those bytes follow array order; the contradiction is pinned
/// in `docs/myroom.md`. `worn` is the resolved (well, item id) run.
/// The row's shop icon (sprite slot 0, never worn) inks the well.
/// No word, row, portrait, or staged well means no ink — no fallback
/// art or literal geometry (ADR-0003).
pub fn paint_myroom_slot_icons(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    worn: &[(u8, u32)],
    portraits: &HashMap<u32, AvatarFigure>,
) {
    for (well, item_id) in worn {
        let Some(portrait) = portraits.get(item_id) else {
            continue;
        };
        let Some(code) = crate::screens::side::myroom_well_code_for_slot(*well) else {
            continue;
        };
        let Some(placed) = placements.iter().find(|placed| placed.code == code) else {
            continue;
        };
        let rect = scale_rect_to_frame(&placed.rect, frame.w, frame.h);
        portrait.paint_visible_centered(frame, &rect, frame.w, frame.h, 0);
    }
}

/// Avatar-room rows and captions over staged placements: bag names
/// into the `MYBAGITEM` rects, gift names into the `GIFTBOX_EX`
/// rects, identity/gift strings into their TEXT rects, and the
/// archive's `Myroom_MybagSelect.oji` frame body centered on the
/// selected populated cell of the active lower tab (bag or gifts);
/// a blank cell paints no frame (exe2 empty-bag pack). Slot presses
/// only record the cursor:
/// the exe3 pack `25c5997e…` pins a hair-slot press after a bag pick
/// leaving the bag rows and cell frame unchanged (story #23).
/// The frame body and its `.bnd` placement are archive-pinned;
/// centering it on a picked cell is ours-by-design (`docs/myroom.md`
/// OPEN 8). Without staged art no stand-in paints.
/// Everything rides staged `.bnd` rects in file order; without
/// staged rows nothing paints (no fallback geometry is invented).
#[allow(clippy::too_many_arguments)]
pub fn paint_myroom_data(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
    state: MyRoomState,
    bag_names: &[String],
    gift_names: &[String],
    captions: &[(u32, String)],
) {
    for (code, text) in captions {
        if text.is_empty() {
            continue;
        }
        // The three cash cells are blank in the v3 exe frame while
        // the shared wallet holds zero. Keep the caption source but
        // do not ink an invented zero over the staged plate.
        let cash_cell = matches!(
            *code,
            MYROOM_O2CASH_CODE | MYROOM_MUSICCASH_CODE | MYROOM_ITEMCASH_CODE
        );
        if cash_cell && text == "0" {
            continue;
        }
        if let Some(placed) = placements.iter().find(|placed| placed.code == *code) {
            if matches!(*code, MYROOM_MGAME_MONEY_CODE | MYROOM_O2JAM_MONEY_CODE) {
                // The G/W values sit at the right edge of their
                // staged cells in the 7.55 pair (v3 myroom frame).
                paint_wallet_numeral_digits(frame, placed.rect, text);
            } else {
                paint_text_into_rect(frame, placed.rect, text, CP949_INK);
            }
        }
    }
    match state.lower_tab() {
        MyRoomLowerTab::Bag => {
            paint_myroom_cells(frame, placements, bag_names, MYROOM_BAG_FIRST_CODE);
            let picked = populated_cell_index(state.bag_cell(), bag_names)
                .and_then(|cell| myroom_cell_placement(placements, MYROOM_BAG_FIRST_CODE, cell))
                .map(|placed| placed.rect);
            if let Some(rect) = picked {
                paint_myroom_selection(frame, placements, figures, &rect);
            }
        }
        MyRoomLowerTab::Gifts => {
            paint_myroom_cells(frame, placements, gift_names, MYROOM_GIFT_FIRST_CODE);
            let picked = populated_cell_index(state.gift_cell(), gift_names)
                .and_then(|cell| myroom_cell_placement(placements, MYROOM_GIFT_FIRST_CODE, cell))
                .map(|placed| placed.rect);
            if let Some(rect) = picked {
                paint_myroom_selection(frame, placements, figures, &rect);
            }
        }
    }
}

/// Keep only a selection whose staged row actually carries a name.
/// The exe2 empty-cell pack paints no frame on a blank row.
fn populated_cell_index(selected: Option<usize>, names: &[String]) -> Option<usize> {
    let index = selected?;
    names
        .get(index)
        .is_some_and(|name| !name.is_empty())
        .then_some(index)
}

/// Paint the archive selection frame over one staged cell rect.
/// The frame's sprite and `.bnd` placement come from the
/// `MYBAGSELECT` control; its size comes from the decoded record.
/// The destination is centered on the staged cell — no literal
/// geometry and no amber fill.
fn paint_myroom_selection(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
    cell: &Rect,
) {
    paint_selection_frame_over_cell(frame, placements, figures, MYROOM_SELECT_CODE, cell);
}

/// [`paint_myroom_selection`] for any scene's bag-select control:
/// the shop's `SHOP_MYBAGSELECT_CODE` mounts the same archive
/// frame body over its picked bag cell (its staged `.bnd` rect is
/// the dead (0,0,86,69) the generic pass must never paint).
pub(crate) fn paint_selection_frame_over_cell(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
    select_code: u32,
    cell: &Rect,
) {
    let Some(selection) = placements.iter().find(|placed| placed.code == select_code) else {
        return;
    };
    let Some(sprite) = selection.sprite.as_deref() else {
        return;
    };
    let Some(layer) = figures.get(sprite).and_then(|figure| figure.layer(0)) else {
        return;
    };
    let (Ok(frame_w), Ok(frame_h)) = (u32::try_from(layer.image.w), u32::try_from(layer.image.h))
    else {
        return;
    };
    let view = ScenePlacement {
        rect: centered_frame_rect(cell, frame_w, frame_h),
        ..selection.clone()
    };
    paint_placement_layer(frame, &view, figures, 0, true, None);
}

/// Center the selection frame on a staged cell, using only that
/// cell's rect and the sprite's stored dimensions.
fn centered_frame_rect(cell: &Rect, frame_w: u32, frame_h: u32) -> Rect {
    let cell_half_w = i32::try_from(cell.w / 2).unwrap_or(0);
    let cell_half_h = i32::try_from(cell.h / 2).unwrap_or(0);
    let frame_half_w = i32::try_from(frame_w / 2).unwrap_or(0);
    let frame_half_h = i32::try_from(frame_h / 2).unwrap_or(0);
    Rect {
        x: cell.x + cell_half_w - frame_half_w,
        y: cell.y + cell_half_h - frame_half_h,
        w: frame_w,
        h: frame_h,
    }
}

/// One row cell by position within its staged family run (bag and
/// gift cells count in staged file order, the same order the click
/// dispatch counts — painter and clicker share the cells).
fn myroom_cell_placement(
    placements: &[ScenePlacement],
    first: u32,
    index: usize,
) -> Option<&ScenePlacement> {
    let mut seen = 0usize;
    for placed in placements {
        let is_cell = myroom_action_for_code(placed.code).is_some_and(|action| match action {
            MyRoomAction::PickBagCell(_) => first == MYROOM_BAG_FIRST_CODE,
            MyRoomAction::PickGiftCell(_) => first == MYROOM_GIFT_FIRST_CODE,
            _ => false,
        });
        if !is_cell {
            continue;
        }
        if seen == index {
            return Some(placed);
        }
        seen += 1;
    }
    None
}

/// Row strings into one staged cell family in file order: the
/// `n`th string paints the `n`th staged cell rect. Extra strings
/// paint nowhere; missing strings leave later cells blank.
fn paint_myroom_cells(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    names: &[String],
    first: u32,
) {
    let cells: Vec<&ScenePlacement> = {
        let mut cells = Vec::new();
        let mut index = 0usize;
        while let Some(placed) = myroom_cell_placement(placements, first, index) {
            cells.push(placed);
            index += 1;
        }
        cells
    };
    for (placed, name) in cells.iter().zip(names.iter()) {
        if !name.is_empty() {
            paint_text_into_rect(frame, placed.rect, name, CP949_INK);
        }
    }
}

/// Avatar-room portrait: the staged worn figure center-stage in
/// its staged AVATAR rect (`MYROOM_AVATAR_CODE`), breathing on the
/// paint clock through the #193 per-run pipeline
/// (`AvatarFigure::paint_visible_centered`). Without a staged figure
/// or rect the slot stays empty — art alone, never a fallback pose.
pub fn paint_myroom_figure(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figure: Option<&AvatarFigure>,
    now_ms: u64,
) {
    let (Some(figure), Some(slot)) = (
        figure,
        placements
            .iter()
            .find(|placed| placed.code == MYROOM_AVATAR_CODE),
    ) else {
        return;
    };
    let slot = scale_rect_to_frame(&slot.rect, frame.w, frame.h);
    figure.paint_visible_centered(frame, &slot, frame.w, frame.h, now_ms);
}

#[cfg(test)]
mod myroom_paint_tests {
    use super::*;

    /// `FUN_004f6fd0` calls `FUN_0042f850` on hover, setting current
    /// frame word to rest+1 (`FUN_0042fff0` paints record word-1).
    /// `EV_HOVER` (`ev_4cd5b8bcb434b1e3b695922136c6e4282873325dc4a07a6b78bd8de2f36db731`),
    /// `EV_FRAME` (`ev_560bbf0787657b5583f36d94bb1fe27229102e622b6249bc0c823598caf02b0e`).
    /// Seam: pure frame selector for both MyRoom backdrop arms; a
    /// two-frame body resolves record 0, single-frame/missing keep the
    /// normal stack.
    #[test]
    fn myroom_button_hover_frame_selects_record_zero_only_for_multi_frame_bodies() {
        let layer = |word: u16| crate::avatar::FigureLayer {
            image: o2jam_render::Rgb555Image::decode(
                &[word.to_le_bytes(), word.to_le_bytes()].concat(),
                2,
                1,
            )
            .expect("probe layer decodes"),
            dx: 0,
            dy: 0,
            colorkey: 0x7D5F,
            covered: Vec::new(),
        };
        let mut button = AvatarFigure::default();
        button.push_layer(layer(1));
        button.push_layer(layer(2));
        let mut backdrop = AvatarFigure::default();
        backdrop.push_layer(layer(3));
        let figures: HashMap<String, AvatarFigure> = [
            ("Button.ojs".to_owned(), button),
            ("Backdrop.ojs".to_owned(), backdrop),
        ]
        .into_iter()
        .collect();
        let placed = |sprite: Option<&str>| ScenePlacement {
            role: crate::avatar::PlacementRole::Single,
            id: String::new(),
            code: MYROOM_SELECT_CODE,
            sprite: sprite.map(str::to_owned),
            rect: Rect {
                x: 41,
                y: 307,
                w: 99,
                h: 23,
            },
        };
        assert_eq!(
            myroom_button_hover_frame(&placed(Some("Button.ojs")), &figures),
            Some(0),
            "multi-frame button body mounts frame 0 on hover"
        );
        assert_eq!(
            myroom_button_hover_frame(&placed(Some("Backdrop.ojs")), &figures),
            None,
            "single-frame body keeps the normal stack"
        );
        assert_eq!(
            myroom_button_hover_frame(&placed(Some("Missing.ojs")), &figures),
            None,
            "missing sprite paints nothing"
        );
        assert_eq!(
            myroom_button_hover_frame(&placed(None), &figures),
            None,
            "sprite-less placement paints nothing"
        );
    }

    /// Live chain: main.rs::run_play -> setup_online ->
    /// stage_online_identity -> ScreenGame::set_myroom_character /
    /// set_myroom_items -> OnlineSession::paint -> ScreenGame::paint_at
    /// -> paint_side -> paint_myroom_overlay -> paint_myroom_data ->
    /// paint_wallet_numeral_digits -> paint_measured_text_cell.
    /// OPEN DEVIATION: the height/first-row numbers are capture-pinned
    /// from the v3 exe pair (`~/scratch/paired-shots-v3/states/myroom/exe.png`),
    /// not a static text-metric read. Next evidence step: pin the exe
    /// GDI text-metric cell or a qualified capture.
    #[test]
    fn myroom_wallet_digits_ink_height_and_first_row_match_the_exe() {
        // Live caller chain: main.rs::run_play -> setup_online ->
        // stage_online_identity -> ScreenGame::set_myroom_character /
        // set_myroom_items -> OnlineSession::paint (GameLoop) ->
        // ScreenGame::paint_at -> paint_side -> paint_myroom_overlay ->
        // paint_myroom_data -> paint_wallet_numeral_digits ->
        // paint_measured_text_cell.
        // Exe: `~/scratch/paired-shots-v3/states/myroom/exe.png`,
        // crop (738,422)-(781,433); the scan window starts on the
        // blue G-cell background above the crop.
        use crate::screens::game::ScreenGame;
        use crate::screens::paint::text_ink::ink_block;
        use crate::screens::side::SideScreen;
        use crate::staging::{read_install_archives, stage_state, StageContext, State};
        use crate::{GameLoop, MenuKey, Screen};
        use o2jam_file::data_root::install_root;
        use o2jam_net::CharacterInfo;
        use o2jam_render::{Frame, NATIVE_HEIGHT, NATIVE_WIDTH};

        let root = install_root();
        let installed = read_install_archives(&root);
        let Some(archive) = installed.interface.as_deref() else {
            println!("SKIP myroom_wallet_digits_ink_height_and_first_row_match_the_exe: install-root absent");
            return;
        };
        let Some(art) = stage_state(archive, State::MyRoom, StageContext::default()).art else {
            println!(
                "SKIP myroom_wallet_digits_ink_height_and_first_row_match_the_exe: no MyRoom art"
            );
            return;
        };
        let mut game = ScreenGame::new();
        game.set_myroom_items(o2jam_file::AvatarItemTable { rows: Vec::new() });
        game.set_myroom_character(CharacterInfo {
            gem: 15_533,
            ..CharacterInfo::default()
        });
        assert!(game.enter_screen(Screen::Planet), "Planet entry");
        game.menu_key(MenuKey::Back, true);
        game.click_planet(386, 88);
        game.menu_key(MenuKey::Confirm, true);
        assert_eq!(game.screen(), Screen::Room, "confirm enters the lobby");
        game.load_side_scene(art.placements, art.figures);
        assert!(game.visit_side(SideScreen::MyRoom), "MyRoom side visit");

        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let height = usize::try_from(NATIVE_HEIGHT).expect("native height fits usize");
        let mut pixels = vec![0_u32; width * height];
        game.paint_at(
            &mut Frame {
                buf: &mut pixels,
                w: width,
                h: height,
            },
            0,
        );
        let block = ink_block(&pixels, width, [738, 420, 782, 435]);
        assert_eq!(
            block.h,
            11,
            "exe h11 from myroom/exe.png; ours h{} w{} first row {}",
            block.h,
            block.w,
            block.first_row()
        );
        assert_eq!(
            block.first_row(),
            422,
            "exe first row 422; ours h{} w{} first row {}",
            block.h,
            block.w,
            block.first_row()
        );
        assert_ne!(
            block.w, 43,
            "OPEN width: exe w43; ours w{} (modern face advance)",
            block.w
        );
    }

    /// Live chain: `paint_side` -> `paint_myroom_overlay` ->
    /// `paint_myroom_data`. OPEN DEVIATION: the right-aligned ink and
    /// blank zero cash cells are capture-pinned from the v3 exe pair
    /// (`(685,421,95,13)` and `(705,478/500/522,74,12)`); no static
    /// layout rule is read. Next evidence step: exe text-layout read or
    /// qualified capture.
    #[test]
    fn wallet_values_right_align_and_zero_cash_cells_stay_blank() {
        let placements = [
            ScenePlacement {
                role: crate::avatar::PlacementRole::Single,
                id: String::new(),
                code: MYROOM_MGAME_MONEY_CODE,
                sprite: None,
                rect: Rect {
                    x: 685,
                    y: 421,
                    w: 95,
                    h: 13,
                },
            },
            ScenePlacement {
                role: crate::avatar::PlacementRole::Single,
                id: String::new(),
                code: MYROOM_O2CASH_CODE,
                sprite: None,
                rect: Rect {
                    x: 705,
                    y: 478,
                    w: 74,
                    h: 12,
                },
            },
        ];
        let captions = [
            (MYROOM_MGAME_MONEY_CODE, "15533".to_owned()),
            (MYROOM_O2CASH_CODE, "0".to_owned()),
        ];
        let mut buf = vec![0_u32; 800 * 600];
        paint_myroom_data(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &placements,
            &HashMap::new(),
            MyRoomState::new(),
            &[],
            &[],
            &captions,
        );
        assert!((750..775).any(|col| buf[430 * 800 + col] != 0));
        assert!((700..710).all(|col| buf[484 * 800 + col] == 0));
    }
}
