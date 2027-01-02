//! Key-tab caption painting: the bound DIK selects one frame of the
//! staged `OptionKey_Keytext.ojs` atlas (#715).
//!
//! Exe pin (7.55 `OTwo.exe`, SHA-256
//! `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`):
//! a 37-byte DIK-order array at dialog `+0x198` is filled by
//! `0x438080`; `0x439230` finds a bound DIK's index; `0x439000` /
//! `0x439780` repaint with frame `index + 1` and three origin classes.
//! `Interface1.opi` sha256
//! `d66541198965d622ff0177b306d916885ae4d64ae07b2c2264fcbdd850d50584`
//! carries the 37 glyph records; capture `play-04-key1-bound` matches
//! rec12 ("A") after a rebind from rec34 ("L Shift").
//!
//! Every record of this sheet that is a FRAME is painted alone, the way
//! the exe's image controls work (`FUN_00438080`, VA `0x438080`, file
//! `0x38080`): `Dialog_Option_Key.ojs` records 0/1 are the 3-key and
//! 7-key sheets (`FUN_004383d0`, VA `0x4383d0`, sets the backdrop frame
//! to 1 or 2), `OptionKey_Select_3Key.ojs` and `OptionKey_Select.ojs`
//! carry one selection frame per slot (the same dispatcher sets the
//! select image frame to the selected slot), and the `OptionKey_3Keydown`
//! / `OptionKey_Keydown` key-test panels are hidden at rest
//! (`FUN_00438080` hides both; `FUN_004392d0`, VA `0x4392d0`, shows one
//! only while a key is held for the key test). Painting every record
//! instead stacked both mode sheets, every lane box and the panel pad
//! art on each other — the owner's overlap (#1283).

use super::super::paint::{
    dialog_origin, paint_dialog_scene_frames, paint_planet_options, FrameChoice, SceneArt,
};
use super::super::side::PlanetOptionTab;
use super::options_key_mode::{caption_lane, is_visible, select_code};
use crate::avatar::ScenePlacement;
use o2jam_render::{blit_rgb555, Frame, Rect};

/// The mode-variant sheet: record 0 is the 3-key face, record 1 the
/// 7-key face (`FUN_004383d0` requests backdrop frames 1 and 2).
const KEY_SHEET_SPRITE: &str = "Dialog_Option_Key.ojs";
const KEY_CAPTION_SPRITE: &str = "OptionKey_Keytext.ojs";
/// The note-panel back body (`0x25500002`). Its two records repeat the
/// sheet's own 3-key / 7-key note band, and the exe's rest frame shows
/// the SHEET's words there, so the back body stays under the opaque
/// sheet (it is scenery, not a face).
const KEY_BACK_SPRITE: &str = "OptionKey_Back.ojs";
/// The lit key-test panels, one per key-count family. Both are hidden
/// while key test is unchecked: the sheet's own face already bakes the
/// pads and plates (`FUN_00438080` hides both at init).
const KEY_TEST_PANEL_SPRITES: [&str; 2] = ["OptionKey_3Keydown.ojs", "OptionKey_Keydown.ojs"];
/// The checked key-test body. The sheet authors no unchecked face:
/// the empty box is baked into the backdrop.
const KEY_TEST_CHECK_SPRITE: &str = "OptionKey_Checkbox.ojs";

/// Bound lane DIKs and armed lane for one Key-tab repaint.
#[derive(Debug, Clone, Copy)]
pub(super) struct KeyCaptions {
    /// Raw `KEY_n` DIK codes (the exe's `+0x345..+0x34b` equivalents).
    /// Both key-count families read these shared lanes per spec #314
    /// story 6; the exe's separate 3-key default set (LShift/RShift/
    /// Enter in capture `play-02`) stays OPEN.
    pub(super) lane_dik: [u8; crate::options::OPTION_LANES],
    /// Which key-count family staged art shows.
    pub(super) three_key: bool,
    /// Lane armed for a rebind, if any.
    pub(super) armed_lane: Option<usize>,
}

/// Paint the Key tab: the sheet in the exe's one-frame-per-control
/// rule, then one bound glyph per visible lane button.
pub(super) fn paint_option_key_tab(
    frame: &mut Frame<'_>,
    art: Option<&SceneArt>,
    captions: KeyCaptions,
    settings: &crate::options::OptionsSettings,
) {
    let Some(art) = art.filter(|art| art.has_figures()) else {
        paint_planet_options(frame, art, PlanetOptionTab::Key, settings);
        return;
    };
    paint_key_sheet(frame, art, captions, settings.key_test());
    paint_key_area(frame, art, captions);
}

/// May the generic dialog frame-state stand-in repaint this Key-sheet
/// control on hover (record 0) or press (record 1)? Only a control the
/// sheet paints as a plain body (`FrameChoice::All`) is a button; every
/// state control (sheet face, back band, selection frames, bound
/// captions, key-test panels, check body) keeps the frame the sheet
/// rule chose. The exe's key-sheet painters read no hover state
/// (#314 pin P3); repainting a state control with record 0/1 showed
/// the other family's frame and a stray glyph (#1326).
pub(super) fn key_sheet_control_is_button_body(
    placed: &ScenePlacement,
    captions: KeyCaptions,
    key_test: bool,
) -> bool {
    matches!(
        key_sheet_frame(placed, captions, key_test),
        FrameChoice::All
    )
}

fn paint_key_area(frame: &mut Frame<'_>, art: &SceneArt, captions: KeyCaptions) {
    paint_bound_captions(frame, art, captions);
}

/// Paint the sheet under the exe's per-control frame rule.
fn paint_key_sheet(frame: &mut Frame<'_>, art: &SceneArt, captions: KeyCaptions, key_test: bool) {
    paint_dialog_scene_frames(frame, art, |placed| {
        key_sheet_frame(placed, captions, key_test)
    });
}

/// Which record of one staged control shows in the current mode.
fn key_sheet_frame(placed: &ScenePlacement, captions: KeyCaptions, key_test: bool) -> FrameChoice {
    if !is_visible(placed.code, captions.three_key) {
        return FrameChoice::Hidden;
    }
    let Some(sprite) = placed.sprite.as_deref() else {
        return FrameChoice::All;
    };
    match sprite {
        // The atlas stacks 37 glyph frames at one anchor: the caption
        // pass paints exactly the bound one.
        KEY_CAPTION_SPRITE => FrameChoice::Hidden,
        // The back body repeats the sheet's note band; the sheet is
        // opaque over it, so it never shows.
        KEY_BACK_SPRITE => FrameChoice::Hidden,
        // Key-test bodies: the exe hides them while key test is off.
        _ if !key_test && (is_key_test_panel(sprite) || sprite == KEY_TEST_CHECK_SPRITE) => {
            FrameChoice::Hidden
        }
        // Checked key test mounts the one-record check body (owner
        // frame arg 1 -> record 0); its setup leaves frame 0 hidden.
        KEY_TEST_CHECK_SPRITE => FrameChoice::At(0),
        KEY_SHEET_SPRITE => FrameChoice::At(mode_frame_index(captions.three_key)),
        _ if placed.code == select_code(captions.three_key) => captions
            .armed_lane
            .filter(|_| !key_test)
            .map_or(FrameChoice::Hidden, FrameChoice::At),
        _ => FrameChoice::All,
    }
}

