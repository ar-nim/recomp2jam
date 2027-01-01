//! Tier 3 live legs for the window-input family (#1122).
//! Boot through the real connect entry, walk into Room, and stage
//! real dialog sheets. Missing `install-root` archives skip cleanly
//! (CI has no game data).

#[cfg(test)]
mod live_window_leg_tests {
    use std::io::Write;
    use std::sync::mpsc::{self, Receiver};
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    use crate::live_leg_support::*;
    use crate::session::OnlineSession;
    use o2jam_net::testing::{fake_gateway, read_frame};
    use o2jam_net::{
        AuthResponse, ChannelList, ChannelLoginResponse, JoinRoomResponse, Request, RoomList,
        WireMessage,
    };
    use o2jam_shell::screens::messenger::{double_click_notice, WindowHandler};
    use o2jam_shell::screens::side::PLANET_OPTION_CODE;
    use o2jam_shell::{GameLoop, InputSnapshot, Screen, Shell};

    /// Drive one press pair through the window arm and return the
    /// queued notice, if the mode word opened the gate.
    fn double_click(handler: &mut WindowHandler) {
        handler.route_window_left_press(21.0, 42.0);
        handler.route_window_left_press(21.0, 42.0);
    }

    /// Gateway that answers the first 3002 with the pinned room-full
    /// refusal (`-6`) and reports that the frame reached the socket.
    fn spawn_refusal_gateway() -> (u16, Receiver<()>, JoinHandle<()>) {
        let (answered, answer_seen) = mpsc::channel();
        let (port, server) = fake_gateway(move |mut stream: std::net::TcpStream| {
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

            while let Some(frame) = read_frame_until_eof(&mut stream) {
                if frame.id == Request::JoinWaiting.id() {
                    stream
                        .write_all(
                            &JoinRoomResponse {
                                result_code: u32::from_le_bytes((-6i32).to_le_bytes()),
                                room: None,
                            }
                            .encode(),
                        )
                        .unwrap();
                    answered.send(()).unwrap();
                }
            }
        });
        (port, answer_seen, server)
    }

