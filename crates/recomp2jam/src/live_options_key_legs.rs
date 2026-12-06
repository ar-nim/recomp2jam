//! Tier 3 live legs for the Options Key sheet (#1283).
//!
//! The owner saw two faults in the shipped client: the key-bind grid
//! drew overlapping assets, and pressing keys never changed a binding.
//! The exe is the oracle for both (7.55 `OTwo.exe` sha256
//! `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`):
//!
//! - `FUN_00438cb0` (VA `0x438cb0`, file `0x38cb0`) drains the sheet's
//!   key events. The shipped client routes keys through `Shell`'s
//!   `Box<dyn GameLoop>`, which is `OnlineSession`, so these legs route
//!   through the session object rather than its inner `ScreenGame` —
//!   the seam every older leg used, and the seam that hid the dead
//!   capture.
//! - `FUN_00438080` (VA `0x438080`, file `0x38080`) shows an image
//!   control as ONE frame and hides the `OptionKey_3Keydown` /
//!   `OptionKey_Keydown` key-test panels at rest. `FUN_004383d0`
//!   (VA `0x4383d0`, file `0x383d0`) picks the backdrop frame per
//!   key-count mode and paints the selection frame on the selected
//!   slot only; `FUN_00439780` / `FUN_00439000` (VA `0x439780` /
//!   `0x439000`) select the first slot.
//!
//! Archives absent -> skip cleanly (CI has no game data).

#[cfg(test)]
mod live_options_key_leg_tests {
    use crate::live_leg_support::*;
    use crate::session::OnlineSession;
    use o2jam_file::data_root::install_root;
    use o2jam_render::NATIVE_WIDTH;
    use o2jam_shell::screens::paint::dialog_origin;
    use o2jam_shell::screens::side::{
        PlanetOptionTab, OPTION_KEY_7KEY_MODE,
    };
    use o2jam_shell::staging::{read_install_archives, stage_dialog, Dialog, StageContext};
    use o2jam_shell::{route_key_event, GameLoop, InputSnapshot, Keymap};
    use winit::keyboard::KeyCode;

    /// The Key sheet's mode-variant backdrop (records 0/1 = 3-key /
    /// 7-key, exe frames 1/2 via `FUN_004383d0`).
    const SHEET_SPRITE: &str = "Dialog_Option_Key.ojs";
    /// The selection frames: one record per slot (`FUN_004383d0`
    /// shows frame = slot on control `0x25500006` / `0x25500007`).
    const THREE_KEY_SELECT_SPRITE: &str = "OptionKey_Select_3Key.ojs";
    const SEVEN_KEY_SELECT_SPRITE: &str = "OptionKey_Select.ojs";
    /// The key-test panel, hidden at rest by `FUN_00438080`.
    const KEY_TEST_PANEL_SPRITE: &str = "OptionKey_3Keydown.ojs";

    /// Archive sprites and staged controls the probes read. Every
    /// probe point is DERIVED from this art, never hard-coded.
    struct KeySheet {
        placements: Vec<o2jam_shell::avatar::ScenePlacement>,
        figures: std::collections::HashMap<String, o2jam_shell::avatar::AvatarFigure>,
    }

    impl KeySheet {
        fn staged() -> Option<Self> {
            let archive = read_install_archives(&install_root()).interface?;
            let art = stage_dialog(&archive, Dialog::PlanetOption, StageContext::default()).art?;
            Some(Self {
                placements: art.placements,
                figures: art.figures,
            })
        }

        fn origin(&self) -> (i32, i32) {
            dialog_origin(&self.placements)
        }

        fn layer(&self, sprite: &str, index: usize) -> Option<&o2jam_shell::avatar::FigureLayer> {
            self.figures.get(sprite)?.layer(index)
        }

        /// Frame word one record paints at one point INSIDE the
        /// record, already expanded the way the blit expands it.
        /// `None` off the record or on its transparent colour. The
        /// point is native for the backdrop records (absolute anchors)
        /// and sheet-relative for every other record.
        fn word(&self, sprite: &str, index: usize, x: i32, y: i32) -> Option<u32> {
            let layer = self.layer(sprite, index)?;
            let base = if sprite == SHEET_SPRITE {
                (layer.dx, layer.dy)
            } else {
                (self.origin().0 + layer.dx, self.origin().1 + layer.dy)
            };
            let local_x = usize::try_from(x - base.0).ok()?;
            let local_y = usize::try_from(y - base.1).ok()?;
            if local_x >= layer.image.w || local_y >= layer.image.h {
                return None;
            }
            let stored = layer
                .image
                .words
                .get(local_y * layer.image.w + local_x)
                .copied()?;
            if stored == layer.colorkey {
                return None;
            }
            let (r, g, b) = o2jam_render::expand_rgb555(stored);
            Some(o2jam_render::pack_xrgb(r, g, b))
        }

