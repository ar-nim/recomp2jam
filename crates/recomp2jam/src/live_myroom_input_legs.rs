//! Tier 3 live-input legs for six MyRoom controls (#916).
//!
//! Each leg boots through `connect::connect_and_login_with_transport`,
//! enters MyRoom from the staged Room tab, presses the `.bnd`-paired
//! control through `InputSnapshot`, and reads the painted or wire
//! outcome. Wave 1 covers BACK, GOSHOP and ITEMSELL; wave 2 covers
//! the three board chrome controls CONFERENCE, BAGSORT and MESSENGER.
//! Missing `install-root` skips the leg cleanly (CI has no game data).
//! The exe arms are pinned in
//! `docs/parity/myroom-live-input-statics.md`.

#[cfg(test)]
mod live_myroom_input_tests {
    use std::sync::mpsc::{Receiver, RecvTimeoutError};
    use std::time::Duration;

    use crate::live_leg_support::*;

    use o2jam_net::shop::{EnterShop, RefreshBag};
    use o2jam_net::{CharacterInfo, EmptyMessage, Frame};
    use o2jam_render::{Rect, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::screens::game::ScreenGame;
    use o2jam_shell::screens::paint::dialog_origin;
    use o2jam_shell::screens::side::{
        MyRoomNotice, SideScreen, INFORMATION_OK_CODE, MYROOM_BACK_CODE, MYROOM_BAGSORT_CODE,
        MYROOM_CONFERENCE_CODE, MYROOM_GOSHOP_CODE, MYROOM_MESSENGER_CODE,
        MYROOM_SLOT_IMAGE_FIRST_CODE, MYROOM_VACATE_CODE, SHOP_STATIC_BACK_CODE,
    };
    use o2jam_shell::staging::{
        read_install_archives, stage_dialog, stage_state, Dialog, StageContext, State,
    };
    use o2jam_shell::{GameLoop, InputSnapshot, Screen};

    use crate::{install_root, session::OnlineSession};

    /// A gateway frame with a short budget: a missing entry send fails
    /// the leg instead of hanging a loaded test fleet.
    fn wait_for_opcode(reports: &Receiver<Frame>, opcode: u16, name: &str) -> Vec<u8> {
        loop {
            match reports.recv_timeout(Duration::from_secs(3)) {
                Ok(frame) if frame.id == opcode => return frame.payload,
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => panic!("{name} did not arrive within 3s"),
                Err(RecvTimeoutError::Disconnected) => panic!("gateway closed before {name}"),
            }
        }
    }

    /// Press the centre of one staged side control. Geometry always
    /// comes from the mounted `.bnd` placement, never a literal.
    fn click_staged_side_code(session: &mut OnlineSession, code: u32) {
        let rect = session
            .game_mut()
            .staged_side_control_rect(code)
            .unwrap_or_else(|| panic!("no staged MyRoom control for {code:#x}"));
        let (x, y) = rect_centre(rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    }

    /// Changed pixels inside one staged rectangle. The claim is about
    /// the painted board, not only about a state flag.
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

    /// Boot -> splash -> Room -> staged MYROOM tab. The 5006 entry
    /// frame is drained so later wire checks read only this arm.
    fn boot_into_myroom() -> (OnlineSession, LiveLegGateway) {
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        click_staged(&mut session, Screen::Room, "IDC_BUTTON_SROOM_MYROOM");
        paint(&mut session);
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MyRoom),
            "the staged Room tab mounts MyRoom"
        );
        wait_for_opcode(
            &gateway.reports,
            EnterShop::COMMAND,
            "C2S 5006 MyRoom entry",
        );
        (session, gateway)
    }

