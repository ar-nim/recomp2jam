//! Tier-3 live-input legs for the Channel dialog's family buttons (#916).
//!
//! Every leg boots through the same scripted gateway as `main.rs::run_play`,
//! walks into Channel with pointer snapshots, clicks a rect staged from
//! `Dialog_ChannelInfo.bnd`, and reads the painted and staged outcomes.
//! The exe arms are described in `docs/parity/channel-live-input-statics.md`.
//! Missing `install-root` skips a leg cleanly (CI has no game data).

#[cfg(test)]
mod live_channel_input_tests {
    use crate::live_leg_support::*;

    use o2jam_net::{ChannelLogin, ChannelState, Request, WireMessage};
    use o2jam_render::{Rect, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::screens::game::{PlanetModal, QuitConfirmCaption};
    use o2jam_shell::screens::lobby_controls::{ChannelMode, ChannelReconnect};
    use o2jam_shell::screens::side::PLANET_BUTTON_EASY_CODE;
    use o2jam_shell::staging::{read_install_archives, stage_dialog, Dialog, StageContext};
    use o2jam_shell::{GameLoop, InputSnapshot, Screen};

    use crate::install_root;
    use crate::session::OnlineSession;

    /// Exe-pinned row band (`Dialog_ChannelInfo.bnd`, `docs/channel-fill.md`).
    /// The same frame window the existing Channel scroll leg compares.
    const CHANNEL_ROWS_RECT: Rect = Rect {
        x: 216,
        y: 224,
        w: 378,
        h: 212,
    };

    /// Control codes, host strings and port words read from the exe's
    /// dispatch and reconnect helper, not from our own port table. See
    /// `docs/parity/channel-live-input-statics.md` for the evidence ids.
    const EXE_MODE_PINS: [(u32, ChannelMode, &str, u16); 5] = [
        (0x8C20_1011, ChannelMode::Hard, "203.238.136.183", 0x998F),
        (0x8C20_1012, ChannelMode::Normal, "203.238.136.182", 0x9990),
        (0x8C20_1013, ChannelMode::Easy, "203.238.136.182", 0x998F),
        (0x8C20_1014, ChannelMode::Free, "203.238.136.184", 0x9990),
        (0x8C20_1015, ChannelMode::Drum, "203.238.136.184", 0x998F),
    ];

    /// The three `Dialog_ChannelInfo.bnd` controls outside the five mode
    /// rects. The live Channel scene stages the mode rects only, so these
    /// legs read the rects from the same parsed sheet the boot loaded
    /// instead of carrying a coordinate literal.
    const CHANNEL_INFO_CLOSE_CODE: u32 = 0x8C20_0002;
    const CHANNEL_INFO_SCROLL_CODE: u32 = 0x8C02_100C;
    const CHANNEL_INFO_EXIT_CODE: u32 = 0x8C20_001B;

    /// One `Dialog_ChannelInfo.bnd` rect, by control code.
    fn channel_info_rect(code: u32) -> Rect {
        let archive = read_install_archives(&install_root())
            .interface
            .expect("interface archive present behind the guard");
        let staged = stage_dialog(&archive, Dialog::ChannelInfo, StageContext::default());
        let rect = staged.art.as_ref().and_then(|art| {
            art.placements
                .iter()
                .find(|placed| placed.code == code)
                .map(|placed| placed.rect)
        });
        rect.unwrap_or_else(|| {
            panic!("Dialog_ChannelInfo.bnd declares no rect for control {code:#x}")
        })
    }

    /// Extend id -> exe-pinned row face point -> channel id in the six
    /// rows the guard stages. The face points are the row origins in
    /// `docs/channel-fill.md` plus its pinned 12 px face inset and the
    /// 10 px face-centre inset (`CHANNEL_FACE_ROW_0` in the older leg).
    /// The ids are four consecutive codes in the exe's extend arm.
    /// They skip the boot's resident channel, whose face replays
    /// locally and sends no 1004.
    const EXE_EXTEND_PINS: [(u32, i32, i32, u16); 4] = [
        (0x8C01_A003, 524, 246, 3),
        (0x8C01_A004, 524, 297, 4),
        (0x8C01_A005, 524, 346, 5),
        (0x8C01_A006, 524, 397, 6),
    ];

    /// Six rows give the cleared list a visible before/after difference;
    /// one resident boot row cannot prove the rows left the frame.
    fn six_channel_rows() -> Vec<ChannelState> {
        (2u16..8)
            .map(|channel_id| ChannelState {
                gateway_id: 1,
                channel_id,
                capacity: 100,
                population: 5,
                active: true,
            })
            .collect()
    }

    /// Paint the shell without polling the socket. A family press stages
    /// an endpoint for the next frame; polling that frame would dial the
    /// real exe host before the guard has read what the press staged.
    fn paint_shell_frame(session: &mut OnlineSession) -> Vec<u32> {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits a buffer index");
        let height = usize::try_from(NATIVE_HEIGHT).expect("native height fits a buffer index");
        let mut buf = vec![0u32; width * height];
        GameLoop::paint(
            session.game_mut(),
            &mut o2jam_render::Frame {
                buf: &mut buf,
                w: width,
                h: height,
            },
        );
        buf
    }

    /// Move the pointer off the row band so the comparison measures the
    /// cleared list, not the hover bar following the last click.
    fn park_pointer_off_rows(session: &mut OnlineSession) {
        let mut snapshot = InputSnapshot::new();
        snapshot.set_pointer(Some((10, 10)));
        session.ingest_snapshot(&snapshot);
    }

    /// Boot -> splash -> Channel, using the same staged emblem press as
    /// `main.rs::run_play`. No direct screen load enters the dialog.
    fn boot_into_channel(port: u16) -> OnlineSession {
        let mut session = boot_live_leg_with_prestaged_art(port, false);
        dismiss_splash(&mut session);
        let (x, y) = staged_code_centre(&mut session, Screen::Planet, PLANET_BUTTON_EASY_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.screen(),
            Screen::Channel,
            "the emblem opens Channel"
        );
        session
    }

    /// One family press through the real pointer path. The expected host
    /// and port stay test-side pins: reading them back from the port
    /// table under test would make the assertion tautological.
    fn check_mode_press_from_boot(
        (code, mode, expected_host, expected_port): (u32, ChannelMode, &'static str, u16),
    ) {
        if !archives_present() {
            println!("SKIP mode {code:#x}: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_into_channel(gateway.port);
        session.game_mut().set_channels(six_channel_rows());
        park_pointer_off_rows(&mut session);
        let before = staged_rect_pixels_from(&paint_shell_frame(&mut session), CHANNEL_ROWS_RECT);
        assert!(!before.is_empty(), "the row band paints before the press");

        let (x, y) = staged_code_centre(&mut session, Screen::Channel, code);
        while gateway.reports.try_recv().is_ok() {}
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));

        assert_eq!(
            session.game_mut().channel_mode(),
            Some(mode),
            "control {code:#x} must select its exe family"
        );
        assert_eq!(
            session.game_mut().channel_reconnect(),
            Some(ChannelReconnect::new(expected_host, expected_port)),
            "control {code:#x} must stage its exe host and port"
        );
        assert!(
            session.game_mut().channel_rows().is_empty(),
            "control {code:#x} must clear the channel list"
        );
        assert!(
            gateway.reports.try_recv().is_err(),
            "the press stages a reconnect; it sends no frame on the boot socket"
        );

        park_pointer_off_rows(&mut session);
        let after = staged_rect_pixels_from(&paint_shell_frame(&mut session), CHANNEL_ROWS_RECT);
        assert_ne!(
            after, before,
            "the cleared rows must leave the painted band"
        );
        finish(session, gateway.server);
    }

    /// #916 `0x8C201011`. Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `GameLoop::ingest_snapshot` (staged emblem press) ->
    /// `ScreenGame::click_planet` -> `Screen::Channel` ->
    /// `GameLoop::ingest_snapshot` (staged mode rect press) ->
    /// `ScreenGame::click_channel_row` -> `ScreenGame::press_channel_mode`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_channel_hard_press_stages_host_zero_and_the_low_port_from_boot() {
        check_mode_press_from_boot(EXE_MODE_PINS[0]);
    }

    /// #916 `0x8C201012`. Same live chain as the HARD leg, ending at
    /// `ScreenGame::press_channel_mode` for the NORMAL code.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_channel_normal_press_stages_host_one_and_the_high_port_from_boot() {
        check_mode_press_from_boot(EXE_MODE_PINS[1]);
    }

