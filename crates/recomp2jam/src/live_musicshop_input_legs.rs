//! Tier 3 live-input legs for Music Shop player controls (#916).
//!
//! Each leg boots through `connect::connect_and_login_with_transport`,
//! walks Room → Music Shop with pointer snapshots, presses a staged
//! `.bnd` rect and checks the painted or wire outcome. The exe reads
//! are in `docs/parity/musicshop-live-input-statics.md`; missing
//! `install-root` skips each leg cleanly (CI has no game data).

#[cfg(test)]
mod live_musicshop_input_tests {
    use std::sync::mpsc::{Receiver, RecvTimeoutError};
    use std::time::Duration;

    use crate::live_leg_support::*;

    use o2jam_net::play::{MusicListAnswer, MusicListEntry};
    use o2jam_net::shop::{EnterShop, ExitShop};
    use o2jam_net::wallet::SyncCashPoint;
    use o2jam_net::{EmptyMessage, Frame};
    use o2jam_render::{Rect, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::screens::side::{
        music_shop_action_at, CheckoutMode, LankingSort, MusicShopAction, MusicShopFace,
        MusicShopGenreFilter, MusicShopMessengerState, MusicShopNotice, SideScreen,
        MSHOP_CART_LEFT_CODE, MSHOP_CART_PAGE_CUR_TENS_CODE, MSHOP_CART_RIGHT_CODE,
        MSHOP_CART_TOGGLE_FIRST_CODE, MSHOP_CONFERENCE_CODE, MSHOP_CURRENT_PROGRESS_CODE,
        MSHOP_DOWN_CANCEL_CODE, MSHOP_DOWN_START_CODE, MSHOP_EXIT_CODE, MSHOP_EX_FIRST_CODE,
        MSHOP_GENRE_FILTER_FIRST_CODE, MSHOP_GIFT_CODE, MSHOP_MESSENGER_CODE,
        MSHOP_MUSICDELETE_CODE, MSHOP_OWNED_FIRST_CODE, MSHOP_PREVIEW_PLATE_CODE,
        MSHOP_RANK_3KEY_CODE, MSHOP_RANK_HEADER_FIRST_CODE, MSHOP_RANK_HEADER_LAST_CODE,
        MSHOP_SEARCH_CODE, MSHOP_SEARCH_EDIT_CODE, MSHOP_SELECT_ALL_CODE, MSHOP_TAB_DELETE_CODE,
        MSHOP_TAB_DOWN_CODE, MSHOP_TITLE_SORT_CODE,
    };
    use o2jam_shell::{GameLoop, InputSnapshot, Keymap, Screen};
    use winit::keyboard::KeyCode;

    use crate::session::OnlineSession;

    /// `IDC_BUTTON_SROOM_MUSICSHOP` (`0x13200037`), the Room tab that
    /// mounts this side screen and posts the empty 5006 entry.
    const MUSICSHOP_TAB_CODE: u32 = 0x1320_0037;
    const MUSICSHOP_TAB_ID: &str = "IDC_BUTTON_SROOM_MUSICSHOP";
    const FIRST_SONG_ID: u32 = 757;
    const PAINT_TIMES_MS: [u64; 3] = [0, 16_667, 50_001];

    /// Synthetic catalog over the installed `.bnd` geometry. Titles
    /// make the first row's repaint unambiguous; no chart bytes enter
    /// the board. Installed archives still supply every clicked rect.
    fn stage_catalog(session: &mut OnlineSession) {
        stage_catalog_names(
            session,
            &["Zulu", "Alpha", "Mike", "Delta", "Echo", "Foxtrot", "Golf"],
        );
    }

    /// Two cart pages of synthetic songs, so a pager press has a real
    /// second page to reach. Row picks from this catalog remain the
    /// producer staged by the first-wave cart guard.
    fn stage_two_page_catalog(session: &mut OnlineSession) {
        stage_catalog_names(
            session,
            &[
                "Zulu", "Alpha", "Mike", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India",
                "Juliet", "Kilo", "Lima",
            ],
        );
    }

    fn stage_catalog_names(session: &mut OnlineSession, names: &[&str]) {
        session.game_mut().set_song_catalog(
            &o2jam_file::parse_ojn_list(&catalog_blob(names)).expect("synthetic catalog parses"),
        );
    }

    /// Synthetic `OJNList.dat` rows over the installed `.bnd` geometry.
    fn catalog_blob(names: &[&str]) -> Vec<u8> {
        let mut blob = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let song_id = FIRST_SONG_ID + u32::try_from(index).expect("catalog index fits a code");
            let mut record = vec![0_u8; 300];
            record[4..8].copy_from_slice(&song_id.to_le_bytes());
            record[8..11].copy_from_slice(b"ojn");
            record[20..24].copy_from_slice(&124_f32.to_le_bytes());
            record[112..112 + name.len()].copy_from_slice(name.as_bytes());
            let file_name = format!("o2ma{song_id}.ojm");
            record[240..240 + file_name.len()].copy_from_slice(file_name.as_bytes());
            blob.extend_from_slice(&record);
        }
        blob
    }

    /// One untagged song plus one song in each of `OJNList.dat` table
    /// 5's five label buckets, so the tier-0 row set differs from the
    /// GOLD bucket this leg presses first.
    fn stage_labelled_catalog(session: &mut OnlineSession) {
        let blob = catalog_blob(&[
            "Lead",
            "GoldOnly",
            "BlackOnly",
            "BlueOnly",
            "RedOnly",
            "SilverOnly",
        ]);
        let entries = o2jam_file::parse_ojn_list(&blob).expect("synthetic catalog parses");
        let labels: Vec<o2jam_file::OjnMidTagEntry> = (1..=5u32)
            .map(|category| o2jam_file::OjnMidTagEntry {
                song_id: FIRST_SONG_ID + category,
                category,
            })
            .collect();
        session
            .game_mut()
            .set_song_catalog_with_labels(&entries, &labels);
    }

    /// Two songs in the GOLD bucket plus one untagged row, so the
    /// direction-word reset has an order to restore inside one tier.
    fn stage_paired_gold_catalog(session: &mut OnlineSession) {
        let blob = catalog_blob(&["Lead", "GoldBeta", "GoldAlpha"]);
        let entries = o2jam_file::parse_ojn_list(&blob).expect("synthetic catalog parses");
        let labels: Vec<o2jam_file::OjnMidTagEntry> =
            [(FIRST_SONG_ID + 1, 1), (FIRST_SONG_ID + 2, 1)]
                .into_iter()
                .map(|(song_id, category)| o2jam_file::OjnMidTagEntry { song_id, category })
                .collect();
        session
            .game_mut()
            .set_song_catalog_with_labels(&entries, &labels);
    }

    /// 4031 owned rows for the download face. The exe confirms the
    /// marks; the shell needs a board to mark and a queue to cancel.
    fn stage_owned_board(session: &mut OnlineSession) {
        let entries = (FIRST_SONG_ID..FIRST_SONG_ID + 7)
            .map(|song_id| MusicListEntry {
                id: u16::try_from(song_id).expect("catalog id fits u16"),
                notes_ex: 3,
                notes_nx: 7,
                notes_hx: 10,
            })
            .collect();
        session.game_mut().stage_music_shop_board(MusicListAnswer {
            entries,
            free_music: false,
        });
    }

