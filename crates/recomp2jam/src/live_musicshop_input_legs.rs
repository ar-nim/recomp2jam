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
    use o2jam_net::shop::EnterShop;
    use o2jam_net::{EmptyMessage, Frame};
    use o2jam_render::{Rect, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::screens::side::{
        music_shop_action_at, MusicShopAction, MusicShopFace, MusicShopNotice, SideScreen,
        MSHOP_CART_TOGGLE_FIRST_CODE, MSHOP_CURRENT_PROGRESS_CODE, MSHOP_DOWN_CANCEL_CODE,
        MSHOP_DOWN_START_CODE, MSHOP_EX_FIRST_CODE, MSHOP_OWNED_FIRST_CODE,
        MSHOP_PREVIEW_PLATE_CODE, MSHOP_TAB_DELETE_CODE, MSHOP_TAB_DOWN_CODE,
    };
    use o2jam_shell::{GameLoop, InputSnapshot, Screen};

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
        let names = ["Zulu", "Alpha", "Mike", "Delta", "Echo", "Foxtrot", "Golf"];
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
        session.game_mut().set_song_catalog(
            &o2jam_file::parse_ojn_list(&blob).expect("synthetic catalog parses"),
        );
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
}