        /// The staged record's own anchor as the painter blits it: the
        /// `.ojs` record anchor plus the sheet origin (the backdrop is
        /// the one absolute-anchored control and has its own reader).
        fn anchor(&self, sprite: &str, index: usize) -> Option<(i32, i32)> {
            let layer = self.layer(sprite, index)?;
            Some((layer.dx, layer.dy))
        }

        /// A native point where the 3-key and 7-key backdrop frames
        /// disagree the most and where no other staged control paints.
        /// Taken from the art: the frames differ only in the note-panel
        /// band, and every other control's staged footprint is excluded
        /// so the probe sees the backdrop alone. The backdrop is the
        /// one placement whose `.ojs` anchors are frame-absolute (the
        /// dialog painter blits it without the sheet origin), so the
        /// probe and the coverage set both work in native pixels.
        fn mode_frame_probe(&self) -> Option<(i32, i32, u32, u32)> {
            let anchor = self.anchor(SHEET_SPRITE, 0)?;
            let sheet = self.figure_rect(SHEET_SPRITE, 0)?;
            let covered = self.covered_pixels();
            let mut best: Option<(u32, i32, i32, u32, u32)> = None;
            for local_y in 0..sheet.3 {
                for local_x in 0..sheet.2 {
                    let x = anchor.0 + local_x;
                    let y = anchor.1 + local_y;
                    if covered.contains(&(x, y)) {
                        continue;
                    }
                    let (Some(three), Some(seven)) = (
                        self.word(SHEET_SPRITE, 0, x, y),
                        self.word(SHEET_SPRITE, 1, x, y),
                    ) else {
                        continue;
                    };
                    let distance = rgb_distance(three, seven);
                    if distance == 0 {
                        continue;
                    }
                    if best.is_none_or(|(best, ..)| distance > best) {
                        best = Some((distance, x, y, three, seven));
                    }
                }
            }
            best.map(|(_, x, y, three, seven)| (x, y, three, seven))
        }

        /// Native pixels every staged control except the backdrop
        /// covers: its dialog-relative `.bnd` rect plus each of its
        /// record footprints, both under the sheet origin.
        fn covered_pixels(&self) -> std::collections::HashSet<(i32, i32)> {
            let origin = self.origin();
            let mut covered = std::collections::HashSet::new();
            for placement in &self.placements {
                if is_backdrop(placement) {
                    continue;
                }
                let rect = placement.rect;
                let width = i32::try_from(rect.w).unwrap_or(i32::MAX);
                let height = i32::try_from(rect.h).unwrap_or(i32::MAX);
                cover(&mut covered, origin.0 + rect.x, origin.1 + rect.y, width, height);
                let Some(figure) = placement.sprite.as_ref().and_then(|s| self.figures.get(s)) else {
                    continue;
                };
                for index in 0..figure.len() {
                    let Some(layer) = figure.layer(index) else {
                        continue;
                    };
                    let width = i32::try_from(layer.image.w).unwrap_or(i32::MAX);
                    let height = i32::try_from(layer.image.h).unwrap_or(i32::MAX);
                    cover(&mut covered, origin.0 + layer.dx, origin.1 + layer.dy, width, height);
                }
            }
            covered
        }

        fn figure_rect(&self, sprite: &str, index: usize) -> Option<(i32, i32, i32, i32)> {
            let layer = self.layer(sprite, index)?;
            Some((
                layer.dx,
                layer.dy,
                i32::try_from(layer.image.w).ok()?,
                i32::try_from(layer.image.h).ok()?,
            ))
        }
    }

    fn rect_dim(value: usize) -> i32 {
        i32::try_from(value).unwrap_or(i32::MAX)
    }

    fn is_backdrop(placement: &o2jam_shell::avatar::ScenePlacement) -> bool {
        placement.rect.w >= 300 && placement.rect.h >= 400
    }

    /// Mark every native pixel of one rectangle as covered.
    fn cover(
        covered: &mut std::collections::HashSet<(i32, i32)>,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) {
        for row in y..y + height {
            for column in x..x + width {
                covered.insert((column, row));
            }
        }
    }

    /// Sum of channel deltas between two XRGB words.
    fn rgb_distance(left: u32, right: u32) -> u32 {
        let channels = |word: u32| [(word >> 16) & 0xFF, (word >> 8) & 0xFF, word & 0xFF];
        channels(left)
            .iter()
            .zip(channels(right))
            .map(|(a, b)| a.abs_diff(b))
            .sum()
    }

    fn painted_at(frame: &[u32], x: i32, y: i32) -> u32 {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits an index");
        let column = usize::try_from(x).expect("column fits an index");
        let row = usize::try_from(y).expect("row fits an index");
        frame[row * width + column]
    }