/// Is this sprite a key-test panel (one per key-count family)?
fn is_key_test_panel(sprite: &str) -> bool {
    KEY_TEST_PANEL_SPRITES.contains(&sprite)
}

/// Backdrop record for one key-count family: the sheet's 3-key face is
/// record 0 and its 7-key face record 1, which the exe requests as
/// frames 1 and 2 (`FUN_004383d0`).
const fn mode_frame_index(three_key: bool) -> usize {
    if three_key {
        0
    } else {
        1
    }
}

/// Paint the active family's captions at their exe offset class.
fn paint_bound_captions(frame: &mut Frame<'_>, art: &SceneArt, captions: KeyCaptions) {
    let Some(figure) = art.figures.get(KEY_CAPTION_SPRITE) else {
        return;
    };
    let origin = dialog_origin(&art.placements);
    for placed in &art.placements {
        let Some(lane) = caption_lane(placed.code, captions.three_key) else {
            continue;
        };
        let Some(dik) = captions.lane_dik.get(lane) else {
            continue;
        };
        let Some(glyph) = glyph_index(*dik) else {
            continue;
        };
        let Some(layer) = figure.layer(glyph) else {
            continue;
        };
        let (x, y) = glyph_origin(&placed.rect, glyph, captions.three_key);
        blit_rgb555(
            frame,
            &layer.image.view(),
            origin.0 + x,
            origin.1 + y,
            Some(layer.colorkey),
        );
    }
}

/// Array index for a bound DIK (`0x439230`; `None` is the exe's
/// not-found sentinel, which never repaints a caption).
fn glyph_index(dik: u8) -> Option<usize> {
    crate::options::EXE_KEY_TABLE
        .iter()
        .position(|entry| *entry == dik)
}

/// Whether the exe accepts a pressed DIK for a rebind in this mode.
/// Both rebind readers refuse a DIK outside the 37-byte table
/// (`FUN_00439230` returns its not-found sentinel); the 7-key reader
/// also refuses index 36, so Enter (DIK `0x1c`) binds only in 3-key
/// mode (`FUN_00438e80` index < `0x24` versus `FUN_004395e0` < `0x25`).
pub(super) fn is_rebindable_dik(dik: u8, three_key: bool) -> bool {
    glyph_index(dik).is_some_and(|index| three_key || index < ENTER_GLYPH_INDEX)
}

/// Atlas index of Enter, the one key the 7-key rebind refuses.
const ENTER_GLYPH_INDEX: usize = 36;

