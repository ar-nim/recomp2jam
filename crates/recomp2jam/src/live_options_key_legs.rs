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
        PlanetOptionTab, OPTION_KEY_3KEY_FIRST, OPTION_KEY_7KEY_MODE, OPTION_KEY_LANE_FIRST,
    };
    use o2jam_shell::staging::{read_install_archives, stage_dialog, Dialog, StageContext};
    use o2jam_shell::{route_key_event, GameLoop, InputSnapshot, Keymap};
    use winit::keyboard::KeyCode;

    /// The Key sheet's SAVE control (`Option_Save.ojs`, exe arm
    /// `0x25200016`), whose click commits `option.ini`.
    const OPTION_KEY_SAVE_CODE: u32 = 0x2520_0016;

    /// The note-panel back body (`OptionKey_Back.ojs`, `0x25500002`),
    /// whose two records repeat the sheet's 3-key / 7-key note band.
    const KEY_BACK_CODE: u32 = 0x2550_0002;

    /// The Key sheet's mode-variant backdrop (records 0/1 = 3-key /
    /// 7-key, exe frames 1/2 via `FUN_004383d0`).
    const SHEET_SPRITE: &str = "Dialog_Option_Key.ojs";
    /// The selection frames: one record per slot (`FUN_004383d0`
    /// shows frame = slot on control `0x25500006` / `0x25500007`).
    const THREE_KEY_SELECT_SPRITE: &str = "OptionKey_Select_3Key.ojs";
    const SEVEN_KEY_SELECT_SPRITE: &str = "OptionKey_Select.ojs";
    /// The note-panel back body (`0x25500002`): its records repeat the
    /// sheet's note band, so they never show above the opaque sheet.
    const KEY_BACK_SPRITE: &str = "OptionKey_Back.ojs";
    /// The 3-key key-test panel, hidden at rest by `FUN_00438080`.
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
        /// `.ojs` record anchor, which the sheet frame carries in frame
        /// pixels and every other control carries dialog-relative.
        fn anchor(&self, sprite: &str, index: usize) -> Option<(i32, i32)> {
            let layer = self.layer(sprite, index)?;
            Some((layer.dx, layer.dy))
        }

        /// [`Self::anchor`] in native frame pixels, the space the
        /// painted probe reads.
        fn native_anchor(&self, sprite: &str, index: usize) -> Option<(i32, i32)> {
            let anchor = self.anchor(sprite, index)?;
            if sprite == SHEET_SPRITE {
                return Some(anchor);
            }
            let origin = self.origin();
            Some((origin.0 + anchor.0, origin.1 + anchor.1))
        }

        /// Largest colour distance between two frame records and the
        /// native point where it happens (a readable failure line).
        fn frame_gap(
            &self,
            sprite: &str,
            left: usize,
            right: usize,
        ) -> Option<(i32, i32, u32, u32)> {
            let anchor = self.anchor(sprite, left)?;
            let frame = self.figure_rect(sprite, left)?;
            let mut best: Option<(u32, i32, i32, u32, u32)> = None;
            for local_y in 0..frame.3 {
                for local_x in 0..frame.2 {
                    let x = anchor.0 + local_x;
                    let y = anchor.1 + local_y;
                    let (Some(left_word), Some(right_word)) = (
                        self.word(sprite, left, x, y),
                        self.word(sprite, right, x, y),
                    ) else {
                        continue;
                    };
                    let distance = rgb_distance(left_word, right_word);
                    if best.is_none_or(|(best, ..)| distance > best) {
                        best = Some((distance, x, y, left_word, right_word));
                    }
                }
            }
            best.filter(|(distance, ..)| *distance > 0)
                .map(|(_, x, y, left_word, right_word)| (x, y, left_word, right_word))
        }

        /// How many native points inside one frame record carry that
        /// record's OWN word at a point where a second record's word
        /// differs. The selected frame must score high; a frame the
        /// exe hides must score zero, because at those points the other
        /// record (or the sheet beneath) paints instead.
        fn frame_word_hits(
            &self,
            frame: &[u32],
            sprite: &str,
            record: usize,
            other: Option<(&str, usize)>,
        ) -> usize {
            let Some(anchor) = self.native_anchor(sprite, record) else {
                return 0;
            };
            let Some(rect) = self.figure_rect(sprite, record) else {
                return 0;
            };
            let mut hits = 0;
            for local_y in 0..rect.3 {
                for local_x in 0..rect.2 {
                    let x = anchor.0 + local_x;
                    let y = anchor.1 + local_y;
                    let Some(word) = self.word(sprite, record, x, y) else {
                        continue;
                    };
                    if let Some((other_sprite, other_record)) = other {
                        if self.word(other_sprite, other_record, x, y) == Some(word) {
                            continue;
                        }
                    }
                    if painted_at(frame, x, y) == word {
                        hits += 1;
                    }
                }
            }
            hits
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

    /// CONFIRMED (fresh REA, OTwo.exe 7.55): the Key sheet entry `FUN_00438080`
    /// (VA `0x438080` / file `0x38080`) dispatches 3KEY (`0x25201003`) on
    /// open; key pump `FUN_00438cb0` (`0x438cb0` / file `0x38cb0`) routes
    /// key-down to 3K reader `FUN_004395e0` (`0x4395e0` / file `0x395e0`),
    /// which maps via the 37-byte DIK table (`FUN_00439230` `0x439230`),
    /// stores raw DIK at `+0x18a + slot` (slot 1 -> `+0x18b`, the shared
    /// bind array), moves the select frame (`0x25500006` -> frame = slot),
    /// and advances `+0x194` skipping index 2. Entry slot painter
    /// `FUN_00439780` (`0x439780`, `ev_1f244cea74ed1bfc69e05a23279543ee0213a68e40c1d17a67554eb01b5b625a`)
    /// starts `+0x194` at 1. SAVE `0x25200016` in click arm `FUN_004383d0`
    /// (`ev_c6b060366349ed86c06bf6ed3b2901bfa8dd75610062b83f99a83b2c050d0d66`)
    /// writes the mode's section through `FUN_00547d10`/`FUN_00547cf0`
    /// (`KEY_1=` appears in both). DIK of `A` is `0x1E` (`0x1e` is table
    /// byte index 14 of `0x198`). Batch ev `ev_c6b060366349ed86c06bf6ed3b2901bfa8dd75610062b83f99a83b2c050d0d66`.
    ///
    /// Live caller chain: main.rs::run_play -> run_windowed_session -> Shell::new(Box<OnlineSession>)
    /// -> WindowHandler::route_key_with_text -> o2jam_shell::route_key_event
    /// -> GameLoop::capture_raw_key (OnlineSession) -> ScreenGame::capture_raw_key
    /// -> OptionsDialog::rebind_armed_lane -> OptionsSettings::set_three_key_dik
    /// -> ScreenGame::paint_at -> options_key_labels::paint_option_key_tab.
    #[test]
    fn live_options_key_press_through_the_session_rebinds_and_repaints_the_glyph() {
        let Some((mut session, server)) = open_key_sheet() else {
            println!(
                "SKIP live_options_key_press_through_the_session_rebinds_and_repaints_the_glyph: \
                 install-root absent"
            );
            return;
        };
        // SAVE writes beside the remembered root; keep it out of the
        // shared install data.
        let save_root = scratch_save_root("options-key-rebind");
        session.game_mut().load_options(&save_root);
        let Some(sheet) = KeySheet::staged() else {
            println!(
                "SKIP live_options_key_press_through_the_session_rebinds_and_repaints_the_glyph: \
                 Key sheet stages no figures"
            );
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
        let route = route_key_event(&mut session, &mut keymap, KeyCode::KeyA, true, Some("a"));
        assert!(
            route.captured && route.text.is_none() && route.edges.is_empty(),
            "the Options sheet must capture the key through the session loop: {route:?}"
        );
        // The sheet opens in 3-key mode (exe `FUN_00438080` dispatches
        // the 3KEY command), so the write lands in the 3-key table the
        // 3-key reader `FUN_004395e0` owns.
        assert!(session.game_mut().options().three_key());
        assert_eq!(
            session.game_mut().options().three_key_dik()[0],
            o2jam_shell::options::dik_of_keycode(KeyCode::KeyA).expect("A has a DIK"),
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
        // The exe's two rebind readers write ONE bind array (+0x18b),
        // and SAVE folds that array into `[Key] KEY_1..7`.
        assert_eq!(
            session.game_mut().lane_bindings().map(|binds| binds[0]),
            Some(Some(KeyCode::KeyA)),
            "the rebound lane must answer the game's lane map"
        );
        let (x, y) = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_SAVE_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        let ini = std::fs::read_to_string(save_root.join("option.ini"))
            .expect("SAVE writes option.ini beside the remembered root");
        let dik = o2jam_shell::options::dik_of_keycode(KeyCode::KeyA).expect("A has a DIK");
        assert!(
            ini.contains(&format!("KEY_1={dik}\n")),
            "the saved profile must carry the rebound lane: {ini}"
        );
        finish(session, server);
    }

    /// CONFIRMED (fresh REA, OTwo.exe 7.55): in the 37-byte table at
    /// `+0x198` built by `FUN_00438080` (VA `0x438080` / file `0x38080`),
    /// LShift is `0x2A` (42), `;` is `0x27` (39), Enter is `0x1C` (28);
    /// 3K reader `FUN_004395e0` (VA `0x4395e0` / file `0x395e0`) accepts
    /// table indices `< 0x25` (all 37, Enter included), writes at
    /// `+0x18a + slot` and advances `+0x194` by `slot%4 + 1` skipping 2
    /// so slot indices cycle 1 -> 3 -> 4 -> 1 (lanes 0 -> 2 -> 3 -> 0).
    /// Entry `FUN_00439780` sets `+0x194 = 1` (laneslot 1); 7K painter
    /// `FUN_00439000` limits indices to `< 0x24` (so Enter index 36 is
    /// 7K-unbound). SAVE via `0x4383d0` (`0x25200016`) writes the bind
    /// array (`KEY_1=42`, `KEY_3=39`, `KEY_4=28`). Evidence
    /// `ev_c6b060366349ed86c06bf6ed3b2901bfa8dd75610062b83f99a83b2c050d0d66`,
    /// `ev_1f244cea74ed1bfc69e05a23279543ee0213a68e40c1d17a67554eb01b5b625a`.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> run_windowed_session -> Shell::new(Box<OnlineSession>)
    ///   -> WindowHandler::route_key_with_text -> o2jam_shell::route_key_event
    ///   -> GameLoop::capture_raw_key (OnlineSession) -> ScreenGame::capture_raw_key
    ///   -> OptionsDialog::rebind_armed_lane -> OptionsSettings::set_three_key_dik.
    #[test]
    fn live_options_key_binds_shift_enter_and_symbol_through_the_session() {
        let Some((mut session, server)) = open_key_sheet() else {
            println!(
                "SKIP live_options_key_binds_shift_enter_and_symbol_through_the_session: \
                 install-root absent"
            );
            return;
        };
        let save_root = scratch_save_root("options-key-symbols");
        session.game_mut().load_options(&save_root);
        // The sheet opens in 3-key mode with slot 1 armed
        // (`FUN_00438080` -> 3KEY -> `FUN_00439780`).
        assert!(session.game_mut().options().three_key());
        assert_eq!(session.game_mut().option_rebind_armed(), Some(0));
        let mut keymap = Keymap::new();
        let mut press = |session: &mut OnlineSession, code: KeyCode| {
            // The session IS the shipped `dyn GameLoop`.
            let route = route_key_event(session, &mut keymap, code, true, None);
            assert!(
                route.captured && route.edges.is_empty(),
                "{code:?} must be captured by the open sheet: {route:?}"
            );
        };
        press(&mut session, KeyCode::ShiftLeft);
        assert_eq!(
            session.game_mut().options().three_key_dik()[0],
            0x2A,
            "L Shift lands in 3K slot 1"
        );
        assert_eq!(session.game_mut().option_rebind_armed(), Some(2));
        press(&mut session, KeyCode::Semicolon);
        assert_eq!(
            session.game_mut().options().three_key_dik()[2],
            0x27,
            "`;` lands in 3K slot 3"
        );
        assert_eq!(session.game_mut().option_rebind_armed(), Some(3));
        press(&mut session, KeyCode::Enter);
        assert_eq!(
            session.game_mut().options().three_key_dik()[3],
            0x1C,
            "Enter lands in 3K slot 4 (a menu key is still a bind key here)"
        );
        assert_eq!(
            session.game_mut().option_rebind_armed(),
            Some(0),
            "the 3K arm wraps over lanes 0, 2, 3"
        );
        assert_eq!(
            session
                .game_mut()
                .lane_bindings()
                .map(|binds| (binds[0], binds[2], binds[3])),
            Some((
                Some(KeyCode::ShiftLeft),
                Some(KeyCode::Semicolon),
                Some(KeyCode::Enter)
            )),
            "the live lane map must name the bound keys"
        );
        let (x, y) = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_SAVE_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        let ini = std::fs::read_to_string(save_root.join("option.ini"))
            .expect("SAVE writes option.ini beside the remembered root");
        for line in ["KEY_1=42", "KEY_3=39", "KEY_4=28"] {
            assert!(
                ini.contains(&format!("{line}\n")),
                "the saved profile must carry {line}: {ini}"
            );
        }
        finish(session, server);
    }

    /// A scratch install root for one SAVE leg: removed first so a
    /// stale profile cannot answer.
    fn scratch_save_root(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("recomp2jam-{name}"));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("scratch root");
        root
    }

    /// CONFIRMED (fresh REA, OTwo.exe 7.55): rest 3K face follows
    /// `FUN_00438080` (VA `0x438080` / file `0x38080`) -> 3KEY click arm
    /// `0x25201003` of `FUN_004383d0` (VA `0x4383d0` / file `0x383d0`),
    /// which sets backdrop control `0x25100001` frame arg 1 (image
    /// record 0 via `FUN_0042f870` `param-1` index rule), shows `0x25500006`
    /// and calls `FUN_00439780` (`0x439780`). `FUN_00439780` sets `+0x194 = 1`
    /// and select frame arg `+0x194` = 1 (record 0 of the 3K select sprite)
    /// and `+0x38` bit-16/flags update `FUN_0042f870(idx+1)` only on the
    /// cell controls `0x25209008..b`; no key-test toggle (`0x2520a005` is
    /// initialized `FUN_004f72b0(0)` off in `FUN_00438080`). Sprite record
    /// indices are install-archive data (`Dialog_Option_Key.ojs`,
    /// `OptionKey_Select_3Key.ojs`), verified against frame selection
    /// statics. Evidence `ev_c6b060366349ed86c06bf6ed3b2901bfa8dd75610062b83f99a83b2c050d0d66`,
    /// `ev_1f244cea74ed1bfc69e05a23279543ee0213a68e40c1d17a67554eb01b5b625a`.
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
            println!(
                "SKIP live_options_key_press_through_the_session_rebinds_and_repaints_the_glyph: \
                 Key sheet stages no figures"
            );
            finish(session, server);
            return;
        };
        let (_, _, three_key_word, seven_key_word) = sheet
            .frame_gap(SHEET_SPRITE, 0, 1)
            .expect("the two mode frames disagree somewhere");
        assert_ne!(
            three_key_word, seven_key_word,
            "the probe separates the frames"
        );
        let frame = paint_frame(&mut session);
        let three_key_ink = sheet.frame_word_hits(&frame, SHEET_SPRITE, 0, Some((SHEET_SPRITE, 1)));
        let seven_key_ink = sheet.frame_word_hits(&frame, SHEET_SPRITE, 1, Some((SHEET_SPRITE, 0)));
        assert!(
            three_key_ink > 1000,
            "the 3-key sheet must paint (matched {three_key_ink} words)"
        );
        assert!(
            three_key_ink > 100 * seven_key_ink.max(1),
            "the 3-key sheet must dominate its differ band ({three_key_ink} own words, \
             {seven_key_ink} 7-key words; the residue is glyph or selection ink that \
             coincides with a frame word)"
        );

        // The note-panel back body repeats the sheet's own band. The
        // exe's rest frame shows the SHEET's words there, so the back
        // body must stay under the opaque sheet (its 7-key face would
        // otherwise cover the 3-key one).
        let back_frame_ink =
            sheet.frame_word_hits(&frame, KEY_BACK_SPRITE, 1, Some((SHEET_SPRITE, 0)));
        assert!(
            back_frame_ink * 20 <= three_key_ink,
            "the note-panel back body must not paint over the sheet \
             ({back_frame_ink} back words against the sheet's {three_key_ink})"
        );

        // The selection frame: the exe shows ONE record of the 3-key
        // selection sprite, on the selected slot only (`FUN_004383d0`
        // sets the select image frame to the slot).
        let selected_ink =
            sheet.frame_word_hits(&frame, THREE_KEY_SELECT_SPRITE, 0, Some((SHEET_SPRITE, 0)));
        assert!(
            selected_ink > 50,
            "the selected slot must carry its selection frame (matched {selected_ink} words)"
        );
        let unselected_ink =
            sheet.frame_word_hits(&frame, THREE_KEY_SELECT_SPRITE, 3, Some((SHEET_SPRITE, 0)));
        assert!(
            unselected_ink * 10 <= selected_ink,
            "an unselected slot must not carry a selection frame \
             ({unselected_ink} frame words against the selected slot's {selected_ink})"
        );

        // No key-test panel at rest (`FUN_00438080` hides it).
        let panel_ink =
            sheet.frame_word_hits(&frame, KEY_TEST_PANEL_SPRITE, 0, Some((SHEET_SPRITE, 0)));
        assert!(
            panel_ink * 100 <= three_key_ink,
            "the key-test panel is hidden at rest ({panel_ink} of its words paint)"
        );
        finish(session, server);
    }

    /// CONFIRMED (fresh REA, OTwo.exe 7.55): 7KEY `0x25201004` arm of
    /// click dispatcher `FUN_004383d0` (VA `0x4383d0` / file `0x383d0`)
    /// sets mode `+0x73 = 2`, sets backdrop `0x25100001` to frame arg 2
    /// (image record 1), hides the 3K select control `0x25500006`, shows
    /// 7K select control `0x25500007`, and calls `FUN_00439000` (VA
    /// `0x439000` / file `0x39000`) which sets `+0x194 = 1` and sets
    /// select frame arg `+0x194` = 1 (record 0 of `OptionKey_Select.ojs`)
    /// so unselected slot records stay off. Evidence
    /// `ev_c6b060366349ed86c06bf6ed3b2901bfa8dd75610062b83f99a83b2c050d0d66`,
    /// `ev_1f244cea74ed1bfc69e05a23279543ee0213a68e40c1d17a67554eb01b5b625a`.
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
            println!(
                "SKIP live_options_key_press_through_the_session_rebinds_and_repaints_the_glyph: \
                 Key sheet stages no figures"
            );
            finish(session, server);
            return;
        };
        let (x, y) = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_7KEY_MODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert!(
            !session.game_mut().options().three_key(),
            "the staged 7KEY selector must select the seven-key family"
        );
        let frame = paint_frame(&mut session);
        let three_key_ink = sheet.frame_word_hits(&frame, SHEET_SPRITE, 0, Some((SHEET_SPRITE, 1)));
        let seven_key_ink = sheet.frame_word_hits(&frame, SHEET_SPRITE, 1, Some((SHEET_SPRITE, 0)));
        assert!(
            seven_key_ink > 100 * three_key_ink.max(1),
            "the 7-key sheet must dominate its differ band ({seven_key_ink} own words, \
             {three_key_ink} 3-key words)"
        );
        let selected_ink =
            sheet.frame_word_hits(&frame, SEVEN_KEY_SELECT_SPRITE, 0, Some((SHEET_SPRITE, 1)));
        assert!(
            selected_ink > 50,
            "the 7-key sheet selects its first slot (matched {selected_ink} words)"
        );
        let unselected_ink =
            sheet.frame_word_hits(&frame, SEVEN_KEY_SELECT_SPRITE, 6, Some((SHEET_SPRITE, 1)));
        assert!(
            unselected_ink * 10 <= selected_ink,
            "an unselected 7-key slot must not carry a selection frame \
             ({unselected_ink} frame words against the selected slot's {selected_ink})"
        );
        finish(session, server);
    }

    /// CONFIRMED (fresh REA, OTwo.exe 7.55): hovering Key-sheet state
    /// controls changes no frame pixel in 3K or 7K. Fresh reads of the
    /// 3K/7K cell painters `FUN_00439780` (VA `0x439780` / file `0x39780`)
    /// and `FUN_00439000` (VA `0x439000` / file `0x39000`), click arm
    /// `FUN_004383d0` (`0x4383d0` / file `0x383d0`) and key pump
    /// `FUN_00438cb0` (`0x438cb0` / file `0x38cb0`) show only cell moves
    /// on selection/rebind (`FUN_0042ff10`) and frame writes
    /// (`FUN_0042f870`) — no hover-state branch on lane cells or the
    /// `0x25500002` back band. Evidence
    /// `ev_1f244cea74ed1bfc69e05a23279543ee0213a68e40c1d17a67554eb01b5b625a`,
    /// `ev_c6b060366349ed86c06bf6ed3b2901bfa8dd75610062b83f99a83b2c050d0d66`.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> run_windowed_session -> Shell::new(Box<OnlineSession>)
    ///   -> OnlineSession::ingest_snapshot -> ScreenGame::paint_at
    ///   -> paint_dialog_frame_states -> dialog_button_has_hover_face.
    #[test]
    fn live_options_key_hover_leaves_the_state_controls_unchanged() {
        let Some((mut session, server)) = open_key_sheet() else {
            println!(
                "SKIP live_options_key_hover_leaves_the_state_controls_unchanged: install-root absent"
            );
            return;
        };
        let seven_lane = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_LANE_FIRST);
        let three_lane = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_3KEY_FIRST + 2);
        let back_band = staged_dialog_centre(Dialog::PlanetOption, KEY_BACK_CODE);
        let changed = |a: &[u32], b: &[u32]| -> usize {
            a.iter()
                .zip(b)
                .filter(|(left, right)| left != right)
                .count()
        };
        assert!(session.game_mut().options().three_key(), "opens in 3K");
        session.ingest_snapshot(&InputSnapshot::motion_to(10, 10));
        let rest_three = paint_frame(&mut session);
        for at in [seven_lane, three_lane, back_band] {
            session.ingest_snapshot(&InputSnapshot::motion_to(at.0, at.1));
            let hovered = paint_frame(&mut session);
            assert_eq!(
                changed(&rest_three, &hovered),
                0,
                "3K: hovering the state control at {at:?} must not repaint the sheet"
            );
        }
        // Click the staged 7KEY button to switch family.
        let (x, y) = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_7KEY_MODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert!(!session.game_mut().options().three_key(), "7K selected");
        session.ingest_snapshot(&InputSnapshot::motion_to(10, 10));
        let rest_seven = paint_frame(&mut session);
        for at in [seven_lane, three_lane, back_band] {
            session.ingest_snapshot(&InputSnapshot::motion_to(at.0, at.1));
            let hovered = paint_frame(&mut session);
            assert_eq!(
                changed(&rest_seven, &hovered),
                0,
                "7K: hovering the state control at {at:?} must not repaint the sheet"
            );
        }
        finish(session, server);
    }
}
