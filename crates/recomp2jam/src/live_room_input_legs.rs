//! Live-input legs for the Room cursor switch (#985/#986).
//!
//! Boot/gateway/paint helpers come from `crate::live_leg_support` (#926).
//! Every leg skips cleanly when the installed archives are absent (CI has
//! no game data, #0a3ba).

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::net::TcpStream;
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Receiver};
    use std::sync::Mutex;
    use std::thread::JoinHandle;

    // One install-root slot per worktree: F8 tests serialize their
    // write/restore of `option.ini` (CONCURRENCY-02).
    static OPTION_INI_LOCK: Mutex<()> = Mutex::new(());

    use o2jam_file::data_root::install_root as profile_root;
    use o2jam_net::rooms::{MainRoomUserMessage, RoomListEntry};
    use o2jam_net::testing::fake_gateway;
    use o2jam_net::{
        AuthResponse, ChannelList, ChannelLoginResponse, Frame, Request, RoomList, WireMessage,
    };
    use o2jam_render::{Rect, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::options::{self, MouseCursorMode};
    use o2jam_shell::screens::game::{LobbyChat, ScreenGame};
    use o2jam_shell::screens::side::RoomDialog;
    use o2jam_shell::{route_key_event, GameLoop, InputSnapshot, Keymap, Screen};
    use winit::keyboard::KeyCode;

    use crate::live_leg_support::*;
    use crate::session::OnlineSession;
    use crate::{
        assemble_online_session, connect, stage_channel_list_after_relay_gate,
        stage_online_identity, stage_online_rooms,
    };

    /// Runtime root used by the F8 write arm. It honors
    /// `O2JAM_INSTALL_ROOT`, the same override `gate-check.sh` exports
    /// for its hidden-data arm; the compile-time root in
    /// `crate::install_root()` does not. Tests that touch `option.ini`
    /// skip cleanly when this path is unreachable (#0a3ba).
    fn profile_root_available() -> bool {
        profile_root().is_dir()
    }

    /// Save and restore `option.ini` around a test that drives the real
    /// input route. The F8 arm writes the client's one persisted option
    /// store; a leg must never leave another boot with a changed pointer.
    struct OptionIniBackup {
        path: PathBuf,
        original: Option<Vec<u8>>,
    }

    impl OptionIniBackup {
        fn capture() -> Self {
            let path = profile_root().join("option.ini");
            Self {
                original: std::fs::read(&path).ok(),
                path,
            }
        }
    }

    impl Drop for OptionIniBackup {
        fn drop(&mut self) {
            match &self.original {
                Some(bytes) => {
                    if let Err(source) = std::fs::write(&self.path, bytes) {
                        panic!("restore option.ini: {source}");
                    }
                }
                None => {
                    let _ = std::fs::remove_file(&self.path);
                }
            }
        }
    }

    fn persisted_cursor_mode() -> MouseCursorMode {
        options::OptionsSettings::load_from_dir(&profile_root()).mouse_cursor()
    }

    /// A scene-labelled game loop for the window-input seam. The arm reads
    /// only `screen_name`, so a real `ScreenGame` is not needed to prove the
    /// route; the Tier 3 leg below drives the same arm from boot.
    struct SceneProbe(&'static str);

    impl GameLoop for SceneProbe {
        // Scene-label probe reports a name only; it stages no dialog.
        fn dialog_owns_input(&self) -> bool {
            false
        }

        fn lane_key(&mut self, _lane: usize, _down: bool) {}
        fn ingest_snapshot(&mut self, _snapshot: &InputSnapshot) {}
        fn screen_name(&self) -> &'static str {
            self.0
        }
        fn paint(&mut self, _frame: &mut o2jam_render::Frame<'_>) {}
    }

    #[test]
    // Live chain (Tier 1): `WindowHandler::window_event` WM_KEYDOWN arm ->
    // `route_key_event` F8 arm -> `options::switch_cursor_in_install_root`
    // -> `OptionsSettings::switch_mouse_cursor` -> option.ini. The arm
    // captures the raw key, so no lane, menu edge, or chat text leaks.
    fn f8_key_arm_persists_the_cursor_value_in_the_room_scene() {
        if !profile_root_available() {
            println!("SKIP f8_key_arm_persists_the_cursor_value_in_the_room_scene: install root unreachable");
            return;
        }
        let _lock = OPTION_INI_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let _backup = OptionIniBackup::capture();
        let before = persisted_cursor_mode();
        let mut game = SceneProbe("room");
        let route = route_key_event(&mut game, &mut Keymap::new(), KeyCode::F8, true, None);
        assert!(route.captured, "F8 must be consumed at the window boundary");
        assert!(route.edges.is_empty() && route.text.is_none() && !route.erase);
        assert_ne!(
            persisted_cursor_mode(),
            before,
            "F8 must write the exe's 0/1 cursor arm to the one option store"
        );
    }

    #[test]
    // Live chain (Tier 1): `WindowHandler::window_event` WM_KEYDOWN arm ->
    // `route_key_event` F8 arm -> `options::f8_cursor_request_allowed` with
    // the exe's scene-id table. The song scene never reaches the write arm.
    fn f8_key_arm_is_silent_during_a_song() {
        if !profile_root_available() {
            println!("SKIP f8_key_arm_is_silent_during_a_song: install root unreachable");
            return;
        }
        let _backup = OptionIniBackup::capture();
        let before = persisted_cursor_mode();
        let mut game = SceneProbe("playing");
        let route = route_key_event(&mut game, &mut Keymap::new(), KeyCode::F8, true, None);
        assert!(!route.captured, "a refused F8 stays an undecided raw key");
        assert_eq!(persisted_cursor_mode(), before, "no cursor write in a song");
    }

    #[test]
    // Live chain (Tier 3): `main.rs::run_play` ->
    // `connect::connect_and_login_with_transport` -> `boot_live_leg_with_art`
    // -> `enter_room_by_clicks` (pointer snapshots only) ->
    // `route_raw_key` -> `route_key_event` F8 arm ->
    // `options::switch_cursor_in_install_root` -> option.ini `Mouse_Cursor`.
    // Archives absent -> skip cleanly (CI has no game data).
    fn f8_from_boot_room_flips_the_persisted_mouse_cursor() {
        if !profile_root_available() || !archives_present() {
            println!(
                "SKIP f8_from_boot_room_flips_the_persisted_mouse_cursor: install root unreachable"
            );
            return;
        }
        let _lock = OPTION_INI_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let _backup = OptionIniBackup::capture();
        let before = persisted_cursor_mode();
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let port = gateway.port;
        let mut session = boot_live_leg_with_art(port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        assert_eq!(
            session.screen(),
            Screen::Room,
            "F8 leg starts on the Room board"
        );

        let route = route_raw_key(&mut session, &mut Keymap::new(), KeyCode::F8, None);
        assert!(route.captured, "the Room scene owns the F8 key");
        let after = persisted_cursor_mode();
        assert_ne!(
            after, before,
            "boot -> Room -> F8 must persist the other arm"
        );
        assert!(
            options::last_cursor_caption().is_some(),
            "the write arm chose one of the two pinned captions"
        );
        paint(&mut session);
        finish(session, gateway.server);
    }

    #[test]
    fn boot_gate_yields_a_fresh_screen_game_without_a_cursor_write() {
        let mut game = ScreenGame::new();
        assert_eq!(game.screen(), Screen::Avi);
        let route = route_key_event(&mut game, &mut Keymap::new(), KeyCode::F8, true, None);
        assert!(!route.captured, "splash has no pinned F8 arm");
    }

    /// Room board gateway with scripted wire rows. The 2002 list and
    /// any 2013 lines arrive on the same socket the production boot
    /// reads; the test never calls `set_rooms` or `push_lobby_user_message`.
    struct RoomInputGateway {
        port: u16,
        reports: Receiver<Frame>,
        server: JoinHandle<()>,
    }

    fn expect_boot_frame(stream: &mut TcpStream, want: u16) {
        let frame = read_frame_until_eof(stream).expect("boot frame on the live gateway");
        assert_eq!(frame.id, want, "boot request {want}");
    }

    fn respond(stream: &mut TcpStream, message: &impl WireMessage) {
        stream.write_all(&message.encode()).unwrap();
    }

    fn spawn_room_input_gateway(
        rooms: Vec<RoomListEntry>,
        chat_lines: Vec<MainRoomUserMessage>,
    ) -> RoomInputGateway {
        let (reported, reports) = mpsc::channel();
        let (port, server) = fake_gateway(move |mut stream| {
            expect_boot_frame(&mut stream, Request::Authorize.id());
            respond(
                &mut stream,
                &AuthResponse {
                    result_code: 0,
                    tail: Vec::new(),
                },
            );
            expect_boot_frame(&mut stream, Request::GetChannelList.id());
            respond(
                &mut stream,
                &ChannelList {
                    channels: vec![channel_row()],
                },
            );
            expect_boot_frame(&mut stream, Request::ChannelLogin.id());
            respond(
                &mut stream,
                &ChannelLoginResponse {
                    result_code: 0,
                    restricted: Some(false),
                },
            );
            expect_boot_frame(&mut stream, Request::GetChannelInfo.id());
            respond(&mut stream, &RoomList { rooms });
            for line in chat_lines {
                respond(&mut stream, &line);
            }
            while let Some(frame) = read_frame_until_eof(&mut stream) {
                reported.send(frame).unwrap();
            }
        });
        RoomInputGateway {
            port,
            reports,
            server,
        }
    }

    fn boot_room_input_session(port: u16) -> OnlineSession {
        let mut game = ScreenGame::new();
        crate::live_art::stage_live_scenes(&mut game);
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        stage_online_identity(&mut game, report.character.as_ref());
        stage_channel_list_after_relay_gate(&mut game, report.channels.clone(), false);
        stage_online_rooms(&mut game, report.rooms.clone());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        session.set_resident_channel(channel_row());
        session
    }

    fn staged_room_code_rect(session: &mut OnlineSession, code: u32) -> Rect {
        session
            .game_mut()
            .scene_placements(Screen::Room)
            .iter()
            .find(|placed| placed.code == code)
            .unwrap_or_else(|| panic!("no staged Room rect for {code:#x}"))
            .rect
    }

    fn staged_room_id_rect(session: &mut OnlineSession, id: &str) -> Rect {
        session
            .game_mut()
            .scene_placements(Screen::Room)
            .iter()
            .find(|placed| placed.id == id)
            .unwrap_or_else(|| panic!("no staged Room placement {id}"))
            .rect
    }

    fn changed_pixels(before: &[u32], after: &[u32], rect: Rect) -> usize {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let height = usize::try_from(NATIVE_HEIGHT).expect("native height fits usize");
        let left = usize::try_from(rect.x).expect("rect left fits usize");
        let top = usize::try_from(rect.y).expect("rect top fits usize");
        let right = left.saturating_add(usize::try_from(rect.w).expect("width fits usize"));
        let bottom = top.saturating_add(usize::try_from(rect.h).expect("height fits usize"));
        (top..bottom.min(height))
            .flat_map(|y| (left..right.min(width)).map(move |x| y * width + x))
            .filter(|index| before[*index] != after[*index])
            .count()
    }

    /// #916 Room ords `0x1320000C`/`0x1320000D`. Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_room_input_session` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `OnlineSession::ingest_snapshot` ->
    /// `ScreenGame::click_room_control` -> `ScreenGame::turn_room_page`
    /// -> `refresh_visible_rooms` -> `paint_room_scene_with_selection`.
    /// The exe arms sit at VA `0x4901e6`/`0x490244`, files
    /// `0x901e6`/`0x90244` (`ev_0ce554a2869…`), and the six-panel
    /// repaint at VA `0x492300`, file `0x92300` (`ev_9d0a831dea…`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_room_pager_clicks_step_six_rows_and_repaint_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_pager_clicks_step_six_rows_and_repaint_from_boot: missing install-root interface archive"
            );
            return;
        }
        let rooms: Vec<RoomListEntry> = (0..13)
            .map(|index| {
                let mut room = room_row();
                room.number = index + 3;
                room.title = format!("Room {index}");
                room
            })
            .collect();
        let gateway = spawn_room_input_gateway(rooms, Vec::new());
        let mut session = boot_room_input_session(gateway.port);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        assert_eq!(session.screen(), Screen::Room, "pager leg starts on Room");
        assert_eq!(
            session.game_mut().listed_rooms().len(),
            6,
            "one page has six rows"
        );
        assert_eq!(
            session.game_mut().room_page_start(),
            0,
            "boot starts at row zero"
        );
        let row_rects: Vec<Rect> = (1..=6)
            .map(|row| {
                staged_room_id_rect(&mut session, &format!("IDC_BUTTON_SROOM_EXBUTTON{row}"))
            })
            .collect();

        let before = paint_frame(&mut session);
        let (x, y) = staged_code_centre(&mut session, Screen::Room, 0x1320_000D);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().room_page_start(),
            6,
            "RIGHT steps six rows"
        );
        assert_eq!(
            session
                .game_mut()
                .listed_rooms()
                .first()
                .map(|room| room.title.as_str()),
            Some("Room 6"),
            "the page shows the seventh wire row"
        );
        let after_next = paint_frame(&mut session);
        assert!(
            row_rects
                .iter()
                .any(|rect| changed_pixels(&before, &after_next, *rect) > 0),
            "RIGHT must re-ink at least one staged row panel"
        );

        let (x, y) = staged_code_centre(&mut session, Screen::Room, 0x1320_000C);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().room_page_start(),
            0,
            "LEFT steps back six rows"
        );
        let after_prev = paint_frame(&mut session);
        assert!(
            row_rects
                .iter()
                .any(|rect| changed_pixels(&after_next, &after_prev, *rect) > 0),
            "LEFT must re-ink at least one staged row panel"
        );

        for _ in 0..2 {
            let (x, y) = staged_code_centre(&mut session, Screen::Room, 0x1320_000D);
            session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        }
        assert_eq!(
            session.game_mut().room_page_start(),
            12,
            "the last start is list size minus one"
        );
        assert_eq!(
            session.game_mut().listed_rooms().len(),
            1,
            "the last page can be short"
        );
        let at_last = paint_frame(&mut session);
        let (x, y) = staged_code_centre(&mut session, Screen::Room, 0x1320_000D);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().room_page_start(),
            12,
            "RIGHT clamps at the list end"
        );
        let after_clamp = paint_frame(&mut session);
        assert_eq!(
            at_last, after_clamp,
            "a clamped press must not repaint the board"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the pager is local: no opcode is queued"
        );
        finish(session, gateway.server);
    }

    /// #916 Room ord `0x13200007`. Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_art` -> `enter_room_by_clicks` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_room_control`
    /// -> `ScreenGame::open_create_room_dialog` -> `paint_room`.
    /// The exe arm is VA `0x48fdd7`, file `0x8fdd7` (`ev_0ce554a2869…`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_room_create_click_mounts_the_create_sheet_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_create_click_mounts_the_create_sheet_from_boot: missing install-root interface archive"
            );
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "no sheet before CREATE"
        );
        let create_rect = staged_room_code_rect(&mut session, 0x1320_0007);
        let before = paint_frame(&mut session);
        let (x, y) = rect_centre(create_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::CreateRoom),
            "the staged CREATE rect mounts the create-room sheet"
        );
        let after = paint_frame(&mut session);
        assert!(
            changed_pixels(&before, &after, create_rect) > 0,
            "the mounted dialog must re-ink its staged rect"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "opening the sheet queues no opcode"
        );
        finish(session, gateway.server);
    }

    /// #916 Room ord `0x13021016`. Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_room_input_session` -> `enter_room_by_clicks` ->
    /// scripted 2013 rows -> `OnlineSession::poll_lobby_chat` ->
    /// `ScreenGame::push_lobby_user_message` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_room_control`
    /// -> `ScreenGame::press_chat_scroll` -> `paint_room_chat_from_top_with_caret`.
    /// The exe notify arms are files `0x90690`/`0x906f0` (pinned as
    /// `ev_242476021b0d39f3…`); the control lookup is VA `0x48bcf0`,
    /// file `0x8bcf0` (`ev_dbe5a6870b42…`). The staged arrow is the
    /// headless form of the same parent notify. Archives absent -> skip.
    #[test]
    fn tier3_live_room_chat_scroll_click_moves_the_staged_list_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_chat_scroll_click_moves_the_staged_list_from_boot: missing install-root interface archive"
            );
            return;
        }
        let lines: Vec<MainRoomUserMessage> = (0..12)
            .map(|index| MainRoomUserMessage {
                sender: format!("peer{index}"),
                content: format!("line {index}").into_bytes(),
            })
            .collect();
        let gateway = spawn_room_input_gateway(vec![room_row()], lines);
        let mut session = boot_room_input_session(gateway.port);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        for _ in 0..MAX_SCREEN_PAINTS {
            if session
                .game_mut()
                .lobby_chat(LobbyChat::Room)
                .history()
                .len()
                == 12
            {
                break;
            }
            paint(&mut session);
        }
        assert_eq!(
            session
                .game_mut()
                .lobby_chat(LobbyChat::Room)
                .history()
                .len(),
            12,
            "all twelve wire chat lines must reach the Room panel"
        );
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            0,
            "list starts at row zero"
        );
        let list_rect = staged_room_id_rect(&mut session, "IDC_LIST_SROOM_CHAT");
        let before = paint_frame(&mut session);
        let (x, y) = staged_code_centre(&mut session, Screen::Room, 0x1320_0018);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            1,
            "DOWN steps the cursor"
        );
        let after = paint_frame(&mut session);
        assert!(
            changed_pixels(&before, &after, list_rect) > 0,
            "the stepped viewport must re-ink the staged chat list"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the chat scroll sends no opcode"
        );
        finish(session, gateway.server);
    }
}
