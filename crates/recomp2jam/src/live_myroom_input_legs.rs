//! Tier 3 live-input legs for six MyRoom controls (#916).
//!
//! Each leg boots through `connect::connect_and_login_with_transport`,
//! enters MyRoom from the staged Room tab, presses the `.bnd`-paired
//! control through `InputSnapshot`, and reads the painted or wire
//! outcome. Wave 1 covers BACK, GOSHOP and ITEMSELL; wave 2 covers
//! the three board chrome controls CONFERENCE, BAGSORT and MESSENGER.
//! Missing `install-root` skips the leg cleanly (CI has no game data).
//! Wave 3 mounts the `DIALOG_GIFTVIEW` sheet from a scripted 5018
//! answer and presses each of its four staged chrome rects. The exe
//! arms are pinned in `docs/parity/myroom-live-input-statics.md`.

#[cfg(test)]
mod live_myroom_input_tests {
    use std::sync::mpsc::{Receiver, RecvTimeoutError};
    use std::time::Duration;

    use crate::live_leg_support::*;

    use o2jam_net::shop::{EnterShop, RefreshBag, SellItem};
    use o2jam_net::{CharacterInfo, EmptyMessage, Frame, WireMessage};
    use o2jam_render::{Rect, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::screens::game::ScreenGame;

    use o2jam_shell::screens::paint::dialog_origin;
    use o2jam_shell::screens::side::{
        MyRoomNotice, SideScreen, INFORMATION_OK_CODE, MYROOM_BACK_CODE, MYROOM_BAGSORT_CODE,
        MYROOM_CONFERENCE_CODE, MYROOM_GOSHOP_CODE, MYROOM_MESSENGER_CODE, MYROOM_VACATE_CODE,
        SHOP_STATIC_BACK_CODE,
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
        let goshop_rect = session
            .game_mut()
            .staged_side_control_rect(MYROOM_GOSHOP_CODE)
            .expect("MyRoom stages its GOSHOP control");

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
        // The repaint proof rides the GOSHOP rect itself: before is
        // MyRoom's baked grey ITEM SHOP plate, after is the Shop
        // board over the same pixels. (The shared BACK plate at
        // `shop_back` is baked identically into both sheets, so a
        // before/after diff there proved only the old stacked
        // bright MyRoom BACK body, now hover-only.)
        assert!(
            changed_pixels(&before, &after, goshop_rect) > 0,
            "the mounted shop board repaints over the MyRoom GOSHOP plate (shop BACK rect {shop_back:?} staged)"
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
    /// `ScreenGame::confirm_myroom_action` ->
    /// `OnlineSession::flush_myroom_sends` -> C2S 5002.
    /// Exe pin: `ev_6de3b219f0661b002f5ae6fdb86c97cf0d94367ba5e6005af1f820b586fbf4c0`,
    /// `ev_b8a9c6933d9c6919ff031589b0db18d056f3b5d0f5aafbb061789f520ec40c5d`,
    /// `ev_03feefa9f20b1786e61c5738613a97920b088ce18b009c9584c742213e198ad2`,
    /// `ev_661dd44e99cfae14127873ddac53e7c3675f189755b8a6839d0437d3f9d56b4d`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_myroom_itemsell_click_asks_then_queues_5002_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_myroom_itemsell_click_asks_then_queues_5002_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_into_myroom();
        let item_id = stage_worn_item_from_install(&mut session);
        let sell_rect = session
            .game_mut()
            .staged_side_control_rect(MYROOM_VACATE_CODE)
            .expect("STATE_MYROOM stages the ITEMSELL control");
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
        let closed = paint_frame(&mut session);

        assert!(
            session.game_mut().myroom_confirm_text().is_none(),
            "OK closes the confirm"
        );
        assert!(
            changed_pixels(&asked, &closed, ok_rect) > 0,
            "closing the confirm must repaint the staged OK plate"
        );
        let body = wait_for_opcode(
            &gateway.reports,
            SellItem::COMMAND,
            "C2S 5002 MyRoom ITEMSELL OK",
        );
        let sell = SellItem::decode_body(&body).expect("the 5002 body decodes");
        assert_eq!(sell.selection, 0, "selected slot word");
        assert_eq!(sell.entry, item_id, "worn item id");
        assert_eq!(
            session
                .game_mut()
                .myroom_character()
                .map(|hero| hero.equipment[0]),
            Some(item_id),
            "the exe OK arm sends 5002; the 5003 reply owns the clear"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "one OK press sends exactly one 5002 frame"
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

/// Tier 3 legs for the mounted `DIALOG_GIFTVIEW` sheet (#916).
///
/// The exe mounts that sheet from a 5018 answer: the wire handler
/// `FUN_00490950` (VA `0x490950`, file `0x90950`) posts scene type
/// `0xc` off the gift-row run, and the pump `FUN_00476330` (file
/// `0x76330`) constructs `CDGiftView` (`FUN_0045a0d0`, file `0x5a0d0`).
/// The four chrome arms are `FUN_0045a430` (file `0x5a430`).
///
/// Each leg boots through `connect::connect_and_login_with_transport`,
/// enters MyRoom from the staged Room tab, pushes a scripted server
/// answer over the same socket, and presses the staged chrome rect by
/// its parsed code: wave 3 answers 5018 and presses `DIALOG_GIFTVIEW`,
/// wave 4 answers 5033 and presses `DIALOG_CHANGENICKNAME`.
/// Missing `install-root` skips cleanly.
///
/// Evidence: batch
/// `ev_5794f2e44f2959c2e1d28f884a3c4bd40aba2397f6a48be64c5c95777288492f`
/// (handler), `ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`
/// (pump and chrome arm), `ev_5e92f4ad6c4af8458f746116ad25584d5599ff9c4c150dc998e52b41ba2840d4`
/// (constructor and row writer), `ev_2706b79fc8917d60e01c95e9c769f6597a3ddc451ff25765799ce4aa73cb1d0f`
/// (pager writer), `ev_97cf9f79bb526c400061e97f305d73c572a2c54b4fdfe7e5d8243a81131cf2fd`
/// (remembered-id vector and read-out).
#[cfg(test)]
mod live_scripted_sheet_input_tests {
    use std::io::Write;
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::thread::{self, JoinHandle};
    use std::time::Duration;

    use crate::live_leg_support::*;

    use o2jam_net::gift::{GetGiftMessageListResponse, GiftMessage, GiftType, ReadGiftMessage};
    use o2jam_net::shop::{CheckName, CheckNameResponse, EnterShop};
    use o2jam_net::testing::{fake_gateway, read_frame};
    use o2jam_net::{
        AuthResponse, ChannelList, ChannelLoginResponse, EmptyMessage, Frame, JoinRoomResponse,
        Request, RoomList, WireMessage,
    };
    use o2jam_render::{Rect, NATIVE_WIDTH};
    use o2jam_shell::screens::game::ScreenGame;
    use o2jam_shell::screens::paint::dialog_origin;
    use o2jam_shell::screens::sheet_controls::change_nickname::ChangeNicknameSheet;
    use o2jam_shell::screens::sheet_controls::gift_view::{
        CONTENT_CODE, CURRENT_ONES_CODE, DATE_CODE, GO_TO_GIFT_BOX_CODE, LEFT_CODE, OK_CODE,
        RIGHT_CODE, SENDER_CODE,
    };
    use o2jam_shell::screens::side::SideScreen;
    use o2jam_shell::{GameLoop, InputSnapshot, Keymap, Screen};
    use winit::keyboard::KeyCode;

    use crate::session::OnlineSession;

    /// Boot gateway plus a scripted-frame writer, so a leg can deliver
    /// the 5018 answer the exe's own fetch path would send. The writer is
    /// its own thread: a waiting client sends nothing between boot and
    /// the press, so a read-only loop could never reach a queued answer.
    struct GiftViewGateway {
        port: u16,
        reports: Receiver<Frame>,
        script: Sender<Vec<u8>>,
        script_written: Receiver<()>,
        server: JoinHandle<()>,
    }

    impl GiftViewGateway {
        /// Push one whole wire frame and wait until the socket wrote it.
        fn push(&self, bytes: Vec<u8>) {
            self.script.send(bytes).expect("gateway writer is alive");
            self.script_written
                .recv()
                .expect("gateway wrote the scripted frame");
        }
    }

    /// The live boot handshake, the 3003 join answer, and the scripted
    /// writer. Frames the client sends stay recorded for the guards.
    fn spawn_gift_view_gateway() -> GiftViewGateway {
        let (reported_tx, reports) = mpsc::channel();
        let (script, script_rx) = mpsc::channel::<Vec<u8>>();
        let (script_written_tx, script_written) = mpsc::channel();
        let joined = joined_room(0, true);
        let (port, server) = fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            stream
                .write_all(
                    &AuthResponse {
                        result_code: 0,
                        tail: Vec::new(),
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            stream
                .write_all(
                    &ChannelList {
                        channels: vec![channel_row()],
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::ChannelLogin.id());
            stream
                .write_all(
                    &ChannelLoginResponse {
                        result_code: 0,
                        restricted: Some(false),
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            stream
                .write_all(
                    &RoomList {
                        rooms: vec![room_row()],
                    }
                    .encode(),
                )
                .unwrap();

            let mut writer = stream.try_clone().unwrap();
            let writer = thread::spawn(move || {
                for frame in script_rx {
                    writer.write_all(&frame).unwrap();
                    script_written_tx.send(()).unwrap();
                }
            });
            while let Some(frame) = read_frame_until_eof(&mut stream) {
                if frame.id == Request::JoinWaiting.id() {
                    stream
                        .write_all(
                            &JoinRoomResponse {
                                result_code: 0,
                                room: Some(joined.clone()),
                            }
                            .encode(),
                        )
                        .unwrap();
                }
                let _ = reported_tx.send(frame);
            }
            writer.join().unwrap();
        });
        GiftViewGateway {
            port,
            reports,
            script,
            script_written,
            server,
        }
    }

    /// Boot to the staged MYROOM tab on the scripted gateway and drain
    /// the 5006 entry frame, so later wire checks read only the arms.
    fn boot_into_myroom_with(gateway: &GiftViewGateway) -> OnlineSession {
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
        let body = wait_for_frame(&gateway.reports, EnterShop::COMMAND);
        assert!(
            body.as_deref() == Some(&[][..]),
            "MyRoom entry sends one empty 5006"
        );
        session
    }

    /// Three gift messages with distinct ids and texts: the run the
    /// sheet pages through.
    fn gift_rows() -> Vec<GiftMessage> {
        [7, 8, 9]
            .into_iter()
            .map(|id| GiftMessage {
                message_id: id,
                gift_type: GiftType::Item,
                write_date: format!("2026-12-0{id}"),
                sender: format!("Giver{id}"),
                title: format!("Title{id}"),
                content: format!("Body{id}"),
            })
            .collect()
    }

    /// Deliver one 5018 answer and paint until the sheet mounts. The
    /// exe posts scene type `0xc` only for a non-empty row run.
    fn push_gift_list(
        session: &mut OnlineSession,
        gateway: &GiftViewGateway,
        rows: Vec<GiftMessage>,
    ) {
        let reply = GetGiftMessageListResponse {
            invalid: false,
            messages: rows,
        };
        gateway.push(reply.encode());
        for _ in 0..8 {
            if session.game_mut().gift_view_open() {
                return;
            }
            paint(session);
        }
        panic!("the 5018 answer did not mount the gift-view sheet");
    }

    /// Canvas rect of one staged gift-view control. That block stages
    /// rebased (`stage_gift_view_sheet`), so its placements are already
    /// absolute and no dialog origin is added.
    fn gift_view_rect(game: &ScreenGame, code: u32) -> Rect {
        game.gift_view_sheet_placements()
            .iter()
            .find(|placed| placed.code == code)
            .map(|placed| placed.rect)
            .unwrap_or_else(|| panic!("gift-view control {code:#08X} is not staged"))
    }

    /// Press one staged gift-view chrome rect by its parsed geometry.
    fn press_gift_chrome(session: &mut OnlineSession, code: u32) {
        let rect = gift_view_rect(session.game_mut(), code);
        let (x, y) = rect_centre(rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    }

    /// Changed pixels inside one staged rectangle.
    fn changed_in(before: &[u32], after: &[u32], rect: Rect) -> usize {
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

    /// One gateway frame of the wanted opcode, or `None` when it did not
    /// arrive inside the budget (a closed gateway is `None` too). The
    /// caller asserts, so a missing frame reads as an assertion.
    fn wait_for_frame(reports: &Receiver<Frame>, want: u16) -> Option<Vec<u8>> {
        loop {
            match reports.recv_timeout(Duration::from_secs(3)) {
                Ok(frame) if frame.id == want => return Some(frame.payload),
                Ok(_) => {}
                Err(_) => return None,
            }
        }
    }

    /// Drop the client first, then the script sender, so the writer
    /// thread ends and `join` cannot hang.
    fn finish_gift(session: OnlineSession, gateway: GiftViewGateway) {
        drop(session);
        drop(gateway.script);
        gateway.server.join().unwrap();
    }

    /// Deliver one 5033 nickname-check answer and paint until the sheet
    /// mounts. The exe's Shop and MyRoom arms post pump type `0xe` for the
    /// answer words 1 and -99 (`FUN_0049d560` file `0x9d560`,
    /// `FUN_004a54e0` file `0xa54e0`, both case `0x13a9`).
    fn push_nickname_answer(
        session: &mut OnlineSession,
        gateway: &GiftViewGateway,
        answer: i32,
        name: &str,
    ) {
        let reply = CheckNameResponse {
            result_code: answer,
            name: name.to_owned(),
        };
        gateway.push(reply.encode());
        for _ in 0..8 {
            if session.game_mut().change_nickname_sheet().is_some() {
                return;
            }
            paint(session);
        }
        panic!("the 5033 answer {answer} did not mount the nickname sheet");
    }

    /// Canvas rect of one staged `Dialog_ChangeNickName.bnd` control. The
    /// parked block stages dialog-relative, so the dialog origin is added
    /// exactly as the sheet's own text painter does.
    fn nickname_sheet_rect(game: &ScreenGame, code: u32) -> Rect {
        let placements = game.change_nickname_sheet_placements();
        let origin = dialog_origin(placements);
        placements
            .iter()
            .find(|placed| placed.code == code)
            .map(|placed| Rect {
                x: placed.rect.x + origin.0,
                y: placed.rect.y + origin.1,
                w: placed.rect.w,
                h: placed.rect.h,
            })
            .unwrap_or_else(|| panic!("nickname sheet control {code:#08X} is not staged"))
    }

    /// Press one staged nickname-sheet control by its parsed geometry.
    fn press_nickname_sheet(session: &mut OnlineSession, code: u32) {
        let rect = nickname_sheet_rect(session.game_mut(), code);
        let (x, y) = rect_centre(rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    }

    /// Drain every frame the gateway recorded after `count`, so a leg can
    /// assert that an arm sent nothing at all.
    fn drain_frames(gateway: &GiftViewGateway) -> Vec<Frame> {
        let mut frames = Vec::new();
        while let Ok(frame) = gateway.reports.try_recv() {
            frames.push(frame);
        }
        frames
    }

    /// #916 M-MOUNT (`0x2C200002..05` host). Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_prestaged_art` -> staged Room MYROOM tab
    /// -> `OnlineSession::paint` -> `apply_payment_frame` (5018) ->
    /// `ScreenGame::apply_gift_message_list` -> `mount_gift_view` ->
    /// `GiftViewSheet::mount` -> `paint_at` -> `paint_side` ->
    /// `ScreenGame::paint_gift_view`.
    /// Exe pin: the 5018 handler derives the gift-run count and posts
    /// scene type `0xc` when it is not zero (VA `0x490e86`, file
    /// `0x90e86`); the pump constructs `CDGiftView` (VA `0x45a0d0`) and
    /// shows it (VA `0x45a210`, file `0x5a210`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_gift_view_5018_answer_mounts_the_sheet_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_gift_view_5018_answer_mounts_the_sheet_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_gift_view_gateway();
        let mut session = boot_into_myroom_with(&gateway);
        let board = paint_frame(&mut session);
        assert!(
            !session.game_mut().gift_view_open(),
            "no sheet is mounted before a 5018 answer"
        );

        push_gift_list(&mut session, &gateway, gift_rows());
        let mounted = paint_frame(&mut session);

        let game = session.game_mut();
        let sheet = game
            .gift_view()
            .expect("the non-empty 5018 run mounts the sheet");
        assert_eq!(sheet.rows().len(), 3, "the answer's three rows staged");
        assert_eq!(sheet.current_page(), 0, "the constructor opens on page 0");
        assert_eq!(
            sheet.shown().map(|row| row.message_id),
            Some(7),
            "the row writer shows the first record"
        );
        assert_eq!(sheet.viewed(), &[7], "the mount refresh remembers row 7");
        for code in [DATE_CODE, SENDER_CODE, CONTENT_CODE, CURRENT_ONES_CODE] {
            let rect = gift_view_rect(game, code);
            assert!(
                changed_in(&board, &mounted, rect) > 0,
                "the mounted sheet inks control {code:#08X}"
            );
        }
        assert!(
            observed(&gateway.reports).is_empty(),
            "mounting the sheet sends no wire frame"
        );
        finish_gift(session, gateway);
    }

    /// #916 M-OK (`0x2C200002`). Live caller chain:
    /// `main.rs::run_play` -> boot -> 5018 mount -> `OnlineSession::ingest_snapshot`
    /// -> `ScreenGame::click_dispatch` -> `click_gift_view` ->
    /// `GiftViewSheet::press(OK)` -> `read_out_gift_messages` ->
    /// `OnlineSession::flush_myroom_sends` -> C2S 5019.
    /// Exe pin: the OK arm posts close `(100, 0)` and queues its control
    /// message (VA `0x45a430`); the handler arm calls `FUN_004953f0`
    /// (VA `0x4953f0`, file `0x953f0`), which sends `0x139b` per
    /// remembered id and erases those `0x168`-stride records while no
    /// gift-box sheet is open (`FUN_00556680`, file `0x556680`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_gift_view_ok_press_reads_the_shown_message_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_gift_view_ok_press_reads_the_shown_message_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_gift_view_gateway();
        let mut session = boot_into_myroom_with(&gateway);
        // The live boot stages the character record when the login
        // carries one (`stage_identity_records` -> `set_myroom_character`);
        // this boot script sends none, so the leg stages the same record
        // to give the read-out a present box to shrink.
        session
            .game_mut()
            .set_myroom_character(o2jam_net::CharacterInfo::default());
        push_gift_list(&mut session, &gateway, gift_rows());
        assert_eq!(
            session
                .game_mut()
                .myroom_character()
                .map(|hero| hero.item_gifts.len()),
            Some(3),
            "the same 5018 answer stages the present box"
        );
        let sheet_px = paint_frame(&mut session);

        press_gift_chrome(&mut session, OK_CODE);
        let board_px = paint_frame(&mut session);

        assert!(
            !session.game_mut().gift_view_open(),
            "the OK chrome closes the sheet"
        );
        let frame_rect = gift_view_rect(session.game_mut(), DATE_CODE);
        assert!(
            changed_in(&sheet_px, &board_px, frame_rect) > 0,
            "closing the sheet repaints the board under it"
        );
        let read = wait_for_frame(&gateway.reports, ReadGiftMessage::COMMAND);
        assert!(
            read.is_some(),
            "C2S 5019 ReadGiftMessage did not arrive within 3s"
        );
        assert_eq!(
            read,
            Some(7i32.to_le_bytes().to_vec()),
            "OK reads out the message the cursor showed"
        );
        assert_eq!(
            session
                .game_mut()
                .myroom_character()
                .map(|hero| hero.item_gifts.len()),
            Some(2),
            "the read record leaves the staged run"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "one OK press sends exactly the one read-out frame"
        );
        finish_gift(session, gateway);
    }

    /// #916 M-LEFT / M-RIGHT (`0x2C200004`, `0x2C200005`). Live caller
    /// chain: `main.rs::run_play` -> boot -> 5018 mount ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_gift_view`
    /// -> `GiftViewSheet::press` -> `paint_side` -> `paint_gift_view`.
    /// Exe pin: RIGHT wraps `(cursor + 1) % count` only for a non-empty
    /// run, LEFT writes `(cursor - 1 + count) % count` only while the
    /// cursor is not zero, and both then run the row and pager writers
    /// (VA `0x45a430`, file `0x5a430`; writers `0x5a620`, `0x5ad30`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_gift_view_page_presses_step_and_hold_the_cursor_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_gift_view_page_presses_step_and_hold_the_cursor_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_gift_view_gateway();
        let mut session = boot_into_myroom_with(&gateway);
        push_gift_list(&mut session, &gateway, gift_rows());
        let page_zero = paint_frame(&mut session);
        let date_rect = gift_view_rect(session.game_mut(), DATE_CODE);
        let plate_rect = gift_view_rect(session.game_mut(), CURRENT_ONES_CODE);

        press_gift_chrome(&mut session, RIGHT_CODE);
        let page_one = paint_frame(&mut session);
        assert_eq!(
            session
                .game_mut()
                .gift_view()
                .map(|sheet| sheet.current_page()),
            Some(1),
            "RIGHT advances one page"
        );
        assert_eq!(
            session
                .game_mut()
                .gift_view()
                .and_then(|sheet| sheet.shown().map(|row| row.message_id)),
            Some(8),
            "the second row is on screen"
        );
        assert!(
            changed_in(&page_zero, &page_one, date_rect) > 0,
            "the page turn re-inks the write-date cell"
        );
        assert!(
            changed_in(&page_zero, &page_one, plate_rect) > 0,
            "the page turn re-inks the current-page plate"
        );

        press_gift_chrome(&mut session, RIGHT_CODE);
        paint(&mut session);
        assert_eq!(
            session
                .game_mut()
                .gift_view()
                .map(|sheet| sheet.current_page()),
            Some(2),
            "RIGHT reaches the last of three rows"
        );
        press_gift_chrome(&mut session, RIGHT_CODE);
        paint(&mut session);
        assert_eq!(
            session
                .game_mut()
                .gift_view()
                .map(|sheet| sheet.current_page()),
            Some(0),
            "RIGHT past the last row wraps to the first"
        );

        press_gift_chrome(&mut session, LEFT_CODE);
        paint(&mut session);
        assert_eq!(
            session
                .game_mut()
                .gift_view()
                .map(|sheet| sheet.current_page()),
            Some(0),
            "LEFT on the first page keeps the cursor, it does not wrap to the last"
        );
        assert_eq!(
            session.game_mut().gift_view().map(|sheet| sheet.viewed()),
            Some(&[7i32, 8, 9][..]),
            "every shown row is remembered once, in first-seen order"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "paging sends no wire frame"
        );
        finish_gift(session, gateway);
    }

    /// #916 M-GOGIFTBOX (`0x2C200003`). Live caller chain:
    /// `main.rs::run_play` -> boot -> 5018 mount ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_gift_view`
    /// -> `GiftViewSheet::press` -> `read_out_gift_messages` +
    /// `reenter_myroom_from_gift_view` -> `OnlineSession::flush_enter_shop`
    /// -> C2S 5006.
    /// Exe pin: the arm queues its control message only while
    /// `FUN_00556680(0)` reports no open gift box (VA `0x45a430`); the
    /// handler arm reads out the seen ids, requests pending state `4`
    /// through `FUN_00478c50` (VA `0x478c50`, file `0x78c50`), plays cue
    /// slot `10` through `FUN_00551870`, and sends `0x138e` (VA
    /// `0x490950`, file `0x90950`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_gift_view_go_to_box_press_reenters_myroom_with_5006_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_gift_view_go_to_box_press_reenters_myroom_with_5006_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_gift_view_gateway();
        let mut session = boot_into_myroom_with(&gateway);
        push_gift_list(&mut session, &gateway, gift_rows());
        let sheet_px = paint_frame(&mut session);

        press_gift_chrome(&mut session, GO_TO_GIFT_BOX_CODE);
        let board_px = paint_frame(&mut session);

        assert!(
            !session.game_mut().gift_view_open(),
            "the navigate arm ends the sheet"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MyRoom),
            "the exe's scene-10 switch lands on MyRoom"
        );
        assert!(
            changed_in(
                &sheet_px,
                &board_px,
                gift_view_rect(session.game_mut(), SENDER_CODE)
            ) > 0,
            "the closed sheet gives the board back"
        );
        let entry = wait_for_frame(&gateway.reports, EnterShop::COMMAND);
        assert!(
            entry.is_some(),
            "C2S 5006 gift-box entry did not arrive within 3s"
        );
        assert!(
            entry.as_deref() == Some(&[][..]),
            "the gift-box entry sends an empty 5006"
        );
        let read = wait_for_frame(&gateway.reports, ReadGiftMessage::COMMAND);
        assert!(read.is_some(), "C2S 5019 read-out did not arrive within 3s");
        assert_eq!(
            read,
            Some(7i32.to_le_bytes().to_vec()),
            "the navigate arm reads out the shown message first"
        );
        finish_gift(session, gateway);
    }

    /// #916 MyRoom wave 4: the `DIALOG_CHANGENICKNAME` sheet (`0x2E200005`
    /// OK, `0x2E200006` CANCEL) from a scripted 5033 answer.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `enter_room_by_clicks` ->
    /// staged Room MYROOM tab -> `OnlineSession::ingest_snapshot` ->
    /// `OnlineSession::paint` -> `apply_lobby_frame` -> `apply_payment_frame`
    /// (5033) -> `ScreenGame::open_change_nickname_sheet` ->
    /// `ScreenGame::click_dispatch` -> `ScreenGame::click_change_nickname`
    /// -> `GameOutbox.pending_check_name` -> `OnlineSession::flush_check_name`
    /// -> `C2S 5032 CheckName`.
    ///
    /// The exe arms are `FUN_0045bd50` (file `0x5bd50`): the sheet's OK
    /// re-enters the SEARCH arm (file `0x5c225`), the accepted bind queues
    /// `0x13a8` and closes (files `0x5c1fc..0x5c223`), and CANCEL closes
    /// without a frame (file `0x5c23f`). A refused gate rewrites the
    /// sheet's own label instead of a popup (files `0x5bee8`/`0x5c0d5`).
    /// Evidence: `ev_a0784c645e5640da271f0889e80c151752e68078226c81cc64984a83a7efa80a`
    /// (handler), `ev_e930f38a15f147cf43666033d9456e2257ee6117e842e17a8f734e7e88419508`
    /// (mounts and sender).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_change_nickname_sheet_ok_posts_5032_and_cancel_posts_nothing_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_change_nickname_sheet_ok_posts_5032_and_cancel_posts_nothing_from_boot: missing install-root interface archive"
            );
            return;
        }
        let gateway = spawn_gift_view_gateway();
        let mut session = boot_into_myroom_with(&gateway);
        assert!(
            session.game_mut().change_nickname_sheet().is_none(),
            "MyRoom entry mounts no nickname sheet on its own"
        );
        let label = nickname_sheet_rect(session.game_mut(), 0x2e40_0003);
        let before = paint_frame(&mut session);

        // Answer 1 mounts the sheet with the "name in use" prelude.
        push_nickname_answer(&mut session, &gateway, 1, "peer");
        assert_eq!(
            session
                .game_mut()
                .change_nickname_sheet()
                .map(ChangeNicknameSheet::draft),
            Some(""),
            "the sheet opens on the staged nickname, which this boot has none of"
        );
        let mounted = paint_frame(&mut session);
        assert!(
            changed_in(&before, &mounted, label) > 0,
            "the mounted sheet inks its own label rect"
        );

        // OK on the unchanged empty draft is refused: the label takes the
        // empty/too-long gate's text and no frame leaves the client.
        press_nickname_sheet(&mut session, 0x2e20_0005);
        paint(&mut session);
        assert!(
            session.game_mut().change_nickname_sheet().is_some(),
            "a refused OK keeps the sheet mounted"
        );
        assert!(
            drain_frames(&gateway).is_empty(),
            "the refused OK posts no 5032"
        );
        let refused = paint_frame(&mut session);
        assert!(
            changed_in(&mounted, &refused, label) > 0,
            "the refusal rewrites the sheet's label text"
        );

        // A typed name passes every gate; OK queues exactly one 5032.
        let mut keymap = Keymap::new();
        for (code, text) in [
            (KeyCode::KeyP, "p"),
            (KeyCode::KeyE, "e"),
            (KeyCode::KeyE, "e"),
            (KeyCode::KeyR, "r"),
        ] {
            let _ = route_raw_key(&mut session, &mut keymap, code, Some(text));
        }
        assert_eq!(
            session
                .game_mut()
                .change_nickname_sheet()
                .map(ChangeNicknameSheet::draft),
            Some("peer"),
            "the open sheet's edit takes the typed nickname"
        );
        press_nickname_sheet(&mut session, 0x2e20_0005);
        assert!(
            session.game_mut().change_nickname_sheet().is_none(),
            "an accepted OK closes the sheet"
        );
        let closed = paint_frame(&mut session);
        assert!(
            changed_in(&refused, &closed, label) > 0,
            "the closed sheet stops inking its label"
        );
        let body = wait_for_frame(&gateway.reports, 5032).expect("OK posts one 5032");
        let request = CheckName::decode_body(&body).expect("the 5032 body decodes");
        assert_eq!(request.name, "peer", "the 5032 carries the typed name");

        // CANCEL closes the sheet and posts nothing.
        push_nickname_answer(&mut session, &gateway, -99, "peer");
        assert!(
            session.game_mut().change_nickname_sheet().is_some(),
            "a second answer mounts the sheet again"
        );
        paint(&mut session);
        press_nickname_sheet(&mut session, 0x2e20_0006);
        assert!(
            session.game_mut().change_nickname_sheet().is_none(),
            "CANCEL closes the sheet"
        );
        paint(&mut session);
        assert!(
            drain_frames(&gateway).is_empty(),
            "CANCEL posts no frame at all"
        );
        finish_gift(session, gateway);
    }
}