/// Exe caption origin classes (`0x439000` / `0x439780`): the three
/// wide keys use the control origin, Space shifts down 6 px, and
/// Enter uses the control origin only in 3-key mode.
fn glyph_origin(rect: &Rect, glyph: usize, three_key: bool) -> (i32, i32) {
    match glyph {
        0x21 | 0x22 => (rect.x, rect.y),
        0x23 => (rect.x, rect.y + 6),
        0x24 if three_key => (rect.x, rect.y),
        0x24 => (rect.x, rect.y + 6),
        _ => (rect.x + 4, rect.y + 4),
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::side::{
        OPTION_KEY_3KEY_FIRST, OPTION_KEY_3KEY_MODE, OPTION_KEY_7KEY_MODE, OPTION_KEY_LANE_FIRST,
        OPTION_KEY_TEST,
    };
    use super::super::{PlanetModal, ScreenGame};
    use super::*;
    use crate::avatar::FigureLayer;
    use crate::staging::{stage_dialog, Dialog, StageContext};
    use crate::{GameLoop, MenuKey};

    const ART_ORIGIN: (i32, i32) = (217, 42);

    fn interface_archive() -> Option<Vec<u8>> {
        std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../install-root/O2Jam/Image/Interface1.opi"),
        )
        .ok()
    }

    fn key_art() -> Option<SceneArt> {
        let archive = interface_archive()?;
        let staged = stage_dialog(&archive, Dialog::PlanetOption, StageContext::default())
            .art
            .expect("KEY sheet stages with real bytes");
        Some(SceneArt {
            placements: staged.placements,
            figures: staged.figures,
        })
    }

    fn bound_lanes(first: u8) -> [u8; crate::options::OPTION_LANES] {
        let mut lanes = [0u8; crate::options::OPTION_LANES];
        lanes[0] = first;
        lanes
    }

    fn glyph_mismatches(buf: &[u32], layer: &FigureLayer, at: (i32, i32)) -> usize {
        let mut expected = vec![0u32; 800 * 600];
        blit_rgb555(
            &mut Frame {
                buf: &mut expected,
                w: 800,
                h: 600,
            },
            &layer.image.view(),
            at.0,
            at.1,
            Some(layer.colorkey),
        );
        expected
            .iter()
            .zip(buf)
            .filter(|(want, painted)| **want != 0 && **want != **painted)
            .count()
    }

    fn paint_key_tab(art: &SceneArt, captions: KeyCaptions) -> Vec<u32> {
        let mut buf = vec![0u32; 800 * 600];
        paint_option_key_tab(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            Some(art),
            captions,
            &crate::options::OptionsSettings::default(),
        );
        buf
    }

    /// `FUN_00438080` / `FUN_00439000` (VA `0x438080` / `0x439000`, ev_9e89badf0ba342ecc06bb64645702ae17c569aa10b77972777828c30eda55283,
    /// ev_202c15d97dfe7cb69310070aec6721618c4bafeccfdf0bc739f996edac106de9); seam: glyph origin/texture class is the painter contract.
    #[test]
    fn three_key_button_paints_the_bound_shift_glyph_at_the_captured_origin() {
        let Some(art) = key_art() else {
            println!("SKIP three_key_button_paints_the_bound_shift_glyph_at_the_captured_origin: install-root absent");
            return;
        };
        // Capture play-02: 3KEY_1 = L Shift (DIK 0x2A), rec34 at
        // rect-local (101,294) + the 3 px art-origin split.
        let buf = paint_key_tab(
            &art,
            KeyCaptions {
                lane_dik: bound_lanes(0x2A),
                three_key: true,
                armed_lane: None,
            },
        );
        let figure = art
            .figures
            .get(KEY_CAPTION_SPRITE)
            .expect("key glyph atlas stages");
        let layer = figure.layer(34).expect("L Shift glyph decodes");
        assert_eq!(
            glyph_mismatches(&buf, layer, (318, 336)),
            0,
            "3KEY_1 must paint rec34 at the capture's art origin"
        );
    }

    /// `FUN_00439000` (VA `0x439000`, ev_202c15d97dfe7cb69310070aec6721618c4bafeccfdf0bc739f996edac106de9): seam painter test
    /// (the one-glyph repaint after a bind is the whole behavior).
    #[test]
    fn seven_key_button_repaints_the_new_glyph_after_a_rebind() {
        let Some(art) = key_art() else {
            println!(
                "SKIP seven_key_button_repaints_the_new_glyph_after_a_rebind: install-root absent"
            );
            return;
        };
        // Capture play-04: a rebind to A (DIK 0x1E) puts rec12 at the
        // key button rect (89,304) + (4,4), the default offset class.
        let before = paint_key_tab(
            &art,
            KeyCaptions {
                lane_dik: bound_lanes(0x1F),
                three_key: false,
                armed_lane: None,
            },
        );
        let after = paint_key_tab(
            &art,
            KeyCaptions {
                lane_dik: bound_lanes(0x1E),
                three_key: false,
                armed_lane: None,
            },
        );
        let figure = art
            .figures
            .get(KEY_CAPTION_SPRITE)
            .expect("key glyph atlas stages");
        let layer = figure.layer(12).expect("A glyph decodes");
        assert_eq!(
            glyph_mismatches(&after, layer, (310, 350)),
            0,
            "KEY1 must repaint rec12 at rect (89,304) + (4,4)"
        );
        let old_glyph = figure.layer(13).expect("S glyph decodes");
        assert_eq!(
            glyph_mismatches(&before, old_glyph, (310, 350)),
            0,
            "KEY1 shows the old S glyph before the rebind"
        );
        assert!(
            glyph_mismatches(&after, old_glyph, (310, 350)) > 0,
            "the old glyph must disappear after the rebind"
        );
    }

    /// `FUN_004383d0` selector `0x25500007` frame write (VA `0x4383d0`, ev_9e89badf0ba342ecc06bb64645702ae17c569aa10b77972777828c30eda55283);
    /// seam: one selection record per slot is the painter rule.
    #[test]
    fn selected_slot_paints_the_exe_selection_frame_alone() {
        let Some(art) = key_art() else {
            println!(
                "SKIP selected_slot_paints_the_exe_selection_frame_alone: install-root absent"
            );
            return;
        };
        let rest = paint_key_tab(
            &art,
            KeyCaptions {
                lane_dik: bound_lanes(0x1F),
                three_key: false,
                armed_lane: None,
            },
        );
        let selected = paint_key_tab(
            &art,
            KeyCaptions {
                lane_dik: bound_lanes(0x1F),
                three_key: false,
                armed_lane: Some(0),
            },
        );
        // The 7-key selection sprite authors one frame per slot; the
        // exe's dispatcher shows the selected slot's frame alone
        // (`FUN_004383d0`, control `0x25500007`).
        let figure = art
            .figures
            .get("OptionKey_Select.ojs")
            .expect("the selection frames stage");
        let first = figure.layer(0).expect("slot 1 frame decodes");
        let first_at = (ART_ORIGIN.0 + first.dx, ART_ORIGIN.1 + first.dy);
        let first_pixel = first_at.1 as usize * 800 + first_at.0 as usize;
        let (r, g, b) = o2jam_render::expand_rgb555(first.image.words[0]);
        let frame_ink = o2jam_render::pack_xrgb(r, g, b);
        assert_eq!(
            selected[first_pixel], frame_ink,
            "the selected slot shows its selection frame"
        );
        assert_ne!(
            rest[first_pixel], frame_ink,
            "no selection frame shows without a selected slot"
        );
        let last = figure.layer(6).expect("slot 7 frame decodes");
        let last_at = (ART_ORIGIN.0 + last.dx, ART_ORIGIN.1 + last.dy);
        assert_ne!(
            selected[last_at.1 as usize * 800 + last_at.0 as usize],
            frame_ink,
            "only the selected slot carries a selection frame"
        );
    }

    /// live chain: `ScreenGame::click_planet(729,580)` -> `PlanetModal::Options` -> `ScreenGame::paint_planet_modal`
    /// -> `options_key_labels::paint_option_key_tab`; exe `FUN_00439000` (ev_202c15d9…).
    #[test]
    fn gear_opened_key_tab_paints_the_bound_caption_through_the_live_modal() {
        // Live caller chain: gear click -> PlanetModal::Options ->
        // ScreenGame::paint_planet_modal -> this painter. The seam
        // guards above pin the frame math; this guard pins the wiring.
        let Some(art) = key_art() else {
            println!("SKIP gear_opened_key_tab_paints_the_bound_caption_through_the_live_modal: install-root absent");
            return;
        };
        let mut game = ScreenGame::new();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(729, 580);
        assert_eq!(game.planet_modal(), Some(PlanetModal::Options));
        game.load_planet_option_tab(
            PlanetOptionTab::Key,
            art.placements.clone(),
            art.figures.clone(),
        );
        game.switch_option_tab(PlanetOptionTab::Key);
        // The exe opens in 3K; this guard pins the seven-key caption
        // path, so select that family before rebinding KEY1.
        game.options_mut().set_three_key(false);
        game.options_mut()
            .rebind_lane(0, winit::keyboard::KeyCode::KeyA);
        let mut buf = vec![0u32; 800 * 600];
        game.paint_planet_modal(&mut Frame {
            buf: &mut buf,
            w: 800,
            h: 600,
        });
        let figure = art
            .figures
            .get(KEY_CAPTION_SPRITE)
            .expect("key glyph atlas stages");
        assert_eq!(
            glyph_mismatches(&buf, figure.layer(12).expect("A glyph decodes"), (310, 350)),
            0,
            "the live modal must paint the rebound A glyph"
        );
    }

    fn open_key_sheet(art: &SceneArt) -> ScreenGame {
        let mut game = ScreenGame::new();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(729, 580);
        assert_eq!(game.planet_modal(), Some(PlanetModal::Options));
        game.load_planet_option_tab(
            PlanetOptionTab::Key,
            art.placements.clone(),
            art.figures.clone(),
        );
        game.switch_option_tab(PlanetOptionTab::Key);
        game
    }

    /// Screen point on one staged control. `top_edge` picks a point
    /// that no overlapping lane rect also contains (3K rects sit
    /// partly on top of the 7K rects in `Interface1.opi`).
    fn staged_point(art: &SceneArt, code: u32, top_edge: bool) -> (i32, i32) {
        let placed = art
            .placements
            .iter()
            .find(|placed| placed.code == code)
            .expect("control is staged");
        let origin = dialog_origin(&art.placements);
        (
            origin.0 + placed.rect.x + half_width(&placed.rect),
            origin.1
                + placed.rect.y
                + if top_edge {
                    0
                } else {
                    half_height(&placed.rect)
                },
        )
    }

    fn half_width(rect: &Rect) -> i32 {
        i32::try_from(rect.w / 2).expect("staged rect fits a screen")
    }

    fn half_height(rect: &Rect) -> i32 {
        i32::try_from(rect.h / 2).expect("staged rect fits a screen")
    }

    fn click_staged(game: &mut ScreenGame, at: (i32, i32)) {
        game.ingest_snapshot(&crate::InputSnapshot::click_at(at.0, at.1));
    }

    fn paint_live_key_tab(game: &ScreenGame) -> Vec<u32> {
        let mut buf = vec![0u32; 800 * 600];
        game.paint_planet_modal(&mut Frame {
            buf: &mut buf,
            w: 800,
            h: 600,
        });
        buf
    }

    fn changed_outside_captions(before: &[u32], after: &[u32]) -> usize {
        (0..600)
            .flat_map(|y| (0..800).map(move |x| (x, y)))
            // Both caption rows and their glyph spill live inside
            // this band; only panels/selectors may change outside it.
            .filter(|(x, y)| !(295..510).contains(x) || !(330..390).contains(y))
            .filter(|(x, y)| {
                before[*y as usize * 800 + *x as usize] != after[*y as usize * 800 + *x as usize]
            })
            .count()
    }

    fn changed_in_rect(before: &[u32], after: &[u32], rect: &Rect) -> usize {
        let width = i32::try_from(rect.w).expect("staged rect fits a screen");
        let height = i32::try_from(rect.h).expect("staged rect fits a screen");
        (rect.y..rect.y + height)
            .flat_map(move |y| (rect.x..rect.x + width).map(move |x| (x, y)))
            .filter(|(x, y)| {
                before[*y as usize * 800 + *x as usize] != after[*y as usize * 800 + *x as usize]
            })
            .count()
    }

    /// live chain: `ScreenGame::click_planet(729,580)` -> `open_key_sheet` -> `paint_planet_modal`
    /// -> `options_key_labels::paint_option_key_tab`; exe `FUN_00438080` dispatches 3KEY with
    /// 3Key defaults (ev_9e89badf…, ev_0fd8cbe7ea3053cb0a74064b0b655449d87c56e02dae776cf6230b66864502c1).
    #[test]
    fn gear_opened_key_tab_seeds_the_exe_three_key_caption() {
        // Live caller chain: gear click -> PlanetModal::Options ->
        // ScreenGame::paint_planet_modal -> options_key_labels::paint_option_key_tab.
        // Exe constructor 0x438080 selects 3K; capture play-02 pins
        // 3KEY_1 = L Shift (rec34). Archives absent -> skip.
        let Some(art) = key_art() else {
            println!(
                "SKIP gear_opened_key_tab_seeds_the_exe_three_key_caption: install-root absent"
            );
            return;
        };
        let game = open_key_sheet(&art);
        assert!(
            game.options().three_key(),
            "the exe opens the Key sheet in 3K mode"
        );
        let painted = paint_live_key_tab(&game);
        let figure = art
            .figures
            .get(KEY_CAPTION_SPRITE)
            .expect("key glyph atlas stages");
        let l_shift = figure.layer(34).expect("L Shift glyph decodes");
        assert_eq!(
            glyph_mismatches(&painted, l_shift, (318, 336)),
            0,
            "3KEY_1 must show the pinned L Shift glyph on first open"
        );
    }

    /// `FUN_00438080` / `FUN_004383d0` show one frame per image control and read no hover
    /// state (VA `0x438080` / `0x4383d0`, ev_9e89badf…); live chain: modal paint `paint_option_key_tab`.
    #[test]
    fn hovering_a_sheet_gap_does_not_repaint_the_mode_face() {
        // #1295 B1: the key sheet backdrop (Dialog_Option_Key.ojs,
        // code 0x25100001) is scenery, not a control — when the
        // pointer rests in a gap between lane rects, the hover pass
        // must not repaint its record 0 (the 3-key face) over the
        // selected mode's face. Exe: FUN_00438080 shows image
        // controls as one frame; FUN_004383d0 sets the backdrop
        // frame from the selected mode.
        let Some(art) = key_art() else {
            println!(
                "SKIP hovering_a_sheet_gap_does_not_repaint_the_mode_face: install-root absent"
            );
            return;
        };
        let mut game = open_key_sheet(&art);
        let at_rest = paint_live_key_tab(&game);
        // A sheet gap: the sheet's own rect minus any control rect —
        // the backdrop answers there per dialog_control_code.
        let sheet_rect = art
            .placements
            .iter()
            .find(|placed| placed.sprite.as_deref() == Some(KEY_SHEET_SPRITE))
            .map(|placed| placed.rect)
            .expect("the key sheet stages a backdrop rect");
        let gap = (
            sheet_rect.x + i32::try_from(sheet_rect.w / 2).unwrap_or(0),
            sheet_rect.y + 2,
        );
        game.ingest_snapshot(&crate::InputSnapshot::motion_to(gap.0, gap.1));
        let hovered_frame = paint_live_key_tab(&game);
        // The mode-face probe pixel from the rest test: hover must not
        // change it (nor anything outside caption rows).
        assert_eq!(
            at_rest[243 * 800 + 314],
            hovered_frame[243 * 800 + 314],
            "hovering a sheet gap repainted the mode face (record 0 over it)"
        );
        let changed = (0..600)
            .flat_map(|y| (0..800).map(move |x| (x, y)))
            .filter(|&(x, y)| at_rest[y * 800 + x] != hovered_frame[y * 800 + x])
            .count();
        println!("hovering the sheet gap changed {changed} pixels");
        assert_eq!(changed, 0, "hovering scenery must repaint nothing");
    }

    /// `FUN_00438080` hides both key-test panels and `FUN_004383d0` sets backdrop frame 1 for 3K
    /// (VA `0x438080` / `0x4383d0`, ev_9e89badf…, ev_202c15d9…); live chain: modal paint.
    #[test]
    fn key_tab_rest_paints_the_three_key_sheet_face() {
        // The 3-key rest face is the SHEET's own record 0, not a
        // staged pad body: `FUN_00438080` (VA `0x438080`) hides both
        // key-test panels at init, and the v3 exe frame's pad pixels
        // equal record 0's words (#1283). Native (314,243) sits in the
        // sheet's black bar band.
        let Some(art) = key_art() else {
            println!("SKIP key_tab_rest_paints_the_three_key_sheet_face: install-root absent");
            return;
        };
        let game = open_key_sheet(&art);
        let painted = paint_live_key_tab(&game);
        let sheet = art.figures.get(KEY_SHEET_SPRITE).expect("sheet stages");
        let frame = sheet.layer(0).expect("3-key face decodes");
        let x = 314 - frame.dx;
        let y = 243 - frame.dy;
        let word = frame.image.words
            [usize::try_from(y).unwrap() * frame.image.w + usize::try_from(x).unwrap()];
        let (r, g, b) = o2jam_render::expand_rgb555(word);
        assert_eq!(
            painted[243 * 800 + 314],
            o2jam_render::pack_xrgb(r, g, b),
            "the 3-key sheet face owns the bar ink at rest"
        );
    }

    /// live chain: `ScreenGame::ingest_snapshot` -> `OptionsDialog::click_key_tab` -> `set_three_key`
    /// -> `paint_planet_modal` -> `paint_option_key_tab`; exe `FUN_004383d0` toggles mode and
    /// `FUN_00439000`/`FUN_00439780` select slot 1 (VA `0x4383d0`/`0x439000`/`0x439780`, ev_9e89badf…, ev_202c15d9…).
    #[test]
    fn key_mode_toggle_switches_the_painted_family_and_ignores_inactive_lanes() {
        // Live caller chain: pointer -> ScreenGame::ingest_snapshot ->
        // OptionsDialog::click -> click_key_tab -> set_three_key ->
        // paint_planet_modal -> paint_option_key_tab -> paint_dialog_scene.
        // Exe toggle handler 0x4383d0 swaps control groups. Archives absent -> skip.
        let Some(art) = key_art() else {
            println!("SKIP key_mode_toggle_switches_the_painted_family_and_ignores_inactive_lanes: install-root absent");
            return;
        };
        let mut game = open_key_sheet(&art);
        let three_key_buffer = paint_live_key_tab(&game);

        click_staged(&mut game, staged_point(&art, OPTION_KEY_7KEY_MODE, false));
        assert!(!game.options().three_key(), "7KEY switches the mode");
        let seven_key_buffer = paint_live_key_tab(&game);
        assert!(
            changed_outside_captions(&three_key_buffer, &seven_key_buffer) > 0,
            "the toggle must repaint panels/selectors, not only captions"
        );

        assert_eq!(
            game.option_rebind_armed(),
            Some(0),
            "the 7KEY toggle selects the first slot (`FUN_004383d0` -> `FUN_00439000`)"
        );
        click_staged(&mut game, staged_point(&art, OPTION_KEY_3KEY_FIRST, true));
        assert_eq!(
            game.option_rebind_armed(),
            Some(0),
            "a 3K lane click is ignored in 7K mode"
        );
        click_staged(
            &mut game,
            staged_point(&art, OPTION_KEY_LANE_FIRST + 6, false),
        );
        assert_eq!(
            game.option_rebind_armed(),
            Some(6),
            "a 7K lane click still arms its lane"
        );

        game.capture_raw_key(winit::keyboard::KeyCode::KeyQ, true);
        game.switch_option_tab(PlanetOptionTab::Key);
        click_staged(&mut game, staged_point(&art, OPTION_KEY_3KEY_MODE, false));
        assert!(game.options().three_key(), "3KEY switches back");
        click_staged(
            &mut game,
            staged_point(&art, OPTION_KEY_LANE_FIRST + 6, false),
        );
        assert_eq!(
            game.option_rebind_armed(),
            Some(0),
            "a 7K lane click is ignored in 3K mode (the 3KEY toggle selected slot 1)"
        );
    }

    /// `FUN_00439780` skips 3K index 1 (local_20 != 1; VA `0x439780`, ev_202c15d9…);
    /// seam: caption-lane filter is the whole skip rule.
    #[test]
    fn three_key_duplicate_rect_paints_only_the_kept_family_index() {
        // Exe repaint 0x439780 skips 3K family index 1; 0x25209009
        // and 0x2520900A share one staged rect. Archives absent -> skip.
        let Some(art) = key_art() else {
            println!("SKIP three_key_duplicate_rect_paints_only_the_kept_family_index: install-root absent");
            return;
        };
        let origin = dialog_origin(&art.placements);
        let rect = art
            .placements
            .iter()
            .find(|placed| placed.code == OPTION_KEY_3KEY_FIRST + 2)
            .expect("the kept 3K caption is staged")
            .rect;
        let mut kept_dik = [0u8; crate::options::OPTION_LANES];
        kept_dik[2] = 0x1F;
        let mut both_dik = kept_dik;
        both_dik[1] = 0x1E;
        let kept = paint_key_tab(
            &art,
            KeyCaptions {
                lane_dik: kept_dik,
                three_key: true,
                armed_lane: None,
            },
        );
        let both = paint_key_tab(
            &art,
            KeyCaptions {
                lane_dik: both_dik,
                three_key: true,
                armed_lane: None,
            },
        );
        let at = Rect {
            x: origin.0 + rect.x,
            y: origin.1 + rect.y,
            w: rect.w,
            h: rect.h,
        };
        assert_eq!(
            changed_in_rect(&kept, &both, &at),
            0,
            "the skipped 3K index must not ink the shared rect twice"
        );
    }

    /// live chain: `OptionsDialog::click_key_tab` -> `GameLoop::capture_raw_key` ->
    /// `OptionsDialog::rebind_armed_lane` -> paint; exe `FUN_004395e0`/`FUN_00438e80` write `+0x18a+slot`
    /// and advance (`0x438e80`/`0x4395e0`, ev_9e89badf…); mode toggle loads the Key/3Key ini defaults
    /// (`FUN_00547d70`/`FUN_00547d50` -> `0x545770`/`0x5454c0`, ev_4301f811…).
    #[test]
    fn rebind_advances_the_arm_and_lands_in_the_shared_bind_table() {
        // Live caller chain: pointer -> OptionsDialog::click ->
        // click_key_tab -> window::route_key -> GameLoop::capture_raw_key
        // -> OptionsDialog::rebind_armed_lane -> paint_planet_modal.
        // Exe 0x4395e0/0x438e80 write +0x18a + armed, advance the arm,
        // and read mode-specific key arrays. Archives absent -> skip.
        let Some(art) = key_art() else {
            println!("SKIP rebind_advances_the_arm_and_lands_in_the_shared_bind_table: install-root absent");
            return;
        };
        let mut game = open_key_sheet(&art);
        click_staged(&mut game, staged_point(&art, OPTION_KEY_3KEY_FIRST, true));
        assert_eq!(game.option_rebind_armed(), Some(0));
        assert!(game.capture_raw_key(winit::keyboard::KeyCode::KeyA, true));
        assert_eq!(
            game.option_rebind_armed(),
            Some(2),
            "3K arm advances past skipped index 1"
        );

        let figure = art
            .figures
            .get(KEY_CAPTION_SPRITE)
            .expect("key glyph atlas stages");
        let a_glyph = figure.layer(12).expect("A glyph decodes");
        let three_key_buffer = paint_live_key_tab(&game);
        assert_eq!(
            glyph_mismatches(&three_key_buffer, a_glyph, (322, 340)),
            0,
            "the 3K bind table must hold the new A glyph"
        );

        game.switch_option_tab(PlanetOptionTab::Key);
        click_staged(&mut game, staged_point(&art, OPTION_KEY_7KEY_MODE, false));
        // The exe toggle replaces the shared bind array with the 7-key
        // defaults (FUN_00547d70), so the 3-key rebind no longer shows.
        let seven_key_buffer = paint_live_key_tab(&game);
        let s_glyph = figure.layer(13).expect("S glyph decodes");
        assert_eq!(
            glyph_mismatches(&seven_key_buffer, s_glyph, (310, 350)),
            0,
            "the 7-key toggle restores the 7-key defaults"
        );

        click_staged(&mut game, staged_point(&art, OPTION_KEY_LANE_FIRST, false));
        assert_eq!(game.option_rebind_armed(), Some(0));
        assert!(game.capture_raw_key(winit::keyboard::KeyCode::KeyQ, true));
        assert_eq!(
            game.option_rebind_armed(),
            Some(1),
            "7K arm advances to the next lane"
        );
        let q_glyph = figure.layer(0).expect("Q glyph decodes");
        let seven_key_rebound = paint_live_key_tab(&game);
        assert_eq!(
            glyph_mismatches(&seven_key_rebound, q_glyph, (310, 350)),
            0,
            "the 7K bind table must hold the new Q glyph"
        );

        game.switch_option_tab(PlanetOptionTab::Key);
        click_staged(&mut game, staged_point(&art, OPTION_KEY_3KEY_MODE, false));
        let three_key_restored = paint_live_key_tab(&game);
        let l_shift = figure.layer(34).expect("L Shift glyph decodes");
        assert_eq!(
            glyph_mismatches(&three_key_restored, l_shift, (318, 336)),
            0,
            "the 3K toggle restores the 3-key defaults"
        );
    }

    /// `FUN_00438080` / `FUN_004383d0` show one atlas record per control (ev_9e89badf…);
    /// seam: the 37-record atlas frame choice is the whole behavior.
    #[test]
    fn key_tab_paints_only_the_bound_frame_not_the_whole_atlas() {
        let Some(art) = key_art() else {
            println!(
                "SKIP key_tab_paints_only_the_bound_frame_not_the_whole_atlas: install-root absent"
            );
            return;
        };
        let buf = paint_key_tab(
            &art,
            KeyCaptions {
                lane_dik: bound_lanes(0x2A),
                three_key: true,
                armed_lane: None,
            },
        );
        let figure = art
            .figures
            .get(KEY_CAPTION_SPRITE)
            .expect("key glyph atlas stages");
        assert_eq!(figure.len(), 37, "the shipped atlas has 37 glyphs");
        let unbound = figure.layer(0).expect("Q glyph decodes");
        assert!(
            glyph_mismatches(&buf, unbound, (318, 336)) > 0,
            "the loader-default Q frame must not stack on the bound glyph"
        );
    }

    /// The exe's Key-rest frame shows the pads the 3-key SHEET bakes,
    /// not the staged key-test panel: `FUN_00438080` (VA `0x438080`)
    /// hides both panels at init and the sheet's record 0 carries the
    /// pad faces. The older guard here read the panel as the rest face;
    /// the exe frame's pad pixels equal record 0's words, so the sheet
    /// is the source (#1283). `FUN_00438080` hides both panels at init (ev_9e89badf…).
    /// Live chain: planet gear -> PlanetModal::Options ->
    /// ScreenGame::paint_planet_modal -> this painter.
    #[test]
    fn unchecked_key_test_shows_the_sheet_pad_faces_not_the_panel() {
        let Some(art) = key_art() else {
            println!(
                "SKIP unchecked_key_test_shows_the_sheet_pad_faces_not_the_panel: install-root absent"
            );
            return;
        };
        let game = open_key_sheet(&art);
        let painted = paint_live_key_tab(&game);
        let panel = art
            .figures
            .get(KEY_TEST_PANEL_SPRITES[0])
            .expect("3K panel stages");
        let sheet = art.figures.get(KEY_SHEET_SPRITE).expect("sheet stages");
        let column = panel.layer(2).expect("third panel column decodes");
        let frame = sheet.layer(0).expect("3-key sheet frame decodes");
        let width = i32::try_from(column.image.w).unwrap_or(i32::MAX);
        let height = i32::try_from(column.image.h).unwrap_or(i32::MAX);
        // The third pad's centre, taken from the panel record's own
        // anchor and size (the pad sits in its lower band).
        let x = column.dx + width / 2;
        let y = column.dy + height - height / 8;
        let sheet_word = frame.image.words[usize::try_from(y - frame.dy).unwrap() * frame.image.w
            + usize::try_from(x - frame.dx).unwrap()];
        let (r, g, b) = o2jam_render::expand_rgb555(sheet_word);
        let sheet_ink = o2jam_render::pack_xrgb(r, g, b);
        let at = usize::try_from(y).unwrap() * 800 + usize::try_from(x).unwrap();
        assert_eq!(
            painted[at], sheet_ink,
            "the pad face on the 3-key sheet is the rest face"
        );
    }

    /// The check body is one staged frame. The exe's paired rest frame
    /// shows the empty backdrop box, so the body must be held back
    /// (`FUN_00438080` + `FUN_004f72b0(0)`, ev_9e89badf…).
    /// Live chain: planet gear -> PlanetModal::Options ->
    /// ScreenGame::paint_planet_modal -> this painter.
    #[test]
    fn unchecked_key_test_hides_the_staged_check_body() {
        let Some(art) = key_art() else {
            println!("SKIP unchecked_key_test_hides_the_staged_check_body: install-root absent");
            return;
        };
        let game = open_key_sheet(&art);
        let painted = paint_live_key_tab(&game);
        let check = art
            .figures
            .get(KEY_TEST_CHECK_SPRITE)
            .expect("key-test check body stages");
        let body = check.layer(0).expect("check body decodes");
        let origin = dialog_origin(&art.placements);
        assert!(
            glyph_mismatches(&painted, body, (origin.0 + body.dx, origin.1 + body.dy)) > 0,
            "unchecked key test must not paint the check body"
        );
    }

    /// The check body is one staged frame; clicking the staged KEYTEST
    /// rect flips the checkbox from the exe's unchecked rest state.
    /// `FUN_004383d0` case `0x2520a005` flips `+0x72` (ev_9e89badf…).
    /// Live chain: winit pointer -> InputHandler::route_mouse_edge ->
    /// GameLoop::ingest_snapshot -> ScreenGame::click_dispatch ->
    /// click_planet_modal -> OptionsDialog::click_key_tab -> repaint.
    #[test]
    fn clicking_key_test_paints_the_staged_check_body() {
        let Some(art) = key_art() else {
            println!("SKIP clicking_key_test_paints_the_staged_check_body: install-root absent");
            return;
        };
        let mut game = open_key_sheet(&art);
        click_staged(&mut game, staged_point(&art, OPTION_KEY_TEST, false));
        assert!(
            game.options().key_test(),
            "the staged KEYTEST rect must flip the checkbox"
        );
        let painted = paint_live_key_tab(&game);
        let check = art
            .figures
            .get(KEY_TEST_CHECK_SPRITE)
            .expect("key-test check body stages");
        let body = check.layer(0).expect("check body decodes");
        let origin = dialog_origin(&art.placements);
        assert_eq!(
            glyph_mismatches(&painted, body, (origin.0 + body.dx, origin.1 + body.dy)),
            0,
            "checked key test must paint the staged check body"
        );
    }

    /// Paint one live frame (`paint_at`, the path the window runs)
    /// with the pointer where the snapshot last put it.
    fn paint_here(game: &mut ScreenGame) -> Vec<u32> {
        let mut buf = vec![0u32; 800 * 600];
        game.paint_at(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            1_000,
        );
        buf
    }

    /// Paint one live frame with the pointer parked at `at`.
    fn paint_pointer_at(game: &mut ScreenGame, at: (i32, i32)) -> Vec<u32> {
        game.ingest_snapshot(&crate::InputSnapshot::motion_to(at.0, at.1));
        paint_here(game)
    }

    fn frame_changes(before: &[u32], after: &[u32]) -> usize {
        before.iter().zip(after).filter(|(a, b)| a != b).count()
    }

    /// Gear-click into Options with one tab's art staged and open.
    fn open_options_tab(art: &SceneArt, tab: PlanetOptionTab) -> ScreenGame {
        let mut game = ScreenGame::new();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(729, 580);
        assert_eq!(game.planet_modal(), Some(PlanetModal::Options));
        game.load_planet_option_tab(tab, art.placements.clone(), art.figures.clone());
        game.switch_option_tab(tab);
        game
    }

    /// `FUN_00438080` 37-DIK table + `FUN_00439230` find (VA `0x438080`/`0x439230`,
    /// ev_9e89badf…) and `FUN_00439780` glyph origin classes (0x439780, ev_202c15d9…);
    /// seam: glyph index/origin mapping is the painter contract.
    #[test]
    fn every_exe_key_table_dik_paints_its_lane_glyph() {
        // #1327: the 37 DIKs of the exe table (+0x198) each own one
        // OptionKey_Keytext.ojs record; binding any of them (the
        // shifts, Enter, the punctuation keys included) paints that
        // record on the lane at its exe offset class.
        let Some(art) = key_art() else {
            println!("SKIP every_exe_key_table_dik_paints_its_lane_glyph: install-root absent");
            return;
        };
        let figure = art
            .figures
            .get(KEY_CAPTION_SPRITE)
            .expect("key glyph atlas stages");
        let origin = dialog_origin(&art.placements);
        let rect = art
            .placements
            .iter()
            .find(|placed| placed.code == OPTION_KEY_3KEY_FIRST)
            .expect("the 3K lane-0 cell stages")
            .rect;
        for (index, dik) in crate::options::EXE_KEY_TABLE.iter().enumerate() {
            let buf = paint_key_tab(
                &art,
                KeyCaptions {
                    lane_dik: bound_lanes(*dik),
                    three_key: true,
                    armed_lane: None,
                },
            );
            let layer = figure.layer(index).expect("glyph record decodes");
            let (x, y) = glyph_origin(&rect, index, true);
            assert_eq!(
                glyph_mismatches(&buf, layer, (origin.0 + x, origin.1 + y)),
                0,
                "DIK 0x{dik:02X} must paint atlas record {index} on the lane"
            );
        }
    }

    /// #1326: hover must not repaint the Key sheet's state controls.
    /// 7.55 `OTwo.exe` paints the 3K sheet frames by state (`0x439000` /
    /// `0x439780` / `0x439230`, table `+0x198`) and no key-sheet painter
    /// reads hover state (pin P3, ev_6973bcac9189f49e43f7f6fdae41f61d26e2531178476d44b60977e3832935cb;
    /// fresh ev_202c15d97dfe7cb69310070aec6721618c4bafeccfdf0bc739f996edac106de9);
    /// live chain: modal paint `paint_at` -> `paint_planet_modal` -> `paint_option_key_tab`.
    #[test]
    fn hovering_key_sheet_state_controls_leaves_the_three_key_frame_unchanged() {
        // Points: the 3K panel, the hidden 7K panel, a hidden 7K
        // caption lane, the skipped 3K slot and the back band.
        let Some(art) = key_art() else {
            println!("SKIP hovering_key_sheet_state_controls_leaves_the_three_key_frame_unchanged: install-root absent");
            return;
        };
        let mut game = open_key_sheet(&art);
        assert!(game.options().three_key(), "the sheet opens in 3K");
        let rest = paint_pointer_at(&mut game, (10, 10));
        for at in [(430, 220), (310, 220), (480, 355), (380, 350), (360, 225)] {
            let hovered = paint_pointer_at(&mut game, at);
            assert_eq!(
                frame_changes(&rest, &hovered),
                0,
                "hovering the 3K sheet at {at:?} must keep the rest frame"
            );
        }
        // A held press on a state control paints nothing either: the
        // active record belongs to push buttons only.
        game.ingest_snapshot(&crate::InputSnapshot::press_at(430, 220));
        let pressed = paint_here(&mut game);
        assert_eq!(
            frame_changes(&rest, &pressed),
            0,
            "pressing a state control must keep the rest frame"
        );
        game.ingest_snapshot(&crate::InputSnapshot::release_at(430, 220));
        // The push-button stand-in stays: DEFAULT repaints its body.
        let button = staged_point(&art, 0x2520_0015, false);
        let hovered = paint_pointer_at(&mut game, button);
        assert!(
            frame_changes(&rest, &hovered) > 0,
            "the DEFAULT button keeps its hover body"
        );
    }

    /// #1326: 7K mode. 7.55 `OTwo.exe` reads no hover state on the Key
    /// sheet (`0x439000` / `0x439780`, pin P3, ev_6973bcac9189f49e43f7f6fdae41f61d26e2531178476d44b60977e3832935cb;
    /// fresh ev_202c15d97dfe7cb69310070aec6721618c4bafeccfdf0bc739f996edac106de9);
    /// live chain: modal paint `paint_at` -> `paint_planet_modal` -> `paint_option_key_tab`.
    #[test]
    fn hovering_key_sheet_state_controls_leaves_the_seven_key_frame_unchanged() {
        // Points: the back band (3-key band on hover), the hidden 3K
        // panel, the 7K panel, a hidden 3K caption cell, the hidden 3K
        // selector.
        let Some(art) = key_art() else {
            println!("SKIP hovering_key_sheet_state_controls_leaves_the_seven_key_frame_unchanged: install-root absent");
            return;
        };
        let mut game = open_key_sheet(&art);
        assert!(game.options().three_key(), "Key sheet opens in 3K");
        assert!(
            !game.options().key_test(),
            "Key sheet opens with key test off"
        );
        let pre_click = paint_pointer_at(&mut game, (10, 10));
        let seven_key_at = staged_point(&art, OPTION_KEY_7KEY_MODE, false);
        let keytest_at = staged_point(&art, OPTION_KEY_TEST, false);
        click_staged(&mut game, seven_key_at);
        assert!(!game.options().three_key(), "7KEY switches the mode");
        let rest = paint_pointer_at(&mut game, (10, 10));
        assert!(
            frame_changes(&pre_click, &rest) > 0,
            "the post-click 7KEY face must differ from the pre-click 3K rest"
        );
        for at in [(360, 225), (430, 220), (310, 220), (455, 350), (330, 350)] {
            let hovered = paint_pointer_at(&mut game, at);
            assert_eq!(
                frame_changes(&rest, &hovered),
                0,
                "hovering the 7K sheet at {at:?} must keep the rest frame"
            );
        }
        // 7KEY `0x25201004` is kind 0x1000: `FUN_004f6a30` latches
        // `+0x60=1` and `FUN_0042f7c0` paints active record 1 on down;
        // release has no reset, and `FUN_00433af0` clears only the
        // unselected sibling. Hovering the latched selected radio must
        // keep that active record unchanged (not paint a hover face).
        // Fresh evidence
        // `ev_82a4be5f7b4e00e107f266735aa634915b985cc2d3c21c0d17bcd0a0685e89b3`,
        // `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`.
        let hovered = paint_pointer_at(&mut game, seven_key_at);
        assert_eq!(
            frame_changes(&rest, &hovered),
            0,
            "the latched 7KEY radio keeps its active record on hover"
        );
        // Close/reopen constructs fresh Key-sheet state: ctor
        // `FUN_00437e80` zeroes key test, and `FUN_00438080` dispatches
        // 3KEY, so the reopened face is the 3K sheet with key test off
        // and 3KEY latched -- not the old 7K sheet.
        game.menu_key(MenuKey::Back, true);
        game.click_planet(729, 580);
        assert_eq!(game.planet_modal(), Some(PlanetModal::Options));
        assert!(game.options().three_key(), "reopen reinitializes Key to 3K");
        assert!(!game.options().key_test(), "reopen resets key test off");
        let reopened_rest = paint_pointer_at(&mut game, (10, 10));
        assert_eq!(
            frame_changes(&pre_click, &reopened_rest),
            0,
            "reopen restores the 3K sheet face"
        );
        // Exe-reachable path to a cleared 7K latch: select 7K, turn key
        // test on (KEYTEST + 7KEY two latches), click 7KEY while key test
        // is on (refused; 7KEY's own latch clears, 7K mode stays), then
        // turn key test off. The cleared 7K rest and hover record 0 must
        // differ from the latched active record 1.
        click_staged(&mut game, seven_key_at);
        assert!(!game.options().three_key(), "7KEY switches to 7K again");
        let latched_again = paint_pointer_at(&mut game, (10, 10));
        assert_eq!(
            frame_changes(&rest, &latched_again),
            0,
            "the second 7K selection paints the same active face"
        );
        click_staged(&mut game, keytest_at);
        assert!(game.options().key_test(), "KEYTEST turns on in 7K");
        click_staged(&mut game, seven_key_at);
        assert!(
            !game.options().three_key(),
            "refused 7KEY keeps the mounted 7K sheet"
        );
        assert!(game.options().key_test(), "refused 7KEY keeps key test on");
        click_staged(&mut game, keytest_at);
        assert!(!game.options().key_test(), "KEYTEST toggles back off");
        let cleared_7k = paint_pointer_at(&mut game, (10, 10));
        assert!(
            frame_changes(&rest, &cleared_7k) > 0,
            "the cleared 7K rest differs from the latched active record 1"
        );
        let record0_hover = paint_pointer_at(&mut game, seven_key_at);
        assert!(
            frame_changes(&cleared_7k, &record0_hover) > 0,
            "hovering the cleared 7KEY paints record 0"
        );
        assert!(
            frame_changes(&rest, &record0_hover) > 0,
            "the latched 7KEY paints active record 1, not hover record 0"
        );
    }

    /// `FUN_0043a7c0` Game repaint has no hover arm (VA `0x43a7c0`, ev_4301f8110608e1133b050a9f3a3c88ed3a16354d3decc7dd6c5a7af42859b502);
    /// live chain: modal `paint_at` -> `paint_planet_modal` -> `paint_game_tab`.
    #[test]
    fn hovering_an_unselected_game_check_keeps_the_rest_frame() {
        // #1326, same class on the Game tab: the rest pass hides the
        // unselected check body; hover must not un-hide it.
        use crate::screens::side::OPTION_GAME_NOTETYPE2;
        let Some(archive) = interface_archive() else {
            println!(
                "SKIP hovering_an_unselected_game_check_keeps_the_rest_frame: install-root absent"
            );
            return;
        };
        let Some(staged) =
            stage_dialog(&archive, Dialog::PlanetOptionGame, StageContext::default()).art
        else {
            println!("SKIP hovering_an_unselected_game_check_keeps_the_rest_frame: Game sheet stages no art");
            return;
        };
        let art = SceneArt {
            placements: staged.placements,
            figures: staged.figures,
        };
        let mut game = open_options_tab(&art, PlanetOptionTab::Game);
        game.options_mut().set_note_type(0);
        let rest = paint_pointer_at(&mut game, (10, 10));
        let at = staged_point(&art, OPTION_GAME_NOTETYPE2, false);
        let hovered = paint_pointer_at(&mut game, at);
        assert_eq!(
            frame_changes(&rest, &hovered),
            0,
            "an unselected Game check must stay hidden on hover"
        );
    }

    /// `FUN_0043b690` Sound repaint has no hover arm (VA `0x43b690`, ev_202c15d97dfe7cb69310070aec6721618c4bafeccfdf0bc739f996edac106de9);
    /// live chain: modal `paint_at` -> `paint_planet_modal` -> `paint_sound_tab_with_knobs`.
    #[test]
    fn hovering_a_clipped_sound_bar_keeps_the_clipped_width() {
        // #1326, same class on the Sound tab: the rest pass clips the
        // bar to the volume word; hover must not repaint the full bar.
        let Some(archive) = interface_archive() else {
            println!(
                "SKIP hovering_a_clipped_sound_bar_keeps_the_clipped_width: install-root absent"
            );
            return;
        };
        let Some(staged) =
            stage_dialog(&archive, Dialog::PlanetOptionSound, StageContext::default()).art
        else {
            println!("SKIP hovering_a_clipped_sound_bar_keeps_the_clipped_width: Sound sheet stages no art");
            return;
        };
        let art = SceneArt {
            placements: staged.placements,
            figures: staged.figures,
        };
        let mut game = open_options_tab(&art, PlanetOptionTab::Sound);
        for _ in 0..8 {
            game.options_mut().step_bgm_music(false);
        }
        let rest = paint_pointer_at(&mut game, (10, 10));
        let at = staged_point(&art, 0x2650_0013, false);
        let hovered = paint_pointer_at(&mut game, at);
        assert_eq!(
            frame_changes(&rest, &hovered),
            0,
            "a volume bar must keep its clipped width on hover"
        );
    }
}
