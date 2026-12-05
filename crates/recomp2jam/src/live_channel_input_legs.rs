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
    use o2jam_shell::screens::lobby_controls::{ChannelMode, ChannelReconnect};
    use o2jam_shell::screens::side::PLANET_BUTTON_EASY_CODE;
    use o2jam_shell::{GameLoop, InputSnapshot, Screen};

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
    const EXE_MODE_PINS: [(u32, ChannelMode, &str, u16); 4] = [
        (0x8C20_1011, ChannelMode::Hard, "203.238.136.183", 0x998F),
        (0x8C20_1012, ChannelMode::Normal, "203.238.136.182", 0x9990),
        (0x8C20_1013, ChannelMode::Easy, "203.238.136.182", 0x998F),
        (0x8C20_1014, ChannelMode::Free, "203.238.136.184", 0x9990),
    ];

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
}