    /// Boot → splash → Room → Music Shop through the same pointer
    /// path as `main.rs::run_play`. The 5006 entry is awaited so no
    /// later press can pass while the real room tab is still in flight.
    fn boot_music_shop(port: u16, reports: &Receiver<Frame>) -> OnlineSession {
        let mut session = boot_live_leg_with_art(port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let tab = session
            .game_mut()
            .scene_placements(Screen::Room)
            .iter()
            .find(|placed| placed.code == MUSICSHOP_TAB_CODE)
            .unwrap_or_else(|| panic!("no staged Room placement for {MUSICSHOP_TAB_CODE:#x}"));
        let tab_rect = tab.rect;
        assert_eq!(
            tab.id, MUSICSHOP_TAB_ID,
            "the code pairs with its staged bnd control id"
        );
        let (x, y) = rect_centre(tab_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        paint(&mut session);
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MusicShop),
            "the staged Room tab mounts Music Shop"
        );
        wait_for_enter_shop(reports, MUSICSHOP_TAB_ID);
        while reports.try_recv().is_ok() {}
        session
    }

    /// An entry frame can reach the recorder a beat after the paint.
    fn wait_for_enter_shop(reports: &Receiver<Frame>, tab_id: &str) {
        loop {
            match reports.recv_timeout(Duration::from_secs(3)) {
                Ok(frame) if frame.id == EnterShop::COMMAND => {
                    assert!(frame.payload.is_empty(), "{tab_id} must send an empty 5006");
                    return;
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => panic!("{tab_id} must send 5006 within 3s"),
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("gateway closed before {tab_id} sent 5006")
                }
            }
        }
    }

    /// One point inside a staged rect whose exe code resolves to the
    /// expected action. Earlier `.bnd` plates can own a rect's centre.
    fn staged_action_point(
        session: &mut OnlineSession,
        code: u32,
        expected: impl Fn(MusicShopAction) -> bool,
    ) -> (i32, i32) {
        let placements = session.game_mut().staged_side_placements().to_vec();
        session
            .game_mut()
            .staged_side_control_rects(code)
            .into_iter()
            .flat_map(|rect| {
                (rect.y..rect.y + i32::try_from(rect.h).unwrap_or(0)).flat_map(move |y| {
                    (rect.x..rect.x + i32::try_from(rect.w).unwrap_or(0)).map(move |x| (x, y))
                })
            })
            .find(|(x, y)| music_shop_action_at(&placements, *x, *y).is_some_and(&expected))
            .unwrap_or_else(|| {
                panic!("no staged point resolves to the expected action for {code:#x}")
            })
    }

    fn click_staged_action(
        session: &mut OnlineSession,
        code: u32,
        expected: impl Fn(MusicShopAction) -> bool,
    ) {
        let (x, y) = staged_action_point(session, code, expected);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    }

    fn staged_rect(session: &mut OnlineSession, code: u32) -> Rect {
        session
            .game_mut()
            .staged_side_control_rect(code)
            .unwrap_or_else(|| panic!("no staged Music Shop rect for {code:#x}"))
    }

    /// Paint at explicit times so a static face cannot pass on one
    /// lucky frame (owner self-verify rule, `docs/rig-runbook.md`).
    fn paint_at_frame(session: &mut OnlineSession, now_ms: u64) -> Vec<u32> {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits a buffer index");
        let height = usize::try_from(NATIVE_HEIGHT).expect("native height fits a buffer index");
        let mut buf = vec![0_u32; width * height];
        session.game_mut().paint_at(
            &mut o2jam_render::Frame {
                buf: &mut buf,
                w: width,
                h: height,
            },
            now_ms,
        );
        buf
    }

    fn changed_pixels(before: &[u32], after: &[u32], rect: Rect) -> usize {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let left = usize::try_from(rect.x).expect("rect left fits usize");
        let top = usize::try_from(rect.y).expect("rect top fits usize");
        let columns = usize::try_from(rect.w).expect("rect width fits usize");
        let rows = usize::try_from(rect.h).expect("rect height fits usize");
        (top..top + rows)
            .flat_map(|y| (left..left + columns).map(move |x| y * width + x))
            .filter(|index| before[*index] != after[*index])
            .count()
    }

    /// A wire-quiet press must leave the recording gateway silent for
    /// a bounded interval. A timeout is the absence proof.
    fn assert_no_new_frames(reports: &Receiver<Frame>, label: &str) {
        match reports.recv_timeout(Duration::from_millis(300)) {
            Ok(frame) => panic!("{label} sent opcode {} (exe arm is local)", frame.id),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => panic!("{label}: gateway closed early"),
        }
    }

    /// #916 preview plate: `FUN_004c7f70` (`VA 0x4c7f70`, file
    /// `0xc7f70`) case `0x1a200003` at `VA 0x4c8092..0x4c8173`, file
    /// `0xc8092..0xc8173`, clears the plate and rank frames, then
    /// refills five rows. Evidence `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_art` -> `enter_room_by_clicks` -> staged
    /// Room tab -> `OnlineSession::ingest_snapshot` ->
    /// `ScreenGame::click_music_shop` -> `music_shop_action_at` ->
    /// `MusicShopState::apply_action(ClearPreview)` ->
    /// `clear_page_plates` -> `paint_music_shop_row_selection`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_musicshop_openview_clears_the_painted_preview_plate_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_openview_clears_the_painted_preview_plate_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_catalog(&mut session);

        click_staged_action(&mut session, MSHOP_EX_FIRST_CODE, |action| {
            action == MusicShopAction::SelectRow(0)
        });
        assert_eq!(
            session.game_mut().music_shop_selected_row(),
            Some(0),
            "a real row press stages the row art"
        );
        // The exe's producer for this plate is unpinned (#814), so
        // only the clearing arm can be exercised at the live seam.
        session
            .game_mut()
            .stage_music_shop_preview_plate(MSHOP_PREVIEW_PLATE_CODE);
        assert_eq!(
            session.game_mut().music_shop_preview_plate(),
            Some(MSHOP_PREVIEW_PLATE_CODE)
        );

        let row_rect = staged_rect(&mut session, MSHOP_EX_FIRST_CODE);
        let before: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        click_staged_action(&mut session, MSHOP_PREVIEW_PLATE_CODE, |action| {
            action == MusicShopAction::ClearPreview
        });