    /// Boot, walk to the Planet board, and open the Key sheet through
    /// the staged gear and KEYSET clicks.
    fn open_key_sheet() -> Option<(OnlineSession, std::thread::JoinHandle<()>)> {
        if !archives_present() {
            return None;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        open_options_key_sheet(&mut session, OptionsEntry::Planet);
        assert_eq!(
            session.game_mut().planet_option_tab(),
            PlanetOptionTab::Key,
            "the staged KEYSET click must reach the Key sheet"
        );
        Some((session, gateway.server))
    }

    /// #1283 Tier 3: the shipped client routes keys through
    /// `Shell`'s `Box<dyn GameLoop>`, which is `OnlineSession`. One
    /// key press through that object must land in the selected slot
    /// and repaint the bound glyph.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> run_windowed_session -> Shell::new(Box<OnlineSession>)
    ///   -> WindowHandler::route_key_with_text -> o2jam_shell::route_key_event
    ///   -> GameLoop::capture_raw_key (OnlineSession) -> ScreenGame::capture_raw_key
    ///   -> OptionsDialog::rebind_armed_lane -> OptionsSettings::rebind_lane
    ///   -> ScreenGame::paint_at -> options_key_labels::paint_option_key_tab.
    #[test]
    fn live_options_key_press_through_the_session_rebinds_and_repaints_the_glyph() {
        let Some((mut session, server)) = open_key_sheet() else {
            println!(
                "SKIP live_options_key_press_through_the_session_rebinds_and_repaints_the_glyph: \
                 install-root absent"
            );
            return;
        };
        let Some(sheet) = KeySheet::staged() else {
            println!("SKIP: Key sheet stages no figures");
            finish(session, server);
            return;
        };
        let first_cell = sheet
            .anchor(THREE_KEY_SELECT_SPRITE, 0)
            .expect("3-key selection frame stages");
        let cell_pixels_before = staged_rect_pixels_from(
            &paint_frame(&mut session),
            o2jam_render::Rect {
                x: sheet.origin().0 + first_cell.0,
                y: sheet.origin().1 + first_cell.1,
                w: 28,
                h: 32,
            },
        );
        let mut keymap = Keymap::new();
        // The session IS the shipped `dyn GameLoop`: no `game_mut()`.
        let route = route_key_event(
            &mut session,
            &mut keymap,
            KeyCode::KeyA,
            true,
            Some("a"),
        );
        assert!(
            route.captured && route.text.is_none() && route.edges.is_empty(),
            "the Options sheet must capture the key through the session loop: {route:?}"
        );
        assert_eq!(
            session.game_mut().options().lane_keys()[0],
            KeyCode::KeyA,
            "the captured key must land in the selected slot (the exe writes +0x18a + +0x194)"
        );
        let cell_pixels_after = staged_rect_pixels_from(
            &paint_frame(&mut session),
            o2jam_render::Rect {
                x: sheet.origin().0 + first_cell.0,
                y: sheet.origin().1 + first_cell.1,
                w: 28,
                h: 32,
            },
        );
        assert_ne!(
            cell_pixels_before, cell_pixels_after,
            "the bound glyph must repaint on the selected cell"
        );
        finish(session, server);
    }

    /// #1283 paint probe: one key-count frame, one selection frame, no
    /// key-test panel — the exe's rest face (`FUN_00438080`,
    /// `FUN_004383d0`). Every expected word comes from the staged
    /// `.ojs` records, so a frame swap or a stacked record fails.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> run_windowed_session -> Shell::new(Box<OnlineSession>)
    ///   -> Shell::run -> RedrawRequested -> ScreenGame::paint -> ScreenGame::paint_at
    ///   -> paint_planet_modal -> options_key_labels::paint_option_key_tab.
    #[test]
    fn live_options_key_sheet_paints_one_mode_frame_and_one_selection_box() {
        let Some((mut session, server)) = open_key_sheet() else {
            println!(
                "SKIP live_options_key_sheet_paints_one_mode_frame_and_one_selection_box: \
                 install-root absent"
            );
            return;
        };
        let Some(sheet) = KeySheet::staged() else {
            println!("SKIP: Key sheet stages no figures");
            finish(session, server);
            return;
        };
        let origin = sheet.origin();
        let (probe_x, probe_y, three_key_word, seven_key_word) = sheet
            .mode_frame_probe()
            .expect("the two mode frames disagree somewhere uncovered");
        let frame = paint_frame(&mut session);
        println!(
            "PROBE3 {probe_x},{probe_y} three={three_key_word:#08x} seven={seven_key_word:#08x} painted={:#08x}",
            painted_at(&frame, probe_x, probe_y)
        );
        assert_ne!(three_key_word, seven_key_word, "the probe must separate the frames");
        assert_eq!(
            painted_at(&frame, probe_x, probe_y),
            three_key_word,
            "the 3-key sheet must paint exactly frame 0 (no 7-key frame under it)"
        );

        // The selection frame: exe frame 1 = record 0 of the 3-key
        // select sprite, on the first slot only.
        let first_box = sheet
            .anchor(THREE_KEY_SELECT_SPRITE, 0)
            .expect("first selection frame stages");
        let first_word = sheet
            .word(THREE_KEY_SELECT_SPRITE, 0, origin.0 + first_box.0, origin.1 + first_box.1)
            .expect("the first selection frame covers its anchor");
        assert_eq!(
            painted_at(&frame, origin.0 + first_box.0, origin.1 + first_box.1),
            first_word,
            "the selected slot must carry its selection frame"
        );
        let third_box = sheet
            .anchor(THREE_KEY_SELECT_SPRITE, 3)
            .expect("fourth selection frame stages");
        assert_ne!(
            painted_at(&frame, origin.0 + third_box.0, origin.1 + third_box.1),
            first_word,
            "only the selected slot shows a selection frame"
        );

        // No key-test panel at rest: its own words must not appear.
        let panel = sheet
            .figure_rect(KEY_TEST_PANEL_SPRITE, 0)
            .expect("the key-test panel stages");
        let covered = sheet.covered_pixels();
        let mut panel_ink = 0;
        for y in origin.1 + panel.1..origin.1 + panel.1 + panel.3 {
            for x in origin.0 + panel.0..origin.0 + panel.0 + panel.2 {
                if covered.contains(&(x, y)) {
                    continue;
                }
                let Some(panel_word) = sheet.word(KEY_TEST_PANEL_SPRITE, 0, x, y) else {
                    continue;
                };
                if Some(panel_word) == sheet.word(SHEET_SPRITE, 0, x, y) {
                    continue;
                }
                if painted_at(&frame, x, y) == panel_word {
                    panel_ink += 1;
                }
            }
        }
        assert_eq!(
            panel_ink, 0,
            "the key-test panel is hidden at rest; its words must not paint"
        );
        finish(session, server);
    }

    /// #1283 paint probe, 7-key side: clicking 7KEY selects the 7-key
    /// backdrop frame and the 7-key selection sprite, and the default
    /// slot is the first one (`FUN_004383d0` -> `FUN_00439000`).
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> run_windowed_session -> Shell::new(Box<OnlineSession>)
    ///   -> Shell::run -> RedrawRequested -> ScreenGame::paint -> ScreenGame::paint_at
    ///   -> paint_planet_modal -> options_key_labels::paint_option_key_tab,
    ///   after WindowHandler::route_mouse_edge -> GameLoop::ingest_snapshot
    ///   -> ScreenGame::click_planet_modal -> OptionsDialog::click_key_tab.
    #[test]
    fn live_options_key_sheet_switches_to_the_seven_key_frame_and_box() {
        let Some((mut session, server)) = open_key_sheet() else {
            println!(
                "SKIP live_options_key_sheet_switches_to_the_seven_key_frame_and_box: \
                 install-root absent"
            );
            return;
        };
        let Some(sheet) = KeySheet::staged() else {
            println!("SKIP: Key sheet stages no figures");
            finish(session, server);
            return;
        };
        let (x, y) = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_7KEY_MODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert!(
            !session.game_mut().options().three_key(),
            "the staged 7KEY selector must select the seven-key family"
        );
        let origin = sheet.origin();
        let (probe_x, probe_y, _, seven_key_word) = sheet
            .mode_frame_probe()
            .expect("the two mode frames disagree somewhere uncovered");
        let frame = paint_frame(&mut session);
        assert_eq!(
            painted_at(&frame, probe_x, probe_y),
            seven_key_word,
            "the 7-key sheet must paint exactly frame 1"
        );
        let first_box = sheet
            .anchor(SEVEN_KEY_SELECT_SPRITE, 0)
            .expect("first 7-key selection frame stages");
        let first_word = sheet
            .word(SEVEN_KEY_SELECT_SPRITE, 0, origin.0 + first_box.0, origin.1 + first_box.1)
            .expect("the first 7-key selection frame covers its anchor");
        assert_eq!(
            painted_at(&frame, origin.0 + first_box.0, origin.1 + first_box.1),
            first_word,
            "the 7-key sheet selects its first slot"
        );
        let last_box = sheet
            .anchor(SEVEN_KEY_SELECT_SPRITE, 6)
            .expect("last 7-key selection frame stages");
        assert_ne!(
            painted_at(&frame, origin.0 + last_box.0, origin.1 + last_box.1),
            first_word,
            "only the selected 7-key slot shows a selection frame"
        );
        finish(session, server);
    }
}