    /// #916 `0x8C201013`. Same live chain as the HARD leg, ending at
    /// `ScreenGame::press_channel_mode` for the EASY code.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_channel_easy_press_stages_host_one_and_the_low_port_from_boot() {
        check_mode_press_from_boot(EXE_MODE_PINS[2]);
    }

    /// #916 `0x8C201014`. Same live chain as the HARD leg, ending at
    /// `ScreenGame::press_channel_mode` for the FREE code.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_channel_free_press_stages_host_two_and_the_high_port_from_boot() {
        check_mode_press_from_boot(EXE_MODE_PINS[3]);
    }

    /// #916 `0x8C201015` (`IDC_BUTTON_CHANNEL_INFO_DRUM`). Live caller
    /// chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `GameLoop::ingest_snapshot` (staged emblem press) ->
    /// `ScreenGame::click_planet` -> `Screen::Channel` ->
    /// `GameLoop::ingest_snapshot` (staged mode rect press) ->
    /// `ScreenGame::click_channel_row` -> `ScreenGame::press_channel_mode`.
    /// The exe arm is the same five-code range as HARD..FREE
    /// (`FUN_00474630` VA `0x474630` / file `0x74630`) and the same
    /// reconnect helper (`FUN_0058c6c0` VA `0x58c6c0` / file `0x18c6c0`),
    /// where code `0x8c201015` selects host index 2 and the low port
    /// `0x998f` (REA `ev_ea1661756c1c44c91ab346a18305e08d4f797eac4edbf3b357917bc65b215853`,
    /// the reconnect helper itself; the family arm is
    /// `ev_f8e1b07890033adc4f4d4f66036e08f518b7c2f2e6861010446d257f09906bda`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_channel_drum_press_stages_host_two_and_the_low_port_from_boot() {
        check_mode_press_from_boot(EXE_MODE_PINS[4]);
    }

    /// Six rows that exclude the boot's resident channel: every visible
    /// face then takes the wire path the extend arm pins.
    fn six_nonresident_channel_rows() -> Vec<ChannelState> {
        (3u16..9)
            .map(|channel_id| ChannelState {
                gateway_id: 1,
                channel_id,
                capacity: 100,
                population: 5,
                active: true,
            })
            .collect()
    }

    /// One extend-row press through the pointer path. The code and the
    /// face point come from the exe; the channel id comes from the list
    /// the boot gateway answered, not from a test-side echo.
    fn check_extend_press_from_boot((code, x, y, expected_channel): (u32, i32, i32, u16)) {
        if !archives_present() {
            println!("SKIP extend {code:#x}: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_into_channel(gateway.port);
        session
            .game_mut()
            .set_channels(six_nonresident_channel_rows());
        park_pointer_off_rows(&mut session);
        while gateway.reports.try_recv().is_ok() {}

        session.ingest_snapshot(&InputSnapshot::click_at(x, y));

        // The session sends 1004 on its next frame, then reads the
        // 1005 answer and the room list from the same socket.
        paint(&mut session);
        let body = wait_for_opcode(&gateway.reports, Request::ChannelLogin.id());
        let login = ChannelLogin::decode_body(&body).expect("1004 body decodes");
        let expected_id = i16::try_from(expected_channel).expect("row id fits a wire short");
        assert_eq!(
            (login.gateway_id, login.channel_id),
            (1, expected_id),
            "extend {code:#x} must send the exe's 1004 row pair"
        );
        finish(session, gateway.server);
    }

    /// #916 `0x8C01A003`. Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `GameLoop::ingest_snapshot` (staged emblem press) ->
    /// `ScreenGame::click_planet` -> `Screen::Channel` ->
    /// `GameLoop::ingest_snapshot` (extend row face) ->
    /// `ScreenGame::click_channel_row` -> `ChannelScene::press` ->
    /// `OnlineSession::begin_channel_login` -> `poll_channel_login` ->
    /// `ChannelLogin` 1004. Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_channel_extend1_row_0_sends_the_exe_channel_login_from_boot() {
        check_extend_press_from_boot(EXE_EXTEND_PINS[0]);
    }

    /// #916 `0x8C01A004`. Same live chain as EXTEND1, for the second
    /// row of the staged channel list.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_channel_extend2_row_1_sends_the_exe_channel_login_from_boot() {
        check_extend_press_from_boot(EXE_EXTEND_PINS[1]);
    }

    /// #916 `0x8C01A005`. Same live chain as EXTEND1, for the third
    /// row of the staged channel list.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_channel_extend3_row_2_sends_the_exe_channel_login_from_boot() {
        check_extend_press_from_boot(EXE_EXTEND_PINS[2]);
    }

    /// #916 `0x8C01A006`. Same live chain as EXTEND1, for the fourth
    /// row of the staged channel list.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_channel_extend4_row_3_sends_the_exe_channel_login_from_boot() {
        check_extend_press_from_boot(EXE_EXTEND_PINS[3]);
    }

    /// #916 `0x8C200002` (`IDC_BUTTON_CHANNEL_INFO_CLOSE`). Live caller
    /// chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `GameLoop::ingest_snapshot` (staged emblem press) ->
    /// `ScreenGame::click_planet` -> `Screen::Channel` ->
    /// `GameLoop::ingest_snapshot` (pointer on the sheet's X) ->
    /// `ScreenGame::click_dispatch` -> `ScreenGame::click_channel_row` ->
    /// `ChannelScene::press` -> `ChannelPress::Close` ->
    /// `ScreenGame::enter(Screen::Planet)`.
    /// The exe arm is `FUN_00474800` VA `0x474800` / file `0x74800`: the
    /// `0x8c200002` case posts the close message and forwards command
    /// `0x0f` with its own code to the sheet's child. The rect it
    /// hit-tests is the `Dialog_ChannelInfo.bnd` record, so a pixel one
    /// left of that record must not close the dialog. Evidence
    /// `ev_f8e1b07890033adc4f4d4f66036e08f518b7c2f2e6861010446d257f09906bda`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_channel_x_close_answers_only_inside_the_bnd_close_rect_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_channel_x_close_answers_only_inside_the_bnd_close_rect_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_into_channel(gateway.port);
        session.game_mut().set_channels(six_channel_rows());
        while gateway.reports.try_recv().is_ok() {}

        let close_rect = channel_info_rect(CHANNEL_INFO_CLOSE_CODE);
        let (inside_x, inside_y) = rect_centre(close_rect);
        let outside_x = close_rect.x - 1;
        session.ingest_snapshot(&InputSnapshot::click_at(outside_x, inside_y));
        assert_eq!(
            session.screen(),
            Screen::Channel,
            "one pixel left of the bnd close rect ({close_rect:?}) must keep the dialog"
        );

        session.ingest_snapshot(&InputSnapshot::click_at(inside_x, inside_y));
        assert_eq!(
            session.screen(),
            Screen::Planet,
            "the 0x8c200002 record closes the dialog to the bare board"
        );
        assert!(
            gateway.reports.try_recv().is_err(),
            "closing the dialog sends no frame on the boot socket"
        );
        finish(session, gateway.server);
    }

    /// #916 `0x8C02100C` (`IDC_SCROLL_CHANNEL_INFO`). Live caller chain:
    /// `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `GameLoop::ingest_snapshot` (staged emblem press) ->
    /// `ScreenGame::click_planet` -> `Screen::Channel` ->
    /// `GameLoop::ingest_snapshot` (press on the scrollbar body, motion,
    /// release) -> `ScreenGame::apply_pointer_down` ->
    /// `ChannelScene::arm_drag` -> `GameLoop::ingest_snapshot` pointer
    /// sync -> `ChannelScene::drag_to` -> `ChannelScene::end_drag`.
    /// The exe arms are the list-top notifies `FUN_004749a0` /
    /// `FUN_004749f0` (VA `0x4749a0` / `0x4749f0`, file `0x749a0` /
    /// `0x749f0`): notify ids `0x13`/`0x14` with control code `0x8c02100c`
    /// add the delta to the dialog list word at `this+0x184`, then re-stage
    /// the four row rects (`FUN_00475000` VA `0x475000` / file `0x75000`).
    /// The bar's drag tick `FUN_0050e7c0` (VA `0x50e7c0` / file `0x10e7c0`)
    /// only runs while the captured flag at `this+0xc4` stands, and the
    /// position setter `FUN_0050ec20` (VA `0x50ec20` / file `0x10ec20`)
    /// clamps the absolute position before it notifies. Evidence
    /// `ev_f8e1b07890033adc4f4d4f66036e08f518b7c2f2e6861010446d257f09906bda`,
    /// `ev_c011358ef9d08347ef8b35d32e45b942516088a6f6cd5766f99ae6213299eeb9`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_channel_bar_drag_absolute_sets_the_list_top_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_channel_bar_drag_absolute_sets_the_list_top_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_into_channel(gateway.port);
        session.game_mut().set_channels(six_channel_rows());
        let track = channel_info_rect(CHANNEL_INFO_SCROLL_CODE);
        let bar_x = rect_centre(track).0;
        let track_top = track.y;
        let track_height = i32::try_from(track.h).expect("track height fits");
        let track_bottom = track_top + track_height - 1;
        let bar_body_y = track_top + track_height / 2;

        park_pointer_off_rows(&mut session);
        let first_page =
            staged_rect_pixels_from(&paint_shell_frame(&mut session), CHANNEL_ROWS_RECT);

        // Motion without the press capture leaves the list where it was:
        // the exe drag tick returns while the captured flag is clear.
        session.ingest_snapshot(&InputSnapshot::motion_to(bar_x, track_bottom));
        let uncaptured =
            staged_rect_pixels_from(&paint_shell_frame(&mut session), CHANNEL_ROWS_RECT);
        assert_eq!(
            uncaptured, first_page,
            "motion over the bar without a captured press must not move the visible rows"
        );

        session.ingest_snapshot(&InputSnapshot::press_at(bar_x, bar_body_y));
        session.ingest_snapshot(&InputSnapshot::motion_to(bar_x, track_bottom));
        let last_page =
            staged_rect_pixels_from(&paint_shell_frame(&mut session), CHANNEL_ROWS_RECT);
        assert_ne!(
            last_page, first_page,
            "dragging the bar to the track bottom must show the last page of rows"
        );
        session.ingest_snapshot(&InputSnapshot::release_at(bar_x, track_bottom));

        session.ingest_snapshot(&InputSnapshot::press_at(bar_x, bar_body_y));
        session.ingest_snapshot(&InputSnapshot::motion_to(bar_x, track_top));
        let back_to_first =
            staged_rect_pixels_from(&paint_shell_frame(&mut session), CHANNEL_ROWS_RECT);
        assert_eq!(
            back_to_first, first_page,
            "dragging the bar back to the track top must restore the first page"
        );
        session.ingest_snapshot(&InputSnapshot::release_at(bar_x, track_top));

        assert_eq!(
            session.screen(),
            Screen::Channel,
            "the bar stays in Channel"
        );
        assert!(
            gateway.reports.try_recv().is_err(),
            "scrolling the list sends no frame on the boot socket"
        );
        finish(session, gateway.server);
    }

    /// #916 `0x8C20001B` (`IDC_BUTTON_CHANNEL_INFO_EXIT`). Live caller
    /// chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `GameLoop::ingest_snapshot` (staged emblem press) ->
    /// `ScreenGame::click_planet` -> `Screen::Channel` ->
    /// `GameLoop::ingest_snapshot` (press on the sheet's power button) ->
    /// `ScreenGame::click_channel_row` -> `ChannelScene::press` ->
    /// `ChannelPress::Exit` -> `ScreenGame::enter(Screen::Planet)` ->
    /// `PlanetBoardState::open_modal(PlanetModal::QuitConfirm)`.
    /// The exe arm is `FUN_00474800` VA `0x474800` / file `0x74800`: the
    /// `0x8c20001b` case plays effect slot 5, forwards the CLOSE code to
    /// the sheet, then posts the quit notice `0xffe` with the two-line
    /// cancel-download text at file `0x247278` when the download field
    /// read by `FUN_004f7a10` (VA `0x4f7a10` / file `0xf7a10`, `this+0x58`)
    /// stands, else the plain text at file `0x247258`. Evidence
    /// `ev_f8e1b07890033adc4f4d4f66036e08f518b7c2f2e6861010446d257f09906bda`,
    /// `ev_c011358ef9d08347ef8b35d32e45b942516088a6f6cd5766f99ae6213299eeb9`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_channel_info_exit_opens_the_quit_confirm_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_channel_info_exit_opens_the_quit_confirm_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_into_channel(gateway.port);
        let (exit_x, exit_y) = rect_centre(channel_info_rect(CHANNEL_INFO_EXIT_CODE));
        assert!(
            session.game_mut().begin_music_download(757),
            "a transfer stands"
        );
        while gateway.reports.try_recv().is_ok() {}

        session.ingest_snapshot(&InputSnapshot::click_at(exit_x, exit_y));

        assert_eq!(
            session.screen(),
            Screen::Planet,
            "the EXIT power button closes the dialog to the bare board"
        );
        assert_eq!(
            session.game_mut().planet_modal(),
            Some(PlanetModal::QuitConfirm),
            "EXIT asks the quit question instead of leaving the client"
        );
        assert_eq!(
            session.game_mut().quit_confirm_caption(),
            QuitConfirmCaption::CancelDownloadAndExit,
            "a standing transfer selects the two-line cancel-download caption at file 0x247278"
        );
        assert!(
            !session.game_mut().quit_confirmed(),
            "opening the sheet never quits the client"
        );
        assert!(
            session.game_mut().last_quit_confirm_outcome().is_none(),
            "EXIT answers no quit question on its own"
        );
        assert!(
            gateway.reports.try_recv().is_err(),
            "the EXIT press sends no frame on the boot socket"
        );

        session.game_mut().finish_music_download(757);
        assert_eq!(
            session.game_mut().quit_confirm_caption(),
            QuitConfirmCaption::PlainQuit,
            "the open sheet follows the live transfer flag back to the plain caption at file 0x247258"
        );
        finish(session, gateway.server);
    }
}