        assert_eq!(
            session.game_mut().music_shop_preview_plate(),
            None,
            "the staged preview plate must clear"
        );
        assert_eq!(
            session.game_mut().music_shop_selected_row(),
            None,
            "the staged row art must clear with the plate"
        );
        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&before[index], &after, row_rect) > 0,
                "the cleared row must re-ink at {now_ms} ms"
            );
        }
        assert_no_new_frames(&gateway.reports, "OPENVIEW plate clear");
        finish(session, gateway.server);
    }

    /// #916 cart row: `FUN_004c7f70` case range `0x1a01b05f..0x64`
    /// dispatches at `VA 0x4c8663` (file `0xc8663`). The arm resolves
    /// the pressed control, reads its word at `+0x68` and 16-bit word
    /// at `+0x64`, passes them to `FUN_0053b9b0`, then refreshes the
    /// cart; it sends no wire frame. Evidence
    /// `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`,
    /// `ev_bb2d1598f84fcc2ef32679f1b1ef5ec14b422466680aca56b9b7604b5ab88f53`.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` -> staged Room tab ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_music_shop`
    /// -> `music_shop_action_at` -> `MusicShopState::apply_action(CartRemove(0))`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_musicshop_cart_row_removes_the_picked_song_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_cart_row_removes_the_picked_song_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_catalog(&mut session);

        click_staged_action(&mut session, MSHOP_EX_FIRST_CODE, |action| {
            action == MusicShopAction::SelectRow(0)
        });
        assert_eq!(
            session.game_mut().music_shop_cart(),
            vec![FIRST_SONG_ID],
            "the row press fills the first cart slot"
        );
        click_staged_action(&mut session, MSHOP_TAB_DELETE_CODE, |action| {
            action == MusicShopAction::Face(MusicShopFace::Cart)
        });
        assert_eq!(
            session.game_mut().music_shop_face(),
            MusicShopFace::Cart,
            "the staged cart tab mounts the cart face"
        );

        let cart_rect = staged_rect(&mut session, MSHOP_CART_TOGGLE_FIRST_CODE);
        let before: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        click_staged_action(&mut session, MSHOP_CART_TOGGLE_FIRST_CODE, |action| {
            action == MusicShopAction::CartRemove(0)
        });

        assert!(
            session.game_mut().music_shop_cart().is_empty(),
            "the staged cart row must drop the picked song"
        );
        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&before[index], &after, cart_rect) > 0,
                "the emptied cart row must re-ink at {now_ms} ms"
            );
        }
        assert_no_new_frames(&gateway.reports, "cart row toggle");
        finish(session, gateway.server);
    }

    /// #916 download confirm and cancel: `FUN_004c7f70` cases
    /// `0x1a20000e` at `VA 0x4c8178..0x4c8240` and `0x1a20000f` at
    /// `VA 0x4c8240..0x4c8271` (file offsets equal those VAs minus
    /// `0x400000`). START checks the `+0x448` busy flag and
    /// `FUN_004f7a10`'s transfer word, clears both progress plates and
    /// starts the worker; CANCEL posts type 2 with the CP949 literal
    /// at `VA 0x64a710` (file `0x24a710`) only while a transfer stands.
    /// Evidence `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`,
    /// `ev_355e0e330d36b12b28e79b6a74fa4d65747d29fbc8607c97abf0bf8c2ad9a7e7`.
    ///
    /// Live caller chain: `main.rs::run_play` -> staged Room tab ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_music_shop`
    /// -> `MusicShopState::apply_action(DownStart / DownCancel)` ->
    /// `ScreenGame::begin_music_download` / `MusicDownload::clear`
    /// -> `paint_music_shop_progress` / `paint_music_shop_notice`.
    /// OPEN DEVIATION: the exe arm `0x1a20000f` only posts the confirm
    /// notice; the second-press clear (`MusicDownload::clear`) is
    /// shell-local and not statically traced. Next evidence step: trace
    /// the type-2 confirm handler for VA `0x64a710` and the
    /// `0x20000004` notify.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_musicshop_download_confirm_and_cancel_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_download_confirm_and_cancel_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_catalog(&mut session);
        stage_owned_board(&mut session);
        click_staged_action(&mut session, MSHOP_TAB_DOWN_CODE, |action| {
            action == MusicShopAction::Face(MusicShopFace::Download)
        });
        click_staged_action(&mut session, MSHOP_OWNED_FIRST_CODE, |action| {
            action == MusicShopAction::OwnedRow(0)
        });
        assert!(
            session.game_mut().music_shop_owned_rows()[0].marked,
            "the staged owned row must be checked"
        );

        let progress_rect = staged_rect(&mut session, MSHOP_CURRENT_PROGRESS_CODE);
        let before: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        click_staged_action(&mut session, MSHOP_DOWN_START_CODE, |action| {
            action == MusicShopAction::DownStart
        });
        assert!(
            session.game_mut().music_download().is_running(),
            "DOWN_START must arm the staged transfer"
        );
        assert_eq!(
            session.game_mut().music_download().requests()[0].song_id,
            u16::try_from(FIRST_SONG_ID).expect("catalog id fits u16"),
            "the checked owned row supplies the queued song"
        );
        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&before[index], &after, progress_rect) > 0,
                "the armed transfer must re-ink progress at {now_ms} ms"
            );
        }

        click_staged_action(&mut session, MSHOP_DOWN_CANCEL_CODE, |action| {
            action == MusicShopAction::DownCancel
        });
        assert_eq!(
            session.game_mut().music_shop_notice(),
            Some((MusicShopNotice::CancelDownload, MSHOP_DOWN_CANCEL_CODE)),
            "the first DOWN_CANCEL press only asks"
        );
        assert!(
            session.game_mut().music_download().is_running(),
            "the unconfirmed press keeps the transfer queued"
        );
        click_staged_action(&mut session, MSHOP_DOWN_CANCEL_CODE, |action| {
            action == MusicShopAction::DownCancel
        });
        assert_eq!(
            session.game_mut().music_shop_notice(),
            None,
            "the confirmed press dismisses the sheet"
        );
        assert!(
            !session.game_mut().music_download().is_running(),
            "the confirmed DOWN_CANCEL drops the staged queue"
        );
        assert!(
            session.game_mut().music_download().requests().is_empty(),
            "no transfer request survives the confirm"
        );
        assert_no_new_frames(&gateway.reports, "download confirm/cancel");
        finish(session, gateway.server);
    }

    /// #916 cart pager: `FUN_004c7f70` cases `0x1a20005e` at
    /// `VA 0x4ca29d..0x4ca2fc` and `0x1a20005f` at
    /// `VA 0x4ca301..0x4ca375` (files `0xc829d..0xc82fc` and
    /// `0xc8301..0xc8375`). LEFT updates the page word `+0x4ec` modulo
    /// the count at `+0x4f0` only while the page and cart-face flag
    /// `+0x4e8` are non-zero (page zero holds); RIGHT clamps at the count
    /// and checks the bag count through `FUN_0053bbb0`. Both refresh the
    /// five rows via `FUN_004cf960`. Evidence
    /// `ev_67f43f27f0146f1e2a73920fda8ab65de92271ed8be6bc949661a49709bd5e0c`,
    /// `ev_f9edc3afe35a61ba3fbd59ba7ada8d7721dc515a6b01ee8bbc6749be1f784011`,
    /// `ev_01758c076be9b7b6bcaf0ffa4ca4b24858d584085de0dab62bf3f717f254a59a`.
    ///
    /// Live caller chain: `main.rs::run_play` -> staged Room tab ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_music_shop`
    /// -> `music_shop_action_at` -> `MusicShopState::apply_action(CartNext
    /// / CartPrev)` -> `paint_music_shop_cart`. Archives absent -> skip
    /// cleanly (CI has no game data).
    #[test]
    fn tier3_live_musicshop_cart_pager_holds_left_and_clamps_right_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_cart_pager_holds_left_and_clamps_right_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_two_page_catalog(&mut session);
        // Row picks are the first wave's producer. Here they are staged
        // at the seam so this guard isolates the pager arms.
        for song_id in FIRST_SONG_ID..FIRST_SONG_ID + 10 {
            session.game_mut().music_shop_cart_push(song_id);
        }
        click_staged_action(&mut session, MSHOP_TAB_DELETE_CODE, |action| {
            action == MusicShopAction::Face(MusicShopFace::Cart)
        });
        assert_eq!(
            session.game_mut().music_shop_cart_pages(),
            2,
            "ten staged songs make two cart pages"
        );
        assert_eq!(session.game_mut().music_shop_cart_page(), 0);

        let digit_rect = staged_rect(&mut session, MSHOP_CART_PAGE_CUR_TENS_CODE);
        let row_rect = staged_rect(&mut session, MSHOP_CART_TOGGLE_FIRST_CODE);
        let before: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        click_staged_action(&mut session, MSHOP_CART_RIGHT_CODE, |action| {
            action == MusicShopAction::CartNext
        });
        assert_eq!(
            session.game_mut().music_shop_cart_page(),
            1,
            "RIGHT must reach the second cart page"
        );
        assert_eq!(
            session.game_mut().music_shop_visible_cart()[0].title,
            "Foxtrot",
            "the second page must show the sixth staged cart song"
        );
        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&before[index], &after, digit_rect) > 0,
                "the stepped cart digit must re-ink at {now_ms} ms"
            );
            assert!(
                changed_pixels(&before[index], &after, row_rect) > 0,
                "the second page's cart row must re-ink at {now_ms} ms"
            );
        }

        click_staged_action(&mut session, MSHOP_CART_RIGHT_CODE, |action| {
            action == MusicShopAction::CartNext
        });
        assert_eq!(
            session.game_mut().music_shop_cart_page(),
            1,
            "RIGHT must clamp at the last cart page"
        );
        click_staged_action(&mut session, MSHOP_CART_LEFT_CODE, |action| {
            action == MusicShopAction::CartPrev
        });
        assert_eq!(
            session.game_mut().music_shop_cart_page(),
            0,
            "LEFT must step back from the second cart page"
        );
        click_staged_action(&mut session, MSHOP_CART_LEFT_CODE, |action| {
            action == MusicShopAction::CartPrev
        });
        assert_eq!(
            session.game_mut().music_shop_cart_page(),
            0,
            "LEFT at the first cart page holds"
        );
        assert_no_new_frames(&gateway.reports, "cart pager presses");
        finish(session, gateway.server);
    }

    /// #916 gift checkout: `FUN_004c7f70` case `0x1a200073` at
    /// `VA 0x4c850f..0x4c865e` (file `0xc850f..0xc865e`) gates on
    /// `FUN_00556680(0)`, runs the BUYITEM bag comparisons, writes `2`
    /// to state byte `+0x534`, and sends empty opcode `0x1397` via the
    /// state vtable slot `+0x5c`. Evidence
    /// `ev_67f43f27f0146f1e2a73920fda8ab65de92271ed8be6bc949661a49709bd5e0c`,
    /// `ev_d07672950ea899fab68bc00bff9a60cad0a7f3ae2f4f4ac412eff74f052f2a56`.
    ///
    /// Live caller chain: `main.rs::run_play` -> staged Room tab ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_music_shop`
    /// -> `MusicShopAction::CartGift` -> `ScreenGame::run_music_shop_checkout`
    /// -> `MusicShopState::approve_checkout` -> `PendingOutbox` ->
    /// `OnlineSession::poll_wire` -> empty C2S 5015. Archives absent ->
    /// skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_musicshop_gift_item_sends_one_5015_as_mode_two_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_gift_item_sends_one_5015_as_mode_two_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_catalog(&mut session);
        click_staged_action(&mut session, MSHOP_EX_FIRST_CODE, |action| {
            action == MusicShopAction::SelectRow(0)
        });
        let picked_song = session.game_mut().music_shop_cart()[0];
        // The installed .bnd stages row-buy rects absolute; the live
        // hit-test needs row-local templates. The bag producer is
        // staged at the seam, as in the first-wave BUYITEM leg.
        session.game_mut().music_shop_bag_push(picked_song, true);
        let prices: Vec<o2jam_file::OjnMidParamEntry> = (FIRST_SONG_ID..FIRST_SONG_ID + 7)
            .map(|song_id| o2jam_file::OjnMidParamEntry {
                song_id,
                param_a: 0,
                param_b: 40,
                anchor: o2jam_file::OJN_MID_TABLE3_ANCHOR,
            })
            .collect();
        session.game_mut().stage_music_shop_prices(&prices);
        session
            .game_mut()
            .set_myroom_character(o2jam_net::CharacterInfo {
                gem: 500,
                o2_cash: 500,
                music_cash: 500,
                item_cash: 500,
                ..o2jam_net::CharacterInfo::default()
            });
        paint(&mut session);
        assert_no_new_frames(&gateway.reports, "gift staging");

        let gift_point = staged_action_point(&mut session, MSHOP_GIFT_CODE, |action| {
            action == MusicShopAction::CartGift
        });
        session.ingest_snapshot(&InputSnapshot::click_at(gift_point.0, gift_point.1));
        paint(&mut session);
        assert_eq!(
            session.game_mut().music_shop_payment_mode(),
            Some(CheckoutMode::Gift),
            "the staged GIFTITEM rect must write exe mode 2"
        );
        let body = wait_for_opcode(&gateway.reports, 5015);
        assert!(body.is_empty(), "GIFTITEM sends one empty 5015");
        assert_no_new_frames(&gateway.reports, "the frame after GIFTITEM");
        assert_eq!(
            session.game_mut().take_music_buy(),
            None,
            "GIFTITEM must not queue the 5010 reply opcode"
        );
        finish(session, gateway.server);
    }

    /// #916 select-all: `FUN_004c7f70` case `0x1a200084` at
    /// `VA 0x4ca37a..0x4ca52b` (file `0xc837a..0xc852b`) reads the
    /// mark count word `+0x450`: zero calls `FUN_004cd310(1)` to mark
    /// up to five rows, non-zero calls `FUN_004cd310(0)` to clear,
    /// and the six owned-row frames turn off. `FUN_004cd310`
    /// (`VA 0x4cd310`, file `0xcd310`) walks both owned boards with a
    /// five-row cap on the marked path. Evidence
    /// `ev_01758c076be9b7b6bcaf0ffa4ca4b24858d584085de0dab62bf3f717f254a59a`,
    /// `ev_12263a7e2848a3932c2749d37ff197716b7e34045d4ece75ffef5a6c723d4e04`.
    ///
    /// Live caller chain: `main.rs::run_play` -> staged Room tab ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_music_shop`
    /// -> `music_shop_action_at` -> `MusicShopState::apply_action(SelectAll)`
    /// -> `paint_music_shop_owned_rows`. Archives absent -> skip cleanly
    /// (CI has no game data).
    #[test]
    fn tier3_live_musicshop_select_all_marks_then_clears_owned_rows_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_select_all_marks_then_clears_owned_rows_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_catalog(&mut session);
        stage_owned_board(&mut session);
        click_staged_action(&mut session, MSHOP_TAB_DOWN_CODE, |action| {
            action == MusicShopAction::Face(MusicShopFace::Download)
        });

        // The Download face paints the transfer panel, not owned
        // rows. Turn to the cart face, where the owned rows are
        // inked, before reading pixels.
        click_staged_action(&mut session, MSHOP_TAB_DELETE_CODE, |action| {
            action == MusicShopAction::Face(MusicShopFace::Cart)
        });
        // No row is marked on entry (state +0x450 is zero), so the
        // first SELECTALL marks the rows; the second clears them.
        let mark_rect = staged_rect(&mut session, MSHOP_OWNED_FIRST_CODE + 1);
        let clear_rect = staged_rect(&mut session, MSHOP_OWNED_FIRST_CODE);
        let before: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        click_staged_action(&mut session, MSHOP_SELECT_ALL_CODE, |action| {
            action == MusicShopAction::SelectAll
        });
        assert_eq!(
            session.game_mut().music_shop_select_all(),
            Some(true),
            "the first SELECTALL press marks the owned rows"
        );
        assert!(
            session
                .game_mut()
                .music_shop_owned_rows()
                .iter()
                .all(|row| row.marked),
            "no staged owned row survives unmarked"
        );
        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&before[index], &after, mark_rect) > 0,
                "the marked rows must re-ink at {now_ms} ms"
            );
        }

        let before_clear: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        click_staged_action(&mut session, MSHOP_SELECT_ALL_CODE, |action| {
            action == MusicShopAction::SelectAll
        });
        assert_eq!(
            session.game_mut().music_shop_select_all(),
            Some(false),
            "the second SELECTALL press must clear the marks"
        );
        assert!(
            session
                .game_mut()
                .music_shop_owned_rows()
                .iter()
                .all(|row| !row.marked),
            "no staged owned row stays marked"
        );
        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&before_clear[index], &after, clear_rect) > 0,
                "the cleared rows must re-ink at {now_ms} ms"
            );
        }
        assert_no_new_frames(&gateway.reports, "select-all presses");
        finish(session, gateway.server);
    }

    /// #916 owned delete: `FUN_004c7f70` case `0x1a20007a` at
    /// `VA 0x4ca530..0x4ca56f` (file `0xca530..0x4ca56f`) asks through
    /// `FUN_00478c90` when the `+0x448` transfer gate is clear and the
    /// `FUN_004fbd10` count (words `+0x88`/`+0x8c`, stride `8`) is
    /// nonzero. The CP949 question lives at `VA 0x64a5d4` (file
    /// `0x24a5d4`). Evidence
    /// `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`,
    /// `ev_0c84d8fe81c9e40b836a922f43f303d90919f25bc748ae959563981cde400ae9`,
    /// `ev_cfaeb4078970d65f5978837ae4b1d2475c24e07d5680b47fb452529844083afd`.
    /// The delete rect shares its geometry with DOWN_START; face tab
    /// `FUN_004c7d50` (`VA 0x4c7d50`, file `0xc7d50`) writes `+0x90`
    /// (`ev_4899c84f8648d8535b71f8d95a46d73b9c9296dc7b6570bf8d4dd06414fd3d59`).
    ///
    /// Live caller chain: `main.rs::run_play` -> staged Room tab ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_music_shop`
    /// -> `music_shop_action_at` -> `MusicShopState::apply_action(MusicDelete)`
    /// -> `post_notice` -> `paint_music_shop_notice`. The confirmed
    /// message arm stays OPEN; the guard claims only the two local
    /// presses. Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_musicshop_music_delete_asks_then_clears_owned_marks_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_music_delete_asks_then_clears_owned_marks_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_catalog(&mut session);
        stage_owned_board(&mut session);
        click_staged_action(&mut session, MSHOP_TAB_DOWN_CODE, |action| {
            action == MusicShopAction::Face(MusicShopFace::Download)
        });
        click_staged_action(&mut session, MSHOP_OWNED_FIRST_CODE, |action| {
            action == MusicShopAction::OwnedRow(0)
        });
        assert!(
            session.game_mut().music_shop_owned_rows()[0].marked,
            "a real owned row press must supply the delete selection"
        );
        // DOWN_START's plate overlaps the delete rect on the Download
        // face. The cart face keeps the delete hit area reachable.
        click_staged_action(&mut session, MSHOP_TAB_DELETE_CODE, |action| {
            action == MusicShopAction::Face(MusicShopFace::Cart)
        });

        let delete_rect = staged_rect(&mut session, MSHOP_MUSICDELETE_CODE);
        let before: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        // DOWN_START shares this rect; the live hit path resolves it
        // to MUSICDELETE only on the Cart face (see the statics note).
        let (delete_x, delete_y) = rect_centre(delete_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(delete_x, delete_y));
        assert_eq!(
            session.game_mut().music_shop_notice(),
            Some((MusicShopNotice::DeleteFiles, MSHOP_MUSICDELETE_CODE)),
            "the first MUSICDELETE press must ask"
        );
        assert!(
            session.game_mut().music_shop_owned_rows()[0].marked,
            "the unconfirmed press keeps the owned selection"
        );
        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&before[index], &after, delete_rect) > 0,
                "the delete question must ink its staged rect at {now_ms} ms"
            );
        }

        session.ingest_snapshot(&InputSnapshot::click_at(delete_x, delete_y));
        assert_eq!(
            session.game_mut().music_shop_notice(),
            None,
            "the confirmed press dismisses the delete question"
        );
        assert!(
            session
                .game_mut()
                .music_shop_owned_rows()
                .iter()
                .all(|row| !row.marked),
            "no staged owned row survives the confirmed delete"
        );
        assert_no_new_frames(&gateway.reports, "MUSICDELETE presses");
        finish(session, gateway.server);
    }

    /// #916 conference: `FUN_004c7f70` case `0x1a200087` at
    /// `VA 0x4ca57a..0x4ca591` (file `0xca57a..0x4ca591`) posts UI-event
    /// type `0x14` through `FUN_00478c90` with no code, text or gate.
    /// Evidence
    /// `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`,
    /// `ev_0c84d8fe81c9e40b836a922f43f303d90919f25bc748ae959563981cde400ae9`.
    /// The exe's source for the id-`0x14` copy stays OPEN; the guard
    /// pins the id and the staged paint, not a guessed translation.
    ///
    /// Live caller chain: `main.rs::run_play` -> staged Room tab ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_music_shop`
    /// -> `music_shop_action_at` -> `MusicShopState::apply_action(Conference)`
    /// -> `post_notice` -> `paint_music_shop_notice`. Archives absent ->
    /// skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_musicshop_conference_posts_the_type_twenty_notice_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_conference_posts_the_type_twenty_notice_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_catalog(&mut session);

        let conference_rect = staged_rect(&mut session, MSHOP_CONFERENCE_CODE);
        let before: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        click_staged_action(&mut session, MSHOP_CONFERENCE_CODE, |action| {
            action == MusicShopAction::Conference
        });
        let notice = session.game_mut().music_shop_notice();
        assert_eq!(
            notice,
            Some((MusicShopNotice::Conference, MSHOP_CONFERENCE_CODE)),
            "the staged CONFERENCE rect must post the id-only notice"
        );
        assert_eq!(
            notice.and_then(|(kind, _)| kind.notice_type()),
            Some(0x14),
            "the exe's CONFERENCE notice id is 0x14"
        );
        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&before[index], &after, conference_rect) > 0,
                "the CONFERENCE notice must ink its staged rect at {now_ms} ms"
            );
        }
        assert_no_new_frames(&gateway.reports, "CONFERENCE press");
        finish(session, gateway.server);
    }

    /// #916 messenger: `FUN_004c7f70` case `0x1a200088` at
    /// `VA 0x4ca592..0x4ca6c8` (file `0xca592..0x4ca6c8`) calls
    /// `FUN_004d6890(0)` then reads the two words at `DAT_007684d8 + 8`
    /// and `+4`. It posts either the CP949 string at `VA 0x647dc0`
    /// (file `0x247dc0`, type `2`, code `0x13200048`) or the one at
    /// `VA 0x647e08` (file `0x247e08`, type `1`); id `0x15` needs both
    /// words nonzero. Evidence
    /// `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`,
    /// `ev_0c84d8fe81c9e40b836a922f43f303d90919f25bc748ae959563981cde400ae9`,
    /// `ev_b3d1f32dd1e4c4f954b756b011c8ae610e8f137f7d03381f39d3edba9344b5fa`,
    /// `ev_b53bb18b626efd4db86767f63b39d3f7e841b8b81bf6f691e5359bd6ee48e71b`.
    /// The source of those two globals stays OPEN; the guard stages the
    /// matching shell state instead of inventing a runtime producer.
    ///
    /// Live caller chain: `main.rs::run_play` -> staged Room tab ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_music_shop`
    /// -> `music_shop_action_at` -> `MusicShopState::apply_action(Messenger)`
    /// -> `post_notice` -> `paint_music_shop_notice`. Archives absent ->
    /// skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_musicshop_messenger_posts_both_pinned_branch_notices_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_messenger_posts_both_pinned_branch_notices_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_catalog(&mut session);

        let messenger_rect = staged_rect(&mut session, MSHOP_MESSENGER_CODE);
        let before: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        click_staged_action(&mut session, MSHOP_MESSENGER_CODE, |action| {
            action == MusicShopAction::Messenger
        });
        let notice = session.game_mut().music_shop_notice();
        assert_eq!(
            notice,
            Some((MusicShopNotice::MessengerUnavailable, MSHOP_MESSENGER_CODE)),
            "the default MESSENGER branch must post the connection-lost notice"
        );
        assert_eq!(
            notice.map(|(kind, _)| kind.text()),
            Some(MusicShopNotice::MessengerUnavailable.text()),
            "the connection-lost copy comes from VA 0x647dc0"
        );
        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&before[index], &after, messenger_rect) > 0,
                "the connection-lost notice must ink its staged rect at {now_ms} ms"
            );
        }

        session
            .game_mut()
            .set_music_shop_messenger_state(MusicShopMessengerState::Loading);
        let before_loading: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        click_staged_action(&mut session, MSHOP_MESSENGER_CODE, |action| {
            action == MusicShopAction::Messenger
        });
        let loading = session.game_mut().music_shop_notice();
        assert_eq!(
            loading,
            Some((MusicShopNotice::MessengerLoading, MSHOP_MESSENGER_CODE)),
            "the loading MESSENGER branch must post the second notice"
        );
        assert_eq!(
            loading.map(|(kind, _)| kind.text()),
            Some(MusicShopNotice::MessengerLoading.text()),
            "the loading copy comes from VA 0x647e08"
        );
        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&before_loading[index], &after, messenger_rect) > 0,
                "the loading notice must re-ink the staged rect at {now_ms} ms"
            );
        }
        assert_no_new_frames(&gateway.reports, "MESSENGER presses");
        finish(session, gateway.server);
    }

    /// #916 remaining cart rows: codes `0x1a01b061..0x64` share the
    /// first row's case at `VA 0x4c8663` (file `0xc8663`), reached by
    /// the range compare at `VA 0x4c7ff6..0x4c8016`. Every press
    /// resolves its control, passes its `+0x68` word and `+0x64` short
    /// to `FUN_0053b9b0` (`VA 0x53b9b0`, file `0x13b9b0`) and refreshes
    /// with `FUN_004cf960` (`VA 0x4cf960`, file `0xcf960`); no wire
    /// frame is sent. Evidence
    /// `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`,
    /// `ev_a4b3db522d21c4bccfc6c7a1ded1a29323a86dfe13316d0a5c4a337d7533ed3f`.
    ///
    /// Live caller chain: `main.rs::run_play` -> staged Room tab ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_music_shop`
    /// -> `music_shop_action_at` -> `MusicShopState::apply_action(CartRemove(1..4))`
    /// -> `paint_music_shop_cart`. The first row is already guarded by
    /// the first wave; this leg covers the four range siblings. Archives
    /// absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_two_page_catalog(&mut session);
        // Row picks are the first wave's producer. Staging the cart at
        // the seam isolates these four range arms from that producer.
        for song_id in FIRST_SONG_ID..FIRST_SONG_ID + 5 {
            session.game_mut().music_shop_cart_push(song_id);
        }
        click_staged_action(&mut session, MSHOP_TAB_DELETE_CODE, |action| {
            action == MusicShopAction::Face(MusicShopFace::Cart)
        });
        assert_eq!(session.game_mut().music_shop_cart().len(), 5);

        let staged_songs: Vec<u32> = session.game_mut().music_shop_cart();
        // Descending slots keep the earlier cells in place: removing
        // a row shifts the cells after it, like the exe's five-song
        // cart refresh.
        for slot in (1..5).rev() {
            let song_id = staged_songs[slot];
            let row_rect = staged_rect(&mut session, MSHOP_CART_TOGGLE_FIRST_CODE + slot as u32);
            let before: Vec<Vec<u32>> = PAINT_TIMES_MS
                .iter()
                .map(|now_ms| paint_at_frame(&mut session, *now_ms))
                .collect();
            click_staged_action(
                &mut session,
                MSHOP_CART_TOGGLE_FIRST_CODE + slot as u32,
                |action| action == MusicShopAction::CartRemove(slot),
            );
            assert!(
                !session.game_mut().music_shop_cart().contains(&song_id),
                "cart row {slot} must drop its staged song"
            );
            for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
                let after = paint_at_frame(&mut session, *now_ms);
                assert!(
                    changed_pixels(&before[index], &after, row_rect) > 0,
                    "cart row {slot} must re-ink at {now_ms} ms"
                );
            }
        }
        assert_eq!(
            session.game_mut().music_shop_cart(),
            vec![FIRST_SONG_ID],
            "only the first wave's row survives the four range presses"
        );
        assert_no_new_frames(&gateway.reports, "remaining cart rows");
        finish(session, gateway.server);
    }

    /// #916 search edit: `IDC_EDIT_MSHOP_SEARCH` (`0x1a30007b`) has no
    /// case of its own in the dispatch. The SEARCH arm reads its text:
    /// `MOV ECX, dword ptr [EDX + 0x1ac]` at `VA 0x4c8c43` (file
    /// `0xc8c43`) loads the edit object out of state `+0x1ac`, and
    /// `CALL 0x00517fb0` at `VA 0x4c8c49` (file `0xc8c49`) returns its
    /// character data for the case-`0x1a20007c` compare. `FUN_00517fb0`
    /// (`VA 0x517fb0`, file `0x117fb0`) hands back the inline buffer at
    /// `+0x64` while the word at `+0x78` stays below `0x10`, and the
    /// `+0x64` pointer otherwise. The arm then compares that string with
    /// the query stored at byte `+0x254` of the same state, lowercases
    /// needle and titles, and marks matches in the `0x1b4`-stride
    /// vector. Evidence
    /// `ev_683abb24e2519f11fdceb8d5a24fd1bd6a69cd658865351f05ce39f09cee5763`,
    /// `ev_0b03ec6294b0109bd01736d09da9408cdc69ed1c73e332016041391027f373fa`,
    /// `ev_320ff138ab27c588ea0cc8f46e75455c9f5a0806f972cae3eabf0c7f27b35f64`,
    /// `ev_bc93553aa825d3f87b275b5d98fa9ef2bf2f31ce842795143bf714541cb6c8b0`,
    /// `ev_4f3520ba794b143e07cab9deedb41b1c1a3dbc166ad5c25f654c97db2b96ab99`.
    /// The staged code the object at `+0x1ac` carries comes from the
    /// `.bnd` bind path, not an immediate; that stays OPEN, as does
    /// whether the exe's edit needs focus before it takes a keystroke.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` -> `boot_music_shop`
    /// -> staged Room tab -> `OnlineSession::ingest_snapshot` ->
    /// `o2jam_shell::route_key_event` -> `GameLoop::text_input` ->
    /// `ScreenGame::text_input` -> `ScreenGame::push_music_shop_search_char`
    /// -> `paint_music_shop_search`; then the staged SEARCH rect ->
    /// `ScreenGame::click_music_shop` -> `music_shop_action_at` ->
    /// `MusicShopState::apply_action(Search)` -> `visible_rows`. Archives
    /// absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_catalog(&mut session);
        // The board mounts on the NEW entry face, which carries the
        // promo plate and no catalog. A genre press leaves it for the
        // list face without staging a label bucket, so every synthetic
        // song stays visible before the query.
        click_staged_action(&mut session, MSHOP_GENRE_FILTER_FIRST_CODE + 5, |action| {
            matches!(action, MusicShopAction::Genre(_))
        });
        let listed = session.game_mut().music_shop_visible_rows().len();
        assert!(listed > 1, "the genre press must show the whole catalog");

        let edit_rect = staged_rect(&mut session, MSHOP_SEARCH_EDIT_CODE);
        let hint = paint_at_frame(&mut session, 0);
        assert_eq!(
            session.game_mut().music_shop_search_draft(),
            "",
            "the staged edit starts empty and paints its pinned hint"
        );
        let mut keymap = Keymap::new();
        for (code, text) in [(KeyCode::KeyA, "a"), (KeyCode::KeyL, "l")] {
            let route = route_raw_key(&mut session, &mut keymap, code, Some(text));
            assert!(
                !route.captured && route.text.is_some(),
                "the open board must take the typed {text:?} as edit text"
            );
        }
        paint(&mut session);
        assert_eq!(
            session.game_mut().music_shop_search_draft(),
            "al",
            "both typed letters must reach the staged search edit"
        );
        let typed = paint_at_frame(&mut session, 16_667);
        assert!(
            changed_pixels(&hint, &typed, edit_rect) > 0,
            "the staged search edit must ink the typed draft over its hint"
        );

        let first_row = staged_rect(&mut session, MSHOP_EX_FIRST_CODE);
        let before_search = paint_at_frame(&mut session, 50_001);
        click_staged_action(&mut session, MSHOP_SEARCH_CODE, |action| {
            action == MusicShopAction::Search
        });
        assert!(
            session.game_mut().music_shop_search_active(),
            "the SEARCH press must consume the typed edit text"
        );
        assert_eq!(
            session.game_mut().music_shop_search_hits(),
            &[FIRST_SONG_ID + 1],
            "only Alpha holds the typed query"
        );
        let rows = session.game_mut().music_shop_visible_rows();
        assert!(
            !rows.is_empty()
                && rows
                    .iter()
                    .all(|row| row.song.title.to_lowercase().contains("al")),
            "every visible row must hold the typed query"
        );
        let after_search = paint_at_frame(&mut session, 50_001);
        assert!(
            changed_pixels(&before_search, &after_search, first_row) > 0,
            "the filtered table must re-ink the staged first row"
        );
        assert_no_new_frames(&gateway.reports, "search edit press");
        finish(session, gateway.server);
    }

    /// Every frame the gateway records in a bounded quiet window, so the
    /// exit sequence can be asserted instead of waited for. A dropped
    /// send then reads as an empty left side, never as a hung run.
    fn frames_in_the_quiet_window(reports: &Receiver<Frame>) -> Vec<(u16, Vec<u8>)> {
        let mut frames = Vec::new();
        loop {
            match reports.recv_timeout(Duration::from_millis(600)) {
                Ok(frame) => frames.push((frame.id, frame.payload)),
                Err(RecvTimeoutError::Timeout) => return frames,
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("gateway closed after the exit press")
                }
            }
        }
    }

    /// #916 Music Shop EXIT (`IDC_BUTTON_MSHOP_EXIT`, `0x1a200008`).
    /// `FUN_004c7f70` case body `VA 0x4c8271..0x4c82a6` (file
    /// `0xc8271..0xc82a6`) plays cue slot `0x23` mode `0` through
    /// `FUN_00551870` (`VA 0x551870`, file `0x151870`), requests state
    /// `2` through `FUN_00478c50` (`VA 0x478c50`, file `0x78c50`: it
    /// stores the argument at `+0x54` and copies the current word
    /// `+0x50` into `+0x4c`), then sends the empty `0x138f` (5007). The
    /// send goes through the state vtable slot `+0x5c` — the slot
    /// BUYITEM uses for its `0x1397` (5015) — with the code and a zero
    /// word as its two arguments. The arm reads no bag, price, wallet or
    /// account field. The case is the base of the second jump table:
    /// selector byte `0` at `VA 0x4ca728` (file `0xca728`) picks case
    /// vector entry `0` at `VA 0x4ca6d8` (file `0xca6d8`), which is
    /// `VA 0x4c8271`.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` -> `boot_music_shop`
    /// -> staged Room tab -> `OnlineSession::ingest_snapshot` ->
    /// `ScreenGame::click_music_shop` -> `music_shop_action_at` ->
    /// `MusicShopAction::BackToLobby` -> `ScreenGame::leave_side` ->
    /// `PendingOutbox::pending_exit_shop` -> `OnlineSession::flush_exit_shop`
    /// -> empty C2S 5007. Archives absent -> skip cleanly (CI has no game
    /// data).
    #[test]
    fn tier3_live_musicshop_exit_sends_one_empty_5007_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_exit_sends_one_empty_5007_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_catalog(&mut session);
        let open_board = paint_at_frame(&mut session, 0);
        assert_no_new_frames(&gateway.reports, "the music shop board");

        click_staged_action(&mut session, MSHOP_EXIT_CODE, |action| {
            action == MusicShopAction::BackToLobby
        });
        paint(&mut session);
        assert_eq!(
            session.game_mut().side(),
            None,
            "the staged EXIT plate leaves the music shop side"
        );
        let left_board = paint_at_frame(&mut session, 16_667);
        assert!(
            changed_pixels(
                &open_board,
                &left_board,
                Rect {
                    x: 0,
                    y: 0,
                    w: 800,
                    h: 600,
                },
            ) > 0,
            "leaving the side must repaint the canvas"
        );

        // The arm pins the 5007 alone. Our shell follows it with its own
        // 5028 wallet refresh, the second send the item-shop BACK row
        // documents (`docs/parity/coverage/item-shop.md`); this leg pins
        // that the 5007 rides first and that nothing else follows.
        let sent = frames_in_the_quiet_window(&gateway.reports);
        let opcodes: Vec<u16> = sent.iter().map(|(id, _)| *id).collect();
        assert_eq!(
            opcodes,
            vec![ExitShop::COMMAND, SyncCashPoint::COMMAND],
            "the EXIT press must send its empty 5007, then the shell's wallet refresh"
        );
        assert!(
            sent.iter().all(|(_, body)| body.is_empty()),
            "both exit frames carry an empty body: {sent:?}"
        );
        finish(session, gateway.server);
    }

    /// #916 MS_NEW: the tier family branch admits `0x1a201010` too. In
    /// `FUN_004c7f70` (VA `0x4c7f70`, file `0xc7f70`) the dispatch
    /// compares the pressed code against `0x1a201015` at VA `0x4c801b`
    /// (file `0xc801b`) and leaves the family on `JA` at VA `0x4c8025`;
    /// it then compares against `0x1a201010` at VA `0x4c8027` (file
    /// `0xc8027`) and takes the tier arm at VA `0x4c9f8f` (file
    /// `0xc9f8f`) on `JNC` at VA `0x4c8031`. The arm stores
    /// `code - 0x1a201010` at the tier word `+0x14e` (byte `+0x538`,
    /// VA `0x4ca0a2`), so NEW stores tier 0; it zeroes the page word
    /// `+0x9c` and the search flag `+0x220`, frames the four box plates
    /// `0x1a500004..7` at tier `+ 1`, and rebuilds the rows through
    /// `FUN_004d3cc0`/`FUN_004d4b10` (VA `0x4ca12a`/`0x4ca135`). The
    /// caption callback `FUN_004ca820` (VA `0x4ca820`, file `0xca820`)
    /// is a separate arm whose guard admits only `0x1a201011..15`
    /// (`CMP` at VA `0x4ca842`, `JC` to its tail at VA `0x4ca84c`), so
    /// the tier-0 plate paints no caption.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_music_shop` -> `OnlineSession::ingest_snapshot` ->
    /// `ScreenGame::click_music_shop` -> `music_shop_action_at` ->
    /// `MusicShopState::apply_action(Genre(New))` -> `visible_rows` ->
    /// `ScreenGame::paint_side`. Archives absent -> skip cleanly (CI
    /// has no game data).
    #[test]
    fn tier3_live_musicshop_new_plate_selects_tier_zero_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_new_plate_selects_tier_zero_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_labelled_catalog(&mut session);
        assert_eq!(
            session.game_mut().music_shop_genre_filter(),
            MusicShopGenreFilter::New,
            "the shop enters on the tier-0 entry face"
        );

        let new_plate = staged_rect(&mut session, MSHOP_GENRE_FILTER_FIRST_CODE);
        let first_row = staged_rect(&mut session, MSHOP_EX_FIRST_CODE);
        let entry_face: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();

        // A sibling first, so the NEW press has a labelled tier to leave.
        click_staged_action(&mut session, MSHOP_GENRE_FILTER_FIRST_CODE + 1, |action| {
            matches!(action, MusicShopAction::Genre(MusicShopGenreFilter::Gold))
        });
        assert_eq!(
            session.game_mut().music_shop_genre_filter(),
            MusicShopGenreFilter::Gold,
            "the staged GOLD plate selects tier 1"
        );
        assert_eq!(session.game_mut().music_shop_frame_index(), 2);
        let gold_face: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        let gold_titles: Vec<String> = session
            .game_mut()
            .music_shop_visible_rows()
            .iter()
            .map(|row| row.song.title.clone())
            .collect();
        assert_eq!(gold_titles, vec!["GoldOnly"], "tier 1 lists its bucket");

        click_staged_action(&mut session, MSHOP_GENRE_FILTER_FIRST_CODE, |action| {
            matches!(action, MusicShopAction::Genre(MusicShopGenreFilter::New))
        });
        assert_eq!(
            session.game_mut().music_shop_genre_filter(),
            MusicShopGenreFilter::New,
            "the staged NEW plate must store tier 0 at the tier word"
        );
        assert_eq!(
            session.game_mut().music_shop_frame_index(),
            1,
            "the four box plates are framed at tier + 1"
        );
        let rebuilt: Vec<String> = session
            .game_mut()
            .music_shop_visible_rows()
            .iter()
            .map(|row| row.song.title.clone())
            .collect();
        assert_eq!(
            rebuilt,
            vec!["Lead", "GoldOnly", "BlackOnly", "BlueOnly", "RedOnly"],
            "tier 0 rebuilds the untiered catalog rows, not the GOLD bucket"
        );
        assert_eq!(
            session.game_mut().music_shop_notice(),
            None,
            "the caption arm excludes NEW, so the press posts no caption"
        );

        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after_new = paint_at_frame(&mut session, *now_ms);
            assert_eq!(
                changed_pixels(&entry_face[index], &after_new, new_plate),
                0,
                "the tier-0 plate must not carry a notice fill at {now_ms} ms"
            );
            assert!(
                changed_pixels(&gold_face[index], &after_new, first_row) > 0,
                "the rebuilt rows must leave the GOLD face at {now_ms} ms"
            );
        }
        assert_no_new_frames(&gateway.reports, "NEW tier press");
        finish(session, gateway.server);
    }

    /// #916 tier arm, rank-header half: every press of the six codes
    /// `0x1a201010..15` wipes `0x18` bytes at state `+0x194` before it
    /// rebuilds the rows (`FUN_004c7f70`, arm VA `0x4c9f8f`, file
    /// `0xc9f8f`). Those six words are the rank-header direction words:
    /// `FUN_004d5720` (VA `0x4d5720`) reads `+0x194 + index*4` to choose
    /// its comparator and flips the same word on every header press, and
    /// the same arm's tier-word write `+0x14e` replaces the rank-table
    /// selection that press records. Evidence
    /// `ev_0f5b55c3c30f82f8490950e968242219c904faab3a4c48209ac78fa115320eb1`,
    /// `ev_59e04b55695b3882461dd4e57d46dab4e7e1ebde7af09184926734402c36c7eb`.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` -> `boot_music_shop` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_music_shop`
    /// -> `music_shop_action_at` -> `MusicShopState::apply_action` ->
    /// `visible_rows` -> `ScreenGame::paint_side`. Fresh evidence
    /// `ev_1ac029d86c652de4cffc32bcf92c6d1f2e9ee7b3990f85d17de98137f6447248`,
    /// `ev_01758c076be9b7b6bcaf0ffa4ca4b24858d584085de0dab62bf3f717f254a59a`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_musicshop_tier_press_restarts_the_rank_headers_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_musicshop_tier_press_restarts_the_rank_headers_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_music_shop(gateway.port, &gateway.reports);
        stage_paired_gold_catalog(&mut session);
        assert_eq!(
            session.game_mut().music_shop_genre_filter(),
            MusicShopGenreFilter::New,
            "the shop enters on the tier-0 entry face"
        );

        // A labelled tier with two songs, so the reset has an order
        // inside one bucket to restore.
        click_staged_action(&mut session, MSHOP_GENRE_FILTER_FIRST_CODE + 1, |action| {
            matches!(action, MusicShopAction::Genre(MusicShopGenreFilter::Gold))
        });
        assert_eq!(
            session.game_mut().music_shop_genre_filter(),
            MusicShopGenreFilter::Gold,
            "the staged GOLD plate selects tier 1"
        );

        // The TITLE header press is the live producer of a flipped
        // direction word (`+0x194 + 2*4`); it reverses the bucket.
        click_staged_action(&mut session, MSHOP_TITLE_SORT_CODE, |action| {
            action == MusicShopAction::Sort(LankingSort::Title)
        });
        assert!(
            session
                .game_mut()
                .music_shop_rank_header_descending(MSHOP_TITLE_SORT_CODE),
            "the staged TITLE header press must flip its direction word"
        );
        assert_eq!(
            session.game_mut().music_shop_rank_key(),
            None,
            "the TITLE header sorts the current table without writing the selector"
        );
        let first_row = staged_rect(&mut session, MSHOP_EX_FIRST_CODE);
        let sorted_face: Vec<Vec<u32>> = PAINT_TIMES_MS
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        let descending_titles: Vec<String> = session
            .game_mut()
            .music_shop_visible_rows()
            .iter()
            .map(|row| row.song.title.clone())
            .collect();
        assert_eq!(
            descending_titles,
            vec!["GoldBeta", "GoldAlpha"],
            "the flipped word reverses the GOLD bucket"
        );

        click_staged_action(
            &mut session,
            MSHOP_RANK_3KEY_CODE,
            |action| matches!(action, MusicShopAction::Top100Chrome { code } if code == MSHOP_RANK_3KEY_CODE),
        );
        assert_eq!(
            session.game_mut().music_shop_rank_key(),
            Some(6),
            "the staged 3KEY header writes selector 6"
        );

        click_staged_action(&mut session, MSHOP_GENRE_FILTER_FIRST_CODE + 1, |action| {
            matches!(action, MusicShopAction::Genre(MusicShopGenreFilter::Gold))
        });
        assert_eq!(
            session.game_mut().music_shop_rank_key(),
            None,
            "the tier word write drops the rank table selector"
        );
        for code in MSHOP_RANK_HEADER_FIRST_CODE..=MSHOP_RANK_HEADER_LAST_CODE {
            assert!(
                !session.game_mut().music_shop_rank_header_descending(code),
                "the tier arm wipes state +0x194, so header {code:#x} restarts ascending"
            );
        }
        let rebuilt_titles: Vec<String> = session
            .game_mut()
            .music_shop_visible_rows()
            .iter()
            .map(|row| row.song.title.clone())
            .collect();
        assert_eq!(
            rebuilt_titles,
            vec!["GoldAlpha", "GoldBeta"],
            "the rebuilt rows run on the ascending direction word"
        );
        for (index, now_ms) in PAINT_TIMES_MS.iter().enumerate() {
            let after_tier = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&sorted_face[index], &after_tier, first_row) > 0,
                "the reset row order must re-ink the staged first row at {now_ms} ms"
            );
        }
        assert_no_new_frames(&gateway.reports, "tier press");
        finish(session, gateway.server);
    }
}