    /// Boot into Room, press a row, then let the 3003 answer stage the
    /// one-OK refusal. The last paint drains the wire; no snapshot is
    /// frozen after `stage_join_answer_refusal` stages the sheet.
    fn boot_with_refusal_sheet_up(port: u16, answer_seen: &Receiver<()>) -> OnlineSession {
        let mut session = boot_live_leg(port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        click_staged(&mut session, Screen::Room, "IDC_BUTTON_SROOM_EXBUTTON1");
        paint(&mut session);
        answer_seen
            .recv_timeout(Duration::from_secs(5))
            .expect("the refused row press was answered");
        paint(&mut session);
        assert!(
            session.game_mut().dialog_owns_input(),
            "the real 3003 sheet owns input before the double-click"
        );
        session
    }

    /// Assert the pure `double_click_notice` gate against the exe's
    /// `AND EAX, 0x2` instruction (`0x548b10`, file `0x148b22`).
    fn assert_exe_double_click_mask_rule() {
        assert_eq!(
            double_click_notice(0x304, 21, 42).map(|notice| (
                notice.kind,
                notice.code,
                notice.param
            )),
            None,
            "mode word 0x304 has mask 0x2 clear: exe posts no notice"
        );
        assert_eq!(
            double_click_notice(0x31e, 21, 42).map(|notice| (
                notice.kind,
                notice.code,
                notice.param
            )),
            Some((10, 3, 0)),
            "Room board mode word 0x31e has mask 0x2 set: exe posts 10,3,0"
        );
        assert!(
            double_click_notice(0x302, 21, 42).is_some(),
            "mask is 0x2 (bit 1): 0x302 sets 0x2 without 0x4"
        );
    }

    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg` -> staged row press -> `OnlineSession::paint`
    /// -> 3003 result -6 -> `ScreenGame::stage_join_answer_refusal` ->
    /// `ScreenGame::dialog_owns_input` -> `WindowHandler::route_window_left_press`
    /// -> `WindowHandler::route_mouse_input` -> `double_click_notice`.
    /// Exe `0x5a5190` `WM_LBUTTONDBLCLK` (`case 0x203`, ev
    /// `ev_548a6dc6855ba42ef5a1f7ff998a4dc94d99b8172aade1c7767d11e537c7d178`)
    /// calls `FUN_005a50b0` (ev
    /// `ev_d826245c7f6c109ed936b886e881a992c1e175f0bc0de65cf7a0320fe150cdde`),
    /// which sets `ECX = [0x768124]` and calls `FUN_00548b10`. Its assembly
    /// (`ev_f72704389d39aa53376b8af0cd73fac27749cbb7be1dfe727fc4a547c628e0cb`,
    /// VA `0x548b10` / file `0x148b10`) loads child `ECX = [EAX + 0x58]`,
    /// calls `0x542750` (`+0x7c` mode word), runs `AND EAX, 0x2` at file
    /// `0x148b22` and only then enqueues internal key `(10, 3, 0)` via
    /// `FUN_00542900` on that `+0x58` child. Modal dialog builder `0x4351e0`
    /// (ev `ev_a699b407092506b7b9cd0ac1ea91bba4bb3eac403971766292e1293d3ee2a3da`)
    /// calls `FUN_005426d0(0x304)` (`0x304 & 2 == 0`) on that `+0x58` child, so modal ownership SUPPRESSES `(10,3,0)`; Room entry
    /// `0x48e990` writes `0x31e` (`0x31e & 2 != 0`, `0x48ea74` push `0x31e`
    /// with `ECX = [[0x768124]+0x58]`, ev
    /// `ev_5d6d9e1b20218addab49588c840179169c506a95dbfdb0314c56794f6ecf8861`).
    /// Frozen fn name is historical: exe suppresses notice while the modal
    /// 3003 sheet holds mode `0x304`. Archives absent -> skip cleanly.
    /// WRONG CODE
    #[test]
    fn live_double_click_with_a_real_3003_sheet_queues_the_notice() {
        if !archives_present() {
            println!("SKIP live_double_click_with_a_real_3003_sheet_queues_the_notice: missing install-root interface archive");
            return;
        }
        assert_exe_double_click_mask_rule();
        let (port, answer_seen, server) = spawn_refusal_gateway();
        let session = boot_with_refusal_sheet_up(port, &answer_seen);
        let mut handler = WindowHandler::new(Shell::new(Box::new(session)));
        handler.set_window_surface_size(800, 600);

        double_click(&mut handler);
        assert!(
            handler.queued_ui_notices().is_empty(),
            "modal 0x304 mode word has mask 0x2 clear, so modal sheet suppresses 10,3,0"
        );

        drop(handler);
        server.join().unwrap();
    }

    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg` -> 3003 refusal sheet -> Information OK ->
    /// `ScreenGame::clear_join_answer_refusal` -> `dialog_owns_input` false
    /// -> `WindowHandler::route_window_left_press` -> `double_click_notice`.
    /// Exe `FUN_00548b10` assembly `AND EAX, 0x2` (file `0x148b22`, ev
    /// `ev_f72704389d39aa53376b8af0cd73fac27749cbb7be1dfe727fc4a547c628e0cb`)
    /// reads the `+0x58` child mode word; dialog loader `0x432510` saved the
    /// prior mode word (`ev_aff0cfeec218292a15d599461ff5d60c3962d4d3323237fbd41583f75efe184e`)
    /// and dialog close `0x432840` restores it through `FUN_005426d0`
    /// (`ev_f07adb90401707f98c13df413eb8502c19d9e7201d25c7dc6a77ab0d77128f29`).
    /// Back on bare Room board the child holds Room's `0x31e` word
    /// (`0x31e & 2 != 0`, `0x48e990` ev
    /// `ev_26d64ff86e9a494d2b3d257acd2740c003b201bb754d392300c76761eceafbfd`),
    /// so double-click on the bare Room board DOES enqueue `(10,3,0)`.
    /// Frozen fn name `..._queues_nothing` is historical (shell previously
    /// returned `0` when no modal dialog owned input). Archives absent -> skip.
    /// WRONG CODE
    #[test]
    fn live_double_click_after_the_3003_ok_queues_nothing() {
        if !archives_present() {
            println!("SKIP live_double_click_after_the_3003_ok_queues_nothing: missing install-root interface archive");
            return;
        }
        assert_exe_double_click_mask_rule();
        let (port, answer_seen, server) = spawn_refusal_gateway();
        let mut session = boot_with_refusal_sheet_up(port, &answer_seen);
        let (ok_x, ok_y) = information_ok_centre();
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        assert!(
            !session.game_mut().dialog_owns_input(),
            "the OK snapshot dismissed the sheet"
        );
        assert_eq!(session.screen(), Screen::Room, "still on Room after OK");
        let mut handler = WindowHandler::new(Shell::new(Box::new(session)));
        handler.set_window_surface_size(800, 600);

        double_click(&mut handler);

        let notices = handler.queued_ui_notices();
        assert_eq!(
            notices.len(),
            1,
            "bare Room board mode 0x31e has mask 0x2 set after OK restore"
        );
        assert_eq!(
            (notices[0].kind, notices[0].code, notices[0].param),
            (10, 3, 0)
        );

        drop(handler);
        server.join().unwrap();
    }

    /// Live chain: `main.rs::run_online` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_art` -> `WindowHandler::queue_window_left_press`
    /// -> `WindowHandler::deliver_snapshot` -> `OnlineSession::ingest_snapshot`
    /// -> planet options modal -> `WindowHandler::route_window_left_press`
    /// -> `double_click_notice`. Exe `0x548b10` mask `0x2` assembly (ev
    /// `ev_f72704389d39aa53376b8af0cd73fac27749cbb7be1dfe727fc4a547c628e0cb`)
    /// and `0x5a5190` `WM_LBUTTONDBLCLK` (`ev_548a6dc6855ba42ef5a1f7ff998a4dc94d99b8172aade1c7767d11e537c7d178`).
    /// Queued press pairs delivered only at frame boundary via
    /// `deliver_snapshot` cannot form an event-time double-click (ADR-0013
    /// per-frame freeze, green both before and after production fix).
    /// The event-time pair while a modal sheet owns input sees the modal
    /// mode word whose mask `0x2` is clear (`0x304 & 2 == 0`), so it queues
    /// no notice. Frozen fn name is historical. Archives absent -> skip.
    /// WRONG CODE
    #[test]
    fn live_window_queued_planet_options_release_then_double_click_queues_the_notice() {
        if !archives_present() {
            println!("SKIP live_window_queued_planet_options_release_then_double_click_queues_the_notice: missing install-root interface archive");
            return;
        }
        assert_exe_double_click_mask_rule();
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        let (x, y) = staged_code_centre(&mut session, Screen::Planet, PLANET_OPTION_CODE);
        let mut handler = WindowHandler::new(Shell::new(Box::new(session)));
        handler.set_window_surface_size(800, 600);

        handler.queue_window_left_press(f64::from(x), f64::from(y));
        let release_frame = handler.deliver_snapshot();
        assert_eq!(
            release_frame.edges().len(),
            2,
            "the queued gear press and release reach one frame"
        );

        handler.queue_window_left_press(21.0, 42.0);
        handler.queue_window_left_press(21.0, 42.0);
        handler.deliver_snapshot();
        assert!(
            handler.queued_ui_notices().is_empty(),
            "queued edges alone do not stage the double-click (ADR-0013)"
        );

        double_click(&mut handler);
        assert!(
            handler.queued_ui_notices().is_empty(),
            "event-time pair under a modal dialog sees mask-0x2-clear mode and queues nothing"
        );

        drop(handler);
        gateway.server.join().unwrap();
    }

    /// Live chain: `main.rs::run_online` -> `boot_live_leg` ->
    /// `enter_room_by_clicks` -> `pump_room_user_list_fuse_at` -> Information
    /// OK -> `post_room_no_response_dismissal` -> `OnlineSession::paint` ->
    /// `ScreenGame::paint` -> `pump_dialog_queue` -> `dialog_owns_input`
    /// false -> `WindowHandler::route_window_left_press` -> `double_click_notice`.
    /// Exe `FUN_00548b10` `AND EAX, 0x2` on child `+0x58` mode word (ev
    /// `ev_f72704389d39aa53376b8af0cd73fac27749cbb7be1dfe727fc4a547c628e0cb`)
    /// with `0x432510`/`0x432840` save/restore of the prior Room board mode
    /// `0x31e` (`ev_26d64ff86e9a494d2b3d257acd2740c003b201bb754d392300c76761eceafbfd`,
    /// `ev_5d6d9e1b20218addab49588c840179169c506a95dbfdb0314c56794f6ecf8861`):
    /// after the paint pump closes the last modal sheet on Room, restored
    /// mode `0x31e` has mask `0x2` set, so a double-click posts `(10,3,0)`.
    /// Frozen fn name `..._queues_nothing` is historical. Archives absent -> skip.
    /// WRONG CODE
    #[test]
    fn live_double_click_after_the_paint_pump_closes_the_last_dialog_queues_nothing() {
        if !archives_present() {
            println!("SKIP live_double_click_after_the_paint_pump_closes_the_last_dialog_queues_nothing: missing install-root interface archive");
            return;
        }
        assert_exe_double_click_mask_rule();
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        session.game_mut().set_room_no_response_relay_down(true);
        let now = Instant::now();
        assert!(session.game_mut().track_room_user_list_send_at(
            now.checked_sub(Duration::from_secs(21))
                .expect("clock margin")
        ));
        assert!(session.game_mut().pump_room_user_list_fuse_at(now));
        assert!(
            session.game_mut().dialog_owns_input(),
            "the fuse sheet owns input before OK"
        );
        let (ok_x, ok_y) = information_ok_centre();
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        assert_eq!(
            session.game_mut().room_no_response_dismissal_queued(),
            Some(100),
            "OK posts the type-100 dismissal"
        );
        paint(&mut session);
        assert!(
            !session.game_mut().dialog_owns_input(),
            "the paint pump closed the last dialog"
        );
        assert_eq!(
            session.screen(),
            Screen::Room,
            "fuse sheet lives on Room board"
        );
        let mut handler = WindowHandler::new(Shell::new(Box::new(session)));
        handler.set_window_surface_size(800, 600);

        double_click(&mut handler);

        let notices = handler.queued_ui_notices();
        assert_eq!(
            notices.len(),
            1,
            "after paint pump closes modal on Room, restored mode 0x31e opens mask 0x2"
        );
        assert_eq!(
            (notices[0].kind, notices[0].code, notices[0].param),
            (10, 3, 0)
        );

        drop(handler);
        gateway.server.join().unwrap();
    }
}