    /// Board samples from an isolated `STATE_SHOP` staging. The same
    /// catalog the live boot stages is used, so the check pins the
    /// mounted block rather than a stale face-catalog frame.
    fn staged_shop_samples() -> Vec<u32> {
        let archive = read_install_archives(&install_root())
            .interface
            .expect("interface archive present behind the guard");
        let art = stage_state(&archive, State::Shop, StageContext::default())
            .art
            .expect("STATE_SHOP stages with installed bytes");
        let mut game = ScreenGame::new();
        if let Some(source) = o2jam_shell::read_installed_avatar(&install_root()) {
            game.set_decoded_avatar_source(&source);
            game.stage_exe_item_shop_catalog(source.table());
        }
        game.load_side_scene(art.placements, art.figures);
        for lobby in [Screen::Planet, Screen::Channel, Screen::Room] {
            assert!(game.enter_screen(lobby), "staged walk reaches {lobby:?}");
        }
        assert!(game.visit_side(SideScreen::Shop));
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits a buffer index");
        let height = usize::try_from(NATIVE_HEIGHT).expect("native height fits a buffer index");
        let mut buf = vec![0u32; width * height];
        game.paint(&mut o2jam_render::Frame {
            buf: &mut buf,
            w: width,
            h: height,
        });
        [(600, 450), (50, 400), (700, 80)]
            .iter()
            .map(|&(x, y)| buf[y * width + x])
            .collect()
    }

    /// Absolute staged rect of the one-OK sheet's accept plate. The
    /// same `Dialog_Information.bnd` placement supplies both the click
    /// and the painted-sheet check.
    fn staged_information_ok_rect() -> Rect {
        let archive = read_install_archives(&install_root())
            .interface
            .expect("interface archive present behind the guard");
        let art = stage_dialog(&archive, Dialog::Information, StageContext::default())
            .art
            .expect("Dialog_Information staged");
        let (origin_x, origin_y) = dialog_origin(&art.placements);
        let ok = art
            .placements
            .iter()
            .find(|placed| placed.code == INFORMATION_OK_CODE)
            .expect("information OK staged");
        Rect {
            x: ok.rect.x + origin_x,
            y: ok.rect.y + origin_y,
            w: ok.rect.w,
            h: ok.rect.h,
        }
    }

    /// Dress the selected worn well with a real installed item. The
    /// exe's ITEMSELL confirm needs a name and a non-default id; the
    /// installed table supplies both, never a synthetic fixture.
    fn stage_worn_item_from_install(session: &mut OnlineSession) -> i32 {
        let avatar_path = install_root().join("O2Jam/Image/avatar.opa");
        let (_, table) = crate::connect::read_avatar_source(&avatar_path.to_string_lossy())
            .expect("installed avatar table parses behind the guard");
        let item_id = table
            .rows
            .iter()
            .filter_map(|row| i32::try_from(row.item_id).ok())
            .find(|id| *id != 0x23 && *id != 0x24)
            .expect("the installed table has a non-default item");
        let mut hero = CharacterInfo::default();
        hero.equipment[0] = item_id;
        session.game_mut().set_myroom_items(table);
        session.game_mut().set_myroom_character(hero);
        item_id
    }

    /// #916 BACK (`0x15200002`). Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_prestaged_art` -> staged Room MYROOM tab
    /// -> `ScreenGame::visit_side(MyRoom)` -> `OnlineSession::ingest_snapshot`
    /// -> `ScreenGame::click_myroom_side` -> `MyRoomAction::BackToLobby`
    /// -> `ScreenGame::leave_side` -> `ScreenGame::paint_at` -> Room board
    /// -> `OnlineSession::flush_exit_shop` -> `C2S 5007`.
    /// Exe pin: `ev_87fc0d4d6927aefa4047b8d9095f83d87dba573cdd365a7c9fc15291bf14f214`,
    /// `ev_b68d6e3c084e5eda3dd047f4383f09477e459e3ca3c34d71f7aeaee7d5f86aa0`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_myroom_back_click_leaves_the_side_and_sends_5007_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_myroom_back_click_leaves_the_side_and_sends_5007_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_into_myroom();
        let back_rect = session
            .game_mut()
            .staged_side_control_rect(MYROOM_BACK_CODE)
            .expect("STATE_MYROOM stages the BACK control");
        let before = paint_frame(&mut session);

        let (x, y) = rect_centre(back_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        let after = paint_frame(&mut session);

        assert_eq!(
            session.game_mut().side(),
            None,
            "the staged BACK rect leaves the MyRoom side"
        );
        assert!(
            changed_pixels(&before, &after, back_rect) > 0,
            "leaving MyRoom must repaint the staged BACK plate"
        );
        let body = wait_for_opcode(&gateway.reports, 5007, "C2S 5007 MyRoom BACK");
        assert!(body.is_empty(), "MyRoom BACK sends an empty 5007 exit");
        finish(session, gateway.server);
    }

    /// #916 GOSHOP (`0x15200003`). Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_prestaged_art` -> staged Room MYROOM tab
    /// -> `ScreenGame::visit_side(MyRoom)` -> `OnlineSession::ingest_snapshot`
    /// -> `ScreenGame::click_myroom_side` -> `MyRoomAction::OpenShop`
    /// -> `ScreenGame::leave_side` -> `ScreenGame::visit_side(Shop)`
    /// -> `ScreenGame::mount_staged_side_art` -> `ScreenGame::paint_at`
    /// -> `paint_side` staged `STATE_SHOP` board.
    /// Exe pin: `ev_87fc0d4d6927aefa4047b8d9095f83d87dba573cdd365a7c9fc15291bf14f214`,
    /// `ev_ea8bd6f1abf7ff07e140425842a2dcffa114129d8f097b9181b12c6199a8db36`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_myroom_goshop_click_mounts_the_shop_board_without_a_send_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_myroom_goshop_click_mounts_the_shop_board_without_a_send_from_boot: missing install-root interface archive");
            return;
        }
        let samples = staged_shop_samples();
        let (mut session, gateway) = boot_into_myroom();
        let before = paint_frame(&mut session);

        click_staged_side_code(&mut session, MYROOM_GOSHOP_CODE);
        let after = paint_frame(&mut session);

        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the staged GOSHOP rect installs the Item Shop state"
        );
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits a buffer index");
        for (index, &(x, y)) in [(600, 450), (50, 400), (700, 80)].iter().enumerate() {
            assert_eq!(
                after[y * width + x],
                samples[index],
                "GOSHOP paints the staged STATE_SHOP board at ({x},{y})"
            );
        }
        let shop_back = session
            .game_mut()
            .staged_side_control_rect(SHOP_STATIC_BACK_CODE)
            .expect("the mounted side has the staged SHOP BACK control");
        assert!(
            changed_pixels(&before, &after, shop_back) > 0,
            "the mounted shop board must re-ink the staged BACK plate"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "GOSHOP changes state without a wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 ITEMSELL (`0x15200004`). Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_prestaged_art` -> staged Room MYROOM tab
    /// -> `ScreenGame::visit_side(MyRoom)` -> `OnlineSession::ingest_snapshot`
    /// -> `ScreenGame::click_myroom_side` -> `MyRoomAction::VacateSlot`
    /// -> `ScreenGame::apply_myroom_vacate` -> `ScreenGame::paint_at`
    /// -> `paint_information_message` -> staged OK ->
    /// `ScreenGame::confirm_myroom_action` -> `restage_worn_figure`.
    /// Exe pin: `ev_6de3b219f0661b002f5ae6fdb86c97cf0d94367ba5e6005af1f820b586fbf4c0`,
    /// `ev_b8a9c6933d9c6919ff031589b0db18d056f3b5d0f5aafbb061789f520ec40c5d`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_myroom_itemsell_click_asks_then_clears_the_worn_slot_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_myroom_itemsell_click_asks_then_clears_the_worn_slot_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_into_myroom();
        let item_id = stage_worn_item_from_install(&mut session);
        let sell_rect = session
            .game_mut()
            .staged_side_control_rect(MYROOM_VACATE_CODE)
            .expect("STATE_MYROOM stages the ITEMSELL control");
        let well_rect = session
            .game_mut()
            .staged_side_control_rect(MYROOM_SLOT_IMAGE_FIRST_CODE)
            .expect("STATE_MYROOM stages the first worn well");
        let ok_rect = staged_information_ok_rect();
        let before = paint_frame(&mut session);

        let (x, y) = rect_centre(sell_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        let asked = paint_frame(&mut session);

        assert_eq!(
            session
                .game_mut()
                .myroom_character()
                .map(|hero| hero.equipment[0]),
            Some(item_id),
            "the confirm must not clear the worn slot before OK"
        );
        assert!(
            session.game_mut().myroom_confirm_text().is_some(),
            "ITEMSELL asks on the exe's no-compensation confirm"
        );
        assert!(
            changed_pixels(&before, &asked, ok_rect) > 0,
            "the confirm sheet must ink its staged OK plate"
        );

        let (ok_x, ok_y) = rect_centre(ok_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        let cleared = paint_frame(&mut session);

        assert_eq!(
            session
                .game_mut()
                .myroom_character()
                .map(|hero| hero.equipment[0]),
            Some(0),
            "the staged OK clears the selected worn slot"
        );
        assert!(
            changed_pixels(&asked, &cleared, well_rect) > 0,
            "clearing the worn slot must repaint the staged well"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "ITEMSELL's local clear sends no invented wire frame"
        );
        finish(session, gateway.server);
    }

    /// Press the one-OK sheet's staged accept plate and hand back the
    /// repainted frame. The dismissal is part of every notice arm: a box
    /// the click could not clear would swallow the board.
    fn dismiss_staged_information_ok(session: &mut OnlineSession, ok_rect: Rect) -> Vec<u32> {
        let (ok_x, ok_y) = rect_centre(ok_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        paint_frame(session)
    }

    /// #916 CONFERENCE (`0x1520006b`). Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_prestaged_art` -> staged Room MYROOM tab
    /// -> `ScreenGame::visit_side(MyRoom)` -> `OnlineSession::ingest_snapshot`
    /// -> `ScreenGame::click_myroom_side` -> `MyRoomAction::OpenConference`
    /// -> `ScreenGame::post_myroom_notice` -> `ScreenGame::paint_at`
    /// -> `paint_information_message` -> staged OK ->
    /// `ScreenGame::click_dispatch` clears the box.
    /// Exe pin: the dispatcher case calls the message poster
    /// `FUN_00478c90` (VA `0x478c90`, file `0x78c90`) with type `0x14`
    /// and three zero words, so the box has no caption, no owner
    /// control and no wire (`ev_ca9c824b263a4a7b8dd8a9c0f9c2c2e87e22622d3179afeedafdf225663fc7f9`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_myroom_conference_click_posts_the_type_20_sheet_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_myroom_conference_click_posts_the_type_20_sheet_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_into_myroom();
        let conference_rect = session
            .game_mut()
            .staged_side_control_rect(MYROOM_CONFERENCE_CODE)
            .expect("STATE_MYROOM stages the CONFERENCE control");
        let ok_rect = staged_information_ok_rect();
        let before = paint_frame(&mut session);

        let (x, y) = rect_centre(conference_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        let posted = paint_frame(&mut session);

        assert_eq!(
            session.game_mut().myroom_notice(),
            Some(&MyRoomNotice::Conference),
            "the staged CONFERENCE rect posts the exe's type-20 box"
        );
        assert_eq!(
            session
                .game_mut()
                .myroom_notice()
                .map(MyRoomNotice::message),
            Some(Vec::new()),
            "the exe's type-20 call passes no caption string"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MyRoom),
            "the box paints over the MyRoom board, not another side"
        );
        assert!(
            changed_pixels(&before, &posted, ok_rect) > 0,
            "the type-20 box must ink the staged one-OK plate"
        );

        let cleared = dismiss_staged_information_ok(&mut session, ok_rect);
        assert_eq!(
            session.game_mut().myroom_notice(),
            None,
            "the staged OK plate clears the box"
        );
        assert!(
            changed_pixels(&posted, &cleared, ok_rect) > 0,
            "clearing the box must repaint the plate back to the board"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "CONFERENCE changes no state and sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 BAGSORT (`0x1520006c`). Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_prestaged_art` -> staged Room MYROOM tab
    /// -> `ScreenGame::visit_side(MyRoom)` -> `OnlineSession::ingest_snapshot`
    /// -> `ScreenGame::click_myroom_side` -> `MyRoomAction::BagSort`
    /// -> `ScreenGame::apply_myroom_bag_sort` -> `queue_myroom_send(5038)`
    /// -> `OnlineSession::flush_myroom_sends` -> C2S 5038.
    /// Exe pin: the dispatcher case calls the send builder
    /// `FUN_004a4df0` (VA `0x4a4df0`, file `0xa4df0`) with `0x13ae`
    /// and two zero words; its `0x13ae` case appends no body word, so
    /// the frame is header-only (`ev_ca9c824b263a4a7b8dd8a9c0f9c2c2e87e22622d3179afeedafdf225663fc7f9`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_myroom_bagsort_click_sends_the_empty_5038_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_myroom_bagsort_click_sends_the_empty_5038_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_into_myroom();
        let sort_rect = session
            .game_mut()
            .staged_side_control_rect(MYROOM_BAGSORT_CODE)
            .expect("STATE_MYROOM stages the BAGSORT control");

        let (x, y) = rect_centre(sort_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        paint(&mut session);

        let body = wait_for_opcode(
            &gateway.reports,
            RefreshBag::COMMAND,
            "C2S 5038 MyRoom BAGSORT",
        );
        assert!(body.is_empty(), "MyRoom BAGSORT sends an empty 5038 body");
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MyRoom),
            "the exe's BAGSORT case changes no state, so the board stays"
        );
        assert_eq!(
            session.game_mut().myroom_notice(),
            None,
            "the exe's BAGSORT case posts no message box"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "one BAGSORT press sends exactly one frame"
        );
        finish(session, gateway.server);
    }

    /// #916 MESSENGER (`0x1520006d`). Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_prestaged_art` -> staged Room MYROOM tab
    /// -> `ScreenGame::visit_side(MyRoom)` -> `OnlineSession::ingest_snapshot`
    /// -> `ScreenGame::click_myroom_side` -> `MyRoomAction::MessengerLiveness`
    /// -> `ScreenGame::post_myroom_notice` -> `ScreenGame::paint_at`
    /// -> `paint_information_message`.
    /// Exe pin: the dispatcher case calls the plate helper `FUN_004a9990`
    /// (VA `0x4a9990`, file `0xa9990`) and then posts one box from the
    /// messenger singleton `DAT_007684d8`: with word `+8` zero it is the
    /// type-2 box carrying control `0x13200048` and the CP949 text at
    /// VA `0x647dc0` (file `0x247dc0`); with `+8` set and `+4` zero it
    /// is the type-1 box at file `0x247e08`; both set is modal `0x15`.
    /// The live boot leaves word `+8` zero (`ev_ca9c824b263a4a7b8dd8a9c0f9c2c2e87e22622d3179afeedafdf225663fc7f9`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_myroom_messenger_click_posts_the_no_connection_sheet_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_myroom_messenger_click_posts_the_no_connection_sheet_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_into_myroom();
        let messenger_rect = session
            .game_mut()
            .staged_side_control_rect(MYROOM_MESSENGER_CODE)
            .expect("STATE_MYROOM stages the MESSENGER control");
        let ok_rect = staged_information_ok_rect();
        let before = paint_frame(&mut session);

        let (x, y) = rect_centre(messenger_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        let posted = paint_frame(&mut session);

        assert_eq!(
            session.game_mut().myroom_notice(),
            Some(&MyRoomNotice::MessengerUnavailable),
            "the default messenger branch posts the no-connection box"
        );
        let message = session
            .game_mut()
            .myroom_notice()
            .map(MyRoomNotice::message)
            .unwrap_or_default();
        // Bytes 7..13 of the exe text at file `0x247dc0` read "server":
        // the loading branch's text at file `0x247e08` carries its own
        // different word there, so this pins the branch, not only the
        // length.
        assert_eq!(
            message.get(7..13),
            Some(&[0xBC, 0xAD, 0xB9, 0xF6, 0xBF, 0xCD][..]),
            "the copy is the exe's no-connection text at file 0x247dc0"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MyRoom),
            "the box paints over the MyRoom board, not another side"
        );
        assert!(
            changed_pixels(&before, &posted, ok_rect) > 0,
            "the no-connection box must ink the staged one-OK plate"
        );

        let cleared = dismiss_staged_information_ok(&mut session, ok_rect);
        assert_eq!(
            session.game_mut().myroom_notice(),
            None,
            "the staged OK plate clears the box"
        );
        assert!(
            changed_pixels(&posted, &cleared, ok_rect) > 0,
            "clearing the box must repaint the plate back to the board"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "MESSENGER sends no wire frame on any branch"
        );
        finish(session, gateway.server);
    }
}
